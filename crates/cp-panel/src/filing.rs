use cp_core::as_file::File;
use cp_core::kind::Kind;
use cp_core::places::Answer;
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Loose {
    pub id: i64,
    pub name: String,
    pub bytes: Vec<u8>,
}

impl Loose {
    pub fn of(id: i64, label: Option<&str>, file: File) -> Self {
        let now = crate::app::now_ms();
        let here = now.div_euclid(1_000) + crate::here::utc_offset_at(now);
        Self {
            id,
            name: named(label, file.kind, here, file.extension),
            bytes: file.bytes,
        }
    }
}

pub fn named(label: Option<&str>, kind: Option<Kind>, local_secs: i64, extension: &str) -> String {
    let name = label
        .and_then(crate::dragging::fit_for_a_file)
        .and_then(|name| crate::dragging::fit_for_a_file(bare(&name, extension)))
        .unwrap_or_else(|| {
            let said = cp_core::stamp::said_of(local_secs).replace(':', ".");
            let to_the_minute = said.get(..16).unwrap_or(&said);
            format!("{} {to_the_minute}", crate::view::label_of(kind))
        });
    format!("{name}.{extension}")
}

fn bare<'a>(name: &'a str, extension: &str) -> &'a str {
    name.rsplit_once('.')
        .filter(|(stem, last)| !stem.trim().is_empty() && last.eq_ignore_ascii_case(extension))
        .map_or(name, |(stem, _)| stem)
}

pub fn spilled(dir: &Path, loose: &Loose, now: SystemTime) -> Option<PathBuf> {
    let own = dir.join(format!(
        "{:016x}",
        cp_core::hash::content_hash(&loose.bytes)
    ));
    let written = crate::dragging::written(&own, &loose.bytes, &loose.name, now);
    if written.is_none() {
        let _ = std::fs::remove_file(own.join(&loose.name));
    }
    written
}

pub fn saved(at: &Path, bytes: &[u8]) -> std::io::Result<()> {
    if !at.exists() {
        return std::fs::write(at, bytes).inspect_err(|_| {
            let _ = std::fs::remove_file(at);
        });
    }
    match replaced(at, bytes) {
        // macOS lets us write the file that was chosen, and not one beside it
        Err(why) if why.kind() == std::io::ErrorKind::PermissionDenied => std::fs::write(at, bytes),
        done => done,
    }
}

// written beside it first, so a full disk never costs the file that was already there
fn replaced(at: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let drafted = at.with_file_name(format!(
        "{:016x}.{}.part",
        cp_core::hash::content_hash(bytes),
        std::process::id()
    ));
    let done = std::fs::write(&drafted, bytes).and_then(|()| std::fs::rename(&drafted, at));
    if done.is_err() {
        let _ = std::fs::remove_file(&drafted);
    }
    done
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kept {
    Saved,
    Cancelled,
    Failed,
}

pub fn kept_by(loose: &Loose, said: Answer) -> Kept {
    let at = match said {
        Ok(Some(at)) => at,
        Ok(None) => return Kept::Cancelled,
        Err(why) => {
            crate::note::note(&format!("where to save a file could not be asked: {why}"));
            return Kept::Failed;
        }
    };
    match saved(&at, &loose.bytes) {
        Ok(()) => Kept::Saved,
        Err(why) => {
            crate::note::note(&format!("a file could not be saved where asked: {why}"));
            Kept::Failed
        }
    }
}

type Finished = Box<dyn FnOnce(Kept)>;

thread_local! {
    static ASKED: RefCell<Option<Finished>> = const { RefCell::new(None) };
}

pub fn asking() -> bool {
    ASKED.with_borrow(Option::is_some)
}

pub fn ask(loose: Loose, finished: impl FnOnce(Kept) + 'static) {
    awaited(finished);
    let name = loose.name.clone();
    let title = crate::say::say(cp_core::words::panel::SAVE_TITLE);
    crate::here::ask_where(&name, title, move |said| {
        let kept = kept_by(&loose, said);
        let _ = slint::invoke_from_event_loop(move || settled(kept));
    });
}

pub fn awaited(finished: impl FnOnce(Kept) + 'static) {
    ASKED.set(Some(Box::new(finished)));
}

pub fn settled(kept: Kept) {
    if let Some(finished) = ASKED.take() {
        finished(kept);
    }
}

#[cfg(any(target_os = "macos", test))]
pub fn url_of(path: &Path) -> String {
    use std::fmt::Write;
    let mut url = "file://".to_owned();
    for byte in path.to_string_lossy().bytes() {
        if byte.is_ascii_alphanumeric() || b"/-._~".contains(&byte) {
            url.push(char::from(byte));
        } else {
            let _ = write!(url, "%{byte:02X}");
        }
    }
    url
}

#[cfg(test)]
#[path = "filing_test.rs"]
mod tests;

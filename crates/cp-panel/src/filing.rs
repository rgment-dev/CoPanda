use cp_core::kind::Kind;
use cp_core::places::Answer;
use std::cell::RefCell;
use std::fs::File;
use std::io::{self, Seek, Write};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Loose {
    pub id: i64,
    pub name: String,
    pub bytes: Vec<u8>,
}

impl Loose {
    pub fn of(id: i64, label: Option<&str>, file: cp_core::as_file::File) -> Self {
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

#[derive(Debug)]
pub enum Unsaved {
    Untouched(io::Error),
    Damaged(io::Error),
}

pub fn saved(at: &Path, bytes: &[u8], spare: &Path) -> Result<(), Unsaved> {
    match File::options().write(true).create_new(true).open(at) {
        Ok(new) => written_new(new, bytes).map_err(|why| {
            let _ = std::fs::remove_file(at);
            Unsaved::Untouched(why)
        }),
        Err(why) if why.kind() == io::ErrorKind::AlreadyExists => match swapped(at, bytes) {
            // macOS lets us write the file that was chosen, and not one beside it
            Err(why) if why.kind() == io::ErrorKind::PermissionDenied => {
                in_place(at, spare, |file| file.write_all(bytes))
            }
            done => done.map_err(Unsaved::Untouched),
        },
        Err(why) => Err(Unsaved::Untouched(why)),
    }
}

fn written_new(mut new: File, bytes: &[u8]) -> io::Result<()> {
    new.write_all(bytes)
}

// written beside it first, so a full disk never costs the file that was already there
fn swapped(at: &Path, bytes: &[u8]) -> io::Result<()> {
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

fn in_place(
    at: &Path,
    spare: &Path,
    write: impl FnOnce(&mut File) -> io::Result<()>,
) -> Result<(), Unsaved> {
    let before = spare.join(format!("{}.before", std::process::id()));
    let mut file = kept_aside(at, spare, &before)
        .and_then(|()| File::options().write(true).open(at))
        .map_err(Unsaved::Untouched)?;
    let Err(why) = file.set_len(0).and_then(|()| write(&mut file)) else {
        let _ = std::fs::remove_file(&before);
        return Ok(());
    };
    if put_back(&mut file, &before).is_err() {
        return Err(Unsaved::Damaged(why));
    }
    let _ = std::fs::remove_file(&before);
    Err(Unsaved::Untouched(why))
}

fn kept_aside(at: &Path, spare: &Path, before: &Path) -> io::Result<()> {
    std::fs::create_dir_all(spare)?;
    let _ = cp_store::restrict(spare, 0o700);
    std::fs::copy(at, before).map(|_| ())
}

fn put_back(file: &mut File, before: &Path) -> io::Result<()> {
    let mut kept = File::open(before)?;
    file.set_len(0)?;
    file.seek(io::SeekFrom::Start(0))?;
    io::copy(&mut kept, file).map(|_| ())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kept {
    Saved,
    Cancelled,
    Failed,
    Damaged,
}

impl Kept {
    pub fn complaint(self) -> Option<&'static str> {
        match self {
            Self::Saved | Self::Cancelled => None,
            Self::Failed => Some(crate::handing::Refused::Unfiled.said()),
            Self::Damaged => Some(crate::say::say(cp_core::words::panel::SAVE_DAMAGED)),
        }
    }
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
    match saved(&at, &loose.bytes, &crate::copies::opened(true)) {
        Ok(()) => Kept::Saved,
        Err(Unsaved::Untouched(why)) => {
            crate::note::note(&format!("a file could not be saved where asked: {why}"));
            Kept::Failed
        }
        Err(Unsaved::Damaged(why)) => {
            crate::note::note(&format!(
                "a file could not be saved, and the one it replaced was damaged: {why}"
            ));
            Kept::Damaged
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
    use std::fmt::Write as _;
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

use cp_core::kind::Kind;
use cp_core::places::Answer;
use cp_core::words::panel;
use std::cell::RefCell;
use std::ffi::OsString;
use std::fs::File;
use std::io::{self, Seek, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

const READ_IN_FULL: Duration = Duration::from_secs(8);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Loose {
    pub id: i64,
    pub name: String,
    pub bytes: Vec<u8>,
}

impl Loose {
    pub fn of(
        id: i64,
        label: Option<&str>,
        file: cp_core::as_file::File,
        rooms: &[PathBuf],
    ) -> Self {
        let now = crate::app::now_ms();
        let here = now.div_euclid(1_000) + crate::here::utc_offset_at(now);
        let name = labelled(label, file.extension).unwrap_or_else(|| {
            let own = folder_of(&file.bytes);
            dated(file.kind, here, file.extension, &own, rooms)
        });
        Self {
            id,
            name,
            bytes: file.bytes,
        }
    }
}

fn folder_of(bytes: &[u8]) -> String {
    format!("{:016x}", cp_core::hash::content_hash(bytes))
}

fn labelled(label: Option<&str>, extension: &str) -> Option<String> {
    let name = crate::dragging::fit_for_a_file(label?)?;
    let name = crate::dragging::fit_for_a_file(bare(&name, extension))?;
    Some(format!("{name}.{extension}"))
}

fn dated(
    kind: Option<Kind>,
    local_secs: i64,
    extension: &str,
    own: &str,
    rooms: &[PathBuf],
) -> String {
    let said = cp_core::stamp::said_of(local_secs).replace(':', ".");
    let kind = crate::view::label_of(kind);
    let [to_the_minute, to_the_second] =
        [16, 19].map(|length| format!("{kind} {}", said.get(..length).unwrap_or(&said)));
    let given = given_in(rooms, &to_the_minute, &format!(".{extension}"));
    if let Some((_, name)) = given.iter().find(|(folder, _)| folder == own) {
        return name.clone();
    }
    [to_the_minute, to_the_second.clone()]
        .into_iter()
        .chain((2..).map(|nth: u32| format!("{to_the_second} ({nth})")))
        .map(|name| format!("{name}.{extension}"))
        .find(|name| given.iter().all(|(_, taken)| taken != name))
        .unwrap_or_default()
}

fn given_in(rooms: &[PathBuf], start: &str, end: &str) -> Vec<(String, String)> {
    let entries = |at: &Path| std::fs::read_dir(at).into_iter().flatten().flatten();
    let named = |one: &std::fs::DirEntry| one.file_name().to_string_lossy().into_owned();
    rooms
        .iter()
        .flat_map(|room| entries(room))
        .flat_map(|folder| {
            let own = named(&folder);
            entries(&folder.path()).map(move |file| (own.clone(), named(&file)))
        })
        .filter(|(_, name)| name.starts_with(start) && name.ends_with(end))
        .collect()
}

fn bare<'a>(name: &'a str, extension: &str) -> &'a str {
    name.rsplit_once('.')
        .filter(|(stem, last)| !stem.trim().is_empty() && last.eq_ignore_ascii_case(extension))
        .map_or(name, |(stem, _)| stem)
}

pub fn spilled(dir: &Path, loose: &Loose, now: SystemTime) -> Option<PathBuf> {
    let own = dir.join(folder_of(&loose.bytes));
    let written = crate::dragging::written(&own, &loose.bytes, &loose.name, now);
    if written.is_none() {
        let _ = std::fs::remove_file(own.join(&loose.name));
    }
    written
}

#[derive(Debug)]
pub enum Unsaved {
    Untouched(io::Error),
    Damaged(io::Error, Option<PathBuf>),
}

// outside the copies we sweep: what waits here may be the only good copy the person has
pub fn rescued() -> Option<PathBuf> {
    Some(crate::here::data_dir()?.join("rescued"))
}

pub fn saved(at: &Path, bytes: &[u8], spare: Option<&Path>) -> Result<(), Unsaved> {
    match File::options().write(true).create_new(true).open(at) {
        Ok(new) => written_new(new, bytes).map_err(|why| {
            let _ = std::fs::remove_file(at);
            Unsaved::Untouched(why)
        }),
        Err(why) if why.kind() == io::ErrorKind::AlreadyExists => match swapped(at, bytes) {
            // macOS lets us write the file that was chosen, and not one beside it
            Err(why) if why.kind() == io::ErrorKind::PermissionDenied => match spare {
                Some(spare) => in_place(at, spare, |file| file.write_all(bytes)),
                None => Err(Unsaved::Untouched(why)),
            },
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
    let before = kept_aside(at, spare).map_err(Unsaved::Untouched)?;
    let mut file = File::options().write(true).open(at).map_err(|why| {
        let _ = std::fs::remove_file(&before);
        Unsaved::Untouched(why)
    })?;
    let Err(why) = file.set_len(0).and_then(|()| write(&mut file)) else {
        let _ = std::fs::remove_file(&before);
        return Ok(());
    };
    if put_back(&mut file, &before).is_err() {
        return Err(Unsaved::Damaged(why, before.is_file().then_some(before)));
    }
    let _ = std::fs::remove_file(&before);
    Err(Unsaved::Untouched(why))
}

fn kept_aside(at: &Path, spare: &Path) -> io::Result<PathBuf> {
    std::fs::create_dir_all(spare)?;
    let _ = cp_store::restrict(spare, 0o700);
    let mut original = File::open(at)?;
    let (mut copy, before) = unclaimed(at, spare)?;
    if let Err(why) = io::copy(&mut original, &mut copy) {
        drop(copy);
        let _ = std::fs::remove_file(&before);
        return Err(why);
    }
    Ok(before)
}

fn unclaimed(at: &Path, spare: &Path) -> io::Result<(File, PathBuf)> {
    let mut named = spare.join(at.file_name().ok_or(io::ErrorKind::InvalidInput)?);
    let mut nth = 1;
    loop {
        match File::options().write(true).create_new(true).open(&named) {
            Err(why) if why.kind() == io::ErrorKind::AlreadyExists => nth += 1,
            done => return done.map(|file| (file, named)),
        }
        named = spare.join(numbered(at, nth));
    }
}

fn numbered(at: &Path, nth: u32) -> OsString {
    let mut name = at.file_stem().unwrap_or_default().to_owned();
    name.push(format!(" ({nth})"));
    if let Some(extension) = at.extension() {
        name.push(".");
        name.push(extension);
    }
    name
}

fn put_back(file: &mut File, before: &Path) -> io::Result<()> {
    let mut kept = File::open(before)?;
    file.set_len(0)?;
    file.seek(io::SeekFrom::Start(0))?;
    io::copy(&mut kept, file).map(|_| ())
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Kept {
    Saved,
    Cancelled,
    Failed,
    Damaged(Option<PathBuf>),
}

impl Kept {
    pub fn stays(&self) -> Duration {
        match self {
            Self::Damaged(Some(_)) => READ_IN_FULL,
            _ => crate::showing::NOTICE_STAYS,
        }
    }

    pub fn complaint(&self) -> Option<String> {
        match self {
            Self::Saved | Self::Cancelled => None,
            Self::Failed => Some(crate::handing::Refused::Unfiled.said().to_owned()),
            Self::Damaged(None) => Some(crate::say::say(panel::SAVE_DAMAGED).to_owned()),
            Self::Damaged(Some(copy)) => {
                let folder = in_short(copy.parent().unwrap_or(copy));
                Some(crate::say::current().fill(panel::SAVE_RESCUED, &[("folder", &folder)]))
            }
        }
    }
}

// the notice is one short line, so it says only the last two folders
fn in_short(folder: &Path) -> String {
    let above = folder.parent().and_then(Path::parent);
    above
        .and_then(|above| folder.strip_prefix(above).ok())
        .unwrap_or(folder)
        .display()
        .to_string()
}

// the copy keeps the person's own file name, and the log may end in a report
fn damage_noted(why: &io::Error, copy: Option<&Path>) -> String {
    let left = copy.and_then(Path::parent).map_or_else(
        || "no copy of it is left".to_owned(),
        |folder| format!("its copy is in {}", folder.display()),
    );
    format!("a file could not be saved, and the one it replaced was damaged; {left}: {why}")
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
    match saved(&at, &loose.bytes, rescued().as_deref()) {
        Ok(()) => Kept::Saved,
        Err(Unsaved::Untouched(why)) => {
            crate::note::note(&format!("a file could not be saved where asked: {why}"));
            Kept::Failed
        }
        Err(Unsaved::Damaged(why, copy)) => {
            crate::note::note(&damage_noted(&why, copy.as_deref()));
            Kept::Damaged(copy)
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
    let title = crate::say::say(panel::SAVE_TITLE);
    crate::here::ask_where(&name, title, move |said| {
        let kept = kept_by(&loose, said);
        if let Kept::Damaged(Some(copy)) = &kept {
            crate::here::reveal(copy);
        }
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

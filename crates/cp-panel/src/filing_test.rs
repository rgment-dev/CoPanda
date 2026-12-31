use super::*;
use std::cell::Cell;
use std::rc::Rc;

const AT: &str = "2026-12-30 15:04:05Z";

fn at() -> i64 {
    cp_core::stamp::secs_of(AT).expect("a time")
}

fn loose(name: &str, bytes: &[u8]) -> Loose {
    Loose {
        id: 7,
        name: name.into(),
        bytes: bytes.to_vec(),
    }
}

fn named(label: Option<&str>, kind: Option<Kind>, local_secs: i64, extension: &str) -> String {
    labelled(label, extension).unwrap_or_else(|| dated(kind, local_secs, extension, "", &[]))
}

fn text(bytes: &[u8]) -> cp_core::as_file::File {
    cp_core::as_file::File {
        kind: Some(Kind::Text),
        bytes: bytes.to_vec(),
        extension: "txt",
    }
}

fn pasted(rooms: &[PathBuf], room: usize, bytes: &[u8], local_secs: i64) -> String {
    let name = dated(
        Some(Kind::Text),
        local_secs,
        "txt",
        &folder_of(bytes),
        rooms,
    );
    spilled(&rooms[room], &loose(&name, bytes), SystemTime::now()).expect("written");
    name
}

fn names_in(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .expect("a folder")
        .map(|one| one.expect("an entry").file_name().to_string_lossy().into())
        .collect();
    names.sort();
    names
}

fn occupied(dir: &Path) -> PathBuf {
    let at = dir.join("taken.txt");
    std::fs::create_dir(&at).expect("a folder");
    std::fs::write(at.join("inside"), "old").expect("a file");
    at
}

#[test]
fn a_label_is_cleaned_before_it_names_a_file() {
    let name = named(Some("  my: <report>?  "), Some(Kind::Json), at(), "json");
    assert_eq!(name, "my report.json");
}

#[test]
fn a_label_that_already_ends_in_the_extension_is_not_doubled() {
    for label in ["notas.txt", "notas.TXT", "notas.Txt"] {
        assert_eq!(
            named(Some(label), None, at(), "txt"),
            "notas.txt",
            "{label}"
        );
    }
    assert_eq!(named(Some("notas.md"), None, at(), "txt"), "notas.md.txt");
}

#[test]
fn a_label_nothing_can_be_named_after_falls_back_to_kind_and_date() {
    let fallback = named(None, Some(Kind::Code), at(), "js");
    for label in ["<>:?*", "   ", "...", "con", "NUL"] {
        assert_eq!(
            named(Some(label), Some(Kind::Code), at(), "js"),
            fallback,
            "{label}"
        );
    }
}

#[test]
fn without_a_label_the_name_says_the_kind_and_the_date_to_the_minute() {
    let name = named(None, Some(Kind::Code), at(), "js");
    assert_eq!(name, "Código 2026-12-30 15.04.js");
}

#[test]
fn a_loose_file_keeps_its_bytes_and_is_named_after_its_label() {
    let file = cp_core::as_file::File {
        kind: Some(Kind::Text),
        bytes: b"hola".to_vec(),
        extension: "md",
    };
    let loose = Loose::of(3, Some("acta"), file.clone(), &[]);
    assert_eq!((loose.id, loose.name.as_str()), (3, "acta.md"));
    assert_eq!(loose.bytes, b"hola");

    let nameless = Loose::of(3, None, file, &[]).name;
    let kind = crate::view::label_of(Some(Kind::Text));
    assert!(nameless.starts_with(&format!("{kind} ")), "{nameless}");
    assert!(nameless.ends_with(".md"), "{nameless}");
}

#[test]
fn another_clip_of_the_same_minute_adds_the_seconds_and_then_a_number() {
    let dir = tempfile::tempdir().expect("a folder");
    let rooms = [dir.path().join("open"), dir.path().join("private")];
    let names = [&b"one"[..], b"two", b"three", b"four"].map(|one| pasted(&rooms, 0, one, at()));
    assert_eq!(
        names,
        [
            "Texto 2026-12-30 15.04.txt",
            "Texto 2026-12-30 15.04.05.txt",
            "Texto 2026-12-30 15.04.05 (2).txt",
            "Texto 2026-12-30 15.04.05 (3).txt",
        ]
    );
    assert_eq!(
        pasted(&rooms, 0, b"five", at() + 60),
        "Texto 2026-12-30 15.05.txt"
    );
}

#[test]
fn the_same_clip_pasted_again_keeps_the_name_it_had() {
    let dir = tempfile::tempdir().expect("a folder");
    let rooms = [dir.path().to_path_buf()];
    let first = pasted(&rooms, 0, b"one", at());
    let second = pasted(&rooms, 0, b"two", at());
    assert_ne!(first, second);
    assert_eq!(pasted(&rooms, 0, b"one", at() + 20), first);
    assert_eq!(pasted(&rooms, 0, b"two", at() + 20), second);
}

#[test]
fn a_name_given_in_the_private_room_is_taken_in_the_other_one_too() {
    let dir = tempfile::tempdir().expect("a folder");
    let rooms = [dir.path().join("open"), dir.path().join("private")];
    pasted(&rooms, 1, b"secret", at());
    assert_eq!(
        pasted(&rooms, 0, b"open", at()),
        "Texto 2026-12-30 15.04.05.txt"
    );
}

#[test]
fn a_label_stays_as_it_was_written_even_when_another_clip_has_it() {
    let dir = tempfile::tempdir().expect("a folder");
    let rooms = [dir.path().to_path_buf()];
    for bytes in [b"one", b"two"] {
        let loose = Loose::of(3, Some("acta"), text(bytes), &rooms);
        assert_eq!(loose.name, "acta.txt");
        spilled(&rooms[0], &loose, SystemTime::now()).expect("written");
    }
}

#[test]
fn a_spilled_file_waits_under_a_folder_named_after_its_bytes() {
    let dir = tempfile::tempdir().expect("a folder");
    let file = loose("acta.txt", b"the words");
    let at = spilled(dir.path(), &file, SystemTime::now()).expect("written");
    let own = at.parent().expect("a folder of its own");
    let folder = own.file_name().expect("a name").to_string_lossy();
    assert_eq!(own.parent(), Some(dir.path()));
    assert_eq!(folder.len(), 16);
    assert!(folder.bytes().all(|one| one.is_ascii_hexdigit()));
    assert_eq!(at.file_name().expect("a name"), "acta.txt");
    assert_eq!(std::fs::read(&at).expect("read"), b"the words");
}

#[test]
fn the_same_bytes_spilled_twice_reuse_what_is_there() {
    let dir = tempfile::tempdir().expect("a folder");
    let file = loose("acta.txt", b"the words");
    let first = spilled(dir.path(), &file, SystemTime::now()).expect("written");
    let again = spilled(dir.path(), &file, SystemTime::now()).expect("written");
    assert_eq!(first, again);
    assert_eq!(names_in(dir.path()).len(), 1);
    assert_eq!(names_in(first.parent().expect("a folder")), ["acta.txt"]);
}

#[test]
fn a_room_that_is_really_a_file_takes_nothing() {
    let dir = tempfile::tempdir().expect("a folder");
    let room = dir.path().join("room");
    std::fs::write(&room, "kept").expect("a file");
    let file = loose("acta.txt", b"the words");
    assert_eq!(spilled(&room, &file, SystemTime::now()), None);
    assert_eq!(std::fs::read(&room).expect("read"), b"kept");
    assert_eq!(names_in(dir.path()), ["room"]);
}

#[test]
fn a_saved_file_is_written_and_replaces_the_one_that_was_there() {
    let dir = tempfile::tempdir().expect("a folder");
    let at = dir.path().join("acta.txt");
    saved(&at, b"first", rescued().as_deref()).expect("written");
    assert_eq!(std::fs::read(&at).expect("read"), b"first");
    saved(&at, b"2", rescued().as_deref()).expect("replaced");
    assert_eq!(std::fs::read(&at).expect("read"), b"2");
    assert_eq!(names_in(dir.path()), ["acta.txt"]);
}

#[test]
fn a_save_that_fails_keeps_what_was_there_and_leaves_no_draft() {
    let dir = tempfile::tempdir().expect("a folder");
    let at = occupied(dir.path());
    assert!(saved(&at, b"new", rescued().as_deref()).is_err());
    assert_eq!(std::fs::read(at.join("inside")).expect("read"), b"old");
    assert_eq!(names_in(dir.path()), ["taken.txt"]);

    let nowhere = dir.path().join("missing").join("acta.txt");
    assert!(saved(&nowhere, b"new", rescued().as_deref()).is_err());
    assert_eq!(names_in(dir.path()), ["taken.txt"]);
}

#[test]
fn a_place_that_was_answered_receives_the_bytes() {
    let dir = tempfile::tempdir().expect("a folder");
    let at = dir.path().join("elegido.txt");
    let kept = kept_by(&loose("acta.txt", b"words"), Ok(Some(at.clone())));
    assert_eq!(kept, Kept::Saved);
    assert_eq!(std::fs::read(at).expect("read"), b"words");
}

#[test]
fn a_cancelled_or_failed_question_writes_nothing() {
    let file = loose("acta.txt", b"words");
    assert_eq!(kept_by(&file, Ok(None)), Kept::Cancelled);
    assert_eq!(kept_by(&file, Err("no window".into())), Kept::Failed);
}

#[test]
fn a_place_that_cannot_be_written_has_failed() {
    let dir = tempfile::tempdir().expect("a folder");
    let at = occupied(dir.path());
    assert_eq!(
        kept_by(&loose("acta.txt", b"words"), Ok(Some(at))),
        Kept::Failed
    );
    assert_eq!(names_in(dir.path()), ["taken.txt"]);
}

#[test]
fn a_question_is_open_until_it_is_settled_and_is_answered_once() {
    let answers = Rc::new(Cell::new(Vec::new()));
    let heard = answers.clone();
    assert!(!asking());
    awaited(move |kept| {
        let mut all = heard.take();
        all.push(kept);
        heard.set(all);
    });
    assert!(asking());
    settled(Kept::Cancelled);
    assert!(!asking());
    settled(Kept::Saved);
    assert_eq!(answers.take(), [Kept::Cancelled]);
}

#[test]
fn a_file_url_escapes_what_a_url_cannot_hold() {
    let url = url_of(Path::new("/tmp/a b/año #1 100%?.txt"));
    assert_eq!(url, "file:///tmp/a%20b/a%C3%B1o%20%231%20100%25%3F.txt");
}

#[test]
fn a_label_that_hides_a_reserved_name_behind_the_extension_falls_back_to_the_date() {
    let name = named(Some("con.txt"), Some(Kind::Text), 0, "txt");
    assert!(name.ends_with("1970-01-01 00.00.txt"), "{name}");
}

#[cfg(unix)]
#[test]
fn a_folder_that_takes_no_new_file_still_lets_the_chosen_one_be_replaced() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().expect("a folder");
    let at = dir.path().join("nota.txt");
    std::fs::write(&at, "before").expect("written");
    let allow = |mode| {
        std::fs::set_permissions(dir.path(), std::fs::Permissions::from_mode(mode)).expect("set");
    };
    allow(0o500);
    let done = saved(&at, b"after", rescued().as_deref());
    allow(0o700);
    done.expect("replaced in place");
    assert_eq!(std::fs::read(&at).expect("read"), b"after");
}

#[cfg(unix)]
#[test]
fn without_a_place_for_the_copy_the_chosen_file_is_left_as_it_was() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().expect("a folder");
    let at = dir.path().join("nota.txt");
    std::fs::write(&at, "before").expect("written");
    let allow = |mode| {
        std::fs::set_permissions(dir.path(), std::fs::Permissions::from_mode(mode)).expect("set");
    };
    allow(0o500);
    let done = saved(&at, b"after", None);
    allow(0o700);
    assert!(matches!(done, Err(Unsaved::Untouched(_))), "{done:?}");
    assert_eq!(std::fs::read(&at).expect("read"), b"before");
}

fn interrupted(file: &mut File) -> std::io::Result<()> {
    file.write_all(b"half")?;
    Err(std::io::ErrorKind::StorageFull.into())
}

#[test]
fn a_file_being_replaced_in_place_survives_a_write_that_stops_halfway() {
    let dir = tempfile::tempdir().expect("a folder");
    let (at, spare) = (dir.path().join("nota.txt"), dir.path().join("spare"));
    std::fs::write(&at, "what was there before").expect("written");
    let done = in_place(&at, &spare, interrupted);
    assert!(matches!(done, Err(Unsaved::Untouched(_))), "{done:?}");
    assert_eq!(std::fs::read(&at).expect("read"), b"what was there before");
    assert!(names_in(&spare).is_empty(), "the copy is not left behind");
}

#[test]
fn a_file_that_could_not_be_put_back_is_said_to_be_damaged() {
    let dir = tempfile::tempdir().expect("a folder");
    let (at, spare) = (dir.path().join("nota.txt"), dir.path().join("spare"));
    std::fs::write(&at, "before").expect("written");
    let done = in_place(&at, &spare, |file| {
        std::fs::remove_dir_all(&spare).expect("the copy is gone");
        interrupted(file)
    });
    assert!(matches!(done, Err(Unsaved::Damaged(_, None))), "{done:?}");
}

fn beyond_repair(at: &Path, spare: &Path) -> PathBuf {
    let done = in_place(at, spare, |file| {
        interrupted(file).expect_err("it stops halfway");
        *file = File::open(at)?;
        Err(std::io::ErrorKind::StorageFull.into())
    });
    match done {
        Err(Unsaved::Damaged(_, Some(copy))) => copy,
        other => panic!("the copy is not said: {other:?}"),
    }
}

#[test]
fn a_file_that_could_not_be_put_back_leaves_its_copy_and_says_where() {
    let dir = tempfile::tempdir().expect("a folder");
    let (at, spare) = (dir.path().join("nota.txt"), dir.path().join("spare"));
    std::fs::write(&at, "before").expect("written");
    let copy = beyond_repair(&at, &spare);
    assert_eq!(copy, spare.join("nota.txt"));
    assert_eq!(std::fs::read(&copy).expect("read"), b"before");
    assert_eq!(std::fs::read(&at).expect("read"), b"half");
}

#[test]
fn a_copy_rescued_before_is_not_overwritten_by_the_next_one() {
    let dir = tempfile::tempdir().expect("a folder");
    let (at, spare) = (dir.path().join("nota.txt"), dir.path().join("spare"));
    let copies = ["first", "second", "third"].map(|words| {
        std::fs::write(&at, words).expect("written");
        beyond_repair(&at, &spare)
    });
    let words = copies.map(|copy| std::fs::read_to_string(copy).expect("read"));
    assert_eq!(words, ["first", "second", "third"]);
    assert_eq!(
        names_in(&spare),
        ["nota (2).txt", "nota (3).txt", "nota.txt"]
    );
}

#[test]
fn a_file_replaced_in_place_leaves_no_copy_behind() {
    let dir = tempfile::tempdir().expect("a folder");
    let (at, spare) = (dir.path().join("nota.txt"), dir.path().join("spare"));
    std::fs::write(&at, "before").expect("written");
    in_place(&at, &spare, |file| file.write_all(b"after")).expect("replaced");
    assert_eq!(std::fs::read(&at).expect("read"), b"after");
    assert!(names_in(&spare).is_empty(), "the copy is not left behind");
}

#[test]
fn a_rescued_copy_outlives_the_sweep_of_our_own_copies() {
    let dir = tempfile::tempdir().expect("a folder");
    let at = dir.path().join("nota.txt");
    std::fs::write(&at, "before").expect("written");
    let copy = beyond_repair(&at, &rescued().expect("a folder"));
    let root = crate::copies::root();
    let much_later = SystemTime::now() + crate::copies::KEPT_FOR * 48;
    crate::copies::sweep(&root, much_later);
    crate::copies::drop_private(&root);
    assert_eq!(std::fs::read(copy).expect("read"), b"before");
}

#[test]
fn the_log_says_the_folder_of_a_rescued_copy_and_never_its_name() {
    let folder = Path::new("CopyPaste").join("rescued");
    let why = std::io::ErrorKind::StorageFull.into();
    let noted = damage_noted(&why, Some(&folder.join("a private name.txt")));
    assert!(noted.contains(&folder.display().to_string()), "{noted}");
    assert!(!noted.contains("private"), "{noted}");
}

#[test]
fn the_notice_of_a_damaged_file_says_the_folder_its_copy_is_in() {
    let copy = Path::new("a").join("long").join("way").join("CopyPaste");
    let short = Path::new("CopyPaste").join("rescued");
    let kept = Kept::Damaged(Some(copy.join("rescued").join("nota.txt")));
    let said = kept.complaint().expect("a notice");
    assert!(said.ends_with(&format!(" {}", short.display())), "{said}");
    assert!(!said.contains("way"), "{said}");
}

#[test]
fn a_file_that_cannot_be_copied_aside_is_not_even_opened() {
    let dir = tempfile::tempdir().expect("a folder");
    let (at, spare) = (dir.path().join("nota.txt"), dir.path().join("spare"));
    std::fs::write(&at, "before").expect("written");
    std::fs::write(&spare, "in the way").expect("written");
    let done = in_place(&at, &spare, |_| panic!("nothing may be written"));
    assert!(matches!(done, Err(Unsaved::Untouched(_))), "{done:?}");
    assert_eq!(std::fs::read(&at).expect("read"), b"before");
}

#[test]
fn only_a_save_that_went_wrong_has_something_to_complain_about() {
    assert_eq!(Kept::Saved.complaint(), None);
    assert_eq!(Kept::Cancelled.complaint(), None);
    let failed = Kept::Failed.complaint().expect("a notice");
    let damaged = Kept::Damaged(None).complaint().expect("a notice");
    assert_ne!(failed, damaged);
}

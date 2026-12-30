use super::*;

use std::rc::Rc;

use objc2_app_kit::NSModalResponseAbort;

#[test]
fn accepting_the_window_gives_the_path_it_chose() {
    let path = PathBuf::from("/tmp/a.json");
    assert_eq!(
        answer_of(NSModalResponseOK, Some(path.clone())),
        Ok(Some(path))
    );
}

#[test]
fn accepting_without_a_path_is_an_error() {
    assert!(answer_of(NSModalResponseOK, None).is_err());
}

#[test]
fn cancelling_chooses_nothing_even_with_a_path_in_the_window() {
    for chosen in [None, Some(PathBuf::from("/tmp/a.json"))] {
        assert_eq!(
            answer_of(NSModalResponseCancel, chosen.clone()),
            Ok(None),
            "cancelled with {chosen:?}"
        );
    }
}

#[test]
fn a_window_that_could_not_open_is_an_error() {
    for chosen in [None, Some(PathBuf::from("/tmp/a.json"))] {
        assert!(
            answer_of(NSModalResponseAbort, chosen.clone()).is_err(),
            "aborted with {chosen:?}"
        );
    }
}

#[test]
fn a_kind_writes_the_very_extension_of_the_name() {
    for extension in [
        "txt", "md", "docx", "json", "js", "ts", "py", "toml", "cpp", "yml", "sql", "rs", "jpg",
        "png", "tiff", "webp",
    ] {
        let preferred = kind_of(&format!("Código 2026-12-30 15.04.{extension}"))
            .and_then(|kind| kind.preferredFilenameExtension())
            .map(|one| one.to_string());
        assert_eq!(preferred.as_deref(), Some(extension));
    }
}

#[test]
fn an_extension_the_person_wrote_is_told_from_a_name_that_only_has_dots() {
    for (name, extension) in [
        ("nota.md", Some("md")),
        ("copia.tar.gz", Some("gz")),
        ("canción.mp3", Some("mp3")),
        ("sintipo", None),
        ("Texto 2026-12-30 15.04", None),
        ("Texto 2026-12-30 15.04.23 (2)", None),
        ("Carta al Sr. Soto", None),
        ("nota.", None),
        (".gitignore", None),
        ("", None),
    ] {
        assert_eq!(extension_of(name), extension, "{name:?}");
        assert_eq!(kind_of(name).is_some(), extension.is_some(), "{name:?}");
    }
}

#[test]
fn off_the_main_thread_the_window_is_refused_at_once() {
    if MainThreadMarker::new().is_some() {
        return;
    }
    let told = Rc::new(Cell::new(None));
    let heard = Rc::clone(&told);
    ask_where("a.json", "Guardar", move |answer| heard.set(Some(answer)));
    assert!(matches!(told.take(), Some(Err(_))));
}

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
fn the_kind_of_file_follows_the_last_extension() {
    for (name, extension) in [
        ("a.json", "json"),
        ("a.docx", "docx"),
        ("Código 2026-12-30 15.04.js", "js"),
    ] {
        let preferred = kind_of(name)
            .and_then(|kind| kind.preferredFilenameExtension())
            .map(|one| one.to_string());
        assert_eq!(preferred.as_deref(), Some(extension), "kind of {name}");
    }
}

#[test]
fn a_kind_that_would_write_another_extension_is_left_out() {
    for extension in ["toml", "cpp", "jpg", "png", "txt", "py", "sql", "yml"] {
        let preferred = kind_of(&format!("a.{extension}"))
            .and_then(|kind| kind.preferredFilenameExtension())
            .map(|one| one.to_string());
        assert!(
            preferred.as_deref().is_none_or(|one| one == extension),
            "{extension} would become {preferred:?}"
        );
    }
    assert!(kind_of("a.jpg").is_none(), "jpg would become jpeg");
}

#[test]
fn a_name_with_no_extension_has_no_kind() {
    for name in ["Sin extensión", ".gitignore", ""] {
        assert!(kind_of(name).is_none(), "kind of {name:?}");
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

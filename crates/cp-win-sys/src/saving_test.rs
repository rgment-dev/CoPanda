use super::*;

use windows::Win32::Foundation::E_FAIL;

const DATED: &str = "Código 2026-12-30 15.04.js";

fn named_in(dialog: &IFileSaveDialog) -> String {
    let said = unsafe { dialog.GetFileName() }.expect("a name");
    let name = OsString::from_wide(unsafe { said.as_wide() });
    unsafe { CoTaskMemFree(Some(said.0.cast())) };
    name.to_string_lossy().into_owned()
}

#[test]
fn the_dialog_offers_the_whole_name() {
    let _apartment = crate::com::Apartment::enter();
    for name in [DATED, "Sin extensión"] {
        let dialog = dressed(name, "Guardar").expect("dressed");
        assert_eq!(named_in(&dialog), name, "offered for {name}");
    }
}

#[test]
fn the_dialog_asks_before_overwriting_and_leaves_the_working_folder_alone() {
    let _apartment = crate::com::Apartment::enter();
    let dialog = dressed(DATED, "Guardar").expect("dressed");
    let options = unsafe { dialog.GetOptions() }.expect("options");
    for (called, flag) in [
        ("FOS_OVERWRITEPROMPT", FOS_OVERWRITEPROMPT),
        ("FOS_FORCEFILESYSTEM", FOS_FORCEFILESYSTEM),
        ("FOS_NOCHANGEDIR", FOS_NOCHANGEDIR),
    ] {
        assert_eq!(options.0 & flag.0, flag.0, "{called} is missing");
    }
}

#[test]
fn a_kind_of_file_has_a_name_even_when_nobody_registered_it() {
    let _apartment = crate::com::Apartment::enter();
    for extension in ["json", "cpnobodyregistered"] {
        let called = type_name(extension);
        assert!(
            called.as_deref().is_some_and(|one| !one.is_empty()),
            "{extension} is called {called:?}"
        );
    }
}

#[test]
fn closing_the_dialog_is_not_an_error() {
    let cancelled = Error::from_hresult(ERROR_CANCELLED.to_hresult());
    assert!(matches!(none_if_cancelled(cancelled), Ok(None)));
}

#[test]
fn any_other_failure_of_the_dialog_is_passed_on() {
    let failed = none_if_cancelled(Error::from_hresult(E_FAIL));
    assert_eq!(failed.map_err(|why| why.code()), Err(E_FAIL));
}

#[test]
fn a_wide_text_ends_in_one_nul() {
    for text in ["", "a.js", DATED, "📋"] {
        let units = wide(text);
        let expected: Vec<u16> = text.encode_utf16().collect();
        assert_eq!(units.split_last(), Some((&0, &expected[..])), "{text:?}");
    }
}

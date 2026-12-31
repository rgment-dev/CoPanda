use super::*;

use std::sync::mpsc;

fn listening() -> (
    Answering<impl FnOnce(Answer) + Send>,
    mpsc::Receiver<Answer>,
) {
    let (told, heard) = mpsc::channel();
    let answering = Answering::new(move |answer| told.send(answer).expect("heard"));
    (answering, heard)
}

fn only_one_error(heard: mpsc::Receiver<Answer>, after: &str) {
    let answers: Vec<Answer> = heard.try_iter().collect();
    assert!(
        matches!(answers.as_slice(), [Err(_)]),
        "{after} answered {answers:?}"
    );
}

fn on_windows(process: &str, class: &str) -> Place {
    Place {
        process: process.into(),
        class: class.into(),
        ..Place::default()
    }
}

fn on_the_mac(bundle: &str) -> Place {
    Place {
        bundle: bundle.into(),
        ..Place::default()
    }
}

#[test]
fn the_desktop_and_the_folders_take_files() {
    for class in ["Progman", "WorkerW", "CabinetWClass", "ExploreWClass"] {
        assert!(
            takes_files(&on_windows("explorer", class)),
            "explorer with {class}"
        );
    }
}

#[test]
fn the_rest_of_the_shell_does_not_take_files() {
    for class in [
        "Shell_TrayWnd",
        "Shell_SecondaryTrayWnd",
        "Windows.UI.Core.CoreWindow",
        "XamlExplorerHostIslandWindow_WASDK",
        "",
    ] {
        assert!(
            !takes_files(&on_windows("explorer", class)),
            "explorer with {class:?}"
        );
    }
}

#[test]
fn a_folder_class_owned_by_another_process_does_not_count() {
    for class in ["Progman", "WorkerW", "CabinetWClass", "ExploreWClass"] {
        assert!(
            !takes_files(&on_windows("notepad", class)),
            "notepad with {class}"
        );
    }
}

#[test]
fn chats_mail_browsers_and_file_managers_on_windows_take_files() {
    for process in [
        "slack",
        "telegram",
        "ms-teams",
        "whatsapp.root",
        "64gram",
        "olk",
        "outlook",
        "proton mail",
        "chrome",
        "msedge",
        "firefox",
        "totalcmd64",
        "explorer++",
        "q-dir_x64",
        "files",
    ] {
        assert!(
            takes_files(&on_windows(process, "SomeWindow")),
            "{process} takes a file"
        );
    }
}

#[test]
fn chats_mail_browsers_and_file_managers_on_the_mac_take_files() {
    for bundle in [
        "com.apple.finder",
        "com.binarynights.ForkLift-4",
        "com.tinyspeck.slackmacgap",
        "ru.keepcoder.Telegram",
        "net.whatsapp.WhatsApp",
        "com.apple.mail",
        "com.microsoft.Outlook",
        "com.apple.Safari",
        "com.google.Chrome",
        "org.mozilla.firefox",
    ] {
        assert!(takes_files(&on_the_mac(bundle)), "{bundle} takes a file");
    }
}

#[test]
fn upper_and_lower_case_are_the_same_program() {
    for process in ["Slack", "OUTLOOK", "Chrome", "OneCommander"] {
        assert!(
            takes_files(&on_windows(process, "")),
            "{process} is the same program"
        );
    }
    for process in ["Explorer", "EXPLORER"] {
        assert!(
            takes_files(&on_windows(process, "Progman")),
            "{process} on the desktop"
        );
        assert!(
            !takes_files(&on_windows(process, "Shell_TrayWnd")),
            "{process} on the taskbar"
        );
    }
    for bundle in [
        "COM.APPLE.FINDER",
        "com.apple.safari",
        "com.hnc.discord",
        "Org.Mozilla.Firefox",
    ] {
        assert!(
            takes_files(&on_the_mac(bundle)),
            "{bundle} is the same program"
        );
    }
}

#[test]
fn terminals_editors_and_other_programs_do_not_take_files() {
    for process in [
        "WindowsTerminal",
        "conhost",
        "Code",
        "notepad",
        "notepad++",
        "WINWORD",
        "ApplicationFrameHost",
        "SystemSettings",
    ] {
        assert!(
            !takes_files(&on_windows(process, "SomeWindow")),
            "{process} takes no file"
        );
    }
    for bundle in [
        "com.apple.Terminal",
        "com.googlecode.iterm2",
        "com.microsoft.VSCode",
        "com.apple.TextEdit",
        "com.microsoft.Word",
        "com.apple.systempreferences",
    ] {
        assert!(!takes_files(&on_the_mac(bundle)), "{bundle} takes no file");
    }
}

#[test]
fn a_mail_program_that_ignores_a_pasted_file_is_asked_where_to_save_it() {
    for process in ["thunderbird", "betterbird"] {
        assert!(
            !takes_files(&on_windows(process, "MozillaWindowClass")),
            "{process} takes no file"
        );
    }
    for bundle in ["org.mozilla.thunderbird", "eu.betterbird.Betterbird"] {
        assert!(!takes_files(&on_the_mac(bundle)), "{bundle} takes no file");
    }
}

#[test]
fn a_place_nobody_could_name_takes_no_file() {
    assert!(!takes_files(&Place::default()));
}

#[test]
fn a_name_that_only_starts_like_a_known_one_is_not_that_program() {
    for bundle in [
        "com.apple.finder.other",
        "com.google.Chrome.app.abc",
        "com.apple",
    ] {
        assert!(!takes_files(&on_the_mac(bundle)), "{bundle} is not known");
    }
    for process in ["slackware", "chrome_proxy"] {
        assert!(
            !takes_files(&on_windows(process, "")),
            "{process} is not known"
        );
    }
}

#[test]
fn a_process_still_carrying_its_extension_is_not_recognised() {
    for process in ["slack.exe", "chrome.exe", "explorer.exe"] {
        assert!(
            !takes_files(&on_windows(process, "CabinetWClass")),
            "{process} was not stripped"
        );
    }
}

#[test]
fn every_windows_entry_is_written_the_way_a_process_is_named() {
    for list in [&FILE_MANAGERS[..], &CHATS[..], &MAIL[..], &BROWSERS[..]] {
        for one in list {
            assert_eq!(*one, one.to_lowercase(), "{one} has capitals");
            assert!(!one.ends_with(".exe"), "{one} carries its extension");
            assert_ne!(*one, EXPLORER, "explorer is judged by its window class");
        }
    }
}

#[test]
fn no_list_names_a_program_twice() {
    for (called, list) in [
        ("file managers", &FILE_MANAGERS[..]),
        ("chats", &CHATS[..]),
        ("mail", &MAIL[..]),
        ("browsers", &BROWSERS[..]),
        ("mac file managers", &MAC_FILE_MANAGERS[..]),
        ("mac chats", &MAC_CHATS[..]),
        ("mac mail", &MAC_MAIL[..]),
        ("mac browsers", &MAC_BROWSERS[..]),
    ] {
        let mut seen = std::collections::HashSet::new();
        for one in list {
            assert!(
                seen.insert(one.to_lowercase()),
                "{one} is twice in {called}"
            );
        }
    }
}

#[test]
fn an_answer_is_given_once_with_what_was_said_and_not_again_on_drop() {
    for said in [
        Ok(Some(PathBuf::from("a.json"))),
        Ok(None),
        Err("no window".to_string()),
    ] {
        let (answering, heard) = listening();
        answering.answer(said.clone());
        let answers: Vec<Answer> = heard.try_iter().collect();
        assert_eq!(answers, [said]);
    }
}

#[test]
fn dropping_it_unanswered_answers_with_one_error() {
    let (answering, heard) = listening();
    drop(answering);
    only_one_error(heard, "the drop");
}

#[test]
fn a_thread_that_panics_holding_it_still_answers_one_error() {
    let (answering, heard) = listening();
    let ended = std::thread::spawn(move || {
        let _held = answering;
        panic!("a panic on purpose, to see that the answer still arrives");
    })
    .join();
    assert!(ended.is_err(), "the thread was meant to panic");
    only_one_error(heard, "the panic");
}

#[test]
fn a_closure_holding_it_that_never_runs_answers_one_error() {
    let (answering, heard) = listening();
    let never_run = move || answering.answer(Ok(None));
    drop(never_run);
    only_one_error(heard, "the closure that never ran");
}

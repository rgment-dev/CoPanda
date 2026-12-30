use super::*;
use cp_core::item::{Format, Payload, SYNTHETIC_IMAGE, SYNTHETIC_TEXT};
use cp_core::language::Language;

const PICTURE: &[u8] = b"\x89PNG\r\n\x1a\n rest";

fn item(kind: Kind, id: &str, bytes: &[u8]) -> Item {
    Item {
        kind: Some(kind),
        formats: vec![Format {
            id: id.into(),
            payload: Payload::Inline(bytes.to_vec()),
        }],
    }
}

fn worded(kind: Kind, text: &str) -> Item {
    item(kind, SYNTHETIC_TEXT, text.as_bytes())
}

fn picture() -> Item {
    item(Kind::Image, SYNTHETIC_IMAGE, PICTURE)
}

#[cfg(windows)]
fn files() -> Item {
    Item {
        kind: Some(Kind::File),
        formats: vec![Format {
            id: "CF_HDROP".into(),
            payload: Payload::Inline(cp_win::drop::drop_of(&["C:\\datos\\acta.txt"])),
        }],
    }
}

#[cfg(target_os = "macos")]
fn files() -> Item {
    item(Kind::File, "public.file-url", b"file:///datos/acta.txt")
}

fn stored(item: &Item) -> (Store, i64) {
    let store = Store::in_memory().expect("a store");
    let id = store.insert_item("u1", item, "", 1).expect("kept");
    (store, id)
}

fn file_of(item: &Item) -> File {
    let content = here::content_of(item, None);
    cp_core::as_file::made(&content, Undetected::Txt).expect("a file")
}

fn keys(rows: &[FormRow]) -> Vec<String> {
    rows.iter().map(|row| row.key.to_string()).collect()
}

fn file_label(rows: &[FormRow]) -> String {
    let last = rows.last().expect("a row");
    assert_eq!(last.key.as_str(), "as-file");
    last.label.to_string()
}

fn unheard() -> Awaited {
    Awaited {
        guessed: Box::new(|_| {}),
        landed: Box::new(|_| {}),
    }
}

fn samples() -> [(Item, &'static str); 4] {
    [
        (worded(Kind::Text, "unas palabras"), "txt"),
        (worded(Kind::Json, "{\"a\": 1}"), "json"),
        (worded(Kind::Code, "fn main() {}"), ""),
        (picture(), "png"),
    ]
}

#[test]
fn the_file_row_comes_last_and_leaves_every_earlier_row_where_it_was() {
    for (item, _) in samples() {
        let (store, id) = stored(&item);
        let content = here::content_of(&item, None);
        let before = rows_of(item.kind, &made(&content), Undetected::Txt);
        let now = forms_of(&store, id, Undetected::Txt);
        assert_eq!(now.len(), before.len() + 1, "{:?}", item.kind);
        assert_eq!(keys(&now[..before.len()]), keys(&before));
        let file = now.last().expect("the new row");
        assert_eq!(file.key.as_str(), "as-file");
        assert_eq!(file.preview.as_str(), "");
    }
}

#[test]
fn the_file_row_says_the_extension_it_would_write() {
    for (item, extension) in samples() {
        if extension.is_empty() {
            continue;
        }
        let (store, id) = stored(&item);
        assert_eq!(
            file_label(&forms_of(&store, id, Undetected::Txt)),
            label_of_file(extension)
        );
    }
    assert_eq!(label_of_file("txt"), "Como archivo .txt");
}

#[test]
fn the_label_follows_the_setting_even_on_rows_prepared_before_it_changed() {
    let (store, id) = stored(&worded(Kind::Text, "unas palabras"));
    assert!(forming::prepared(&store, id, true));
    let stamp = store.content_stamp(id).expect("read").expect("there");
    let kept = forming::kept(id, stamp).expect("on the shelf");
    for (undetected, extension) in [
        (Undetected::Txt, "txt"),
        (Undetected::Md, "md"),
        (Undetected::Docx, "docx"),
    ] {
        assert_eq!(
            file_label(&forms_of(&store, id, undetected)),
            label_of_file(extension)
        );
        assert_eq!(
            file_label(&rows_of(kept.kind, &kept.shown, undetected)),
            label_of_file(extension)
        );
    }
    forming::forget(id);
}

#[test]
fn a_link_a_color_and_a_file_have_no_file_row() {
    for item in [
        worded(Kind::Link, "https://www.copanda.app/"),
        worded(Kind::Color, "#ff0000"),
        files(),
    ] {
        let (store, id) = stored(&item);
        let rows = forms_of(&store, id, Undetected::Txt);
        assert!(!rows.is_empty(), "{:?}", item.kind);
        assert!(
            !keys(&rows).contains(&"as-file".to_owned()),
            "{:?}",
            item.kind
        );
    }
}

#[test]
fn with_nowhere_to_take_a_file_it_is_asked_where_to_save_it() {
    let item = worded(Kind::Text, "unas palabras");
    let (store, id) = stored(&item);
    store.set_label(id, Some("acta"), 2).expect("labelled");
    assert_eq!(
        filed(&store, By::default(), id, file_of(&item), false),
        Asked::Where(Loose {
            id,
            name: "acta.txt".into(),
            bytes: b"unas palabras".to_vec(),
        })
    );
}

#[test]
fn a_second_save_window_is_not_asked_for_while_one_is_open() {
    let item = worded(Kind::Text, "unas palabras");
    let (store, id) = stored(&item);
    crate::filing::awaited(|_| {});
    assert_eq!(
        filed(&store, By::default(), id, file_of(&item), false),
        Asked::Done(Err(Refused::Asking))
    );
    crate::filing::settled(crate::filing::Kept::Cancelled);
    assert!(matches!(
        filed(&store, By::default(), id, file_of(&item), false),
        Asked::Where(_)
    ));
}

#[test]
fn a_heavy_rich_card_shows_the_row_at_once_and_its_extension_once_it_is_worked_out() {
    let html = "<b>x</b>".repeat(256 * 1024);
    let content = Content {
        kind: Some(Kind::Text),
        text: Some("x".into()),
        html: Some(html.as_str().into()),
        rich: true,
        ..Default::default()
    };
    let soon = with_file_soon(vec![as_is(&content)], &content);
    let rows = rows_of(content.kind, &soon, Undetected::Txt);
    assert_eq!(file_label(&rows), label_of_form(Form::AsFile));
    assert!(matches!(soon[1].glimpse, Glimpse::Later { .. }));
    assert_eq!(rows[1].preview.as_str(), promise(glimpsed_ms(&soon[1])));

    let settled = with_file(vec![as_is(&content)], &content);
    assert!(matches!(settled[1].glimpse, Glimpse::File(_)));
    assert_eq!(settled.len(), soon.len());
}

fn glimpsed_ms(shown: &Shown) -> f64 {
    match shown.glimpse {
        Glimpse::Later { ms } => ms,
        _ => panic!("not later: {shown:?}"),
    }
}

#[test]
fn a_light_card_or_one_with_nothing_to_work_out_says_its_extension_at_once() {
    let huge = "[1]".repeat(1024 * 1024);
    for content in [
        Content {
            kind: Some(Kind::Json),
            text: Some(huge.as_str().into()),
            ..Default::default()
        },
        Content {
            kind: Some(Kind::Text),
            text: Some("x".into()),
            html: Some("<p>x</p>".into()),
            ..Default::default()
        },
    ] {
        let shown = with_file_soon(Vec::new(), &content);
        assert!(matches!(shown[0].glimpse, Glimpse::File(_)), "{shown:?}");
    }
    let link = Content {
        kind: Some(Kind::Link),
        text: Some("https://www.copanda.app/".into()),
        html: Some(huge.as_str().into()),
        ..Default::default()
    };
    assert!(with_file_soon(Vec::new(), &link).is_empty());
}

#[test]
fn a_card_that_cannot_be_a_file_is_refused_as_unfiled() {
    let (store, id) = stored(&worded(Kind::Link, "https://www.copanda.app/"));
    let asked = paste_as_soon(
        &store,
        By::default(),
        (id, "as-file"),
        Towards::Elsewhere,
        None,
        unheard(),
    );
    assert_eq!(asked, Asked::Done(Err(Refused::Unfiled)));
}

#[test]
fn a_big_picture_is_drawn_aside_even_when_it_is_packed_small() {
    use tiff::encoder::{Compression, TiffEncoder, colortype::Gray8};
    let mut packed = Vec::new();
    TiffEncoder::new(std::io::Cursor::new(&mut packed))
        .map(|to| to.with_compression(Compression::Lzw))
        .and_then(|mut to| to.write_image::<Gray8>(8_192, 8_192, &vec![9; 8_192 * 8_192]))
        .expect("a TIFF");
    assert!(packed.len() < forming::MADE_ASIDE_FROM, "{}", packed.len());
    let (store, id) = stored(&item(Kind::Image, SYNTHETIC_IMAGE, &packed));
    let asked = paste_as_soon(
        &store,
        By::default(),
        (id, "as-file"),
        Towards::Elsewhere,
        None,
        unheard(),
    );
    assert!(matches!(asked, Asked::Aside(_)), "{asked:?}");
}

#[test]
fn a_direct_paste_as_a_file_is_refused_without_writing() {
    let (store, id) = stored(&worded(Kind::Text, "unas palabras"));
    assert_eq!(
        paste_as(&store, By::default(), id, "as-file", Towards::Elsewhere),
        Err(Refused::Unmade)
    );
}

#[test]
fn a_private_card_spills_into_the_private_room_and_any_other_into_the_normal_one() {
    let store = Store::in_memory().expect("a store");
    let plain = store
        .insert_item("o", &worded(Kind::Text, "open"), "", 1)
        .expect("kept");
    let secret = store
        .insert_private("p", &worded(Kind::Text, "secret"), "secret", 2, None)
        .expect("kept");
    for (id, private) in [(plain, false), (secret, true)] {
        assert_eq!(kept_apart(&store, id), private);
        let loose = Loose {
            id,
            name: "acta.txt".into(),
            bytes: format!("bytes of {private}").into_bytes(),
        };
        let room = crate::copies::dragged(kept_apart(&store, id));
        let at =
            crate::filing::spilled(&room, &loose, std::time::SystemTime::now()).expect("written");
        assert!(at.starts_with(crate::copies::dragged(private)), "{at:?}");
        std::fs::remove_dir_all(at.parent().expect("its folder")).expect("cleared");
    }
}

#[test]
fn a_file_that_cannot_be_made_or_asked_about_says_why_in_every_language() {
    let mut unfiled = std::collections::HashSet::new();
    let mut asking = std::collections::HashSet::new();
    for locale in ["en", "es", "zh-Hans", "zh-Hant"] {
        let language = Language::for_locale(locale);
        crate::say::adopt(language);
        assert_eq!(
            Refused::Unfiled.said(),
            language.say(cp_core::words::panel::UNFILED)
        );
        assert_eq!(
            Refused::Asking.said(),
            language.say(cp_core::words::panel::SAVE_OPEN)
        );
        assert_ne!(Refused::Unfiled.said(), Refused::Unmade.said());
        assert_ne!(Refused::Asking.said(), Refused::Unfiled.said());
        unfiled.insert(Refused::Unfiled.said());
        asking.insert(Refused::Asking.said());
    }
    assert_eq!((unfiled.len(), asking.len()), (4, 4));
}

// named for the nextest group that runs clipboard tests one at a time
#[cfg(windows)]
mod chain_tests {
    use super::*;
    use crate::handing::chain_tests::ON_THE_CLIPBOARD;
    use cp_win::restore::UNRECORDED;
    use cp_win_sys::clipboard::{Clipboard, sequence};
    use cp_win_sys::formats::{CF_HDROP, id_of};
    use std::time::{Duration, SystemTime};

    fn dropped() -> Vec<std::path::PathBuf> {
        let clipboard = Clipboard::open().expect("the clipboard opens");
        let drop = clipboard.bytes(CF_HDROP).expect("a file was offered");
        cp_win::drop::paths_in(&drop)
            .into_iter()
            .map(std::path::PathBuf::from)
            .collect()
    }

    fn unrecorded() -> bool {
        let clipboard = Clipboard::open().expect("the clipboard opens");
        UNRECORDED.iter().all(|name| {
            id_of(name)
                .and_then(|id| clipboard.bytes(id))
                .is_some_and(|bytes| bytes == 0u32.to_le_bytes())
        })
    }

    fn lands(private: bool, words: &str) {
        let _turn = ON_THE_CLIPBOARD
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let item = worded(Kind::Text, words);
        let store = Store::in_memory().expect("a store");
        let id = if private {
            store.insert_private("p", &item, words, 1, None)
        } else {
            store.insert_item("o", &item, words, 1)
        }
        .expect("kept");
        crate::filing::awaited(|_| {});

        assert_eq!(
            filed(&store, By::default(), id, file_of(&item), true),
            Asked::Done(Ok(())),
            "an open save window does not hold a paste back"
        );

        let paths = dropped();
        assert_eq!(paths.len(), 1, "{paths:?}");
        let at = &paths[0];
        assert!(at.starts_with(crate::copies::dragged(private)), "{at:?}");
        assert_eq!(std::fs::read(at).expect("read"), words.as_bytes());
        assert_eq!(unrecorded(), private);
        let later = SystemTime::now() + Duration::from_secs(2 * 60 * 60);
        crate::copies::sweep(&crate::copies::root(), later);
        assert!(at.exists(), "what the clipboard offers is spared");
        crate::filing::settled(crate::filing::Kept::Cancelled);
    }

    #[test]
    fn a_file_lands_on_the_clipboard_and_outlives_a_sweep() {
        lands(false, "palabras de todos");
    }

    #[test]
    fn a_private_file_lands_from_the_private_room_and_stays_out_of_the_history() {
        lands(true, "palabras privadas");
    }

    #[test]
    fn a_room_that_cannot_be_written_leaves_the_clipboard_alone() {
        let _turn = ON_THE_CLIPBOARD
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let item = worded(Kind::Text, "nadie las escribe");
        let (store, id) = stored(&item);
        store.set_label(id, Some("ocupada"), 2).expect("labelled");
        let file = file_of(&item);
        let own = crate::copies::dragged(false)
            .join(format!("{:016x}", cp_core::hash::content_hash(&file.bytes)));
        std::fs::create_dir_all(own.join("ocupada.txt")).expect("in the way");
        let before = sequence();

        assert_eq!(
            filed(&store, By::default(), id, file, true),
            Asked::Done(Err(Refused::Unfiled))
        );

        assert_eq!(sequence(), before);
        std::fs::remove_dir_all(own).expect("cleared");
    }

    #[test]
    fn asking_where_to_save_leaves_the_clipboard_alone() {
        let _turn = ON_THE_CLIPBOARD
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let item = worded(Kind::Text, "sin tocar");
        let (store, id) = stored(&item);
        let before = sequence();
        let asked = filed(&store, By::default(), id, file_of(&item), false);
        let Asked::Where(loose) = asked else {
            panic!("it had to ask: {asked:?}");
        };
        for answer in [Ok(None), Err("no window".to_owned())] {
            let kept = crate::filing::kept_by(&loose, answer);
            assert_ne!(kept, crate::filing::Kept::Saved);
        }
        assert_eq!(sequence(), before);
    }
}

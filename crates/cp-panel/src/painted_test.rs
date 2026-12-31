use crate::{Card, Chip, FormRow, Panel};
use cp_config::look::{Accent, Colors, READABLE, Tokens, Tone, contrast, mix};
use i_slint_backend_testing::ElementHandle;
use i_slint_core::item_tree::ItemRc;
use i_slint_core::items::{
    BasicBorderRectangle, BorderRectangle, Clip, ComplexText, ImageItem, Opacity, Rectangle,
    SimpleText,
};
use i_slint_core::lengths::{LogicalPoint, LogicalRect};
use i_slint_core::window::WindowInner;
use slint::platform::{PointerEventButton, WindowEvent};
use slint::{Brush, Color, ComponentHandle, VecModel};
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

const SEEN: f64 = 3.0;

struct Painted {
    place: LogicalRect,
    color: Color,
    said: Option<String>,
    least: f64,
}

#[derive(Clone, Copy)]
enum End {
    First,
    Last,
}

fn color_at(brush: &Brush, end: End) -> Option<Color> {
    match brush {
        Brush::SolidColor(color) => Some(*color),
        Brush::LinearGradient(shade) => match end {
            End::First => shade.stops().next(),
            End::Last => shade.stops().last(),
        }
        .map(|stop| stop.color),
        _ => None,
    }
}

fn walk(item: &ItemRc, opacity: f32, end: End, all: &mut Vec<Painted>) {
    if !item.is_visible() {
        return;
    }
    let geometry = item.geometry();
    let place = LogicalRect::new(item.map_to_window(geometry.origin), geometry.size);
    let opacity = item
        .downcast::<Opacity>()
        .map_or(opacity, |one| opacity * one.as_pin_ref().opacity());
    let mut keep = |brush: Brush, said: Option<String>, least: f64| {
        if let Some(color) = color_at(&brush, end)
            && color.alpha() > 0
            && opacity > 0.0
        {
            let color = color.with_alpha(f32::from(color.alpha()) / 255.0 * opacity);
            all.push(Painted {
                place,
                color,
                said,
                least,
            });
        }
    };
    if let Some(one) = item.downcast::<Rectangle>() {
        keep(one.as_pin_ref().background(), None, 0.0);
    } else if let Some(one) = item.downcast::<BasicBorderRectangle>() {
        keep(one.as_pin_ref().background(), None, 0.0);
    } else if let Some(one) = item.downcast::<BorderRectangle>() {
        keep(one.as_pin_ref().background(), None, 0.0);
    } else if let Some(one) = item.downcast::<SimpleText>() {
        let one = one.as_pin_ref();
        keep(one.color(), Some(one.text().to_string()), READABLE);
    } else if let Some(one) = item.downcast::<ComplexText>() {
        let one = one.as_pin_ref();
        keep(one.color(), Some(one.text().to_string()), READABLE);
    } else if let Some(one) = item.downcast::<ImageItem>() {
        keep(one.as_pin_ref().colorize(), Some("an icon".into()), SEEN);
    }
    let mut child = item.first_child();
    while let Some(one) = child {
        walk(&one, opacity, end, all);
        child = one.next_sibling();
    }
}

fn rgb(color: Color) -> u32 {
    color.as_argb_encoded() & 0x00FF_FFFF
}

fn over(ground: u32, color: Color) -> u32 {
    mix(rgb(color), ground, f32::from(color.alpha()) / 255.0)
}

fn unread(panel: &Panel) -> Vec<String> {
    unread_in(panel, "CardView")
}

fn unread_in(panel: &Panel, kind: &str) -> Vec<String> {
    let mut faint = unread_at(panel, kind, End::First);
    faint.extend(unread_at(panel, kind, End::Last));
    faint
}

fn place_of(element: &ElementHandle) -> LogicalRect {
    let (at, size) = (element.absolute_position(), element.size());
    LogicalRect::new(
        LogicalPoint::new(at.x, at.y),
        i_slint_core::lengths::LogicalSize::new(size.width, size.height),
    )
}

fn unread_at(panel: &Panel, kind: &str, end: End) -> Vec<String> {
    let inside: Vec<_> = ElementHandle::find_by_element_type_name(panel, kind)
        .map(|one| place_of(&one))
        .collect();
    assert!(!inside.is_empty(), "no {kind} is there");
    let mut all = Vec::new();
    let root = ItemRc::new_root(WindowInner::from_pub(panel.window()).component());
    walk(&root, 1.0, end, &mut all);
    let mut measured = 0;
    let mut faint = Vec::new();
    for (order, ink) in all.iter().enumerate() {
        let Some(said) = ink.said.as_ref().filter(|said| !said.trim().is_empty()) else {
            continue;
        };
        let middle = ink.place.center();
        for point in [LogicalPoint::new(ink.place.min_x() + 1.0, middle.y), middle] {
            let under = |one: &&Painted| one.said.is_none() && one.place.contains(point);
            let covered = all[order..].iter().filter(under).count() > 0;
            if covered || !inside.iter().any(|one| one.contains(point)) {
                continue;
            }
            measured += 1;
            let ground = all[..order]
                .iter()
                .filter(under)
                .fold(0, |ground, one| over(ground, one.color));
            let reads = contrast(over(ground, ink.color), ground);
            if reads < ink.least {
                faint.push(format!(
                    "«{said}» #{:06X} on #{ground:06X}: {reads:.1}",
                    rgb(ink.color)
                ));
            }
        }
    }
    assert!(measured > 3, "only {measured} inks were found");
    faint
}

fn cards() -> Vec<Card> {
    let plain = Card {
        id: 1,
        title: "Tipo".into(),
        age: "59 min".into(),
        aside_said: "Google Chrome".into(),
        squeezed: "Un texto cualquiera".into(),
        opened: "Un texto cualquiera".into(),
        line_one: "fn main()".into(),
        shape_keys: "id: 1".into(),
        link_domain: "example.test".into(),
        link_path: "/ruta".into(),
        headline: "informe".into(),
        folder_name: "informe".into(),
        folder_parent: "Documentos".into(),
        paint_said: "rgb(1, 2, 3)".into(),
        lead: "uno ".into(),
        hit: "dos".into(),
        tail: " tres".into(),
        shut_lines: 1,
        open_lines: 1,
        shut_px: 80.0,
        open_px: 200.0,
        can_open: true,
        ..Default::default()
    };
    let of = |kind: &str, face: &str| Card {
        kind: kind.into(),
        face: face.into(),
        ..plain.clone()
    };
    let mut all = vec![
        of("text", "words"),
        of("text", "found"),
        of("code", "block"),
        of("json", "keys"),
        of("link", "link"),
        of("color", "paint"),
        of("folder", "file"),
        of("audio", "media"),
    ];
    for family in ["sheets", "words", "slides", "pages", ""] {
        all.push(Card {
            papers_family: family.into(),
            papers_format: "PDF".into(),
            ..of("file", "file")
        });
    }
    for kind in ["folder", "file"] {
        all.push(Card {
            files_badge: "+3".into(),
            files_show: "Ver los 4".into(),
            files_count: 4,
            papers_family: "pages".into(),
            ..of(kind, "file")
        });
    }
    all.push(Card {
        name: "Factura".into(),
        tags: "#factura".into(),
        badge: "PRIVADO".into(),
        alert: "CADUCADO".into(),
        pinned: true,
        ..of("token", "block")
    });
    all
}

fn chosen(tone: Tone, light: bool, tokens: Tokens) -> cp_config::palette::Palette {
    let colors = Colors {
        light: tokens,
        dark: tokens,
    };
    cp_config::palette::palette(tone, Accent::Indigo, &colors, light, false)
}

fn looks() -> Vec<(&'static str, bool, Tokens)> {
    let none = Tokens::default();
    let highlight = |rgb| Tokens {
        highlight: Some(rgb),
        ..none
    };
    vec![
        ("light", true, none),
        ("dark", false, none),
        ("light with a dark highlight", true, highlight(0x1F3A5F)),
        ("dark with a light highlight", false, highlight(0xFFE08A)),
    ]
}

fn cards_of_ones_own() -> Vec<(&'static str, bool, Tokens)> {
    let card = |rgb| Tokens {
        card: Some(rgb),
        ..Tokens::default()
    };
    vec![
        ("light with a dark card", true, card(0x405060)),
        ("dark with a middling card", false, card(0x666666)),
        ("dark with a light card", false, card(0xFF8800)),
        ("light with the hardest card", true, card(0x667755)),
        ("dark with a pale card", false, card(0xF5E6C8)),
    ]
}

fn next_frame() {
    i_slint_backend_testing::mock_elapsed_time(Duration::from_millis(1));
}

fn settle() {
    i_slint_backend_testing::mock_elapsed_time(Duration::from_millis(600));
}

fn over_every_button(panel: &Panel, mut look: impl FnMut(&str)) {
    for kind in ["Action", "Fold", "KeyChip", "FilesPill", "ShowAll"] {
        let buttons: Vec<_> = ElementHandle::find_by_element_type_name(panel, kind).collect();
        for button in buttons {
            let (at, size) = (button.absolute_position(), button.size());
            let position =
                slint::LogicalPosition::new(at.x + size.width / 2.0, at.y + size.height / 2.0);
            panel
                .window()
                .dispatch_event(WindowEvent::PointerMoved { position });
            settle();
            look(kind);
        }
    }
}

#[test]
fn everything_on_the_chosen_card_reads_with_colours_of_the_other_lightness() {
    assert_reads(&looks(), &cards());
}

#[test]
fn the_text_on_a_tile_reads_with_a_card_of_ones_own() {
    let mut tiled = cards();
    tiled.retain(|card| card.face == "block" || card.face == "keys");
    assert_reads(&cards_of_ones_own(), &tiled);
}

#[test]
fn the_format_on_the_sheet_of_a_document_reads_with_a_card_of_ones_own() {
    let mut papers = cards();
    papers.retain(|card| !card.papers_format.is_empty());
    assert_reads(&cards_of_ones_own(), &papers);
}

fn assert_reads(looks: &[(&str, bool, Tokens)], cards: &[Card]) {
    i_slint_backend_testing::init_no_event_loop();
    let panel = Panel::new().expect("the panel builds");
    panel
        .window()
        .set_size(slint::LogicalSize::new(480.0, 620.0));
    panel.show().expect("the panel shows");
    let theme = panel.global::<crate::Theme>();
    let mut faint = std::collections::BTreeSet::new();
    for (tone, (name, light, tokens)) in Tone::ALL
        .into_iter()
        .flat_map(|tone| looks.iter().map(move |look| (tone, look)))
    {
        theme.set_light(*light);
        crate::dress::paint(&theme, &chosen(tone, *light, *tokens));
        for card in cards {
            let what = format!("{} {}", card.kind, card.face);
            let with_every_button = !card.files_badge.is_empty() || !card.alert.is_empty();
            panel.set_cards(Rc::new(VecModel::from(vec![card.clone()])).into());
            panel.set_current(0);
            for (view, listing, by_kind, opened) in [
                ("mixed", false, false, false),
                ("mixed, open", false, false, true),
                ("list", true, false, false),
                ("by kind", false, true, false),
                ("by kind, open", false, true, true),
            ] {
                theme.set_listing(listing);
                panel.set_plain_way(by_kind);
                panel.set_opened(opened);
                settle();
                let mut note = |on: &str| {
                    for one in unread(&panel) {
                        faint.insert(format!(
                            "{tone:?} {name}, {what}, {view}, pointer on {on}: {one}"
                        ));
                    }
                };
                note("nothing");
                if with_every_button {
                    over_every_button(&panel, &mut note);
                }
            }
        }
    }
    assert!(
        faint.is_empty(),
        "{}",
        faint.into_iter().collect::<Vec<_>>().join("\n")
    );
}

fn first_corner(item: &ItemRc) -> Option<f32> {
    if let Some(one) = item.downcast::<BasicBorderRectangle>() {
        return Some(one.as_pin_ref().border_radius().get());
    }
    let mut child = item.first_child();
    while let Some(one) = child {
        if let Some(corner) = first_corner(&one) {
            return Some(corner);
        }
        child = one.next_sibling();
    }
    None
}

#[test]
fn the_paste_as_card_has_the_corners_of_its_window() {
    i_slint_backend_testing::init_no_event_loop();
    let chooser = crate::Chooser::new().expect("the card builds");
    chooser.show().expect("the card shows");
    let root = ItemRc::new_root(WindowInner::from_pub(chooser.window()).component());
    let square = cfg!(target_os = "macos");
    assert_eq!(first_corner(&root), Some(if square { 0.0 } else { 14.0 }));
}

const DAY: &str = "Ayer";

fn three_days() -> Panel {
    i_slint_backend_testing::init_no_event_loop();
    let panel = Panel::new().expect("the panel builds");
    panel
        .window()
        .set_size(slint::LogicalSize::new(480.0, 620.0));
    let day = |id, said: &str| Card {
        id,
        kind: "text".into(),
        face: "words".into(),
        heads_group: true,
        group_said: said.into(),
        shut_lines: 1,
        open_lines: 1,
        shut_px: 80.0,
        open_px: 200.0,
        ..Default::default()
    };
    crate::dress::paint(
        &panel.global::<crate::Theme>(),
        &chosen(Tone::default(), false, Tokens::default()),
    );
    let all = vec![day(1, "Hoy"), day(2, DAY), day(3, "Antes")];
    panel.set_cards(Rc::new(VecModel::from(all)).into());
    panel.set_current(0);
    panel.show().expect("the panel shows");
    panel
}

fn painted_days(panel: &Panel) -> Vec<String> {
    settle();
    let root = ItemRc::new_root(WindowInner::from_pub(panel.window()).component());
    assert!(
        crate::composing::shows(&root, DAY),
        "a reader finds the day even under a sheet"
    );
    let mut all = Vec::new();
    walk(&root, 1.0, End::First, &mut all);
    let days = ["Hoy", DAY, "Antes"];
    all.into_iter()
        .filter_map(|one| one.said)
        .filter(|said| days.contains(&said.as_str()))
        .collect()
}

#[test]
fn in_glass_the_list_is_not_seen_through_the_card_that_covers_it() {
    let panel = three_days();
    panel.global::<crate::Theme>().set_glass(true);
    assert!(!painted_days(&panel).is_empty());
    panel.set_expanded(true);
    assert_eq!(painted_days(&panel), Vec::<String>::new());
    panel.set_expanded(false);
    assert!(!painted_days(&panel).is_empty());
}

fn texts_in_sight(item: &ItemRc, seen: LogicalRect, all: &mut Vec<(String, LogicalRect)>) {
    if !item.is_visible() {
        return;
    }
    let geometry = item.geometry();
    let place = LogicalRect::new(item.map_to_window(geometry.origin), geometry.size);
    let clips = item
        .downcast::<Clip>()
        .is_some_and(|one| one.as_pin_ref().clip());
    let left = place.intersection(&seen);
    let said = item
        .downcast::<SimpleText>()
        .map(|one| one.as_pin_ref().text())
        .or_else(|| {
            item.downcast::<ComplexText>()
                .map(|one| one.as_pin_ref().text())
        });
    if let (Some(said), Some(left)) = (said.filter(|said| !said.is_empty()), left) {
        all.push((said.to_string(), left));
    }
    let seen = if clips {
        left.unwrap_or_default()
    } else {
        seen
    };
    let mut child = item.first_child();
    while let Some(one) = child {
        texts_in_sight(&one, seen, all);
        child = one.next_sibling();
    }
}

fn read_within(panel: &Panel, band: LogicalRect) -> Vec<String> {
    settle();
    let root = ItemRc::new_root(WindowInner::from_pub(panel.window()).component());
    let mut all = Vec::new();
    texts_in_sight(&root, band, &mut all);
    all.into_iter().map(|(said, _)| said).collect()
}

#[test]
fn in_glass_nothing_of_the_list_is_seen_behind_the_fixed_day() {
    let panel = three_days();
    let cards: Vec<Card> = (1..12)
        .map(|id| Card {
            id,
            kind: "text".into(),
            face: "words".into(),
            title: "Texto".into(),
            squeezed: "words".into(),
            age: "5 min".into(),
            shut_lines: 1,
            shut_px: 80.0,
            open_px: 200.0,
            ..Default::default()
        })
        .collect();
    panel.set_cards(Rc::new(VecModel::from(cards)).into());
    panel.on_heading_at(|scroll| if scroll > 0.0 { DAY.into() } else { "".into() });
    panel.on_heading_push(|_| 0.0);
    panel.global::<crate::Theme>().set_glass(true);
    settle();
    let band = LogicalRect::new(
        LogicalPoint::new(0.0, panel.get_list_top() + 1.0),
        i_slint_core::lengths::LogicalSize::new(480.0, 28.0),
    );
    for scroll in [-15.0, -40.0, -95.0] {
        panel.set_scroll_y(scroll);
        assert_eq!(read_within(&panel, band), [DAY], "{scroll}");
    }
}

#[test]
fn in_glass_nothing_is_seen_through_the_buttons_of_the_chosen_card() {
    let panel = three_days();
    let card = Card {
        id: 1,
        kind: "text".into(),
        face: "words".into(),
        title: "Texto".into(),
        squeezed: "words that go on and on until the very end of the line and beyond".into(),
        name: "a name long enough to reach the buttons of its card".into(),
        tags: "#invoices #clients".into(),
        age: "5 min".into(),
        shut_lines: 1,
        shut_px: 80.0,
        open_px: 200.0,
        ..Default::default()
    };
    panel.set_cards(Rc::new(VecModel::from(vec![card])).into());
    panel.set_current(0);
    let theme = panel.global::<crate::Theme>();
    theme.set_glass(true);
    for (listing, plain) in [(false, false), (true, false), (false, true)] {
        theme.set_listing(listing);
        panel.set_plain_way(plain);
        settle();
        let buttons = ElementHandle::find_by_element_type_name(&panel, "HeadActions")
            .next()
            .expect("the chosen card has its buttons");
        assert_eq!(
            read_within(&panel, place_of(&buttons)),
            Vec::<String>::new(),
            "in lines: {listing}, plain: {plain}"
        );
    }
}

#[test]
fn only_the_day_right_under_a_sheet_goes_and_it_is_back_when_the_sheet_closes() {
    let panel = three_days();
    let every = ["Hoy", DAY, "Antes"];
    for day in every {
        assert!(painted_days(&panel).iter().any(|one| one == day), "{day}");
    }
    let hides = |day: &str, what: &str| {
        let left = painted_days(&panel);
        for one in every {
            assert_eq!(left.iter().any(|said| said == one), one != day, "{what}");
        }
    };
    panel.set_tags_open(true);
    hides(DAY, "the tags of the first card");
    panel.set_tags_open(false);
    hides("", "the tags closed");
    panel.set_sheet_open(true);
    hides(DAY, "the ways to paste the first card");
    panel.set_sheet_open(false);
    hides("", "the ways closed");
    panel.set_current(1);
    panel.set_sheet_open(true);
    hides("Antes", "the ways to paste the second card");
    panel.set_sheet_narrow(true);
    hides("", "a narrow sheet hangs from the chips");
}

fn chips() -> Vec<Chip> {
    let chip = |key: &str, label: &str| Chip {
        key: key.into(),
        label: label.into(),
        count: "12".into(),
        ..Default::default()
    };
    vec![
        Chip {
            selected: true,
            ..chip("text", "Texto")
        },
        chip("code", "Código"),
        chip("link", "Enlace"),
        Chip {
            own: true,
            first_own: true,
            ..chip("#factura", "Factura")
        },
    ]
}

#[test]
fn the_filters_read_chosen_resting_and_under_the_pointer() {
    let panel = three_days();
    panel.set_chips(Rc::new(VecModel::from(chips())).into());
    let theme = panel.global::<crate::Theme>();
    let mut faint = std::collections::BTreeSet::new();
    for (tone, (name, light, tokens)) in Tone::ALL
        .into_iter()
        .flat_map(|tone| looks().into_iter().map(move |look| (tone, look)))
    {
        theme.set_light(light);
        crate::dress::paint(&theme, &chosen(tone, light, tokens));
        settle();
        let pills: Vec<_> = ElementHandle::find_by_element_type_name(&panel, "Pill").collect();
        assert_eq!(pills.len(), chips().len());
        let mut note = |on: usize| {
            for one in unread_in(&panel, "Pill") {
                faint.insert(format!("{tone:?} {name}, pointer on {on}: {one}"));
            }
        };
        for (at, pill) in pills.iter().enumerate() {
            let position = middle_of(place_of(pill));
            panel
                .window()
                .dispatch_event(WindowEvent::PointerMoved { position });
            settle();
            note(at);
        }
    }
    assert!(
        faint.is_empty(),
        "{}",
        faint.into_iter().collect::<Vec<_>>().join("\n")
    );
}

#[test]
fn in_glass_the_filters_that_do_not_fit_fade_out_with_nothing_painted_over_them() {
    let panel = three_days();
    let many = chips().into_iter().cycle().take(12).collect::<Vec<_>>();
    panel.set_chips(Rc::new(VecModel::from(many)).into());
    let covers = |panel: &Panel| {
        settle();
        let root = ItemRc::new_root(WindowInner::from_pub(panel.window()).component());
        let pills: Vec<_> = ElementHandle::find_by_element_type_name(panel, "Pill").collect();
        let row = place_of(&pills[0]);
        let mut all = Vec::new();
        walk(&root, 1.0, End::Last, &mut all);
        let covers = all
            .iter()
            .filter(|one| one.place.size.width == 20.0 && one.place.min_y() == row.min_y())
            .count();
        let seen: Vec<_> = pills.iter().map(|pill| pill.computed_opacity()).collect();
        (covers, seen)
    };
    let (covered, seen) = covers(&panel);
    assert_eq!(covered, 1);
    assert!(seen.iter().all(|one| *one == 1.0), "{seen:?}");
    panel.global::<crate::Theme>().set_glass(true);
    let (covered, seen) = covers(&panel);
    assert_eq!(covered, 0);
    assert_eq!(seen[0], 1.0, "{seen:?}");
    assert!(
        seen.iter().any(|one| *one > 0.0 && *one < 1.0),
        "the one cut by the end is faint: {seen:?}"
    );
}

fn middle_of(place: LogicalRect) -> slint::LogicalPosition {
    let middle = place.center();
    slint::LogicalPosition::new(middle.x, middle.y)
}

fn painted(panel: &Panel) -> Vec<Painted> {
    let root = ItemRc::new_root(WindowInner::from_pub(panel.window()).component());
    let mut all = Vec::new();
    walk(&root, 1.0, End::First, &mut all);
    all
}

fn wear(panel: &Panel, tone: Tone, light: bool, contrast: bool, tokens: Tokens) {
    let colors = Colors {
        light: tokens,
        dark: tokens,
    };
    let worn = cp_config::palette::palette(tone, Accent::Indigo, &colors, light, contrast);
    let theme = panel.global::<crate::Theme>();
    theme.set_light(light);
    theme.set_contrast(contrast);
    crate::dress::paint(&theme, &worn);
}

fn selected_cards(panel: &Panel) -> Vec<bool> {
    ElementHandle::find_by_element_type_name(panel, "CardView")
        .map(|card| card.accessible_item_selected() == Some(true))
        .collect()
}

#[test]
fn the_mark_moves_to_another_card_without_waiting_for_its_animation() {
    let panel = three_days();
    for contrast in [false, true] {
        wear(&panel, Tone::Violet, false, contrast, Tokens::default());
        panel.set_current(0);
        settle();
        assert_eq!(selected_cards(&panel), [true, false, false]);
        panel.set_current(1);
        assert_eq!(panel.get_current(), 1);
        assert_eq!(selected_cards(&panel), [false, true, false], "{contrast}");
    }
}

fn borders_of(item: &ItemRc, place: LogicalRect, all: &mut Vec<f32>) {
    let geometry = item.geometry();
    let here = LogicalRect::new(item.map_to_window(geometry.origin), geometry.size);
    if here == place {
        if let Some(one) = item.downcast::<BasicBorderRectangle>() {
            all.push(one.as_pin_ref().border_width().get());
        } else if let Some(one) = item.downcast::<BorderRectangle>() {
            all.push(one.as_pin_ref().border_width().get());
        }
    }
    let mut child = item.first_child();
    while let Some(one) = child {
        borders_of(&one, place, all);
        child = one.next_sibling();
    }
}

fn edges_of_the_cards(panel: &Panel) -> Vec<f32> {
    let root = ItemRc::new_root(WindowInner::from_pub(panel.window()).component());
    ElementHandle::find_by_element_type_name(panel, "CardView")
        .flat_map(|card| {
            let mut all = Vec::new();
            borders_of(&root, place_of(&card), &mut all);
            assert!(!all.is_empty(), "the card is not painted");
            all
        })
        .collect()
}

#[test]
fn only_the_chosen_card_has_an_edge_unless_contrast_or_ones_own_edge_asks_for_all() {
    let panel = three_days();
    let edged = Tokens {
        border: Some(0x654321),
        ..Tokens::default()
    };
    for tone in Tone::ALL {
        for light in [true, false] {
            for (contrast, tokens, width) in [
                (false, Tokens::default(), 0.0),
                (false, edged, 1.0),
                (true, Tokens::default(), 1.0),
            ] {
                wear(&panel, tone, light, contrast, tokens);
                settle();
                let edges = edges_of_the_cards(&panel);
                assert_eq!(edges[0], 1.0, "the chosen one wears its ring");
                assert!(
                    edges[1..].iter().all(|one| *one == width),
                    "{tone:?} {light} {contrast}: {edges:?}"
                );
            }
        }
    }
}

const WAY: &str = "Texto plano";

fn with_ways_to_paste() -> (Panel, Rc<RefCell<Vec<String>>>) {
    let panel = three_days();
    let row = |key: &str, label: &str| FormRow {
        key: key.into(),
        label: label.into(),
        preview: "abc".into(),
    };
    let rows = vec![row("plain", WAY), row("upper", "Mayúsculas")];
    panel.set_sheet_rows(Rc::new(VecModel::from(rows)).into());
    let chosen = Rc::new(RefCell::new(Vec::new()));
    let seen = chosen.clone();
    panel.on_sheet_chosen(move |key| seen.borrow_mut().push(key.to_string()));
    (panel, chosen)
}

fn way_place(panel: &Panel) -> Option<LogicalRect> {
    painted(panel)
        .into_iter()
        .find(|one| one.said.as_deref() == Some(WAY))
        .map(|one| one.place)
}

fn click_the_way(panel: &Panel) {
    let position = middle_of(way_place(panel).expect("the way is painted"));
    let window = panel.window();
    window.dispatch_event(WindowEvent::PointerMoved { position });
    window.dispatch_event(WindowEvent::PointerPressed {
        position,
        button: PointerEventButton::Left,
    });
    window.dispatch_event(WindowEvent::PointerReleased {
        position,
        button: PointerEventButton::Left,
    });
}

#[test]
fn a_sheet_that_is_leaving_is_still_seen_and_no_longer_takes_a_click() {
    let (panel, chosen) = with_ways_to_paste();
    panel.set_sheet_open(true);
    settle();
    click_the_way(&panel);
    assert_eq!(*chosen.borrow(), ["plain"], "an open sheet takes the click");
    panel.set_sheet_open(false);
    assert!(way_place(&panel).is_some());
    i_slint_backend_testing::mock_elapsed_time(Duration::from_millis(50));
    click_the_way(&panel);
    assert_eq!(*chosen.borrow(), ["plain"]);
    settle();
    assert!(way_place(&panel).is_none(), "the sheet is gone");
}

fn veils(panel: &Panel) -> usize {
    let ground = rgb(panel.global::<crate::Theme>().get_panel());
    painted(panel)
        .into_iter()
        .filter(|one| {
            one.said.is_none()
                && rgb(one.color) == ground
                && (140..=155).contains(&one.color.alpha())
        })
        .count()
}

fn motions(theme: &crate::Theme<'_>) -> [i64; 9] {
    [
        theme.get_appear(),
        theme.get_rise(),
        theme.get_light_up(),
        theme.get_warm_up(),
        theme.get_icons(),
        theme.get_sheet_in(),
        theme.get_sheet_rise(),
        theme.get_sheet_out(),
        theme.get_dim(),
    ]
}

#[test]
fn a_sheet_veils_the_other_cards_and_moves_in_its_own_time() {
    let (panel, _) = with_ways_to_paste();
    wear(&panel, Tone::Violet, false, false, Tokens::default());
    assert_eq!(
        motions(&panel.global::<crate::Theme>()),
        [140, 140, 70, 110, 110, 140, 200, 110, 150]
    );
    settle();
    assert_eq!(veils(&panel), 0);
    panel.set_sheet_open(true);
    settle();
    assert!(veils(&panel) > 0);
    panel.set_sheet_open(false);
    settle();
    assert_eq!(veils(&panel), 0);
}

#[test]
fn a_held_arrow_marks_without_moving_and_a_single_step_moves_again() {
    let (panel, _) = with_ways_to_paste();
    wear(&panel, Tone::Violet, false, false, Tokens::default());
    let theme = panel.global::<crate::Theme>();
    let step = |to: i32, after: u64| {
        i_slint_backend_testing::mock_elapsed_time(Duration::from_millis(after));
        panel.set_current(to);
        next_frame();
        [theme.get_light_up(), theme.get_let_go(), theme.get_icons()]
    };
    let moves = [70, 110, 110];
    assert_eq!(step(1, 1_000), moves);
    assert_eq!(step(0, 33), [0; 3]);
    assert_eq!(step(1, 33), [0; 3]);
    settle();
    assert_eq!(step(0, 1_000), moves);
}

#[test]
fn with_contrast_nothing_moves_and_no_veil_is_drawn() {
    let (panel, _) = with_ways_to_paste();
    wear(&panel, Tone::Violet, false, true, Tokens::default());
    let still = motions(&panel.global::<crate::Theme>());
    assert_eq!(still[1..], [0; 8], "only the panel still fades in");
    settle();
    panel.set_sheet_open(true);
    next_frame();
    let at_once = way_place(&panel).expect("the sheet is there at once");
    assert_eq!(veils(&panel), 0);
    settle();
    assert_eq!(veils(&panel), 0);
    assert_eq!(
        way_place(&panel),
        Some(at_once),
        "and it is already in its place"
    );
    panel.set_sheet_open(false);
    next_frame();
    assert!(way_place(&panel).is_none(), "the sheet is gone at once");
}

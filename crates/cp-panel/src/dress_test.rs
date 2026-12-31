use super::*;
use slint::ComponentHandle;

fn in_glass() -> crate::kept::Kept {
    let config = cp_config::Config {
        finish: Finish::Glass,
        theme: cp_config::Theme::Dark,
        ..cp_config::Config::default()
    };
    crate::kept::resolve(Some(&config), &cp_config::look::choices_here())
}

fn a_panel() -> crate::Panel {
    thread_local! {
        static READY: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    }
    if !READY.replace(true) {
        i_slint_backend_testing::init_no_event_loop();
    }
    crate::Panel::new().expect("the panel builds")
}

#[test]
fn a_panel_in_glass_lets_the_material_through_and_draws_its_edge_only_on_a_mac() {
    let panel = a_panel();
    let theme = panel.global::<crate::Theme>();
    dress_in(&theme, in_glass(), Finish::Glass);
    assert!(theme.get_glass());
    for surface in [
        theme.get_panel(),
        theme.get_card(),
        theme.get_field(),
        theme.get_selected(),
    ] {
        assert!(surface.alpha() < 255, "{surface:?}");
    }
    assert_eq!(theme.get_card_solid().alpha(), 255);
    assert_eq!(theme.get_selected_solid().alpha(), 255);
    let mac = cfg!(target_os = "macos");
    assert_eq!(theme.get_window_edge().alpha() > 0, mac);
    assert_eq!(theme.get_radius_panel(), if mac { 14.0 } else { 0.0 });
    assert!(!light_behind(&theme));
}

#[test]
fn the_windows_beside_the_panel_stay_solid_whatever_the_finish() {
    let panel = a_panel();
    let theme = panel.global::<crate::Theme>();
    dress_in(&theme, in_glass(), Finish::Glass);
    dress(panel.global::<crate::Theme>(), in_glass());
    assert!(!theme.get_glass());
    for surface in [
        theme.get_panel(),
        theme.get_card(),
        theme.get_selected(),
        theme.get_menu(),
    ] {
        assert_eq!(surface.alpha(), 255, "{surface:?}");
    }
}

#[test]
fn high_contrast_leaves_the_panel_solid() {
    let panel = a_panel();
    let mut kept = in_glass();
    kept.look.contrast = true;
    dress_the_panel(panel.global::<crate::Theme>(), kept);
    assert!(!panel.global::<crate::Theme>().get_glass());
}

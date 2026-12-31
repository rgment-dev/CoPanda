use super::*;

#[test]
fn acrylic_begins_with_the_second_version_of_windows_11() {
    assert!(!has_acrylic(None));
    assert!(!has_acrylic(Some(19_045)));
    assert!(!has_acrylic(Some(22_000)));
    assert!(has_acrylic(Some(22_621)));
    assert!(has_acrylic(Some(26_100)));
}

#[test]
fn the_basic_driver_of_windows_is_not_a_graphics_card() {
    let software = DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32;
    assert!(is_a_card(0x10DE, 0x2684, 0));
    assert!(!is_a_card(0x1414, 0x008C, 0));
    assert!(!is_a_card(0x1414, 0x008C, software));
    assert!(!is_a_card(0x10DE, 0x2684, software));
}

#[test]
fn a_window_that_does_not_exist_is_refused_not_crashed_on() {
    for window in [0, 0x7fff_ffff] {
        assert!(!wear_acrylic(window, true));
        assert!(!take_off_acrylic(window, false));
        assert!(!cloak(window, true));
    }
}

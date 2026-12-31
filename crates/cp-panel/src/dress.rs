use cp_config::finish::{Coat, Coats, Finish, coated};
use cp_config::palette::{Inks, Palette, palette};

pub fn dress(theme: crate::Theme<'_>, kept: crate::kept::Kept) {
    dress_in(&theme, kept, Finish::Solid);
}

pub fn dress_the_panel(theme: crate::Theme<'_>, kept: crate::kept::Kept) {
    let look = &kept.look;
    let finish = look
        .finish
        .worn(crate::here::system_wears_glass(), look.contrast);
    dress_in(&theme, kept, finish);
}

pub fn light_behind(theme: &crate::Theme<'_>) -> bool {
    if theme.get_glass() {
        cp_config::look::reads_light(theme.get_panel().as_argb_encoded() & 0x00FF_FFFF)
    } else {
        theme.get_light()
    }
}

fn dress_in(theme: &crate::Theme<'_>, kept: crate::kept::Kept, finish: Finish) {
    crate::pictures::hold_at_most(kept.thumbs.held_bytes());
    let light = kept.light(crate::here::system_is_light());
    let look = kept.look;
    theme.set_light(light);
    theme.set_contrast(look.contrast);
    let worn = palette(look.tone, look.accent, &look.colors, light, look.contrast);
    let (worn, coats) = coated(&worn, finish);
    theme.set_glass(finish == Finish::Glass);
    lay(theme, &worn, &coats);
    theme.set_font(crate::cut::worn(&look.font));
    theme.set_mono_font(look.mono.as_str().into());
    theme.set_zoom(look.size.zoom());
    theme.set_listing(look.density.lists());
    let (width, height) = look.panel_size.wanted();
    theme.set_wanted_width(width);
    theme.set_wanted_height(height.unwrap_or(0.0));
}

#[cfg(test)]
pub fn paint(theme: &crate::Theme<'_>, worn: &Palette) {
    lay(theme, worn, &Coats::solid(worn));
}

fn lay(theme: &crate::Theme<'_>, worn: &Palette, coats: &Coats) {
    theme.set_light_ground(worn.light_ground);
    theme.set_own_ground(worn.own_ground);
    theme.set_own_card(worn.own_card);
    theme.set_on_panel(said(&worn.on_panel));
    theme.set_on_card(said(&worn.on_card));
    theme.set_on_lit(said(&worn.on_lit));
    theme.set_panel(through(coats.panel));
    theme.set_panel_border(opaque(worn.panel_border));
    theme.set_footer(through(coats.footer));
    theme.set_card(through(coats.card));
    theme.set_card_solid(opaque(worn.card));
    theme.set_field(through(coats.field));
    theme.set_card_edge(opaque(worn.card_edge));
    theme.set_row_hover(through(coats.hover));
    theme.set_field_border(opaque(worn.field_border));
    theme.set_tile(opaque(worn.tile));
    theme.set_grip(opaque(worn.grip));
    theme.set_placeholder(opaque(worn.placeholder));
    theme.set_menu(through(coats.menu));
    theme.set_sheen(through(coats.sheen));
    theme.set_menu_edge(opaque(worn.menu_edge));
    theme.set_menu_accent(opaque(worn.menu_accent));
    theme.set_lit_edge(opaque(worn.lit_edge));
    theme.set_lit_mark(opaque(worn.lit_mark));
    theme.set_outlined(worn.outlined);
    theme.set_focused_edge(opaque(worn.focused_edge));
    theme.set_on_accent(opaque(worn.on_accent));
    theme.set_accent(opaque(worn.accent));
    theme.set_selected(through(coats.selected));
    theme.set_selected_solid(opaque(coats.selected_solid));
    theme.set_selected_edge(opaque(worn.selected_edge));
}

fn said(inks: &Inks) -> crate::Inks {
    let [
        text,
        code,
        json,
        link,
        email,
        phone,
        paint,
        plain,
        token,
        image,
        file,
        folder,
        audio,
        video,
    ] = inks.hues.map(opaque);
    crate::Inks {
        body: opaque(inks.body),
        muted: opaque(inks.muted),
        accent: opaque(inks.accent),
        danger: opaque(inks.danger),
        text,
        code,
        json,
        link,
        email,
        phone,
        paint,
        plain,
        token,
        image,
        file,
        folder,
        audio,
        video,
    }
}

fn through(coat: Coat) -> slint::Color {
    slint::Color::from_argb_encoded(coat.argb())
}

fn opaque(rgb: u32) -> slint::Color {
    slint::Color::from_argb_encoded(0xFF00_0000 | rgb)
}

#[cfg(test)]
#[path = "dress_test.rs"]
mod tests;

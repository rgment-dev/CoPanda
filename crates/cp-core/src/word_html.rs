use super::page::{DEEPEST_LEVEL, MOST_TABLES_DEEP, Mark, Page, Paper, Raised, Shape, Style};
use super::page::{first_number, legible};
use super::{PEEKED, Reading};
use crate::markdown::{Piece, Pieces, attribute, collapsed, decode_entities, opens_a_tag};
use std::collections::HashMap;

#[path = "word_css.rs"]
mod css;

use css::{Patch, Sheet, White};

const MOST_DEEP: usize = 128;

const LONGEST_MARKER: usize = 32;

const FRAGMENT_STARTS: &str = "<!--StartFragment-->";

const NEVER_CLOSED: [&str; 19] = [
    "area", "base", "body", "col", "colgroup", "embed", "frame", "html", "input", "link", "meta",
    "param", "source", "tbody", "tfoot", "thead", "track", "wbr", "br",
];

const RAW_TEXT: [&str; 8] = [
    "script", "style", "title", "iframe", "noembed", "noframes", "textarea", "xmp",
];

const HIDDEN: [&str; 13] = [
    "annotation",
    "applet",
    "audio",
    "canvas",
    "datalist",
    "head",
    "noscript",
    "object",
    "select",
    "svg",
    "template",
    "video",
    "xml",
];

const BLOCKS: [&str; 39] = [
    "address",
    "article",
    "aside",
    "blockquote",
    "caption",
    "center",
    "dd",
    "details",
    "dialog",
    "div",
    "dl",
    "dt",
    "fieldset",
    "figcaption",
    "figure",
    "footer",
    "form",
    "h1",
    "h2",
    "h3",
    "h4",
    "h5",
    "h6",
    "header",
    "legend",
    "li",
    "main",
    "menu",
    "nav",
    "ol",
    "p",
    "pre",
    "section",
    "summary",
    "table",
    "td",
    "th",
    "tr",
    "ul",
];

const FONT_SIZES: [u16; 7] = [15, 20, 24, 27, 36, 48, 72];

pub fn read(html: &str, reading: Reading) -> Page {
    let html = match html.find('<') {
        Some(at) if html.starts_with("Version:") => &html[at..],
        _ => html,
    };
    let starts = up_to(html, PEEKED).find(FRAGMENT_STARTS);
    let html = match reading {
        Reading::Whole => html,
        Reading::UntilFormatted => up_to(html, starts.unwrap_or(0) + PEEKED).trim_end_matches('<'),
    };
    let mut reader = Reader {
        outside: starts.is_some(),
        ..Reader::default()
    };
    let mut pieces = Pieces::of(html);
    while let Some(piece) = pieces.next() {
        match piece {
            Piece::Tag("!--StartFragment--") => reader.outside = false,
            Piece::Tag("!--EndFragment--") if starts.is_some() && !reader.outside => break,
            Piece::Tag(raw) => reader.tag(raw, &mut pieces),
            Piece::Text(text) if opens_a_tag(text).is_some() => break,
            Piece::Text(text) => reader.text(&decode_entities(text)),
        }
        if reading == Reading::UntilFormatted && reader.paper.is_formatted() {
            break;
        }
    }
    reader.finish()
}

fn up_to(html: &str, most: usize) -> &str {
    &html[..html.floor_char_boundary(most)]
}

#[derive(Clone, Copy, Default)]
struct Look {
    style: Style,
    white: White,
    hidden: bool,
    heading: Option<u8>,
    level: Option<u8>,
    listed_by_word: Option<(u32, u8)>,
    is_marker: bool,
    unmarked: bool,
    quoted: u8,
    spaced: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Role {
    Inline,
    Block,
    List,
    Item,
    Table,
    Row,
    Cell,
}

struct Element {
    name: String,
    role: Role,
    look: Look,
}

struct List {
    ordered: bool,
    start: u32,
    number: Option<usize>,
}

#[derive(Default)]
struct Reader {
    paper: Paper,
    sheet: Sheet,
    open: Vec<Element>,
    lists: Vec<List>,
    pending: Option<Mark>,
    marker: String,
    numbers_of_word: HashMap<u32, usize>,
    outside: bool,
    after_pre: bool,
}

impl Reader {
    fn look(&self) -> Look {
        self.open.last().map(|one| one.look).unwrap_or_default()
    }

    fn is_unseen(&self) -> bool {
        self.outside || self.look().hidden
    }

    fn text(&mut self, text: &str) {
        let look = self.look();
        if self.is_unseen() {
            return;
        }
        if look.is_marker {
            let room = LONGEST_MARKER.saturating_sub(self.marker.len());
            self.marker.push_str(up_to(text, room));
            return;
        }
        let after_pre = std::mem::take(&mut self.after_pre);
        match look.white {
            White::Collapsed => self.words(&collapsed(text), &look.style),
            White::Lines => {
                for (at, line) in text.split('\n').enumerate() {
                    if at > 0 {
                        self.paper.write("\n", &look.style);
                    }
                    self.words(&collapsed(line), &look.style);
                }
            }
            White::Kept => {
                let text = text.replace("\r\n", "\n").replace('\r', "\n");
                let kept = match after_pre {
                    true => text.strip_prefix('\n').unwrap_or(&text),
                    false => &text,
                };
                if !self.is_between_blocks(kept) {
                    self.paper.write(kept, &look.style);
                }
            }
        }
    }

    fn words(&mut self, words: &str, style: &Style) {
        let words = match self.paper.last_char() {
            None | Some(' ' | '\n') => words.trim_start_matches(' '),
            _ => words,
        };
        self.paper.write(words, style);
    }

    fn is_between_blocks(&self, text: &str) -> bool {
        self.paper.is_line_empty()
            && text.contains('\n')
            && text.trim().is_empty()
            && self
                .open
                .last()
                .is_none_or(|one| one.role != Role::Inline && one.name != "pre")
    }

    fn tag<'a>(&mut self, raw: &'a str, pieces: &mut Pieces<'a>) {
        if raw.starts_with(['!', '?']) {
            return;
        }
        let closing = raw.starts_with('/');
        let body = raw.trim_start_matches('/').trim();
        let name = body
            .split(|c: char| c.is_whitespace() || c == '/')
            .next()
            .unwrap_or_default()
            .to_ascii_lowercase();
        if closing {
            self.close(&name);
        } else if RAW_TEXT.contains(&name.as_str()) {
            let inside = pieces.skip_to_closing(&name);
            if name == "style" {
                self.sheet.learn(inside);
            }
        } else if !(raw.ends_with('/') && (name.contains(':') || name == "svg")) {
            self.start(&name, body.trim_end_matches('/'));
        }
    }

    fn start(&mut self, name: &str, body: &str) {
        match name {
            "br" if !self.is_unseen() => {
                let swapped = attribute(body, "class")
                    .is_some_and(|class| class.contains("interchange-newline"));
                if !swapped {
                    self.paper.write("\n", &self.look().style);
                }
            }
            "hr" => self.end_line(),
            "img" => {
                let alt = attribute(body, "alt").unwrap_or_default();
                self.text(alt.trim());
            }
            "body" => self.close("head"),
            _ if NEVER_CLOSED.contains(&name) => {}
            _ => self.open(name, body),
        }
    }

    fn open(&mut self, name: &str, body: &str) {
        let is_block = BLOCKS.contains(&name);
        match name {
            "li" | "tr" | "a" => self.close(name),
            "p" => self.close_the_paragraph_around(),
            "td" | "th" => {
                self.close("td");
                self.close("th");
            }
            _ => {}
        }
        if is_block {
            self.end_line();
        }
        match name {
            "tr" if self.table().is_none() => self.open("table", ""),
            "td" | "th" if !self.is_in_a_row() => self.open("tr", ""),
            _ => {}
        }
        if self.open.len() >= MOST_DEEP {
            return;
        }
        let look = self.look_of(name, body, is_block);
        let role = self.role_of(name, body, is_block, &look);
        self.open.push(Element {
            name: name.to_owned(),
            role,
            look,
        });
    }

    fn table(&self) -> Option<Role> {
        self.open
            .iter()
            .rfind(|one| one.name == "table")
            .map(|one| one.role)
    }

    fn is_in_a_row(&self) -> bool {
        self.open
            .iter()
            .rfind(|one| one.name == "tr" || one.name == "table")
            .is_some_and(|one| one.name == "tr")
    }

    fn role_of(&mut self, name: &str, body: &str, is_block: bool, look: &Look) -> Role {
        let in_table = self.table() == Some(Role::Table);
        match name {
            "table" if self.paper.tables_deep() < MOST_TABLES_DEEP => {
                self.paper.open_table();
                Role::Table
            }
            "tr" if in_table => {
                self.paper.open_row();
                Role::Row
            }
            "td" | "th" if in_table => {
                let spans = |side: &str| {
                    attribute(body, side)
                        .and_then(|said| said.trim().parse().ok())
                        .unwrap_or(1)
                };
                self.paper.open_cell(spans("colspan"), spans("rowspan"));
                Role::Cell
            }
            "ul" | "ol" => {
                self.lists.push(List {
                    ordered: name == "ol",
                    start: attribute(body, "start")
                        .and_then(|said| said.trim().parse().ok())
                        .unwrap_or(1),
                    number: None,
                });
                Role::List
            }
            "li" => {
                self.pending = Some(self.mark_of(look));
                Role::Item
            }
            "pre" => {
                self.after_pre = true;
                Role::Block
            }
            _ if is_block => Role::Block,
            _ => Role::Inline,
        }
    }

    fn mark_of(&mut self, look: &Look) -> Mark {
        match self.lists.last_mut() {
            _ if look.unmarked => Mark::Continued,
            Some(list) if list.ordered => Mark::Number(*list.number.get_or_insert_with(|| {
                self.paper
                    .number_from(look.level.unwrap_or_default(), list.start)
            })),
            _ => Mark::Bullet,
        }
    }

    fn look_of(&mut self, name: &str, body: &str, is_block: bool) -> Look {
        let parent = self.look();
        let mut look = parent;
        if is_block {
            look.spaced = false;
            look.listed_by_word = None;
        }
        look.hidden |= HIDDEN.contains(&name);
        match name {
            "b" | "strong" => look.style.bold = true,
            "i" | "em" | "cite" | "var" | "dfn" => look.style.italic = true,
            "u" | "ins" => look.style.underline = true,
            "s" | "strike" | "del" => look.style.strike = true,
            "sub" => look.style.raised = Raised::Below,
            "sup" => look.style.raised = Raised::Above,
            "code" | "kbd" | "samp" | "tt" => look.style.mono = true,
            "p" => look.spaced = true,
            "pre" => {
                look.spaced = true;
                look.style.mono = true;
                look.white = White::Kept;
            }
            "blockquote" => look.quoted = parent.quoted.saturating_add(1).min(DEEPEST_LEVEL),
            "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => {
                look.heading = name[1..].parse().ok();
                look.spaced = true;
                look.style.bold = true;
                look.style.half_points = None;
            }
            "ul" | "ol" => look.unmarked = false,
            "li" => {
                let level = self.lists.len().saturating_sub(1);
                look.level = Some(level.min(usize::from(DEEPEST_LEVEL)) as u8);
            }
            "td" | "th" => {
                look.level = None;
                look.heading = None;
                look.quoted = 0;
                look.style.bold |= name == "th";
            }
            "a" => {
                if let Some(href) = attribute(body, "href") {
                    look.style.link = self.paper.link_to(&href);
                }
            }
            "font" => {
                let color = attribute(body, "color").and_then(|said| css::color_of(&said));
                if let Some(color) = color {
                    look.style.color = color.and_then(legible);
                }
                let size = attribute(body, "size")
                    .and_then(|said| said.trim().parse::<usize>().ok())
                    .and_then(|size| FONT_SIZES.get(size.saturating_sub(1)));
                look.style.half_points = size.copied().or(look.style.half_points);
            }
            _ => {}
        }
        let class = attribute(body, "class").unwrap_or_default();
        self.sheet
            .patches_for(name, &class)
            .chain(attribute(body, "style").map(|style| Patch::of(&style)))
            .for_each(|patch| dress(&mut look, &parent, &patch, is_block));
        if name == "li" {
            look.listed_by_word = None;
        }
        look
    }

    fn close(&mut self, name: &str) {
        let is_heading = |name: &str| matches!(name.as_bytes(), [b'h', b'1'..=b'6']);
        let stops: &[&str] = match name {
            "table" => &[],
            "tr" | "td" | "th" => &["table"],
            "li" => &["ul", "ol", "td", "th", "table"],
            _ => &["td", "th", "table"],
        };
        let at = self
            .open
            .iter()
            .enumerate()
            .rev()
            .find_map(|(at, one)| {
                if one.name == name || (is_heading(name) && is_heading(&one.name)) {
                    Some(Some(at))
                } else {
                    stops.contains(&one.name.as_str()).then_some(None)
                }
            })
            .flatten();
        if let Some(at) = at {
            while self.open.len() > at {
                self.close_last();
            }
        }
    }

    fn close_the_paragraph_around(&mut self) {
        let around = self.open.iter().rposition(|one| one.role != Role::Inline);
        if around.is_some_and(|at| self.open[at].name == "p") {
            self.close("p");
        }
    }

    fn close_last(&mut self) {
        let Some(role) = self.open.last().map(|one| one.role) else {
            return;
        };
        if role != Role::Inline {
            self.end_line();
        }
        self.open.pop();
        match role {
            Role::List => {
                self.lists.pop();
            }
            Role::Item => self.pending = None,
            Role::Table => self.paper.close_table(),
            Role::Cell => self.paper.close_cell(),
            Role::Inline | Role::Block | Role::Row => {}
        }
    }

    fn end_line(&mut self) {
        self.after_pre = false;
        self.paper.trim_line_end();
        let broke = self.paper.last_char() == Some('\n');
        self.paper.drop_last_break();
        let marker = std::mem::take(&mut self.marker);
        if self.paper.is_line_empty() && !broke {
            return;
        }
        let look = self.look();
        let item = match look.listed_by_word {
            Some((list, level)) => {
                let mark = match first_number(&marker) {
                    Some(start) => Mark::Number(
                        *self
                            .numbers_of_word
                            .entry(list)
                            .or_insert_with(|| self.paper.number_from(level, start)),
                    ),
                    None => Mark::Bullet,
                };
                Some((mark, level))
            }
            None => look
                .level
                .map(|level| (self.pending.take().unwrap_or(Mark::Continued), level)),
        };
        self.paper.end_line(Shape {
            heading: look.heading,
            item,
            quoted: look.quoted,
            spaced: look.spaced,
        });
    }

    fn finish(mut self) -> Page {
        while !self.open.is_empty() {
            self.close_last();
        }
        self.end_line();
        self.paper.trim_blank_ends();
        self.paper.finish()
    }
}

fn dress(look: &mut Look, parent: &Look, patch: &Patch, is_block: bool) {
    let style = &mut look.style;
    style.bold = patch.bold.unwrap_or(style.bold);
    style.italic = patch.italic.unwrap_or(style.italic);
    if patch.undecorated {
        style.underline = parent.style.underline;
        style.strike = parent.style.strike;
    }
    style.underline |= patch.underline;
    style.strike |= patch.strike;
    style.raised = patch.raised.unwrap_or(style.raised);
    if let Some(color) = patch.color {
        style.color = color.and_then(legible);
    }
    if let Some(size) = patch.size
        && style.raised == Raised::No
    {
        style.half_points = size.against(parent.style.half_points).or(style.half_points);
    }
    look.white = patch.white.unwrap_or(look.white);
    look.hidden |= patch.hidden;
    look.is_marker |= patch.is_marker;
    look.unmarked = patch.unmarked.unwrap_or(look.unmarked);
    if is_block {
        look.spaced = patch.spaced.unwrap_or(look.spaced);
        look.listed_by_word = patch.listed.or(look.listed_by_word);
    }
}

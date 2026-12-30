use super::page::{DEEPEST_LEVEL, Mark, Page, Paper, Raised, Rgb, Shape, Style};
use super::page::{first_number, legible};
use super::{PEEKED, Reading};
use encoding_rs::{Encoding, WINDOWS_1252};
use std::collections::HashMap;

const MOST_DEEP: usize = 256;

const LONGEST_ASIDE: usize = 4_096;

const LARGEST_HALF_POINTS: i32 = 3_276;

const SKIPPED: [&str; 21] = [
    "stylesheet",
    "info",
    "pict",
    "object",
    "header",
    "headerl",
    "headerr",
    "headerf",
    "footer",
    "footerl",
    "footerr",
    "footerf",
    "footnote",
    "listtable",
    "listoverridetable",
    "rsidtbl",
    "revtbl",
    "filetbl",
    "nonesttables",
    "xe",
    "tc",
];

pub fn read(rtf: &[u8], reading: Reading) -> Page {
    let rtf = match reading {
        Reading::Whole => rtf,
        Reading::UntilFormatted => &rtf[..rtf.len().min(PEEKED)],
    };
    let mut reader = Reader {
        rest: rtf,
        reading,
        ansi: WINDOWS_1252,
        ..Reader::empty()
    };
    if rtf.starts_with(b"{\\rtf") {
        reader.walk();
    }
    reader.finish()
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Destination {
    #[default]
    Body,
    Skipped,
    Colors,
    Fonts,
    Marker,
    Instruction,
}

#[derive(Clone, Copy, Default)]
struct Block {
    heading: Option<u8>,
    list: Option<i32>,
    level: u8,
    in_table: bool,
    spaced: bool,
}

#[derive(Clone, Copy, Default)]
struct State {
    destination: Destination,
    starred: bool,
    style: Style,
    hidden: bool,
    block: Block,
    font: i32,
    fallbacks: usize,
}

struct Reader<'a> {
    rest: &'a [u8],
    reading: Reading,
    paper: Paper,
    state: State,
    around: Vec<State>,
    ansi: &'static Encoding,
    fonts: HashMap<i32, &'static Encoding>,
    colors: Vec<Option<Rgb>>,
    mixing: Option<Rgb>,
    bytes: Vec<u8>,
    high: Option<u16>,
    to_skip: usize,
    marker: String,
    instruction: String,
    numbers: HashMap<i32, usize>,
}

impl Reader<'_> {
    fn empty() -> Self {
        Self {
            rest: &[],
            reading: Reading::Whole,
            paper: Paper::default(),
            state: State {
                fallbacks: 1,
                ..State::default()
            },
            around: Vec::new(),
            ansi: WINDOWS_1252,
            fonts: HashMap::new(),
            colors: Vec::new(),
            mixing: None,
            bytes: Vec::new(),
            high: None,
            to_skip: 0,
            marker: String::new(),
            instruction: String::new(),
            numbers: HashMap::new(),
        }
    }

    fn walk(&mut self) {
        while let Some((first, rest)) = self.rest.split_first() {
            self.rest = rest;
            match first {
                b'{' => {
                    self.decode();
                    self.to_skip = 0;
                    if self.around.len() == MOST_DEEP {
                        return;
                    }
                    self.around.push(self.state);
                }
                b'}' => {
                    self.decode();
                    self.to_skip = 0;
                    match self.around.pop() {
                        Some(state) => self.state = state,
                        None => return,
                    }
                    if self.around.is_empty() {
                        return;
                    }
                }
                b'\\' => self.control(),
                b'\r' | b'\n' | 0 => {}
                byte => self.byte(*byte),
            }
            if self.reading == Reading::UntilFormatted && self.paper.is_formatted() {
                return;
            }
        }
    }

    fn control(&mut self) {
        let Some((first, rest)) = self.rest.split_first() else {
            return;
        };
        if first.is_ascii_alphabetic() {
            self.word();
            return;
        }
        self.rest = rest;
        match first {
            b'\'' => {
                let hex = self.rest.get(..2).and_then(|two| str::from_utf8(two).ok());
                if let Some(byte) = hex.and_then(|two| u8::from_str_radix(two, 16).ok()) {
                    self.rest = &self.rest[2..];
                    self.byte(byte);
                }
            }
            b'*' => self.state.starred = true,
            b'\\' | b'{' | b'}' => self.byte(*first),
            b'\r' | b'\n' => {
                self.decode();
                self.end_line();
            }
            b'~' => self.symbol("\u{a0}"),
            b'_' => self.symbol("\u{2011}"),
            b'\t' => self.symbol("\t"),
            _ => {}
        }
    }

    fn symbol(&mut self, text: &str) {
        if self.to_skip > 0 {
            self.to_skip -= 1;
            return;
        }
        self.decode();
        self.say(text);
    }

    fn word(&mut self) {
        let rest = self.rest;
        let ends = |from: usize, is_in: fn(&u8) -> bool| {
            rest[from..]
                .iter()
                .position(|byte| !is_in(byte))
                .map_or(rest.len(), |at| from + at)
        };
        let name_ends = ends(0, u8::is_ascii_alphabetic);
        let minus = usize::from(rest.get(name_ends) == Some(&b'-'));
        let mut end = ends(name_ends + minus, u8::is_ascii_digit);
        if end == name_ends + minus {
            end = name_ends;
        }
        let name = str::from_utf8(&rest[..name_ends]).unwrap_or_default();
        let number = str::from_utf8(&rest[name_ends..end])
            .ok()
            .filter(|said| !said.is_empty())
            .map(|said| said.parse::<i32>().unwrap_or(0));
        let delimited = usize::from(rest.get(end) == Some(&b' '));
        self.rest = &rest[end + delimited..];
        if name == "bin" {
            let length = usize::try_from(number.unwrap_or(0)).unwrap_or(0);
            self.rest = &self.rest[length.min(self.rest.len())..];
        }
        if self.to_skip > 0 {
            self.to_skip -= 1;
            return;
        }
        self.decode();
        if !self.goes_elsewhere(name) {
            self.obey(name, number);
        }
    }

    fn goes_elsewhere(&mut self, name: &str) -> bool {
        let starred = std::mem::take(&mut self.state.starred);
        if self.state.destination == Destination::Skipped {
            return true;
        }
        self.state.destination = match name {
            "colortbl" => Destination::Colors,
            "fonttbl" => Destination::Fonts,
            "listtext" | "pntext" => {
                self.marker.clear();
                Destination::Marker
            }
            "fldinst" => {
                self.instruction.clear();
                Destination::Instruction
            }
            "fldrslt" => {
                let instruction = std::mem::take(&mut self.instruction);
                if let Some(target) = hyperlink_of(&instruction) {
                    self.state.style.link = self.paper.link_to(target);
                }
                Destination::Body
            }
            name if starred || SKIPPED.contains(&name) => Destination::Skipped,
            _ => return false,
        };
        true
    }

    fn obey(&mut self, name: &str, number: Option<i32>) {
        let on = number != Some(0);
        let value = number.unwrap_or(0);
        match self.state.destination {
            Destination::Colors => return self.mix(name, value),
            Destination::Fonts => match name {
                "f" => self.state.font = value,
                "fcharset" => {
                    let encoding = encoding_of_charset(value).unwrap_or(self.ansi);
                    self.fonts.insert(self.state.font, encoding);
                }
                _ => {}
            },
            _ => {}
        }
        let State { style, block, .. } = &mut self.state;
        match name {
            "ansicpg" => self.ansi = encoding_of_page(value).unwrap_or(WINDOWS_1252),
            "mac" => self.ansi = encoding_rs::MACINTOSH,
            "u" => self.unit(value as u16),
            "uc" => self.state.fallbacks = usize::try_from(value).unwrap_or(0),
            "f" => self.state.font = value,
            "b" => style.bold = on,
            "i" => style.italic = on,
            "strike" | "striked" => style.strike = on,
            "ulnone" => style.underline = false,
            "ul" | "uld" | "uldb" | "uldash" | "uldashd" | "uldashdd" | "ulth" | "ulw"
            | "ulwave" => style.underline = on,
            "super" => style.raised = if on { Raised::Above } else { Raised::No },
            "sub" => style.raised = if on { Raised::Below } else { Raised::No },
            "nosupersub" => style.raised = Raised::No,
            "fs" => {
                style.half_points = (value >= 2).then(|| value.min(LARGEST_HALF_POINTS) as u16);
            }
            "cf" => {
                style.color = usize::try_from(value)
                    .ok()
                    .and_then(|at| self.colors.get(at).copied().flatten())
                    .and_then(legible);
            }
            "v" | "deleted" => self.state.hidden = on,
            "plain" => {
                *style = Style {
                    link: style.link,
                    ..Style::default()
                };
                self.state.hidden = false;
            }
            "pard" => *block = Block::default(),
            "intbl" => block.in_table = true,
            "ls" => block.list = (value > 0).then_some(value),
            "ilvl" => block.level = value.clamp(0, i32::from(DEEPEST_LEVEL)) as u8,
            "outlinelevel" => {
                block.heading = (0..6).contains(&value).then(|| value as u8 + 1);
            }
            "sa" => block.spaced = value > 0,
            "par" => self.end_line(),
            "sect" | "page" if !self.paper.is_line_empty() => self.end_line(),
            "line" => self.say("\n"),
            "tab" => self.say("\t"),
            "cell" => self.end_cell(),
            "nestcell" => self.say("\t"),
            "nestrow" => self.say("\n"),
            "row" => self.end_row(),
            "emdash" => self.say("—"),
            "endash" => self.say("–"),
            "bullet" => self.say("•"),
            "lquote" => self.say("‘"),
            "rquote" => self.say("’"),
            "ldblquote" => self.say("“"),
            "rdblquote" => self.say("”"),
            "emspace" | "enspace" => self.say(" "),
            _ => {}
        }
    }

    fn mix(&mut self, name: &str, value: i32) {
        let value = value.clamp(0, 255) as u8;
        let at = match name {
            "red" => 0,
            "green" => 1,
            "blue" => 2,
            _ => return,
        };
        self.mixing.get_or_insert([0; 3])[at] = value;
    }

    fn byte(&mut self, byte: u8) {
        if self.to_skip > 0 {
            self.to_skip -= 1;
            return;
        }
        match self.state.destination {
            Destination::Skipped | Destination::Fonts => {}
            Destination::Colors => {
                if byte == b';' {
                    self.colors.push(self.mixing.take());
                }
            }
            _ => self.bytes.push(byte),
        }
    }

    fn decode(&mut self) {
        if self.bytes.is_empty() {
            return;
        }
        let bytes = std::mem::take(&mut self.bytes);
        let encoding = self.fonts.get(&self.state.font).unwrap_or(&self.ansi);
        let (text, _) = encoding.decode_without_bom_handling(&bytes);
        self.say(&text);
    }

    fn unit(&mut self, unit: u16) {
        self.to_skip = self.state.fallbacks;
        let high = self.high.take();
        match unit {
            0xD800..=0xDBFF => self.high = Some(unit),
            0xDC00..=0xDFFF => {
                let pair = [high.unwrap_or(unit), unit];
                if let Some(Ok(c)) = char::decode_utf16(pair).next() {
                    self.say(c.encode_utf8(&mut [0; 4]));
                }
            }
            _ => {
                if let Some(c) = char::from_u32(u32::from(unit)) {
                    self.say(c.encode_utf8(&mut [0; 4]));
                }
            }
        }
    }

    fn say(&mut self, text: &str) {
        let aside = match self.state.destination {
            Destination::Body => {
                if !self.state.hidden {
                    self.stand_in_place();
                    self.paper.write(text, &self.state.style);
                }
                return;
            }
            Destination::Marker => &mut self.marker,
            Destination::Instruction => &mut self.instruction,
            Destination::Skipped | Destination::Colors | Destination::Fonts => return,
        };
        if aside.len() + text.len() <= LONGEST_ASIDE {
            aside.push_str(text);
        }
    }

    fn stand_in_place(&mut self) {
        if !self.state.block.in_table {
            if self.paper.tables_deep() > 0 {
                self.paper.close_table();
            }
            return;
        }
        if self.paper.tables_deep() == 0 {
            self.paper.open_table();
            self.paper.open_row();
        }
        if !self.paper.has_open_cell() {
            self.paper.open_cell(1, 1);
        }
    }

    fn end_line(&mut self) {
        if self.state.destination != Destination::Body {
            return;
        }
        self.stand_in_place();
        let block = self.state.block;
        let marker = std::mem::take(&mut self.marker);
        let key = block.list.unwrap_or(0);
        let is_item = block.list.is_some() || !marker.trim().is_empty();
        if !is_item {
            self.numbers.remove(&0);
        }
        let item = is_item.then(|| {
            let mark = match first_number(&marker) {
                Some(start) => Mark::Number(
                    *self
                        .numbers
                        .entry(key)
                        .or_insert_with(|| self.paper.number_from(block.level, start)),
                ),
                None => Mark::Bullet,
            };
            (mark, block.level)
        });
        self.paper.end_line(Shape {
            heading: block.heading,
            item,
            quoted: 0,
            spaced: block.spaced,
        });
    }

    fn end_cell(&mut self) {
        if self.state.destination != Destination::Body {
            return;
        }
        self.state.block.in_table = true;
        self.stand_in_place();
        if !self.paper.is_line_empty() {
            self.end_line();
        }
        self.paper.close_cell();
    }

    fn end_row(&mut self) {
        if self.state.destination == Destination::Body && self.paper.tables_deep() > 0 {
            if !self.paper.is_line_empty() {
                self.end_line();
            }
            self.paper.open_row();
        }
    }

    fn finish(mut self) -> Page {
        self.decode();
        self.state = State::default();
        self.around.clear();
        if !self.paper.is_line_empty() {
            let in_table = self.paper.tables_deep() > 0;
            self.state.block.in_table = in_table;
            self.end_line();
        }
        self.paper.trim_blank_ends();
        self.paper.finish()
    }
}

fn hyperlink_of(instruction: &str) -> Option<&str> {
    let rest = instruction.trim_start().strip_prefix("HYPERLINK")?;
    let rest = rest.trim_start();
    match rest.strip_prefix('"') {
        Some(quoted) => quoted.split('"').next(),
        None => rest.split_whitespace().next(),
    }
}

fn encoding_of_page(page: i32) -> Option<&'static Encoding> {
    let label = match page {
        932 => "shift_jis".to_owned(),
        936 => "gbk".to_owned(),
        949 => "euc-kr".to_owned(),
        950 => "big5".to_owned(),
        10_000 => "macintosh".to_owned(),
        65_001 => "utf-8".to_owned(),
        other => format!("windows-{other}"),
    };
    Encoding::for_label(label.as_bytes())
}

fn encoding_of_charset(charset: i32) -> Option<&'static Encoding> {
    encoding_of_page(match charset {
        77 => 10_000,
        128 => 932,
        129 => 949,
        134 => 936,
        136 => 950,
        161 => 1253,
        162 => 1254,
        163 => 1258,
        177 => 1255,
        178 => 1256,
        186 => 1257,
        204 => 1251,
        222 => 874,
        238 => 1250,
        _ => return None,
    })
}

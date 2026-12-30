use super::page::{Block, Cell, Line, Mark, Numbered, Page, Raised, Shape, Style, Table};
use std::fmt::Write as _;
use std::io::{Cursor, Write as _};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

const MOST_COLUMNS: usize = 63;

const MOST_HELD_CELLS: usize = 200_000;

const TEXT_WIDTH: usize = 9_026;

const CELL_MARGINS: usize = 216;

const NARROWEST: usize = 240;

const HEAD: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>"#;

const MAIN: &str = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";

const OFFICE: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";

const PACKAGE: &str = "http://schemas.openxmlformats.org/package/2006";

const PARTS: [&str; 3] = ["styles", "numbering", "settings"];

const HEADING_HALF_POINTS: [u8; 6] = [36, 30, 26, 24, 22, 22];

const BULLETS: [&str; 3] = ["•", "◦", "▪"];

const NUMBERS: [&str; 3] = ["decimal", "lowerLetter", "lowerRoman"];

pub fn written(page: &Page, most: usize) -> Option<Vec<u8>> {
    let mut document = Document::new(most);
    document.blocks(&page.blocks, TEXT_WIDTH);
    if document.is_full() {
        return None;
    }
    document.packed(&page.links, &page.numbered)
}

pub fn written_as_lines<'a>(lines: impl Iterator<Item = &'a str>) -> Option<Vec<u8>> {
    let mut document = Document::new(usize::MAX);
    for line in lines {
        document.out.push_str("<w:p>");
        document.run(line, &Style::default());
        document.out.push_str("</w:p>");
    }
    document.packed(&[], &[])
}

fn packed(parts: &[(&str, String)]) -> Option<Vec<u8>> {
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    for (name, part) in parts {
        let options = SimpleFileOptions::default()
            .compression_method(CompressionMethod::Deflated)
            .large_file(u32::try_from(part.len()).is_err());
        zip.start_file(*name, options).ok()?;
        zip.write_all(part.as_bytes()).ok()?;
    }
    Some(zip.finish().ok()?.into_inner())
}

struct Document {
    out: String,
    most: usize,
    held_cells: usize,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Merge {
    Alone,
    Starts,
    Goes,
}

struct Slot<'a> {
    across: usize,
    merge: Merge,
    cells: Vec<&'a Cell>,
}

impl Document {
    fn new(most: usize) -> Self {
        Self {
            out: format!("{HEAD}<w:document xmlns:w=\"{MAIN}\" xmlns:r=\"{OFFICE}\"><w:body>"),
            most,
            held_cells: 0,
        }
    }

    fn packed(mut self, links: &[String], numbered: &[Numbered]) -> Option<Vec<u8>> {
        self.out.push_str(
            "<w:sectPr><w:pgSz w:w=\"11906\" w:h=\"16838\"/>\
             <w:pgMar w:top=\"1440\" w:right=\"1440\" w:bottom=\"1440\" w:left=\"1440\" \
             w:header=\"708\" w:footer=\"708\" w:gutter=\"0\"/></w:sectPr></w:body></w:document>",
        );
        packed(&[
            ("[Content_Types].xml", content_types()),
            ("_rels/.rels", package_relations()),
            ("word/document.xml", self.out),
            ("word/_rels/document.xml.rels", relations(links)),
            ("word/styles.xml", styles()),
            ("word/numbering.xml", numbering(numbered)),
            ("word/settings.xml", settings()),
        ])
    }

    fn is_full(&self) -> bool {
        self.out.len() > self.most
    }

    fn put(&mut self, what: std::fmt::Arguments) {
        let _ = self.out.write_fmt(what);
    }

    fn blocks(&mut self, blocks: &[Block], width: usize) {
        for (at, block) in blocks.iter().enumerate() {
            if self.is_full() {
                return;
            }
            match block {
                Block::Line(line) => self.line(line),
                Block::Table(table) => {
                    self.table(table, width);
                    if !matches!(blocks.get(at + 1), Some(Block::Line(_))) {
                        self.out.push_str("<w:p/>");
                    }
                }
            }
        }
        if blocks.is_empty() {
            self.out.push_str("<w:p/>");
        }
    }

    fn line(&mut self, line: &Line) {
        self.out.push_str("<w:p>");
        self.shape(&line.shape);
        let mut runs = line.runs.as_slice();
        while let Some(first) = runs.first() {
            let alike = runs
                .iter()
                .take_while(|run| run.style.link == first.style.link)
                .count();
            let (together, rest) = runs.split_at(alike);
            runs = rest;
            if let Some(link) = first.style.link {
                self.put(format_args!(
                    "<w:hyperlink r:id=\"link{link}\" w:history=\"1\">"
                ));
            }
            for run in together {
                if self.is_full() {
                    return;
                }
                self.run(&run.text, &run.style);
            }
            if first.style.link.is_some() {
                self.out.push_str("</w:hyperlink>");
            }
        }
        self.out.push_str("</w:p>");
    }

    fn shape(&mut self, shape: &Shape) {
        if *shape == Shape::default() {
            return;
        }
        self.out.push_str("<w:pPr>");
        if let Some(level) = shape.heading {
            self.put(format_args!("<w:pStyle w:val=\"Heading{level}\"/>"));
        }
        let numbering = match shape.item {
            Some((Mark::Bullet, level)) => Some((1, level)),
            Some((Mark::Number(at), level)) => Some((at + 2, level)),
            _ => None,
        };
        if let Some((number, level)) = numbering {
            self.put(format_args!(
                "<w:numPr><w:ilvl w:val=\"{level}\"/><w:numId w:val=\"{number}\"/></w:numPr>"
            ));
        }
        if shape.spaced && shape.heading.is_none() {
            self.out.push_str("<w:spacing w:after=\"160\"/>");
        }
        let under = shape.item.map_or(0, |(_, level)| usize::from(level) + 1);
        let left = 720 * (under + usize::from(shape.quoted));
        if left > 0 {
            let hanging = if numbering.is_some() { 360 } else { 0 };
            self.put(format_args!(
                "<w:ind w:left=\"{left}\" w:hanging=\"{hanging}\"/>"
            ));
        }
        self.out.push_str("</w:pPr>");
    }

    fn run(&mut self, text: &str, style: &Style) {
        if text.is_empty() {
            return;
        }
        self.out.push_str("<w:r>");
        self.style(style);
        let mut from = 0;
        for (at, c) in text.char_indices() {
            let instead = match c {
                '\n' | '\u{2028}' | '\u{2029}' => "<w:br/>",
                '\t' => "<w:tab/>",
                _ => continue,
            };
            self.words(&text[from..at]);
            self.out.push_str(instead);
            from = at + c.len_utf8();
        }
        self.words(&text[from..]);
        self.out.push_str("</w:r>");
    }

    fn words(&mut self, words: &str) {
        if !words.is_empty() {
            self.out.push_str("<w:t xml:space=\"preserve\">");
            escape_into(&mut self.out, words);
            self.out.push_str("</w:t>");
        }
    }

    fn style(&mut self, style: &Style) {
        if *style == Style::default() {
            return;
        }
        self.out.push_str("<w:rPr>");
        if style.link.is_some() {
            self.out.push_str("<w:rStyle w:val=\"Hyperlink\"/>");
        }
        if style.mono {
            self.out.push_str(
                "<w:rFonts w:ascii=\"Courier New\" w:hAnsi=\"Courier New\" w:cs=\"Courier New\"/>",
            );
        }
        if style.bold {
            self.out.push_str("<w:b/><w:bCs/>");
        }
        if style.italic {
            self.out.push_str("<w:i/><w:iCs/>");
        }
        if style.strike {
            self.out.push_str("<w:strike/>");
        }
        if let Some([red, green, blue]) = style.color {
            self.put(format_args!(
                "<w:color w:val=\"{red:02X}{green:02X}{blue:02X}\"/>"
            ));
        }
        if let Some(size) = style.half_points {
            self.put(format_args!(
                "<w:sz w:val=\"{size}\"/><w:szCs w:val=\"{size}\"/>"
            ));
        }
        if style.underline {
            self.out.push_str("<w:u w:val=\"single\"/>");
        }
        match style.raised {
            Raised::No => {}
            Raised::Above => self.out.push_str("<w:vertAlign w:val=\"superscript\"/>"),
            Raised::Below => self.out.push_str("<w:vertAlign w:val=\"subscript\"/>"),
        }
        self.out.push_str("</w:rPr>");
    }

    fn table(&mut self, table: &Table, width: usize) {
        let rows = self.laid_out(table);
        let across = |row: &[Slot]| row.iter().map(|slot| slot.across).sum::<usize>();
        let columns = rows.iter().map(|row| across(row)).max().unwrap_or(1).max(1);
        let column = (width / columns).max(NARROWEST);
        self.out
            .push_str("<w:tbl><w:tblPr><w:tblW w:w=\"5000\" w:type=\"pct\"/><w:tblBorders>");
        for side in ["top", "left", "bottom", "right", "insideH", "insideV"] {
            self.put(format_args!(
                "<w:{side} w:val=\"single\" w:sz=\"4\" w:space=\"0\" w:color=\"A6A6A6\"/>"
            ));
        }
        self.out.push_str("</w:tblBorders></w:tblPr><w:tblGrid>");
        for _ in 0..columns {
            self.put(format_args!("<w:gridCol w:w=\"{column}\"/>"));
        }
        self.out.push_str("</w:tblGrid>");
        for row in &rows {
            if self.is_full() {
                return;
            }
            self.out.push_str("<w:tr>");
            let short = columns - across(row);
            if short > 0 {
                self.put(format_args!(
                    "<w:trPr><w:gridAfter w:val=\"{short}\"/></w:trPr>"
                ));
            }
            for slot in row {
                self.slot(slot, column * slot.across);
            }
            self.out.push_str("</w:tr>");
        }
        self.out.push_str("</w:tbl>");
    }

    fn slot(&mut self, slot: &Slot, width: usize) {
        self.put(format_args!(
            "<w:tc><w:tcPr><w:tcW w:w=\"{width}\" w:type=\"dxa\"/>"
        ));
        if slot.across > 1 {
            self.put(format_args!("<w:gridSpan w:val=\"{}\"/>", slot.across));
        }
        match slot.merge {
            Merge::Alone => {}
            Merge::Starts => self.out.push_str("<w:vMerge w:val=\"restart\"/>"),
            Merge::Goes => self.out.push_str("<w:vMerge/>"),
        }
        self.out.push_str("</w:tcPr>");
        let inside = width.saturating_sub(CELL_MARGINS).max(NARROWEST);
        if slot.cells.is_empty() {
            self.out.push_str("<w:p/>");
        }
        for cell in &slot.cells {
            self.blocks(&cell.blocks, inside);
        }
        self.out.push_str("</w:tc>");
    }

    fn laid_out<'a>(&mut self, table: &'a Table) -> Vec<Vec<Slot<'a>>> {
        let mut held = [(0_u16, 0_usize); MOST_COLUMNS];
        table
            .rows
            .iter()
            .map(|row| self.laid_row(row, &mut held))
            .filter(|row| !row.is_empty())
            .collect()
    }

    fn laid_row<'a>(
        &mut self,
        row: &'a [Cell],
        held: &mut [(u16, usize); MOST_COLUMNS],
    ) -> Vec<Slot<'a>> {
        let mut slots: Vec<Slot> = Vec::new();
        let mut cells = row.iter();
        let mut at = 0;
        while at < MOST_COLUMNS {
            let (rows_left, across) = held[at];
            if rows_left > 0 {
                held[at].0 -= 1;
                self.held_cells += 1;
                slots.push(Slot {
                    across,
                    merge: Merge::Goes,
                    cells: Vec::new(),
                });
                at += across;
                continue;
            }
            let free = held[at..].iter().position(|(rows_left, _)| *rows_left > 0);
            let cell = cells.next();
            if cell.is_none() && free.is_none() {
                break;
            }
            let room = free.unwrap_or(MOST_COLUMNS - at);
            let across = cell.map_or(room, |cell| usize::from(cell.across).min(room));
            let down = match cell {
                Some(cell) if self.held_cells < MOST_HELD_CELLS => cell.down,
                _ => 1,
            };
            if down > 1 {
                held[at] = (down - 1, across);
            }
            slots.push(Slot {
                across,
                merge: if down > 1 {
                    Merge::Starts
                } else {
                    Merge::Alone
                },
                cells: cell.into_iter().collect(),
            });
            at += across;
        }
        if let Some(last) = slots.last_mut()
            && !cells.as_slice().is_empty()
        {
            held[at - last.across].0 = 0;
            last.merge = Merge::Alone;
            last.cells.extend(cells);
        }
        slots
    }
}

fn escape_into(out: &mut String, text: &str) {
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\u{fffe}' | '\u{ffff}' => {}
            c if c.is_control() => {}
            c => out.push(c),
        }
    }
}

fn content_types() -> String {
    let word = "application/vnd.openxmlformats-officedocument.wordprocessingml";
    let mut out = format!(
        "{HEAD}<Types xmlns=\"{PACKAGE}/content-types\">\
         <Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/>\
         <Default Extension=\"xml\" ContentType=\"application/xml\"/>\
         <Override PartName=\"/word/document.xml\" ContentType=\"{word}.document.main+xml\"/>"
    );
    for part in PARTS {
        let _ = write!(
            out,
            "<Override PartName=\"/word/{part}.xml\" ContentType=\"{word}.{part}+xml\"/>"
        );
    }
    out + "</Types>"
}

fn package_relations() -> String {
    format!(
        "{HEAD}<Relationships xmlns=\"{PACKAGE}/relationships\"><Relationship Id=\"rId1\" \
         Type=\"{OFFICE}/officeDocument\" Target=\"word/document.xml\"/></Relationships>"
    )
}

fn relations(links: &[String]) -> String {
    let mut out = format!("{HEAD}<Relationships xmlns=\"{PACKAGE}/relationships\">");
    for part in PARTS {
        let _ = write!(
            out,
            "<Relationship Id=\"{part}\" Type=\"{OFFICE}/{part}\" Target=\"{part}.xml\"/>"
        );
    }
    for (at, link) in links.iter().enumerate() {
        let _ = write!(
            out,
            "<Relationship Id=\"link{at}\" Type=\"{OFFICE}/hyperlink\" Target=\""
        );
        escape_into(&mut out, link);
        out.push_str("\" TargetMode=\"External\"/>");
    }
    out + "</Relationships>"
}

fn styles() -> String {
    let mut out = format!(
        "{HEAD}<w:styles xmlns:w=\"{MAIN}\"><w:docDefaults><w:rPrDefault><w:rPr>\
         <w:rFonts w:ascii=\"Arial\" w:hAnsi=\"Arial\" w:cs=\"Arial\"/>\
         <w:sz w:val=\"22\"/><w:szCs w:val=\"22\"/></w:rPr></w:rPrDefault>\
         <w:pPrDefault/></w:docDefaults>\
         <w:style w:type=\"paragraph\" w:default=\"1\" w:styleId=\"Normal\">\
         <w:name w:val=\"Normal\"/><w:qFormat/></w:style>\
         <w:style w:type=\"character\" w:styleId=\"Hyperlink\"><w:name w:val=\"Hyperlink\"/>\
         <w:rPr><w:color w:val=\"0563C1\"/><w:u w:val=\"single\"/></w:rPr></w:style>"
    );
    for (at, size) in HEADING_HALF_POINTS.iter().enumerate() {
        let level = at + 1;
        let _ = write!(
            out,
            "<w:style w:type=\"paragraph\" w:styleId=\"Heading{level}\">\
             <w:name w:val=\"heading {level}\"/><w:basedOn w:val=\"Normal\"/>\
             <w:next w:val=\"Normal\"/><w:qFormat/><w:pPr><w:keepNext/>\
             <w:spacing w:before=\"240\" w:after=\"120\"/><w:outlineLvl w:val=\"{at}\"/></w:pPr>\
             <w:rPr><w:sz w:val=\"{size}\"/><w:szCs w:val=\"{size}\"/></w:rPr></w:style>"
        );
    }
    out + "</w:styles>"
}

fn numbering(numbered: &[Numbered]) -> String {
    let mut out = format!("{HEAD}<w:numbering xmlns:w=\"{MAIN}\">");
    for list in 0..2 {
        let _ = write!(
            out,
            "<w:abstractNum w:abstractNumId=\"{list}\"><w:multiLevelType w:val=\"hybridMultilevel\"/>"
        );
        for level in 0..9 {
            let (format, text) = match list {
                0 => ("bullet", BULLETS[level % 3].to_owned()),
                _ => (NUMBERS[level % 3], format!("%{}.", level + 1)),
            };
            let _ = write!(
                out,
                "<w:lvl w:ilvl=\"{level}\"><w:start w:val=\"1\"/><w:numFmt w:val=\"{format}\"/>\
                 <w:lvlText w:val=\"{text}\"/><w:lvlJc w:val=\"left\"/><w:pPr>\
                 <w:ind w:left=\"{}\" w:hanging=\"360\"/></w:pPr></w:lvl>",
                720 * (level + 1)
            );
        }
        out.push_str("</w:abstractNum>");
    }
    out.push_str("<w:num w:numId=\"1\"><w:abstractNumId w:val=\"0\"/></w:num>");
    for (at, Numbered { level, start }) in numbered.iter().enumerate() {
        let _ = write!(
            out,
            "<w:num w:numId=\"{}\"><w:abstractNumId w:val=\"1\"/><w:lvlOverride w:ilvl=\"{level}\">\
             <w:startOverride w:val=\"{}\"/></w:lvlOverride></w:num>",
            at + 2,
            (*start).min(32_767)
        );
    }
    out + "</w:numbering>"
}

fn settings() -> String {
    format!(
        "{HEAD}<w:settings xmlns:w=\"{MAIN}\"><w:compat><w:compatSetting \
         w:name=\"compatibilityMode\" w:uri=\"http://schemas.microsoft.com/office/word\" \
         w:val=\"15\"/></w:compat></w:settings>"
    )
}

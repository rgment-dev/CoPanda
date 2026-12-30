use url::Url;

pub const MOST_TABLES_DEEP: usize = 8;

pub const DEEPEST_LEVEL: u8 = 8;

const MOST_LISTS: usize = 30_000;

const MOST_LINKS: usize = 50_000;

const LONGEST_LINK: usize = 2_048;

pub type Rgb = [u8; 3];

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Raised {
    #[default]
    No,
    Above,
    Below,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Style {
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub strike: bool,
    pub mono: bool,
    pub raised: Raised,
    pub color: Option<Rgb>,
    pub half_points: Option<u16>,
    pub link: Option<usize>,
}

impl Style {
    fn is_formatting(&self) -> bool {
        self.bold
            || self.italic
            || self.underline
            || self.strike
            || self.raised != Raised::No
            || self.link.is_some()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mark {
    Bullet,
    Number(usize),
    Continued,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Shape {
    pub heading: Option<u8>,
    pub item: Option<(Mark, u8)>,
    pub quoted: u8,
    pub spaced: bool,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Run {
    pub text: String,
    pub style: Style,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Line {
    pub shape: Shape,
    pub runs: Vec<Run>,
}

#[derive(Debug, Default)]
pub struct Cell {
    pub across: u16,
    pub down: u16,
    pub blocks: Vec<Block>,
}

#[derive(Debug, Default)]
pub struct Table {
    pub rows: Vec<Vec<Cell>>,
}

#[derive(Debug)]
pub enum Block {
    Line(Line),
    Table(Table),
}

impl Block {
    fn is_blank(&self) -> bool {
        matches!(self, Block::Line(line) if line.runs.is_empty())
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Numbered {
    pub level: u8,
    pub start: u32,
}

#[derive(Debug, Default)]
pub struct Page {
    pub blocks: Vec<Block>,
    pub links: Vec<String>,
    pub numbered: Vec<Numbered>,
    pub formatted: bool,
}

#[derive(Default)]
struct OpenTable {
    table: Table,
    cell: Option<Cell>,
    cells: usize,
    says: bool,
}

#[derive(Default)]
pub struct Paper {
    page: Page,
    tables: Vec<OpenTable>,
    runs: Vec<Run>,
}

impl Paper {
    pub fn is_formatted(&self) -> bool {
        self.page.formatted
    }

    pub fn is_line_empty(&self) -> bool {
        self.runs.is_empty()
    }

    pub fn last_char(&self) -> Option<char> {
        self.runs.last()?.text.chars().next_back()
    }

    pub fn write(&mut self, text: &str, style: &Style) {
        if text.is_empty() {
            return;
        }
        self.page.formatted |= style.is_formatting() && !text.trim().is_empty();
        match self.runs.last_mut() {
            Some(run) if run.style == *style => run.text.push_str(text),
            _ => self.runs.push(Run {
                text: text.to_owned(),
                style: *style,
            }),
        }
    }

    pub fn trim_line_end(&mut self) {
        while let Some(run) = self.runs.last_mut() {
            run.text.truncate(run.text.trim_end_matches(' ').len());
            if !run.text.is_empty() {
                return;
            }
            self.runs.pop();
        }
    }

    pub fn drop_last_break(&mut self) {
        if let Some(run) = self.runs.last_mut()
            && run.text.ends_with('\n')
        {
            run.text.pop();
            if run.text.is_empty() {
                self.runs.pop();
            }
        }
    }

    pub fn end_line(&mut self, shape: Shape) {
        let runs = std::mem::take(&mut self.runs);
        let says = runs.iter().any(|run| !run.text.trim().is_empty());
        let marked = shape.item.is_some_and(|(mark, _)| mark != Mark::Continued);
        self.page.formatted |= says && (shape.heading.is_some() || marked);
        self.sink().push(Block::Line(Line { shape, runs }));
    }

    fn sink(&mut self) -> &mut Vec<Block> {
        self.tables
            .iter_mut()
            .rev()
            .find_map(|open| open.cell.as_mut())
            .map_or(&mut self.page.blocks, |cell| &mut cell.blocks)
    }

    pub fn tables_deep(&self) -> usize {
        self.tables.len()
    }

    pub fn open_table(&mut self) {
        self.tables.push(OpenTable::default());
    }

    pub fn open_row(&mut self) {
        self.close_cell();
        if let Some(open) = self.tables.last_mut() {
            open.table.rows.push(Vec::new());
        }
    }

    pub fn open_cell(&mut self, across: u16, down: u16) {
        self.close_cell();
        if let Some(open) = self.tables.last_mut() {
            open.cell = Some(Cell {
                across: across.max(1),
                down: down.max(1),
                blocks: Vec::new(),
            });
        }
    }

    pub fn has_open_cell(&self) -> bool {
        self.tables.last().is_some_and(|open| open.cell.is_some())
    }

    pub fn close_cell(&mut self) {
        let Some(open) = self.tables.last_mut() else {
            return;
        };
        let Some(cell) = open.cell.take() else {
            return;
        };
        open.cells += 1;
        open.says |= !cell.blocks.iter().all(Block::is_blank);
        self.page.formatted |= open.cells > 1 && open.says;
        match open.table.rows.last_mut() {
            Some(row) => row.push(cell),
            None => open.table.rows.push(vec![cell]),
        }
    }

    pub fn close_table(&mut self) {
        self.close_cell();
        if let Some(open) = self.tables.pop().filter(|open| open.cells > 0) {
            self.sink().push(Block::Table(open.table));
        }
    }

    pub fn link_to(&mut self, target: &str) -> Option<usize> {
        if self.page.links.len() == MOST_LINKS {
            return None;
        }
        let link = safe_link(target)?;
        self.page.links.push(link);
        Some(self.page.links.len() - 1)
    }

    pub fn number_from(&mut self, level: u8, start: u32) -> usize {
        if self.page.numbered.len() < MOST_LISTS {
            self.page.numbered.push(Numbered { level, start });
        }
        self.page.numbered.len() - 1
    }

    pub fn trim_blank_ends(&mut self) {
        let blocks = &mut self.page.blocks;
        blocks.truncate(
            blocks
                .iter()
                .rposition(|one| !one.is_blank())
                .map_or(0, |at| at + 1),
        );
        let first = blocks.iter().position(|one| !one.is_blank()).unwrap_or(0);
        blocks.drain(..first);
    }

    pub fn finish(mut self) -> Page {
        while !self.tables.is_empty() {
            self.close_table();
        }
        self.page
    }
}

fn safe_link(target: &str) -> Option<String> {
    if target.len() > LONGEST_LINK {
        return None;
    }
    let url = Url::parse(target.trim()).ok()?;
    let safe = match url.scheme() {
        "http" | "https" => url.host().is_some(),
        "mailto" | "tel" => !url.path().is_empty(),
        _ => false,
    };
    (safe && url.as_str().len() <= LONGEST_LINK).then(|| url.into())
}

// WCAG's relative luminance: text copied from a dark page would vanish on Word's white one
pub fn legible(color: Rgb) -> Option<Rgb> {
    let [red, green, blue] = color.map(|channel| {
        let channel = f64::from(channel) / 255.0;
        if channel <= 0.04045 {
            channel / 12.92
        } else {
            ((channel + 0.055) / 1.055).powf(2.4)
        }
    });
    let luminance = 0.2126 * red + 0.7152 * green + 0.0722 * blue;
    let is_black = color == [0, 0, 0];
    (!is_black && 1.05 / (luminance + 0.05) >= 1.6).then_some(color)
}

pub fn first_number(marker: &str) -> Option<u32> {
    let marker = marker.trim();
    let ends = marker.ends_with(['.', ')', '、', ':']);
    let body = marker.trim_matches(|c: char| !c.is_alphanumeric());
    let digits = body
        .rsplit(|c: char| !c.is_ascii_digit())
        .next()
        .filter(|digits| !digits.is_empty());
    match digits {
        Some(digits) => digits.parse().ok(),
        None => (ends && !body.is_empty() && body.chars().count() <= 6).then_some(1),
    }
}

pub fn markdown_of_html(html: &str) -> String {
    let mut writer = MarkdownWriter::default();
    for piece in Pieces::of(fragment_of(html)) {
        match piece {
            Piece::Tag(raw) => writer.tag(raw),
            Piece::Text(text) => writer.text(&decode_entities(text)),
        }
    }
    writer.finish()
}

pub(crate) enum Piece<'a> {
    Tag(&'a str),
    Text(&'a str),
}

pub(crate) struct Pieces<'a> {
    rest: &'a str,
}

impl<'a> Pieces<'a> {
    pub(crate) fn of(html: &'a str) -> Self {
        Self { rest: html }
    }

    pub(crate) fn skip_to_closing(&mut self, name: &str) -> &'a str {
        let rest = self.rest;
        let closes = |at: usize| {
            rest.as_bytes()
                .get(at + 2..at + 2 + name.len())
                .is_some_and(|said| said.eq_ignore_ascii_case(name.as_bytes()))
        };
        let end = rest
            .match_indices("</")
            .map(|(at, _)| at)
            .find(|at| closes(*at))
            .unwrap_or(rest.len());
        self.rest = &rest[end..];
        &rest[..end]
    }
}

impl<'a> Iterator for Pieces<'a> {
    type Item = Piece<'a>;

    fn next(&mut self) -> Option<Piece<'a>> {
        let rest = self.rest;
        let first = rest.chars().next()?;
        if let Some(after) = opens_a_tag(rest) {
            let Some(end) = tag_end(after) else {
                self.rest = "";
                return Some(Piece::Text(rest));
            };
            self.rest = &after[end + 1..];
            return Some(Piece::Tag(&after[..end]));
        }
        let first = first.len_utf8();
        let next = rest[first..].find('<').map_or(rest.len(), |at| at + first);
        self.rest = &rest[next..];
        Some(Piece::Text(&rest[..next]))
    }
}

pub(crate) fn opens_a_tag(text: &str) -> Option<&str> {
    text.strip_prefix('<').filter(|after| {
        after
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_alphabetic() || "/!?".contains(c))
    })
}

fn tag_end(after: &str) -> Option<usize> {
    if after.starts_with("!--") {
        return after.find("-->").map(|at| at + 2);
    }
    let mut quote: Option<char> = None;
    for (at, c) in after.char_indices() {
        match (quote, c) {
            (Some(open), c) if c == open => quote = None,
            (None, '"' | '\'') => quote = Some(c),
            (None, '>') => return Some(at),
            _ => {}
        }
    }
    None
}

fn fragment_of(html: &str) -> &str {
    let start = html
        .find("<!--StartFragment-->")
        .map_or(0, |at| at + "<!--StartFragment-->".len());
    let end = html.find("<!--EndFragment-->").unwrap_or(html.len());
    if start <= end {
        &html[start..end]
    } else {
        html
    }
}

const SKIPPED: [&str; 4] = ["script", "style", "head", "title"];

const INLINE: [&str; 11] = [
    "b", "strong", "i", "em", "code", "span", "s", "del", "strike", "sub", "sup",
];

const HARD_SPACE: char = '\u{a0}';

const MOST_MARKS: usize = 16;

struct Mark {
    sign: &'static str,
    written: bool,
}

struct Link {
    href: String,
    from: usize,
    marks_around: usize,
    closing_after: usize,
}

struct MarkdownWriter {
    out: String,
    lists: Vec<Option<usize>>,
    link: Option<Link>,
    skipping: Option<&'static str>,
    preformatted: bool,
    quoting: Vec<usize>,
    fresh: bool,
    inline: Vec<bool>,
    marks: Vec<Mark>,
    last_closed: Option<(&'static str, usize)>,
    row: Option<Vec<String>>,
    cell: Option<usize>,
    rows: usize,
}

impl Default for MarkdownWriter {
    fn default() -> Self {
        Self {
            out: String::new(),
            lists: Vec::new(),
            link: None,
            skipping: None,
            preformatted: false,
            quoting: Vec::new(),
            fresh: true,
            inline: Vec::new(),
            marks: Vec::new(),
            last_closed: None,
            row: None,
            cell: None,
            rows: 0,
        }
    }
}

impl MarkdownWriter {
    fn tag(&mut self, raw: &str) {
        let raw = raw.trim();
        if raw.starts_with('!') {
            return;
        }
        let closing = raw.starts_with('/');
        let body = raw.trim_start_matches('/').trim_end_matches('/').trim();
        let name = body
            .split(|c: char| c.is_whitespace())
            .next()
            .unwrap_or_default()
            .to_ascii_lowercase();
        if let Some(skipped) = self.skipping {
            if closing && name == skipped {
                self.skipping = None;
            }
            return;
        }
        match (name.as_str(), closing) {
            ("script" | "style" | "head" | "title", false) => {
                self.skipping = SKIPPED.iter().copied().find(|tag| *tag == name);
            }
            ("br", _) => {
                if !self.at_line_start() {
                    self.pause_line();
                    self.out.push('\n');
                    self.fresh = true;
                }
            }
            ("p" | "div" | "section" | "article", _) => self.blank_line(),
            ("table", false) => {
                self.end_cell();
                self.row.take_if(|row| row.iter().all(String::is_empty));
                self.end_row();
                self.blank_line();
                self.rows = 0;
            }
            ("table", true) => {
                self.end_row();
                self.blank_line();
            }
            ("tr", false) => {
                self.end_row();
                self.row = Some(Vec::new());
            }
            ("tr", true) => self.end_row(),
            ("td" | "th", false) => {
                self.end_cell();
                self.cell = Some(self.out.len());
            }
            ("td" | "th", true) => self.end_cell(),
            ("h1" | "h2" | "h3" | "h4" | "h5" | "h6", false) => {
                self.blank_line();
                let level = name[1..].parse::<usize>().unwrap_or(1);
                self.out.push_str(&"#".repeat(level));
                self.out.push(' ');
            }
            ("h1" | "h2" | "h3" | "h4" | "h5" | "h6", true) => self.blank_line(),
            (name, false) if INLINE.contains(&name) => {
                let sign = self.missing_of(inline_sign(name, attribute(body, "style").as_deref()));
                self.inline.push(!sign.is_empty());
                if !sign.is_empty() {
                    self.open(sign);
                }
            }
            (name, true) if INLINE.contains(&name) => {
                if self.inline.pop() == Some(true) {
                    self.close();
                }
            }
            ("pre", false) => {
                self.blank_line();
                self.out.push_str("```\n");
                self.preformatted = true;
            }
            ("pre", true) => {
                self.preformatted = false;
                self.newline();
                self.out.push_str("```");
                self.blank_line();
            }
            ("ul", false) => {
                self.blank_line_if_top_level();
                self.lists.push(None);
            }
            ("ol", false) => {
                self.blank_line_if_top_level();
                self.lists.push(Some(0));
            }
            ("ul" | "ol", true) => {
                self.lists.pop();
                if self.lists.is_empty() {
                    self.blank_line();
                }
            }
            ("li", false) => {
                self.newline();
                let depth = self.lists.len().saturating_sub(1);
                self.out.push_str(&"  ".repeat(depth));
                match self.lists.last_mut() {
                    Some(Some(count)) => {
                        *count += 1;
                        self.out.push_str(&format!("{count}. "));
                    }
                    _ => self.out.push_str("- "),
                }
            }
            ("blockquote", false) => {
                self.end_link();
                self.blank_line();
                self.quoting.push(self.out.len());
            }
            ("blockquote", true) => {
                self.end_link();
                if let Some(from) = self.quoting.pop() {
                    self.newline();
                    let quoted = self.out[from..]
                        .trim_end()
                        .lines()
                        .map(|line| {
                            if line.is_empty() {
                                ">".to_owned()
                            } else {
                                format!("> {line}")
                            }
                        })
                        .collect::<Vec<_>>()
                        .join("\n");
                    self.truncate_to(from);
                    self.out.push_str(&quoted);
                    self.fresh = false;
                }
                self.blank_line();
            }
            ("a", false) => {
                self.end_link();
                if let Some(href) = attribute(body, "href").filter(|href| !href.is_empty()) {
                    self.start_link(href);
                }
            }
            ("a", true) => self.end_link(),
            ("img", false) => {
                let alt = attribute(body, "alt").unwrap_or_default();
                let src = attribute(body, "src").unwrap_or_default();
                self.write_marks(self.marks_around_link());
                self.out.push_str(&format!("![{alt}]({src})"));
                self.fresh = false;
            }
            ("hr", _) => {
                self.blank_line();
                self.out.push_str("---");
                self.fresh = false;
                self.blank_line();
            }
            _ => {}
        }
    }

    fn end_cell(&mut self) {
        self.end_link();
        self.pause(0);
        let Some(from) = self.cell.take() else {
            return;
        };
        if self.row.is_none() {
            return;
        }
        let text = in_a_cell(&self.out[from..]).replace('|', "\\|");
        self.truncate_to(from);
        if let Some(row) = &mut self.row {
            row.push(text);
        }
    }

    fn end_row(&mut self) {
        self.end_cell();
        let Some(row) = self.row.take() else {
            return;
        };
        if row.is_empty() {
            return;
        }
        self.newline();
        self.out.push_str(&format!("| {} |", row.join(" | ")));
        if self.rows == 0 {
            self.out
                .push_str(&format!("\n|{}", " --- |".repeat(row.len())));
        }
        self.rows += 1;
        self.fresh = false;
        self.newline();
    }

    fn start_link(&mut self, href: String) {
        let code = self.marks.iter().position(|mark| mark.sign == "`");
        let marks_around = code.unwrap_or(self.marks.len());
        self.pause(marks_around);
        self.last_closed = None;
        self.link = Some(Link {
            href,
            from: self.out.len(),
            marks_around,
            closing_after: 0,
        });
    }

    fn end_link(&mut self) {
        let Some(link) = self.link.take() else {
            return;
        };
        self.pause(link.marks_around);
        let label = self.out[link.from..].trim();
        let label = if self.preformatted {
            label.to_owned()
        } else {
            label.split_ascii_whitespace().collect::<Vec<_>>().join(" ")
        };
        self.truncate_to(link.from);
        self.out.push_str(&format!("[{label}]({})", link.href));
        self.fresh = false;
        let first = link.marks_around.saturating_sub(link.closing_after);
        for at in (first..link.marks_around).rev() {
            let mark = self.marks.remove(at);
            self.write_closing(mark.sign);
        }
    }

    fn marks_around_link(&self) -> usize {
        self.link.as_ref().map_or(0, |link| link.marks_around)
    }

    fn has(&self, sign: &str) -> bool {
        self.marks.iter().any(|mark| mark.sign == sign)
    }

    fn missing_of(&self, sign: &'static str) -> &'static str {
        let bold = self.has("**") || self.has("***");
        let italic = self.has("*") || self.has("***");
        match sign {
            _ if self.in_code() || self.marks.len() == MOST_MARKS => "",
            "***" if bold && italic => "",
            "***" if bold => "*",
            "***" if italic => "**",
            "**" if bold => "",
            "*" if italic => "",
            "~~" if self.has("~~") => "",
            other => other,
        }
    }

    fn open(&mut self, sign: &'static str) {
        let follows = self.last_closed.take() == Some((sign, self.out.len()));
        if follows {
            self.truncate_to(self.out.len() - closing_of(sign).len());
        }
        self.marks.push(Mark {
            sign,
            written: follows,
        });
    }

    fn close(&mut self) {
        let around = self.marks_around_link();
        let in_link = self.link.is_some() && self.marks.len() == around;
        if let Some(link) = &mut self.link
            && in_link
        {
            if self.marks.last().is_some_and(|mark| mark.written) {
                link.closing_after += 1;
                return;
            }
            link.marks_around -= 1;
        }
        if let Some(mark) = self.marks.pop()
            && mark.written
        {
            self.write_closing(mark.sign);
            self.last_closed = Some((mark.sign, self.out.trim_end().len()));
        }
    }

    fn write_closing(&mut self, sign: &'static str) {
        let kept = self.out.trim_end().len();
        let space = self.out[kept..].to_owned();
        self.truncate_to(kept);
        self.out.push_str(closing_of(sign));
        self.out.push_str(&space);
    }

    fn write_marks(&mut self, upto: usize) -> bool {
        let mut wrote = false;
        for (at, mark) in self.marks.iter_mut().enumerate().take(upto) {
            if mark.written {
                continue;
            }
            mark.written = true;
            wrote = true;
            self.out.push_str(mark.sign);
            if let Some(link) = &mut self.link
                && at < link.marks_around
            {
                link.from = self.out.len();
            }
        }
        wrote
    }

    fn pause(&mut self, from: usize) {
        for at in (from..self.marks.len()).rev() {
            if self.marks[at].written {
                self.marks[at].written = false;
                self.write_closing(self.marks[at].sign);
            }
        }
    }

    fn pause_line(&mut self) {
        self.pause(self.marks_around_link());
    }

    fn text(&mut self, text: &str) {
        if self.skipping.is_some() {
            return;
        }
        if self.preformatted {
            self.out.push_str(&text.replace(HARD_SPACE, " "));
            self.fresh = text.ends_with('\n');
            return;
        }
        let text = if self.in_code() {
            collapsed(&text.replace(HARD_SPACE, " "))
        } else {
            collapsed(text)
        };
        let words = text.trim();
        let starts_line = self.at_line_start() && self.cell.is_none();
        if words.is_empty() && self.at_line_start() {
            return;
        }
        let (leading, rest) = text.split_at(text.len() - text.trim_start().len());
        for space in leading.chars() {
            if space != ' ' || !(self.at_line_start() || self.out.ends_with(' ')) {
                self.out.push(space);
            }
        }
        if words.is_empty() {
            return;
        }
        let starts_line = starts_line && !self.out.ends_with("# ");
        let marked = self.write_marks(self.marks.len());
        if self.in_code() {
            self.out.push_str(words);
        } else {
            let before = self.out.chars().next_back();
            let escaped = escaped(words, before, starts_line && !marked);
            self.out.push_str(&escaped);
        }
        self.fresh = false;
        self.out.push_str(&rest[words.len()..]);
    }

    fn in_code(&self) -> bool {
        self.preformatted || self.has("`")
    }

    fn at_line_start(&self) -> bool {
        self.fresh
    }

    fn truncate_to(&mut self, len: usize) {
        self.out.truncate(len);
        if let Some(link) = &mut self.link {
            link.from = link.from.min(len);
        }
        self.last_closed = self.last_closed.filter(|(_, at)| *at <= len);
        if let Some(from) = &mut self.cell {
            *from = (*from).min(len);
        }
        for from in self
            .quoting
            .iter_mut()
            .rev()
            .take_while(|from| **from > len)
        {
            *from = len;
        }
    }

    fn newline(&mut self) {
        self.pause_line();
        let trimmed = self.out.trim_end_matches(' ').len();
        self.truncate_to(trimmed);
        if !self.out.is_empty() && !self.out.ends_with('\n') {
            self.out.push('\n');
        }
        self.fresh = true;
    }

    fn blank_line(&mut self) {
        self.newline();
        if !self.out.is_empty() && !self.out.ends_with("\n\n") {
            self.out.push('\n');
        }
    }

    fn blank_line_if_top_level(&mut self) {
        if self.lists.is_empty() {
            self.blank_line();
        }
    }

    fn finish(mut self) -> String {
        self.end_link();
        self.end_row();
        self.newline();
        let mut lines: Vec<&str> = self.out.lines().map(str::trim_end).collect();
        lines.dedup_by(|a, b| a.is_empty() && b.is_empty());
        lines.join("\n").trim_end().to_owned()
    }
}

pub(crate) fn collapsed(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        if !c.is_ascii_whitespace() {
            out.push(c);
        } else if !out.ends_with(' ') {
            out.push(' ');
        }
    }
    out
}

fn in_a_cell(text: &str) -> String {
    let mut cell = String::new();
    let mut fenced = false;
    for line in text.lines().map(str::trim).filter(|line| !line.is_empty()) {
        if !cell.is_empty() {
            cell.push_str(if fenced { " " } else { "<br>" });
        }
        if line == "```" {
            fenced = !fenced;
        }
        cell.push_str(line);
    }
    cell
}

fn escaped(words: &str, before: Option<char>, starts_line: bool) -> String {
    let last_angle = words.rfind('>');
    let last_link = words.rfind("](");
    let mut out = String::with_capacity(words.len());
    let mut before = before;
    let mut at = 0;
    while let Some(c) = words[at..].chars().next() {
        let rest = &words[at..];
        if before.is_none_or(char::is_whitespace) || at == 0 {
            let word = rest.split(char::is_whitespace).next().unwrap_or(rest);
            if word.contains("://") || word.contains("www.") {
                out.push_str(word);
                at += word.len();
                before = word.chars().next_back();
                continue;
            }
        }
        let run = match c {
            '*' | '_' | '~' | '#' => rest.len() - rest.trim_start_matches(c).len(),
            _ => c.len_utf8(),
        };
        let after = rest[run..].chars().next();
        let first = at == 0 && starts_line;
        let blanks =
            before.is_none_or(char::is_whitespace) && after.map_or(run > 2, char::is_whitespace);
        let marks = match c {
            '*' => first || !blanks,
            '_' => {
                let inside_a_word = before.is_some_and(char::is_alphanumeric)
                    && after.is_some_and(char::is_alphanumeric);
                !blanks && !inside_a_word
            }
            '~' => run > 1,
            '`' => true,
            '#' => first && run <= 6 && after.is_none_or(char::is_whitespace),
            '>' => first,
            '<' => {
                after.is_some_and(|c| c.is_ascii_alphabetic() || "/!?".contains(c))
                    && last_angle > Some(at)
            }
            '[' => last_link > Some(at),
            '&' => names_a_sign(rest),
            '\\' => after.is_none_or(|c| c.is_ascii_punctuation()),
            _ => false,
        };
        match (marks, c) {
            (false, _) => out.push_str(&rest[..run]),
            (true, '#') => {
                out.push('\\');
                out.push_str(&rest[..run]);
            }
            (true, _) => {
                for _ in 0..run {
                    out.push('\\');
                    out.push(c);
                }
            }
        }
        before = Some(c);
        at += run;
    }
    out
}

fn names_a_sign(text: &str) -> bool {
    text.char_indices()
        .take(12)
        .find(|(_, c)| *c == ';')
        .is_some_and(|(end, _)| decode_entities(&text[..=end]) != text[..=end])
}

fn rule_of(style: &str, property: &str) -> Option<String> {
    style
        .split(';')
        .filter_map(|rule| rule.split_once(':'))
        .find(|(key, _)| key.trim() == property)
        .map(|(_, value)| value.trim().to_owned())
}

fn inline_sign(name: &str, style: Option<&str>) -> &'static str {
    let style = style.unwrap_or_default().to_ascii_lowercase();
    let weight = rule_of(&style, "font-weight");
    let bold = match (name, weight.as_deref()) {
        ("b" | "strong", Some("normal" | "400" | "300" | "200" | "100")) => false,
        ("b" | "strong", _) => true,
        (_, Some("bold" | "bolder" | "600" | "700" | "800" | "900")) => true,
        _ => false,
    };
    let slant = rule_of(&style, "font-style");
    let italic = match (name, slant.as_deref()) {
        ("i" | "em", Some("normal")) => false,
        ("i" | "em", _) => true,
        (_, Some("italic" | "oblique")) => true,
        _ => false,
    };
    match (name, bold, italic) {
        ("code", _, _) => "`",
        ("s" | "del" | "strike", _, _) => "~~",
        ("sub", _, _) => "<sub>",
        ("sup", _, _) => "<sup>",
        (_, true, true) => "***",
        (_, true, false) => "**",
        (_, false, true) => "*",
        _ => "",
    }
}

fn closing_of(sign: &'static str) -> &'static str {
    match sign {
        "<sub>" => "</sub>",
        "<sup>" => "</sup>",
        alike => alike,
    }
}

pub(crate) fn attribute(tag: &str, name: &str) -> Option<String> {
    let lower = tag.to_ascii_lowercase();
    let wanted = format!("{name}=");
    let at = lower
        .match_indices(&wanted)
        .map(|(at, _)| at)
        .find(|at| lower[..*at].ends_with(char::is_whitespace))
        .map(|at| at + wanted.len())?;
    let rest = &tag[at..];
    let value = match rest.chars().next()? {
        quote @ ('"' | '\'') => rest[1..].split(quote).next()?,
        _ => rest.split(char::is_whitespace).next()?,
    };
    Some(decode_entities(value))
}

const NAMED_ENTITIES: [(&str, char); 198] = [
    ("iexcl", '¡'),
    ("cent", '¢'),
    ("pound", '£'),
    ("euro", '€'),
    ("yen", '¥'),
    ("sect", '§'),
    ("copy", '©'),
    ("laquo", '«'),
    ("reg", '®'),
    ("deg", '°'),
    ("plusmn", '±'),
    ("micro", 'µ'),
    ("para", '¶'),
    ("middot", '·'),
    ("raquo", '»'),
    ("frac12", '½'),
    ("iquest", '¿'),
    ("times", '×'),
    ("divide", '÷'),
    ("ndash", '–'),
    ("mdash", '—'),
    ("lsquo", '‘'),
    ("rsquo", '’'),
    ("ldquo", '“'),
    ("rdquo", '”'),
    ("hellip", '…'),
    ("trade", '™'),
    ("bull", '•'),
    ("Agrave", 'À'),
    ("Aacute", 'Á'),
    ("Acirc", 'Â'),
    ("Atilde", 'Ã'),
    ("Auml", 'Ä'),
    ("Aring", 'Å'),
    ("AElig", 'Æ'),
    ("Ccedil", 'Ç'),
    ("Egrave", 'È'),
    ("Eacute", 'É'),
    ("Ecirc", 'Ê'),
    ("Euml", 'Ë'),
    ("Igrave", 'Ì'),
    ("Iacute", 'Í'),
    ("Icirc", 'Î'),
    ("Iuml", 'Ï'),
    ("Ntilde", 'Ñ'),
    ("Ograve", 'Ò'),
    ("Oacute", 'Ó'),
    ("Ocirc", 'Ô'),
    ("Otilde", 'Õ'),
    ("Ouml", 'Ö'),
    ("Oslash", 'Ø'),
    ("Ugrave", 'Ù'),
    ("Uacute", 'Ú'),
    ("Ucirc", 'Û'),
    ("Uuml", 'Ü'),
    ("szlig", 'ß'),
    ("agrave", 'à'),
    ("aacute", 'á'),
    ("acirc", 'â'),
    ("atilde", 'ã'),
    ("auml", 'ä'),
    ("aring", 'å'),
    ("aelig", 'æ'),
    ("ccedil", 'ç'),
    ("egrave", 'è'),
    ("eacute", 'é'),
    ("ecirc", 'ê'),
    ("euml", 'ë'),
    ("igrave", 'ì'),
    ("iacute", 'í'),
    ("icirc", 'î'),
    ("iuml", 'ï'),
    ("ntilde", 'ñ'),
    ("ograve", 'ò'),
    ("oacute", 'ó'),
    ("ocirc", 'ô'),
    ("otilde", 'õ'),
    ("ouml", 'ö'),
    ("oslash", 'ø'),
    ("ugrave", 'ù'),
    ("uacute", 'ú'),
    ("ucirc", 'û'),
    ("uuml", 'ü'),
    ("yacute", 'ý'),
    ("Alpha", 'Α'),
    ("Beta", 'Β'),
    ("Gamma", 'Γ'),
    ("Delta", 'Δ'),
    ("Epsilon", 'Ε'),
    ("Zeta", 'Ζ'),
    ("Eta", 'Η'),
    ("Theta", 'Θ'),
    ("Iota", 'Ι'),
    ("Kappa", 'Κ'),
    ("Lambda", 'Λ'),
    ("Mu", 'Μ'),
    ("Nu", 'Ν'),
    ("Xi", 'Ξ'),
    ("Omicron", 'Ο'),
    ("Pi", 'Π'),
    ("Rho", 'Ρ'),
    ("Sigma", 'Σ'),
    ("Tau", 'Τ'),
    ("Upsilon", 'Υ'),
    ("Phi", 'Φ'),
    ("Chi", 'Χ'),
    ("Psi", 'Ψ'),
    ("Omega", 'Ω'),
    ("alpha", 'α'),
    ("beta", 'β'),
    ("gamma", 'γ'),
    ("delta", 'δ'),
    ("epsilon", 'ε'),
    ("zeta", 'ζ'),
    ("eta", 'η'),
    ("theta", 'θ'),
    ("iota", 'ι'),
    ("kappa", 'κ'),
    ("lambda", 'λ'),
    ("mu", 'μ'),
    ("nu", 'ν'),
    ("xi", 'ξ'),
    ("omicron", 'ο'),
    ("pi", 'π'),
    ("rho", 'ρ'),
    ("sigmaf", 'ς'),
    ("sigma", 'σ'),
    ("tau", 'τ'),
    ("upsilon", 'υ'),
    ("phi", 'φ'),
    ("chi", 'χ'),
    ("psi", 'ψ'),
    ("omega", 'ω'),
    ("thetasym", 'ϑ'),
    ("upsih", 'ϒ'),
    ("piv", 'ϖ'),
    ("larr", '←'),
    ("uarr", '↑'),
    ("rarr", '→'),
    ("darr", '↓'),
    ("harr", '↔'),
    ("crarr", '↵'),
    ("lArr", '⇐'),
    ("uArr", '⇑'),
    ("rArr", '⇒'),
    ("dArr", '⇓'),
    ("hArr", '⇔'),
    ("sup1", '¹'),
    ("sup2", '²'),
    ("sup3", '³'),
    ("frac14", '¼'),
    ("frac34", '¾'),
    ("not", '¬'),
    ("fnof", 'ƒ'),
    ("prime", '′'),
    ("Prime", '″'),
    ("forall", '∀'),
    ("part", '∂'),
    ("exist", '∃'),
    ("empty", '∅'),
    ("nabla", '∇'),
    ("isin", '∈'),
    ("notin", '∉'),
    ("ni", '∋'),
    ("prod", '∏'),
    ("sum", '∑'),
    ("minus", '−'),
    ("lowast", '∗'),
    ("radic", '√'),
    ("prop", '∝'),
    ("infin", '∞'),
    ("ang", '∠'),
    ("and", '∧'),
    ("or", '∨'),
    ("cap", '∩'),
    ("cup", '∪'),
    ("int", '∫'),
    ("there4", '∴'),
    ("sim", '∼'),
    ("cong", '≅'),
    ("asymp", '≈'),
    ("ne", '≠'),
    ("equiv", '≡'),
    ("le", '≤'),
    ("ge", '≥'),
    ("sub", '⊂'),
    ("sup", '⊃'),
    ("nsub", '⊄'),
    ("sube", '⊆'),
    ("supe", '⊇'),
    ("oplus", '⊕'),
    ("otimes", '⊗'),
    ("perp", '⊥'),
    ("sdot", '⋅'),
    ("lceil", '⌈'),
    ("rceil", '⌉'),
    ("lfloor", '⌊'),
    ("rfloor", '⌋'),
];

fn named_entity(name: &str) -> Option<char> {
    NAMED_ENTITIES
        .iter()
        .find(|(known, _)| *known == name)
        .map(|(_, c)| *c)
}

pub(crate) fn decode_entities(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find('&') {
        out.push_str(&rest[..at]);
        let after = &rest[at + 1..];
        let Some(end) = after.bytes().take(11).position(|byte| byte == b';') else {
            out.push('&');
            rest = after;
            continue;
        };
        let entity = &after[..end];
        let decoded = match entity {
            "amp" => Some('&'),
            "lt" => Some('<'),
            "gt" => Some('>'),
            "quot" => Some('"'),
            "apos" => Some('\''),
            "nbsp" => Some(HARD_SPACE),
            _ => match entity.strip_prefix('#') {
                Some(number) => match number.strip_prefix(['x', 'X']) {
                    Some(hex) => u32::from_str_radix(hex, 16).ok(),
                    None => number.parse().ok(),
                }
                .and_then(char::from_u32),
                None => named_entity(entity),
            },
        };
        match decoded {
            Some(c) => {
                out.push(c);
                rest = &after[end + 1..];
            }
            None => {
                out.push('&');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
#[path = "markdown_test.rs"]
mod tests;

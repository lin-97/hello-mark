use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd};
use ropey::Rope;
use std::{borrow::Cow, ops::Range, sync::Arc};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Face {
    pub bold: bool,
    pub italic: bool,
    pub code: bool,
    pub link: bool,
    pub strike: bool,
    pub underline: bool,
}

#[derive(Debug)]
pub struct Span {
    pub source: Range<usize>,
    /// Insertion point after any closing delimiters at this visible edge.
    pub after: usize,
    pub visible: Range<usize>,
    pub face: Face,
}

/// All offsets are UTF-8 bytes relative to the source line. Editing an earlier
/// line never invalidates the glyph-to-source maps of later rows.
#[derive(Debug)]
pub struct Cell {
    pub range: Range<usize>,
    pub text: String,
    pub spans: Vec<Span>,
    pub images: Vec<(Range<usize>, String)>,
}

impl Cell {
    fn push(&mut self, line: &str, source: Range<usize>, face: Face) {
        if source.is_empty() {
            return;
        }
        let start = self.text.len();
        self.text.push_str(&line[source.clone()]);
        self.spans.push(Span {
            after: source.end,
            source,
            visible: start..self.text.len(),
            face,
        });
    }

    pub fn parse(line: &str, range: Range<usize>, literal: bool) -> Self {
        let mut cell = Self {
            range: range.clone(),
            text: String::new(),
            spans: vec![],
            images: vec![],
        };
        let raw = &line[range.clone()];
        if literal || !raw.contains(['*', '_', '`', '[', '~', '<', '\\']) {
            cell.push(line, range, Face::default());
            return cell;
        }
        // Sentinels keep leading and trailing spaces and prevent the block
        // parser from interpreting a cell as a heading, list or fence.
        let input = format!("x {raw} x");
        let mut face = Face::default();
        let mut parents = Vec::new();
        for (event, bytes) in
            Parser::new_ext(&input, Options::ENABLE_STRIKETHROUGH).into_offset_iter()
        {
            let start = range.start + bytes.start.saturating_sub(2);
            let end = range.start + bytes.end.saturating_sub(2).min(raw.len());
            match event {
                Event::Start(Tag::Image { dest_url, .. }) => {
                    cell.images.push((start..end, dest_url.into_string()));
                }
                Event::Start(
                    tag @ (Tag::Strong | Tag::Emphasis | Tag::Strikethrough | Tag::Link { .. }),
                ) => {
                    parents.push(face);
                    match tag {
                        Tag::Strong => face.bold = true,
                        Tag::Emphasis => face.italic = true,
                        Tag::Strikethrough => face.strike = true,
                        Tag::Link { .. } => face.link = true,
                        _ => unreachable!(),
                    }
                }
                Event::End(
                    TagEnd::Strong | TagEnd::Emphasis | TagEnd::Strikethrough | TagEnd::Link,
                ) => {
                    if let Some(last) = cell.spans.last_mut()
                        && last.source.start >= start
                    {
                        last.after = end;
                    }
                    face = parents.pop().unwrap();
                }
                Event::Code(_) => {
                    let ticks = line[start..end].bytes().take_while(|c| *c == b'`').count();
                    cell.push(
                        line,
                        start + ticks..end - ticks,
                        Face { code: true, ..face },
                    );
                    if let Some(last) = cell.spans.last_mut() {
                        last.after = end;
                    }
                }
                Event::InlineHtml(t)
                    if t.as_ref() == "<u>" && line[end..range.end].contains("</u>") =>
                {
                    face.underline = true;
                }
                Event::InlineHtml(t) if t.as_ref() == "</u>" && face.underline => {
                    if let Some(last) = cell.spans.last_mut()
                        && last.after == start
                    {
                        last.after = end;
                    }
                    face.underline = false;
                }
                Event::InlineHtml(t) if let Some((src, alt)) = html_img(t.as_ref()) => {
                    cell.images.push((start..end, src));
                    if let Some(alt) = alt {
                        let a = start + alt.start;
                        let b = start + alt.end;
                        cell.push(line, a..b, face);
                        if let Some(last) = cell.spans.last_mut() {
                            last.after = end;
                        }
                    }
                }
                Event::Text(_) | Event::InlineHtml(_) => cell.push(line, start..end, face),
                _ => {}
            }
        }
        cell
    }

    pub fn visible(&self, source: usize) -> usize {
        for span in &self.spans {
            if source <= span.source.end {
                return span.visible.start + source.saturating_sub(span.source.start);
            }
        }
        self.text.len()
    }

    // Prefer the inside of a styled span at both edges. A selection of
    // “world” should leave both pairs of ** untouched on replacement.
    pub fn source(&self, visible: usize) -> usize {
        for (range, _) in &self.images {
            let a = self.visible(range.start);
            let b = self.visible(range.end);
            if (a..=b).contains(&visible) {
                return if visible - a < b - visible {
                    range.start
                } else {
                    range.end
                };
            }
        }
        let mut result = self.range.start;
        for span in &self.spans {
            if visible >= span.visible.start && visible <= span.visible.end {
                result = span.source.start + visible - span.visible.start;
                if span.face != Face::default() || visible < span.visible.end {
                    break;
                }
            }
        }
        result
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Alignment {
    Left,
    Center,
    Right,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Quote {
    pub depth: usize,
    pub body: usize,
}

impl Quote {
    pub fn parse(line: &str) -> Self {
        let mut rest = line;
        let mut depth = 0;
        while let Some(inner) = rest.strip_prefix('>') {
            depth += 1;
            rest = inner.strip_prefix([' ', '\t']).unwrap_or(inner);
        }
        Self {
            depth,
            body: line.len() - rest.len(),
        }
    }

    pub fn outer(self, line: &str) -> usize {
        line[..self.body].rfind('>').unwrap_or(0)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ListItem {
    pub quote: Quote,
    pub indent: usize,
    pub body: usize,
    pub number: Option<u32>,
    pub checked: Option<bool>,
}

impl ListItem {
    fn parse(line: &str, quote: Quote) -> Option<Self> {
        let s = line[quote.body..].trim_start_matches([' ', '\t']);
        let indent = line.len() - s.len() - quote.body;
        let digits = s.bytes().take_while(u8::is_ascii_digit).count();
        let number = if digits == 0 && ["- ", "+ ", "* "].iter().any(|p| s.starts_with(p)) {
            None
        } else if (1..=9).contains(&digits)
            && (s[digits..].starts_with(". ") || s[digits..].starts_with(") "))
        {
            Some(s[..digits].parse().ok()?)
        } else {
            return None;
        };
        let body = quote.body + indent + digits + 2;
        let checked = match line.as_bytes()[body..].get(..4) {
            Some(b"[ ] ") => Some(false),
            Some(b"[x] " | b"[X] ") => Some(true),
            _ => None,
        };
        Some(Self {
            quote,
            indent,
            body: body + if checked.is_some() { 4 } else { 0 },
            number,
            checked,
        })
    }
    pub fn continuation(self, line: &str) -> String {
        let mut prefix = line[..self.body].to_owned();
        if self.checked.is_some() {
            prefix.replace_range(self.body - 3..self.body - 2, " ");
        }
        if let Some(n) = self.number {
            let start = self.quote.body + self.indent;
            let digits = prefix[start..]
                .bytes()
                .take_while(u8::is_ascii_digit)
                .count();
            prefix.replace_range(start..start + digits, &(n + 1).to_string());
        }
        prefix
    }
    pub fn left(self) -> f32 {
        let marker = if let Some(n) = self.number {
            22. + n.max(1).ilog10().min(8) as f32 * 10.
        } else {
            22.
        };
        self.indent as f32 * 9. + marker
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Kind {
    Text,
    Heading(usize),
    Quote(Quote),
    List(ListItem),
    Table {
        widths: Arc<[f32]>,
        align: Arc<[Alignment]>,
        header: bool,
    },
    Code {
        fence: usize,
        first: bool,
        last: bool,
        empty: bool,
    },
    Rule,
    Hidden,
}

impl Kind {
    pub fn table(&self) -> bool {
        matches!(self, Self::Table { .. })
    }
    pub fn cells(&self, line: &str) -> Vec<Cell> {
        match self {
            Self::Table { .. } => columns(line)
                .into_iter()
                .map(|r| Cell::parse(line, r, false))
                .collect(),
            Self::Hidden => vec![],
            Self::Code { empty: true, .. } => vec![Cell::parse(line, 0..0, true)],
            _ => {
                let start = match self {
                    Self::Heading(level) => level + 1,
                    Self::List(item) => item.body,
                    Self::Quote(q) => q.body,
                    _ => 0,
                };
                vec![Cell::parse(
                    line,
                    start..line.len(),
                    matches!(self, Self::Code { .. }),
                )]
            }
        }
    }

    pub fn estimate(&self, code_line: f32) -> f32 {
        match self {
            Self::Heading(1) => 62.,
            Self::Heading(_) => 48.,
            Self::Table { .. } => 40.,
            Self::Code { first, last, .. } => {
                code_line + if *first { 12. } else { 0. } + if *last { 12. } else { 0. }
            }
            Self::Rule => 28.,
            Self::Hidden => 0.,
            _ => 30.,
        }
    }
}

pub fn simple(line: &str) -> Kind {
    let level = line.bytes().take_while(|c| *c == b'#').count();
    if (1..=6).contains(&level) && line.as_bytes().get(level) == Some(&b' ') {
        return Kind::Heading(level);
    }
    let quote = Quote::parse(line);
    if is_rule(line) {
        Kind::Rule
    } else if let Some(item) = ListItem::parse(line, quote) {
        Kind::List(item)
    } else if quote.depth != 0 {
        Kind::Quote(quote)
    } else {
        Kind::Text
    }
}

fn is_rule(line: &str) -> bool {
    let s = line.trim();
    let mut chars = s.chars();
    let Some(marker) = chars.next().filter(|c| matches!(c, '-' | '*' | '_')) else {
        return false;
    };
    let mut n = 1;
    for c in chars {
        if c == marker {
            n += 1;
        } else if !matches!(c, ' ' | '\t') {
            return false;
        }
    }
    n >= 3
}

pub fn raw_columns(line: &str) -> Vec<Range<usize>> {
    let mut ranges = Vec::new();
    let mut start = 0;
    let mut escaped = false;
    for (i, ch) in line.bytes().enumerate() {
        if ch == b'|' && !escaped {
            if start > 0 || !line[..i].trim().is_empty() {
                ranges.push(start..i)
            }
            start = i + 1;
        }
        escaped = ch == b'\\' && !escaped;
    }
    if start == 0 || !line[start..].trim().is_empty() {
        ranges.push(start..line.len())
    }
    ranges
}

pub fn columns(line: &str) -> Vec<Range<usize>> {
    let mut ranges = raw_columns(line);
    for range in &mut ranges {
        let s = &line[range.clone()];
        let leading = s.len() - s.trim_start_matches([' ', '\t']).len();
        let trimmed = s.trim_matches([' ', '\t']);
        range.start += if trimmed.is_empty() {
            leading.min(1)
        } else {
            leading
        };
        range.end = range.start + trimmed.len();
    }
    ranges
}

pub fn line(text: &Rope, row: usize) -> String {
    let mut s = text.line(row).to_string();
    s.truncate(s.trim_end_matches(['\r', '\n']).len());
    s
}

pub fn fence_info(line: &str) -> Option<(&str, Range<usize>)> {
    let s = line.trim_start();
    let ch = s.as_bytes().first()?;
    if !matches!(ch, b'`' | b'~') {
        return None;
    }
    let count = s.bytes().take_while(|c| c == ch).count();
    if count < 3 {
        return None;
    }
    let info = s[count..].trim_start();
    let start = line.len() - info.len();
    Some((
        &s[..count],
        start..start + info.split_whitespace().next().unwrap_or("").len(),
    ))
}

#[derive(Default)]
pub struct Index {
    pub rows: Vec<Kind>,
    pub headings: Vec<(usize, usize, String)>,
}

impl Index {
    pub fn build(text: &Rope) -> Self {
        Self::parse_from(text, 0, |_| false)
    }

    fn boundary(&self, i: usize) -> bool {
        !matches!(
            self.rows.get(i),
            Some(Kind::Code { .. } | Kind::Table { header: false, .. })
        ) && (!matches!(self.rows.get(i), Some(Kind::Hidden))
            || matches!(self.rows.get(i + 1), Some(Kind::Code { first: true, .. })))
    }

    // Reparse from a known block boundary. A new delimiter can promote the
    // previous text row to a table header. Stop when both parsers have left
    // any open table or fence and reached the same unchanged suffix.
    pub fn update(&mut self, text: &Rope, first: usize, old_end: usize) {
        let delta = text.len_lines() as isize - self.rows.len() as isize;
        let mut from = first.saturating_sub(1);
        while from > 0 && !self.boundary(from) {
            from -= 1
        }
        let parsed = Self::parse_from(text, from, |row| {
            let old = row as isize - delta;
            old > old_end as isize && self.boundary(old as usize)
        });
        let until = ((from + parsed.rows.len()) as isize - delta) as usize;
        let a = self.headings.partition_point(|h| h.0 < from);
        let b = self.headings.partition_point(|h| h.0 < until);
        if delta != 0 {
            for h in &mut self.headings[b..] {
                h.0 = h.0.checked_add_signed(delta).unwrap();
            }
            for row in &mut self.rows[until..] {
                if let Kind::Code { fence, .. } = row {
                    *fence = fence.checked_add_signed(delta).unwrap()
                }
            }
        }
        self.headings.splice(a..b, parsed.headings);
        self.rows.splice(from..until, parsed.rows);
    }

    fn parse_from(text: &Rope, mut i: usize, stop: impl Fn(usize) -> bool) -> Self {
        let mut index = Self::default();
        let len = text.len_lines();
        // Walk the rope once. Lines wholly inside a chunk borrow its bytes.
        let mut lines = text.lines_at(i).map(Cow::<str>::from).peekable();
        while i < len && !stop(i) {
            let current = lines.next().unwrap();
            let raw = current.trim_end_matches(['\r', '\n']);
            if let Some((marker, _)) = fence_info(raw) {
                let mut end = i + 1;
                for body in lines.by_ref() {
                    let s = body.trim();
                    if s.starts_with(marker) && s.bytes().all(|b| b == marker.as_bytes()[0]) {
                        break;
                    }
                    end += 1;
                }
                // In a closed empty block the insertion point is just before
                // the closing fence. No synthetic newline goes into the file.
                if end == i + 1 && end < len {
                    index.rows.push(Kind::Hidden);
                    index.rows.push(Kind::Code {
                        fence: i,
                        first: true,
                        last: true,
                        empty: true,
                    });
                    i = end + 1;
                    continue;
                }
                // Keep an unfinished opening fence writable until Enter.
                if end > i + 1 {
                    index.rows.push(Kind::Hidden);
                    for k in i + 1..end {
                        index.rows.push(Kind::Code {
                            fence: i,
                            first: k == i + 1,
                            last: k + 1 == end,
                            empty: false,
                        });
                    }
                    if end < len {
                        index.rows.push(Kind::Hidden)
                    }
                    i = (end + 1).min(len);
                    continue;
                }
            }
            if raw.contains('|')
                && let Some(next) = lines.peek()
            {
                let header = columns(raw);
                let sep = next.trim_end_matches(['\r', '\n']);
                let rule = columns(sep);
                if sep.contains('|')
                    && header.len() == rule.len()
                    && !header.is_empty()
                    && rule.iter().all(|r| {
                        let s = sep[r.clone()].trim_matches(':');
                        !s.is_empty() && s.bytes().all(|c| c == b'-')
                    })
                {
                    let cols = header.len();
                    let align: Arc<[Alignment]> = rule
                        .iter()
                        .map(|r| {
                            let s = &sep[r.clone()];
                            match (s.starts_with(':'), s.ends_with(':')) {
                                (true, true) => Alignment::Center,
                                (_, true) => Alignment::Right,
                                _ => Alignment::Left,
                            }
                        })
                        .collect();
                    let mut weights = vec![5_f32; cols];
                    let mut measure = |line: &str, ranges: Vec<Range<usize>>| {
                        for (weight, range) in weights.iter_mut().zip(ranges) {
                            *weight = weight.max(line[range].chars().take(17).count() as f32);
                        }
                    };
                    measure(raw, header);
                    lines.next(); // consume the delimiter only after recognizing a table
                    let mut end = i + 2;
                    while let Some(next) = lines.peek() {
                        let body = next.trim_end_matches(['\r', '\n']);
                        if !body.contains('|') {
                            break;
                        }
                        let ranges = columns(body);
                        if ranges.len() != cols {
                            break;
                        }
                        if end - i < 10 {
                            measure(body, ranges);
                        }
                        lines.next();
                        end += 1;
                    }
                    let total: f32 = weights.iter().sum();
                    let widths: Arc<[f32]> = weights.iter().map(|w| w / total).collect();
                    index.rows.push(Kind::Table {
                        widths: widths.clone(),
                        align: align.clone(),
                        header: true,
                    });
                    index.rows.push(Kind::Hidden);
                    index.rows.extend((i + 2..end).map(|_| Kind::Table {
                        widths: widths.clone(),
                        align: align.clone(),
                        header: false,
                    }));
                    i = end;
                    continue;
                }
            }
            let kind = simple(raw);
            if let Kind::Heading(level) = kind {
                index
                    .headings
                    .push((i, level, kind.cells(raw).remove(0).text));
            }
            index.rows.push(kind);
            i += 1;
        }
        index
    }
}

/// Read `src` / `alt` from an HTML `<img>` tag. Ranges are byte offsets into `tag`.
fn html_img(tag: &str) -> Option<(String, Option<Range<usize>>)> {
    let bytes = tag.as_bytes();
    if bytes.len() < 4 || !tag[..4].eq_ignore_ascii_case("<img") {
        return None;
    }
    match bytes.get(4) {
        Some(b' ' | b'\t' | b'\n' | b'\r' | b'/' | b'>') => {}
        _ => return None,
    }
    let src = html_attr(tag, "src")?;
    let alt = html_attr(tag, "alt");
    Some((tag[src].to_owned(), alt))
}

fn html_attr(tag: &str, name: &str) -> Option<Range<usize>> {
    let lower = tag.to_ascii_lowercase();
    let key = format!("{name}=");
    let mut from = 0;
    while let Some(rel) = lower[from..].find(&key) {
        let at = from + rel;
        let prev = lower[..at].chars().next_back();
        if prev.is_some_and(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') {
            from = at + 1;
            continue;
        }
        let mut value = at + key.len();
        let bytes = tag.as_bytes();
        let quote = *bytes.get(value)?;
        if quote == b'"' || quote == b'\'' {
            value += 1;
            let end = tag[value..].find(quote as char)? + value;
            return Some(value..end);
        }
        let end = tag[value..]
            .find(|c: char| c.is_ascii_whitespace() || c == '>')
            .map_or(tag.len(), |i| value + i);
        if end > value {
            return Some(value..end);
        }
        return None;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn thematic_breaks_are_rules() {
        for line in ["---", "***", "___", "- - -", "  ***  "] {
            assert_eq!(simple(line), Kind::Rule, "{line}");
        }
        assert!(matches!(simple("- item"), Kind::List(_)));
        assert_eq!(simple("--"), Kind::Text);
        assert_eq!(simple("| --- |"), Kind::Text);
        assert!(matches!(simple("> ---"), Kind::Quote(_)));
        let index = Index::build(&Rope::from_str("上\n---\n下"));
        assert_eq!(index.rows[1], Kind::Rule);
    }

    #[test]
    fn markup_boundaries() {
        let raw = "甲 **world** 乙 [链接](url) `foo`";
        let cell = Kind::Text.cells(raw).remove(0);
        assert_eq!(cell.text, "甲 world 乙 链接 foo");
        for word in ["world", "链接", "foo"] {
            let start = cell.text.find(word).unwrap();
            assert_eq!(
                &raw[cell.source(start)..cell.source(start + word.len())],
                word
            );
        }
    }
    #[test]
    fn tables_and_fences() {
        let raw = "|a|b|\n|--|--|\n|x\\|y| **字** |\n~~~rust\n# heading\n~~~\n## 外";
        let index = Index::build(&Rope::from_str(raw));
        assert!(index.rows[2].table());
        assert_eq!(
            index.rows[2].cells(raw.lines().nth(2).unwrap())[1].text,
            "字"
        );
        assert_eq!(index.headings, [(6, 2, "外".into())]);
        assert_eq!(index.rows.len(), 7);
    }
    #[test]
    fn html_img_tags_become_pictures() {
        let url = "https://www.runoob.com/wp-content/uploads/2013/12/249d73d5-5b6e-4530-9245-211959e6aeef.webp";
        let raw = format!(
            r#"<img src="{url}" alt="Java / JDK / JRE / JVM 关系示意" width="544">"#
        );
        let cell = Kind::Text.cells(&raw).remove(0);
        assert_eq!(cell.images.len(), 1);
        assert_eq!(cell.images[0].1, url);
        assert_eq!(cell.text, "Java / JDK / JRE / JVM 关系示意");
        assert!(html_img("<imagine src=\"x\">").is_none());
        let tag = "<IMG SRC='a.png' ALT=图>";
        let (src, alt) = html_img(tag).unwrap();
        assert_eq!(src, "a.png");
        assert_eq!(&tag[alt.unwrap()], "图");
    }
}

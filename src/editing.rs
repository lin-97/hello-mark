use crate::{
    document::{Document, Selection},
    markdown::{Kind, Quote, fence_info, simple},
};
use std::ops::Range;

#[derive(Clone, Copy, PartialEq)]
pub enum Block {
    Paragraph,
    Heading(usize),
    Quote,
    Unordered,
    Ordered,
    Task,
}

impl Block {
    fn prefix(self, number: usize) -> String {
        match self {
            Self::Paragraph => String::new(),
            Self::Heading(n) => format!("{} ", "#".repeat(n)),
            Self::Quote => "> ".into(),
            Self::Unordered => "- ".into(),
            Self::Ordered => format!("{number}. "),
            Self::Task => "- [ ] ".into(),
        }
    }
}

// Keep indentation independent of the list or heading marker.
fn block(raw: &str, style: Block) -> (Block, usize, usize) {
    if style == Block::Quote {
        let q = Quote::parse(raw);
        return if q.depth > 0 {
            (Block::Quote, q.outer(raw), q.body)
        } else {
            (Block::Paragraph, 0, 0)
        };
    }
    match simple(raw) {
        Kind::Heading(n) => (Block::Heading(n), 0, n + 1),
        Kind::Quote(q) => (
            Block::Quote,
            if style == Block::Paragraph {
                q.outer(raw)
            } else {
                q.body
            },
            q.body,
        ),
        Kind::List(item) => {
            let kind = if item.checked.is_some() {
                Block::Task
            } else if item.number.is_some() {
                Block::Ordered
            } else {
                Block::Unordered
            };
            (kind, item.quote.body + item.indent, item.body)
        }
        _ => (Block::Paragraph, 0, 0),
    }
}

impl Document {
    fn selected_rows(&self) -> Range<usize> {
        let r = self.selection.range();
        let first = self.text.byte_to_line(r.start);
        let last = self.text.byte_to_line(r.end);
        let at_next = last > first && r.end == self.base(last);
        first..last + usize::from(!at_next)
    }

    pub fn format_rows(&mut self, style: Block) -> Option<usize> {
        let rows = self.selected_rows();
        if rows.clone().any(|i| {
            matches!(
                self.kind(i),
                Kind::Table { .. } | Kind::Code { .. } | Kind::Hidden | Kind::Rule
            )
        }) {
            return Some(self.row());
        }
        let toggle = rows.clone().all(|i| block(&self.raw(i), style).0 == style);
        let start = self.base(rows.start);
        let end = self.base(rows.end - 1) + self.raw(rows.end - 1).len();
        let mut body = String::new();
        let mut selection = self.selection;
        for (number, row) in rows.clone().enumerate() {
            let raw = self.raw(row);
            let (_, indent, old) = block(&raw, style);
            let prefix = if toggle {
                String::new()
            } else {
                style.prefix(number + 1)
            };
            let new_start = start + body.len() + indent + prefix.len();
            let base = self.base(row);
            let shift = |p: usize| new_start + p.saturating_sub(base + old);
            if self.text.byte_to_line(self.selection.head) == row {
                selection.head = shift(self.selection.head)
            }
            if self.text.byte_to_line(self.selection.anchor) == row {
                selection.anchor = shift(self.selection.anchor)
            }
            body.push_str(&raw[..indent]);
            body.push_str(&prefix);
            body.push_str(&raw[old..]);
            if row + 1 < rows.end {
                body.push_str(self.eol(row))
            }
        }
        if self.selection.head > end {
            selection.head = start + body.len() + self.selection.head - end
        }
        if self.selection.anchor > end {
            selection.anchor = start + body.len() + self.selection.anchor - end
        }
        let local = self.replace(start..end, &body);
        self.selection = selection;
        local
    }

    pub fn indent_list(&mut self, outdent: bool) -> Option<usize> {
        let first = self.selected_rows().start;
        let mut end = self.selected_rows().end;
        let Kind::List(parent) = self.kind(first) else {
            return Some(first);
        };
        let indent = parent.indent;
        while end < self.index.rows.len()
            && matches!(self.kind(end),Kind::List(item) if item.indent > indent && item.quote.depth == parent.quote.depth)
        {
            end += 1
        }
        if outdent && indent == 0 {
            return Some(first);
        }
        let start = self.base(first);
        let finish = self.base(end - 1) + self.raw(end - 1).len();
        let mut body = String::new();
        let mut selection = self.selection;
        for row in first..end {
            let raw = self.raw(row);
            let quote = Quote::parse(&raw);
            let text = &raw[quote.body..];
            body.push_str(&raw[..quote.body]);
            let skip = if outdent {
                if text.starts_with("  ") {
                    2
                } else {
                    usize::from(text.starts_with([' ', '\t']))
                }
            } else {
                0
            };
            if !outdent {
                body.push_str("  ")
            }
            let map = |old: usize| {
                start + body.len() + old.saturating_sub(self.base(row) + quote.body + skip)
            };
            if self.text.byte_to_line(self.selection.head) == row {
                selection.head = map(self.selection.head)
            }
            if self.text.byte_to_line(self.selection.anchor) == row {
                selection.anchor = map(self.selection.anchor)
            }
            body.push_str(&text[skip..]);
            if row + 1 < end {
                body.push_str(self.eol(row))
            }
        }
        if self.selection.head > finish {
            selection.head = start + body.len() + self.selection.head - finish
        }
        if self.selection.anchor > finish {
            selection.anchor = start + body.len() + self.selection.anchor - finish
        }
        let local = self.replace(start..finish, &body);
        self.selection = selection;
        local
    }

    pub fn toggle_task(&mut self, row: usize) -> Option<usize> {
        let Kind::List(item) = self.kind(row) else {
            return Some(row);
        };
        let Some(checked) = item.checked else {
            return Some(row);
        };
        let pos = self.base(row) + item.body - 3;
        let selection = self.selection;
        let local = self.replace(pos..pos + 1, if checked { " " } else { "x" });
        self.selection = selection;
        local
    }

    pub fn newline(&mut self) -> Option<usize> {
        let row = self.row();
        let mut range = self.selection.range();
        let eol = self.eol(row);
        if !self.source_mode && range.is_empty() {
            let raw = self.raw(row);
            let start = self.base(row);
            // The visible end of a styled line can precede a hidden closing
            // delimiter or link destination. Keep it on the preceding line.
            if range.start < start + raw.len()
                && !self.kind(row).table()
                && let Some(cell) = self.kind(row).cells(&raw).first()
                && !cell.text.is_empty()
                && cell.source(cell.text.len()) == range.start - start
            {
                range = start + raw.len()..start + raw.len();
            }
            match self.kind(row) {
                Kind::List(item) if range.start >= start + item.body => {
                    if raw[item.body..].trim().is_empty() {
                        if item.indent > 0 {
                            return self.indent_list(true);
                        }
                        return self.replace(start + item.quote.body..start + item.body, "");
                    }
                    return self.replace(range, &format!("{eol}{}", item.continuation(&raw)));
                }
                Kind::Quote(q) => {
                    if raw[q.body..].trim().is_empty() {
                        return self.replace(start + q.outer(&raw)..start + raw.len(), "");
                    }
                    return self.replace(range, &format!("{eol}{}", &raw[..q.body]));
                }
                Kind::Text
                    if range.start == start + raw.len()
                        && let Some((mark, _)) = fence_info(&raw) =>
                {
                    let at = range.start + eol.len();
                    self.replace(range, &format!("{eol}{eol}{mark}{eol}"));
                    self.navigate(at, false);
                    return None;
                }
                _ => {}
            }
        }
        self.replace(range, eol)
    }

    pub fn insert_code(&mut self) -> Option<usize> {
        let r = self.selected_rows();
        if r.clone().any(|i| {
            matches!(
                self.kind(i),
                Kind::Table { .. } | Kind::Code { .. } | Kind::Hidden | Kind::Rule
            )
        }) {
            return Some(self.row());
        }
        let start = self.base(r.start);
        let end = self.base(r.end - 1) + self.raw(r.end - 1).len();
        let eol = self.eol(r.start);
        let body = self.text.byte_slice(start..end).to_string();
        let count = body
            .lines()
            .map(|l| l.trim_start().bytes().take_while(|c| *c == b'`').count())
            .max()
            .unwrap_or(0);
        let fence = "`".repeat(3.max(count + 1));
        let prefix = format!("{fence}ts{eol}");
        self.replace(start..end, &format!("{prefix}{body}{eol}{fence}{eol}"));
        self.navigate(start + prefix.len(), false);
        None
    }

    pub fn insert_table(&mut self) -> Option<usize> {
        let mut row = self.selected_rows().end - 1;
        if matches!(self.kind(row), Kind::Code { .. }) {
            while row + 1 < self.index.rows.len()
                && matches!(self.kind(row + 1), Kind::Code { .. } | Kind::Hidden)
            {
                row += 1
            }
        }
        let raw = self.raw(row);
        let start = self.base(row) + raw.len();
        let eol = self.eol(row);
        let before = if raw.is_empty() { "" } else { eol };
        let body =
            format!("{before}| 标题 | 内容 | 备注 |{eol}| --- | --- | --- |{eol}|  |  |  |{eol}");
        self.replace(start..start, &body);
        self.navigate(start + before.len() + 2, false);
        None
    }

    // A selection across paragraphs is a single undo step. Keep block
    // prefixes, blank lines, trailing spaces and every original line ending.
    fn inline_rows(&mut self, mark: &str, close: &str) -> Option<usize> {
        let selected = self.selection.range();
        let mut edits = Vec::new();
        for row in self.selected_rows() {
            let kind = self.kind(row);
            let body = match kind {
                Kind::Heading(level) => level + 1,
                Kind::Quote(q) => q.body,
                Kind::List(item) => item.body,
                Kind::Text => 0,
                Kind::Table { .. } | Kind::Code { .. } | Kind::Hidden | Kind::Rule => continue,
            };
            let base = self.base(row);
            let raw = self.raw(row);
            let mut a = selected.start.saturating_sub(base).max(body);
            let mut b = (selected.end - base).min(raw.len());
            if a >= b || raw[a..b].trim().is_empty() {
                continue;
            }
            a += raw[a..b].len() - raw[a..b].trim_start().len();
            b = a + raw[a..b].trim_end().len();
            // At the outer edges GPUI selects the visible text. Interior
            // lines, on the other hand, include both Markdown delimiters.
            let left = if raw[..a].ends_with(mark) {
                a - mark.len()
            } else {
                a
            };
            let right = if raw[b..].starts_with(close) {
                b + close.len()
            } else {
                b
            };
            let span = &raw[left..right];
            let styled = left >= body
                && span.len() > mark.len() + close.len()
                && span.starts_with(mark)
                && span.ends_with(close)
                && !(mark == "*" && span.starts_with("**") && !span.starts_with("***"));
            if styled {
                a = left + mark.len();
                b = right - close.len();
            }
            edits.push((base + a..base + b, styled));
        }
        let Some((first, _)) = edits.first() else {
            return Some(self.row());
        };
        let remove = edits.iter().all(|(_, styled)| *styled);
        let start = first.start - if edits[0].1 { mark.len() } else { 0 };
        let mut offset = start;
        let mut text = String::new();
        for (range, styled) in edits {
            let n = if styled { mark.len() } else { 0 };
            text.extend(self.text.byte_slice(offset..range.start - n).chunks());
            if !remove {
                text.push_str(mark);
            }
            text.extend(self.text.byte_slice(range.clone()).chunks());
            if !remove {
                text.push_str(close);
            }
            offset = range.end + if styled { close.len() } else { 0 };
        }
        let reverse = self.selection.anchor > self.selection.head;
        let pad = if remove { 0 } else { mark.len() };
        let local = self.replace(start..offset, &text);
        let a = start + pad;
        let b = start + text.len() - if remove { 0 } else { close.len() };
        self.selection = if reverse {
            Selection { anchor: b, head: a }
        } else {
            Selection { anchor: a, head: b }
        };
        local
    }

    pub fn inline(&mut self, mark: &str) -> Option<usize> {
        let close = if mark == "<u>" { "</u>" } else { mark };
        let r = self.selection.range();
        let row = self.row();
        if self.text.byte_to_line(r.start) != self.text.byte_to_line(r.end) {
            return self.inline_rows(mark, close);
        }
        if matches!(
            self.kind(row),
            Kind::Code { .. } | Kind::Hidden | Kind::Rule
        ) {
            return Some(row);
        }
        let raw = self.raw(row);
        let base = self.base(row);
        let a = r.start - base;
        let b = r.end - base;
        if self.kind(row).table() {
            let cells = self.kind(row).cells(&raw);
            if Self::cell_at(&cells, a) != Self::cell_at(&cells, b) {
                return Some(row);
            }
        }
        let before = &raw[..a];
        let after = &raw[b..];
        let enclosed = before.ends_with(mark)
            && after.starts_with(close)
            && !(mark == "*" && before.ends_with("**") && !before.ends_with("***"));
        let backwards = self.selection.anchor > self.selection.head;
        let (range, value, offset) = if enclosed {
            (
                r.start - mark.len()..r.end + close.len(),
                raw[a..b].to_owned(),
                r.start - mark.len(),
            )
        } else {
            (
                r.clone(),
                format!("{mark}{}{close}", &raw[a..b]),
                r.start + mark.len(),
            )
        };
        let local = self.replace(range, &value);
        let end = offset + r.len();
        self.selection = if backwards {
            Selection {
                anchor: end,
                head: offset,
            }
        } else {
            Selection {
                anchor: offset,
                head: end,
            }
        };
        local
    }

    pub fn can_link(&self) -> bool {
        let selection = self.selection.range();
        let row = self.row();
        if self.text.byte_to_line(selection.start) != self.text.byte_to_line(selection.end)
            || matches!(
                self.kind(row),
                Kind::Code { .. } | Kind::Hidden | Kind::Rule
            )
        {
            return false;
        }
        if self.kind(row).table() {
            let cells = self.cells(row);
            return Self::cell_at(&cells, selection.start - self.base(row))
                == Self::cell_at(&cells, selection.end - self.base(row));
        }
        true
    }

    pub fn link_range(&self) -> Option<Range<usize>> {
        use pulldown_cmark::{Event, LinkType, Parser, Tag};
        let row = self.row();
        let base = self.base(row);
        let range = self.selection.range();
        let a = range.start.checked_sub(base)?;
        let b = range.end - base;
        let line = self.raw(row);
        if b > line.len() || !line.contains("](") {
            return None;
        }
        for (event, span) in Parser::new(&line).into_offset_iter() {
            if let Event::Start(Tag::Link {
                link_type: LinkType::Inline,
                ..
            }) = event
                && let Some(index) = line[span.clone()].rfind("](")
                && span.start < a
                && b <= span.start + index
            {
                let start = span.start + index + 2;
                let target = &line[start..span.end - 1];
                let url = target.trim_start();
                let at = base + start + target.len() - url.len();
                return Some(if let Some(inner) = url.strip_prefix('<') {
                    at + 1..at + 1 + inner.find('>').unwrap_or(inner.len())
                } else {
                    at..at + url.find(char::is_whitespace).unwrap_or(url.len())
                });
            }
        }
        None
    }

    pub fn set_link(&mut self, url: &str) -> Option<usize> {
        if let Some(dest) = self.link_range() {
            let selection = self.selection;
            let local = self.replace(dest, url);
            self.selection = selection;
            return local;
        }
        let range = self.selection.range();
        let label = self.text.byte_slice(range.clone());
        let value = if range.is_empty() {
            format!("[{url}]({url})")
        } else {
            format!("[{label}]({url})")
        };
        self.replace(range, &value)
    }

    // Visible selections start inside formatting delimiters. Remove complete
    // runs in one undo step, keeping block prefixes, table pipes and images.
    pub fn clear_formatting(&mut self) -> Option<usize> {
        use pulldown_cmark::{Event, Options, Parser, Tag};
        let selection = self.selection.range();
        let mut edits = vec![];
        for row in self.selected_rows() {
            let kind = &self.index.rows[row];
            if matches!(kind, Kind::Code { .. } | Kind::Hidden | Kind::Rule) {
                continue;
            }
            let raw = self.raw(row);
            let base = self.base(row);
            for cell in kind.cells(&raw) {
                let start = cell.visible(selection.start.saturating_sub(base));
                let end = cell.visible(selection.end.saturating_sub(base));
                if start >= end {
                    continue;
                }
                let input = format!("x {} x", &raw[cell.range.clone()]);
                let mut underline = None;
                let mut spans = Vec::new();
                for (event, bytes) in
                    Parser::new_ext(&input, Options::ENABLE_STRIKETHROUGH).into_offset_iter()
                {
                    let span = match event {
                        Event::Start(
                            Tag::Strong | Tag::Emphasis | Tag::Strikethrough | Tag::Link { .. },
                        )
                        | Event::Code(_) => bytes,
                        Event::InlineHtml(t) if t.as_ref() == "<u>" => {
                            underline = Some(bytes.start);
                            continue;
                        }
                        Event::InlineHtml(t) if t.as_ref() == "</u>" => {
                            let Some(a) = underline.take() else { continue };
                            a..bytes.end
                        }
                        _ => continue,
                    };
                    let a = cell.range.start + span.start - 2;
                    let b = cell.range.start + span.end - 2;
                    let visible = cell.visible(a)..cell.visible(b);
                    if start <= visible.start
                        && visible.end <= end
                        && !cell
                            .images
                            .iter()
                            .any(|(img, _)| img.start < b && img.end > a)
                    {
                        spans.push((base + a..base + b, visible));
                    }
                }
                spans.sort_by_key(|(span, _)| span.start);
                let mut until = base;
                for (span, visible) in spans {
                    if span.start >= until {
                        until = span.end;
                        edits.push((span, cell.text[visible].to_string()));
                    }
                }
            }
        }
        let Some((first, _)) = edits.first() else {
            return Some(self.row());
        };
        let start = selection.start.min(first.start);
        let mut at = start;
        let mut value = String::new();
        for (span, text) in edits {
            value.extend(self.text.byte_slice(at..span.start).chunks());
            value.push_str(&text);
            at = span.end;
        }
        let end = at.max(selection.end);
        value.extend(self.text.byte_slice(at..end).chunks());
        let reverse = self.selection.head < self.selection.anchor;
        let edit = self.replace(start..end, &value);
        let end = start + value.len();
        self.selection = if reverse {
            Selection {
                anchor: end,
                head: start,
            }
        } else {
            Selection {
                anchor: start,
                head: end,
            }
        };
        edit
    }

    pub fn paste_text(&mut self, text: &str, plain: bool) -> Option<usize> {
        let row = self.row();
        let range = self.selection.range();
        let single_row = self.text.byte_to_line(range.start) == self.text.byte_to_line(range.end);
        if !self.source_mode && self.kind(row).table() && single_row {
            return self.paste_cells(text);
        }
        if !plain
            && !self.source_mode
            && !range.is_empty()
            && single_row
            && !matches!(self.kind(row), Kind::Code { .. })
            && (text.starts_with("https://") || text.starts_with("http://"))
            && !text.contains(char::is_whitespace)
        {
            return self.set_link(text);
        }
        if !self.source_mode && text.contains(['\r', '\n']) {
            let normalized = text
                .replace("\r\n", "\n")
                .replace('\r', "\n")
                .replace('\n', self.eol(row));
            return self.replace(range, &normalized);
        }
        self.replace(range, text)
    }
}

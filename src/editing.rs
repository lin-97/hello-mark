use crate::{
    document::{Document, Selection},
    markdown::{Kind, fence_info, simple},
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
fn block(raw: &str) -> (Block, usize, usize) {
    match simple(raw) {
        Kind::Heading(n) => (Block::Heading(n), 0, n + 1),
        Kind::Quote => (Block::Quote, 0, 2),
        Kind::List(item) => {
            let kind = if item.checked.is_some() {
                Block::Task
            } else if item.number.is_some() {
                Block::Ordered
            } else {
                Block::Unordered
            };
            (kind, item.indent, item.body)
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
                Kind::Table { .. } | Kind::Code { .. } | Kind::Hidden
            )
        }) {
            return Some(self.row());
        }
        let toggle = rows.clone().all(|i| block(&self.raw(i)).0 == style);
        let start = self.base(rows.start);
        let end = self.base(rows.end - 1) + self.raw(rows.end - 1).len();
        let mut body = String::new();
        let mut selection = self.selection;
        for (number, row) in rows.clone().enumerate() {
            let raw = self.raw(row);
            let (_, indent, old) = block(&raw);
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
            && matches!(self.kind(end),Kind::List(item) if item.indent>indent)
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
            let skip = if outdent {
                if raw.starts_with("  ") {
                    2
                } else {
                    usize::from(raw.starts_with([' ', '\t']))
                }
            } else {
                0
            };
            if !outdent {
                body.push_str("  ")
            }
            let map = |old: usize| start + body.len() + old.saturating_sub(self.base(row) + skip);
            if self.text.byte_to_line(self.selection.head) == row {
                selection.head = map(self.selection.head)
            }
            if self.text.byte_to_line(self.selection.anchor) == row {
                selection.anchor = map(self.selection.anchor)
            }
            body.push_str(&raw[skip..]);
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
        let range = self.selection.range();
        let eol = self.eol(row);
        if !self.source_mode && range.is_empty() {
            let raw = self.raw(row);
            let start = self.base(row);
            match self.kind(row) {
                Kind::List(item) if range.start >= start + item.body => {
                    if raw[item.body..].trim().is_empty() {
                        if item.indent > 0 {
                            return self.indent_list(true);
                        }
                        return self.replace(start..start + item.body, "");
                    }
                    return self.replace(range, &format!("{eol}{}", item.continuation(&raw)));
                }
                Kind::Quote => {
                    if raw == "> " {
                        return self.replace(start..start + 2, "");
                    }
                    return self.replace(range, &format!("{eol}> "));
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
                Kind::Table { .. } | Kind::Code { .. } | Kind::Hidden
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

    pub fn inline(&mut self, mark: &str) -> Option<usize> {
        let r = self.selection.range();
        let row = self.row();
        if matches!(self.kind(row), Kind::Code { .. } | Kind::Hidden)
            || self.text.byte_to_line(r.start) != self.text.byte_to_line(r.end)
        {
            return Some(row);
        }
        if self.kind(row).table()
            && self.cell_at(row, r.start - self.base(row))
                != self.cell_at(row, r.end - self.base(row))
        {
            return Some(row);
        }
        let raw = self.raw(row);
        let base = self.base(row);
        let a = r.start - base;
        let b = r.end - base;
        let before = &raw[..a];
        let after = &raw[b..];
        let enclosed = before.ends_with(mark)
            && after.starts_with(mark)
            && !(mark == "*" && before.ends_with("**") && !before.ends_with("***"));
        let backwards = self.selection.anchor > self.selection.head;
        let (range, value, offset) = if enclosed {
            (
                r.start - mark.len()..r.end + mark.len(),
                raw[a..b].to_owned(),
                r.start - mark.len(),
            )
        } else {
            (
                r.clone(),
                format!("{mark}{}{mark}", &raw[a..b]),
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
            let label = self.text.byte_slice(range.clone());
            let value = format!("[{label}]({text})");
            return self.replace(range, &value);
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

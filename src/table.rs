use crate::{
    document::{Document, Selection},
    markdown::{Kind, columns, raw_columns},
};

#[derive(Clone, Copy, PartialEq)]
pub enum TableAction {
    RowAbove,
    RowBelow,
    RemoveRow,
    ColLeft,
    ColRight,
    RemoveCol,
    Left,
    Center,
    Right,
}

pub const ACTIONS: [(TableAction, &str); 9] = [
    (TableAction::RowAbove, "上方插入行"),
    (TableAction::RowBelow, "下方插入行"),
    (TableAction::RemoveRow, "删除当前行"),
    (TableAction::ColLeft, "左侧插入列"),
    (TableAction::ColRight, "右侧插入列"),
    (TableAction::RemoveCol, "删除当前列"),
    (TableAction::Left, "左对齐"),
    (TableAction::Center, "居中对齐"),
    (TableAction::Right, "右对齐"),
];

pub fn escape(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    let mut escaped = false;
    for ch in value.chars() {
        if ch == '|' && !escaped {
            out.push('\\')
        }
        out.push(ch);
        escaped = ch == '\\' && !escaped;
    }
    out
}

fn add_col(raw: &mut String, col: usize, rule: bool) {
    let spans = raw_columns(raw);
    let content = if rule { " --- " } else { "  " };
    if let Some(span) = spans.get(col) {
        let lead = if span.start == 0 && !rule { "|" } else { "" };
        raw.insert_str(span.start, &format!("{lead}{content}|"))
    } else {
        let end = spans.last().unwrap().end;
        let tail = if end == raw.len() && !rule { "|" } else { "" };
        raw.insert_str(end, &format!("|{content}{tail}"))
    }
}

impl Document {
    fn table_limits(&self, row: usize) -> (usize, usize) {
        let mut first = row;
        while !matches!(self.kind(first), Kind::Table { header: true, .. }) {
            first -= 1
        }
        let mut end = first + 2;
        while end < self.index.rows.len()
            && matches!(self.kind(end), Kind::Table { header: false, .. })
        {
            end += 1
        }
        (first, end)
    }

    fn at_cell(&mut self, row: usize, col: usize) {
        let cell = &self.cells(row)[col];
        self.selection = Selection::at(self.base(row) + cell.source(0));
    }

    pub fn edit_table(&mut self, action: TableAction) -> Option<usize> {
        use TableAction::*;
        let row = self.row();
        let Kind::Table { widths, header, .. } = self.kind(row) else {
            return Some(row);
        };
        let count = widths.len();
        let col = Self::cell_at(&self.cells(row), self.selection.head - self.base(row));
        let (first, end) = self.table_limits(row);
        match action {
            RowAbove | RowBelow => {
                let after = if *header {
                    row + 1
                } else if action == RowBelow {
                    row
                } else {
                    row - 1
                };
                let at = self.base(after) + self.raw(after).len();
                self.replace(
                    at..at,
                    &format!("{}|{}", self.eol(after), "  |".repeat(count)),
                );
                self.at_cell(after + 1, col)
            }
            RemoveRow => {
                if *header {
                    return Some(row);
                }
                let prev = row - 1;
                let start = self.base(prev) + self.raw(prev).len();
                self.replace(start..self.base(row) + self.raw(row).len(), "");
                self.at_cell(
                    if row + 1 < end {
                        row
                    } else if prev == first + 1 {
                        first
                    } else {
                        prev
                    },
                    col,
                )
            }
            ColLeft | ColRight | RemoveCol => {
                if action == RemoveCol && count == 1 {
                    return Some(row);
                }
                let target = col + usize::from(action == ColRight);
                let mut body = String::new();
                for i in first..end {
                    let mut raw = self.raw(i);
                    if action == RemoveCol {
                        let cells = raw_columns(&raw);
                        let range = if col + 1 < count {
                            cells[col].start..cells[col + 1].start
                        } else {
                            cells[col - 1].end..cells[col].end
                        };
                        let bare = count == 2 && cells[0].start == 0 && cells[1].end == raw.len();
                        raw.replace_range(range, "");
                        // A single remaining bare column would parse as a paragraph.
                        if bare {
                            raw = format!("|{raw}|");
                        }
                    } else {
                        add_col(&mut raw, target, i == first + 1)
                    }
                    body.push_str(&raw);
                    if i + 1 < end {
                        body.push_str(self.eol(i))
                    }
                }
                self.replace(
                    self.base(first)..self.base(end - 1) + self.raw(end - 1).len(),
                    &body,
                );
                self.at_cell(
                    row,
                    if action == RemoveCol {
                        col.min(count - 2)
                    } else {
                        target
                    },
                )
            }
            Left | Center | Right => {
                let sep = self.raw(first + 1);
                let span = columns(&sep)[col].clone();
                let rule = sep[span.clone()].trim_matches(':');
                let value = match action {
                    Left => format!(":{rule}"),
                    Right => format!("{rule}:"),
                    _ => format!(":{rule}:"),
                };
                let base = self.base(first + 1);
                self.replace(base + span.start..base + span.end, &value);
                self.at_cell(row, col)
            }
        }
        None
    }

    pub fn paste_cells(&mut self, value: &str) -> Option<usize> {
        let row = self.row();
        let selected = self.selection.range();
        let normalized = value.replace("\r\n", "\n").replace('\r', "\n");
        let lines: Vec<_> = normalized
            .strip_suffix('\n')
            .unwrap_or(&normalized)
            .split('\n')
            .collect();
        if lines.len() == 1 && !lines[0].contains('\t') {
            return self.replace(selected, &escape(lines[0]));
        }
        let (first, end) = self.table_limits(row);
        let cells = self.cells(row);
        let col = Self::cell_at(&cells, selected.start - self.base(row));
        let old_cols = cells.len();
        let cols = old_cols.max(col + lines.iter().map(|s| s.split('\t').count()).max().unwrap());
        let start_data = if row == first { 0 } else { row - first - 1 };
        let rows = (end - first - 1).max(start_data + lines.len());
        let mut body = String::new();
        let newline = self.eol(row);
        for i in 0..=rows {
            let raw_row = first + i;
            let mut raw = if raw_row < end {
                self.raw(raw_row)
            } else {
                format!("|{}", "  |".repeat(old_cols))
            };
            for c in old_cols..cols {
                add_col(&mut raw, c, i == 1)
            }
            let data = if i == 0 { 0 } else { i - 1 };
            if i != 1
                && data >= start_data
                && let Some(line) = lines.get(data - start_data)
            {
                let ranges = columns(&raw);
                let values: Vec<_> = line.split('\t').collect();
                for (c, v) in values.iter().enumerate().rev() {
                    raw.replace_range(ranges[col + c].clone(), &escape(v))
                }
            }
            body.push_str(&raw);
            if i < rows {
                body.push_str(if raw_row + 1 < end {
                    self.eol(raw_row)
                } else {
                    newline
                })
            }
        }
        self.replace(
            self.base(first)..self.base(end - 1) + self.raw(end - 1).len(),
            &body,
        );
        self.at_cell(row, col);
        None
    }
}

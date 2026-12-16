use crate::markdown::{Cell, Index, Kind, columns, fence_info, line, simple};
use ropey::Rope;
use std::{ops::Range, path::PathBuf};
use unicode_segmentation::UnicodeSegmentation;

#[derive(Default, Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Selection {
    pub anchor: usize,
    pub head: usize,
}

impl Selection {
    pub fn at(pos: usize) -> Self {
        Self {
            anchor: pos,
            head: pos,
        }
    }
    pub fn range(self) -> Range<usize> {
        self.anchor.min(self.head)..self.anchor.max(self.head)
    }
}

// Both versions of an edit have the same untouched prefix and suffix.
// Count rows from the ends so undo and redo can share one description.
#[derive(Clone, Copy)]
struct EditRows {
    first: usize,
    trailing: usize,
    inline: bool,
}

#[derive(Clone)]
struct Snapshot {
    edit: EditRows,
    text: Rope,
    selection: Selection,
    version: u64,
    count: usize,
}

pub struct Document {
    pub id: uuid::Uuid,
    pub revision: Option<blake3::Hash>,
    pub drafted: Option<u64>,
    pub saving: bool,
    pub disk: crate::watch::Disk,
    pub name: String,
    pub path: Option<PathBuf>,
    pub text: Rope,
    pub(crate) bom: bool,
    pub selection: Selection,
    pub marked: Option<Range<usize>>,
    pub index: Index,
    pub outline_revision: u64,
    pub scroll: f32,
    /// First visible source row and distance from its top in layout pixels.
    pub scroll_anchor: Option<(usize, f32)>,
    pub count: usize,
    pub version: u64,
    pub source_mode: bool,
    serial: u64,
    pub(crate) saved: u64,
    undo: Vec<Snapshot>,
    redo: Vec<Snapshot>,
}

fn count(s: &str) -> usize {
    s.chars().filter(|c| !c.is_whitespace()).count()
}

impl Document {
    pub fn new(name: String, path: Option<PathBuf>, raw: &str) -> Self {
        let revision = path.as_ref().map(|_| blake3::hash(raw.as_bytes()));
        let bom = raw.starts_with('\u{feff}');
        let raw = raw.strip_prefix('\u{feff}').unwrap_or(raw);
        let text = Rope::from_str(raw);
        let index = Index::build(&text);
        let mut d = Self {
            id: uuid::Uuid::new_v4(),
            revision,
            drafted: None,
            saving: false,
            disk: crate::watch::Disk::Current,
            name,
            path,
            text,
            bom,
            index,
            outline_revision: 0,
            count: count(raw),
            scroll: 0.,
            scroll_anchor: None,
            version: 0,
            serial: 0,
            saved: 0,
            selection: Selection::default(),
            marked: None,
            undo: vec![],
            redo: vec![],
            source_mode: false,
        };
        d.home();
        d
    }

    pub fn dirty(&self) -> bool {
        self.version != self.saved || self.disk == crate::watch::Disk::Missing
    }
    #[cfg(test)]
    pub fn write_copy(&self, path: &std::path::Path) -> std::io::Result<()> {
        crate::storage::FileSnapshot::from(self)
            .save(path)
            .map(|_| ())
    }
    pub fn base(&self, row: usize) -> usize {
        self.text.line_to_byte(row)
    }
    pub fn row(&self) -> usize {
        self.text.byte_to_line(self.selection.head)
    }
    pub fn eol(&self, row: usize) -> &'static str {
        let line = self
            .text
            .line(row.min(self.text.len_lines().saturating_sub(2)));
        if line.len_chars() >= 2 && line.slice(line.len_chars() - 2..) == "\r\n" {
            "\r\n"
        } else if line.len_chars() > 0 && line.char(line.len_chars() - 1) == '\r' {
            "\r"
        } else {
            "\n"
        }
    }
    pub fn raw(&self, row: usize) -> String {
        line(&self.text, row)
    }
    pub fn kind(&self, row: usize) -> &Kind {
        if self.source_mode {
            &Kind::Text
        } else {
            &self.index.rows[row]
        }
    }
    pub fn cells(&self, row: usize) -> Vec<Cell> {
        let raw = self.raw(row);
        if self.source_mode {
            return vec![Cell::parse(&raw, 0..raw.len(), true)];
        }
        self.kind(row).cells(&raw)
    }
    pub fn cell_at(cells: &[Cell], offset: usize) -> usize {
        cells
            .iter()
            .enumerate()
            .min_by_key(|(_, c)| offset.abs_diff(offset.clamp(c.range.start, c.range.end)))
            .map_or(0, |(i, _)| i)
    }
    pub fn home(&mut self) {
        let row = (0..self.index.rows.len())
            .find(|i| self.kind(*i) != &Kind::Hidden)
            .unwrap_or(0);
        self.selection =
            Selection::at(self.base(row) + self.cells(row).first().map_or(0, |c| c.source(0)));
    }
    pub fn utf16(&self, byte: usize) -> usize {
        self.text.char_to_utf16_cu(self.text.byte_to_char(byte))
    }
    pub fn bytes(&self, range: Range<usize>) -> Range<usize> {
        let convert = |n: usize| {
            self.text
                .char_to_byte(self.text.utf16_cu_to_char(n.min(self.text.len_utf16_cu())))
        };
        convert(range.start)..convert(range.end)
    }

    fn snapshot(&self, edit: EditRows) -> Snapshot {
        Snapshot {
            edit,
            text: self.text.clone(),
            selection: self.selection,
            version: self.version,
            count: self.count,
        }
    }

    fn refresh_heading(&mut self, row: usize, raw: &str) {
        let kind = &self.index.rows[row];
        if matches!(kind, Kind::Heading(_)) {
            let i = self.index.headings.partition_point(|h| h.0 < row);
            self.index.headings[i].2 = kind.cells(raw).remove(0).text;
            self.outline_revision += 1;
        }
    }

    pub fn history(&mut self, redo: bool) -> Option<usize> {
        let prior = if redo {
            self.redo.pop()
        } else {
            self.undo.pop()
        }?;
        let edit = prior.edit;
        let current = self.snapshot(edit);
        if redo {
            self.undo.push(current)
        } else {
            self.redo.push(current)
        }
        self.text = prior.text;
        self.selection = prior.selection;
        self.version = prior.version;
        self.marked = None;
        self.count = prior.count;
        if edit.inline {
            if matches!(self.index.rows[edit.first], Kind::Heading(_)) {
                self.refresh_heading(edit.first, &self.raw(edit.first));
            }
            Some(edit.first)
        } else {
            let old_end = self.index.rows.len() - 1 - edit.trailing;
            self.index.update(&self.text, edit.first, old_end);
            self.outline_revision += 1;
            None
        }
    }

    /// A normal keystroke returns only the row that needs reshaping.
    /// Structural changes reparse only the affected block interval.
    pub fn replace(&mut self, range: Range<usize>, insert: &str) -> Option<usize> {
        let row = self.text.byte_to_line(range.start);
        let caret = range.start + insert.len();
        let expanded;
        let insert = if range.is_empty()
            && !insert.is_empty()
            && matches!(self.kind(row), Kind::Code { empty: true, .. })
            && range.start == self.base(row)
        {
            expanded = format!("{insert}{}", self.eol(row));
            &expanded
        } else {
            insert
        };
        let old = self.text.byte_slice(range.clone()).to_string();
        let old_end = self.text.byte_to_line(range.end);
        let single = old_end == row && !insert.contains(['\n', '\r']);
        if old == insert && self.marked.is_none() {
            self.selection = Selection::at(range.end);
            return Some(row);
        }
        let trailing = self.text.len_lines() - old_end - 1;
        if self.marked.take().is_none() {
            self.undo.push(self.snapshot(EditRows {
                first: row,
                trailing,
                inline: true,
            }));
            if self.undo.len() > 500 {
                self.undo.remove(0);
            }
            self.redo.clear();
        } else if let Some(step) = self.undo.last_mut() {
            // IME replacements are one undo group even when the marked
            // text grows across a newline.
            step.edit.inline &= step.edit.first == row;
            step.edit.first = step.edit.first.min(row);
            step.edit.trailing = step.edit.trailing.min(trailing);
        }
        let a = self.text.byte_to_char(range.start);
        let b = self.text.byte_to_char(range.end);
        self.text.remove(a..b);
        self.text.insert(a, insert);
        self.count = self.count - count(&old) + count(insert);
        self.serial += 1;
        self.version = self.serial;
        self.selection = Selection::at(caret);
        if single && self.text.len_lines() == self.index.rows.len() {
            let raw = self.raw(row);
            let local = match &self.index.rows[row] {
                Kind::Hidden => false,
                Kind::Code { empty, .. } => !empty && fence_info(&raw).is_none(),
                Kind::Table { widths, .. } => {
                    raw.contains('|') && columns(&raw).len() == widths.len()
                }
                kind => {
                    *kind == simple(&raw)
                        && !raw.contains('|')
                        && !old.contains('|')
                        && fence_info(&raw).is_none()
                }
            };
            if local {
                self.refresh_heading(row, &raw);
                return Some(row);
            }
        }
        if let Some(step) = self.undo.last_mut() {
            step.edit.inline = false;
        }
        self.index.update(&self.text, row, old_end);
        self.outline_revision += 1;
        None
    }

    pub fn copy(&self) -> String {
        let r = self.selection.range();
        if self.source_mode {
            return self.text.byte_slice(r).to_string();
        }
        self.copy_plain()
    }

    pub fn copy_plain(&self) -> String {
        let r = self.selection.range();
        let mut lines = vec![];
        for row in self.text.byte_to_line(r.start)..=self.text.byte_to_line(r.end) {
            let kind = &self.index.rows[row];
            if kind == &Kind::Hidden {
                continue;
            }
            let base = self.base(row);
            let mut parts = vec![];
            for c in kind.cells(&self.raw(row)) {
                if r.start > base + c.range.end || r.end < base + c.range.start {
                    continue;
                }
                let a = c.visible(r.start.saturating_sub(base));
                let b = c.visible(r.end.saturating_sub(base));
                parts.push(c.text[a..b].to_owned());
            }
            lines.push(parts.join("\t"));
        }
        lines.join("\n")
    }

    pub fn navigate(&mut self, pos: usize, extend: bool) {
        self.selection.head = pos;
        if !extend {
            self.selection.anchor = pos
        }
        self.marked = None;
    }

    // A drag still needs the inside edge so replacing the selected word keeps
    // its markup. Move past closing markers only once the caret has landed.
    pub fn finish_caret(&mut self) {
        let pos = self.selection.head;
        if self.source_mode
            || self.selection.anchor != pos
            || !matches!(
                self.text.get_byte(pos),
                Some(b'`' | b'*' | b'_' | b'~' | b'<' | b']')
            )
        {
            return;
        }
        let row = self.row();
        let base = self.base(row);
        if let Some(span) = self
            .cells(row)
            .iter()
            .flat_map(|c| &c.spans)
            .find(|s| s.source.end == pos - base && s.after > s.source.end)
        {
            if span.face.code {
                return;
            }
            self.selection = Selection::at(base + span.after);
        }
    }

    pub fn neighbor(&self, right: bool) -> usize {
        let row = self.row();
        let cells = self.cells(row);
        let col = Self::cell_at(&cells, self.selection.head - self.base(row));
        self.neighbor_in(row, &cells, col, right)
    }

    fn neighbor_in(&self, row: usize, cells: &[Cell], col: usize, right: bool) -> usize {
        let pos = self.selection.head;
        let offset = pos - self.base(row);
        if let Some(c) = cells.get(col) {
            for (r, _) in &c.images {
                if right && r.contains(&offset) {
                    return self.base(row) + r.end;
                }
                if !right && r.start < offset && offset <= r.end {
                    return self.base(row) + r.start;
                }
            }
            for span in &c.spans {
                if span.face.code && span.after > span.source.end {
                    if right && offset == span.source.end {
                        return self.base(row) + span.after;
                    }
                    if !right && offset == span.after {
                        return self.base(row) + span.source.end;
                    }
                }
            }
            let v = c.visible(offset);
            let next = if right {
                c.text[v..].graphemes(true).next().map(|s| v + s.len())
            } else {
                c.text[..v]
                    .grapheme_indices(true)
                    .next_back()
                    .map(|(i, _)| i)
            };
            if let Some(v) = next {
                return self.base(row) + c.source(v);
            }
            if right && col + 1 < cells.len() {
                return self.base(row) + cells[col + 1].source(0);
            }
            if !right && col > 0 {
                let prev = &cells[col - 1];
                return self.base(row) + prev.source(prev.text.len());
            }
        }
        let mut n = row as isize;
        loop {
            n += if right { 1 } else { -1 };
            if n < 0 || n >= self.index.rows.len() as isize {
                return pos;
            }
            let i = n as usize;
            let cells = self.cells(i);
            if let Some(c) = if right { cells.first() } else { cells.last() } {
                return self.base(i) + c.source(if right { 0 } else { c.text.len() });
            }
        }
    }

    pub fn erase(&mut self, right: bool) -> Option<usize> {
        let mut r = self.selection.range();
        if r.is_empty() {
            let pos = r.start;
            let row = self.row();
            let base = self.base(row);
            let offset = pos - base;
            if !right {
                match self.kind(row) {
                    Kind::List(item) if offset == item.body => {
                        if item.indent > 0 {
                            return self.indent_list(true);
                        }
                        return self.replace(base + item.quote.body..pos, "");
                    }
                    Kind::Quote(q) if offset == q.body => {
                        return self.replace(base + q.outer(&self.raw(row))..pos, "");
                    }
                    Kind::Heading(n) if offset == n + 1 => return self.replace(base..pos, ""),
                    _ => {}
                }
            }
            let cells = self.cells(row);
            let col = Self::cell_at(&cells, offset);
            let adjacent = self.neighbor_in(row, &cells, col, right);
            if pos == adjacent {
                return Some(row);
            }
            let other = self.text.byte_to_line(adjacent);
            if row == other {
                if col != Self::cell_at(&cells, adjacent - base) {
                    return Some(row);
                }
                let c = &cells[col];
                let span = offset.min(adjacent - base)..offset.max(adjacent - base);
                if c.images.iter().any(|(r, _)| *r == span) {
                    return self.replace(base + span.start..base + span.end, "");
                }
                let a = c.visible(offset.min(adjacent - base));
                let b = c.visible(offset.max(adjacent - base));
                for span in &c.spans {
                    if a >= span.visible.start && b <= span.visible.end {
                        let start = base + span.source.start + a - span.visible.start;
                        r = start..start + (b - a);
                        break;
                    }
                }
            } else if row.abs_diff(other) == 1
                && !self.kind(row).table()
                && !self.kind(other).table()
                && !matches!(self.kind(row), Kind::Code { empty: true, .. })
                && !matches!(self.kind(other), Kind::Code { empty: true, .. })
            {
                let prev = row.min(other);
                r = self.base(prev) + self.raw(prev).len()..self.base(prev + 1);
            } else {
                return Some(row);
            }
        }
        self.replace(r, "")
    }

    pub fn table_move(&mut self, back: bool, down: bool) -> Option<usize> {
        let row = self.row();
        let cells = self.cells(row);
        let col = Self::cell_at(&cells, self.selection.head - self.base(row));
        let cols = cells.len();
        let mut to = col;
        let mut next = row;
        if down || (!back && col + 1 == cols) {
            next += if matches!(self.kind(row), Kind::Table { header: true, .. }) {
                2
            } else {
                1
            };
            if !down {
                to = 0
            }
        } else if back && col == 0 {
            if matches!(self.kind(row), Kind::Table { header: true, .. }) {
                return Some(row);
            }
            next -= 1;
            if self.kind(next) == &Kind::Hidden {
                next -= 1
            }
            to = cols - 1;
        } else if back {
            to -= 1
        } else {
            to += 1
        }
        let append = next >= self.index.rows.len()
            || !self.kind(next).table()
            || (next > row && matches!(self.kind(next), Kind::Table { header: true, .. }));
        if append {
            let end = self.base(next - 1) + self.raw(next - 1).len();
            self.replace(
                end..end,
                &format!("{}|{}", self.eol(next - 1), "  |".repeat(cols)),
            );
        }
        let cells = if row == next { cells } else { self.cells(next) };
        let cell = &cells[to];
        self.navigate(self.base(next) + cell.source(0), false);
        if append { None } else { Some(row) }
    }

    pub fn language(&self, fence: usize) -> String {
        let raw = self.raw(fence);
        let range = fence_info(&raw).unwrap().1;
        raw[range].to_owned()
    }
    pub fn change_language(&mut self, fence: usize, label: &str) {
        let start = self.base(fence);
        let r = fence_info(&self.raw(fence)).unwrap().1;
        let mut old = self.selection;
        let adjust = |p: usize| {
            if p >= start + r.end {
                p - r.len() + label.len()
            } else {
                p.min(start + r.start)
            }
        };
        old.head = adjust(old.head);
        old.anchor = adjust(old.anchor);
        self.replace(start + r.start..start + r.end, label);
        self.selection = old;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn doc(raw: &str) -> Document {
        Document::new("test".into(), None, raw)
    }

    #[test]
    fn write_copy_only() {
        let raw = "## 我的标题\r\n\r\n|a|b|\r\n|--|--|\r\n|1|2|\r\n";
        let d = doc(raw);
        let path = std::env::temp_dir().join(format!("hellomark-{}-copy.md", std::process::id()));
        d.write_copy(&path).unwrap();
        assert!(doc("changed").write_copy(&path).is_err());
        assert_eq!(std::fs::read(&path).unwrap(), raw.as_bytes());
        std::fs::remove_file(&path).unwrap();
    }
    #[test]
    fn both_directions() {
        let raw = "hello **world**!";
        let mut d = doc(raw);
        for reversed in [false, true] {
            let c = &d.cells(0)[0];
            let (a, b) = (c.source(6), c.source(11));
            d.selection = if reversed {
                Selection { anchor: b, head: a }
            } else {
                Selection { anchor: a, head: b }
            };
            assert_eq!(d.copy(), "world");
            d.replace(d.selection.range(), "地球");
            assert_eq!(d.text.to_string(), "hello **地球**!");
            d.history(false);
            assert_eq!(d.text.to_string(), raw);
        }
    }

    #[test]
    fn input_method_and_table() {
        let raw = "|a|b|\r\n|---|---|\r\n|x| **加粗文字** |\r\n";
        let mut d = doc(raw);
        let p = d.base(2) + d.cells(2)[1].source("加粗".len());
        d.navigate(p, false);
        assert_eq!(d.replace(p..p, "xin"), Some(2));
        d.marked = Some(p..p + 3);
        d.replace(p..p + 3, "新");
        assert_eq!(d.text.to_string(), raw.replace("粗文", "粗新文"));
        d.history(false);
        assert_eq!(d.text.to_string(), raw);
        d.history(true);
        d.table_move(false, false);
        assert_eq!(d.row(), 3);
        assert_eq!(d.cells(3).len(), 2);
    }

    #[test]
    fn emoji_and_fences() {
        let mut d = doc("~~~rust attr\n🧑‍💻e\u{301}\n~~~");
        d.navigate(d.base(1), false);
        let end = d.neighbor(true);
        assert_eq!(d.bytes(d.utf16(end)..d.utf16(end)).start, end);
        assert_eq!(end, d.base(1) + "🧑‍💻".len());
        d.change_language(0, "js");
        assert_eq!(d.text.to_string(), "~~~js attr\n🧑‍💻e\u{301}\n~~~");
        assert_eq!(d.selection.head, d.base(1));
        d.history(false);
        assert_eq!(d.language(0), "rust");
    }
}

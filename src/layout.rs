use crate::{
    document::Document,
    heights::Heights,
    highlight::{Syntax, language_info},
    markdown::{Alignment, Cell, Face, Kind},
    workspace::{BodyFont, Typography},
};
use gpui::*;
use std::{collections::HashMap, ops::Range};
use unicode_segmentation::UnicodeSegmentation;

#[derive(Clone, Copy, Default, PartialEq)]
pub struct Palette(pub bool);
impl Palette {
    pub fn pair(self, light: u32, dark: u32) -> Hsla {
        rgb(if self.0 { dark } else { light }).into()
    }
    pub fn paper(self) -> Hsla {
        self.pair(0xffffff, 0x1c1d20)
    }
    pub fn ink(self) -> Hsla {
        self.pair(0x25262a, 0xe5e5e7)
    }
    pub fn muted(self) -> Hsla {
        self.pair(0x686a70, 0xa3a5ac)
    }
    pub fn subtle(self) -> Hsla {
        self.pair(0x84868c, 0x94969d)
    }
    pub fn rail(self) -> Hsla {
        self.pair(0xf7f7f8, 0x18191b)
    }
    pub fn hover(self) -> Hsla {
        self.pair(0xeeeeef, 0x2b2c30)
    }
    pub fn active(self) -> Hsla {
        self.pair(0xe7e7e9, 0x34353a)
    }
    pub fn border(self) -> Hsla {
        self.pair(0xe7e7ea, 0x313236)
    }
    pub fn grid(self) -> Hsla {
        self.pair(0xdedfe2, 0x414247)
    }
    pub fn code(self, style: Typography) -> Self {
        Self(self.0 || style.dark_code)
    }
    pub fn block(self) -> Hsla {
        self.pair(0xf6f7f8, 0x242529)
    }
    pub fn cursor(self) -> Hsla {
        self.pair(0x13865d, 0x52d39a)
    }
    pub fn token(self, i: usize) -> Hsla {
        let (a, b) = [
            (0x8948aa, 0xca98ed),
            (0x15704c, 0x96cea0),
            (0xad521a, 0xeab27b),
            (0x818590, 0x9397a2),
            (0x235ca8, 0x8cb8ed),
            (0x946519, 0xf0cf93),
            (0xa53d57, 0xea93ac),
            (0x335883, 0xaac5e5),
            (0x954180, 0xca98ed),
            (0x916015, 0xedc996),
            (0xb54e1c, 0xeaa679),
            (0x245e91, 0x99bfec),
        ][i];
        self.pair(a, b)
    }
}

pub fn rect(x: f32, y: f32, w: f32, h: f32) -> Bounds<Pixels> {
    Bounds::new(point(px(x), px(y)), size(px(w), px(h)))
}
fn run(len: usize, face: Face, kind: &Kind, p: Palette) -> TextRun {
    let mono = face.code || matches!(kind, Kind::Code { .. });
    let mut font = if mono {
        font(BodyFont::Mono.family())
    } else {
        Font::default()
    };
    if face.bold || matches!(kind, Kind::Heading(_)) {
        font.weight = FontWeight::BOLD
    } else if matches!(kind, Kind::Table { header: true, .. }) {
        font.weight = FontWeight::SEMIBOLD
    }
    if face.italic {
        font.style = FontStyle::Italic
    }
    TextRun {
        len,
        font,
        color: if face.link {
            p.pair(0x2c6298, 0x8eb8e4)
        } else if matches!(kind, Kind::Quote(_)) {
            p.muted()
        } else {
            p.ink()
        },
        background_color: None,
        underline: (face.link || face.underline).then(|| UnderlineStyle {
            thickness: px(1.),
            color: None,
            wavy: false,
        }),
        strikethrough: face.strike.then(|| StrikethroughStyle {
            thickness: px(1.),
            color: None,
        }),
    }
}

// This space exists only in the shaped row. Markdown, clipboard text and
// cursor navigation keep using the document's original byte offsets.
const CODE_PAD: &str = "\u{a0}";

fn inline_runs(cell: &mut Cell, kind: &Kind, body: BodyFont, p: Palette) -> Vec<TextRun> {
    let mut runs = Vec::with_capacity(cell.spans.len());
    let mut padded = cell
        .spans
        .iter()
        .any(|s| s.face.code)
        .then(|| String::with_capacity(cell.text.len() + 2 * CODE_PAD.len()));
    for span in &mut cell.spans {
        let mut text = run(span.visible.len(), span.face, kind, p);
        if !span.face.code {
            text.font.family = body.family().into();
        }
        if let Some(line) = &mut padded {
            if span.face.code {
                line.push_str(CODE_PAD);
                runs.push(run(CODE_PAD.len(), Face::default(), kind, p));
            }
            let start = line.len();
            line.push_str(&cell.text[span.visible.clone()]);
            span.visible = start..line.len();
            if span.face.code {
                line.push_str(CODE_PAD);
                runs.push(text);
                runs.push(run(CODE_PAD.len(), Face::default(), kind, p));
                continue;
            }
        }
        runs.push(text);
    }
    if let Some(line) = padded {
        cell.text = line;
    }
    runs
}

struct Glyphs {
    cell: Cell,
    line: WrappedLine,
    x: f32,
    inset: f32,
    width: f32,
    height: f32,
}

impl Glyphs {
    fn position(&self, i: usize, lh: f32) -> Point<Pixels> {
        // At a wrap boundary, prefer the beginning of the new visual line.
        for (n, b) in self.line.wrap_boundaries().iter().enumerate() {
            if self.line.runs()[b.run_ix].glyphs[b.glyph_ix].index == i {
                return point(px(0.), px((n + 1) as f32 * lh));
            }
        }
        self.line.position_for_index(i, px(lh)).unwrap_or_default()
    }
    fn hit(&self, x: f32, y: f32, lh: f32) -> usize {
        let p = point(px(x), px(y.clamp(0., self.height - 1.)));
        let v = match self.line.closest_index_for_position(p, px(lh)) {
            Err(edge) | Ok(edge) => edge,
        };
        for span in &self.cell.spans {
            if span.face.code {
                if v + CODE_PAD.len() == span.visible.start {
                    return span.source.start;
                }
                if v > span.visible.end && v <= span.visible.end + CODE_PAD.len() {
                    return span.after;
                }
            }
        }
        // GPUI maps the entire final glyph to EOF once the pointer passes
        // its leading edge. Compare the actual last grapheme's two carets.
        if v == self.cell.text.len()
            && let Some((start, _)) = self.cell.text.grapheme_indices(true).next_back()
            && p.x < (self.position(start, lh).x + self.position(v, lh).x) / 2.
        {
            return self.cell.source(start);
        }
        self.cell.source(v)
    }
}

struct Picture {
    source: Resource,
    offset: usize,
    x: f32,
    max_width: f32,
    data: Option<std::sync::Arc<RenderImage>>,
    width: f32,
    height: f32,
}

struct Row {
    pictures: Vec<Picture>,
    glyphs: Vec<Glyphs>,
    height: f32,
    lh: f32,
    top: f32,
    pad: f32,
}

const QUOTE_STEP: f32 = 18.;

fn quote_pad(depth: usize, width: f32) -> f32 {
    (depth as f32 * QUOTE_STEP).min((width * 0.5 - 32.).max(0.))
}

impl Row {
    fn load_pictures(&mut self, window: &mut Window, cx: &mut App) {
        for picture in &mut self.pictures {
            if picture.data.is_none()
                && let Some(Ok(data)) = window.use_asset::<ImageAssetLoader>(&picture.source, cx)
            {
                let size = data.size(0);
                let (w, h) = (size.width.0 as f32, size.height.0 as f32);
                let scale = (picture.max_width / w).min(480. / h).min(1.);
                picture.width = w * scale;
                picture.height = h * scale;
                picture.data = Some(data);
                self.height += picture.height + 8.;
            }
        }
    }
    fn pictures_y(&self) -> f32 {
        self.height
            - self
                .pictures
                .iter()
                .filter(|pic| pic.data.is_some())
                .map(|pic| pic.height + 8.)
                .sum::<f32>()
    }
    fn nearest(&self, src: usize) -> Option<&Glyphs> {
        self.glyphs
            .iter()
            .min_by_key(|g| src.abs_diff(src.clamp(g.cell.range.start, g.cell.range.end)))
    }
    fn shape(
        doc: &Document,
        i: usize,
        width: f32,
        page: &Page,
        syntax: &mut Syntax,
        window: &Window,
    ) -> Self {
        let kind = doc.kind(i);
        let style = page.style;
        let p = page.row_palette(kind);
        let size = style.size;
        let line = (style.size * style.leading).round();
        let (font_size, lh, top, bottom, pad) = match kind {
            Kind::Heading(l) => (
                [0., 31., 25., 21., 19., 18., 17.][*l],
                if *l == 1 { 46. } else { 36. },
                10.,
                6.,
                0.,
            ),
            Kind::Table { .. } => (15., 24., 8., 8., 10.),
            Kind::Code { first, last, .. } => (
                style.code_size,
                style.code_line(),
                if *first { 12. } else { 0. },
                if *last { 12. } else { 0. },
                if style.line_numbers { 41. } else { 16. },
            ),
            Kind::List(item) => (
                size,
                line,
                1.,
                1.,
                (item.left() + quote_pad(item.quote.depth, width)).min(width * 0.5),
            ),
            Kind::Quote(q) => (size, line, 1., 1., quote_pad(q.depth, width)),
            Kind::Text if !doc.source_mode && doc.raw(i).is_empty() && doc.text.len_lines() > 1 => {
                (size, style.paragraph_gap, 0., 0., 0.)
            }
            Kind::Text | Kind::Rule if doc.source_mode => (15., 25., 0., 0., 0.),
            Kind::Rule => (size, 28., 0., 0., 0.),
            Kind::Text => (size, line, 1., 1., 0.),
            Kind::Hidden => {
                return Self {
                    glyphs: vec![],
                    pictures: vec![],
                    height: 0.,
                    lh: 0.,
                    top: 0.,
                    pad: 0.,
                };
            }
        };
        let mut height = lh;
        let mut glyphs = Vec::new();
        let mut pictures = Vec::new();
        let mut x = 0.;
        for (col, mut cell) in doc.cells(i).into_iter().enumerate() {
            let w = if let Kind::Table { widths, .. } = kind {
                widths[col] * width
            } else {
                width
            };
            let runs: Vec<TextRun> = if let Kind::Code { fence, .. } = kind {
                syntax
                    .spans(&doc.language(*fence), &cell.text)
                    .unwrap_or_else(|| vec![(cell.text.len(), None)])
                    .into_iter()
                    .map(|(len, t)| {
                        let mut r = run(len, Face::default(), kind, p);
                        if let Some(idx) = t {
                            r.color = p.token(idx)
                        }
                        r
                    })
                    .collect()
            } else {
                let body = if doc.source_mode {
                    BodyFont::System
                } else {
                    style.body_font
                };
                inline_runs(&mut cell, kind, body, p)
            };
            let text = if cell.text.is_empty() {
                " ".to_owned()
            } else {
                cell.text.clone()
            };
            let runs = if cell.text.is_empty() {
                vec![run(1, Face::default(), kind, p)]
            } else {
                runs
            };
            let line = window
                .text_system()
                .shape_text(
                    text.into(),
                    px(font_size),
                    &runs,
                    Some(px((w
                        - pad
                        - if matches!(kind, Kind::Code { .. }) {
                            16.
                        } else {
                            pad
                        })
                    .max(1.))),
                    None,
                )
                .expect("shape row")
                .remove(0);
            let h = lh * (line.wrap_boundaries().len() + 1) as f32;
            height = height.max(h);
            let mut inset = pad;
            if let Kind::Table { align, .. } = kind
                && line.wrap_boundaries().is_empty()
                && !cell.text.is_empty()
            {
                let free = (w - pad * 2. - f32::from(line.width())).max(0.);
                inset += match align[col] {
                    Alignment::Left => 0.,
                    Alignment::Center => free / 2.,
                    Alignment::Right => free,
                };
            }
            for (range, url) in &cell.images {
                if let Some(source) = crate::pictures::resolve(doc, url, page.network_images) {
                    pictures.push(Picture {
                        source,
                        offset: range.end,
                        x: x + pad,
                        max_width: (w - 2. * pad).max(1.),
                        data: None,
                        width: 0.,
                        height: 0.,
                    });
                }
            }
            glyphs.push(Glyphs {
                inset,
                cell,
                line,
                x,
                width: w,
                height: h,
            });
            x += w;
        }
        // Keep the final line clear of the controls, with identical geometry on blur.
        if matches!(kind, Kind::Code { last: true, .. }) {
            let last = &glyphs[0];
            if last.inset + f32::from(last.position(last.cell.text.len(), lh).x) > width - 173. {
                height += 24.;
            }
        }
        Self {
            pictures,
            glyphs,
            height: height + top + bottom,
            lh,
            top,
            pad,
        }
    }
}

#[derive(Default)]
pub struct Page {
    heights: Heights,
    pub style: Typography,
    pub network_images: bool,
    rows: HashMap<usize, Row>,
    pub bounds: Bounds<Pixels>,
    pub left: f32,
    pub width: f32,
    palette: Palette,
    visible: Range<usize>,
    pub label: Option<(Bounds<Pixels>, usize)>,
    pub copy_code: Option<(Bounds<Pixels>, Range<usize>)>,
    pub code_copied: bool,
    pub jump: Option<usize>,
    reset_heights: bool,
    pub recolor_code: bool,
    pub reveal: bool,
    #[cfg(feature = "verify")]
    pub scroll_events: usize,
}

const MARGIN: f32 = 28.;
impl Page {
    fn row_palette(&self, kind: &Kind) -> Palette {
        if matches!(kind, Kind::Code { .. }) {
            self.palette.code(self.style)
        } else {
            self.palette
        }
    }

    #[cfg(feature = "verify")]
    pub fn has_visible_text(&self, doc: &Document) -> bool {
        self.visible.clone().any(|i| {
            let row = &self.rows[&i];
            let y = self.y(doc, i);
            y + row.height > f32::from(self.bounds.top())
                && y < f32::from(self.bounds.bottom())
                && row.glyphs.iter().any(|g| !g.cell.text.is_empty())
        })
    }
    pub fn invalidate(&mut self, local: Option<usize>) {
        if let Some(i) = local {
            self.rows.remove(&i);
        } else {
            self.rows.clear();
            self.reset_heights = true;
        }
        self.jump = None;
        self.reveal = true;
    }
    fn measure(&mut self, doc: &Document, i: usize, syntax: &mut Syntax, window: &Window) {
        if !self.rows.contains_key(&i) {
            let row = Row::shape(doc, i, self.width, self, syntax, window);
            self.heights.set(i, row.height);
            self.rows.insert(i, row);
        }
    }
    #[cfg(feature = "verify")]
    pub fn has_picture(&self) -> bool {
        self.rows
            .values()
            .any(|r| r.pictures.iter().any(|p| p.data.is_some()))
    }
    #[cfg(feature = "verify")]
    pub fn cell_bounds(&self, doc: &Document, row: usize) -> Vec<Bounds<Pixels>> {
        let layout = &self.rows[&row];
        layout
            .glyphs
            .iter()
            .map(|g| {
                Bounds::new(
                    point(px(self.left + g.x), px(self.y(doc, row))),
                    size(px(g.width), px(layout.height)),
                )
            })
            .collect()
    }
    pub fn current(&self, doc: &Document) -> usize {
        self.jump
            .unwrap_or_else(|| self.heights.at(doc.scroll + 4.))
    }
    fn max_scroll(&self, doc: &Document) -> f32 {
        let content = self.heights.top(doc.index.rows.len());
        let viewport = f32::from(self.bounds.size.height);
        if content + 2. * MARGIN <= viewport {
            return 0.;
        }
        // Preserve the existing writing space below the last line.
        (content - viewport * 0.45).max(0.)
    }

    pub fn scrollbar(&self, doc: &Document) -> Option<Bounds<Pixels>> {
        let max = self.max_scroll(doc);
        let h = f32::from(self.bounds.size.height);
        if max == 0. || h <= 32. {
            return None;
        }
        let height = (h * h / (h + max)).max(32.);
        let y = (h - height) * (doc.scroll / max).clamp(0., 1.);
        Some(rect(
            f32::from(self.bounds.right()) - 9.,
            f32::from(self.bounds.top()) + y,
            5.,
            height,
        ))
    }

    pub fn drag_scroll(&mut self, doc: &mut Document, top: Pixels) {
        if let Some(thumb) = self.scrollbar(doc) {
            let ratio = f32::from(top - self.bounds.top())
                / f32::from(self.bounds.size.height - thumb.size.height);
            self.scroll(doc, ratio * self.max_scroll(doc) - doc.scroll);
        }
    }

    pub fn scroll(&mut self, doc: &mut Document, delta: f32) {
        #[cfg(feature = "verify")]
        {
            self.scroll_events += 1;
        }
        let max = self.max_scroll(doc);
        doc.scroll = (doc.scroll + delta).clamp(0., max);
        self.jump = None;
        self.reveal = false;
    }
    fn y(&self, doc: &Document, row: usize) -> f32 {
        f32::from(self.bounds.top()) + MARGIN + self.heights.top(row) - doc.scroll
    }
    pub fn prepare(
        &mut self,
        doc: &mut Document,
        syntax: &mut Syntax,
        bounds: Bounds<Pixels>,
        p: Palette,
        window: &mut Window,
        mut cx: Option<&mut App>,
    ) {
        let w = f32::from(bounds.size.width);
        let width = (w - 80.).clamp(80., self.style.width);
        self.bounds = bounds;
        self.left = f32::from(bounds.left()) + ((w - width) / 2.).round();
        let n = doc.index.rows.len();
        // Keep hit testing on the previous frame valid until the next layout.
        if std::mem::take(&mut self.recolor_code) {
            self.rows
                .retain(|i, _| !matches!(doc.index.rows.get(*i), Some(Kind::Code { .. })));
        }
        if self.reset_heights || self.width != width || p != self.palette {
            self.reset_heights = false;
            let row = self.heights.at(doc.scroll);
            let offset = doc.scroll - self.heights.top(row);
            self.palette = p;
            self.rows.clear();
            self.heights = Heights::new(
                (0..n)
                    .map(|i| match doc.kind(i) {
                        Kind::List(_) | Kind::Quote(_) | Kind::Text if !doc.source_mode => {
                            (self.style.size * self.style.leading).round() + 2.
                        }
                        kind => kind.estimate(self.style.code_line()),
                    })
                    .collect(),
            );
            let fresh = self.width == 0.;
            self.width = width;
            if !fresh {
                doc.scroll = self.heights.top(row) + offset
            } else if let Some((row, offset)) = doc.scroll_anchor
                && row < n
                && self.jump.is_none()
            {
                // A previous page may have measured many wrapped lines above
                // this one. Its absolute scroll offset belongs to that layout.
                self.measure(doc, row, syntax, window);
                doc.scroll = self.heights.top(row) + offset;
            }
        }
        if let Some(i) = self.jump.take() {
            doc.scroll = self.heights.top(i);
            self.reveal = false;
        }
        let h = f32::from(bounds.size.height);
        if self.reveal {
            self.reveal = false;
            self.measure(doc, doc.row(), syntax, window);
            if let Some(c) = self.cursor(doc, doc.selection.head) {
                let y = f32::from(c.top() - bounds.top());
                if y < 8. {
                    doc.scroll = (doc.scroll + y - MARGIN).max(0.)
                }
                if y > h - 38. {
                    doc.scroll += y - h + 50.
                }
            }
        }
        if doc.scroll > 0. && self.max_scroll(doc) == 0. {
            doc.scroll = 0.;
        }
        let first = self.heights.at(doc.scroll - MARGIN);
        let anchor = self.heights.at(doc.scroll);
        let screen_offset = self.heights.top(anchor) - doc.scroll;
        let mut end = first;
        while end < n && self.heights.top(end) < doc.scroll + h + 48. {
            self.measure(doc, end, syntax, window);
            if let Some(cx) = cx.as_deref_mut()
                && let Some(row) = self.rows.get_mut(&end)
                && !row.pictures.is_empty()
            {
                row.load_pictures(window, cx);
                self.heights.set(end, row.height);
            }
            if end < anchor {
                doc.scroll = self.heights.top(anchor) - screen_offset;
            }
            end += 1;
        }
        doc.scroll_anchor = Some((first, doc.scroll - self.heights.top(first)));
        self.visible = first..end;
        if self.rows.len() > 256 {
            self.rows.retain(|i, _| self.visible.contains(i));
        }
    }

    pub fn code_control_at(&self, at: Point<Pixels>) -> Option<Bounds<Pixels>> {
        let label = self.label?.0;
        let copy = self.copy_code.as_ref()?.0;
        [label, copy]
            .into_iter()
            .find(|bounds| bounds.contains(&at))
    }

    pub fn hit(&self, doc: &Document, pt: Point<Pixels>) -> Option<usize> {
        let y = f32::from(pt.y - self.bounds.top()) - MARGIN + doc.scroll;
        let row = self.heights.at(y);
        let row = if doc.kind(row) == &Kind::Hidden {
            row.saturating_sub(1)
        } else {
            row
        };
        let layout = self.rows.get(&row)?;
        let x = f32::from(pt.x) - self.left;
        if !layout.pictures.is_empty() {
            let mut top = self.heights.top(row) + layout.pictures_y();
            for pic in layout.pictures.iter().filter(|p| p.data.is_some()) {
                if y >= top && y < top + pic.height + 8. && x >= pic.x && x <= pic.x + pic.width {
                    return Some(doc.base(row) + pic.offset);
                }
                top += pic.height + 8.;
            }
        }
        let glyph = layout
            .glyphs
            .iter()
            .find(|g| x < g.x + g.width)
            .or(layout.glyphs.last())?;
        let src = glyph.hit(
            x - glyph.x - glyph.inset,
            y - self.heights.top(row) - layout.top,
            layout.lh,
        );
        Some(doc.base(row) + src)
    }
    pub fn task_bounds(&self, doc: &Document, row: usize) -> Option<Bounds<Pixels>> {
        let r = self.rows.get(&row)?;
        Some(rect(
            self.left + r.pad - 22.,
            self.y(doc, row) + 7.,
            16.,
            16.,
        ))
    }
    /// macOS can request the candidate rect between setMarkedText and the
    /// next frame. Use the same wrapping, scroll and cell offsets as paint.
    pub fn input_bounds(
        &mut self,
        doc: &mut Document,
        pos: usize,
        syntax: &mut Syntax,
        bounds: Bounds<Pixels>,
        window: &mut Window,
    ) -> Option<Bounds<Pixels>> {
        if self.reveal || self.reset_heights || self.bounds != bounds {
            self.prepare(doc, syntax, bounds, self.palette, window, None);
        }
        self.cursor(doc, pos)
            .or_else(|| self.cursor(doc, doc.selection.head))
    }

    pub fn cursor(&self, doc: &Document, offset: usize) -> Option<Bounds<Pixels>> {
        let row = doc.text.byte_to_line(offset);
        let src = offset - doc.base(row);
        let r = self.rows.get(&row)?;
        let g = r.nearest(src)?;
        let visible = g
            .cell
            .spans
            .iter()
            .find(|s| s.face.code && src == s.after && s.after > s.source.end)
            .map(|s| s.visible.end + CODE_PAD.len())
            .unwrap_or_else(|| g.cell.visible(src));
        let point = g.position(visible, r.lh);
        let x = self.left + g.x + g.inset + f32::from(point.x);
        let y = self.y(doc, row) + r.top + f32::from(point.y);
        Some(rect(x, y + 3., 1.7, r.lh - 6.))
    }
    fn highlight(
        palette: Palette,
        origin: Point<Pixels>,
        g: &Glyphs,
        lh: f32,
        range: Range<usize>,
        marked: bool,
        window: &mut Window,
    ) {
        let start = g.position(range.start, lh);
        let end = g.position(range.end, lh);
        let mut y = f32::from(start.y);
        while y <= f32::from(end.y) {
            let left = if y == f32::from(start.y) {
                f32::from(start.x)
            } else {
                0.
            };
            let right = if y == f32::from(end.y) {
                f32::from(end.x)
            } else {
                f32::from(g.line.width()).min(g.width)
            };
            if right > left {
                let b = rect(
                    f32::from(origin.x) + left,
                    f32::from(origin.y) + y + if marked { lh - 2. } else { 1. },
                    right - left,
                    if marked { 1. } else { lh - 2. },
                );
                window.paint_quad(fill(
                    b,
                    if marked {
                        palette.cursor()
                    } else {
                        palette.pair(0xdadde0, 0x484b51)
                    },
                ));
            }
            y += lh;
        }
    }

    pub fn paint(&mut self, doc: &Document, focused: bool, window: &mut Window, cx: &mut App) {
        let x = self.left;
        let w = self.width;
        self.label = None;
        self.copy_code = None;
        let selection = doc.selection.range();
        for i in self.visible.clone() {
            let r = &self.rows[&i];
            let y = self.y(doc, i);
            let base = doc.base(i);
            let p = self.row_palette(doc.kind(i));
            let depth = match doc.kind(i) {
                Kind::Quote(q) => q.depth,
                Kind::List(item) => item.quote.depth,
                _ => 0,
            };
            for level in 0..depth {
                let offset = level as f32 * QUOTE_STEP;
                if offset >= quote_pad(depth, w) {
                    break;
                }
                window.paint_quad(fill(rect(x + offset, y, 3., r.height), p.grid()));
            }
            match doc.kind(i) {
                Kind::Hidden => continue,
                Kind::Rule if !doc.source_mode => {
                    window.paint_quad(fill(
                        rect(x, y + (r.height / 2.).round(), w, 1.),
                        p.grid(),
                    ));
                    continue;
                }
                Kind::Table { header, .. } => {
                    if *header {
                        window.paint_quad(fill(rect(x, y, w, r.height), p.block()));
                        window.paint_quad(fill(rect(x, y, w, 1.), p.grid()));
                    }
                    for g in &r.glyphs {
                        window.paint_quad(fill(rect(x + g.x, y, 1., r.height), p.grid()));
                    }
                    window.paint_quad(fill(rect(x + w - 1., y, 1., r.height), p.grid()));
                    window.paint_quad(fill(rect(x, y + r.height - 1., w, 1.), p.grid()));
                }
                Kind::Code {
                    first, last, fence, ..
                } => {
                    let mut b = fill(rect(x, y, w, r.height), p.block());
                    if *first {
                        b.corner_radii.top_left = px(7.);
                        b.corner_radii.top_right = px(7.);
                    }
                    if *last {
                        b.corner_radii.bottom_left = px(7.);
                        b.corner_radii.bottom_right = px(7.);
                    }
                    window.paint_quad(b);
                    if self.style.line_numbers {
                        let number = (i - fence).to_string();
                        let mut t = run(number.len(), Face::default(), &Kind::Text, p);
                        t.color = p.subtle();
                        let line =
                            window
                                .text_system()
                                .shape_line(number.into(), px(11.), &[t], None);
                        let _ = line.paint(
                            point(px(x + 29.) - line.width, px(y + r.top)),
                            px(r.lh),
                            TextAlign::Left,
                            None,
                            window,
                            cx,
                        );
                    }
                    if *last
                        && focused
                        && matches!(doc.kind(doc.row()),Kind::Code{fence:f,..} if f==fence)
                    {
                        let lang = doc.language(*fence);
                        let label = language_info(&lang).map_or(lang.as_str(), |(_, label)| label);
                        let mut right = x + w - 7.;
                        let top = y + r.height - 29.;
                        let mut control = |text: String, dropdown: bool, check: bool| {
                            let mut t = run(text.len(), Face::default(), &Kind::Text, p);
                            t.color = p.muted();
                            let line =
                                window
                                    .text_system()
                                    .shape_line(text.into(), px(12.), &[t], None);
                            let width =
                                f32::from(line.width) + 14. + if dropdown { 18. } else { 0. };
                            right -= width;
                            let bounds = rect(right, top, width, 24.);
                            if bounds.contains(&window.mouse_position()) {
                                window.paint_quad(fill(bounds, p.active()).corner_radii(px(5.)));
                            }
                            if check {
                                let _ = window.paint_svg(
                                    rect(right + (width - 14.) / 2., top + 5., 14., 14.),
                                    "icons/check.svg".into(),
                                    None,
                                    TransformationMatrix::unit(),
                                    p.cursor(),
                                    cx,
                                );
                            } else {
                                let _ = line.paint(
                                    point(px(right + 7.), px(top + 2.)),
                                    px(20.),
                                    TextAlign::Left,
                                    None,
                                    window,
                                    cx,
                                );
                            }
                            if dropdown {
                                let _ = window.paint_svg(
                                    rect(right + width - 21., top + 5., 14., 14.),
                                    "icons/chevron-down.svg".into(),
                                    None,
                                    TransformationMatrix::unit(),
                                    p.muted(),
                                    cx,
                                );
                            }
                            right -= 4.;
                            bounds
                        };
                        let label: String = label.chars().take(12).collect();
                        self.label = Some((control(label, true, false), *fence));
                        let start = doc.base(fence + 1);
                        let end = base + r.glyphs[0].cell.range.end;
                        self.copy_code =
                            Some((control("复制".into(), false, self.code_copied), start..end));
                    }
                }
                Kind::Quote(_) => {}
                Kind::List(item) => {
                    let left = x + r.pad;
                    if let Some(checked) = item.checked {
                        let bounds = self.task_bounds(doc, i).unwrap();
                        window.paint_quad(
                            fill(bounds, if checked { p.ink() } else { p.muted() })
                                .corner_radii(px(4.)),
                        );
                        if !checked {
                            window.paint_quad(
                                fill(rect(left - 20.5, y + 8.5, 13., 13.), p.paper())
                                    .corner_radii(px(3.)),
                            );
                        } else {
                            let mut t = run("✓".len(), Face::default(), &Kind::Text, p);
                            t.color = p.paper();
                            let line =
                                window
                                    .text_system()
                                    .shape_line("✓".into(), px(12.), &[t], None);
                            let _ = line.paint(
                                point(px(left - 14.) - line.width / 2., px(y + 7.)),
                                px(16.),
                                TextAlign::Left,
                                None,
                                window,
                                cx,
                            );
                        }
                    } else if let Some(number) = item.number {
                        let label = format!("{number}.");
                        let mut t = run(label.len(), Face::default(), &Kind::Text, p);
                        t.color = p.muted();
                        let line =
                            window
                                .text_system()
                                .shape_line(label.into(), px(15.), &[t], None);
                        let _ = line.paint(
                            point(px(left - 7.) - line.width, px(y + r.top)),
                            px(r.lh),
                            TextAlign::Left,
                            None,
                            window,
                            cx,
                        );
                    } else {
                        window.paint_quad(
                            fill(rect(left - 16., y + 13., 5., 5.), p.muted()).corner_radii(px(3.)),
                        );
                    }
                }
                _ => {}
            }
            if !r.pictures.is_empty() {
                let mut top = y + r.pictures_y();
                for pic in &r.pictures {
                    if let Some(data) = &pic.data {
                        let bounds = rect(x + pic.x, top + 4., pic.width, pic.height);
                        let _ = window.paint_image(
                            self.bounds,
                            bounds,
                            Corners::default(),
                            data.clone(),
                            0,
                            false,
                        );
                        top += pic.height + 8.;
                    }
                }
            }
            for g in &r.glyphs {
                let origin = point(px(x + g.x + g.inset), px(y + r.top));
                for span in g.cell.spans.iter().filter(|s| s.face.code) {
                    let start = g.position(span.visible.start - CODE_PAD.len(), r.lh);
                    let end = g.position(span.visible.end + CODE_PAD.len(), r.lh);
                    let height = (self.style.size + 5.).min(r.lh - 2.);
                    let mut top = start.y;
                    while top <= end.y {
                        let x1 = if top == start.y { start.x } else { px(0.) };
                        let x2 = if top == end.y {
                            end.x
                        } else {
                            px(g.width - 2. * g.inset)
                        };
                        if x2 > x1 {
                            let bounds = Bounds::new(
                                origin + point(x1, top + px((r.lh - height) / 2.)),
                                size(x2 - x1, px(height)),
                            );
                            window.paint_quad(fill(bounds, p.hover()).corner_radii(px(4.)));
                        }
                        top += px(r.lh);
                    }
                }
                for (range, marked) in [(Some(&selection), false), (doc.marked.as_ref(), true)] {
                    if let Some(s) = range
                        && s.end > base + g.cell.range.start
                        && s.start < base + g.cell.range.end
                    {
                        let a = g.cell.visible(s.start.saturating_sub(base));
                        let b = g.cell.visible(s.end.saturating_sub(base));
                        if a < b {
                            Self::highlight(p, origin, g, r.lh, a..b, marked, window)
                        }
                    }
                }
                let _ = g
                    .line
                    .paint(origin, px(r.lh), TextAlign::Left, None, window, cx);
            }
        }
        if focused
            && selection.is_empty()
            && let Some(c) = self.cursor(doc, doc.selection.head)
        {
            window.paint_quad(fill(c, self.row_palette(doc.kind(doc.row())).cursor()));
        }
    }
}

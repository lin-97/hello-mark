use crate::{Editor, document::Selection};
use gpui::*;
use std::ops::Range;

#[cfg(target_os = "macos")]
pub fn request_input_frame(window: &Window) {
    unsafe extern "C" {
        fn hm_request_input_frame();
    }
    if window.is_window_active() {
        // SAFETY: GPUI delivers editing events on the AppKit main thread.
        unsafe { hm_request_input_frame() };
    }
}

impl Editor {
    fn input(&self) -> &crate::document::Document {
        self.finder
            .as_ref()
            .map_or_else(|| self.doc(), |f| &f.query)
    }
    fn input_mut(&mut self) -> &mut crate::document::Document {
        if let Some(f) = &mut self.finder {
            &mut f.query
        } else {
            &mut self.docs[self.active]
        }
    }
    fn utf16_range(&self, range: Range<usize>) -> Range<usize> {
        self.input().utf16(range.start)..self.input().utf16(range.end)
    }
    fn input_range(&self, range: Option<Range<usize>>) -> Range<usize> {
        let d = self.input();
        range
            .map(|r| d.bytes(r))
            .or_else(|| d.marked.clone())
            .unwrap_or_else(|| d.selection.range())
    }
    pub fn changed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.popup = None;
        self.schedule_drafts(window, cx);
        window.notify_text_input_changed(&self.focus);
        cx.notify();
    }
}

impl EntityInputHandler for Editor {
    fn text_for_range(
        &mut self,
        range: Range<usize>,
        actual: &mut Option<Range<usize>>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<String> {
        let bytes = self.input().bytes(range);
        *actual = Some(self.utf16_range(bytes.clone()));
        Some(self.input().text.byte_slice(bytes).to_string())
    }
    fn selected_text_range(
        &mut self,
        _: bool,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        let s = self.input().selection;
        Some(UTF16Selection {
            range: self.utf16_range(s.range()),
            reversed: s.head < s.anchor,
        })
    }
    fn set_selected_text_range(
        &mut self,
        range: Range<usize>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let bytes = self.input().bytes(range);
        self.input_mut().selection = Selection {
            anchor: bytes.start,
            head: bytes.end,
        };
        self.page.reveal = true;
        window.notify_text_selection_changed(&self.focus);
        cx.notify();
    }
    fn text_length_utf16(&mut self, _: &mut Window, _: &mut Context<Self>) -> Option<usize> {
        Some(self.input().text.len_utf16_cu())
    }
    fn marked_text_range(&self, _: &mut Window, _: &mut Context<Self>) -> Option<Range<usize>> {
        self.input().marked.clone().map(|r| self.utf16_range(r))
    }
    fn unmark_text(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.input_mut().marked.take().is_some() && self.finder.is_some() {
            self.refresh_hits(window, cx);
        }
        self.changed(window, cx);
    }
    fn paste(&mut self, item: ClipboardItem, w: &mut Window, cx: &mut Context<Self>) {
        if self.finder.is_some() {
            if let Some(text) = item.text() {
                self.replace_text_in_range(None, &text, w, cx);
            }
        } else {
            self.paste_item(item, false, w, cx)
        }
    }
    fn replace_text_in_range(
        &mut self,
        range: Option<Range<usize>>,
        text: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let r = self.input_range(range);
        let doc = self.input_mut();
        let local = if text.contains('|')
            && doc.kind(doc.row()).table()
            && doc.text.byte_to_line(r.start) == doc.text.byte_to_line(r.end)
        {
            doc.replace(r, &crate::table::escape(text))
        } else {
            doc.replace(r, text)
        };
        if self.finder.is_some() {
            self.refresh_hits(window, cx)
        } else {
            self.page.invalidate(local)
        }
        self.changed(window, cx);
        #[cfg(target_os = "macos")]
        request_input_frame(window);
    }
    fn replace_and_mark_text_in_range(
        &mut self,
        range: Option<Range<usize>>,
        text: &str,
        selection: Option<Range<usize>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let r = self.input_range(range);
        let start = r.start;
        let d = self.input_mut();
        let local = d.replace(r, text);
        if !text.is_empty() {
            d.marked = Some(start..start + text.len())
        }
        if let Some(s) = selection {
            let offset = d.utf16(start);
            let len = text.encode_utf16().count();
            let bytes = d.bytes(offset + s.start.min(len)..offset + s.end.min(len));
            d.selection = Selection {
                anchor: bytes.start,
                head: bytes.end,
            };
        }
        if self.finder.is_some() {
            self.refresh_hits(window, cx)
        } else {
            self.page.invalidate(local)
        }
        self.changed(window, cx);
        #[cfg(target_os = "macos")]
        request_input_frame(window);
    }
    fn bounds_for_range(
        &mut self,
        range: Range<usize>,
        bounds: Bounds<Pixels>,
        window: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        if let Some(f) = &self.finder {
            return Some(f.bounds);
        }
        let d = &mut self.docs[self.active];
        let pos = if d.marked.is_some() {
            d.selection.head
        } else {
            d.bytes(range).start
        };
        self.page
            .input_bounds(d, pos, &mut self.syntax, bounds, window)
    }
    fn character_index_for_point(
        &mut self,
        p: Point<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<usize> {
        if self.finder.is_some() {
            return None;
        }
        self.page
            .hit(self.input(), p)
            .map(|b| self.input().utf16(b))
    }
}

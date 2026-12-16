use crate::{
    Command::{self, *},
    Editor, Popup,
    layout::Palette,
    markdown::Kind,
    navigation::Tip,
    table::{ACTIONS, TableAction},
    ui::{entry, icon},
};
use gpui::{prelude::*, *};

type Tool = (Command, &'static str, &'static str);
const INLINE: &[Tool] = &[
    (BoldText, "加粗", "bold"),
    (ItalicText, "斜体", "italic"),
    (UnderlineText, "下划线", "underline"),
    (StrikeText, "删除线", "strikethrough"),
    (InlineCode, "行内代码", "code-xml"),
    (EditLink, "链接", "link"),
    (ClearFormat, "清除格式", "remove-formatting"),
];
const BLOCKS: &[Tool] = &[
    (UnorderedList, "无序列表", "list"),
    (OrderedList, "有序列表", "list-ordered"),
    (TaskList, "任务列表", "list-todo"),
    (QuoteBlock, "引用", "quote"),
    (InsertTable, "插入表格", "table"),
    (InsertCode, "插入代码块", "square-dashed-bottom-code"),
];
const CLIPBOARD: &[Tool] = &[
    (CutText, "剪切", "scissors"),
    (CopyText, "复制", "copy"),
    (CopyPlain, "复制为纯文本", "clipboard-type"),
    (PasteText, "粘贴", "clipboard"),
    (PastePlain, "粘贴为纯文本", "clipboard-paste"),
    (AllText, "全选", "square-dashed"),
];

fn shortcut(action: Command) -> &'static str {
    let (mac, other) = match action {
        CutText => ("⌘X", "Ctrl+X"),
        CopyText => ("⌘C", "Ctrl+C"),
        CopyPlain => ("⌘⇧C", "Ctrl+Shift+C"),
        PasteText => ("⌘V", "Ctrl+V"),
        PastePlain => ("⌘⇧V", "Ctrl+Shift+V"),
        AllText => ("⌘A", "Ctrl+A"),
        _ => return "",
    };
    if cfg!(target_os = "macos") {
        mac
    } else {
        other
    }
}

impl Editor {
    fn toolbar_width(&self) -> f32 {
        if self.doc().kind(self.doc().row()).table() || self.page.bounds.size.width < px(394.) {
            242.
        } else {
            378.
        }
    }

    pub fn selection_toolbar(&mut self) {
        let d = self.doc();
        let range = d.selection.range();
        if !self.prefs.selection_toolbar
            || d.source_mode
            || range.is_empty()
            || matches!(
                d.kind(d.row()),
                Kind::Code { .. } | Kind::Hidden | Kind::Rule
            )
        {
            return;
        }
        let Some(head) = self.page.cursor(d, d.selection.head) else {
            return;
        };
        let first = self.page.cursor(d, range.start).unwrap_or(head);
        let last = self.page.cursor(d, range.end).unwrap_or(head);
        let x = if first.top() == last.top() {
            (first.left() + last.right()) / 2.
        } else {
            first.left() + px(90.)
        };
        let bounds = self.page.bounds;
        let inset = px(self.toolbar_width() / 2. + 8.);
        let x = x.max(bounds.left() + inset).min(bounds.right() - inset);
        let y = if first.top() < bounds.top() + px(54.) && last.bottom() + px(54.) < bounds.bottom()
        {
            last.bottom() + px(8.)
        } else {
            first.top() - px(50.)
        };
        self.popup = Some(Popup::Selection(point(x, y)));
    }

    fn enabled(&self, action: Command) -> bool {
        match action {
            CopyText | CutText | CopyPlain | ClearFormat => {
                !self.doc().selection.range().is_empty()
            }
            EditLink => self.doc().can_link(),
            _ => true,
        }
    }

    fn tools(&self, items: &[Tool], p: Palette, cx: &Context<Self>) -> Div {
        div()
            .flex()
            .flex_1()
            .items_center()
            .children(items.iter().map(|&(action, title, name)| {
                let enabled = self.enabled(action);
                div()
                    .id(title)
                    .role(Role::Button)
                    .aria_label(title)
                    .flex()
                    .flex_1()
                    .items_center()
                    .justify_center()
                    .rounded(px(5.))
                    .h(px(30.))
                    .child(icon(name, if enabled { p.ink() } else { p.subtle() }))
                    .tooltip(move |_, cx| cx.new(|_| Tip(title.into(), p)).into())
                    .when(!enabled, |s| s.opacity(0.5))
                    .when(enabled, |s| {
                        s.cursor_pointer()
                            .hover(move |s| s.bg(p.active()))
                            .on_click(
                                cx.listener(move |this, _, w, cx| this.command(action, w, cx)),
                            )
                    })
            }))
    }

    pub fn selection_menu(
        &self,
        menu: Div,
        at: Point<Pixels>,
        p: Palette,
        cx: &Context<Self>,
    ) -> Div {
        let width = self.toolbar_width();
        let bar = menu
            .relative()
            .flex_row()
            .items_center()
            .w(px(width))
            .when(width > 242., |s| {
                s.child(self.tools(&BLOCKS[..4], p, cx).flex_none().w(px(124.)))
                    .child(div().mx(px(6.)).w(px(1.)).h(px(18.)).bg(p.border()))
            })
            .child(self.tools(INLINE, p, cx));
        div().absolute().child(
            anchored()
                .position(at - point(px(width / 2.), px(0.)))
                .snap_to_window_with_margin(px(6.))
                .child(bar),
        )
    }

    pub fn text_menu(&self, menu: Div, p: Palette, cx: &Context<Self>) -> Div {
        let doc = self.doc();
        let kind = doc.kind(doc.row());
        let divider = || div().h(px(1.)).mx(px(5.)).my(px(4.)).bg(p.border());
        let row = |tools| self.tools(tools, p, cx).flex_none().w_full();
        if let Kind::Table { widths, header, .. } = kind {
            return menu
                .children(
                    ACTIONS
                        .into_iter()
                        .filter(|(a, _)| {
                            !(*header
                                && matches!(a, TableAction::RemoveRow | TableAction::RowAbove)
                                || widths.len() == 1 && *a == TableAction::RemoveCol)
                        })
                        .enumerate()
                        .map(|(i, (action, label))| {
                            entry(i, label, false, p).on_click(cx.listener(
                                move |this, _, w, cx| {
                                    let edit = this.docs[this.active].edit_table(action);
                                    this.page.invalidate(edit);
                                    this.changed(w, cx)
                                },
                            ))
                        }),
                )
                .child(divider())
                .child(row(INLINE))
                .child(row(CLIPBOARD));
        }

        let format =
            !matches!(kind, Kind::Code { .. } | Kind::Hidden | Kind::Rule) && !doc.source_mode;
        menu.when(format, |s| s.child(row(INLINE)).child(divider()))
            .children(CLIPBOARD.iter().map(|&(action, label, glyph)| {
                let enabled = self.enabled(action);
                div()
                    .id(label)
                    .role(Role::Button)
                    .aria_label(label)
                    .w_full()
                    .flex()
                    .items_center()
                    .h(px(31.))
                    .gap(px(10.))
                    .px(px(9.))
                    .text_size(px(14.))
                    .rounded(px(5.))
                    .child(icon(glyph, p.muted()))
                    .child(div().flex_1().child(label))
                    .child(
                        div()
                            .text_size(px(12.))
                            .text_color(p.muted())
                            .child(shortcut(action)),
                    )
                    .when(!enabled, |s| s.opacity(0.45))
                    .when(enabled, |s| {
                        s.cursor_pointer().hover(move |s| s.bg(p.hover())).on_click(
                            cx.listener(move |this, _, w, cx| this.command(action, w, cx)),
                        )
                    })
            }))
            .when(format, |s| {
                s.child(divider())
                    .child(
                        div().flex().w_full().children(
                            [
                                ("正文", Paragraph),
                                ("H1", Heading1),
                                ("H2", Heading2),
                                ("H3", Heading3),
                                ("H4", Heading4),
                                ("H5", Heading5),
                                ("H6", Heading6),
                            ]
                            .into_iter()
                            .map(|(label, action)| {
                                div()
                                    .id(label)
                                    .role(Role::Button)
                                    .aria_label(label)
                                    .flex_1()
                                    .flex()
                                    .h(px(30.))
                                    .items_center()
                                    .justify_center()
                                    .text_size(px(13.))
                                    .rounded(px(5.))
                                    .child(label)
                                    .cursor_pointer()
                                    .hover(move |s| s.bg(p.active()))
                                    .on_click(cx.listener(move |this, _, w, cx| {
                                        this.command(action, w, cx)
                                    }))
                            }),
                        ),
                    )
                    .child(row(BLOCKS))
            })
    }
}

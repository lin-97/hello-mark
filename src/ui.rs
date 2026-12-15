use crate::{Command, Editor, Popup, Theme, highlight::LANGUAGES, layout::Palette};
use gpui::{prelude::*, *};

// Keep GPUI's layout, hit targets and painted glyphs for the visible headings
// between keystrokes that only change the body of the current section.
pub(crate) struct OutlineView {
    editor: WeakEntity<Editor>,
    document: uuid::Uuid,
    revision: u64,
    selected: usize,
    palette: Palette,
}

impl Render for OutlineView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.editor
            .update(cx, |editor, cx| {
                editor.outline_panel(self.palette, self.selected, cx)
            })
            .expect("the editor owns its outline")
    }
}

pub fn icon(name: &'static str, color: Hsla) -> Svg {
    svg()
        .path(format!("icons/{name}.svg"))
        .size(px(16.))
        .flex_none()
        .text_color(color)
}
pub fn button(name: &'static str, p: Palette) -> Stateful<Div> {
    let label = match name {
        "panel-left" => "切换文件栏",
        "panel-right" => "切换文档大纲",
        "arrow-left" => "后退",
        "arrow-right" => "前进",
        "plus" => "新建文档",
        "search" => "查找",
        "settings-2" => "显示设置",
        "circle-arrow-up" => "查看预览版更新",
        "maximize" => "进入专注模式",
        "minimize" => "退出专注模式",
        "monitor" | "moon" | "sun" => "切换主题",
        "ellipsis" => "更多操作",
        "x" => "关闭查找",
        _ => name,
    };
    div()
        .id(name)
        .role(Role::Button)
        .aria_label(label)
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .size(px(28.))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(6.))
        .hover(move |s| s.bg(p.active()))
        .cursor_pointer()
        .child(icon(
            name,
            if name == "circle-arrow-up" {
                p.pair(0x246bc5, 0x79b8ff)
            } else {
                p.muted()
            },
        ))
}
pub fn caption(text: &'static str, p: Palette) -> Div {
    div()
        .text_size(px(12.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(p.subtle())
        .child(text)
}
pub fn dragbar() -> Div {
    div()
        .h(px(48.))
        .flex_none()
        .flex()
        .items_center()
        .on_mouse_down(MouseButton::Left, |e, w, _| {
            if e.click_count == 2 {
                w.zoom_window()
            } else {
                w.start_window_move()
            }
        })
}
pub(crate) fn entry(
    id: usize,
    label: impl Into<SharedString>,
    checked: bool,
    p: Palette,
) -> Stateful<Div> {
    div()
        .id(("item", id))
        .flex()
        .items_center()
        .justify_between()
        .w_full()
        .h(px(30.))
        .px(px(9.))
        .text_size(px(13.))
        .rounded(px(5.))
        .hover(move |s| s.bg(p.hover()))
        .cursor_pointer()
        .child(label.into())
        .when(checked, |row| row.child(icon("check", p.muted())))
}
impl Editor {
    fn popup_menu(&self, popup: Popup, p: Palette, w: &Window, cx: &mut Context<Self>) -> Div {
        let menu = div()
            .absolute()
            .flex()
            .flex_col()
            .w(px(162.))
            .p(px(5.))
            .bg(p.paper())
            .border_1()
            .border_color(p.border())
            .rounded(px(9.))
            .shadow_md()
            .occlude()
            .on_mouse_down_out(cx.listener(|this, _, _, cx| {
                this.popup = None;
                cx.notify()
            }));
        match popup {
            Popup::File(at, path, dir) => self.file_menu(menu, at, (path, dir), p, w, cx),
            Popup::Context(at) => {
                use crate::markdown::Kind;
                use crate::table::{ACTIONS, TableAction};
                use Command::*;
                let d = self.doc();
                let kind = d.kind(d.row());
                let menu = menu
                    .left(at.x.min(w.viewport_size().width - px(170.)))
                    .top(at.y.min(w.viewport_size().height - px(344.)));
                if let Kind::Table { widths, header, .. } = kind {
                    return menu.children(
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
                    );
                }
                let mut actions = vec![("复制", CopyText), ("粘贴", PasteText)];
                if !matches!(kind, Kind::Code { .. }) {
                    if !d.selection.range().is_empty() {
                        actions.extend([
                            ("加粗", BoldText),
                            ("斜体", ItalicText),
                            ("行内代码", InlineCode),
                        ])
                    }
                    actions.extend([
                        ("正文", Paragraph),
                        ("引用", QuoteBlock),
                        ("无序列表", UnorderedList),
                        ("有序列表", OrderedList),
                        ("任务列表", TaskList),
                    ]);
                }
                menu.children(actions.into_iter().enumerate().map(|(i, (label, action))| {
                    entry(i, label, false, p)
                        .on_click(cx.listener(move |this, _, w, cx| this.command(action, w, cx)))
                }))
            }
            Popup::Theme => menu.left(px(45.)).bottom(px(49.)).children(
                [
                    (Theme::System, "跟随系统"),
                    (Theme::Light, "浅色"),
                    (Theme::Dark, "深色"),
                ]
                .into_iter()
                .enumerate()
                .map(|(i, (theme, label))| {
                    entry(i, label, theme == self.prefs.theme, p).on_click(cx.listener(
                        move |this, _, _, cx| {
                            this.prefs.theme = theme;
                            this.prefs.save();
                            this.popup = None;
                            cx.notify()
                        },
                    ))
                }),
            ),
            Popup::Brand => menu.left(px(16.)).top(px(76.)).children(
                [
                    ("新建文档", Command::NewFile),
                    ("打开文件…", Command::OpenFile),
                    ("打开文件夹…", Command::OpenFolder),
                    ("保存", Command::SaveFile),
                    ("另存为…", Command::SaveAs),
                ]
                .into_iter()
                .enumerate()
                .map(|(i, (label, action))| {
                    entry(i, label, false, p)
                        .on_click(cx.listener(move |this, _, w, cx| this.command(action, w, cx)))
                }),
            ),
            Popup::More => {
                let star = self
                    .doc()
                    .path
                    .as_ref()
                    .is_some_and(|path| self.prefs.favorites.contains(path));
                menu.right(px(14.)).top(px(47.)).children(
                    [
                        ("保存", Command::SaveFile),
                        ("另存为…", Command::SaveAs),
                        ("定位标题", Command::Headings),
                        ("插入表格", Command::InsertTable),
                        ("插入代码块", Command::InsertCode),
                        (
                            if star { "取消收藏" } else { "添加收藏" },
                            Command::ToggleStar,
                        ),
                        ("导出 HTML…", Command::ExportHtml),
                        ("导出 PDF…", Command::ExportPdf),
                        ("打印…", Command::PrintFile),
                        ("关闭文档", Command::CloseFile),
                    ]
                    .into_iter()
                    .filter(|(_, cmd)| *cmd != Command::ToggleStar || self.doc().path.is_some())
                    .enumerate()
                    .map(|(i, (label, action))| {
                        entry(i, label, false, p).on_click(
                            cx.listener(move |this, _, w, cx| this.command(action, w, cx)),
                        )
                    }),
                )
            }
            Popup::Options => menu
                .left(px(12.))
                .bottom(px(49.))
                .w(px(190.))
                .children(
                    [
                        ("显示大纲", Command::ToggleOutline, self.prefs.show_outline),
                        (
                            "Markdown 源码",
                            Command::ToggleSource,
                            self.doc().source_mode,
                        ),
                        ("专注模式", Command::ToggleFocus, self.zen),
                    ]
                    .into_iter()
                    .enumerate()
                    .map(|(i, (label, action, checked))| {
                        entry(i, label, checked, p).on_click(
                            cx.listener(move |this, _, w, cx| this.command(action, w, cx)),
                        )
                    }),
                )
                .child(
                    entry(3, "首存图片到 assets", self.prefs.save_images, p).on_click(cx.listener(
                        |this, _, _, cx| {
                            this.prefs.save_images = !this.prefs.save_images;
                            this.prefs.save();
                            cx.notify();
                        },
                    )),
                )
                .child(
                    entry(4, "导入 1.x 数据…", false, p)
                        .on_click(cx.listener(|this, _, w, cx| this.import_backup(w, cx))),
                )
                .child(div().my(px(4.)).h(px(1.)).bg(p.border()))
                .child(
                    entry(5, "启动时检查更新", self.prefs.automatic, p).on_click(cx.listener(
                        |this, _, _, cx| {
                            this.prefs.automatic = !this.prefs.automatic;
                            this.prefs.save();
                            cx.notify();
                        },
                    )),
                )
                .child(
                    entry(
                        6,
                        if self.updates.downloading {
                            "正在下载并校验…"
                        } else if self.updates.checking {
                            "正在检查…"
                        } else {
                            "检查预览版更新…"
                        },
                        false,
                        p,
                    )
                    .on_click(cx.listener(|this, _, w, cx| {
                        this.popup = None;
                        this.check_updates(true, w, cx);
                        cx.notify();
                    })),
                ),
            Popup::Language(fence, bounds) => {
                let y = bounds.bottom().min(w.viewport_size().height - px(236.));
                let current = self.doc().language(fence);
                menu.left(bounds.right() - px(162.))
                    .top(y)
                    .children(LANGUAGES.iter().enumerate().map(|(i, &(lang, label))| {
                        entry(i, label, lang == crate::highlight::canonical(&current), p).on_click(
                            cx.listener(move |this, _, w, cx| {
                                this.docs[this.active].change_language(fence, lang);
                                this.page.invalidate(None);
                                this.changed(w, cx);
                            }),
                        )
                    }))
                    .child(entry(6, "复制代码", false, p).on_click(cx.listener(
                        move |this, _, _, cx| {
                            let doc = this.doc();
                            let last = (fence + 1..doc.index.rows.len())
                                .find(|i| {
                                    matches!(
                                        doc.kind(*i),
                                        crate::markdown::Kind::Code { last: true, .. }
                                    )
                                })
                                .unwrap();
                            let end = if matches!(
                                doc.kind(last),
                                crate::markdown::Kind::Code { empty: true, .. }
                            ) {
                                doc.base(last)
                            } else {
                                doc.base(last) + doc.raw(last).len()
                            };
                            let range = doc.base(fence + 1)..end;
                            cx.write_to_clipboard(ClipboardItem::new_string(
                                doc.text.byte_slice(range).to_string(),
                            ));
                            this.popup = None;
                            cx.notify();
                        },
                    )))
            }
        }
    }

    fn cached_outline(&mut self, p: Palette, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let d = self.doc();
        let current = self.page.current(d);
        let selected = d
            .index
            .headings
            .partition_point(|h| h.0 <= current)
            .saturating_sub(1);
        let (document, revision) = (d.id, d.outline_revision);
        if self.outline_view.as_ref().is_none_or(|entity| {
            let view = entity.read(cx);
            view.document != document
                || view.revision != revision
                || view.selected != selected
                || view.palette != p
        }) {
            let editor = cx.weak_entity();
            self.outline_view = Some(cx.new(|_| OutlineView {
                editor,
                document,
                revision,
                selected,
                palette: p,
            }));
        }
        self.outline_view
            .clone()
            .unwrap()
            .cached(StyleRefinement::default().w(px(207.)).h_full().flex_none())
    }

    fn outline_panel(&self, p: Palette, selected: usize, cx: &mut Context<Self>) -> Div {
        let items = uniform_list(
            "outline",
            self.doc().index.headings.len(),
            cx.processor(move |this, items: std::ops::Range<usize>, _, cx| {
                items
                    .map(|i| {
                        let (row, level, ref text) = this.doc().index.headings[i];
                        let active = i == selected;
                        div()
                            .id(("heading", i))
                            .role(Role::Button)
                            .aria_label(text.clone())
                            .aria_selected(active)
                            .flex()
                            .items_center()
                            .h(px(30.))
                            .cursor_pointer()
                            .border_l_2()
                            .border_color(if active { p.ink() } else { p.border() })
                            .pl(px(13. + (level - 1) as f32 * 11.))
                            .pr(px(7.))
                            .text_size(px(13.))
                            .text_color(if active { p.ink() } else { p.muted() })
                            .when(active, |s| s.font_weight(FontWeight::SEMIBOLD))
                            .hover(move |s| s.bg(p.rail()))
                            .child(div().truncate().child(text.clone()))
                            .on_click(cx.listener(move |this, _, w, cx| {
                                this.jump(row);
                                this.changed(w, cx)
                            }))
                    })
                    .collect()
            }),
        )
        .track_scroll(&self.outline)
        .flex_1()
        .min_h_0()
        .w_full();
        div()
            .w(px(207.))
            .h_full()
            .flex_none()
            .flex()
            .flex_col()
            .pr(px(14.))
            .pb(px(8.))
            .child(caption("文档大纲", p).ml(px(15.)).mt(px(35.)).mb(px(10.)))
            .child(items)
    }
}

impl Render for Editor {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        #[cfg(target_os = "macos")]
        {
            unsafe extern "C" {
                fn hm_prepare_frame();
            }
            // SAFETY: GPUI renders the editor on the AppKit main thread.
            unsafe { hm_prepare_frame() };
        }
        let dark = match self.prefs.theme {
            Theme::System => matches!(
                w.appearance(),
                WindowAppearance::Dark | WindowAppearance::VibrantDark
            ),
            Theme::Light => false,
            Theme::Dark => true,
        };
        let p = Palette(dark);
        let view = cx.entity();
        let paint = view.clone();
        let body = canvas(
            move |bounds, w, cx| {
                view.update(cx, |this, cx| {
                    if this.page.style != this.prefs.typography {
                        this.page.style = this.prefs.typography;
                        if this.page.width != 0. {
                            this.page.invalidate(None);
                        }
                    }
                    this.page.prepare(
                        &mut this.docs[this.active],
                        &mut this.syntax,
                        bounds,
                        p,
                        w,
                        Some(cx),
                    );
                    this.syntax.load_requested(cx);
                });
            },
            move |bounds, (), w, cx| {
                let focus = paint.read(cx).focus.clone();
                w.handle_input(&focus, ElementInputHandler::new(bounds, paint.clone()), cx);
                paint.update(cx, |this, cx| {
                    this.page.paint(
                        &this.docs[this.active],
                        focus.is_focused(w) && this.finder.is_none(),
                        w,
                        cx,
                    );
                });
            },
        )
        .size_full();
        let d = self.doc();
        let center = div()
            .flex_1()
            .min_w_0()
            .h_full()
            .overflow_hidden()
            .id("document")
            .role(Role::MultilineTextInput)
            .aria_label("Markdown 正文")
            .when(w.is_a11y_active(), |s| s.aria_value(d.raw(d.row())))
            .cursor(CursorStyle::IBeam)
            .on_mouse_down(MouseButton::Right, cx.listener(Self::mouse_down))
            .on_mouse_down(MouseButton::Left, cx.listener(Self::mouse_down))
            .on_mouse_move(cx.listener(Self::mouse_move))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, _, _| this.dragging = false),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|this, _, _, _| this.dragging = false),
            )
            .on_scroll(cx.listener(|this, e: &ScrollEvent, _, cx| {
                let d = &mut this.docs[this.active];
                let before = this.page.current(d);
                this.page
                    .scroll(d, -f32::from(e.delta.pixel_delta(px(32.)).y));
                let current = this.page.current(d);
                let headings = &d.index.headings;
                let selected = headings.partition_point(|h| h.0 <= current);
                if selected > 0 && selected != headings.partition_point(|h| h.0 <= before) {
                    this.outline
                        .scroll_to_item(selected - 1, ScrollStrategy::Center);
                }
                this.popup = None;
                cx.notify()
            }))
            .child(body);
        let status = div()
            .h(px(36.))
            .flex_none()
            .flex()
            .items_center()
            .justify_end()
            .pr(px(20.))
            .gap(px(11.))
            .text_size(px(12.))
            .text_color(p.muted())
            .child(format!("{} 字", d.count))
            .child("·")
            .child("UTF-8")
            .child("·")
            .child(
                div()
                    .id("mode")
                    .flex()
                    .gap(px(7.))
                    .items_center()
                    .cursor_pointer()
                    .hover(move |s| s.text_color(p.ink()))
                    .child(if d.source_mode { "源码" } else { "Markdown" })
                    .child(icon("code-xml", p.muted()).size(px(14.)))
                    .on_click(
                        cx.listener(|this, _, w, cx| this.command(Command::ToggleSource, w, cx)),
                    ),
            );
        let main = div()
            .flex()
            .flex_col()
            .min_w_0()
            .flex_1()
            .bg(p.paper())
            .overflow_hidden()
            .when(!self.zen, |s| {
                s.my(px(6.))
                    .mr(px(6.))
                    .rounded(px(11.))
                    .border_1()
                    .border_color(p.border())
            })
            .child(self.header(p, cx))
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_h_0()
                    .child(center)
                    .when(!self.zen && self.prefs.show_outline, |s| {
                        s.child(self.cached_outline(p, cx))
                    }),
            )
            .when(!self.zen, |s| s.child(status));
        self.root(cx)
            .on_drop(cx.listener(|this, paths: &ExternalPaths, w, cx| {
                let files = paths
                    .paths()
                    .iter()
                    .filter(|p| p.is_file())
                    .cloned()
                    .collect();
                this.open_files(files, None, w, cx);
            }))
            .relative()
            .size_full()
            .flex()
            .text_color(p.ink())
            .bg(p.rail())
            .overflow_hidden()
            .when(!self.zen && self.prefs.sidebar, |s| {
                s.child(self.files(p, cx))
            })
            .child(main)
            .when_some(self.popup.clone(), |s, menu| {
                s.child(self.popup_menu(menu, p, w, cx))
            })
            .when(self.finder.is_some(), |s| {
                s.child(self.finder_panel(p, w, cx))
            })
    }
}

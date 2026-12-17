use crate::{
    Command, Editor, Popup, Theme,
    layout::Palette,
    ui::{button, caption, dragbar, icon},
    workspace::{Target, name},
};
use gpui::{prelude::*, *};

// Leave room above the brand for the macOS traffic lights.
pub const BRAND_TOP: f32 = if cfg!(target_os = "macos") { 33. } else { 12. };

pub(crate) struct Tip(pub String, pub Palette);

impl Render for Tip {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let p = self.1;
        div()
            .max_w(px(420.))
            .px(px(10.))
            .py(px(6.))
            .rounded(px(6.))
            .bg(p.paper())
            .border_1()
            .border_color(p.border())
            .shadow_sm()
            .text_color(p.ink())
            .text_size(px(12.))
            .child(self.0.clone())
    }
}

fn file_target(
    row: Stateful<Div>,
    path: &std::path::Path,
    dir: bool,
    p: Palette,
    cx: &Context<Editor>,
) -> Stateful<Div> {
    let hint = path.to_string_lossy().into_owned();
    let target = path.to_owned();
    row.tooltip(move |_, cx| cx.new(|_| Tip(hint.clone(), p)).into())
        .on_mouse_down(
            MouseButton::Right,
            cx.listener(move |editor, event: &MouseDownEvent, _, cx| {
                cx.stop_propagation();
                editor.popup = Some(Popup::File(event.position, target.clone(), dir));
                cx.notify();
            }),
        )
}

fn filename(text: String) -> Div {
    div()
        .flex_1()
        .min_w_0()
        .truncate()
        .text_ellipsis_middle()
        .child(text)
}

impl Editor {
    fn shortcut(
        &self,
        p: Palette,
        icon_name: &'static str,
        label: &'static str,
        key: &'static str,
        cmd: Command,
        cx: &Context<Self>,
    ) -> impl IntoElement {
        div()
            .id(label)
            .role(Role::Button)
            .aria_label(label)
            .flex()
            .h(px(32.))
            .items_center()
            .gap(px(11.))
            .px(px(12.))
            .rounded(px(6.))
            .cursor_pointer()
            .hover(move |s| s.bg(p.hover()))
            .child(icon(icon_name, p.ink()))
            .child(
                div()
                    .flex_1()
                    .text_size(px(14.))
                    .font_weight(FontWeight::MEDIUM)
                    .child(label),
            )
            .child(caption(key, p))
            .on_click(cx.listener(move |this, _, w, cx| this.command(cmd, w, cx)))
    }

    pub fn files(&self, width: f32, p: Palette, cx: &mut Context<Self>) -> Div {
        let theme = match self.prefs.theme {
            Theme::System => "monitor",
            Theme::Light => "sun",
            Theme::Dark => "moon",
        };
        let ws = &self.workspace;
        let folder = ws.folder.as_ref().map(|path| name(path));
        let title = folder.clone().unwrap_or_else(|| "文件".to_owned());
        let tree = uniform_list(
            "tree",
            ws.tree.len(),
            cx.processor(move |this, items: std::ops::Range<usize>, _, cx| {
                items
                    .map(|i| {
                        let (ref path, dir, depth) = this.workspace.tree[i];
                        let active = this.doc().path.as_ref() == Some(path);
                        let expanded = this.workspace.expanded.contains(path);
                        let path = path.clone();
                        let glyph = if !dir {
                            "file-text"
                        } else if expanded {
                            "folder-open"
                        } else {
                            "folder"
                        };
                        div()
                            .id(("tree-entry", i))
                            .w_full()
                            .min_w_0()
                            .overflow_hidden()
                            .map(|row| file_target(row, &path, dir, p, cx))
                            .role(Role::Button)
                            .aria_label(name(&path))
                            .aria_selected(active)
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .h(px(31.))
                            .pl(px(11. + depth.min(5) as f32 * 12.))
                            .pr(px(8.))
                            .text_size(px(13.5))
                            .cursor_pointer()
                            .rounded(px(6.))
                            .when(active, |s| s.bg(p.active()).font_weight(FontWeight::MEDIUM))
                            .when(!active, |s| s.hover(move |s| s.bg(p.hover())))
                            .when(dir, |s| {
                                s.child(
                                    icon(
                                        if expanded {
                                            "chevron-down"
                                        } else {
                                            "chevron-right"
                                        },
                                        p.muted(),
                                    )
                                    .size(px(12.)),
                                )
                            })
                            .when(!dir, |s| s.child(div().w(px(12.)).flex_none()))
                            .child(icon(glyph, p.muted()))
                            .child(filename(name(&path)))
                            .on_click(cx.listener(move |this, _, w, cx| {
                                if dir {
                                    this.workspace.toggle(&path);
                                    cx.notify()
                                } else {
                                    this.open_file(path.clone(), w, cx)
                                }
                            }))
                    })
                    .collect()
            }),
        )
        .flex_1()
        .min_h_0()
        .w_full();
        let docs = self
            .docs
            .iter()
            .enumerate()
            .filter(|(_, d)| {
                if ws.folder.is_none() {
                    return true;
                }
                if d.path.is_none() {
                    return d.dirty() || d.text.len_bytes() > 0;
                }
                ws.paths.binary_search(d.path.as_ref().unwrap()).is_err()
            })
            .map(|(i, d)| {
                let active = i == self.active;
                div()
                    .id(("tab", i))
                    .w_full()
                    .when_some(d.path.as_deref(), |row, path| {
                        file_target(row, path, false, p, cx)
                    })
                    .role(Role::Button)
                    .aria_label(d.name.clone())
                    .aria_selected(active)
                    .flex()
                    .items_center()
                    .gap(px(9.))
                    .h(px(31.))
                    .pl(px(30.))
                    .pr(px(10.))
                    .text_size(px(13.5))
                    .rounded(px(6.))
                    .cursor_pointer()
                    .when(active, |s| s.bg(p.active()).font_weight(FontWeight::MEDIUM))
                    .when(!active, |s| s.hover(move |s| s.bg(p.hover())))
                    .child(icon("file-text", p.muted()))
                    .child(filename(d.name.clone()))
                    .when(d.dirty(), |s| {
                        s.child(div().size(px(5.)).flex_none().rounded_full().bg(p.subtle()))
                    })
                    .on_click(cx.listener(move |this, _, w, cx| {
                        this.visit(i);
                        this.changed(w, cx)
                    }))
            });
        div()
            .flex()
            .flex_col()
            .w(px(width))
            .h_full()
            .flex_none()
            .bg(p.rail())
            .child(dragbar().h(px(BRAND_TOP)))
            .child(
                div()
                    .id("brand")
                    .role(Role::Button)
                    .aria_label("文件菜单")
                    .ml(px(10.))
                    .w(px(168.))
                    .h(px(37.))
                    .flex()
                    .items_center()
                    .pl(px(12.))
                    .gap(px(10.))
                    .rounded(px(7.))
                    .cursor_pointer()
                    .hover(move |s| s.bg(p.hover()))
                    .child(img(self.logo.clone()).size(px(21.)))
                    .child(
                        div()
                            .text_size(px(18.))
                            .font_weight(FontWeight::BOLD)
                            .child("HelloMark"),
                    )
                    .child(icon("chevron-down", p.muted()).size(px(13.)))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.popup = Some(Popup::Brand);
                        cx.notify()
                    })),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .px(px(10.))
                    .mt(px(16.))
                    .child(self.shortcut(
                        p,
                        "zap",
                        "快速打开",
                        if cfg!(target_os = "macos") {
                            "⌘K"
                        } else {
                            "Ctrl+K"
                        },
                        Command::Quick,
                        cx,
                    ))
                    .when(folder.is_some(), |s| {
                        s.child(self.shortcut(
                            p,
                            "search-code",
                            "全文搜索",
                            if cfg!(target_os = "macos") {
                                "⌘⇧F"
                            } else {
                                "Ctrl+Shift+F"
                            },
                            Command::SearchFolder,
                            cx,
                        ))
                    })
                    .child(self.shortcut(p, "clock", "最近打开", "", Command::Recents, cx))
                    .child(self.shortcut(p, "star", "收藏", "", Command::Favorites, cx)),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .mt(px(25.))
                    .mb(px(6.))
                    .pl(px(22.))
                    .pr(px(14.))
                    .child(
                        div()
                            .id("workspace-title")
                            .min_w_0()
                            .when_some(ws.folder.as_deref(), |row, path| {
                                file_target(row, path, true, p, cx)
                            })
                            .flex_1()
                            .truncate()
                            .text_ellipsis_middle()
                            .text_size(px(12.5))
                            .text_color(p.muted())
                            .font_weight(FontWeight::MEDIUM)
                            .child(title),
                    )
                    .child(button("plus", p).on_click(
                        cx.listener(|this, _, w, cx| this.command(Command::NewFile, w, cx)),
                    )),
            )
            .when(folder.is_none(), |s| {
                s.child(div().px(px(10.)).mb(px(3.)).child(self.shortcut(
                    p,
                    "folder-open",
                    "打开文件夹",
                    "",
                    Command::OpenFolder,
                    cx,
                )))
            })
            .child(
                div()
                    .id("tabs")
                    .mx(px(9.))
                    .overflow_y_scroll()
                    .when(folder.is_some(), |s| s.max_h(px(100.)))
                    .children(docs),
            )
            .child(
                div()
                    .mx(px(9.))
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .flex_col()
                    .child(tree),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .px(px(15.))
                    .gap(px(4.))
                    .h(px(49.))
                    .flex_none()
                    .child(
                        button("settings-2", p).on_click(cx.listener(|this, _, w, cx| {
                            this.command(Command::OpenSettings, w, cx);
                        })),
                    )
                    .when_some(self.updates.version(), |s, version| {
                        if matches!(self.updates, crate::updates::Updates::Downloading(_)) {
                            return s.child(caption("正在下载…", p).px(px(6.)));
                        }
                        let hint = format!("更新到 HelloMark {version}");
                        s.child(
                            button("circle-arrow-up", p)
                                .tooltip(move |_, cx| cx.new(|_| Tip(hint.clone(), p)).into())
                                .on_click(cx.listener(|this, _, w, cx| {
                                    this.popup = None;
                                    this.view_update(w, cx)
                                })),
                        )
                    })
                    .child(button(theme, p).on_click(cx.listener(|this, _, _, cx| {
                        this.popup = Some(Popup::Theme);
                        cx.notify()
                    }))),
            )
    }

    pub fn header(&self, p: Palette, w: &Window, cx: &mut Context<Self>) -> Div {
        let d = self.doc();
        let ws = &self.workspace;
        let parent = d.path.as_ref().and_then(|path| path.parent()).map(name);
        let action = |image, cmd| {
            button(image, p).on_click(cx.listener(move |this, _, w, cx| this.command(cmd, w, cx)))
        };
        let left = if cfg!(target_os = "macos") && (self.zen || !self.prefs.sidebar) {
            96.
        } else {
            13.
        };
        dragbar()
            .h(px(47.))
            .pl(px(left))
            .pr(px(if cfg!(windows) { 0. } else { 13. }))
            .gap(px(4.))
            .when(!self.zen, |s| {
                s.border_b_1()
                    .border_color(p.border())
                    .child(action("panel-left", Command::ToggleSidebar))
                    .child(
                        action("arrow-left", Command::BackDoc)
                            .when(ws.position == 0, |b| b.opacity(0.38)),
                    )
                    .child(
                        action("arrow-right", Command::ForwardDoc)
                            .when(ws.position + 1 >= ws.history.len(), |b| b.opacity(0.38)),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .ml(px(7.))
                            .flex()
                            .items_center()
                            .gap(px(10.))
                            .text_size(px(13.5))
                            .when_some(parent, |s, path| {
                                s.child(
                                    div()
                                        .max_w(px(145.))
                                        .truncate()
                                        .text_color(p.muted())
                                        .child(path),
                                )
                                .child(div().text_color(p.subtle()).child("/"))
                            })
                            .child(
                                div()
                                    .truncate()
                                    .font_weight(FontWeight::MEDIUM)
                                    .child(d.name.clone()),
                            )
                            .when(d.dirty(), |s| {
                                s.child(div().flex_none().size(px(5.)).rounded_full().bg(p.muted()))
                            }),
                    )
                    .child(action("search", Command::Find))
            })
            .when(self.zen, |s| s.child(div().flex_1()))
            .when_some(d.disk.label(), |s, label| {
                s.child(
                    div()
                        .id("external-file")
                        .occlude()
                        .role(Role::Button)
                        .aria_label(label)
                        .flex_none()
                        .text_size(px(12.))
                        .text_color(p.ink())
                        .bg(p.hover())
                        .px(px(8.))
                        .py(px(4.))
                        .rounded(px(6.))
                        .cursor_pointer()
                        .hover(move |s| s.bg(p.active()))
                        .child(label)
                        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                        .on_click(cx.listener(|this, _, w, cx| {
                            this.save_file(this.doc().id, true, None, w, cx)
                        })),
                )
            })
            .child(action(
                if self.zen { "minimize" } else { "maximize" },
                Command::ToggleFocus,
            ))
            .when(!self.zen, |s| {
                s.child(action("panel-right", Command::ToggleOutline))
                    .child(
                        button("ellipsis", p).on_click(cx.listener(|this, _, _, cx| {
                            this.popup = Some(Popup::More);
                            cx.notify()
                        })),
                    )
            })
            .when(cfg!(windows) && !w.is_fullscreen(), |s| {
                s.child(crate::ui::window_buttons(w.is_maximized(), p))
            })
    }

    pub fn finder_panel(&self, p: Palette, w: &Window, cx: &mut Context<Self>) -> Div {
        let f = self.finder.as_ref().unwrap();
        let title = f.title();
        let link = f.mode == Command::EditLink;
        let raw = f.query.text.to_string();
        let selection = f.query.selection;
        let parent = cx.entity();
        let input = canvas(
            |_, _, _| (),
            move |b, (), w, cx| {
                let style = TextRun {
                    font: Font::default(),
                    color: p.ink(),
                    len: raw.len(),
                    background_color: None,
                    underline: None,
                    strikethrough: None,
                };
                let line = w
                    .text_system()
                    .shape_line(raw.clone().into(), px(15.), &[style], None);
                let x = line.x_for_index(selection.head);
                let left = b.left() - (x - b.size.width + px(6.)).max(px(0.));
                let r = selection.range();
                if r.is_empty() {
                    w.paint_quad(fill(
                        Bounds::new(point(left + x, b.top() + px(4.)), size(px(1.5), px(19.))),
                        p.cursor(),
                    ));
                } else {
                    w.paint_quad(fill(
                        Bounds::from_corners(
                            point(left + line.x_for_index(r.start), b.top()),
                            point(left + line.x_for_index(r.end), b.bottom()),
                        ),
                        p.active(),
                    ));
                }
                let _ = line.paint(point(left, b.top()), px(27.), TextAlign::Left, None, w, cx);
                parent.update(cx, |this, _| {
                    if let Some(f) = &mut this.finder {
                        f.bounds = Bounds::new(point(left + x, b.top()), size(px(1.), px(26.)))
                    }
                });
            },
        )
        .size_full();
        let results = uniform_list(
            "matches",
            f.hits.len(),
            cx.processor(move |this, range: std::ops::Range<usize>, _, cx| {
                let f = this.finder.as_ref().unwrap();
                range
                    .map(|i| {
                        let hit = &f.hits[i];
                        let mut title = StyledText::new(hit.title.clone());
                        if let Target::Match { highlight, .. } = &hit.target {
                            title = title.with_highlights([(
                                highlight.clone(),
                                HighlightStyle {
                                    font_weight: Some(FontWeight::BOLD),
                                    color: Some(p.ink()),
                                    ..Default::default()
                                },
                            )]);
                        }
                        div()
                            .id(("result", i))
                            .w_full()
                            .h(px(36.))
                            .px(px(12.))
                            .flex()
                            .items_center()
                            .rounded(px(6.))
                            .cursor_pointer()
                            .when(f.selected == i, |s| s.bg(p.active()))
                            .when(f.selected != i, |s| s.hover(move |s| s.bg(p.hover())))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .mr(px(12.))
                                    .truncate()
                                    .text_size(px(14.))
                                    .child(title),
                            )
                            .child(
                                div()
                                    .flex_none()
                                    .max_w(px(170.))
                                    .truncate()
                                    .text_size(px(12.))
                                    .text_color(p.muted())
                                    .child(hit.detail.clone()),
                            )
                            .on_click(cx.listener(move |this, _, w, cx| this.choose_hit(i, w, cx)))
                    })
                    .collect()
            }),
        )
        .track_scroll(&f.scroll)
        .w_full()
        .h(px(f.hits.len().min(8) as f32 * 36.));
        let width = 540.;
        div()
            .absolute()
            .left((w.viewport_size().width - px(width)) / 2.)
            .top(px(82.))
            .w(px(width))
            .p(px(8.))
            .rounded(px(12.))
            .shadow_lg()
            .bg(p.paper())
            .border_1()
            .border_color(p.border())
            .occlude()
            .on_mouse_down_out(cx.listener(|this, _, w, cx| {
                this.finder = None;
                this.changed(w, cx)
            }))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .px(px(8.))
                    .h(px(41.))
                    .mb(px(6.))
                    .border_b_1()
                    .border_color(p.border())
                    .child(icon(if link { "link" } else { "search" }, p.muted()))
                    .child(
                        div()
                            .relative()
                            .flex_1()
                            .h(px(27.))
                            .overflow_hidden()
                            .when(f.query.text.len_bytes() == 0, |s| {
                                s.child(
                                    div()
                                        .absolute()
                                        .left(px(6.))
                                        .top(px(4.))
                                        .text_color(p.subtle())
                                        .text_size(px(14.))
                                        .child(title),
                                )
                            })
                            .child(input),
                    )
                    .child(
                        button("x", p)
                            .aria_label(if link {
                                "关闭链接编辑"
                            } else {
                                "关闭查找"
                            })
                            .on_click(cx.listener(|this, _, w, cx| {
                                this.finder = None;
                                this.changed(w, cx)
                            })),
                    ),
            )
            .when(link, |s| {
                s.child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .px(px(8.))
                        .text_size(px(13.))
                        .text_color(p.muted())
                        .child(
                            if f.query
                                .text
                                .to_string()
                                .trim()
                                .contains(char::is_whitespace)
                            {
                                "地址不能包含空格或换行"
                            } else {
                                "按 Enter 确认"
                            },
                        )
                        .child(
                            div()
                                .id("apply-link")
                                .cursor_pointer()
                                .rounded(px(5.))
                                .px(px(12.))
                                .py(px(6.))
                                .bg(p.active())
                                .text_color(p.ink())
                                .child("应用")
                                .on_click(cx.listener(|this, _, w, cx| {
                                    this.command(Command::Newline, w, cx)
                                })),
                        ),
                )
            })
            .when(!link && f.hits.is_empty(), |s| {
                s.child(
                    div()
                        .px(px(12.))
                        .py(px(9.))
                        .text_size(px(13.))
                        .text_color(p.muted())
                        .child(if f.pending.is_some() {
                            "搜索中…"
                        } else if matches!(f.mode, Command::Find | Command::SearchFolder)
                            && (f.query.text.len_bytes() == 0 || f.query.marked.is_some())
                        {
                            "输入文字查找"
                        } else {
                            "没有匹配项"
                        }),
                )
            })
            .child(results)
    }
}

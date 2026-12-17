use crate::{
    Command, Editor, Popup, Theme,
    layout::Palette,
    ui::icon,
    updates::{PAGE, Updates},
    workspace::{BodyFont, Typography},
};
use gpui::{prelude::*, *};

#[derive(Clone, Copy, PartialEq)]
pub enum Tab {
    Typography,
    Code,
    Appearance,
    Files,
    Updates,
}

const TABS: [(Tab, &str); 5] = [
    (Tab::Typography, "排版"),
    (Tab::Code, "代码块"),
    (Tab::Appearance, "外观"),
    (Tab::Files, "编辑与文件"),
    (Tab::Updates, "更新"),
];

fn row(label: &'static str) -> Div {
    div()
        .h(px(48.))
        .flex()
        .items_center()
        .justify_between()
        .child(label)
}

fn action(label: &'static str, p: Palette) -> Stateful<Div> {
    div()
        .id(label)
        .role(Role::Button)
        .aria_label(label)
        .flex()
        .items_center()
        .justify_center()
        .h(px(30.))
        .px(px(10.))
        .rounded(px(6.))
        .cursor_pointer()
        .hover(move |s| s.bg(p.hover()))
}

fn toggle(label: &'static str, enabled: bool, p: Palette) -> Stateful<Div> {
    row(label)
        .id(label)
        .role(Role::Button)
        .aria_label(label)
        .cursor_pointer()
        .child(
            div()
                .flex()
                .items_center()
                .p(px(3.))
                .w(px(34.))
                .h(px(20.))
                .rounded_full()
                .bg(if enabled {
                    p.ink()
                } else {
                    p.pair(0xc6c7cb, 0x53545b)
                })
                .when(enabled, |s| s.justify_end())
                .child(div().size(px(14.)).rounded_full().bg(p.paper())),
        )
}

fn stepper(
    label: &'static str,
    value: String,
    style: Typography,
    adjust: impl Fn(&mut Typography, f32),
    p: Palette,
    cx: &mut Context<Editor>,
) -> Div {
    let step = |delta: f32, text: &'static str| {
        let mut next = style;
        adjust(&mut next, delta);
        div()
            .id((label, usize::from(delta > 0.)))
            .role(Role::Button)
            .aria_label(format!(
                "{}{label}",
                if delta > 0. { "增加" } else { "减小" }
            ))
            .size(px(28.))
            .flex()
            .items_center()
            .justify_center()
            .text_size(px(16.))
            .rounded(px(5.))
            .child(text)
            .when(next == style, |s| s.opacity(0.35))
            .when(next != style, |s| {
                s.cursor_pointer()
                    .hover(move |s| s.bg(p.active()))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.prefs.typography = next;
                        this.prefs.save();
                        cx.notify();
                    }))
            })
    };
    row(label).child(
        div()
            .flex()
            .items_center()
            .bg(p.rail())
            .rounded(px(7.))
            .p(px(2.))
            .child(step(-1., "−"))
            .child(div().w(px(76.)).text_center().child(value))
            .child(step(1., "+")),
    )
}

fn typography_panel(style: Typography, p: Palette, cx: &mut Context<Editor>) -> Div {
    let fonts = [
        (BodyFont::System, "系统"),
        (BodyFont::Serif, "宋体"),
        (BodyFont::Mono, "等宽"),
    ];
    div()
        .flex()
        .flex_col()
        .child(
            row("正文字体").child(
                div()
                    .flex()
                    .bg(p.rail())
                    .rounded(px(7.))
                    .p(px(2.))
                    .children(fonts.map(|(font, label)| {
                        action(label, p)
                            .child(label)
                            .when(style.body_font == font, |s| {
                                s.bg(p.active()).hover(move |s| s.bg(p.active()))
                            })
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.prefs.typography.body_font = font;
                                this.prefs.save();
                                cx.notify();
                            }))
                    })),
            ),
        )
        .child(stepper(
            "正文字号",
            format!("{} px", style.size),
            style,
            |s, d| s.size = (s.size + d).clamp(14., 24.),
            p,
            cx,
        ))
        .child(stepper(
            "行高",
            format!("{:.1} 倍", style.leading),
            style,
            |s, d| s.leading = ((s.leading * 10.).round() + d).clamp(14., 22.) / 10.,
            p,
            cx,
        ))
        .child(stepper(
            "段间距",
            format!("{} px", style.paragraph_gap),
            style,
            |s, d| s.paragraph_gap = (s.paragraph_gap + 2. * d).clamp(12., 36.),
            p,
            cx,
        ))
        .child(stepper(
            "正文宽度",
            format!("{} px", style.width),
            style,
            |s, d| s.width = (s.width + 40. * d).clamp(560., 960.),
            p,
            cx,
        ))
        .child(
            div()
                .mt(px(12.))
                .h(px(104.))
                .flex()
                .flex_col()
                .justify_center()
                .px(px(16.))
                .bg(p.rail())
                .rounded(px(8.))
                .overflow_hidden()
                .font_family(style.body_font.family())
                .text_size(px(style.size))
                .line_height(px((style.size * style.leading).round()))
                .child("清晨的光落在书页上。")
                .child("翻到下一页，继续写。"),
        )
}

fn code_panel(style: Typography, p: Palette, cx: &mut Context<Editor>) -> Div {
    let code = p.code(style);
    div()
        .child(stepper(
            "代码字号",
            format!("{} px", style.code_size),
            style,
            |s, d| s.code_size = (s.code_size + d).clamp(12., 22.),
            p,
            cx,
        ))
        .child(stepper(
            "行高",
            format!("{:.1} 倍", style.code_leading),
            style,
            |s, d| s.code_leading = ((s.code_leading * 10.).round() + d).clamp(12., 20.) / 10.,
            p,
            cx,
        ))
        .child(
            toggle("显示行号", style.line_numbers, p).on_click(cx.listener(|this, _, _, cx| {
                let numbers = &mut this.prefs.typography.line_numbers;
                *numbers = !*numbers;
                this.prefs.save();
                cx.notify();
            })),
        )
        .child(
            toggle("始终使用深色代码块", style.dark_code, p).on_click(cx.listener(
                |this, _, _, cx| {
                    let dark = &mut this.prefs.typography.dark_code;
                    *dark = !*dark;
                    this.prefs.save();
                    cx.notify();
                },
            )),
        )
        .child(
            div()
                .mt(px(12.))
                .p(px(16.))
                .bg(code.block())
                .rounded(px(8.))
                .font_family(BodyFont::Mono.family())
                .text_size(px(style.code_size))
                .line_height(px(style.code_line()))
                .children(
                    [
                        ("const ", "name = ", "\"HelloMark\""),
                        ("", "alert", "(name)"),
                    ]
                    .into_iter()
                    .enumerate()
                    .map(|(i, (keyword, name, value))| {
                        div()
                            .flex()
                            .items_center()
                            .when(style.line_numbers, |s| {
                                s.child(
                                    div()
                                        .w(px(25.))
                                        .text_size(px(11.))
                                        .text_color(code.subtle())
                                        .child((i + 1).to_string()),
                                )
                            })
                            .child(div().text_color(code.token(0)).child(keyword))
                            .child(
                                div()
                                    .text_color(if i == 0 { code.ink() } else { code.token(4) })
                                    .child(name),
                            )
                            .child(
                                div()
                                    .text_color(if i == 0 { code.token(1) } else { code.ink() })
                                    .child(value),
                            )
                    }),
                ),
        )
}

impl Editor {
    pub fn settings_open(&self) -> bool {
        matches!(self.popup, Some(Popup::Settings(_)))
    }

    fn updates_panel(&self, p: Palette, cx: &mut Context<Self>) -> Div {
        let label = match self.updates {
            Updates::Downloading(_) => "正在下载并校验…",
            Updates::Checking => "正在检查…",
            Updates::Failed(_) => "重新检查",
            _ => "检查更新",
        };
        let busy = matches!(self.updates, Updates::Checking | Updates::Downloading(_));
        let check = action(label, p)
            .bg(p.rail())
            .child(label)
            .when(busy, |s| s.cursor_default().text_color(p.muted()))
            .when(!busy, |s| {
                s.on_click(cx.listener(|this, _, w, cx| this.check_updates(w, cx)))
            });
        let panel = div()
            .child(row(concat!("HelloMark ", env!("CARGO_PKG_VERSION"))).child(check))
            .child(
                toggle("启动时检查更新", self.prefs.automatic, p).on_click(cx.listener(
                    |this, _, _, cx| {
                        this.prefs.automatic = !this.prefs.automatic;
                        this.prefs.save();
                        cx.notify();
                    },
                )),
            );
        let status = div()
            .mt(px(12.))
            .border_t_1()
            .border_color(p.border())
            .h(px(56.))
            .flex()
            .items_center()
            .justify_between()
            .text_size(px(13.))
            .text_color(p.muted());
        match &self.updates {
            Updates::Current => panel.child(status.child("当前版本暂无可用更新")),
            Updates::Available(update) => panel.child(
                status
                    .child(format!("发现新版本 {}", update.version))
                    .child(
                        action("查看更新", p)
                            .text_color(p.pair(0x246bc5, 0x79b8ff))
                            .child("查看更新")
                            .on_click(cx.listener(|this, _, w, cx| this.view_update(w, cx))),
                    ),
            ),
            Updates::Failed(message) => panel.child(
                status.child(*message).child(
                    action("查看发布页", p)
                        .text_color(p.ink())
                        .child("查看发布页")
                        .on_click(|_, _, cx| cx.open_url(PAGE)),
                ),
            ),
            _ => panel,
        }
    }

    pub fn settings_dialog(&self, tab: Tab, p: Palette, cx: &mut Context<Self>) -> Div {
        let radius = px(13.);
        let close = cx.listener(|this, _, _, cx| {
            this.popup = None;
            cx.notify();
        });
        let nav = div()
            .w(px(150.))
            .h_full()
            .flex_none()
            .flex()
            .flex_col()
            .px(px(12.))
            .rounded_l(radius)
            .bg(p.rail())
            .border_r_1()
            .border_color(p.border())
            .child(
                div()
                    .flex()
                    .items_center()
                    .h(px(68.))
                    .pl(px(12.))
                    .text_size(px(17.))
                    .font_weight(FontWeight::BOLD)
                    .child("设置"),
            )
            .gap(px(3.))
            .children(TABS.map(|(id, label)| {
                action(label, p)
                    .justify_start()
                    .px(px(12.))
                    .h(px(34.))
                    .child(label)
                    .when(id == tab, |s| {
                        s.bg(p.active())
                            .font_weight(FontWeight::MEDIUM)
                            .hover(move |s| s.bg(p.active()))
                    })
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.popup = Some(Popup::Settings(id));
                        cx.notify();
                    }))
            }));

        let title = TABS.iter().find(|(id, _)| *id == tab).unwrap().1;
        let header = div()
            .flex()
            .items_center()
            .h(px(68.))
            .gap(px(8.))
            .child(
                div()
                    .flex_1()
                    .text_size(px(16.))
                    .font_weight(FontWeight::BOLD)
                    .child(title),
            )
            .when(matches!(tab, Tab::Typography | Tab::Code), |s| {
                s.child(
                    action("恢复默认排版", p)
                        .text_color(p.muted())
                        .child("恢复默认")
                        .on_click(cx.listener(move |this, _, _, cx| {
                            let style = &mut this.prefs.typography;
                            let defaults = Typography::default();
                            if tab == Tab::Code {
                                style.code_size = defaults.code_size;
                                style.code_leading = defaults.code_leading;
                                style.line_numbers = defaults.line_numbers;
                                style.dark_code = defaults.dark_code;
                            } else {
                                *style = Typography {
                                    code_size: style.code_size,
                                    code_leading: style.code_leading,
                                    line_numbers: style.line_numbers,
                                    dark_code: style.dark_code,
                                    ..defaults
                                };
                            }
                            this.prefs.save();
                            cx.notify();
                        })),
                )
            })
            .child(
                action("关闭设置", p)
                    .w(px(30.))
                    .px_0()
                    .child(icon("x", p.muted()))
                    .on_click(close),
            );

        let view_toggle = |label, enabled, command| {
            toggle(label, enabled, p).on_click(cx.listener(move |this, _, w, cx| {
                this.popup = None;
                this.command(command, w, cx);
                this.popup = Some(Popup::Settings(tab));
            }))
        };
        let content = match tab {
            Tab::Typography => typography_panel(self.prefs.typography, p, cx),
            Tab::Code => code_panel(self.prefs.typography, p, cx),
            Tab::Appearance => div()
                .child(
                    row("主题").child(
                        div()
                            .flex()
                            .bg(p.rail())
                            .rounded(px(7.))
                            .p(px(2.))
                            .children(
                                [
                                    (Theme::Light, "浅色"),
                                    (Theme::Dark, "深色"),
                                    (Theme::System, "跟随系统"),
                                ]
                                .map(|(theme, name)| {
                                    action(name, p)
                                        .child(name)
                                        .when(theme == self.prefs.theme, |s| {
                                            s.bg(p.active()).hover(move |s| s.bg(p.active()))
                                        })
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.prefs.theme = theme;
                                            this.prefs.save();
                                            cx.notify();
                                        }))
                                }),
                            ),
                    ),
                )
                .child(view_toggle(
                    "显示文件栏",
                    self.prefs.sidebar,
                    Command::ToggleSidebar,
                ))
                .child(view_toggle(
                    "显示文档大纲",
                    self.prefs.show_outline,
                    Command::ToggleOutline,
                ))
                .child(view_toggle("专注模式", self.zen, Command::ToggleFocus)),
            Tab::Files => div()
                .child(
                    toggle("选中文字时显示工具栏", self.prefs.selection_toolbar, p).on_click(
                        cx.listener(|this, _, _, cx| {
                            this.prefs.selection_toolbar = !this.prefs.selection_toolbar;
                            this.prefs.save();
                            cx.notify();
                        }),
                    ),
                )
                .child(view_toggle(
                    "Markdown 源码",
                    self.doc().source_mode,
                    Command::ToggleSource,
                ))
                .child(
                    toggle("首次保存时将图片存入 assets", self.prefs.save_images, p).on_click(
                        cx.listener(|this, _, _, cx| {
                            this.prefs.save_images = !this.prefs.save_images;
                            this.prefs.save();
                            cx.notify();
                        }),
                    ),
                )
                .child(
                    toggle("加载网络图片", self.prefs.network_images, p).on_click(cx.listener(
                        |this, _, _, cx| {
                            this.prefs.network_images = !this.prefs.network_images;
                            this.prefs.save();
                            cx.notify();
                        },
                    )),
                )
                .child(
                    row("迁移旧版草稿与偏好").child(
                        action("导入 1.x 数据", p)
                            .bg(p.rail())
                            .child("导入 1.x 数据…")
                            .on_click(cx.listener(|this, _, w, cx| this.import_backup(w, cx))),
                    ),
                ),
            Tab::Updates => self.updates_panel(p, cx),
        };
        div()
            .absolute()
            .inset_0()
            .flex()
            .justify_center()
            .items_center()
            .bg(black().opacity(0.24))
            .occlude()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    this.popup = None;
                    cx.notify();
                }),
            )
            .child(
                div()
                    .flex()
                    .w(px(610.))
                    .h(px(448.))
                    .text_size(px(14.))
                    .rounded(radius)
                    .overflow_hidden()
                    .bg(p.paper())
                    .shadow_lg()
                    .occlude()
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .child(nav)
                    .child(div().flex_1().px(px(24.)).child(header).child(content)),
            )
    }
}

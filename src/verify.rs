//! Runs against a real GPUI window. GPU presentation and OS keyboard handling
//! are deliberately outside the timed interval.
use super::*;
use std::{
    fs,
    path::Path,
    time::{Duration, Instant},
};

fn draw(w: &mut Window, cx: &mut App) {
    w.refresh();
    w.draw(cx).clear(cx);
}
fn mouse(w: &mut Window, cx: &mut App, start: Point<Pixels>, end: Point<Pixels>) {
    w.dispatch_event(
        PlatformInput::MouseDown(MouseDownEvent {
            position: start,
            click_count: 1,
            ..Default::default()
        }),
        cx,
    );
    if start != end {
        w.dispatch_event(
            PlatformInput::MouseMove(MouseMoveEvent {
                position: end,
                pressed_button: Some(MouseButton::Left),
                ..Default::default()
            }),
            cx,
        );
    }
    w.dispatch_event(
        PlatformInput::MouseUp(MouseUpEvent {
            position: end,
            click_count: 1,
            ..Default::default()
        }),
        cx,
    );
}
fn caret(view: &Entity<Editor>, cx: &App, pos: usize) -> Point<Pixels> {
    let e = view.read(cx);
    e.page
        .cursor(e.doc(), pos)
        .unwrap_or_else(|| {
            panic!(
                "missing visible caret at byte {pos} on row {}",
                e.doc().text.byte_to_line(pos)
            )
        })
        .center()
}
fn load(view: &Entity<Editor>, w: &mut Window, cx: &mut App, raw: &str) {
    view.update(cx, |e, cx| {
        e.docs = vec![Document::new("test.md".into(), None, raw)];
        e.switch(0);
        e.changed(w, cx);
    });
    draw(w, cx);
}

fn right_click(w: &mut Window, cx: &mut App, at: Point<Pixels>) {
    for event in [
        PlatformInput::MouseDown(MouseDownEvent {
            button: MouseButton::Right,
            position: at,
            click_count: 1,
            ..Default::default()
        }),
        PlatformInput::MouseUp(MouseUpEvent {
            button: MouseButton::Right,
            position: at,
            click_count: 1,
            ..Default::default()
        }),
    ] {
        w.dispatch_event(event, cx);
    }
}

fn check_editor_controls(view: &Entity<Editor>, w: &mut Window, cx: &mut App) {
    load(view, w, cx, "Hello world");
    view.update(cx, |e, cx| e.command(Command::Quick, w, cx));
    draw(w, cx);
    let edge = point(w.viewport_size().width / 2. + px(238.), px(155.));
    mouse(w, cx, edge, edge);
    draw(w, cx);
    assert!(
        view.read(cx).finder.is_none(),
        "short quick-open result must fill the row"
    );

    let at = caret(view, cx, 8);
    mouse(w, cx, caret(view, cx, 6), caret(view, cx, 11));
    draw(w, cx);
    assert!(matches!(view.read(cx).popup, Some(Popup::Selection(_))));
    right_click(w, cx, at);
    draw(w, cx);
    assert_eq!(view.read(cx).doc().copy(), "world");
    let bold = at + point(px(22.), px(21.));
    mouse(w, cx, bold, bold);
    draw(w, cx);
    assert_eq!(view.read(cx).doc().raw(0), "Hello **world**");
    view.update(cx, |e, cx| {
        e.command(Command::UndoEdit, w, cx);
        e.command(Command::ToggleSidebar, w, cx);
    });
    draw(w, cx);
    assert_eq!(view.read(cx).page.bounds.left(), px(7.));
    view.update(cx, |e, cx| e.command(Command::OpenSettings, w, cx));
    draw(w, cx);
    let center = point(w.viewport_size().width / 2., w.viewport_size().height / 2.);
    let click = |x, y, w: &mut Window, cx: &mut App| {
        let at = center + point(px(x), px(y));
        mouse(w, cx, at, at);
        draw(w, cx);
    };
    click(256., -132., w, cx);
    for y in [-84., -36., 12., 60.] {
        click(265., y, w, cx);
    }
    let style = view.read(cx).page.style;
    assert!(style.body_font == workspace::BodyFont::Mono);
    assert_eq!(
        (style.size, style.leading, style.paragraph_gap, style.width),
        (16., 1.7, 20., 800.)
    );
    click(-234., -99., w, cx);
    click(265., -132., w, cx);
    click(265., -84., w, cx);
    click(260., -36., w, cx);
    assert_eq!(view.read(cx).page.style.code_size, 14.);
    assert_eq!(view.read(cx).page.style.code_leading, 1.4);
    assert!(!view.read(cx).page.style.line_numbers);
    click(260., 12., w, cx);
    assert!(view.read(cx).page.style.dark_code);
    click(210., -190., w, cx);
    assert!(view.read(cx).page.style == style);
    click(-234., -136., w, cx);
    click(210., -190., w, cx);
    assert!(view.read(cx).page.style == workspace::Typography::default());
    assert_eq!(
        (
            view.read(cx).page.style.size,
            view.read(cx).page.style.leading
        ),
        (15., 1.6)
    );
    click(-234., -25., w, cx);
    click(260., -132., w, cx);
    assert!(!view.read(cx).prefs.selection_toolbar);
    view.update(cx, |e, cx| e.command(Command::EscapeMenu, w, cx));
    draw(w, cx);
    mouse(w, cx, caret(view, cx, 6), caret(view, cx, 11));
    draw(w, cx);
    assert!(view.read(cx).popup.is_none());
    right_click(w, cx, caret(view, cx, 8));
    assert!(matches!(view.read(cx).popup, Some(Popup::Context(_))));
    view.update(cx, |e, cx| {
        e.command(Command::EscapeMenu, w, cx);
        e.command(Command::OpenSettings, w, cx);
    });
    draw(w, cx);
    click(-234., -25., w, cx);
    click(260., -132., w, cx);
    assert!(view.read(cx).prefs.selection_toolbar);
    click(-234., -62., w, cx);
    assert!(matches!(
        view.read(cx).popup,
        Some(Popup::Settings(settings::Tab::Appearance))
    ));
    view.update(cx, |e, cx| {
        e.command(Command::EraseLeft, w, cx);
        assert_eq!(e.doc().raw(0), "Hello world");
        e.command(Command::EscapeMenu, w, cx);
        assert!(!e.settings_open());
        e.command(Command::ToggleSidebar, w, cx);
    });
    draw(w, cx);
    let divider = point(px(234.), px(350.));
    let wider = divider + point(px(90.), px(0.));
    mouse(w, cx, divider, wider);
    draw(w, cx);
    assert_eq!(view.read(cx).page.bounds.left(), px(325.));
    mouse(w, cx, wider, divider);
    draw(w, cx);
    assert_eq!(view.read(cx).page.bounds.left(), px(235.));
    let long = "普通文本\n".repeat(200);
    load(view, w, cx, &long);
    let e = view.read(cx);
    assert!(!e.outline_visible());
    let thumb = e.page.scrollbar(e.doc()).unwrap();
    mouse(
        w,
        cx,
        thumb.center(),
        thumb.center() + point(px(0.), px(120.)),
    );
    draw(w, cx);
    assert!(view.read(cx).doc().scroll > 100.);
    load(view, w, cx, &format!("# 大纲\n{long}"));
    draw(w, cx);
    assert!(view.read(cx).outline_visible());
    let thumb = view.read(cx).page.scrollbar(view.read(cx).doc()).unwrap();
    mouse(
        w,
        cx,
        thumb.center(),
        thumb.center() + point(px(0.), px(120.)),
    );
    draw(w, cx);
    assert!(view.read(cx).doc().scroll > 100.);
    view.update(cx, |e, cx| e.command(Command::ToggleOutline, w, cx));
    draw(w, cx);
    assert!(!view.read(cx).outline_visible());
    view.update(cx, |e, cx| e.command(Command::ToggleOutline, w, cx));
    load(view, w, cx, "Hello world");
    mouse(w, cx, caret(view, cx, 6), caret(view, cx, 11));
    draw(w, cx);
    let Some(Popup::Selection(pos)) = view.read(cx).popup else {
        panic!("selection toolbar")
    };
    assert!(pos.x - px(189.) >= view.read(cx).page.bounds.left());
    let italic = pos + point(px(3.), px(21.));
    mouse(w, cx, italic, italic);
    draw(w, cx);
    assert_eq!(view.read(cx).doc().raw(0), "Hello *world*");
    view.update(cx, |e, cx| {
        e.command(Command::UndoEdit, w, cx);
        e.command(Command::EditLink, w, cx);
        e.replace_text_in_range(None, "https://example.org", w, cx);
        e.command(Command::Newline, w, cx);
        assert_eq!(e.doc().raw(0), "Hello [world](https://example.org)");
    });
    println!("PASS selection toolbar, link input, sidebar resizing and scrollbar with outline");
    println!(
        "PASS full-width quick open, text context formatting, sidebar inset and settings dialog"
    );
}

fn check_update_dialog(view: Entity<Editor>, expected: String, w: &mut Window, cx: &mut App) {
    use updates::Updates;
    view.update(cx, |e, cx| e.command(Command::OpenSettings, w, cx));
    draw(w, cx);
    let center = point(w.viewport_size().width / 2., w.viewport_size().height / 2.);
    for offset in [point(px(-234.), px(12.)), point(px(245.), px(-132.))] {
        mouse(w, cx, center + offset, center + offset);
        draw(w, cx);
        assert!(matches!(
            view.read(cx).popup,
            Some(Popup::Settings(settings::Tab::Updates))
        ));
    }
    assert!(matches!(view.read(cx).updates, Updates::Checking));
    let (tx, rx) = async_channel::bounded(1);
    let observer = cx.observe(&view, move |editor, cx| {
        if !matches!(editor.read(cx).updates, Updates::Checking) {
            let _ = tx.try_send(());
        }
    });
    w.spawn(cx, async move |cx| {
        rx.recv().await.unwrap();
        drop(observer);
        cx.update(|w, cx| {
            draw(w, cx);
            let e = view.read(cx);
            assert!(matches!(
                e.popup,
                Some(Popup::Settings(settings::Tab::Updates))
            ));
            let result = match &e.updates {
                Updates::Current => "current",
                Updates::Available(_) => "available",
                Updates::Failed(_) => "failed",
                _ => panic!("missing update result"),
            };
            assert_eq!(result, expected);
            println!("PASS update dialog stayed open through checking and {result}");
            cx.quit();
        })
        .unwrap();
    })
    .detach();
}

pub fn run(root: &Path, view: Entity<Editor>, w: &mut Window, cx: &mut App) {
    if let Ok(expected) = std::env::var("HELLOMARK_VERIFY_UPDATE") {
        return check_update_dialog(view, expected, w, cx);
    }
    // This synchronous interaction suite occupies the UI thread. Compile on
    // demand here so all timed edits use colored code. Opening tests below
    // exercise the real background task and its first redraw.
    view.update(cx, |editor, _| editor.syntax = Syntax::default());
    let fixture = |name: &str| fs::read_to_string(root.join(format!("{name}.md"))).unwrap();
    println!("GPUI {:?} @{}x", w.viewport_size(), w.scale_factor());
    assert!(view.read(cx).focus.is_focused(w));
    check_editor_controls(&view, w, cx);
    let long = format!("{}{}", "上一行\n".repeat(80), "中文换行 ".repeat(30));
    for initial in ["", "中文👩‍💻", "| 列 |\n|---|\n| **测试** |", &long] {
        load(&view, w, cx, initial);
        let at = initial.find("试").unwrap_or(initial.len());
        view.update(cx, |e, _| e.docs[e.active].navigate(at, false));
        for (text, units) in [("n", 1), ("ni", 2), ("ni h", 4)] {
            let before_draw = view.update(cx, |e, cx| {
                e.replace_and_mark_text_in_range(None, text, Some(units..units), w, cx);
                let range = e.marked_text_range(w, cx).unwrap();
                e.bounds_for_range(range, e.page.bounds, w, cx)
                    .expect("IME caret before paint")
            });
            draw(w, cx);
            let e = view.read(cx);
            assert!(e.page.bounds.contains(&before_draw.center()));
            assert_eq!(
                Some(before_draw),
                e.page.cursor(e.doc(), e.doc().selection.head)
            );
        }
        view.update(cx, |e, cx| e.replace_text_in_range(None, "你好", w, cx));
        assert_eq!(
            view.read(cx).doc().text.to_string(),
            format!("{}你好{}", &initial[..at], &initial[at..])
        );
    }
    println!(
        "IME candidate bounds before paint match caret, blank / emoji / table / wrapped scrolling text passed"
    );
    load(&view, w, cx, "");
    view.update(cx, |e, cx| {
        e.replace_text_in_range(None, "你好 Hello", w, cx)
    });
    draw(w, cx);
    let find_offset = if cfg!(windows) {
        121. + 3. * ui::CAPTION_WIDTH
    } else {
        131.
    };
    let find = point(w.viewport_size().width - px(find_offset), px(30.));
    mouse(w, cx, find, find);
    draw(w, cx);
    assert!(view.read(cx).finder.is_some(), "find toolbar");
    view.update(cx, |e, cx| e.replace_text_in_range(None, "你好", w, cx));
    draw(w, cx);
    view.update(cx, |e, cx| {
        e.command(Command::Newline, w, cx);
        assert_eq!(e.doc().copy(), "你好");
        e.command(Command::ToggleFocus, w, cx);
    });
    draw(w, cx);
    view.update(cx, |e, cx| {
        e.command(Command::EscapeMenu, w, cx);
        assert!(!e.zen && e.prefs.show_outline && e.prefs.sidebar);
        assert_eq!(e.doc().copy(), "你好");
    });
    draw(w, cx);
    println!("blank focus + Chinese find + selection across focus mode passed");
    load(&view, w, cx, "- [ ] 任务\n\n后文");
    let mut task = caret(&view, cx, 6);
    task.x -= px(14.);
    mouse(w, cx, task, task);
    draw(w, cx);
    assert_eq!(view.read(cx).doc().raw(0), "- [x] 任务");
    view.update(cx, |e, cx| e.command(Command::UndoEdit, w, cx));
    draw(w, cx);
    assert_eq!(view.read(cx).doc().raw(0), "- [ ] 任务");
    println!("task checkbox + undo passed");
    let nested = "> > - [ ] 任务\n> > 补充说明";
    load(&view, w, cx, nested);
    let mut check = caret(&view, cx, nested.find("任务").unwrap());
    check.x -= px(14.);
    mouse(w, cx, check, check);
    draw(w, cx);
    assert_eq!(view.read(cx).doc().raw(0), "> > - [x] 任务");
    let start = caret(&view, cx, nested.find("任务").unwrap());
    let end = caret(&view, cx, nested.len());
    mouse(w, cx, end, start);
    draw(w, cx);
    view.update(cx, |e, cx| {
        assert_eq!(e.doc().copy(), "任务\n补充说明");
        e.command(Command::BoldText, w, cx);
        assert_eq!(e.doc().text, "> > - [x] **任务**\n> > **补充说明**");
        assert_eq!(e.doc().copy(), "任务\n补充说明");
        e.command(Command::UndoEdit, w, cx);
        e.command(Command::UndoEdit, w, cx);
        assert_eq!(e.doc().text, nested);
    });
    draw(w, cx);
    println!("nested task hit, reverse drag across quotes, bold and undo passed");
    load(&view, w, cx, "正文\n~~~rust\n~~~\n# 下文");
    view.update(cx, |e, cx| {
        e.command(Command::ToggleSource, w, cx);
        let d = &mut e.docs[e.active];
        d.selection = Selection {
            anchor: d.base(3),
            head: d.base(1),
        };
        let selected = d.selection;
        e.command(Command::ToggleSource, w, cx);
        assert_eq!(e.doc().selection.head, selected.head);
        assert_eq!(e.doc().selection.anchor, selected.anchor);
    });
    draw(w, cx);
    let at = caret(&view, cx, view.read(cx).doc().base(2));
    mouse(w, cx, at, at);
    view.update(cx, |e, cx| e.replace_text_in_range(None, "hi", w, cx));
    draw(w, cx);
    assert_eq!(
        view.read(cx).doc().text.to_string(),
        "正文\n~~~rust\nhi\n~~~\n# 下文"
    );
    println!("source selection + empty code editing passed");
    let raw = fixture("cell");
    load(&view, w, cx, &raw);
    let p = raw.find("加粗文字").unwrap() + "加粗".len();
    let next = raw.find("下方正文").unwrap();
    let baseline = caret(&view, cx, next);
    let geometry = |cx: &App| {
        let e = view.read(cx);
        e.page.cell_bounds(e.doc(), e.doc().text.byte_to_line(p))
    };
    let cells = geometry(cx);
    assert_eq!(cells.len(), 3);
    for cell in &cells {
        mouse(w, cx, cell.center(), cell.center());
        draw(w, cx);
        assert_eq!(geometry(cx), cells);
        assert_eq!(caret(&view, cx, next), baseline);
    }
    mouse(w, cx, baseline, baseline);
    draw(w, cx);
    assert_eq!(geometry(cx), cells);
    for n in 0..30 {
        let mut start = caret(&view, cx, p);
        start.x += px((n % 5) as f32 - 2.);
        mouse(w, cx, start, start);
        draw(w, cx);
        assert_eq!(view.read(cx).doc().selection.head, p);
        assert_eq!(baseline, caret(&view, cx, next));
        assert_eq!(geometry(cx), cells);
        view.update(cx, |e, cx| {
            e.replace_and_mark_text_in_range(None, "xin", Some(3..3), w, cx);
            e.replace_text_in_range(None, "新", w, cx);
            assert!(e.doc().text.to_string().contains("**加粗新文字**"));
            e.command(Command::UndoEdit, w, cx);
        });
        draw(w, cx);
        assert_eq!(view.read(cx).doc().text.to_string(), raw);
    }
    println!("table hit + marked input + undo 30/30, focus drift 0px");
    let raw = "| 甲 | 乙 | 丙 |\n| --- | :---: | ---: |\n| 中文 | 中文 | 中文 |";
    load(&view, w, cx, raw);
    let mut points = vec![];
    for (start, _) in raw.match_indices("中文") {
        let pos = start + "中".len();
        let at = caret(&view, cx, pos);
        mouse(w, cx, at, at);
        draw(w, cx);
        assert_eq!(view.read(cx).doc().selection.head, pos);
        points.push(at);
    }
    let at = points[0];
    right_click(w, cx, at);
    draw(w, cx);
    assert!(matches!(view.read(cx).popup, Some(Popup::Context(_))));
    let center = point(at.x + px(50.), at.y + px(6. + 7. * 30. + 15.));
    mouse(w, cx, center, center);
    draw(w, cx);
    assert_eq!(view.read(cx).doc().raw(1), "| :---: | :---: | ---: |");
    let pos = view.read(cx).doc().text.to_string().find("中文").unwrap() + "中".len();
    let aligned = caret(&view, cx, pos);
    assert!(aligned.x > at.x);
    mouse(w, cx, aligned, aligned);
    assert_eq!(view.read(cx).doc().selection.head, pos);
    view.update(cx, |e, cx| e.command(Command::UndoEdit, w, cx));
    draw(w, cx);
    assert_eq!(view.read(cx).doc().text.to_string(), raw);
    println!("left/center/right hit + context menu realignment + undo passed");
    for raw in ["前文", "前👩‍💻", "前a", "前e\u{301}"] {
        load(&view, w, cx, raw);
        let start = "前".len();
        let a = caret(&view, cx, start);
        let b = caret(&view, cx, raw.len());
        for (ratio, expected) in [(0.2, start), (0.8, raw.len())] {
            let pt = point(a.x - px(0.85) + (b.x - a.x) * ratio, a.y);
            mouse(w, cx, pt, pt);
            assert_eq!(
                view.read(cx).doc().selection.head,
                expected,
                "{raw} at {ratio}"
            );
        }
    }
    println!("final Chinese, emoji, Latin and combining grapheme hit passed");
    let raw = "前言 **world** 完";
    load(&view, w, cx, raw);
    let start = raw.find("world").unwrap();
    let a = caret(&view, cx, start);
    let b = caret(&view, cx, start + 5);
    for (from, to) in [(a, b), (b, a)] {
        for _ in 0..30 {
            mouse(w, cx, from, to);
            draw(w, cx);
            assert_eq!(view.read(cx).doc().copy(), "world");
            view.update(cx, |e, cx| {
                e.replace_text_in_range(None, "新", w, cx);
                assert_eq!(e.doc().text.to_string(), "前言 **新** 完");
                e.command(Command::UndoEdit, w, cx);
            });
            draw(w, cx);
        }
    }
    println!("selection + replace forward and reverse 60/60");
    let raw = "| JS | Java |\n|---|---|\n| `number` | `int` / `long` |";
    load(&view, w, cx, raw);
    let start = raw.find("number").unwrap();
    let a = caret(&view, cx, start);
    let inside = caret(&view, cx, start + 6);
    let outside = caret(&view, cx, start + 7);
    for (from, to) in [(a, inside), (inside, a)] {
        mouse(w, cx, from, to);
        draw(w, cx);
        assert_eq!(view.read(cx).doc().copy(), "number");
    }
    mouse(w, cx, inside, inside);
    draw(w, cx);
    assert_eq!(view.read(cx).doc().selection.head, start + 6);
    mouse(w, cx, outside, outside);
    draw(w, cx);
    assert_eq!(view.read(cx).doc().selection.head, start + 7);
    view.update(cx, |e, cx| {
        e.replace_text_in_range(None, " ", w, cx);
        e.replace_and_mark_text_in_range(None, "shu", Some(3..3), w, cx);
        e.replace_text_in_range(None, "数字", w, cx);
        assert_eq!(e.doc().raw(2), "| `number` 数字 | `int` / `long` |");
    });
    draw(w, cx);
    println!("PASS inline code padding, table selection, space and IME after closing marker");
    let raw = "上\n---\n下";
    load(&view, w, cx, raw);
    assert_eq!(view.read(cx).doc().kind(1), &markdown::Kind::Rule);
    let rule = caret(&view, cx, raw.find("---").unwrap());
    mouse(w, cx, rule, rule);
    draw(w, cx);
    assert_eq!(view.read(cx).doc().selection.head, raw.find("---").unwrap());
    println!("PASS thematic break row remains editable");
    let raw = fixture("code");
    load(&view, w, cx, &raw);
    let before = caret(&view, cx, raw.find("后文").unwrap());
    let pos = raw.find("message").unwrap() + 2;
    let at = caret(&view, cx, pos);
    mouse(w, cx, at, at);
    draw(w, cx);
    let (b, fence) = view.read(cx).page.label.unwrap();
    let (copy, range) = view.read(cx).page.copy_code.clone().unwrap();
    assert!(copy.right() < b.left());
    assert_eq!(
        raw[range],
        *raw.split_once("```ts\n")
            .unwrap()
            .1
            .split_once("\n```")
            .unwrap()
            .0
    );
    assert!(b.center().y >= caret(&view, cx, raw.find("const next").unwrap()).y);
    assert_eq!(view.read(cx).doc().selection.head, pos);
    assert_eq!(before, caret(&view, cx, raw.find("后文").unwrap()));
    mouse(w, cx, b.center(), b.center());
    draw(w, cx);
    assert!(matches!(view.read(cx).popup, Some(Popup::Language(..))));
    let lang = point(b.right() - px(50.), b.bottom() + px(110.));
    mouse(w, cx, lang, lang);
    draw(w, cx);
    assert_eq!(view.read(cx).doc().language(fence), "rust");
    assert_eq!(before, caret(&view, cx, raw.find("后文").unwrap() + 2));
    mouse(w, cx, before, before);
    draw(w, cx);
    assert!(view.read(cx).page.label.is_none());
    println!("code focus + change TS to Rust + blur, drift 0px");
    let long = format!("~~~ts\n{}~~~\n结尾", "const v = 1;\n".repeat(5000));
    load(&view, w, cx, &long);
    view.update(cx, |e, cx| {
        e.jump(4999);
        e.changed(w, cx)
    });
    draw(w, cx);
    let last = view.read(cx).doc().base(5000);
    let a = caret(&view, cx, last);
    let b = caret(&view, cx, last + 5);
    mouse(w, cx, a, b);
    assert_eq!(view.read(cx).doc().copy(), "const");
    view.update(cx, |e, cx| e.replace_text_in_range(None, "let", w, cx));
    draw(w, cx);
    assert_eq!(view.read(cx).doc().raw(5000), "let v = 1;");
    view.update(cx, |e, cx| e.command(Command::UndoEdit, w, cx));
    draw(w, cx);
    assert_eq!(view.read(cx).doc().text.to_string(), long);
    let previous = caret(&view, cx, last);
    view.update(cx, |e, cx| {
        e.docs[e.active].change_language(0, "rust");
        e.page.invalidate(None);
        e.changed(w, cx);
    });
    draw(w, cx);
    let d = view.read(cx).doc();
    assert_eq!(d.copy(), "const");
    assert_eq!(d.raw(0), "~~~rust");
    assert_eq!(d.raw(5000), "const v = 1;");
    assert_eq!(previous, caret(&view, cx, last + 2));
    view.update(cx, |e, cx| e.command(Command::UndoEdit, w, cx));
    draw(w, cx);
    assert_eq!(view.read(cx).doc().text, long.as_str());
    println!("5000-line code last line drag/edit/language switch/undo passed");
    let raw = fixture("mixed");
    for target in [35, 244, 315] {
        for _ in 0..10 {
            load(&view, w, cx, &raw);
            let row = view.read(cx).doc().index.headings[target].0;
            view.read(cx)
                .outline
                .scroll_to_item_strict(target, ScrollStrategy::Top);
            draw(w, cx);
            let item = point(w.viewport_size().width - px(136.), px(132.));
            mouse(w, cx, item, item);
            draw(w, cx);
            assert_eq!(view.read(cx).doc().row(), row, "heading {target}");
            let e = view.read(cx);
            let y = caret(&view, cx, e.doc().selection.head).y;
            assert!(y > px(50.) && y < px(150.));
            draw(w, cx);
            let e = view.read(cx);
            assert_eq!(row, e.page.current(e.doc()));
            assert_eq!(y, caret(&view, cx, e.doc().selection.head).y);
        }
    }
    println!("outline targets 35/244/315: 30/30, drift between draws 0px");
    for name in [
        "small",
        "mixed",
        "table20",
        "table1000",
        "table1000-middle",
        "table1000-end",
    ] {
        let raw = fixture(name.split('-').next().unwrap());
        load(&view, w, cx, &raw);
        let end = if name.starts_with("table") {
            "详情"
        } else {
            "前一段"
        };
        let index = match name {
            "table1000-middle" => 499,
            "table1000-end" => 999,
            _ => 0,
        };
        let pos = raw.match_indices(end).nth(index).unwrap().0 + end.len();
        if index != 0 {
            view.update(cx, |e, cx| {
                e.jump(e.doc().text.byte_to_line(pos));
                e.changed(w, cx);
            });
            draw(w, cx);
        }
        let at = caret(&view, cx, pos);
        mouse(w, cx, at, at);
        draw(w, cx);
        assert_eq!(view.read(cx).doc().selection.head, pos);
        let mut samples = Vec::new();
        let mut wraps = Vec::new();
        let mut unwraps = Vec::new();
        let mut prev = at.y;
        for n in 0..200 {
            let start = Instant::now();
            view.update(cx, |e, cx| {
                if n < 100 {
                    e.replace_text_in_range(None, "x", w, cx)
                } else {
                    e.command(Command::EraseLeft, w, cx)
                }
            });
            draw(w, cx);
            let us = start.elapsed().as_micros();
            samples.push(us);
            let y = caret(&view, cx, view.read(cx).doc().selection.head).y;
            if n < 100 && y > prev {
                wraps.push(us)
            } else if n >= 100 && y < prev {
                unwraps.push(us)
            }
            prev = y;
            assert_eq!(view.read(cx).doc().version, n + 1);
        }
        assert_eq!(view.read(cx).doc().text.to_string(), raw);
        if matches!(name, "small" | "mixed") {
            let events = view.read(cx).page.scroll_events;
            let start = Instant::now();
            for _ in 0..40 {
                scroll(w, cx, 100.);
                draw(w, cx);
                let e = view.read(cx);
                assert!(e.page.has_visible_text(e.doc()));
            }
            assert_eq!(view.read(cx).page.scroll_events - events, 40);
            let offset = view.read(cx).doc().scroll;
            assert!(offset > 0.);
            println!(
                "scroll_4000,{name},offset={offset},total_us={}",
                start.elapsed().as_micros()
            );
        }
        println!(
            "samples_us,{name},{}",
            samples
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join(",")
        );
        if !wraps.is_empty() {
            println!("wrap_us,{name},{wraps:?}");
            println!("unwrap_us,{name},{unwraps:?}");
        }
        for (op, values) in ["insert", "erase"].iter().zip(samples.chunks_mut(100)) {
            values.sort();
            println!(
                "{name},{op},P50={}us,P95={}us,P99={}us",
                values[49], values[94], values[98]
            );
        }
    }
    if let Ok(url) = std::env::var("HELLOMARK_VERIFY_IMAGE") {
        let raw = format!("![图片]({url})");
        load(&view, w, cx, &raw);
        w.spawn(cx, async move |cx| {
            cx.background_executor()
                .timer(Duration::from_secs(13))
                .await;
            cx.update(|w, cx| {
                draw(w, cx);
                assert!(
                    view.read(cx).page.has_picture(),
                    "network image was not decoded"
                );
                view.update(cx, |e, _| e.prefs.network_images = false);
                draw(w, cx);
                assert!(!view.read(cx).page.has_picture());
                assert_eq!(view.read(cx).doc().raw(0), raw);
                println!("PASS network image loading and opt-out, unchanged Markdown");
                cx.quit();
            })
            .unwrap();
        })
        .detach();
    } else {
        println!("PASS");
        cx.quit();
    }
}

fn scroll(w: &mut Window, cx: &mut App, dy: f32) {
    w.dispatch_event(
        PlatformInput::Scroll(ScrollEvent {
            position: point(px(510.), px(360.)),
            delta: ScrollDelta::Pixels(point(px(0.), px(-dy))),
            ..Default::default()
        }),
        cx,
    );
}

pub fn timed(
    root: PathBuf,
    view: Entity<Editor>,
    w: &mut Window,
    cx: &mut App,
    outline_only: bool,
) {
    let mixed = fs::read_to_string(root.join("mixed.md")).unwrap();
    let table = fs::read_to_string(root.join("table1000.md")).unwrap();
    println!("GPUI timed {:?} @{}x", w.viewport_size(), w.scale_factor());
    w.spawn(cx, async move |cx| {
        for target in [35, 244, 315] {
            for _ in 0..10 {
                let (pos, y, us, scroll_events) = cx
                    .update(|w, cx| {
                        load(&view, w, cx, &mixed);
                        let row = view.read(cx).doc().index.headings[target].0;
                        view.read(cx)
                            .outline
                            .scroll_to_item_strict(target, ScrollStrategy::Top);
                        draw(w, cx);
                        let at = point(w.viewport_size().width - px(136.), px(132.));
                        let start = Instant::now();
                        mouse(w, cx, at, at);
                        draw(w, cx);
                        let e = view.read(cx);
                        let pos = e.doc().selection.head;
                        let y = caret(&view, cx, pos).y;
                        assert_eq!(row, e.doc().row());
                        assert!(y > px(50.) && y < px(150.));
                        let us = start.elapsed().as_micros();
                        (pos, y, us, e.page.scroll_events)
                    })
                    .unwrap();
                cx.background_executor().timer(Duration::from_secs(1)).await;
                cx.update(|w, cx| {
                    draw(w, cx);
                    let e = view.read(cx);
                    if !outline_only
                        && (e.page.scroll_events != scroll_events || e.doc().selection.head != pos)
                    {
                        println!(
                            "interrupted,{target},scroll_events={}",
                            e.page.scroll_events - scroll_events
                        );
                        return;
                    }
                    assert_eq!(e.doc().selection.head, pos);
                    let drift = f32::from(caret(&view, cx, pos).y - y).abs();
                    assert!(drift <= 2., "drift={drift}");
                    assert_eq!(e.page.current(e.doc()), e.doc().row());
                    scroll(w, cx, 100.);
                    draw(w, cx);
                    assert!(caret(&view, cx, pos).y < y - px(50.));
                    println!("jump,{target},{us}us,{drift}px");
                })
                .unwrap();
            }
        }
        if outline_only {
            cx.update(|_, cx| cx.quit()).unwrap();
            return;
        }
        let scenes = vec![("mixed", mixed), ("table1000", table)];
        cx.update(move |w, cx| {
            let mut run = ScrollRun {
                view,
                scenes,
                round: 0,
                times: vec![],
                last: Instant::now(),
                since: Instant::now(),
                empty: 0,
                inactive: 0,
            };
            run.begin(w, cx);
            w.on_next_frame(move |w, cx| run.frame(w, cx));
        })
        .unwrap()
    })
    .detach();
}

struct ScrollRun {
    view: Entity<Editor>,
    scenes: Vec<(&'static str, String)>,
    round: usize,
    times: Vec<u128>,
    last: Instant,
    since: Instant,
    empty: usize,
    inactive: usize,
}
impl ScrollRun {
    fn begin(&mut self, w: &mut Window, cx: &mut App) {
        load(&self.view, w, cx, &self.scenes[self.round % 2].1);
        self.times.clear();
        self.empty = 0;
        self.inactive = 0;
        self.since = Instant::now();
        self.last = self.since;
    }
    fn frame(mut self, w: &mut Window, cx: &mut App) {
        let now = Instant::now();
        let seconds = now.duration_since(self.since).as_secs_f32();
        if seconds >= 1. {
            self.times.push(now.duration_since(self.last).as_micros());
            if !w.is_window_active() {
                self.inactive += 1
            }
            let e = self.view.read(cx);
            if !e.page.has_visible_text(e.doc()) {
                self.empty += 1
            }
        }
        self.last = now;
        if seconds >= 31. {
            let name = self.scenes[self.round % 2].0;
            println!(
                "frame_us,{name},{}",
                self.times
                    .iter()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
                    .join(",")
            );
            println!(
                "scroll,{name},frames={},inactive={},empty={}",
                self.times.len(),
                self.inactive,
                self.empty
            );
            self.round += 1;
            if self.round == 6 {
                println!("TIMED PASS");
                cx.quit();
                return;
            }
            self.begin(w, cx);
        } else {
            let dy = if seconds % 8. < 4. { 38. } else { -38. };
            scroll(w, cx, dy);
        }
        w.on_next_frame(move |w, cx| self.frame(w, cx));
    }
}

/// Two launches with the same isolated directory exercise startup recovery.
/// No system clipboard data or real preferences are read or overwritten.
pub fn files(root: PathBuf, view: Entity<Editor>, w: &mut Window, cx: &mut App) {
    let first = !view.read(cx).doc().dirty();
    let file = root.join("工作笔记.md");
    let bytes = include_bytes!("../assets/mark.png");
    if first {
        assert!(!file.exists());
        view.update(cx, |e, cx| {
            e.replace_text_in_range(None, "正文\n", w, cx);
            let image = Image::from_bytes(ImageFormat::Png, bytes.to_vec());
            e.paste(ClipboardItem::new_image(&image), w, cx);
        });
    } else {
        assert!(
            view.read(cx)
                .doc()
                .text
                .to_string()
                .starts_with("正文\n![图片](assets/")
        );
        assert!(view.read(cx).doc().path.is_none());
    }
    w.spawn(cx, async move |cx| {
        // A hidden test window has no display link. Start image loading with
        // an explicit draw before checking the decoded image and checkpoint.
        cx.background_executor().timer(Duration::from_millis(300)).await;
        cx.update(draw).unwrap();
        cx.background_executor().timer(Duration::from_millis(1400)).await;
        cx.update(|w, cx| {
            draw(w, cx);
            let e = view.read(cx);
            let d = e.doc();
            assert!(e.page.has_picture(), "local image was not decoded");
            assert!(d.dirty());
            assert_eq!(d.drafted, Some(d.version));
            assert_eq!(d.selection.head, d.text.len_bytes());
            assert!(storage::draft_path(e.drafts.as_ref().unwrap(), d.id).is_file());
            if first {
                println!("PASS image paste, native preview, background draft");
            } else {
                let id = d.id;
                view.update(cx, |e, cx| e.write_file(id, file.clone(), None, w, cx));
            }
        }).unwrap();
        if !first {
            cx.background_executor().timer(Duration::from_millis(650)).await;
            cx.update(|w, cx| {
                let e = view.read(cx);
                assert!(!e.doc().dirty());
                assert_eq!(e.doc().path.as_ref(), Some(&file));
                assert_eq!(e.doc().text.to_string(), fs::read_to_string(&file).unwrap());
                let drafts = e.drafts.as_ref().unwrap();
                assert!(!storage::draft_path(drafts, e.doc().id).exists());
                assert!(!drafts.join(e.doc().id.to_string()).exists());
                let image = fs::read_dir(root.join("assets")).unwrap().next().unwrap().unwrap().path();
                assert_eq!(fs::read(image).unwrap(), bytes);
                view.update(cx, |e, cx| {
                    e.replace_text_in_range(None, "\n追加内容", w, cx);
                    e.command(Command::SaveFile, w, cx);
                    e.command(Command::NewFile, w, cx);
                });
            }).unwrap();
            cx.background_executor().timer(Duration::from_millis(650)).await;
            cx.update(|_, cx| {
                let e = view.read(cx);
                assert!(fs::read_to_string(file).unwrap().ends_with("\n追加内容"));
                assert!(e.doc().path.is_none());
                assert!(e.docs.iter().all(|doc| !doc.dirty()));
                println!("PASS real process restart, attachment migration, save while switching documents");
            }).unwrap();
        }
        cx.update(|_, cx| cx.quit()).unwrap();
    }).detach();
}

/// D02. Run in an isolated window so live keyboard and trackpad activity
/// cannot change the observed selection or scroll position.
pub fn navigation(view: Entity<Editor>, w: &mut Window, cx: &mut App) {
    w.spawn(cx, async move |cx| {
        let dir = tempfile::tempdir().unwrap();
        let a = dir.path().join("A.md");
        let b = dir.path().join("B.md");
        let raw = ("排版后的长行 / hello，继续写作✨ ".repeat(20) + "\n").repeat(150);
        let second = "示例🎉关键词 / 关键词";
        fs::write(&a, &raw).unwrap();
        fs::write(&b, format!("\u{feff}{second}\r\n")).unwrap();
        let (selection, y, first, search) = cx
            .update(|w, cx| {
                view.update(cx, |e, _| {
                    e.workspace
                        .folder(dir.path().to_owned(), vec![a.clone(), b.clone()], vec![]);
                    e.open_document(Document::new("A.md".into(), Some(a.clone()), &raw));
                });
                draw(w, cx);
                for _ in 0..32 {
                    scroll(w, cx, 284.);
                    draw(w, cx);
                }
                view.update(cx, |e, cx| {
                    let at = e.page.hit(e.doc(), point(px(500.), px(360.))).unwrap();
                    e.docs[e.active].navigate(at, false);
                    e.replace_text_in_range(None, "原位编辑", w, cx);
                });
                draw(w, cx);
                let e = view.read(cx);
                let selection = e.doc().selection;
                let y = caret(&view, cx, selection.head).y;
                let first = e.page.current(e.doc());
                let search = view.update(cx, |e, cx| {
                    e.command(Command::SearchFolder, w, cx);
                    e.replace_and_mark_text_in_range(None, "guan", Some(4..4), w, cx);
                    assert!(e.finder.as_ref().unwrap().pending.is_none());
                    e.replace_text_in_range(None, "旧查询", w, cx);
                    e.command(Command::AllText, w, cx);
                    e.replace_text_in_range(None, "关键词", w, cx);
                    e.finder.as_mut().unwrap().pending.take().unwrap()
                });
                (selection, y, first, search)
            })
            .unwrap();
        search.await;
        let opening = cx
            .update(|w, cx| {
                draw(w, cx);
                view.update(cx, |e, cx| {
                    assert_eq!(e.finder.as_ref().unwrap().hits.len(), 2);
                    e.command(Command::GoDown, w, cx);
                    e.command(Command::Newline, w, cx);
                    assert_eq!(e.doc().path.as_ref(), Some(&a));
                    e.opening.take().unwrap()
                })
            })
            .unwrap();
        opening.await;
        let search = cx
            .update(|w, cx| {
                draw(w, cx);
                view.update(cx, |e, _| {
                    assert_eq!(e.doc().path.as_ref(), Some(&b));
                    assert_eq!(e.doc().selection.head, second.len());
                    assert_eq!(e.doc().copy(), "关键词");
                });
                draw(w, cx);
                for _ in 0..10 {
                    view.update(cx, |e, cx| e.command(Command::BackDoc, w, cx));
                    draw(w, cx);
                    let e = view.read(cx);
                    assert_eq!(e.doc().path.as_ref(), Some(&a));
                    assert_eq!(e.doc().selection, selection);
                    assert_eq!(e.page.current(e.doc()), first);
                    assert_eq!(caret(&view, cx, selection.head).y, y);
                    view.update(cx, |e, cx| e.command(Command::ForwardDoc, w, cx));
                    draw(w, cx);
                    assert_eq!(view.read(cx).doc().copy(), "关键词");
                }
                println!(
                    "PASS 10 navigation round trips, top row={first}, caret_y={y:?}, drift=0px"
                );
                view.update(cx, |e, cx| {
                    e.command(Command::SearchFolder, w, cx);
                    e.replace_text_in_range(None, "原位编辑", w, cx);
                    e.command(Command::Newline, w, cx);
                    e.finder.as_mut().unwrap().pending.take().unwrap()
                })
            })
            .unwrap();
        search.await;
        let c = dir.path().join("C.md");
        fs::write(&c, "第三篇").unwrap();
        let batch = cx
            .update(|w, cx| {
                view.update(cx, |e, cx| {
                    assert_eq!(e.doc().copy(), "原位编辑");
                    e.open_files(vec![b.clone(), c.clone(), a.clone()], None, w, cx);
                    e.opening.take().unwrap()
                })
            })
            .unwrap();
        batch.await;
        cx.update(|w, cx| {
            draw(w, cx);
            let editor = view.read(cx);
            assert_eq!(editor.docs.len(), 3);
            assert_eq!(editor.docs[2].path.as_ref(), Some(&c));
            assert_eq!(editor.docs[2].raw(0), "第三篇");
            assert_eq!(editor.doc().path.as_ref(), Some(&a));
            assert!(editor.doc().dirty());
            println!("PASS ordered batch open, reuse dirty tab and preserve selection");
        })
        .unwrap();
        let large = raw.repeat(85);
        let search = cx
            .update(|w, cx| {
                draw(w, cx);
                view.update(cx, |e, cx| {
                    assert_eq!(e.doc().copy(), "原位编辑");
                    let matched = e.doc().selection;
                    assert_eq!(matched.head, selection.head);
                    e.command(Command::UndoEdit, w, cx);
                    assert_eq!(e.doc().text, raw.as_str());
                    e.command(Command::RedoEdit, w, cx);
                    assert_eq!(e.doc().selection, matched);
                    assert_eq!(e.doc().copy(), "原位编辑");
                });
                println!("PASS in-memory document match, undo/redo, second match, IME commit");
                load(&view, w, cx, &large);
                view.update(cx, |e, cx| {
                    e.command(Command::Find, w, cx);
                    let mut samples = Vec::new();
                    for _ in 0..20 {
                        let t = Instant::now();
                        e.replace_text_in_range(None, "不存在的检索词", w, cx);
                        samples.push(t.elapsed().as_micros());
                        e.command(Command::AllText, w, cx);
                        e.command(Command::EraseLeft, w, cx);
                    }
                    samples.sort();
                    println!(
                        "query dispatch, bytes={}, p95={} us, samples={samples:?}",
                        large.len(),
                        samples[18]
                    );
                    e.replace_text_in_range(None, "不存在的检索词", w, cx);
                    e.finder.as_mut().unwrap().pending.take().unwrap()
                })
            })
            .unwrap();
        let started = Instant::now();
        search.await;
        println!("large query full scan (no hits) = {:?}", started.elapsed());
        let search = cx
            .update(|w, cx| {
                view.update(cx, |e, cx| {
                    assert!(e.finder.as_ref().unwrap().hits.is_empty());
                    e.command(Command::AllText, w, cx);
                    e.replace_text_in_range(None, "排版", w, cx);
                    e.finder.as_mut().unwrap().pending.take().unwrap()
                })
            })
            .unwrap();
        search.await;
        cx.update(|w, cx| {
            view.update(cx, |e, cx| {
                assert_eq!(e.finder.as_ref().unwrap().hits.len(), 100);
                e.command(Command::EscapeMenu, w, cx);
                e.command(Command::Find, w, cx);
                e.replace_text_in_range(None, "不存在的检索词", w, cx);
                e.command(Command::EscapeMenu, w, cx);
                e.replace_text_in_range(None, "继续写作", w, cx);
                assert!(e.doc().raw(0).starts_with("继续写作"));
            });
            draw(w, cx);
            println!("PASS query replacement, cancellation and immediate typing");
            cx.quit();
        })
        .unwrap();
    })
    .detach();
}

/// Export the complete unsaved document, including an off-screen sentinel.
/// This path never submits a job to a printer.
pub fn output(root: PathBuf, view: Entity<Editor>, w: &mut Window, cx: &mut App) {
    w.spawn(cx, async move |cx| {
        let title = "写作报告";
        let link = pictures::store(&root, include_bytes!("../assets/mark.png")).unwrap();
        let mut raw = format!("# 写作报告\n\n[TOC]\n\n## 验收章节\n\n{link}\n\n|项目|结果|\n|---|---|\n|表格|中文内容|\n\n- [x] 完成\n\n```js\nconst value = 42;\n```\n\n");
        for i in 1..=160 {
            raw.push_str(&format!("段落 {i}　测试连续跨页的正文。\n\n"));
        }
        let html = cx.update(|w, cx| {
            load(&view, w, cx, &raw);
            view.update(cx, |editor, cx| {
                let d = &mut editor.docs[editor.active];
                d.navigate(d.text.len_bytes(), false);
                editor.replace_text_in_range(None, "文末验收", w, cx);
                let d = editor.doc();
                assert!(d.dirty());
                paper::render(title, &d.text.to_string(), Some(&root)).unwrap()
            })
        }).unwrap();
        assert!(html.contains("文末验收") && html.contains("data:image/png;base64,"));
        crate::output::save_html(&root.join("report.html"), &html).unwrap();
        println!("PASS standalone HTML with embedded images, code, tables and final edit");
        #[cfg(target_os = "macos")]
        {
            let pdf = root.join("report.pdf");
            crate::output::save_pdf(&pdf, &html).await.unwrap();
            assert!(fs::read(&pdf).unwrap().starts_with(b"%PDF-"));
            println!("PASS native PDF export");
        }
        cx.update(|_, cx| {
            assert!(view.read(cx).doc().dirty());
            cx.quit()
        }).unwrap();
    }).detach();
}

/// Hit the far right edge of short and long rows in a real, virtualized list.
pub fn tree(view: Entity<Editor>, w: &mut Window, cx: &mut App) {
    w.spawn(cx, async move |cx| {
        let root = PathBuf::from("/HelloMark");
        let short = root.join("README.md");
        let folder = root.join("release/HelloMark-2.0-alpha.6-桌面端验证与发布记录");
        let file = folder.join("验证报告.md");
        let deep = folder.join("原生编辑器/附件/图片/多语言/非常长的文档名称与版本发布说明.md");
        let selection = Selection {
            anchor: 2,
            head: 11,
        };
        cx.update(|w, cx| {
            view.update(cx, |e, _| {
                e.prefs.theme = Theme::Light;
                e.workspace.folder(
                    root.clone(),
                    vec![short.clone(), file.clone(), deep.clone()],
                    vec![],
                );
                e.workspace
                    .expanded
                    .extend(deep.ancestors().skip(1).map(Path::to_owned));
                e.workspace.refresh();
                let mut doc = Document::new(
                    "验证报告.md".into(),
                    Some(file.clone()),
                    "# 预览版验证\n\n编辑、导出与迁移记录。",
                );
                doc.selection = selection;
                e.open_document(doc);
            });
            draw(w, cx);
            for path in [&short, &folder, &file, &deep] {
                let n = view
                    .read(cx)
                    .workspace
                    .tree
                    .iter()
                    .position(|row| &row.0 == path)
                    .unwrap();
                let position = point(px(216.), px(261. + navigation::BRAND_TOP + n as f32 * 31.));
                w.dispatch_event(
                    PlatformInput::MouseDown(MouseDownEvent {
                        position,
                        button: MouseButton::Right,
                        click_count: 1,
                        ..Default::default()
                    }),
                    cx,
                );
                w.dispatch_event(
                    PlatformInput::MouseUp(MouseUpEvent {
                        position,
                        button: MouseButton::Right,
                        click_count: 1,
                        ..Default::default()
                    }),
                    cx,
                );
                draw(w, cx);
                let e = view.read(cx);
                let Some(Popup::File(_, target, dir)) = &e.popup else {
                    panic!("missing right-click target: {path:?}");
                };
                assert_eq!(target, path);
                assert_eq!(*dir, path == &folder);
                if path == &short {
                    let star = position + point(px(50.), px(50.));
                    mouse(w, cx, star, star);
                    assert_eq!(
                        view.read(cx).prefs.favorites.as_slice(),
                        std::slice::from_ref(&short)
                    );
                } else {
                    view.update(cx, |e, cx| e.command(Command::EscapeMenu, w, cx));
                }
                draw(w, cx);
                assert!(view.read(cx).popup.is_none());
                assert_eq!(view.read(cx).doc().path.as_ref(), Some(&file));
                assert_eq!(view.read(cx).doc().selection, selection);
            }
            println!("PASS tree right edge, folder/file menus, favorite and selection");
            cx.quit();
        })
        .unwrap();
    })
    .detach();
}

/// Uses scripts/migration/fixture.mjs output and an isolated preferences directory.
pub fn migration(root: PathBuf, view: Entity<Editor>, w: &mut Window, cx: &mut App) {
    let expected = fs::read_to_string(root.join("expected.md")).unwrap();
    let first = !view.read(cx).doc().dirty();
    view.update(cx, |e, cx| {
        let result = crate::migration::Backup::read(&root.join("backup.json"))
            .unwrap()
            .prepare(e.drafts.as_deref(), e.prefs.imported_draft.as_deref())
            .unwrap();
        if first {
            let doc = result.apply(&mut e.prefs, true).unwrap();
            e.open_document(doc);
            e.prefs.persist().unwrap();
        } else {
            assert!(result.apply(&mut e.prefs, true).is_none());
        }
        e.changed(w, cx);
    });
    w.spawn(cx, async move |cx| {
        cx.update(draw).unwrap();
        cx.background_executor()
            .timer(Duration::from_millis(800))
            .await;
        cx.update(|w, cx| {
            draw(w, cx);
            let e = view.read(cx);
            assert_eq!(e.docs.len(), 1);
            assert!(e.doc().dirty() && e.doc().path.is_none());
            assert!(e.doc().bom);
            assert!(e.doc().text == expected.trim_start_matches('\u{feff}'));
            assert!(e.prefs.theme == Theme::Dark && !e.prefs.automatic && !e.prefs.save_images);
            assert_eq!(e.prefs.recent.len(), 1);
            assert_eq!(e.prefs.favorites, e.prefs.recent);
            assert_eq!(e.page.style.size, 19.);
            assert_eq!(e.page.width, 600.);
            assert!(e.page.has_picture(), "inline PNG not displayed");
            println!(
                "PASS 1.x {} with inline image, original text and typography",
                if first {
                    "import"
                } else {
                    "restart and duplicate detection"
                }
            );
            cx.quit();
        })
        .unwrap();
    })
    .detach();
}

/// Startup is timed by the parent process. Synchronize RSS sampling without
/// blocking the foreground executor or including it in the edit measurements.
async fn memory_sample(phase: &'static str, cx: &mut AsyncWindowContext) {
    println!("rss,{phase}");
    cx.background_spawn(async {
        let mut ack = String::new();
        assert_ne!(std::io::stdin().read_line(&mut ack).unwrap(), 0);
    })
    .await;
}

pub fn opening(root: PathBuf, view: Entity<Editor>, w: &mut Window, cx: &mut App, memory: bool) {
    w.spawn(cx, async move |cx| {
        cx.update(|w, cx| {
            draw(w, cx);
            let e = view.read(cx);
            assert!(e.focus.is_focused(w));
            assert!(e.doc().text.len_bytes() == 0 && e.page.cursor(e.doc(), 0).is_some());
            println!("ready,{}", env!("CARGO_PKG_VERSION"));
        })
        .unwrap();
        if memory {
            cx.background_executor()
                .timer(Duration::from_secs(30))
                .await;
            memory_sample("blank_30s", cx).await;
        }

        for &size in if memory { &[10][..] } else { &[1, 10][..] } {
            let path = root.join(format!("open-{size}.md"));
            cx.update(|w, cx| {
                // Leave a blank document to return to when the file is closed.
                view.update(cx, |e, cx| {
                    if e.docs.len() == 1 {
                        e.command(Command::NewFile, w, cx);
                    }
                });
                draw(w, cx);
            })
            .unwrap();
            let start = Instant::now();
            let opening = cx
                .update(|w, cx| {
                    view.update(cx, |e, cx| {
                        e.open_file(path.clone(), w, cx);
                        e.opening.take().unwrap()
                    })
                })
                .unwrap();
            let dispatch = start.elapsed().as_micros();
            opening.await;
            cx.update(|w, cx| {
                let draw_start = Instant::now();
                draw(w, cx);
                let drawing = draw_start.elapsed().as_micros();
                let opened = start.elapsed().as_micros();
                let e = view.read(cx);
                assert_eq!(e.doc().path.as_ref(), Some(&path));
                assert_eq!(e.doc().text.len_bytes(), size * 1_000_000);
                assert!(e.page.has_visible_text(e.doc()));
                assert!(e.page.cursor(e.doc(), e.doc().selection.head).is_some());
                println!("us,dispatch_{size}mb,{dispatch}");
                println!("us,open_{size}mb,{opened}");
                println!("us,draw_{size}mb,{drawing}");
            })
            .unwrap();
            if memory {
                memory_sample("open_10mb", cx).await;
            }
            cx.update(|w, cx| {
                let start = Instant::now();
                view.update(cx, |e, cx| e.replace_text_in_range(None, "测", w, cx));
                draw(w, cx);
                println!("us,edit_{size}mb,{}", start.elapsed().as_micros());
                assert_eq!(view.read(cx).doc().raw(0), "## 测合成样本");
            })
            .unwrap();
            // Time the first colored draw separately, after proving the
            // document accepts an edit without waiting for the grammar.
            if size == 1 {
                let (row, before, wait) = cx
                    .update(|_, cx| {
                        let editor = view.read(cx);
                        let doc = editor.doc();
                        let row = doc
                            .index
                            .rows
                            .iter()
                            .position(|kind| matches!(kind, markdown::Kind::Code { .. }))
                            .unwrap();
                        let bounds = editor.page.cell_bounds(doc, row);
                        let wait = if editor.syntax.loaded("ts") {
                            None
                        } else {
                            let (tx, rx) = async_channel::bounded(1);
                            let observer = cx.observe(&view, move |editor, cx| {
                                if editor.read(cx).syntax.loaded("ts") {
                                    let _ = tx.try_send(());
                                }
                            });
                            Some((observer, rx))
                        };
                        (row, bounds, wait)
                    })
                    .unwrap();
                if let Some((_observer, rx)) = wait {
                    rx.recv().await.unwrap();
                }
                cx.update(|w, cx| {
                    draw(w, cx);
                    println!("us,highlight_1mb,{}", start.elapsed().as_micros());
                    let editor = view.read(cx);
                    assert!(editor.syntax.colored);
                    assert_eq!(editor.page.cell_bounds(editor.doc(), row), before);
                    assert_eq!(editor.doc().raw(0), "## 测合成样本");
                })
                .unwrap();
            }
            if memory {
                memory_sample("edited_10mb", cx).await;
            }
            cx.update(|w, cx| {
                let start = Instant::now();
                view.update(cx, |e, cx| e.command(Command::UndoEdit, w, cx));
                draw(w, cx);
                println!("us,undo_{size}mb,{}", start.elapsed().as_micros());
                let e = view.read(cx);
                assert_eq!(e.doc().raw(0), "## 合成样本");
                assert!(!e.doc().dirty());
                view.update(cx, |e, cx| e.command(Command::CloseFile, w, cx));
                draw(w, cx);
                assert!(view.read(cx).doc().path.is_none());
            })
            .unwrap();
        }
        if memory {
            cx.background_executor().timer(Duration::from_secs(3)).await;
            memory_sample("closed_3s", cx).await;
        }
        println!("opening_pass");
        cx.update(|_, cx| cx.quit()).unwrap();
    })
    .detach();
}

/// Exercise the operating system watcher and real atomic saves in an isolated folder.
pub fn external(view: Entity<Editor>, w: &mut Window, cx: &mut App) {
    use crate::watch::Disk;
    w.spawn(cx, async move |cx| {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().canonicalize().unwrap();
        let path = root.join("笔记.md");
        let folder = root.join("归档");
        let added = folder.join("外部文档.md");
        fs::create_dir(&folder).unwrap();
        fs::write(&path, "原文\n正文").unwrap();
        let id = cx
            .update(|w, cx| {
                view.update(cx, |e, cx| {
                    e.drafts = Some(root.join(".drafts"));
                    let (files, dirs) = workspace::scan(&root);
                    e.workspace.folder(root.clone(), files, dirs);
                    e.workspace.toggle(&folder);
                    e.open_document(Document::new(
                        "笔记.md".into(),
                        Some(path.clone()),
                        "原文\n正文",
                    ));
                    e.watch_files(w, cx);
                    e.doc().id
                })
            })
            .unwrap();
        let settle = Duration::from_millis(1500);
        cx.background_executor().timer(settle).await;
        let replacement = root.join(".replacement");
        fs::write(&replacement, "# 来自磁盘\n正文").unwrap();
        fs::rename(replacement, &path).unwrap();
        fs::write(&added, "新文档").unwrap();
        cx.background_executor().timer(settle).await;
        cx.update(|w, cx| {
            draw(w, cx);
            view.update(cx, |e, cx| {
                assert_eq!(e.doc().id, id);
                assert_eq!(e.doc().index.headings[0].2, "来自磁盘");
                assert_eq!(e.doc().disk, Disk::Current);
                assert!(e.workspace.paths.contains(&added));
                assert!(e.workspace.expanded.contains(&folder));
                e.replace_text_in_range(None, "本地", w, cx);
                e.command(Command::SaveFile, w, cx);
            });
        })
        .unwrap();
        cx.background_executor().timer(settle).await;
        cx.update(|w, cx| {
            view.update(cx, |e, cx| {
                assert!(!e.doc().dirty());
                assert_eq!(e.doc().disk, Disk::Current);
                assert_eq!(e.doc().text, "# 本地来自磁盘\n正文");
                e.command(Command::UndoEdit, w, cx);
                assert_eq!(e.doc().text, "# 来自磁盘\n正文");
            });
        })
        .unwrap();
        println!("PASS atomic external replacement, tree insertion, save event and undo");
        fs::write(&path, "外部版本").unwrap();
        fs::remove_file(&added).unwrap();
        cx.background_executor().timer(settle).await;
        cx.update(|w, cx| {
            draw(w, cx);
            let e = view.read(cx);
            assert_eq!(e.doc().disk, Disk::Changed);
            assert_eq!(e.doc().text, "# 来自磁盘\n正文");
            assert!(!e.workspace.paths.contains(&added));
            assert_eq!(fs::read_to_string(&path).unwrap(), "外部版本");
        })
        .unwrap();
        fs::remove_file(&path).unwrap();
        cx.background_executor().timer(settle).await;
        cx.update(|w, cx| {
            draw(w, cx);
            view.update(cx, |e, cx| {
                assert_eq!(e.doc().disk, Disk::Missing);
                assert!(e.doc().dirty());
                assert!(storage::draft_path(e.drafts.as_ref().unwrap(), id).is_file());
                assert_eq!(e.doc().text, "# 来自磁盘\n正文");
                e.write_file(id, root.join("副本.md"), None, w, cx);
            });
        })
        .unwrap();
        cx.background_executor().timer(settle).await;
        cx.update(|_, cx| {
            let e = view.read(cx);
            assert_eq!(e.doc().disk, Disk::Current);
            assert!(!e.doc().dirty());
            assert_eq!(
                fs::read_to_string(root.join("副本.md")).unwrap(),
                "# 来自磁盘\n正文"
            );
            assert!(!path.exists());
            assert!(!storage::draft_path(e.drafts.as_ref().unwrap(), id).exists());
            println!("PASS dirty conflict, external deletion, draft cleanup and save as");
        })
        .unwrap();
        let outside = tempfile::tempdir().unwrap();
        let loose = outside.path().canonicalize().unwrap().join("独立文件.md");
        fs::write(&loose, "独立文档").unwrap();
        let opening = cx
            .update(|w, cx| {
                view.update(cx, |e, cx| {
                    e.open_file(loose.clone(), w, cx);
                    e.opening.take().unwrap()
                })
            })
            .unwrap();
        opening.await;
        cx.update(|w, cx| {
            view.update(cx, |e, cx| {
                e.command(Command::BackDoc, w, cx);
                assert_eq!(e.doc().id, id);
            })
        })
        .unwrap();
        cx.background_executor().timer(settle).await;
        fs::write(&loose, "不在工作区内").unwrap();
        cx.background_executor().timer(settle).await;
        cx.update(|w, cx| {
            view.update(cx, |e, cx| {
                assert_eq!(e.doc().id, id);
                e.command(Command::ForwardDoc, w, cx);
                assert_eq!(e.doc().text, "不在工作区内");
            });
            println!("PASS standalone file change while editing a different document");
            cx.quit();
        })
        .unwrap();
    })
    .detach();
}

/// Run in an isolated, hidden window so the ten-minute edit does not take
/// over the user's keyboard or touch their documents.
pub fn writing(view: Entity<Editor>, w: &mut Window, cx: &mut App) {
    w.spawn(cx, async move |cx| {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().canonicalize().unwrap().join("专注写作.md");
        fs::write(&path, "").unwrap();
        cx.update(|w, cx| {
            view.update(cx, |e, cx| {
                assert!(e.prefs.sidebar && e.prefs.show_outline);
                e.drafts = Some(tmp.path().join("drafts"));
                e.open_document(Document::new("专注写作.md".into(), Some(path.clone()), ""));
                e.watch_files(w, cx);
            });
            draw(w, cx);
        })
        .unwrap();
        let start = Instant::now();
        let mut expected = String::new();
        for second in 0..600 {
            let next = if second % 12 == 11 { "。\n" } else { "写作" };
            expected.push_str(next);
            cx.update(|w, cx| {
                let e = view.read(cx);
                assert!(e.focus.is_focused(w) && e.popup.is_none() && e.finder.is_none());
                assert!(e.prefs.sidebar && e.prefs.show_outline && !e.zen);
                if second > 0 && second % 60 == 0 {
                    assert!(!e.doc().dirty() && !e.doc().saving);
                    assert_eq!(fs::read_to_string(&path).unwrap(), e.doc().text.to_string());
                }
                view.update(cx, |e, cx| {
                    e.replace_and_mark_text_in_range(None, "xie", Some(3..3), w, cx);
                    e.replace_text_in_range(None, next, w, cx);
                });
                draw(w, cx);
                let e = view.read(cx);
                assert!(e.doc().text == expected.as_str());
                assert!(e.page.bounds.contains(&caret(&view, cx, expected.len())));
                if second % 60 == 30 {
                    let sel = Selection {
                        anchor: expected.len() - next.len(),
                        head: expected.len(),
                    };
                    view.update(cx, |e, cx| {
                        e.docs[e.active].selection = sel;
                        e.command(Command::ToggleFocus, w, cx);
                    });
                    draw(w, cx);
                    assert!(view.read(cx).zen);
                    view.update(cx, |e, cx| {
                        e.command(Command::EscapeMenu, w, cx);
                        assert_eq!(e.doc().selection, sel);
                        e.command(Command::UndoEdit, w, cx);
                        assert!(e.doc().text == expected[..sel.anchor]);
                        e.command(Command::RedoEdit, w, cx);
                        assert!(e.doc().text == expected.as_str());
                        e.docs[e.active].navigate(sel.head, false);
                    });
                    draw(w, cx);
                }
                if second % 60 == 59 {
                    view.update(cx, |e, cx| e.command(Command::SaveFile, w, cx));
                }
            })
            .unwrap();
            cx.background_executor().timer(Duration::from_secs(1)).await;
            if second % 60 == 59 {
                println!(
                    "writing,{}s,{} bytes",
                    start.elapsed().as_secs(),
                    expected.len()
                );
            }
        }
        cx.update(|w, cx| {
            let e = view.read(cx);
            assert!(e.focus.is_focused(w) && !e.doc().dirty() && !e.doc().saving);
            assert_eq!(fs::read_to_string(path).unwrap(), expected);
            println!("PASS 600 compositions, 10 focus/selection/undo cycles, 10 disk saves");
            cx.quit();
        })
        .unwrap();
    })
    .detach();
}

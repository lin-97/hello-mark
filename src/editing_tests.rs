use crate::{
    document::{Document, Selection},
    editing::Block,
    markdown::{Alignment, Index, Kind},
    table::TableAction,
};

fn doc(raw: &str) -> Document {
    Document::new("编辑验证.md".into(), None, raw)
}
fn consistent(d: &Document) {
    let expected = Index::build(&d.text);
    assert_eq!(d.index.rows, expected.rows, "{}", d.text);
    assert_eq!(d.index.headings, expected.headings);
    for pos in [d.selection.anchor, d.selection.head] {
        assert!(pos <= d.text.len_bytes());
        assert_eq!(d.text.char_to_byte(d.text.byte_to_char(pos)), pos);
    }
}

#[test]
fn outline_tracks_heading_edits_and_row_shifts_but_not_body_typing() {
    let mut d = doc("# 标题\n正文\n## 结尾");
    let before = d.outline_revision;
    let end = d.base(2) - 1;
    d.replace(end..end, "x");
    d.history(false);
    d.history(true);
    assert_eq!(d.outline_revision, before);
    d.replace(2..2, "新");
    assert_eq!(d.index.headings[0].2, "新标题");
    let renamed = d.outline_revision;
    assert_ne!(before, renamed);
    d.history(false);
    assert_eq!(d.index.headings[0].2, "标题");
    assert_ne!(d.outline_revision, renamed);
    let previous = d.outline_revision;
    d.replace(d.base(2)..d.base(2), "\n");
    assert_eq!(d.index.headings[1].0, 3);
    assert_ne!(previous, d.outline_revision);
}

#[test]
fn bom_mixed_eol_escaped_cell_and_history() {
    let raw = "\u{feff}# 文件\r\n\r\n- 一级\n  - [x] 组合👩‍💻\r\n|a|b|\r\n|--|--|\n|a\\|b|　**中文**  |\r\n尾行";
    let mut d = doc(raw);
    assert_eq!(d.index.headings[0].2, "文件");
    assert_eq!(d.cells(6)[0].text, "a|b");
    let path = std::env::temp_dir().join(format!("hm-edit-{}.md", std::process::id()));
    d.write_copy(&path).unwrap();
    assert_eq!(std::fs::read(&path).unwrap(), raw.as_bytes());
    std::fs::remove_file(&path).unwrap();
    let start = d.base(6) + d.raw(6).find("文").unwrap();
    d.replace(start..start, "新");
    d.source_mode = true;
    d.history(false);
    assert!(!d.dirty());
    d.history(true);
    d.source_mode = false;
    d.write_copy(&path).unwrap();
    assert_eq!(
        std::fs::read_to_string(&path).unwrap(),
        raw.replace("中文", "中新文")
    );
    std::fs::remove_file(path).unwrap();
    assert_eq!(d.cells(6)[1].text, "　中新文");
    assert!(d.cells(6)[1].spans.last().unwrap().face.bold);
}
#[test]
fn formatting_preserves_reverse_selection() {
    let mut d = doc("前 **世界** 后");
    d.selection = Selection {
        head: 6,
        anchor: 12,
    };
    for _ in 0..2 {
        d.inline("**");
        assert_eq!(d.copy(), "世界");
        assert!(d.selection.head < d.selection.anchor);
    }
    assert_eq!(d.text.to_string(), "前 **世界** 后");
    d.history(false);
    assert_eq!(d.text.to_string(), "前 世界 后");
    d.paste_text("https://example.org", false);
    assert_eq!(d.text.to_string(), "前 [世界](https://example.org) 后");
    d.history(false);
    d.paste_text("https://example.org", true);
    assert_eq!(d.text.to_string(), "前 https://example.org 后");
}

#[test]
fn heading_to_task_and_continue() {
    let mut d = doc("项目\r\n后文");
    d.navigate("项目".len(), false);
    d.format_rows(Block::Heading(2));
    consistent(&d);
    d.format_rows(Block::Task);
    d.toggle_task(0);
    d.newline();
    assert_eq!(d.text.to_string(), "- [x] 项目\r\n- [ ] \r\n后文");
    d.newline();
    assert_eq!(d.text.to_string(), "- [x] 项目\r\n\r\n后文");
    d.history(false);
    d.history(false);
    assert_eq!(d.text.to_string(), "- [x] 项目\r\n后文");
    consistent(&d)
}

#[test]
fn nested_lists_move_and_number() {
    let mut d = doc("父项\r\n9. 子项\n  - [x] 孙项\n结束");
    d.navigate(d.base(1) + d.raw(1).len(), false);
    d.indent_list(false);
    assert_eq!(
        d.text.to_string(),
        "父项\r\n  9. 子项\n    - [x] 孙项\n结束"
    );
    d.indent_list(true);
    d.newline();
    assert!(d.text.to_string().contains("9. 子项\n10. \n"));
    consistent(&d);
    d.selection = Selection {
        anchor: d.base(2),
        head: 0,
    };
    d.format_rows(Block::Ordered);
    assert_eq!(d.raw(0), "1. 父项");
    assert_eq!(d.raw(1), "2. 子项");
    assert_eq!(d.selection.anchor, d.base(2));
    consistent(&d)
}

#[test]
fn table_changes_preserve_padding_and_escaped_pipes() {
    let raw = "| 表头 | 数量  |\r\n| --- | ---: |\r\n| a\\|b  | **三**  |\r\n尾部";
    let mut d = doc(raw);
    d.navigate(d.base(2) + 2, false);
    d.edit_table(TableAction::ColRight);
    assert_eq!(d.raw(2), "| a\\|b  |  | **三**  |");
    d.edit_table(TableAction::RemoveCol);
    assert_eq!(d.text.to_string(), raw);
    d.edit_table(TableAction::Center);
    assert_eq!(d.raw(1), "| --- | :---: |");
    let Kind::Table { align, .. } = d.kind(2) else {
        panic!()
    };
    assert_eq!(align[1], Alignment::Center);
    d.edit_table(TableAction::RowAbove);
    assert_eq!(d.row(), 2);
    assert_eq!(d.cells(2)[1].text, "");
    d.edit_table(TableAction::RemoveRow);
    d.edit_table(TableAction::RowBelow);
    assert_eq!(d.row(), 3);
    d.edit_table(TableAction::RemoveRow);
    assert_eq!(d.raw(2), "| a\\|b  | **三**  |");
    consistent(&d)
}

#[test]
fn spreadsheet_paste_grows_in_one_undo() {
    let raw = "姓名 | 值\n---|---\n甲 | 乙\n下一段";
    let mut d = doc(raw);
    d.navigate(d.base(2) + d.raw(2).find('乙').unwrap(), false);
    d.paste_text("foo|bar\t三\r\nnew\t**四**\r\n", false);
    assert_eq!(d.cells(2)[1].text, "foo|bar");
    assert_eq!(d.cells(3)[2].text, "四");
    assert!(d.cells(3)[2].spans[0].face.bold);
    assert_eq!(d.raw(4), "下一段");
    consistent(&d);
    d.history(false);
    assert_eq!(d.text.to_string(), raw);
}

#[test]
fn block_insertions_do_not_delete_selected_text() {
    let mut d = doc("这段文字\r\n带有 `inline`\r\n正文");
    d.selection = Selection {
        anchor: 0,
        head: d.base(2),
    };
    d.insert_code();
    assert_eq!(d.raw(1), "这段文字");
    assert_eq!(d.raw(2), "带有 `inline`");
    assert_eq!(d.eol(0), "\r\n");
    consistent(&d);
    d.history(false);
    d.insert_table();
    assert_eq!(d.raw(1), "带有 `inline`");
    assert!(d.kind(2).table());
    consistent(&d)
}

#[test]
fn structural_edits_match_complete_parse() {
    let raw =
        "# 开始\n段落\n~~~ts\nx\n~~~\n\n|a|b|\n|---|---|\n|a|b|\n## 结尾\n\n```py\n123\n```\n";
    let mut d = doc(raw);
    for (row, repl) in [
        (0, "正文"),
        (2, ""),
        (2, "~~~rs"),
        (4, "~~"),
        (4, "~~~"),
        (7, "---"),
        (7, "|---|---|"),
        (8, "|一|二|"),
        (9, "### 改动"),
        (1, "段落\n- [ ] 任务"),
    ] {
        d.replace(d.base(row)..d.base(row) + d.raw(row).len(), repl);
        consistent(&d);
    }
    for _ in 0..10 {
        d.history(false);
        consistent(&d)
    }
    assert_eq!(d.text.to_string(), raw)
}

#[test]
fn randomized_structural_edits_match_complete_parse() {
    let mut d = doc("# 根\n段落\n\n~~~ts\nlet a=3\n~~~\n\n|甲|乙|\n|--|--|\n|非|空|\n\n## 尾部\n");
    let edits = [
        "# 一级",
        "## 二级",
        "a|b",
        "---|---",
        "~~~",
        "```py",
        "~",
        "  - [ ] 任务",
        "😀",
        "x\n\nx",
        "正文",
        "",
        "```",
        "> 引用",
    ];
    let original = d.text.clone();
    let mut seed = 773usize;
    for _ in 0..350 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let row = seed % d.text.len_lines();
        let end = (row + (seed >> 12) % 2).min(d.text.len_lines() - 1);
        d.replace(
            d.base(row)..d.base(end) + d.raw(end).len(),
            edits[(seed >> 16) % edits.len()],
        );
        consistent(&d)
    }
    let edited = d.text.clone();
    let edits = d.version;
    for _ in 0..edits {
        d.history(false);
        consistent(&d);
    }
    assert_eq!(d.text, original);
    for _ in 0..edits {
        d.history(true);
        consistent(&d);
    }
    assert_eq!(d.text, edited);
}

#[test]
fn empty_fences_keep_following_heading_and_original_bytes() {
    let raw = "~~~rust\r\n~~~\r\n# 正文";
    let mut d = doc(raw);
    assert_eq!(d.index.headings[0].2, "正文");
    assert_eq!(d.cells(1)[0].text, "");
    assert_eq!(d.text.to_string(), raw);
    assert_eq!(d.selection.head, d.base(1));
    d.replace(d.selection.range(), "let 甲");
    assert_eq!(d.raw(1), "let 甲");
    assert_eq!(d.row(), 1);
    assert_eq!(d.text.to_string(), "~~~rust\r\nlet 甲\r\n~~~\r\n# 正文");
    consistent(&d);
    d.history(false);
    assert_eq!(d.text.to_string(), raw);
    d.source_mode = true;
    d.replace(d.base(1)..d.base(1) + 3, "x");
    consistent(&d);
    assert!(d.index.headings.is_empty());
}

#[test]
fn delete_column_keeps_a_bare_table_editable() {
    let raw = "左 | 右\n---|---\n甲 | 乙\n下文";
    for name in ['甲', '乙'] {
        let mut d = doc(raw);
        d.navigate(raw.find(name).unwrap(), false);
        d.edit_table(TableAction::RemoveCol);
        assert!(d.kind(2).table());
        assert_eq!(d.cells(2).len(), 1);
        assert_eq!(d.cells(2)[0].text, if name == '甲' { "乙" } else { "甲" });
        consistent(&d);
        d.history(false);
        assert_eq!(d.text.to_string(), raw);
    }
}

#[test]
fn local_history_updates_heading_and_keeps_selection() {
    let mut d = doc("# 标题\n\n正文\n## 尾部");
    let start = d.base(0) + 2;
    d.selection = Selection {
        anchor: start + "标题".len(),
        head: start,
    };
    let selection = d.selection;
    assert_eq!(d.replace(selection.range(), "**新**标题"), Some(0));
    assert_eq!(d.index.headings[0].2, "新标题");
    assert_eq!(d.history(false), Some(0));
    assert_eq!(d.selection, selection);
    assert_eq!(d.index.headings[0].2, "标题");
    assert_eq!(d.history(true), Some(0));
    consistent(&d);
}

#[test]
fn multi_line_composition_undo_and_redo_restore_block_boundaries() {
    let raw = "# 根\n正文\n## 末尾\n";
    let mut d = doc(raw);
    let pos = d.base(1);
    d.replace(pos..pos, "ni");
    d.marked = Some(pos..pos + 2);
    d.replace(pos..pos + 2, "新\n- ");
    d.marked = Some(pos..pos + "新\n- ".len());
    d.replace(pos..pos + "新\n- ".len(), "## 新\n");
    consistent(&d);
    assert_eq!(d.history(false), None);
    assert_eq!(d.text, raw);
    consistent(&d);
    assert_eq!(d.history(true), None);
    assert_eq!(d.text, "# 根\n## 新\n正文\n## 末尾\n");
    consistent(&d);
}

#[test]
fn streaming_index_keeps_lookahead_at_chunk_and_block_edges() {
    let raw = format!(
        "{}\r\n|标题|值|\r\n|---|---|\r\n|甲|乙|\r\n# 后文\r\n~~~ts\n{}\n~~~\n## 结尾\n",
        "💡".repeat(600),
        "let x = 1;".repeat(400)
    );
    let mut d = doc(&raw);
    assert_eq!(
        d.index.headings,
        [(4, 1, "后文".into()), (8, 2, "结尾".into())]
    );
    assert!(d.kind(3).table());
    assert_eq!(d.index.rows.len(), d.text.len_lines());
    let at = d.base(2);
    d.replace(at..at + 1, "x");
    consistent(&d);
    d.history(false);
    consistent(&d);
    assert_eq!(d.text, raw.as_str());
}

#[test]
fn nested_quote_list_preserves_prefix_and_steps_out_one_level() {
    let raw = "> > 9) [X] **完成**\r\n后文";
    let mut d = doc(raw);
    let end = d.cells(0)[0].source("完成".len());
    d.navigate(end, false);
    d.newline();
    assert_eq!(d.text, "> > 9) [X] **完成**\r\n> > 10) [ ] \r\n后文");
    d.newline();
    assert_eq!(d.raw(1), "> > ");
    d.newline();
    assert_eq!(d.raw(1), "> ");
    d.erase(false);
    assert_eq!(d.raw(1), "");
    for _ in 0..4 {
        d.history(false);
        consistent(&d);
    }
    assert_eq!(d.text, raw);
    d.indent_list(false);
    assert_eq!(d.raw(0), "> >   9) [X] **完成**");
    d.toggle_task(0);
    assert_eq!(d.raw(0), "> >   9) [ ] **完成**");
    d.navigate(d.cells(0)[0].range.start, false);
    d.erase(false);
    assert_eq!(d.raw(0), "> > 9) [ ] **完成**");
    d.erase(false);
    assert_eq!(d.raw(0), "> > **完成**");
    consistent(&d);
}

#[test]
fn quote_enter_and_toggle_keep_text_and_nested_list_markers() {
    let mut d = doc(">>例子\n- 下一项");
    assert_eq!(d.cells(0)[0].text, "例子");
    d.navigate(d.raw(0).len(), false);
    d.newline();
    assert_eq!(d.raw(1), ">>");
    d.newline();
    assert_eq!(d.raw(1), ">");
    d.navigate(d.base(2) + 2, false);
    d.format_rows(Block::Quote);
    assert_eq!(d.raw(2), "> - 下一项");
    d.format_rows(Block::Quote);
    assert_eq!(d.raw(2), "- 下一项");
    consistent(&d);
}

#[test]
fn multiline_mark_toggle_preserves_lists_quotes_blank_lines_and_direction() {
    let raw = "## 开头  \r\n\r\n> 引用\n  - [x] 事项\n末行";
    for mark in ["**", "*", "~~", "`"] {
        let mut d = doc(raw);
        d.selection = Selection {
            anchor: d.base(4),
            head: 3,
        };
        d.inline(mark);
        assert_eq!(d.raw(0), format!("## {mark}开头{mark}  "));
        assert_eq!(d.raw(2), format!("> {mark}引用{mark}"));
        assert_eq!(d.raw(3), format!("  - [x] {mark}事项{mark}"));
        assert_eq!(d.raw(4), "末行");
        assert!(d.selection.head < d.selection.anchor);
        consistent(&d);
        d.inline(mark);
        assert_eq!(d.text, raw);
        d.history(false);
        d.history(false);
        assert_eq!(d.text, raw);
        assert_eq!(d.selection.anchor, d.base(4));
    }
}

#[test]
fn multiline_mark_ignores_fenced_code_and_tables() {
    let mut d = doc("前🌟段\n```js\nconst a = 1\n```\n|列|\n|---|\n|值|\n段后");
    d.selection = Selection {
        anchor: "前".len(),
        head: d.base(7) + "段".len(),
    };
    d.inline("**");
    assert_eq!(
        d.text,
        "前**🌟段**\n```js\nconst a = 1\n```\n|列|\n|---|\n|值|\n**段**后"
    );
    consistent(&d);
    d.history(false);
    consistent(&d);
}

#[test]
fn nested_emphasis_and_replacing_a_link_url_preserve_formatting() {
    let mut d = doc("**粗 __内__ 尾**");
    assert!(d.cells(0)[0].spans.iter().all(|s| s.face.bold));
    let raw = "前 [链接](<https://old.test> \"标题\")";
    d = doc(raw);
    let start = "前 [".len();
    d.selection = Selection {
        anchor: start + "链接".len(),
        head: start,
    };
    d.paste_text("https://new.test/a", false);
    assert_eq!(d.text, "前 [链接](<https://new.test/a> \"标题\")");
    assert_eq!(d.copy(), "链接");
    d.history(false);
    assert_eq!(d.text, raw);
    let mut d = doc("**中文**");
    d.navigate(d.cells(0)[0].source("中文".len()), false);
    d.newline();
    assert_eq!(d.text, "**中文**\n");
}

#[test]
fn backspace_respects_cluster_and_cell_boundaries() {
    let raw = "|名字|内容|\n|---|---|\n|一|**甲👩‍💻乙**|";
    let mut d = doc(raw);
    let start = raw.find('甲').unwrap();
    d.navigate(start, false);
    d.erase(false);
    assert_eq!(d.text, raw);
    d.navigate(raw.find('乙').unwrap(), false);
    d.erase(false);
    assert_eq!(d.raw(2), "|一|**甲乙**|");
    d.history(false);
    assert_eq!(d.text, raw);
    d.navigate(start + "甲".len(), false);
    d.erase(true);
    assert_eq!(d.raw(2), "|一|**甲乙**|");
}

#[test]
fn toolbar_formats_preserve_selection_and_block_structure() {
    let mut d = doc("前 世界 后");
    d.selection = Selection {
        anchor: 10,
        head: 4,
    };
    d.inline("<u>");
    assert_eq!(d.raw(0), "前 <u>世界</u> 后");
    assert_eq!(d.copy(), "世界");
    assert!(d.cells(0)[0].spans.iter().any(|s| s.face.underline));
    d.inline("<u>");
    assert_eq!(d.raw(0), "前 世界 后");
    assert!(d.selection.anchor > d.selection.head);
    let mut d = doc("# **Hello**\r\n- <u>世界</u> 和 [链接](https://example.org)\r\n");
    let original = d.text.clone();
    d.selection = Selection {
        anchor: 4,
        head: d.base(2),
    };
    d.clear_formatting();
    assert_eq!(d.text.to_string(), "# Hello\r\n- 世界 和 链接\r\n");
    consistent(&d);
    d.history(false);
    assert_eq!(d.text, original);
    let mut d = doc("第一行\n第二行");
    d.selection = Selection {
        anchor: 0,
        head: d.text.len_bytes(),
    };
    d.inline("<u>");
    assert_eq!(d.text.to_string(), "<u>第一行</u>\n<u>第二行</u>");
    d.inline("<u>");
    assert_eq!(d.text.to_string(), "第一行\n第二行");
}

#[test]
fn link_dialog_preserves_titles_and_plain_copy_strips_markup_in_source() {
    let mut d = doc("**Hello** [world](https://old.test \"title\")");
    d.selection = Selection {
        anchor: 11,
        head: 16,
    };
    d.set_link("https://new.test/a");
    assert_eq!(d.raw(0), "**Hello** [world](https://new.test/a \"title\")");
    assert_eq!(d.copy(), "world");
    d.source_mode = true;
    d.selection = Selection {
        anchor: 0,
        head: d.text.len_bytes(),
    };
    assert_eq!(d.copy_plain(), "Hello world");
    assert_eq!(d.copy(), d.raw(0));
}

#[test]
fn caret_leaves_closed_marks_without_changing_selections_or_source() {
    for (prefix, suffix) in [
        ("`", "`"),
        ("``", "``"),
        ("**", "**"),
        ("_", "_"),
        ("~~", "~~"),
        ("<u>", "</u>"),
        ("**`", "`**"),
        ("[", "](https://example.org)"),
    ] {
        let raw = format!("{prefix}词{suffix}。");
        let mut d = doc(&raw);
        let end = prefix.len() + "词".len();
        d.navigate(prefix.len(), false);
        d.navigate(end, true);
        d.finish_caret();
        assert_eq!(d.copy(), "词");
        d.navigate(end, false);
        d.finish_caret();
        d.paste_text(" a", true);
        if suffix.starts_with('`') {
            assert_eq!(d.raw(0), format!("{prefix}词 a{suffix}。"));
        } else {
            assert_eq!(d.raw(0), format!("{prefix}词{suffix} a。"));
        }
        d.source_mode = true;
        d.navigate(end, false);
        d.finish_caret();
        assert_eq!(d.selection.head, end);
    }
}

#[test]
fn caret_outside_inline_code_does_not_inherit_format() {
    for (prefix, suffix) in [("`", "`"), ("``", "``"), ("**`", "`**")] {
        let raw = format!("{prefix}词{suffix}。");
        let mut d = doc(&raw);
        let after = prefix.len() + "词".len() + suffix.len();
        d.navigate(after, false);
        d.finish_caret();
        d.paste_text(" a", true);
        assert_eq!(d.raw(0), format!("{prefix}词{suffix} a。"));
    }
}

#[test]
fn neighbor_steps_inside_then_outside_inline_code() {
    let mut d = doc("`abc`");
    d.navigate(4, false);
    d.finish_caret();
    assert_eq!(d.selection.head, 4);
    assert_eq!(d.neighbor(true), 5);
    d.navigate(5, false);
    assert_eq!(d.neighbor(false), 4);
}

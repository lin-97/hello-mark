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

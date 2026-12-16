#![cfg_attr(
    all(windows, not(debug_assertions), not(feature = "verify")),
    windows_subsystem = "windows"
)]

extern crate gpui_kit as gpui;
mod document;
mod editing;
#[cfg(test)]
mod editing_tests;
mod file_actions;
mod files;
mod heights;
mod highlight;
mod input;
mod layout;
mod markdown;
mod migration;
mod navigation;
mod output;
mod paper;
mod pictures;
#[cfg(target_os = "macos")]
mod print_macos;
mod search;
mod settings;
mod storage;
mod table;
mod text_menu;
mod ui;
mod updates;
#[cfg(feature = "verify")]
mod verify;
mod watch;
mod workspace;
use workspace::{Finder, Preferences, Workspace};

use document::{Document, Selection};
use editing::Block;
use gpui::*;
use highlight::Syntax;
use layout::Page;
use markdown::Kind;
use std::{path::PathBuf, time::Duration};
use unicode_segmentation::UnicodeSegmentation;

gpui::assets::icon_assets!(
    Icons,
    [
        FileText,
        FolderOpen,
        Plus,
        Maximize,
        Minimize,
        Monitor,
        Sun,
        Moon,
        Save,
        Settings2,
        Check,
        CircleArrowUp,
        ArrowLeft,
        ArrowRight,
        ChevronDown,
        ChevronRight,
        Clock,
        CodeXml,
        Ellipsis,
        Folder,
        PanelLeft,
        PanelRight,
        Search,
        SearchCode,
        Settings,
        Star,
        Zap,
        X,
        Bold,
        Italic,
        Underline,
        Strikethrough,
        Link,
        RemoveFormatting,
        Scissors,
        Clipboard,
        ClipboardPaste,
        ClipboardType,
        SquareDashed,
        SquareDashedBottomCode,
        Quote,
        List,
        ListOrdered,
        ListTodo,
        Table,
        Copy
    ]
);
#[derive(Clone)]
enum Popup {
    File(Point<Pixels>, PathBuf, bool),
    Language(usize, Bounds<Pixels>),
    Theme,
    Settings(settings::Tab),
    More,
    Brand,
    Context(Point<Pixels>),
    Selection(Point<Pixels>),
}

#[derive(Clone, Copy, Default, PartialEq, serde::Serialize, serde::Deserialize)]
enum Theme {
    #[default]
    #[serde(alias = "system")]
    System,
    #[serde(alias = "light")]
    Light,
    #[serde(alias = "dark")]
    Dark,
}

#[derive(Clone, Copy, PartialEq)]
enum Drag {
    Text,
    Sidebar(f32),
    Scrollbar(f32),
}

struct Editor {
    focus: FocusHandle,
    docs: Vec<Document>,
    drafts: Option<PathBuf>,
    draft_pending: bool,
    opening: Option<Task<()>>,
    monitor: watch::Monitor,
    #[cfg(not(target_os = "macos"))]
    print_preview: Option<tempfile::TempPath>,
    active: usize,
    untitled: usize,
    page: Page,
    syntax: Syntax,
    drag: Option<Drag>,
    zen: bool,
    prefs: Preferences,
    updates: updates::Updates,
    workspace: Workspace,
    finder: Option<Finder>,
    logo: std::sync::Arc<Image>,
    popup: Option<Popup>,
    outline: UniformListScrollHandle,
    outline_view: Option<Entity<ui::OutlineView>>,
    code_copied: u32,
    code_copied_task: Option<Task<()>>,
}

// Keep menu actions and keyboard handling on the same editing path.
macro_rules! commands {
    ($($action:ident => $key:literal),+ $(,)?) => {
        gpui::actions!(hellomark, [$($action),+]);
        #[derive(Clone,Copy,PartialEq)]
        enum Command { $($action),+ }
        fn bindings(cx:&mut App) {
            let editor = std::rc::Rc::new(KeyBindingContextPredicate::parse("Editor").unwrap());
            let keys = [$(KeyBinding::load(
                $key, Box::new($action), Some(editor.clone()), false, None, cx
            ).expect("valid editor binding")),+];
            cx.bind_keys(keys);
        }
        impl Editor {
            fn root(&self,cx:&mut Context<Self>)->Div {
                div().key_context("Editor").track_focus(&self.focus)
                $(.on_action(cx.listener(|this,_:&$action,w,cx| this.command(Command::$action,w,cx))))+
            }
        }
    };
}

commands! {
    OpenSettings=>"secondary-,", ToggleFullscreen=>"f11",
    NewFile=>"secondary-n", OpenFile=>"secondary-o", SaveFile=>"secondary-s", SaveAs=>"secondary-shift-s", CloseFile=>"secondary-w", QuitApp=>"secondary-q",
    PrintFile=>"secondary-p", ExportPdf=>"secondary-shift-p", ExportHtml=>"secondary-shift-e",
    UndoEdit=>"secondary-z", RedoEdit=>"secondary-shift-z", CopyText=>"secondary-c", CutText=>"secondary-x", PasteText=>"secondary-v", AllText=>"secondary-a",
    GoLeft=>"left",GoRight=>"right",GoUp=>"up",GoDown=>"down",
    ExtendLeft=>"shift-left",ExtendRight=>"shift-right",ExtendUp=>"shift-up",ExtendDown=>"shift-down",
    ToStart=>"secondary-left",ToEnd=>"secondary-right",DocStart=>"secondary-up",DocEnd=>"secondary-down",
    ExtendStart=>"secondary-shift-left",ExtendEnd=>"secondary-shift-right",
    EraseLeft=>"backspace",EraseRight=>"delete",Newline=>"enter",NextCell=>"tab",PrevCell=>"shift-tab",
    ToggleFocus=>"secondary-shift-enter", EscapeMenu=>"escape", ToggleSource=>"secondary-/",ToggleTheme=>"secondary-shift-t",
    UnderlineText=>"secondary-u", EditLink=>"secondary-alt-k", ClearFormat=>"secondary-alt-0", CopyPlain=>"secondary-shift-c",
    BoldText=>"secondary-b",ItalicText=>"secondary-i",InsertTable=>"secondary-alt-t",InsertCode=>"secondary-alt-c",AfterBlock=>"secondary-enter",
    Quick=>"secondary-k", Recents=>"secondary-alt-o", Favorites=>"secondary-alt-s", ToggleStar=>"secondary-d", Find=>"secondary-f",
    Headings=>"secondary-shift-k", SearchFolder=>"secondary-shift-f",OpenFolder=>"secondary-shift-o",
    Paragraph=>"secondary-0",Heading1=>"secondary-1",Heading2=>"secondary-2",Heading3=>"secondary-3",Heading4=>"secondary-4",Heading5=>"secondary-5",Heading6=>"secondary-6",
    UnorderedList=>"secondary-shift-8",OrderedList=>"secondary-shift-7",TaskList=>"secondary-shift-9",QuoteBlock=>"secondary-shift-.",
    InlineCode=>"secondary-e",StrikeText=>"secondary-shift-x",PastePlain=>"secondary-shift-v",ToggleTask=>"secondary-alt-enter",
    BackDoc=>"secondary-[",ForwardDoc=>"secondary-]",ToggleSidebar=>"secondary-shift-l",ToggleOutline=>"secondary-shift-r"
}

fn menus(cx: &mut App) {
    cx.set_menus([
        Menu::new("HelloMark").items([
            MenuItem::action("设置…", OpenSettings),
            MenuItem::separator(),
            MenuItem::action("退出 HelloMark", QuitApp),
        ]),
        Menu::new("文件").items([
            MenuItem::action("新建", NewFile),
            MenuItem::action("打开文件…", OpenFile),
            MenuItem::action("打开文件夹…", OpenFolder),
            MenuItem::action("快速打开", Quick),
            MenuItem::action("最近打开", Recents),
            MenuItem::action("收藏", Favorites),
            MenuItem::action("保存", SaveFile),
            MenuItem::action("另存为…", SaveAs),
            MenuItem::separator(),
            MenuItem::action("导出 HTML…", ExportHtml),
            MenuItem::action("导出 PDF…", ExportPdf),
            MenuItem::action("打印…", PrintFile),
            MenuItem::separator(),
            MenuItem::action("关闭文档", CloseFile),
        ]),
        Menu::new("编辑").items([
            MenuItem::action("撤销", UndoEdit),
            MenuItem::action("重做", RedoEdit),
            MenuItem::separator(),
            MenuItem::action("剪切", CutText),
            MenuItem::action("复制", CopyText),
            MenuItem::action("复制为纯文本", CopyPlain),
            MenuItem::action("粘贴", PasteText),
            MenuItem::action("粘贴纯文本", PastePlain),
            MenuItem::action("全选", AllText),
            MenuItem::separator(),
            MenuItem::action("查找", Find),
            MenuItem::action("定位标题", Headings),
            MenuItem::action("全文搜索", SearchFolder),
        ]),
        Menu::new("格式").items([
            MenuItem::action("加粗", BoldText),
            MenuItem::action("斜体", ItalicText),
            MenuItem::action("下划线", UnderlineText),
            MenuItem::action("删除线", StrikeText),
            MenuItem::action("行内代码", InlineCode),
            MenuItem::action("链接…", EditLink),
            MenuItem::action("清除格式", ClearFormat),
            MenuItem::separator(),
            MenuItem::action("正文", Paragraph),
            MenuItem::action("标题 1", Heading1),
            MenuItem::action("标题 2", Heading2),
            MenuItem::action("标题 3", Heading3),
            MenuItem::action("标题 4", Heading4),
            MenuItem::action("标题 5", Heading5),
            MenuItem::action("标题 6", Heading6),
            MenuItem::action("引用", QuoteBlock),
            MenuItem::action("无序列表", UnorderedList),
            MenuItem::action("有序列表", OrderedList),
            MenuItem::action("任务列表", TaskList),
            MenuItem::action("切换任务状态", ToggleTask),
            MenuItem::separator(),
            MenuItem::action("插入表格", InsertTable),
            MenuItem::action("插入代码块", InsertCode),
            MenuItem::action("在块后换行", AfterBlock),
        ]),
        Menu::new("视图").items([
            MenuItem::action("专注模式", ToggleFocus),
            MenuItem::action("切换全屏", ToggleFullscreen),
            MenuItem::action("显示或隐藏文件栏", ToggleSidebar),
            MenuItem::action("显示或隐藏大纲", ToggleOutline),
            MenuItem::action("Markdown 源码", ToggleSource),
            MenuItem::action("切换主题", ToggleTheme),
        ]),
    ]);
}

impl Editor {
    fn new(cx: &mut Context<Self>) -> Self {
        let drafts = storage::draft_dir();
        let mut docs = drafts.as_deref().map(storage::restore).unwrap_or_default();
        if docs.is_empty() {
            docs.push(Document::new("未命名".into(), None, ""));
        }
        let untitled = docs
            .iter()
            .filter_map(|d| d.name.strip_prefix("未命名 ")?.parse::<usize>().ok())
            .max()
            .unwrap_or(1);
        Self {
            focus: cx.focus_handle(),
            docs,
            drafts,
            draft_pending: false,
            opening: None,
            monitor: watch::Monitor::default(),
            #[cfg(not(target_os = "macos"))]
            print_preview: None,
            active: 0,
            untitled,
            page: Page::default(),
            syntax: Syntax::interactive(),
            drag: None,
            zen: false,
            prefs: Preferences::load(),
            updates: updates::Updates::default(),
            workspace: Workspace {
                history: vec![0],
                ..Default::default()
            },
            finder: None,
            logo: std::sync::Arc::new(Image::from_bytes(
                ImageFormat::Png,
                include_bytes!("../assets/mark.png").to_vec(),
            )),
            popup: None,
            outline: UniformListScrollHandle::new(),
            outline_view: None,
            code_copied: 0,
            code_copied_task: None,
        }
    }
    fn doc(&self) -> &Document {
        &self.docs[self.active]
    }
    fn switch(&mut self, index: usize) {
        self.opening = None;
        self.active = index;
        self.page = Page::default();
        self.outline = UniformListScrollHandle::new();
        if let Some((row, _)) = self.doc().scroll_anchor {
            let section = self.doc().index.headings.partition_point(|h| h.0 <= row);
            if section > 0 {
                self.outline
                    .scroll_to_item(section - 1, ScrollStrategy::Center);
            }
        }
        self.drag = None;
        self.popup = None;
    }
    fn open_document(&mut self, doc: Document) {
        if self.docs.len() == 1
            && self.doc().path.is_none()
            && !self.doc().dirty()
            && self.doc().text.len_bytes() == 0
        {
            self.docs[0] = doc;
            self.switch(0);
        } else {
            self.docs.push(doc)
        }
        self.visit(self.docs.len() - 1);
    }

    fn pick_files(&self, window: &Window, cx: &mut Context<Self>) {
        let result = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: true,
            prompt: Some("打开".into()),
        });
        cx.spawn_in(window, async move |view, cx| {
            let Ok(Ok(Some(paths))) = result.await else {
                return;
            };
            let _ = view.update_in(cx, |editor, w, cx| {
                editor.open_files(paths, None, w, cx);
            });
        })
        .detach();
    }

    fn finish_close(&mut self, all: bool, w: &Window, cx: &mut Context<Self>) {
        if all || self.docs.len() == 1 {
            cx.quit();
            return;
        }
        self.docs.remove(self.active);
        let next = self.workspace.remove_tab(self.active, self.docs.len());
        self.switch(next);
        self.watch_files(w, cx);
        cx.notify();
    }
    fn jump(&mut self, row: usize) {
        let d = &mut self.docs[self.active];
        let offset = d.cells(row).first().map_or(0, |c| c.source(0));
        d.navigate(d.base(row) + offset, false);
        self.page.jump = Some(row);
        self.popup = None;
    }
    fn move_cursor(&mut self, action: Command) {
        use Command::*;
        let d = &mut self.docs[self.active];
        let row = d.row();
        let pos = d.selection.head;
        let extend = matches!(
            action,
            ExtendLeft | ExtendRight | ExtendDown | ExtendUp | ExtendStart | ExtendEnd
        );
        let new = match action {
            GoLeft | GoRight | ExtendLeft | ExtendRight => {
                let right = matches!(action, GoRight | ExtendRight);
                if !extend && !d.selection.range().is_empty() {
                    if right {
                        d.selection.range().end
                    } else {
                        d.selection.range().start
                    }
                } else {
                    d.neighbor(right)
                }
            }
            ToStart | ExtendStart | ToEnd | ExtendEnd => {
                let cells = d.cells(row);
                let Some(c) = cells.get(Document::cell_at(&cells, pos - d.base(row))) else {
                    return;
                };
                d.base(row)
                    + c.source(if matches!(action, ToStart | ExtendStart) {
                        0
                    } else {
                        c.text.len()
                    })
            }
            DocStart | DocEnd => {
                let start = action == DocStart;
                let n = d.index.rows.len();
                let row = (0..n)
                    .map(|i| if start { i } else { n - 1 - i })
                    .find(|i| d.kind(*i) != &Kind::Hidden)
                    .unwrap_or(0);
                let cells = d.cells(row);
                let cell = if start { cells.first() } else { cells.last() };
                d.base(row) + cell.map_or(0, |c| c.source(if start { 0 } else { c.text.len() }))
            }
            _ => {
                let down = matches!(action, GoDown | ExtendDown);
                let Some(c) = self.page.cursor(d, pos) else {
                    return;
                };
                let mut p = c.center();
                let step = if down { px(6.) } else { px(-6.) };
                let mut hit = pos;
                for _ in 0..12 {
                    p.y += step;
                    if let Some(i) = self.page.hit(d, p) {
                        hit = i;
                        if let Some(other) = self.page.cursor(d, i)
                            && other.top() != c.top()
                        {
                            break;
                        }
                    }
                }
                hit
            }
        };
        d.navigate(new, extend);
        if !extend {
            d.finish_caret();
        }
        self.page.reveal = true;
    }

    fn command(&mut self, action: Command, window: &mut Window, cx: &mut Context<Self>) {
        use Command::*;
        if self.settings_open() && !matches!(action, EscapeMenu | QuitApp) {
            return;
        }
        if action == OpenSettings {
            self.finder = None;
            self.drag = None;
            self.popup = Some(Popup::Settings(settings::Tab::Typography));
            cx.notify();
            return;
        }
        if self.finder.is_some() {
            if matches!(
                action,
                QuitApp
                    | CloseFile
                    | Find
                    | Quick
                    | Headings
                    | Favorites
                    | Recents
                    | SearchFolder
                    | OpenFile
                    | SaveFile
                    | SaveAs
                    | PrintFile
                    | ExportPdf
                    | ExportHtml
                    | OpenFolder
            ) {
                self.finder = None;
            } else {
                self.finder_command(action, window, cx);
                return;
            }
        }
        if action == EscapeMenu && self.popup.take().is_some() {
            cx.notify();
            return;
        }
        self.popup = None;
        let d = &mut self.docs[self.active];
        let row = d.row();
        let range = d.selection.range();
        match action {
            QuitApp | CloseFile => {
                self.close(action == QuitApp, window, cx);
                return;
            }
            NewFile => {
                self.untitled += 1;
                self.docs
                    .push(Document::new(format!("未命名 {}", self.untitled), None, ""));
                self.visit(self.docs.len() - 1);
            }
            OpenFile => self.pick_files(window, cx),
            PrintFile | ExportHtml | ExportPdf => self.output(action, window, cx),
            SaveFile | SaveAs => {
                self.save_file(self.doc().id, action == SaveAs, None, window, cx);
                return;
            }
            Quick | Find | Recents | Favorites | Headings => self.show_finder(action, window, cx),
            SearchFolder => {
                if self.workspace.folder.is_some() {
                    self.show_finder(action, window, cx)
                } else {
                    self.choose_folder(action, window, cx)
                }
            }
            OpenFolder => self.choose_folder(action, window, cx),
            ToggleStar => {
                if let Some(path) = d.path.clone() {
                    self.prefs.toggle_star(path);
                } else {
                    self.save_file(self.doc().id, false, None, window, cx);
                    return;
                }
            }
            BackDoc | ForwardDoc => {
                let ws = &mut self.workspace;
                if action == BackDoc {
                    ws.position = ws.position.saturating_sub(1)
                } else {
                    ws.position = (ws.position + 1).min(ws.history.len() - 1)
                }
                let i = ws.history[ws.position];
                if i != self.active {
                    self.switch(i);
                }
            }
            ToggleSidebar | ToggleOutline => {
                let visible = if action == ToggleSidebar {
                    &mut self.prefs.sidebar
                } else {
                    &mut self.prefs.show_outline
                };
                *visible = !*visible;
                self.prefs.save();
            }
            ToggleFullscreen => window.toggle_fullscreen(),
            ToggleFocus => self.zen = !self.zen,
            EscapeMenu => self.zen = false,
            ToggleTheme => {
                self.prefs.theme = match self.prefs.theme {
                    Theme::System => Theme::Light,
                    Theme::Light => Theme::Dark,
                    Theme::Dark => Theme::System,
                };
                self.prefs.save();
            }
            ToggleSource => {
                d.source_mode = !d.source_mode;
                if range.is_empty() && d.kind(row) == &Kind::Hidden {
                    let n = if row + 1 < d.index.rows.len() {
                        row + 1
                    } else {
                        row.saturating_sub(1)
                    };
                    d.navigate(d.base(n), false);
                }
                self.page.invalidate(None);
            }
            AllText => {
                d.selection = Selection {
                    anchor: 0,
                    head: d.text.len_bytes(),
                }
            }
            CopyText | CutText | CopyPlain => {
                if !range.is_empty() {
                    cx.write_to_clipboard(ClipboardItem::new_string(if action == CopyPlain {
                        d.copy_plain()
                    } else {
                        d.copy()
                    }));
                    if action == CutText {
                        self.page.invalidate(d.replace(range, ""))
                    }
                }
            }
            PasteText | PastePlain => {
                if let Some(item) = cx.read_from_clipboard() {
                    self.paste_item(item, action == PastePlain, window, cx);
                }
                return;
            }
            UndoEdit | RedoEdit => self.page.invalidate(d.history(action == RedoEdit)),
            EraseLeft | EraseRight => self.page.invalidate(d.erase(action == EraseRight)),
            InsertTable => self.page.invalidate(d.insert_table()),
            InsertCode => self.page.invalidate(d.insert_code()),
            ToggleTask => self.page.invalidate(d.toggle_task(row)),
            Newline | NextCell | PrevCell if d.kind(row).table() && range.is_empty() => self
                .page
                .invalidate(d.table_move(action == PrevCell, action == Newline)),
            NextCell | PrevCell if matches!(d.kind(row), Kind::List(_)) => {
                self.page.invalidate(d.indent_list(action == PrevCell))
            }
            Newline => self.page.invalidate(d.newline()),
            AfterBlock => {
                let mut end = row;
                if let Kind::Code { fence, .. } = d.kind(row) {
                    while end + 1 < d.index.rows.len()
                        && matches!(d.kind(end+1),Kind::Code{fence:f,..} if f==fence)
                    {
                        end += 1
                    }
                    if end + 1 < d.index.rows.len() && d.kind(end + 1) == &Kind::Hidden {
                        end += 1
                    }
                } else if d.kind(row).table() {
                    if matches!(d.kind(row), Kind::Table { header: true, .. }) {
                        end += 1
                    }
                    while end + 1 < d.index.rows.len() && d.kind(end + 1).table() {
                        end += 1
                    }
                }
                let at = d.base(end) + d.raw(end).len();
                self.page.invalidate(d.replace(at..at, d.eol(end)))
            }
            NextCell => self.page.invalidate(d.replace(range, "    ")),
            PrevCell => {}
            EditLink => {
                if d.can_link() {
                    self.show_finder(EditLink, window, cx);
                }
            }
            ClearFormat => self.page.invalidate(d.clear_formatting()),
            BoldText | ItalicText | UnderlineText | InlineCode | StrikeText => {
                let mark = match action {
                    BoldText => "**",
                    ItalicText => "*",
                    UnderlineText => "<u>",
                    InlineCode => "`",
                    _ => "~~",
                };
                self.page.invalidate(d.inline(mark))
            }
            Paragraph | Heading1 | Heading2 | Heading3 | Heading4 | Heading5 | Heading6
            | UnorderedList | OrderedList | TaskList | QuoteBlock => {
                let style = match action {
                    Paragraph => Block::Paragraph,
                    UnorderedList => Block::Unordered,
                    OrderedList => Block::Ordered,
                    TaskList => Block::Task,
                    QuoteBlock => Block::Quote,
                    Heading1 => Block::Heading(1),
                    Heading2 => Block::Heading(2),
                    Heading3 => Block::Heading(3),
                    Heading4 => Block::Heading(4),
                    Heading5 => Block::Heading(5),
                    Heading6 => Block::Heading(6),
                    _ => unreachable!(),
                };
                self.page.invalidate(d.format_rows(style))
            }
            _ => self.move_cursor(action),
        }
        window.focus(&self.focus, cx);
        self.changed(window, cx);
        if matches!(
            action,
            ExtendLeft | ExtendRight | ExtendUp | ExtendDown | ExtendStart | ExtendEnd
        ) {
            self.selection_toolbar();
        }
        #[cfg(target_os = "macos")]
        if matches!(action, EraseLeft | EraseRight | Newline) {
            input::begin_input_frame(window);
        }
    }

    fn outline_visible(&self) -> bool {
        !self.zen && self.prefs.show_outline && !self.doc().index.headings.is_empty()
    }

    fn follow_heading(&mut self, before: usize) {
        let d = &self.docs[self.active];
        let current = self.page.current(d);
        let headings = &d.index.headings;
        let selected = headings.partition_point(|h| h.0 <= current);
        if selected > 0 && selected != headings.partition_point(|h| h.0 <= before) {
            self.outline
                .scroll_to_item(selected - 1, ScrollStrategy::Center);
        }
    }

    fn sidebar_width(&self, window: &Window) -> f32 {
        self.prefs.sidebar_width.clamp(
            196.,
            (f32::from(window.viewport_size().width) - 500.).clamp(196., 460.),
        )
    }

    fn mouse_down(&mut self, event: &MouseDownEvent, w: &mut Window, cx: &mut Context<Self>) {
        w.focus(&self.focus, cx);
        if event.button == MouseButton::Right {
            let d = &mut self.docs[self.active];
            if let Some(pos) = self.page.hit(d, event.position) {
                let r = d.selection.range();
                if !(r.start..=r.end).contains(&pos) {
                    d.navigate(pos, false)
                }
                d.finish_caret();
                self.popup = Some(Popup::Context(event.position));
                self.drag = None;
                w.notify_text_selection_changed(&self.focus);
                cx.notify();
            }
            return;
        }
        if let Some(thumb) = self.page.scrollbar(self.doc())
            && event.position.x >= self.page.bounds.right() - px(13.)
        {
            self.popup = None;
            let offset = if (thumb.top()..=thumb.bottom()).contains(&event.position.y) {
                event.position.y - thumb.top()
            } else {
                thumb.size.height / 2.
            };
            self.drag = Some(Drag::Scrollbar(offset.into()));
            let before = self.page.current(&self.docs[self.active]);
            self.page
                .drag_scroll(&mut self.docs[self.active], event.position.y - offset);
            self.follow_heading(before);
            cx.notify();
            return;
        }
        if let Some((bounds, range)) = &self.page.copy_code
            && bounds.contains(&event.position)
        {
            let code = self.doc().text.byte_slice(range.clone()).to_string();
            cx.write_to_clipboard(ClipboardItem::new_string(code));
            self.popup = None;
            self.page.code_copied = true;
            self.code_copied = self.code_copied.wrapping_add(1);
            let n = self.code_copied;
            self.code_copied_task = Some(cx.spawn_in(w, async move |view, cx| {
                cx.background_executor()
                    .timer(Duration::from_millis(1500))
                    .await;
                let _ = view.update(cx, |editor, cx| {
                    if editor.code_copied == n {
                        editor.page.code_copied = false;
                        cx.notify();
                    }
                });
            }));
            cx.notify();
            return;
        }
        if let Some((bounds, fence)) = self.page.label
            && bounds.contains(&event.position)
        {
            self.popup = Some(Popup::Language(fence, bounds));
            cx.notify();
            return;
        }
        self.popup = None;
        let d = &mut self.docs[self.active];
        if let Some(pos) = self.page.hit(d, event.position) {
            let row = d.text.byte_to_line(pos);
            if let Kind::List(item) = d.kind(row)
                && item.checked.is_some()
                && let Some(bounds) = self.page.task_bounds(d, row)
                && bounds.contains(&event.position)
            {
                self.page.invalidate(d.toggle_task(row));
                self.page.reveal = false;
                self.changed(w, cx);
                return;
            }
            d.navigate(pos, event.modifiers.shift);
            self.drag = Some(Drag::Text);
            if event.click_count >= 2 {
                let row = d.row();
                let base = d.base(row);
                let cells = d.cells(row);
                let cell = &cells[Document::cell_at(&cells, pos - base)];
                let v = cell.visible(pos - base);
                let word = cell
                    .text
                    .split_word_bound_indices()
                    .find(|(i, s)| *i <= v && v < i + s.len());
                let span = if event.click_count == 2
                    && let Some((i, s)) = word
                {
                    i..i + s.len()
                } else {
                    0..cell.text.len()
                };
                d.selection = Selection {
                    anchor: base + cell.source(span.start),
                    head: base + cell.source(span.end),
                };
                self.drag = None;
                self.selection_toolbar();
            }
            w.notify_text_selection_changed(&self.focus);
        }
        cx.notify();
    }
    fn mouse_move(&mut self, event: &MouseMoveEvent, w: &mut Window, cx: &mut Context<Self>) {
        match self.drag {
            Some(Drag::Sidebar(offset)) => {
                self.prefs.sidebar_width = f32::from(event.position.x) - offset;
                self.prefs.sidebar_width = self.sidebar_width(w).round();
                cx.notify();
            }
            Some(Drag::Scrollbar(offset)) => {
                let before = self.page.current(&self.docs[self.active]);
                self.page
                    .drag_scroll(&mut self.docs[self.active], event.position.y - px(offset));
                self.follow_heading(before);
                cx.notify();
            }
            Some(Drag::Text) if self.page.bounds.contains(&event.position) => {
                let d = &mut self.docs[self.active];
                if let Some(pos) = self.page.hit(d, event.position)
                    && pos != d.selection.head
                {
                    d.navigate(pos, true);
                    w.notify_text_selection_changed(&self.focus);
                    cx.notify();
                }
            }
            _ => {}
        }
    }
    fn mouse_up(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        match self.drag.take() {
            Some(Drag::Sidebar(_)) => self.prefs.save(),
            Some(Drag::Text) => {
                self.docs[self.active].finish_caret();
                w.notify_text_selection_changed(&self.focus);
                self.selection_toolbar();
            }
            _ => {}
        }
        cx.notify();
    }
}

fn http_agent(seconds: u64) -> ureq::Agent {
    let tls = ureq::tls::TlsConfig::builder()
        .provider(ureq::tls::TlsProvider::NativeTls)
        .root_certs(ureq::tls::RootCerts::PlatformVerifier)
        .build();
    ureq::Agent::config_builder()
        .tls_config(tls)
        .timeout_global(Some(std::time::Duration::from_secs(seconds)))
        .user_agent(concat!("HelloMark/", env!("CARGO_PKG_VERSION")))
        .build()
        .new_agent()
}

fn main() {
    let paths: Vec<_> = std::env::args_os()
        .skip(1)
        .map(PathBuf::from)
        .filter(|p| p.is_file())
        .collect();
    let application = gpui::application().with_assets(pictures::Assets);
    // Finder delivers open requests before the window is ready and again
    // when a file is opened in an already running instance.
    #[cfg(target_os = "macos")]
    let finder_files = {
        let (send, receive) = async_channel::unbounded();
        application.on_open_urls(move |urls| {
            let paths: Vec<_> = urls
                .into_iter()
                .filter_map(|item| url::Url::parse(&item).ok()?.to_file_path().ok())
                .collect();
            if !paths.is_empty() {
                let _ = send.try_send(paths);
            }
        });
        receive
    };
    application.run(move |cx| {
        gpui::init(cx);
        bindings(cx);
        menus(cx);
        cx.on_window_closed(|cx, _| cx.quit()).detach();
        let width = 1280.;
        #[cfg(feature = "verify")]
        let width = std::env::var("HELLOMARK_WIDTH")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(width);
        let isolated = cfg!(feature = "verify")
            && std::env::var_os("HELLOMARK_FIXTURES").is_some()
            && (matches!(
                std::env::var("HELLOMARK_TIMED").as_deref(),
                Ok("interactions"
                    | "outline"
                    | "navigation"
                    | "tree"
                    | "opening"
                    | "memory"
                    | "external"
                    | "writing")
            ) || std::env::var_os("HELLOMARK_VERIFY_DRAFTS").is_some()
                || std::env::var_os("HELLOMARK_VERIFY_OUTPUT").is_some());
        let height = if cfg!(feature = "verify") && width == 1440. {
            900.
        } else {
            800.
        };
        let viewport = size(px(width), px(height));
        // Keep the requested viewport even on a small CI desktop.
        let bounds = if isolated {
            Bounds::new(Point::default(), viewport)
        } else {
            Bounds::centered(None, viewport, cx)
        };
        cx.open_window(
            WindowOptions {
                focus: !isolated,
                // Windows stores the requested placement until the first ShowWindow.
                // Without it the check runs at CW_USEDEFAULT (752 × 511 on CI).
                show: !isolated || cfg!(windows),
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                window_min_size: Some(size(px(860.), px(500.))),
                titlebar: Some(TitlebarOptions {
                    title: Some("HelloMark".into()),
                    appears_transparent: true,
                    traffic_light_position: Some(point(px(18.), px(17.))),
                }),
                ..Default::default()
            },
            move |w, cx| {
                let view = cx.new(Editor::new);
                view.update(cx, |editor, cx| editor.watch_files(w, cx));
                if !paths.is_empty() {
                    view.update(cx, |editor, cx| editor.open_files(paths, None, w, cx));
                }
                #[cfg(target_os = "macos")]
                {
                    let handle = view.clone();
                    w.spawn(cx, async move |cx| {
                        while let Ok(paths) = finder_files.recv().await {
                            if cx
                                .update(|w, cx| {
                                    handle.update(cx, |editor, cx| {
                                        editor.open_files(paths, None, w, cx)
                                    });
                                    w.activate_window();
                                })
                                .is_err()
                            {
                                break;
                            }
                        }
                    })
                    .detach();
                }
                w.focus(&view.read(cx).focus.clone(), cx);
                let weak = view.downgrade();
                if view.read(cx).prefs.automatic
                    && !(cfg!(feature = "verify")
                        && std::env::var_os("HELLOMARK_FIXTURES").is_some())
                {
                    let handle = view.clone();
                    w.on_next_frame(move |w, cx| {
                        handle.update(cx, |editor, cx| editor.check_updates(false, w, cx));
                    });
                }
                w.on_window_should_close(cx, move |window, cx| {
                    let _ = weak.update(cx, |editor, cx| editor.close(true, window, cx));
                    false
                });
                #[cfg(feature = "verify")]
                if let Some(dir) = std::env::var_os("HELLOMARK_FIXTURES") {
                    let handle = view.clone();
                    let mode = std::env::var("HELLOMARK_TIMED");
                    if matches!(mode.as_deref(), Ok("opening" | "memory")) {
                        verify::opening(
                            PathBuf::from(dir),
                            handle,
                            w,
                            cx,
                            mode.as_deref() == Ok("memory"),
                        );
                    } else if mode.as_deref() == Ok("interactions") {
                        // Hosted desktops may not send frame callbacks to hidden windows.
                        w.spawn(cx, async move |cx| {
                            cx.update(|w, cx| {
                                verify::run(std::path::Path::new(&dir), handle, w, cx)
                            })
                            .unwrap();
                        })
                        .detach();
                    } else if mode.as_deref() == Ok("writing") {
                        verify::writing(handle, w, cx)
                    } else if mode.as_deref() == Ok("external") {
                        verify::external(handle, w, cx)
                    } else if mode.as_deref() == Ok("tree") {
                        verify::tree(handle, w, cx)
                    } else if let Some(root) = std::env::var_os("HELLOMARK_VERIFY_OUTPUT") {
                        verify::output(PathBuf::from(root), handle, w, cx)
                    } else if let Some(root) = std::env::var_os("HELLOMARK_VERIFY_DRAFTS") {
                        if mode.as_deref() == Ok("migration") {
                            verify::migration(PathBuf::from(root), handle, w, cx)
                        } else {
                            verify::files(PathBuf::from(root), handle, w, cx)
                        }
                    } else if mode.as_deref() == Ok("navigation") {
                        verify::navigation(handle, w, cx);
                    } else if isolated {
                        verify::timed(PathBuf::from(dir), handle, w, cx, true);
                    } else {
                        w.on_next_frame(move |w, cx| {
                            if std::env::var_os("HELLOMARK_TIMED").is_some() {
                                verify::timed(PathBuf::from(dir), handle, w, cx, false)
                            } else {
                                verify::run(std::path::Path::new(&dir), handle, w, cx)
                            }
                        });
                    }
                }
                w.observe_window_appearance(|window, _| window.refresh())
                    .detach();
                #[cfg(feature = "verify")]
                if std::env::var_os("HELLOMARK_FIXTURES").is_some() {
                    w.set_window_title("HelloMark 自动测试 · 合成文档");
                }
                if !isolated {
                    w.activate_window();
                }
                view
            },
        )
        .detach_and_log_err(cx);
        if !isolated {
            cx.activate(true);
        }
    });
}

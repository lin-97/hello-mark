use crate::{
    Command, Editor, Theme,
    document::{Document, Selection},
    search,
};
use gpui::*;
use std::{
    collections::HashSet,
    fs,
    path::{Path, PathBuf},
    sync::Arc,
    time::Duration,
};

#[derive(Clone, Copy, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum BodyFont {
    #[default]
    System,
    Serif,
    Mono,
}

impl BodyFont {
    pub fn family(self) -> &'static str {
        match self {
            Self::System => ".SystemUIFont",
            Self::Serif if cfg!(target_os = "macos") => "Songti SC",
            Self::Serif if cfg!(windows) => "SimSun",
            Self::Serif => "Noto Serif CJK SC",
            Self::Mono if cfg!(target_os = "macos") => "Menlo",
            Self::Mono if cfg!(windows) => "Consolas",
            Self::Mono => "monospace",
        }
    }
}

#[derive(Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Typography {
    pub body_font: BodyFont,
    pub size: f32,
    pub leading: f32,
    pub paragraph_gap: f32,
    pub width: f32,
    pub code_size: f32,
    pub code_leading: f32,
    pub line_numbers: bool,
    pub dark_code: bool,
}

impl Typography {
    pub fn code_line(self) -> f32 {
        (self.code_size * self.code_leading).ceil()
    }
}

impl Default for Typography {
    fn default() -> Self {
        Self {
            body_font: BodyFont::System,
            size: 15.,
            leading: 1.6,
            paragraph_gap: 18.,
            width: 760.,
            code_size: 13.,
            code_leading: 1.3,
            line_numbers: true,
            dark_code: false,
        }
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Preferences {
    pub sidebar: bool,
    pub sidebar_width: f32,
    pub show_outline: bool,
    pub typography: Typography,
    pub selection_toolbar: bool,
    pub save_images: bool,
    pub network_images: bool,
    pub automatic: bool,
    pub imported_draft: Option<String>,
    pub theme: Theme,
    pub recent: Vec<PathBuf>,
    pub favorites: Vec<PathBuf>,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            sidebar: true,
            sidebar_width: 234.,
            show_outline: true,
            typography: Typography::default(),
            selection_toolbar: true,
            save_images: true,
            network_images: true,
            automatic: false,
            imported_draft: None,
            theme: Theme::System,
            recent: vec![],
            favorites: vec![],
        }
    }
}

impl Preferences {
    fn path() -> Option<PathBuf> {
        #[cfg(feature = "verify")]
        if std::env::var_os("HELLOMARK_FIXTURES").is_some() {
            return std::env::var_os("HELLOMARK_VERIFY_DRAFTS")
                .map(|dir| PathBuf::from(dir).join("preferences.json"));
        }
        Some(dirs::config_dir()?.join("app.hellomd.desktop/preferences.json"))
    }
    pub fn load() -> Self {
        Self::path()
            .and_then(|p| fs::read(p).ok())
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default()
    }
    pub fn persist(&self) -> std::io::Result<()> {
        let Some(path) = Self::path() else {
            return Ok(());
        };
        let dir = path.parent().unwrap();
        fs::create_dir_all(dir)?;
        let mut tmp = tempfile::NamedTempFile::new_in(dir)?;
        serde_json::to_writer(tmp.as_file_mut(), self)?;
        tmp.persist(path)?;
        Ok(())
    }
    pub fn save(&self) {
        if let Err(e) = self.persist() {
            eprintln!("Cannot save preferences: {e}");
        }
    }
    pub fn toggle_star(&mut self, path: PathBuf) {
        if self.favorites.contains(&path) {
            self.favorites.retain(|p| *p != path)
        } else {
            self.favorites.push(path)
        }
        self.save();
    }

    pub fn visit(&mut self, path: PathBuf) {
        self.recent.retain(|p| p != &path);
        self.recent.insert(0, path);
        self.recent.truncate(30);
        self.save();
    }
}

#[derive(Default)]
pub struct Workspace {
    pub folder: Option<PathBuf>,
    pub paths: Arc<Vec<PathBuf>>,
    pub directories: Vec<PathBuf>,
    pub tree: Vec<(PathBuf, bool, usize)>,
    pub expanded: HashSet<PathBuf>,
    pub history: Vec<usize>,
    pub position: usize,
}

pub fn name(p: &Path) -> String {
    p.file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .to_string()
}

pub fn is_markdown(path: &Path) -> bool {
    path.extension().is_some_and(|e| {
        matches!(
            e.to_string_lossy().to_ascii_lowercase().as_str(),
            "md" | "markdown" | "mdown"
        )
    })
}

fn ignored(part: &str) -> bool {
    part.starts_with('.') || matches!(part, "node_modules" | "target" | "dist")
}

pub fn listed(root: &Path, path: &Path) -> bool {
    path.strip_prefix(root).is_ok_and(|relative| {
        !relative.as_os_str().is_empty()
            && !relative.iter().any(|part| ignored(&part.to_string_lossy()))
    })
}

pub fn scan(root: &Path) -> (Vec<PathBuf>, Vec<PathBuf>) {
    let (mut files, mut dirs) = (Vec::new(), Vec::new());
    visit_dir(root, &mut files, &mut dirs);
    files.sort_unstable();
    dirs.sort_unstable();
    (files, dirs)
}

fn visit_dir(root: &Path, files: &mut Vec<PathBuf>, directories: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(root) else {
        return;
    };
    for entry in entries.flatten() {
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        let path = entry.path();
        if ignored(&entry.file_name().to_string_lossy()) {
            continue;
        }
        if kind.is_dir() {
            directories.push(path.clone());
            visit_dir(&path, files, directories)
        } else if kind.is_file() && is_markdown(&path) {
            files.push(path)
        }
    }
}

impl Workspace {
    // History stores tab indices. Closing a tab shifts every tab after it.
    pub fn remove_tab(&mut self, closed: usize, remaining: usize) -> usize {
        let mut history = vec![];
        let mut position = 0;
        for (i, &tab) in self.history.iter().enumerate() {
            if tab == closed {
                continue;
            }
            let tab = if tab > closed { tab - 1 } else { tab };
            if history.last() != Some(&tab) {
                history.push(tab);
            }
            if i < self.position {
                position = history.len() - 1;
            }
        }
        if history.is_empty() {
            history.push(closed.min(remaining.saturating_sub(1)));
        }
        self.history = history;
        self.position = position;
        self.history[position]
    }

    pub fn toggle(&mut self, path: &Path) {
        if !self.expanded.remove(path) {
            self.expanded.insert(path.to_owned());
        }
        self.refresh();
    }

    pub fn refresh(&mut self) {
        self.tree.clear();
        let Some(root) = &self.folder else { return };
        let mut seen = HashSet::new();
        for (path, is_dir) in self
            .paths
            .iter()
            .map(|p| (p, false))
            .chain(self.directories.iter().map(|p| (p, true)))
        {
            let mut prefix = root.clone();
            for (depth, part) in path.strip_prefix(root).unwrap().iter().enumerate() {
                prefix.push(part);
                let dir = is_dir || prefix != *path;
                if seen.insert(prefix.clone()) {
                    self.tree.push((prefix.clone(), dir, depth))
                }
                if dir && !self.expanded.contains(&prefix) {
                    break;
                }
            }
        }
        self.tree.sort_unstable_by(|a, b| a.0.cmp(&b.0));
    }
    pub fn folder(&mut self, root: PathBuf, mut paths: Vec<PathBuf>, dirs: Vec<PathBuf>) {
        paths.sort();
        self.directories = dirs;
        self.folder = Some(root);
        self.paths = Arc::new(paths);
        self.expanded.clear();
        self.refresh()
    }
}

#[derive(Clone)]
pub enum Target {
    Tab(usize),
    File(PathBuf),
    Heading(usize),
    Match {
        path: Option<PathBuf>,
        row: usize,
        column: usize,
        highlight: std::ops::Range<usize>,
    },
}
#[derive(Clone)]
pub struct Hit {
    pub title: String,
    pub detail: String,
    pub target: Target,
}

pub struct Finder {
    pub mode: Command,
    pub query: Document,
    pub hits: Vec<Hit>,
    pub selected: usize,
    pub scroll: UniformListScrollHandle,
    pub bounds: Bounds<Pixels>,
    pub pending: Option<Task<()>>,
    accept_first: bool,
}
impl Finder {
    pub fn title(&self) -> &'static str {
        match self.mode {
            Command::EditLink => "输入链接地址",
            Command::Find => "在当前文档中查找",
            Command::SearchFolder => "在文件夹中搜索",
            Command::Headings => "定位标题",
            Command::Favorites => "收藏",
            Command::Recents => "最近打开",
            _ => "快速打开",
        }
    }
}

impl Editor {
    pub fn visit(&mut self, index: usize) {
        let ws = &mut self.workspace;
        if ws.history.get(ws.position) != Some(&index) {
            ws.history.truncate(ws.position + 1);
            ws.history.push(index);
            ws.position = ws.history.len() - 1;
        }
        if index != self.active {
            self.switch(index);
        }
        if let Some(path) = self.doc().path.clone() {
            self.prefs.visit(path)
        }
    }

    pub fn choose_folder(&self, action: Command, w: &Window, cx: &mut Context<Self>) {
        let answer = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some("打开文件夹".into()),
        });
        cx.spawn_in(w, async move |view, cx| {
            let Ok(Ok(Some(mut paths))) = answer.await else {
                return;
            };
            let Some(root) = paths.pop() else { return };
            let (root, files, dirs) = cx
                .background_spawn(async move {
                    let (files, dirs) = scan(&root);
                    (root, files, dirs)
                })
                .await;
            let _ = view.update_in(cx, |this, w, cx| {
                this.workspace.folder(root, files, dirs);
                this.watch_files(w, cx);
                if action == Command::SearchFolder {
                    this.show_finder(action, w, cx);
                }
                cx.notify()
            });
        })
        .detach()
    }
    pub fn open_file(&mut self, path: PathBuf, w: &mut Window, cx: &mut Context<Self>) {
        self.open_files(vec![path], None, w, cx)
    }

    pub fn open_files(
        &mut self,
        paths: Vec<PathBuf>,
        hit: Option<(usize, usize, String)>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if paths.is_empty() {
            return;
        }
        // A later file request supersedes an unfinished one. Open tabs always
        // reuse their live document, including unsaved edits and undo history.
        self.opening = None;
        if let [path] = paths.as_slice()
            && let Some(i) = self
                .docs
                .iter()
                .position(|doc| doc.path.as_ref() == Some(path))
        {
            self.visit(i);
            if let Some((row, column, query)) = hit {
                self.select_match(row, column, &query);
            }
            self.changed(w, cx);
            return;
        }
        let opened: HashSet<PathBuf> = self
            .docs
            .iter()
            .filter_map(|doc| doc.path.clone())
            .collect();
        let task = cx.background_spawn(async move {
            paths
                .into_iter()
                .map(|path| {
                    let path = std::path::absolute(path)?;
                    let document = if opened.contains(&path) {
                        None
                    } else {
                        let raw = fs::read_to_string(&path)?;
                        Some(Document::new(name(&path), Some(path.clone()), &raw))
                    };
                    Ok::<_, std::io::Error>((path, document))
                })
                .collect::<Vec<_>>()
        });
        self.opening = Some(cx.spawn_in(w, async move |view, cx| {
            let files = task.await;
            let _ = view.update_in(cx, |editor, w, cx| {
                for file in files {
                    match file {
                        Ok((path, doc)) => {
                            if let Some(i) = editor
                                .docs
                                .iter()
                                .position(|d| d.path.as_ref() == Some(&path))
                            {
                                editor.visit(i);
                            } else if let Some(doc) = doc {
                                editor.open_document(doc);
                            }
                            if let Some((row, column, query)) = &hit {
                                editor.select_match(*row, *column, query);
                            }
                        }
                        Err(err) => {
                            drop(w.prompt(
                                PromptLevel::Warning,
                                "无法打开文档",
                                Some(&err.to_string()),
                                &["好"],
                                cx,
                            ));
                            break;
                        }
                    }
                }
                editor.watch_files(w, cx);
                editor.changed(w, cx);
            });
        }));
    }

    fn select_match(&mut self, row: usize, column: usize, query: &str) {
        let doc = &mut self.docs[self.active];
        if row < doc.index.rows.len()
            && doc
                .raw(row)
                .get(column..)
                .is_some_and(|s| s.starts_with(query))
        {
            let start = doc.base(row) + column;
            doc.navigate(start, false);
            doc.navigate(start + query.len(), true);
            self.page.jump = None;
            self.page.reveal = true;
            let section = doc.index.headings.partition_point(|h| h.0 <= row);
            if section > 0 {
                self.outline
                    .scroll_to_item(section - 1, ScrollStrategy::Center);
            }
        }
    }

    pub fn show_finder(&mut self, mode: Command, w: &Window, cx: &mut Context<Self>) {
        let mut query = Document::new(String::new(), None, "");
        query.source_mode = true;
        if mode == Command::EditLink
            && let Some(range) = self.doc().link_range()
        {
            let url = self.doc().text.byte_slice(range).to_string();
            query.replace(0..0, &url);
            query.selection = Selection {
                anchor: 0,
                head: url.len(),
            };
        }
        self.finder = Some(Finder {
            mode,
            query,
            hits: vec![],
            selected: 0,
            scroll: UniformListScrollHandle::new(),
            bounds: Bounds::default(),
            pending: None,
            accept_first: false,
        });
        self.refresh_hits(w, cx);
    }
    pub fn refresh_hits(&mut self, w: &Window, cx: &mut Context<Self>) {
        let Some(f) = &mut self.finder else { return };
        if f.mode == Command::EditLink {
            return;
        }
        let q = f.query.text.to_string();
        let lower = q.to_lowercase();
        f.selected = 0;
        f.scroll = UniformListScrollHandle::new();
        // Dropping the task cancels both the debounce and pending results.
        f.pending = None;
        f.accept_first = false;
        let hits = &mut f.hits;
        hits.clear();
        match f.mode {
            Command::Headings => {
                hits.extend(
                    self.docs[self.active]
                        .index
                        .headings
                        .iter()
                        .filter(|h| h.2.to_lowercase().contains(&lower))
                        .map(|(row, _, text)| Hit {
                            title: text.clone(),
                            detail: format!("L{}", row + 1),
                            target: Target::Heading(*row),
                        }),
                );
            }
            Command::Find | Command::SearchFolder => {
                if q.is_empty() || f.query.marked.is_some() {
                    return;
                }
                let doc = &self.docs[self.active];
                if f.mode == Command::Find && doc.text.len_bytes() <= 64 * 1024 {
                    search::in_document(&doc.text, &q, None, hits);
                    return;
                }
                let folder = (f.mode == Command::SearchFolder).then(|| search::FolderSearch {
                    paths: self.workspace.paths.clone(),
                    open: self
                        .docs
                        .iter()
                        .filter_map(|d| Some((d.path.clone()?, d.text.clone())))
                        .collect(),
                });
                let text = doc.text.clone();
                f.pending = Some(cx.spawn_in(w, async move |view, cx| {
                    let executor = cx.background_executor();
                    let hits = if let Some(folder) = folder {
                        executor.timer(Duration::from_millis(160)).await;
                        folder.run(q, executor).await
                    } else {
                        executor
                            .spawn(async move {
                                let mut hits = vec![];
                                search::in_document(&text, &q, None, &mut hits);
                                hits
                            })
                            .await
                    };
                    let _ = view.update_in(cx, |editor, w, cx| {
                        let Some(f) = &mut editor.finder else { return };
                        f.pending = None;
                        f.hits = hits;
                        if f.accept_first && !f.hits.is_empty() {
                            editor.choose_hit(0, w, cx);
                        } else {
                            cx.notify();
                        }
                    });
                }));
            }
            mode => {
                let paths = match mode {
                    Command::Favorites => &self.prefs.favorites,
                    Command::Recents => &self.prefs.recent,
                    _ => self.workspace.paths.as_ref(),
                };
                if mode == Command::Quick {
                    hits.extend(
                        self.docs
                            .iter()
                            .enumerate()
                            .filter(|(_, d)| d.name.to_lowercase().contains(&lower))
                            .map(|(i, d)| Hit {
                                title: d.name.clone(),
                                detail: "已打开".into(),
                                target: Target::Tab(i),
                            }),
                    );
                }
                for path in paths {
                    let title = name(path);
                    if !title.to_lowercase().contains(&lower)
                        || (mode == Command::Quick
                            && self.docs.iter().any(|d| d.path.as_ref() == Some(path)))
                    {
                        continue;
                    }
                    hits.push(Hit {
                        title,
                        detail: path.parent().map_or_else(String::new, name),
                        target: Target::File(path.clone()),
                    });
                    if hits.len() >= 200 {
                        break;
                    }
                }
            }
        }
    }
    pub fn choose_hit(&mut self, i: usize, w: &mut Window, cx: &mut Context<Self>) {
        let Some(f) = &self.finder else { return };
        let Some(hit) = f.hits.get(i).cloned() else {
            return;
        };
        let q = f.query.text.to_string();
        self.finder = None;
        match hit.target {
            Target::Tab(i) => self.visit(i),
            Target::File(path) => self.open_file(path, w, cx),
            Target::Heading(row) => {
                self.jump(row);
                let index = self.doc().index.headings.partition_point(|h| h.0 < row);
                self.outline.scroll_to_item(index, ScrollStrategy::Center);
                self.outline_view = None;
            }
            Target::Match {
                path, row, column, ..
            } => {
                if let Some(path) = path {
                    self.open_files(vec![path], Some((row, column, q)), w, cx);
                    return;
                }
                self.select_match(row, column, &q);
            }
        }
        self.changed(w, cx);
    }
    pub fn finder_command(&mut self, action: Command, w: &mut Window, cx: &mut Context<Self>) {
        use Command::*;
        let f = self.finder.as_mut().unwrap();
        let input = &mut f.query;
        match action {
            EscapeMenu => self.finder = None,
            GoDown | GoUp => {
                let next = if action == GoDown {
                    f.selected + 1
                } else {
                    f.selected.saturating_sub(1)
                };
                f.selected = next.min(f.hits.len().saturating_sub(1));
                f.scroll.scroll_to_item(f.selected, ScrollStrategy::Center);
            }
            Newline if f.mode == EditLink => {
                let text = input.text.to_string();
                let url = text.trim();
                if !url.is_empty() && !url.contains(char::is_whitespace) {
                    self.finder = None;
                    self.page.invalidate(self.docs[self.active].set_link(url));
                }
            }
            Newline if f.pending.is_some() => f.accept_first = true,
            Newline => {
                let i = f.selected;
                self.choose_hit(i, w, cx)
            }
            AllText => {
                input.selection = Selection {
                    anchor: 0,
                    head: input.text.len_bytes(),
                }
            }
            GoLeft | GoRight => input.navigate(input.neighbor(action == GoRight), false),
            EraseLeft | EraseRight => {
                input.erase(action == EraseRight);
                self.refresh_hits(w, cx)
            }
            PasteText | PastePlain => {
                if let Some(text) = cx.read_from_clipboard().and_then(|c| c.text()) {
                    input.replace(input.selection.range(), text.lines().next().unwrap_or(""));
                    self.refresh_hits(w, cx)
                }
            }
            _ => {}
        }
        self.changed(w, cx);
    }
}

#[cfg(test)]
mod tests {
    use super::Workspace;

    #[test]
    fn typography_keeps_existing_preferences_and_defaults_new_fields() {
        let old = r#"{"typography":{"size":17,"leading":1.8,"width":720},"sidebar":false}"#;
        let mut prefs: super::Preferences = serde_json::from_str(old).unwrap();
        let style = prefs.typography;
        assert!(
            !prefs.sidebar && prefs.selection_toolbar && style.line_numbers && !style.dark_code
        );
        assert_eq!((style.size, style.leading, style.width), (17., 1.8, 720.));
        assert_eq!(
            (style.code_size, style.code_leading, style.paragraph_gap),
            (13., 1.3, 18.)
        );
        prefs.typography.body_font = super::BodyFont::Serif;
        prefs.typography.code_size = 16.;
        prefs.typography.code_leading = 1.6;
        prefs.typography.paragraph_gap = 12.;
        prefs.typography.line_numbers = false;
        prefs.typography.dark_code = true;
        prefs.selection_toolbar = false;
        let saved = serde_json::to_vec(&prefs).unwrap();
        let restored: super::Preferences = serde_json::from_slice(&saved).unwrap();
        assert!(restored.typography == prefs.typography && !restored.selection_toolbar);
    }

    #[test]
    fn tree_respects_expansion() {
        let mut ws = Workspace::default();
        ws.folder(
            "/docs".into(),
            vec![
                "/docs/b.md".into(),
                "/docs/a/1.md".into(),
                "/docs/a/2.md".into(),
            ],
            vec![],
        );
        assert_eq!(ws.tree.len(), 2);
        ws.expanded.insert("/docs/a".into());
        ws.refresh();
        assert_eq!(ws.tree.len(), 4);
        assert_eq!(ws.tree[1].2, 1);
    }
    #[test]
    fn closing_a_document_preserves_back_and_forward_navigation() {
        let mut ws = Workspace {
            history: vec![0, 1, 2, 1, 3],
            position: 3,
            ..Workspace::default()
        };
        assert_eq!(ws.remove_tab(1, 3), 1);
        assert_eq!(ws.history, vec![0, 1, 2]);
        assert_eq!(ws.position, 1);
        assert_eq!(ws.remove_tab(1, 2), 0);
        assert_eq!(ws.history, vec![0, 1]);
        assert_eq!(ws.position, 0);
    }
}

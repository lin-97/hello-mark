use crate::{
    Command, Editor, Theme,
    document::{Document, Selection},
};
use gpui::*;
use std::{
    collections::HashSet,
    fs,
    path::{Path, PathBuf},
};

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub struct Preferences {
    pub theme: Theme,
    pub recent: Vec<PathBuf>,
    pub favorites: Vec<PathBuf>,
}

impl Preferences {
    fn path() -> Option<PathBuf> {
        #[cfg(feature = "verify")]
        if std::env::var_os("HELLOMARK_FIXTURES").is_some() {
            return None;
        }
        Some(dirs::config_dir()?.join("app.hellomd.desktop.preview/preferences.json"))
    }
    pub fn load() -> Self {
        Self::path()
            .and_then(|p| fs::read(p).ok())
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default()
    }
    pub fn save(&self) {
        let Some(path) = Self::path() else { return };
        if let Err(e) = fs::create_dir_all(path.parent().unwrap())
            .and_then(|_| fs::write(path, serde_json::to_vec(self)?))
        {
            eprintln!("Cannot save preferences: {e}");
        }
    }
    pub fn visit(&mut self, path: PathBuf) {
        self.recent.retain(|p| p != &path);
        self.recent.insert(0, path);
        self.recent.truncate(20);
        self.save();
    }
}

#[derive(Default)]
pub struct Workspace {
    pub folder: Option<PathBuf>,
    pub paths: Vec<PathBuf>,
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

fn scan(root: &Path, files: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(root) else {
        return;
    };
    for entry in entries.flatten() {
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        let path = entry.path();
        let file = name(&path);
        if file.starts_with('.') || matches!(file.as_str(), "node_modules" | "target" | "dist") {
            continue;
        }
        if kind.is_dir() {
            scan(&path, files)
        } else if kind.is_file()
            && path.extension().is_some_and(|e| {
                matches!(
                    e.to_string_lossy().to_ascii_lowercase().as_str(),
                    "md" | "markdown" | "mdown"
                )
            })
        {
            files.push(path)
        }
    }
}

impl Workspace {
    pub fn refresh(&mut self) {
        self.tree.clear();
        let Some(root) = &self.folder else { return };
        let mut seen = HashSet::new();
        for path in &self.paths {
            let mut prefix = root.clone();
            for (depth, part) in path.strip_prefix(root).unwrap().iter().enumerate() {
                prefix.push(part);
                let dir = prefix != *path;
                if seen.insert(prefix.clone()) {
                    self.tree.push((prefix.clone(), dir, depth))
                }
                if dir && !self.expanded.contains(&prefix) {
                    break;
                }
            }
        }
    }
    pub fn folder(&mut self, root: PathBuf, mut paths: Vec<PathBuf>) {
        paths.sort();
        self.folder = Some(root);
        self.paths = paths;
        self.expanded.clear();
        self.refresh()
    }
}

#[derive(Clone)]
pub enum Target {
    Tab(usize),
    File(PathBuf),
    Heading(usize),
    Match(Option<PathBuf>, usize),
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
    pub busy: bool,
}
impl Finder {
    pub fn title(&self) -> &'static str {
        match self.mode {
            Command::Find => "在当前文档中查找",
            Command::SearchFolder => "全文搜索，按回车搜索文件夹",
            Command::Headings => "定位标题",
            Command::Favorites => "收藏",
            Command::Recents => "最近打开",
            _ => "快速打开",
        }
    }
}

fn find_hits(raw: &str, q: &str, path: Option<&Path>, hits: &mut Vec<Hit>) {
    for (row, line) in raw.lines().enumerate() {
        if hits.len() >= 100 {
            break;
        }
        if line.contains(q) {
            hits.push(Hit {
                title: line.trim().chars().take(110).collect(),
                detail: format!("{}  L{}", path.map_or_else(String::new, name), row + 1),
                target: Target::Match(path.map(Path::to_owned), row),
            });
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
        self.switch(index);
        if let Some(path) = self.doc().path.clone() {
            self.prefs.visit(path)
        }
    }

    pub fn choose_folder(&self, w: &Window, cx: &mut Context<Self>) {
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
            let (root, files) = cx
                .background_spawn(async move {
                    let mut files = vec![];
                    scan(&root, &mut files);
                    (root, files)
                })
                .await;
            let _ = view.update(cx, |this, cx| {
                this.workspace.folder(root, files);
                cx.notify()
            });
        })
        .detach()
    }
    pub fn open_file(&mut self, path: PathBuf, w: &mut Window, cx: &mut Context<Self>) {
        if let Err(e) = self.open(path) {
            drop(w.prompt(
                PromptLevel::Warning,
                "无法打开文档",
                Some(&e.to_string()),
                &["好"],
                cx,
            ));
        }
        self.changed(w, cx);
    }
    pub fn show_finder(&mut self, mode: Command) {
        let mut query = Document::new(String::new(), None, "");
        query.source_mode = true;
        self.finder = Some(Finder {
            mode,
            query,
            hits: vec![],
            selected: 0,
            scroll: UniformListScrollHandle::new(),
            bounds: Bounds::default(),
            busy: false,
        });
        self.refresh_hits();
    }
    pub fn refresh_hits(&mut self) {
        let Some(f) = &mut self.finder else { return };
        let q = f.query.text.to_string();
        let lower = q.to_lowercase();
        f.selected = 0;
        f.scroll = UniformListScrollHandle::new();
        f.busy = false;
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
            Command::Find => {
                if !q.is_empty() {
                    find_hits(&self.docs[self.active].text.to_string(), &q, None, hits)
                }
            }
            Command::SearchFolder => {}
            mode => {
                let paths = match mode {
                    Command::Favorites => &self.prefs.favorites,
                    Command::Recents => &self.prefs.recent,
                    _ => &self.workspace.paths,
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
            }
            Target::Match(path, row) => {
                if let Some(path) = path {
                    self.open_file(path.clone(), w, cx);
                    if self.doc().path.as_ref() != Some(&path) {
                        return;
                    }
                }
                if row < self.doc().index.rows.len()
                    && let Some(at) = self.doc().raw(row).find(&q)
                {
                    self.jump(row);
                    let start = self.doc().base(row) + at;
                    self.docs[self.active].selection = Selection {
                        anchor: start,
                        head: start + q.len(),
                    };
                }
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
            Newline if f.mode == SearchFolder && f.hits.is_empty() => {
                let q = input.text.to_string();
                if q.is_empty() || f.busy {
                    return;
                }
                f.busy = true;
                let paths = self.workspace.paths.clone();
                let task = cx.background_spawn(async move {
                    let mut hits = vec![];
                    for path in paths {
                        if let Ok(raw) = fs::read_to_string(&path) {
                            find_hits(&raw, &q, Some(&path), &mut hits)
                        }
                        if hits.len() >= 100 {
                            break;
                        }
                    }
                    (q, hits)
                });
                cx.spawn(async move |view, cx| {
                    let (q, hits) = task.await;
                    let _ = view.update(cx, |this, cx| {
                        if let Some(f) = &mut this.finder
                            && f.mode == SearchFolder
                            && f.query.text == q.as_str()
                        {
                            f.hits = hits;
                            f.busy = false;
                            cx.notify()
                        }
                    });
                })
                .detach()
            }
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
                self.refresh_hits()
            }
            PasteText => {
                if let Some(text) = cx.read_from_clipboard().and_then(|c| c.text()) {
                    input.replace(input.selection.range(), text.lines().next().unwrap_or(""));
                    self.refresh_hits()
                }
            }
            _ => {}
        }
        self.changed(w, cx);
    }
}

#[cfg(test)]
mod tests {
    use super::{Workspace, find_hits};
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
        );
        assert_eq!(ws.tree.len(), 2);
        ws.expanded.insert("/docs/a".into());
        ws.refresh();
        assert_eq!(ws.tree.len(), 4);
        assert_eq!(ws.tree[1].2, 1);
    }
    #[test]
    fn search_has_a_limit() {
        let mut hits = vec![];
        find_hits(&"测试文件内容\n".repeat(120), "文件", None, &mut hits);
        assert_eq!(hits.len(), 100);
    }
}

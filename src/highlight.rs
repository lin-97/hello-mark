use gpui::AppContext;
use std::collections::HashMap;
use tree_sitter_highlight::{HighlightConfiguration, HighlightEvent, Highlighter};

pub const LANGUAGES: [(&str, &str); 6] = [
    ("", "纯文本"),
    ("ts", "TypeScript"),
    ("js", "JavaScript"),
    ("rust", "Rust"),
    ("py", "Python"),
    ("json", "JSON"),
];

pub fn canonical(name: &str) -> &str {
    match name {
        "javascript" => "js",
        "typescript" => "ts",
        "python" => "py",
        "rs" => "rust",
        _ => name,
    }
}

pub(crate) const TOKENS: [&str; 12] = [
    "keyword",
    "string",
    "number",
    "comment",
    "function",
    "type",
    "constant",
    "property",
    "operator",
    "constructor",
    "escape",
    "attribute",
];

#[derive(Default)]
pub struct Syntax {
    configs: HashMap<&'static str, Option<HighlightConfiguration>>,
    // The editor queues grammars during layout. Exports must color synchronously.
    requests: Option<Vec<&'static str>>,
    highlighter: Highlighter,
    #[cfg(feature = "verify")]
    pub colored: bool,
}

impl Syntax {
    fn config(name: &str) -> Option<HighlightConfiguration> {
        let (lang, query) = match name {
            "js" => (
                tree_sitter_javascript::LANGUAGE,
                tree_sitter_javascript::HIGHLIGHT_QUERY.to_owned(),
            ),
            "ts" => (
                tree_sitter_typescript::LANGUAGE_TYPESCRIPT,
                format!(
                    "{}\n{}",
                    tree_sitter_javascript::HIGHLIGHT_QUERY,
                    tree_sitter_typescript::HIGHLIGHTS_QUERY
                ),
            ),
            "rust" => (
                tree_sitter_rust::LANGUAGE,
                tree_sitter_rust::HIGHLIGHTS_QUERY.to_owned(),
            ),
            "py" => (
                tree_sitter_python::LANGUAGE,
                tree_sitter_python::HIGHLIGHTS_QUERY.to_owned(),
            ),
            "json" => (
                tree_sitter_json::LANGUAGE,
                tree_sitter_json::HIGHLIGHTS_QUERY.to_owned(),
            ),
            _ => return None,
        };
        let mut config = HighlightConfiguration::new(lang.into(), name, &query, "", "").ok()?;
        config.configure(&TOKENS);
        Some(config)
    }

    pub fn interactive() -> Self {
        Self {
            requests: Some(Vec::new()),
            ..Self::default()
        }
    }

    pub fn load_requested(&mut self, cx: &mut gpui::Context<crate::Editor>) {
        let Some(requests) = &mut self.requests else {
            return;
        };
        for name in requests.drain(..) {
            let task = cx.background_spawn(async move { Self::config(name) });
            cx.spawn(async move |view, cx| {
                let config = task.await;
                let _ = view.update(cx, |editor, cx| {
                    editor.syntax.configs.insert(name, config);
                    editor.page.recolor_code = true;
                    cx.notify();
                });
            })
            .detach();
        }
    }

    #[cfg(feature = "verify")]
    pub fn loaded(&self, name: &str) -> bool {
        self.configs
            .get(name)
            .expect("missing visible grammar")
            .is_some()
    }

    pub fn spans(&mut self, language: &str, src: &str) -> Option<Vec<(usize, Option<usize>)>> {
        let lower = language.to_ascii_lowercase();
        let name = canonical(&lower);
        let &(name, _) = LANGUAGES
            .iter()
            .find(|(id, _)| !id.is_empty() && *id == name)?;
        let config = self
            .configs
            .entry(name)
            .or_insert_with(|| {
                if let Some(requests) = &mut self.requests {
                    requests.push(name);
                    None
                } else {
                    Self::config(name)
                }
            })
            .as_ref()?;
        let events = self
            .highlighter
            .highlight(config, src.as_bytes(), None, |_| None)
            .ok()?;
        let mut stack = Vec::new();
        let mut runs = Vec::new();
        for event in events {
            match event.ok()? {
                HighlightEvent::HighlightStart(h) => stack.push(h.0),
                HighlightEvent::HighlightEnd => {
                    stack.pop();
                }
                HighlightEvent::Source { start, end } => {
                    runs.push((end - start, stack.last().copied()))
                }
            }
        }
        #[cfg(feature = "verify")]
        if runs.iter().any(|(_, token)| token.is_some()) {
            self.colored = true;
        }
        Some(runs)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn interactive_grammar_is_queued_once_then_colors_current_text() {
        let mut syntax = Syntax::interactive();
        for lang in ["typescript", "TS", "ts", "", "unknown"] {
            assert!(syntax.spans(lang, "const n = 1;").is_none());
        }
        assert_eq!(syntax.requests.as_mut().unwrap().pop(), Some("ts"));
        syntax.configs.insert("ts", Syntax::config("ts"));
        let text = "const changed = 42;";
        let runs = syntax.spans("ts", text).unwrap();
        assert_eq!(runs.iter().map(|(n, _)| n).sum::<usize>(), text.len());
        assert!(runs.iter().any(|(_, token)| token.is_some()));
        assert!(syntax.requests.unwrap().is_empty());
    }

    #[test]
    fn palettes() {
        let mut s = Syntax::default();
        for (lang, raw) in [
            ("typescript", "const n: number = 42;"),
            ("js", "let a = 'hello';"),
            ("rs", "let x = 3;"),
            ("py", "return 42"),
            ("json", r#"{"a":42}"#),
        ] {
            let spans = s.spans(lang, raw).unwrap();
            assert_eq!(spans.iter().map(|s| s.0).sum::<usize>(), raw.len());
            assert!(spans.iter().any(|s| s.1.is_some()));
        }
    }
}

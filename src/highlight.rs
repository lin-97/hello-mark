use gpui::AppContext;
use std::collections::HashMap;
use tree_sitter_highlight::{HighlightConfiguration, HighlightEvent, Highlighter};

pub const LANGUAGES: [(&str, &str); 8] = [
    ("", "纯文本"),
    ("ts", "TypeScript"),
    ("js", "JavaScript"),
    ("rust", "Rust"),
    ("py", "Python"),
    ("json", "JSON"),
    ("java", "Java"),
    ("sql", "SQL"),
];

pub fn language_info(name: &str) -> Option<(&'static str, &'static str)> {
    let lower = name.to_ascii_lowercase();
    let id = match lower.as_str() {
        "javascript" => "js",
        "typescript" => "ts",
        "python" => "py",
        "rs" => "rust",
        "sqlite" | "sqlite3" | "mysql" | "postgres" | "postgresql" => "sql",
        other => other,
    };
    LANGUAGES.iter().copied().find(|&(key, _)| key == id)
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
            "java" => (
                tree_sitter_java::LANGUAGE,
                tree_sitter_java::HIGHLIGHTS_QUERY.to_owned(),
            ),
            "sql" => (
                tree_sitter_sqlite3::LANGUAGE,
                // The editor shapes one line at a time. Without the preceding SELECT,
                // SQL clause keywords are parsed as identifiers under an ERROR node.
                format!(
                    r#"{}
                    (ERROR (identifier) @keyword (#match? @keyword "(?i)^({clauses})$"))
                    (ERROR (identifier) @type (#match? @type "(?i)^({types})$"))"#,
                    tree_sitter_sqlite3::HIGHLIGHTS_QUERY,
                    clauses = "from|where|and|or|join|left|right|inner|outer|cross|full|on|\
                               group|order|by|having|limit|offset|union|values|set|returning|\
                               as|when|then|else|end|in|is|like|not|null|between|exists|distinct",
                    types = "int|integer|bigint|smallint|decimal|float|double|real|\
                             varchar|char|text|boolean|date|datetime|timestamp|blob"
                ),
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
        let (name, _) = language_info(language).filter(|(id, _)| !id.is_empty())?;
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
    fn java_and_sql_color_individual_editor_lines() {
        let mut syntax = Syntax::default();
        for (language, line, expected, kind) in [
            ("Java", "public class Hello {", "public", "keyword"),
            (
                "java",
                "    public static void main(String[] args) {",
                "static",
                "keyword",
            ),
            (
                "java",
                r#"    System.out.println("你好, Java");"#,
                r#""你好, Java""#,
                "string",
            ),
            ("SQL", "SELECT id, name", "SELECT", "keyword"),
            ("mysql", "FROM users", "FROM", "keyword"),
            ("SQL", "where enabled = 1", "where", "keyword"),
            ("sql", "  id BIGINT PRIMARY KEY,", "BIGINT", "type"),
            ("postgresql", "where name = '小林'", "'小林'", "string"),
            ("sql", "SELECT 42;", "42", "number"),
            ("sqlite", "-- 查询用户", "-- 查询用户", "comment"),
        ] {
            let runs = syntax.spans(language, line).unwrap();
            let mut offset = 0;
            let mut found = false;
            for (len, token) in runs {
                let part = &line[offset..offset + len];
                found |= part == expected && token.map(|i| TOKENS[i]) == Some(kind);
                offset += len;
            }
            assert_eq!(offset, line.len());
            assert!(found, "{language}: missing {kind} for {expected} in {line}");
        }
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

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
    configs: HashMap<String, HighlightConfiguration>,
    highlighter: Highlighter,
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

    pub fn spans(&mut self, language: &str, src: &str) -> Option<Vec<(usize, Option<usize>)>> {
        let lower = language.to_ascii_lowercase();
        let name = canonical(&lower);
        if !self.configs.contains_key(name) {
            self.configs.insert(name.to_owned(), Self::config(name)?);
        }
        let events = self
            .highlighter
            .highlight(&self.configs[name], src.as_bytes(), None, |_| None)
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
        Some(runs)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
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

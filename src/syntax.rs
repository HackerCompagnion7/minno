//! Syntax highlighting engine.
//!
//! Uses simple regex-free token scanning for common languages.
//! Produces a list of coloured spans for each visible line.

use crate::theme::{Slot, Theme};
use crossterm::style::Color;

/// A coloured segment within a line.
#[derive(Debug, Clone)]
pub struct Span {
    pub start: usize,
    pub end: usize,
    pub slot: Slot,
}

/// Language families we can highlight.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Language {
    Rust,
    C,
    Python,
    JavaScript,
    Go,
    Shell,
    Toml,
    Json,
    Yaml,
    Markdown,
    Html,
    Css,
    Plain,
}

impl Language {
    /// Guess the language from a file extension.
    pub fn from_path(path: &str) -> Self {
        let ext = path.rsplit('.').next().unwrap_or("").to_lowercase();
        match ext.as_str() {
            "rs" => Language::Rust,
            "c" | "h" => Language::C,
            "py" | "pyw" => Language::Python,
            "js" | "jsx" | "mjs" | "ts" | "tsx" => Language::JavaScript,
            "go" => Language::Go,
            "sh" | "bash" | "zsh" | "fish" => Language::Shell,
            "toml" => Language::Toml,
            "json" => Language::Json,
            "yaml" | "yml" => Language::Yaml,
            "md" | "markdown" => Language::Markdown,
            "html" | "htm" => Language::Html,
            "css" | "scss" | "sass" => Language::Css,
            _ => Language::Plain,
        }
    }
}

/// Token types produced by the scanner.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TokenType {
    Keyword,
    String,
    Comment,
    Number,
    Type,
    Function,
    Preprocessor,
}

impl From<TokenType> for Slot {
    fn from(tt: TokenType) -> Self {
        match tt {
            TokenType::Keyword => Slot::Keyword,
            TokenType::String => Slot::String,
            TokenType::Comment => Slot::Comment,
            TokenType::Number => Slot::Number,
            TokenType::Type => Slot::Type,
            TokenType::Function => Slot::Function,
            TokenType::Preprocessor => Slot::Preprocessor,
        }
    }
}

/// Single-pass syntax highlighter.
pub struct Highlighter {
    lang: Language,
    keywords: &'static [&'static str],
    types: &'static [&'static str],
    single_comment: &'static str,
    multi_comment_start: &'static str,
    multi_comment_end: &'static str,
    string_chars: &'static [char],
    has_preprocessor: bool,
}

impl Highlighter {
    pub fn new(lang: Language) -> Self {
        let (keywords, types, single, mstart, mend, schars, preproc) = match lang {
            Language::Rust => (
                &[
                    "fn", "let", "mut", "if", "else", "match", "loop", "while", "for", "in",
                    "return", "break", "continue", "struct", "enum", "impl", "trait", "pub",
                    "use", "mod", "crate", "self", "super", "where", "as", "ref", "async",
                    "await", "move", "dyn", "const", "static", "type", "unsafe", "extern",
                    "true", "false",
                ][..],
                &["i8", "i16", "i32", "i64", "i128", "u8", "u16", "u32", "u64", "u128",
                    "f32", "f64", "bool", "char", "str", "String", "Vec", "Option", "Result",
                    "Box", "Rc", "Arc", "Self", "usize", "isize"][..],
                "//", "/*", "*/", &['"', '\''][..], false,
            ),
            Language::C => (
                &[
                    "if", "else", "while", "for", "do", "switch", "case", "default",
                    "return", "break", "continue", "struct", "union", "enum", "typedef",
                    "static", "extern", "const", "volatile", "void", "signed", "unsigned",
                    "goto", "sizeof",
                ][..],
                &["int", "long", "short", "char", "float", "double", "bool", "size_t",
                    "uint8_t", "uint16_t", "uint32_t", "uint64_t", "int8_t", "int16_t",
                    "int32_t", "int64_t"][..],
                "//", "/*", "*/", &['"', '\''][..], true,
            ),
            Language::Python => (
                &[
                    "def", "class", "if", "elif", "else", "while", "for", "in", "return",
                    "import", "from", "as", "try", "except", "finally", "raise", "with",
                    "yield", "lambda", "pass", "break", "continue", "and", "or", "not",
                    "is", "del", "global", "nonlocal", "assert", "True", "False", "None",
                    "async", "await",
                ][..],
                &["int", "float", "str", "list", "dict", "tuple", "set", "bool", "bytes",
                    "object", "type", "range", "complex"][..],
                "#", "", "", &['"', '\''][..], false,
            ),
            Language::JavaScript => (
                &[
                    "function", "var", "let", "const", "if", "else", "while", "for", "do",
                    "switch", "case", "default", "return", "break", "continue", "new",
                    "delete", "typeof", "instanceof", "in", "of", "class", "extends",
                    "super", "import", "export", "from", "as", "async", "await", "yield",
                    "try", "catch", "finally", "throw", "true", "false", "null", "undefined",
                    "this", "void",
                ][..],
                &["number", "string", "boolean", "object", "any", "never", "unknown",
                    "Array", "Map", "Set", "Promise"][..],
                "//", "/*", "*/", &['"', '\''][..], false,
            ),
            Language::Go => (
                &[
                    "func", "var", "const", "type", "struct", "interface", "map", "chan",
                    "if", "else", "for", "range", "switch", "case", "default", "return",
                    "break", "continue", "go", "select", "defer", "fallthrough", "goto",
                    "package", "import", "true", "false", "nil",
                ][..],
                &["int", "int8", "int16", "int32", "int64", "uint", "uint8", "uint16",
                    "uint32", "uint64", "float32", "float64", "complex64", "complex128",
                    "byte", "rune", "string", "bool", "error"][..],
                "//", "/*", "*/", &['"', '\''][..], false,
            ),
            Language::Shell => (
                &[
                    "if", "then", "else", "elif", "fi", "for", "while", "until", "do",
                    "done", "case", "esac", "in", "function", "return", "exit", "local",
                    "export", "readonly", "declare", "typeset", "unset", "true", "false",
                ][..],
                &[][..],
                "#", "", "", &['"', '\''][..], false,
            ),
            Language::Toml => (
                &["true", "false"][..],
                &[][..],
                "#", "", "", &['"', '\''][..], false,
            ),
            Language::Json => (
                &["true", "false", "null"][..],
                &[][..],
                "", "", "", &['"'][..], false,
            ),
            Language::Yaml => (
                &["true", "false", "null", "yes", "no"][..],
                &[][..],
                "#", "", "", &['"', '\''][..], false,
            ),
            Language::Markdown => (
                &[][..],
                &[][..],
                "", "", "", &['`'][..], false,
            ),
            Language::Html => (
                &[][..],
                &[][..],
                "", "<!--", "-->", &['"', '\''][..], false,
            ),
            Language::Css => (
                &[
                    "color", "background", "margin", "padding", "border", "display",
                    "position", "width", "height", "font", "text", "flex", "grid",
                    "overflow", "opacity", "transition", "animation",
                ][..],
                &["px", "em", "rem", "%", "vh", "vw", "auto", "none", "inherit"][..],
                "//", "/*", "*/", &['"', '\''][..], false,
            ),
            Language::Plain => (
                &[][..], &[][..], "", "", "", &[][..], false,
            ),
        };

        Self {
            lang,
            keywords,
            types,
            single_comment: single,
            multi_comment_start: mstart,
            multi_comment_end: mend,
            string_chars: schars,
            has_preprocessor: preproc,
        }
    }

    /// Highlight a single line.  `in_block_comment` indicates whether we are
    /// inside a multi-line comment from a previous line.
    pub fn highlight_line(&self, line: &str, in_block_comment: &mut bool) -> Vec<Span> {
        let mut spans = Vec::new();
        let chars: Vec<char> = line.chars().collect();
        let len = chars.len();
        let mut i = 0;

        if *in_block_comment {
            // Look for the end of the block comment.
            if let Some(pos) = self.find_str(&chars, i, self.multi_comment_end) {
                let end = pos + self.multi_comment_end.chars().count();
                spans.push(Span { start: 0, end, slot: Slot::Comment });
                *in_block_comment = false;
                i = end;
            } else {
                spans.push(Span { start: 0, end: len, slot: Slot::Comment });
                return spans;
            }
        }

        while i < len {
            // Single-line comment
            if !self.single_comment.is_empty() && self.match_str(&chars, i, self.single_comment) {
                spans.push(Span { start: i, end: len, slot: Slot::Comment });
                break;
            }

            // Multi-line comment start
            if !self.multi_comment_start.is_empty()
                && self.match_str(&chars, i, self.multi_comment_start)
            {
                let start = i;
                let mlen = self.multi_comment_start.chars().count();
                if let Some(pos) = self.find_str(&chars, i + mlen, self.multi_comment_end) {
                    let end = pos + self.multi_comment_end.chars().count();
                    spans.push(Span { start, end, slot: Slot::Comment });
                    i = end;
                } else {
                    spans.push(Span { start, end: len, slot: Slot::Comment });
                    *in_block_comment = true;
                    break;
                }
                continue;
            }

            // Preprocessor directive (C)
            if self.has_preprocessor && i == 0 && chars[i] == '#' {
                spans.push(Span { start: 0, end: len, slot: Slot::Preprocessor });
                break;
            }

            // String literal
            if self.string_chars.contains(&chars[i]) {
                let quote = chars[i];
                let start = i;
                i += 1;
                while i < len {
                    if chars[i] == '\\' && i + 1 < len {
                        i += 2; // skip escaped char
                        continue;
                    }
                    if chars[i] == quote {
                        i += 1;
                        break;
                    }
                    i += 1;
                }
                spans.push(Span { start, end: i, slot: Slot::String });
                continue;
            }

            // Number
            if chars[i].is_ascii_digit() {
                let start = i;
                while i < len && (chars[i].is_ascii_digit() || chars[i] == '.' || chars[i] == 'x' || chars[i] == 'X' || chars[i] == 'a'..='f' || chars[i] == 'A'..='F') {
                    i += 1;
                }
                spans.push(Span { start, end: i, slot: Slot::Number });
                continue;
            }

            // Identifier / keyword
            if chars[i].is_alphabetic() || chars[i] == '_' {
                let start = i;
                while i < len && (chars[i].is_alphanumeric() || chars[i] == '_') {
                    i += 1;
                }
                let word: String = chars[start..i].iter().collect();
                let slot = if self.keywords.contains(&word.as_str()) {
                    Slot::Keyword
                } else if self.types.contains(&word.as_str()) {
                    Slot::Type
                } else if i < len && chars[i] == '(' {
                    Slot::Function
                } else {
                    i = start; // not a special token, rewind
                    i += 1;
                    continue;
                };
                spans.push(Span { start, end: i, slot });
                continue;
            }

            i += 1;
        }

        spans
    }

    fn match_str(&self, chars: &[char], pos: usize, s: &str) -> bool {
        let s_chars: Vec<char> = s.chars().collect();
        if pos + s_chars.len() > chars.len() {
            return false;
        }
        chars[pos..pos + s_chars.len()] == s_chars[..]
    }

    fn find_str(&self, chars: &[char], start: usize, s: &str) -> Option<usize> {
        let s_chars: Vec<char> = s.chars().collect();
        if s_chars.is_empty() {
            return None;
        }
        for i in start..=chars.len().saturating_sub(s_chars.len()) {
            if chars[i..i + s_chars.len()] == s_chars[..] {
                return Some(i);
            }
        }
        None
    }

    pub fn language(&self) -> Language {
        self.lang
    }
}

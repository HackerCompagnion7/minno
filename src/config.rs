//! Configuration management.
//!
//! Loads and saves user preferences from a simple key=value file
//! located at `$HOME/.config/minno/config` or the path set by
//! `$MINNO_CONFIG`.  On Termux the default resolves to
//! `$HOME/.config/minno/config`.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

/// Editor configuration.
#[derive(Debug, Clone)]
pub struct Config {
    /// Use dark theme by default.
    pub dark_theme: bool,
    /// Show line numbers by default.
    pub line_numbers: bool,
    /// Tab width in spaces.
    pub tab_width: usize,
    /// Use spaces instead of tabs.
    pub soft_tabs: bool,
    /// Auto-indent on newline.
    pub auto_indent: bool,
    /// Maximum undo history (0 = unlimited).
    pub max_undo: usize,
    /// Scroll margin (lines kept visible above/below cursor).
    pub scroll_margin: usize,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            dark_theme: true,
            line_numbers: false,
            tab_width: 4,
            soft_tabs: true,
            auto_indent: true,
            max_undo: 0,
            scroll_margin: 3,
        }
    }
}

impl Config {
    /// Load configuration from disk.  Missing file returns defaults.
    pub fn load() -> Self {
        let path = Self::config_path();
        if !path.exists() {
            return Self::default();
        }

        let content = match fs::read_to_string(&path) {
            Ok(c) => c,
            Err(_) => return Self::default(),
        };

        let mut cfg = Self::default();
        let map = Self::parse_kv(&content);

        if let Some(v) = map.get("dark_theme") {
            cfg.dark_theme = v == "true";
        }
        if let Some(v) = map.get("line_numbers") {
            cfg.line_numbers = v == "true";
        }
        if let Some(v) = map.get("tab_width") {
            if let Ok(n) = v.parse::<usize>() {
                cfg.tab_width = n.clamp(1, 16);
            }
        }
        if let Some(v) = map.get("soft_tabs") {
            cfg.soft_tabs = v == "true";
        }
        if let Some(v) = map.get("auto_indent") {
            cfg.auto_indent = v == "true";
        }
        if let Some(v) = map.get("max_undo") {
            if let Ok(n) = v.parse::<usize>() {
                cfg.max_undo = n;
            }
        }
        if let Some(v) = map.get("scroll_margin") {
            if let Ok(n) = v.parse::<usize>() {
                cfg.scroll_margin = n.clamp(0, 20);
            }
        }

        cfg
    }

    /// Save the current configuration to disk.
    pub fn save(&self) -> std::io::Result<()> {
        let path = Self::config_path();
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }

        let content = format!(
            "dark_theme={}\n\
             line_numbers={}\n\
             tab_width={}\n\
             soft_tabs={}\n\
             auto_indent={}\n\
             max_undo={}\n\
             scroll_margin={}\n",
            self.dark_theme,
            self.line_numbers,
            self.tab_width,
            self.soft_tabs,
            self.auto_indent,
            self.max_undo,
            self.scroll_margin,
        );

        fs::write(&path, content)
    }

    fn config_path() -> PathBuf {
        if let Ok(p) = std::env::var("MINNO_CONFIG") {
            return PathBuf::from(p);
        }
        let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
        PathBuf::from(home)
            .join(".config")
            .join("minno")
            .join("config")
    }

    /// Parse simple key=value lines, ignoring comments (#).
    fn parse_kv(content: &str) -> HashMap<String, String> {
        let mut map = HashMap::new();
        for line in content.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if let Some((k, v)) = line.split_once('=') {
                map.insert(k.trim().to_string(), v.trim().to_string());
            }
        }
        map
    }
}

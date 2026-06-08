//! Text buffer with undo/redo support.
//!
//! Uses a simple line-based storage (Vec<String>) which is efficient
//! enough for files up to several megabytes.  Each edit generates a
//! reversible command stored in the undo stack.

use std::fs;
use std::path::{Path, PathBuf};

/// A single reversible edit action.
#[derive(Debug, Clone)]
pub enum Action {
    InsertChar { row: usize, col: usize, ch: char },
    DeleteChar { row: usize, col: usize, ch: char },
    InsertNewline { row: usize, col: usize },
    DeleteNewline { row: usize, col: usize, next_line: String },
    InsertLine { row: usize, line: String },
    DeleteLine { row: usize, line: String },
}

/// The main text buffer.
pub struct Buffer {
    /// File path on disk (empty if new/unsaved).
    pub path: PathBuf,
    /// One String per logical line (no trailing '\n').
    lines: Vec<String>,
    /// Undo stack.
    undo_stack: Vec<Action>,
    /// Redo stack (cleared on new edits).
    redo_stack: Vec<Action>,
    /// Whether the buffer has unsaved modifications.
    pub dirty: bool,
    /// Encoding flag – always UTF-8 for now.
    pub encoding: &'static str,
}

impl Buffer {
    /// Create a new empty buffer.
    pub fn new() -> Self {
        Self {
            path: PathBuf::new(),
            lines: vec![String::new()],
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            dirty: false,
            encoding: "UTF-8",
        }
    }

    /// Load a file from disk.  Returns an empty buffer if the file
    /// does not exist (new file scenario).
    pub fn open(path: &Path) -> io::Result<Self> {
        let text = if path.exists() {
            fs::read_to_string(path)?
        } else {
            String::new()
        };

        let lines: Vec<String> = if text.is_empty() {
            vec![String::new()]
        } else {
            text.split('\n')
                .map(|l| {
                    // Strip trailing \r for Windows line endings.
                    l.strip_suffix('\r').unwrap_or(l).to_string()
                })
                .collect()
        };

        Ok(Self {
            path: path.to_path_buf(),
            lines,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            dirty: false,
            encoding: "UTF-8",
        })
    }

    /// Save the buffer to its associated path.
    pub fn save(&mut self) -> io::Result<()> {
        self.save_as(&self.path)
    }

    /// Save the buffer to a specific path.
    pub fn save_as(&mut self, path: &Path) -> io::Result<()> {
        let content = self.lines.join("\n");
        fs::write(path, content)?;
        self.path = path.to_path_buf();
        self.dirty = false;
        Ok(())
    }

    // ── Read operations ───────────────────────────────────

    /// Number of lines in the buffer.
    pub fn line_count(&self) -> usize {
        self.lines.len()
    }

    /// Get a reference to a line.  Returns an empty string ref for
    /// out-of-bounds indices.
    pub fn line(&self, row: usize) -> &str {
        self.lines.get(row).map(|s| s.as_str()).unwrap_or("")
    }

    /// Character length of a specific line.
    pub fn line_len(&self, row: usize) -> usize {
        self.lines.get(row).map(|l| l.len()).unwrap_or(0)
    }

    /// Total character count in the buffer.
    pub fn total_chars(&self) -> usize {
        self.lines.iter().map(|l| l.len()).sum::<usize>() + self.lines.len().saturating_sub(1)
    }

    /// File name for display purposes.
    pub fn filename(&self) -> &str {
        self.path
            .file_name()
            .map(|f| f.to_string_lossy().into_owned())
            .as_deref()
            .unwrap_or("[Nuevo Archivo]")
    }

    /// Whether the file has a path set.
    pub fn has_path(&self) -> bool {
        !self.path.as_os_str().is_empty()
    }

    // ── Edit operations (all push to undo stack) ─────────

    /// Insert a character at (row, col).
    pub fn insert_char(&mut self, row: usize, col: usize, ch: char) {
        if row >= self.lines.len() {
            return;
        }
        let line = &mut self.lines[row];
        let col = col.min(line.len());
        line.insert(col, ch);
        self.undo_stack.push(Action::InsertChar { row, col, ch });
        self.redo_stack.clear();
        self.dirty = true;
    }

    /// Delete the character before (row, col) – like Backspace.
    pub fn delete_char_before(&mut self, row: usize, col: usize) {
        if col == 0 {
            // Merge with previous line.
            if row == 0 {
                return;
            }
            let prev_len = self.lines[row - 1].len();
            let next_line = self.lines[row].clone();
            self.lines[row - 1].push_str(&next_line);
            self.lines.remove(row);
            self.undo_stack.push(Action::DeleteNewline {
                row: row - 1,
                col: prev_len,
                next_line,
            });
        } else if row < self.lines.len() && col <= self.lines[row].len() {
            let ch = self.lines[row].remove(col - 1);
            self.undo_stack.push(Action::DeleteChar { row, col: col - 1, ch });
        }
        self.redo_stack.clear();
        self.dirty = true;
    }

    /// Delete the character at (row, col) – like Delete key.
    pub fn delete_char_at(&mut self, row: usize, col: usize) {
        if row >= self.lines.len() {
            return;
        }
        if col < self.lines[row].len() {
            let ch = self.lines[row].remove(col);
            self.undo_stack.push(Action::DeleteChar { row, col, ch });
        } else if row + 1 < self.lines.len() {
            // Join with next line.
            let next_line = self.lines[row + 1].clone();
            self.lines[row].push_str(&next_line);
            self.lines.remove(row + 1);
            self.undo_stack.push(Action::DeleteNewline { row, col, next_line });
        }
        self.redo_stack.clear();
        self.dirty = true;
    }

    /// Insert a newline at (row, col).
    pub fn insert_newline(&mut self, row: usize, col: usize) {
        if row >= self.lines.len() {
            return;
        }
        let col = col.min(self.lines[row].len());
        let right: String = self.lines[row].drain(col..).collect();
        self.lines.insert(row + 1, right);
        self.undo_stack.push(Action::InsertNewline { row, col });
        self.redo_stack.clear();
        self.dirty = true;
    }

    // ── Undo / Redo ──────────────────────────────────────

    /// Undo the last action.  Returns true if successful.
    pub fn undo(&mut self) -> bool {
        let action = match self.undo_stack.pop() {
            Some(a) => a,
            None => return false,
        };

        match action {
            Action::InsertChar { row, col, ch } => {
                self.lines[row].remove(col);
            }
            Action::DeleteChar { row, col, ch } => {
                self.lines[row].insert(col, ch);
            }
            Action::InsertNewline { row, col } => {
                let right = self.lines[row + 1].clone();
                self.lines[row].push_str(&right);
                self.lines.remove(row + 1);
            }
            Action::DeleteNewline { row, col, next_line } => {
                let left: String = self.lines[row].drain(col..).collect();
                self.lines.insert(row + 1, format!("{}{}", left, next_line));
            }
            Action::InsertLine { row, ref line } => {
                self.lines.remove(row);
            }
            Action::DeleteLine { row, ref line } => {
                self.lines.insert(row, line.clone());
            }
        }

        self.redo_stack.push(action);
        self.dirty = true;
        true
    }

    /// Redo the last undone action.  Returns true if successful.
    pub fn redo(&mut self) -> bool {
        let action = match self.redo_stack.pop() {
            Some(a) => a,
            None => return false,
        };

        match action.clone() {
            Action::InsertChar { row, col, ch } => {
                self.lines[row].insert(col, ch);
            }
            Action::DeleteChar { row, col, ch } => {
                self.lines[row].remove(col);
            }
            Action::InsertNewline { row, col } => {
                let right: String = self.lines[row].drain(col..).collect();
                self.lines.insert(row + 1, right);
            }
            Action::DeleteNewline { row, col, next_line } => {
                self.lines[row].push_str(&next_line);
                self.lines.remove(row + 1);
            }
            Action::InsertLine { row, ref line } => {
                self.lines.insert(row, line.clone());
            }
            Action::DeleteLine { row, ref line } => {
                self.lines.remove(row);
            }
        }

        self.undo_stack.push(action);
        self.dirty = true;
        true
    }

    /// Can we undo?
    pub fn can_undo(&self) -> bool {
        !self.undo_stack.is_empty()
    }

    /// Can we redo?
    pub fn can_redo(&self) -> bool {
        !self.redo_stack.is_empty()
    }
}

use std::io;

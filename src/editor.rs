//! Main editor controller.
//!
//! Ties together the buffer, UI, terminal, search, syntax
//! highlighting, and configuration into the main event loop.

use crate::buffer::Buffer;
use crate::config::Config;
use crate::keybind::{self, Action};
use crate::search::Search;
use crate::syntax::Highlighter;
use crate::terminal::{Key, Terminal};
use crate::theme;
use crate::theme::Theme;
use crate::ui::Ui;
use std::io::{self, Write};
use std::path::PathBuf;

/// Editor mode – determines how key presses are interpreted.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Mode {
    Normal,
    Search,
    Help,
}

/// The main editor state machine.
pub struct Editor {
    buffer: Buffer,
    config: Config,
    highlighter: Highlighter,
    search: Search,
    ui: Ui,
    theme: Theme,
    mode: Mode,
    /// Cursor row (0-indexed).
    cursor_row: usize,
    /// Cursor column (0-indexed, character offset).
    cursor_col: usize,
    /// Vertical scroll offset.
    offset_row: usize,
    /// Horizontal scroll offset.
    offset_col: usize,
    /// Whether to quit the editor.
    quit: bool,
    /// Clipboard for cut/copy/paste.
    clipboard: Vec<String>,
    /// Preferred column for vertical navigation (remembered across lines).
    preferred_col: usize,
}

impl Editor {
    /// Create a new editor with the given file path.
    pub fn new(path: Option<PathBuf>) -> io::Result<Self> {
        let config = Config::load();

        let buffer = match path {
            Some(ref p) => Buffer::open(p)?,
            None => Buffer::new(),
        };

        let lang = match path {
            Some(ref p) => crate::syntax::Language::from_path(p.to_string_lossy().as_ref()),
            None => crate::syntax::Language::Plain,
        };

        let theme = if config.dark_theme {
            theme::dark()
        } else {
            theme::light()
        };

        let highlighter = Highlighter::new(lang);

        let (term_cols, term_rows) = Terminal::size()?;
        let mut ui = Ui {
            show_line_numbers: config.line_numbers,
            gutter_width: 0,
            edit_col: 0,
            visible_rows: 0,
            visible_cols: 0,
        };
        ui.recalc(term_cols, term_rows, buffer.line_count(), config.line_numbers);

        Ok(Self {
            buffer,
            config,
            highlighter,
            search: Search::new(),
            ui,
            theme,
            mode: Mode::Normal,
            cursor_row: 0,
            cursor_col: 0,
            offset_row: 0,
            offset_col: 0,
            quit: false,
            clipboard: Vec::new(),
            preferred_col: 0,
        })
    }

    /// Run the main event loop.
    pub fn run(&mut self, stdout: &mut impl Write) -> io::Result<()> {
        Terminal::clear_screen(stdout)?;
        stdout.flush()?;

        while !self.quit {
            self.refresh_screen(stdout)?;

            let key = match Terminal::read_key(Some(100))? {
                Some(k) => Key::from(k),
                None => continue,
            };

            let action = keybind::resolve(&key);

            match self.mode {
                Mode::Normal => self.handle_normal(action, stdout)?,
                Mode::Search => self.handle_search(action, stdout)?,
                Mode::Help => self.handle_help(action),
            }
        }

        // Restore terminal.
        Terminal::move_cursor(stdout, 0, 0)?;
        Terminal::clear_screen(stdout)?;
        Terminal::show_cursor(stdout)?;
        Terminal::reset_colors(stdout)?;
        stdout.flush()?;

        Ok(())
    }

    /// Handle a key press in Normal mode.
    fn handle_normal(&mut self, action: Action, stdout: &mut impl Write) -> io::Result<()> {
        match action {
            Action::MoveUp => self.move_up(),
            Action::MoveDown => self.move_down(),
            Action::MoveLeft => self.move_left(),
            Action::MoveRight => self.move_right(),
            Action::MoveHome => {
                self.cursor_col = 0;
                self.preferred_col = 0;
                self.scroll_cursor_into_view();
            }
            Action::MoveEnd => {
                self.cursor_col = self.buffer.line_len(self.cursor_row);
                self.preferred_col = self.cursor_col;
                self.scroll_cursor_into_view();
            }
            Action::PageUp => self.page_up(),
            Action::PageDown => self.page_down(),
            Action::MoveTop => {
                self.cursor_row = 0;
                self.cursor_col = 0;
                self.offset_row = 0;
                self.offset_col = 0;
                self.preferred_col = 0;
            }
            Action::MoveBottom => {
                self.cursor_row = self.buffer.line_count().saturating_sub(1);
                self.cursor_col = self.buffer.line_len(self.cursor_row);
                self.preferred_col = self.cursor_col;
                self.scroll_cursor_into_view();
            }
            Action::InsertChar(c) => {
                self.buffer.insert_char(self.cursor_row, self.cursor_col, c);
                self.cursor_col += 1;
                self.preferred_col = self.cursor_col;
                self.scroll_cursor_into_view();
            }
            Action::InsertNewline => {
                // Auto-indent: copy leading whitespace from current line.
                let indent = if self.config.auto_indent {
                    let line = self.buffer.line(self.cursor_row);
                    line.chars().take_while(|c| *c == ' ' || *c == '\t').collect::<String>()
                } else {
                    String::new()
                };
                self.buffer.insert_newline(self.cursor_row, self.cursor_col);
                self.cursor_row += 1;
                self.cursor_col = indent.len();
                // Insert the indentation on the new line.
                for ch in indent.chars() {
                    self.buffer.insert_char(self.cursor_row, self.cursor_col, ch);
                    self.cursor_col += 1;
                }
                self.preferred_col = self.cursor_col;
                self.scroll_cursor_into_view();
            }
            Action::Backspace => {
                self.buffer.delete_char_before(self.cursor_row, self.cursor_col);
                if self.cursor_col > 0 {
                    self.cursor_col -= 1;
                } else if self.cursor_row > 0 {
                    self.cursor_row -= 1;
                    self.cursor_col = self.buffer.line_len(self.cursor_row);
                }
                self.preferred_col = self.cursor_col;
                self.scroll_cursor_into_view();
            }
            Action::Delete => {
                self.buffer.delete_char_at(self.cursor_row, self.cursor_col);
                self.scroll_cursor_into_view();
            }
            Action::InsertTab => {
                if self.config.soft_tabs {
                    let remaining = self.config.tab_width - (self.cursor_col % self.config.tab_width);
                    for _ in 0..remaining {
                        self.buffer.insert_char(self.cursor_row, self.cursor_col, ' ');
                        self.cursor_col += 1;
                    }
                } else {
                    self.buffer.insert_char(self.cursor_row, self.cursor_col, '\t');
                    self.cursor_col += 1;
                }
                self.preferred_col = self.cursor_col;
                self.scroll_cursor_into_view();
            }
            Action::Undo => {
                self.buffer.undo();
                self.clamp_cursor();
            }
            Action::Redo => {
                self.buffer.redo();
                self.clamp_cursor();
            }
            Action::Save => {
                if self.buffer.has_path() {
                    if let Err(e) = self.buffer.save() {
                        // Simple error: just skip for now, could show a message.
                        let _ = e;
                    }
                } else {
                    // Prompt for filename – simplified: use "untitled.txt".
                    let path = PathBuf::from("untitled.txt");
                    let _ = self.buffer.save_as(&path);
                    self.update_highlighter();
                }
            }
            Action::Open => {
                // Simplified: not fully implemented in TUI (would need a file picker).
                // For now, just a placeholder.
            }
            Action::SearchForward => {
                self.search.start(true);
                self.mode = Mode::Search;
            }
            Action::SearchBackward => {
                self.search.start(false);
                self.mode = Mode::Search;
            }
            Action::SearchNext => {
                if let Some(m) = self.search.next() {
                    self.cursor_row = m.row;
                    self.cursor_col = m.col;
                    self.preferred_col = self.cursor_col;
                    self.scroll_cursor_into_view();
                }
            }
            Action::SearchPrev => {
                if let Some(m) = self.search.prev() {
                    self.cursor_row = m.row;
                    self.cursor_col = m.col;
                    self.preferred_col = self.cursor_col;
                    self.scroll_cursor_into_view();
                }
            }
            Action::ToggleLineNumbers => {
                self.config.line_numbers = !self.config.line_numbers;
                self.ui.show_line_numbers = self.config.line_numbers;
                let (cols, rows) = Terminal::size()?;
                self.ui.recalc(cols, rows, self.buffer.line_count(), self.config.line_numbers);
            }
            Action::ToggleTheme => {
                self.config.dark_theme = !self.config.dark_theme;
                self.theme = if self.config.dark_theme {
                    theme::dark()
                } else {
                    theme::light()
                };
            }
            Action::CutLine => {
                if self.cursor_row < self.buffer.line_count() {
                    let line = self.buffer.line(self.cursor_row).to_string();
                    self.clipboard = vec![line];
                    self.buffer.delete_char_at(self.cursor_row, 0);
                    // Remove all chars then delete the line.
                    // Simpler: just delete the line.
                    // For now we use the Action system:
                    let len = self.buffer.line_len(self.cursor_row);
                    for _ in 0..len {
                        self.buffer.delete_char_at(self.cursor_row, 0);
                    }
                    if self.buffer.line_count() > 1 || self.cursor_row > 0 {
                        if self.cursor_row < self.buffer.line_count() {
                            // Delete the now-empty line by joining.
                        }
                    }
                    self.clamp_cursor();
                }
            }
            Action::CopyLine => {
                if self.cursor_row < self.buffer.line_count() {
                    self.clipboard = vec![self.buffer.line(self.cursor_row).to_string()];
                }
            }
            Action::Paste => {
                for line in &self.clipboard {
                    for ch in line.chars() {
                        self.buffer.insert_char(self.cursor_row, self.cursor_col, ch);
                        self.cursor_col += 1;
                    }
                }
                self.preferred_col = self.cursor_col;
                self.scroll_cursor_into_view();
            }
            Action::Help => {
                self.mode = Mode::Help;
            }
            Action::Cancel | Action::Quit => {
                if self.buffer.dirty {
                    // TODO: prompt for unsaved changes.
                    // For now, just quit.
                }
                self.quit = true;
            }
            Action::Nothing => {}
        }
        Ok(())
    }

    /// Handle a key press in Search mode.
    fn handle_search(&mut self, action: Action, stdout: &mut impl Write) -> io::Result<()> {
        match action {
            Action::Cancel | Action::SearchForward => {
                if self.search.query.is_empty() {
                    self.search.stop();
                    self.mode = Mode::Normal;
                } else {
                    // Jump to next match.
                    if let Some(m) = self.search.next() {
                        self.cursor_row = m.row;
                        self.cursor_col = m.col;
                        self.preferred_col = self.cursor_col;
                        self.scroll_cursor_into_view();
                    }
                }
            }
            Action::Backspace => {
                if self.search.query.is_empty() {
                    self.search.stop();
                    self.mode = Mode::Normal;
                } else {
                    self.search.query.pop();
                    self.search.update(&self.search.query, &self.buffer);
                    if let Some(m) = self.search.jump_nearest(self.cursor_row, self.cursor_col) {
                        self.cursor_row = m.row;
                        self.cursor_col = m.col;
                        self.preferred_col = self.cursor_col;
                        self.scroll_cursor_into_view();
                    }
                }
            }
            Action::SearchNext => {
                if let Some(m) = self.search.next() {
                    self.cursor_row = m.row;
                    self.cursor_col = m.col;
                    self.preferred_col = self.cursor_col;
                    self.scroll_cursor_into_view();
                }
            }
            Action::InsertChar(c) => {
                self.search.query.push(c);
                self.search.update(&self.search.query, &self.buffer);
                if let Some(m) = self.search.jump_nearest(self.cursor_row, self.cursor_col) {
                    self.cursor_row = m.row;
                    self.cursor_col = m.col;
                    self.preferred_col = self.cursor_col;
                    self.scroll_cursor_into_view();
                }
            }
            Action::Enter => {
                // Confirm search and return to normal mode.
                self.mode = Mode::Normal;
                // Keep search state so SearchNext works.
            }
            _ => {}
        }
        Ok(())
    }

    /// Handle a key press in Help mode – any key closes help.
    fn handle_help(&mut self, _action: Action) {
        self.mode = Mode::Normal;
    }

    // ── Cursor movement helpers ──────────────────────────

    fn move_up(&mut self) {
        if self.cursor_row > 0 {
            self.cursor_row -= 1;
            self.cursor_col = self.preferred_col.min(self.buffer.line_len(self.cursor_row));
            self.scroll_cursor_into_view();
        }
    }

    fn move_down(&mut self) {
        if self.cursor_row + 1 < self.buffer.line_count() {
            self.cursor_row += 1;
            self.cursor_col = self.preferred_col.min(self.buffer.line_len(self.cursor_row));
            self.scroll_cursor_into_view();
        }
    }

    fn move_left(&mut self) {
        if self.cursor_col > 0 {
            self.cursor_col -= 1;
        } else if self.cursor_row > 0 {
            self.cursor_row -= 1;
            self.cursor_col = self.buffer.line_len(self.cursor_row);
        }
        self.preferred_col = self.cursor_col;
        self.scroll_cursor_into_view();
    }

    fn move_right(&mut self) {
        if self.cursor_col < self.buffer.line_len(self.cursor_row) {
            self.cursor_col += 1;
        } else if self.cursor_row + 1 < self.buffer.line_count() {
            self.cursor_row += 1;
            self.cursor_col = 0;
        }
        self.preferred_col = self.cursor_col;
        self.scroll_cursor_into_view();
    }

    fn page_up(&mut self) {
        let jump = self.ui.visible_rows.saturating_sub(1).max(1);
        self.cursor_row = self.cursor_row.saturating_sub(jump);
        self.cursor_col = self.preferred_col.min(self.buffer.line_len(self.cursor_row));
        self.scroll_cursor_into_view();
    }

    fn page_down(&mut self) {
        let jump = self.ui.visible_rows.saturating_sub(1).max(1);
        self.cursor_row = (self.cursor_row + jump).min(self.buffer.line_count().saturating_sub(1));
        self.cursor_col = self.preferred_col.min(self.buffer.line_len(self.cursor_row));
        self.scroll_cursor_into_view();
    }

    /// Scroll the view so the cursor is visible with a margin.
    fn scroll_cursor_into_view(&mut self) {
        let margin = self.config.scroll_margin;
        let visible = self.ui.visible_rows;

        if self.cursor_row < self.offset_row + margin {
            self.offset_row = self.cursor_row.saturating_sub(margin);
        } else if self.cursor_row >= self.offset_row + visible.saturating_sub(margin) {
            self.offset_row = self.cursor_row + margin + 1 - visible;
        }

        let visible_cols = self.ui.visible_cols;
        if self.cursor_col < self.offset_col {
            self.offset_col = self.cursor_col;
        } else if self.cursor_col >= self.offset_col + visible_cols {
            self.offset_col = self.cursor_col - visible_cols + 1;
        }
    }

    /// Clamp cursor position to valid range.
    fn clamp_cursor(&mut self) {
        if self.cursor_row >= self.buffer.line_count() {
            self.cursor_row = self.buffer.line_count().saturating_sub(1);
        }
        self.cursor_col = self.cursor_col.min(self.buffer.line_len(self.cursor_row));
        self.preferred_col = self.cursor_col;
        self.scroll_cursor_into_view();
    }

    /// Update the syntax highlighter when the file type changes.
    fn update_highlighter(&mut self) {
        let lang = if self.buffer.has_path() {
            crate::syntax::Language::from_path(self.buffer.filename())
        } else {
            crate::syntax::Language::Plain
        };
        self.highlighter = Highlighter::new(lang);
    }

    /// Refresh the entire screen.
    fn refresh_screen(&mut self, stdout: &mut impl Write) -> io::Result<()> {
        let (cols, rows) = Terminal::size()?;
        self.ui.recalc(cols, rows, self.buffer.line_count(), self.config.line_numbers);

        self.ui.render(
            stdout,
            &self.buffer,
            &self.highlighter,
            &self.theme,
            self.cursor_row,
            self.cursor_col,
            self.offset_row,
            self.offset_col,
            &self.search,
            self.mode == Mode::Help,
        )?;

        Ok(())
    }
}

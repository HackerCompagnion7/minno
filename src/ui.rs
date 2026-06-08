//! User interface renderer.
//!
//! Draws the title bar, edit area with syntax highlighting,
//! line numbers, status bar, and help/shortcut bar.  All output
//! goes through the Terminal abstraction so it works on any
//! ANSI-compatible terminal including Termux.

use crate::buffer::Buffer;
use crate::search::{Match, Search};
use crate::syntax::{Highlighter, Span};
use crate::terminal::Terminal;
use crate::theme::{Slot, Theme};
use crossterm::style::Color;
use std::io::Write;

/// The full UI layout calculator and renderer.
pub struct Ui {
    /// Whether line numbers are shown.
    pub show_line_numbers: bool,
    /// Width of the line-number gutter in characters.
    pub gutter_width: usize,
    /// Column where the edit area starts.
    pub edit_col: usize,
    /// Number of visible rows in the edit area.
    pub visible_rows: usize,
    /// Number of visible columns in the edit area.
    pub visible_cols: usize,
}

impl Ui {
    /// Recalculate layout dimensions based on terminal size and settings.
    pub fn recalc(&mut self, term_cols: u16, term_rows: u16, line_count: usize, show_linenums: bool) {
        self.show_line_numbers = show_linenums;
        let cols = term_cols as usize;
        let rows = term_rows as usize;

        // Title bar = 1 row, Status bar = 1 row, Help bar = 1 row
        self.visible_rows = rows.saturating_sub(3);

        if show_linenums {
            // Width needed: "XXXX │ " where XXXX is the widest line number.
            let digits = format!("{}", line_count.max(1)).len().max(3);
            self.gutter_width = digits + 2; // digits + " │"
            self.edit_col = self.gutter_width;
        } else {
            self.gutter_width = 0;
            self.edit_col = 0;
        }

        self.visible_cols = cols.saturating_sub(self.edit_col);
    }

    /// Render the entire screen.
    pub fn render(
        &self,
        stdout: &mut impl Write,
        buffer: &Buffer,
        highlighter: &Highlighter,
        theme: &Theme,
        cursor_row: usize,
        cursor_col: usize,
        offset_row: usize,
        offset_col: usize,
        search: &Search,
        help_visible: bool,
    ) -> std::io::Result<()> {
        let (term_cols, term_rows) = Terminal::size()?;

        // ── Title bar ─────────────────────────────────────
        self.draw_title_bar(stdout, buffer, theme, term_cols)?;

        // ── Edit area ─────────────────────────────────────
        self.draw_edit_area(
            stdout, buffer, highlighter, theme,
            cursor_row, cursor_col, offset_row, offset_col,
            search, term_cols, term_rows,
        )?;

        // ── Status bar ────────────────────────────────────
        let status_row = term_rows.saturating_sub(2);
        self.draw_status_bar(
            stdout, buffer, theme, term_cols,
            cursor_row, cursor_col, search, status_row,
        )?;

        // ── Help / Shortcut bar ───────────────────────────
        let help_row = term_rows.saturating_sub(1);
        if help_visible {
            self.draw_help_screen(stdout, theme, term_cols, help_row)?;
        } else {
            self.draw_shortcut_bar(stdout, theme, term_cols, help_row)?;
        }

        // ── Position the cursor ───────────────────────────
        let screen_row = (cursor_row - offset_row) as u16 + 1; // +1 for title bar
        let screen_col = (cursor_col - offset_col) as u16 + self.edit_col as u16;
        Terminal::move_cursor(stdout, screen_row.min(term_rows.saturating_sub(2)), screen_col.min(term_cols.saturating_sub(1)))?;
        Terminal::show_cursor(stdout)?;
        Terminal::flush(stdout)?;

        Ok(())
    }

    /// Title bar with filename and indicator.
    fn draw_title_bar(
        &self,
        stdout: &mut impl Write,
        buffer: &Buffer,
        theme: &Theme,
        term_cols: u16,
    ) -> std::io::Result<()> {
        Terminal::move_cursor(stdout, 0, 0)?;
        Terminal::set_colors(stdout, theme.fg(Slot::TitleFg), theme.bg(Slot::TitleBg))?;

        let modified = if buffer.dirty { " [+]" } else { "" };
        let lang = match highlighter.language() {
            crate::syntax::Language::Rust => "Rust",
            crate::syntax::Language::C => "C",
            crate::syntax::Language::Python => "Python",
            crate::syntax::Language::JavaScript => "JS",
            crate::syntax::Language::Go => "Go",
            crate::syntax::Language::Shell => "Shell",
            crate::syntax::Language::Toml => "TOML",
            crate::syntax::Language::Json => "JSON",
            crate::syntax::Language::Yaml => "YAML",
            crate::syntax::Language::Markdown => "Markdown",
            crate::syntax::Language::Html => "HTML",
            crate::syntax::Language::Css => "CSS",
            crate::syntax::Language::Plain => "Plain",
        };
        let title = format!("  Minno  {}  {}{} ", buffer.filename(), lang, modified);
        let padded = self.pad_to_width(&title, term_cols as usize);
        Terminal::write_str(stdout, &padded)?;
        Terminal::reset_colors(stdout)?;
        Ok(())
    }

    /// The main editing area with optional line numbers and syntax highlighting.
    fn draw_edit_area(
        &self,
        stdout: &mut impl Write,
        buffer: &Buffer,
        highlighter: &Highlighter,
        theme: &Theme,
        cursor_row: usize,
        cursor_col: usize,
        offset_row: usize,
        offset_col: usize,
        search: &Search,
        term_cols: u16,
        term_rows: u16,
    ) -> std::io::Result<()> {
        let edit_rows = term_rows.saturating_sub(3) as usize; // title + status + shortcuts

        // Pre-compute search matches per visible line for highlighting.
        let mut block_comment = false;
        // Walk through lines from the beginning to track block comment state.
        for i in 0..offset_row {
            highlighter.highlight_line(buffer.line(i), &mut block_comment);
        }

        for screen_row in 0..edit_rows {
            let row = offset_row + screen_row;
            Terminal::move_cursor(stdout, (screen_row + 1) as u16, 0)?;

            // Set edit area background for the entire line.
            let bg = if row == cursor_row {
                theme.bg(Slot::CurrentLineBg)
            } else {
                theme.bg(Slot::EditBg)
            };
            Terminal::set_colors(stdout, theme.fg(Slot::EditFg), bg)?;

            // Line numbers.
            if self.show_line_numbers {
                if row < buffer.line_count() {
                    let num_str = format!("{:>width$}", row + 1, width = self.gutter_width - 2);
                    Terminal::set_colors(stdout, theme.fg(Slot::LineNumFg), theme.bg(Slot::EditBg))?;
                    Terminal::write_str(stdout, &num_str)?;
                    Terminal::set_colors(stdout, theme.fg(Slot::Border), bg)?;
                    Terminal::write_str(stdout, " │ ")?;
                    Terminal::set_colors(stdout, theme.fg(Slot::EditFg), bg)?;
                } else {
                    let padding = " ".repeat(self.gutter_width);
                    Terminal::write_str(stdout, &padding)?;
                }
            }

            if row < buffer.line_count() {
                let line = buffer.line(row);
                let spans = highlighter.highlight_line(line, &mut block_comment);

                // Determine the visible slice of the line.
                let chars: Vec<char> = line.chars().collect();
                let visible_start = offset_col;
                let visible_end = (offset_col + self.visible_cols).min(chars.len());

                if visible_start < chars.len() {
                    let mut col = visible_start;
                    let mut span_idx = 0;

                    while col < visible_end {
                        // Find the span that covers this column.
                        let (fg, bg_span) = self.color_for_col(col, &spans, &mut span_idx, theme, search, row);

                        Terminal::set_colors(stdout, fg, bg_span)?;

                        // Count consecutive characters with the same colour.
                        let mut end = col + 1;
                        while end < visible_end {
                            let (nfg, nbg) = self.color_for_col(end, &spans, &mut span_idx, theme, search, row);
                            if nfg != fg || nbg != bg_span {
                                break;
                            }
                            end += 1;
                        }

                        let slice: String = chars[col..end].iter().collect();
                        Terminal::write_str(stdout, &slice)?;
                        col = end;
                    }
                }

                // Pad the rest of the line with background colour.
                let written = if visible_start < chars.len() {
                    (visible_end - visible_start) // approximate, OK for padding
                } else {
                    0
                };
                let remaining = self.visible_cols.saturating_sub(written);
                if remaining > 0 {
                    Terminal::write_str(stdout, &" ".repeat(remaining))?;
                }
            } else {
                // Empty line below the file content.
                Terminal::write_str(stdout, &" ".repeat(self.visible_cols))?;
            }
        }

        Terminal::reset_colors(stdout)?;
        Ok(())
    }

    /// Determine the colour for a character at a given column.
    fn color_for_col(
        &self,
        col: usize,
        spans: &[Span],
        span_idx: &mut usize,
        theme: &Theme,
        search: &Search,
        row: usize,
    ) -> (Color, Color) {
        // Check search match first (highest priority).
        if search.active && !search.matches.is_empty() {
            for m in &search.matches {
                if m.row == row && col >= m.col && col < m.col + m.len {
                    return (theme.fg(Slot::SearchMatchBg), theme.bg(Slot::SearchMatchBg));
                }
            }
        }

        // Find the syntax span covering this column.
        while *span_idx < spans.len() && spans[*span_idx].end <= col {
            *span_idx += 1;
        }
        if *span_idx < spans.len() && spans[*span_idx].start <= col {
            let slot = spans[*span_idx].slot;
            return (theme.fg(slot), theme.bg(slot));
        }

        (theme.fg(Slot::EditFg), theme.bg(Slot::EditBg))
    }

    /// Status bar with cursor position, file info, etc.
    fn draw_status_bar(
        &self,
        stdout: &mut impl Write,
        buffer: &Buffer,
        theme: &Theme,
        term_cols: u16,
        cursor_row: usize,
        cursor_col: usize,
        search: &Search,
        row: u16,
    ) -> std::io::Result<()> {
        Terminal::move_cursor(stdout, row, 0)?;
        Terminal::set_colors(stdout, theme.fg(Slot::StatusFg), theme.bg(Slot::StatusBg))?;

        let left = if search.active {
            format!(" Buscar: {}  ({}/{})", search.query, search.current + 1, search.match_count())
        } else {
            format!(" {}:{}  {} líneas  {} caracteres",
                cursor_row + 1, cursor_col + 1,
                buffer.line_count(), buffer.total_chars())
        };

        let right = format!("{} ", buffer.encoding);
        let left_len = left.chars().count();
        let right_len = right.chars().count();
        let padding = term_cols as usize - left_len - right_len;

        let status = format!("{}{}{}", left, " ".repeat(padding), right);
        let padded = self.pad_to_width(&status, term_cols as usize);
        Terminal::write_str(stdout, &padded)?;
        Terminal::reset_colors(stdout)?;
        Ok(())
    }

    /// Shortcut bar at the bottom of the screen.
    fn draw_shortcut_bar(
        &self,
        stdout: &mut impl Write,
        theme: &Theme,
        term_cols: u16,
        row: u16,
    ) -> std::io::Result<()> {
        Terminal::move_cursor(stdout, row, 0)?;
        Terminal::set_colors(stdout, theme.fg(Slot::HelpFg), theme.bg(Slot::HelpBg))?;

        let entries = crate::keybind::shortcut_bar_entries();
        let mut bar = String::from(" ");
        for (key, label) in entries {
            bar.push_str(&format!("{}{}  ", key, label));
        }
        let padded = self.pad_to_width(&bar, term_cols as usize);
        Terminal::write_str(stdout, &padded)?;
        Terminal::reset_colors(stdout)?;
        Ok(())
    }

    /// Help screen overlay (full bottom area).
    fn draw_help_screen(
        &self,
        stdout: &mut impl Write,
        theme: &Theme,
        term_cols: u16,
        row: u16,
    ) -> std::io::Result<()> {
        Terminal::move_cursor(stdout, row, 0)?;
        Terminal::set_colors(stdout, theme.fg(Slot::HelpFg), theme.bg(Slot::HelpBg))?;
        let help = " ^G Ayuda  ^X Salir  Presiona cualquier tecla para cerrar ";
        let padded = self.pad_to_width(help, term_cols as usize);
        Terminal::write_str(stdout, &padded)?;
        Terminal::reset_colors(stdout)?;
        Ok(())
    }

    /// Pad or truncate a string to exactly `width` visible characters.
    fn pad_to_width(&self, s: &str, width: usize) -> String {
        let len = s.chars().count();
        if len >= width {
            s.chars().take(width).collect()
        } else {
            format!("{}{}", s, " ".repeat(width - len))
        }
    }
}

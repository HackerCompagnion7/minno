//! Terminal abstraction layer.
//!
//! Handles raw mode, screen sizing, cursor control, and key event reading
//! using crossterm as the lightweight backend.

use crossterm::{
    cursor,
    event::{self, Event, KeyCode, KeyEvent, KeyModifiers},
    execute, queue,
    style::{self, Color, SetBackgroundColor, SetForegroundColor},
    terminal::{self, ClearType},
};
use std::io::{self, Write};

/// Wrapper around the terminal that manages raw mode lifecycle.
pub struct Terminal {
    /// The original terminal size captured at startup.
    pub cols: u16,
    pub rows: u16,
}

impl Terminal {
    /// Enter raw mode and capture the initial terminal size.
    pub fn init() -> io::Result<Self> {
        terminal::enable_raw_mode()?;
        let (cols, rows) = terminal::size()?;
        Ok(Self { cols, rows })
    }

    /// Leave raw mode and restore the terminal.
    pub fn restore() -> io::Result<()> {
        terminal::disable_raw_mode()
    }

    /// Poll for the next key event with an optional timeout in milliseconds.
    pub fn read_key(timeout_ms: Option<u64>) -> io::Result<Option<KeyEvent>> {
        if event::poll(std::time::Duration::from_millis(timeout_ms.unwrap_or(16)))? {
            if let Event::Key(key) = event::read()? {
                return Ok(Some(key));
            }
        }
        Ok(None)
    }

    /// Clear the entire screen.
    pub fn clear_screen(stdout: &mut impl Write) -> io::Result<()> {
        queue!(stdout, terminal::Clear(ClearType::All))?;
        Ok(())
    }

    /// Clear from cursor to end of line.
    pub fn clear_line(stdout: &mut impl Write) -> io::Result<()> {
        queue!(stdout, terminal::Clear(ClearType::UntilNewLine))?;
        Ok(())
    }

    /// Move cursor to (row, col) — 0-indexed.
    pub fn move_cursor(stdout: &mut impl Write, row: u16, col: u16) -> io::Result<()> {
        queue!(stdout, cursor::MoveTo(col, row))?;
        Ok(())
    }

    /// Show the cursor.
    pub fn show_cursor(stdout: &mut impl Write) -> io::Result<()> {
        queue!(stdout, cursor::Show)?;
        Ok(())
    }

    /// Hide the cursor.
    pub fn hide_cursor(stdout: &mut impl Write) -> io::Result<()> {
        queue!(stdout, cursor::Hide)?;
        Ok(())
    }

    /// Set foreground and background colors.
    pub fn set_colors(
        stdout: &mut impl Write,
        fg: Color,
        bg: Color,
    ) -> io::Result<()> {
        queue!(stdout, SetForegroundColor(fg), SetBackgroundColor(bg))?;
        Ok(())
    }

    /// Reset colors to default.
    pub fn reset_colors(stdout: &mut impl Write) -> io::Result<()> {
        queue!(
            stdout,
            style::ResetColor
        )?;
        Ok(())
    }

    /// Write a string at the current cursor position.
    pub fn write_str(stdout: &mut impl Write, s: &str) -> io::Result<()> {
        stdout.write_all(s.as_bytes())?;
        Ok(())
    }

    /// Get current terminal size.
    pub fn size() -> io::Result<(u16, u16)> {
        terminal::size()
    }

    /// Flush the output buffer.
    pub fn flush(stdout: &mut impl Write) -> io::Result<()> {
        stdout.flush()
    }
}

/// Normalised key input that the editor logic consumes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Key {
    Char(char),
    Enter,
    Backspace,
    Delete,
    Tab,
    Up,
    Down,
    Left,
    Right,
    Home,
    End,
    PageUp,
    PageDown,
    Escape,
    Ctrl(char),
    Alt(char),
    F(u8),
}

impl From<KeyEvent> for Key {
    fn from(ke: KeyEvent) -> Self {
        let ctrl = ke.modifiers.contains(KeyModifiers::CONTROL);
        let alt = ke.modifiers.contains(KeyModifiers::ALT);

        if ctrl && !alt {
            match ke.code {
                KeyCode::Char(c) => return Key::Ctrl(c),
                _ => {}
            }
        }
        if alt && !ctrl {
            match ke.code {
                KeyCode::Char(c) => return Key::Alt(c),
                _ => {}
            }
        }

        match ke.code {
            KeyCode::Char(c) => Key::Char(c),
            KeyCode::Enter => Key::Enter,
            KeyCode::Backspace => Key::Backspace,
            KeyCode::Delete => Key::Delete,
            KeyCode::Tab => Key::Tab,
            KeyCode::Up => Key::Up,
            KeyCode::Down => Key::Down,
            KeyCode::Left => Key::Left,
            KeyCode::Right => Key::Right,
            KeyCode::Home => Key::Home,
            KeyCode::End => Key::End,
            KeyCode::PageUp => Key::PageUp,
            KeyCode::PageDown => Key::PageDown,
            KeyCode::Esc => Key::Escape,
            KeyCode::F(n) => Key::F(n),
            _ => Key::Escape,
        }
    }
}

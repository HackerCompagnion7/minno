//! Key binding definitions.
//!
//! Maps user input to editor actions, inspired by GNU Nano shortcuts.

use crate::terminal::Key;

/// Actions the editor can perform.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    /// Move cursor up
    MoveUp,
    /// Move cursor down
    MoveDown,
    /// Move cursor left
    MoveLeft,
    /// Move cursor right
    MoveRight,
    /// Move to start of line
    MoveHome,
    /// Move to end of line
    MoveEnd,
    /// Move one page up
    PageUp,
    /// Move one page down
    PageDown,
    /// Move to top of file
    MoveTop,
    /// Move to bottom of file
    MoveBottom,
    /// Insert a character
    InsertChar(char),
    /// Insert a newline (Enter)
    InsertNewline,
    /// Delete character before cursor (Backspace)
    Backspace,
    /// Delete character at cursor (Delete)
    Delete,
    /// Insert a tab
    InsertTab,
    /// Undo last edit
    Undo,
    /// Redo last undone edit
    Redo,
    /// Save file
    Save,
    /// Open file
    Open,
    /// Start forward search
    SearchForward,
    /// Start backward search
    SearchBackward,
    /// Go to next search match
    SearchNext,
    /// Go to previous search match
    SearchPrev,
    /// Cancel current operation / close prompt
    Cancel,
    /// Toggle line numbers
    ToggleLineNumbers,
    /// Toggle theme (light/dark)
    ToggleTheme,
    /// Cut current line
    CutLine,
    /// Copy current line
    CopyLine,
    /// Paste
    Paste,
    /// Display help
    Help,
    /// Quit the editor
    Quit,
    /// No action
    Nothing,
}

/// Resolve a key press to an editor action.
pub fn resolve(key: &Key) -> Action {
    match key {
        // Navigation
        Key::Up => Action::MoveUp,
        Key::Down => Action::MoveDown,
        Key::Left => Action::MoveLeft,
        Key::Right => Action::MoveRight,
        Key::Home => Action::MoveHome,
        Key::End => Action::MoveEnd,
        Key::PageUp => Action::PageUp,
        Key::PageDown => Action::PageDown,
        Key::Ctrl('a') => Action::MoveHome,     // Nano: ^A
        Key::Ctrl('e') => Action::MoveEnd,      // Nano: ^E
        Key::Ctrl('y') => Action::PageUp,       // Nano: ^Y
        Key::Ctrl('v') => Action::PageDown,     // Nano: ^V

        // Editing
        Key::Char(c) => Action::InsertChar(*c),
        Key::Enter => Action::InsertNewline,
        Key::Backspace => Action::Backspace,
        Key::Delete => Action::Delete,
        Key::Tab => Action::InsertTab,

        // Undo/Redo
        Key::Ctrl('z') => Action::Undo,         // Nano: M-U (we use ^Z)
        Key::Ctrl('y') => Action::Redo,         // Alternative

        // File operations
        Key::Ctrl('o') => Action::Save,         // Nano: ^O WriteOut
        Key::Ctrl('r') => Action::Open,         // Nano: ^R Read File
        Key::Ctrl('s') => Action::Save,         // Modern shortcut

        // Search
        Key::Ctrl('w') => Action::SearchForward, // Nano: ^W Where
        Key::Alt('w') => Action::SearchBackward,
        Key::F(3) => Action::SearchNext,        // Nano-like
        Key::Alt('n') => Action::SearchNext,
        Key::Alt('p') => Action::SearchPrev,

        // View toggles
        Key::Alt('l') => Action::ToggleLineNumbers,  // Nano: M-L
        Key::Alt('t') => Action::ToggleTheme,

        // Clipboard
        Key::Ctrl('k') => Action::CutLine,      // Nano: ^K Cut
        Key::Alt('6') => Action::CopyLine,      // Nano: M-6 Copy
        Key::Ctrl('u') => Action::Paste,        // Nano: ^U Uncut

        // Help / Quit
        Key::Ctrl('g') => Action::Help,         // Nano: ^G Help
        Key::Ctrl('x') => Action::Quit,         // Nano: ^X Exit
        Key::Escape => Action::Cancel,

        _ => Action::Nothing,
    }
}

/// Help text for the shortcut bar.
pub fn shortcut_bar_entries() -> Vec<(&'static str, &'static str)> {
    vec![
        ("^G", "Ayuda"),
        ("^O", "Guardar"),
        ("^W", "Buscar"),
        ("^K", "Cortar"),
        ("^U", "Pegar"),
        ("^X", "Salir"),
    ]
}

/// Extended shortcut entries for help screen.
pub fn help_entries() -> Vec<(&'static str, &'static str)> {
    vec![
        ("^G", "Mostrar ayuda"),
        ("^X", "Salir de Minno"),
        ("^O", "Guardar archivo"),
        ("^S", "Guardar archivo"),
        ("^R", "Abrir archivo"),
        ("^W", "Buscar adelante"),
        ("M-w", "Buscar atrás"),
        ("M-n", "Siguiente coincidencia"),
        ("M-p", "Coincidencia anterior"),
        ("^K", "Cortar línea"),
        ("M-6", "Copiar línea"),
        ("^U", "Pegar"),
        ("^Z", "Deshacer"),
        ("^Y", "Rehacer"),
        ("^A", "Inicio de línea"),
        ("^E", "Fin de línea"),
        ("^V", "Página abajo"),
        ("M-l", "Números de línea"),
        ("M-t", "Cambiar tema"),
        ("F1", "Ayuda"),
    ]
}

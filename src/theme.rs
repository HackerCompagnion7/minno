//! Theme definitions for the editor.
//!
//! Provides light and dark colour schemes, plus helper mappings
//! from semantic token types to concrete colours.

use crossterm::style::Color;

/// Semantic colour slots used by the renderer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Slot {
    /// Title bar background
    TitleBg,
    /// Title bar foreground
    TitleFg,
    /// Status bar background
    StatusBg,
    /// Status bar foreground
    StatusFg,
    /// Help bar background
    HelpBg,
    /// Help bar foreground
    HelpFg,
    /// Line-number area foreground
    LineNumFg,
    /// Main edit area background
    EditBg,
    /// Main edit area foreground (default text)
    EditFg,
    /// Current-line highlight background
    CurrentLineBg,
    /// Selection background
    SelectionBg,
    /// Search-match highlight background
    SearchMatchBg,
    /// Syntax: keyword
    Keyword,
    /// Syntax: string literal
    String,
    /// Syntax: comment
    Comment,
    /// Syntax: number
    Number,
    /// Syntax: type / class name
    Type,
    /// Syntax: function name
    Function,
    /// Syntax: preprocessor / decorator
    Preprocessor,
    /// Border colour
    Border,
}

/// A complete colour theme.
#[derive(Debug, Clone)]
pub struct Theme {
    pub name: &'static str,
    slots: Vec<(Slot, Color, Color)>, // (slot, fg, bg)
}

impl Theme {
    fn get(&self, slot: Slot) -> (Color, Color) {
        self.slots
            .iter()
            .find(|(s, _, _)| *s == slot)
            .map(|(_, fg, bg)| (*fg, *bg))
            .unwrap_or((Color::White, Color::Black))
    }

    pub fn fg(&self, slot: Slot) -> Color {
        self.get(slot).0
    }

    pub fn bg(&self, slot: Slot) -> Color {
        self.get(slot).1
    }
}

/// Dark theme – comfortable for long editing sessions.
pub fn dark() -> Theme {
    Theme {
        name: "dark",
        slots: vec![
            (Slot::TitleBg, Color::Rgb { r: 40, g: 44, b: 52 }, Color::Rgb { r: 40, g: 44, b: 52 }),
            (Slot::TitleFg, Color::Rgb { r: 171, g: 178, b: 191 }, Color::Rgb { r: 40, g: 44, b: 52 }),
            (Slot::StatusBg, Color::Rgb { r: 55, g: 71, b: 97 }, Color::Rgb { r: 55, g: 71, b: 97 }),
            (Slot::StatusFg, Color::Rgb { r: 220, g: 223, b: 228 }, Color::Rgb { r: 55, g: 71, b: 97 }),
            (Slot::HelpBg, Color::Rgb { r: 40, g: 44, b: 52 }, Color::Rgb { r: 40, g: 44, b: 52 }),
            (Slot::HelpFg, Color::Rgb { r: 97, g: 175, b: 239 }, Color::Rgb { r: 40, g: 44, b: 52 }),
            (Slot::LineNumFg, Color::Rgb { r: 92, g: 99, b: 112 }, Color::Rgb { r: 33, g: 37, b: 43 }),
            (Slot::EditBg, Color::Rgb { r: 171, g: 178, b: 191 }, Color::Rgb { r: 33, g: 37, b: 43 }),
            (Slot::EditFg, Color::Rgb { r: 171, g: 178, b: 191 }, Color::Rgb { r: 33, g: 37, b: 43 }),
            (Slot::CurrentLineBg, Color::Rgb { r: 171, g: 178, b: 191 }, Color::Rgb { r: 40, g: 44, b: 52 }),
            (Slot::SelectionBg, Color::Rgb { r: 220, g: 223, b: 228 }, Color::Rgb { r: 62, g: 68, b: 81 }),
            (Slot::SearchMatchBg, Color::Rgb { r: 0, g: 0, b: 0 }, Color::Rgb { r: 204, g: 143, b: 56 }),
            (Slot::Keyword, Color::Rgb { r: 198, g: 120, b: 221 }, Color::Rgb { r: 33, g: 37, b: 43 }),
            (Slot::String, Color::Rgb { r: 152, g: 195, b: 121 }, Color::Rgb { r: 33, g: 37, b: 43 }),
            (Slot::Comment, Color::Rgb { r: 92, g: 99, b: 112 }, Color::Rgb { r: 33, g: 37, b: 43 }),
            (Slot::Number, Color::Rgb { r: 209, g: 154, b: 102 }, Color::Rgb { r: 33, g: 37, b: 43 }),
            (Slot::Type, Color::Rgb { r: 229, g: 192, b: 123 }, Color::Rgb { r: 33, g: 37, b: 43 }),
            (Slot::Function, Color::Rgb { r: 97, g: 175, b: 239 }, Color::Rgb { r: 33, g: 37, b: 43 }),
            (Slot::Preprocessor, Color::Rgb { r: 198, g: 120, b: 221 }, Color::Rgb { r: 33, g: 37, b: 43 }),
            (Slot::Border, Color::Rgb { r: 55, g: 71, b: 97 }, Color::Rgb { r: 33, g: 37, b: 43 }),
        ],
    }
}

/// Light theme – crisp and readable in bright environments.
pub fn light() -> Theme {
    Theme {
        name: "light",
        slots: vec![
            (Slot::TitleBg, Color::Rgb { r: 55, g: 71, b: 97 }, Color::Rgb { r: 55, g: 71, b: 97 }),
            (Slot::TitleFg, Color::Rgb { r: 255, g: 255, b: 255 }, Color::Rgb { r: 55, g: 71, b: 97 }),
            (Slot::StatusBg, Color::Rgb { r: 40, g: 44, b: 52 }, Color::Rgb { r: 40, g: 44, b: 52 }),
            (Slot::StatusFg, Color::Rgb { r: 220, g: 223, b: 228 }, Color::Rgb { r: 40, g: 44, b: 52 }),
            (Slot::HelpBg, Color::Rgb { r: 245, g: 245, b: 245 }, Color::Rgb { r: 245, g: 245, b: 245 }),
            (Slot::HelpFg, Color::Rgb { r: 55, g: 71, b: 97 }, Color::Rgb { r: 245, g: 245, b: 245 }),
            (Slot::LineNumFg, Color::Rgb { r: 160, g: 160, b: 160 }, Color::Rgb { r: 240, g: 240, b: 240 }),
            (Slot::EditBg, Color::Rgb { r: 40, g: 40, b: 40 }, Color::Rgb { r: 255, g: 255, b: 255 }),
            (Slot::EditFg, Color::Rgb { r: 40, g: 40, b: 40 }, Color::Rgb { r: 255, g: 255, b: 255 }),
            (Slot::CurrentLineBg, Color::Rgb { r: 40, g: 40, b: 40 }, Color::Rgb { r: 245, g: 245, b: 255 }),
            (Slot::SelectionBg, Color::Rgb { r: 255, g: 255, b: 255 }, Color::Rgb { r: 173, g: 214, b: 255 }),
            (Slot::SearchMatchBg, Color::Rgb { r: 0, g: 0, b: 0 }, Color::Rgb { r: 255, g: 213, b: 79 }),
            (Slot::Keyword, Color::Rgb { r: 136, g: 57, b: 179 }, Color::Rgb { r: 255, g: 255, b: 255 }),
            (Slot::String, Color::Rgb { r: 80, g: 141, b: 56 }, Color::Rgb { r: 255, g: 255, b: 255 }),
            (Slot::Comment, Color::Rgb { r: 128, g: 128, b: 128 }, Color::Rgb { r: 255, g: 255, b: 255 }),
            (Slot::Number, Color::Rgb { r: 170, g: 110, b: 40 }, Color::Rgb { r: 255, g: 255, b: 255 }),
            (Slot::Type, Color::Rgb { r: 180, g: 130, b: 20 }, Color::Rgb { r: 255, g: 255, b: 255 }),
            (Slot::Function, Color::Rgb { r: 40, g: 80, b: 170 }, Color::Rgb { r: 255, g: 255, b: 255 }),
            (Slot::Preprocessor, Color::Rgb { r: 136, g: 57, b: 179 }, Color::Rgb { r: 255, g: 255, b: 255 }),
            (Slot::Border, Color::Rgb { r: 200, g: 200, b: 200 }, Color::Rgb { r: 255, g: 255, b: 255 }),
        ],
    }
}

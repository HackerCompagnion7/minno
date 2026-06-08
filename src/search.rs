//! Search functionality.
//!
//! Supports forward and backward incremental search with match highlighting.

use crate::buffer::Buffer;

/// A single search match position.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Match {
    pub row: usize,
    pub col: usize,
    pub len: usize,
}

/// Search state manager.
pub struct Search {
    /// Current search query.
    pub query: String,
    /// All matches in the current buffer.
    pub matches: Vec<Match>,
    /// Index into `matches` for the current active match.
    pub current: usize,
    /// Whether the search is active (prompt visible).
    pub active: bool,
    /// Direction: true = forward, false = backward.
    pub forward: bool,
}

impl Search {
    pub fn new() -> Self {
        Self {
            query: String::new(),
            matches: Vec::new(),
            current: 0,
            active: false,
            forward: true,
        }
    }

    /// Activate search mode.
    pub fn start(&mut self, forward: bool) {
        self.query.clear();
        self.matches.clear();
        self.current = 0;
        self.active = true;
        self.forward = forward;
    }

    /// Deactivate search mode.
    pub fn stop(&mut self) {
        self.active = false;
        self.query.clear();
        self.matches.clear();
        self.current = 0;
    }

    /// Update the search query and recompute matches.
    pub fn update(&mut self, query: &str, buffer: &Buffer) {
        self.query = query.to_string();
        self.find_all(buffer);
    }

    /// Recompute all matches.
    fn find_all(&mut self, buffer: &Buffer) {
        self.matches.clear();
        if self.query.is_empty() {
            return;
        }
        let query_lower = self.query.to_lowercase();
        for row in 0..buffer.line_count() {
            let line = buffer.line(row);
            let line_lower = line.to_lowercase();
            let mut start = 0;
            while let Some(pos) = line_lower[start..].find(&query_lower) {
                let col = start + pos;
                self.matches.push(Match {
                    row,
                    col,
                    len: self.query.len(),
                });
                start = col + 1;
                if start >= line.len() {
                    break;
                }
            }
        }
        if !self.matches.is_empty() {
            self.current = 0;
        }
    }

    /// Advance to the next match (direction aware).
    pub fn next(&mut self) -> Option<Match> {
        if self.matches.is_empty() {
            return None;
        }
        if self.forward {
            self.current = (self.current + 1) % self.matches.len();
        } else {
            self.current = if self.current == 0 {
                self.matches.len() - 1
            } else {
                self.current - 1
            };
        }
        Some(self.matches[self.current])
    }

    /// Go to the previous match.
    pub fn prev(&mut self) -> Option<Match> {
        if self.matches.is_empty() {
            return None;
        }
        if self.forward {
            self.current = if self.current == 0 {
                self.matches.len() - 1
            } else {
                self.current - 1
            };
        } else {
            self.current = (self.current + 1) % self.matches.len();
        }
        Some(self.matches[self.current])
    }

    /// Get the current match.
    pub fn current_match(&self) -> Option<Match> {
        self.matches.get(self.current).copied()
    }

    /// Find the nearest match to a given cursor position.
    pub fn jump_nearest(&mut self, cursor_row: usize, cursor_col: usize) -> Option<Match> {
        if self.matches.is_empty() {
            return None;
        }

        // Find the first match at or after the cursor position.
        let mut best_idx = 0;
        let mut best_dist = usize::MAX;
        for (idx, m) in self.matches.iter().enumerate() {
            let dist = if m.row == cursor_row {
                m.col.abs_diff(cursor_col)
            } else {
                m.row.abs_diff(cursor_row) * 1000
            };
            if dist < best_dist {
                best_dist = dist;
                best_idx = idx;
            }
        }
        self.current = best_idx;
        Some(self.matches[self.current])
    }

    /// Number of matches found.
    pub fn match_count(&self) -> usize {
        self.matches.len()
    }
}

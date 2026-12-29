// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! From the bytes of a serial line to lines of text.

/// The most bytes of a line that counts. The longest name has 16, and what a unit says of itself about 60.
pub const MOST_BYTES: usize = 96;

/// A line that has ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Line<'a> {
    /// The text of it, without its end.
    Text(&'a str),
    /// It had more than [`MOST_BYTES`], or bytes that are no text. This happens when the speed is wrong, and at
    /// the first line, of which only the end may have been heard.
    Garbled,
}

/// Collects the bytes of a line until it ends.
#[derive(Debug, Clone)]
pub struct Lines {
    bytes: [u8; MOST_BYTES],
    count: usize,
    is_too_long: bool,
    /// The line before has ended, and has been given.
    is_over: bool,
}

impl Default for Lines {
    fn default() -> Self {
        Self::new()
    }
}

impl Lines {
    /// Before the first byte.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            bytes: [0; MOST_BYTES],
            count: 0,
            is_too_long: false,
            is_over: false,
        }
    }

    /// Takes the next byte, and gives the line that it ends. A line ends with a line feed, a carriage return or
    /// both, and an empty one is none.
    pub fn take(&mut self, byte: u8) -> Option<Line<'_>> {
        if self.is_over {
            self.count = 0;
            self.is_too_long = false;
            self.is_over = false;
        }
        if !matches!(byte, b'\n' | b'\r') {
            match self.bytes.get_mut(self.count) {
                Some(place) => {
                    *place = byte;
                    self.count = self.count.saturating_add(1);
                }
                None => self.is_too_long = true,
            }
            return None;
        }
        self.is_over = true;
        if self.is_too_long {
            return Some(Line::Garbled);
        }
        let bytes = self.bytes.get(..self.count).unwrap_or_default();
        if bytes.is_empty() {
            return None;
        }
        let text = core::str::from_utf8(bytes).ok();
        let text = text.filter(|text| text.chars().all(|letter| !letter.is_control()));
        Some(text.map_or(Line::Garbled, Line::Text))
    }
}

#[cfg(test)]
mod tests;

// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Which of the known names a unit has sent, and in which form. It answers what nobody has checked on a unit yet:
//! how a line ends, whether a release is told, and which names are missing or new.

use std::fmt::{self, Display, Formatter};

use panel_link::{Does, NAMES, is_audio};

use crate::hearing::What;

/// How often a name came in each of its forms.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
struct Forms {
    bare: u32,
    pressed: u32,
    released: u32,
}

/// How often lines had which end.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
struct Ends {
    line_feed: u32,
    carriage_return: u32,
    both: u32,
}

/// What one unit has sent up to now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Checklist {
    forms: [Forms; NAMES.len()],
    unknown: Vec<String>,
    of_itself: Vec<String>,
    garbled: u32,
    ends: Ends,
    /// The last byte was a carriage return, and nobody knows yet whether a line feed follows.
    is_open: bool,
}

impl Default for Checklist {
    fn default() -> Self {
        Self::new()
    }
}

fn once_more(count: &mut u32) {
    *count = count.saturating_add(1);
}

/// Takes in a line that is not there yet.
fn add(lines: &mut Vec<String>, line: &str) {
    if !lines.iter().any(|known| known == line) {
        lines.push(line.to_string());
    }
}

impl Checklist {
    /// Of a unit that has sent nothing.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            forms: [Forms {
                bare: 0,
                pressed: 0,
                released: 0,
            }; NAMES.len()],
            unknown: Vec::new(),
            of_itself: Vec::new(),
            garbled: 0,
            ends: Ends {
                line_feed: 0,
                carriage_return: 0,
                both: 0,
            },
            is_open: false,
        }
    }

    /// Takes in what is new of the unit.
    pub fn note(&mut self, what: &What) {
        match what {
            What::Bytes(bytes) => bytes.iter().for_each(|byte| self.note_end(*byte)),
            What::Line(line) => self.note_line(line),
            What::Garbled => once_more(&mut self.garbled),
            What::Unknown(line) => add(&mut self.unknown, line),
            What::Came | What::Refused(_) | What::Moved(..) | What::Gone(_) => {}
        }
    }

    fn note_end(&mut self, byte: u8) {
        let was_open = std::mem::replace(&mut self.is_open, byte == b'\r');
        match (was_open, byte) {
            (true, b'\n') => once_more(&mut self.ends.both),
            (true, _) => once_more(&mut self.ends.carriage_return),
            (false, b'\n') => once_more(&mut self.ends.line_feed),
            (false, _) => {}
        }
    }

    fn note_line(&mut self, line: &str) {
        if !line.starts_with(|first: char| first.is_ascii_alphabetic()) {
            add(&mut self.of_itself, line);
            return;
        }
        let (name, value) = match line.split_once('=') {
            Some((name, value)) => (name, Some(value)),
            None => (line, None),
        };
        let mut all = NAMES.iter().zip(&mut self.forms);
        let Some((_, forms)) = all.find(|(named, _)| named.name == name) else {
            return;
        };
        match value {
            None => once_more(&mut forms.bare),
            Some("1") => once_more(&mut forms.pressed),
            Some("0") => once_more(&mut forms.released),
            Some(_) => {}
        }
    }

    /// How many of the known names have come.
    #[must_use]
    pub fn heard(&self) -> usize {
        let came = self
            .forms
            .iter()
            .filter(|forms| **forms != Forms::default());
        came.count()
    }

    fn names(&self, want: impl Fn(Does, Forms) -> bool) -> Vec<&'static str> {
        let all = NAMES.iter().zip(self.forms);
        let wanted = all.filter(|(named, forms)| want(named.does, *forms));
        wanted.map(|(named, _)| named.name).collect()
    }

    /// The names that have not come, those of a display and those of the audio panel.
    #[must_use]
    pub fn missing(&self) -> [Vec<&'static str>; 2] {
        [false, true].map(|audio| {
            let all = NAMES.iter().zip(self.forms);
            let missing = all.filter(|(named, forms)| {
                *forms == Forms::default() && is_audio(named.control) == audio
            });
            missing.map(|(named, _)| named.name).collect()
        })
    }
}

/// Writes these names behind a heading, or that there are none.
fn write_list(f: &mut Formatter<'_>, heading: &str, names: &[impl AsRef<str>]) -> fmt::Result {
    writeln!(f, "  {heading}: {}", names.len())?;
    for name in names {
        writeln!(f, "    {}", name.as_ref())?;
    }
    Ok(())
}

/// The report.
impl Display for Checklist {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let Ends {
            line_feed,
            carriage_return,
            both,
        } = self.ends;
        writeln!(
            f,
            "  known names that came: {} of {}",
            self.heard(),
            NAMES.len()
        )?;
        writeln!(
            f,
            "  ends of lines: {line_feed} with a line feed, {both} with a carriage return and a line feed, \
             {carriage_return} with a carriage return"
        )?;
        writeln!(f, "  lines that could not be read: {}", self.garbled)?;
        write_list(
            f,
            "lines with a name or a value that is not known",
            &self.unknown,
        )?;
        write_list(f, "what it says of itself", &self.of_itself)?;
        let is_key = |does| !matches!(does, Does::Turn(_));
        let whole = self.names(|does, forms| {
            is_key(does) && forms.pressed > 0 && forms.released == forms.pressed
        });
        write_list(f, "keys that were pressed as often as released", &whole)?;
        let uneven = self.names(|does, forms| is_key(does) && forms.released != forms.pressed);
        write_list(f, "keys with a press or a release too many", &uneven)?;
        let bare = self.names(|does, forms| is_key(does) && forms.bare > 0);
        write_list(f, "keys that say neither pressed nor released", &bare)?;
        let turned = self.names(|does, forms| !is_key(does) && forms.bare > 0);
        write_list(f, "rings that turned", &turned)?;
        let other =
            self.names(|does, forms| !is_key(does) && (forms.pressed > 0 || forms.released > 0));
        write_list(f, "rings that say pressed or released", &other)?;
        let [display, audio] = self.missing();
        write_list(f, "names of a display that did not come", &display)?;
        write_list(f, "names of the audio panel that did not come", &audio)
    }
}

#[cfg(test)]
mod tests;

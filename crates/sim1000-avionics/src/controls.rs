// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The knobs, the keys and the joystick on the bezel of a display, and how each can be moved.
//!
//! The softkeys have a table of their own, [`crate::softkeys`].

use core::ops::RangeInclusive;

use crate::softkeys::Display;
use avionics_scales::table::{TableError, entries};

/// The numbers of the controls in the figure of the bezel.
pub const NUMBERS: RangeInclusive<u8> = 1..=29;

/// How a hand moves a control.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Move {
    /// Pressed and let go.
    Press,
    /// Pressed for so many seconds; none where no original gives a time.
    Hold(Option<u8>),
    /// A knob of one ring turned.
    Turn,
    /// The large ring of a knob turned.
    Large,
    /// The small ring of a knob turned.
    Small,
    /// Pushed to one of four sides.
    Tilt,
}

impl Move {
    fn read(word: &str, seconds: &str) -> Option<Self> {
        match (word, seconds) {
            ("press", "-") => Some(Self::Press),
            ("hold", "-") => Some(Self::Hold(None)),
            ("hold", some) => some
                .parse()
                .ok()
                .filter(|s| *s > 0)
                .map(|s| Self::Hold(Some(s))),
            ("turn", "-") => Some(Self::Turn),
            ("large", "-") => Some(Self::Large),
            ("small", "-") => Some(Self::Small),
            ("tilt", "-") => Some(Self::Tilt),
            _ => None,
        }
    }

    /// Where it stands among the movements of its control. A time makes no other movement.
    fn place(self) -> Self {
        match self {
            Self::Hold(_) => Self::Hold(None),
            other => other,
        }
    }
}

/// The equipment without which a control is not on the bezel.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Needs {
    /// The control is always there.
    Nothing,
    /// The autopilot.
    Autopilot,
    /// The autopilot, and one that has the VNV key.
    AutopilotWithVnvKey,
}

impl Needs {
    fn read(words: &str) -> Option<Self> {
        match words {
            "-" => Some(Self::Nothing),
            "autopilot" => Some(Self::Autopilot),
            "autopilot, VNV key" => Some(Self::AutopilotWithVnvKey),
            _ => None,
        }
    }
}

/// One movement of one control.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Control<'a> {
    /// The requirements that say it, with a space between.
    pub rows: &'a str,
    /// Its number, one of [`NUMBERS`].
    pub number: u8,
    /// What it is called.
    pub name: &'a str,
    /// The movement.
    pub how: Move,
    /// The only display on which the movement does something, or both.
    pub display: Option<Display>,
    /// The equipment without which the control is not there.
    pub needs: Needs,
}

/// Why the table of controls cannot be used.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum ControlsError {
    /// It is no table of controls.
    #[error(transparent)]
    Table(#[from] TableError),
    /// A number that the figure of the bezel does not have.
    #[error("line {line}: there is no control of this number")]
    NoControl {
        /// Where.
        line: usize,
    },
    /// A movement that does not exist, or seconds that do not go with it.
    #[error("line {line}: there is no such movement with this time")]
    NoMove {
        /// Where.
        line: usize,
    },
    /// A display that does not exist.
    #[error("line {line}: there is no such display")]
    NoDisplay {
        /// Where.
        line: usize,
    },
    /// Equipment that no control needs.
    #[error("line {line}: there is no such equipment")]
    NoNeed {
        /// Where.
        line: usize,
    },
    /// A control or a movement that comes twice or before an earlier one.
    #[error(
        "line {line}: controls stand by number, and the movements of each in their order, once"
    )]
    OutOfOrder {
        /// Where.
        line: usize,
    },
    /// The same number with another name or other equipment than on the line before.
    #[error("line {line}: a control has one name and needs one thing")]
    OtherControl {
        /// Where.
        line: usize,
    },
}

/// Every movement of every control, by number.
pub fn controls()
-> Result<impl Iterator<Item = Result<Control<'static>, ControlsError>>, ControlsError> {
    read(include_str!("../data/controls.tsv"))
}

fn read(
    text: &str,
) -> Result<impl Iterator<Item = Result<Control<'_>, ControlsError>>, ControlsError> {
    let columns = [
        "rows", "number", "control", "move", "seconds", "display", "needs",
    ];
    let mut last: Option<Control<'_>> = None;
    Ok(entries(text, columns)?.map(move |entry| {
        let entry = entry?;
        let line = entry.line;
        let [rows, number, name, how, seconds, display, needs] = entry.cells;
        let number = number
            .parse()
            .ok()
            .filter(|number| NUMBERS.contains(number));
        let display = match display {
            "-" => None,
            name => {
                let known = Display::ALL.into_iter().find(|known| known.name() == name);
                Some(known.ok_or(ControlsError::NoDisplay { line })?)
            }
        };
        let control = Control {
            rows,
            number: number.ok_or(ControlsError::NoControl { line })?,
            name,
            how: Move::read(how, seconds).ok_or(ControlsError::NoMove { line })?,
            display,
            needs: Needs::read(needs).ok_or(ControlsError::NoNeed { line })?,
        };
        if let Some(last) = last {
            let place = |of: Control<'_>| (of.number, of.how.place());
            if place(last) >= place(control) {
                return Err(ControlsError::OutOfOrder { line });
            }
            let is = |of: Control<'_>| (of.name == name, of.needs == control.needs);
            if last.number == control.number && is(last) != (true, true) {
                return Err(ControlsError::OtherControl { line });
            }
        }
        last = Some(control);
        Ok(control)
    }))
}

#[cfg(test)]
mod tests;

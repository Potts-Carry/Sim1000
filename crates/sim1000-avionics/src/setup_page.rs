// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The pages on which the crew sets the system up: the cursor on them, what is chosen there, and the way
//! back to what was set at first.
//!
//! Not here yet: the profiles of the crew with their import and export, the alerts of airspaces and of the
//! arrival, the fields of the data bar, the channels between those of 25 kHz, the airports that count as
//! near, and everything on the second page.

use crate::setup::Setup;

mod fields;

pub use fields::Field;

/// The option of the menu that does what the softkey for the defaults does.
pub(crate) const RESTORE: &str = "Restore Page Defaults";

/// Which of the two pages it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Part {
    /// `System Setup 1`.
    First,
    /// `System Setup 2`.
    Second,
}

impl Part {
    /// Both, with the softkey and the title of each.
    const ALL: [(Self, &'static str, &'static str); 2] = [
        (Self::First, "Setup 1", "System Setup 1"),
        (Self::Second, "Setup 2", "System Setup 2"),
    ];

    /// The one with this title.
    pub(crate) fn titled(title: &str) -> Option<Self> {
        let mut all = Self::ALL.into_iter();
        all.find(|(_, _, its)| *its == title).map(|(part, ..)| part)
    }

    /// The title that the softkey with this label brings.
    pub(crate) fn title_of(softkey: &str) -> Option<&'static str> {
        let mut all = Self::ALL.into_iter();
        all.find(|(_, label, _)| *label == softkey)
            .map(|(.., title)| title)
    }
}

/// The cursor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Cursor {
    /// Where it stands.
    pub field: Field,
    /// It is in the dark half of its flashing.
    pub is_dark: bool,
}

/// What a page shows.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SetupPage {
    /// Which of the two it is.
    pub part: Part,
    /// What is set, and in the field of the cursor what is being chosen there.
    pub setup: Setup,
    /// How many degrees magnetic north lies to the east of true north here, while that is known.
    pub variation: Option<f64>,
    /// The cursor, while it is on.
    pub cursor: Option<Cursor>,
    /// It asks whether to go back to what was set at first. Whether yes is highlighted.
    pub restores: Option<bool>,
}

/// What the display remembers of the pages.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct Work {
    /// Where the cursor stands, and what is set there once it is confirmed.
    cursor: Option<(Field, Option<Setup>)>,
    restores: Option<bool>,
}

impl Work {
    /// The page was left: the cursor and the question go with it.
    pub(crate) const fn leave(&mut self) {
        self.cursor = None;
        self.restores = None;
    }

    /// What is chosen or asked and is not confirmed goes, because something else opens over the page. The
    /// cursor stays. Basis: assumed.
    pub(crate) fn drop_unconfirmed(&mut self) {
        self.restores = None;
        if let Some((_, chosen)) = &mut self.cursor {
            *chosen = None;
        }
    }

    /// Whether the knob belongs to the page.
    pub(crate) const fn has_cursor(&self) -> bool {
        self.cursor.is_some() || self.restores.is_some()
    }

    /// Pushes the knob on this page: the cursor comes, or goes with what was not confirmed. A page without
    /// fields has none.
    pub(crate) fn push(&mut self, part: Part) {
        let had = self.has_cursor();
        self.leave();
        self.cursor = (!had && part == Part::First).then(Default::default);
    }

    /// Asks whether to go back to what was set at first. Yes is highlighted.
    pub(crate) fn ask(&mut self) {
        self.drop_unconfirmed();
        self.restores = Some(true);
    }

    /// Turns the large ring: to another field, and what was chosen in the one before is lost.
    pub(crate) fn large(&mut self, clicks: i8) {
        if self.answer(clicks) || clicks == 0 {
            return;
        }
        if let Some((field, chosen)) = &mut self.cursor {
            *field = field.after(clicks);
            *chosen = None;
        }
    }

    /// Turns the small ring: it chooses what is to stand in the field.
    pub(crate) fn small(&mut self, clicks: i8, setup: &Setup) {
        if self.answer(clicks) || clicks == 0 {
            return;
        }
        if let Some((field, chosen)) = &mut self.cursor {
            field.turn(chosen.get_or_insert(*setup), clicks);
        }
    }

    /// Highlights the other answer. False: nothing is asked.
    fn answer(&mut self, clicks: i8) -> bool {
        let Some(is_yes) = &mut self.restores else {
            return false;
        };
        match clicks {
            0 => {}
            1.. => *is_yes = false,
            _ => *is_yes = true,
        }
        true
    }

    /// Confirms what is highlighted on this page.
    pub(crate) fn enter(&mut self, part: Part, setup: &mut Setup) {
        if let Some(is_yes) = self.restores.take() {
            if is_yes && part == Part::First {
                *setup = Setup::default();
            }
            return;
        }
        if let Some((field, chosen)) = &mut self.cursor
            && let Some(chosen) = chosen.take()
        {
            field.put(&chosen, setup);
        }
    }

    /// Takes back: the question goes, or what is chosen and not confirmed.
    pub(crate) fn clear(&mut self) {
        if self.restores.take().is_none() {
            self.drop_unconfirmed();
        }
    }

    /// What the page shows.
    pub(crate) fn page(
        &self,
        part: Part,
        setup: &Setup,
        variation: Option<f64>,
        is_dark: bool,
    ) -> SetupPage {
        let mut shown = *setup;
        if let Some((field, Some(chosen))) = &self.cursor {
            field.put(chosen, &mut shown);
        }
        let cursor = self.cursor.map(|(field, _)| Cursor { field, is_dark });
        SetupPage {
            part,
            setup: shown,
            variation,
            cursor,
            restores: self.restores,
        }
    }
}

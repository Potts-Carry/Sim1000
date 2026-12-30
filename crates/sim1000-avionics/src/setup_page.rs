// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The pages on which the crew sets the system up: the cursor on them, what is chosen there, and the way
//! back to what was set at first.
//!
//! Not here yet: the profiles of the crew with their import and export, the alerts of airspaces, the
//! channels between those of 25 kHz, and everything on the second page.

use core::time::Duration;

use avionics_base::calendar::Date;
use avionics_base::readings::{Readings, UnitKind};
use avionics_base::time::Time;

use crate::engine_strip::Counted;
use crate::setup::{Setup, TimeFormat};
use crate::unit::{told, variation};

mod entry;
mod fields;

pub(crate) use entry::Shape;
pub use entry::{Entry, Entry as NumberEntry};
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
    /// The number that is being entered there.
    pub entry: Option<Entry>,
    /// Something is chosen there and not confirmed.
    pub chooses: bool,
    /// It is in the dark half of its flashing.
    pub is_dark: bool,
}

/// What a page says of the place and the moment.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Moment {
    /// How many degrees magnetic north lies to the east of true north here, while that is known.
    pub variation: Option<f64>,
    /// The form in which the time is told. One that is only chosen does not change the clock.
    pub format: TimeFormat,
    /// The time since midnight in this form, while a satellite receiver tells it.
    pub time_of_day: Option<Duration>,
    /// The date at that time.
    pub date: Option<Date>,
    /// The scale of the course from the satellites now: the deviation at the second dot, nautical miles.
    pub scale_nm: Option<f64>,
}

impl Moment {
    pub(crate) fn of(now: Time, readings: &Readings<'_>, counted: &Counted) -> Self {
        let time = counted.setup.time;
        let message = told(readings.utc, UnitKind::SatelliteReceiver, 1, now);
        let utc = counted.utility.time_of_day();
        Self {
            format: time.format,
            variation: variation(readings, now).valid().map(|east| east.0),
            time_of_day: utc.and_then(|utc| time.time_of_day(utc)),
            date: utc.and_then(|utc| time.date(&message, utc)),
            scale_nm: counted.plan.full_nm(),
        }
    }
}

/// What a page shows.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SetupPage {
    /// Which of the two it is.
    pub part: Part,
    /// What is set, and in the field of the cursor what is being chosen there.
    pub setup: Setup,
    /// What it says of the place and the moment.
    pub moment: Moment,
    /// The cursor, while it is on.
    pub cursor: Option<Cursor>,
    /// It asks whether to go back to what was set at first. Whether yes is highlighted.
    pub restores: Option<bool>,
}

/// What the crew does in the field of the cursor and has not confirmed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Chosen {
    #[default]
    Nothing,
    /// Everything that is set, with what is chosen in this field.
    Setup(Setup),
    /// A number.
    Entry(Entry),
}

/// What the display remembers of the pages.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct Work {
    /// Where the cursor stands, and what is set there once it is confirmed.
    cursor: Option<(Field, Chosen)>,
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
            *chosen = Chosen::Nothing;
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

    /// Turns the large ring: to another figure of the number that is being entered, or else to another field,
    /// and what was chosen in the one before is lost. Basis of that: assumed.
    pub(crate) fn large(&mut self, clicks: i8, setup: &Setup) {
        if self.answer(clicks) || clicks == 0 {
            return;
        }
        if let Some((field, chosen)) = &mut self.cursor {
            if let Chosen::Entry(entry) = chosen {
                entry.go(clicks);
            } else {
                *field = field.after(clicks, setup);
                *chosen = Chosen::Nothing;
            }
        }
    }

    /// Turns the small ring: it chooses what is to stand in the field, or the figure at the cursor. What is
    /// switched there changes at once.
    pub(crate) fn small(&mut self, clicks: i8, setup: &mut Setup) {
        if self.answer(clicks) || clicks == 0 {
            return;
        }
        if let Some((field, chosen)) = &mut self.cursor {
            if field.is_switch() {
                field.turn(setup, clicks);
                return;
            }
            *chosen = match (*chosen, field.entry(setup)) {
                (Chosen::Entry(mut entry), _) | (_, Some(mut entry)) => {
                    entry.turn(clicks);
                    Chosen::Entry(entry)
                }
                (chosen, None) => {
                    let mut whole = match chosen {
                        Chosen::Setup(whole) => whole,
                        Chosen::Nothing | Chosen::Entry(_) => *setup,
                    };
                    field.turn(&mut whole, clicks);
                    Chosen::Setup(whole)
                }
            };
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

    /// Confirms what is highlighted on this page. A number that cannot be stays there to be corrected, which is
    /// assumed. The `ends` of the plan have these elevations, which are taken over anew each time that their field
    /// is confirmed. The defaults leave the altimeter for heights above a field: without it the setting that belongs
    /// to it would show them for altitudes. They leave what is set on another page too, which is assumed.
    pub(crate) fn enter(&mut self, part: Part, setup: &mut Setup, ends: [Option<i16>; 2]) {
        if let Some(is_yes) = self.restores.take() {
            if is_yes && part == Part::First {
                *setup = Setup {
                    qfe: setup.qfe,
                    storage: setup.storage,
                    backlights: setup.backlights,
                    ..Setup::default()
                };
                if let Some((field, _)) = &mut self.cursor {
                    *field = field.or_before(setup);
                }
            }
            return;
        }
        if let Some((field, chosen)) = &mut self.cursor {
            let reference = match chosen {
                Chosen::Setup(whole) => whole.qfe.reference,
                Chosen::Nothing | Chosen::Entry(_) => setup.qfe.reference,
            };
            let is_set = match chosen {
                _ if *field == Field::QfeReference => {
                    Field::refer(reference, setup, ends);
                    true
                }
                Chosen::Nothing => false,
                Chosen::Setup(whole) => {
                    field.put(whole, setup);
                    true
                }
                Chosen::Entry(entry) => field.accept(entry.number(), setup),
            };
            if is_set {
                *chosen = Chosen::Nothing;
                *field = field.next(setup);
            }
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
        moment: Moment,
        is_dark: bool,
    ) -> SetupPage {
        let mut shown = *setup;
        if let Some((field, Chosen::Setup(chosen))) = &self.cursor {
            field.put(chosen, &mut shown);
        }
        let cursor = self.cursor.map(|(field, chosen)| Cursor {
            field,
            entry: match chosen {
                Chosen::Entry(entry) => Some(entry),
                Chosen::Nothing | Chosen::Setup(_) => None,
            },
            chooses: matches!(chosen, Chosen::Setup(_)),
            is_dark,
        });
        SetupPage {
            part,
            setup: shown,
            moment,
            cursor,
            restores: self.restores,
        }
    }
}

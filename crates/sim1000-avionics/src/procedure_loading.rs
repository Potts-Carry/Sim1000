// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The page on which the crew chooses a departure, an arrival or an approach for the flight plan. Both displays have
//! one, and each its own: the flight display in a window.
//!
//! What is highlighted in a list stands in the boxes at once, with the first runway and the first transition of it,
//! so that there is always a whole procedure of which the legs are shown. Basis: derived from 02177-03b#fig-5-68.
//!
//! The pages on which the procedures of an airport are only looked at are the same without the buttons.
//!
//! Not here yet: the other transitions beside the preview on the map, and an approach chosen by its channel number,
//! which the database does not tell.

use avionics_base::memory::Ident;
use avionics_base::navdata::{ApproachGuidance, ProcedureKind};
use avionics_plan::{PlanRefusal, ProcedureName};

use crate::menu::{Menu, MenuOption};
use crate::minimum_altitude::MinimumAltitude;
use crate::plan_work::PlanFault;
use crate::temperature_compensation::DestinationAir;
use crate::waypoint::{Found, Search};

mod again;
mod choices;
mod confirmed;
mod minimum;
mod open;
mod sequence;
mod viewed;
mod work;

pub(crate) use again::again;
pub(crate) use choices::threshold;
pub(crate) use open::Loading;
pub use sequence::{Sequence, SequenceLine};

/// So many lines of an open list are in sight. Basis: derived from 02177-03b#fig-5-72.
pub const LINES: usize = 10;
/// So many legs of the sequence are in sight at most. Basis: derived from 02177-03b#fig-5-68.
pub const STEPS: usize = 7;

/// So many are in sight with a procedure of this kind. Basis: derived from 02177-03b#fig-5-68 and #fig-5-74.
#[must_use]
pub const fn steps(kind: ProcedureKind) -> usize {
    match kind {
        ProcedureKind::Departure | ProcedureKind::Arrival => STEPS,
        ProcedureKind::Approach => 4,
    }
}

/// A procedure as the list has it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Titled {
    /// What a crew calls it.
    pub title: ProcedureName,
    /// What guides at the end of an approach.
    pub guidance: ApproachGuidance,
    /// So many before it in the database have the same title and are others.
    pub nth: usize,
}

/// The boxes and the buttons, on one of which the cursor stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Cursor {
    /// The airport, which is entered by its identifier.
    #[default]
    Airport,
    /// The departure, the arrival or the approach.
    Title,
    /// Its runway.
    Runway,
    /// Its transition.
    Transition,
    /// Whether there is a minimum altitude, and whether it goes by the temperature.
    Minimum,
    /// How high that is.
    MinimumFeet,
    /// The temperature at the airport.
    MinimumCelsius,
    /// The legs.
    Sequence,
    /// The button that puts the procedure into the plan.
    Load,
    /// The one that begins to fly the approach too.
    Activate,
}

/// The whole procedure that is chosen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Selection {
    /// Which it is.
    pub titled: Titled,
    /// Its runway. None: it serves every one.
    pub runway: Option<Ident>,
    /// Its transition. None: it has none, or the crew is led to the final course of the approach.
    pub transition: Option<ProcedureName>,
}

/// A line of an open list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Item {
    /// A procedure.
    Title(Titled),
    /// A runway, or every one.
    Runway(Option<Ident>),
    /// A transition, or none.
    Transition(Option<ProcedureName>),
}

/// The part of an open list that is in sight.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Choice {
    /// Its lines from the top.
    pub lines: [Option<Item>; LINES],
    /// How many are above the first of them.
    pub above: usize,
    /// How many there are.
    pub all: usize,
    /// Which is highlighted, counted from the first of all.
    pub selected: usize,
}

/// Why something cannot be chosen or loaded.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Trouble {
    /// The airport has none of that kind.
    NoneThere,
    /// The database cannot say which there are, or not all of its legs.
    Unreadable,
    /// There are more than the lists here can hold, or something has a name that is too long.
    TooMany,
    /// The database has something else now than what is shown.
    Changed,
    /// The plan has a procedure of this kind at another airport, and can end at one alone.
    Elsewhere(ProcedureKind),
    /// The flight plan does not take it.
    Plan(PlanFault),
}

impl From<PlanRefusal> for Trouble {
    fn from(refusal: PlanRefusal) -> Self {
        Self::Plan(match refusal {
            PlanRefusal::Full => PlanFault::Full,
            PlanRefusal::NoPosition => PlanFault::NoPosition,
            _ => PlanFault::Invalid,
        })
    }
}

impl Trouble {
    /// Why the plan does not take a procedure of this `kind`.
    fn of(refusal: PlanRefusal, kind: ProcedureKind) -> Self {
        match (refusal, kind) {
            (PlanRefusal::HasProcedure, ProcedureKind::Approach) => {
                Self::Elsewhere(ProcedureKind::Arrival)
            }
            (PlanRefusal::HasProcedure, ProcedureKind::Arrival) => {
                Self::Elsewhere(ProcedureKind::Approach)
            }
            _ => Self::from(refusal),
        }
    }
}

/// What stands over the page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Over {
    /// Whether to load an approach that is flown by a radio aid, along which satellites only help to monitor.
    Monitoring {
        /// The first answer is highlighted, that it is to be loaded.
        is_yes: bool,
        /// It is to be flown too.
        flies: bool,
    },
    /// Whether to load a visual approach, on which nobody has looked for obstacles.
    Obstacles {
        /// The first answer is highlighted, that the crew has taken note.
        is_yes: bool,
        /// It is to be flown too.
        flies: bool,
    },
    /// Why nothing is loaded. The key that confirms closes it, and the one that takes back does too. Basis:
    /// assumed, as with the flight plan.
    Trouble(Trouble),
}

/// The minimum altitude as the page has it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PageMinimum {
    /// What is set, by the air at the airport of the page. None: there is none.
    pub set: Option<MinimumAltitude>,
    /// The air there, once an airport is chosen.
    pub air: Option<DestinationAir>,
}

/// The page as it is shown.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LoadingPage {
    /// What is chosen on it.
    pub kind: ProcedureKind,
    /// The procedures of the airport are only looked at. It has no buttons then, and its cursor can be off.
    pub is_viewed: bool,
    /// Its cursor is on.
    pub has_cursor: bool,
    /// Where that stands.
    pub cursor: Cursor,
    /// The cursor is in the dark half of its flashing, as it is where letters are being entered.
    pub is_dark: bool,
    /// The letters of the airport.
    pub search: Search,
    /// The airport.
    pub airport: Option<Found>,
    /// The procedure.
    pub selection: Option<Selection>,
    /// The airport has nothing of the kind.
    pub has_none: bool,
    /// The list that is open at the cursor.
    pub list: Option<Choice>,
    /// The minimum altitude for an approach. None: with another procedure, or for a stored plan.
    pub minimum: Option<PageMinimum>,
    /// The station of an approach that is flown by radio: its letters, and its frequency in kilohertz.
    pub frequency: Option<(Ident, u32)>,
    /// The legs.
    pub sequence: Sequence,
    /// What stands over it.
    pub over: Option<Over>,
    /// Its menu is open.
    pub has_menu: bool,
}

/// What the menu offers: 02177-03b#s5-6.
const LOAD_AND_ACTIVATE: &str = "Load & Activate Approach";

impl LoadingPage {
    /// Its menu, while that is open. Before an approach is chosen there is nothing to load.
    #[must_use]
    pub fn menu(&self) -> Option<Menu> {
        let is_available = self.selection.is_some();
        let option = MenuOption {
            label: LOAD_AND_ACTIVATE,
            is_available,
        };
        self.has_menu
            .then(|| Menu::new([option], is_available.then_some(0)))
    }
}

/// What the page is called.
#[must_use]
pub const fn title(kind: ProcedureKind) -> &'static str {
    match kind {
        ProcedureKind::Departure => "PROC - Departure Loading",
        ProcedureKind::Arrival => "PROC - Arrival Loading",
        ProcedureKind::Approach => "PROC - Approach Loading",
    }
}

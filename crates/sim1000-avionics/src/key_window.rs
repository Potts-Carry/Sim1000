// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The window for a direct course and what there is for procedures. Each comes with a key of its own over whatever
//! page is open, and in the place of the other. The pages with the procedures of an airport have the same place, though
//! no key opens them: what is chosen there goes when a key opens something else, which is assumed.

use avionics_base::navdata::{NavDb, ProcedureKind};
use avionics_base::time::Time;
use avionics_plan::LegId;

use crate::around::Around;
use crate::dead_reckoning::Placed;
use crate::direct_to::{DirectOutcome, DirectTo, DirectWindow};
use crate::engine_strip::{Counted, is_dark};
use crate::flight_display::Window;
use crate::flight_plan::FlightPlan;
use crate::flight_plan::reckoned::Whereabouts;
use crate::hold_window::{HoldWindow, HoldWork};
use crate::map::Pointed;
use crate::navigation_source::Source;
use crate::procedure_loading::{Loading, LoadingPage};
use crate::procedures::{Procedures, ProceduresWindow};
use crate::unit::Act;
use crate::waypoint::{Index, Waypoint};

/// What such a key has opened, as it is shown.
#[expect(
    clippy::large_enum_variant,
    reason = "nothing here allocates, and there is one at a time"
)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum KeyWindow {
    /// The window in which a waypoint is chosen to fly to direct.
    Direct(DirectWindow),
    /// The `Hold at` window for creating a user-defined holding pattern (`FPL-150`).
    Hold(HoldWindow),
    /// The window with what can be done with procedures.
    Procedures(ProceduresWindow),
    /// The page on which a departure, an arrival or an approach is chosen, in the place of the page that is open.
    Loading(LoadingPage),
}

impl From<KeyWindow> for Window {
    fn from(window: KeyWindow) -> Self {
        match window {
            KeyWindow::Direct(window) => Self::Direct(window),
            KeyWindow::Hold(window) => Self::Hold(window),
            KeyWindow::Procedures(window) => Self::Procedures(window),
            KeyWindow::Loading(page) => Self::Loading(page),
        }
    }
}

/// What is remembered of it on one display.
#[expect(
    clippy::large_enum_variant,
    reason = "nothing here allocates, and there is one at a time"
)]
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(crate) enum KeyWork {
    /// Neither key has opened anything.
    #[default]
    Closed,
    Direct(DirectTo),
    Hold(HoldWork),
    Procedures(Procedures),
    /// The page on which the procedures of an airport are looked at.
    Viewed(Loading),
}

impl KeyWork {
    /// Opens the window for a direct course, as [`DirectTo::open`] says.
    pub(crate) fn open_direct(
        &mut self,
        leg: Option<LegId>,
        page: Option<Waypoint>,
        plan: &FlightPlan,
        database: &dyn NavDb,
    ) {
        *self = Self::Direct(DirectTo::open(leg, page, plan, database));
    }

    /// The same with the place at which the pointer of a map points.
    pub(crate) fn open_pointed(&mut self, pointed: &Pointed, plan: &FlightPlan, index: Index<'_>) {
        *self = Self::Direct(DirectTo::pointed(pointed, plan, index));
    }

    /// Opens the `Hold at` window (`FPL-150`).
    pub(crate) fn open_hold(&mut self, hold: HoldWork) {
        *self = Self::Hold(hold);
    }

    /// Opens the window with what can be done with the procedures of the `plan`.
    pub(crate) fn open_procedures(&mut self, plan: &FlightPlan, by_satellites: bool) {
        *self = Self::Procedures(Procedures::window(plan, by_satellites));
    }

    /// Opens the page for a procedure of this kind, which goes into this `plan`. If that is a stored one it has the
    /// `number` with which it was opened.
    pub(crate) fn open_loading(
        &mut self,
        kind: ProcedureKind,
        (plan, number): (&FlightPlan, Option<u32>),
        database: &dyn NavDb,
    ) {
        let page = Loading::new(kind, plan, database).into_stored(number);
        *self = Self::Procedures(Procedures::Loading(page));
    }

    /// Opens the page with the procedures of this kind which this `airport` has.
    pub(crate) fn view(
        &mut self,
        kind: ProcedureKind,
        airport: Option<Waypoint>,
        around: &Around<'_>,
    ) {
        *self = Self::Viewed(Loading::viewed(kind, airport, around));
    }

    /// Whether the menu of that page can load with this option what is chosen on it.
    pub(crate) fn offers(&self, label: &str) -> bool {
        matches!(self, Self::Viewed(page) if page.offers(label))
    }

    /// That page, if it is open.
    pub(crate) const fn viewed(&mut self) -> Option<&mut Loading> {
        match self {
            Self::Viewed(page) => Some(page),
            Self::Closed | Self::Direct(_) | Self::Hold(_) | Self::Procedures(_) => None,
        }
    }

    pub(crate) fn close(&mut self) {
        *self = Self::Closed;
    }

    pub(crate) const fn is_open(&self) -> bool {
        !matches!(self, Self::Closed)
    }

    pub(crate) const fn is_direct(&self) -> bool {
        matches!(self, Self::Direct(_) | Self::Hold(_))
    }

    pub(crate) const fn has_procedures(&self) -> bool {
        matches!(self, Self::Procedures(_))
    }

    /// The page on which a procedure is chosen, if that is open.
    pub(crate) const fn page(&self) -> Option<&Loading> {
        match self {
            Self::Procedures(Procedures::Loading(page)) => Some(page),
            _ => None,
        }
    }

    /// The same, or the page on which the procedures of an airport are looked at.
    pub(crate) const fn loading(&self) -> Option<&Loading> {
        match self {
            Self::Procedures(Procedures::Loading(page)) | Self::Viewed(page) => Some(page),
            _ => None,
        }
    }

    /// Does what this hand does there. If a procedure has come into the plan it says of which kind, and the display shows
    /// the plan from now on.
    pub(crate) fn work(&mut self, act: Act, around: &mut Around<'_>) -> Option<ProcedureKind> {
        let goes = match self {
            Self::Closed | Self::Viewed(_) => return None,
            Self::Direct(direct) => match direct.work(act, around) {
                DirectOutcome::Stay => Goes::On,
                DirectOutcome::Close => Goes::Back,
                DirectOutcome::OpenHold(hold) => {
                    *self = Self::Hold(hold);
                    return None;
                }
            },
            Self::Hold(hold) => {
                if hold.work(act, around) {
                    Goes::On
                } else {
                    Goes::Back
                }
            }
            Self::Procedures(procedures) => procedures.work(act, around),
        };
        let page = self.page().filter(|_| goes == Goes::Loaded);
        let loaded = page.map(Loading::kind);
        if goes != Goes::On {
            self.close();
        }
        loaded
    }

    /// What is open, with the aircraft where `ground` has it.
    pub(crate) fn shown(
        &mut self,
        counted: &Counted,
        ground: &Placed<Whereabouts>,
        now: Time,
    ) -> Option<KeyWindow> {
        let north = counted.setup.units.north;
        Some(match self {
            Self::Closed => return None,
            Self::Direct(direct) => {
                KeyWindow::Direct(direct.shown(&counted.plan, ground, north, is_dark(now)))
            }
            Self::Hold(hold) => {
                let east = ground.either().east.valid();
                KeyWindow::Hold(hold.shown(north, east, is_dark(now)))
            }
            Self::Procedures(Procedures::Window(open)) => {
                let by_satellites = counted.instruments.source() == Source::Satellites;
                open.notice(&counted.plan);
                KeyWindow::Procedures(open.shown(&counted.plan, by_satellites))
            }
            Self::Procedures(Procedures::Loading(page)) | Self::Viewed(page) => {
                KeyWindow::Loading(counted.loading_page(page, now))
            }
        })
    }
}

/// How it goes on when a hand has done something there.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Goes {
    /// It stays open.
    On,
    /// With what was there before it.
    Back,
    /// With the flight plan, into which a procedure has come.
    Loaded,
}

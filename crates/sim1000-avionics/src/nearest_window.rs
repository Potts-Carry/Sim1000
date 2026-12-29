// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The window with the nearest airports in the lower right corner of the flight display, and what stands in its
//! place when the crew wants to know more of one of them.

use avionics_base::navdata::{NavDb, NavPoint, PointKind, WrittenOffset};

use crate::deck::Given;
use crate::engine_strip::{Counted, is_dark};
use crate::flight_display::Window;
use crate::nearest::{Near, Nearest, NearestList, Wanted};
use crate::unit::Act;
use crate::waypoint::Waypoint;
use crate::waypoint_page::{AirportFacts, Part, airport_facts};

/// The softkey that opens the window and closes it.
pub(crate) const KEY: &str = "Nearest";
/// So many airports it shows at a time: 02177-03b#s5-3-nearest-airport.
pub const LINES: usize = 3;

/// Where the cursor stands in the lines of the airport that is selected.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Cursor {
    /// On its identifier.
    #[default]
    Ident,
    /// On its frequency.
    Frequency,
}

/// The window with the list.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NearestWindow {
    /// The airports.
    pub list: NearestList<LINES>,
    /// Where the cursor stands at the one that is selected.
    pub cursor: Cursor,
    /// It is in the dark half of its flashing.
    pub is_dark: bool,
}

/// The window with what there is to know of one airport. Its cursor stands on the button that goes back.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AirportWindow {
    /// The airport.
    pub waypoint: Waypoint,
    /// What the database has on it.
    pub facts: Option<AirportFacts>,
    /// How far the clocks there are from coordinated universal time today, where that is known.
    pub offset: Option<WrittenOffset>,
    /// The database has something on it that cannot be read.
    pub is_unreadable: bool,
}

/// What is remembered while the window is open.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Open {
    list: Nearest,
    cursor: Cursor,
    airport: Option<AirportWindow>,
}

/// The window, open or not. A selection does not outlive it, which is assumed: whoever opens it wants to know
/// what is near now.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(crate) struct NearestAirports(Option<Open>);

impl NearestAirports {
    pub(crate) fn open(&mut self) {
        self.0 = Some(Open::default());
    }

    pub(crate) const fn close(&mut self) {
        self.0 = None;
    }

    pub(crate) const fn is_open(&self) -> bool {
        self.0.is_some()
    }

    /// Does what this hand does in the window. A frequency comes back when the crew takes it over. The cursor stands
    /// at the nearest airport until the crew does something there: then it stays with the one that the crew saw.
    pub(crate) fn work(&mut self, act: Act, database: &dyn NavDb) -> Option<u32> {
        let open = self.0.as_mut()?;
        if matches!(act, Act::LargeFms(_) | Act::SmallFms(_) | Act::Enter) {
            open.list.hold();
        }
        if open.airport.is_some() {
            if matches!(act, Act::Enter | Act::Clear) {
                open.airport = None;
                open.list.turn(1);
            }
            return None;
        }
        match (act, open.cursor) {
            (Act::LargeFms(clicks) | Act::SmallFms(clicks), _) => open.turn(clicks),
            (Act::Enter, Cursor::Ident) => open.look(database),
            (Act::Enter, Cursor::Frequency) => return open.khz(),
            (Act::Clear, _) => self.close(),
            _ => {}
        }
        None
    }

    /// The airport that is selected, or of which the crew sees more.
    pub(crate) fn chosen(&self, database: &dyn NavDb) -> Option<Waypoint> {
        let open = self.0.as_ref()?;
        let of_the_list = || open.list.chosen().map(|near| waypoint(near, database));
        open.airport
            .map(|airport| airport.waypoint)
            .or_else(of_the_list)
    }

    /// Goes on with the aircraft where it is now, and says what the display shows. None: the window is not open.
    pub(crate) fn follow(&mut self, given: Given<'_>, counted: &Counted) -> Option<Window> {
        let open = self.0.as_mut()?;
        let Given {
            now,
            readings,
            database,
        } = given;
        let ground = counted.plan.whereabouts(now, readings);
        let ground = ground.map(|ground| ground.seen_from(counted.setup.units.north));
        let wanted = Wanted::Airports(counted.setup.near_airports.criteria());
        let by = (database, now);
        open.list.follow(wanted, LINES, ground, &counted.points, by);
        if open.khz().is_none() {
            open.cursor = Cursor::Ident;
        }
        Some(match open.airport {
            Some(airport) => Window::Airport(AirportWindow {
                offset: airport.facts.and_then(|facts| facts.offset(readings, now)),
                ..airport
            }),
            None => Window::Nearest(NearestWindow {
                list: open.list.list(),
                cursor: open.cursor,
                is_dark: is_dark(now),
            }),
        })
    }
}

impl Open {
    /// The frequency of the airport that is selected.
    fn khz(&self) -> Option<u32> {
        Some(self.list.chosen()?.landing?.talk?.khz)
    }

    /// Goes from the identifier of an airport to its frequency and on to the next airport, with either ring of the
    /// knob. It ends with the first and the last one, as a menu does.
    fn turn(&mut self, clicks: i8) {
        for _ in 0..clicks.unsigned_abs() {
            let is_on = clicks > 0;
            let leaves = if is_on {
                Cursor::Frequency
            } else {
                Cursor::Ident
            };
            let has_frequency = self.khz().is_some();
            if self.cursor != leaves && (has_frequency || !is_on) {
                self.cursor = leaves;
            } else if self.list.turn(clicks.signum()) {
                let ends = !is_on && self.khz().is_some();
                self.cursor = if ends {
                    Cursor::Frequency
                } else {
                    Cursor::Ident
                };
            }
        }
    }

    /// Opens the window with what there is to know of the airport that is selected.
    fn look(&mut self, database: &dyn NavDb) {
        let Some(near) = self.list.chosen() else {
            return;
        };
        let facts = airport_facts(&near.ident, Part::default(), database);
        self.airport = Some(AirportWindow {
            waypoint: waypoint(near, database),
            facts: facts.unwrap_or_default(),
            offset: None,
            is_unreadable: facts.is_err(),
        });
    }
}

fn waypoint(near: &Near, database: &dyn NavDb) -> Waypoint {
    let mut point = NavPoint::new(near.ident, PointKind::Airport, near.at);
    // One that has gone from the database keeps what the list has of it.
    database
        .airport(&near.ident, &mut |airport| point = airport.point.clone())
        .ok();
    Waypoint::of_the_database(&point, database)
}

// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the crew does on a page with the pointer of its map: it looks at a waypoint, makes one, and measures.
//!
//! The pointer belongs to the page on which it came out, and goes with it. The page of a waypoint that the crew opens
//! with it leads back there.
//!
//! Not here yet: a waypoint that goes into the flight plan at once.

use avionics_base::navdata::PointKind;
use avionics_base::time::Time;

use super::MultiFunctionUnit;
use crate::around::Around;
use crate::deck::{DeckError, Given};
use crate::engine_strip::Counted;
use crate::map::{MapChoice, Pointed, Room};
use crate::unit::Act;
use crate::waypoint::Waypoint;

/// The softkey that leads back from the page of the waypoint.
pub(super) const GO_BACK: &str = "Go Back";
/// The option of the page menu that begins to measure, and what it is called while the crew does.
const MEASURE: &str = "Measure Bearing/Distance";
const STOP: &str = "Stop Measuring";
/// The page with the waypoints of the crew.
const OF_THE_CREW: &str = "User WPT Information";

/// Where the pointer is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Pointing {
    /// The title of the page on which it came out.
    on: &'static str,
    /// That of the page which the crew has opened with it, for as long as that is there.
    opened: Option<&'static str>,
}

/// The title of the page that tells of such a waypoint.
const fn page_of(kind: PointKind) -> Option<&'static str> {
    Some(match kind {
        PointKind::Airport => "Airport Information",
        PointKind::Fix => "Intersection Information",
        PointKind::Ndb => "NDB Information",
        PointKind::Vor => "VOR Information",
        PointKind::VisualPoint => "VRP Information",
        PointKind::User => OF_THE_CREW,
        _ => return None,
    })
}

impl MultiFunctionUnit {
    /// Whether the page is the one that the crew has opened with the pointer.
    pub(super) fn is_opened(&self) -> bool {
        let title = self.shown.title;
        self.pointing.is_some_and(|its| its.opened == Some(title))
    }

    /// At what the pointer points, as the crew has seen it last. None: it is not out on this page.
    pub(super) fn pointed(&self, counted: &Counted) -> Option<Pointed> {
        let is_here = self.pointing.is_some_and(|its| its.on == self.shown.title);
        let is_out = is_here && counted.maps.pages.has_pointer();
        self.shown.map.filter(|_| is_out)?.pointer
    }

    /// Does what the hand does with the joystick, and what a key does while the crew points with it. False: it is for
    /// something else.
    pub(super) fn work_pointer(
        &mut self,
        act: Act,
        given: Given<'_>,
        counted: &mut Counted,
    ) -> Result<bool, DeckError> {
        let is_covered =
            self.shown.menu.is_some() || self.shown.load.is_some() || self.key.is_open();
        let has_cursor = self.waypoints.is_to_enter() || self.user.has_cursor();
        match act {
            Act::PushStick | Act::TiltStick(_) | Act::ReleaseStick => {
                self.work_stick(act, given.now, counted);
                return Ok(true);
            }
            _ if is_covered => {}
            Act::Enter | Act::Clear if self.is_opened() && !has_cursor => {
                if act == Act::Clear {
                    self.clear_held = Some(given.now);
                }
                self.go_back_to_pointer(given.now)?;
                return Ok(true);
            }
            Act::Enter if counted.maps.pages.is_pointer_at_hand() => {
                if let Some(pointed) = self.pointed(counted) {
                    self.enter_pointed(&pointed, given, counted)?;
                    return Ok(true);
                }
            }
            // The keys belong to the cursor of the page now.
            Act::LargeFms(_) | Act::SmallFms(_) | Act::PushFms => {
                counted.maps.pages.lay_pointer_aside();
            }
            _ => {}
        }
        Ok(false)
    }

    fn work_stick(&mut self, act: Act, now: Time, counted: &mut Counted) {
        let choice = &mut counted.maps.pages;
        if self.is_opened() {
            // It is out on another page.
            choice.drop_pointer();
        }
        choice.work_stick(act, self.shown.map.as_ref(), now);
        self.pointing = choice.has_pointer().then_some(Pointing {
            on: self.shown.title,
            opened: None,
        });
    }

    /// Confirms with the pointer: the crew measures from there, or the page of the waypoint opens. Where there is none one
    /// is made.
    fn enter_pointed(
        &mut self,
        pointed: &Pointed,
        given: Given<'_>,
        counted: &mut Counted,
    ) -> Result<(), DeckError> {
        if counted.maps.pages.measures() {
            counted.maps.pages.measure_from_here(given.now);
            return Ok(());
        }
        if pointed.under.is_none() {
            self.open_pointed(OF_THE_CREW, given.now, counted)?;
            let mut around = Around::of(given, counted);
            let name = around.name_on_map();
            self.user.make(name, pointed.at, &mut around);
            return Ok(());
        }
        let found = pointed.waypoint(given.index(&counted.points, &counted.plan));
        if let Some((waypoint, title)) = found.and_then(|it| Some((it, page_of(it.kind)?))) {
            self.open_pointed(title, given.now, counted)?;
            self.show_waypoint(waypoint, given, counted);
        }
        Ok(())
    }

    /// Opens the page with this title. If that is the page with the pointer already, there is no way back.
    fn open_pointed(
        &mut self,
        title: &'static str,
        now: Time,
        counted: &mut Counted,
    ) -> Result<(), DeckError> {
        let on = self.shown.title;
        self.turned = None;
        if on == title {
            counted.maps.pages.drop_pointer();
            self.pointing = None;
            return Ok(());
        }
        self.open(self.titled(title)?, now)?;
        let opened = Some(title);
        self.pointing = Some(Pointing { on, opened });
        Ok(())
    }

    /// Chooses this waypoint on the page for such ones, which is open.
    fn show_waypoint(&mut self, waypoint: Waypoint, given: Given<'_>, counted: &Counted) {
        if waypoint.kind == PointKind::User {
            self.user.choose(waypoint.ident);
            return;
        }
        let north = counted.setup.units.north;
        self.waypoints
            .follow(self.shown.title, given, &counted.plan, north);
        self.waypoints.choose(waypoint, &counted.plan);
    }

    /// Goes back to the page on which the pointer came out.
    pub(super) fn go_back_to_pointer(&mut self, now: Time) -> Result<(), DeckError> {
        let Some(pointing) = self.pointing.filter(|_| self.is_opened()) else {
            return Ok(());
        };
        (self.turned, self.shown.menu) = (None, None);
        self.open(self.titled(pointing.on)?, now)?;
        self.pointing = Some(Pointing {
            opened: None,
            ..pointing
        });
        Ok(())
    }

    /// Goes on with the pointer. It goes with its page, and stays while the page is open that the crew has opened with
    /// it.
    pub(super) fn follow_pointer(&mut self, now: Time, room: Option<Room>, counted: &mut Counted) {
        let choice = &mut counted.maps.pages;
        if self.is_opened() {
            choice.rest_pointer(now);
            return;
        }
        let is_here = self.pointing.is_some_and(|its| its.on == self.shown.title);
        choice.follow_pointer(now, room.filter(|_| is_here));
        if !choice.has_pointer() {
            self.pointing = None;
        }
    }

    /// What the crew has chosen for the map of this page.
    pub(super) fn map_choice(&self, counted: &Counted) -> MapChoice {
        if self.is_opened() {
            counted.maps.pages.without_pointer()
        } else {
            counted.maps.pages
        }
    }

    /// Whether the option of the menu with this label can be chosen: there is something to measure from.
    pub(super) fn offers_to_measure(&self, label: &str) -> bool {
        let is_known = |map: &crate::map::Map| map.at.either().is_some();
        label == MEASURE && self.shown.map.as_ref().is_some_and(is_known)
    }

    /// Names it by what it does now.
    pub(super) fn name_measuring(&mut self, counted: &Counted) {
        if let Some(menu) = self.shown.menu.as_mut()
            && counted.maps.pages.measures()
        {
            menu.rename(MEASURE, STOP);
        }
    }

    /// Does it. False: the label is another one's.
    pub(super) fn choose_of_pointer(
        &mut self,
        label: &str,
        now: Time,
        counted: &mut Counted,
    ) -> bool {
        let choice = &mut counted.maps.pages;
        match label {
            MEASURE => {
                let map = self.shown.map.as_ref();
                let at = map.and_then(|map| map.at.either());
                choice.begin_to_measure(map, at, now);
            }
            STOP => choice.drop_pointer(),
            _ => return false,
        }
        self.pointing = choice.has_pointer().then_some(Pointing {
            on: self.shown.title,
            opened: None,
        });
        true
    }
}

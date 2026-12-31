// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The plan stays on its leg: because the crew has stopped it and selects the course to the waypoint itself, or
//! because it waits for the crew at a place where it never goes on by itself. One softkey does both.
//!
//! Not here yet: that the plan stops when the final approach fix is flown direct to at a large angle.

use avionics_base::command::carry_out;
use avionics_base::earth::{LatLon, wrap_360};
use avionics_base::legs::{Moving, Path, Segment};
use avionics_base::navdata::FixRole;
use avionics_base::readings::{Bearing, Degrees};
use avionics_plan::{ActiveLeg, Direct, Guidance, Here, LegId, Part, PlanCommand, Waits};
use avionics_systems::selected::SelectedHeading;

use super::FlightPlan;
use crate::setup::North;
use crate::softkeys::levels::{KeyState, Row};
use crate::unit::once_round;

/// The label of the softkey, and the one it has while the plan waits for the crew.
pub(crate) const KEY: &str = "OBS";
const WAITS: &str = "SUSP";

/// Nearer to its waypoint than this the direction of a course is not measured, nautical miles.
const NEAR_NM: f64 = 0.1;

/// Why the plan stays on its leg.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Held {
    /// The crew has stopped it, and selects the course.
    ByCrew,
    /// It waits for the crew.
    ByPlan,
}

/// The aircraft at the last step, while it was known how it moves.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Seen {
    pub(super) moving: Moving,
    /// How far magnetic north lies to the east of true north there.
    pub(super) east: Option<Degrees>,
}

impl FlightPlan {
    /// Why it stays on its leg. None while it goes on by itself, which is taken of a leg that ends at an
    /// altitude too. Basis: assumed, as it is that a leg which the crew ends waits like the point of the
    /// missed approach.
    pub(crate) fn held(&self) -> Option<Held> {
        match self.navigation.waits()? {
            Waits::Stopped => Some(Held::ByCrew),
            Waits::AtMissedPoint | Waits::Holding | Waits::ForCrew => Some(Held::ByPlan),
            Waits::ForAltitude => None,
        }
    }

    /// The course that the crew has selected, from 1 to 360 degrees from magnetic north. None while the plan
    /// has its own.
    pub(crate) fn selected(&self) -> Option<u16> {
        self.selected.filter(|_| self.held() == Some(Held::ByCrew))
    }

    /// The same as a display shows it that counts from this `north`, which is that of the waypoint too.
    pub(crate) fn selected_from(&self, north: North) -> Option<u16> {
        let degrees = self.selected()?;
        let waypoint = self.navigation.active()?.leg().ends_at()?.at;
        north.whole(degrees, (self.variation.0)(waypoint).map(Degrees))
    }

    /// How the softkey stands on a display that goes by the satellites, or by a radio. A plan that is held can
    /// go on with either; that is assumed.
    pub(crate) fn key(&self, by_satellites: bool) -> KeyState {
        match self.held() {
            Some(_) => KeyState::On,
            None if by_satellites && self.own_course().is_some() => KeyState::Ready,
            None => KeyState::Unavailable,
        }
    }

    /// Names the softkey among those of a display.
    pub(crate) fn name_key(&self, row: &mut Row) {
        if self.held() == Some(Held::ByPlan) {
            for key in row.iter_mut().flatten().filter(|key| key.label == KEY) {
                key.label = WAITS;
            }
        }
    }

    /// Presses the softkey: a plan that is held goes on, and another one stops.
    ///
    /// The course that was shown stays the figure, and is told by the magnetic north of the waypoint from then
    /// on, so that the bar can move: 02177-03b#s2-1-obs-mode. One that the plan follows since the crew has
    /// selected it is there already, and does not turn with the place of the aircraft. In the turn onto the next
    /// leg the course of that is shown.
    pub(crate) fn press(&mut self) {
        if self.held().is_none() {
            if let Some(shown) = self.own_course() {
                let given = self.given_course().filter(|_| !self.turns_onward());
                self.go_by(given.unwrap_or(shown));
            }
            return;
        }
        let here = self.here();
        if let Some((leg, waypoint)) = self.behind_the_waypoint(here) {
            carry_out(&mut self.navigation, &PlanCommand::Activate(leg), &here).ok();
            // It begins at the waypoint. From here a leg that is over by now would be one that the crew has
            // activated with its end behind, and there the plan stays.
            if let Some(waypoint) = waypoint {
                self.take_up_at(waypoint);
                self.take_up();
                self.begin_here(here);
            }
        } else {
            // Behind the last leg there is nothing to go on to: a course of the crew ends, and a plan that waits
            // stays there.
            carry_out(&mut self.navigation, &PlanCommand::GoOn, &here).ok();
        }
        self.take_up();
    }

    /// Turns the course that the crew selects.
    pub(crate) fn turn(&mut self, clicks: i8) {
        if let Some(degrees) = self.selected() {
            self.go_by(once_round(
                i32::from(degrees).saturating_add(i32::from(clicks)),
            ));
        }
    }

    /// Selects the course from where the aircraft is to the waypoint.
    pub(crate) fn centre(&mut self) {
        let straight = || {
            let there = self.navigation.active()?.leg().ends_at()?.at;
            self.course_into(there, self.seen?.moving.at, North::Magnetic)
        };
        if let Some(course) = self.selected().and_then(|_| straight()) {
            self.go_by(course);
        }
    }

    /// Begins the active leg anew where the aircraft is, when the plan has come to it over legs that are behind
    /// and it leads to no other point than the one before. So it is as when the crew lets go at that point: a
    /// hold is flown to before it is entered, and a climb goes on from here.
    fn begin_here(&mut self, here: Here) {
        let round = || {
            let place = self.navigation.active_place()?;
            let legs = self.navigation.plan().legs();
            let (before, active) = (legs.get(place.checked_sub(1)?)?, legs.get(place)?);
            let there = before.ends_at()?.at;
            let leads_on = active.ends_at().is_some_and(|point| point.at != there);
            (!leads_on).then(|| active.id())
        };
        if let Some(round) = round() {
            carry_out(&mut self.navigation, &PlanCommand::Activate(round), &here).ok();
        }
    }

    /// The leg that follows, when the course that the crew has selected leads away from its waypoint, and where
    /// that leg begins if it leads to another point. One that goes round its waypoint, or up to an altitude, is
    /// not flown before the aircraft comes to it.
    fn behind_the_waypoint(&self, here: Here) -> Option<(LegId, Option<LatLon>)> {
        self.selected()?;
        let is_behind = !self.along_selected(here.at?)?.is_to;
        let waypoint = self.navigation.active()?.leg().ends_at()?.at;
        let next = self
            .navigation
            .plan()
            .legs()
            .get(self.navigation.next_place()?)?;
        let leads_on = next.ends_at().is_some_and(|point| point.at != waypoint);
        is_behind.then(|| (next.id(), leads_on.then_some(waypoint)))
    }

    /// How an aircraft `at` this place lies to a course that the crew has selected, which is the straight line
    /// through the waypoint. The guidance of the core is another one there: that of the way on which it leads
    /// the aircraft onto this line. In the turn onto the next leg, and for a course of the plan, there is none.
    ///
    /// Until the core tells it: this goes when `Navigation::guidance` counts from the selected course itself.
    pub(super) fn along_selected(&self, at: LatLon) -> Option<Guidance> {
        let active = self.navigation.active()?;
        let course_deg = active.direct()?.course_deg?;
        let there = active.leg().ends_at()?.at;
        if self.turns_onward() {
            return None;
        }
        let place = at.about(there, course_deg);
        let is_to = place.along_nm < 0.0;
        let shown_deg = if place.along_nm < -NEAR_NM {
            let abeam = there.moved(wrap_360(course_deg + 180.0), -place.along_nm);
            abeam.course_deg(there)
        } else if place.along_nm > NEAR_NM {
            let abeam = there.moved(course_deg, place.along_nm);
            wrap_360(abeam.course_deg(there) + 180.0)
        } else {
            course_deg
        };
        Some(Guidance {
            shown_deg,
            course_deg: shown_deg,
            across_nm: Some(place.across_nm),
            turn: None,
            to_go_nm: -place.along_nm,
            is_to,
        })
    }

    /// The turn onto the next leg has begun.
    fn turns_onward(&self) -> bool {
        self.navigation.flown().is_some_and(|flown| {
            let row = flown.row();
            row.next.turning.is_some()
                && matches!(flown.piece(), Some(Segment::Arc { .. }))
                && row.segments.last() == flown.piece()
        })
    }

    /// The course of the active leg, where the crew may select another one in its place.
    fn own_course(&self) -> Option<u16> {
        let (active, seen) = (self.navigation.active()?, self.seen?);
        (self.variation.0)(active.leg().ends_at()?.at)?;
        if self.is_fixed(active) {
            return None;
        }
        self.course(Some(seen.moving.at), seen.east, North::Magnetic)?
            .degrees
    }

    /// The course at its waypoint with which that is flown to direct, from the magnetic north there.
    fn given_course(&self) -> Option<u16> {
        let active = self.navigation.active()?;
        let east = (self.variation.0)(active.leg().ends_at()?.at)?;
        let magnetic = Bearing(wrap_360(active.direct()?.course_deg? - east));
        SelectedHeading::next_to(magnetic).map(SelectedHeading::degrees)
    }

    /// The course is not for the crew to select: that of the final approach, and that of a hold.
    fn is_fixed(&self, active: &ActiveLeg) -> bool {
        let leg = active.leg();
        let is_final = || {
            let place = self.navigation.active_place().unwrap_or_default();
            let mut before = self.navigation.plan().legs().iter().take(place);
            leg.part() == Part::Approach
                && !leg.role().is_missed()
                && before.any(|leg| leg.role() == FixRole::Final)
        };
        matches!(leg.leg().path(), Path::Hold { .. }) || is_final()
    }

    /// Flies to the waypoint, or on from it, along this course.
    fn go_by(&mut self, degrees: u16) {
        let Some(active) = self.navigation.active() else {
            return;
        };
        let Some(point) = active.leg().ends_at().cloned() else {
            return;
        };
        let Some(east) = (self.variation.0)(point.at) else {
            return;
        };
        let direct = Direct {
            course_deg: Some(wrap_360(f64::from(degrees) + east)),
            ..active.direct().unwrap_or(Direct::STRAIGHT)
        };
        let command = match self.navigation.active_place() {
            Some(_) => PlanCommand::DirectTo {
                leg: active.leg().id(),
                direct,
            },
            None => PlanCommand::DirectToPoint { point, direct },
        };
        let here = self.here();
        let flown = carry_out(&mut self.navigation, &command, &here)
            .and_then(|_| carry_out(&mut self.navigation, &PlanCommand::Stop, &here));
        if flown.is_ok() {
            self.selected = Some(degrees);
            self.take_up();
        }
    }

    /// Takes up the leg as it is now, so that its line is there with the next picture.
    /// Carries out a holding-pattern command and refreshes tracked course/revision state.
    pub(crate) fn carry_hold(
        &mut self,
        command: &PlanCommand,
        here: Here,
    ) -> Result<(), avionics_plan::PlanRefusal> {
        self.carry_out(command, here)?;
        self.take_up();
        Ok(())
    }

    pub(super) fn take_up(&mut self) {
        // The arrow of the leg that a hand has chosen has not turned over.
        self.turned = None;
        if let Some(seen) = self.seen {
            let _is_turned = self.go_on(&seen.moving);
        }
    }

    /// The plan goes on as if the aircraft were at this place, where it is not: the scale of the bar stays.
    pub(super) fn take_up_at(&mut self, at: LatLon) {
        if let Some(seen) = self.seen {
            let _outcome = self.navigation.step(&Moving { at, ..seen.moving });
        }
    }

    fn here(&self) -> Here {
        Here {
            at: self.seen.map(|seen| seen.moving.at),
        }
    }
}

// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the crew is told of the turn that comes next along the plan: 02177-03b#when-does-turn-anticipation-begin.
//!
//! Not here yet: the message before a steep turn, the words before a hold, and those before a leg on a heading
//! whose waypoint is not flown over, of which the core does not tell.

use avionics_base::earth::wrap_360;
use avionics_base::legs::{Flown, Path, Segment, Side};
use avionics_base::readings::Bearing;
use avionics_plan::TurnAhead;
use avionics_systems::selected::SelectedHeading;

use super::FlightPlan;
use super::held::Seen;

/// So many seconds before a turn it is announced.
const BEFORE_S: f64 = 10.0;
/// Up to so many degrees the next course is announced, and from there on a turn. The guide has both and does
/// not say when which. Basis: assumed.
const SMALL_DEG: f64 = 10.0;

/// What changes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Change {
    /// The aircraft turns to this side.
    Turn(Side),
    /// The course is another one.
    Track,
    /// The next leg is flown on a heading.
    Heading,
}

/// What is said of the next turn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cue {
    /// What changes.
    pub change: Change,
    /// The course or heading behind the turn, from 1 to 360 degrees from magnetic north.
    pub degrees: u16,
    /// In how many seconds. None: now.
    pub seconds: Option<u8>,
}

impl FlightPlan {
    /// What is said after another step, `last` having been said before. That a turn which nobody has announced
    /// is not told of, such as the one onto a leg that the crew has just activated, is assumed; so is that the
    /// words for now stay until the next leg is the active one.
    pub(super) fn cue_behind(&self, last: Option<Cue>) -> Option<Cue> {
        last.filter(|_| self.is_turning())
            .map(|cue| Cue {
                seconds: None,
                ..cue
            })
            .or_else(|| self.counted())
    }

    /// The turn ahead, once it is so near. The core tells of none while the plan is held, and of none behind a
    /// leg that an altitude or the crew ends.
    fn counted(&self) -> Option<Cue> {
        let seen = self.seen?;
        let turn = self.navigation.turn_ahead(&seen.moving)?;
        let (is_heading, onto_deg) = self.leads_onto(&turn)?;
        let onto = Bearing(wrap_360(onto_deg - seen.east?.0));
        let kt = seen.moving.pace.ground_kt(seen.moving.track_deg);
        Some(Cue {
            change: match is_heading {
                _ if turn.change_deg > SMALL_DEG => Change::Turn(turn.side),
                true => Change::Heading,
                false => Change::Track,
            },
            degrees: SelectedHeading::next_to(onto)?.degrees(),
            seconds: Some(begun(turn.to_go_nm / kt * 3_600.0)?),
        })
    }

    /// Where `turn` leads to, true, degrees, and whether that is a heading.
    fn leads_onto(&self, turn: &TurnAhead) -> Option<(bool, f64)> {
        let flown = self.navigation.flown()?;
        let (row, now) = (flown.row(), flown.piece()?);
        let is_now = |piece: &&Segment| !core::ptr::eq(*piece, now);
        let ahead = row.segments.iter().skip_while(is_now).skip(1);
        let bends = ahead.filter(|piece| is_bend(piece)).count();
        // The last bend is the first half of the turn onto the next leg. Without one that begins behind the
        // end of this leg.
        let is_onward = bends == 0 || (bends == 1 && row.next.turning.is_some());
        let next = self.navigation.next_place().filter(|_| is_onward);
        let next = next.and_then(|place| self.navigation.plan().legs().get(place));
        if let Some(Path::Heading { deg }) = next.map(|leg| leg.leg().path()) {
            return Some((true, *deg));
        }
        let by_deg = match turn.side {
            Side::Left => -turn.change_deg,
            Side::Right => turn.change_deg,
        };
        Some((false, now.end_course_deg() + by_deg))
    }

    /// The aircraft flies a turn that leads onto another course, and not the rest of one behind which the next
    /// leg has already begun.
    fn is_turning(&self) -> bool {
        self.navigation.flown().is_some_and(|flown| {
            let is_rest = flown.is_turned_onto() && flown.piece() == flown.row().segments.first();
            flown.piece().is_some_and(is_bend) && !is_rest && self.is_on(flown)
        })
    }

    /// The aircraft is no farther from the turn than its radius. A simulator may put it elsewhere without a
    /// word, and the core still has it in the turn then. The distance is assumed.
    ///
    /// Until the core tells it: this goes when `Navigation::step` leaves a turn in which the aircraft is not.
    fn is_on(&self, turn: &Flown) -> bool {
        let across = |seen: Seen| Some(turn.located(seen.moving.at)?.across_nm.abs());
        let radius = turn.piece().and_then(Segment::radius_nm);
        let across = self.seen.and_then(across);
        across
            .zip(radius)
            .is_some_and(|(nm, radius)| nm <= radius.abs())
    }
}

const fn is_bend(piece: &Segment) -> bool {
    matches!(piece, Segment::Arc { .. })
}

/// The seconds that have begun, while they are few enough to be counted.
fn begun(seconds: f64) -> Option<u8> {
    if !(0.0..=BEFORE_S).contains(&seconds) {
        return None;
    }
    let whole = seconds as u8;
    Some(whole.saturating_add(u8::from(seconds > f64::from(whole))))
}

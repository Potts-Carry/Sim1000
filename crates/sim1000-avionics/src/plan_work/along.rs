// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! A new point on the way of the active flight plan, so many nautical miles before or behind one that is there:
//! 02177-03b#s5-5-along-track-offsets.
//!
//! Not here yet: such a point beside its own on the map.

use avionics_base::command::Decide;
use avionics_base::earth::LatLon;
use avionics_base::memory::Ident;
use avionics_plan::{Here, LegId, LegSource, PlanCommand, PlanLeg};

use super::altitude::leg;
use super::{PlanWork, Spot, Step};
use crate::around::Around;
use crate::flight_plan::Navigation;
use crate::setup_page::{NumberEntry, Shape};

/// The option of the menu that begins it, and the softkey that does.
const LABELS: [&str; 2] = ["Create ATK Offset Waypoint", "ATK OFS"];

/// A sign and three figures for so many nautical miles.
const MILES: Shape = Shape {
    has_sign: true,
    largest: &[9, 9, 9],
};

/// An aircraft is taken to be so many nautical miles away while nobody has said where it is.
const AWAY_NM: f64 = 10.0;

/// The distance that is being entered, and what it is measured from.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct AlongEntry {
    from: LegId,
    pub(super) ident: Ident,
    pub(super) nm: NumberEntry,
}

/// Whether the point was put on the way at a distance from another one.
pub(super) const fn is_along(leg: &PlanLeg) -> bool {
    matches!(leg.source(), LegSource::Along(_))
}

/// Whether there is a place for a new point a mile before or behind the end of this leg. From one that was itself put
/// on the way none is measured, as its name would tell the distance from another point.
fn has_room(navigation: &Navigation, leg: &PlanLeg) -> bool {
    let active = navigation.active().filter(|it| it.leg().id() == leg.id());
    let away = |at: LatLon| {
        // Of the active leg only the part that is ahead of the aircraft counts.
        let course = active?.figures().course_deg.unwrap_or_default();
        Some(at.moved(course + 180.0, AWAY_NM))
    };
    let here = Here {
        at: leg.known_end().and_then(away),
    };
    let can = |nm| {
        let of = leg.id();
        let command = PlanCommand::InsertAlong { of, nm };
        navigation.decide(&command, &here).is_ok()
    };
    !is_along(leg) && (can(-1.0) || can(1.0))
}

impl PlanWork {
    /// The leg at the cursor, if this option or softkey can put a point beside its end.
    fn along<'a>(&self, label: &str, navigation: &'a Navigation) -> Option<&'a PlanLeg> {
        let id = self.leg(navigation).filter(|_| LABELS.contains(&label))?;
        leg(navigation, id).filter(|leg| has_room(navigation, leg))
    }

    /// Whether this option or softkey begins the entry of a distance now.
    pub(crate) fn offers_along(&self, label: &str, navigation: &Navigation) -> bool {
        self.along(label, navigation).is_some()
    }

    /// Begins it, with the sign of a point before the one at the cursor. False: the label is for something else, or
    /// there is no place for a point.
    pub(crate) fn begin_along(&mut self, label: &str, navigation: &Navigation) -> bool {
        let its = self.along(label, navigation);
        let Some((leg, point)) = its.and_then(|leg| Some((leg, leg.ends_at()?))) else {
            return false;
        };
        self.step = Step::Along(AlongEntry {
            from: leg.id(),
            ident: point.ident,
            nm: NumberEntry::of(None, MILES).negative(),
        });
        true
    }

    /// Puts the point there. The cursor stays on the one that it is measured from. Without a distance the entry stays
    /// open.
    pub(super) fn enter_along(&mut self, entry: AlongEntry, around: &mut Around<'_>) {
        let nm = f64::from(entry.nm.number());
        if nm == 0.0 {
            self.step = Step::Along(entry);
            return;
        }
        let of = entry.from;
        self.spot = Some(Spot::Leg(of));
        self.carry_out(&PlanCommand::InsertAlong { of, nm }, around);
    }
}

// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The active flight plan: how much goes into it, and the rules by which this deck works it. The plan
//! itself is that of the core.

use avionics_base::command::carry_out;
use avionics_base::earth::LatLon;
use avionics_base::memory::List;
use avionics_base::navdata::NavPoint;
use avionics_base::time::Time;
use avionics_plan::{
    ActiveRemoved, DestinationLeg, Here, Inverting, LegId, MissedApproach, Numbers, Part,
    PlanCommand, PlanEnd, PlanLeg, PlanRefusal, PlanRules, ProcedureAirport, TurnedAirway,
    UnitNumber,
};

use crate::plan_comment::PlanComment;
use crate::setup::{ScaleChoice, elevation};
use crate::temperature_compensation::{DestinationAir, EnteredTemperature};

mod approach;
mod direct;
pub(crate) mod held;
mod lacks;
mod localizer;
mod low_altitude;
mod ocean;
pub(crate) mod phases;
mod procedures;
pub(crate) mod reckoned;
mod retained;
mod scale;
mod stored;
pub(crate) mod underway;

use crate::approach_radio::ApproachEvent;
use crate::dead_reckoning::DeadReckoning;
pub use approach::{Approach, Glidepath, Lies};
pub(crate) use direct::{Destination, How};

pub use held::Held;
pub use phases::Phase;
pub use underway::Turns;

/// The most points of a plan, those of airways and procedures among them. The core counts legs, and
/// that each point is a leg is derived.
pub const LEGS: usize = 100;

/// The rules in which decks differ.
pub const RULES: PlanRules = PlanRules {
    // The airport is flown over, and the approach follows it.
    destination: DestinationLeg::StaysBeforeApproach,
    active_removed: ActiveRemoved::DirectToIt,
    // The guide says that the order is reversed, and nothing of procedures, which lead one way only.
    // Basis: assumed.
    inverting: Inverting::LeavesThemOut,
    turned_airway: TurnedAirway::BecomesPoints,
    // A departure holds the origin. That an arrival and an approach hold the destination is assumed.
    procedure_airport: ProcedureAirport::AtTheEnd,
    // A new approach takes the place of the old one, and its missed approach goes with that. The guide says
    // nothing of one that is flown. Basis: assumed.
    missed_approach: MissedApproach::GoesWithIt,
};

/// A flight plan of this deck, and the leg of it that is flown.
pub type Navigation = avionics_plan::Navigation<LEGS>;

/// How far magnetic north lies to the east of true north at a place, degrees. None where one goes by
/// true north, or where nobody knows it. A host gives it, as the model of the field is no part of this
/// logic.
#[derive(Debug, Clone, Copy)]
pub struct Variation(pub fn(LatLon) -> Option<f64>);

impl Variation {
    /// Known nowhere.
    const NOWHERE: Self = Self(|_| None);
}

impl Default for Variation {
    /// Known nowhere.
    fn default() -> Self {
        Self::NOWHERE
    }
}

impl PartialEq for Variation {
    fn eq(&self, other: &Self) -> bool {
        core::ptr::fn_addr_eq(self.0, other.0)
    }
}

/// Those of the legs that come from a stored plan, which count as those of another unit.
pub(crate) const STORED_NUMBERS: Numbers = Numbers::of(match UnitNumber::new(1) {
    Some(unit) => unit,
    None => UnitNumber::ONLY,
});

/// The plan of the deck.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct FlightPlan {
    navigation: Navigation,
    /// How often a hand has changed the plan. The number that the core has for it goes on with another active
    /// leg too.
    changes: u32,
    /// How many direct courses have been begun. It begins again after the last number.
    directs: u32,
    /// How often a hand has activated a leg, direct courses too. It begins again after the last number.
    begun: u32,
    /// By which its courses are told from magnetic north.
    pub(crate) variation: Variation,
    /// By which it goes from leg to leg.
    pub(crate) turns: Turns,
    /// The scale of the deviation, once the plan has been flown.
    scale: Option<phases::CourseScale>,
    /// The one that the crew has chosen.
    chosen: ScaleChoice,
    /// Whether airports are far away.
    ocean: ocean::Ocean,
    /// The phase of the flight where its place was known last. None: it was never known on this leg.
    phase: Option<phases::Phase>,
    /// The aircraft at the last step. None without a place, or a direction in which it moves.
    seen: Option<held::Seen>,
    /// When the aircraft came through the middle of a turn, for as long as the arrow of the course says so.
    turned: Option<Time>,
    /// The course that the crew has selected last.
    selected: Option<u16>,
    /// What the crew has entered of the air at its end.
    entered: EnteredTemperature,
    /// What is kept of the approach in it.
    approach: approach::OnApproach,
    /// What has become of that approach since the radios were tuned last.
    event: Option<ApproachEvent>,
    /// Where the aircraft is while the satellites do not tell it.
    reckoning: DeadReckoning,
    /// Since when the aircraft is too low for the final fix ahead.
    low_since: Option<Time>,
    /// Gives the legs of stored plans numbers that no leg has that is entered here.
    numbers: Numbers,
    /// What the crew has written about it.
    comment: PlanComment,
    /// What the memory has of it for the time after a loss of power.
    retained: retained::Retained,
}

impl Default for FlightPlan {
    /// Nothing is in it.
    fn default() -> Self {
        Self::NONE
    }
}

impl FlightPlan {
    /// Without a leg. As a constant it is written where it is to lie.
    pub(crate) const NONE: Self = Self {
        navigation: Navigation::new(RULES, UnitNumber::ONLY),
        changes: 0,
        directs: 0,
        begun: 0,
        variation: Variation::NOWHERE,
        turns: Turns::USUAL,
        scale: None,
        chosen: ScaleChoice::Automatic,
        ocean: ocean::Ocean::NONE,
        phase: Some(phases::Phase::Enroute),
        seen: None,
        turned: None,
        selected: None,
        entered: EnteredTemperature::NONE,
        approach: approach::OnApproach::NONE,
        event: None,
        reckoning: DeadReckoning::NONE,
        low_since: None,
        numbers: STORED_NUMBERS,
        comment: PlanComment::EMPTY,
        retained: retained::Retained::Rests,
    };

    pub(crate) const fn navigation(&self) -> &Navigation {
        &self.navigation
    }

    /// The airport where it ends: that of an arrival or an approach, or else the last one in it, also with other
    /// points behind it, as with the phases of flight. An airport that others follow is that of departure where
    /// the plan begins with it. Basis of all but the first: assumed.
    pub(crate) fn destination(&self) -> Option<&NavPoint> {
        let plan = self.navigation.plan();
        let legs = plan.legs();
        let first_landing = usize::from(legs.len() > 1);
        let mut landing = legs.iter().skip(first_landing).rev();
        let last = || landing.find_map(|leg| leg.point().filter(|point| point.is_airport()));
        plan.destination().map(|end| &end.airport).or_else(last)
    }

    /// How high the fields lie where it begins and where it ends, in feet: their runways, if those are chosen.
    pub(crate) fn field_elevations(&self) -> [Option<i16>; 2] {
        let plan = self.navigation.plan();
        let of = |end: Option<&PlanEnd>| {
            let runway = end.and_then(|end| end.runway.as_ref());
            runway.map(|runway| runway.elevation_ft)
        };
        let origin = plan.origin().and_then(|end| end.airport.elevation_ft);
        let destination = self.destination().and_then(|airport| airport.elevation_ft);
        [
            of(plan.origin()).or(origin),
            of(plan.destination()).or(destination),
        ]
        .map(|feet| feet.and_then(elevation))
    }

    /// The air at its end.
    pub(crate) fn destination_air(&self) -> Option<DestinationAir> {
        Some(self.entered.at(self.destination()?))
    }

    /// The temperature that the crew has entered, whichever airport it is for.
    pub(crate) const fn temperature(&self) -> EnteredTemperature {
        self.entered
    }

    /// Goes by the `temperature` that the crew has entered on another page.
    pub(crate) const fn set_temperature(&mut self, temperature: EnteredTemperature) {
        self.entered = temperature;
    }

    /// Makes the air at its end so many degrees warmer. Without an airport there nothing can be entered.
    pub(crate) fn turn_temperature(&mut self, clicks: i8) {
        let mut entered = self.entered;
        if let Some(airport) = self.destination() {
            entered.turn(clicks, airport);
        }
        self.entered = entered;
    }

    /// What the crew has written about it. It is empty where the crew has written nothing.
    pub(crate) const fn comment(&self) -> &PlanComment {
        &self.comment
    }

    /// Takes over what a hand has written about it. True: that is something else.
    pub(crate) fn rename(&mut self, comment: PlanComment) -> bool {
        let is_new = self.comment != comment;
        if is_new {
            self.comment = comment;
            self.changes = self.changes.wrapping_add(1);
        }
        is_new
    }

    /// How often a hand has changed it. It begins again after the last number.
    pub(crate) const fn changes(&self) -> u32 {
        self.changes
    }

    /// How many direct courses have been begun. It begins again after the last number.
    pub(crate) const fn directs(&self) -> u32 {
        self.directs
    }

    /// The place where the aircraft is, or else where it is reckoned to be.
    fn or_reckoned(&self, here: Here) -> Here {
        Here {
            at: here.at.or_else(|| self.reckoned().map(|(at, _)| at)),
        }
    }

    /// Does what a hand asks for, with the aircraft `here`, or where it is reckoned to be. True: that changed the
    /// plan.
    pub(crate) fn carry_out(
        &mut self,
        command: &PlanCommand,
        here: Here,
    ) -> Result<bool, PlanRefusal> {
        let here = self.or_reckoned(here);
        let is_turned = matches!(command, PlanCommand::Invert);
        if is_turned && self.navigation.active_place().is_some() && self.selected().is_some() {
            // The way back begins with the leg that the aircraft is on, and not at the waypoint of the course
            // that the crew has selected, which may be far behind.
            self.press();
        }
        let behind = self.legs_behind().filter(|_| is_turned);
        let outcome = carry_out(&mut self.navigation, command, &here)?;
        if outcome.plan_changed {
            self.changes = self.changes.wrapping_add(1);
        }
        if matches!(command, PlanCommand::Clear) {
            // It was about the plan that is gone. Basis: assumed.
            self.comment = PlanComment::EMPTY;
        }
        if let Some(behind) = behind {
            self.fly_back(&behind, here);
        }
        // One to the leg that is flown already does not change which that is, and begins its line anew.
        let begins_a_leg = matches!(
            command,
            PlanCommand::Activate(_)
                | PlanCommand::DirectTo { .. }
                | PlanCommand::DirectToPoint { .. }
        );
        if begins_a_leg {
            self.approach.begin_anew();
            self.begun = self.begun.wrapping_add(1);
        }
        if matches!(
            command,
            PlanCommand::DirectTo { .. } | PlanCommand::DirectToPoint { .. }
        ) {
            self.directs = self.directs.wrapping_add(1);
        }
        if is_turned || begins_a_leg || outcome.active_changed {
            self.take_up();
        }
        self.settle(here.at);
        Ok(outcome.plan_changed)
    }

    /// The legs that the flight has behind it: those before the one that is flown, and all of them while none
    /// is. None on a direct course to a point outside the plan, which goes on whatever becomes of that.
    fn legs_behind(&self) -> Option<List<LegId, LEGS>> {
        let legs = self.navigation.plan().legs();
        let flown = match self.navigation.active_place() {
            None if self.navigation.active().is_some() => return None,
            flown => flown.unwrap_or(legs.len()),
        };
        let mut behind = List::new();
        for leg in legs.iter().take(flown) {
            // It has as many places as the plan.
            behind.push(leg.id()).ok()?;
        }
        Some(behind)
    }

    /// Activates the plan that was turned round just now, in which these legs lay `behind`. The guide wants that
    /// for the way back to where the flight began, and does not say with which leg: the one to the last point
    /// that lay behind in the plan and is still there, whichever way the aircraft was flying. Procedures are
    /// left out, and to the new origin no leg leads. Basis: assumed.
    fn fly_back(&mut self, behind: &List<LegId, LEGS>, here: Here) {
        let legs = self.navigation.plan().legs();
        let leads_back =
            |leg: &PlanLeg| leg.part() != Part::Origin && behind.items().contains(&leg.id());
        let Some(place) = legs.iter().position(leads_back) else {
            return;
        };
        let Some(id) = legs.get(place).map(PlanLeg::id) else {
            return;
        };
        let before = place.checked_sub(1).and_then(|before| legs.get(before));
        let from = before.and_then(PlanLeg::known_end);
        carry_out(&mut self.navigation, &PlanCommand::Activate(id), &here).ok();
        // It begins at the point before it. From where the aircraft is, one that is over by now would be one
        // that the crew has activated with its end behind, and there the plan stays.
        if let Some(from) = from {
            self.take_up_at(from);
        }
    }

    /// Takes everything out, and flies no leg any more.
    pub(crate) fn clear(&mut self) {
        self.entered = EnteredTemperature::NONE;
        self.comment = PlanComment::EMPTY;
        // It is refused when nothing is there, and that is as good.
        let _refused = carry_out(&mut self.navigation, &PlanCommand::Clear, &Here::default());
        self.settle(None);
    }

    /// Without a leg nothing stays of what belonged to the last one, so that it does not go over to another
    /// plan while no place is known.
    fn settle(&mut self, at: Option<LatLon>) {
        self.phase = self.phase_at(at, None);
        self.scale = self.scale.filter(|_| self.navigation.active().is_some());
    }
}

#[cfg(test)]
pub(crate) mod tests;

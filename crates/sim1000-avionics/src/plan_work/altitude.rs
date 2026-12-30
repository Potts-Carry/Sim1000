// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the crew does with the altitude beside a point of the active flight plan: it enters another one, takes it
//! away, or has the published one back.
//!
//! The first click of the small ring opens the entry with what is there, or with noughts:
//! 02177-03b#s5-5-entering-or-modifying-a-baro-qfe-altitude-constraint. So a published altitude is taken with the key
//! that confirms alone. That the cursor stays on it then is assumed.

use avionics_base::navdata::AltitudeLimit;
use avionics_plan::{CrewAltitude, LegId, PlanCommand, PlanLeg};

use super::{PlanQuestion, PlanWork, Spot, Step};
use crate::altitude_entry::{AltitudeEntry, CrossingAltitude};
use crate::around::Around;
use crate::flight_plan::Navigation;
use crate::plan_list::spots;
use crate::setup::elevation;
use crate::vertical_navigation::{designated, is_open};

/// On what of a line the large ring can put the cursor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Stops {
    /// The name alone, as the list of the flight display has no altitudes.
    Names,
    /// The name, and behind it the altitude where the crew can give one. The order is assumed.
    Altitudes,
}

/// What is going on at an altitude.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum AltitudeStep {
    Entry(AltitudeEntry),
    /// It is asked whether to take it away. Where the database has another one the crew can also have that back.
    Remove {
        published_ft: Option<f64>,
        is_yes: bool,
    },
}

impl Spot {
    /// The spot at the beginning of its line.
    pub(crate) const fn at_name(self) -> Self {
        match self {
            Self::Altitude(id) => Self::Leg(id),
            spot => spot,
        }
    }
}

/// The leg of the plan with this number.
pub(super) fn leg(navigation: &Navigation, id: LegId) -> Option<&PlanLeg> {
    let mut legs = navigation.plan().legs().iter();
    legs.find(|leg| leg.id() == id)
}

/// Whether the cursor can stand on the altitude of this leg.
pub(super) fn has_altitude(navigation: &Navigation, id: LegId) -> bool {
    let place = navigation.plan().place_of(id);
    place.is_some_and(|place| is_open(navigation, place))
}

/// Where the cursor can stand, from the top: on the name of the plan, and in its list.
pub(super) fn stops(navigation: &Navigation, of: Stops) -> impl Iterator<Item = Spot> {
    let with_altitude = move |spot| {
        let altitude = match (of, spot) {
            (Stops::Altitudes, Spot::Leg(id)) if has_altitude(navigation, id) => {
                Some(Spot::Altitude(id))
            }
            _ => None,
        };
        core::iter::once(spot).chain(altitude)
    };
    core::iter::once(Spot::Comment).chain(spots(navigation).flat_map(with_altitude))
}

/// How high the field lies to which this leg leads, where the crew can count from there. With a runway the leg leads to
/// that and not to the airport. Without its elevation nothing can be counted from a field, which is assumed.
fn field_ft(navigation: &Navigation, id: LegId) -> Option<i16> {
    let airport = leg(navigation, id)?.ends_at();
    let airport = airport.filter(|point| point.is_airport());
    airport?.elevation_ft.and_then(elevation)
}

impl PlanWork {
    /// What is entered in the place of the altitude at the cursor.
    pub(crate) const fn altitude(&self) -> Option<AltitudeEntry> {
        match self.step {
            Step::Altitude(_, AltitudeStep::Entry(entry)) => Some(entry),
            _ => None,
        }
    }

    /// The aircraft may have passed the point meanwhile. Then the entry goes, and with it the hand that was meant for
    /// it. Basis: assumed.
    pub(super) fn has_lost_altitude(&mut self, navigation: &Navigation) -> bool {
        let is_lost = matches!(self.step, Step::Altitude(id, _) if !has_altitude(navigation, id));
        if is_lost {
            self.step = Step::Nothing;
        }
        is_lost
    }

    /// Opens the entry with the altitude that counts there, or else the published one.
    pub(super) fn open_altitude(&mut self, id: LegId, clicks: i8, navigation: &Navigation) {
        let now = leg(navigation, id).and_then(|leg| {
            let published = leg.leg().altitude;
            CrossingAltitude::of(leg.crew_altitude(), published)
                .or_else(|| CrossingAltitude::of(CrewAltitude::Published, published))
        });
        let mut entry = AltitudeEntry::of(now);
        entry.turn(clicks.saturating_sub(clicks.signum()));
        self.step = Step::Altitude(id, AltitudeStep::Entry(entry));
    }

    /// Asks whether to take the altitude at the cursor away. False: there is none that counts.
    pub(super) fn ask_altitude(&mut self, id: LegId, navigation: &Navigation) -> bool {
        let leg = leg(navigation, id);
        let Some((leg, now)) = leg.zip(leg.and_then(|leg| designated(navigation.plan(), leg)))
        else {
            return false;
        };
        let published_ft = leg.leg().altitude.map(AltitudeLimit::named_ft);
        let remove = AltitudeStep::Remove {
            published_ft: published_ft.filter(|ft| CrossingAltitude::Feet(*ft) != now),
            is_yes: true,
        };
        self.step = Step::Altitude(id, remove);
        true
    }

    /// Confirms what is entered or highlighted at the altitude of this leg.
    pub(super) fn enter_altitude(
        &mut self,
        id: LegId,
        step: AltitudeStep,
        around: &mut Around<'_>,
    ) {
        let altitude = match step {
            AltitudeStep::Entry(entry) => {
                match entry.enter(field_ft(around.plan.navigation(), id)) {
                    Ok(altitude) => altitude.into(),
                    Err(asks) => {
                        self.step = Step::Altitude(id, AltitudeStep::Entry(asks));
                        return;
                    }
                }
            }
            AltitudeStep::Remove { is_yes: true, .. } => CrewAltitude::Off,
            AltitudeStep::Remove {
                published_ft: Some(_),
                ..
            } => CrewAltitude::Published,
            AltitudeStep::Remove { .. } => return,
        };
        self.carry_out(&PlanCommand::SetAltitude { leg: id, altitude }, around);
    }
}

impl AltitudeStep {
    /// The question that stands over the list, and whether its first answer is highlighted.
    pub(super) const fn question(self) -> Option<(PlanQuestion, bool)> {
        match self {
            Self::Entry(_) => None,
            Self::Remove {
                published_ft,
                is_yes,
            } => Some((PlanQuestion::RemoveAltitude { published_ft }, is_yes)),
        }
    }
}

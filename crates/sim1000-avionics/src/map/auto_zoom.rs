// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The range that a map chooses by itself: 02177-03b#s5-2-auto-zoom.
//!
//! Not here yet: the ranges for an alert of the terrain or of other traffic.

use core::time::Duration;

use avionics_base::time::Time;
use avionics_plan::LegId;
use serde::{Deserialize, Serialize};

use super::{MapChoice, MapRange};
use crate::deck::Given;
use crate::engine_strip::Counted;
use crate::softkeys::Display;

/// Minutes of an hour, and seconds of a minute.
const HOUR: f64 = 60.0;
const MINUTE_S: u64 = 60;
/// A map goes to a shorter range when everything would fit on that if it was so much farther. So it does not go to and
/// fro when a speed or a place wavers. Basis: assumed, requirement MAP-300.
const SPARE: f64 = 1.05;

/// The displays whose maps choose their ranges.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum ZoomedDisplays {
    /// The multi-function display.
    MultiFunction,
    /// The flight display.
    Flight,
    /// Both.
    #[default]
    All,
}

impl ZoomedDisplays {
    /// All of them, in the order of the list from which the crew chooses.
    pub(super) const ALL: [Self; 3] = [Self::MultiFunction, Self::Flight, Self::All];

    /// What the window with the settings says of it.
    pub(super) const fn word(self) -> &'static str {
        match self {
            Self::MultiFunction => "MFD",
            Self::Flight => "PFD",
            Self::All => "All",
        }
    }

    fn has(self, on: Display) -> bool {
        match self {
            Self::MultiFunction => on == Display::MultiFunction,
            Self::Flight => on == Display::Flight,
            Self::All => true,
        }
    }
}

/// What the crew sets for it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct AutoZoomSetup {
    /// Whether maps choose their ranges.
    pub is_on: bool,
    /// Those of which displays do.
    pub displays: ZoomedDisplays,
    /// A map does not reach farther than the aircraft comes in so many minutes. Zero: it reaches as far as any can.
    pub most_min: u16,
    /// It reaches at least so far. Zero: 1.5 nautical miles.
    pub least_min: u8,
    /// The range that the crew has chosen by hand holds for so long. Zero: it is not for the time to end it.
    pub time_out_min: u8,
}

/// As they stand in 02177-03b#fig-5-8. Basis: derived.
impl Default for AutoZoomSetup {
    fn default() -> Self {
        Self {
            is_on: false,
            displays: ZoomedDisplays::All,
            most_min: 30,
            least_min: 5,
            time_out_min: 0,
        }
    }
}

impl AutoZoomSetup {
    /// The range for a waypoint that is so far away, at this speed, if both were so many `times` as great. None: it goes
    /// by the speed, and nobody knows that.
    fn range(&self, far_nm: f64, speed_kt: Option<f64>, times: f64) -> Option<MapRange> {
        let way_nm = |minutes: f64| Some(speed_kt? * minutes / HOUR * times);
        let least = match self.least_min {
            0 => MapRange::NM_1_5,
            minutes => MapRange::at_least(way_nm(minutes.into())?).max(MapRange::NM_1_5),
        };
        let most = match self.most_min {
            0 => MapRange::LARGEST,
            minutes => MapRange::at_most(way_nm(minutes.into())?),
        };
        Some(MapRange::at_least(far_nm * times).min(most).max(least))
    }
}

/// Whose range a map has.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) enum Zoom {
    /// That of the crew: the map does not choose any.
    #[default]
    Rests,
    /// The crew has turned the knob since the last step.
    Turned,
    /// It is the crew's for the time being.
    ByHand(ByHand),
    /// The map has chosen it.
    Chosen,
}

/// When and where the crew has chosen a range.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct ByHand {
    since: Time,
    leg: Option<LegId>,
    flies: bool,
}

/// What the ranges go by.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Flown {
    now: Time,
    /// The leg that is flown, and how far its end is.
    leg: Option<LegId>,
    far_nm: Option<f64>,
    speed_kt: Option<f64>,
    /// The aircraft is in the air.
    flies: bool,
}

impl Flown {
    pub(super) fn of(given: Given<'_>, counted: &Counted) -> Self {
        let Given { now, readings, .. } = given;
        let ground = counted.plan.whereabouts(now, readings).either();
        let leg = counted
            .plan
            .navigation()
            .active()
            .map(|active| active.leg());
        let to = leg.and_then(|leg| leg.known_end());
        let far_nm = ground.at.zip(to).map(|(at, to)| at.distance_nm(to));
        Self {
            now,
            leg: leg.map(|leg| leg.id()),
            far_nm: far_nm.filter(|far| far.is_finite()),
            speed_kt: ground.ground_speed.valid().map(|speed| speed.0),
            flies: counted.utility.flies(),
        }
    }
}

impl ByHand {
    fn new(flown: &Flown) -> Self {
        Self {
            since: flown.now,
            leg: flown.leg,
            flies: flown.flies,
        }
    }

    /// The same in the next step. None: another leg is flown, the aircraft has taken off, or the time is up.
    fn after(self, setup: &AutoZoomSetup, flown: &Flown) -> Option<Self> {
        let time_out = u64::from(setup.time_out_min).saturating_mul(MINUTE_S);
        let passed = flown.now.since(self.since).unwrap_or_default();
        let is_over = time_out > 0 && passed >= Duration::from_secs(time_out);
        let takes_off = flown.flies && !self.flies;
        let holds = flown.leg == self.leg && !takes_off && !is_over;
        holds.then_some(Self {
            flies: flown.flies,
            ..self
        })
    }
}

impl MapChoice {
    /// Chooses the range of the map on this display, if the crew has left that to it.
    pub(super) fn zoom(&mut self, on: Display, setup: &AutoZoomSetup, flown: &Flown) {
        if !setup.is_on || !setup.displays.has(on) {
            self.zoom = Zoom::Rests;
            return;
        }
        if self.has_pointer() {
            return;
        }
        let by_hand = match self.zoom {
            Zoom::Turned => Some(ByHand::new(flown)),
            Zoom::ByHand(by_hand) => by_hand.after(setup, flown),
            Zoom::Rests | Zoom::Chosen => None,
        };
        if let Some(by_hand) = by_hand {
            self.zoom = Zoom::ByHand(by_hand);
            return;
        }
        let range = |times| setup.range(flown.far_nm?, flown.speed_kt, times);
        let Some((wanted, spare)) = range(1.0).zip(range(SPARE)) else {
            self.zoom = Zoom::Rests;
            return;
        };
        self.range = if self.zoom == Zoom::Chosen {
            self.range.min(spare).max(wanted)
        } else {
            wanted
        };
        self.zoom = Zoom::Chosen;
    }
}

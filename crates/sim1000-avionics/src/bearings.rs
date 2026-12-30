// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The two bearing pointers of the compass: what the crew has chosen for each, and what it says.
//!
//! Not here yet: the distance to a station, and showing the beacon pointer on the compass.

pub mod adf;
pub mod dme;

use avionics_base::earth::wrap_360;
use avionics_base::memory::Ident;
use avionics_base::readings::{Heard, Kilohertz, Readings};
use avionics_base::time::Time;

use self::dme::DmeInfo;
use crate::dead_reckoning::Placed;
use crate::flight_plan::FlightPlan;
use crate::flight_plan::reckoned::Whereabouts;
use crate::navigation_source::{Source, heard, is_localizer, radio};
use crate::radios::Which;
use crate::setup::North;
use crate::tuning::whole;

/// The words on the softkey of each pointer.
pub(crate) const KEYS: [&str; 2] = ["Bearing 1", "Bearing 2"];

/// What stands for the source of a bearing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Name {
    /// The letters of the station.
    Letters(Ident),
    /// The frequency in kilohertz, until the letters are known.
    Frequency(u32),
}

/// What one pointer and its window show.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pointer {
    /// What it points to.
    pub source: Source,
    /// How that is called; nothing while there is none.
    pub name: Option<Name>,
    /// Where it lies, in degrees from the same north as the heading. Without that there is a window and no pointer.
    pub to: Option<Placed<f64>>,
    /// The way straight to the waypoint, nautical miles.
    pub distance_nm: Option<Placed<f64>>,
}

/// The two bearing pointers and the distance measuring equipment window.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Stations {
    /// The two bearing pointers with their windows.
    pub pointers: [Option<Pointer>; 2],
    /// The window with the distance measuring equipment, if shown and installed.
    pub dme: Option<DmeInfo>,
}

/// What the crew has chosen for each pointer. At first there is none. Basis: assumed.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(crate) struct Bearings {
    chosen: [Option<Source>; 2],
}

impl Bearings {
    /// Goes on to the next source of the pointer whose key this is; after the last one it is gone.
    pub(crate) fn press(&mut self, label: &str) {
        for (key, chosen) in KEYS.iter().zip(&mut self.chosen) {
            if *key == label {
                *chosen = match chosen {
                    None => Some(Source::Radio(Which::First)),
                    Some(Source::Radio(Which::First)) => Some(Source::Radio(Which::Second)),
                    Some(Source::Radio(Which::Second)) => Some(Source::Satellites),
                    Some(Source::Satellites) => None,
                };
            }
        }
    }

    /// What both show at `now`.
    pub(crate) fn shown(
        &self,
        now: Time,
        readings: &Readings<'_>,
        plan: &FlightPlan,
        north: North,
    ) -> [Option<Pointer>; 2] {
        let ground = plan.whereabouts(now, readings);
        let east = ground.either().east.valid();
        let ground = ground.map(|ground| ground.seen_from(north));
        self.chosen.map(|source| match source? {
            Source::Satellites => Some(by_satellites(plan, &ground)),
            Source::Radio(which) => {
                let turned = |degrees| north.turned(degrees, east);
                by_radio(which, now, readings, turned)
            }
        })
    }
}

/// A pointer to a station from whose frequency its radio goes away to `khz`.
pub(crate) fn retuned(khz: u32, pointer: Pointer) -> Option<Pointer> {
    (!is_localizer(Some(Kilohertz(f64::from(khz))))).then_some(Pointer {
        name: Some(Name::Frequency(khz)),
        to: None,
        ..pointer
    })
}

/// What the active flight-plan leg says. Without an active waypoint there are dashes and no pointer.
fn by_satellites(plan: &FlightPlan, ground: &Placed<Whereabouts>) -> Pointer {
    let navigation = plan.navigation();
    let name = navigation
        .active()
        .and_then(|active| active.leg().ends_at())
        .map(|point| Name::Letters(point.ident));
    let figures = |ground: &Whereabouts| {
        name.and_then(|_| navigation.to_active(ground.here()))
            .unwrap_or_default()
    };
    let to = |ground: &Whereabouts| {
        let deg = figures(ground).course_deg;
        deg.zip(ground.east.valid())
            .map(|(deg, east)| wrap_360(deg - east.0))
    };
    Pointer {
        source: Source::Satellites,
        name,
        to: ground.as_ref().map(to).transpose(),
        distance_nm: ground.as_ref().map(|at| figures(at).nm).transpose(),
    }
}

/// What this radio says. On the frequency of a localizer there is neither a pointer nor a window. The radials of
/// a station go by magnetic north, and `turned` makes a direction from that one into what is shown.
fn by_radio(
    which: Which,
    now: Time,
    readings: &Readings<'_>,
    turned: impl FnOnce(f64) -> Option<f64>,
) -> Option<Pointer> {
    let frequency = radio(readings, which, now).active.valid();
    if is_localizer(frequency) {
        return None;
    }
    let signal = heard(readings, which, now);
    let station = signal.filter(|signal| signal.heard.known() == Some(Heard::Vor));
    let letters = station.and_then(|signal| signal.letters.known());
    let radial = station.and_then(|signal| signal.radial.valid());
    Some(Pointer {
        source: Source::Radio(which),
        name: letters
            .map(Name::Letters)
            .or(frequency.map(|khz| Name::Frequency(whole(khz)))),
        to: radial
            .and_then(|radial| turned((radial.0 + 180.0) % 360.0))
            .map(Placed::Measured),
        distance_nm: None,
    })
}

#[cfg(test)]
mod tests;

// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The page of the multi-function display with the state of the satellite receivers:
//! 02177-03b#s1-3-gps-receiver-operation.
//!
//! Not here yet: how sure the height is, and that the deck goes over to the receiver with the better place, requirement
//! SYS-119.

use core::time::Duration;

use avionics_base::earth::{LatLon, wrap_360};
use avionics_base::readings::{
    Bearing, Degrees, Message, Position, Reception, Satellite, Track, UnitKind, Utc,
};
use avionics_systems::selected::SelectedHeading;

use crate::deck::Given;
use crate::engine_strip::{Counted, is_dark};
use crate::integrity::augmentation::{
    Augmentation, FIRST_WITH_CORRECTIONS, Service, Services, Status,
};
use crate::setup::{TimeFormat, Units};
use crate::unit::{told, variation};

mod geometry;
mod prediction;
mod work;

pub use prediction::{Entry, Field, Prediction, Verdict};
pub(crate) use work::Work;

/// The page has room for so many satellites. There are never so many over the horizon.
pub const MOST: usize = 24;
/// The receiver by which the deck goes.
const ACTIVE: u8 = 1;

/// What a receiver has of a satellite.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct InView {
    /// Its number.
    pub number: u8,
    /// Its direction from true north and its height over the horizon, degrees.
    pub toward: Option<[f64; 2]>,
    /// How strong its signal is, decibel-hertz.
    pub signal: Option<f64>,
    /// How far the receiver has got with it.
    pub reception: Reception,
    /// Corrections for it are in use.
    pub is_corrected: bool,
}

impl InView {
    /// What the message tells, unless it is too old to count. A receiver that may not use the service has neither
    /// corrections nor a use for the satellites that send them, whatever it says. Basis of that: assumed, SYS-473.
    fn of(message: Satellite, may_correct: bool) -> Option<Self> {
        let toward = message.azimuth.valid().zip(message.elevation.valid());
        let sends_corrections = message.satellite >= FIRST_WITH_CORRECTIONS;
        let reception = match message.reception.known()? {
            Reception::Used if sends_corrections && !may_correct => Reception::Ready,
            reception => reception,
        };
        Some(Self {
            number: message.satellite,
            toward: toward.map(|(azimuth, elevation)| [azimuth.0, elevation.0]),
            signal: message.signal.valid().map(|signal| signal.0),
            reception,
            is_corrected: may_correct && message.is_corrected.known() == Some(true),
        })
    }
}

/// What kind of a place a receiver has.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Solution {
    /// None yet.
    Acquiring,
    /// One without a height.
    Flat {
        /// Corrections for the area are in it.
        is_corrected: bool,
    },
    /// One with its height.
    Whole {
        /// Corrections for the area are in it.
        is_corrected: bool,
    },
}

impl Solution {
    pub(crate) fn of(position: &Position, augmentation: &Augmentation) -> Self {
        let is_corrected = augmentation.corrects(position);
        match (position.place(), position.height_above_sea.valid()) {
            (None, _) => Self::Acquiring,
            (Some(_), None) => Self::Flat { is_corrected },
            (Some(_), Some(_)) => Self::Whole { is_corrected },
        }
    }

    /// What the page says.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Acquiring => "ACQUIRING",
            Self::Flat {
                is_corrected: false,
            } => "2D NAV",
            Self::Flat { is_corrected: true } => "2D DIFF NAV",
            Self::Whole {
                is_corrected: false,
            } => "3D NAV",
            Self::Whole { is_corrected: true } => "3D DIFF NAV",
        }
    }
}

/// What the receiver that is looked at makes of its satellites. Nothing stands for what it does not tell.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Found {
    /// The place errs by less than so many feet over the ground.
    pub accuracy_ft: Option<f64>,
    /// Its height errs by less than so many feet.
    pub height_accuracy_ft: Option<f64>,
    /// How much the directions of the satellites add to that.
    pub dilution: Option<f64>,
    /// The place.
    pub at: Option<LatLon>,
    /// The time since midnight in the form that the crew has chosen.
    pub time: Option<Duration>,
    /// Feet above the sea.
    pub height_ft: Option<f64>,
    /// The speed over the ground.
    pub ground_kt: Option<f64>,
    /// The track in whole degrees from 1 to 360, by the north of the units.
    pub track: Option<u16>,
}

/// What the page shows.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GpsPage {
    /// The number of the receiver that is looked at.
    pub receiver: u8,
    /// The satellites over the horizon, by their numbers.
    pub satellites: [Option<InView>; MOST],
    /// So many more there is no room for.
    pub left_out: usize,
    /// What it makes of them.
    pub found: Found,
    /// The number of the receiver by which the deck goes.
    pub active: u8,
    /// What kind of a place that has.
    pub solution: Solution,
    /// How it stands with the corrections.
    pub status: Status,
    /// The services from which they may come.
    pub services: Services,
    /// The service at the cursor, while that is on.
    pub cursor: Option<Service>,
    /// What stands in the place of the services: whether a receiver will vouch for its place at another time.
    pub prediction: Option<Prediction>,
    /// The cursor is in the dark half of its flashing.
    pub is_dark: bool,
    /// The form of the time.
    pub format: TimeFormat,
    /// The units of the place and the track.
    pub units: Units,
}

/// The page with the receiver of this number.
fn page(given: Given<'_>, counted: &Counted, receiver: u8) -> GpsPage {
    let Given { now, readings, .. } = given;
    let gps = UnitKind::SatelliteReceiver;
    let position: Position = told(readings.position, gps, receiver, now);
    let may_correct = counted.augmentation.allows(position.place());
    let (satellites, left_out) = in_view(given, receiver, may_correct);
    let active = told(readings.position, gps, ACTIVE, now);
    GpsPage {
        receiver,
        satellites,
        left_out,
        found: found(given, counted, receiver, &satellites),
        active: ACTIVE,
        solution: Solution::of(&active, &counted.augmentation),
        status: counted.augmentation.status(now),
        services: counted.augmentation.services,
        cursor: None,
        prediction: None,
        is_dark: is_dark(now),
        format: counted.setup.time.format,
        units: counted.setup.units,
    }
}

/// The satellites that this receiver tells of, by their numbers, and how many there is no room for.
fn in_view(given: Given<'_>, receiver: u8, may_correct: bool) -> ([Option<InView>; MOST], usize) {
    let mut satellites = [None; MOST];
    let its = |message: &&Message<Satellite>| {
        let unit = message.from().unit();
        unit.kind == UnitKind::SatelliteReceiver && unit.number == receiver
    };
    let messages = given.readings.satellites.iter().filter(its);
    let said = messages.filter_map(|message| InView::of(message.read_at(given.now), may_correct));
    let mut left_out: usize = 0;
    for one in said {
        // The one with the highest number goes when there is no room.
        let mut one = Some(one);
        for place in &mut satellites {
            let number = |of: &Option<InView>| of.map_or(u8::MAX, |of| of.number);
            if number(&one) < number(place) {
                core::mem::swap(&mut one, place);
            }
        }
        if one.is_some() {
            left_out = left_out.saturating_add(1);
        }
    }
    (satellites, left_out)
}

fn found(
    given: Given<'_>,
    counted: &Counted,
    receiver: u8,
    satellites: &[Option<InView>],
) -> Found {
    let Given { now, readings, .. } = given;
    let gps = UnitKind::SatelliteReceiver;
    let position: Position = told(readings.position, gps, receiver, now);
    let moves: Track = told(readings.track, gps, receiver, now);
    let utc: Utc = told(readings.utc, gps, receiver, now);
    let of_day = utc.time.valid();
    let of_day = of_day.and_then(|time| Duration::try_from_secs_f64(time.0).ok());
    let east = counted.setup.units.north.east(variation(readings, now));
    let track = moves.true_track.valid().zip(east.valid());
    let track = track.map(|(track, east)| Bearing(wrap_360(track.0 - east.0)));
    let height = position.height_above_sea.valid();
    let used = satellites
        .iter()
        .flatten()
        .filter(|one| one.reception == Reception::Used && one.number < FIRST_WITH_CORRECTIONS);
    let toward = used.filter_map(|one| {
        let [azimuth, elevation] = one.toward?;
        Some((Bearing(azimuth), Degrees(elevation)))
    });
    Found {
        accuracy_ft: position.accuracy.valid().map(|feet| feet.0),
        height_accuracy_ft: position.height_accuracy.valid().map(|feet| feet.0),
        dilution: geometry::dilution(toward, height.is_none()),
        at: position.place(),
        time: of_day.and_then(|time| counted.setup.time.time_of_day(time)),
        height_ft: height.map(|feet| feet.0),
        ground_kt: moves.ground_speed.valid().map(|speed| speed.0),
        track: track
            .and_then(SelectedHeading::next_to)
            .map(SelectedHeading::degrees),
    }
}

#[cfg(test)]
mod tests;

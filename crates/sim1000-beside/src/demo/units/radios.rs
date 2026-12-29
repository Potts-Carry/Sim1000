// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The radios and the transponder of the demonstration, which do at once what the crew asks, and the one station that
//! there is to hear.

use std::time::Duration;

use avionics_base::earth::LatLon;
use avionics_base::memory::Ident;
use avionics_base::readings::{
    Dme, Heard, Kilohertz, Message, NavSignal, Radio, Reading, Transponder, UnitKind,
};
use avionics_base::time::Time;
use avionics_base::transponder::{Code, Mode, Squawk, Working};
use avionics_base::tuning::Tune;
use sim1000_cockpit::variation;

use super::is;

/// The station: its letters, its frequency, where it is, and how far it is heard. Nobody has built it.
const LETTERS: &str = "DEM";
const STATION_KHZ: f64 = 113_700.0;
const STATION: LatLon = LatLon::new(37.6, -122.35);
const REACH_NM: f64 = 60.0;
/// The active and the standby frequency of both radios to talk with and of both to navigate by. The first of those
/// hears the station.
const COMS: [[f64; 2]; 2] = [[118_300.0, 121_900.0], [122_800.0, 124_850.0]];
const NAVS: [[f64; 2]; 2] = [[STATION_KHZ, 110_300.0], [115_800.0, STATION_KHZ]];
/// How long the transponder marks its answers.
const IDENT: Duration = Duration::from_secs(18);
/// How often a radar asks, and how long the sign of an answer stays.
const SWEEP: Duration = Duration::from_secs(6);
const REPLY: Duration = Duration::from_millis(600);

/// What they are set to.
#[derive(Debug)]
pub(super) struct Radios {
    coms: [[f64; 2]; 2],
    navs: [[f64; 2]; 2],
    code: Code,
    mode: Mode,
    /// Until when it marks its answers.
    identifies: Duration,
}

impl Radios {
    pub(super) const fn new() -> Self {
        Self {
            coms: COMS,
            navs: NAVS,
            code: Code::VISUAL,
            mode: Mode::Altitude,
            identifies: Duration::ZERO,
        }
    }

    pub(super) fn tune(&mut self, tune: &Tune) {
        let radios = match tune.radio.kind {
            UnitKind::Com => &mut self.coms,
            UnitKind::Nav => &mut self.navs,
            _ => return,
        };
        let number = usize::from(tune.radio.number);
        let Some([active, standby]) = number.checked_sub(1).and_then(|at| radios.get_mut(at))
        else {
            return;
        };
        for (set, to) in [(active, tune.active), (standby, tune.standby)] {
            if let Some(Kilohertz(khz)) = to {
                *set = khz;
            }
        }
    }

    pub(super) fn squawk(&mut self, squawk: &Squawk, now: Duration) {
        self.code = squawk.code.unwrap_or(self.code);
        self.mode = squawk.mode.unwrap_or(self.mode);
        if squawk.ident {
            self.identifies = now.saturating_add(IDENT);
        }
    }

    pub(super) fn say(&self, at: Time) -> [Message<Radio>; 4] {
        let radio = |kind, number, [active, standby]: [f64; 2]| {
            let radio = Radio {
                active: is(active),
                standby: is(standby),
                selected_to_transmit: Reading::told(kind == UnitKind::Com && number == 1),
                transmitting: Reading::told(false),
                receiving: Reading::told(false),
                squelch_off: Reading::told(false),
                ident_audio: Reading::told(false),
                volume: is(50.0),
            };
            Message::measured(at, kind, number, radio)
        };
        let ([com_1, com_2], [nav_1, nav_2]) = (self.coms, self.navs);
        [
            radio(UnitKind::Com, 1, com_1),
            radio(UnitKind::Com, 2, com_2),
            radio(UnitKind::Nav, 1, nav_1),
            radio(UnitKind::Nav, 2, nav_2),
        ]
    }

    /// What both radios to navigate by hear at `place`.
    pub(super) fn signals(&self, place: LatLon, at: Time) -> [Message<NavSignal>; 2] {
        let hears = |number, [khz, _]: [f64; 2]| {
            let silent = NavSignal {
                khz: is(khz),
                is_on: Reading::told(true),
                heard: Reading::told(Heard::Nothing),
                hears_slope: Reading::told(false),
                ..NavSignal::default()
            };
            let signal = if is_heard(khz, place) {
                let north = variation().0(STATION).unwrap_or_default();
                let radial = (STATION.course_deg(place) - north).rem_euclid(360.0);
                NavSignal {
                    heard: Reading::told(Heard::Vor),
                    letters: letters(),
                    radial: is(radial),
                    ..silent
                }
            } else {
                silent
            };
            Message::measured(at, UnitKind::Nav, number, signal)
        };
        let [first, second] = self.navs;
        [hears(1, first), hears(2, second)]
    }

    /// The unit for distances goes by the first radio to navigate by.
    pub(super) fn distance(&self, place: LatLon, at: Time) -> Message<Dme> {
        let [[khz, _], _] = self.navs;
        let hears = is_heard(khz, place);
        let mut dme = Dme {
            khz: is(khz),
            is_on: Reading::told(true),
            is_heard: Reading::told(hears),
            ..Dme::default()
        };
        if hears {
            dme.letters = letters();
            dme.distance = is(STATION.distance_nm(place));
        }
        Message::measured(at, UnitKind::Dme, 1, dme)
    }

    /// What the transponder says `now` that the flight has lasted so long.
    pub(super) fn answers(&self, now: Duration, at: Time) -> Message<Transponder> {
        let (works, answers) = match self.mode {
            Mode::Standby => (Working::Standby, false),
            Mode::On => (Working::On, true),
            Mode::Altitude => (Working::Altitude, true),
        };
        let since = now.as_millis().checked_rem(SWEEP.as_millis());
        let is_asked = since.is_some_and(|since| since < REPLY.as_millis());
        let transponder = Transponder {
            code: Reading::told(self.code),
            mode: Reading::told(self.mode),
            working: Reading::told(works),
            replying: Reading::told(answers && is_asked),
            identifying: Reading::told(answers && now < self.identifies),
            is_on: Reading::told(true),
            testing: Reading::told(false),
        };
        Message::measured(at, UnitKind::Transponder, 1, transponder)
    }
}

/// Whether the station is heard at `place` on this frequency.
fn is_heard(khz: f64, place: LatLon) -> bool {
    khz == STATION_KHZ && STATION.distance_nm(place) < REACH_NM
}

fn letters() -> Reading<Ident> {
    Ident::new(LETTERS).map_or(Reading::no_data(), Reading::told)
}

#[cfg(test)]
mod tests;

// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the program says of its display in the log, for whoever tries it in a simulator.

use avionics_base::readings::{AltimeterSetting, Reading, State};
use sim1000_avionics::deck::Running;
use sim1000_avionics::flight_display::FlightDisplay;
use tracing::debug;

/// What a line of the log is about. There is a line whenever some of it changes.
#[derive(Debug, Clone, PartialEq)]
struct Seen {
    altimeter: AltimeterSetting,
    softkeys: String,
    attitude: State,
    heading: State,
    airspeed: State,
    altitude: State,
    vertical_speed: State,
    com: [String; 2],
}

impl Seen {
    fn of(shown: &FlightDisplay) -> Self {
        let labels = shown.softkeys.iter().flatten().map(|key| key.label);
        let radios = shown.com_radios;
        Self {
            altimeter: shown.altimeter,
            softkeys: labels.collect::<Vec<_>>().join(" | "),
            attitude: state(&shown.attitude.pitch),
            heading: state(&shown.heading),
            airspeed: state(&shown.airspeed),
            altitude: state(&shown.altitude),
            vertical_speed: state(&shown.vertical_speed),
            com: [radios.first, radios.second].map(|radio| format!("{:?}", radio.frequencies)),
        }
    }
}

fn state<Q>(reading: &Reading<Q>) -> State {
    reading.state()
}

/// Remembers what the log was told last.
#[derive(Debug, Default)]
pub(crate) struct Journal(Option<Option<Seen>>);

impl Journal {
    /// Looks at the display, and tells the log at the level `debug` if it is not as it was.
    pub(crate) fn note(&mut self, running: Option<Running<'_>>) -> bool {
        let seen = running.map(|running| Seen::of(running.unit.shown()));
        if self.0.as_ref() == Some(&seen) {
            return false;
        }
        match &seen {
            None => debug!("the display has no power"),
            Some(seen) => debug!(
                altimeter = ?seen.altimeter,
                softkeys = seen.softkeys,
                attitude = ?seen.attitude,
                heading = ?seen.heading,
                airspeed = ?seen.airspeed,
                altitude = ?seen.altitude,
                vertical_speed = ?seen.vertical_speed,
                com = ?seen.com,
                "the display"
            ),
        }
        self.0 = Some(seen);
        true
    }
}

#[cfg(test)]
mod tests;

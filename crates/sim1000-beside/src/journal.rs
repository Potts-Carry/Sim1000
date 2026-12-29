// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the program says of its displays in the log, for whoever tries it in a simulator.

use avionics_base::readings::{AltimeterSetting, Reading, State};
use sim1000_avionics::deck::Running;
use sim1000_avionics::engine_strip::EngineStrip;
use sim1000_avionics::flight_display::FlightDisplay;
use sim1000_avionics::multi_function_unit::MultiFunctionUnit;
use sim1000_avionics::softkeys::levels::Row;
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
        let radios = shown.com_radios;
        Self {
            altimeter: shown.altimeter,
            softkeys: labels(&shown.softkeys),
            attitude: state(&shown.attitude.pitch),
            heading: state(&shown.heading),
            airspeed: state(&shown.airspeed),
            altitude: state(&shown.altitude),
            vertical_speed: state(&shown.vertical_speed),
            com: [radios.first, radios.second].map(|radio| format!("{:?}", radio.frequencies)),
        }
    }
}

/// What a line about the other display is about: the group, the title of the page, the softkeys, and
/// what the engine strip has crossed out.
type Page = (&'static str, &'static str, String, String);

/// The names of what the engine strip does not know.
pub(crate) fn lost(strip: &EngineStrip) -> String {
    let [left, right] = strip.fuel;
    let [main, essential] = strip.volts;
    let [battery, standby] = strip.amperes;
    let all = [
        ("speed", strip.speed.at.is_some()),
        ("fuel flow", strip.fuel_flow.at.is_some()),
        ("oil pressure", strip.oil_pressure.at.is_some()),
        ("oil temperature", strip.oil_temperature.at.is_some()),
        ("exhaust", strip.exhaust.is_some()),
        ("left tank", left.at.is_some()),
        ("right tank", right.at.is_some()),
        ("main bus", main.is_some()),
        ("essential bus", essential.is_some()),
        ("main battery", battery.is_some()),
        ("standby battery", standby.is_some()),
    ];
    let lost = all.into_iter().filter(|(_, is_known)| !is_known);
    lost.map(|(name, _)| name).collect::<Vec<_>>().join(", ")
}

fn labels(row: &Row) -> String {
    let labels = row.iter().flatten().map(|key| key.label);
    labels.collect::<Vec<_>>().join(" | ")
}

fn state<Q>(reading: &Reading<Q>) -> State {
    reading.state()
}

/// Remembers what the log was told last of each display.
#[derive(Debug, Default)]
pub(crate) struct Journal {
    left: Option<Option<Seen>>,
    right: Option<Option<Page>>,
}

impl Journal {
    /// Looks at the displays, and tells the log at the level `debug` of each that is not as it was. Returns
    /// which these are, from the left.
    pub(crate) fn note(
        &mut self,
        left: Option<Running<'_>>,
        right: Option<Running<'_, MultiFunctionUnit>>,
    ) -> [bool; 2] {
        [self.note_left(left), self.note_right(right)]
    }

    fn note_left(&mut self, running: Option<Running<'_>>) -> bool {
        let seen = running.map(|running| Seen::of(running.unit.shown()));
        if self.left.as_ref() == Some(&seen) {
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
        self.left = Some(seen);
        true
    }

    fn note_right(&mut self, running: Option<Running<'_, MultiFunctionUnit>>) -> bool {
        let page = running.map(|running| {
            let shown = running.unit.shown();
            let softkeys = labels(&shown.softkeys);
            let lost = lost(&shown.engine);
            (shown.group.name(), shown.title, softkeys, lost)
        });
        if self.right.as_ref() == Some(&page) {
            return false;
        }
        match &page {
            None => debug!("the display on the right has no power"),
            Some((group, title, softkeys, lost)) => {
                debug!(group, title, softkeys, lost, "the display on the right");
            }
        }
        self.right = Some(page);
        true
    }
}

#[cfg(test)]
mod tests;

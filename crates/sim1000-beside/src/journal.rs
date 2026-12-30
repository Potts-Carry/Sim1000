// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the program says of its displays in the log, for whoever tries it in a simulator.

use avionics_base::readings::{AltimeterSetting, Reading, State};
use sim1000_avionics::deck::Screen;
use sim1000_avionics::deck::start_page::Line;
use sim1000_avionics::engine_strip::EngineStrip;
use sim1000_avionics::flight_display::FlightDisplay;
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
    /// What the engine strip has crossed out, in reversion.
    lost: Option<String>,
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
            lost: shown.engine.as_ref().map(lost),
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

/// What a display shows, as far as the log tells of it.
#[derive(Debug, Clone, PartialEq)]
enum Told {
    NoPower,
    Flight(Seen),
    /// How long the databases are good, line by line.
    Start(String),
    Page(Page),
}

impl Told {
    fn of(screen: Option<Screen<'_>>) -> Self {
        match screen {
            None => Self::NoPower,
            Some(Screen::Flight(running)) => Self::Flight(Seen::of(running.unit.shown())),
            Some(Screen::Start(running)) => {
                let says = |line: &Line| format!("{} {}", line.about.title(), &*line.says);
                let lines = running.unit.lines.iter().map(says);
                Self::Start(lines.collect::<Vec<_>>().join(" | "))
            }
            Some(Screen::Pages(running)) => {
                let shown = running.unit.shown();
                let (softkeys, lost) = (labels(&shown.softkeys), lost(&shown.engine));
                Self::Page((shown.group.name(), shown.title, softkeys, lost))
            }
        }
    }

    fn log(&self, name: &str) {
        match self {
            Self::NoPower => debug!("{name} has no power"),
            Self::Flight(seen) => debug!(
                altimeter = ?seen.altimeter,
                softkeys = seen.softkeys,
                attitude = ?seen.attitude,
                heading = ?seen.heading,
                airspeed = ?seen.airspeed,
                altitude = ?seen.altitude,
                vertical_speed = ?seen.vertical_speed,
                com = ?seen.com,
                lost = seen.lost,
                "{name}"
            ),
            Self::Start(says) => debug!(says, "{name} waits until this is read"),
            Self::Page((group, title, softkeys, lost)) => {
                debug!(group, title, softkeys, lost, "{name}");
            }
        }
    }
}

/// Remembers what the log was told last of each display, from the left.
#[derive(Debug, Default)]
pub(crate) struct Journal {
    told: [Option<Told>; 2],
}

impl Journal {
    /// Looks at the displays, and tells the log at the level `debug` of each that is not as it was. Returns
    /// which these are, from the left.
    pub(crate) fn note(&mut self, screens: [Option<Screen<'_>>; 2]) -> [bool; 2] {
        let [left, right] = &mut self.told;
        let [on_left, on_right] = screens.map(Told::of);
        [
            tell(left, on_left, "the display"),
            tell(right, on_right, "the display on the right"),
        ]
    }
}

fn tell(told: &mut Option<Told>, now: Told, name: &str) -> bool {
    if told.as_ref() == Some(&now) {
        return false;
    }
    now.log(name);
    *told = Some(now);
    true
}

#[cfg(test)]
mod tests;

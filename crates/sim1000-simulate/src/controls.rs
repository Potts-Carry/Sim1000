// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The keys and knobs of both displays and of the audio panel, as they stand in the cockpit of the simulator.
//!
//! The joystick goes to eight sides, of which a hand in the simulator has the four on the bezel.

pub(crate) mod audio;

use avionics_simulate::Fitted;
use cockpit_link::Direction::{Down, Left, Right, Up};
use cockpit_link::Way::{Press, Tilt, Turn};
use cockpit_link::{Control, Key, Part, Place, Ring, TwoRings, Way};
use sim_avionics_bay::PanelUse;
use sim1000_avionics::softkeys::SLOTS;

use crate::panel::{FLIGHT, MULTI_FUNCTION};

const fn large(knob: TwoRings) -> Control {
    Control::Knob(knob, Ring::Large)
}

/// The small ring, or the press of the whole knob.
const fn small(knob: TwoRings) -> Control {
    Control::Knob(knob, Ring::Small)
}

/// The keys and knobs beside the softkeys, with what a person calls them and what the keyboard of the
/// simulator uses them as.
const BESIDE_SOFTKEYS: [(Control, Way, &str, Option<PanelUse>); 46] = [
    (Control::Key(Key::NavVolume), Turn, "NAV volume knob", None),
    (
        Control::Key(Key::NavVolume),
        Press,
        "NAV volume knob, push",
        None,
    ),
    (large(TwoRings::Nav), Turn, "NAV knob, large", None),
    (small(TwoRings::Nav), Turn, "NAV knob, small", None),
    (small(TwoRings::Nav), Press, "NAV knob, push", None),
    (
        Control::Key(Key::NavTransfer),
        Press,
        "NAV frequency transfer",
        None,
    ),
    (
        Control::Key(Key::Heading),
        Turn,
        "Heading knob",
        Some(PanelUse::Heading),
    ),
    (
        Control::Key(Key::Heading),
        Press,
        "Heading knob, push",
        Some(PanelUse::HeadingSync),
    ),
    (
        large(TwoRings::Altitude),
        Turn,
        "Altitude knob, large",
        None,
    ),
    (
        small(TwoRings::Altitude),
        Turn,
        "Altitude knob, small",
        None,
    ),
    (
        Control::Key(Key::Autopilot),
        Press,
        "AP key",
        Some(PanelUse::Autopilot),
    ),
    (Control::Key(Key::Director), Press, "FD key", None),
    (
        Control::Key(Key::HeadingMode),
        Press,
        "HDG key",
        Some(PanelUse::HeadingMode),
    ),
    (
        Control::Key(Key::AltitudeMode),
        Press,
        "ALT key",
        Some(PanelUse::AltitudeMode),
    ),
    (
        Control::Key(Key::NavMode),
        Press,
        "NAV key",
        Some(PanelUse::NavigationMode),
    ),
    (Control::Key(Key::VerticalNavMode), Press, "VNV key", None),
    (
        Control::Key(Key::ApproachMode),
        Press,
        "APR key",
        Some(PanelUse::ApproachMode),
    ),
    (Control::Key(Key::BackCourseMode), Press, "BC key", None),
    (
        Control::Key(Key::VerticalSpeedMode),
        Press,
        "VS key",
        Some(PanelUse::VerticalSpeedMode),
    ),
    (Control::Key(Key::NoseUp), Press, "NOSE UP key", None),
    (
        Control::Key(Key::AirspeedMode),
        Press,
        "FLC key",
        Some(PanelUse::AirspeedMode),
    ),
    (Control::Key(Key::NoseDown), Press, "NOSE DN key", None),
    (large(TwoRings::Com), Turn, "COM knob, large", None),
    (small(TwoRings::Com), Turn, "COM knob, small", None),
    (small(TwoRings::Com), Press, "COM knob, push", None),
    (
        Control::Key(Key::ComTransfer),
        Press,
        "COM frequency transfer",
        None,
    ),
    (
        large(TwoRings::SettingAndCourse),
        Turn,
        "Altimeter setting knob",
        Some(PanelUse::Baro),
    ),
    (small(TwoRings::SettingAndCourse), Turn, "Course knob", None),
    (
        small(TwoRings::SettingAndCourse),
        Press,
        "Course knob, push",
        None,
    ),
    (large(TwoRings::Pages), Turn, "FMS knob, large", None),
    (small(TwoRings::Pages), Turn, "FMS knob, small", None),
    (small(TwoRings::Pages), Press, "FMS knob, push", None),
    (Control::Key(Key::ComVolume), Turn, "COM volume knob", None),
    (
        Control::Key(Key::ComVolume),
        Press,
        "COM volume knob, push",
        None,
    ),
    (Control::Key(Key::Stick), Turn, "Range knob", None),
    (Control::Key(Key::Stick), Press, "Range knob, push", None),
    (Control::Key(Key::Stick), Tilt(Up), "Range knob, up", None),
    (
        Control::Key(Key::Stick),
        Tilt(Down),
        "Range knob, down",
        None,
    ),
    (
        Control::Key(Key::Stick),
        Tilt(Left),
        "Range knob, left",
        None,
    ),
    (
        Control::Key(Key::Stick),
        Tilt(Right),
        "Range knob, right",
        None,
    ),
    (Control::Key(Key::DirectTo), Press, "Direct-to key", None),
    (Control::Key(Key::FlightPlan), Press, "FPL key", None),
    (Control::Key(Key::Procedures), Press, "PROC key", None),
    (Control::Key(Key::Menu), Press, "MENU key", None),
    (Control::Key(Key::Clear), Press, "CLR key", None),
    (Control::Key(Key::Enter), Press, "ENT key", None),
];

/// All of them, those of the flight display first and those of the audio panel last. The keyboard turns the knobs of
/// the flight display, and has the softkeys of both.
pub(crate) fn fitted() -> Vec<Fitted> {
    let displays = [(Place::LEFT, FLIGHT), (Place::RIGHT, MULTI_FUNCTION)];
    let on_one = |(place, unit)| {
        let softkeys = SLOTS.map(move |slot| {
            let part = Part {
                control: Control::Softkey(slot),
                way: Press,
            };
            let label = format!("Softkey {slot}");
            Fitted::new(place, unit, part, &label).used_as(PanelUse::Softkey(slot))
        });
        let beside = BESIDE_SOFTKEYS.into_iter();
        let beside = beside.map(move |(control, way, label, used_as)| {
            let fitted = Fitted::new(place, unit, Part { control, way }, label);
            match used_as.filter(|_| place == Place::LEFT) {
                Some(used_as) => fitted.used_as(used_as),
                None => fitted,
            }
        });
        softkeys.chain(beside)
    };
    let displays = displays.into_iter().flat_map(on_one);
    displays.chain(audio::fitted()).collect()
}

#[cfg(test)]
mod tests;

// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The names of the controls on the line, and which control of a cockpit each of them is.

use cockpit_link::{Control, Direction, Key, Ring, TwoRings};

/// What a hand does with a control when its name comes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Does {
    /// It pushes a key or a knob.
    Press,
    /// It pushes the stick to a side.
    Tilt(Direction),
    /// It turns a ring by so many detents, clockwise above zero.
    Turn(i16),
}

/// A name and its meaning.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Named {
    /// The name as the unit sends it.
    pub name: &'static str,
    /// The control that it is.
    pub control: Control,
    /// What is done with that.
    pub does: Does,
}

const fn named(name: &'static str, control: Control, does: Does) -> Named {
    Named {
        name,
        control,
        does,
    }
}

/// Every name that is known, from the upper left of the display to the audio panel. The two sources give the push
/// of the knob for the altitude different names, so that both stand here. Of the audio panel only ten are known.
#[rustfmt::skip]
pub const NAMES: &[Named] = &[
    named("ENC_NAV_VOL_UP", Control::Key(Key::NavVolume), Does::Turn(1)),
    named("ENC_NAV_VOL_DN", Control::Key(Key::NavVolume), Does::Turn(-1)),
    named("BTN_NAV_VOL", Control::Key(Key::NavVolume), Does::Press),
    named("BTN_NAV_FF", Control::Key(Key::NavTransfer), Does::Press),
    named("ENC_NAV_OUTER_UP", Control::Knob(TwoRings::Nav, Ring::Large), Does::Turn(1)),
    named("ENC_NAV_OUTER_DN", Control::Knob(TwoRings::Nav, Ring::Large), Does::Turn(-1)),
    named("ENC_NAV_INNER_UP", Control::Knob(TwoRings::Nav, Ring::Small), Does::Turn(1)),
    named("ENC_NAV_INNER_DN", Control::Knob(TwoRings::Nav, Ring::Small), Does::Turn(-1)),
    named("BTN_NAV_TOG", Control::Knob(TwoRings::Nav, Ring::Small), Does::Press),
    named("ENC_HDG_UP", Control::Key(Key::Heading), Does::Turn(1)),
    named("ENC_HDG_DN", Control::Key(Key::Heading), Does::Turn(-1)),
    named("BTN_HDG_SYNC", Control::Key(Key::Heading), Does::Press),
    named("BTN_AP", Control::Key(Key::Autopilot), Does::Press),
    named("BTN_FD", Control::Key(Key::Director), Does::Press),
    named("BTN_HDG", Control::Key(Key::HeadingMode), Does::Press),
    named("BTN_ALT", Control::Key(Key::AltitudeMode), Does::Press),
    named("BTN_NAV", Control::Key(Key::NavMode), Does::Press),
    named("BTN_VNAV", Control::Key(Key::VerticalNavMode), Does::Press),
    named("BTN_APR", Control::Key(Key::ApproachMode), Does::Press),
    named("BTN_BC", Control::Key(Key::BackCourseMode), Does::Press),
    named("BTN_VS", Control::Key(Key::VerticalSpeedMode), Does::Press),
    named("BTN_NOSE_UP", Control::Key(Key::NoseUp), Does::Press),
    named("BTN_FLC", Control::Key(Key::AirspeedMode), Does::Press),
    named("BTN_NOSE_DN", Control::Key(Key::NoseDown), Does::Press),
    named("ENC_ALT_OUTER_UP", Control::Knob(TwoRings::Altitude, Ring::Large), Does::Turn(1)),
    named("ENC_ALT_OUTER_DN", Control::Knob(TwoRings::Altitude, Ring::Large), Does::Turn(-1)),
    named("ENC_ALT_INNER_UP", Control::Knob(TwoRings::Altitude, Ring::Small), Does::Turn(1)),
    named("ENC_ALT_INNER_DN", Control::Knob(TwoRings::Altitude, Ring::Small), Does::Turn(-1)),
    named("BTN_ALT_SEL", Control::Knob(TwoRings::Altitude, Ring::Small), Does::Press),
    named("BTN_ALT_SYNC", Control::Knob(TwoRings::Altitude, Ring::Small), Does::Press),
    named("ENC_COM_VOL_UP", Control::Key(Key::ComVolume), Does::Turn(1)),
    named("ENC_COM_VOL_DN", Control::Key(Key::ComVolume), Does::Turn(-1)),
    named("BTN_COM_VOL", Control::Key(Key::ComVolume), Does::Press),
    named("BTN_COM_FF", Control::Key(Key::ComTransfer), Does::Press),
    named("ENC_COM_OUTER_UP", Control::Knob(TwoRings::Com, Ring::Large), Does::Turn(1)),
    named("ENC_COM_OUTER_DN", Control::Knob(TwoRings::Com, Ring::Large), Does::Turn(-1)),
    named("ENC_COM_INNER_UP", Control::Knob(TwoRings::Com, Ring::Small), Does::Turn(1)),
    named("ENC_COM_INNER_DN", Control::Knob(TwoRings::Com, Ring::Small), Does::Turn(-1)),
    named("BTN_COM_TOG", Control::Knob(TwoRings::Com, Ring::Small), Does::Press),
    named("ENC_BARO_UP", Control::Knob(TwoRings::SettingAndCourse, Ring::Large), Does::Turn(1)),
    named("ENC_BARO_DN", Control::Knob(TwoRings::SettingAndCourse, Ring::Large), Does::Turn(-1)),
    named("ENC_CRS_UP", Control::Knob(TwoRings::SettingAndCourse, Ring::Small), Does::Turn(1)),
    named("ENC_CRS_DN", Control::Knob(TwoRings::SettingAndCourse, Ring::Small), Does::Turn(-1)),
    named("BTN_CRS_SYNC", Control::Knob(TwoRings::SettingAndCourse, Ring::Small), Does::Press),
    named("ENC_RANGE_UP", Control::Key(Key::Stick), Does::Turn(1)),
    named("ENC_RANGE_DN", Control::Key(Key::Stick), Does::Turn(-1)),
    named("BTN_PAN_SYNC", Control::Key(Key::Stick), Does::Press),
    named("BTN_PAN_UP", Control::Key(Key::Stick), Does::Tilt(Direction::Up)),
    named("BTN_PAN_DN", Control::Key(Key::Stick), Does::Tilt(Direction::Down)),
    named("BTN_PAN_LEFT", Control::Key(Key::Stick), Does::Tilt(Direction::Left)),
    named("BTN_PAN_RIGHT", Control::Key(Key::Stick), Does::Tilt(Direction::Right)),
    named("BTN_DIRECT", Control::Key(Key::DirectTo), Does::Press),
    named("BTN_MENU", Control::Key(Key::Menu), Does::Press),
    named("BTN_FPL", Control::Key(Key::FlightPlan), Does::Press),
    named("BTN_PROC", Control::Key(Key::Procedures), Does::Press),
    named("BTN_CLR", Control::Key(Key::Clear), Does::Press),
    named("BTN_ENT", Control::Key(Key::Enter), Does::Press),
    named("ENC_FMS_OUTER_UP", Control::Knob(TwoRings::Pages, Ring::Large), Does::Turn(1)),
    named("ENC_FMS_OUTER_DN", Control::Knob(TwoRings::Pages, Ring::Large), Does::Turn(-1)),
    named("ENC_FMS_INNER_UP", Control::Knob(TwoRings::Pages, Ring::Small), Does::Turn(1)),
    named("ENC_FMS_INNER_DN", Control::Knob(TwoRings::Pages, Ring::Small), Does::Turn(-1)),
    named("BTN_FMS", Control::Knob(TwoRings::Pages, Ring::Small), Does::Press),
    named("BTN_SOFT_1", Control::Softkey(1), Does::Press),
    named("BTN_SOFT_2", Control::Softkey(2), Does::Press),
    named("BTN_SOFT_3", Control::Softkey(3), Does::Press),
    named("BTN_SOFT_4", Control::Softkey(4), Does::Press),
    named("BTN_SOFT_5", Control::Softkey(5), Does::Press),
    named("BTN_SOFT_6", Control::Softkey(6), Does::Press),
    named("BTN_SOFT_7", Control::Softkey(7), Does::Press),
    named("BTN_SOFT_8", Control::Softkey(8), Does::Press),
    named("BTN_SOFT_9", Control::Softkey(9), Does::Press),
    named("BTN_SOFT_10", Control::Softkey(10), Does::Press),
    named("BTN_SOFT_11", Control::Softkey(11), Does::Press),
    named("BTN_SOFT_12", Control::Softkey(12), Does::Press),
    named("BTN_MIC1", Control::Key(Key::MicCom1), Does::Press),
    named("BTN_MIC2", Control::Key(Key::MicCom2), Does::Press),
    named("BTN_COM1", Control::Key(Key::HearCom1), Does::Press),
    named("BTN_COM2", Control::Key(Key::HearCom2), Does::Press),
    named("BTN_NAV1", Control::Key(Key::HearNav1), Does::Press),
    named("BTN_NAV2", Control::Key(Key::HearNav2), Does::Press),
    named("BTN_DME", Control::Key(Key::HearDme), Does::Press),
    named("BTN_ADF", Control::Key(Key::HearAdf), Does::Press),
    named("BTN_MKR", Control::Key(Key::Marker), Does::Press),
    named("BTN_REVERSION", Control::Key(Key::Backup), Does::Press),
];

#[cfg(test)]
mod tests;

/// The numbers from which on the controls are on an audio panel.
const AUDIO: u16 = 128;

/// Whether the control is on the audio panel, which is a unit of its own, and not on a display.
#[must_use]
pub const fn is_audio(control: Control) -> bool {
    control.number() >= AUDIO
}

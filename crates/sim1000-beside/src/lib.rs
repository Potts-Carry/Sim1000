// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The program that flies this deck beside a simulator on the same computer and shows its displays in the
//! cockpit there, and in a window of its own if that is wanted.
//!
//! The simulator says over one link what the sensors measure. Over another the deck waits for the plugin
//! in its cockpit, which shows the pictures and tells what the crew does. Nothing listens to the network.
//!
//! Two things are written to the simulator: what its four radios are set to, which is the active and the standby
//! frequency, the volume and whether the letters of a station are heard, and the code and the mode of its
//! transponder, with the command to identify. The deck asks for that when a hand turns a knob for tuning or for the
//! volume, presses that or a transfer key, or works the softkeys of the transponder, and never else.

mod almanac;
pub mod arguments;
mod card;
mod demo;
mod engine_hours;
mod flight;
mod flight_data;
#[cfg(test)]
mod folder;
mod journal;
mod kept_plans;
mod kept_setup;
mod pace;
pub mod pane;
mod panels;
mod profile_card;
mod simulator;
mod sounds;
mod user_waypoints;
mod whole_file;
pub mod window;
mod xplane;

pub use card::{Card, CardError};
pub use engine_hours::EngineHoursError;
pub use flight::{FlightError, database_blocking, fly_blocking};
pub use panels::PanelPorts;
pub use user_waypoints::UserWaypointsError;

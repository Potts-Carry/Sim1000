// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! An aircraft for the simulator with the screens of this flight deck.
//!
//! The simulator brings a light single with a panel for each of its liveries.
//! [`Aircraft::of_the_simulator`] takes that one out of the simulator's own library, puts three
//! [screens](Screen) on a panel without instruments, and [writes](Aircraft::write_into) the result into a
//! folder that the simulator reads at start. So this repository holds nothing of the simulator's aircraft but the licence notice of its
//! airframe, and the aircraft always fits the simulator that it is built with.
//!
//! [`HEARING`] is what this aircraft settles for the audio panel of the deck.

mod aircraft;
mod error;
mod hearing;
mod livery;
mod panel;
mod screen;

pub use aircraft::{Aircraft, ID};
pub use error::AircraftError;
pub use hearing::HEARING;
pub use screen::{FLIGHT_DISPLAY, MULTI_FUNCTION_DISPLAY, STANDBY_INSTRUMENT, Screen};

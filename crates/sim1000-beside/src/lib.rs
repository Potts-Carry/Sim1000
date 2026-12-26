// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The program that flies this deck beside a simulator on the same computer and shows its displays in the
//! cockpit there, and in a window of its own if that is wanted.
//!
//! The simulator says over one link what the sensors measure. Over another the deck waits for the plugin
//! in its cockpit, which shows the pictures and tells what the crew does. Nothing listens to the network.

pub mod arguments;
mod card;
mod flight;
mod journal;
pub mod pane;
pub mod window;
mod xplane;

pub use card::{Card, CardError};
pub use flight::{FlightError, fly_blocking};

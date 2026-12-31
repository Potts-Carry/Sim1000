// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! This flight deck in the cockpit that the simulator draws.
//!
//! A program that installs it gives the simulator a [`Maker`] and a [`Panel`]. The maker switches a
//! [`Set`] on, which the simulator steps, copies and takes back with the flight. Everything that the
//! deck knows and shows is in the set. The panel only draws it and can be thrown away at any time. The crew
//! finds waypoints in the [`Database`] that the maker was given.
//!
//! The two displays are there. The standby instrument is dark: nothing draws one yet. The deck
//! names its keys and knobs to the simulator, whose keyboard works the softkeys and the knobs of the heading
//! and of the altimeter setting. The aircraft of this deck has a place for each, where the mouse finds it.
//!
//! Not here yet: no page shows a map. No display is laid over the window for a crew that has its screen out
//! of view, so there the simulator shows instruments of its own. The master switches of the aircraft have
//! their places in the cockpit too, but the simulator models no electric system for this aircraft, so no hand
//! moves them.

mod almanac;
mod controls;
mod grounded_db;
mod maker;
mod panel;
mod sensed;
mod set;

pub use maker::Maker;
pub use panel::Panel;
pub use set::Set;
pub use sim1000_cockpit::{Database, LoggedLine, StandbyDisplay, TrafficInput};

// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! This flight deck in the cockpit that the simulator draws.
//!
//! A program that installs it gives the simulator a [`Maker`] and a [`Panel`]. The maker switches a
//! [`Set`] on, which the simulator steps, copies and takes back with the flight. Everything that the
//! deck knows and shows is in the set. The panel only draws it and can be thrown away at any time.
//!
//! The two displays are there. The standby instrument is dark: nothing draws one yet. The deck
//! names its keys and knobs to the simulator, whose keyboard works the softkeys and the knobs of the heading
//! and of the altimeter setting. The aircraft of this deck has a place for each, where the mouse finds it.
//!
//! It is not for a browser, where nobody can wait for the picture of a frame, and it shows no map:
//! cameras aboard see the cockpit, and what they see is recorded.

mod controls;
mod glass;
mod maker;
mod panel;
mod sensed;
mod set;

pub use maker::Maker;
pub use panel::Panel;
pub use set::Set;

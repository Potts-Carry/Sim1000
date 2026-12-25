// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the flight display shows.
//!
//! Its unit works this out from what the sensors tell, and everything that has a memory, a page or a
//! cursor belongs here. Whoever draws the screen has this alone, so that every place that shows the
//! display shows the same.

use avionics_base::readings::Attitude;

/// The state of the flight display. The default is a display that has been told nothing yet.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct FlightDisplay {
    /// How the aircraft lies, as `Message::read_at` gives it at the instant of this state: what is too
    /// old then is not in it. After a gap it is read anew and never carried on.
    pub attitude: Attitude,
}

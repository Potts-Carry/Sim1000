// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What a hardware display unit with keys and knobs says over its serial line, as hands on the controls of a
//! cockpit.
//!
//! The unit sends a line of text for each movement: `BTN_ENT=1` when a key goes down, `BTN_ENT=0` when it comes
//! up, and a bare `ENC_FMS_OUTER_UP` for each click of a ring. [`Lines`] makes the lines out of the bytes, and
//! [`Unit`] the movements out of the lines. What a movement does is for the deck.
//!
//! Where this comes from: two programs of others that speak the same lines, a Linux plugin that hears such a unit
//! and a home-built unit that speaks to the plugin of its maker. **None of it was checked on a real unit yet**:
//! not the names, not the form of a press and a release, not that both ends of a line are heard.
//!
//! Pure logic: it knows no port and no clock, and allocates nothing.
#![no_std]

mod lines;
mod names;
mod unit;

pub use lines::{Line, Lines, MOST_BYTES};
pub use names::{Does, NAMES, Named, is_audio};
pub use unit::{Heard, Moved, Unit};

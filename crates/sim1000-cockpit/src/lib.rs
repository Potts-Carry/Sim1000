// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! This flight deck beside a simulator that runs on the same computer.
//!
//! [`Beside`] steps the deck by the clock of the simulator, and [`hand`] says what a control of the
//! cockpit does on it. Neither knows which simulator it is: a program hands over what the sensors say.

mod beside;
mod hands;

pub use beside::{Beside, NOMINAL_V, Observation, Turn};
pub use hands::hand;

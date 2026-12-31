// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! This flight deck beside a simulator that runs on the same computer.
//!
//! [`Beside`] steps the deck by the clock of the simulator, and [`hand`] says what a control of the
//! cockpit does on it. [`Pictures`] makes those of one display, and [`Serving`] joins them all to the
//! cockpit. None knows which simulator it is, nor a graphics card: a program hands over what the
//! sensors say, and a [camera](sim_glass_screen::Camera).

mod autopilot;
mod beside;
mod checklists;
mod database;
mod hands;
mod instants;
mod logged;
mod pictures;
mod serving;
mod standby;
mod stored_plans;
mod traffic;
mod variation;

pub use autopilot::install_autopilot;
pub use beside::{Beside, NOMINAL_V, Observation, Turn};
pub use checklists::checklists_blocking;
pub use database::{Database, Folders};
pub use hands::hand;
pub use logged::{LoggedLine, NewFile, Waiting as FlightLogQueue, clock_s};
pub use pictures::{Frames, Pictures};
pub use serving::{OWN_SIZE, Serving, ServingError};
pub use standby::StandbyDisplay;
pub use stored_plans::stored_plans;
pub use traffic::TrafficInput;
pub use variation::variation;

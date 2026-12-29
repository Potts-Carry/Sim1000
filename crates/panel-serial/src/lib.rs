// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Finds hardware display units with keys and knobs on the USB ports, and hears what a hand does on them.
//!
//! Only ports are opened whose USB numbers are those of such a unit, or that the user names: another board on this
//! computer may start anew when its port is opened. Nothing is ever written to a unit.
//!
//! The program `panel-keys` writes down what a unit really sends, since the lines that [`panel_link`] knows were
//! never checked on one.

pub mod arguments;
// Only Unix has pseudo terminals.
#[cfg(unix)]
#[cfg(test)]
mod cable;
mod capture;
mod checklist;
mod hearing;
mod ports;
mod units;

pub use capture::{capture_blocking, new_file_blocking};
pub use checklist::Checklist;
pub use hearing::{News, What};
pub use ports::{KNOWN, PluggedError, Port, PortsError, ports_blocking, without_port_blocking};
pub use units::{SPEED, Units, UnitsError, Wanted};

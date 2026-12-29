// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What every fault is called, and in which order.

use super::Fault;

mod displays;
mod remote;

const fn fault(row: &'static str, head: &'static str, words: &'static str) -> Fault {
    Fault { row, head, words }
}

/// So many there are. A fault that both units of a pair can have counts twice.
pub const COUNT: usize = remote::ALL.len() + displays::ALL.len();

/// Each of them, in the order in which their messages stand in the window: that of the table of alerts. Basis:
/// assumed, requirement ANN-344.
pub fn all() -> impl Iterator<Item = Fault> + Clone {
    remote::ALL.into_iter().chain(displays::ALL)
}

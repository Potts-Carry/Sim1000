// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! A direction in figures. From true north it has the letter of that behind the sign of the degrees, as in
//! 02177-03b#fig-2-19, and from magnetic north nothing. That it has it everywhere, and not at the compass
//! alone, is assumed.

use sim1000_avionics::setup::North;

/// The three figures with the sign of the degrees, and lines while the direction is not known.
pub(crate) fn figures(degrees: Option<u16>) -> String {
    degrees.map_or_else(
        || "___\u{b0}".to_owned(),
        |degrees| format!("{degrees:03}\u{b0}"),
    )
}

/// What stands behind them in smaller letters.
pub(crate) const fn letter(north: North) -> &'static str {
    match north {
        North::Magnetic => "",
        North::True => "T",
    }
}

#[cfg(test)]
mod tests;

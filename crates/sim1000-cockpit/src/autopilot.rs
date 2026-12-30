// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The autopilot of the aircraft, for a host that can move its servos.

use avionics_afcs::installation::Fault;
use sim1000_avionics::autopilot::installation::{InstallationError, OF_172S, read};
use sim1000_avionics::deck::Deck;
use tracing::error;

/// Why the aircraft has no autopilot.
#[derive(Debug, thiserror::Error)]
enum NoAutopilot {
    /// What it is cannot be read.
    #[error("its table cannot be read")]
    Table(#[from] InstallationError),
    /// What it is contradicts itself, or asks for what the shared one cannot do.
    #[error("the shared autopilot does not take its table")]
    Fault(#[from] Fault),
}

/// Puts the autopilot of the aircraft into `deck`. The part of what its servos can do that is the most with which they
/// push against the pilot. None: there is no autopilot, which the log tells, and the keys for it do nothing.
pub fn install_autopilot(deck: &mut Deck) -> Option<f64> {
    match install(deck, OF_172S) {
        Ok(greatest_push) => Some(greatest_push),
        Err(why) => {
            error!(
                error = &why as &dyn std::error::Error,
                "the aircraft has no autopilot"
            );
            None
        }
    }
}

fn install(deck: &mut Deck, table: &str) -> Result<f64, NoAutopilot> {
    let of = read(table)?;
    deck.install_autopilot(of.installation.checked()?);
    Ok(of.greatest_push)
}

#[cfg(test)]
mod tests;

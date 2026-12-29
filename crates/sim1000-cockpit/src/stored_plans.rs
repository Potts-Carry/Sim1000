// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The memory for the flight plans that the crew stores, which every host lends the deck.
//!
//! Not here yet: a file that keeps them when the program ends.

use std::thread::Builder;

use sim1000_avionics::stored_plans::StoredPlans;
use tracing::error;

/// The stack on which it is made, bytes. A build without optimization needs some times what it holds.
const STACK: usize = 8 * 1024 * 1024;

/// An empty one. None: the system has no room for that, which the log says, and the deck goes without.
///
/// It is larger than the stack that the first thread of a program has on some systems, and is made on one before
/// it can lie behind its pointer. So another thread makes it.
#[must_use]
pub fn stored_plans() -> Option<Box<StoredPlans>> {
    let thread = Builder::new().name("stored plans".to_owned());
    let made = match thread.stack_size(STACK).spawn(Box::<StoredPlans>::default) {
        Ok(made) => made.join().ok(),
        Err(why) => {
            error!(%why, "no thread to make the memory for flight plans");
            return None;
        }
    };
    if made.is_none() {
        error!("the memory for flight plans could not be made");
    }
    made
}

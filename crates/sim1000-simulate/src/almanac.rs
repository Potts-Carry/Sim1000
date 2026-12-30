// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the satellites of the simulator will give at another place and time.

use avionics_base::outlook::{Asked, Outlook};
use tracing::warn;

/// Works it out. None: there is no answer, and the log says why.
pub(crate) fn foresee(asked: Asked) -> Option<Outlook> {
    let outlook = avionics_simulate::outlook(asked);
    outlook
        .inspect_err(|why| warn!(%why, "the almanac has no answer"))
        .ok()
}

#[cfg(test)]
mod tests;

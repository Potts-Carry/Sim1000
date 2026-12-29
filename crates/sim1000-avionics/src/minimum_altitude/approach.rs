// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! For which approach the minimum altitude was set. It is set back when another one begins to be flown.

use avionics_base::memory::Ident;
use avionics_plan::ProcedureName;

use super::Minimum;

/// An approach: its airport, and what the crew calls it.
pub(crate) type Approach = (Ident, ProcedureName);

/// For which approach it was set, and which one was flown last.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct MinimumOf {
    /// None: for none that was known then.
    set: Option<Approach>,
    flown: Option<Approach>,
}

impl MinimumOf {
    /// A hand has just set it while the crew had this `approach` in mind.
    pub(crate) const fn set(&mut self, approach: Option<Approach>) {
        self.set = approach;
    }

    /// Whether the one in force is for this `approach`, or for none yet and so for the first that is flown.
    pub(crate) fn is_for(&self, approach: Option<Approach>) -> bool {
        self.set.is_none() || self.set == approach
    }

    /// Goes on with the approach that is `flown` now. One that was set before the plan had an approach belongs to the
    /// first that is flown. Basis of that: assumed. That it is set back when the aircraft comes to another approach
    /// by itself, as it is when the crew activates that, is assumed too.
    pub(crate) fn follow(&mut self, minimum: &mut Minimum, flown: Option<Approach>) {
        if flown.is_none() || flown == self.flown {
            return;
        }
        if self.set.is_some() && self.set != flown {
            *minimum = Minimum::default();
        }
        (self.set, self.flown) = (flown, flown);
    }
}

// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What comes of it when the crew confirms an identifier.
//!
//! Only what the crew has seen is confirmed. The database is asked again for others with the same name, and may
//! answer otherwise than when the letters were entered: it can fail, and the other display can have made or
//! deleted a waypoint.

use avionics_base::memory::Ident;

use super::{Duplicates, Found, Index, Waypoint};

/// What the crew has confirmed.
#[expect(
    clippy::large_enum_variant,
    reason = "nothing here allocates, and there is one answer at a time"
)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Confirmed {
    /// The one that was shown.
    It(Waypoint),
    /// Several have the name, or those that have it are others now. The crew chooses.
    Several(Duplicates),
    /// One that the crew has not seen yet has the name.
    Another(Found),
    /// None has it.
    Nobody,
    /// The database cannot be read there, and may have it.
    Unreadable,
}

impl Index<'_> {
    /// The crew confirms this identifier, for which a window shows `shown`.
    pub(crate) fn confirm(&self, ident: Ident, shown: Option<&Found>) -> Confirmed {
        let asked = self.asked(ident, 0, 0);
        let nearest = asked.all.as_ref().and_then(Duplicates::chosen).copied();
        match (asked.all, shown) {
            (Some(all), _) if all.all > 1 => Confirmed::Several(all),
            // Of several that were there the crew had to choose, and they are not known now.
            (_, Some(shown)) if asked.has_failed && shown.has_others => Confirmed::Unreadable,
            (_, Some(shown)) if nearest == Some(shown.waypoint) => Confirmed::It(shown.waypoint),
            _ if asked.has_failed => Confirmed::Unreadable,
            _ => match nearest {
                Some(waypoint) => Confirmed::Another(Found {
                    waypoint,
                    has_others: false,
                }),
                None if asked.may_have_more => Confirmed::Unreadable,
                None => Confirmed::Nobody,
            },
        }
    }

    /// The crew confirms the one that is highlighted among these.
    pub(crate) fn confirm_of(&self, all: &Duplicates) -> Confirmed {
        let index = self.as_from(all.near);
        let asked = index.asked(all.ident, all.selected, all.above);
        let now = asked.all.as_ref().and_then(Duplicates::chosen);
        match (all.chosen(), asked.all) {
            (Some(shown), _) if now == Some(shown) => Confirmed::It(*shown),
            _ if asked.has_failed => Confirmed::Unreadable,
            // Some of them have gone, and the database says that it cannot read all.
            (_, now) if asked.may_have_more && now.is_none_or(|now| now.all < all.all) => {
                Confirmed::Unreadable
            }
            (_, Some(now)) => Confirmed::Several(now),
            (_, None) => Confirmed::Nobody,
        }
    }
}

#[cfg(test)]
mod tests;

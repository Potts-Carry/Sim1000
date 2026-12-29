// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The fields of the page, in the order in which the large ring goes through them: from the top to the foot.

use crate::user_points::ReferenceKind;

/// Where the cursor stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Field {
    /// On the name.
    #[default]
    Name,
    /// On the field that says whether the waypoint is temporary.
    Temporary,
    /// On the kind of its reference.
    Kind,
    /// On what is written about it.
    Comment,
    /// On the first or the second of the waypoints from which its place is told, counted from zero.
    Station(usize),
    /// On the radial of that one.
    Radial(usize),
    /// On the distance from the first of them.
    Distance,
    /// On the latitude.
    Latitude,
    /// On the longitude.
    Longitude,
    /// On a waypoint of the list, counted from the first of all.
    Listed(usize),
}

impl Field {
    /// Those with which a reference of this kind is entered.
    pub(super) const fn of_the_place(kind: ReferenceKind) -> &'static [Self] {
        match kind {
            ReferenceKind::Radials => &[
                Self::Station(0),
                Self::Radial(0),
                Self::Station(1),
                Self::Radial(1),
            ],
            ReferenceKind::Distance => &[Self::Station(0), Self::Radial(0), Self::Distance],
            ReferenceKind::Place => &[Self::Latitude, Self::Longitude],
        }
    }

    /// All above the list. Without a waypoint that has a reference there is less to choose.
    pub(super) fn above_the_list(
        kind: Option<ReferenceKind>,
    ) -> impl Iterator<Item = Self> + Clone {
        let of_it = kind.map_or(&[][..], Self::of_the_place);
        [Self::Name, Self::Temporary]
            .into_iter()
            .chain(kind.into_iter().flat_map(|_| [Self::Kind, Self::Comment]))
            .chain(of_it.iter().copied())
    }

    /// The one to which the key that confirms goes on, and at the last this one.
    pub(super) fn after(self, kind: ReferenceKind) -> Self {
        let fields = Self::of_the_place(kind);
        let place = fields.iter().position(|field| *field == self);
        let next = place.map_or(0, |place| place.saturating_add(1));
        fields.get(next).copied().unwrap_or(self)
    }

    /// Whether what is entered here is part of the reference.
    pub(super) const fn is_of_the_reference(self) -> bool {
        !matches!(
            self,
            Self::Name | Self::Temporary | Self::Comment | Self::Listed(_)
        )
    }
}

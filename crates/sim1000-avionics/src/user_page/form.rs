// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What stands in the fields that say where a waypoint is, and the reference that follows from them.

use avionics_base::earth::LatLon;

use super::degrees::{self, Side};
use super::fields::Field;
use crate::around::Around;
use crate::flight_plan::Variation;
use crate::setup::PositionFormat;
use crate::setup_page::{NumberEntry, Shape};
use crate::user_points::{FARTHEST, NoPlace, Radial, Reference, ReferenceKind, UserPoint, nearest};
use crate::waypoint::Waypoint;

/// The kinds of a reference, in the order in which 02177-03b#fig-5-34 names them.
const KINDS: [ReferenceKind; 3] = [
    ReferenceKind::Radials,
    ReferenceKind::Distance,
    ReferenceKind::Place,
];
/// The figures of a radial and those of a distance.
const RADIAL: Shape = Shape {
    has_sign: false,
    largest: &[3, 9, 9, 9],
};
const DISTANCE: Shape = Shape {
    has_sign: false,
    largest: &[9, 9, 9, 9],
};

/// What the fields have: that of the waypoint, or what is being entered there.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Form {
    /// The kind of the reference.
    pub kind: ReferenceKind,
    /// The radials of its waypoints. A kind that needs fewer of them leaves the others alone.
    pub radials: [Option<Radial>; 2],
    /// How far the waypoint is from the first of these, in tenths of a nautical mile.
    pub distance: Option<u16>,
    /// Where the waypoint is.
    pub at: LatLon,
    /// No figure is another one yet. Then the waypoint stays exactly where it is, and is not moved to where the
    /// rounded figures would have it.
    stays: bool,
}

impl Form {
    /// The fields as this waypoint has them.
    #[must_use]
    pub const fn of(point: &UserPoint) -> Self {
        let (radials, distance) = match point.reference {
            Reference::Distance(Some((radial, far))) => ([Some(radial), None], Some(far)),
            Reference::Radials([one, other]) => ([Some(one), Some(other)], None),
            Reference::Distance(None) | Reference::Place => ([None; 2], None),
        };
        Self {
            kind: point.reference.kind(),
            radials,
            distance,
            at: point.at,
            stays: true,
        }
    }

    /// Chooses another kind, not beyond the first and the last. What is known of the place is told in it: without a
    /// waypoint for that from the nearest VOR. Basis of both: assumed.
    pub(super) fn turn(&mut self, clicks: i8, around: &Around<'_>) {
        let place = KINDS.iter().position(|kind| *kind == self.kind);
        let to = place.unwrap_or_default();
        let to = to.saturating_add_signed(isize::from(clicks));
        let last = KINDS.len().saturating_sub(1);
        let kind = KINDS.get(to.min(last)).copied();
        self.kind = kind.unwrap_or(self.kind);
        let [first, _] = &mut self.radials;
        if self.kind != ReferenceKind::Place && first.is_none() {
            let nearest = nearest(self.at, around.database, around.variation());
            *first = nearest.map(|(radial, _)| radial);
        }
        self.distance = first.and_then(|first| first.far_from(self.at));
    }

    /// Takes this waypoint as one of those from which the place is told. Its radial and the distance are those of the
    /// place that is there, until others are entered. Basis of that: assumed. False: nobody knows magnetic north there.
    pub(super) fn take(&mut self, which: usize, from: &Waypoint, variation: Variation) -> bool {
        let radial = Radial::through(from, self.at, variation);
        if let (Some(radial), Some(its)) = (radial, self.radials.get_mut(which)) {
            *its = Some(radial);
            if which == 0 {
                self.distance = radial.far_from(self.at);
            }
        }
        radial.is_some()
    }

    /// The number of a field as it stands, to be entered anew. None: there is none that could be.
    #[must_use]
    pub fn entry(&self, field: Field, format: PositionFormat) -> Option<NumberEntry> {
        let radial = |which: usize| self.radials.get(which).copied().flatten();
        Some(match field {
            Field::Radial(which) => {
                NumberEntry::of(Some(radial(which)?.written_tenths().into()), RADIAL)
            }
            Field::Distance => {
                radial(0)?;
                NumberEntry::of(self.distance.map(i32::from), DISTANCE)
            }
            Field::Latitude => degrees::entry(self.at.lat_deg, Side::North, format),
            Field::Longitude => degrees::entry(self.at.lon_deg, Side::East, format),
            Field::Name
            | Field::Temporary
            | Field::Kind
            | Field::Comment
            | Field::Station(_)
            | Field::Listed(_) => {
                return None;
            }
        })
    }

    /// Takes over the number that was entered in a field. False: there can be no such one.
    pub(super) fn accept(
        &mut self,
        field: Field,
        entry: &NumberEntry,
        format: PositionFormat,
    ) -> bool {
        if self.entry(field, format).map(|was| was.number()) == Some(entry.number())
            && self.has(field)
        {
            return true;
        }
        let number = u16::try_from(entry.number()).ok();
        let is_taken = match field {
            Field::Radial(which) => {
                let its = self.radials.get_mut(which).and_then(Option::as_mut);
                let turned = its.as_ref().zip(number);
                let turned = turned.and_then(|(its, tenths)| its.turned_to(tenths));
                its.zip(turned).map(|(its, turned)| *its = turned).is_some()
            }
            Field::Distance => {
                self.distance = number.filter(|tenths| *tenths <= FARTHEST);
                self.distance.is_some()
            }
            Field::Latitude => {
                let to = degrees::of(entry, Side::North, format);
                self.at.lat_deg = to.unwrap_or(self.at.lat_deg);
                to.is_some()
            }
            Field::Longitude => {
                let to = degrees::of(entry, Side::East, format);
                self.at.lon_deg = to.unwrap_or(self.at.lon_deg);
                to.is_some()
            }
            Field::Name
            | Field::Temporary
            | Field::Kind
            | Field::Comment
            | Field::Station(_)
            | Field::Listed(_) => false,
        };
        self.stays &= !is_taken;
        is_taken
    }

    /// Whether a number stands in this field.
    const fn has(&self, field: Field) -> bool {
        !matches!(field, Field::Distance) || self.distance.is_some()
    }

    /// The reference that the fields give. None: one of them is empty.
    fn reference(&self) -> Option<Reference> {
        let [first, second] = self.radials;
        Some(match self.kind {
            ReferenceKind::Radials => Reference::Radials([first?, second?]),
            ReferenceKind::Distance => Reference::Distance(Some((first?, self.distance?))),
            ReferenceKind::Place => Reference::Place,
        })
    }

    /// The reference, and the place that follows. None: one of the fields is empty.
    pub(super) fn settled(
        &self,
        variation: Variation,
    ) -> Result<Option<(Reference, LatLon)>, NoPlace> {
        let Some(reference) = self.reference() else {
            return Ok(None);
        };
        // It is asked also where the waypoint stays, or two radials along each other would be a reference.
        let at = reference.place(variation)?;
        let at = at.filter(|_| !self.stays).unwrap_or(self.at);
        Ok(Some((reference, at)))
    }
}

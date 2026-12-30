// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the sign of a waypoint tells of it.

use avionics_base::navdata::{AirportMark, NavPoint, NavaidKind, PointKind, Site, Surface, Usage};

use super::Waypoint;

/// What there is to see on the sign of a waypoint.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sign {
    /// What the waypoint is.
    pub kind: PointKind,
    /// An airport with a control tower.
    pub is_towered: bool,
    /// An airport with services.
    pub has_services: bool,
    /// An airport of whose runways none is paved. One of which the database does not say that is none.
    pub is_soft: bool,
    /// What a navaid sends, where the database marks it.
    pub sends: Option<NavaidKind>,
    /// The letter on an airport that is another one than most.
    pub letter: Option<Letter>,
}

/// The letter in the middle of an airport: 02177-03b#tab-5-3. What it stands for is assumed, requirement MAP-272.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Letter {
    /// Only who is let may land there.
    Restricted,
    /// It is for helicopters.
    Heliport,
    /// Nothing is known of its runways.
    Unknown,
}

impl Sign {
    /// That of a point of which no more is known, and what it `sends` if it is a navaid.
    #[must_use]
    pub const fn of(point: &NavPoint, sends: Option<NavaidKind>) -> Self {
        Self {
            kind: point.kind,
            is_towered: point.towered,
            has_services: false,
            is_soft: false,
            sends,
            letter: None,
        }
    }

    /// That of an airport.
    #[must_use]
    pub fn of_airport(airport: &AirportMark) -> Self {
        let letter = match (airport.site, airport.usage) {
            (Site::Heliport, _) => Some(Letter::Heliport),
            (_, Usage::Private) => Some(Letter::Restricted),
            _ if airport.point.longest_runway_ft.is_none() => Some(Letter::Unknown),
            _ => None,
        };
        Self {
            has_services: airport.serviced,
            is_soft: airport.surface == Surface::Soft,
            letter,
            ..Self::of(&airport.point, None)
        }
    }
}

impl Waypoint {
    /// Its sign.
    #[must_use]
    pub fn sign(&self) -> Sign {
        Sign {
            kind: self.kind,
            is_towered: self.is_towered,
            has_services: self.has_services,
            is_soft: self.is_soft,
            sends: self.sends,
            letter: self.letter,
        }
    }
}

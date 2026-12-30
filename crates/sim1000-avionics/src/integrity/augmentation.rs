// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The corrections for an area that some satellites send, and from which services the crew lets the receivers take
//! them: 02177-03b#s1-3-sbas-selection-sbas-softkey-selected.

use core::time::Duration;

use avionics_base::earth::LatLon;
use avionics_base::readings::{Position, Readings, Reception, UnitKind};
use avionics_base::time::Time;

use crate::unit::told;

/// For so long nothing has come before the service counts as silent: 02177-03b#s1-3-gps-solution-status.
const SILENT: Duration = Duration::from_secs(4);

/// From this number on a satellite sends corrections, and the place does not rest on how far it is away.
pub(crate) const FIRST_WITH_CORRECTIONS: u8 = 120;

/// A service whose satellites send corrections.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Service {
    /// That of Europe.
    Egnos,
    /// That of Japan.
    Msas,
    /// That of North America.
    Waas,
    /// That of India.
    Gagan,
}

impl Service {
    /// All of them, in the order in which the page lists them.
    pub const ALL: [Self; 4] = [Self::Egnos, Self::Msas, Self::Waas, Self::Gagan];

    /// Its name.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Egnos => "EGNOS",
            Self::Msas => "MSAS",
            Self::Waas => "WAAS",
            Self::Gagan => "GAGAN",
        }
    }

    const fn bit(self) -> u8 {
        match self {
            Self::Egnos => 1,
            Self::Msas => 2,
            Self::Waas => 4,
            Self::Gagan => 8,
        }
    }

    /// The one whose corrections are good for something `at` this place. A receiver tells that it has corrections and
    /// not whose they are. Basis: assumed, requirement SYS-473.
    fn of(at: LatLon) -> Self {
        match at.lon_deg {
            east if east < -45.0 => Self::Waas,
            east if east < 45.0 => Self::Egnos,
            east if east < 107.5 => Self::Gagan,
            _ => Self::Msas,
        }
    }
}

/// The services that the receivers may use: at first all of them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Services {
    /// One bit for each that they may not.
    off: u8,
}

impl Services {
    /// Whether they may use this one.
    #[must_use]
    pub const fn has(self, service: Service) -> bool {
        self.off & service.bit() == 0
    }

    /// Lets them use it, or no more.
    pub(crate) const fn turn(&mut self, service: Service) {
        self.off ^= service.bit();
    }

    /// Whether there is one that they may use.
    fn has_any(self) -> bool {
        Service::ALL.into_iter().any(|service| self.has(service))
    }
}

/// How it stands with the corrections.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Status {
    /// They come.
    Active,
    /// None have come for a while.
    #[default]
    Inactive,
    /// The crew lets the receivers use no service.
    Disabled,
}

impl Status {
    /// What the page says.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Active => "Active",
            Self::Inactive => "Inactive",
            Self::Disabled => "Disabled",
        }
    }
}

/// The corrections of the receiver by which the deck goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct Augmentation {
    pub(crate) services: Services,
    /// When there were some last.
    last: Option<Time>,
}

impl Augmentation {
    /// Whether the place rests on corrections that the crew allows. A receiver that says nothing of them is believed to
    /// have them. Basis of that: assumed, requirement PFD-302.
    pub(crate) fn corrects(&self, position: &Position) -> bool {
        position.is_corrected.known() != Some(false) && self.allows(position.place())
    }

    /// Whether the crew lets the receivers use the service that is good for something `at` this place, or without one
    /// any at all.
    pub(crate) fn allows(&self, at: Option<LatLon>) -> bool {
        at.map_or_else(
            || self.services.has_any(),
            |at| self.services.has(Service::of(at)),
        )
    }

    /// Goes on to `now`. What a satellite that sends corrections says counts also while there is no place.
    pub(crate) fn step(&mut self, now: Time, readings: &Readings<'_>) {
        let gps = UnitKind::SatelliteReceiver;
        let position: Position = told(readings.position, gps, 1, now);
        let satellites = readings.satellites.iter().filter(|message| {
            let unit = message.from().unit();
            (unit.kind, unit.number) == (gps, 1)
        });
        let is_heard = satellites.map(|message| message.read_at(now)).any(|one| {
            let reception = one.reception.known();
            let is_there = matches!(reception, Some(Reception::Ready | Reception::Used));
            one.satellite >= FIRST_WITH_CORRECTIONS && is_there
        });
        let is_heard = is_heard && self.allows(position.place());
        let has_corrections = position.place().is_some() && self.corrects(&position);
        if is_heard || has_corrections {
            self.last = Some(now);
        }
        // A clock that is set back begins anew.
        self.last = self.last.filter(|last| *last <= now);
    }

    /// How it stands `now`.
    pub(crate) fn status(&self, now: Time) -> Status {
        let gone = self.last.and_then(|last| now.since(last));
        if !self.services.has_any() {
            Status::Disabled
        } else if gone.is_some_and(|gone| gone < SILENT) {
            Status::Active
        } else {
            Status::Inactive
        }
    }
}

#[cfg(test)]
mod tests;

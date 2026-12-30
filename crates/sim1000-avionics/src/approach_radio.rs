// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The station by whose signal the final course of an approach is flown, and to which the radios are tuned for it.

use avionics_base::earth::LatLon;
use avionics_base::memory::Ident;
use avionics_base::navdata::{FinalStationKind, NavDb, NavDbError};

use crate::tuning::Kind;

/// What has become of an approach, for which its frequency is put into the radios: 02177-03b#tab-4-1.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ApproachEvent {
    /// It is in the active flight plan now.
    Loaded,
    /// It is flown from now on.
    Activated,
}

/// A station to which a radio here can be tuned.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Station {
    pub(crate) letters: Ident,
    /// Its frequency, in kilohertz.
    pub(crate) khz: u32,
    pub(crate) at: LatLon,
}

/// The station of the approach `key` to `airport`. None: no radio here can be tuned to one, as for an approach by
/// satellites or by a beacon.
pub(crate) fn station(
    database: &dyn NavDb,
    airport: &str,
    key: &str,
) -> Result<Option<Station>, NavDbError> {
    let station = database.final_station(airport, key)?;
    let station = station.and_then(|station| {
        let khz = station.khz?;
        let is_received = match station.kind {
            FinalStationKind::Localizer | FinalStationKind::Range => {
                Kind::of(khz) == Some(Kind::Nav)
            }
            FinalStationKind::Beacon => false,
        };
        is_received.then_some(Station {
            letters: station.ident,
            khz,
            at: station.at,
        })
    });
    Ok(station)
}

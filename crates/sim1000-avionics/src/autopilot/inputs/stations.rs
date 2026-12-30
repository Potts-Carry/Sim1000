// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Where the omnidirectional ranges stand that the two radios hear.

use core::ops::ControlFlow;
use core::time::Duration;

use avionics_base::earth::LatLon;
use avionics_base::memory::Ident;
use avionics_base::navdata::PointKind;
use avionics_base::readings::Readings;
use avionics_base::time::Time;

use crate::deck::Given;
use crate::navigation_source::{is_localizer, station};
use crate::radios::Which;

/// So many stations of one name are looked at. Basis: assumed.
const MOST: usize = 8;
/// So long a database that could not tell the place is left alone. Basis: assumed.
const AGAIN: Duration = Duration::from_secs(1);

/// The station that a radio heard last.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Station {
    khz: u32,
    letters: Ident,
    at: Option<LatLon>,
    /// When the database could not tell it.
    failed: Option<Time>,
}

/// Those of both radios. The database is asked once for each station.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(in crate::autopilot) struct Stations([Option<Station>; 2]);

/// The frequency and the letters of what this radio hears.
fn heard(which: Which, now: Time, readings: &Readings<'_>) -> Option<(u32, Ident)> {
    let (khz, letters) = station(readings, which, now)?;
    // No frequency is below nothing, and the sum rounds.
    (!is_localizer(Some(khz))).then_some(((khz.0 + 0.5) as u32, letters))
}

impl Stations {
    /// Takes over which stations are heard now by an aircraft `near` this place.
    pub(in crate::autopilot) fn hear(&mut self, given: Given<'_>, near: Option<LatLon>) {
        let Given { now, readings, .. } = given;
        for (kept, which) in self.0.iter_mut().zip([Which::First, Which::Second]) {
            let (Some((khz, letters)), Some(near)) = (heard(which, now, readings), near) else {
                continue;
            };
            let is_it = |its: &Station| (its.khz, its.letters) == (khz, letters);
            let is_known = kept.as_ref().is_some_and(|its| {
                let waits = |failed| now.since(failed).is_some_and(|time| time < AGAIN);
                is_it(its) && its.failed.is_none_or(waits)
            });
            if !is_known {
                let found = look(given, near, khz, &letters);
                *kept = Some(Station {
                    khz,
                    letters,
                    at: found.unwrap_or_default(),
                    failed: found.is_none().then_some(now),
                });
            }
        }
    }

    /// The place of the one that this radio hears now.
    pub(in crate::autopilot) fn of(
        &self,
        which: Which,
        now: Time,
        readings: &Readings<'_>,
    ) -> Option<LatLon> {
        let [first, second] = &self.0;
        let its = match which {
            Which::First => first,
            Which::Second => second,
        };
        let its = its.as_ref()?;
        (heard(which, now, readings) == Some((its.khz, its.letters))).then_some(its.at)?
    }
}

/// The nearest range of this name and frequency. The outer none: the database could not be read.
fn look(given: Given<'_>, near: LatLon, khz: u32, letters: &str) -> Option<Option<LatLon>> {
    let mut found = None;
    let told = given.database.named(letters, near, MOST, &mut |point| {
        if point.kind == PointKind::Vor && point.khz == Some(khz) {
            found = Some(point.at);
            return ControlFlow::Break(());
        }
        ControlFlow::Continue(())
    });
    told.is_ok().then_some(found)
}

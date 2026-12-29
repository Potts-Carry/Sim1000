// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Which airport near the aircraft answers on the frequency on which the crew talks.
//!
//! The database is asked only when the frequency is another one, the aircraft has gone some way or it could not
//! be read.
//!
//! Not here yet: the centres and other facilities that belong to no airport.

use core::ops::ControlFlow;
use core::time::Duration;

use avionics_base::earth::LatLon;
use avionics_base::memory::Ident;
use avionics_base::navdata::{Airport, FrequencyUse, NavDb, NavDbError};
use avionics_base::time::Time;

use crate::waypoint_page::{Service, service_name};

/// So far away an airport is near enough to be the one that answers, in nautical miles. Basis: assumed,
/// requirement CNS-202.
const NEAR_NM: f64 = 50.0;
/// So far the aircraft goes until the database is asked again, in nautical miles, and so long one that could not
/// be read is left alone. Basis: assumed, as with the nearest airports.
const AGAIN_NM: f64 = 1.0;
const AGAIN: Duration = Duration::from_secs(1);

/// Who answers on a frequency.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Facility {
    /// The identifier of its airport.
    pub airport: Ident,
    /// What it is there.
    pub service: Service,
    /// Another airport that is near has the same frequency. This one is the nearest.
    pub has_others: bool,
}

/// What was asked for last, and what came of it.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Asked {
    khz: u32,
    at: LatLon,
    /// When the database could not be read.
    failed: Option<Time>,
    facility: Option<Facility>,
}

/// Goes after the frequency and the place of the aircraft.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(crate) struct Watch {
    asked: Option<Asked>,
}

impl Watch {
    /// Who answers there, if that is known.
    pub(crate) fn named(&self) -> Option<Facility> {
        self.asked?.facility
    }

    /// Goes on to who answers on `khz` near the aircraft. Nobody is known when there is no frequency or no place.
    pub(crate) fn step(
        &mut self,
        now: Time,
        khz: Option<u32>,
        at: Option<LatLon>,
        database: &dyn NavDb,
    ) {
        let Some((khz, at)) = khz.zip(at) else {
            self.asked = None;
            return;
        };
        let holds = |asked: &Asked| {
            let waits = |failed| now.since(failed).is_some_and(|since| since < AGAIN);
            asked.khz == khz
                && asked.at.distance_nm(at) < AGAIN_NM
                && asked.failed.is_none_or(waits)
        };
        let asked = self.asked.filter(holds).unwrap_or_else(|| {
            let found = nearest(khz, at, database);
            Asked {
                khz,
                at,
                failed: found.is_err().then_some(now),
                facility: found.unwrap_or_default(),
            }
        });
        self.asked = Some(asked);
    }
}

/// The nearest airport with this frequency. Where the database has left one out, that could be a nearer one.
fn nearest(khz: u32, at: LatLon, database: &dyn NavDb) -> Result<Option<Facility>, NavDbError> {
    let mut first: Option<Facility> = None;
    let mut failed = Ok(true);
    let searched = database.airports_within(at, NEAR_NM, usize::MAX, &mut |point| {
        let mut service = None;
        failed = database.airport(&point.ident, &mut |airport| service = on(airport, khz));
        if failed.is_err() {
            return ControlFlow::Break(());
        }
        match (&mut first, service) {
            (_, None) => return ControlFlow::Continue(()),
            (Some(first), Some(_)) => {
                first.has_others = true;
                return ControlFlow::Break(());
            }
            (none, Some(service)) => {
                *none = Some(Facility {
                    airport: point.ident,
                    service,
                    has_others: false,
                });
            }
        }
        ControlFlow::Continue(())
    })?;
    failed.map(|_| first.filter(|_| searched.left_out == 0))
}

/// What the airport has on this frequency. A landing aid is not talked to.
fn on(airport: &Airport<'_>, khz: u32) -> Option<Service> {
    let mut its = airport.frequencies.iter();
    let one = its.find(|one| one.khz == khz && one.usable != FrequencyUse::Navigate)?;
    Some(service_name(one.service))
}

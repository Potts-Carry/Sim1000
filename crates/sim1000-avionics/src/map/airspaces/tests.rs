// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo

use core::ops::ControlFlow;
use core::time::Duration;

use avionics_base::earth::LatLon;
use avionics_base::navdata::{
    Airspace, AirspaceClass, AirspaceId, Beside, Ended, Found, Limit, NavDb, NavDbError,
    PublishedLimit,
};
use avionics_base::time::Time;

use super::{Airspaces, Detail, MapRange, POINTS, View, class_is_shown, shows_airspaces};
use crate::map::Spot;

const CENTRE: LatLon = LatLon::new(39.0, -75.5);

struct FakeDb {
    classes: &'static [(u32, AirspaceClass)],
    error: Option<NavDbError>,
    outline_error: Option<NavDbError>,
    ring_len: usize,
}

impl FakeDb {
    const fn ok(classes: &'static [(u32, AirspaceClass)]) -> Self {
        Self {
            classes,
            error: None,
            outline_error: None,
            ring_len: 4,
        }
    }
}

impl NavDb for FakeDb {
    fn airspaces(
        &self,
        _near: LatLon,
        _radius_nm: f64,
        _most: usize,
        each: &mut dyn FnMut(&Airspace<'_>) -> ControlFlow<()>,
    ) -> Result<Found, NavDbError> {
        if let Some(err) = self.error {
            return Err(err);
        }
        let mut ended = Ended::All;
        for &(number, class) in self.classes {
            let space = Airspace {
                id: AirspaceId { edition: 1, number },
                name: "TEST",
                ident: None,
                class,
                floor: Limit {
                    published: PublishedLimit::Surface,
                    above_sea_ft: Some(0.0),
                },
                ceiling: Limit::above_sea(4_000.0),
                beside: Beside::default(),
                agency: None,
                hours: None,
            };
            if each(&space).is_break() {
                ended = Ended::Enough;
                break;
            }
        }
        Ok(Found {
            ended,
            left_out: 0,
            covered: true,
        })
    }

    fn airspace_outline(
        &self,
        id: AirspaceId,
        _coarse_nm: f64,
        each: &mut dyn FnMut(&[LatLon]) -> ControlFlow<()>,
    ) -> Result<(), NavDbError> {
        if let Some(err) = self.outline_error {
            return Err(err);
        }
        let shift = f64::from(id.number) * 0.01;
        let ring: [LatLon; 4] = [
            LatLon::new(CENTRE.lat_deg + shift, CENTRE.lon_deg - 0.05),
            LatLon::new(CENTRE.lat_deg + shift, CENTRE.lon_deg + 0.05),
            LatLon::new(CENTRE.lat_deg + shift + 0.05, CENTRE.lon_deg + 0.05),
            LatLon::new(CENTRE.lat_deg + shift + 0.05, CENTRE.lon_deg - 0.05),
        ];
        if self.ring_len <= ring.len() {
            let _flow = each(&ring[..self.ring_len]);
        } else {
            let mut many = [CENTRE; 300];
            for (index, slot) in many.iter_mut().enumerate().take(self.ring_len.min(300)) {
                let rad = f64::from(index as u16) * 0.05;
                *slot = LatLon::new(
                    CENTRE.lat_deg + rad.sin() * 0.05,
                    CENTRE.lon_deg + rad.cos() * 0.05,
                );
            }
            let _flow = each(&many[..self.ring_len.min(300)]);
        }
        Ok(())
    }
}

fn view(secs: u64, at: LatLon, range: MapRange, detail: Detail) -> View {
    View {
        now: Time::from_micros(secs.saturating_mul(1_000_000)),
        at,
        range,
        detail,
    }
}

#[test]
fn filters_classes_by_detail_and_range() {
    assert!(shows_airspaces(Detail::All));
    assert!(shows_airspaces(Detail::Three));
    assert!(!shows_airspaces(Detail::Two));
    assert!(!shows_airspaces(Detail::One));

    assert!(class_is_shown(
        AirspaceClass::B,
        MapRange::FIRST,
        Detail::All
    ));
    assert!(class_is_shown(
        AirspaceClass::D,
        MapRange::NM_10,
        Detail::Three
    ));
    assert!(!class_is_shown(
        AirspaceClass::D,
        MapRange::FIRST,
        Detail::All
    ));
    assert!(!class_is_shown(
        AirspaceClass::E,
        MapRange::NM_10,
        Detail::All
    ));
    assert!(!class_is_shown(
        AirspaceClass::B,
        MapRange::NM_10,
        Detail::Two
    ));
}

#[test]
fn loads_caches_declutters_and_respects_range() {
    let classes: &[(u32, AirspaceClass)] = &[
        (1, AirspaceClass::B),
        (2, AirspaceClass::C),
        (3, AirspaceClass::D),
        (4, AirspaceClass::Restricted),
        (5, AirspaceClass::Military),
        (6, AirspaceClass::E),
    ];
    let db = FakeDb::ok(classes);
    let mut layer = Airspaces::NONE;

    // Decluttered view skips querying.
    let d2 = view(1, CENTRE, MapRange::NM_10, Detail::Two);
    assert!(!layer.follow(Some(d2), &db, true));
    assert!(layer.is_empty());

    // may_ask = false defers the query.
    let v10 = view(2, CENTRE, MapRange::NM_10, Detail::All);
    assert!(!layer.follow(Some(v10), &db, false));
    assert!(layer.is_empty());

    // At 10 NM: B, C, D, Restricted, Military load; E is excluded.
    assert!(layer.follow(Some(v10), &db, true));
    assert!(layer.iter().map(|(class, _)| class).eq([
        AirspaceClass::B,
        AirspaceClass::C,
        AirspaceClass::D,
        AirspaceClass::Restricted,
        AirspaceClass::Military,
    ]));
    assert!(!layer.is_cut());
    assert!(!layer.has_failed());

    // Staying within cached region skips re-querying.
    let nearby = view(3, CENTRE.moved(90.0, 0.2), MapRange::NM_10, Detail::All);
    assert!(!layer.follow(Some(nearby), &db, true));

    // At 25 NM: Class D is filtered out while B/C/Restricted/Military stay.
    let v25 = view(4, CENTRE, MapRange::FIRST, Detail::Three);
    assert!(layer.follow(Some(v25), &db, true));
    assert!(layer.iter().map(|(class, _)| class).eq([
        AirspaceClass::B,
        AirspaceClass::C,
        AirspaceClass::Restricted,
        AirspaceClass::Military,
    ]));

    // Switching to Detail::Two clears stored rings.
    assert!(!layer.follow(Some(d2), &db, true));
    assert!(layer.is_empty());
}

#[test]
fn handles_missing_faults_and_truncation() {
    let classes: &[(u32, AirspaceClass)] = &[(1, AirspaceClass::B)];
    let mut layer = Airspaces::NONE;
    let v = view(1, CENTRE, MapRange::NM_10, Detail::All);

    // Missing / NotCovered are not faults.
    let missing = FakeDb {
        error: Some(NavDbError::Missing),
        ..FakeDb::ok(classes)
    };
    assert!(layer.follow(Some(v), &missing, true));
    assert!(!layer.has_failed());
    assert!(layer.is_empty());

    // Read error sets has_failed and retries after AGAIN.
    let failing = FakeDb {
        error: Some(NavDbError::Unreadable),
        ..FakeDb::ok(classes)
    };
    let v2 = view(2, CENTRE, MapRange::FIRST, Detail::All);
    assert!(layer.follow(Some(v2), &failing, true));
    assert!(layer.has_failed());
    assert!(layer.is_empty());
    let soon = view(3, CENTRE, MapRange::FIRST, Detail::All);
    assert!(!layer.follow(Some(soon), &failing, true));
    let later = View {
        now: v2.now.after(Duration::from_secs(11)),
        ..v2
    };
    assert!(layer.follow(Some(later), &FakeDb::ok(classes), true));
    assert!(!layer.has_failed());
    assert!(!layer.is_empty());

    // Filling past POINTS sets is_cut without panicking.
    let mut full = Airspaces::NONE;
    let big_ring = [Spot::of(CENTRE); 300];
    let want = (POINTS / big_ring.len()).saturating_add(1);
    for _ in 0..want {
        let _ = full.push_ring(AirspaceClass::B, big_ring.iter().copied());
    }
    assert!(full.is_cut());
}

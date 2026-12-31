// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Integration checks against a locally installed AIRAC 2613 navdata folder.
//! Skips cleanly when `~/Library/Application Support/Simulate/navdata` is absent.

use std::ops::ControlFlow;
use std::path::PathBuf;

use avionics_base::earth::LatLon;
use avionics_base::legs::{About, End, Path};
use avionics_base::navdata::{
    ApproachGuidance, Holds, NavDb, PointKind, ProcedureKind, ProcedureLeg,
};
use avionics_base::readings::{Message, Readings, UnitKind, Utc};
use avionics_base::step::{Events, HandedOver};
use avionics_base::time::Time;
use sim1000_avionics::deck::{Deck, Hand};
use sim1000_avionics::softkeys::Display;
use sim1000_avionics::system_page::{DatabaseLine, Page};
use sim1000_avionics::unit::Act;
use tracing::info;

use super::{Database, Folders};

/// Mid-cycle timestamp inside AIRAC 2613 (`2026-12-30T12:00:00Z`).
const IN_CYCLE_UTC_S: i64 = 1_798_632_000;
/// Timestamp just after AIRAC 2613 expires (`2027-01-22T00:00:00Z`) while DOF stays valid.
const AFTER_AIRAC_UTC_S: i64 = 1_800_576_000;

fn navdata_dir() -> Option<PathBuf> {
    let home = std::env::var_os("HOME")?;
    let dir = PathBuf::from(home).join("Library/Application Support/Simulate/navdata");
    dir.join("FAACIFP18").is_file().then_some(dir)
}

fn open_airac(dir: PathBuf) -> Database {
    let folders = Folders {
        named: Some(dir),
        ..Folders::default()
    };
    Database::in_folders_blocking(&folders, IN_CYCLE_UTC_S)
}

#[derive(Default)]
struct ProcStats {
    sids: usize,
    stars: usize,
    approaches: usize,
    ils_loc: usize,
    rnav_lpv: usize,
    with_final_station: usize,
    with_path_point: usize,
    rf_legs: usize,
    rf_max_err_nm: f64,
    hold_legs: usize,
    vd_legs: usize,
    vtf_loaded: usize,
    vtf_empty: usize,
    failed_loads: usize,
}

fn check_rf_radius(
    prev_fix: Option<LatLon>,
    end_fix: Option<LatLon>,
    centre: LatLon,
    max_err: &mut f64,
) {
    if let (Some(a), Some(b)) = (prev_fix, end_fix) {
        let err = (centre.distance_nm(a) - centre.distance_nm(b)).abs();
        if err > *max_err {
            *max_err = err;
        }
    }
}

fn count_legs(legs: &[ProcedureLeg], stats: &mut ProcStats) {
    let mut prev_fix = None;
    for item in legs {
        let end_fix = item.leg.fix().map(|fix| fix.at);
        match item.leg.path() {
            Path::Arc {
                about: About::Point,
                centre,
                ..
            } => {
                stats.rf_legs = stats.rf_legs.wrapping_add(1);
                check_rf_radius(prev_fix, end_fix, *centre, &mut stats.rf_max_err_nm);
            }
            Path::Hold { .. } => stats.hold_legs = stats.hold_legs.wrapping_add(1),
            Path::Heading { .. } if matches!(item.leg.end(), End::Distance { .. }) => {
                stats.vd_legs = stats.vd_legs.wrapping_add(1);
            }
            _ => {}
        }
        prev_fix = end_fix.or(prev_fix);
    }
}

fn inspect_approach(
    db: &dyn NavDb,
    ident: &str,
    key: &str,
    title: &str,
    guidance: ApproachGuidance,
    stats: &mut ProcStats,
) {
    stats.approaches = stats.approaches.wrapping_add(1);
    if matches!(
        guidance,
        ApproachGuidance::Ils | ApproachGuidance::Localizer
    ) {
        stats.ils_loc = stats.ils_loc.wrapping_add(1);
    }
    if matches!(guidance, ApproachGuidance::Lpv) {
        stats.rnav_lpv = stats.rnav_lpv.wrapping_add(1);
    }
    if let Ok(Some(station)) = db.final_station(ident, key) {
        if let Some(khz) = station.khz {
            assert!(
                (108_000..=118_000).contains(&khz),
                "{ident} {key} bad station freq {khz}"
            );
        }
        stats.with_final_station = stats.with_final_station.wrapping_add(1);
    }
    if let Ok(Some(pp)) = db.path_point(ident, key) {
        if let Some(angle) = pp.angle_deg {
            assert!(
                (2.0..=5.0).contains(&angle),
                "{ident} {key} unexpected glidepath angle {angle}"
            );
        }
        assert!(pp.half_width_ft > 0.0);
        stats.with_path_point = stats.with_path_point.wrapping_add(1);
    }
    let mut vtf_legs = Vec::new();
    match db.procedure(ident, key, None, &mut |leg| vtf_legs.push(leg.clone())) {
        Ok(true) if !vtf_legs.is_empty() => {
            stats.vtf_loaded = stats.vtf_loaded.wrapping_add(1);
        }
        Ok(_) => {
            stats.vtf_empty = stats.vtf_empty.wrapping_add(1);
        }
        Err(err) => {
            info!(ident, key, title, ?err, "vtf load failed");
            stats.failed_loads = stats.failed_loads.wrapping_add(1);
        }
    }
}

fn inspect_airport(db: &dyn NavDb, ident: &str) -> ProcStats {
    let mut stats = ProcStats::default();
    let mut heads = Vec::new();
    let listed = db.procedures(ident, 512, &mut |head| {
        heads.push((
            head.key.to_owned(),
            head.title.to_owned(),
            head.kind,
            head.guidance,
            head.transitions
                .iter()
                .map(|t| (*t).to_owned())
                .collect::<Vec<_>>(),
        ));
        ControlFlow::Continue(())
    });
    assert!(listed.is_ok(), "{ident} procedures listing failed");
    for (key, title, kind, guidance, transitions) in heads {
        match kind {
            ProcedureKind::Departure => stats.sids = stats.sids.wrapping_add(1),
            ProcedureKind::Arrival => stats.stars = stats.stars.wrapping_add(1),
            ProcedureKind::Approach => {
                inspect_approach(db, ident, &key, &title, guidance, &mut stats);
            }
        }
        let mut load = |tr: Option<&str>| {
            let mut legs = Vec::new();
            match db.procedure(ident, &key, tr, &mut |leg| legs.push(leg.clone())) {
                Ok(true) => count_legs(&legs, &mut stats),
                Ok(false) => {}
                Err(err) => {
                    info!(ident, key, title, ?tr, ?err, "procedure load failed");
                    stats.failed_loads = stats.failed_loads.wrapping_add(1);
                }
            }
        };
        if transitions.is_empty() {
            load(None);
        } else {
            for tr in &transitions {
                load(Some(tr));
            }
        }
    }
    stats
}

fn step_aux_system_status(db: &Database, utc_s: i64) -> Vec<DatabaseLine> {
    let mut deck = Deck::default();
    let events = Events::default();
    let mut now = Time::from_micros(0);
    let mut send = |act: Act| {
        let utc = [Message::measured(
            now,
            UnitKind::SatelliteReceiver,
            1,
            Utc::of(utc_s as f64),
        )];
        let readings = Readings {
            utc: &utc,
            ..Readings::default()
        };
        let hand = Hand {
            on: Display::MultiFunction,
            act,
        };
        let handed = HandedOver::new(events.last(), &readings);
        deck.step(now, handed, &[hand], db.get()).unwrap();
        now = Time::from_micros(now.micros() + 20_000);
    };
    // Open AUX page group (3) -> System Status (page 5: SmallFms(4)).
    send(Act::LargeFms(3));
    send(Act::SmallFms(4));
    let mfd = deck.multi_function_display().unwrap();
    let shown = mfd.unit.shown();
    assert_eq!(shown.title, "System Status", "expected AUX System Status");
    let Some(Page::System(page)) = &shown.system else {
        panic!("expected System Status page state");
    };
    page.databases.iter().flatten().copied().collect()
}

fn check_editions_and_aux_page(db: &Database) {
    let mut editions = Vec::new();
    db.get()
        .editions(&mut |ed| {
            editions.push((
                ed.holds,
                ed.coverage.to_owned(),
                ed.cycle.to_owned(),
                ed.effective.to_owned(),
                ed.expires.to_owned(),
            ));
            ControlFlow::Continue(())
        })
        .unwrap();
    info!(count = editions.len(), "airac editions");
    for (holds, cov, cyc, eff, exp) in &editions {
        info!(?holds, cov, cyc, eff, exp, "edition");
    }
    let nav_count = editions
        .iter()
        .filter(|(h, ..)| *h == Holds::Navigation)
        .count();
    let obs = editions
        .iter()
        .find(|(h, ..)| *h == Holds::Obstacles)
        .expect("Obstacles edition");
    assert_eq!(nav_count, 5, "expected 5 Navigation sub-editions in 2613");
    assert!(!obs.3.is_empty());

    let in_cycle = step_aux_system_status(db, IN_CYCLE_UTC_S);
    info!(rows = in_cycle.len(), "aux system status in cycle");
    for line in &in_cycle {
        match line {
            DatabaseLine::Head(name) => info!(name, "db head"),
            DatabaseLine::Says(label, val) => {
                info!(label, words = ?val.words, is_out = val.is_out, "db row");
            }
        }
    }
    let heads: Vec<&str> = in_cycle
        .iter()
        .filter_map(|l| match l {
            DatabaseLine::Head(name) => Some(*name),
            DatabaseLine::Says(..) => None,
        })
        .collect();
    assert_eq!(
        heads,
        vec!["Navigation - INTERNAL", "Obstacle - INTERNAL"],
        "expected aggregated Navigation + Obstacle headers"
    );
    assert_eq!(in_cycle.len(), 10, "expected 2 aggregated 5-line entries");
    assert!(in_cycle.iter().any(|l| matches!(
        l,
        DatabaseLine::Says("Cycle", s) if s.words.as_deref() == Some("2613") && !s.is_out
    )));
    assert!(in_cycle.iter().any(|l| matches!(
        l,
        DatabaseLine::Says("Expires", s) if s.words.as_deref() == Some("21-JAN-2027") && !s.is_out
    )));

    let expired = step_aux_system_status(db, AFTER_AIRAC_UTC_S);
    assert!(expired.iter().any(|l| matches!(
        l,
        DatabaseLine::Says("Expires", s) if s.words.as_deref() == Some("21-JAN-2027") && s.is_out
    )));
}

fn check_airspaces_and_obstacles(db: &dyn NavDb) {
    for (name, pos) in [
        ("KHAF_SPAWN", LatLon::new(37.45, -122.6)),
        ("KSFO", LatLon::new(37.619, -122.375)),
        ("KILG", LatLon::new(39.679, -75.607)),
    ] {
        let mut airspaces = 0_usize;
        let mut outlines = 0_usize;
        let mut first_id = None;
        db.airspaces(pos, 15.0, 64, &mut |a| {
            if first_id.is_none() {
                first_id = Some(a.id);
            }
            airspaces = airspaces.wrapping_add(1);
            ControlFlow::Continue(())
        })
        .unwrap();
        if let Some(id) = first_id {
            db.airspace_outline(id, 0.25, &mut |ring| {
                if ring.len() >= 3 {
                    outlines = outlines.wrapping_add(1);
                }
                ControlFlow::Continue(())
            })
            .unwrap();
        }
        let mut obstacles = 0_usize;
        db.obstacles(pos, 10.0, 64, &mut |_| {
            obstacles = obstacles.wrapping_add(1);
            ControlFlow::Continue(())
        })
        .unwrap();
        let mut airports_near = 0_usize;
        db.nearest(PointKind::Airport, pos, 10, &mut |_| {
            airports_near = airports_near.wrapping_add(1);
            ControlFlow::Continue(())
        })
        .unwrap();
        info!(
            name,
            airports_near,
            airspaces_15nm = airspaces,
            first_outlines = outlines,
            obstacles_10nm = obstacles,
            "area check"
        );
        assert!(airports_near > 0);
        assert!(airspaces > 0, "{name} should have nearby airspaces");
        assert!(
            outlines > 0,
            "{name} first airspace should have outline rings"
        );
        assert!(obstacles > 0, "{name} should have nearby obstacles");
    }
}

#[test]
fn real_airac_2613_navdata_and_procedures() {
    let Some(dir) = navdata_dir() else {
        info!("skipping AIRAC 2613 test: navdata directory not present");
        return;
    };
    let db = open_airac(dir);
    let mut is_2613 = false;
    db.get()
        .editions(&mut |ed| {
            if ed.holds == Holds::Navigation && ed.cycle == "2613" {
                is_2613 = true;
                return ControlFlow::Break(());
            }
            ControlFlow::Continue(())
        })
        .unwrap();
    if !is_2613 {
        info!("skipping AIRAC 2613 test: installed cycle is not 2613");
        return;
    }
    check_editions_and_aux_page(&db);

    for ident in ["KSFO", "KOAK", "KSJC", "KHAF", "KILG", "KDOV"] {
        let mut found_at = None;
        let mut rwy_count = 0_usize;
        let ok = db.get().airport(ident, &mut |ap| {
            found_at = Some(ap.point.at);
            rwy_count = ap.runways.len();
        });
        assert_eq!(ok, Ok(true), "airport {ident} missing");
        let stats = inspect_airport(db.get(), ident);
        info!(
            ident,
            ?found_at,
            rwy_count,
            sids = stats.sids,
            stars = stats.stars,
            approaches = stats.approaches,
            ils_loc = stats.ils_loc,
            rnav_lpv = stats.rnav_lpv,
            with_final_station = stats.with_final_station,
            with_path_point = stats.with_path_point,
            vtf_loaded = stats.vtf_loaded,
            vtf_empty = stats.vtf_empty,
            rf_legs = stats.rf_legs,
            rf_max_err_nm = stats.rf_max_err_nm,
            hold_legs = stats.hold_legs,
            vd_legs = stats.vd_legs,
            failed_loads = stats.failed_loads,
            "airport stats"
        );
        assert!(
            stats.rf_max_err_nm < 0.1,
            "{ident} RF arc radius mismatch {:.4} nm",
            stats.rf_max_err_nm
        );
        assert_eq!(stats.failed_loads, 0, "{ident} had failed procedure loads");
        if ident == "KDOV" {
            assert_eq!(stats.approaches, 0, "KDOV has 0 civil IAPs in FAACIFP18");
        }
    }

    check_airspaces_and_obstacles(db.get());
}

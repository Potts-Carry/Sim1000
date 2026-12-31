// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! End-to-end `Deck` verification against local AIRAC 2613 navdata covering user-defined holds
//! (`Hold At Waypoint`, `Hold At Present Position`, `Direct To -> Hold?`), `ANN-181` EFC expiry,
//! `SUSP` exit, and manual `Activate Missed Approach`. Skips cleanly when cycle 2613 is absent.

use std::ops::ControlFlow;
use std::path::PathBuf;

use avionics_base::earth::LatLon;
use avionics_base::navdata::{Holds, NavDb};
use avionics_base::readings::{
    AirData, Attitude, Degrees, Heading, Message, Position, Range, Reading, Readings, Track,
    UnitKind, Utc, Variation,
};
use avionics_base::step::{Events, HandedOver};
use avionics_base::time::Time;
use sim1000_avionics::deck::{Deck, Hand, Lent};
use sim1000_avionics::direct_to::Cursor as DirectCursor;
use sim1000_avionics::flight_display::Window;
use sim1000_avionics::hold_window::{HoldCursor, HoldWindow};
use sim1000_avionics::key_window::KeyWindow;
use sim1000_avionics::map::{Layers, Stands};
use sim1000_avionics::plan_work::PlanWindow;
use sim1000_avionics::softkeys::Display;
use sim1000_avionics::unit::Act;
use tracing::info;

use super::{Database, Folders};

mod missed;

/// `2026-12-30T12:00:00Z` (inside AIRAC 2613, UTC time-of-day = `12:00`).
const BASE_UTC_S: i64 = 1_798_632_000;
const HOLD_AT_WAYPOINT: &str = "Hold At Waypoint";
const HOLD_AT_PPOS: &str = "Hold At Present Position";
const ACTIVATE_MISSED: &str = "Activate Missed Approach";

pub(super) fn open_2613() -> Option<Database> {
    let home = std::env::var_os("HOME")?;
    let dir = PathBuf::from(home).join("Library/Application Support/Simulate/navdata");
    if !dir.join("FAACIFP18").is_file() {
        return None;
    }
    let folders = Folders {
        named: Some(dir),
        ..Folders::default()
    };
    let db = Database::in_folders_blocking(&folders, BASE_UTC_S);
    let mut is_2613 = false;
    db.get()
        .editions(&mut |ed| {
            if ed.holds == Holds::Navigation && ed.cycle == "2613" {
                is_2613 = true;
                return ControlFlow::Break(());
            }
            ControlFlow::Continue(())
        })
        .ok()?;
    is_2613.then_some(db)
}

fn measured<Q: Copy + avionics_base::readings::Quantity>(val: f64, lo: f64, hi: f64) -> Reading<Q> {
    Reading::measured(val, Range::new(lo, hi).unwrap())
}

pub(super) struct Rig<'a> {
    pub(super) deck: Deck,
    db: &'a dyn NavDb,
    layers: Layers,
    events: Events,
    now_us: u64,
    utc_s: i64,
    pos: LatLon,
    track_deg: f64,
    alt_ft: f64,
    gs_kt: f64,
}

impl<'a> Rig<'a> {
    pub(super) fn new(db: &'a dyn NavDb, pos: LatLon, track_deg: f64, alt_ft: f64) -> Self {
        let mut rig = Self {
            deck: Deck::default(),
            db,
            layers: Layers::NONE,
            events: Events::default(),
            now_us: 0,
            utc_s: BASE_UTC_S,
            pos,
            track_deg,
            alt_ft,
            gs_kt: 120.0,
        };
        rig.step_on(Display::Flight, &[]);
        rig
    }

    pub(super) fn step_on(&mut self, on: Display, acts: &[Act]) {
        let rounds = if acts.is_empty() { 1 } else { acts.len() };
        for i in 0..rounds {
            let now = Time::from_micros(self.now_us);
            let pos = Position {
                latitude: measured(self.pos.lat_deg, -90.0, 90.0),
                longitude: measured(self.pos.lon_deg, -180.0, 180.0),
                height_above_sea: measured(self.alt_ft, -2_000.0, 60_000.0),
                is_corrected: Reading::told(true),
                is_vouched_for: Reading::told(true),
                ..Position::default()
            };
            let track = Track {
                true_track: measured(self.track_deg, 0.0, 360.0),
                ground_speed: measured(self.gs_kt, 0.0, 900.0),
            };
            let heading = Heading {
                magnetic: measured(self.track_deg, 0.0, 360.0),
                ..Heading::default()
            };
            let attitude = Attitude {
                pitch: measured(0.0, -90.0, 90.0),
                bank: measured(0.0, -180.0, 180.0),
                ..Attitude::default()
            };
            let air = AirData {
                pressure_altitude: measured(self.alt_ft, -2_000.0, 60_000.0),
                airspeed: measured(self.gs_kt, 0.0, 400.0),
                ..AirData::default()
            };
            let variation = Message::measured(
                now,
                UnitKind::SatelliteReceiver,
                1,
                Variation {
                    east: measured::<Degrees>(13.0, -180.0, 180.0),
                },
            );
            let utc = [Message::measured(
                now,
                UnitKind::SatelliteReceiver,
                1,
                Utc::of(self.utc_s as f64),
            )];
            let readings = Readings {
                position: &[Message::measured(now, UnitKind::SatelliteReceiver, 1, pos)],
                track: &[Message::measured(
                    now,
                    UnitKind::SatelliteReceiver,
                    1,
                    track,
                )],
                heading: &[Message::measured(now, UnitKind::Attitude, 1, heading)],
                attitude: &[Message::measured(now, UnitKind::Attitude, 1, attitude)],
                air: &[Message::measured(now, UnitKind::AirData, 1, air)],
                variation: Some(variation),
                utc: &utc,
                ..Readings::NONE
            };
            let hand = acts.get(i).copied().map(|act| Hand { on, act });
            let handed = HandedOver::new(self.events.last(), &readings);
            let lent = Lent {
                layers: Some(&mut self.layers),
                ..Lent::default()
            };
            self.deck
                .step_with(now, handed, hand.as_slice(), self.db, lent)
                .unwrap();
            self.now_us = self.now_us.wrapping_add(100_000);
        }
    }

    pub(super) fn step_s(&mut self, secs: usize) {
        for _ in 0..secs {
            self.pos = self.pos.moved(self.track_deg, self.gs_kt / 3600.0);
            self.utc_s = self.utc_s.wrapping_add(1);
            for _ in 0..5 {
                self.step_on(Display::Flight, &[]);
            }
        }
    }

    fn pfd_hold(&self) -> Option<HoldWindow> {
        match self.deck.flight_display()?.unit.shown().window {
            Some(Window::Hold(win)) => Some(win),
            _ => None,
        }
    }

    fn mfd_hold(&self) -> Option<HoldWindow> {
        match self.deck.multi_function_display()?.unit.shown().key {
            Some(KeyWindow::Hold(win)) => Some(win),
            _ => None,
        }
    }

    fn current_search_letter(&self, on: Display, idx: usize) -> Option<u8> {
        let search = match on {
            Display::Flight => match self.deck.flight_display()?.unit.shown().window {
                Some(Window::Plan(ref list)) => match list.window {
                    Some(PlanWindow::Entry { search, .. }) => search,
                    _ => return None,
                },
                Some(Window::Direct(ref win)) => win.search,
                Some(Window::Loading(ref win)) => win.search,
                _ => return None,
            },
            Display::MultiFunction => match self.deck.multi_function_display()?.unit.shown().key {
                Some(KeyWindow::Direct(ref win)) => win.search,
                _ => return None,
            },
        };
        search.ident.letters.get(idx).copied()
    }

    pub(super) fn dial_ident(&mut self, on: Display, ident: &str) {
        self.step_on(on, &[Act::SmallFms(1)]);
        for (idx, ch) in ident.bytes().enumerate() {
            if idx > 0 {
                self.step_on(on, &[Act::LargeFms(1)]);
            }
            for _ in 0..40 {
                if self.current_search_letter(on, idx) == Some(ch) {
                    break;
                }
                self.step_on(on, &[Act::SmallFms(1)]);
            }
            assert_eq!(self.current_search_letter(on, idx), Some(ch));
        }
    }

    fn select_pfd_plan_menu(&mut self, wanted: &str) {
        self.step_on(Display::Flight, &[Act::Menu]);
        for _ in 0..24 {
            let chosen = self
                .deck
                .flight_display()
                .and_then(|d| match d.unit.shown().window {
                    Some(Window::Plan(ref list)) => list.menu?.chosen(),
                    _ => None,
                });
            if chosen == Some(wanted) {
                return;
            }
            self.step_on(Display::Flight, &[Act::LargeFms(1)]);
        }
        panic!("menu item {wanted:?} not found");
    }

    fn susp_key(&self) -> Option<(u8, &'static str, Option<bool>)> {
        let shown = self.deck.flight_display()?.unit.shown();
        (1_u8..)
            .zip(shown.softkeys)
            .filter_map(|(s, k)| Some((s, k?)))
            .find(|(_, k)| k.label == "OBS" || k.label == "SUSP")
            .map(|(s, k)| (s, k.label, k.bar))
    }

    fn open_alerts_has(&mut self, needle: &str) -> bool {
        self.step_on(Display::Flight, &[Act::Softkey(12)]);
        let found = match self.deck.flight_display().unwrap().unit.shown().window {
            Some(Window::Alerts(ref win)) => win
                .messages
                .iter()
                .flatten()
                .any(|line| format!("{line:?}").contains(needle)),
            _ => false,
        };
        self.step_on(Display::Flight, &[Act::Softkey(12)]);
        found
    }

    fn has_active_hold_map_piece(&self) -> bool {
        self.layers
            .route
            .pieces
            .iter()
            .filter(|piece| piece.stands == Stands::Active)
            .count()
            >= 4
    }

    pub(super) fn proc_missed_enabled(&mut self) -> Option<bool> {
        self.step_on(Display::Flight, &[Act::Procedures]);
        match self.deck.flight_display()?.unit.shown().window {
            Some(Window::Procedures(ref win)) => win
                .options
                .options()
                .find(|opt| opt.label == ACTIVATE_MISSED)
                .map(|opt| opt.is_available),
            _ => None,
        }
    }
}

fn airport_pos(db: &dyn NavDb, ident: &str) -> LatLon {
    let mut at = None;
    db.airport(ident, &mut |a| at = Some(a.point.at)).unwrap();
    at.expect("airport exists")
}

fn navaid_pos(db: &dyn NavDb, ident: &str) -> LatLon {
    let mut at = None;
    db.named(ident, LatLon::new(37.6, -122.4), 4, &mut |p| {
        if at.is_none() {
            at = Some(p.at);
        }
        ControlFlow::Continue(())
    })
    .unwrap();
    at.expect("navaid exists")
}

fn run_ppos_hold(db: &dyn NavDb) {
    let mut rig = Rig::new(db, LatLon::new(37.45, -122.6), 90.0, 3_500.0);
    rig.step_on(Display::Flight, &[Act::FlightPlan]);
    rig.select_pfd_plan_menu(HOLD_AT_PPOS);
    rig.step_on(Display::Flight, &[Act::Enter]);
    let win = rig.pfd_hold().expect("PPOS hold window open");
    assert!(win.is_activate && win.ident.as_str() == "PPOS");
    for _ in 0..7 {
        rig.step_on(Display::Flight, &[Act::Enter]);
    }
    assert!(rig.pfd_hold().is_none(), "PPOS hold activated");
    assert!(rig.has_active_hold_map_piece(), "PPOS hold drawn on map");
    let (slot, label, bar) = rig.susp_key().expect("SUSP softkey present");
    assert_eq!((label, bar), ("SUSP", Some(true)));
    rig.step_on(Display::Flight, &[Act::Softkey(slot)]);
}

fn enter_plan(rig: &mut Rig<'_>, idents: &[&str]) {
    rig.step_on(Display::Flight, &[Act::FlightPlan, Act::PushFms]);
    for wp in idents {
        rig.dial_ident(Display::Flight, wp);
        rig.step_on(Display::Flight, &[Act::Enter]);
        let is_dup = matches!(
            rig.deck
                .flight_display()
                .and_then(|d| match d.unit.shown().window {
                    Some(Window::Plan(ref list)) => list.window,
                    _ => None,
                }),
            Some(PlanWindow::Duplicates { .. })
        );
        if is_dup {
            rig.step_on(Display::Flight, &[Act::Enter]);
        }
        rig.step_on(Display::Flight, &[Act::LargeFms(1)]);
    }
}

fn run_waypoint_hold_efc_and_direct_to(db: &dyn NavDb) {
    let khaf = airport_pos(db, "KHAF");
    let sfo = navaid_pos(db, "SFO");
    let start = khaf.moved(sfo.course_deg(khaf), 2.0);
    let mut rig = Rig::new(db, start, khaf.course_deg(sfo), 3_500.0);
    enter_plan(&mut rig, &["KHAF", "SFO", "KOAK"]);
    rig.step_on(Display::Flight, &[Act::LargeFms(-60), Act::LargeFms(2)]);
    rig.select_pfd_plan_menu(HOLD_AT_WAYPOINT);
    rig.step_on(Display::Flight, &[Act::Enter]);
    let win = rig.pfd_hold().expect("SFO Hold at window open");
    assert!(!win.is_activate && win.ident.as_str() == "SFO");
    assert_eq!(win.cursor, HoldCursor::Course);
    for _ in 0..5 {
        rig.step_on(Display::Flight, &[Act::Enter]);
    }
    assert_eq!(rig.pfd_hold().unwrap().cursor, HoldCursor::Efc);
    rig.step_on(Display::Flight, &[Act::SmallFms(1)]);
    for _ in 0..2 {
        rig.step_on(Display::Flight, &[Act::Enter]);
    }
    assert!(rig.pfd_hold().is_none(), "SFO hold loaded");

    rig.step_on(Display::Flight, &[Act::FlightPlan]);
    let fly_secs = ((rig.pos.distance_nm(sfo) / (rig.gs_kt / 3600.0)) as usize).saturating_add(30);
    rig.step_s(fly_secs);
    assert!(rig.has_active_hold_map_piece(), "active hold on map at SFO");
    assert!(rig.open_alerts_has("HoldExpired") || rig.open_alerts_has("HOLD EXPIRED"));
    let (slot, label, bar) = rig.susp_key().expect("SUSP softkey while holding");
    assert_eq!((label, bar), ("SUSP", Some(true)));
    rig.step_on(Display::Flight, &[Act::Softkey(slot)]);
    assert_eq!(rig.susp_key().map(|(_, _, b)| b), Some(Some(false)));
    run_direct_to_holds(&mut rig);
}

fn run_direct_to_holds(rig: &mut Rig<'_>) {
    rig.step_on(Display::Flight, &[Act::DirectTo]);
    rig.dial_ident(Display::Flight, "SFO");
    rig.step_on(Display::Flight, &[Act::Enter]);
    let has_over = matches!(
        rig.deck.flight_display().and_then(|d| d.unit.shown().window),
        Some(Window::Direct(ref w)) if w.over.is_some()
    );
    if has_over {
        rig.step_on(Display::Flight, &[Act::Enter]);
    }
    for _ in 0..8 {
        let on_hold = matches!(
            rig.deck.flight_display().and_then(|d| d.unit.shown().window),
            Some(Window::Direct(ref w)) if w.cursor == DirectCursor::Hold
        );
        if on_hold {
            break;
        }
        rig.step_on(Display::Flight, &[Act::LargeFms(1)]);
    }
    rig.step_on(Display::Flight, &[Act::Enter]);
    let pfd_h = rig.pfd_hold().expect("PFD Direct To Hold? for SFO");
    assert!(pfd_h.is_activate && pfd_h.ident.as_str() == "SFO");
    for _ in 0..7 {
        rig.step_on(Display::Flight, &[Act::Enter]);
    }
    assert!(rig.pfd_hold().is_none(), "SFO Direct-To hold armed");

    rig.step_on(Display::MultiFunction, &[Act::DirectTo]);
    rig.dial_ident(Display::MultiFunction, "OSI");
    rig.step_on(
        Display::MultiFunction,
        &[Act::Enter, Act::LargeFms(1), Act::Enter],
    );
    let mfd = rig.mfd_hold().expect("MFD Direct To Hold? for OSI");
    assert!(mfd.is_activate && mfd.ident.as_str() == "OSI");
    for _ in 0..7 {
        rig.step_on(Display::MultiFunction, &[Act::Enter]);
    }
    assert!(rig.mfd_hold().is_none(), "OSI Direct-To hold armed");
    assert_eq!(rig.proc_missed_enabled(), Some(false));
}

#[test]
fn real_airac_2613_holds_efc_susp_and_direct_to() {
    let Some(db) = open_2613() else {
        info!("skipping AIRAC 2613 E2E: cycle 2613 not installed");
        return;
    };
    run_ppos_hold(db.get());
    run_waypoint_hold_efc_and_direct_to(db.get());
}

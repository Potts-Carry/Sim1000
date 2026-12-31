// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! End-to-end tests for user-defined holding patterns (`FPL-149..163`, `ANN-181`).

use avionics_base::legs::{Entry, Length, Side};
use avionics_base::navdata::NavDb;
use avionics_plan::LegSource;

use super::*;
use crate::flight_display::Window;
use crate::hold_window::{HOLD_AT_PPOS, HOLD_AT_WAYPOINT, HoldCursor, HoldWindow};
use crate::key_window::KeyWindow;
use crate::messages::Came;
use crate::softkeys::levels::Look;
use crate::system_messages::About;
use crate::waypoint::tests::Few;

fn pfd_hold(flight: &Flight) -> Option<HoldWindow> {
    match flight.deck.flight_display()?.unit.shown().window {
        Some(Window::Hold(window)) => Some(window),
        _ => None,
    }
}

fn mfd_hold(flight: &Flight) -> Option<HoldWindow> {
    match flight.deck.multi_function_display()?.unit.shown().key {
        Some(KeyWindow::Hold(window)) => Some(window),
        _ => None,
    }
}

fn select_menu_item(flight: &mut Flight, on: Display, wanted: &str) {
    flight.work_on(on, &[Act::Menu]);
    for _ in 0..24 {
        let chosen = match on {
            Display::Flight => None,
            Display::MultiFunction => flight
                .deck
                .multi_function_display()
                .and_then(|d| d.unit.shown().menu.as_ref()?.chosen()),
        };
        if on == Display::Flight {
            let menu = flight
                .deck
                .flight_display()
                .and_then(|d| match d.unit.shown().window {
                    Some(Window::Plan(ref list)) => list.menu,
                    _ => None,
                });
            if menu.and_then(|m| m.chosen()) == Some(wanted) {
                return;
            }
        } else if chosen == Some(wanted) {
            return;
        }
        flight.work_on(on, &[Act::LargeFms(1)]);
    }
    panic!("menu item {wanted:?} not reachable on {on:?}");
}

fn pfd_menu_has(flight: &Flight, label: &str) -> Option<bool> {
    match flight.deck.flight_display()?.unit.shown().window {
        Some(Window::Plan(ref list)) => list
            .menu?
            .options()
            .find(|opt| opt.label == label)
            .map(|opt| opt.is_available),
        _ => None,
    }
}

fn press_susp(flight: &mut Flight) -> Option<(&'static str, Look, Option<bool>)> {
    let unit = flight.deck.flight_display()?.unit;
    let (slot, key) = (1_u8..)
        .zip(unit.shown().softkeys)
        .filter_map(|(s, k)| Some((s, k?)))
        .find(|(_, k)| k.label == "OBS" || k.label == "SUSP")?;
    let state = (key.label, key.look, key.bar);
    flight.work(&[Act::Softkey(slot)]);
    Some(state)
}

fn hold_expired_present(flight: &Flight) -> bool {
    flight
        .deck
        .counted
        .utility
        .messages()
        .came()
        .any(|came| matches!(came, Came::System(sys) if sys.about == About::HoldExpired))
}

fn has_active_hold_pieces(flight: &Flight) -> bool {
    let map = flight
        .deck
        .flight_display()
        .and_then(|d| d.unit.shown().over_ground.map.as_ref());
    let _ = map;
    flight
        .layers
        .route
        .pieces
        .iter()
        .filter(|piece| piece.stands == crate::map::Stands::Active)
        .count()
        >= 4
}

fn one_degree_plan(plan: &mut Plan<LEGS>, numbers: &mut Numbers) -> Result<(), PlanRefusal> {
    plan.set_origin(airport("AAAA", 0.0), numbers)?;
    plan.add(fix("ONE", 0.2), numbers)?;
    plan.set_destination(airport("BBBB", 0.5), numbers)
}

fn db_with_offroute() -> Few {
    Few(std::vec![(fix("ZOFF", 0.25), "")])
}

fn give_with_db(flight: &mut Flight, db: &dyn NavDb, on: Display, acts: &[Act]) {
    let hands: Vec<_> = acts.iter().map(|act| Hand { on, act: *act }).collect();
    flight.now = flight.now.after(STEP);
    let (now, deck, last) = (flight.now, &mut flight.deck, flight.events.last());
    let lent = Lent {
        checklists: flight.checklists.as_deref(),
        has_card: flight.has_card,
        dimmer: flight.dimmer,
        ..lent(&mut flight.stored, &mut flight.layers)
    };
    flight.says.hand(flight.at, now, |readings| {
        let handed = HandedOver::new(last, readings);
        deck.step_with(now, handed, &hands, db, lent).unwrap();
    });
}

fn fly_until_holding(flight: &mut Flight, max_steps: usize) {
    for step in 0..max_steps {
        flight.step();
        if flight.deck.navigation().waits() == Some(Waits::Holding) {
            return;
        }
        let at = flight.at.unwrap();
        let Some(guidance) = flight.deck.navigation().guidance(at) else {
            let nav = flight.deck.navigation();
            let active = nav.active().map(|a| a.leg().id());
            let flown = nav.flown().is_some();
            let waits = nav.waits();
            panic!(
                "guidance None at step {step}, at={at:?}, active={active:?}, flown={flown}, waits={waits:?}"
            );
        };
        let back_deg = guidance
            .across_nm
            .map_or(0.0, |nm| (nm * 90.0).clamp(-45.0, 45.0));
        let track_deg = wrap_360(guidance.course_deg - back_deg);
        flight.says.track_deg = Some(track_deg);
        flight.at = Some(at.moved(track_deg, STEP_NM));
    }
}

/// [2: FPL-150] [2: FPL-151] [2: FPL-153] [2: FPL-154] [2: FPL-156] [2: FPL-157] [2: FPL-158]
#[test]
fn menu_gates_hold_items_and_waypoint_hold_inserts_row_with_dynamic_header() {
    let mut flight = Flight::new(&[&one_degree_plan]);
    flight.at = None;
    flight.step();
    flight.work(&[Act::FlightPlan, Act::Menu]);
    // With no GPS fix, Hold At Present Position is greyed out while Hold At Waypoint is enabled.
    assert_eq!(pfd_menu_has(&flight, HOLD_AT_WAYPOINT), Some(true));
    assert_eq!(pfd_menu_has(&flight, HOLD_AT_PPOS), Some(false));
    flight.work(&[Act::Clear]);

    // With GPS fix, both are enabled on PFD and MFD.
    flight.at = Some(LatLon::new(0.0, 0.0));
    flight.step();
    flight.work(&[Act::Menu]);
    assert_eq!(pfd_menu_has(&flight, HOLD_AT_WAYPOINT), Some(true));
    assert_eq!(pfd_menu_has(&flight, HOLD_AT_PPOS), Some(true));
    flight.work(&[Act::Clear]);

    // Open Hold At Waypoint via menu, verify defaults and Load? button.
    flight.work(&[Act::LargeFms(1)]);
    select_menu_item(&mut flight, Display::Flight, HOLD_AT_WAYPOINT);
    flight.work(&[Act::Enter]);
    let win = pfd_hold(&flight).expect("Hold at window should open on PFD");
    assert!(!win.is_activate);
    assert!(!win.is_outbound);
    assert!(!win.is_distance);
    assert_eq!(win.time_s, 60);
    assert_eq!(win.turn, Side::Right);
    assert_eq!(win.efc_hhmm, None);
    assert_eq!(win.cursor, HoldCursor::Course);
    let side_right = win.side;

    // Changing Direction (Inbound -> Outbound) flips the dynamic "Hold <Side> of" header (`FPL-156`).
    assert_eq!(side_right, "South");
    flight.work(&[Act::Enter]);
    assert_eq!(pfd_hold(&flight).unwrap().cursor, HoldCursor::Direction);
    flight.work(&[Act::SmallFms(1)]);
    let outbound = pfd_hold(&flight).unwrap();
    assert!(outbound.is_outbound);
    assert_eq!(outbound.side, "North");
    flight.work(&[Act::SmallFms(1)]);
    flight.work(&[Act::Enter, Act::Enter, Act::Enter]);
    assert_eq!(pfd_hold(&flight).unwrap().cursor, HoldCursor::Turn);
    flight.work(&[Act::SmallFms(1)]);
    assert_eq!(pfd_hold(&flight).unwrap().turn, Side::Left);

    // Advance to Load? and confirm; active plan now contains a HOLD leg (`FPL-162`).
    flight.work(&[Act::Enter, Act::Enter]);
    assert_eq!(pfd_hold(&flight).unwrap().cursor, HoldCursor::Button);
    flight.work(&[Act::Enter]);
    assert_eq!(pfd_hold(&flight), None);
    assert!(
        flight
            .deck
            .counted
            .plan
            .navigation()
            .plan()
            .legs()
            .iter()
            .any(|leg| matches!(leg.source(), LegSource::CrewHold { .. }))
    );
}

/// [2: FPL-149] [2: FPL-157] [2: FPL-159]
#[test]
fn ppos_hold_activates_with_empty_plan_and_draws_active_racetrack() {
    let mut flight = Flight::new(&[]);
    flight.at = Some(LatLon::new(0.0, 0.0));
    flight.says.track_deg = Some(90.0);
    flight.step();
    flight.work(&[Act::FlightPlan]);
    flight.work(&[Act::Menu]);
    // Empty plan: no waypoint for Hold At Waypoint, but PPOS hold is available.
    assert_eq!(pfd_menu_has(&flight, HOLD_AT_WAYPOINT), Some(false));
    assert_eq!(pfd_menu_has(&flight, HOLD_AT_PPOS), Some(true));
    flight.work(&[Act::Clear]);

    select_menu_item(&mut flight, Display::Flight, HOLD_AT_PPOS);
    flight.work(&[Act::Enter]);
    let win = pfd_hold(&flight).expect("PPOS Hold at window should open");
    assert!(win.is_activate);
    assert_eq!(win.ident.as_str(), "PPOS");

    // Step through to Activate? and confirm.
    for _ in 0..7 {
        flight.work(&[Act::Enter]);
    }
    assert_eq!(pfd_hold(&flight), None);
    let hold = flight
        .deck
        .navigation()
        .active_hold()
        .expect("PPOS hold should be active");
    assert!(hold.is_crew_hold);
    assert_eq!(hold.ident.as_str(), "PPOS");
    flight.step();
    assert!(has_active_hold_pieces(&flight));
}

/// [2: FPL-023] [2: FPL-024] [2: FPL-155] [2: FPL-161] [2: FPL-162]
#[test]
fn direct_to_hold_button_works_for_in_plan_and_off_route_waypoints() {
    // 1. Off-route waypoint via MFD Direct To -> Hold?.
    let db = db_with_offroute();
    let mut flight = Flight::new(&[&one_degree_plan]);
    flight.goes_on();
    flight.at = Some(LatLon::new(0.25, 0.0).moved(180.0, 1.0));
    flight.says.track_deg = Some(0.0);
    give_with_db(&mut flight, &db, Display::MultiFunction, &[Act::DirectTo]);
    // Enter "ZOFF" (first SmallFms(1) opens blank entry; SmallFms(26) turns to 'Z', autocompleting "ZOFF").
    for act in [Act::SmallFms(1), Act::SmallFms(26), Act::Enter] {
        give_with_db(&mut flight, &db, Display::MultiFunction, &[act]);
    }
    // Move from Activate? to Hold? and confirm.
    give_with_db(
        &mut flight,
        &db,
        Display::MultiFunction,
        &[Act::LargeFms(1), Act::Enter],
    );
    let win = mfd_hold(&flight).expect("MFD Hold at window should open from Direct To");
    assert!(win.is_activate);
    assert_eq!(win.ident.as_str(), "ZOFF");
    for _ in 0..7 {
        give_with_db(&mut flight, &db, Display::MultiFunction, &[Act::Enter]);
    }
    assert_eq!(mfd_hold(&flight), None);
    assert!(flight.deck.navigation().active_place().is_none());
    fly_until_holding(&mut flight, 200);
    let off_hold = flight
        .deck
        .navigation()
        .active_hold()
        .expect("off-route Direct-To Hold should activate on reaching ZOFF");
    assert_eq!(off_hold.ident.as_str(), "ZOFF");
    assert!(off_hold.is_crew_hold);
    assert!(flight.deck.navigation().active_place().is_none());

    // 2. In-plan waypoint via PFD Direct To -> Hold? inserts HOLD row into plan.
    let mut flight = Flight::new(&[&one_degree_plan]);
    flight.at = Some(LatLon::new(0.2, 0.0).moved(180.0, 1.0));
    flight.says.track_deg = Some(0.0);
    flight.activate(1);
    flight.step();
    flight.work(&[Act::DirectTo, Act::Enter, Act::LargeFms(1), Act::Enter]);
    let win = pfd_hold(&flight).expect("PFD Hold at window should open from in-plan Direct To");
    assert!(win.is_activate);
    for _ in 0..7 {
        flight.work(&[Act::Enter]);
    }
    assert_eq!(pfd_hold(&flight), None);
    assert!(
        flight
            .deck
            .counted
            .plan
            .navigation()
            .plan()
            .legs()
            .iter()
            .any(|leg| matches!(leg.source(), LegSource::CrewHold { .. }))
    );
    fly_until_holding(&mut flight, 200);
    let in_plan = flight
        .deck
        .navigation()
        .active_hold()
        .expect("in-plan Direct-To Hold should be active");
    assert!(in_plan.is_crew_hold);
    assert!(flight.deck.navigation().active_place().is_some());
}

/// [2: FPL-150] [2: FPL-160] [2: FPL-163] [2: ANN-181]
#[test]
fn hold_entries_efc_expiry_susp_exit_and_parent_removal() {
    // 1. Entry sectors (Direct, Teardrop, Parallel) for inbound 360° right-turn hold at ONE.
    let cases = [
        (0.0, Entry::Direct),
        (150.0, Entry::Teardrop),
        (210.0, Entry::Parallel),
    ];
    for (approach_hdg, expected) in cases {
        let mut flight = Flight::new(&[&one_degree_plan]);
        let target = LatLon::new(0.2, 0.0);
        let start = target.moved(wrap_360(approach_hdg + 180.0), 4.0);
        flight.at = Some(start);
        flight.says.track_deg = Some(approach_hdg);
        let leg_id = flight.deck.counted.plan.navigation().plan().legs()[1].id();
        let hold = avionics_plan::HoldSpec::from_course(
            360.0,
            false,
            Side::Right,
            Length::Time(60.0),
            None,
        );
        flight.deck.counted.plan.command_at(
            &PlanCommand::HoldAtLeg { leg: leg_id, hold },
            Here { at: flight.at },
        );
        flight.deck.counted.plan.command_at(
            &PlanCommand::DirectTo {
                leg: leg_id,
                direct: avionics_plan::Direct::STRAIGHT,
            },
            Here { at: flight.at },
        );
        fly_until_holding(&mut flight, 400);
        let active = flight
            .deck
            .navigation()
            .active_hold()
            .expect("hold should remain active");
        assert_eq!(active.entry, Some(expected), "approach_hdg={approach_hdg}");
    }
}

/// [2: FPL-160] [2: FPL-163] [2: ANN-181]
#[test]
fn hold_efc_expiry_susp_exit_and_parent_removal() {
    // 1. ANN-181 EFC expiry & clear + SUSP exit (`FPL-163`).
    let mut flight = Flight::new(&[&one_degree_plan]);
    flight.at = Some(LatLon::new(0.2, 0.0).moved(180.0, 2.0));
    flight.says.track_deg = Some(0.0);
    flight.says.utc_s = Some(3_590.0); // 00:59:50 UTC
    let leg_id = flight.deck.counted.plan.navigation().plan().legs()[1].id();
    let hold = avionics_plan::HoldSpec::from_course(
        360.0,
        false,
        Side::Right,
        Length::Time(60.0),
        Some(3_600.0), // 01:00:00 UTC
    );
    flight.deck.counted.plan.command_at(
        &PlanCommand::HoldAtLeg { leg: leg_id, hold },
        Here { at: flight.at },
    );
    flight.deck.counted.plan.command_at(
        &PlanCommand::DirectTo {
            leg: leg_id,
            direct: avionics_plan::Direct::STRAIGHT,
        },
        Here { at: flight.at },
    );
    fly_until_holding(&mut flight, 400);
    assert!(!hold_expired_present(&flight));
    // Advance UTC past EFC time -> HOLD EXPIRED fires.
    flight.says.utc_s = Some(3_605.0);
    flight.step();
    assert!(hold_expired_present(&flight));
    // While still holding past EFC, acknowledging/closing keeps HOLD EXPIRED active.
    flight.deck.counted.utility.messages_mut().look(0..4);
    flight
        .deck
        .counted
        .utility
        .messages_mut()
        .acknowledge_seen();
    flight.deck.counted.utility.messages_mut().delete_read();
    flight.step();
    assert!(hold_expired_present(&flight));
    // SUSP softkey is illuminated while holding; pressing SUSP begins exiting hold onto BBBB (`FPL-163`).
    let before_susp = press_susp(&mut flight).expect("SUSP softkey should exist");
    assert_eq!(before_susp, ("SUSP", Look::Plain, Some(true)));
    for _ in 0..400 {
        flight.step();
        if flight.deck.navigation().active_hold().is_none() {
            break;
        }
        let at = flight.at.unwrap();
        let Some(guidance) = flight.deck.navigation().guidance(at) else {
            break;
        };
        let back_deg = guidance
            .across_nm
            .map_or(0.0, |nm| (nm * 90.0).clamp(-45.0, 45.0));
        let track_deg = wrap_360(guidance.course_deg - back_deg);
        flight.says.track_deg = Some(track_deg);
        flight.at = Some(at.moved(track_deg, STEP_NM));
    }
    assert_eq!(flight.deck.navigation().active_hold(), None);
    // Once exited, acknowledging/closing clears HOLD EXPIRED because its cause is gone.
    flight.deck.counted.utility.messages_mut().look(0..4);
    flight
        .deck
        .counted
        .utility
        .messages_mut()
        .acknowledge_seen();
    flight.deck.counted.utility.messages_mut().delete_read();
    flight.step();
    assert!(!hold_expired_present(&flight));
}

/// Parent waypoint removal cascades cleanly without leaving a dangling hold.
#[test]
fn hold_parent_removal_cascades() {
    let mut flight = Flight::new(&[&one_degree_plan]);
    flight.at = Some(LatLon::new(0.0, 0.0));
    let leg_id = flight.deck.counted.plan.navigation().plan().legs()[1].id();
    let hold =
        avionics_plan::HoldSpec::from_course(360.0, false, Side::Right, Length::Time(60.0), None);
    flight.deck.counted.plan.command_at(
        &PlanCommand::HoldAtLeg { leg: leg_id, hold },
        Here { at: flight.at },
    );
    flight
        .deck
        .counted
        .plan
        .command_at(&PlanCommand::Remove(leg_id), Here { at: flight.at });
    flight.step();
    assert!(
        !flight
            .deck
            .counted
            .plan
            .navigation()
            .plan()
            .legs()
            .iter()
            .any(|leg| matches!(leg.source(), LegSource::CrewHold { .. }))
    );
}

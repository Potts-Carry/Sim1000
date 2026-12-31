// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! End-to-end AIRAC 2613 test for manual `Activate Missed Approach` on `KHAF RNAV 12`.

use std::ops::ControlFlow;

use avionics_base::navdata::FixRole;
use sim1000_avionics::flight_display::Window;
use sim1000_avionics::softkeys::Display;
use sim1000_avionics::unit::Act;
use tracing::info;

use super::{ACTIVATE_MISSED, Rig, open_2613};

fn select_proc_item(rig: &mut Rig<'_>, wanted: &str, dir: i8) {
    rig.step_on(Display::Flight, &[Act::Procedures]);
    for _ in 0..8 {
        let chosen = rig
            .deck
            .flight_display()
            .and_then(|d| match d.unit.shown().window {
                Some(Window::Procedures(ref w)) => w.options.chosen(),
                _ => None,
            });
        if chosen == Some(wanted) {
            return;
        }
        rig.step_on(Display::Flight, &[Act::LargeFms(dir)]);
    }
    panic!("procedure menu item {wanted:?} not found");
}

#[test]
fn real_airac_2613_khaf_rnav_12_activate_missed_approach() {
    let Some(db) = open_2613() else {
        info!("skipping AIRAC 2613 missed-approach test: cycle 2613 not installed");
        return;
    };
    let db = db.get();
    let mut r12_key = None;
    db.procedures("KHAF", 32, &mut |h| {
        if h.title.contains("RNAV 12") && r12_key.is_none() {
            r12_key = Some(h.key.to_owned());
        }
        ControlFlow::Continue(())
    })
    .unwrap();
    let r12_key = r12_key.expect("KHAF RNAV 12 exists");
    let mut legs = Vec::new();
    db.procedure("KHAF", &r12_key, None, &mut |l| legs.push(l.clone()))
        .unwrap();
    let faf = legs
        .iter()
        .find(|l| l.leg.role == FixRole::Final)
        .and_then(|l| l.leg.fix().map(|f| f.at))
        .expect("KHAF RNAV 12 FAF");
    let map = legs
        .iter()
        .find(|l| l.leg.role == FixRole::MissedApproachPoint)
        .and_then(|l| l.leg.fix().map(|f| f.at))
        .expect("KHAF RNAV 12 MAP");
    let course = faf.course_deg(map);
    let mut rig = Rig::new(db, faf.moved(course, 0.5), course, 1_500.0);

    assert_eq!(rig.proc_missed_enabled(), Some(false));
    rig.step_on(Display::Flight, &[Act::Clear]);
    select_proc_item(&mut rig, "Select Approach", 1);
    rig.step_on(Display::Flight, &[Act::Enter]);
    rig.dial_ident(Display::Flight, "KHAF");
    rig.step_on(Display::Flight, &[Act::Enter]);
    for _ in 0..16 {
        let win = rig
            .deck
            .flight_display()
            .and_then(|d| d.unit.shown().window);
        if !matches!(win, Some(Window::Loading(_))) {
            break;
        }
        rig.step_on(Display::Flight, &[Act::Enter]);
    }
    select_proc_item(&mut rig, "Activate Vector-to-Final", -1);
    rig.step_on(Display::Flight, &[Act::Enter]);
    rig.step_s(10);
    assert_eq!(rig.proc_missed_enabled(), Some(true));
    rig.step_on(Display::Flight, &[Act::Clear]);
    select_proc_item(&mut rig, ACTIVATE_MISSED, 1);
    rig.step_on(Display::Flight, &[Act::Enter]);
    let after = rig
        .deck
        .flight_display()
        .and_then(|d| d.unit.shown().window);
    assert!(!matches!(after, Some(Window::Procedures(_))));
}

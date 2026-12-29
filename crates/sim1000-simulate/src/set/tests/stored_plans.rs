// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use super::*;

/// How many plans the memory has.
fn used(kept: &Lasting) -> usize {
    let stored = kept.stored.take();
    let used = stored.as_ref().unwrap().used();
    kept.stored.set(stored);
    used
}

/// Works the multi-function display in the step at `ms`.
fn work(set: &mut Set, ms: u64, acts: &[Act]) {
    let on = Display::MultiFunction;
    set.hands
        .extend(acts.iter().map(|act| Hand { on, act: *act }));
    run_engine(set, ms, 2_300.0);
}

/// They are there in the next set too, and also when the flight is taken back: that is written where the host has
/// them.
#[test]
fn the_stored_plans_outlast_the_set_and_the_flight_that_is_taken_back() {
    let kept = Rc::new(Lasting::default());
    let mut set = Set::switched_on(Rc::clone(&kept));
    let mut points = set.deck.user_points().clone();
    assert!(points.add(UserPoint {
        ident: Ident::new("A").unwrap(),
        at: LatLon::new(1.0, 2.0),
        reference: Reference::Place,
        comment: Comment::EMPTY,
        is_temporary: false,
    }));
    set.deck.take_user_points(&points);
    let enter = [
        Act::FlightPlan,
        Act::PushFms,
        Act::SmallFms(2),
        Act::Enter,
        Act::Enter,
    ];
    work(&mut set, 20, &enter);
    let mut before = set.clone();
    work(&mut set, 40, &[Act::PushFms, Act::Menu]);
    let chosen = |set: &Set| {
        let right = set.deck.multi_function_display().unwrap();
        right.unit.shown().menu.and_then(|menu| menu.chosen())
    };
    let mut ms = 60;
    while chosen(&set) != Some("Store Flight Plan") {
        assert!(ms < 600, "{:?}", chosen(&set));
        work(&mut set, ms, &[Act::SmallFms(1)]);
        ms += 20;
    }
    assert_eq!(used(&kept), 0);
    work(&mut set, ms, &[Act::Enter, Act::Enter]);
    assert_eq!(used(&kept), 1);
    work(&mut before, 40, &[]);
    assert_eq!(used(&kept), 1);
    let next = Set::switched_on(Rc::clone(&kept));
    assert!(next.deck.navigation().plan().legs().is_empty());
    assert_eq!(used(&kept), 1);
}

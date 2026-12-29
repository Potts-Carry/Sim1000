// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! When the place is reckoned, for how long, and what ends it.

use super::super::scale::Coast;
use super::*;
use crate::flight_plan::tests::Change;

/// With the first place that the receiver tells again everything goes by that, wherever it is.
///
/// [2: MAP-227]
#[test]
fn a_receiver_that_is_back_is_believed_at_once() {
    for receiver in [Receiver::Empty, Receiver::Broken] {
        let mut trip = Trip::new();
        trip.lose(receiver);
        trip.go_for(300);
        assert!(trip.deck.is_reckoning());
        assert_eq!(trip.integrity(), Integrity::Lost);
        trip.receiver = Receiver::Tells;
        trip.at = LatLon::new(1.5, 0.02);
        trip.go(ONE_STEP);
        assert!(!trip.deck.is_reckoning());
        let ahead = trip.ahead().measured().unwrap();
        let left = trip.at.distance_nm(trip.goal());
        assert!((ahead.distance_nm.unwrap() - left).abs() < 1e-6);
        let course = trip.course().measured().unwrap();
        assert!(course.deviation.is_some());
        assert_eq!(trip.integrity(), Integrity::Restored);
        let shown = trip.deck.flight_display().unwrap().unit.shown();
        assert!(
            shown
                .over_ground
                .track
                .measured()
                .unwrap()
                .valid()
                .is_some()
        );
        assert!(
            shown
                .over_ground
                .speed
                .measured()
                .unwrap()
                .valid()
                .is_some()
        );
        // Lost again it goes on from there.
        let began = trip.now;
        trip.lose(receiver);
        trip.go_for(60);
        let seconds = trip.now.since(began).unwrap().as_secs_f64();
        let nose = [360.0 - TOLD_EAST_DEG, TRUE_KT];
        trip.is_reckoned_at(flown(trip.at, seconds, nose, [0.0; 2]));
    }
}

/// Near the airport of departure and near the destination, and on a departure the place is lost.
#[test]
fn it_begins_only_enroute() {
    let near = |north| LatLon::new(north, 0.0);
    let plan: &[Change<'_>] = &[&two_points];
    for (place, at) in [(1, near(0.4)), (3, near(3.6))] {
        let mut trip = Trip::along(plan, place, at);
        trip.go(ONE_STEP);
        let phase = |trip: &Trip| trip.course().measured().unwrap().phase;
        assert_eq!(phase(&trip), Some(Phase::Terminal));
        trip.lose(Receiver::Empty);
        trip.is_lost();
        // The phase is the last one that was known.
        assert_eq!(phase(&trip), Some(Phase::Terminal));
        trip.go_for(600);
        trip.is_lost();
    }
    let mut departs = Trip::along(plan, 1, near(0.05));
    departs.deck = super::departs(Code::Fa).deck;
    departs.go(ONE_STEP);
    let phase = departs.course().measured().unwrap().phase;
    assert_eq!(phase, Some(Phase::Departure));
    departs.lose(Receiver::Empty);
    departs.is_lost();
}

/// A leg that becomes active without a place finds none from which to go on. 31 miles before the destination the
/// flight is no longer enroute, and a flight that begins there knows nothing of the one before.
///
/// [2: MAP-237]
#[test]
fn it_takes_an_active_leg_and_a_measured_place_and_ends_with_the_phase() {
    let mut trip = Trip::along(&[&two_points], 3, LatLon::new(3.4, 0.0));
    let plan = &mut trip.deck.counted.plan;
    plan.command(&PlanCommand::Clear);
    plan.change(&two_points).unwrap();
    trip.go(ONE_STEP);
    assert!(trip.deck.navigation().active().is_none());
    trip.lose(Receiver::Empty);
    trip.is_lost();
    let plan = &mut trip.deck.counted.plan;
    let id = plan.navigation().plan().legs()[3].id();
    plan.command(&PlanCommand::Activate(id));
    trip.go_for(10);
    trip.is_lost();
    let find_and_lose = |trip: &mut Trip| {
        trip.receiver = Receiver::Tells;
        trip.go(ONE_STEP);
        trip.lose(Receiver::Empty);
        assert!(trip.deck.is_reckoning());
    };
    find_and_lose(&mut trip);
    let began = trip.now;
    let mut last = f64::INFINITY;
    while let Placed::Reckoned(ahead) = trip.ahead() {
        last = ahead.distance_nm.unwrap();
        let phase = trip.course().map(|course| course.phase);
        assert_eq!(phase, Placed::Reckoned(Some(Phase::Enroute)));
        trip.go(SECOND);
        assert!(trip.now < began.after(SECOND * 600));
    }
    assert!((31.0..31.1).contains(&last), "{last}");
    trip.is_lost();
    trip.go_for(60);
    trip.is_lost();
    find_and_lose(&mut trip);
    trip.deck.new_flight();
    trip.go(ONE_STEP);
    trip.is_lost();
    find_and_lose(&mut trip);
}

/// The way beside the course stays while the bar goes, as do all other values.
#[test]
fn the_bar_goes_after_twenty_minutes() {
    let mut trip = Trip::new();
    // To the south first, so that it stays enroute.
    trip.says.nose_deg = Some(170.0);
    // The last message is taken for true for two seconds, which count too.
    let began = trip.now;
    trip.lose(Receiver::Silent(began));
    let has_bar = |trip: &Trip| {
        let Placed::Reckoned(course) = trip.course() else {
            panic!("{:?}", trip.course());
        };
        assert!(course.degrees.is_some() && course.across_nm.is_some());
        let Placed::Reckoned(ahead) = trip.ahead() else {
            panic!("{:?}", trip.ahead());
        };
        assert!(ahead.distance_nm.is_some() && ahead.bearing.is_some());
        course.deviation.is_some()
    };
    assert!(has_bar(&trip));
    trip.go_for(600);
    trip.says.nose_deg = Some(350.0);
    trip.go_for(597);
    let twenty = Duration::from_secs(20 * 60);
    while trip.now.since(began).unwrap() + ONE_STEP < twenty {
        trip.go(ONE_STEP);
        assert!(has_bar(&trip));
    }
    trip.go(ONE_STEP);
    assert!(!has_bar(&trip));
    trip.go(SECOND);
    assert!(!has_bar(&trip));
    trip.go_for(300);
    assert!(!has_bar(&trip));
    // It begins anew with the next loss.
    trip.receiver = Receiver::Tells;
    trip.go(ONE_STEP);
    trip.lose(Receiver::Empty);
    assert!(has_bar(&trip));
    trip.go_for(1_199);
    assert!(has_bar(&trip));
}

/// A step that does not follow is refused, and nothing moves. One after a gap is a step of its length.
#[test]
fn the_time_is_that_of_the_deck() {
    let mut trip = Trip::new();
    trip.says.nose_deg = Some(80.0);
    let began = trip.now;
    trip.lose(Receiver::Empty);
    trip.go_for(60);
    let before = trip.clone();
    for now in [trip.now, Time::START] {
        let handed = HandedOver::new(trip.last, &Readings::NONE);
        assert!(trip.deck.step(now, handed, &[], &EmptyNavDb).is_err());
    }
    assert!(*trip.deck == *before.deck);
    trip.go(SECOND * 1_141);
    let seconds = trip.now.since(began).unwrap().as_secs_f64();
    trip.is_reckoned_at(flown(START, seconds, [80.0, TRUE_KT], [0.0; 2]));
    assert_eq!(
        trip.course().map(|course| course.deviation),
        Placed::Reckoned(None)
    );
}

/// How long ago the last step was is not known then: the place stays, and the twenty minutes go on. They count
/// from the last message of the receiver.
///
/// [2: MAP-239]
#[test]
fn a_clock_that_is_set_does_not_move_the_aircraft() {
    for to in [50, 100_000] {
        let to = Time::START.after(SECOND * to);
        let mut trip = Trip::new();
        trip.says.nose_deg = Some(80.0);
        let began = trip.now;
        trip.lose(Receiver::Silent(began));
        trip.go_for(1_000);
        let mut seconds = trip.now.since(began).unwrap();
        trip.hear(to, Happening::ClockSet);
        trip.now = to;
        trip.go(ONE_STEP);
        let from = |seconds: Duration| {
            let nose = [80.0, TRUE_KT];
            flown(START, seconds.as_secs_f64(), nose, [0.0; 2])
        };
        trip.is_reckoned_at(from(seconds));
        trip.go_for(197);
        seconds += SECOND * 197;
        trip.is_reckoned_at(from(seconds));
        assert!(
            trip.course()
                .map(|course| course.deviation)
                .transpose()
                .is_some()
        );
        trip.go_for(1);
        assert!(
            trip.course()
                .map(|course| course.deviation)
                .transpose()
                .is_none()
        );
    }
}

/// A flight that is taken back repeats itself, step for step: a copy goes on as the deck does, and after it was
/// taken back the deck goes on as the copy did.
#[test]
fn a_flight_that_is_taken_back_repeats_itself() {
    let mut trip = Trip::new();
    trip.says.track_deg = Some(12.0);
    trip.go(ONE_STEP);
    trip.says.nose_deg = Some(75.0);
    trip.lose(Receiver::Empty);
    trip.go_for(30);
    let kept = trip.clone();
    let record = |mut trip: Trip| {
        let mut pictures = Vec::new();
        for second in 0..60 {
            trip.says.nose_deg = Some(75.0 + f64::from(second));
            trip.says.mach = (second < 40).then_some(0.25);
            if second == 50 {
                trip.receiver = Receiver::Tells;
            }
            trip.go(SECOND);
            pictures.push((trip.ahead(), trip.course()));
        }
        (pictures, trip)
    };
    let (first, mut after) = record(trip);
    assert!(first[..50].iter().all(|(ahead, _)| ahead.is_reckoned()));
    assert!(
        first
            .windows(2)
            .all(|two| two[0].0 != two[1].0 || !two[0].0.is_reckoned())
    );
    let (second, _) = record(kept.clone());
    assert!(first == second);
    after.deck.copy_from(&kept.deck);
    after.hear(kept.now, Happening::Rewind);
    let (deck, last) = (after.deck, after.last);
    let (third, _) = record(Trip { deck, last, ..kept });
    assert!(first == third);
}

/// Over an ocean it begins too, and the phase stays.
#[test]
fn it_goes_on_over_an_ocean() {
    // Nothing is asked of it twice at the same time.
    let database: &'static dyn NavDb = Box::leak(Box::new(Coast::at(Ok(None))));
    let mut trip = Trip::along(&[&two_points], 2, START);
    trip.database = database;
    trip.go(ONE_STEP);
    let phase = |trip: &Trip| trip.course().map(|course| course.phase);
    assert_eq!(phase(&trip), Placed::Measured(Some(Phase::Oceanic)));
    trip.lose(Receiver::Empty);
    trip.go_for(60);
    assert!(trip.deck.is_reckoning());
    assert_eq!(phase(&trip), Placed::Reckoned(Some(Phase::Oceanic)));
}

// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The keys on the bezels, and the knobs beside them.

use super::*;
use AutopilotKey as Its;
use Lateral::{Gps, Heading, Roll};
use Vertical::{Airspeed, Altitude, Pitch, VerticalSpeed};

/// With the director off each key turns it on in its modes. Pressed again it takes its mode off, on the other display
/// as well.
///
/// [2: AFC-003] [2: AFC-004] [2: AFC-015] [2: AFC-016] [2: AFC-017] [2: AFC-018] [2: AFC-020] [2: AFC-021]
/// [2: AFC-022] [2: AFC-024] [2: AFC-046] [2: AFC-047] [2: AFC-048] [2: AFC-051] [2: AFC-052] [2: AFC-054]
/// [2: AFC-057] [2: AFC-058] [2: AFC-071] [2: AFC-072] [2: AFC-245] [2: AFC-246]
#[test]
fn each_key_turns_the_director_on_in_its_modes_and_takes_its_mode_off() {
    let default = Some((Roll, Pitch));
    for (key, on, off) in [
        (Its::Director, default, None),
        (Its::Autopilot, default, default),
        (Its::Heading, Some((Heading, Pitch)), default),
        (Its::Navigation, Some((Gps, Pitch)), default),
        (Its::Altitude, Some((Roll, Altitude)), default),
        (Its::VerticalSpeed, Some((Roll, VerticalSpeed)), default),
        (Its::LevelChange, Some((Roll, Airspeed)), default),
    ] {
        let [left, right] = Display::ALL;
        for (one, other) in [(left, right), (right, left)] {
            let mut aboard = Aboard::new();
            assert_eq!(aboard.modes(), None);
            aboard.works_on(one, &[Act::Autopilot(key)]);
            assert_eq!(aboard.modes(), on, "{key:?}");
            assert_eq!(aboard.autopilot().is_engaged, key == Its::Autopilot);
            aboard.works_on(other, &[Act::Autopilot(key)]);
            assert_eq!(aboard.modes(), off, "{key:?}");
            assert!(!aboard.autopilot().is_engaged);
        }
    }
}

/// [2: AFC-002] [2: AFC-055 invalid] [2: AFC-053 invalid]
#[test]
fn a_key_without_what_it_needs_changes_nothing() {
    let mut aboard = Aboard::new();
    aboard.presses(Its::BackCourse);
    aboard.presses(Its::VerticalNavigation);
    aboard.presses(Its::NoseUp);
    assert_eq!(aboard.modes(), None);
    assert!(!aboard.autopilot().is_yaw_damped);
}

/// [2: AFC-240 normal] [2: AFC-242] [2: AFC-244 invalid]
#[test]
fn nothing_engages_before_the_servos_have_passed_their_test() {
    let mut aboard = Aboard::of(Crew::with(Display::Flight, &[&two_points]));
    aboard.are_ready = Some(false);
    aboard.presses(Its::Autopilot);
    assert_eq!(
        (aboard.modes(), aboard.autopilot().is_engaged),
        (None, false)
    );
    aboard.are_ready = Some(true);
    aboard.works(&[]);
    assert_eq!(aboard.autopilot().servos.test, ServoTest::Runs);
    aboard.presses(Its::Autopilot);
    assert!(!aboard.autopilot().is_engaged);
    aboard.goes_on(TESTED);
    aboard.presses(Its::Autopilot);
    assert!(aboard.autopilot().is_engaged);
    assert_eq!(aboard.seen().sign, Some(Sign::Engaged));
}

/// [2: AFC-005] [2: AFC-008] [2: AFC-023] [2: AFC-243] [2: AFC-247] [2: AFC-248]
#[test]
fn the_autopilot_leaves_the_modes_alone_as_it_comes_and_goes() {
    let mut aboard = Aboard::new();
    aboard.presses(Its::Heading);
    aboard.presses(Its::Altitude);
    let flies = Some((Heading, Altitude));
    assert_eq!(aboard.modes(), flies);
    aboard.presses(Its::Autopilot);
    assert_eq!(
        (aboard.modes(), aboard.autopilot().is_engaged),
        (flies, true)
    );
    aboard.presses(Its::Director);
    assert_eq!(
        (aboard.modes(), aboard.autopilot().is_engaged),
        (flies, true)
    );
    aboard.presses(Its::Autopilot);
    let shown = aboard.autopilot();
    assert_eq!((aboard.modes(), shown.is_engaged), (flies, false));
    assert!(!shown.disconnected.unwrap().by_itself);
}

/// Each press is a step of what the mode keeps, and an airspeed becomes less as the nose goes up.
///
/// [2: AFC-027] [2: AFC-028] [2: AFC-110] [2: AFC-117] [2: AFC-118]
#[test]
fn the_keys_for_the_nose_move_what_the_mode_keeps() {
    for (key, was, up) in [
        (Its::Director, Reference::Pitch(2.0), Reference::Pitch(2.5)),
        (
            Its::VerticalSpeed,
            Reference::VerticalSpeed(300.0),
            Reference::VerticalSpeed(400.0),
        ),
        (
            Its::LevelChange,
            Reference::Airspeed(110.0),
            Reference::Airspeed(109.0),
        ),
    ] {
        let mut aboard = Aboard::new();
        aboard.climbs_fpm = 310.0;
        aboard.works(&[]);
        aboard.presses(key);
        let keeps = |aboard: &Aboard| aboard.autopilot().director.unwrap().reference;
        assert_eq!(keeps(&aboard), Some(was));
        aboard.presses(Its::NoseUp);
        assert_eq!(keeps(&aboard), Some(up));
        aboard.presses(Its::NoseDown);
        assert_eq!(keeps(&aboard), Some(was));
    }
}

/// The selected heading is 350 degrees at first. Two hundred degrees to the right are 160 to the left, and the knob
/// was turned to the right.
///
/// [2: AFC-131] [2: AFC-132] [2: AFC-133] [2: AFC-354]
#[test]
fn the_aircraft_turns_the_way_that_the_knob_was_turned() {
    let mut aboard = Aboard::new();
    aboard.crew.flight.says.nose_deg = Some(350.0);
    aboard.works(&[]);
    aboard.works(&[Act::PushHeading]);
    aboard.presses(Its::Autopilot);
    aboard.presses(Its::Heading);
    aboard.goes_on(STEP);
    assert!(aboard.banks().abs() < 1.0, "{}", aboard.banks());
    for right in [1, -1] {
        // A knob that is turned gives a few clicks in a step.
        for _ in 0..20 {
            aboard.works(&[Act::SelectedHeading(right * 10)]);
        }
        aboard.goes_on(Duration::from_secs(5));
        let banks = aboard.banks() * f64::from(right);
        assert!(banks > 20.0, "{right}: {banks}");
        aboard.works(&[Act::PushHeading]);
        aboard.goes_on(Duration::from_secs(5));
        assert!(aboard.banks().abs() < 1.0, "{}", aboard.banks());
    }
    // A dial of a simulator tells the heading and not the way: that is the shorter one.
    aboard.works(&[Act::SelectHeading(190)]);
    aboard.goes_on(Duration::from_secs(5));
    assert!(aboard.banks() < -20.0, "{}", aboard.banks());
}

/// Nobody presses so many keys in the fiftieth part of a second. If it happens, the host is told of it, and what there
/// was room for is done.
#[test]
fn more_keys_than_there_is_room_for_are_an_error() {
    let press = Hand {
        on: Display::Flight,
        act: Act::Autopilot(Its::Director),
    };
    for (presses, is_on, went) in [(31, true, true), (32, false, true), (33, false, false)] {
        let mut aboard = Aboard::new();
        let told = aboard.hands(&std::vec![press; presses]);
        assert_eq!(told.is_ok(), went, "{presses}: {told:?}");
        assert_eq!(aboard.modes().is_some(), is_on, "{presses}");
        aboard.works(&[]);
    }
}

/// Its servos have had power all the time.
#[test]
fn a_new_flight_begins_with_the_director_off_and_the_servos_tested() {
    let mut aboard = Aboard::new();
    aboard.presses(Its::Autopilot);
    aboard.crew.flight.deck.new_flight();
    assert_eq!(aboard.modes(), None);
    let shown = aboard.autopilot();
    assert_eq!((shown.is_engaged, shown.disconnected), (false, None));
    aboard.works(&[]);
    aboard.presses(Its::Autopilot);
    assert!(aboard.autopilot().is_engaged);
}

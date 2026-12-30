// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the autopilot does as a display fails, and what is seen of it then.

use super::*;

impl Aboard {
    fn flown_along_the_plan() -> Self {
        let mut aboard = Self::new();
        for key in [
            AutopilotKey::Navigation,
            AutopilotKey::Altitude,
            AutopilotKey::Autopilot,
        ] {
            aboard.presses(key);
        }
        aboard
    }
}

const FLIES: Option<(Lateral, Vertical)> = Some((Lateral::Gps, Vertical::Altitude));

/// The keys that are left do their work.
///
/// [2: AFC-239] [2: AFC-261]
#[test]
fn without_the_multi_function_display_the_autopilot_goes_on() {
    let mut aboard = Aboard::flown_along_the_plan();
    aboard.powered = [true, false];
    aboard.goes_on(Duration::from_secs(2));
    assert!(aboard.autopilot().is_engaged);
    assert_eq!(aboard.modes(), FLIES);
    aboard.presses(AutopilotKey::Heading);
    let turns = (Lateral::Heading, Vertical::Altitude);
    assert_eq!(aboard.modes(), Some(turns));
}

/// The other display shows the alert, and the button on the yoke ends its tone.
///
/// [2: AFC-238] [2: AFC-260]
#[test]
fn without_the_flight_display_the_autopilot_lets_go() {
    let mut aboard = Aboard::flown_along_the_plan();
    aboard.powered = [false, true];
    aboard.goes_on(Duration::from_secs(2));
    let told = aboard.autopilot().disconnected.unwrap();
    assert!(told.by_itself && told.sounds);
    assert_eq!(aboard.modes(), FLIES);
    let deck = &aboard.crew.flight.deck;
    let Some(Screen::Flight(left)) = deck.screen(Display::MultiFunction) else {
        panic!("no flight instruments");
    };
    let sign = left.unit.shown().autopilot.sign;
    assert!(matches!(sign, Some(Sign::LetGo { .. })), "{sign:?}");
    aboard.taps(DISCONNECT);
    assert_eq!(aboard.autopilot().disconnected, None);
}

/// It hears the yoke and goes on with its time, though nobody sees it.
#[test]
fn with_both_displays_dark_it_lets_go_and_still_takes_its_steps() {
    let mut aboard = Aboard::flown_along_the_plan();
    aboard.powered = [false, false];
    aboard.goes_on(Duration::from_secs(1));
    let shown = aboard.autopilot();
    assert!(!shown.is_engaged);
    assert_eq!(aboard.modes(), None);
    let since = shown.disconnected.unwrap().since;
    aboard.goes_on(Duration::from_secs(1));
    let later = aboard.autopilot().disconnected.unwrap().since;
    assert_eq!(later.saturating_sub(since), Duration::from_secs(1));
    aboard.taps(DISCONNECT);
    assert_eq!(aboard.autopilot().disconnected, None);
    // With power again it is off, and its servos need no other test.
    aboard.powered = [true, true];
    aboard.goes_on(Duration::from_secs(1));
    aboard.presses(AutopilotKey::Autopilot);
    assert!(aboard.autopilot().is_engaged);
}

/// The button of the audio panel puts both displays into the mode, and none is dark.
///
/// [2: AFC-317]
#[test]
fn the_button_for_the_reversion_leaves_the_autopilot_alone() {
    let mut aboard = Aboard::flown_along_the_plan();
    aboard.works(&[Act::DisplayBackup]);
    aboard.goes_on(Duration::from_secs(1));
    assert!(aboard.crew.flight.deck.is_in_reversion(Display::Flight));
    assert!(aboard.autopilot().is_engaged);
    assert_eq!(aboard.modes(), FLIES);
}

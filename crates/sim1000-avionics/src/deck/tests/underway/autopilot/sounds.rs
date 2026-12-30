// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the crew hears of the autopilot.

use super::*;
use crate::chimes::{Chime, Sounds};
use crate::voices::Saying;
use AutopilotKey::{Altitude, Autopilot, Navigation, VerticalSpeed};

impl Aboard {
    fn heard(&self) -> Sounds {
        self.crew.flight.deck.sounds()
    }

    /// Goes on for so long and tells what of its sounds was heard after how many steps.
    fn listens<T>(&mut self, time: Duration, what: impl Fn(Sounds) -> Option<T>) -> Vec<(u32, T)> {
        let until = self.crew.flight.now.after(time);
        let mut heard = Vec::new();
        for number in 1.. {
            if self.crew.flight.now >= until {
                break;
            }
            self.works(&[]);
            heard.extend(what(self.heard()).map(|what| (number, what)));
        }
        heard
    }

    /// Flown by the autopilot along the plan, with this key for the way up and down.
    fn flown_with(key: AutopilotKey) -> Self {
        let mut aboard = Self::new();
        for key in [Navigation, key, Autopilot] {
            aboard.presses(key);
        }
        assert!(aboard.autopilot().is_engaged);
        aboard
    }
}

const fn tone(sounds: Sounds) -> Option<Chime> {
    sounds.autopilot_tone
}

const fn voice(sounds: Sounds) -> Option<Saying> {
    sounds.says
}

/// One tone ends it: when it is passed, when it has gone on for too long, and when the button that disconnects stops
/// it.
///
/// [2: AFC-216] [2: AFC-217] [2: AFC-240] [2: AFC-241]
#[test]
fn a_tone_ends_the_test_of_the_servos() {
    for (are_ready, stops, ends) in [
        (true, false, ServoTest::Passed),
        (false, false, ServoTest::Failed),
        (true, true, ServoTest::Failed),
    ] {
        let mut aboard = Aboard::of(Crew::with(Display::Flight, &[&two_points]));
        aboard.are_ready = Some(are_ready);
        let before = aboard.listens(Duration::from_secs(1), tone);
        assert_eq!(before, []);
        assert_eq!(aboard.autopilot().servos.test, ServoTest::Runs);
        if stops {
            aboard.held = DISCONNECT;
            aboard.works(&[]);
            assert_eq!(tone(aboard.heard()), Some(Chime::Once));
            aboard.held = Held::default();
        }
        let heard = aboard.listens(Duration::from_secs(70), tone);
        let heard: Vec<_> = heard.into_iter().map(|(_, tone)| tone).collect();
        let wanted: &[_] = if stops { &[] } else { &[Chime::Once] };
        assert_eq!(heard, wanted, "{ends:?}");
        assert_eq!(aboard.autopilot().servos.test, ends);
    }
}

/// It sounds for three seconds, or until one of two buttons is pressed.
///
/// [2: AFC-006] [2: AFC-200] [2: AFC-201]
#[test]
fn the_tone_of_a_crew_that_disconnects_is_short() {
    for (silenced, lasts) in [(None, 150), (Some(DISCONNECT), 51), (Some(ARM), 51)] {
        let mut aboard = Aboard::flown_with(Altitude);
        aboard.taps(DISCONNECT);
        assert_eq!(tone(aboard.heard()), Some(Chime::Repeats));
        // It has begun in the step of the press.
        let mut heard = 1 + aboard.listens(Duration::from_secs(1), tone).len();
        assert_eq!(heard, 51);
        if let Some(button) = silenced {
            aboard.taps(button);
            assert_eq!(tone(aboard.heard()), None);
        }
        heard += aboard.listens(Duration::from_secs(10), tone).len();
        assert!(heard.abs_diff(lasts) <= 1, "{silenced:?}: {heard}");
    }
}

/// Also with both displays dark, on which nobody sees it.
///
/// [2: AFC-203] [2: AFC-238]
#[test]
fn the_tone_of_an_autopilot_that_lets_go_waits_for_the_crew() {
    for (powered, are_ready) in [
        ([true, true], false),
        ([false, true], true),
        ([false, false], true),
    ] {
        for button in [DISCONNECT, ARM] {
            let mut aboard = Aboard::flown_with(Altitude);
            assert_eq!(aboard.listens(Duration::from_secs(1), tone), []);
            (aboard.powered, aboard.are_ready) = (powered, Some(are_ready));
            aboard.goes_on(Duration::from_secs(2));
            assert!(!aboard.autopilot().is_engaged, "{powered:?}");
            let heard = aboard.listens(Duration::from_secs(20), tone);
            assert_eq!(heard.len(), 1_000, "{powered:?}");
            assert!(heard.iter().all(|(_, tone)| *tone == Chime::Repeats));
            aboard.taps(button);
            assert_eq!(aboard.listens(Duration::from_secs(5), tone), []);
        }
    }
}

/// While the simulation stands still nothing sounds, and then the tone goes on.
#[test]
fn a_pause_silences_the_tone() {
    let mut aboard = Aboard::flown_with(Altitude);
    aboard.taps(DISCONNECT);
    aboard.crew.flight.deck.pause();
    assert_eq!(aboard.heard(), Sounds::default());
    aboard.works(&[]);
    assert_eq!(tone(aboard.heard()), Some(Chime::Repeats));
}

/// The airspeed falls by a knot a second to 57 knots and stays there. The voice comes before the lowest airspeed is
/// reached, and again and again below it only in a mode in which the altitude must not be lost.
///
/// [2: AFC-224] [2: AFC-225] [2: AFC-227] [2: AFC-233] [2: ANN-047]
#[test]
fn the_voice_warns_of_a_low_airspeed() {
    for (key, comes_again) in [(Altitude, true), (VerticalSpeed, false)] {
        let mut aboard = Aboard::flown_with(key);
        aboard.airspeed_kt = 80.0;
        aboard.goes_on(Duration::from_secs(10));
        let mut heard = Vec::new();
        for _ in 0..23 * 50 {
            aboard.airspeed_kt -= 0.02;
            aboard.works(&[]);
            heard.extend(voice(aboard.heard()).map(|says| (says, aboard.airspeed_kt)));
        }
        let [(Saying::Airspeed, first_kt), later @ ..] = &heard[..] else {
            panic!("{key:?}: {heard:?}");
        };
        // Six seconds ahead of 60 knots.
        assert!((first_kt - 66.0).abs() < 1.0, "{first_kt}");
        assert_eq!(!later.is_empty(), comes_again, "{later:?}");
        assert!(later.iter().all(|(_, kt)| *kt <= 60.0), "{later:?}");
        let again = aboard.listens(Duration::from_secs(20), voice);
        assert!(again.iter().all(|(_, says)| *says == Saying::Airspeed));
        let gaps = again
            .windows(2)
            .map(|two| two[1].0.saturating_sub(two[0].0));
        assert!(gaps.into_iter().all(|gap| gap == 250), "{again:?}");
        assert_eq!(again.len(), if comes_again { 4 } else { 0 }, "{key:?}");
    }
}

/// The servos have pushed against the bank for ten seconds.
///
/// [2: ESP-011] [2: AFC-197] [2: AFC-380]
#[test]
fn the_voice_tells_that_the_autopilot_levels_the_aircraft() {
    let mut aboard = Aboard::new();
    aboard.bank_deg = 50.0;
    let heard = aboard.listens(Duration::from_secs(20), voice);
    let [(steps, Saying::EngagingAutopilot)] = heard[..] else {
        panic!("{heard:?}");
    };
    assert!((495..=510).contains(&steps), "{steps}");
    assert!(aboard.autopilot().is_engaged);
    assert_eq!(aboard.modes(), Some((Lateral::Level, Vertical::Level)));
}

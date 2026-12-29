// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! That the first avionics unit makes the sounds.

use super::*;
use crate::chimes::{Chime, Sounds};
use crate::voices::Saying;

const COM: UnitKind = UnitKind::Com;
const NAV: UnitKind = UnitKind::Nav;

/// The chime comes back with the unit, for the warning still waits.
///
/// [2: ANN-059] [2: ANN-354]
#[test]
fn without_the_first_avionics_unit_nothing_is_heard() {
    for (silent, is_heard) in [
        (&[][..], true),
        (&[(COM, 1)], true),
        (&[(NAV, 1)], true),
        (&[(COM, 2), (NAV, 2)], true),
        (&[(COM, 1), (NAV, 2)], true),
        (&[(COM, 1), (NAV, 1)], false),
    ] {
        let mut aircraft = Aircraft::in_flight();
        let now = aircraft.now;
        for (kind, number, since) in &mut aircraft.radios {
            *since = silent.contains(&(*kind, *number)).then_some(now);
        }
        aircraft.psi = is(0.0);
        aircraft.go(80);
        let expected = is_heard.then_some(Chime::Repeats);
        assert_eq!(aircraft.deck.sounds().chime, expected, "{silent:?}");
        for (_, _, since) in &mut aircraft.radios {
            *since = None;
        }
        aircraft.go(1);
        assert_eq!(aircraft.deck.sounds().chime, Some(Chime::Repeats));
    }
}

/// A host may take several steps before it asks.
#[test]
fn of_several_steps_all_is_heard_that_sounds_once() {
    let says = |chime, altitude_tone, says| Sounds {
        chime,
        altitude_tone,
        says,
    };
    let [once, repeats] = [Some(Chime::Once), Some(Chime::Repeats)];
    let voice = Some(Saying::Minimums);
    let nothing = Sounds::default();
    for (first, then, both) in [
        (says(once, true, voice), nothing, says(once, true, voice)),
        (nothing, says(once, true, voice), says(once, true, voice)),
        // A chime that goes on ends with the step that has none, and is heard in place of the other.
        (says(repeats, false, None), nothing, nothing),
        (
            says(once, false, None),
            says(repeats, false, None),
            says(repeats, false, None),
        ),
        (
            says(repeats, false, None),
            says(once, false, None),
            says(once, false, None),
        ),
    ] {
        assert_eq!(first.and_then(then), both);
        assert!(!(both.is_once() && both.chime == repeats));
    }
    assert!(!nothing.is_once() && !says(repeats, false, None).is_once());
    for sounds in [
        says(once, false, None),
        says(None, true, None),
        says(None, false, voice),
    ] {
        assert!(sounds.is_once());
    }
}

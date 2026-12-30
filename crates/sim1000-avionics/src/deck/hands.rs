// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the hands of the crew do on the two displays and on the audio panel: which of them each one reaches.

use super::screens::InStep;
use super::{Given, Hand, Lent};
use crate::audio_panel::AudioPanel;
use crate::autopilot::{Before, Coupled};
use crate::engine_strip::Counted;
use crate::instruments::is_dial;
use crate::navigation_source::Source;
use crate::softkeys::Display;
use crate::tuning::Tuning;
use crate::unit::Act;

/// Runs `hands` in slice order against whichever `displays` work, the one at the left first, and against the audio
/// panel, which does not need them.
pub(super) fn dispatch(
    (tuning, audio, coupled): (&mut Tuning, &mut AudioPanel, &mut Coupled),
    counted: &mut Counted,
    hands: &[Hand],
    given: Given<'_>,
    mut lent: Lent<'_>,
    displays: &mut [Option<InStep<'_>>; 2],
) {
    tuning.space(counted.setup.channels);
    for hand in hands {
        if let Act::Audio(does) = hand.act {
            if let Some(turned) = audio.work(does) {
                tuning.turn_volume(turned, given.now);
            }
            continue;
        }
        let [left, right] = &mut *displays;
        // A dial of the simulator is on neither.
        let is_dial = is_dial(hand.act) && (left.is_some() || right.is_some());
        let its = match hand.on {
            Display::Flight => left.as_mut(),
            Display::MultiFunction => right.as_mut(),
        };
        if its.is_none() && !is_dial {
            continue;
        }
        if let Act::Radios(does) = hand.act {
            tuning.work(hand.on, does, given.now);
            continue;
        }
        // Those are of the autopilot alone: a window that is open stays as it is.
        if let Act::Autopilot(key) = hand.act {
            coupled.press(key);
            continue;
        }
        // The radio that is the source hears the station before while it goes to another one.
        let goes_away =
            |source| matches!(source, Source::Radio(which) if tuning.goes_to(which).is_some());
        if hand.act == Act::PushCourse && goes_away(counted.instruments.source()) {
            continue;
        }
        let before = Before::of(counted);
        if !counted.select(hand.act, given)
            && let Some(its) = its
        {
            its.work(hand, given, counted, tuning, lent.again());
        }
        coupled.hear(hand.act, before, counted);
    }
}

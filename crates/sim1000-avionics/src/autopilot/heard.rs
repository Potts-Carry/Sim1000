// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the crew hears of the autopilot.

use core::time::Duration;

use avionics_afcs::modes::{Lateral, Vertical};
use avionics_afcs::shown::{ServoTest, Shown, SpeedLimit};
use avionics_base::time::Time;

use crate::chimes::{Chime, Sounds};
use crate::voices::Saying;

/// The voice says it again so long after: AFC-227.
const AGAIN: Duration = Duration::from_secs(5);

/// How it stood at the last step, and what was to be heard then.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) struct Heard {
    sounds: Sounds,
    test: ServoTest,
    is_engaged: bool,
    is_slow: bool,
    /// When the voice has last said that it is too slow.
    said_at: Option<Time>,
}

impl Heard {
    pub(super) const fn sounds(&self) -> Sounds {
        self.sounds
    }

    /// Clears the last alert timestamp after the clock jumps so repeating alerts are not silenced.
    pub(super) const fn forget(&mut self, is_clock_set: bool) {
        if is_clock_set {
            self.said_at = None;
        }
    }

    /// Goes on by a step after which the autopilot is this.
    pub(super) fn go_on(&mut self, now: Time, shown: &Shown) {
        let before = *self;
        let slowest = Some(SpeedLimit::Slowest);
        self.is_slow = shown.speed.nears_slowest || shown.speed.beyond == slowest;
        self.is_engaged = shown.is_engaged;
        self.test = shown.servos.test;
        let is_over = before.test == ServoTest::Runs && self.test != ServoTest::Runs;
        let is_let_go = shown.disconnected.is_some_and(|it| it.sounds);
        let comes_again = shown.speed.acts && shown.speed.beyond == slowest && is_critical(shown);
        let is_late = match before.said_at.and_then(|at| now.since(at)) {
            Some(passed) => passed >= AGAIN,
            None => true,
        };
        let tells_slow = self.is_slow && !before.is_slow || comes_again && is_late;
        if tells_slow {
            self.said_at = Some(now);
        }
        let engages = self.is_engaged && !before.is_engaged && levels(shown);
        self.sounds = Sounds {
            autopilot_tone: if is_let_go {
                Some(Chime::Repeats)
            } else {
                is_over.then_some(Chime::Once)
            },
            says: if engages {
                Some(Saying::EngagingAutopilot)
            } else {
                tells_slow.then_some(Saying::Airspeed)
            },
            ..Sounds::default()
        };
    }
}

/// Whether the mode is one of those in which the altitude must not be lost: AFC-224.
fn is_critical(shown: &Shown) -> bool {
    use Vertical::{Airspeed, Altitude, Glidepath, Glideslope, GoAround};
    let mode = shown.director.map(|director| director.vertical);
    mode.is_some_and(|mode| {
        matches!(
            mode,
            Altitude | Glideslope | Glidepath | GoAround | Airspeed
        )
    })
}

/// Whether both axes level the aircraft. No key of this deck asks for that, so that it comes of the envelope protection
/// alone.
fn levels(shown: &Shown) -> bool {
    let modes = shown.director.map(|it| (it.lateral, it.vertical));
    modes == Some((Lateral::Level, Vertical::Level))
}

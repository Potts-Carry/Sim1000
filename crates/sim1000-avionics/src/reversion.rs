// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Which displays are in reversion: they show the flight instruments beside the engine strip.
//!
//! A display goes into it by itself when the other one fails, the flight display also when it no longer hears the
//! other one, and both when the crew presses the button for that. No crew has to do anything for the first two:
//! 02177-03b#s1-3-reversionary-mode, 02765-04r3#s2-9.
//!
//! Not here yet: the place of the small map, which goes to the other side.

use core::time::Duration;

use avionics_afcs::inputs::Displays;
use avionics_base::time::Time;

use crate::softkeys::Display;

/// So long after the button was pressed to end the mode it ends: 02765-04r3#s2-9.
const ENDS_AFTER: Duration = Duration::from_secs(5);

/// What the crew wants by the button of the audio panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Button {
    #[default]
    Off,
    On,
    /// It was pressed at this instant to end the mode, which goes on for a while.
    Ends {
        since: Time,
    },
}

/// The mode of both displays. The default is that of normal operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct Reversion {
    button: Button,
    /// From the left.
    displays: [Mode; 2],
}

/// How a display stands in a step.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct Mode {
    /// It is in reversion.
    pub(crate) is_on: bool,
    /// That has begun or ended with this step.
    pub(crate) has_turned: bool,
}

/// What is known of the displays in a step.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Health {
    /// Which of them work, from the left.
    pub(crate) works: [bool; 2],
    /// Whether the flight display hears the other one.
    pub(crate) hears: bool,
}

impl Reversion {
    /// Goes on to `now`, after the button was pressed so many times. What the crew wanted by it is forgotten when
    /// no display works. Basis of that: assumed, requirement SYS-450.
    pub(crate) fn step(&mut self, now: Time, presses: usize, health: Health) {
        let Health { works, hears } = health;
        let [flight, multi_function] = works;
        if !flight && !multi_function {
            *self = Self::default();
            return;
        }
        // The second press of a step and each after it do the same.
        for _ in 0..presses.min(2) {
            self.button = match self.button {
                Button::Off => Button::On,
                Button::On | Button::Ends { .. } => Button::Ends { since: now },
            };
        }
        if let Button::Ends { since } = &mut self.button {
            // When the clock was set back the time begins anew.
            *since = (*since).min(now);
            if now.since(*since).unwrap_or_default() >= ENDS_AFTER {
                self.button = Button::Off;
            }
        }
        let wanted = self.button != Button::Off;
        let are_on = [
            flight && (wanted || !multi_function || !hears),
            multi_function && (wanted || !flight),
        ];
        for (mode, is_on) in self.displays.iter_mut().zip(are_on) {
            *mode = Mode {
                is_on,
                has_turned: is_on != mode.is_on,
            };
        }
    }

    /// What the autopilot is told of the displays, of which these work, from the left.
    pub(crate) fn seen_by_the_autopilot(&self, works: [bool; 2]) -> Displays {
        let [flight, multi_function] = works;
        if !flight && !multi_function {
            return Displays::Dark;
        }
        if self.displays.iter().any(|mode| mode.is_on) {
            let flight_is_dark = !flight;
            return Displays::Shared { flight_is_dark };
        }
        Displays::Own
    }

    /// How this display stands.
    pub(crate) const fn mode(&self, which: Display) -> Mode {
        let [flight, multi_function] = self.displays;
        match which {
            Display::Flight => flight,
            Display::MultiFunction => multi_function,
        }
    }
}

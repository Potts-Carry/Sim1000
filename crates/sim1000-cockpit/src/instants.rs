// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! When the deck heard a key and what it did until the picture was sent, for whoever measures how long a
//! deck takes to answer. The plugin in the cockpit tells the same of its side, by the same clock.
//!
//! Each line begins with `instant` and the [`Stamp`], and names the picture by its number in the deck, and
//! by the one in the link once it is sent. A line may come later than one for a later instant.

use std::time::{Duration, Instant};

use cockpit_link::{Hand, Movement, Place};
use cockpit_screen::{Sent, Stamp};
use sim_glass_screen::Shown;
use sim1000_avionics::softkeys::Display;

/// What comes this long after a key is told, on the display that the key belongs to.
const FOLLOWS: Duration = Duration::from_secs(1);

/// So many lines are kept for a host that does not fetch them. Later ones are lost.
const MOST: usize = 1_024;

/// The lines, once somebody wants them.
#[derive(Debug, Default)]
pub(crate) struct Instants {
    wanted: bool,
    pressed: Option<(Display, Instant)>,
    lines: Vec<String>,
}

impl Instants {
    /// From now on they are told.
    pub(crate) const fn begin(&mut self) {
        self.wanted = true;
    }

    pub(crate) const fn is_wanted(&self) -> bool {
        self.wanted
    }

    /// A hand was on a control of `on`, and the deck hears of it now.
    pub(crate) fn hand(&mut self, on: Display, moved: &Hand) {
        if self.wanted && matches!(moved.movement, Movement::Press | Movement::Turn(_)) {
            let heard = Stamp::now();
            self.pressed = Some((on, Instant::now()));
            let (control, name) = (moved.control, name(on));
            self.tell(heard, &format!("key {control:?} heard on the {name}"));
        }
    }

    /// Whether what `on` does now may come of a key.
    pub(crate) fn follows(&self, on: Display) -> bool {
        let pressed = self.pressed.filter(|(display, _)| *display == on);
        self.wanted && pressed.is_some_and(|(_, at)| at.elapsed() < FOLLOWS)
    }

    /// The deck has just taken the step of this number, with what the crew had done until then.
    pub(crate) fn step(&mut self, on: Display, steps: Option<u64>) {
        if let Some(steps) = steps
            && self.follows(on)
        {
            let line = format!("step {steps} taken on the {}", name(on));
            self.tell(Stamp::now(), &line);
        }
    }

    /// `on` has just been asked for a picture, which `began` then. It is told if it is not `before`.
    pub(crate) fn picture(
        &mut self,
        on: Display,
        began: Stamp,
        before: Option<u64>,
        now: &Shown<'_>,
    ) {
        let ready = Stamp::now();
        let Shown::Picture { number, steps, .. } = now else {
            return;
        };
        if before != Some(*number) && self.follows(on) {
            let what = format!("picture {number} of step {steps}");
            let name = name(on);
            self.tell(began, &format!("{what} begun for the {name}"));
            self.tell(ready, &format!("{what} read back for the {name}"));
        }
    }

    /// A picture went to the cockpit.
    pub(crate) fn sent(&mut self, sent: &Sent) {
        let on = match sent.place {
            Place::LEFT => Display::Flight,
            Place::RIGHT => Display::MultiFunction,
            _ => return,
        };
        if self.follows(on) {
            let (deck, link, name) = (sent.deck, sent.link, name(on));
            let what = format!("picture {deck} as {link}");
            self.tell(sent.began, &format!("{what} begun to send for the {name}"));
            self.tell(sent.ended, &format!("{what} sent for the {name}"));
        }
    }

    /// The lines since the last call.
    pub(crate) fn take(&mut self) -> Vec<String> {
        std::mem::take(&mut self.lines)
    }

    fn tell(&mut self, at: Stamp, what: &str) {
        if self.lines.len() < MOST {
            self.lines.push(format!("instant {at} {what}"));
        }
    }
}

/// As the plugin calls it.
const fn name(on: Display) -> &'static str {
    match on {
        Display::Flight => "left display",
        Display::MultiFunction => "right display",
    }
}

/// The number of a picture.
pub(crate) const fn number(shown: &Shown<'_>) -> Option<u64> {
    match shown {
        Shown::Dark => None,
        Shown::Picture { number, .. } => Some(*number),
    }
}

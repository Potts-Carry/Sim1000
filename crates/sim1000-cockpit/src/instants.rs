// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! When the deck heard a key and what it did until the picture was sent, for whoever measures how long a
//! deck takes to answer. The plugin in the cockpit tells the same of its side, by the same clock.
//!
//! Each line begins with `instant` and the [`Stamp`], and names the picture by its number in the deck, and
//! by the one in the link once it is sent. A line may come later than one for a later instant.
//!
//! What begins soon after a key is followed to its end, however long that takes, since the slow answers are
//! those that are looked for.

#[cfg(test)]
mod tests;

use std::collections::VecDeque;
use std::time::Duration;

use cockpit_link::{Hand, Movement, Place};
use cockpit_screen::{Sent, Stamp};
use sim_glass_screen::Shown;
use sim1000_avionics::softkeys::Display;

/// What begins this long after a key is told, on the display that the key belongs to.
const FOLLOWS: Duration = Duration::from_secs(1);

/// So many lines are kept for a host that does not fetch them. Later ones are lost.
const MOST: usize = 1_024;

/// So many pictures of a display are followed at once. That is more than come in the time after a key.
const MOST_PICTURES: usize = 64;

/// What was told of a display and has not come to its end.
#[derive(Debug, Default)]
struct Followed {
    /// The last step, until a picture shows it or is found to show it already.
    step: Option<u64>,
    /// The pictures that were neither sent nor replaced, from the oldest.
    pictures: VecDeque<u64>,
}

/// The lines, once somebody wants them.
#[derive(Debug, Default)]
pub(crate) struct Instants {
    wanted: bool,
    pressed: Option<(Display, Stamp)>,
    left: Followed,
    right: Followed,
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

    /// A hand was on a control of `on`, and the deck `heard` of it then.
    pub(crate) fn hand(&mut self, on: Display, moved: &Hand, heard: Stamp) {
        if self.wanted && matches!(moved.movement, Movement::Press | Movement::Turn(_)) {
            self.pressed = Some((on, heard));
            let (control, name) = (moved.control, name(on));
            self.tell(heard, &format!("key {control:?} heard on the {name}"));
        }
    }

    /// Whether what `on` begins `at` this instant may come of a key. It does not when the clock was set back.
    fn follows(&self, on: Display, at: Stamp) -> bool {
        let pressed = self.pressed.filter(|(display, _)| *display == on);
        let since = pressed.and_then(|(_, heard)| at.0.duration_since(heard.0).ok());
        self.wanted && since.is_some_and(|since| since < FOLLOWS)
    }

    const fn followed(&mut self, on: Display) -> &mut Followed {
        match on {
            Display::Flight => &mut self.left,
            Display::MultiFunction => &mut self.right,
        }
    }

    /// The deck took the step of this number `at` this instant, with what the crew had done until then.
    pub(crate) fn step(&mut self, on: Display, steps: Option<u64>, at: Stamp) {
        if let Some(steps) = steps
            && self.follows(on, at)
        {
            self.followed(on).step = Some(steps);
            self.tell(at, &format!("step {steps} taken on the {}", name(on)));
        }
    }

    /// `on` was asked for a picture, which `began` and was `ready` then. It is told if it is not `before`.
    pub(crate) fn picture(
        &mut self,
        on: Display,
        [began, ready]: [Stamp; 2],
        before: Option<u64>,
        now: &Shown<'_>,
    ) {
        let step = &mut self.followed(on).step;
        let Shown::Picture { number, steps, .. } = now else {
            *step = None;
            return;
        };
        let shows_step = step.take_if(|step| *step <= *steps).is_some();
        if before != Some(*number) && (shows_step || self.follows(on, began)) {
            let what = format!("picture {number} of step {steps}");
            let name = name(on);
            self.tell(began, &format!("{what} begun for the {name}"));
            self.tell(ready, &format!("{what} read back for the {name}"));
            let pictures = &mut self.followed(on).pictures;
            pictures.push_back(*number);
            if pictures.len() > MOST_PICTURES
                && let Some(oldest) = pictures.pop_front()
            {
                self.tell(ready, &format!("picture {oldest} given up for the {name}"));
            }
        }
    }

    /// A picture went to the cockpit. Those before it that did not go never will, since the link takes the
    /// newest. The one that went in the place of such a picture is told as well: it is what the crew sees.
    pub(crate) fn sent(&mut self, sent: &Sent) {
        let on = match sent.place {
            Place::LEFT => Display::Flight,
            Place::RIGHT => Display::MultiFunction,
            _ => return,
        };
        let (deck, link, name) = (sent.deck, sent.link, name(on));
        let mut replaced = Vec::new();
        let pictures = &mut self.followed(on).pictures;
        let mut is_followed = false;
        while let Some(picture) = pictures.pop_front_if(|picture| *picture <= deck) {
            is_followed = true;
            if picture != deck {
                replaced.push(picture);
            }
        }
        for picture in replaced {
            let line = format!("picture {picture} never sent, but {deck}, for the {name}");
            self.tell(sent.began, &line);
        }
        if is_followed {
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

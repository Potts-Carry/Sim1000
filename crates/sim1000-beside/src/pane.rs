// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the flight and the windows beside it hand to each other.

use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use cockpit_screen::STALE;
use sim_glass_screen::Shown;
use sim1000_avionics::deck::Hand;
use sim1000_avionics::softkeys::Display;

/// A picture for the window.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Picture {
    /// Width and height, pixels.
    pub size: [u32; 2],
    /// Four bytes for each pixel, in rows from the top left.
    pub rgba: Vec<u8>,
}

/// What the window has to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum News {
    /// Nothing: it shows what there is to show.
    Same,
    /// The display is dark.
    Dark,
    /// There is a new picture.
    Picture(Picture),
}

/// What is there for the window of one display.
#[derive(Debug, Default)]
struct Glass {
    /// Whether anybody looks at it.
    has_window: bool,
    /// The number of the picture that was put here last; none while the display is dark.
    number: Option<u64>,
    /// The step count of the last picture seen.
    steps: Option<u64>,
    /// When the current step count was last vouched for (or seen while paused).
    vouched_at: Option<Duration>,
    news: Option<News>,
}

#[derive(Debug, Default)]
struct Shared {
    /// From the left.
    glasses: [Glass; 2],
    hands: Vec<Hand>,
    /// The display on the screen of the only hardware unit.
    lone: Option<Display>,
    is_closed: bool,
}

impl Shared {
    const fn glass(&mut self, which: Display) -> &mut Glass {
        let [left, right] = &mut self.glasses;
        match which {
            Display::Flight => left,
            Display::MultiFunction => right,
        }
    }
}

/// The place where the flight leaves pictures and the windows leave what the crew does. Neither waits for
/// the other: a picture that was not fetched is replaced by the next one.
#[derive(Debug)]
pub struct Pane(Mutex<Shared>);

impl Pane {
    /// These displays have a window. Of the others nothing is copied.
    #[must_use]
    pub fn new(windows: &[Display]) -> Self {
        let mut shared = Shared::default();
        for which in windows {
            shared.glass(*which).has_window = true;
        }
        Self(Mutex::new(shared))
    }

    /// Whoever died with it in hand left it whole: nothing in here takes two steps to change.
    fn shared(&self) -> MutexGuard<'_, Shared> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Leaves what a display shows at `now`, if it is something else than before, and blanks a picture whose
    /// step count has stopped advancing for [`STALE`] while not paused.
    pub fn show(&self, which: Display, shown: Shown<'_>, is_paused: bool, now: Duration) {
        let mut shared = self.shared();
        let glass = shared.glass(which);
        if !glass.has_window {
            return;
        }
        match shown {
            Shown::Dark => {
                glass.steps = None;
                glass.vouched_at = None;
                if glass.number.take().is_some() {
                    glass.news = Some(News::Dark);
                }
            }
            Shown::Picture {
                size,
                rgba,
                number,
                steps,
            } => {
                if (is_paused && glass.number.is_some()) || glass.steps != Some(steps) {
                    glass.steps = Some(steps);
                    glass.vouched_at = Some(now);
                }
                let stale = glass
                    .vouched_at
                    .is_some_and(|at| now.saturating_sub(at) >= STALE);
                if stale {
                    if glass.number.take().is_some() {
                        glass.news = Some(News::Dark);
                    }
                } else if glass.number.replace(number) != Some(number) {
                    glass.news = Some(News::Picture(Picture {
                        size,
                        rgba: rgba.to_vec(),
                    }));
                }
            }
        }
    }

    /// Fetches what is new for the window of a display.
    pub fn news(&self, which: Display) -> News {
        let news = self.shared().glass(which).news.take();
        news.unwrap_or(News::Same)
    }

    /// The window of a display is a new one, so it gets the picture that is there once more.
    pub fn show_again(&self, which: Display) {
        self.shared().glass(which).number = None;
    }

    /// The screen of a hardware unit shows this display, and there is no other unit. None: there is none, or both.
    pub fn tell_lone(&self, which: Option<Display>) {
        self.shared().lone = which;
    }

    /// The display on the screen of a hardware unit that is the only one.
    #[must_use]
    pub fn lone(&self) -> Option<Display> {
        self.shared().lone
    }

    /// Leaves what the crew did in a window.
    pub fn work(&self, hand: Hand) {
        self.shared().hands.push(hand);
    }

    /// Fetches what the crew did in the windows.
    pub fn hands(&self) -> Vec<Hand> {
        std::mem::take(&mut self.shared().hands)
    }

    /// Ends the flight and the windows.
    pub fn close(&self) {
        self.shared().is_closed = true;
    }

    /// Whether it ends.
    #[must_use]
    pub fn is_closed(&self) -> bool {
        self.shared().is_closed
    }
}

#[cfg(test)]
mod tests;

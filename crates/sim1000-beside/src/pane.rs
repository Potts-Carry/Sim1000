// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the flight and the window beside it hand to each other.

use std::sync::{Mutex, MutexGuard, PoisonError};

use sim_glass_screen::Shown;
use sim1000_avionics::deck::Hand;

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

#[derive(Debug, Default)]
struct Shared {
    /// The number of the picture that was put here last; none while the display is dark.
    number: Option<u64>,
    news: Option<News>,
    hands: Vec<Hand>,
    is_closed: bool,
}

/// The place where the flight leaves pictures and the window leaves what the crew does. Neither waits for
/// the other: a picture that was not fetched is replaced by the next one.
#[derive(Debug)]
pub struct Pane {
    /// Whether anybody looks at it.
    has_window: bool,
    shared: Mutex<Shared>,
}

impl Pane {
    /// Without a window nothing is copied.
    #[must_use]
    pub fn new(has_window: bool) -> Self {
        Self {
            has_window,
            shared: Mutex::default(),
        }
    }

    /// Whoever died with it in hand left it whole: nothing in here takes two steps to change.
    fn shared(&self) -> MutexGuard<'_, Shared> {
        self.shared.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Leaves what the display shows, if it is something else than before.
    pub fn show(&self, shown: Shown<'_>) {
        if !self.has_window {
            return;
        }
        let mut shared = self.shared();
        match shown {
            Shown::Dark => {
                if shared.number.take().is_some() {
                    shared.news = Some(News::Dark);
                }
            }
            Shown::Picture {
                size, rgba, number, ..
            } => {
                if shared.number.replace(number) != Some(number) {
                    shared.news = Some(News::Picture(Picture {
                        size,
                        rgba: rgba.to_vec(),
                    }));
                }
            }
        }
    }

    /// Fetches what is new for the window.
    pub fn news(&self) -> News {
        self.shared().news.take().unwrap_or(News::Same)
    }

    /// Leaves what the crew did in the window.
    pub fn work(&self, hand: Hand) {
        self.shared().hands.push(hand);
    }

    /// Fetches what the crew did in the window.
    pub fn hands(&self) -> Vec<Hand> {
        std::mem::take(&mut self.shared().hands)
    }

    /// Ends the flight and the window.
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

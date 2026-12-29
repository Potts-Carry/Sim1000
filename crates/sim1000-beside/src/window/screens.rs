// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Which screen each display fills.

use std::num::NonZeroUsize;
use std::time::{Duration, Instant};

use sim1000_avionics::softkeys::Display;
use sim1000_cockpit::OWN_SIZE;
use winit::event_loop::ActiveEventLoop;
use winit::monitor::MonitorHandle;

/// How long the screens have to stay as they are before the displays are given others: a system that finds a new one
/// changes them one after another.
const SETTLES: Duration = Duration::from_secs(1);

/// A screen of this computer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Screen {
    /// Its left upper corner among the others.
    pub(super) at: [i32; 2],
    /// Pixels.
    pub(super) size: [u32; 2],
    /// The one with which the user works.
    pub(super) is_main: bool,
}

impl Screen {
    /// What the window system says of one.
    pub(super) fn of(monitor: &MonitorHandle, is_main: bool) -> Self {
        let position: [i32; 2] = monitor.position().into();
        // On a Mac each position is multiplied by the scale of its own screen, so that those of two screens cannot be
        // compared.
        let scale = if cfg!(target_os = "macos") {
            monitor.scale_factor()
        } else {
            1.0
        };
        Self {
            at: position.map(|along| (f64::from(along) / scale).round() as i32),
            size: monitor.size().into(),
            is_main,
        }
    }

    /// Those of this computer, as the window system says it now.
    pub(super) fn all(event_loop: &ActiveEventLoop) -> Vec<(MonitorHandle, Self)> {
        let main = event_loop.primary_monitor();
        let monitors = event_loop.available_monitors();
        let all = monitors.map(|monitor| {
            let screen = Self::of(&monitor, main.as_ref() == Some(&monitor));
            (monitor, screen)
        });
        all.collect()
    }

    /// Whether it has the form of a display, as the screens of the hardware units have.
    pub(super) fn is_of_a_unit(&self) -> bool {
        let ([width, height], [across, down]) = (self.size, OWN_SIZE);
        height > 0 && u64::from(width) * u64::from(down) == u64::from(height) * u64::from(across)
    }
}

/// Notices when the screens are no longer those that the displays were given.
#[derive(Debug, Default)]
pub(super) struct Watch {
    given: Vec<Screen>,
    /// When it looked last, and what was there.
    last: Option<(Instant, Vec<Screen>)>,
}

impl Watch {
    /// The displays were given screens out of `all`.
    pub(super) fn given(&mut self, all: Vec<Screen>) {
        self.given = all;
        self.last = None;
    }

    /// Whether others are there `now` and have settled. It asks for `all` once in that time.
    pub(super) fn is_over(&mut self, now: Instant, all: impl FnOnce() -> Vec<Screen>) -> bool {
        let is_early = |(at, _): &(Instant, _)| now.saturating_duration_since(*at) < SETTLES;
        if self.last.as_ref().is_some_and(is_early) {
            return false;
        }
        let all = all();
        let before = self.last.take().is_some_and(|(_, before)| before == all);
        let is_over = before && all != self.given;
        self.last = Some((now, all));
        is_over
    }
}

/// What the user wants of the screens.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Wish {
    /// The numbers of the screens for the displays, from the left, from 1 on. None: the program finds one.
    pub named: [Option<NonZeroUsize>; 2],
    /// The display of a hardware unit that is the only one. None: that goes by where it stands.
    pub lone: Option<Display>,
}

impl Wish {
    /// Where in `all` the screen is that is named for this display, if it is there.
    fn screen_for(&self, all: &[Screen], which: Display) -> Option<usize> {
        let [left, right] = self.named;
        let named = match which {
            Display::Flight => left,
            Display::MultiFunction => right,
        };
        named
            .map(|number| number.get().wrapping_sub(1))
            .filter(|place| *place < all.len())
    }

    /// The places in `all` of the screens for these displays; none when there are not enough of them. A display for
    /// which none is named, or one that is not there, has what [`places`] gives it of the others.
    pub(super) fn places(&self, all: &[Screen], displays: &[Display]) -> Option<Vec<usize>> {
        let named = displays.iter().map(|which| self.screen_for(all, *which));
        let named: Vec<_> = named.collect();
        let free = (0..all.len()).filter(|place| !named.contains(&Some(*place)));
        let (free, screens): (Vec<_>, Vec<_>) = free
            .filter_map(|place| Some((place, *all.get(place)?)))
            .unzip();
        let others = displays.iter().zip(&named);
        let others = others.filter_map(|(which, named)| named.is_none().then_some(*which));
        let others: Vec<_> = others.collect();
        let mut found = if others.is_empty() {
            Vec::new()
        } else {
            places(&screens, &others, self.lone)?
        }
        .into_iter();
        let all = named.into_iter();
        all.map(|named| named.or_else(|| free.get(found.next()?).copied()))
            .collect()
    }
}

/// The numbers of the screens in `all` for these displays; none when there are not enough of them.
///
/// The display on the left gets the screen that is further to the left. The screens of hardware units come before all
/// others, and the one with which the user works comes last. If there is only one hardware unit and two displays, it
/// has the one that is `lone`, if any is, wherever it stands: its keys work that one.
fn places(all: &[Screen], displays: &[Display], lone: Option<Display>) -> Option<Vec<usize>> {
    let mut order: Vec<_> = all.iter().enumerate().collect();
    order.sort_by_key(|(_, screen)| (!screen.is_of_a_unit(), screen.is_main, screen.at));
    let units = order
        .iter()
        .filter(|(_, screen)| screen.is_of_a_unit())
        .count();
    // With both units there, one display alone still belongs on its own of the two.
    order.truncate(displays.len().max(units.min(Display::ALL.len())));
    // Among screens of one kind this is the same for all.
    let goes_right = |screen: &Screen| match lone {
        Some(Display::Flight) => !screen.is_of_a_unit(),
        Some(Display::MultiFunction) => screen.is_of_a_unit(),
        None => false,
    };
    order.sort_by_key(|(_, screen)| (goes_right(screen), screen.at));
    let last = order.len().checked_sub(1)?;
    let mine = displays.iter().map(|which| match which {
        Display::Flight => order.first(),
        Display::MultiFunction => order.get(last),
    });
    if order.len() < displays.len() {
        return None;
    }
    mine.map(|place| place.map(|(number, _)| *number)).collect()
}

#[cfg(test)]
mod tests;

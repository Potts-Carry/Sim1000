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
/// changes them one after another. Basis: assumed.
pub(super) const SETTLES: Duration = Duration::from_secs(1);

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

/// What there is to see of the screens at one time.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Look {
    pub(super) all: Vec<Screen>,
    /// Each window is on the screen that it was made for.
    pub(super) are_at_home: bool,
}

/// Notices when the displays are no longer on the screens that they were given.
#[derive(Debug, Default)]
pub(super) struct Watch {
    given: Vec<Screen>,
    /// The windows were on their screens at some time since. On a system that puts them elsewhere, or does not say
    /// where they are, they would be made anew for ever.
    were_at_home: bool,
    /// When it looked last, and what was there.
    last: Option<(Instant, Look)>,
}

impl Watch {
    /// The displays were given screens out of `all`.
    pub(super) fn given(&mut self, all: Vec<Screen>) {
        *self = Self {
            given: all,
            ..Self::default()
        };
    }

    /// Whether others are there `now`, or the windows were moved to others, and all that has settled. It takes a `look`
    /// once in that time. A screen that was away for a moment is there again, but its window is not on it.
    pub(super) fn is_over(&mut self, now: Instant, look: impl FnOnce() -> Look) -> bool {
        let is_early = |(at, _): &(Instant, _)| now.saturating_duration_since(*at) < SETTLES;
        if self.last.as_ref().is_some_and(is_early) {
            return false;
        }
        let look = look();
        let has_settled = self.last.take().is_some_and(|(_, before)| before == look);
        let have_gone = self.were_at_home && !look.are_at_home;
        self.were_at_home |= look.are_at_home;
        let is_over = has_settled && (have_gone || look.all != self.given);
        self.last = Some((now, look));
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

/// The numbers of the screens in `all` for these displays; none when there are not enough of them.
///
/// The display on the left gets the screen that is further to the left. The screens of hardware units come before all
/// others, and the one with which the user works comes last. If there is only one hardware unit and two displays, it
/// has the one that is `lone`, if any is, wherever it stands: its keys work that one.
pub(super) fn places(
    all: &[Screen],
    displays: &[Display],
    lone: Option<Display>,
) -> Option<Vec<usize>> {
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
pub(super) mod tests;

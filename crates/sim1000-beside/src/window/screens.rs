// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Which screen each display fills.

use sim1000_avionics::softkeys::Display;
use sim1000_cockpit::OWN_SIZE;
use winit::monitor::MonitorHandle;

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

    /// Whether it has the form of a display, as the screens of the hardware units have.
    pub(super) fn is_of_a_unit(&self) -> bool {
        let ([width, height], [across, down]) = (self.size, OWN_SIZE);
        height > 0 && u64::from(width) * u64::from(down) == u64::from(height) * u64::from(across)
    }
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
mod tests;

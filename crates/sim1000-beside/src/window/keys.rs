// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the keys of a keyboard do in a window.

use sim1000_avionics::unit::Act;
use winit::event::ElementState;
use winit::keyboard::{Key, NamedKey};

/// Whether a key ends the program. A display that fills its screen has nothing else to close it with.
pub(super) fn ends(fills: bool, key: &Key) -> bool {
    fills && *key == Key::Named(NamedKey::Escape)
}

/// What a key does that goes down or up. Only a knob turns on while its key is held.
pub(super) fn moved(key: &Key, state: ElementState, is_repeated: bool) -> Option<Act> {
    let act = act(key)?;
    let turns = matches!(
        act,
        Act::AltimeterSetting(_) | Act::LargeFms(_) | Act::SmallFms(_)
    );
    match state {
        ElementState::Pressed => (turns || !is_repeated).then_some(act),
        ElementState::Released => (act == Act::Clear).then_some(Act::ClearReleased),
    }
}

/// What a key of the keyboard does.
pub(super) fn act(key: &Key) -> Option<Act> {
    let key = match key {
        Key::Named(key) => key,
        Key::Character(letter) if letter.eq_ignore_ascii_case("m") => return Some(Act::Menu),
        Key::Character(letter) if letter.eq_ignore_ascii_case("p") => return Some(Act::FlightPlan),
        _ => return None,
    };
    Some(match key {
        NamedKey::F1 => Act::Softkey(1),
        NamedKey::F2 => Act::Softkey(2),
        NamedKey::F3 => Act::Softkey(3),
        NamedKey::F4 => Act::Softkey(4),
        NamedKey::F5 => Act::Softkey(5),
        NamedKey::F6 => Act::Softkey(6),
        NamedKey::F7 => Act::Softkey(7),
        NamedKey::F8 => Act::Softkey(8),
        NamedKey::F9 => Act::Softkey(9),
        NamedKey::F10 => Act::Softkey(10),
        NamedKey::F11 => Act::Softkey(11),
        NamedKey::F12 => Act::Softkey(12),
        NamedKey::ArrowUp => Act::AltimeterSetting(1),
        NamedKey::ArrowDown => Act::AltimeterSetting(-1),
        NamedKey::ArrowRight => Act::LargeFms(1),
        NamedKey::ArrowLeft => Act::LargeFms(-1),
        NamedKey::PageDown => Act::SmallFms(1),
        NamedKey::PageUp => Act::SmallFms(-1),
        NamedKey::Home => Act::PushFms,
        NamedKey::Enter => Act::Enter,
        NamedKey::Backspace => Act::Clear,
        _ => return None,
    })
}

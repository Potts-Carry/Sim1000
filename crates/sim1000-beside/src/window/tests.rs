// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use super::*;

/// The softkey under a pixel of a window of this size.
fn softkey(window: [u32; 2], at: [f64; 2]) -> Option<u8> {
    place(window, at).and_then(softkey_at)
}

#[test]
fn a_softkey_is_pressed_by_its_label_whatever_the_window_is() {
    assert_eq!(softkey([1024, 768], [40.0, 755.0]), Some(1));
    assert_eq!(softkey([2048, 1536], [80.0, 1510.0]), Some(1));
    // A wide window: the display is in the middle, and there is nothing beside it.
    assert_eq!(softkey([2048, 768], [552.0, 755.0]), Some(1));
    assert_eq!(softkey([2048, 768], [1500.0, 755.0]), Some(12));
    assert_eq!(softkey([2048, 768], [40.0, 755.0]), None);
    // A high one: there is nothing below it.
    assert_eq!(softkey([1024, 1536], [40.0, 1139.0]), Some(1));
    assert_eq!(softkey([1024, 1536], [40.0, 1500.0]), None);
    // One that was put away.
    assert_eq!(softkey([0, 0], [0.0, 0.0]), None);
}

#[test]
fn the_function_keys_are_the_softkeys_and_the_arrows_the_knobs() {
    let named = |key| act(&Key::Named(key));
    assert_eq!(named(NamedKey::F1), Some(Act::Softkey(1)));
    assert_eq!(named(NamedKey::F12), Some(Act::Softkey(12)));
    assert_eq!(named(NamedKey::ArrowUp), Some(Act::AltimeterSetting(1)));
    assert_eq!(named(NamedKey::ArrowDown), Some(Act::AltimeterSetting(-1)));
    assert_eq!(named(NamedKey::ArrowRight), Some(Act::LargeFms(1)));
    assert_eq!(named(NamedKey::ArrowLeft), Some(Act::LargeFms(-1)));
    assert_eq!(named(NamedKey::PageDown), Some(Act::SmallFms(1)));
    assert_eq!(named(NamedKey::PageUp), Some(Act::SmallFms(-1)));
    assert_eq!(named(NamedKey::Enter), None);
    assert_eq!(act(&Key::Character("1".into())), None);
}

// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The softkeys of the engine strip, pressed on the multi-function display.

use super::*;

/// The labels by slot, the first slot first; blank where there is no key.
fn slots(tried: &Tried) -> [&'static str; 12] {
    let keys = tried.unit.shown().softkeys;
    keys.map(|key| key.map_or("", |key| key.label))
}

/// Presses the keys in these slots, one after another.
fn press(tried: &mut Tried, keys: &[u8]) {
    for key in keys {
        tried.after(STEP, &[Act::Softkey(*key)]);
    }
}

/// [2: EIS-002] [2: SYS-214, SYS-215, SYS-418]
#[test]
fn the_engine_key_brings_the_pages_of_the_strip() {
    let mut tried = Tried::new();
    let page = |tried: &Tried| tried.unit.shown().engine.page;
    assert_eq!(slots(&tried)[0], "Engine");
    press(&mut tried, &[1]);
    assert_eq!(page(&tried), StripPage::Engine);
    press(&mut tried, &[2]);
    assert_eq!(page(&tried), StripPage::Lean);
    let shown = slots(&tried);
    for (slot, label) in [
        (1, "Engine"),
        (2, "Lean"),
        (3, "System"),
        (7, "CYL SLCT"),
        (8, "Assist"),
        (11, "Back"),
    ] {
        assert_eq!(shown[slot - 1], label, "{shown:?}");
    }
    press(&mut tried, &[3]);
    assert_eq!(page(&tried), StripPage::System);
    // The default page of the engine, from either of the two others.
    press(&mut tried, &[1]);
    assert_eq!(page(&tried), StripPage::Engine);
    press(&mut tried, &[2, 1]);
    assert_eq!(page(&tried), StripPage::Engine);
}

/// [2: SYS-220, SYS-221, SYS-222, SYS-223, SYS-224, SYS-225, SYS-226] [2: SYS-219]
#[test]
fn the_keys_of_the_totalizer_step_set_and_reset_the_fuel() {
    let mut tried = Tried::new();
    tried.counted.fuel.flow(8.0, Duration::from_secs(3_600));
    press(&mut tried, &[1, 3, 8]);
    let shown = slots(&tried);
    let wanted = ["-10 GAL", "-1 GAL", "+1 GAL", "+10 GAL", "35 GAL", "53 GAL"];
    assert_eq!(shown[..6], wanted);
    assert_eq!(shown[10], "Back");
    for (slot, remaining) in [
        (6, 53.0),
        (5, 35.0),
        (4, 45.0),
        (3, 46.0),
        (1, 36.0),
        (2, 35.0),
    ] {
        press(&mut tried, &[slot]);
        assert_eq!(tried.counted.fuel.remaining(), remaining, "{slot}");
    }
    assert_eq!(tried.counted.fuel.used(), 8.0);
    // Back to the keys of the system, whose seventh one resets both.
    press(&mut tried, &[11, 7]);
    assert_eq!(tried.counted.fuel.remaining(), 0.0);
    assert_eq!(tried.counted.fuel.used(), 0.0);
}

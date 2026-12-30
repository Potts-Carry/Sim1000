// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use super::*;

/// [2: SYS-097] [2: SYS-098] [2: SYS-455]
#[test]
fn each_key_puts_the_cursor_into_its_box_and_either_ring_goes_through_it() {
    let mut aircraft = Aircraft::new();
    assert_eq!((aircraft.cursor(), aircraft.lit()), (None, Vec::new()));
    for ring in [Act::LargeFms, Act::SmallFms] {
        aircraft.step(&[UNITS]);
        assert_eq!(aircraft.cursor(), Some(Cursor::Unit(0)));
        assert_eq!(aircraft.lit(), ["LRU"]);
        aircraft.step(&[ring(3)]);
        assert_eq!(aircraft.cursor(), Some(Cursor::Unit(3)));
        aircraft.step(&[ring(-9)]);
        assert_eq!(aircraft.cursor(), Some(Cursor::Unit(0)));
        aircraft.step(&[FRAME, ring(2)]);
        assert_eq!(aircraft.cursor(), Some(Cursor::Airframe(2)));
        assert_eq!(aircraft.lit(), ["ARFRM"]);
        aircraft.step(&[ring(9)]);
        assert_eq!(aircraft.cursor(), Some(Cursor::Airframe(5)));
        aircraft.step(&[DATABASES, ring(1)]);
        assert_eq!(aircraft.cursor(), Some(Cursor::Database(1)));
        assert_eq!(aircraft.lit(), ["MFD1 DB"]);
    }
    // Neither ring has left the page, and without the cursor they do.
    aircraft.step(&[Act::PushFms]);
    assert_eq!((aircraft.cursor(), aircraft.lit()), (None, Vec::new()));
    // The first click only opens the window with the pages.
    aircraft.step(&[Act::SmallFms(-2)]);
    assert_eq!(aircraft.shown().system, None);
    aircraft.step(&[Act::SmallFms(1)]);
    aircraft.step(&[Act::PushFms]);
    assert_eq!(aircraft.cursor(), Some(Cursor::Unit(0)));
}

/// [2: DBM-013]
#[test]
fn the_cursor_flashes_and_goes_on_with_each_confirmation() {
    let mut aircraft = Aircraft::new();
    // Without the cursor there is nothing to go through.
    aircraft.step(&[Act::Enter]);
    assert_eq!(aircraft.cursor(), None);
    aircraft.step(&[Act::PushFms, Act::Enter]);
    assert_eq!(aircraft.cursor(), Some(Cursor::Unit(1)));
    let dark = |aircraft: &mut Aircraft| {
        aircraft.step(&[]);
        aircraft.page().is_dark
    };
    let two_seconds: Vec<_> = (0..20).map(|_| dark(&mut aircraft)).collect();
    let changes = two_seconds.windows(2).filter(|both| both[0] != both[1]);
    assert!((3..=4).contains(&changes.count()), "{two_seconds:?}");
}

/// What was open is forgotten when the page is left.
///
/// [2: SYS-455]
#[test]
fn the_page_begins_anew_each_time() {
    let mut aircraft = Aircraft::new();
    aircraft.step(&[DATABASES, DATABASES, UNITS, Act::SmallFms(20)]);
    let page = aircraft.page();
    assert_eq!((page.owner, page.units_of), (Owner::Flight, [1, 17]));
    aircraft.step(&[Act::PushFms, Act::SmallFms(-2)]);
    aircraft.step(&[Act::SmallFms(1)]);
    let page = aircraft.page();
    assert_eq!((page.owner, page.cursor), (Owner::MultiFunction, None));
    assert_eq!(page.units_of, [0, 17]);
}

/// The first press selects the box that is there, and each further one the databases of the other display.
///
/// [2: SYS-099] [2: DBM-012]
#[test]
fn the_key_of_the_databases_goes_from_display_to_display() {
    let mut aircraft = Aircraft::new();
    let stands = |aircraft: &Aircraft| (aircraft.page().owner, aircraft.key(6));
    let key = |label, on| Softkey {
        label,
        look: Default::default(),
        bar: Some(on),
        choice: None,
    };
    assert_eq!(
        stands(&aircraft),
        (Owner::MultiFunction, key("MFD1 DB", false))
    );
    for owner in [Owner::MultiFunction, Owner::Flight, Owner::MultiFunction] {
        aircraft.step(&[DATABASES]);
        assert_eq!(stands(&aircraft), (owner, key(owner.key(), true)));
        assert_eq!(aircraft.cursor(), Some(Cursor::Database(0)));
    }
    aircraft.step(&[DATABASES, UNITS]);
    assert_eq!(stands(&aircraft), (Owner::Flight, key("PFD1 DB", false)));
}

/// The options stand in the order of the requirements, the first of them highlighted.
///
/// [2: SYS-101] [2: ANN-060]
#[test]
fn the_menu_has_the_units_and_the_tone() {
    let mut aircraft = Aircraft::new();
    aircraft.step(&[Act::Menu]);
    let menu = aircraft.shown().menu.unwrap();
    let labels: Vec<_> = menu.options().map(|it| it.label).collect();
    assert_eq!(labels, ["Select LRU", "Enable Annunciator Test Mode"]);
    aircraft.step(&[Act::Enter]);
    assert_eq!(aircraft.cursor(), Some(Cursor::Unit(0)));
    assert_eq!(aircraft.deck.sounds().chime, None);
    aircraft.step(&[Act::Menu]);
    aircraft.step(&[Act::SmallFms(1)]);
    // The rings go through the menu, not through the box behind it.
    assert_eq!(aircraft.cursor(), Some(Cursor::Unit(0)));
    aircraft.step(&[Act::Enter]);
    assert_eq!(aircraft.deck.sounds().chime, Some(Chime::Once));
}

/// [2: SYS-100] [2: ANN-060] [2: ANN-356]
#[test]
fn the_tone_is_heard_once_for_each_press() {
    let mut aircraft = Aircraft::new();
    for _ in 0..2 {
        aircraft.step(&[TEST]);
        assert_eq!(aircraft.deck.sounds().chime, Some(Chime::Once));
        assert_eq!(aircraft.lit(), Vec::<&str>::new());
        aircraft.step(&[]);
        assert_eq!(aircraft.deck.sounds().chime, None);
    }
    // On another page there is no such key.
    aircraft.step(&[Act::SmallFms(-1)]);
    aircraft.step(&[TEST]);
    assert_eq!(aircraft.deck.sounds().chime, None);
}

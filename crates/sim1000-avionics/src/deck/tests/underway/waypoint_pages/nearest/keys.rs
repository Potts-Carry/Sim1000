// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The softkeys and the menus of the pages with keys of their own.

use super::*;
use crate::softkeys::levels::Look;

const ILS: [(&str, ApproachGuidance); 1] = [("ILS 33", ApproachGuidance::Ils)];

/// The softkeys of the page by their slots, and which of them can be pressed.
fn strip(crew: &Crew) -> Vec<(usize, &'static str, bool)> {
    let keys = crew.display().softkeys;
    let keys = keys.iter().enumerate();
    let all = keys.filter_map(|(at, key)| {
        let key = key.as_ref()?;
        Some((at.saturating_add(1), key.label, key.look != Look::Subdued))
    });
    // The first and the last ones are those of every page.
    all.filter(|(slot, ..)| (4..=10).contains(slot)).collect()
}

/// The options of the menu, and which of them can be chosen.
fn menu(crew: &mut Crew) -> Vec<(&'static str, bool)> {
    crew.work(&[Act::Menu]);
    let menu = crew.display().menu.unwrap();
    let options = menu.options();
    options
        .map(|option| (option.label, option.is_available))
        .collect()
}

/// An approach cannot be loaded yet, and there are no charts.
///
/// [2: WPT-111] [2: WPT-113 normal] [2: WPT-046 normal] [2: CNS-068 normal]
#[test]
fn the_page_of_the_airports_has_a_key_for_each_box() {
    let mut crew = Crew::new(&[]);
    crew.world.fields[0].approaches = Some(ILS.to_vec());
    crew.open_nearest(AIRPORTS);
    let keys = |crew: &Crew| strip(crew);
    let all = [
        (5, "APT", true),
        (6, "RNWY", true),
        (7, "FREQ", true),
        (8, "APR", true),
        (10, "LD APR", false),
    ];
    assert_eq!(keys(&crew), all);
    let options = [
        ("Select Airport Window", true),
        ("Select Runway Window", true),
        ("Select Frequency Window", true),
        ("Select Approach Window", true),
        ("Load Approach", false),
        ("Charts", false),
    ];
    assert_eq!(menu(&mut crew), options);
    // Of an airport with one runway alone there is nothing to choose but itself.
    let mut crew = Crew::new(&[]);
    crew.world.fields = std::vec![small(1)];
    crew.open_nearest(AIRPORTS);
    let dark = all.map(|(slot, label, _)| (slot, label, label == "APT"));
    assert_eq!(keys(&crew), dark);
    let dark = options.map(|(label, _)| (label, label == "Select Airport Window"));
    assert_eq!(menu(&mut crew), dark);
}

/// [2: WPT-112] [2: WPT-113 normal] [2: CNS-086]
#[test]
fn the_page_of_the_vors_has_two_keys() {
    let mut crew = Crew::new(&[]);
    crew.open_nearest(VORS);
    assert_eq!(strip(&crew), [(5, "VOR", true), (6, "FREQ", true)]);
    let options = [
        ("Select VOR Window", true),
        ("Select Frequency Window", true),
    ];
    assert_eq!(menu(&mut crew), options);
}

/// [2: WPT-047 normal] [2: WPT-083] [2: CNS-062 normal]
#[test]
fn a_softkey_and_an_option_of_the_menu_put_the_cursor_in_the_same_box() {
    let frequency = Place::Frequency(0);
    for (page, key, option, to) in [
        (AIRPORTS, APT, "Select Airport Window", Place::Waypoint),
        (AIRPORTS, RNWY, "Select Runway Window", Place::Runway),
        (AIRPORTS, FREQ, "Select Frequency Window", frequency),
        (AIRPORTS, APR, "Select Approach Window", Place::Approach(0)),
        (VORS, VOR, "Select VOR Window", Place::Waypoint),
        (VORS, ITS_FREQ, "Select Frequency Window", frequency),
    ] {
        let mut crew = Crew::new(&[]);
        crew.world.fields[0].approaches = Some(ILS.to_vec());
        crew.open_nearest(page);
        let (ident, cursor) = crew.at();
        assert_eq!(cursor, None);
        crew.work(&[key]);
        assert_eq!(crew.at(), (ident.clone(), Some(to)), "{option}");
        crew.work(&[Act::PushFms]);
        assert_eq!(crew.at(), (ident.clone(), None), "{option}");
        crew.choose_option(option);
        assert_eq!(crew.at(), (ident, Some(to)), "{option}");
        assert_eq!(crew.display().menu, None);
    }
}

/// Where the list has gone on, the line at the cursor is another one than its place in sight.
///
/// [2: CNS-062 limit]
#[test]
fn of_a_list_that_has_gone_on_the_frequency_at_the_cursor_is_loaded() {
    let mut crew = Crew::new(&[]);
    crew.world.fields[0].frequencies = frequencies(7);
    crew.open_nearest(AIRPORTS);
    crew.work(&[FREQ]);
    for (clicks, place) in [(5, 5), (-2, 3)] {
        crew.work(&[Act::LargeFms(clicks), Act::Enter]);
        assert!(crew.its().above > 0);
        let khz = 118_000 + 25 * place;
        assert_eq!(crew.display().load.unwrap().khz, khz, "{place}");
        crew.work(&[Act::Clear]);
        assert_eq!(crew.at().1, Some(Place::Frequency(place as usize)));
    }
}

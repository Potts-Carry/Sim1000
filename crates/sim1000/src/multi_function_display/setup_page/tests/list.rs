// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use sim_glass::Rgba8;
use sim1000_avionics::data_bar::Item;
use sim1000_avionics::setup::DataBar;

use super::*;

/// What stands over the page while the second field of the bar has this item.
fn over(item: Item, chooses: bool) -> Option<Vec<Seen>> {
    let mut page = page();
    let DataBar(items) = &mut page.setup.data_bar;
    items[1] = item;
    page.cursor = Some(Cursor {
        field: Field::OF_THE_BAR[1],
        chooses,
        ..Cursor::default()
    });
    told(page).get(1).cloned()
}

fn names(seen: &[Seen], colour: Rgba8) -> Vec<String> {
    let all = texts(seen, colour).into_iter();
    all.map(|(word, _)| word).collect()
}

/// [2: MAP-064, MAP-243]
#[test]
fn the_list_of_a_field_is_open_while_something_is_chosen_and_scrolls_with_it() {
    let nothing = over(Item::DesiredTrack, false);
    assert!(nothing.is_none_or(|seen| texts(&seen, WHITE).is_empty()));
    let around = |item| {
        let seen = over(item, true).unwrap();
        assert_eq!(names(&seen, BLACK), [item.name()]);
        assert_eq!(areas(&seen, CYAN).len(), 1);
        names(&seen, WHITE)
    };
    // Eight have room; the chosen one is the fifth of them where the list goes on at both ends.
    assert_eq!(
        around(Item::Bearing),
        ["DEST", "DIS", "DTG", "DTK", "END", "ENR", "ESA"]
    );
    assert_eq!(
        around(Item::FlightTimer),
        ["ENR", "ESA", "ETA", "ETE", "FOB", "FOD", "GS"]
    );
    assert_eq!(
        around(Item::CrossTrack),
        ["GS", "ISA", "MSA", "TAS", "TKE", "TRK", "VSR"]
    );
}

#[test]
fn the_list_is_under_its_field_and_on_the_page() {
    let seen = over(Item::DesiredTrack, true).unwrap();
    let field = DATA_BAR.line(1);
    for (name, [x, y]) in texts(&seen, WHITE) {
        assert!((field.left..field.left + pen::WIDE).contains(&x), "{name}");
        assert!((field.y..768.0 - 40.0).contains(&y), "{name} at {y}");
    }
}

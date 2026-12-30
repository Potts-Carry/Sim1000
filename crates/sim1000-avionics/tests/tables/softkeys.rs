// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use std::collections::{BTreeMap, BTreeSet};

use rows::ids::row_id;
use rows::table::{Row, Table};
use sim1000_avionics::pages::titles;
use sim1000_avionics::softkeys::{Display, Key, Kind, NORMAL, REVERSION, TOP, keys};

use crate::requirements::rows;

mod cited;
mod wording;

/// The pages whose softkeys the table has. To the first of a display most of its softkeys belong.
const NAVIGATION_MAP: &str = "Map - Navigation Map";
const TRAFFIC_MAP: &str = "Map - Traffic Map";
const TERRAIN_SVS: &str = "Map - Terrain-SVS";
const SETUP: &str = "Aux - System Setup 1/2";
const RECEIVERS: &str = "Aux - GPS Status";
const STATUS: &str = "Aux - System Status";
const VERSIONS: &str = "Aux - Databases";
const TRIP: &str = "Aux - Trip Planning";

/// Pages of the multi-function display with keys of their own beside those of the navigation map.
const AIRPORT: &str = "WPT - Airport Information";
const INTERSECTION: &str = "WPT - Intersection Information";
const NDB: &str = "WPT - NDB Information";
const VOR: &str = "WPT - VOR Information";
const VRP: &str = "WPT - VRP Information";
const NEAREST_AIRPORTS: &str = "NRST - Nearest Airports";
const NEAREST_VOR: &str = "NRST - Nearest VOR";
const NEAREST_FREQUENCIES: &str = "NRST - Nearest Frequencies";
const AIRSPACES: &str = "NRST - Nearest Airspaces";
const USER_POINTS: &str = "WPT - User WPT Information";
const FLIGHT_PLAN: &str = "FPL - Active Flight Plan";
const CATALOGUE: &str = "FPL - Flight Plan Catalog";
const STORED: &str = "FPL - Stored Flight Plan";
const CHECKLISTS: &str = "CHKLST - Checklist";

/// Where a strip of softkeys can be seen.
const PLACES: [(Display, &str); 24] = [
    (Display::Flight, NORMAL),
    (Display::Flight, REVERSION),
    (Display::MultiFunction, NAVIGATION_MAP),
    (Display::MultiFunction, TRAFFIC_MAP),
    (Display::MultiFunction, TERRAIN_SVS),
    (Display::MultiFunction, AIRPORT),
    (Display::MultiFunction, INTERSECTION),
    (Display::MultiFunction, NDB),
    (Display::MultiFunction, VOR),
    (Display::MultiFunction, VRP),
    (Display::MultiFunction, NEAREST_AIRPORTS),
    (Display::MultiFunction, NEAREST_VOR),
    (Display::MultiFunction, NEAREST_FREQUENCIES),
    (Display::MultiFunction, AIRSPACES),
    (Display::MultiFunction, USER_POINTS),
    (Display::MultiFunction, TRIP),
    (Display::MultiFunction, SETUP),
    (Display::MultiFunction, RECEIVERS),
    (Display::MultiFunction, STATUS),
    (Display::MultiFunction, VERSIONS),
    (Display::MultiFunction, FLIGHT_PLAN),
    (Display::MultiFunction, CATALOGUE),
    (Display::MultiFunction, STORED),
    (Display::MultiFunction, CHECKLISTS),
];

fn all() -> Vec<Key<'static>> {
    keys().unwrap().map(Result::unwrap).collect()
}

fn place(key: &Key<'_>) -> String {
    let display = key.display.map_or("any", Display::name);
    let page = key.page.unwrap_or("any page");
    let level = key.level.unwrap_or("any level");
    format!("{display}, {page}, {level} {} {}", key.slot, key.label)
}

fn cited<'a>(key: &Key<'_>, table: &'a Table) -> Vec<&'a Row> {
    let row = |id: &str| {
        let row = table.get(&row_id("2", id).unwrap());
        row.unwrap_or_else(|| panic!("{}: no row {id}", place(key)))
    };
    key.rows.split(' ').map(row).collect()
}

/// The keys of a level as a page shows them.
fn strip(all: &[Key<'static>], (display, page): (Display, &str), level: &str) -> Vec<Key<'static>> {
    let there = all.iter().filter(|key| key.is_on(display, page, level));
    there.copied().collect()
}

/// The levels of a page, each with the presses that lead to it from the top.
fn levels(all: &[Key<'static>], page: (Display, &str)) -> BTreeMap<&'static str, usize> {
    let mut depth = BTreeMap::from([(TOP, 0_usize)]);
    let mut next = vec![TOP];
    while let Some(level) = next.pop() {
        for key in strip(all, page, level) {
            let Kind::Level(to) = key.kind else { continue };
            let presses = depth[level].wrapping_add(1);
            if depth.get(to).is_none_or(|known| presses < *known) {
                depth.insert(to, presses);
                next.push(to);
            }
        }
    }
    depth
}

#[test]
fn a_page_is_a_state_of_the_flight_display_or_one_in_the_table_of_pages() {
    let titles: Vec<_> = titles().unwrap().map(Result::unwrap).collect();
    for key in all() {
        let Some(page) = key.page else {
            // Every page of the multi-function display has these at first. The table does not have the
            // others of those pages yet.
            let is_first = key.level == Some(TOP);
            let there = is_first || key.display != Some(Display::MultiFunction);
            assert!(there, "{}", place(&key));
            continue;
        };
        let there = match key.display.expect("a page of no display") {
            Display::Flight => [NORMAL, REVERSION].contains(&page),
            Display::MultiFunction => titles.iter().any(|title| {
                // One with keys of its own under one of its titles goes by that.
                let names = [title.page, title.title];
                names
                    .map(|name| format!("{} - {name}", title.group.name()))
                    .contains(&page.to_owned())
            }),
        };
        assert!(there, "{}", place(&key));
    }
}

/// The first requirement is the one of the key itself; another may be there for what the key does
/// with some option.
#[test]
fn the_first_requirement_has_the_option_of_the_key() {
    let table = rows();
    for key in all() {
        let gear = key
            .needs
            .map_or("std".into(), |option| format!("opt: {option}"));
        let first = &cited(&key, &table)[0].gear;
        assert_eq!(*first, gear, "{}", place(&key));
    }
}

/// Which of the two is there follows from what they need, so they must not need the same. The one page that says it
/// itself is that with the databases of either display.
#[test]
fn two_keys_in_one_slot_need_different_options() {
    let all = all();
    for page in PLACES {
        for level in levels(&all, page).keys() {
            let strip = strip(&all, page, level);
            for (at, key) in strip.iter().enumerate() {
                let by_page = page.1 == STATUS && key.label.ends_with(" DB");
                let same = |other: &&Key<'_>| {
                    !by_page && (other.slot, other.needs) == (key.slot, key.needs)
                };
                let twice = strip[at + 1..].iter().find(same).map(place);
                assert_eq!(twice, None, "beside {}", place(key));
            }
        }
    }
}

#[test]
fn every_key_is_reached_from_the_top_of_a_page() {
    let all = all();
    let reached = |key: &Key<'_>| {
        PLACES.into_iter().any(|(display, page)| {
            let levels = levels(&all, (display, page));
            levels.keys().any(|level| key.is_on(display, page, level))
        })
    };
    for key in &all {
        assert!(reached(key), "{}", place(key));
    }
}

/// A key opens the level of its own name, or it is the one way back to the level with the key that
/// opened its own.
#[test]
fn every_level_has_keys_and_but_for_the_top_one_way_back() {
    let all = all();
    for page in PLACES {
        let levels = levels(&all, page);
        for (level, presses) in &levels {
            let strip = strip(&all, page, level);
            let own = strip.iter().any(|key| key.level.is_some());
            assert!(own, "{page:?}: no keys in {level}");
            let mut back = 0;
            for key in &strip {
                let Kind::Level(to) = key.kind else { continue };
                if to != key.label {
                    let above = levels[to].wrapping_add(1) == *presses;
                    let opens =
                        |key: &Key<'_>| key.kind == Kind::Level(level) && key.label == *level;
                    let from = self::strip(&all, page, to).iter().any(opens);
                    assert!(above && from, "{page:?}: {}", place(key));
                    back += 1;
                }
            }
            assert_eq!(back, usize::from(*level != TOP), "{page:?}: {level}");
        }
    }
}

#[test]
fn the_flight_display_keeps_its_last_keys() {
    let all = all();
    for page in PLACES.into_iter().filter(|(on, _)| *on == Display::Flight) {
        for level in levels(&all, page).into_keys() {
            let strip = strip(&all, page, level);
            let at = |slot| -> Vec<_> {
                let there = strip.iter().filter(|key| key.slot == slot);
                there.map(|key| key.label).collect()
            };
            assert_eq!(at(12), ["Alerts"], "{page:?} {level}");
            let eleventh = if level == TOP { "Nearest" } else { "Back" };
            assert_eq!(at(11), [eleventh], "{page:?} {level}");
            let ident = [TOP, "XPDR", "Code"].contains(&level);
            assert_eq!(at(9) == ["Ident"], ident, "{page:?} {level}");
        }
    }
}

#[test]
fn reversion_puts_the_engine_strip_first_and_drops_the_traffic_map() {
    let all = all();
    let first = |page| -> Vec<_> {
        let strip = strip(&all, (Display::Flight, page), TOP);
        let mut first: Vec<_> = strip.iter().map(|key| (key.slot, key.label)).collect();
        first.sort_unstable();
        first.truncate(4);
        first.into_iter().map(|(_, label)| label).collect()
    };
    assert_eq!(first(NORMAL), ["CAS", "Map/HSI", "TFC Map", "PFD Opt"]);
    assert_eq!(first(REVERSION), ["Engine", "CAS", "Map/HSI", "PFD Opt"]);
}

/// What the requirements for reversion call the same is the same: all levels but the top, the top
/// from the fourth slot on, and the engine levels on both displays but for the key Alerts.
#[test]
fn reversion_changes_nothing_else() {
    let all = all();
    let slots = |place, level, from: u8, to: u8| -> Vec<_> {
        let strip = strip(&all, place, level).into_iter();
        strip
            .filter(|key| (from..=to).contains(&key.slot))
            .collect()
    };
    let [normal, reversion, map, ..] = PLACES;
    for level in levels(&all, normal).into_keys() {
        let from = if level == TOP { 4 } else { 1 };
        let same = slots(normal, level, from, 12) == slots(reversion, level, from, 12);
        assert!(same, "{level}");
    }
    for level in ["Engine", "Lean", "System", "GAL REM"] {
        let strip = slots(reversion, level, 1, 11);
        assert!(!strip.is_empty(), "{level}");
        assert_eq!(strip, slots(map, level, 1, 11), "{level}");
    }
}

/// The levels of a table, for a test that looks for their names.
fn names() -> BTreeSet<&'static str> {
    let all = all();
    let levels = PLACES.map(|page| levels(&all, page).into_keys());
    levels.into_iter().flatten().collect()
}

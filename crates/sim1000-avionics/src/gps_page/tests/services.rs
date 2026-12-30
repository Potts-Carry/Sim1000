// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use super::*;

const SERVICES: Act = Act::Softkey(8);
const PREDICTION: Act = Act::Softkey(7);

fn off(page: &GpsPage) -> Vec<Service> {
    let all = Service::ALL.into_iter();
    all.filter(|service| !page.services.has(*service)).collect()
}

/// [2: SYS-127] [2: SYS-138] [2: SYS-139]
#[test]
fn the_crew_turns_the_services_off_and_on() {
    let mut aircraft = Aircraft::new();
    let page = aircraft.page();
    assert_eq!((off(&page), page.cursor), (Vec::new(), None));
    assert_eq!(page.status, Status::Active);
    aircraft.step(&[Act::PushFms]);
    assert_eq!(aircraft.page().cursor, Some(Service::Egnos));
    // The small ring has nothing to choose, and ends at none of the other pages.
    aircraft.step(&[Act::SmallFms(1)]);
    assert_eq!(aircraft.page().cursor, Some(Service::Egnos));
    aircraft.step(&[Act::LargeFms(2), Act::Enter]);
    let page = aircraft.page();
    assert_eq!(page.cursor, Some(Service::Waas));
    assert_eq!(off(&page), [Service::Waas]);
    // Over North America no other service helps.
    assert_eq!(page.solution.name(), "3D NAV");
    assert_eq!(page.status, Status::Active);
    for _ in 0..40 {
        aircraft.step(&[]);
    }
    assert_eq!(aircraft.page().status, Status::Inactive);
    aircraft.step(&[Act::LargeFms(-9), Act::Enter]);
    aircraft.step(&[Act::LargeFms(1), Act::Enter]);
    assert_eq!(aircraft.page().status, Status::Inactive);
    aircraft.step(&[Act::LargeFms(9), Act::Enter]);
    let page = aircraft.page();
    assert_eq!(page.cursor, Some(Service::Gagan));
    assert_eq!(off(&page), Service::ALL);
    assert_eq!(page.status, Status::Disabled);
    aircraft.step(&[Act::LargeFms(-1), Act::Enter]);
    let page = aircraft.next();
    assert_eq!(page.status, Status::Active);
    assert_eq!(page.solution.name(), "3D DIFF NAV");
    aircraft.step(&[Act::PushFms]);
    assert_eq!(aircraft.page().cursor, None);
}

/// [2: SYS-475]
#[test]
fn the_cursor_goes_with_the_page_and_the_services_and_the_receiver_stay() {
    let mut aircraft = Aircraft::new();
    aircraft.step(&[SECOND, Act::PushFms, Act::Enter]);
    aircraft.step(&[Act::PushFms]);
    aircraft.step(&[Act::PushFms]);
    assert_eq!(aircraft.page().cursor, Some(Service::Egnos));
    // Held in, the key takes the crew to the map.
    aircraft.step(&[Act::Clear]);
    for _ in 0..21 {
        aircraft.step(&[]);
    }
    assert_eq!(aircraft.shown().receivers, None);
    aircraft.step(&[Act::LargeFms(3), Act::SmallFms(2)]);
    let page = aircraft.page();
    assert_eq!((page.receiver, page.cursor), (2, None));
    assert_eq!(off(&page), [Service::Egnos]);
}

/// The window with the names of the pages goes at once, since the knob is for the services then.
///
/// [2: SYS-475]
#[test]
fn the_cursor_takes_the_window_of_the_pages_away() {
    let mut aircraft = Aircraft::new();
    assert!(aircraft.shown().window.is_some());
    aircraft.step(&[Act::PushFms]);
    assert!(aircraft.shown().window.is_none());
}

/// [2: SYS-131 failure] [2: SYS-138]
#[test]
fn the_box_with_the_services_stays_while_there_is_no_other() {
    let mut aircraft = Aircraft::new();
    for key in [PREDICTION, SERVICES, PREDICTION] {
        aircraft.step(&[key]);
        assert_eq!(aircraft.lit(), ["GPS1", "SBAS"]);
    }
}

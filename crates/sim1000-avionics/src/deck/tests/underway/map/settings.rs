// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The window in which the maps are set up.

use super::*;
use crate::map::{Callouts, MapSettings, SettingGroup, SettingLine, SettingPart};

const ON: Display = Display::MultiFunction;

fn window(flight: &Flight) -> Option<MapSettings> {
    let unit = flight.deck.multi_function_display().unwrap().unit;
    unit.shown().map_settings
}

/// The names of the lines, what is set there, and the line with the cursor.
fn lines(flight: &Flight) -> Vec<(&'static str, &'static str, Option<SettingPart>)> {
    let lines = window(flight).unwrap().lines;
    let told = |line: SettingLine| (line.name, line.word, line.cursor);
    lines.into_iter().flatten().map(told).collect()
}

fn opened() -> Flight {
    let mut flight = with_both(&[]);
    flight.step();
    flight.work_on(ON, &[Act::Menu]);
    let menu = flight.deck.multi_function_display().unwrap().unit;
    let menu = menu.shown().menu.unwrap();
    assert_eq!(menu.chosen(), Some("Map Settings"));
    flight.work_on(ON, &[Act::Enter]);
    flight
}

/// The page menu opens the window. The group comes first, then the orientation; it holds for both displays once it is
/// confirmed, and not before. The push on the knob leads back to the map.
///
/// [2: MAP-077, MAP-080]
#[test]
fn the_orientation_is_set_in_the_window() {
    let mut flight = opened();
    let shown = window(&flight).unwrap();
    assert!(shown.is_on_group);
    assert_eq!(shown.group, SettingGroup::Map);
    flight.work_on(ON, &[Act::Enter]);
    assert!(!window(&flight).unwrap().is_on_group);
    assert_eq!(
        lines(&flight),
        [
            ("Orientation", "North up", Some(SettingPart::Word)),
            ("North Up Above", "Off", None),
        ]
    );
    flight.work_on(ON, &[Act::SmallFms(1)]);
    assert_eq!(lines(&flight)[0].1, "Track up");
    assert_eq!(map(&flight, ON).unwrap().orientation, Orientation::North);
    flight.work_on(ON, &[Act::Enter]);
    for on in Display::ALL {
        assert_eq!(map(&flight, on).unwrap().orientation, Orientation::Track);
    }
    assert_eq!(lines(&flight)[1].2, Some(SettingPart::Word));
    flight.work_on(ON, &[Act::PushFms]);
    assert_eq!(window(&flight), None);
    assert!(map(&flight, ON).is_some());
}

/// First whether it is on, then from which range. The knob stops at both ends of the list.
///
/// [2: MAP-085]
#[test]
fn north_up_above_is_set_in_two_steps() {
    let mut flight = opened();
    flight.work_on(ON, &[Act::Enter, Act::LargeFms(1), Act::SmallFms(1)]);
    assert_eq!(
        lines(&flight)[1],
        ("North Up Above", "On", Some(SettingPart::Word))
    );
    assert!(!flight.deck.setup().map.north_up_above.is_on);
    flight.work_on(ON, &[Act::Enter]);
    assert_eq!(lines(&flight)[1].2, Some(SettingPart::Range));
    flight.work_on(ON, &[Act::SmallFms(-10)]);
    let range = |flight: &Flight| window(flight).unwrap().lines[1].unwrap().range;
    assert_eq!(range(&flight), Some(MapRange::FIRST));
    flight.work_on(ON, &[Act::Enter]);
    assert_eq!(
        flight.deck.setup().map.north_up_above,
        NorthUpAbove {
            is_on: true,
            range: MapRange::FIRST
        }
    );
    // Behind the last field there is none.
    assert_eq!(lines(&flight)[1].2, Some(SettingPart::Range));
    flight.work_on(ON, &[Act::SmallFms(-128)]);
    assert_eq!(range(&flight), Some(MapRange::SMALLEST));
    flight.work_on(ON, &[Act::SmallFms(127)]);
    assert_eq!(range(&flight), Some(MapRange::LARGEST));
}

/// What is not confirmed is lost with another field, with the key that takes back, and with the window.
///
/// [2: MAP-267]
#[test]
fn what_is_not_confirmed_is_lost() {
    let ways: [&[Act]; 6] = [
        &[Act::LargeFms(1)],
        &[Act::LargeFms(-1)],
        &[Act::Clear],
        &[Act::PushFms],
        &[Act::Menu],
        &[Act::FlightPlan],
    ];
    for way in ways {
        let mut flight = opened();
        flight.work_on(ON, &[Act::Enter, Act::SmallFms(2)]);
        assert_eq!(lines(&flight)[0].1, "HDG up");
        flight.work_on(ON, way);
        if let Some(shown) = window(&flight) {
            assert_eq!(shown.lines[0].unwrap().word, "North up", "{way:?}");
        }
        flight.work_on(ON, &[Act::Enter]);
        assert_eq!(flight.deck.setup().map, MapSetup::default(), "{way:?}");
    }
    // The keys that open something else close it, and it does not come back.
    for key in [Act::Menu, Act::DirectTo, Act::Procedures, Act::FlightPlan] {
        let mut flight = opened();
        flight.work_on(ON, &[key]);
        assert_eq!(window(&flight), None, "{key:?}");
        flight.work_on(ON, &[key]);
        assert_eq!(window(&flight), None, "{key:?}");
    }
    let mut flight = opened();
    flight.says.ground_kt = None;
    flight.step();
    assert!(window(&flight).is_some());
}

/// The range of the map is turned while the window is open too.
#[test]
fn the_joystick_stays_that_of_the_map() {
    let mut flight = opened();
    flight.work_on(ON, &[Act::Range(1)]);
    assert_eq!(range(&flight, ON), MapRange::FIRST.turned(1));
    assert!(window(&flight).is_some());
}

/// The small knob turns through the groups, each with settings of its own. The missed approach is not on the map
/// before it is flown when that is switched off.
///
/// [2: ADD-133]
#[test]
fn the_missed_approach_can_be_taken_from_the_map() {
    let mut flight = opened();
    for group in [SettingGroup::Land, SettingGroup::Aviation] {
        flight.work_on(ON, &[Act::SmallFms(1)]);
        assert_eq!(window(&flight).unwrap().group, group);
    }
    assert!(lines(&flight).contains(&("Missed APPR", "On", None)));
    let approach = |plan: &mut Plan<LEGS>, numbers: &mut Numbers| {
        let to = |ident, north, role| ProcedureLeg::to(fix(ident, north), role);
        let legs = [
            to("FINAL", 0.8, FixRole::Final),
            to("ENDED", 0.9, FixRole::MissedApproachPoint),
            to("AGAIN", 1.2, FixRole::Missed),
        ];
        plan.load(made(ProcedureKind::Approach, "BBBB"), &legs, numbers)
    };
    let plan = &mut flight.deck.counted.plan;
    plan.change(&two_points).unwrap();
    plan.change(&approach).unwrap();
    flight.activate(1);
    flight.step();
    let names = |flight: &Flight| route::named(flight).0;
    let has = |flight: &Flight, name| names(flight).iter().any(|other| other == name);
    assert!(
        has(&flight, "ENDED") && has(&flight, "AGAIN"),
        "{:?}",
        names(&flight)
    );
    while lines(&flight)
        .iter()
        .all(|line| line.2.is_none() || line.0 != "Missed APPR")
    {
        flight.work_on(ON, &[Act::LargeFms(1)]);
    }
    flight.work_on(ON, &[Act::SmallFms(-1), Act::Enter]);
    assert!(!flight.deck.setup().map.missed_approach);
    assert!(has(&flight, "ENDED") && !has(&flight, "AGAIN"));
    let legs = flight.deck.navigation().plan().legs();
    let again = legs.iter().position(|leg| leg.role() == FixRole::Missed);
    flight.activate(again.unwrap());
    flight.step();
    assert!(has(&flight, "AGAIN"));
}

/// It has a switch and no range.
#[test]
fn the_compass_rose_is_switched_off_in_the_window() {
    let mut flight = opened();
    flight.work_on(ON, &[Act::SmallFms(2)]);
    flight.work_on(ON, &[Act::Enter]);
    // Six kinds with a switch and a range each stand before it, and the switch of the missed approach.
    flight.work_on(ON, &[Act::LargeFms(13)]);
    let rose = |flight: &Flight| {
        let mut lines = lines(flight).into_iter();
        lines.find(|(name, ..)| *name == "Compass Rose").unwrap()
    };
    let there = Some(SettingPart::Word);
    assert_eq!(rose(&flight), ("Compass Rose", "On", there));
    for (click, word, is_on) in [(-1, "Off", false), (1, "On", true)] {
        flight.work_on(ON, &[Act::SmallFms(click)]);
        assert_eq!(rose(&flight), ("Compass Rose", word, there));
        flight.work_on(ON, &[Act::Enter]);
        assert_eq!(flight.deck.setup().map.symbols.compass_rose, is_on);
        flight.work_on(ON, &[Act::LargeFms(-1)]);
    }
}

/// The altitudes at the points of the plan are there up to the greatest range, at first those of the crew alone. Both can
/// be set, and hold for the maps of both displays.
///
/// [2: MAP-153, MAP-154, MAP-292]
#[test]
fn the_altitudes_on_the_maps_are_set_in_the_window() {
    let mut flight = opened();
    let shown = |flight: &Flight| Display::ALL.map(|on| map(flight, on).unwrap().callouts);
    for on in Display::ALL {
        flight.work_on(on, &[Act::Range(127)]);
    }
    assert_eq!(shown(&flight), [Callouts::Own; 2]);
    flight.work_on(ON, &[Act::SmallFms(2)]);
    let line = |flight: &Flight, name| {
        let lines = window(flight).unwrap().lines;
        let mut lines = lines.into_iter().flatten();
        lines.find(|line| line.name == name).unwrap()
    };
    let its = line(&flight, "VNAV Constraints");
    assert_eq!((its.word, its.range), ("On", Some(MapRange::LARGEST)));
    let all = line(&flight, "Show All");
    assert_eq!((all.word, all.range), ("Off", None));
    while line(&flight, "Show All").cursor.is_none() {
        flight.work_on(ON, &[Act::LargeFms(1)]);
    }
    flight.work_on(ON, &[Act::SmallFms(1), Act::Enter]);
    assert_eq!(shown(&flight), [Callouts::All; 2]);
    // The range stands before it, and the switch before that.
    flight.work_on(ON, &[Act::LargeFms(-1), Act::SmallFms(-1), Act::Enter]);
    assert_eq!(shown(&flight), [Callouts::Hidden; 2]);
    flight.work_on(ON, &[Act::Range(-1)]);
    assert_eq!(shown(&flight), [Callouts::Hidden, Callouts::All]);
    flight.work_on(ON, &[Act::LargeFms(-2), Act::SmallFms(-1), Act::Enter]);
    assert_eq!(line(&flight, "VNAV Constraints").word, "Off");
    assert_eq!(shown(&flight), [Callouts::Hidden; 2]);
}

// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The window in which the maps are set up.

use std::format;
use std::string::String;

use super::*;
use crate::map::{
    Callouts, MOST_CHOICES, MapSettings, SettingGroup, SettingLine, SettingPart, SettingValue,
    TimeForm,
};
use crate::setup::Setup;

mod lines;

const ON: Display = Display::MultiFunction;

fn window(flight: &Flight) -> Option<MapSettings> {
    let unit = flight.deck.multi_function_display().unwrap().unit;
    unit.shown().map_settings
}

/// The names of the lines, what is set there, and the line with the cursor.
fn lines(flight: &Flight) -> Vec<(&'static str, &'static str, Option<SettingPart>)> {
    let lines = window(flight).unwrap().lines;
    let told = |line: SettingLine| (line.name, word(line.word), line.cursor);
    lines.into_iter().flatten().map(told).collect()
}

fn word(value: Option<SettingValue>) -> &'static str {
    value.and_then(SettingValue::word).unwrap_or_default()
}

/// What stands in a field, as the window writes it.
fn written(value: Option<SettingValue>) -> String {
    match value {
        Some(SettingValue::Range(range)) => {
            assert_eq!(range.unit(), RangeUnit::NauticalMiles);
            format!("{}NM", range.figure())
        }
        Some(SettingValue::Time(minutes, TimeForm::Minutes)) => format!("{minutes}min"),
        Some(SettingValue::Time(minutes, TimeForm::HoursAndMinutes)) => {
            format!("{}+{:02}", minutes / 60, minutes % 60)
        }
        Some(SettingValue::Entry(entry, form)) => {
            let unit = match form {
                TimeForm::Minutes => "min",
                TimeForm::HoursAndMinutes => "",
            };
            let mut letters: Vec<_> = entry.letters().map(String::from).collect();
            letters[entry.place] = format!("[{}]", letters[entry.place]);
            format!("{}{unit}", letters.concat())
        }
        other => word(other).into(),
    }
}

/// The list that is open: what is seen of it, those that cannot be chosen in brackets, and the chosen one.
pub(super) fn list(flight: &Flight) -> Option<(Vec<String>, String)> {
    let list = window(flight)?.list?;
    let choices = list.choices.iter().flatten();
    let names: Vec<_> = choices
        .map(|choice| {
            let name = written(Some(choice.value));
            if choice.is_available {
                name
            } else {
                format!("({name})")
            }
        })
        .collect();
    let lit = names[list.lit].clone();
    Some((names, lit))
}

/// The line with the cursor, and what stands in its field. A figure that is being entered stands in brackets.
pub(super) fn written_at(flight: &Flight) -> Option<(&'static str, String)> {
    let mut lines = window(flight)?.lines.into_iter().flatten();
    lines.find_map(|line| {
        let its = match line.cursor? {
            SettingPart::Word => line.word,
            SettingPart::Value => line.value,
        };
        Some((line.name, written(its)))
    })
}

/// Goes to a line of the group that is chosen.
pub(super) fn go_to(flight: &mut Flight, name: &str) {
    if window(flight).unwrap().is_on_group {
        flight.work_on(ON, &[Act::Enter]);
    }
    for _ in 0..40 {
        let mut lines = lines(flight).into_iter();
        if lines.any(|line| line.0 == name && line.2.is_some()) {
            return;
        }
        flight.work_on(ON, &[Act::LargeFms(1)]);
    }
    panic!("the cursor does not come to {name}");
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

/// The cursor of the menu is lit and dark by turns.
///
/// [2: MAP-074]
#[test]
fn the_page_menu_begins_with_the_settings_and_its_cursor_flashes() {
    let mut flight = with_both(&[]);
    flight.step();
    flight.work_on(ON, &[Act::Menu]);
    let mut seen = Vec::new();
    for _ in 0..150 {
        let menu = flight.right().menu.unwrap();
        assert_eq!(menu.chosen(), Some("Map Settings"));
        if seen.last() != Some(&menu.is_dark) {
            seen.push(menu.is_dark);
        }
        flight.step();
    }
    assert!(seen.len() >= 4, "{seen:?}");
}

/// Of the options those that this deck has something for can be chosen, and the knob passes over the others.
///
/// [2: MAP-294]
#[test]
fn what_the_page_menu_cannot_do_is_subdued() {
    let mut flight = with_both(&[]);
    flight.work_on(ON, &[Act::Menu]);
    let menu = flight.right().menu.unwrap();
    let options = menu
        .options()
        .map(|option| (option.label, option.is_available));
    let wanted = [
        ("Map Settings", true),
        ("Declutter (Current Detail All)", true),
        ("Measure Bearing/Distance", false),
        ("Clear Lightning", false),
        ("Chart Mode On", false),
        ("Show VSD", false),
    ];
    assert_eq!(options.collect::<Vec<_>>(), wanted);
    flight.work_on(ON, &[Act::SmallFms(5)]);
    let menu = flight.right().menu.unwrap();
    assert_eq!(menu.chosen(), Some("Declutter (Current Detail All)"));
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
    let there = Some(SettingPart::Word);
    assert_eq!(lines(&flight)[0], ("Orientation", "North up", there));
    flight.work_on(ON, &[Act::SmallFms(1)]);
    assert_eq!(lines(&flight)[0], ("Orientation", "Track up", there));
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
    assert_eq!(lines(&flight)[1].2, Some(SettingPart::Value));
    flight.work_on(ON, &[Act::SmallFms(-10)]);
    let range = |flight: &Flight| written(window(flight).unwrap().lines[1].unwrap().value);
    assert_eq!(range(&flight), "25NM");
    flight.work_on(ON, &[Act::Enter]);
    assert_eq!(
        flight.deck.setup().map.north_up_above,
        NorthUpAbove {
            is_on: true,
            range: MapRange::FIRST
        }
    );
}

/// What is not confirmed is lost with another field, with the key that takes back, and with the window.
///
/// [2: MAP-267]
#[test]
fn what_is_not_confirmed_is_lost() {
    for way in [Act::Clear, Act::PushFms, Act::Menu, Act::FlightPlan] {
        let mut flight = opened();
        flight.work_on(ON, &[Act::Enter, Act::SmallFms(2)]);
        assert_eq!(lines(&flight)[0].1, "HDG up");
        flight.work_on(ON, &[way]);
        if let Some(shown) = window(&flight) {
            assert_eq!(word(shown.lines[0].unwrap().word), "North up", "{way:?}");
        }
        flight.work_on(ON, &[Act::Enter]);
        assert_eq!(flight.deck.setup().map, MapSetup::default(), "{way:?}");
    }
    // A switch has no list, and is left with either click of the large knob.
    for clicks in [1, -1] {
        let mut flight = opened();
        go_to(&mut flight, "North Up Above");
        flight.work_on(ON, &[Act::SmallFms(1)]);
        assert_eq!(lines(&flight)[1].1, "On");
        flight.work_on(ON, &[Act::LargeFms(clicks)]);
        assert_eq!(lines(&flight)[1].1, "Off");
        flight.work_on(ON, &[Act::Enter]);
        assert_eq!(flight.deck.setup().map, MapSetup::default(), "{clicks}");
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
    go_to(&mut flight, "Missed APPR");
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
    go_to(&mut flight, "Compass Rose");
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
    flight.work_on(ON, &[Act::SmallFms(2), Act::Enter]);
    let line = |flight: &Flight, name| {
        let lines = window(flight).unwrap().lines;
        let mut lines = lines.into_iter().flatten();
        lines.find(|line| line.name == name).unwrap()
    };
    let its = line(&flight, "VNAV Constraints");
    let largest = SettingValue::Range(MapRange::LARGEST);
    assert_eq!((word(its.word), its.value), ("On", Some(largest)));
    let all = line(&flight, "Show All");
    assert_eq!((word(all.word), all.value), ("Off", None));
    go_to(&mut flight, "Show All");
    flight.work_on(ON, &[Act::SmallFms(1), Act::Enter]);
    assert_eq!(shown(&flight), [Callouts::All; 2]);
    // The range stands before it, and the switch before that.
    flight.work_on(ON, &[Act::LargeFms(-1), Act::SmallFms(-1), Act::Enter]);
    assert_eq!(shown(&flight), [Callouts::Hidden; 2]);
    flight.work_on(ON, &[Act::Range(-1)]);
    assert_eq!(shown(&flight), [Callouts::Hidden, Callouts::All]);
    flight.work_on(ON, &[Act::LargeFms(-2), Act::SmallFms(-1), Act::Enter]);
    assert_eq!(word(line(&flight, "VNAV Constraints").word), "Off");
    assert_eq!(shown(&flight), [Callouts::Hidden; 2]);
}

/// Who sets the maps sets them for the profile that is active, and another one has settings of its own.
///
/// [2: MAP-295]
#[test]
fn the_settings_of_the_maps_belong_to_the_profile() {
    let mut flight = opened();
    (flight.says.nose_deg, flight.says.east_deg) = (Some(90.0), Some(0.0));
    let choose = |flight: &mut Flight, clicks| {
        let open = [Act::Menu, Act::Enter, Act::Enter, Act::SmallFms(clicks)];
        flight.work_on(ON, &open);
        flight.work_on(ON, &[Act::Enter, Act::PushFms]);
    };
    flight.work_on(ON, &[Act::PushFms]);
    choose(&mut flight, 1);
    let up = |flight: &Flight| flight.deck.setup().map.orientation;
    assert_eq!(up(&flight), Orientation::Track);
    // A profile of the name `A` with the settings of a new display, which is active at once.
    let begin = |flight: &mut Flight| {
        // The window with the groups of pages takes one click to open, and closes after three seconds.
        flight.work_on(ON, &[]);
        flight.now = flight.now.after(core::time::Duration::from_secs(4));
        flight.work_on(ON, &[]);
        flight.open_setup();
        flight.work_on(ON, &[Act::PushFms]);
    };
    let back = [Act::PushFms, Act::LargeFms(-3)];
    begin(&mut flight);
    let make = [
        Act::LargeFms(1),
        Act::Enter,
        Act::SmallFms(1),
        Act::Enter,
        Act::Enter,
        Act::LargeFms(1),
        Act::Enter,
    ];
    flight.work_on(ON, &make);
    assert_eq!(*flight.deck.setup(), Setup::default());
    flight.work_on(ON, &back);
    assert_eq!(flight.right().page, "Navigation Map");
    choose(&mut flight, 2);
    assert_eq!(up(&flight), Orientation::Heading);
    for (clicks, way) in [(-1, Orientation::Track), (1, Orientation::Heading)] {
        begin(&mut flight);
        flight.work_on(ON, &[Act::SmallFms(clicks), Act::Enter]);
        assert_eq!(up(&flight), way);
        flight.work_on(ON, &back);
        assert_eq!(map(&flight, ON).unwrap().orientation, way);
    }
}

/// Turning a range setting in `Map Settings` down past 1 nm stops at 1 nm.
#[test]
fn a_range_setting_stops_at_one_nm() {
    let mut flight = opened();
    go_to(&mut flight, "North Up Above");
    flight.work_on(ON, &[Act::SmallFms(1), Act::Enter, Act::SmallFms(-127)]);
    assert_eq!(list(&flight).unwrap().1, "1NM");
    flight.work_on(ON, &[Act::Enter]);
    assert_eq!(
        written(window(&flight).unwrap().lines[1].unwrap().value),
        "1NM"
    );
}

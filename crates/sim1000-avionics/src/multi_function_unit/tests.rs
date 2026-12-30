// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
extern crate std;

use core::num::NonZeroU8;
use std::vec::Vec;

use avionics_base::readings::{Bearing, Degrees, Knots, Message, Range, Reading, Track, UnitKind};
use avionics_base::readings::{Engine, Quantity, Variation};
use avionics_base::time::STEP;

use super::*;
use crate::data_bar::Says;
use crate::engine_strip::StripPage;
use crate::menu::Menu;
use crate::multi_function_display::PageNames;
use crate::pages::pages;
use crate::softkeys::levels::{LEVEL_TIME, Look};

mod cursor;
mod engine_keys;
mod groups;

const SECOND: Duration = Duration::from_secs(1);
/// So long the window of the page groups stays at first.
const WINDOW_TIME: Duration = Duration::from_secs(3);

/// A unit, and the instant of its last step.
struct Tried {
    unit: MultiFunctionUnit,
    counted: Counted,
    now: Time,
}

impl Tried {
    fn new() -> Self {
        let now = Time::START.after(STEP);
        let mut tried = Self {
            unit: MultiFunctionUnit::new(now),
            counted: Counted::default(),
            now,
        };
        tried.after(STEP, &[]);
        tried
    }

    /// Goes on for `time` in one step, at whose end the crew does `acts`.
    fn after(&mut self, time: Duration, acts: &[Act]) {
        self.now = self.now.after(time);
        let acts = acts.iter().copied();
        self.unit
            .step(self.now, &Readings::NONE, &mut self.counted, acts)
            .unwrap();
    }

    fn page(&self) -> (Group, &'static str) {
        (self.unit.shown().group, self.unit.shown().page)
    }

    /// The names in the window, if it is open.
    fn window(&self) -> Option<Vec<&'static str>> {
        let names = self.unit.shown().window?;
        Some(names.into_iter().flatten().collect())
    }

    fn labels(&self) -> Vec<&'static str> {
        let keys = self.unit.shown().softkeys.into_iter().flatten();
        keys.map(|key| key.label).collect()
    }
}

/// [2: SYS-072, SYS-213, SYS-227, SYS-239, SYS-257]
#[test]
fn it_begins_with_the_navigation_map_and_its_softkeys() {
    let tried = Tried::new();
    let shown = tried.unit.shown();
    assert_eq!(tried.page(), (Group::Map, "Navigation Map"));
    assert_eq!(shown.title, "Navigation Map");
    assert_eq!(tried.window(), None);
    let labels = ["Engine", "Map Opt", "Detail", "Charts", "Checklist"];
    assert_eq!(tried.labels(), labels);
    let subdued =
        |key: &crate::softkeys::levels::Softkey| key.look == crate::softkeys::levels::Look::Subdued;
    let keys = shown.softkeys.iter().flatten();
    let dead: Vec<_> = keys.filter(|key| subdued(key)).collect();
    let dead: Vec<_> = dead.iter().map(|key| key.label).collect();
    assert_eq!(dead, ["Charts", "Checklist"]);
}

/// [2: SYS-264, SYS-349, SYS-351]
#[test]
fn the_first_click_only_opens_the_window_which_stays_for_three_seconds() {
    for act in [Act::LargeFms, Act::SmallFms] {
        for click in [1, -1] {
            let mut tried = Tried::new();
            tried.after(STEP, &[act(click)]);
            assert_eq!(tried.page(), (Group::Map, "Navigation Map"));
            let names = [
                "Navigation Map",
                "IFR/VFR Charts",
                "Traffic Map",
                "Weather Data Link",
                "Terrain-SVS",
            ];
            assert_eq!(tried.window().unwrap(), names);
            tried.after(3 * SECOND - STEP, &[]);
            assert!(tried.window().is_some());
            // Another click begins the time anew.
            tried.after(Duration::ZERO, &[act(1)]);
            tried.after(3 * SECOND - STEP, &[]);
            assert!(tried.window().is_some());
            tried.after(STEP, &[]);
            assert_eq!(tried.window(), None);
        }
    }
}

/// [2: SYS-048, SYS-265, SYS-266]
#[test]
fn the_large_ring_goes_through_the_groups_and_the_small_one_through_the_pages() {
    let mut tried = Tried::new();
    tried.after(STEP, &[Act::LargeFms(1)]);
    let firsts = [
        (Group::Waypoint, "Airport Information"),
        (Group::Auxiliary, "Trip Planning"),
        (Group::FlightPlan, "Active Flight Plan"),
        (Group::Nearest, "Nearest Airports"),
        (Group::Nearest, "Nearest Airports"),
    ];
    for page in firsts {
        tried.after(STEP, &[Act::LargeFms(1)]);
        assert_eq!(tried.page(), page);
    }
    tried.after(STEP, &[Act::SmallFms(2)]);
    assert_eq!(tried.page(), (Group::Nearest, "Nearest NDB"));
    // At the end of the groups the page stays.
    tried.after(STEP, &[Act::LargeFms(1)]);
    assert_eq!(tried.page(), (Group::Nearest, "Nearest NDB"));
    tried.after(STEP, &[Act::SmallFms(-1)]);
    assert_eq!(tried.page(), (Group::Nearest, "Nearest Intersections"));
    for (clicks, page) in [(127, "Nearest Airspaces"), (-128, "Nearest Airports")] {
        tried.after(STEP, &[Act::SmallFms(clicks)]);
        assert_eq!(tried.page(), (Group::Nearest, page));
    }
    tried.after(STEP, &[Act::LargeFms(-128)]);
    assert_eq!(tried.page(), (Group::Map, "Navigation Map"));
}

#[test]
fn of_several_clicks_at_once_the_first_opens_the_window() {
    let mut tried = Tried::new();
    tried.after(STEP, &[Act::SmallFms(0)]);
    assert_eq!(tried.window(), None);
    tried.after(STEP, &[Act::SmallFms(3)]);
    assert_eq!(tried.page(), (Group::Map, "Traffic Map"));
    let mut tried = Tried::new();
    tried.after(STEP, &[Act::LargeFms(1), Act::LargeFms(1)]);
    assert_eq!(tried.page().0, Group::Waypoint);
}

/// [2: SYS-267, SYS-443, SYS-444]
#[test]
fn a_page_begins_with_its_first_title_and_the_first_level_of_its_softkeys() {
    let mut tried = Tried::new();
    tried.after(STEP, &[Act::Softkey(3)]);
    assert_eq!(tried.labels().first(), Some(&"Traffic"));
    tried.after(STEP, &[Act::SmallFms(4)]);
    assert_eq!(tried.page(), (Group::Map, "Weather Data Link"));
    assert_eq!(tried.unit.shown().title, "Weather Data Link (FIS-B)");
    assert_eq!(tried.labels(), ["Engine", "Checklist"]);
    let [first, .., last] = tried.unit.shown().softkeys;
    let looks = [first, last].map(|key| key.map(|key| key.look));
    assert_eq!(looks, [Some(Look::Plain), Some(Look::Subdued)]);
    tried.after(STEP, &[Act::SmallFms(-3)]);
    assert_eq!(tried.labels().get(1), Some(&"Map Opt"));
}

/// [2: SYS-444]
#[test]
fn the_keys_for_the_engine_work_on_every_page() {
    let mut tried = Tried::new();
    tried.after(STEP, &[Act::SmallFms(2)]);
    let page = tried.page();
    assert_ne!(page.1, "Navigation Map");
    tried.after(STEP, &[1, 2].map(Act::Softkey));
    assert_eq!(tried.unit.shown().engine.page, StripPage::Lean);
    assert!(tried.labels().contains(&"CYL SLCT"));
    tried.after(STEP, &[11, 11].map(Act::Softkey));
    assert_eq!(tried.unit.shown().engine.page, StripPage::Engine);
    assert_eq!(tried.labels(), ["Engine", "Checklist"]);
    assert_eq!(tried.page(), page);
}

/// [2: EIS-026, EIS-027, EIS-031, EIS-033]
#[test]
fn the_strip_has_the_page_of_the_softkeys_that_are_open() {
    let mut tried = Tried::new();
    let page = |tried: &Tried| tried.unit.shown().engine.page;
    assert_eq!(page(&tried), StripPage::Engine);
    // Engine, System, the keys of the totalizer, back, and Engine again.
    for (slot, wanted, first) in [
        (1, StripPage::Engine, "Engine"),
        (3, StripPage::System, "Engine"),
        (8, StripPage::System, "-10 GAL"),
        (11, StripPage::System, "Engine"),
        (1, StripPage::Engine, "Engine"),
    ] {
        tried.after(STEP, &[Act::Softkey(slot)]);
        assert_eq!(page(&tried), wanted, "{slot}");
        assert_eq!(tried.labels().first(), Some(&first), "{slot}");
    }
}

/// [2: EIS-072]
#[test]
fn only_a_press_changes_the_page_of_the_strip() {
    let mut tried = Tried::new();
    let page = |tried: &Tried| tried.unit.shown().engine.page;
    tried.after(STEP, &[Act::Softkey(1), Act::Softkey(3)]);
    // The keys of the system go back to those of the engine, and these to the first ones.
    for is_first_level in [false, true] {
        tried.after(LEVEL_TIME, &[]);
        assert_eq!(tried.labels().contains(&"Map Opt"), is_first_level);
        assert_eq!(page(&tried), StripPage::System);
    }
    // Keys that have nothing to do with the strip leave it, on another page too.
    let others = [
        (Act::Softkey(3), Some("Traffic")),
        (Act::Softkey(12), Some("Engine")),
        (Act::SmallFms(2), Some("Engine")),
    ];
    for (act, first) in others {
        tried.after(STEP, &[act]);
        assert_eq!(tried.labels().first().copied(), first, "{act:?}");
        assert_eq!(page(&tried), StripPage::System, "{act:?}");
    }
    tried.after(STEP, &[Act::SmallFms(-1), Act::Softkey(1)]);
    assert_eq!(page(&tried), StripPage::Engine);
    // Back from the level of the engine, which the time has opened.
    tried.after(STEP, &[Act::Softkey(3)]);
    tried.after(LEVEL_TIME, &[Act::Softkey(11)]);
    assert_eq!(page(&tried), StripPage::Engine);
}

/// [2: EIS-028, EIS-029, EIS-030] [2: EIS-044, EIS-048 normal] [2: SYS-216, SYS-217]
#[test]
fn the_keys_for_leaning_select_a_cylinder_and_turn_the_assistance() {
    let mut tried = Tried::new();
    let strip = |tried: &Tried| tried.unit.shown().engine;
    let selected = |tried: &Tried| strip(tried).selected.map(NonZeroU8::get);
    let looks = |tried: &Tried| {
        let keys = tried.unit.shown().softkeys;
        let [cylinder, assistance] = [keys[6].unwrap(), keys[7].unwrap()];
        assert_eq!((cylinder.label, assistance.label), ("CYL SLCT", "Assist"));
        (cylinder.look == Look::Plain, assistance.bar)
    };
    tried.after(STEP, &[1, 2].map(Act::Softkey));
    assert_eq!(strip(&tried).page, StripPage::Lean);
    assert_eq!(looks(&tried), (true, Some(false)));
    tried.after(STEP, &[7, 7].map(Act::Softkey));
    assert_eq!(selected(&tried), Some(2));
    // With the assistance the cylinder cannot be changed. No exhaust is known here, so none is found.
    tried.after(STEP, &[8, 7].map(Act::Softkey));
    assert_eq!(looks(&tried), (false, Some(true)));
    assert_eq!(
        (selected(&tried), strip(&tried).peaks),
        (None, Some([None; 4]))
    );
    // It goes on when the softkeys go back by themselves, and ends with its key or with another page.
    tried.after(LEVEL_TIME, &[]);
    assert_eq!(strip(&tried).page, StripPage::Lean);
    assert!(strip(&tried).peaks.is_some());
    tried.after(STEP, &[2, 8].map(Act::Softkey));
    assert_eq!(looks(&tried), (true, Some(false)));
    assert_eq!(strip(&tried).peaks, None);
    for other in [1, 3, 11] {
        tried.after(STEP, &[2, 8, other].map(Act::Softkey));
        assert_ne!(strip(&tried).page, StripPage::Lean);
        assert_eq!(strip(&tried).peaks, None, "{other}");
    }
}

/// [2: EIS-048] [2: EIS-072]
#[test]
fn the_keys_of_a_running_assistance_are_found_again_after_time_has_closed_them() {
    for is_ended_by_key in [true, false] {
        let mut tried = Tried::new();
        let strip = |tried: &Tried| tried.unit.shown().engine;
        tried.after(STEP, &[1, 2, 8].map(Act::Softkey));
        for _ in 0..2 {
            tried.after(LEVEL_TIME, &[]);
        }
        assert!(tried.labels().contains(&"Map Opt"));
        // The key of the engine opens its level, and the next one that for leaning.
        for slot in [1, 2] {
            tried.after(STEP, &[Act::Softkey(slot)]);
            assert_eq!(strip(&tried).page, StripPage::Lean, "{slot}");
            assert!(strip(&tried).peaks.is_some(), "{slot}");
        }
        let assistance = tried.unit.shown().softkeys[7].unwrap();
        assert_eq!((assistance.label, assistance.bar), ("Assist", Some(true)));
        let end = if is_ended_by_key { 8 } else { 11 };
        tried.after(STEP, &[Act::Softkey(end)]);
        assert_eq!(strip(&tried).peaks, None);
        // Without the assistance the key of the engine brings the page of the engine.
        for _ in 0..2 {
            tried.after(LEVEL_TIME, &[]);
        }
        tried.after(STEP, &[Act::Softkey(1)]);
        assert_eq!(strip(&tried).page, StripPage::Engine);
    }
}

/// [2: EIS-044 limit]
#[test]
fn no_cylinder_can_be_selected_while_a_value_is_a_caution_or_a_warning() {
    let now = Time::START.after(STEP);
    let (mut unit, mut counted) = (MultiFunctionUnit::new(now), Counted::default());
    let engine = Engine {
        speed: is(2_800.0),
        ..Engine::of(NonZeroU8::MIN)
    };
    let engines = [Message::measured(now, UnitKind::EngineInterface, 1, engine)];
    let readings = Readings {
        engines: &engines,
        ..Readings::NONE
    };
    for acts in [&[1, 2][..], &[7]] {
        let acts = acts.iter().map(|slot| Act::Softkey(*slot));
        unit.step(now, &readings, &mut counted, acts).unwrap();
    }
    assert_eq!(unit.shown().engine.selected, None);
    let key = unit.shown().softkeys[6].unwrap();
    assert_eq!((key.label, key.look), ("CYL SLCT", Look::Subdued));
}

/// [2: EIS-032, EIS-034, EIS-037, EIS-039]
#[test]
fn the_keys_of_the_totalizer_can_be_pressed_and_change_it() {
    let mut tried = Tried::new();
    let acts = [1, 3, 8, 6, 1].map(Act::Softkey);
    tried.after(STEP, &acts);
    assert_eq!(tried.counted.fuel.remaining(), 43.0);
    let keys = tried.unit.shown().softkeys.into_iter().flatten();
    assert!(keys.clone().count() == 7 && keys.clone().all(|key| key.look != Look::Subdued));
    // Back to the page of the system, and the reset there.
    tried.after(STEP, &[Act::Softkey(11), Act::Softkey(7)]);
    assert_eq!(tried.counted.fuel.remaining(), 0.0);
}

#[test]
fn the_window_takes_every_page_of_every_group() {
    for group in Group::ALL {
        let all = pages(*group, |_| true).unwrap();
        assert!(all.count() <= PageNames::default().len(), "{group:?}");
    }
}

fn is<Q: Quantity>(value: f64) -> Reading<Q> {
    Reading::measured(value, Range::new(value, value).unwrap())
}

/// [2: MAP-040, MAP-054, MAP-059]
#[test]
fn the_data_bar_has_ground_speed_and_track_from_magnetic_north() {
    let now = Time::START.after(STEP);
    let track = Track {
        true_track: is::<Bearing>(5.0),
        ground_speed: is::<Knots>(116.0),
    };
    let track = [Message::measured(
        now,
        UnitKind::SatelliteReceiver,
        1,
        track,
    )];
    let east = Variation {
        east: is::<Degrees>(12.0),
    };
    let readings = Readings {
        track: &track,
        variation: Some(Message::measured(now, UnitKind::SatelliteReceiver, 1, east)),
        ..Readings::NONE
    };
    let mut unit = MultiFunctionUnit::new(now);
    unit.step(now, &readings, &mut Counted::default(), [])
        .unwrap();
    let says = |unit: &MultiFunctionUnit| {
        let data = unit.shown().data;
        data.map(|datum| datum.measured().unwrap().says)
    };
    let known = [
        Says::Speed(Some(116.0)),
        Says::Direction(None),
        Says::Direction(Some(353)),
        Says::Time(None),
    ];
    assert_eq!(says(&unit), known);
    // What is not told any more is not shown any more.
    unit.step(
        now.after(STEP),
        &Readings::NONE,
        &mut Counted::default(),
        [],
    )
    .unwrap();
    assert_eq!(says(&unit)[0], Says::Speed(None));
}

#[test]
fn the_window_does_not_wait_for_a_clock_that_was_set_back() {
    let mut tried = Tried::new();
    tried.after(SECOND * 100, &[Act::SmallFms(1)]);
    tried.now = Time::START;
    tried.after(SECOND, &[]);
    assert!(tried.window().is_some());
    tried.after(WINDOW_TIME, &[]);
    assert_eq!(tried.window(), None);
}

/// [2: SYS-039, SYS-041, SYS-044, SYS-258, SYS-261, SYS-434]
#[test]
fn the_menu_opens_by_its_key_and_goes_by_the_key_that_takes_back_or_a_push() {
    for closes in [Act::Clear, Act::PushFms] {
        let mut tried = Tried::new();
        tried.after(STEP, &[Act::SmallFms(1), Act::Menu]);
        let menu = tried.unit.shown().menu.unwrap();
        let first = menu.options().next().unwrap();
        assert_eq!((first.label, first.is_available), ("Map Settings", true));
        assert_eq!(tried.window(), None, "the knob is the menu's now");
        let page = tried.page();
        // The knob belongs to the menu, and the key does not open another one.
        tried.after(STEP, &[Act::LargeFms(2), Act::SmallFms(2), Act::Menu]);
        let turned = tried.unit.shown().menu.unwrap();
        assert_ne!(turned.highlighted, menu.highlighted);
        assert!(turned.options().eq(menu.options()));
        assert_eq!((tried.page(), tried.window()), (page, None));
        tried.after(STEP, &[closes, Act::ClearReleased]);
        assert_eq!(tried.unit.shown().menu, None);
        tried.after(STEP, &[Act::SmallFms(1)]);
        assert!(tried.window().is_some());
    }
}

/// [2: SYS-259]
#[test]
fn a_page_without_options_has_a_menu_that_is_empty() {
    let mut tried = Tried::new();
    tried.after(STEP, &[Act::LargeFms(2), Act::SmallFms(1), Act::Menu]);
    assert_eq!(tried.page(), (Group::Waypoint, "Intersection Information"));
    assert_eq!(tried.unit.shown().menu, Some(Menu::default()));
}

/// [2: SYS-040, SYS-434]
#[test]
fn the_key_that_takes_back_brings_the_navigation_map_after_two_seconds() {
    let map = (Group::Map, "Navigation Map");
    let elsewhere = || {
        let mut tried = Tried::new();
        tried.after(STEP, &[Act::LargeFms(3), Act::Clear]);
        assert_eq!(tried.page().0, Group::Auxiliary);
        tried
    };
    let mut tried = elsewhere();
    tried.after(HELD - STEP, &[Act::Menu]);
    assert_eq!(tried.page().0, Group::Auxiliary);
    tried.after(STEP, &[]);
    assert_eq!(tried.page(), map);
    assert_eq!((tried.unit.shown().menu, tried.window()), (None, None));
    // It is held on, and does nothing more.
    tried.after(STEP, &[Act::LargeFms(3)]);
    tried.after(HELD, &[]);
    assert_eq!(tried.page().0, Group::Auxiliary);
    // Let go in time.
    let mut tried = elsewhere();
    tried.after(HELD - STEP, &[Act::ClearReleased]);
    tried.after(HELD, &[]);
    assert_eq!(tried.page().0, Group::Auxiliary);
}

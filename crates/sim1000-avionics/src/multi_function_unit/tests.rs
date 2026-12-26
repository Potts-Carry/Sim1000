// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
extern crate std;

use std::vec::Vec;

use avionics_base::readings::{Bearing, Degrees, Knots, Message, Range, Reading, Track, UnitKind};
use avionics_base::readings::{Quantity, Variation};
use avionics_base::time::STEP;

use super::*;
use crate::softkeys::levels::LEVEL_TIME;

const SECOND: Duration = Duration::from_secs(1);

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
    assert_eq!(dead, ["Detail", "Charts", "Checklist"]);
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

/// [2: SYS-267]
#[test]
fn a_page_begins_with_its_first_title_and_the_first_level_of_its_softkeys() {
    let mut tried = Tried::new();
    tried.after(STEP, &[Act::Softkey(3)]);
    assert_eq!(tried.labels().first(), Some(&"Traffic"));
    tried.after(STEP, &[Act::SmallFms(4)]);
    assert_eq!(tried.page(), (Group::Map, "Weather Data Link"));
    assert_eq!(tried.unit.shown().title, "Weather Data Link (FIS-B)");
    assert!(tried.labels().is_empty());
    tried.after(STEP, &[Act::SmallFms(-3)]);
    assert_eq!(tried.labels().first(), Some(&"Engine"));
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
        (Act::SmallFms(2), None),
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

/// [2: EIS-032, EIS-034, EIS-037, EIS-039]
#[test]
fn the_keys_of_the_totalizer_can_be_pressed_and_change_it() {
    let mut tried = Tried::new();
    let acts = [1, 3, 8, 6, 1].map(Act::Softkey);
    tried.after(STEP, &acts);
    assert_eq!(tried.counted.fuel.remaining(), 43.0);
    let subdued = crate::softkeys::levels::Look::Subdued;
    let keys = tried.unit.shown().softkeys.into_iter().flatten();
    assert!(keys.clone().count() == 7 && keys.clone().all(|key| key.look != subdued));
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
    let [speed, desired, track, time] = unit.shown().data;
    let Datum::GroundSpeed(speed) = speed else {
        panic!("{speed:?}");
    };
    assert_eq!(speed.valid(), Some(Knots(116.0)));
    assert_eq!(desired, Datum::DesiredTrack(Reading::default()));
    let Datum::Track(track) = track else {
        panic!("{track:?}");
    };
    assert_eq!(track.valid(), Some(Bearing(353.0)));
    assert_eq!(time, Datum::TimeEnroute);
    // What is not told any more is not shown any more.
    unit.step(
        now.after(STEP),
        &Readings::NONE,
        &mut Counted::default(),
        [],
    )
    .unwrap();
    let [Datum::GroundSpeed(speed), ..] = unit.shown().data else {
        panic!();
    };
    assert_eq!(speed.valid(), None);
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

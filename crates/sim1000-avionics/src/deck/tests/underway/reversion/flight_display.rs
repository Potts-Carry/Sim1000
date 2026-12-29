// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! A display while the other one has failed: the same instruments, the engine strip beside them, and the softkeys
//! of that.

use avionics_base::readings::AltimeterSetting;

use super::*;
use crate::engine_strip::{EngineStrip, StripPage};
use crate::flight_display::Window;
use crate::softkeys::levels::{Look, Row};

impl Cockpit {
    /// The flight instruments on this display.
    fn on(&self, which: Display) -> &FlightDisplay {
        self.instruments(which).unwrap()
    }

    /// Presses these softkeys of a display, one a step.
    fn keys(&mut self, on: Display, labels: &[&str]) {
        for label in labels {
            let mut keys = labels_of(&self.on(on).softkeys).into_iter().zip(1..);
            let its = keys.find(|(key, _)| key == label);
            let (_, slot) = its.unwrap_or_else(|| panic!("no key {label}"));
            let act = Act::Softkey(slot);
            self.go(&[Hand { on, act }]);
        }
    }

    fn strip(&self, on: Display) -> EngineStrip {
        self.on(on).engine.unwrap()
    }
}

/// The labels by slot; blank where there is no key.
fn labels_of(row: &Row) -> [&'static str; 12] {
    row.map(|key| key.map_or("", |key| key.label))
}

/// With the other display dark.
const ALONE: [State; 2] = [Works, NoPower];
const BOTH: [State; 2] = [Works, Works];
/// Each display with the other one dark.
const EACH_ALONE: [(Display, [State; 2]); 2] = [(LEFT, ALONE), (RIGHT, [NoPower, Works])];

/// [2: SYS-431]
#[test]
fn the_first_level_of_reversion_begins_with_the_key_of_the_engine() {
    for (on, displays) in EACH_ALONE {
        let mut cockpit = Cockpit::new();
        let normal = labels_of(&cockpit.on(LEFT).softkeys);
        assert_eq!(normal[..3], ["CAS", "Map/HSI", "TFC Map"]);
        assert_eq!(cockpit.on(LEFT).engine, None);
        cockpit.with(displays);
        let labels = labels_of(&cockpit.on(on).softkeys);
        assert_eq!(labels[..3], ["Engine", "CAS", "Map/HSI"]);
        assert_eq!(labels[3..], normal[3..]);
        assert_eq!(cockpit.strip(on).page, StripPage::Engine);
        cockpit.with(BOTH);
        assert_eq!(labels_of(&cockpit.on(LEFT).softkeys), normal);
        assert_eq!(cockpit.on(LEFT).engine, None);
    }
}

/// [2: SYS-432]
#[test]
fn the_levels_of_the_engine_do_in_reversion_what_they_do_beside_the_pages() {
    for (on, displays) in EACH_ALONE {
        let mut cockpit = Cockpit::new();
        cockpit.with(displays);
        cockpit.keys(on, &["Engine"]);
        let engine = [
            "Engine", "Lean", "System", "", "", "", "", "", "", "", "Back",
        ];
        let labels = labels_of(&cockpit.on(on).softkeys);
        assert_eq!((&labels[..11], labels[11]), (&engine[..], "Alerts"));
        cockpit.keys(on, &["Lean"]);
        assert_eq!(cockpit.strip(on).page, StripPage::Lean);
        assert_eq!(cockpit.strip(on).peaks, None);
        cockpit.keys(on, &["Assist"]);
        assert!(cockpit.strip(on).peaks.is_some());
        cockpit.keys(on, &["Assist", "CYL SLCT", "CYL SLCT"]);
        assert_eq!(cockpit.strip(on).selected, NonZeroU8::new(2));
        cockpit.keys(on, &["System", "GAL REM", "53 GAL", "-1 GAL"]);
        assert_eq!(cockpit.strip(on).page, StripPage::System);
        let fuel = cockpit.flight.deck.counted.fuel;
        assert_eq!((fuel.used(), fuel.remaining()), (0.0, 52.0));
        let labels = labels_of(&cockpit.on(on).softkeys);
        assert_eq!((labels[0], labels[11]), ("-10 GAL", "Alerts"));
        cockpit.keys(on, &["Back", "Back", "Back"]);
        assert_eq!(cockpit.strip(on).page, StripPage::Engine);
        assert_eq!(labels_of(&cockpit.on(on).softkeys)[0], "Engine");
    }
}

/// The windows of the instruments open with the bezel of the display that has taken over, as on the other one.
#[test]
fn the_other_display_has_the_windows_of_the_flight_display() {
    for (on, displays) in EACH_ALONE {
        let mut cockpit = Cockpit::new();
        cockpit.with(displays);
        let mut opens = |acts: &[Act]| {
            for act in acts {
                cockpit.go(&[Hand { on, act: *act }]);
            }
            let window = cockpit.on(on).window;
            cockpit.go(&[Hand {
                on,
                act: Act::Clear,
            }]);
            cockpit.go(&[Hand {
                on,
                act: Act::ClearReleased,
            }]);
            window
        };
        assert!(matches!(opens(&[Act::FlightPlan]), Some(Window::Plan(_))));
        assert!(matches!(opens(&[Act::DirectTo]), Some(Window::Direct(_))));
        assert!(matches!(
            opens(&[Act::Softkey(10)]),
            Some(Window::References(_))
        ));
        assert!(matches!(
            opens(&[Act::Softkey(12)]),
            Some(Window::Alerts(_))
        ));
    }
}

/// [2: EIS-079]
#[test]
fn the_engine_strip_stays_as_the_crew_has_left_it_on_the_other_display() {
    let mut cockpit = Cockpit::new();
    // Engine, Lean, two cylinders on.
    for slot in [1, 2, 7, 7] {
        let act = Act::Softkey(slot);
        cockpit.go(&[Hand { on: RIGHT, act }]);
    }
    let left = |cockpit: &Cockpit| (cockpit.strip(LEFT).page, cockpit.strip(LEFT).selected);
    cockpit.with(ALONE);
    let chosen = (StripPage::Lean, NonZeroU8::new(2));
    assert_eq!(left(&cockpit), chosen);
    // Both displays have the same one.
    cockpit.with(BOTH);
    cockpit.press();
    cockpit.keys(LEFT, &["Engine", "Lean", "CYL SLCT"]);
    let other = cockpit.instruments(RIGHT).unwrap().engine.unwrap();
    assert_eq!(other.selected, NonZeroU8::new(3));
    assert_eq!(left(&cockpit), (StripPage::Lean, other.selected));
    // It is as at first when both were dark.
    cockpit.with([NoPower, NoPower]);
    cockpit.with(ALONE);
    assert_eq!(left(&cockpit), (StripPage::Engine, None));
}

/// Each display has the levels of its own softkeys, and both have the one page.
///
/// [2: EIS-079]
#[test]
fn a_key_does_nothing_to_a_page_of_the_strip_that_is_not_there() {
    let mut cockpit = Cockpit::new();
    cockpit.press();
    let states = |cockpit: &Cockpit, labels: &[&str]| -> Vec<bool> {
        let keys = cockpit.on(RIGHT).softkeys.into_iter().flatten();
        let its = keys.filter(|key| labels.contains(&key.label));
        its.map(|key| key.look != Look::Subdued).collect()
    };
    let leans = ["CYL SLCT", "Assist"];
    cockpit.keys(RIGHT, &["Engine", "Lean"]);
    assert_eq!(states(&cockpit, &leans), [true; 2]);
    cockpit.keys(LEFT, &["Engine", "System"]);
    assert_eq!(states(&cockpit, &leans), [false; 2]);
    let chosen = |cockpit: &Cockpit| {
        let strip = cockpit.strip(RIGHT);
        (strip.page, strip.selected, strip.peaks)
    };
    let before = chosen(&cockpit);
    cockpit.keys(RIGHT, &leans);
    assert_eq!(chosen(&cockpit), before);
    cockpit.keys(RIGHT, &["Back", "Lean"]);
    assert_eq!(states(&cockpit, &leans), [true; 2]);
    // The fuel is entered only beside the page that shows it.
    let fuels = ["53 GAL", "-1 GAL"];
    cockpit.keys(RIGHT, &["Back", "System", "GAL REM", "53 GAL"]);
    assert_eq!(states(&cockpit, &fuels), [true; 2]);
    cockpit.keys(LEFT, &["Lean"]);
    assert_eq!(states(&cockpit, &fuels), [false; 2]);
    cockpit.keys(RIGHT, &["-1 GAL"]);
    assert_eq!(cockpit.flight.deck.counted.fuel.remaining(), 53.0);
}

/// The engine of another flight has not run lean yet.
///
/// [2: EIS-079]
#[test]
fn a_new_flight_forgets_the_peaks_of_the_last_one() {
    let mut cockpit = Cockpit::new();
    cockpit.press();
    cockpit.keys(RIGHT, &["Engine", "Lean", "Assist"]);
    let peak = |cockpit: &Cockpit| cockpit.strip(LEFT).peaks.unwrap()[0];
    for celsius in [700.0, 680.0] {
        cockpit.exhausts = Some(celsius);
        cockpit.wait(Duration::from_secs(1));
    }
    assert_eq!(peak(&cockpit), Some(1_292.0));
    cockpit.flight.deck.new_flight();
    cockpit.wait(Duration::from_secs(1));
    assert_eq!(peak(&cockpit), None);
}

/// The other display fails while the crew works on the flight display.
///
/// [2: SYS-451 failure]
#[test]
fn what_is_open_on_the_flight_display_stays_when_the_other_one_fails_and_comes_back() {
    for displays in [ALONE, [Works, Stopped]] {
        // A window with its cursor.
        let mut cockpit = Cockpit::new();
        for act in [Act::FlightPlan, Act::LargeFms(1)] {
            cockpit.go(&[Hand { on: LEFT, act }]);
        }
        let window = cockpit.on(LEFT).window;
        assert!(matches!(window, Some(Window::Plan(_))));
        for state in [displays, BOTH] {
            cockpit.with(state);
            assert_eq!(cockpit.on(LEFT).window, window, "{displays:?}");
        }
        // A code of which two digits are entered.
        let mut cockpit = Cockpit::new();
        cockpit.keys(LEFT, &["XPDR", "Code", "1", "2"]);
        let code = |cockpit: &Cockpit| cockpit.on(LEFT).transponder.unwrap().code;
        for state in [displays, BOTH] {
            cockpit.with(state);
            assert_eq!(code(&cockpit), [Some(1), Some(2), None, None]);
        }
        cockpit.keys(LEFT, &["3", "4"]);
        assert_eq!(code(&cockpit), [1, 2, 3, 4].map(Some));
        // The levels of the strip go with it.
        for path in [&["Engine"][..], &["Engine", "System", "GAL REM"]] {
            let mut cockpit = Cockpit::new();
            cockpit.with(displays);
            cockpit.keys(LEFT, path);
            cockpit.with(BOTH);
            assert_eq!(labels_of(&cockpit.on(LEFT).softkeys)[0], "CAS", "{path:?}");
        }
    }
}

/// The setting is turned on both displays while both show the instruments.
#[test]
fn a_click_counts_once_with_both_displays_in_reversion() {
    let mut cockpit = Cockpit::new();
    cockpit.press();
    let turn = |on| Hand {
        on,
        act: Act::AltimeterSetting(1),
    };
    cockpit.go(&[turn(LEFT), turn(RIGHT)]);
    let hundredths = 2_994;
    assert_eq!(
        cockpit.on(LEFT).altimeter,
        AltimeterSetting::InchesOfMercury { hundredths }
    );
}

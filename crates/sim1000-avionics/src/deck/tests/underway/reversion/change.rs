// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Each way into reversion and back, with whatever is open on the display that goes on. That there is never none
//! with the flight instruments while one works, every step of a [`Cockpit`] shows.

use super::*;
use crate::chimes::Chime;
use crate::flight_display::Window;
use crate::minimum_altitude::Stage;
use crate::softkeys::levels::LEVEL_TIME;
use crate::utility::UtilityPage;

/// What puts a display into reversion.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Cause {
    /// This display fails so.
    Fails(Display, State),
    /// The flight display no longer hears the other one.
    Cut,
    /// The crew presses the button.
    Button,
}
use Cause::{Button, Cut, Fails};

/// Those that put the flight display into it, and those that put the other one into it.
pub(super) const FOR_LEFT: [Cause; 4] = [Fails(RIGHT, NoPower), Fails(RIGHT, Stopped), Cut, Button];
pub(super) const FOR_RIGHT: [Cause; 3] = [Fails(LEFT, NoPower), Fails(LEFT, Stopped), Button];

/// What the crew has open there, each by what it does for that.
const HALF_A_CODE: &[Act] = &[Act::Softkey(8), Act::Softkey(8), Act::Softkey(2)];
const HALF_BY_KNOB: &[Act] = &[Act::Softkey(8), Act::Softkey(8), Act::SmallFms(2)];
/// The same with the other two digits, whose time to take effect has not run out.
const WHOLE_BY_KNOB: &[Act] = &[
    Act::Softkey(8),
    Act::Softkey(8),
    Act::SmallFms(2),
    Act::LargeFms(1),
];
/// What opens the lists of the waypoints on an empty entry, goes to the second one, and to the first that it has.
const OPEN_LISTS: Act = Act::SmallFms(-1);
const NEAREST: Act = Act::SmallFms(1);
const NEXT: Act = Act::LargeFms(1);
const ON_LEFT: [&[Act]; 14] = [
    &[],
    // The messages, the references and their menu, the plan and its menu, the way direct, the nearest airports.
    &[Act::Softkey(12)],
    &[Act::Softkey(10), Act::LargeFms(1)],
    &[Act::Softkey(10), Act::Menu],
    &[Act::FlightPlan, Act::LargeFms(1)],
    &[Act::FlightPlan, Act::Menu],
    &[Act::DirectTo, Act::SmallFms(2)],
    &[Act::Softkey(11)],
    // An airport highlighted in the list of the nearest, over the way direct and over the plan.
    &[Act::DirectTo, OPEN_LISTS, NEAREST, NEXT],
    &[Act::FlightPlan, OPEN_LISTS, NEAREST, NEXT],
    // A level of the softkeys.
    &[Act::Softkey(4), Act::Softkey(2)],
    HALF_A_CODE,
    HALF_BY_KNOB,
    WHOLE_BY_KNOB,
];
const ON_RIGHT: [(&str, &[Act]); 13] = [
    ("Navigation Map", &[]),
    ("Navigation Map", &[Act::Softkey(3)]),
    ("Navigation Map", &[Act::DirectTo, Act::SmallFms(2)]),
    ("Navigation Map", &[Act::SmallFms(1)]),
    ("Active Flight Plan", &[Act::PushFms, Act::LargeFms(1)]),
    ("Active Flight Plan", &[Act::Menu]),
    ("Utility", &[Act::PushFms, Act::LargeFms(1)]),
    ("System Setup 1", &[Act::Softkey(10)]),
    // An airport highlighted in the list of the nearest, over the way direct and over the plan.
    (
        "Navigation Map",
        &[Act::DirectTo, OPEN_LISTS, NEAREST, NEXT],
    ),
    (
        "Active Flight Plan",
        &[Act::PushFms, OPEN_LISTS, NEAREST, NEXT],
    ),
    // A transition altitude of which one figure is entered, and what a field of the data bar can tell.
    (
        "System Setup 1",
        &[Act::PushFms, Act::LargeFms(5), Act::SmallFms(1)],
    ),
    (
        "System Setup 1",
        &[Act::PushFms, Act::LargeFms(14), Act::SmallFms(1)],
    ),
    ("User WPT Information", &[Act::PushFms, Act::SmallFms(1)]),
];

impl Cockpit {
    /// A cockpit in level flight in which nothing is selected as at first.
    pub(super) fn with_selections() -> Self {
        let mut cockpit = Self::of(selections::with_everything_selected());
        let services = [("Tower", facility::TOWER)];
        cockpit.database.fields = Vec::from([facility::with("KCCC", 20.0, &services)]);
        cockpit.flight.says.pitch_deg = Some(0.0);
        cockpit.settle();
        cockpit
    }

    pub(super) fn act_on(&mut self, on: Display, acts: &[Act]) {
        for act in acts {
            self.go(&[Hand { on, act: *act }]);
        }
    }

    /// Turns the knobs of the other display until this page is there.
    fn turn_to(&mut self, page: &str) {
        for _ in 0..12 {
            for _ in 0..12 {
                if self.pages().unwrap().title == page {
                    return;
                }
                self.act_on(RIGHT, &[Act::SmallFms(1)]);
            }
            self.act_on(RIGHT, &[Act::LargeFms(1)]);
        }
        panic!("no page {page}");
    }

    /// Takes one long step.
    pub(super) fn skip(&mut self, time: Duration) {
        self.flight.now = self.flight.now.after(time);
        self.step(&[]);
    }

    /// Goes on to the next whole second, at which everything that flashes is in sight.
    fn settle(&mut self) {
        let after = self.flight.now.micros().wrapping_add(1);
        self.flight.now = Time::from_micros(after.next_multiple_of(1_000_000));
        self.step(&[]);
        assert!(!is_dark(self.flight.now));
    }

    pub(super) fn begin(&mut self, cause: Cause) {
        match cause {
            Fails(LEFT, state) => self.with([state, Works]),
            Fails(RIGHT, state) => self.with([Works, state]),
            Cut => {
                self.silent = Some(2);
                self.go(&[]);
            }
            Button => self.press(),
        }
    }

    /// Ends it, and goes on until it is over.
    pub(super) fn end(&mut self, cause: Cause) {
        match cause {
            Fails(..) => self.with([Works; 2]),
            Cut => {
                self.silent = None;
                self.go(&[]);
            }
            Button => {
                self.press();
                self.skip(Duration::from_secs(5));
            }
        }
        assert_eq!(self.mode(), [false, false]);
    }

    /// All that the crew has selected, on each display that shows the flight instruments, whose attitude is
    /// there.
    fn selected(&self) -> Vec<String> {
        let shown = Display::ALL
            .iter()
            .filter_map(|which| self.instruments(*which));
        shown
            .inspect(|shown| assert!(shown.attitude.pitch.valid().is_some()))
            .map(selections::selected)
            .collect()
    }
}

/// [2: PFD-292 failure]
#[test]
fn nothing_that_is_selected_jumps_at_any_change() {
    for cause in FOR_LEFT.into_iter().chain(FOR_RIGHT) {
        let mut cockpit = Cockpit::with_selections();
        let before = cockpit.selected();
        let [before] = &before[..] else {
            panic!("{before:?}");
        };
        let same = |cockpit: &Cockpit| cockpit.selected().iter().all(|its| its == before);
        cockpit.begin(cause);
        assert!(same(&cockpit), "{cause:?}");
        cockpit.go(&[]);
        assert!(same(&cockpit), "{cause:?}");
        cockpit.end(cause);
        assert!(same(&cockpit), "{cause:?}");
    }
    // From one display to the other in one step.
    let mut cockpit = Cockpit::with_selections();
    let before = cockpit.selected();
    for displays in [
        [Works, NoPower],
        [NoPower, Works],
        [Stopped, Works],
        [Works, Stopped],
    ] {
        cockpit.with(displays);
        assert_eq!(cockpit.selected(), before, "{displays:?}");
    }
}

/// What the units measure has its ways past the display that failed, and nobody has to do anything for that.
///
/// [2: SYS-078 failure]
#[test]
fn all_that_is_measured_is_on_the_display_that_is_left_from_the_first_step_on() {
    let causes = FOR_LEFT.map(|cause| (LEFT, cause)).into_iter();
    for (which, cause) in causes.chain(FOR_RIGHT.map(|cause| (RIGHT, cause))) {
        let mut cockpit = Cockpit::with_selections();
        cockpit.begin(cause);
        let shown = cockpit.instruments(which).unwrap();
        assert!(shown.attitude.pitch.valid().is_some(), "{cause:?}");
        assert!(shown.altitude.valid().is_some(), "{cause:?}");
        assert!(shown.engine.unwrap().speed.at.is_some(), "{cause:?}");
        let code = Some([1, 2, 0, 0].map(Some));
        assert_eq!(shown.transponder.map(|shown| shown.code), code, "{cause:?}");
    }
}

/// [2: PFD-292 failure]
#[test]
fn a_click_counts_once_on_each_display_that_works() {
    let clicks = |cockpit: &mut Cockpit| {
        let heading = |cockpit: &Cockpit| {
            let mut all = Display::ALL
                .iter()
                .filter_map(|on| cockpit.instruments(*on));
            all.next().unwrap().selected_heading.unwrap()
        };
        let before = heading(cockpit);
        let act = Act::SelectedHeading(1);
        cockpit.go(&Display::ALL.map(|on| Hand { on, act }));
        heading(cockpit) - before
    };
    for cause in FOR_LEFT.into_iter().chain(FOR_RIGHT) {
        let mut cockpit = Cockpit::with_selections();
        assert_eq!(clicks(&mut cockpit), 2);
        cockpit.begin(cause);
        let is_alone = matches!(cause, Fails(..));
        let expected = if is_alone { 1 } else { 2 };
        assert_eq!(clicks(&mut cockpit), expected, "{cause:?}");
        cockpit.end(cause);
        assert_eq!(clicks(&mut cockpit), 2, "{cause:?}");
    }
}

/// [2: SYS-451]
#[test]
fn whatever_is_open_on_the_flight_display_is_there_through_each_change() {
    for (cause, acts) in FOR_LEFT
        .iter()
        .flat_map(|cause| ON_LEFT.map(|acts| (*cause, acts)))
    {
        let mut cockpit = Cockpit::with_selections();
        // Until what the display says of the satellites at first is gone.
        cockpit.skip(Duration::from_secs(10));
        let closed = *cockpit.instruments(LEFT).unwrap();
        cockpit.act_on(LEFT, acts);
        cockpit.settle();
        let before = *cockpit.instruments(LEFT).unwrap();
        assert!(acts.is_empty() || before != closed, "{acts:?}");
        cockpit.begin(cause);
        cockpit.settle();
        let during = cockpit.instruments(LEFT).unwrap();
        assert!(during.engine.is_some());
        assert_eq!(during.window, before.window, "{cause:?} {acts:?}");
        cockpit.end(cause);
        cockpit.settle();
        let after = cockpit.instruments(LEFT).unwrap();
        // The time for a code that lacks digits runs out before the button ends the mode.
        if (cause, acts) != (Button, HALF_A_CODE) {
            assert!(*after == before, "{cause:?} {acts:?}");
        }
    }
}

/// The display that takes over begins with the first level and nothing open, and has its page back after that.
///
/// [2: SYS-452]
#[test]
fn whatever_is_open_on_the_other_display_gives_way_to_the_attitude_and_comes_back() {
    for (cause, (page, acts)) in FOR_RIGHT
        .iter()
        .flat_map(|cause| ON_RIGHT.map(|on| (*cause, on)))
    {
        let mut cockpit = Cockpit::with_selections();
        cockpit.turn_to(page);
        // The names of the pages go after a while.
        cockpit.skip(Duration::from_secs(4));
        let closed = *cockpit.pages().unwrap();
        cockpit.act_on(RIGHT, acts);
        cockpit.settle();
        let mut before = *cockpit.pages().unwrap();
        let is_same = (before.softkeys, before.window) == (closed.softkeys, closed.window)
            && (before.direct, before.plan) == (closed.direct, closed.plan)
            && (before.menu, before.setup, before.user) == (closed.menu, closed.setup, closed.user)
            && before.utility.map(|its| its.cursor) == closed.utility.map(|its| its.cursor);
        assert!(acts.is_empty() || !is_same, "{page} {acts:?}");
        cockpit.begin(cause);
        cockpit.settle();
        assert_eq!(cockpit.pages(), None);
        let during = cockpit.instruments(RIGHT).unwrap();
        assert_eq!(during.window, None, "{cause:?} {page} {acts:?}");
        assert_eq!(during.softkeys[0].map(|key| key.label), Some("Engine"));
        // What the crew does there meanwhile is done to the instruments, not to the page.
        cockpit.act_on(
            RIGHT,
            &[Act::Softkey(10), Act::LargeFms(1), Act::Softkey(10)],
        );
        cockpit.act_on(RIGHT, WHOLE_BY_KNOB);
        assert_ne!(cockpit.code(RIGHT), once::HAS);
        cockpit.end(cause);
        cockpit.settle();
        let after = *cockpit.pages().unwrap();
        // The time of the window with the names went on behind the instruments,
        if cause == Button {
            before.window = None;
        }
        // and so did what is measured of the flight.
        assert!(after.engine.in_service > before.engine.in_service);
        before.engine.in_service = after.engine.in_service;
        if let (Some(was), Some(is)) = (&mut before.utility, after.utility) {
            assert!(is.flight.1 > was.flight.1);
            *was = UtilityPage {
                generic: was.generic,
                scheduled: was.scheduled,
                cursor: was.cursor,
                ..is
            };
        }
        assert!(after == before, "{cause:?} {page} {acts:?}");
        // The code that was begun there went with the instruments.
        cockpit.skip(Duration::from_secs(11));
        assert_eq!(cockpit.codes, [], "{cause:?} {page} {acts:?}");
    }
}

/// The flight display fails while a warning rings, and the key of the other one acknowledges it.
#[test]
fn a_warning_that_rings_is_acknowledged_on_the_display_that_takes_over() {
    let mut cockpit = Cockpit::with_selections();
    cockpit.wait(Duration::from_secs(20));
    cockpit.psi = 5.0;
    cockpit.wait(Duration::from_secs(5));
    let rings = |cockpit: &Cockpit| cockpit.flight.deck.sounds().chime;
    assert_eq!(rings(&cockpit), Some(Chime::Repeats));
    cockpit.with([NoPower, Works]);
    assert_eq!(rings(&cockpit), Some(Chime::Repeats));
    let shown = cockpit.instruments(RIGHT).unwrap();
    let key = shown.softkeys[11].map(|key| key.label);
    assert_eq!(key, Some("WARNING"));
    cockpit.act_on(RIGHT, &[Act::Softkey(12)]);
    assert_eq!(rings(&cockpit), None);
    cockpit.with([Works, Works]);
    assert_eq!(rings(&cockpit), None);
}

/// Half a code is no code for the time after an event, on this display as on the other one.
#[test]
fn an_event_ends_the_entry_on_the_display_that_has_taken_over() {
    let mut cockpit = Cockpit::with_selections();
    cockpit.with([NoPower, Works]);
    let code = |cockpit: &Cockpit| {
        let shown = cockpit.instruments(RIGHT).unwrap();
        shown.transponder.unwrap().code
    };
    let before = code(&cockpit);
    let enter = [8, 8, 2].map(Act::Softkey);
    cockpit.act_on(RIGHT, &enter);
    assert_ne!(code(&cockpit), before);
    let flight = &mut cockpit.flight;
    let set = flight
        .events
        .happen(flight.now, Of::Deck, Happening::ClockSet);
    flight.deck.hear(&set).unwrap();
    cockpit.go(&[]);
    assert_eq!(code(&cockpit), before);
}

/// The window is open on the display that is in reversion itself, and is not there the next time.
#[test]
fn a_window_over_the_instruments_goes_with_them() {
    let mut cockpit = Cockpit::with_selections();
    for _ in 0..2 {
        cockpit.with([NoPower, Works]);
        assert_eq!(cockpit.instruments(RIGHT).unwrap().window, None);
        cockpit.act_on(RIGHT, &[Act::FlightPlan]);
        let window = cockpit.instruments(RIGHT).unwrap().window;
        assert!(matches!(window, Some(Window::Plan(_))));
        cockpit.with([Works, Works]);
    }
}

/// The key is held when the flight display fails, and nobody hears that it is let go.
#[test]
fn a_key_that_is_held_does_not_turn_the_page_behind_the_instruments() {
    let mut cockpit = Cockpit::with_selections();
    cockpit.turn_to("Utility");
    cockpit.act_on(RIGHT, &[Act::Clear]);
    cockpit.with([NoPower, Works]);
    cockpit.wait(LEVEL_TIME);
    cockpit.with([Works, Works]);
    cockpit.go(&[]);
    assert_eq!(cockpit.pages().unwrap().page, "Utility");
}

/// The crew has pressed what was on the screen before, which is not there any more.
///
/// [2: SYS-450 limit]
#[test]
fn what_is_pressed_in_the_step_of_the_change_does_nothing() {
    let keys = (1..=12).map(Act::Softkey);
    let others = [Act::FlightPlan, Act::Menu, Act::SmallFms(1), Act::PushFms];
    for (on, act) in Display::ALL
        .into_iter()
        .flat_map(|on| keys.clone().chain(others).map(move |act| (on, act)))
    {
        // The one of them has nobody who presses anything.
        let mut both = [Cockpit::new(), Cockpit::new()];
        let hands: [&[Hand]; 2] = [&[], &[Hand { on, act }]];
        let begins = [BACKUP];
        for (cockpit, hand) in both.iter_mut().zip(hands) {
            cockpit.go(&[&begins, hand].concat());
            assert_eq!(cockpit.mode(), [true, true]);
        }
        let [one, other] = &both;
        assert!(one.flight.deck == other.flight.deck, "{on:?} {act:?}");
        for (cockpit, hand) in both.iter_mut().zip(hands) {
            cockpit.press();
            cockpit.wait(Duration::from_secs(5) - STEP);
            cockpit.go(hand);
            assert_eq!(cockpit.mode(), [false, false]);
        }
        let [one, other] = &both;
        assert!(one.flight.deck == other.flight.deck, "{on:?} {act:?}");
        // In the next step it does what it says.
        let mut one = both.into_iter().next().unwrap();
        one.go(&[Hand {
            on: LEFT,
            act: Act::FlightPlan,
        }]);
        assert!(one.instruments(LEFT).unwrap().window.is_some());
    }
}

/// The knobs that both displays have work on the one deck, whatever is shown.
#[test]
fn the_knobs_of_both_displays_work_in_the_step_of_the_change() {
    for on in Display::ALL {
        let mut cockpit = Cockpit::new();
        let before = cockpit.instruments(LEFT).unwrap().selected_heading;
        let act = Act::SelectedHeading(5);
        cockpit.go(&[BACKUP, Hand { on, act }]);
        let after = cockpit.instruments(LEFT).unwrap().selected_heading;
        assert_ne!(before, after, "{on:?}");
    }
}

/// Nobody sees for a step what the last flight had come down to.
#[test]
fn a_new_flight_has_reached_nothing_at_once() {
    let mut cockpit = Cockpit::with_selections();
    cockpit.press();
    cockpit.flight.says.altitude_ft = Some(1_100.0);
    cockpit.wait(Duration::from_secs(1));
    let stages = |cockpit: &Cockpit| {
        Display::ALL.map(|which| {
            let minimum = cockpit.instruments(which).unwrap().settings.minimum;
            minimum.unwrap().stage
        })
    };
    assert_eq!(stages(&cockpit), [Stage::Reached; 2]);
    cockpit.flight.deck.new_flight();
    assert_eq!(stages(&cockpit), [Stage::Set; 2]);
}

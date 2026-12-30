// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use std::format;
use std::string::{String, ToString};
use std::vec::Vec;

use super::*;
use crate::setup::profiles::{DEFAULT_NAME, FACTORY_NAME};
use crate::setup_page::{Line, ProfileWindow, Task};

const BOTH: [u8; 2] = [FIRST_PAGE, SECOND_PAGE];
/// The clicks of the small ring for the letters `A` and `B` of a new name, and that with which it is confirmed.
const AB: [Act; 4] = [
    Act::SmallFms(1),
    Act::LargeFms(1),
    Act::SmallFms(2),
    Act::Enter,
];

impl Flight {
    fn profile_window(&self) -> Option<ProfileWindow> {
        self.setup_page().profiles.window
    }

    /// The line of the window at which the cursor is.
    fn at(&self) -> Option<Line> {
        self.profile_window().map(|window| window.line)
    }

    /// The active one, how many the crew has made, and the names in a list that is open.
    fn profiles(&self) -> (String, usize, Vec<String>) {
        let shown = self.setup_page().profiles;
        let names = shown.list.map(|list| {
            let names = list.names.into_iter().filter(|name| !name.is_empty());
            names.map(|name| name.to_string()).collect()
        });
        (
            shown.name.to_string(),
            shown.made,
            names.unwrap_or_default(),
        )
    }

    /// Makes one by hand that has the settings of a new display.
    fn make(&mut self, letters: &[Act], activates: bool) {
        self.go_to(Field::CreateProfile);
        self.set_up(&[Act::Enter]);
        self.set_up(letters);
        self.set_up(&[Act::Enter]);
        assert_eq!(self.at(), Some(Line::Do));
        self.set_up(&[Act::LargeFms(activates.into()), Act::Enter]);
        assert_eq!(self.profile_window(), None);
    }
}

/// [2: SYS-314] [2: SYS-325] [2: SYS-466] [2: SYS-469] [2: SYS-471]
#[test]
fn a_profile_is_made_on_either_page_and_active_when_the_crew_says_so() {
    for (page, activates) in BOTH.into_iter().zip([false, true]) {
        let mut flight = opened();
        flight.deck.take_setup(fahrenheit());
        flight.set_up(&[Act::Softkey(page), Act::PushFms]);
        // The cursor begins at the active one, and there is nothing to delete or to rename.
        assert_eq!(flight.field(), Some(Field::Profile));
        assert_eq!(flight.profiles(), (DEFAULT_NAME.into(), 0, Vec::new()));
        flight.set_up(&[Act::LargeFms(1)]);
        assert_eq!(flight.field(), Some(Field::CreateProfile));
        flight.set_up(&[Act::SmallFms(1), Act::Enter]);
        let window = flight.profile_window().unwrap();
        assert_eq!((window.task, window.line), (Task::Create, Line::Name));
        flight.set_up(&AB);
        assert_eq!(flight.profile_window().unwrap().name.as_str(), "AB");
        assert_eq!(flight.at(), Some(Line::Profile));
        let bases = |flight: &Flight| flight.profiles().2;
        assert_eq!(bases(&flight), Vec::<String>::new());
        flight.set_up(&[Act::SmallFms(1)]);
        assert_eq!(bases(&flight), [FACTORY_NAME, DEFAULT_NAME]);
        flight.set_up(&[Act::Enter]);
        assert_eq!(
            flight.profile_window().unwrap().profile.as_str(),
            DEFAULT_NAME
        );
        assert_eq!(flight.at(), Some(Line::Do));
        flight.set_up(&[Act::LargeFms(activates.into()), Act::Enter]);
        assert_eq!(flight.profile_window(), None);
        let active = if activates { "AB" } else { DEFAULT_NAME };
        assert_eq!(flight.profiles(), (active.into(), 1, Vec::new()));
        // Either way what is set has been that of the active one, which is the basis.
        assert_eq!(*flight.deck.setup(), fahrenheit());
        assert_eq!(flight.field(), Some(Field::CreateProfile));
        flight.set_up(&[Act::LargeFms(1)]);
        assert_eq!(flight.field(), Some(Field::DeleteProfile));
    }
}

/// [2: SYS-326] [2: SYS-466]
#[test]
fn the_crew_goes_over_to_another_profile_and_its_settings_count() {
    let mut flight = opened();
    flight.deck.take_setup(fahrenheit());
    flight.make(&AB, false);
    flight.go_to(Field::Profile);
    flight.set_up(&[Act::SmallFms(1)]);
    let open = ("AB".into(), 1, std::vec![DEFAULT_NAME.into(), "AB".into()]);
    assert_eq!(flight.profiles(), open);
    // It is not taken before it is confirmed.
    assert_eq!(*flight.deck.setup(), fahrenheit());
    flight.set_up(&[Act::Clear, Act::ClearReleased]);
    assert_eq!(flight.profiles(), (DEFAULT_NAME.into(), 1, Vec::new()));
    // Beyond the last one there is none.
    flight.set_up(&[Act::SmallFms(3), Act::Enter]);
    assert_eq!(flight.profiles(), ("AB".into(), 1, Vec::new()));
    assert_eq!(*flight.deck.setup(), Setup::default());
    assert_eq!(flight.field(), Some(Field::Profile));
    // What is set from now on is set for this one alone.
    flight.go_to(Field::Position);
    flight.set_up(&[Act::SmallFms(1), Act::Enter]);
    flight.go_to(Field::Profile);
    flight.set_up(&[Act::SmallFms(-1), Act::Enter]);
    assert_eq!(*flight.deck.setup(), fahrenheit());
    flight.set_up(&[Act::SmallFms(1), Act::Enter]);
    assert_eq!(flight.right().units.position, PositionFormat::Seconds);
    assert_eq!(flight.right().units.temperature, TemperatureUnit::Celsius);
}

/// [2: SYS-327] [2: SYS-328] [2: SYS-469]
#[test]
fn a_profile_gets_another_name() {
    let mut flight = opened();
    flight.make(&AB, false);
    flight.make(&[Act::SmallFms(3), Act::Enter], true);
    flight.go_to(Field::RenameProfile);
    flight.set_up(&[Act::Enter]);
    // The active one is offered, and the one that is always there is not in the list.
    assert_eq!(flight.profile_window().unwrap().profile.as_str(), "C");
    assert_eq!(flight.at(), Some(Line::Profile));
    flight.set_up(&[Act::SmallFms(-3)]);
    assert_eq!(flight.profiles().2, ["AB", "C"]);
    flight.set_up(&[Act::Enter]);
    let window = flight.profile_window().unwrap();
    assert_eq!(
        (window.profile.as_str(), window.name.as_str()),
        ("AB", "AB")
    );
    assert_eq!(window.line, Line::Name);
    // The name that it has is not one that another profile has taken.
    flight.set_up(&[Act::Enter]);
    assert_eq!(flight.at(), Some(Line::Do));
    flight.set_up(&[Act::LargeFms(-1)]);
    assert_eq!(flight.at(), Some(Line::Name));
    // The entry begins with it.
    flight.set_up(&[Act::SmallFms(1), Act::Enter, Act::Enter]);
    assert_eq!(flight.profile_window(), None);
    assert_eq!(flight.profiles(), ("C".into(), 2, Vec::new()));
    flight.go_to(Field::Profile);
    flight.set_up(&[Act::SmallFms(-1)]);
    assert_eq!(flight.profiles().2, [DEFAULT_NAME, "BB", "C"]);
}

/// [2: SYS-329] [2: SYS-468]
#[test]
fn a_profile_that_is_deleted_leaves_the_settings_to_the_one_that_is_always_there() {
    let mut flight = opened();
    flight.deck.take_setup(fahrenheit());
    flight.make(&AB, true);
    assert_eq!(*flight.deck.setup(), Setup::default());
    flight.go_to(Field::DeleteProfile);
    flight.set_up(&[Act::Enter]);
    assert_eq!(flight.at(), Some(Line::Profile));
    flight.set_up(&[Act::SmallFms(1)]);
    assert_eq!(flight.profiles().2, ["AB"]);
    flight.set_up(&[Act::Enter]);
    assert_eq!((flight.at(), flight.profiles().1), (Some(Line::Do), 1));
    flight.set_up(&[Act::Enter]);
    assert_eq!(flight.profiles(), (DEFAULT_NAME.into(), 0, Vec::new()));
    assert_eq!(*flight.deck.setup(), fahrenheit());
    // The button at which the cursor was is dark now, so it goes back to one that is not.
    assert_eq!(flight.field(), Some(Field::CreateProfile));
}

/// [2: SYS-325 invalid] [2: SYS-467 invalid]
#[test]
fn a_name_that_cannot_be_given_is_said_and_stays_to_be_corrected() {
    let mut flight = opened();
    flight.make(&AB, false);
    flight.go_to(Field::CreateProfile);
    flight.set_up(&[Act::Enter]);
    let refused = |flight: &Flight| {
        flight
            .profile_window()
            .map(|window| (window.line, window.is_refused))
    };
    // Without a name nothing is made, by whichever way.
    flight.set_up(&[Act::Enter]);
    assert_eq!(refused(&flight), Some((Line::Name, true)));
    flight.set_up(&[Act::LargeFms(2)]);
    assert_eq!(refused(&flight), Some((Line::Do, false)));
    flight.set_up(&[Act::Enter]);
    assert_eq!(refused(&flight), Some((Line::Name, true)));
    // The first letter is a blank.
    flight.set_up(&[Act::SmallFms(0), Act::SmallFms(1), Act::SmallFms(-1)]);
    flight.set_up(&[Act::LargeFms(1), Act::SmallFms(1), Act::Enter]);
    assert_eq!(refused(&flight), Some((Line::Name, true)));
    // The name of another one, which the crew goes on from.
    flight.set_up(&[Act::LargeFms(-1), Act::SmallFms(1), Act::LargeFms(1)]);
    assert_eq!(refused(&flight), Some((Line::Name, false)));
    flight.set_up(&[Act::SmallFms(1), Act::Enter]);
    assert_eq!(refused(&flight), Some((Line::Name, true)));
    flight.set_up(&[Act::SmallFms(1), Act::Enter]);
    assert_eq!(refused(&flight), Some((Line::Profile, false)));
    assert_eq!(flight.profile_window().unwrap().name.as_str(), "AC");
    assert_eq!(flight.profiles().1, 1);
}

/// [2: SYS-325] [2: SYS-328] [2: SYS-329] [2: SYS-469]
#[test]
fn a_window_that_is_left_does_nothing() {
    let last = Act::LargeFms(9);
    let ways: [&[Act]; 6] = [
        &[last, Act::Enter],
        &[Act::Clear],
        &[Act::PushFms],
        &[Act::Menu],
        &[Act::DirectTo],
        &[Act::Softkey(SECOND_PAGE)],
    ];
    for field in [
        Field::CreateProfile,
        Field::RenameProfile,
        Field::DeleteProfile,
    ] {
        for way in ways {
            let mut flight = opened();
            flight.make(&AB, true);
            let before = flight.deck.crew_profiles().clone();
            flight.go_to(field);
            flight.set_up(&[Act::Enter]);
            assert!(flight.profile_window().is_some());
            flight.set_up(way);
            assert_eq!(flight.profile_window(), None, "{field:?} {way:?}");
            assert_eq!(*flight.deck.crew_profiles(), before, "{field:?} {way:?}");
        }
    }
}

/// [2: SYS-469]
#[test]
fn what_is_begun_in_a_window_is_taken_back_before_the_window_goes() {
    let mut flight = opened();
    flight.go_to(Field::CreateProfile);
    flight.set_up(&[Act::Enter, Act::SmallFms(1)]);
    assert!(flight.profile_window().unwrap().entry.is_some());
    let clear = [Act::Clear, Act::ClearReleased];
    flight.set_up(&clear);
    assert_eq!(flight.profile_window().unwrap().entry, None);
    flight.set_up(&[Act::LargeFms(1), Act::SmallFms(1)]);
    assert_eq!(flight.profiles().2.len(), 2);
    flight.set_up(&clear);
    assert_eq!(flight.profiles().2.len(), 0);
    assert_eq!(
        flight.profile_window().unwrap().profile.as_str(),
        FACTORY_NAME
    );
    // What was not confirmed goes with the way to another line too.
    flight.set_up(&[Act::SmallFms(1), Act::LargeFms(1)]);
    assert_eq!(
        flight.profile_window().unwrap().profile.as_str(),
        FACTORY_NAME
    );
    flight.set_up(&clear);
    assert_eq!(flight.profile_window(), None);
    assert_eq!(flight.field(), Some(Field::CreateProfile));
}

/// [2: SYS-314 limit] [2: SYS-471]
#[test]
fn with_25_profiles_none_is_made_and_the_list_goes_on_beyond_its_lines() {
    let mut flight = opened();
    let mut all = flight.deck.crew_profiles().clone();
    for place in 0..25 {
        let name = crate::setup::profiles::ProfileName::new(&format!("P{place}")).unwrap();
        let basis = crate::setup::profiles::Basis::Factory;
        all.create(name, basis, &Setup::default()).unwrap();
    }
    flight.deck.take_crew_profiles(&all);
    flight.go_to(Field::Profile);
    flight.set_up(&[Act::LargeFms(1)]);
    assert_eq!(flight.field(), Some(Field::DeleteProfile));
    flight.set_up(&[Act::LargeFms(-1), Act::SmallFms(9)]);
    let list = flight.setup_page().profiles.list.unwrap();
    assert_eq!((list.above, list.chosen, list.all), (5, 9, 26));
    assert_eq!(
        (list.names[0].as_str(), list.names[4].as_str()),
        ("P4", "P8")
    );
    flight.set_up(&[Act::SmallFms(60)]);
    let list = flight.setup_page().profiles.list.unwrap();
    assert_eq!((list.above, list.names[7].as_str()), (18, "P24"));
}

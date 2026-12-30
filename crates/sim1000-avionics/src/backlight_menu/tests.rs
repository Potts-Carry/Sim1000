// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo

extern crate std;

use std::string::{String, ToString};
use std::vec::Vec;

use super::*;

/// The menu of one display, and what is set.
#[derive(Clone, Copy)]
struct Tried {
    menu: Work,
    all: Backlights,
}

impl Tried {
    fn open() -> Self {
        let (mut menu, all) = (Work::default(), Backlights::default());
        menu.open();
        Self { menu, all }
    }

    fn after(mut self, acts: &[Act]) -> Self {
        for act in acts {
            self.menu.work(*act, &mut self.all);
        }
        self
    }

    /// What each line sets, and how.
    fn lines(&self) -> Vec<(Display, Lit, String)> {
        let lines = self.menu.window(&self.all).unwrap().lines.into_iter();
        let set = |set| match set {
            Backlight::Automatic => "Auto".to_string(),
            Backlight::Manual(intensity) => intensity.to_string(),
        };
        lines
            .map(|line| (line.display, line.lit, set(line.set)))
            .collect()
    }

    /// Where the highlight is.
    fn stands(&self) -> (Display, Field) {
        let lines = self.menu.window(&self.all).unwrap().lines.into_iter();
        let mut here = lines.filter_map(|line| Some((line.display, line.highlight?)));
        let place = here.next().unwrap();
        assert_eq!(here.next(), None);
        place
    }
}

const LEFT: Display = Display::Flight;
const RIGHT: Display = Display::MultiFunction;
/// Has the crew dim what is highlighted, and goes to its intensity.
const BY_HAND: [Act; 2] = [Act::SmallFms(1), Act::Enter];

/// [2: SYS-374] [2: SYS-460 limit]
#[test]
fn the_large_ring_goes_from_the_first_choice_to_the_names_and_choices_and_not_beyond() {
    let menu = Tried::open();
    assert_eq!(menu.stands(), (LEFT, Field::Choice));
    for (clicks, stands) in [
        (-1, (LEFT, Field::Name)),
        (-9, (LEFT, Field::Name)),
        (1, (RIGHT, Field::Name)),
        (2, (RIGHT, Field::Choice)),
        (9, (RIGHT, Field::Choice)),
    ] {
        let there = menu.after(&[Act::LargeFms(clicks)]);
        assert_eq!(there.stands(), stands, "{clicks}");
        assert_eq!(there.lines(), menu.lines());
    }
}

/// [2: SYS-375] [2: SYS-460]
#[test]
fn the_small_ring_turns_a_name_to_the_keys_and_back() {
    let (screen, keys) = (Lit::Screen, Lit::Keys);
    let lit = |menu: Tried| {
        menu.lines()
            .into_iter()
            .map(|line| line.1)
            .collect::<Vec<_>>()
    };
    let on_name = Tried::open().after(&[Act::LargeFms(-1)]);
    assert_eq!(lit(on_name), [screen, screen]);
    let turned = on_name.after(&[Act::SmallFms(1)]);
    assert_eq!(lit(turned), [keys, screen]);
    assert_eq!(lit(turned.after(&[Act::SmallFms(2)])), [keys, screen]);
    assert_eq!(lit(turned.after(&[Act::SmallFms(0)])), [keys, screen]);
    assert_eq!(lit(turned.after(&[Act::SmallFms(-1)])), [screen, screen]);
    let other = turned.after(&[Act::LargeFms(2), Act::SmallFms(1), Act::Enter]);
    assert_eq!(lit(other), [keys, keys]);
    // To confirm a name does nothing.
    assert_eq!(other.stands(), (RIGHT, Field::Name));
    // The next time both are about the screens again.
    let mut again = other;
    again.menu.close();
    again.menu.open();
    assert_eq!(lit(again), [screen, screen]);
}

/// [2: SYS-376] [2: SYS-460] [2: SYS-461]
#[test]
fn the_crew_sets_an_intensity_and_it_counts_at_once() {
    let menu = Tried::open();
    let set = |menu: Tried| {
        menu.lines()
            .into_iter()
            .map(|line| line.2)
            .collect::<Vec<_>>()
    };
    // What is left to the dimmer has no intensity to set.
    assert_eq!(menu.after(&[Act::Enter]).stands(), (LEFT, Field::Choice));
    let chosen = menu.after(&[Act::SmallFms(1)]);
    assert_eq!(set(chosen), ["100.00%", "Auto"]);
    assert_eq!(chosen.stands(), (LEFT, Field::Choice));
    let there = menu.after(&BY_HAND);
    assert_eq!(there.stands(), (LEFT, Field::Intensity));
    let turned = there.after(&[Act::LargeFms(-4), Act::SmallFms(-3)]);
    assert_eq!(set(turned), ["57.00%", "Auto"]);
    assert_eq!(turned.stands(), (LEFT, Field::Intensity));
    // Once more by hand changes nothing, and the way back goes over the dimmer.
    let confirmed = turned.after(&[Act::Enter]);
    assert_eq!(confirmed.stands(), (LEFT, Field::Choice));
    assert_eq!(set(confirmed.after(&BY_HAND)), ["57.00%", "Auto"]);
    let back = confirmed.after(&[Act::SmallFms(-1)]);
    assert_eq!(set(back), ["Auto", "Auto"]);
    assert_eq!(set(back.after(&BY_HAND)), ["100.00%", "Auto"]);
    for (far, limit) in [(-99, "5.00%"), (99, "100.00%")] {
        let far = turned.after(&[Act::LargeFms(far)]);
        assert_eq!(set(far), [limit, "Auto"]);
    }
}

/// [2: SYS-375]
#[test]
fn the_keys_are_dimmed_apart_from_the_screen() {
    let to_keys = [Act::LargeFms(1), Act::SmallFms(1), Act::LargeFms(1)];
    let set = Tried::open().after(&to_keys).after(&BY_HAND);
    let set = set.after(&[Act::LargeFms(-5)]);
    let at = |lit| set.all.of(RIGHT, lit).intensity().to_string();
    assert_eq!([at(Lit::Keys), at(Lit::Screen)], ["50.00%", "100.00%"]);
    assert_eq!(set.all.of(LEFT, Lit::Keys), Backlight::Automatic);
}

/// [2: SYS-378]
#[test]
fn two_keys_take_it_away_and_what_was_set_stays() {
    let set = Tried::open().after(&BY_HAND).after(&[Act::LargeFms(-2)]);
    for key in [Act::Clear, Act::Menu] {
        let gone = set.after(&[key]);
        assert!(!gone.menu.is_open() && gone.menu.window(&gone.all).is_none());
        assert_eq!(gone.all, set.all);
        // What is not there does nothing.
        let on = gone.after(&[Act::SmallFms(-1), Act::LargeFms(1), Act::Enter]);
        assert_eq!((on.menu, on.all), (gone.menu, gone.all));
    }
    assert!(set.after(&[Act::PushFms]).menu.is_open());
}

/// In reversion both displays can have the menu.
#[test]
fn an_intensity_that_the_other_display_takes_away_is_not_set_any_more() {
    let mut set = Tried::open().after(&BY_HAND);
    set.all.set(LEFT, Lit::Screen, Backlight::Automatic);
    assert_eq!(set.stands(), (LEFT, Field::Choice));
    let on = set.after(&[Act::LargeFms(1)]);
    assert_eq!(on.stands(), (RIGHT, Field::Name));
    assert_eq!(on.all, Backlights::default());
}

// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use sim1000_avionics::setup::profiles::MOST;
use sim1000_avionics::setup_page::Line as Of;

use super::*;
use crate::colours::IDLE;

/// The page after this was done on it, with the cursor bright, and everything over it.
fn worked_on(acts: &[Act]) -> Vec<Vec<Seen>> {
    let mut deck = Deck::default();
    let mut now = Time::START;
    let mut step = |deck: &mut Deck, act: Option<Act>| {
        now = now.after(STEP);
        let on = Display::MultiFunction;
        let hands: Vec<_> = act.into_iter().map(|act| Hand { on, act }).collect();
        let handed = HandedOver::new(EventNumber::default(), &Readings::NONE);
        deck.step(now, handed, &hands, &EmptyNavDb).unwrap();
    };
    for act in [Act::LargeFms(3), Act::SmallFms(3)].iter().chain(acts) {
        step(&mut deck, Some(*act));
    }
    let shown = |deck: &Deck| deck.multi_function_display().unwrap().unit.shown().setup;
    while shown(&deck).is_some_and(|page| page.cursor.is_some_and(|cursor| cursor.is_dark)) {
        step(&mut deck, None);
    }
    told(shown(&deck).unwrap())
}

fn words(seen: &[Seen], colour: Rgba8) -> Vec<String> {
    let all = texts(seen, colour).into_iter();
    all.map(|(word, _)| word).collect()
}

use sim_glass::Rgba8;

/// Opens the window for a new profile, names it `A`, leaves its basis as it is and presses the button.
const MAKES: [Act; 7] = [
    Act::PushFms,
    Act::LargeFms(1),
    Act::Enter,
    Act::SmallFms(1),
    Act::Enter,
    Act::Enter,
    Act::Enter,
];

/// [2: SYS-314]
#[test]
fn the_box_has_the_active_profile_their_number_and_three_buttons_on_both_pages() {
    for part in [Part::First, Part::Second] {
        let mut shown = page();
        shown.part = part;
        shown.profiles.name = ProfileName::new("DEFAULT PROFILE").unwrap();
        let has = |shown: SetupPage| {
            let seen = told(shown).remove(0);
            let whole = pen::beside_buttons(Rect::new(166.9, 77.3, 838.6, 103.0), 0);
            let up = |(_, at): &(String, [f32; 2])| at[1] < 185.0;
            let of = |colour| {
                let all = texts(&seen, colour).into_iter().filter(up);
                all.map(|(word, _)| word).collect::<Vec<_>>()
            };
            assert!((whole.y - 100.7).abs() < 0.1);
            (of(CYAN), of(WHITE), of(IDLE))
        };
        let (cyan, white, dark) = has(shown);
        assert_eq!(cyan, ["DEFAULT PROFILE"]);
        assert_eq!(white, ["Crew Profile", "0", "25", "Create"]);
        assert_eq!(dark, ["Delete", "Rename"]);
        shown.profiles.made = MOST;
        let (_, white, dark) = has(shown);
        assert_eq!(white, ["Crew Profile", "25", "0", "Delete", "Rename"]);
        assert_eq!(dark, ["Create"]);
    }
}

/// [2: SYS-325] [2: SYS-467]
#[test]
fn the_window_has_the_cursor_and_says_why_a_name_is_not_taken() {
    let [begin @ .., _, _, _, _] = &MAKES;
    let scenes = worked_on(begin);
    let [page, window] = scenes.try_into().expect("a page and its window");
    assert_eq!(words(&page, BLACK), Vec::<String>::new());
    assert_eq!(words(&window, BLACK), ["________________"]);
    let white = words(&window, WHITE);
    assert_eq!(
        white,
        ["Create Profile", "Create", "Create & Activate", "Cancel"]
    );
    assert_eq!(words(&window, LABEL), ["Profile Name", "Based On"]);
    assert_eq!(words(&window, CYAN), ["FACTORY DEFAULTS"]);
    let refused = worked_on(&[&begin[..], &[Act::Enter]].concat()).remove(1);
    assert_eq!(
        words(&refused, WHITE)[4..],
        ["Profile name invalid. Enter a", "different profile name."]
    );
    // The letter at the cursor is dark on cyan.
    let entered = worked_on(&[&begin[..], &[Act::SmallFms(1)]].concat()).remove(1);
    assert_eq!(words(&entered, BLACK), ["A"]);
}

/// [2: SYS-325] [2: SYS-326]
#[test]
fn a_list_of_profiles_is_under_its_field() {
    let on_page = worked_on(&[&MAKES[..], &[Act::LargeFms(-1), Act::SmallFms(1)]].concat());
    let [page, list] = on_page.try_into().expect("a page and its list");
    assert_eq!(words(&list, BLACK), ["A"]);
    assert_eq!(words(&list, WHITE), ["DEFAULT PROFILE"]);
    let under = |seen: &[Seen], list: &[Seen]| {
        let y = |seen: &[Seen], colour| texts(seen, colour).first().map(|(_, at)| at[1]);
        let highest = areas(list, CYAN).len();
        assert_eq!(highest, 1);
        (y(seen, BLACK).unwrap(), y(list, WHITE).unwrap())
    };
    let (field, first) = under(&page, &list);
    assert!(first > field && first < field + 40.0, "{field} {first}");
    let [begin @ .., _, _] = &MAKES;
    let over = worked_on(&[&begin[..], &[Act::SmallFms(1)]].concat());
    let [_, window, list] = over.try_into().expect("a page, its window and a list");
    assert_eq!(words(&window, BLACK), ["DEFAULT PROFILE"]);
    assert_eq!(words(&list, WHITE), ["FACTORY DEFAULTS"]);
    let (field, first) = under(&window, &list);
    assert!(first > field && first < field + 40.0, "{field} {first}");
}

/// [2: SYS-328] [2: SYS-329]
#[test]
fn each_window_has_its_lines_and_all_of_them_are_in_it() {
    for (clicks, title, button) in [
        (1, "Delete Profile", "Delete"),
        (2, "Rename Profile", "Rename"),
    ] {
        let acts = [&MAKES[..], &[Act::LargeFms(clicks), Act::Enter]].concat();
        let window = worked_on(&acts).remove(1);
        assert_eq!(words(&window, WHITE), [title, button, "Cancel"]);
        assert_eq!(words(&window, BLACK), ["A"]);
    }
    let mut shown = page();
    for task in [Task::Create, Task::Rename, Task::Delete] {
        shown.profiles.window = Some(ProfileWindow {
            task,
            line: Of::Cancel,
            name: ProfileName::EMPTY,
            entry: None,
            profile: ProfileName::EMPTY,
            is_refused: true,
        });
        let field = window_field(&shown).unwrap();
        let seen = told(shown).remove(1);
        for colour in [WHITE, LABEL, CYAN, BLACK] {
            for (word, [x, y]) in texts(&seen, colour) {
                assert!(x > field.x && x < field.right(), "{word}");
                assert!(y > field.y && y < field.bottom() - 10.0, "{word}");
            }
        }
    }
}

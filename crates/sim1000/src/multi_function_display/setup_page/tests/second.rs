// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The boxes of the second page, and the channels of the radios on the first one.

use sim1000_avionics::setup::{ChannelSpacing, Headset, PageNavigation, Voice};

use super::*;

/// The second page with this setup.
fn second(setup: Setup) -> Vec<Seen> {
    let page = SetupPage {
        part: Part::Second,
        setup,
        ..page()
    };
    told(page).remove(0)
}

/// How many arrows a line has that are green, and how many that are dark, from the left.
fn arrows(seen: &[Seen], line: Line) -> [bool; 2] {
    let its = |colour| {
        let mut its = Vec::new();
        for corners in areas(seen, colour) {
            let [x, y] = corners[0];
            let is_here = (line.left..line.left + pen::WIDE).contains(&x);
            if corners.len() == 3 && is_here && (y - line.y).abs() < 6.0 {
                its.push(x);
            }
        }
        its
    };
    let (green, dark) = (its(GREEN), its(pen::DARK));
    assert_eq!(green.len() + dark.len(), 2);
    let mut all: Vec<_> = green.iter().map(|x| (*x, true)).collect();
    all.extend(dark.iter().map(|x| (*x, false)));
    all.sort_by(|(a, _), (b, _)| a.total_cmp(b));
    [all[0].1, all[1].1]
}

/// [2: SYS-350] [2: SYS-351]
#[test]
fn the_window_of_the_page_groups_has_a_switch_and_a_time() {
    for (changes_at_once, seconds, words, ways) in [
        (false, 3, ["Off", "3"], [[false, true], [true, true]]),
        (true, 10, ["On", "10"], [[true, false], [true, false]]),
        (false, 2, ["Off", "2"], [[false, true], [false, true]]),
    ] {
        let seen = second(Setup {
            pages: PageNavigation {
                changes_at_once,
                seconds,
            },
            ..Setup::default()
        });
        let labels = ["Change On 1st Click", "Timeout Seconds"];
        for number in 0..2 {
            let at = usize::from(number);
            let (all, cyan) = line(&seen, &PAGES, number);
            assert_eq!(all, format!("{}{}", labels[at], words[at]));
            assert_eq!(cyan, words[at]);
            assert_eq!(arrows(&seen, PAGES.line(number)), ways[at], "{all}");
        }
    }
}

/// [2: SYS-352] [2: CNS-150] [2: CNS-151]
#[test]
fn what_is_heard_has_a_voice_and_two_switches_for_each_headset() {
    let labels = [
        "Pilot 3D Audio",
        "Pilot L-R Swap",
        "Copilot 3D Audio",
        "Copilot L-R Swap",
    ];
    let of = |lit: usize| {
        let is = |number| lit == number;
        let headset = |first| Headset {
            is_spatial: is(first),
            is_swapped: is(first + 1),
        };
        let voice = if is(0) { Voice::Male } else { Voice::Female };
        Audio {
            voice,
            pilot: headset(1),
            copilot: headset(3),
        }
    };
    for lit in 0..5 {
        let seen = second(Setup {
            audio: of(lit),
            ..Setup::default()
        });
        let voice = if lit == 0 { "Male" } else { "Female" };
        assert_eq!(
            line(&seen, &AUDIO, 0),
            (format!("Voice{voice}"), voice.into())
        );
        for (number, label) in (1..).zip(labels) {
            let is_on = usize::from(number) == lit;
            let word = if is_on { "On" } else { "Off" };
            let expected = (format!("{label}{word}"), word.into());
            assert_eq!(line(&seen, &AUDIO, number), expected);
            assert_eq!(arrows(&seen, AUDIO.line(number)), [is_on, !is_on]);
        }
    }
}

/// [2: CNS-071]
#[test]
fn the_channels_are_told_by_how_far_they_are_apart() {
    for (channels, said) in [
        (ChannelSpacing::Wide, "25.0 kHz"),
        (ChannelSpacing::Narrow, "8.33 kHz"),
    ] {
        let mut shown = page();
        shown.setup.channels = channels;
        let seen = told(shown).remove(0);
        assert_eq!(line(&seen, &COM, 0).1, said);
    }
}

/// The box is at the top, and stays away where the aircraft has no protection.
///
/// [2: ESP-017 limit] [2: ESP-039 limit]
#[test]
fn the_protection_has_a_box_where_there_is_one() {
    for (protection, said) in [
        (Some(true), Some(("Enabled", [true, false]))),
        (Some(false), Some(("Disabled", [false, true]))),
        (None, None),
    ] {
        let page = SetupPage {
            part: Part::Second,
            protection,
            ..page()
        };
        let seen = told(page).remove(0);
        let names = texts(&seen, WHITE);
        let has_box = names.iter().any(|(word, _)| word == PROTECTION.name);
        assert_eq!(has_box, said.is_some());
        let Some((word, ways)) = said else {
            continue;
        };
        let (all, cyan) = line(&seen, &PROTECTION, 0);
        assert_eq!((all, cyan), (format!("Status{word}"), word.to_owned()));
        assert_eq!(arrows(&seen, PROTECTION.line(0)), ways);
    }
}

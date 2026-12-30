// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use std::time::Duration;

use avionics_base::earth::LatLon;
use avionics_base::navdata::EmptyNavDb;
use avionics_base::readings::{Readings, Reception};
use avionics_base::step::{EventNumber, HandedOver};
use avionics_base::time::{STEP, Time};
use sim_glass::Rgba8;
use sim1000_avionics::deck::{Deck, Hand};
use sim1000_avionics::gps_page::{Found, InView, MOST, Solution};
use sim1000_avionics::integrity::augmentation::{Services, Status};
use sim1000_avionics::multi_function_display::MultiFunctionDisplay;
use sim1000_avionics::setup::{TimeFormat, Units};
use sim1000_avionics::softkeys::Display;
use sim1000_avionics::unit::Act;

use super::*;
use crate::seen::{At, Seen, Shape, areas, lines, near, right, texts};

fn in_view(number: u8, toward: [f64; 2], signal: f64, reception: Reception) -> Option<InView> {
    Some(InView {
        number,
        toward: Some(toward),
        signal: Some(signal),
        reception,
        is_corrected: false,
    })
}

pub(super) fn page() -> GpsPage {
    GpsPage {
        receiver: 1,
        satellites: [None; MOST],
        left_out: 0,
        found: Found::default(),
        active: 1,
        solution: Solution::Acquiring,
        status: Status::Inactive,
        services: Services::default(),
        cursor: None,
        prediction: None,
        is_dark: false,
        format: TimeFormat::Utc,
        units: Units::default(),
    }
}

/// What the page shows. It lies over the edges of the display.
pub(super) fn told(page: GpsPage) -> Vec<Seen> {
    let scenes = right(&MultiFunctionDisplay {
        receivers: Some(page),
        ..MultiFunctionDisplay::default()
    });
    assert_eq!(scenes.len(), 7);
    scenes[6].clone()
}

/// The words on the line at `y` of a box, from the left.
pub(super) fn line(seen: &[Seen], whole: Rect, y: f32) -> String {
    let mut all: Vec<_> = [WHITE, LABEL, CYAN, BLACK]
        .into_iter()
        .flat_map(|colour| texts(seen, colour))
        .filter(|(words, at)| {
            // A unit is smaller and stands on the same foot.
            let is_here = (whole.x..whole.right()).contains(&at[0]) && (at[1] - y).abs() < 3.0;
            is_here && !words.is_empty()
        })
        .collect();
    all.sort_by(|(_, a), (_, b)| a[0].total_cmp(&b[0]));
    let words: Vec<_> = all.into_iter().map(|(word, _)| word).collect();
    words.join(" ")
}

/// The lines of the box with what was found.
fn box_of(found: Found) -> Vec<String> {
    let seen = told(GpsPage { found, ..page() });
    let worth = (0..4).map(|line| FIRST + PITCH * line as f32);
    let is = (0..4).map(|line| TIME + PITCH * line as f32);
    let all = worth.chain(PLACE).chain(is);
    all.map(|y| line(&seen, FOUND, y)).collect()
}

/// [2: SYS-123] [2: SYS-124] [2: SYS-472]
#[test]
fn the_box_has_a_line_for_each_value() {
    let of = Found {
        accuracy_ft: Some(182.3),
        height_accuracy_ft: Some(212.6),
        dilution: Some(0.94),
        at: Some(LatLon::new(38.5, -97.25)),
        time: Some(Duration::from_secs(3 * 3_600 + 10 * 60 + 32)),
        height_ft: Some(4_499.6),
        ground_kt: Some(121.44),
        track: Some(90),
    };
    let wanted = [
        "EPU 0.03 NM",
        "HDOP 0.9",
        "HFOM 182 FT",
        "VFOM 213 FT",
        "Position N 38\u{b0}30.00'",
        "W 097\u{b0}15.00'",
        "Time 03:10:32 UTC",
        "ALT GSL 4500 FT",
        "Ground Speed 121.4 KT",
        "Track 090\u{b0}",
    ];
    assert_eq!(box_of(of), wanted);
}

/// [2: SYS-472 invalid]
#[test]
fn what_is_not_told_has_lines() {
    let wanted = [
        "EPU _.__ NM",
        "HDOP _._",
        "HFOM ____ FT",
        "VFOM ____ FT",
        "Position _ __\u{b0}__.__'",
        "_ ___\u{b0}__.__'",
        "Time __:__:__ UTC",
        "ALT GSL _____ FT",
        "Ground Speed ___._ KT",
        "Track ___\u{b0}",
    ];
    assert_eq!(box_of(Found::default()), wanted);
}

/// [2: SYS-125] [2: SYS-127]
#[test]
fn the_state_says_which_receiver_counts_and_what_it_has() {
    let seen = told(GpsPage {
        receiver: 2,
        solution: Solution::Whole { is_corrected: true },
        status: Status::Active,
        ..page()
    });
    assert_eq!(line(&seen, STATUS, FIRST), "Active GPS GPS1");
    let solution = line(&seen, STATUS, SOLUTION);
    assert_eq!(solution, "GPS Solution 3D DIFF NAV");
    assert_eq!(line(&seen, STATUS, CORRECTIONS), "SBAS Active");
}

/// The middle of the number of a satellite in the sky.
fn number_at(seen: &[Seen], number: &str) -> (At, Rgba8) {
    let is_it = |one: &&Seen| match &one.shape {
        Shape::Text(words, at, ..) => words == number && at[1] < signals::FRAME.y,
        _ => false,
    };
    let one = seen.iter().find(is_it).unwrap();
    let Shape::Text(_, at, ..) = &one.shape else {
        panic!("{one:?}")
    };
    (*at, one.colour)
}

/// [2: SYS-121] [2: SYS-122]
#[test]
fn a_satellite_stands_in_the_sky_by_its_direction_and_its_height() {
    let of = |place: usize, one| {
        let mut page = page();
        page.satellites[place] = one;
        told(page)
    };
    let Point { x, y } = sky::MIDDLE;
    let half = f32::midpoint(sky::HORIZON, sky::OVERHEAD);
    for (toward, at) in [
        ([0.0, 0.0], [x, y - sky::HORIZON]),
        ([90.0, 0.0], [x + sky::HORIZON, y]),
        ([180.0, 45.0], [x, y + half]),
        ([270.0, 90.0], [x - sky::OVERHEAD, y]),
    ] {
        let seen = of(0, in_view(9, toward, 40.0, Reception::Used));
        let (number, colour) = number_at(&seen, "009");
        assert!(near(number, at), "{number:?} {at:?}");
        assert_eq!(colour, BLACK);
    }
    // No place in the sky for one whose direction is not told. Its number stands below its bar all the same.
    let nowhere = in_view(9, [0.0; 2], 40.0, Reception::Used).map(|one| InView {
        toward: None,
        ..one
    });
    let words = texts(&of(0, nowhere), WHITE);
    let there: Vec<_> = words.iter().filter(|(word, _)| word == "009").collect();
    assert_eq!(there.len(), 1);
    assert!(there[0].1[1] > signals::FRAME.y);
}

/// Where two stand at one place the crew sees the one that is in use, whichever has the smaller number.
///
/// [2: SYS-122]
#[test]
fn a_satellite_in_use_lies_over_the_others() {
    let at = [80.0, 30.0];
    let mut page = page();
    page.satellites[0] = in_view(3, at, 40.0, Reception::Used);
    page.satellites[1] = in_view(7, at, 40.0, Reception::Ready);
    page.satellites[2] = in_view(8, at, 40.0, Reception::Sought);
    let seen = told(page);
    let numbers = seen.iter().filter_map(|one| match &one.shape {
        Shape::Text(words, at, ..) if at[1] < signals::FRAME.y => Some(words.as_str()),
        _ => None,
    });
    let numbers: Vec<_> = numbers
        .filter(|words| ["003", "007", "008"].contains(words))
        .collect();
    assert_eq!(numbers, ["008", "007", "003"]);
}

/// The areas of this colour within the frame of the bars, each with its left, upper, right and lower edge.
fn bars(seen: &[Seen], colour: Rgba8) -> Vec<[f32; 4]> {
    let frame = signals::FRAME;
    let all = areas(seen, colour).into_iter().filter_map(|corners| {
        let [first, _, last, _] = corners[..] else {
            return None;
        };
        let is_in = first[0] >= frame.x && first[1] >= frame.y - 1.0;
        is_in.then_some([first[0], first[1], last[0], last[1]])
    });
    all.collect()
}

/// [2: SYS-141] [2: SYS-142] [2: SYS-143] [2: SYS-144] [2: SYS-145] [2: SYS-146] [2: SYS-474]
#[test]
fn a_bar_is_as_high_as_the_signal_is_strong_and_looks_as_the_receiver_uses_it() {
    let of = |reception, is_corrected| {
        let mut page = page();
        let one = in_view(9, [0.0; 2], 45.0, reception);
        page.satellites[0] = one.map(|one| InView {
            is_corrected,
            ..one
        });
        told(page)
    };
    let letters = |seen: &[Seen]| {
        let black = texts(seen, BLACK).into_iter();
        black.filter(|(word, _)| word == "D").count()
    };
    let foot = signals::FRAME.y + signals::FRAME.h - 1.0;
    let high = signals::FRAME.h * (45.0 / signals::FULL) as f32;
    for (reception, colour, letter) in [(Reception::Used, GREEN, 1), (Reception::Ready, CYAN, 1)] {
        let seen = of(reception, true);
        let all = bars(&seen, colour);
        let [bar] = all[..] else { panic!("{all:?}") };
        assert!((bar[3] - foot).abs() < 0.1, "{bar:?}");
        assert!((bar[3] - bar[1] - high).abs() < 0.1, "{bar:?}");
        assert_eq!(letters(&seen), letter, "{reception:?}");
        assert_eq!(letters(&of(reception, false)), 0);
    }
    // An open bar, one of squares, and none.
    let open = of(Reception::Collecting, true);
    assert_eq!(bars(&open, CYAN), Vec::<[f32; 4]>::new());
    assert_eq!(bars(&open, named_box::BOX_GROUND).len(), 1);
    let squares = of(Reception::Excluded, true);
    assert!(bars(&squares, CYAN).len() > 20);
    let none = of(Reception::Sought, true);
    for colour in [CYAN, GREEN, named_box::BOX_GROUND] {
        assert_eq!(bars(&none, colour), Vec::<[f32; 4]>::new());
    }
    for seen in [open, squares, none] {
        assert_eq!(letters(&seen), 0);
    }
}

/// The scene has room for as many squares as there can be.
///
/// [2: SYS-474 limit]
#[test]
fn as_many_satellites_as_there_is_room_for_stay_in_the_frame() {
    let mut full = page();
    for (place, one) in full.satellites.iter_mut().enumerate() {
        let number = u8::try_from(place.saturating_add(1)).unwrap();
        *one = in_view(
            number,
            [f64::from(number) * 15.0, 20.0],
            60.0,
            Reception::Excluded,
        );
    }
    full.left_out = 3;
    let seen = told(full);
    let numbers = texts(&seen, WHITE);
    let below: Vec<_> = numbers
        .iter()
        .filter(|(word, at)| word.len() == 3 && at[1] > signals::FRAME.y)
        .map(|(word, at)| (word.as_str(), at[0]))
        .collect();
    assert_eq!(below.len(), MOST);
    assert_eq!((below[0].0, below[23].0), ("001", "024"));
    let edges = bars(&seen, CYAN);
    let left = edges.iter().fold(f32::MAX, |least, bar| least.min(bar[0]));
    let right = edges.iter().fold(f32::MIN, |most, bar| most.max(bar[2]));
    assert!(left > signals::FRAME.x && right < signals::FRAME.right());
    assert!(numbers.iter().any(|(word, _)| word == "+3"));
}

/// [2: SYS-138] [2: SYS-139] [2: SYS-475]
#[test]
fn a_service_that_is_turned_off_has_no_mark_and_the_cursor_is_on_it() {
    let open = [Act::LargeFms(3), Act::SmallFms(2)];
    let off = [Act::PushFms, Act::LargeFms(1), Act::Enter];
    let shown = |acts: &[Act]| {
        let on = Display::MultiFunction;
        let hands: Vec<_> = acts.iter().map(|act| Hand { on, act: *act }).collect();
        let (mut deck, mut now) = (Deck::default(), Time::START.after(STEP));
        let mut step = |hands: &[Hand]| {
            now = now.after(STEP);
            let handed = HandedOver::new(EventNumber::default(), &Readings::NONE);
            deck.step(now, handed, hands, &EmptyNavDb).unwrap();
            let right = deck.multi_function_display().unwrap().unit.shown();
            right.receivers.unwrap()
        };
        let mut page = step(&hands);
        while page.is_dark {
            page = step(&[]);
        }
        told(page)
    };
    let marks = |seen: &[Seen]| lines(seen, GREEN, 2.5).len();
    let all = shown(&open);
    assert_eq!(marks(&all), 8);
    let seen = shown(&[&open[..], &off].concat());
    assert_eq!(marks(&seen), 6);
    let second = FIRST_SERVICE + PITCH;
    assert!(
        lines(&seen, GREEN, 2.5)
            .iter()
            .all(|[a, _]| (a[1] - second).abs() > 10.0)
    );
    let names = |colour| -> Vec<_> {
        let words = texts(&seen, colour).into_iter().map(|(word, _)| word);
        words
            .filter(|word| Service::ALL.iter().any(|one| one.name() == word))
            .collect()
    };
    assert_eq!(names(BLACK), ["MSAS"]);
    assert_eq!(names(CYAN), ["EGNOS", "WAAS", "GAGAN"]);
}

// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use std::time::Duration;

use avionics_base::navdata::EmptyNavDb;
use avionics_base::readings::Readings;
use avionics_base::step::{EventNumber, HandedOver};
use avionics_base::time::{STEP, Time};
use sim1000_avionics::deck::{Deck, Hand};
use sim1000_avionics::multi_function_display::MultiFunctionDisplay;
use sim1000_avionics::setup::Setup;
use sim1000_avionics::setup::profiles::ProfileName;
use sim1000_avionics::setup_page::{Cursor, Moment, ProfileBox, ProfileWindow, Task};
use sim1000_avionics::softkeys::Display;
use sim1000_avionics::unit::Act;

use super::pen::Line;
use super::*;
use crate::colours::{BLACK, CYAN, GREEN, LABEL, WHITE};
use crate::seen::{Seen, areas, right, texts};

mod airspaces;
mod list;
mod profiles;
mod second;
mod transfer;

fn page() -> SetupPage {
    SetupPage {
        part: Part::First,
        setup: Setup::default(),
        moment: Moment {
            variation: Some(2.4),
            time_of_day: Some(Duration::from_secs(74_492)),
            date: Some(Date {
                year: 2021,
                month: 2,
                day: 16,
            }),
            scale_nm: Some(2.0),
            ..Moment::default()
        },
        cursor: None,
        restores: None,
        profiles: ProfileBox::default(),
        protection: None,
    }
}

/// What the page shows, and what stands over it.
fn told(page: SetupPage) -> Vec<Vec<Seen>> {
    let scenes = right(&MultiFunctionDisplay {
        setup: Some(page),
        ..MultiFunctionDisplay::default()
    });
    scenes[6..].to_vec()
}

/// Everything in the line of this number of a box, from the left, and which of it can be changed.
fn line(seen: &[Seen], whole: &Box, number: u8) -> (String, String) {
    let Line { left, y, .. } = whole.line(number);
    let of = |colours: &[_]| {
        let all = colours.iter().flat_map(|colour| texts(seen, *colour));
        let mut all: Vec<_> = all
            .filter(|(_, at)| (left..left + pen::WIDE).contains(&at[0]) && (at[1] - y).abs() < 3.0)
            .collect();
        all.sort_by(|(_, a), (_, b)| a[0].total_cmp(&b[0]));
        all.into_iter().map(|(word, _)| word).collect::<String>()
    };
    (of(&[LABEL, WHITE, CYAN, BLACK]), of(&[CYAN]))
}

/// [2: SYS-340, SYS-345, SYS-348] [2: SYS-309]
#[test]
fn each_line_has_its_label_and_its_value_and_only_what_can_be_changed_is_cyan() {
    let seen = told(page()).remove(0);
    let units = [
        ("NAV AngleMagnetic(°)", "Magnetic(°)"),
        ("MAG VAR2°E", ""),
        ("DIS, SPDNautical(NM,KT)", ""),
        ("ALT, VSFeet(FT,FPM)", ""),
        ("TemperatureCelsius(°C)", "Celsius(°C)"),
        ("FuelGallons(GAL,GAL/HR)", ""),
        ("WeightPounds(LB)", ""),
        ("PositionHDDD°MM.MM'", "HDDD°MM.MM'"),
    ];
    for (number, (all, cyan)) in (0..).zip(units) {
        assert_eq!(line(&seen, &UNITS, number), (all.into(), cyan.into()));
    }
    let time = [
        ("Date16-FEB-21", ""),
        ("Time20:41:32UTC", ""),
        ("Time FormatUTC", "UTC"),
        ("Time Offset--:--", ""),
    ];
    let transition = [
        ("OnAltitude18000FT", "On18000FT"),
        ("OnLevelFL180", "OnFL180"),
    ];
    for (number, (all, cyan)) in (0..).zip(transition) {
        assert_eq!(line(&seen, &TRANSITION, number), (all.into(), cyan.into()));
    }
    for (number, (all, cyan)) in (0..).zip(time) {
        assert_eq!(line(&seen, &TIME, number), (all.into(), cyan.into()));
    }
    for (whole, number, all) in [
        (&FLIGHT_DIRECTOR, 0, "Format ActiveSingle Cue"),
        (&COURSE, 1, "System CDI2.00NM"),
    ] {
        assert_eq!(line(&seen, whole, number), (all.into(), String::new()));
    }
    let spacing = ("Channel Spacing25.0 kHz".into(), "25.0 kHz".into());
    assert_eq!(line(&seen, &COM, 0), spacing);
    let data_bar = [
        ("Field 1GS", "GS"),
        ("Field 2DTK", "DTK"),
        ("Field 3TRK", "TRK"),
        ("Field 4ETE", "ETE"),
    ];
    for (number, (all, cyan)) in (0..).zip(data_bar) {
        assert_eq!(line(&seen, &DATA_BAR, number), (all.into(), cyan.into()));
    }
    let nearest = [
        ("Runway SurfaceHard Only", "Hard Only"),
        ("Minimum Length3000FT", "3000FT"),
    ];
    for (number, (all, cyan)) in (0..).zip(nearest) {
        assert_eq!(line(&seen, &NEAREST, number), (all.into(), cyan.into()));
    }
    let names: Vec<_> = texts(&seen, WHITE)
        .into_iter()
        .map(|(word, _)| word)
        .collect();
    for whole in [
        &TIME,
        &UNITS,
        &TRANSITION,
        &ARRIVAL,
        &QFE,
        &FLIGHT_DIRECTOR,
        &DATA_BAR,
        &COURSE,
        &COM,
        &NEAREST,
    ] {
        assert!(names.contains(&whole.name.to_owned()), "{}", whole.name);
    }
}

#[test]
fn the_variation_has_its_side_and_lines_while_it_is_not_known() {
    let with = |variation| {
        let mut page = page();
        page.moment.variation = variation;
        page
    };
    for (variation, said) in [
        (Some(-4.6), "MAG VAR5°W"),
        (Some(-0.2), "MAG VAR0°E"),
        (None, "MAG VAR__°_"),
    ] {
        let seen = told(with(variation)).remove(0);
        assert_eq!(line(&seen, &UNITS, 1).0, said);
    }
}

#[test]
fn the_field_at_the_cursor_is_dark_on_cyan_while_it_is_bright() {
    let with = |is_dark| {
        let mut page = page();
        page.setup.units.temperature = TemperatureUnit::Fahrenheit;
        page.setup.units.position = PositionFormat::Seconds;
        let field = Field::Temperature;
        page.cursor = Some(Cursor {
            field,
            entry: None,
            chooses: false,
            is_dark,
        });
        told(page).remove(0)
    };
    let seen = with(false);
    let dark: String = texts(&seen, BLACK)
        .into_iter()
        .map(|(word, _)| word)
        .collect();
    assert_eq!(
        (dark.as_str(), areas(&seen, CYAN).len()),
        ("Fahrenheit(°F)", 1)
    );
    let seen = with(true);
    assert!(texts(&seen, BLACK).is_empty() && areas(&seen, CYAN).is_empty());
    assert_eq!(line(&seen, &UNITS, 4).1, "Fahrenheit(°F)");
    assert_eq!(line(&seen, &UNITS, 7).1, "HDDD°MM'SS.S\"");
}

#[test]
fn it_says_true_north_and_both_forms_of_local_time() {
    let mut shown = page();
    shown.setup.units.north = North::True;
    shown.setup.time.offset_min = -330;
    let mut lines = |format, seconds| {
        shown.setup.time.format = format;
        shown.moment.format = format;
        shown.moment.time_of_day = Some(Duration::from_secs(seconds));
        let seen = told(shown).remove(0);
        assert_eq!(line(&seen, &UNITS, 0).0, "NAV AngleTrue(°T)");
        assert_eq!(
            line(&seen, &TIME, 3),
            ("Time Offset-05:30".into(), "-05:30".into())
        );
        [1, 2].map(|number| line(&seen, &TIME, number).0)
    };
    let day = lines(TimeFormat::LocalTwentyFour, 74_492);
    assert_eq!(day, ["Time20:41:32LCL", "Time FormatLocal 24hr"]);
    for (seconds, said) in [
        (74_492, "Time08:41:32PMLCL"),
        (0, "Time12:00:00AMLCL"),
        (43_199, "Time11:59:59AMLCL"),
        (43_200, "Time12:00:00PMLCL"),
        (46_800, "Time01:00:00PMLCL"),
    ] {
        let half = lines(TimeFormat::LocalTwelve, seconds);
        assert_eq!(half, [said, "Time FormatLocal 12hr"]);
    }
}

#[test]
fn it_has_lines_for_a_date_and_a_time_that_nobody_tells() {
    let mut shown = page();
    shown.moment.date = None;
    shown.moment.time_of_day = None;
    let seen = told(shown).remove(0);
    let said = [0, 1].map(|number| line(&seen, &TIME, number).0);
    assert_eq!(said, ["Date__-___-__", "Time__:__:__UTC"]);
}

/// [2: PFD-127]
#[test]
fn the_scale_of_the_course_has_what_is_allowed_and_what_there_is() {
    let mut shown = page();
    for (chosen, said) in [
        (ScaleChoice::Automatic, "Auto"),
        (ScaleChoice::Two, "2.00NM"),
        (ScaleChoice::One, "1.00NM"),
        (ScaleChoice::ThreeTenths, "0.30NM"),
    ] {
        shown.setup.scale = chosen;
        let seen = told(shown).remove(0);
        let all = format!("Format Allowed{said}");
        assert_eq!(line(&seen, &COURSE, 0), (all, said.to_owned()));
    }
    for (scale_nm, said) in [
        (Some(0.3), "System CDI0.30NM"),
        (Some(1.625), "System CDI1.62NM"),
        (Some(4.0), "System CDI4.00NM"),
        (None, "System CDI_.__NM"),
    ] {
        shown.moment.scale_nm = scale_nm;
        let seen = told(shown).remove(0);
        assert_eq!(line(&seen, &COURSE, 1), (said.to_owned(), String::new()));
    }
}

#[test]
fn the_box_for_heights_above_a_field_has_its_reference_with_the_elevation() {
    let mut shown = page();
    let mut lines = |reference, elevation_ft, is_on| {
        shown.setup.qfe = Qfe {
            reference,
            elevation_ft,
            is_on,
        };
        let seen = told(shown).remove(0);
        let both = [0, 1].map(|number| line(&seen, &QFE, number));
        let green = areas(&seen, GREEN).len();
        // Two belong to the transition box, six to the airspace alerts, and one to the arrival alert.
        (both, green - 9)
    };
    let said = |[a, b]: [&str; 2]| (a.to_owned(), b.to_owned());
    // As in the figure. The switch cannot be turned without an elevation.
    let empty = [["REFManualELEV____FT", "Manual____FT"], ["Off", ""]];
    let blank = lines(QfeReference::Manual, None, false);
    assert_eq!(blank, (empty.map(said), 0));
    let entered = lines(QfeReference::Manual, Some(-11), false);
    let wanted = [["REFManualELEV-11FT", "Manual-11FT"], ["Off", "Off"]];
    assert_eq!(entered, (wanted.map(said), 1));
    // What comes from the plan is not to be entered.
    for (reference, name) in [
        (QfeReference::Origin, "FMS ORIG"),
        (QfeReference::Destination, "FMS DEST"),
    ] {
        let all = format!("REF{name}ELEV2093FT");
        let wanted = [[all.as_str(), name], ["On", "On"]].map(said);
        assert_eq!(lines(reference, Some(2_093), true), (wanted, 1));
    }
}

/// The arrow to the side to which a switch can be turned is green.
#[test]
fn a_switch_has_a_green_arrow_to_its_other_side() {
    let mut shown = page();
    shown.setup.transition.level.is_on = false;
    shown.setup.transition.level.at = 65;
    let seen = told(shown).remove(0);
    assert_eq!(line(&seen, &TRANSITION, 1).1, "OffFL065");
    let green = areas(&seen, GREEN);
    let [on, off] = [0, 1].map(|number| TRANSITION.line(number));
    let tips = green.iter().map(|corners| corners[1]);
    let tips: Vec<_> = tips.map(|[x, y]| (x - on.left, y)).collect();
    let [(left, above), (right, below), ..] = tips[..] else {
        panic!("{tips:?}");
    };
    assert_eq!(tips.len(), 9, "{tips:?}");
    // Measured, the second one beside the same word in the box for heights above a field, where the letters are
    // a little wider.
    assert!((left - 8.3).abs() < 1.0 && (above - on.y).abs() < 0.1);
    assert!((right - 63.4).abs() < 3.5, "{right}");
    assert!((below - off.y).abs() < 0.1);
}

/// The first page after these acts on a deck that has just been switched on, with the cursor bright. It begins at the
/// form of the time.
fn worked(acts: &[Act]) -> Vec<Seen> {
    let open = [
        Act::LargeFms(3),
        Act::SmallFms(3),
        Act::PushFms,
        Act::LargeFms(2),
    ];
    let acts = open.iter().chain(acts).map(|act| Hand {
        on: Display::MultiFunction,
        act: *act,
    });
    let hands: Vec<_> = acts.collect();
    let (mut deck, mut now) = (Deck::default(), Time::START.after(STEP));
    let mut step = |hands: &[Hand]| {
        now = now.after(STEP);
        let handed = HandedOver::new(EventNumber::default(), &Readings::NONE);
        deck.step(now, handed, hands, &EmptyNavDb).unwrap();
        let right = deck.multi_function_display().unwrap().unit.shown();
        right.setup.unwrap()
    };
    let mut page = step(&hands);
    while page.cursor.is_some_and(|cursor| cursor.is_dark) {
        page = step(&[]);
    }
    told(page).remove(0)
}

/// The letters that are dark because the cursor is on them.
fn lit(seen: &[Seen]) -> String {
    let words = texts(seen, BLACK).into_iter().map(|(word, _)| word);
    words.collect()
}

#[test]
fn a_number_is_entered_one_figure_after_the_other() {
    let to_the_offset = [Act::SmallFms(-1), Act::Enter];
    let seen = worked(&to_the_offset);
    assert_eq!(line(&seen, &TIME, 3).0, "Time Offset+00:00");
    assert_eq!(lit(&seen), "+00:00");
    let mut acts = to_the_offset.to_vec();
    for (more, written, at) in [
        (&[Act::SmallFms(1)][..], "-00:00", "-"),
        (&[Act::LargeFms(2), Act::SmallFms(5)], "-05:00", "5"),
        (&[Act::LargeFms(1), Act::SmallFms(3)], "-05:30", "3"),
    ] {
        acts.extend(more);
        let seen = worked(&acts);
        assert_eq!(line(&seen, &TIME, 3).0, format!("Time Offset{written}"));
        assert_eq!((lit(&seen).as_str(), areas(&seen, CYAN).len()), (at, 1));
    }
    acts.push(Act::Enter);
    let seen = worked(&acts);
    assert_eq!(line(&seen, &TIME, 3).0, "Time Offset-05:30");
    assert_eq!(lit(&seen), "-05:30");
}

#[test]
fn a_flight_level_keeps_its_letters_while_it_is_entered() {
    let level = [Act::LargeFms(7), Act::SmallFms(1), Act::LargeFms(2)];
    let seen = worked(&level);
    assert_eq!(line(&seen, &TRANSITION, 1).0, "OnLevelFL280");
    assert_eq!(lit(&seen), "0");
}

/// [2: FPL-166]
#[test]
fn the_alert_of_the_arrival_has_a_switch_and_a_distance() {
    let mut shown = page();
    let seen = told(shown).remove(0);
    let as_in_the_figure = ("OnDistance1.0NM".to_owned(), "On1.0NM".to_owned());
    assert_eq!(line(&seen, &ARRIVAL, 0), as_in_the_figure);
    shown.setup.arrival = ArrivalAlert {
        is_on: false,
        tenths_nm: 999,
    };
    let seen = told(shown).remove(0);
    assert_eq!(line(&seen, &ARRIVAL, 0).0, "OffDistance99.9NM");
    // The point stays while the figures are entered.
    let seen = worked(&[Act::LargeFms(16), Act::SmallFms(1), Act::LargeFms(1)]);
    assert_eq!(line(&seen, &ARRIVAL, 0).0, "OnDistance11.0NM");
    assert_eq!(lit(&seen), "1");
}

/// [2: SYS-310]
#[test]
fn it_asks_before_it_goes_back_and_each_page_has_boxes_of_its_own() {
    for (part, first) in [
        (Part::First, "Restore Setup 1"),
        (Part::Second, "Restore Setup 2"),
    ] {
        for (is_yes, lit) in [(true, "OK"), (false, "Cancel")] {
            let scenes = told(SetupPage {
                part,
                restores: Some(is_yes),
                ..page()
            });
            let [page, question] = scenes.try_into().expect("a page and a question");
            let has = |its: &Box| texts(&page, WHITE).iter().any(|(word, _)| word == its.name);
            assert_eq!(has(&UNITS), part == Part::First);
            assert_eq!(has(&AUDIO), part == Part::Second);
            let words = texts(&question, WHITE).into_iter().map(|(word, _)| word);
            assert_eq!(words.collect::<Vec<_>>(), [first, "Page Defaults?"]);
            let highlighted = texts(&question, BLACK);
            assert_eq!(highlighted[0].0, lit);
        }
    }
}

/// [2: WPT-050]
#[test]
fn each_surface_has_its_words() {
    for (surface, said) in [
        (WantedSurface::Any, "Any"),
        (WantedSurface::HardOnly, "Hard Only"),
        (WantedSurface::HardOrSoft, "Hard/Soft"),
        (WantedSurface::WaterOnly, "Water"),
    ] {
        let mut page = page();
        page.setup.near_airports.surface = surface;
        let seen = told(page).remove(0);
        assert_eq!(line(&seen, &NEAREST, 0).1, said);
    }
}

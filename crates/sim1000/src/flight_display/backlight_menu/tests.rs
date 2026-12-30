// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::navdata::EmptyNavDb;
use avionics_base::readings::Readings;
use avionics_base::step::{Events, HandedOver};
use avionics_base::time::{STEP, Time};
use sim_glass::Rgba8;
use sim1000_avionics::deck::{Deck, Hand, Screen};
use sim1000_avionics::map::Layers;
use sim1000_avionics::softkeys::Display;
use sim1000_avionics::unit::Act;

use super::*;
use crate::colours::GREEN;
use crate::seen::{Seen, areas, of_scene, texts};
use crate::{FlightFace, MultiFunctionFace};

/// The number of the window among the scenes of the display.
const SCENE: usize = 12;
/// The middle of the names, and of what stands beside them.
const LINES: [[f32; 2]; 2] = [[526.5, 525.2], [556.0, 554.7]];

/// What stands in the window after these acts, and how light both screens are.
fn after(acts: &[Act]) -> (Vec<Seen>, [f32; 2]) {
    let mut deck = Deck::default();
    let hands: Vec<_> = acts
        .iter()
        .map(|act| Hand {
            on: Display::Flight,
            act: *act,
        })
        .collect();
    let handed = HandedOver::new(Events::new().last(), &Readings::NONE);
    deck.step(Time::START.after(STEP), handed, &hands, &EmptyNavDb)
        .unwrap();
    let (Some(Screen::Flight(left)), Some(Screen::Pages(right))) = (
        deck.screen(Display::Flight),
        deck.screen(Display::MultiFunction),
    ) else {
        panic!("a display is dark");
    };
    let left = FlightFace::new()
        .unwrap()
        .frame(left.unit.shown(), &Layers::NONE)
        .unwrap();
    let mut right_face = MultiFunctionFace::new().unwrap();
    let right = right_face.frame(right.unit.shown(), &Layers::NONE).unwrap();
    (of_scene(&left, SCENE), [left.brightness, right.brightness])
}

/// The words of a colour from the left at this height.
fn at(seen: &[Seen], colour: Rgba8, y: f32) -> Vec<String> {
    let mut here: Vec<_> = texts(seen, colour)
        .into_iter()
        .filter(|(_, [_, there])| (there - y).abs() < 0.1)
        .collect();
    here.sort_by(|(_, [one, _]), (_, [other, _])| one.total_cmp(other));
    here.into_iter().map(|(word, _)| word).collect()
}

/// [2: SYS-374] [2: SYS-375]
#[test]
fn it_opens_with_two_lines_and_the_first_choice_highlighted() {
    let (seen, lights) = after(&[Act::Menu]);
    let [[name, beside], [other_name, other_beside]] = LINES;
    let title: Vec<_> = texts(&seen, CYAN)
        .into_iter()
        .map(|(word, _)| word)
        .collect();
    assert!(title.iter().any(|word| word == "PFD Setup Menu"));
    assert_eq!(at(&seen, CYAN, name), ["PFD Display"]);
    assert_eq!(at(&seen, BLACK, beside), ["Auto"]);
    assert_eq!(at(&seen, WHITE, beside), ["100.00%"]);
    assert_eq!(at(&seen, CYAN, other_name), ["MFD Display"]);
    assert_eq!(at(&seen, CYAN, other_beside), ["Auto"]);
    assert_eq!(at(&seen, WHITE, other_beside), ["100.00%"]);
    let grounds = areas(&seen, CYAN);
    let [ground] = &grounds[..] else {
        panic!("{grounds:?}");
    };
    let is_around = |[x, y]: &[f32; 2]| (x - 887.5).abs() < 25.0 && (y - beside).abs() < 10.0;
    assert!(ground.iter().all(is_around), "{ground:?}");
    assert_eq!(lights, [1.0, 1.0]);
}

/// The figure has a way to the right beside each name. 02177-03b#fig-1-20
///
/// [2: SYS-375]
#[test]
fn the_green_arrow_points_to_where_the_name_can_be_turned() {
    let greens = |acts: &[Act]| -> Vec<bool> {
        let tips = areas(&after(acts).0, GREEN).into_iter();
        tips.map(|corners| corners[1][0] > ARROWS).collect()
    };
    assert_eq!(greens(&[Act::Menu]), [true, true]);
    let turned = [Act::Menu, Act::LargeFms(-1), Act::SmallFms(1)];
    assert_eq!(greens(&turned), [false, true]);
    let (seen, _) = after(&turned);
    assert_eq!(at(&seen, BLACK, LINES[0][0]), ["PFD Key"]);
}

/// [2: SYS-376] [2: SYS-462]
#[test]
fn the_intensity_is_highlighted_while_it_is_set_and_the_screen_is_as_light() {
    let acts = [
        Act::Menu,
        Act::SmallFms(1),
        Act::Enter,
        Act::LargeFms(-2),
        Act::SmallFms(-5),
    ];
    let (seen, lights) = after(&acts);
    let [_, beside] = LINES[0];
    assert_eq!(at(&seen, CYAN, beside), ["Manual"]);
    assert_eq!(at(&seen, BLACK, beside), ["75.00%"]);
    assert_eq!(lights, [0.75, 1.0]);
    let other = [
        Act::Menu,
        Act::LargeFms(2),
        Act::SmallFms(1),
        Act::Enter,
        Act::LargeFms(-9),
    ];
    assert_eq!(after(&other).1, [1.0, 0.1]);
}

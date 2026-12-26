// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::readings::{Failure, Reading};
use sim1000_avionics::flight_display::FlightDisplay;

use super::*;
use crate::seen::{At, Seen, Shape, areas, instrument, lines, near, texts};

/// What the scene of the attitude shows.
fn seen(display: &FlightDisplay) -> Vec<Seen> {
    instrument(display, 1)
}

pub(super) fn at(pitch: f64, bank: f64, force: f64) -> Vec<Seen> {
    seen(&crate::seen::attitude(pitch, bank, force))
}

/// Right of the nose and above it, for an eye that leans `bank` degrees to the right.
fn from_nose([x, y]: At, bank: f64) -> At {
    let (sin, cos) = (bank as f32).to_radians().sin_cos();
    let (right, up) = (x - 460.0, 285.0 - y);
    [right * cos - up * sin, up * cos + right * sin]
}

/// The horizon: the only line that crosses the whole screen.
fn horizon_of(seen: &[Seen]) -> [At; 2] {
    let all = lines(seen, WHITE, LINE).into_iter();
    let mut long = all.filter(|[a, b]| (b[0] - a[0]).hypot(b[1] - a[1]) > 1_300.0);
    let horizon = long.next().unwrap();
    assert_eq!(long.next(), None);
    horizon
}

/// Height of the line through both places above `x`.
fn height([a, b]: [At; 2], x: f32) -> f32 {
    a[1] + (b[1] - a[1]) * (x - a[0]) / (b[0] - a[0])
}

fn holds(area: &[At], [x, y]: At) -> bool {
    let sides = area.iter().zip(area.iter().cycle().skip(1));
    let turns = sides.map(|(a, b)| (b[0] - a[0]) * (y - a[1]) - (b[1] - a[1]) * (x - a[0]));
    let turns: Vec<f32> = turns.collect();
    turns.iter().all(|turn| *turn > 0.0) || turns.iter().all(|turn| *turn < 0.0)
}

/// The colour of the highest area that holds `place` before anything white is drawn.
pub(super) fn ground_at(seen: &[Seen], place: At) -> Rgba8 {
    let over = seen.iter().take_while(|one| one.colour != WHITE);
    let holding = over.filter(|one| matches!(&one.shape, Shape::Area(area) if holds(area, place)));
    holding.last().unwrap().colour
}

/// [2: PFD-004]
#[test]
fn a_white_line_parts_the_blue_sky_from_the_brown_ground() {
    for (pitch, bank) in [
        (0.0, 0.0),
        (8.0, 0.0),
        (-8.0, 0.0),
        (5.0, 30.0),
        (0.0, -45.0),
    ] {
        let seen = at(pitch, bank, 0.0);
        let line = horizon_of(&seen);
        for x in [5.0, 300.0, 700.0, 1_019.0] {
            let y = height(line, x);
            let off = 9.0 / (bank as f32).to_radians().cos();
            if (off..768.0 - off).contains(&y) {
                let [sky, ground] = [y - off, y + off].map(|y| ground_at(&seen, [x, y]));
                assert!(
                    sky.b > sky.r && sky.b > sky.g,
                    "{pitch} {bank} {x}: {sky:?}"
                );
                assert_eq!(ground, GROUND, "{pitch} {bank} {x}");
            }
        }
    }
}

#[test]
fn the_nose_up_moves_the_horizon_down_and_a_bank_turns_it_the_other_way() {
    let level = horizon_of(&at(0.0, 0.0, 0.0));
    assert!((height(level, 460.0) - 285.0).abs() < 0.1);
    // At 45 degrees it would be 384 units away, and just before that a band begins to stay in view.
    let up = horizon_of(&at(44.0, 0.0, 0.0));
    let away = 384.0 * 44.0_f32.to_radians().tan();
    assert!((height(up, 460.0) - 285.0 - away).abs() < 0.1);
    // With the right wing down the ground comes up at the right.
    let right = horizon_of(&at(0.0, 30.0, 0.0));
    let slope = height(right, 560.0) - height(right, 460.0);
    assert!((slope + 100.0 * 30.0_f32.to_radians().tan()).abs() < 0.1);
}

/// The marks of the pitch scale in level flight, as their value and half their length.
fn marks(pitch: f64) -> Vec<(f32, f32)> {
    let value = |up: f32| pitch as f32 + (up / 384.0).atan().to_degrees();
    let all = lines(&at(pitch, 0.0, 0.0), WHITE, MARK).into_iter();
    let mut all: Vec<_> = all
        .map(|ends| ends.map(|end| from_nose(end, 0.0)))
        .map(|[a, b]| (value(a[1]), (b[0] - a[0]) / 2.0))
        .collect();
    all.sort_by(|a, b| a.0.total_cmp(&b.0));
    all
}

/// The places of the marks in 02177-03b#fig-2-3, from the nose up, and half their lengths. Those in
/// #fig-5-83 are the same to a unit.
#[test]
fn the_marks_stand_where_the_figure_has_them() {
    let seen = at(0.0, 0.0, 0.0);
    let all: Vec<_> = lines(&seen, WHITE, MARK)
        .into_iter()
        .map(|ends| ends.map(|end| from_nose(end, 0.0)))
        .collect();
    for (up, half) in [
        (140.2, 57.8),
        (121.2, 14.5),
        (103.1, 28.2),
        (67.7, 55.3),
        (33.6, 27.7),
        (16.6, 14.3),
        (-16.7, 14.0),
        (-33.5, 27.6),
        (-67.8, 55.2),
        (-85.4, 14.2),
    ] {
        let there =
            |[a, b]: &[At; 2]| (a[1] - up).abs() < 0.6 && ((b[0] - a[0]) / 2.0 - half).abs() < 0.6;
        assert_eq!(all.iter().filter(|mark| there(mark)).count(), 1, "{up}");
    }
}

/// Whether `value` is a multiple of `step`.
fn each(value: f32, step: f32) -> bool {
    (value / step - (value / step).round()).abs() < 0.01
}

/// [2: PFD-005]
#[test]
fn each_ten_degrees_have_a_long_mark_with_its_figure_at_both_ends() {
    for (pitch, wanted) in [
        (0.0, vec!["10", "10", "20"]),
        (45.0, vec!["30", "40", "50", "60"]),
        (-38.0, vec!["20", "30", "40", "50"]),
        (90.0, vec!["80", "90"]),
    ] {
        let long: Vec<f32> = marks(pitch)
            .into_iter()
            .filter(|(_, half)| *half > 50.0)
            .map(|(value, _)| value)
            .collect();
        assert!(long.iter().all(|value| each(*value, 10.0)), "{long:?}");
        let shown = texts(&at(pitch, 0.0, 0.0), WHITE);
        // No sign below the horizon.
        let figure = |value: &f32| format!("{}", value.abs().round());
        let mut figures: Vec<_> = long.iter().map(figure).collect();
        figures.sort();
        assert_eq!(figures, wanted, "{pitch}");
        assert_eq!(shown.len(), 2 * long.len(), "{pitch}");
        for value in long {
            let y = 285.0 - (value - pitch as f32).to_radians().tan() * 384.0;
            let beside = shown
                .iter()
                .filter(|(text, place)| *text == figure(&value) && (place[1] - y).abs() < 0.1);
            let sides: Vec<bool> = beside.map(|(_, place)| place[0] > 460.0).collect();
            assert_eq!(sides.len(), 2);
            assert!(sides.contains(&true) && sides.contains(&false));
        }
    }
}

/// [2: PFD-006, PFD-007]
#[test]
fn shorter_marks_end_at_25_below_and_45_above_and_the_shortest_at_20() {
    let mut fives = Vec::new();
    let mut short = Vec::new();
    for pitch in [-40.0, -20.0, 0.0, 20.0, 40.0, 60.0] {
        for (value, half) in marks(pitch) {
            let value = (value * 10.0).round() / 10.0;
            if half < 20.0 {
                short.push(value);
            } else if half < 40.0 {
                fives.push(value);
            }
        }
    }
    for all in [&mut fives, &mut short] {
        all.sort_by(f32::total_cmp);
        all.dedup();
    }
    assert_eq!(fives, [-25.0, -15.0, -5.0, 5.0, 15.0, 25.0, 35.0, 45.0]);
    assert_eq!(short, [-17.5, -12.5, -7.5, -2.5, 2.5, 7.5, 12.5, 17.5]);
}

#[test]
fn a_level_edge_cuts_the_pitch_scale_above() {
    // 02177-03b#fig-2-4: in a bank the figure at the higher end of the line is cut.
    let above = |bank: f64| {
        let shown = texts(&at(-1.0, bank, 0.0), WHITE).into_iter();
        let above = shown.filter(|(text, [_, y])| text == "20" && *y < 285.0);
        above.map(|(_, [x, _])| x > 460.0).collect::<Vec<_>>()
    };
    assert_eq!(above(0.0), [false, true]);
    // With the right wing down the right end is the higher one.
    assert_eq!(above(30.0), [false]);
    assert_eq!(above(-30.0), [true]);
}

/// The angles of the ticks of the roll scale that are this long, for an eye that leans with it.
fn roll_ticks(seen: &[Seen], long: f32, bank: f64) -> Vec<f32> {
    let mut out = Vec::new();
    for ends in lines(seen, WHITE, LINE) {
        let [a, b] = ends.map(|end| from_nose(end, bank));
        let [inner, outer] = [a, b].map(|[x, y]| x.hypot(y));
        if (inner - 194.5).abs() < 0.1 && (outer - inner - long).abs() < 0.1 {
            out.push(a[0].atan2(a[1]).to_degrees().round());
        }
    }
    out.sort_by(f32::total_cmp);
    out
}

/// The white triangle whose tip is `out` units from the nose, as its tip and the middle of its foot.
fn triangle_at(seen: &[Seen], out: f32, bank: f64) -> [At; 2] {
    let all = areas(seen, WHITE).into_iter();
    let all = all
        .map(|corners| -> Vec<At> { corners.into_iter().map(|at| from_nose(at, bank)).collect() });
    let mut found =
        all.filter(|all| all.len() == 3 && (all[0][0].hypot(all[0][1]) - out).abs() < 0.1);
    let corners = found.next().unwrap();
    assert_eq!(found.next(), None);
    let foot = [0, 1].map(|axis: usize| f32::midpoint(corners[1][axis], corners[2][axis]));
    [corners[0], foot]
}

/// [2: PFD-009]
#[test]
fn the_roll_scale_has_a_triangle_at_zero_and_ticks_to_both_sides() {
    let seen = at(0.0, 0.0, 0.0);
    assert_eq!(roll_ticks(&seen, 27.5, 0.0), [-60.0, -30.0, 30.0, 60.0]);
    let short = [-45.0, -20.0, -10.0, 10.0, 20.0, 45.0];
    assert_eq!(roll_ticks(&seen, 13.0, 0.0), short);
    // It stands on its tip.
    let [tip, foot] = triangle_at(&seen, 196.5, 0.0);
    assert!(near(tip, [0.0, 196.5]) && near(foot, [0.0, 215.0]));
}

/// [2: PFD-010]
#[test]
fn the_roll_scale_turns_with_the_horizon_and_the_pointer_stays_at_the_top() {
    for bank in [-60.0, -15.0, 0.0, 30.0] {
        let seen = at(3.0, bank, 0.0);
        // For an eye that leans with the wings the scale leans the other way.
        assert_eq!(roll_ticks(&seen, 27.5, -bank), [-60.0, -30.0, 30.0, 60.0]);
        let [tip, _] = triangle_at(&seen, 196.5, 0.0);
        let to_the_right = tip[0].atan2(tip[1]).to_degrees();
        assert!(
            (to_the_right + bank as f32).abs() < 0.1,
            "{bank}: {to_the_right}"
        );
        let [tip, foot] = triangle_at(&seen, 192.0, 0.0);
        assert!(near(tip, [0.0, 192.0]) && near(foot, [0.0, 173.0]));
    }
}

/// How far the slip bar has gone to the right.
fn slip(bank: f64, force: f64) -> Option<f32> {
    let bars = areas(&at(0.0, bank, force), WHITE);
    let bar = bars
        .iter()
        .find(|bar| bar.len() == 4 && (bar[0][1] - 117.5).abs() < 0.1)?;
    Some(bar.iter().map(|[x, _]| x - 460.0).sum::<f32>() / 4.0)
}

/// [2: PFD-011]
#[test]
fn the_slip_bar_leaves_the_pointer_on_the_side_of_the_ball() {
    for bank in [0.0, 30.0, -30.0] {
        assert!(slip(bank, 0.0).unwrap().abs() < 0.1);
    }
    // A right turn with too little rudder: the air pushes the aircraft to the left, so it slips to
    // the right, into the turn. With too much rudder it is pushed to the right and skids out.
    assert!(slip(30.0, -0.05).unwrap() > 10.0);
    assert!(slip(30.0, 0.05).unwrap() < -10.0);
    assert!((slip(0.0, -3.0).unwrap() - SLIP_END).abs() < 0.1);
}

/// [2: PFD-231]
#[test]
fn without_a_side_force_there_is_no_bar() {
    let mut display = crate::seen::attitude(0.0, 0.0, 0.0);
    let bars = |display: &FlightDisplay| {
        let all = areas(&seen(display), WHITE).into_iter();
        all.filter(|area| area.len() == 4).count()
    };
    assert_eq!(bars(&display), 1);
    display.attitude.side_force = Reading::failed(Failure::Told);
    assert_eq!(bars(&display), 0);
}

/// [2: SYS-084]
#[test]
fn without_pitch_or_bank_a_red_cross_lies_over_the_attitude() {
    let whole = crate::seen::attitude(5.0, 20.0, 0.1);
    let red = Rgba8::rgb(255, 0, 0);
    assert!(lines(&seen(&whole), red, 1.5).is_empty());
    let mut lost = [whole; 4];
    lost[0].attitude.pitch = Reading::failed(Failure::Told);
    lost[1].attitude.pitch = Reading::no_data();
    lost[2].attitude.bank = Reading::failed(Failure::Told);
    lost[3] = FlightDisplay::default();
    for display in lost {
        let seen = seen(&display);
        let [left, top, right, foot] = [266.0, 67.0, 654.0, 407.0];
        assert_eq!(
            lines(&seen, red, 1.5),
            [[[left, top], [right, foot]], [[right, top], [left, foot]]]
        );
        for gone in [SKY, SKY_LOW, GROUND, WHITE, YELLOW] {
            assert!(!seen.iter().any(|one| one.colour == gone), "{gone:?}");
        }
        // The scale stands at zero under the pointer, whatever the bank was.
        let pale = areas(&seen, Rgba8::rgb(191, 127, 127));
        let tips: Vec<At> = pale
            .iter()
            .map(|corners| from_nose(corners[0], 0.0))
            .collect();
        assert!(near(tips[0], [0.0, 196.5]) && near(tips[1], [0.0, 192.0]));
        assert_eq!(tips.len(), 2);
        assert!(texts(&seen, WHITE).is_empty());
    }
}

#[test]
fn in_a_steep_bank_the_pitch_scale_ends_at_the_arc_of_the_roll_scale() {
    // The mark for 30 degrees would be 222 units from the nose, and in the corners there is room for it.
    for (pitch, bank) in [(0.0, 45.0), (0.0, -60.0), (0.0, 135.0), (10.0, 60.0)] {
        let seen = at(pitch, bank, 0.0);
        let marks = lines(&seen, WHITE, MARK);
        assert!(marks.len() > 8, "{pitch} {bank}");
        for ends in marks {
            let [a, b] = ends.map(|end| from_nose(end, 0.0));
            let out = f32::midpoint(a[0], b[0]).hypot(f32::midpoint(a[1], b[1]));
            assert!(out < ROLL, "{pitch} {bank}: {out}");
        }
    }
}

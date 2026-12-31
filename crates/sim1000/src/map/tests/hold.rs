// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Tests for the `Hold at` preview mini-map (`FPL-152`) and map racetrack rendering (`Path::Hold`).

use avionics_base::legs::{
    Begin, Fix, Leg, Length, Pace, Row as LegRow, Segment, Side, Turning, Wind,
};
use avionics_base::memory::Ident;
use sim_glass::{CanvasBuffers, Faces, Rect};

use super::*;
use crate::colours::{CYAN, MAGENTA, WHITE};
use crate::map::hold::{self, HoldPreview, HoldTurn};
use crate::seen::{Shape, scene, texts};

fn render_preview(rect: Rect, preview: &HoldPreview<'_>) -> Vec<Seen> {
    let mut buffers = CanvasBuffers::new(Faces::load().unwrap());
    let bytes = buffers
        .scene(|canvas| hold::draw(canvas, rect, preview))
        .unwrap();
    scene(&bytes)
}

#[test]
fn hold_preview_draws_solid_inbound_and_dotted_outbound_with_arrows_and_fix() {
    let rect = Rect::new(20.0, 20.0, 256.0, 216.0);
    let preview = HoldPreview {
        course_deg: 360.0,
        is_inbound: true,
        turn: HoldTurn::Right,
        ident: "KDOV",
        sign: None,
        is_active: false,
        has_top_label: true,
    };
    let seen = render_preview(rect, &preview);

    // One solid inbound line segment in white.
    assert_eq!(chains(&seen, WHITE, 2.5).len(), 1);
    // Dotted outbound leg + two semicircular turns produce many white discs.
    let dots = seen
        .iter()
        .filter(|one| one.colour == WHITE && matches!(one.shape, Shape::Disc(_, 1.4)))
        .count();
    assert!(dots >= 25, "expected dotted racetrack, got {dots} dots");
    // Two directional arrowheads (triangles).
    let arrows = areas(&seen, WHITE)
        .into_iter()
        .filter(|corners| corners.len() == 3)
        .count();
    assert_eq!(arrows, 2);
    // Ident plate and course/turn badge.
    assert!(texts(&seen, WHITE).iter().any(|(w, _)| w == "KDOV"));
    assert!(
        texts(&seen, CYAN)
            .iter()
            .any(|(w, _)| w == "000\u{b0} IN R")
    );
}

#[test]
fn hold_preview_flips_for_left_turns_and_outbound_course_and_fits_all_angles() {
    let rect = Rect::new(10.0, 10.0, 256.0, 216.0);
    let right_seen = render_preview(
        rect,
        &HoldPreview {
            course_deg: 0.0,
            is_inbound: true,
            turn: HoldTurn::Right,
            ident: "FIXA",
            sign: None,
            is_active: false,
            has_top_label: false,
        },
    );
    let left_seen = render_preview(
        rect,
        &HoldPreview {
            course_deg: 180.0,
            is_inbound: false,
            turn: HoldTurn::Left,
            ident: "FIXA",
            sign: None,
            is_active: true,
            has_top_label: false,
        },
    );
    // Left-turn active hold draws inbound line in magenta on the opposite side of center.
    let right_in = &chains(&right_seen, WHITE, 2.5)[0];
    let left_in = &chains(&left_seen, MAGENTA, 2.5)[0];
    let mid_x = rect.centre().x;
    assert!(right_in[0][0] < mid_x);
    assert!(left_in[0][0] > mid_x);
    assert!(
        texts(&left_seen, CYAN)
            .iter()
            .any(|(w, _)| w == "180\u{b0} OUT L")
    );

    // All 8 headings fit inside the clipped map box without leaving bounds.
    for deg in (0..360).step_by(45) {
        let seen = render_preview(
            rect,
            &HoldPreview {
                course_deg: f64::from(deg),
                is_inbound: true,
                turn: HoldTurn::Right,
                ident: "",
                sign: None,
                is_active: false,
                has_top_label: true,
            },
        );
        let inbound = &chains(&seen, WHITE, 2.5)[0];
        for pt in inbound {
            assert!(
                pt[0] >= rect.x
                    && pt[0] <= rect.right()
                    && pt[1] >= rect.y
                    && pt[1] <= rect.bottom(),
                "deg={deg} pt={pt:?} outside {rect:?}"
            );
        }
    }
}

#[test]
fn published_hold_racetrack_renders_closed_in_magenta_and_white_on_mfd_and_inset() {
    let fix = Fix {
        ident: Ident::new("HLD").unwrap(),
        at: HERE,
    };
    let leg = Leg::hold(fix, 90.0, Side::Right, Length::Distance(4.0));
    let begin = Begin {
        fix: Some(HERE),
        ..Begin::from(HERE, 90.0)
    };
    let pace = Pace {
        airspeed_kt: 110.0,
        wind: Wind::default(),
        climb_ft_nm: 300.0,
        limit_deg: 25.0,
        turning: Turning {
            bank_deg: 20.0,
            steep_deg: 25.0,
            margin_deg: 5.0,
            most_deg: 130.0,
            most_nm: 5.0,
            join_deg: 45.0,
        },
    };
    let row = LegRow::of(&leg, None, &begin, &pace).unwrap().unwrap();
    let round_from = row.round.unwrap().from;

    let build_route = |stands| {
        let pieces: Vec<_> = row
            .segments
            .iter()
            .skip(round_from)
            .map(|seg| match *seg {
                Segment::Line { .. } => Piece {
                    line: Line::Straight([Spot::of(seg.start()), Spot::of(seg.end())]),
                    along: Along::Course,
                    stands,
                    is_next: false,
                },
                Segment::Arc {
                    centre,
                    radius_nm,
                    turn,
                    from_deg,
                    sweep_deg,
                } => Piece {
                    line: Line::Arc {
                        centre: Spot::of(centre),
                        radius_nm: radius_nm as f32,
                        from_deg: from_deg as f32,
                        sweep_deg: (turn.sign() * sweep_deg) as f32,
                    },
                    along: Along::Course,
                    stands,
                    is_next: false,
                },
            })
            .collect();
        assert_eq!(pieces.len(), 4, "expected 2 straights + 2 semicircles");
        Route::of(pieces, [])
    };

    for room in [Room::Whole, Room::Inset] {
        for (stands, colour) in [(Stands::Active, MAGENTA), (Stands::Ahead, WHITE)] {
            let route = build_route(stands);
            let seen = of(&Map { room, ..map() }, route);
            let legs = chains(&seen, colour, 5.0);
            assert_eq!(legs.len(), 4, "{room:?} {stands:?}");
            // Verify each segment closes into the next within < 1 px.
            for idx in 0..legs.len() {
                let end = legs[idx].last().unwrap();
                let next_start = &legs[(idx.wrapping_add(1)) % legs.len()][0];
                let gap = (end[0] - next_start[0]).hypot(end[1] - next_start[1]);
                assert!(gap < 1.0, "{room:?} {stands:?} seg {idx} gap {gap}");
            }
        }
    }
}

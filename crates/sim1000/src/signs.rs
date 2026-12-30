// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The sign of each database, and of what else has a line on the page of the start, some 28 pixels wide. What stands
//! for a database is that of 02177-03b#fig-8-72.

use sim_glass::{Canvas, FaceId, Point, Rect, Rgba8, Text, pt};
use sim1000_avionics::system_page::About;

use crate::colours::{BLACK, WHITE};

const CYAN: Rgba8 = Rgba8::rgb(0, 150, 206);
const GREEN: Rgba8 = Rgba8::rgb(42, 150, 60);
const RED: Rgba8 = Rgba8::rgb(206, 42, 36);
const BLUE: Rgba8 = Rgba8::rgb(48, 104, 178);
const YELLOW: Rgba8 = Rgba8::rgb(244, 190, 40);
const ROCK: Rgba8 = Rgba8::rgb(112, 74, 44);
const MAGENTA: Rgba8 = Rgba8::rgb(226, 62, 158);
const PAPER: Rgba8 = Rgba8::rgb(236, 238, 236);
const FOLD: Rgba8 = Rgba8::rgb(168, 186, 174);
const SKIN: Rgba8 = Rgba8::rgb(226, 178, 140);
const LEATHER: Rgba8 = Rgba8::rgb(122, 74, 44);

/// The sign of this at `at`, its middle.
pub(crate) fn draw(canvas: &mut Canvas<'_>, at: Point, about: About) {
    let sign: fn(&mut Canvas<'_>) = match about {
        About::Aircraft => aircraft,
        About::Checklists => checklists,
        About::Basemap => basemap,
        About::Taxiways => taxiways,
        About::Terrain => terrain,
        About::Obstacles => obstacles,
        About::Navigation => navigation,
        About::Directory => directory,
        About::TerminalCharts => terminal_charts,
        About::Charts => charts,
        About::Crew => crew,
    };
    canvas.placed(at, 0.0, sign);
}

fn points<const N: usize>(all: [[f32; 2]; N]) -> [Point; N] {
    all.map(|[x, y]| pt(x, y))
}

fn aircraft(canvas: &mut Canvas<'_>) {
    canvas.polygon(&points([[0.0, -13.0], [14.0, 12.0], [-14.0, 12.0]]), CYAN);
}

fn checklists(canvas: &mut Canvas<'_>) {
    canvas.fill(Rect::new(-13.0, -11.0, 26.0, 23.0), PAPER);
    let mark = points([[-9.0, 0.0], [-2.5, 7.5], [13.0, -12.0]]);
    canvas.path(&mark, 4.5, GREEN);
}

/// The shield of a highway.
fn basemap(canvas: &mut Canvas<'_>) {
    let shield = points([
        [-13.0, -11.0],
        [13.0, -11.0],
        [13.0, 3.0],
        [7.0, 11.0],
        [0.0, 15.0],
        [-7.0, 11.0],
        [-13.0, 3.0],
    ]);
    canvas.edged_polygon(&shield, BLUE, 1.5, WHITE);
    canvas.fill(Rect::new(-12.0, -11.0, 24.0, 5.5), RED);
    let number = Text::new(FaceId::Regular, 10.0, WHITE);
    canvas.text(pt(0.0, 2.0), number, "80");
}

/// The board with the letter of a taxiway.
fn taxiways(canvas: &mut Canvas<'_>) {
    canvas.fill(Rect::new(-15.0, -11.0, 30.0, 22.0), YELLOW);
    let letter = Text::new(FaceId::Regular, 13.0, BLACK);
    canvas.text(pt(-7.0, 0.0), letter, "A");
    canvas.line(pt(0.0, 0.0), pt(9.0, 0.0), 2.0, BLACK);
    let head = points([[13.0, 0.0], [7.0, -4.0], [7.0, 4.0]]);
    canvas.polygon(&head, BLACK);
}

fn terrain(canvas: &mut Canvas<'_>) {
    let [high, low] = [
        [[5.0, -14.0], [14.0, 11.0], [-4.0, 11.0]],
        [[-5.0, -4.0], [4.0, 11.0], [-14.0, 11.0]],
    ];
    canvas.polygon(&points(high), RED);
    canvas.polygon(&points(low), YELLOW);
    let foot = points([[-14.0, 11.0], [-10.0, 6.0], [11.0, 5.0], [14.0, 11.0]]);
    canvas.polygon(&foot, ROCK);
}

/// A mast with its light.
fn obstacles(canvas: &mut Canvas<'_>) {
    canvas.path(
        &points([[-8.0, 14.0], [0.0, -1.0], [8.0, 14.0]]),
        2.5,
        PAPER,
    );
    for [from, to] in [
        [[0.0, -7.0], [0.0, -14.0]],
        [[5.0, -5.0], [11.0, -11.0]],
        [[-5.0, -5.0], [-11.0, -11.0]],
        [[6.0, 0.0], [12.0, 0.0]],
        [[-6.0, 0.0], [-12.0, 0.0]],
    ] {
        let [from, to] = points([from, to]);
        canvas.line(from, to, 2.0, PAPER);
    }
}

/// A compass with its needle.
fn navigation(canvas: &mut Canvas<'_>) {
    canvas.disc(pt(0.0, 0.0), 11.0, MAGENTA);
    for [x, y] in [[0.0, 1.0], [1.0, 0.0], [0.0, -1.0], [-1.0, 0.0]] {
        let head = [
            [15.0 * x, 15.0 * y],
            [9.0 * x + 5.0 * y, 9.0 * y + 5.0 * x],
            [9.0 * x - 5.0 * y, 9.0 * y - 5.0 * x],
        ];
        canvas.polygon(&points(head), MAGENTA);
    }
    canvas.line(pt(-5.0, 5.0), pt(5.0, -5.0), 2.5, WHITE);
}

fn directory(canvas: &mut Canvas<'_>) {
    let back = points([[-15.0, 2.0], [0.0, 14.0], [0.0, 8.0], [-15.0, -4.0]]);
    let leaves = points([[0.0, 14.0], [15.0, 3.0], [15.0, -3.0], [0.0, 8.0]]);
    let cover = points([[-15.0, -4.0], [0.0, -14.0], [15.0, -3.0], [0.0, 8.0]]);
    canvas.polygon(&back, BLUE);
    canvas.polygon(&leaves, PAPER);
    canvas.polygon(&cover, CYAN);
    canvas.line(pt(-7.0, -4.0), pt(0.0, -9.0), 2.0, WHITE);
}

/// Sheets of paper with a green edge.
fn terminal_charts(canvas: &mut Canvas<'_>) {
    canvas.fill(Rect::new(-10.0, -13.0, 24.0, 22.0), GREEN);
    canvas.fill(Rect::new(-14.0, -10.0, 23.0, 23.0), PAPER);
    canvas.line(pt(-9.0, 9.0), pt(5.0, -6.0), 1.5, BLACK);
    canvas.ring(pt(-5.0, 3.0), 4.0, 1.5, BLACK);
}

/// A map that was folded.
fn charts(canvas: &mut Canvas<'_>) {
    for (place, colour) in [FOLD, PAPER, FOLD, PAPER].into_iter().enumerate() {
        let (x, down) = (-15.0 + 7.5 * place as f32, [0.0, 3.0]);
        let [left, right] = if place % 2 == 0 {
            down
        } else {
            [down[1], down[0]]
        };
        let leaf = [
            [x, -12.0 + left],
            [x + 7.5, -12.0 + right],
            [x + 7.5, 9.0 + right],
            [x, 9.0 + left],
        ];
        canvas.polygon(&points(leaf), colour);
    }
}

fn crew(canvas: &mut Canvas<'_>) {
    let shoulders = points([[-13.0, 14.0], [-8.0, 5.0], [8.0, 5.0], [13.0, 14.0]]);
    canvas.polygon(&shoulders, LEATHER);
    canvas.disc(pt(0.0, -3.0), 9.5, LEATHER);
    canvas.disc(pt(0.0, -1.0), 7.0, SKIN);
    canvas.fill(Rect::new(-7.0, -5.0, 14.0, 4.5), BLUE);
}

// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The pointer of the crew on a map, the waypoint at which it points, and the box that tells of the place.
//!
//! Sizes and colours are derived: measured in 02177-03b#fig-5-10, 02177-03b#fig-5-11 and 02177-03b#fig-5-12.

use sim_glass::{Align, Canvas, FaceId, Point, Rect, Rgba8, Text, pt};
use sim1000_avionics::map::{Line, Map, Mark, Pointed, Spot};

use super::Field;
use super::marks::symbol;
use super::view::View;
use crate::colours::{BLACK, CYAN, WHITE};
use crate::direction;
use crate::flight_display::distance;
use crate::{place, placed};
use glass_instruments::whole_degrees;

/// The arrow, its point first, from that to the right and down.
const ARROW: [[f32; 2]; 7] = [
    [0.0, 0.0],
    [16.6, 6.6],
    [13.8, 10.5],
    [19.3, 13.8],
    [13.8, 17.6],
    [10.5, 13.2],
    [7.2, 14.9],
];
const RIM: f32 = 3.0;
/// The words below it while the crew measures, on their ground, from the point of the arrow.
const WORDS: [&str; 2] = ["SEL", "REF"];
const WORDS_ON: [f32; 4] = [-1.0, 18.0, 20.0, 20.0];
const WORD: Text = Text::new(FaceId::Bold, 9.0, WHITE);
/// The dashes of the line from where it measures: how long and how wide one is, and from one to the next.
const DASH: [f32; 2] = [3.4, 2.2];
const STEP: f32 = 6.6;
/// The disc behind the sign of a waypoint, and the plate with its name above that.
const DISC: f32 = 13.0;
const EDGE: f32 = 1.5;
const DARK: Rgba8 = Rgba8::rgb(37, 42, 44);
const PALE: Rgba8 = Rgba8::rgb(200, 204, 200);
const PLATE_HIGH: f32 = 20.0;
const PLATE_BESIDE: f32 = 6.0;
const PLATE_OVER: f32 = 23.0;
const ROUND: f32 = 5.0;
const NAME: Text = Text::new(FaceId::Bold, 12.0, WHITE);

/// The box that tells of the place: how wide and high it is, and the middles of its two lines from its upper edge.
const BOX: [f32; 2] = [245.0, 28.5];
const LINES: [f32; 2] = [7.5, 21.5];
const LABEL: Text = Text::new(FaceId::Bold, 10.5, WHITE);
const FIGURE: Text = Text::new(FaceId::Bold, 10.5, CYAN);
const UNIT: Text = Text::new(FaceId::Regular, 8.5, CYAN);
/// Where the names in it begin, where the distance and the height end, and the bearing, and the place.
const NAMES: [f32; 2] = [2.5, 89.0];
const ENDS: [f32; 3] = [85.0, 158.0, 242.0];
/// What stands there while the height of the ground is not known.
const NO_HEIGHT: &str = "_____";

/// Where the plate with the name of a waypoint stands.
pub(super) fn plate(canvas: &mut Canvas<'_>, at: Point, mark: &Mark) -> Rect {
    let wide = canvas.width(NAME, mark.name.as_str()) + 2.0 * PLATE_BESIDE;
    Rect::centred(pt(at.x, at.y - PLATE_OVER), wide, PLATE_HIGH)
}

/// Draws what the crew points at, and the pointer over everything else. While that flashes the rest stays.
pub(super) fn draw(canvas: &mut Canvas<'_>, field: &Field, view: &View, map: &Map) {
    let Some(pointed) = &map.pointer else {
        return;
    };
    if let Some(from) = pointed.from {
        let line = Line::Straight([from, pointed.at].map(Spot::of));
        for chain in view.whole(&line) {
            for (at, angle) in view.beads(&chain, STEP) {
                let [long, wide] = DASH;
                let ends = [-0.5, 0.5].map(|part| sim_glass::polar(at, long * part, angle));
                canvas.line(ends[0], ends[1], wide, WHITE);
            }
        }
    }
    let under = pointed.under.as_ref();
    if let Some((mark, at)) = under.and_then(|mark| Some((mark, view.at(mark.at)?))) {
        highlight(canvas, at, mark);
    }
    tell(canvas, field, pointed);
    if let Some(at) = view.of(pointed.at).filter(|_| !pointed.is_dark) {
        arrow(canvas, at, pointed.measures);
    }
}

fn highlight(canvas: &mut Canvas<'_>, at: Point, mark: &Mark) {
    canvas.disc(at, DISC, DARK);
    canvas.ring(at, DISC, EDGE, PALE);
    symbol(canvas, at, &mark.sign);
    if !mark.name.as_str().is_empty() {
        let plate = plate(canvas, at, mark);
        canvas.rounded(plate, ROUND, Some(DARK), Some((EDGE, WHITE)));
        canvas.text(plate.centre(), NAME, mark.name.as_str());
    }
}

fn arrow(canvas: &mut Canvas<'_>, at: Point, measures: bool) {
    let corners = ARROW.map(|[x, y]| pt(at.x + x, at.y + y));
    canvas.outline(&corners, RIM, BLACK);
    canvas.polygon(&corners, WHITE);
    if measures {
        let [x, y, wide, high] = WORDS_ON;
        let ground = Rect::new(at.x + x, at.y + y, wide, high);
        canvas.fill(ground, BLACK);
        let middle = ground.centre();
        for (word, part) in WORDS.into_iter().zip([-0.25, 0.25]) {
            canvas.text(pt(middle.x, middle.y + part * high), WORD, word);
        }
    }
}

/// Writes how far the place is and in which direction, how high the ground is there, and where it is.
fn tell(canvas: &mut Canvas<'_>, field: &Field, pointed: &Pointed) {
    let [beside, below, size] = field.tells;
    let corner = pt(field.window.x + beside, field.window.y + below);
    let [wide, high] = BOX.map(|long| long * size);
    let edges = Rect::new(corner.x, corner.y, wide, high);
    canvas.rounded(edges, ROUND * size, Some(BLACK), Some((1.0, PALE)));
    let at = |x: f32, y: f32| pt(corner.x + x * size, corner.y + y * size);
    let sized = |text: Text| text.sized(text.size * size);
    for (name, x, y) in [
        ("DIS", NAMES[0], LINES[0]),
        ("BRG", NAMES[1], LINES[0]),
        ("ELEV", NAMES[0], LINES[1]),
    ] {
        canvas.text(at(x, y), sized(LABEL).left(), name);
    }
    let (way, colour) = placed::coloured(pointed.way, CYAN);
    let far = way.distance_nm.and_then(distance);
    let bearing = way.bearing;
    let bearing = bearing.and_then(|bearing| whole_degrees(bearing.0 as f32));
    let (figure, unit) = (sized(FIGURE).coloured(colour), sized(UNIT).coloured(colour));
    let far = [(figure, far.as_deref().unwrap_or("__._")), (unit, "NM")];
    canvas.runs(at(ENDS[0], LINES[0]), Align::Right, &far);
    let bearing = direction::figures(bearing);
    let bearing = [
        (figure, &*bearing),
        (unit, direction::letter(pointed.north)),
    ];
    canvas.runs(at(ENDS[1], LINES[0]), Align::Right, &bearing);
    let elev = pointed
        .elev_ft
        .filter(|ft| ft.is_finite())
        .map(|ft| format!("{}", ft.round() as i64));
    let height = [
        (sized(FIGURE), elev.as_deref().unwrap_or(NO_HEIGHT)),
        (sized(UNIT), "FT"),
    ];
    canvas.runs(at(ENDS[0], LINES[1]), Align::Right, &height);
    let room = (ENDS[2] - ENDS[1] - 5.0) * size;
    let smaller = (room / place::width(canvas, sized(FIGURE), pointed.format)).min(1.0);
    let figure = FIGURE.sized(FIGURE.size * size * smaller);
    let left = ENDS[2] - place::width(canvas, figure, pointed.format) / size;
    let ends = [at(left, LINES[0]), at(left, LINES[1])];
    place::draw(canvas, ends, figure, (Some(pointed.at), pointed.format));
}

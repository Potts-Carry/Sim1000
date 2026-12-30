// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What a frame shows, in units of the screen, for the tests of the pages.

use avionics_base::readings::{Attitude, Quantity, Range, Reading};
use avionics_base::transponder::Mode;
use indicate_instrument_scene::{Cmd, FaceSlot, HAlign, PaintMode, SceneCmds};
use sim_glass::{Canvas, CanvasBuffers, Faces, LayerId, Rgba8, UnitFrame};
use sim1000_avionics::flight_display::FlightDisplay;
use sim1000_avionics::map::Layers;
use sim1000_avionics::multi_function_display::MultiFunctionDisplay;
use sim1000_avionics::radios::{ComRadio, Frequencies, NavRadio, Radios};
use sim1000_avionics::transponder::{ShownMode, TransponderStatus};

use crate::{FlightFace, MultiFunctionFace};

/// A place on the screen.
pub(crate) type At = [f32; 2];

/// What was drawn.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Shape {
    /// A line or a chain of them, with its width.
    Line(Vec<At>, f32),
    /// The corners of a filled polygon or rectangle.
    Area(Vec<At>),
    /// An arc: its radius, its start clockwise from straight up and its sweep, in degrees.
    Arc(At, f32, [f32; 2]),
    /// A filled circle: its middle and its radius.
    Disc(At, f32),
    /// Letters: the text, the height of its capitals, and how it lies to its place.
    Text(String, At, f32, HAlign),
}

/// One thing on the screen.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Seen {
    pub(crate) shape: Shape,
    pub(crate) colour: Rgba8,
    /// The slot of the letters that were chosen last.
    pub(crate) face: Option<FaceSlot>,
}

#[derive(Clone, Copy)]
struct State {
    origin: At,
    turned: f32,
    fill: Rgba8,
    stroke: (Rgba8, f32),
    face: Option<FaceSlot>,
    /// The left, upper, right and lower edge of what is seen.
    window: [f32; 4],
}

impl State {
    fn at(&self, [x, y]: At) -> At {
        let (sin, cos) = self.turned.sin_cos();
        let [left, top] = self.origin;
        [left + x * cos - y * sin, top + x * sin + y * cos]
    }
}

/// Whether the screen has this colour for words and signals, and not only a printed figure: a grey, or one of the
/// pure ones.
pub(crate) fn is_of_the_screen(colour: Rgba8) -> bool {
    let parts = [colour.r, colour.g, colour.b];
    let [least, most] = [parts.iter().min(), parts.iter().max()].map(|part| *part.unwrap());
    most - least <= 10 || parts.iter().all(|part| matches!(part, 0 | 255))
}

/// A reading that is there.
pub(crate) fn is<Q: Quantity>(value: f64) -> Reading<Q> {
    Reading::measured(value, Range::new(value, value).unwrap())
}

/// A display that has been told pitch, bank and side force.
pub(crate) fn attitude(pitch: f64, bank: f64, side_force: f64) -> FlightDisplay {
    FlightDisplay {
        attitude: Attitude {
            pitch: is(pitch),
            bank: is(bank),
            side_force: is(side_force),
            ..Attitude::default()
        },
        ..FlightDisplay::default()
    }
}

/// A transponder in the air that has just replied.
pub(crate) fn answering() -> TransponderStatus {
    TransponderStatus {
        code: [6, 6, 4, 5].map(Some),
        cursor: None,
        mode: ShownMode::Mode(Mode::Altitude),
        identifies: false,
        replies: true,
        on_ground: false,
    }
}

/// Two radios with these frequencies on standby and active, the first of which is tuned.
pub(crate) fn tuned<R: Default + Tunable>([standby, active]: [u32; 2]) -> Radios<R> {
    let frequencies = Frequencies {
        active: Some(active),
        standby: Some(standby),
    };
    Radios {
        first: R::on(frequencies),
        second: R::on(frequencies),
        ..Radios::default()
    }
}

/// What has frequencies.
pub(crate) trait Tunable {
    /// A radio on these.
    fn on(frequencies: Frequencies) -> Self;
}

impl Tunable for NavRadio {
    fn on(frequencies: Frequencies) -> Self {
        Self {
            frequencies: Some(frequencies),
            ..Self::default()
        }
    }
}

impl Tunable for ComRadio {
    fn on(frequencies: Frequencies) -> Self {
        Self {
            frequencies: Some(frequencies),
            ..Self::default()
        }
    }
}

/// Everything that the face shows of `display`, the lowest first.
pub(crate) fn seen(display: &FlightDisplay) -> Vec<Seen> {
    let frame = FlightFace::new()
        .unwrap()
        .frame(display, &Layers::NONE)
        .unwrap();
    of(&frame)
}

/// Everything in the scene of one instrument, which are counted from the lowest: the attitude is 1.
pub(crate) fn instrument(display: &FlightDisplay, number: usize) -> Vec<Seen> {
    let frame = FlightFace::new()
        .unwrap()
        .frame(display, &Layers::NONE)
        .unwrap();
    of_scene(&frame, number)
}

/// Everything in that scene of a frame.
pub(crate) fn of_scene(frame: &UnitFrame, number: usize) -> Vec<Seen> {
    let [instruments, _] = &frame.sheets;
    scene(&instruments.scenes[number].scene)
}

/// Everything in the scenes of the other display, the lowest first: the dark screen, the title, the radios
/// for navigation, those for talking, the softkeys, the engine strip, and the window of the pages if it is
/// open.
pub(crate) fn right(display: &MultiFunctionDisplay) -> Vec<Vec<Seen>> {
    let frame = MultiFunctionFace::new()
        .unwrap()
        .frame(display, &Layers::NONE)
        .unwrap();
    let [scenes, _] = &frame.sheets;
    scenes
        .scenes
        .iter()
        .map(|slot| scene(&slot.scene))
        .collect()
}

/// Everything in `frame`, the lowest first.
fn of(frame: &UnitFrame) -> Vec<Seen> {
    let slots = frame.sheets.iter().flat_map(|sheet| &sheet.scenes);
    let mut out = Vec::new();
    for slot in slots {
        read(&slot.scene, [slot.rect.x, slot.rect.y], &mut out);
    }
    out
}

/// Everything that `work` draws on a scene of its own.
pub(crate) fn drawn(work: impl FnOnce(&mut Canvas<'_>)) -> Vec<Seen> {
    let mut buffers = CanvasBuffers::new(Faces::load().unwrap());
    let drawn = buffers.scene(|canvas| {
        canvas.layer(LayerId::Background);
        work(canvas);
    });
    scene(&drawn.unwrap())
}

/// Everything in one scene.
pub(crate) fn scene(scene: &[u8]) -> Vec<Seen> {
    let mut out = Vec::new();
    read(scene, [0.0, 0.0], &mut out);
    out
}

fn read(scene: &[u8], origin: At, out: &mut Vec<Seen>) {
    let none = Rgba8::rgba(0, 0, 0, 0);
    let mut now = State {
        origin,
        turned: 0.0,
        fill: none,
        stroke: (none, 0.0),
        face: None,
        window: [f32::MIN, f32::MIN, f32::MAX, f32::MAX],
    };
    let mut saved = Vec::new();
    for command in SceneCmds::new(scene).unwrap() {
        let command = command.unwrap();
        match command {
            Cmd::Save => saved.push(now),
            Cmd::Restore => now = saved.pop().unwrap(),
            Cmd::Translate { x, y } => now.origin = now.at([x, y]),
            Cmd::Rotate { radians } => now.turned += radians,
            Cmd::FillColor { color } => now.fill = color,
            Cmd::Font { slot } => now.face = Some(slot),
            Cmd::Stroke { color, width } => now.stroke = (color, width),
            Cmd::ClipRect { x, y, w, h } => {
                let [a, b] = [now.at([x, y]), now.at([x + w, y + h])];
                let [left, top, right, foot] = now.window;
                now.window = [
                    left.max(a[0].min(b[0])),
                    top.max(a[1].min(b[1])),
                    right.min(a[0].max(b[0])),
                    foot.min(a[1].max(b[1])),
                ];
            }
            shape => {
                let all = [show(&shape, &now), edge(&shape, &now)];
                let seen = all.into_iter().flatten();
                out.extend(seen.filter(|one| in_window(one, now.window)));
            }
        }
    }
}

/// Whether a part of it is in the window. Where letters are cut across is not looked at.
fn in_window(one: &Seen, [left, top, right, foot]: [f32; 4]) -> bool {
    let (points, half) = match &one.shape {
        Shape::Line(points, _) | Shape::Area(points) => (points.clone(), 0.0),
        Shape::Arc([x, y], radius, _) | Shape::Disc([x, y], radius) => (vec![[*x, *y]], *radius),
        Shape::Text(_, at, size, _) => (vec![*at], size / 2.0),
    };
    let beyond = |axis: usize, low: f32, high: f32| {
        points.iter().all(|at| at[axis] + half < low)
            || points.iter().all(|at| at[axis] - half > high)
    };
    !beyond(0, left, right) && !beyond(1, top, foot)
}

/// The edge of a polygon that is filled as well.
fn edge(command: &Cmd<'_>, now: &State) -> Option<Seen> {
    let Cmd::Polygon { mode, points } = command else {
        return None;
    };
    let (colour, width) = now.stroke;
    let points = points.iter().map(|p| now.at(p)).collect();
    let shape = Shape::Line(points, width);
    let face = now.face;
    (*mode == PaintMode::FillStroke).then_some(Seen {
        shape,
        colour,
        face,
    })
}

fn show(command: &Cmd<'_>, now: &State) -> Option<Seen> {
    let (stroke, width) = now.stroke;
    let line = |points: Vec<At>| (Shape::Line(points, width), stroke);
    let area = |points: Vec<At>, mode: &PaintMode| match mode {
        PaintMode::Stroke => (Shape::Line(points, width), stroke),
        _ => (Shape::Area(points), now.fill),
    };
    let (shape, colour) = match command {
        Cmd::Line { x1, y1, x2, y2 } => line(vec![now.at([*x1, *y1]), now.at([*x2, *y2])]),
        Cmd::Polyline { points } => line(points.iter().map(|p| now.at(p)).collect()),
        Cmd::Polygon { mode, points } => area(points.iter().map(|p| now.at(p)).collect(), mode),
        Cmd::Rect { mode, x, y, w, h } => {
            let corners = [[0.0, 0.0], [*w, 0.0], [*w, *h], [0.0, *h]];
            let corners = corners.map(|[right, down]| now.at([x + right, y + down]));
            area(corners.to_vec(), mode)
        }
        Cmd::Arc {
            cx,
            cy,
            r,
            start,
            sweep,
        } => {
            let start = (start + now.turned).to_degrees() + 90.0;
            let shape = Shape::Arc(now.at([*cx, *cy]), *r, [start, sweep.to_degrees()]);
            (shape, stroke)
        }
        Cmd::Circle {
            mode: PaintMode::Fill,
            cx,
            cy,
            r,
        } => (Shape::Disc(now.at([*cx, *cy]), *r), now.fill),
        Cmd::Circle {
            mode: PaintMode::Stroke,
            cx,
            cy,
            r,
        } => (Shape::Arc(now.at([*cx, *cy]), *r, [0.0, 360.0]), stroke),
        Cmd::Text {
            x,
            y,
            size,
            anchor,
            text,
        } => {
            let at = now.at([*x, *y]);
            (
                Shape::Text((*text).to_owned(), at, *size, anchor.h),
                now.fill,
            )
        }
        _ => return None,
    };
    let face = now.face;
    Some(Seen {
        shape,
        colour,
        face,
    })
}

/// The ends of every line of this colour and width.
pub(crate) fn lines(seen: &[Seen], colour: Rgba8, wide: f32) -> Vec<[At; 2]> {
    let ends = |seen: &Seen| match &seen.shape {
        Shape::Line(points, width) if seen.colour == colour && (width - wide).abs() < 1e-3 => {
            Some([points[0], points[points.len() - 1]])
        }
        _ => None,
    };
    seen.iter().filter_map(ends).collect()
}

/// The corners of every area of this colour.
pub(crate) fn areas(seen: &[Seen], colour: Rgba8) -> Vec<Vec<At>> {
    let corners = |seen: &Seen| match &seen.shape {
        Shape::Area(points) if seen.colour == colour => Some(points.clone()),
        _ => None,
    };
    seen.iter().filter_map(corners).collect()
}

/// Every text of this colour and its place.
pub(crate) fn texts(seen: &[Seen], colour: Rgba8) -> Vec<(String, At)> {
    let text = |seen: &Seen| match &seen.shape {
        Shape::Text(text, at, ..) if seen.colour == colour => Some((text.clone(), *at)),
        _ => None,
    };
    seen.iter().filter_map(text).collect()
}

/// Whether two places are the same to a tenth of a unit.
pub(crate) fn near(a: At, b: At) -> bool {
    (a[0] - b[0]).abs() < 0.1 && (a[1] - b[1]).abs() < 0.1
}

/// Every text of this colour whose letters may stand in cells of their own: the word and the place of
/// its first letter.
pub(crate) fn words(seen: &[Seen], colour: Rgba8) -> Vec<(String, At)> {
    let mut out: Vec<(String, At)> = Vec::new();
    let mut last: Option<(At, f32)> = None;
    for one in seen {
        let Shape::Text(text, at, size, _) = &one.shape else {
            continue;
        };
        if one.colour != colour {
            continue;
        }
        let goes_on = last.is_some_and(|([x, y], tall)| {
            tall == *size && y == at[1] && at[0] > x && at[0] - x < 1.1 * size
        });
        match out.last_mut() {
            Some((word, _)) if goes_on => word.push_str(text),
            _ => out.push((text.clone(), *at)),
        }
        last = Some((*at, *size));
    }
    out
}

/// Whether a red cross and no figure stands in this field, from its left upper to its right lower corner,
/// and nothing in it is as bright as it was. Dim ticks may stand there.
pub(crate) fn crossed(seen: &[Seen], [left, top]: At, [right, foot]: At) -> bool {
    let red = Rgba8::rgb(255, 0, 0);
    let cross = [[[left, top], [right, foot]], [[right, top], [left, foot]]];
    let inside = |one: &&Seen| match &one.shape {
        Shape::Text(_, [x, y], ..) => (left..right).contains(x) && (top..foot).contains(y),
        Shape::Line(..) => one.colour != red && one.colour != Rgba8::rgb(191, 127, 127),
        _ => false,
    };
    lines(seen, red, 1.5) == cross && !seen.iter().any(|one| inside(&one))
}

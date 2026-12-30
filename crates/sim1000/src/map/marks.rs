// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The symbols of a map with their names, and the airways between them: 02177-03b#tab-5-3 and 02177-03b#fig-5-17.
//!
//! Sizes and colours are derived: measured in 02177-03b#fig-5-17 and in 02177-03b#fig-5-83.

use avionics_base::earth::LatLon;
use avionics_base::navdata::PointKind;
use sim_glass::{Canvas, FaceId, Point, Rect, Rgba8, Text, polar, pt};
use sim1000_avionics::map::{
    Airway, Line, Map, MapRange, Mark, Marks, Room, Route, RoutePoint, Spot,
};
use sim1000_avionics::waypoint::Sign;

use super::line::Chain;
use super::pointer;
use super::route;
use super::subject;
use super::view::View;
use super::way_down::{Callout, overlap};
use crate::colours::{BLACK, ORANGE};
use crate::waypoint_sign;

/// The line of an airway: how wide it is, and the colours of a low and of a high one.
const LINE: f32 = 1.0;
const LOW: Rgba8 = Rgba8::rgb(150, 154, 156);
const HIGH: Rgba8 = Rgba8::rgb(56, 100, 50);
/// Its name on it: the plate, how high that is and how far it reaches beyond the letters. A leg that is seen for less
/// than this has none.
const PLATE: Rgba8 = Rgba8::rgb(184, 188, 190);
const PLATE_HIGH: f32 = 14.0;
const PLATE_BESIDE: f32 = 2.5;
const ROUTE: Text = Text::new(FaceId::Bold, 9.5, Rgba8::rgb(34, 38, 40));
const LONG: f32 = 70.0;
/// The name of a symbol, and how far it is above an airport and above anything else.
const NAME: Text = Text::new(FaceId::Bold, 9.5, Rgba8::rgb(205, 210, 212));
const NAME_RIM: f32 = 1.5;
const NAME_HIGH: f32 = 12.0;
const ABOVE_AIRPORT: f32 = 19.5;
const ABOVE: f32 = 14.0;
/// Intersections have their names up to this range. Basis: assumed, requirement MAP-271.
const NAMED_UP_TO_NM: f64 = 7.5;
/// The width of a waypoint of the crew with its dark rim.
const OWN: f32 = 12.0;
/// The compass rose round a station: its radius in nautical miles, its line, and its ticks, one for so many degrees.
const ROSE_NM: f64 = 2.5;
const ROSE: Rgba8 = Rgba8::rgb(20, 130, 130);
const TICKS_DEG: u16 = 10;
const TICK: f32 = 4.0;
/// One smaller than this is a blot, and is left out.
const LEAST_ROSE: f32 = 12.0;

/// What is on the map already.
#[derive(Default)]
struct Taken {
    /// The places of the symbols.
    places: Vec<Spot>,
    /// Where names stand.
    names: Vec<Rect>,
}

impl Taken {
    /// Whether nothing was drawn in this place before.
    fn takes(&mut self, at: Spot) -> bool {
        let is_free = !self.places.iter().any(|other| other.is_near(at));
        if is_free {
            self.places.push(at);
        }
        is_free
    }

    /// Whether a name can be written in this field, so that it is over no other one.
    fn has_room(&mut self, field: Rect) -> bool {
        let is_free = !self.names.iter().any(|other| overlap(other, &field));
        if is_free {
            self.names.push(field);
        }
        is_free
    }
}

/// One thing that is drawn for the symbols or for the flight plan.
#[derive(Debug)]
pub(super) enum Thing<'a> {
    /// A part of an airway or of a leg of the plan that is seen, how wide it is and its colour.
    Leg(Chain, f32, Rgba8),
    /// Arrowheads along a leg of the plan.
    Arrows(Vec<(Point, f32)>, Rgba8),
    /// Squares along one.
    Squares(Vec<(Point, f32)>, Rgba8),
    /// Dashes along a line, how long and how wide each is.
    Dashes(Vec<(Point, f32)>, [f32; 2], Rgba8),
    /// What ends one, with its label.
    End(&'a RoutePoint),
    /// The name of an airway on its plate.
    Plate(Rect, &'a str),
    /// A compass rose.
    Rose(&'a Mark),
    /// A symbol.
    Symbol(Point, &'a Sign),
    /// The name of one, about this place.
    Name(Point, &'a str),
    /// An altitude beside a point of the flight plan.
    Callout(Callout<'a>),
}

impl Thing<'_> {
    /// How much room it takes in a scene at most, bytes: measured with the longest names and the symbols of the most
    /// parts, and rounded up.
    pub(super) fn bytes(&self) -> usize {
        const ALONE: usize = 70;
        const CORNER: usize = 8;
        const ARROW: usize = 60;
        const SQUARE: usize = 40;
        const DASH: usize = 40;
        match self {
            Self::Leg(chain, ..) => ALONE + CORNER * chain.len(),
            Self::Arrows(beads, _) => ALONE + ARROW * beads.len(),
            Self::Squares(beads, _) => ALONE + SQUARE * beads.len(),
            Self::Dashes(beads, ..) => ALONE + DASH * beads.len(),
            Self::End(_) => 1_000,
            Self::Plate(..) => 130,
            Self::Rose(_) => 1_900,
            Self::Symbol(..) => 600,
            Self::Name(..) => 500,
            Self::Callout(_) => 700,
        }
    }

    pub(super) fn draw(&self, canvas: &mut Canvas<'_>, view: &View, map: &Map, kept: &[Rect]) {
        match self {
            Self::Leg(chain, wide, colour) => canvas.path(chain, *wide, *colour),
            Self::Arrows(beads, colour) => route::arrows(canvas, beads, *colour),
            Self::Squares(beads, colour) => route::squares(canvas, beads, *colour),
            Self::Dashes(beads, [long, wide], colour) => {
                for (at, angle) in beads {
                    let ends = [-0.5, 0.5].map(|part| polar(*at, long * part, *angle));
                    canvas.line(ends[0], ends[1], *wide, *colour);
                }
            }
            Self::End(point) => route::point(canvas, view, point, kept),
            Self::Plate(plate, name) => {
                canvas.fill(*plate, PLATE);
                canvas.text(plate.centre(), ROUTE, name);
            }
            Self::Rose(mark) => rose(canvas, view, map, mark),
            Self::Symbol(at, sign) => symbol(canvas, *at, sign),
            Self::Name(at, name) => canvas.rimmed_text(*at, NAME, (NAME_RIM, BLACK), name),
            Self::Callout(callout) => callout.draw(canvas),
        }
    }
}

/// What is seen of these `marks` round the points of the `route`, which has signs of its own, and whose `words` stand in
/// these fields: the lowest first.
pub(super) fn things<'a>(
    canvas: &mut Canvas<'_>,
    (view, map): (&View, &Map),
    marks: &'a Marks,
    (route, words): (&Route, Vec<Rect>),
) -> Vec<Thing<'a>> {
    let mut taken = Taken {
        places: route.points.iter().map(|point| point.at).collect(),
        names: words,
    };
    for mark in map.marked() {
        taken.places.push(mark.at);
        let is_subject = map.subject.mark() == Some(mark);
        let plate = if is_subject {
            subject::plate
        } else {
            pointer::plate
        };
        let plate = view.at(mark.at).map(|at| plate(canvas, at, mark));
        taken.names.extend(plate);
    }
    let mut things: Vec<_> = marks
        .airways()
        .flat_map(|airway| legs(view, airway))
        .collect();
    for airway in marks.airways() {
        things.extend(route_name(canvas, view, airway, &mut taken));
    }
    if marks.has_roses {
        let stations = marks.iter().filter(|mark| mark.sign.kind == PointKind::Vor);
        things.extend(stations.map(Thing::Rose));
    }
    // In the card of the compass there are no intersections, also where an airway has one: requirement MAP-189.
    let ends = marks.airways().flat_map(|airway| airway.ends.iter());
    let ends = ends.filter(|end| map.room != Room::Compass || end.sign.kind != PointKind::Fix);
    let shown: Vec<_> = marks
        .iter()
        .chain(ends)
        .filter(|mark| taken.takes(mark.at))
        .filter_map(|mark| Some((mark, view.at(mark.at)?)))
        .filter(|(_, at)| view.shows(*at, 30.0))
        .collect();
    // The first ones matter most, and lie over the others.
    let symbols = shown.iter().rev();
    things.extend(symbols.map(|(mark, at)| Thing::Symbol(*at, &mark.sign)));
    for (mark, at) in shown {
        if mark.sign.kind != PointKind::Fix || is_close(map.range) {
            things.extend(name(canvas, view, at, mark, &mut taken));
        }
    }
    things
}

/// Draws what stands at a waypoint. One of the crew is larger on a map than beside its name: 02177-03b#tab-5-2.
pub(super) fn symbol(canvas: &mut Canvas<'_>, at: Point, sign: &Sign) {
    if sign.kind == PointKind::User {
        canvas.fill(Rect::centred(at, OWN, OWN), BLACK);
        canvas.fill(Rect::centred(at, OWN - 2.0, OWN - 2.0), ORANGE);
    } else {
        waypoint_sign::draw(canvas, at, sign);
    }
}

fn is_close(range: MapRange) -> bool {
    range.metres() <= NAMED_UP_TO_NM * 1_852.0
}

fn name<'a>(
    canvas: &mut Canvas<'_>,
    view: &View,
    at: Point,
    mark: &'a Mark,
    taken: &mut Taken,
) -> Option<Thing<'a>> {
    let above = if mark.sign.kind == PointKind::Airport {
        ABOVE_AIRPORT
    } else {
        ABOVE
    };
    let middle = pt(at.x, at.y - above);
    let wide = canvas.width(NAME, mark.name.as_str());
    let field = Rect::centred(middle, wide, NAME_HIGH);
    let has_room = wide > 0.0 && view.has_room(field) && taken.has_room(field);
    has_room.then(|| Thing::Name(middle, mark.name.as_str()))
}

fn leg(airway: &Airway) -> Line {
    Line::Straight(airway.ends.each_ref().map(|end| end.at))
}

fn legs<'a>(view: &View, airway: &Airway) -> impl Iterator<Item = Thing<'a>> + use<'a> {
    let colour = if airway.is_high { HIGH } else { LOW };
    let chains = view.chains(&leg(airway)).into_iter();
    chains.map(move |chain| Thing::Leg(chain, LINE, colour))
}

/// The name of an airway in the middle of what is seen of its leg.
fn route_name<'a>(
    canvas: &mut Canvas<'_>,
    view: &View,
    airway: &'a Airway,
    taken: &mut Taken,
) -> Option<Thing<'a>> {
    for chain in view.whole(&leg(airway)) {
        let Some((at, long)) = middle(&chain, view) else {
            continue;
        };
        let wide = canvas.width(ROUTE, airway.route.as_str()) + 2.0 * PLATE_BESIDE;
        let plate = Rect::centred(at, wide, PLATE_HIGH);
        let has_name = long >= LONG && !airway.route.as_str().is_empty();
        if has_name && view.has_room(plate) && taken.has_room(plate) {
            return Some(Thing::Plate(plate, airway.route.as_str()));
        }
    }
    None
}

/// How exactly the seen part of an airway is measured.
const STEP: f32 = 8.0;

/// The middle of the part of `chain` that is seen, and how long that is.
fn middle(chain: &[Point], view: &View) -> Option<(Point, f32)> {
    let seen = view.beads(chain, STEP);
    let (at, _) = *seen.get(seen.len() / 2)?;
    Some((at, seen.len() as f32 * STEP))
}

/// A circle that belongs to the ground, with a line to magnetic north where that is known.
fn rose(canvas: &mut Canvas<'_>, view: &View, map: &Map, mark: &Mark) {
    let place = mark.at.place();
    let over = LatLon::new(place.lat_deg + ROSE_NM / 60.0, place.lon_deg);
    let (Some(at), Some(over)) = (view.at(mark.at), view.of(over)) else {
        return;
    };
    let radius = (over.x - at.x).hypot(over.y - at.y);
    if radius < LEAST_ROSE || !view.window.inset(-radius).contains(at) {
        return;
    }
    view.ring(canvas, at, radius, ROSE);
    let north = view.turned(map.east_deg.unwrap_or(0.0));
    for tick in 0..360 / TICKS_DEG {
        let angle = north + f32::from(tick * TICKS_DEG).to_radians();
        let ends = [radius - TICK, radius].map(|far| polar(at, far, angle));
        view.path(canvas, ends.to_vec(), ROSE);
    }
    if map.east_deg.is_some() {
        let ends = [0.4, 1.0].map(|part| polar(at, radius * part, north));
        view.path(canvas, ends.to_vec(), ROSE);
    }
}

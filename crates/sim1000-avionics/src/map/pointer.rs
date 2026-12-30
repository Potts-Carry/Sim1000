// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The pointer with which the crew moves a map about, points at a place and measures from one place to another:
//! 02177-03b#s5-2-map-panning and 02177-03b#s5-2-measuring-bearing-and-distance.
//!
//! Where it stands is counted in pixels from the middle of the ring, to the right and upwards on the screen. So it stays
//! where the crew has put it, and the map under it does too, until one of them is moved.

use core::time::Duration;

use avionics_base::earth::LatLon;
use avionics_base::navdata::NavDb;
use avionics_base::readings::Degrees;
use avionics_base::time::Time;
use avionics_plan::Here;
use libm::hypot;

use super::marks::{apart, beside};
use super::{Layers, Map, MapChoice, MapRange, Mark, Orientation, Room, ShortName, Spot, Subject};
use crate::dead_reckoning::Placed;
use crate::engine_strip::{Counted, is_dark};
use crate::flight_plan::reckoned::Whereabouts;
use crate::navigation_status::Ahead;
use crate::setup::{North, PositionFormat};
use crate::unit::Act;

/// Without a hand on the joystick it goes away after this time: requirement MAP-102.
const REST: Duration = Duration::from_secs(60);
/// So far it goes at once when the joystick is pushed to a side, in pixels, and so fast after that time while it is held
/// there, in pixels a second. Basis: assumed, requirement MAP-304.
const STEP: f64 = 3.0;
const HELD: Duration = Duration::from_millis(300);
const SPEED: f64 = 150.0;
/// It stays so far within the edges of the map.
const WITHIN: f64 = 4.0;
/// It points at a sign whose middle is no farther away.
const NEAR: f64 = 10.0;

/// To which side the joystick is pushed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Toward {
    /// To the right, or to the left below zero.
    pub right: i8,
    /// Away from the hand, or towards it below zero.
    pub up: i8,
}

/// How large a map is on the screen, in pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Extent {
    /// The radius of its ring.
    pub ring: f64,
    /// How far it reaches from the middle of that to the left and to the right.
    pub across: [f64; 2],
    /// The same down and up.
    pub along: [f64; 2],
}

impl Room {
    /// How large a map with so much room is. None: it is the card of the compass, on which there is no pointer.
    #[must_use]
    pub const fn extent(self) -> Option<Extent> {
        const PAGE: Extent = Extent {
            ring: 174.0,
            across: [435.0, 437.0],
            along: [345.0, 337.0],
        };
        Some(match self {
            Self::Whole => PAGE,
            Self::BesideColumn => Extent {
                across: [294.0, 294.0],
                ..PAGE
            },
            Self::BesidePlan => Extent {
                across: [221.0, 217.0],
                ..PAGE
            },
            Self::Inset => Extent {
                ring: 91.0,
                across: [120.0, 121.0],
                along: [114.25, 113.0],
            },
            Self::InsetAtRight => Extent {
                ring: 91.0,
                across: [153.0, 153.0],
                along: [110.0, 111.0],
            },
            Self::Compass => return None,
        })
    }
}

/// Where the crew has begun to measure.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Start {
    /// At the aircraft, which goes on.
    Aircraft,
    /// At this place.
    Place(LatLon),
}

/// The joystick, while it is held to a side.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Tilt {
    toward: Toward,
    since: Time,
    /// Until then the pointer has followed it.
    followed: Time,
}

/// The pointer of one display.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Pointer {
    room: Room,
    /// The place in the middle of the ring.
    middle: LatLon,
    /// How far the point of it is from there on the screen.
    off: [f64; 2],
    /// The direction at the top, which stays as it was: requirement MAP-304.
    up: (Orientation, f64),
    /// When there was a hand on the joystick last.
    touched: Time,
    tilt: Option<Tilt>,
    measures: Option<Start>,
    /// Cached terrain height under the pointer for its current spot.
    elev: Option<(Spot, Option<f64>)>,
    /// The crew has done nothing else since then.
    is_at_hand: bool,
}

impl Pointer {
    /// In the middle of this `map`. None: the map has no middle, or no pointer.
    fn on(map: &Map, now: Time) -> Option<Self> {
        map.room.extent()?;
        Some(Self {
            room: map.room,
            middle: map.middle()?,
            off: [0.0; 2],
            up: (map.orientation, map.up_deg),
            touched: now,
            tilt: None,
            measures: None,
            elev: None,
            is_at_hand: true,
        })
    }

    /// The place `off` pixels from the middle.
    fn place(&self, range: MapRange, [right, up]: [f64; 2]) -> LatLon {
        let ring = self.room.extent().map_or(1.0, |extent| extent.ring);
        let nm = range.metres() / 1_852.0 / ring;
        let (sin, cos) = libm::sincos(self.up.1.to_radians());
        let east = (right * cos + up * sin) * nm;
        let north = (up * cos - right * sin) * nm;
        beside(self.middle, [east, north])
    }

    /// Moves it by so many pixels. Beyond the edge of the map that moves instead.
    fn go(&mut self, range: MapRange, by: [f64; 2]) {
        let Some(Extent { across, along, .. }) = self.room.extent() else {
            return;
        };
        let mut over = [0.0; 2];
        let sides = [across, along];
        for (((off, by), [less, more]), over) in
            self.off.iter_mut().zip(by).zip(sides).zip(&mut over)
        {
            let to = *off + by;
            *off = to.clamp(WITHIN - less, more - WITHIN);
            *over = to - *off;
        }
        if over != [0.0; 2] {
            self.middle = self.place(range, over);
        }
    }

    /// Puts the middle of the map under it.
    fn centre(&mut self, range: MapRange) {
        self.middle = self.place(range, self.off);
        self.off = [0.0; 2];
    }

    /// Goes on for as long as the joystick is held.
    fn follow(&mut self, now: Time, range: MapRange) {
        let Some(tilt) = &mut self.tilt else {
            return;
        };
        let ran = |until: Time| {
            let held = until.since(tilt.since).unwrap_or_default();
            held.saturating_sub(HELD).as_secs_f64()
        };
        let far = (ran(now) - ran(tilt.followed)) * SPEED;
        let toward = tilt.toward;
        tilt.followed = now;
        self.touched = now;
        self.go(range, toward.far(far));
    }

    /// Whether it has rested for too long. When the clock was set back that begins anew.
    fn is_over(&mut self, now: Time) -> bool {
        match now.since(self.touched) {
            Some(rested) => rested >= REST,
            None => {
                self.touched = now;
                false
            }
        }
    }
}

impl Toward {
    /// So many pixels to this side, slantwise as many.
    fn far(self, pixels: f64) -> [f64; 2] {
        let sides = [self.right, self.up].map(f64::from);
        let long = hypot(sides[0], sides[1]).max(1.0);
        sides.map(|side| side * pixels / long)
    }
}

impl MapChoice {
    /// Whether the crew has the pointer out.
    pub(crate) const fn has_pointer(&self) -> bool {
        self.pointer.is_some()
    }

    /// Whether the keys belong to it: the crew has used it last.
    pub(crate) fn is_pointer_at_hand(&self) -> bool {
        self.pointer.is_some_and(|pointer| pointer.is_at_hand)
    }

    /// Whether the crew measures with it.
    pub(crate) fn measures(&self) -> bool {
        self.pointer
            .is_some_and(|pointer| pointer.measures.is_some())
    }

    /// Does what a hand does with the joystick on this `map`. Pushed once it brings the pointer, and once more it takes it
    /// away.
    pub(crate) fn work_stick(&mut self, act: Act, map: Option<&Map>, now: Time) {
        let range = self.range;
        match (act, &mut self.pointer) {
            (Act::PushStick, Some(_)) => self.pointer = None,
            (Act::PushStick, None) => {
                self.pointer = map.and_then(|map| Pointer::on(map, now));
            }
            (Act::TiltStick(toward), Some(pointer)) => {
                pointer.follow(now, range);
                pointer.go(range, toward.far(STEP));
                pointer.tilt = Some(Tilt {
                    toward,
                    since: now,
                    followed: now,
                });
                (pointer.touched, pointer.is_at_hand) = (now, true);
            }
            (Act::ReleaseStick, Some(pointer)) => {
                pointer.follow(now, range);
                pointer.tilt = None;
            }
            _ => {}
        }
    }

    /// The crew does something else than to point.
    pub(crate) const fn lay_pointer_aside(&mut self) {
        if let Some(pointer) = &mut self.pointer {
            pointer.is_at_hand = false;
        }
    }

    /// The pointer goes, and the map is about what it was about before.
    pub(crate) const fn drop_pointer(&mut self) {
        self.pointer = None;
    }

    /// Begins to measure from the aircraft `at` this place, with that in the middle of the `map`.
    pub(crate) fn begin_to_measure(&mut self, map: Option<&Map>, at: Option<LatLon>, now: Time) {
        let pointer = map.and_then(|map| Pointer::on(map, now)).zip(at);
        self.pointer = pointer.map(|(pointer, at)| Pointer {
            middle: at,
            measures: Some(Start::Aircraft),
            ..pointer
        });
    }

    /// Measures from where the pointer is from now on.
    pub(crate) fn measure_from_here(&mut self, now: Time) {
        let range = self.range;
        if let Some(pointer) = &mut self.pointer {
            pointer.measures = Some(Start::Place(pointer.place(range, pointer.off)));
            pointer.touched = now;
        }
    }

    /// Puts what the pointer points at in the middle, as the range has become another one.
    pub(super) fn centre_pointer(&mut self, before: MapRange) {
        if let Some(pointer) = self.pointer.as_mut().filter(|_| before != self.range) {
            pointer.centre(before);
        }
    }

    /// Goes on with the pointer on a map with this `room`. On another one there is none, and after a time without a hand
    /// on it there is none either.
    pub(crate) fn follow_pointer(&mut self, now: Time, room: Option<Room>) {
        let range = self.range;
        self.pointer = self.pointer.filter(|pointer| Some(pointer.room) == room);
        if let Some(pointer) = &mut self.pointer {
            pointer.follow(now, range);
            if pointer.is_over(now) {
                self.pointer = None;
            }
        }
    }

    /// The same while the page is open that the crew has opened with it.
    pub(crate) fn rest_pointer(&mut self, now: Time) {
        self.follow_pointer(now, self.pointer.map(|pointer| pointer.room));
    }

    /// The same choice on a map without the pointer.
    pub(crate) const fn without_pointer(self) -> Self {
        Self {
            pointer: None,
            ..self
        }
    }

    /// Queries resident terrain height under the pointer when it moved to a new spot.
    pub(crate) fn follow_elev(&mut self, database: &dyn NavDb) {
        let range = self.range;
        let Some(pointer) = &mut self.pointer else {
            return;
        };
        let at = pointer.place(range, pointer.off);
        let spot = Spot::of(at);
        if pointer.elev.is_some_and(|(was, _)| was == spot) {
            return;
        }
        let feet = database.terrain_ft(at).ok().flatten();
        pointer.elev = Some((spot, feet));
    }
}

/// The pointer as a map shows it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pointed {
    /// The place in the middle of the ring of the map.
    pub middle: LatLon,
    /// The place at which it points.
    pub at: LatLon,
    /// How far that is, and in which direction: from the aircraft, or from where the crew measures.
    pub way: Placed<Ahead>,
    /// The north from which that is counted.
    pub north: North,
    /// How a place is written.
    pub format: PositionFormat,
    /// The waypoint at which it points.
    pub under: Option<Mark>,
    /// The crew measures with it.
    pub measures: bool,
    /// The place from which it does, while that is known.
    pub from: Option<LatLon>,
    /// Ground elevation beneath the pointer in feet MSL, when known from terrain data.
    pub elev_ft: Option<f64>,
    /// It is in the dark half of its flashing.
    pub is_dark: bool,
}

impl Pointed {
    /// That of this choice on a map, with the aircraft where `found` has it.
    pub(super) fn of(
        choice: &MapChoice,
        now: Time,
        found: &Placed<Whereabouts>,
        counted: &Counted,
    ) -> Option<Self> {
        let pointer = choice.pointer.as_ref()?;
        let units = counted.setup.units;
        let at = pointer.place(choice.range, pointer.off);
        let (way, from) = match pointer.measures {
            Some(Start::Place(from)) => {
                let east = (units.north.everywhere(counted.plan.variation).0)(from);
                let way = Ahead::straight(at, Here { at: Some(from) }, east.map(Degrees));
                (Placed::Measured(way), Some(from))
            }
            measures => {
                let from = found.either().at.filter(|_| measures.is_some());
                let way = |ground: &Whereabouts| {
                    let ground = ground.seen_from(units.north);
                    Ahead::straight(at, ground.here(), ground.east.valid())
                };
                (found.as_ref().map(way), from)
            }
        };
        Some(Self {
            middle: pointer.middle,
            at,
            way,
            north: units.north,
            format: units.position,
            under: None,
            measures: pointer.measures.is_some(),
            from,
            elev_ft: pointer.elev.and_then(|(_, ft)| ft),
            is_dark: is_dark(now),
        })
    }
}

impl MapChoice {
    /// The direction at the top of the map while the pointer is out.
    pub(super) fn pointed_up(&self) -> Option<(Orientation, f64)> {
        self.pointer.map(|pointer| pointer.up)
    }
}

impl Map {
    /// Looks for the waypoint at which the pointer points: a sign of the map, the end of a leg, or what the map is about.
    pub(crate) fn point_at(&mut self, layers: &Layers, is_flight: bool) {
        let (Some(pointed), Some(extent)) = (self.pointer, self.room.extent()) else {
            return;
        };
        let pixels = extent.ring * 1_852.0 / self.range.metres();
        let far = |mark: &Mark| {
            let [east, north] = apart(pointed.middle, pointed.at, mark.at.place());
            hypot(east, north) * pixels
        };
        let marks = if is_flight {
            &layers.on_flight
        } else {
            &layers.marks
        };
        let route = match self.subject {
            Subject::Preview(_) => &layers.preview.route,
            _ => &layers.route,
        };
        let ends = route.points.iter().filter_map(|point| {
            Some(Mark {
                at: point.at,
                name: ShortName::of(&point.name.ident()?),
                sign: point.sign?,
            })
        });
        let subject = self.subject.mark().copied();
        let all = marks.iter().copied().chain(ends).chain(subject);
        let near = all.map(|mark| (far(&mark), mark));
        let near = near.filter(|(far, _)| *far <= NEAR);
        // The first of those that are equally far away.
        let nearest = near.reduce(|one, other| if other.0 < one.0 { other } else { one });
        if let Some(pointer) = &mut self.pointer {
            pointer.under = nearest.map(|(_, mark)| mark);
        }
    }
}

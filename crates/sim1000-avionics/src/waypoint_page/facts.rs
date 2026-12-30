// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the database has on the waypoint of a page, beyond what the search for it tells.
//!
//! What it does not have stays unknown here, and the page says so.

use core::ops::ControlFlow;

use avionics_base::earth::{LatLon, wrap_360};
use avionics_base::memory::{Ident, Name};
use avionics_base::navdata::{
    Airport, AirportCriteria, AirportFrequency, Found, FrequencyUse, FuelKind, NEAREST_NM, NavDb,
    NavDbError, NavPoint, PointKind, Runway, RunwayLights, RunwaySurface, Site, StationClass,
    TimeZone, Usage, WantedSurface, WrittenOffset,
};
use avionics_base::readings::{Bearing, Readings, UnitKind};
use avionics_base::time::Time;

use crate::flight_plan::Variation;
use crate::navigation_status::Ahead;
use crate::setup::North;
use crate::unit::told;
use crate::waypoint::{Waypoint, may_hide};

/// How many frequencies the page shows at a time. Basis: derived, as many as have room in
/// 02177-03b#fig-5-25 at the pitch of the six that stand there.
pub const LINES: usize = 8;
/// So many kinds of fuel there are.
const FUELS: usize = 3;

/// The name of a service, or of a landing aid with its runway. Basis: assumed; the longest of
/// 02177-03b#tab-5-8 has ten letters.
pub type Service = Name<24>;

/// Who may land at an airport, or that it is for helicopters.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// Everyone.
    Public,
    /// The armed forces.
    Military,
    /// Whom its owner lets.
    Private,
    /// Helicopters.
    Heliport,
}

/// The runway that is chosen.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShownRunway {
    /// Its two ends, that with the lower number first.
    pub ends: [Ident; 2],
    /// Its length and its width in feet.
    pub size_ft: [f64; 2],
    /// What it is made of.
    pub surface: RunwaySurface,
    /// Its lights.
    pub lights: RunwayLights,
    /// Its place among those of the airport, the first being zero, and how many there are.
    pub place: usize,
    /// How many there are.
    pub all: usize,
}

/// A frequency of an airport.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShownFrequency {
    /// What it is for.
    pub service: Service,
    /// The frequency, kilohertz.
    pub khz: u32,
    /// What can be done on it.
    pub usable: FrequencyUse,
    /// The service works for a part of the time.
    pub is_part_time: bool,
    /// There is more to say of it.
    pub has_notes: bool,
}

/// What there is on an airport.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AirportFacts {
    /// Who may land there.
    pub kind: Option<Kind>,
    /// The kinds of fuel that are sold there.
    pub fuels: [Option<FuelKind>; FUELS],
    /// Whether fuel is sold there, also where nobody says of what kind.
    pub has_fuel: Option<bool>,
    /// The time that its clocks show.
    pub time_zone: Option<TimeZone>,
    /// The runway that is chosen.
    pub runway: Option<ShownRunway>,
    /// The frequencies that are shown.
    pub frequencies: [Option<ShownFrequency>; LINES],
    /// How many are above the first of them.
    pub above: usize,
    /// How many there are.
    pub all: usize,
}

impl AirportFacts {
    /// How far the clocks there are from coordinated universal time today. Without the date nobody knows whether
    /// clocks that are put forward in summer are so now.
    pub(crate) fn offset(&self, readings: &Readings<'_>, now: Time) -> Option<WrittenOffset> {
        let zone = self.time_zone?;
        let utc = told(readings.utc, UnitKind::SatelliteReceiver, 1, now);
        let is_the_same = !zone.daylight;
        let at = utc.unix_s().or(is_the_same.then_some(0.0))?;
        Some(zone.written(at))
    }
}

/// A waypoint beside the one of the page, and the way between them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Beside {
    /// The other one.
    pub waypoint: Waypoint,
    /// How far it is, and in which direction: that in which the page counts it.
    pub way: Ahead,
}

/// What a page has below its first box.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Facts {
    /// Of an airport.
    Airport(AirportFacts),
    /// Of an intersection: the nearest VOR, with the radial of that on which the intersection lies.
    Intersection(Option<Beside>),
    /// Of a beacon or a VOR.
    Navaid {
        /// Its class.
        class: Option<StationClass>,
        /// How far magnetic north lies to the east of true north there, in degrees.
        variation_deg: Option<f64>,
        /// The nearest airport, with the bearing to it.
        airport: Option<Beside>,
    },
    /// Of a visual reporting point there is nothing more.
    VisualPoint,
}

/// Which parts of what is on an airport the page shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Part {
    pub(crate) runway: usize,
    /// The first line of the frequencies.
    pub(crate) above: usize,
    /// How many lines are in sight, at most [`LINES`].
    pub(crate) lines: usize,
}

impl Part {
    /// What is in sight first.
    pub(crate) const FIRST: Self = Self {
        runway: 0,
        above: 0,
        lines: LINES,
    };
}

impl Default for Part {
    fn default() -> Self {
        Self::FIRST
    }
}

/// The database cannot be read there, and may have what was looked for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Unread;

/// What the `database` has on `waypoint`, of an airport this `part`. None: it is of a kind that has no page
/// here, or it is an airport that is not in the database.
pub(crate) fn facts(
    waypoint: &Waypoint,
    part: Part,
    database: &dyn NavDb,
    (variation, north): (Variation, North),
) -> Result<Option<Facts>, Unread> {
    let point = waypoint.point();
    Ok(Some(match waypoint.kind {
        PointKind::Airport => {
            let facts = airport_facts(&waypoint.ident, part, database)?;
            return Ok(facts.map(Facts::Airport));
        }
        PointKind::Fix => Facts::Intersection(reference(waypoint.at, database, variation)?),
        PointKind::Vor | PointKind::Ndb => {
            let mut class = None;
            let _is_known = database.station(&point, &mut |station| class = station.class);
            Facts::Navaid {
                class,
                variation_deg: (variation.0)(waypoint.at),
                airport: nearest_airport(waypoint.at, database)?.map(|airport| Beside {
                    way: way([waypoint.at, airport.at], north.everywhere(variation)),
                    waypoint: Waypoint::of_the_database(&airport, database),
                }),
            }
        }
        PointKind::VisualPoint => Facts::VisualPoint,
        PointKind::User
        | PointKind::Runway
        | PointKind::City
        | PointKind::Centre
        | PointKind::FlightService => return Ok(None),
    }))
}

/// What it has on the airport `ident`. None: that is not in it.
pub(crate) fn airport_facts(
    ident: &str,
    part: Part,
    database: &dyn NavDb,
) -> Result<Option<AirportFacts>, Unread> {
    let mut facts = None;
    let searched = database.airport(ident, &mut |airport| {
        facts = Some(of_airport(airport, part));
    });
    if searched.is_err_and(may_hide) {
        return Err(Unread);
    }
    Ok(facts)
}

/// The way from one place to another, from the north that lies so far off at the first.
fn way([from, to]: [LatLon; 2], variation: Variation) -> Ahead {
    let east = (variation.0)(from);
    Ahead {
        distance_nm: Some(from.distance_nm(to)),
        bearing: east.map(|east| Bearing(wrap_360(from.course_deg(to) - east))),
    }
}

/// The VOR that is nearest to a place, with the radial of that on which the place lies.
pub(crate) fn reference(
    at: LatLon,
    database: &dyn NavDb,
    variation: Variation,
) -> Result<Option<Beside>, Unread> {
    let nearest = nearest_range(at, database)?;
    Ok(nearest.map(|vor| Beside {
        way: way([vor.at, at], variation),
        waypoint: Waypoint::of_the_database(&vor, database),
    }))
}

/// The nearest VOR. One that is farther than what the lists of the nearest waypoints have is none, which is
/// assumed.
fn nearest_range(near: LatLon, database: &dyn NavDb) -> Result<Option<NavPoint>, Unread> {
    let mut nearest = None;
    let searched = database.nearest(PointKind::Vor, near, 1, &mut |vor| {
        nearest = Some(vor.clone());
        ControlFlow::Break(())
    });
    let nearest = surely(nearest, searched)?;
    Ok(nearest.filter(|vor| vor.at.distance_nm(near) <= NEAREST_NM))
}

/// The nearest one, unless one that is nearer could not be read.
fn surely(
    nearest: Option<NavPoint>,
    searched: Result<Found, NavDbError>,
) -> Result<Option<NavPoint>, Unread> {
    match searched {
        Ok(found) if found.left_out > 0 => Err(Unread),
        Err(why) if may_hide(why) => Err(Unread),
        Ok(_) | Err(_) => Ok(nearest),
    }
}

/// The nearest airport on which an aeroplane can land. Basis: assumed that a heliport does not count, and a
/// private airport does.
pub(crate) fn nearest_airport(
    near: LatLon,
    database: &dyn NavDb,
) -> Result<Option<NavPoint>, Unread> {
    let any = AirportCriteria {
        surface: WantedSurface::Any,
        runway_ft: 0.0,
        private: true,
        heliports: false,
    };
    let mut nearest = None;
    let searched = database.nearest_airports(near, &any, 1, &mut |airport| {
        nearest = Some(airport.point.clone());
        ControlFlow::Break(())
    });
    surely(nearest, searched)
}

fn of_airport(airport: &Airport<'_>, part: Part) -> AirportFacts {
    let kind = match (airport.site, airport.usage) {
        (Site::Heliport, _) => Some(Kind::Heliport),
        (_, Usage::Public) => Some(Kind::Public),
        (_, Usage::Private) => Some(Kind::Private),
        (_, Usage::Military) => Some(Kind::Military),
        (_, Usage::Unknown) => None,
    };
    let mut fuels = [None; FUELS];
    for (to, fuel) in fuels.iter_mut().zip(airport.fuels) {
        *to = Some(*fuel);
    }
    let all = airport.frequencies.len();
    let above = part.above.min(all.saturating_sub(part.lines));
    let mut frequencies = [None; LINES];
    let listed = airport.frequencies.iter().skip(above);
    for (to, frequency) in frequencies.iter_mut().zip(listed) {
        *to = Some(shown_frequency(frequency));
    }
    let last = airport.runways.len().saturating_sub(1);
    let place = part.runway.min(last);
    let runway = airport.runways.get(place);
    AirportFacts {
        kind,
        fuels,
        has_fuel: airport.fuel.or((!airport.fuels.is_empty()).then_some(true)),
        time_zone: airport.time_zone,
        runway: runway.map(|runway| shown_runway(runway, place, airport.runways.len())),
        frequencies,
        above,
        all,
    }
}

/// The frequency as a page shows it.
pub(crate) fn shown_frequency(frequency: &AirportFrequency<'_>) -> ShownFrequency {
    ShownFrequency {
        // A name without room loses its end, and the frequency stays.
        service: service_name(frequency.service),
        khz: frequency.khz,
        usable: frequency.usable,
        is_part_time: frequency.part_time,
        has_notes: !frequency.notes.is_empty(),
    }
}

/// As much of `words` as there is room for.
pub(crate) fn as_much_of<const ROOM: usize>(words: &str) -> Name<ROOM> {
    let mut ends = words
        .char_indices()
        .rev()
        .map(|(at, letter)| at.saturating_add(letter.len_utf8()));
    let longest = ends.find_map(|end| Name::new(words.get(..end)?).ok());
    longest.unwrap_or_default()
}

/// The same for whom a frequency reaches.
pub(crate) fn service_name(words: &str) -> Service {
    as_much_of(words)
}

fn shown_runway(runway: &Runway<'_>, place: usize, all: usize) -> ShownRunway {
    let mut ends = runway
        .ends
        .each_ref()
        .map(|end| Ident::new(end.ident).unwrap_or_default());
    ends.sort_unstable_by(|one, other| one.as_str().cmp(other.as_str()));
    ShownRunway {
        ends,
        size_ft: [runway.length_ft, runway.width_ft],
        surface: runway.surface,
        lights: runway.lights,
        place,
        all,
    }
}

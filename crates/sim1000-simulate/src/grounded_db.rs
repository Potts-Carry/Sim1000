// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Adapts [`sim_avionics_bay::Ground`] into [`NavDb::terrain_ft`] beside a backing database.

use core::ops::ControlFlow;

use avionics_base::earth::LatLon;
use avionics_base::navdata::{
    Airport, AirportCriteria, AirportFrequency, AirportMark, Airspace, AirspaceId, AirwayLeg,
    AirwayLevel, Database, DirectoryEntry, Edition, FinalStation, Found, NavDb, NavDbError,
    NavPoint, NavaidMark, Obstacle, PathPoint, PointKind, ProcedureHead, ProcedureLeg,
    StationFacts, Surface, SurfacePart, TerminalChart,
};
use sim_avionics_bay::Ground;
use sim_geo::Geodetic;

/// Exact international foot conversion (`1 ft = 0.3048 m`).
pub(crate) const FEET_PER_METRE: f64 = 1.0 / 0.3048;

/// Combines a backing [`NavDb`] with the simulator's live [`Ground`] elevation callback.
pub(crate) struct GroundedDb<'a> {
    inner: &'a dyn NavDb,
    ground: Option<&'a Ground>,
}

impl<'a> GroundedDb<'a> {
    /// Wraps `inner` with an optional live terrain height lookup.
    pub(crate) const fn new(inner: &'a dyn NavDb, ground: Option<&'a Ground>) -> Self {
        Self { inner, ground }
    }
}

impl NavDb for GroundedDb<'_> {
    fn has(&self, database: Database) -> bool {
        if database == Database::Terrain {
            self.ground.is_some() || self.inner.has(database)
        } else {
            self.inner.has(database)
        }
    }

    fn editions(
        &self,
        each: &mut dyn FnMut(&Edition<'_>) -> ControlFlow<()>,
    ) -> Result<Found, NavDbError> {
        self.inner.editions(each)
    }

    fn airport(&self, ident: &str, take: &mut dyn FnMut(&Airport<'_>)) -> Result<bool, NavDbError> {
        self.inner.airport(ident, take)
    }

    fn surface(&self, ident: &str) -> Result<Option<Surface>, NavDbError> {
        self.inner.surface(ident)
    }

    fn named(
        &self,
        ident: &str,
        near: LatLon,
        most: usize,
        each: &mut dyn FnMut(&NavPoint) -> ControlFlow<()>,
    ) -> Result<Found, NavDbError> {
        self.inner.named(ident, near, most, each)
    }

    fn starting_with(
        &self,
        prefix: &str,
        near: LatLon,
        most: usize,
        each: &mut dyn FnMut(&NavPoint) -> ControlFlow<()>,
    ) -> Result<Found, NavDbError> {
        self.inner.starting_with(prefix, near, most, each)
    }

    fn searching(
        &self,
        text: &str,
        city: bool,
        near: LatLon,
        most: usize,
        each: &mut dyn FnMut(&NavPoint) -> ControlFlow<()>,
    ) -> Result<Found, NavDbError> {
        self.inner.searching(text, city, near, most, each)
    }

    fn nearest(
        &self,
        kind: PointKind,
        near: LatLon,
        most: usize,
        each: &mut dyn FnMut(&NavPoint) -> ControlFlow<()>,
    ) -> Result<Found, NavDbError> {
        self.inner.nearest(kind, near, most, each)
    }

    fn airports_within(
        &self,
        near: LatLon,
        radius_nm: f64,
        most: usize,
        each: &mut dyn FnMut(&NavPoint) -> ControlFlow<()>,
    ) -> Result<Found, NavDbError> {
        self.inner.airports_within(near, radius_nm, most, each)
    }

    fn landings_within(
        &self,
        near: LatLon,
        radius_nm: f64,
        most: usize,
        each: &mut dyn FnMut(&NavPoint) -> ControlFlow<()>,
    ) -> Result<Found, NavDbError> {
        self.inner.landings_within(near, radius_nm, most, each)
    }

    fn nearest_airports(
        &self,
        near: LatLon,
        criteria: &AirportCriteria,
        most: usize,
        each: &mut dyn FnMut(&Airport<'_>) -> ControlFlow<()>,
    ) -> Result<Found, NavDbError> {
        self.inner.nearest_airports(near, criteria, most, each)
    }

    fn within(
        &self,
        corners: [LatLon; 2],
        kinds: &[PointKind],
        most: usize,
        each: &mut dyn FnMut(&NavPoint) -> ControlFlow<()>,
    ) -> Result<Found, NavDbError> {
        self.inner.within(corners, kinds, most, each)
    }

    fn airport_marks(
        &self,
        corners: [LatLon; 2],
        most: usize,
        each: &mut dyn FnMut(&AirportMark) -> ControlFlow<()>,
    ) -> Result<Found, NavDbError> {
        self.inner.airport_marks(corners, most, each)
    }

    fn navaid_marks(
        &self,
        corners: [LatLon; 2],
        most: usize,
        each: &mut dyn FnMut(&NavaidMark) -> ControlFlow<()>,
    ) -> Result<Found, NavDbError> {
        self.inner.navaid_marks(corners, most, each)
    }

    fn station(
        &self,
        point: &NavPoint,
        take: &mut dyn FnMut(&StationFacts<'_>),
    ) -> Result<bool, NavDbError> {
        self.inner.station(point, take)
    }

    fn localizer(&self, ident: &str, near: LatLon) -> Result<Option<LatLon>, NavDbError> {
        self.inner.localizer(ident, near)
    }

    fn has_directory(&self) -> bool {
        self.inner.has_directory()
    }

    fn directory(
        &self,
        ident: &str,
        take: &mut dyn FnMut(&DirectoryEntry<'_>),
    ) -> Result<bool, NavDbError> {
        self.inner.directory(ident, take)
    }

    fn terminal_charts(
        &self,
        ident: &str,
        most: usize,
        each: &mut dyn FnMut(&TerminalChart<'_>) -> ControlFlow<()>,
    ) -> Result<Found, NavDbError> {
        self.inner.terminal_charts(ident, most, each)
    }

    fn airport_surface(
        &self,
        corners: [LatLon; 2],
        most: usize,
        each: &mut dyn FnMut(&SurfacePart<'_>) -> ControlFlow<()>,
    ) -> Result<Found, NavDbError> {
        self.inner.airport_surface(corners, most, each)
    }

    fn procedures(
        &self,
        ident: &str,
        most: usize,
        each: &mut dyn FnMut(&ProcedureHead<'_>) -> ControlFlow<()>,
    ) -> Result<Found, NavDbError> {
        self.inner.procedures(ident, most, each)
    }

    fn procedure(
        &self,
        ident: &str,
        key: &str,
        transition: Option<&str>,
        each: &mut dyn FnMut(&ProcedureLeg),
    ) -> Result<bool, NavDbError> {
        self.inner.procedure(ident, key, transition, each)
    }

    fn path_point(&self, ident: &str, key: &str) -> Result<Option<PathPoint>, NavDbError> {
        self.inner.path_point(ident, key)
    }

    fn final_station(&self, ident: &str, key: &str) -> Result<Option<FinalStation>, NavDbError> {
        self.inner.final_station(ident, key)
    }

    fn airway_through(
        &self,
        route: &str,
        through: &str,
        each: &mut dyn FnMut(&NavPoint),
    ) -> Result<bool, NavDbError> {
        self.inner.airway_through(route, through, each)
    }

    fn airway(
        &self,
        route: &str,
        from: &str,
        to: &str,
        each: &mut dyn FnMut(&NavPoint),
    ) -> Result<bool, NavDbError> {
        self.inner.airway(route, from, to, each)
    }

    fn airway_legs(
        &self,
        near: LatLon,
        radius_nm: f64,
        level: AirwayLevel,
        most: usize,
        each: &mut dyn FnMut(&AirwayLeg<'_>) -> ControlFlow<()>,
    ) -> Result<Found, NavDbError> {
        self.inner.airway_legs(near, radius_nm, level, most, each)
    }

    fn airspaces(
        &self,
        near: LatLon,
        radius_nm: f64,
        most: usize,
        each: &mut dyn FnMut(&Airspace<'_>) -> ControlFlow<()>,
    ) -> Result<Found, NavDbError> {
        self.inner.airspaces(near, radius_nm, most, each)
    }

    fn airspace_ahead_nm(
        &self,
        id: AirspaceId,
        from: LatLon,
        course_deg: f64,
        most_nm: f64,
    ) -> Result<Option<f64>, NavDbError> {
        self.inner.airspace_ahead_nm(id, from, course_deg, most_nm)
    }

    fn airspace_outline(
        &self,
        id: AirspaceId,
        coarse_nm: f64,
        each: &mut dyn FnMut(&[LatLon]) -> ControlFlow<()>,
    ) -> Result<(), NavDbError> {
        self.inner.airspace_outline(id, coarse_nm, each)
    }

    fn airspace_frequencies(
        &self,
        id: AirspaceId,
        most: usize,
        each: &mut dyn FnMut(&AirportFrequency<'_>) -> ControlFlow<()>,
    ) -> Result<Found, NavDbError> {
        self.inner.airspace_frequencies(id, most, each)
    }

    fn obstacles(
        &self,
        near: LatLon,
        radius_nm: f64,
        most: usize,
        each: &mut dyn FnMut(&Obstacle) -> ControlFlow<()>,
    ) -> Result<Found, NavDbError> {
        self.inner.obstacles(near, radius_nm, most, each)
    }

    fn terrain_ft(&self, at: LatLon) -> Result<Option<f64>, NavDbError> {
        if let Some(ground) = self.ground {
            let place = Geodetic::from_degrees(at.lat_deg, at.lon_deg, 0.0);
            if let Some(height_m) = ground.height_msl_m(&place)
                && height_m.is_finite()
            {
                return Ok(Some(height_m * FEET_PER_METRE));
            }
        }
        self.inner.terrain_ft(at)
    }

    fn grid_altitude_ft(&self, corner: [i16; 2]) -> Result<Option<f64>, NavDbError> {
        self.inner.grid_altitude_ft(corner)
    }
}

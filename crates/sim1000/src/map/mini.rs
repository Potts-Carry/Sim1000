// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Embedded mini-maps inside the Direct-To, Waypoint Information, and Trip Planning boxes.

use avionics_base::earth::LatLon;
use sim_glass::{Canvas, FaceId, MapProjection, Point, Rect, Rgba8, Text, pt};
use sim1000_avionics::map::{Layers, Line, Spot, is_on_maps};
use sim1000_avionics::trip_page::{End, TripPage};
use sim1000_avionics::waypoint::Waypoint;

use super::airspaces;
use super::marks::symbol;
use super::view::View;
use crate::colours::{BLACK, CYAN, MAGENTA, WHITE};

const GROUND: Rgba8 = Rgba8::rgb(10, 14, 18);
const RING: Rgba8 = Rgba8::rgb(150, 154, 158);
const LABEL_BG: Rgba8 = Rgba8::rgb(20, 26, 30);
const BADGE: Text = Text::new(FaceId::Bold, 9.5, CYAN);
const IDENT: Text = Text::new(FaceId::Bold, 10.0, WHITE);
const DEFAULT_RANGE_NM: f64 = 10.0;
const PLATE_PAD: f32 = 3.0;
const PLATE_H: f32 = 15.0;
const INSET: f32 = 1.5;
const TOP_CLEAR: f32 = 8.0;

/// Renders a mini-map centered on `waypoint` inside `rect`, optionally showing a direct line from `ownship`.
pub(crate) fn draw_waypoint(
    canvas: &mut Canvas<'_>,
    rect: Rect,
    waypoint: Option<&Waypoint>,
    ownship: Option<LatLon>,
    layers: &Layers,
) {
    let field = Rect::new(
        rect.x + INSET,
        rect.y + TOP_CLEAR,
        rect.w - 2.0 * INSET,
        rect.h - TOP_CLEAR - INSET,
    );
    canvas.clipped(field, |canvas| {
        canvas.fill(field, GROUND);
        let Some(waypoint) = waypoint.filter(|w| is_on_maps(w.at)) else {
            return;
        };
        let range_m = DEFAULT_RANGE_NM * 1_852.0;
        let view = view_for(field, waypoint.at, range_m);
        let (centre, radius) = (field.centre(), ring_radius(field));
        canvas.ring(centre, radius, 1.0, RING);
        airspaces::draw_mini(canvas, &view, &layers.airspaces);
        draw_marks(canvas, &view, layers);
        if let Some(from) = ownship.filter(|at| is_on_maps(*at)) {
            let line = Line::Straight([Spot::of(from), Spot::of(waypoint.at)]);
            for chain in view.chains(&line) {
                canvas.path(&chain, 2.0, MAGENTA);
            }
            if let Some(at) = view.of(from) {
                canvas.disc(at, 3.0, WHITE);
            }
        }
        draw_waypoint_pin(canvas, centre, waypoint);
        draw_range_badge(canvas, field, &format!("{DEFAULT_RANGE_NM:.0}NM"));
    });
}

/// Renders the Trip Planning mini-map showing the trip leg line, endpoints, and resident layers.
pub(crate) fn draw_trip(canvas: &mut Canvas<'_>, rect: Rect, page: &TripPage, layers: &Layers) {
    let field = rect.inset(INSET);
    canvas.clipped(field, |canvas| {
        canvas.fill(field, GROUND);
        let [from, to] = page.ends_at;
        let (from, to) = (
            from.filter(|at| is_on_maps(*at)),
            to.filter(|at| is_on_maps(*at)),
        );
        let (centre_ll, range_m, label) = match (from, to) {
            (Some(a), Some(b)) => {
                let dist = a.distance_nm(b);
                let mid = midpoint(a, b);
                let nm = (dist * 0.75).max(5.0);
                (mid, nm * 1_852.0, format!("{nm:.0}NM"))
            }
            (Some(a), None) | (None, Some(a)) => (
                a,
                DEFAULT_RANGE_NM * 1_852.0,
                format!("{DEFAULT_RANGE_NM:.0}NM"),
            ),
            (None, None) => return,
        };
        let view = view_for(field, centre_ll, range_m);
        canvas.ring(field.centre(), ring_radius(field), 1.0, RING);
        airspaces::draw_mini(canvas, &view, &layers.airspaces);
        draw_marks(canvas, &view, layers);
        if let (Some(a), Some(b)) = (from, to) {
            let line = Line::Straight([Spot::of(a), Spot::of(b)]);
            for chain in view.chains(&line) {
                canvas.path(&chain, 2.5, MAGENTA);
            }
        }
        for (coord, end) in [(from, &page.ends[0]), (to, &page.ends[1])] {
            if let Some(at) = coord.and_then(|c| view.of(c)) {
                draw_trip_end(canvas, at, end);
            }
        }
        draw_range_badge(canvas, field, &label);
    });
}

fn view_for(field: Rect, centre: LatLon, range_m: f64) -> View {
    let radius = ring_radius(field);
    let zoom = MapProjection::zoom_for(centre.lat_deg, range_m, f64::from(radius));
    let projection = MapProjection {
        lat_deg: centre.lat_deg,
        lon_deg: centre.lon_deg,
        zoom,
        up_true_deg: 0.0,
        rect: field,
    };
    View {
        projection,
        window: field,
        disc: None,
    }
}

fn ring_radius(field: Rect) -> f32 {
    (field.w.min(field.h) * 0.4).max(16.0)
}

fn midpoint(a: LatLon, b: LatLon) -> LatLon {
    let dist = a.distance_nm(b);
    if dist < 1e-4 {
        return a;
    }
    a.moved(a.course_deg(b), dist * 0.5)
}

fn draw_marks(canvas: &mut Canvas<'_>, view: &View, layers: &Layers) {
    for mark in layers.marks.iter() {
        if let Some(at) = view.at(mark.at).filter(|at| view.shows(*at, 12.0)) {
            symbol(canvas, at, &mark.sign);
        }
    }
}

fn draw_waypoint_pin(canvas: &mut Canvas<'_>, at: Point, waypoint: &Waypoint) {
    let sign = waypoint.sign();
    canvas.disc(at, 11.0, LABEL_BG);
    canvas.ring(at, 11.0, 1.5, WHITE);
    symbol(canvas, at, &sign);
    draw_plate(canvas, pt(at.x, at.y - 19.0), &waypoint.ident);
}

fn draw_trip_end(canvas: &mut Canvas<'_>, at: Point, end: &End) {
    canvas.disc(at, 5.0, BLACK);
    canvas.disc(at, 3.5, WHITE);
    let text = match end {
        End::Unknown => return,
        End::Here => "P.POS",
        End::Waypoint(ident) => ident.as_str(),
    };
    if !text.is_empty() {
        draw_plate(canvas, pt(at.x, at.y - 13.0), text);
    }
}

fn draw_plate(canvas: &mut Canvas<'_>, middle: Point, label: &str) {
    let wide = canvas.width(IDENT, label) + 2.0 * PLATE_PAD;
    let plate = Rect::centred(middle, wide, PLATE_H);
    canvas.fill(plate, LABEL_BG);
    canvas.frame(plate, 1.0, WHITE);
    canvas.text(middle, IDENT, label);
}

fn draw_range_badge(canvas: &mut Canvas<'_>, field: Rect, label: &str) {
    let wide = canvas.width(BADGE, label) + 2.0 * PLATE_PAD;
    let box_rect = Rect::new(field.x + 4.0, field.y + 4.0, wide, 15.0);
    canvas.rounded(box_rect, 3.0, Some(LABEL_BG), Some((1.0, WHITE)));
    canvas.text(box_rect.centre(), BADGE, label);
}

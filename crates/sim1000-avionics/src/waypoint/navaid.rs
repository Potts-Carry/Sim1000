// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What a navaid of the database sends.

use core::ops::ControlFlow;

use avionics_base::earth::LatLon;
use avionics_base::navdata::{NavDb, NavPoint, NavaidKind};

/// The half of a square around a navaid in which its sign is looked for, in degrees.
const BESIDE_DEG: f64 = 0.001;

/// What the map marks at `point`. None: the database has no navaid there.
pub(super) fn sent_by(point: &NavPoint, database: &dyn NavDb) -> Option<NavaidKind> {
    let LatLon { lat_deg, lon_deg } = point.at;
    let corner = |by: f64| LatLon::new(lat_deg + by, lon_deg + by);
    let mut sends = None;
    let corners = [corner(-BESIDE_DEG), corner(BESIDE_DEG)];
    let _searched = database.navaid_marks(corners, usize::MAX, &mut |mark| {
        if mark.point.ident == point.ident && mark.point.kind == point.kind {
            sends = Some(mark.kind);
            return ControlFlow::Break(());
        }
        ControlFlow::Continue(())
    });
    sends
}

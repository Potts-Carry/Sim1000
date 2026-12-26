// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Flat faces, and how the model writes them down.

/// A point or a direction: x to the right, y forward, z up.
type Point = [f64; 3];

/// Faces with four corners each, cut into triangles.
#[derive(Debug, Default)]
pub(super) struct Mesh {
    /// The corners of the faces, four for each.
    pub(super) points: Vec<Point>,
    /// The direction in which the face of each corner looks.
    pub(super) normals: Vec<Point>,
    /// The triangles, by the numbers of their corners.
    pub(super) triangles: Vec<[usize; 3]>,
}

/// An upright edge of a slab.
#[derive(Debug, Clone, Copy)]
pub(super) struct Edge {
    /// Where it stands.
    pub(super) x: f64,
    /// Its lower end.
    pub(super) bottom: f64,
    /// Its upper end.
    pub(super) top: f64,
}

/// The direction in which a face looks whose corners run counter-clockwise from `a` over `b` to `c`.
fn normal(a: Point, b: Point, c: Point) -> Point {
    let less = |[x, y, z]: Point, [u, v, w]: Point| [x - u, y - v, z - w];
    let ([x, y, z], [u, v, w]) = (less(b, a), less(c, b));
    let across = [y * w - z * v, z * u - x * w, x * v - y * u];
    let length = across.iter().map(|part| part * part).sum::<f64>().sqrt();
    across.map(|part| part / length)
}

impl Mesh {
    /// Adds a face. Seen from the side to which it looks, its corners run counter-clockwise.
    pub(super) fn quad(&mut self, corners: [Point; 4]) {
        let [a, b, c, _] = corners;
        let first = self.points.len();
        self.points.extend(corners);
        self.normals.extend([normal(a, b, c); 4]);
        self.triangles
            .extend([[0, 1, 2], [0, 2, 3]].map(|corners| corners.map(|at| first + at)));
    }

    /// Adds a slab between two upright edges, the left one first, from `front` to `back`.
    pub(super) fn slab(&mut self, [left, right]: [Edge; 2], [front, back]: [f64; 2]) {
        let ends = |edge: Edge, y| ([edge.x, y, edge.bottom], [edge.x, y, edge.top]);
        let (a, d) = ends(left, front);
        let (b, c) = ends(right, front);
        let (e, h) = ends(left, back);
        let (f, g) = ends(right, back);
        // Front, back, above, below, left, right.
        for corners in [
            [a, b, c, d],
            [f, e, h, g],
            [d, c, g, h],
            [a, e, f, b],
            [e, a, d, h],
            [b, f, g, c],
        ] {
            self.quad(corners);
        }
    }

    /// The faces as attributes of a mesh of the model.
    pub(super) fn text(&self) -> String {
        let points = joined(&self.points, |[x, y, z]| {
            format!("({x:.4}, {y:.4}, {z:.4})")
        });
        let normals = joined(&self.normals, |[x, y, z]| {
            format!("({x:.3}, {y:.3}, {z:.3})")
        });
        let counts = joined(&self.triangles, |_| "3".to_owned());
        let indices = joined(&self.triangles, |[a, b, c]| format!("{a}, {b}, {c}"));
        format!(
            r#"    uniform bool doubleSided = 1
    uniform token subdivisionScheme = "none"
    int[] faceVertexCounts = [{counts}]
    int[] faceVertexIndices = [{indices}]
    point3f[] points = [{points}]
    normal3f[] normals = [{normals}] (
        interpolation = "vertex"
    )
"#
        )
    }
}

/// The items, each put into words by `text`, with commas between them.
fn joined<T: Copy>(items: &[T], text: impl Fn(T) -> String) -> String {
    let items: Vec<String> = items.iter().map(|item| text(*item)).collect();
    items.join(", ")
}

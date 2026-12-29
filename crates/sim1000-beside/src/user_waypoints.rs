// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The file with the waypoints that the crew has made.
//!
//! Each has a line: its name, its latitude and its longitude in degrees, north and east above zero, the reference by
//! which the crew has told that, if there is one, and what is written about it. A person can add one. The temporary
//! waypoints are not in it, since they go with the power. Without a file all of them do.

use std::fmt::Write as _;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

use avionics_base::earth::LatLon;
use avionics_base::memory::Ident;
use sim1000_avionics::user_points::{Comment, LETTERS, UserPoint, UserPoints};
use tracing::warn;

use crate::whole_file::replace_blocking;

mod reference;

/// The file cannot be used. It is left as it is, since it may be another one than was meant.
#[derive(Debug, thiserror::Error)]
pub enum UserWaypointsError {
    /// It cannot be read.
    #[error("{0} cannot be read")]
    Read(PathBuf, #[source] io::Error),
    /// A line is no waypoint, or it has the name of another.
    #[error(
        "line {1} of {0} is not another waypoint: a name, a latitude, a longitude and a comment"
    )]
    Line(PathBuf, usize),
}

/// The waypoints, and the file that keeps them if there is one.
#[derive(Debug)]
pub struct UserWaypoints {
    file: Option<PathBuf>,
    /// Those that were seen last.
    seen: Box<UserPoints>,
    /// The lines that the file holds, or that say the same.
    text: String,
}

impl UserWaypoints {
    /// Reads `file`. Without one, or when it is not there yet, there are no waypoints.
    pub fn read_blocking(file: Option<&Path>) -> Result<Self, UserWaypointsError> {
        let seen = file.map_or_else(|| Ok(Box::default()), read_blocking)?;
        Ok(Self {
            file: file.map(Path::to_path_buf),
            text: written(&seen),
            seen,
        })
    }

    /// Those that were seen last.
    pub const fn kept(&self) -> &UserPoints {
        &self.seen
    }

    /// Keeps `points` if they have changed.
    pub fn go_on_blocking(&mut self, points: &UserPoints) {
        if *self.seen != *points {
            (*self.seen).clone_from(points);
            self.keep_blocking();
        }
    }

    /// Keeps those that were seen last, unless the file holds them. A disk that is full does not end a
    /// flight: it is tried again with the next change and at the end.
    pub fn keep_blocking(&mut self) {
        let Some(file) = &self.file else {
            return;
        };
        let text = written(&self.seen);
        if text == self.text {
            return;
        }
        match replace_blocking(file, &text) {
            Ok(()) => self.text = text,
            Err(error) => {
                warn!(file = %file.display(), %error, "the waypoints of the crew are not kept");
            }
        }
    }
}

/// A line for each that is not temporary.
fn written(points: &UserPoints) -> String {
    let mut text = String::new();
    for point in points.all().iter().filter(|point| !point.is_temporary) {
        let LatLon { lat_deg, lon_deg } = point.at;
        let from = reference::written(&point.reference);
        let line = format!(
            "{} {lat_deg} {lon_deg} {from}{}",
            point.ident, point.comment
        );
        // A text takes every line.
        writeln!(text, "{}", line.trim_end()).ok();
    }
    text
}

/// The waypoint of a line.
fn read(line: &str) -> Option<UserPoint> {
    let mut parts = line.trim().splitn(4, ' ');
    let name = parts.next()?;
    let is_letter = |letter: u8| letter.is_ascii_uppercase() || letter.is_ascii_digit();
    if name.len() > LETTERS || !name.bytes().all(is_letter) {
        return None;
    }
    let mut degrees = || parts.next()?.parse().ok();
    let at = LatLon::new(degrees()?, degrees()?);
    let (reference, comment) = reference::read(parts.next().unwrap_or_default());
    Some(UserPoint {
        ident: Ident::new(name).ok()?,
        at,
        reference,
        comment: Comment::new(comment).ok()?,
        is_temporary: false,
    })
}

fn read_blocking(file: &Path) -> Result<Box<UserPoints>, UserWaypointsError> {
    let mut points = Box::<UserPoints>::default();
    let text = match std::fs::read_to_string(file) {
        Ok(text) => text,
        Err(error) if error.kind() == ErrorKind::NotFound => String::new(),
        Err(error) => return Err(UserWaypointsError::Read(file.to_path_buf(), error)),
    };
    for (number, line) in (1..).zip(text.lines()) {
        if !read(line).is_some_and(|point| points.add(point)) {
            return Err(UserWaypointsError::Line(file.to_path_buf(), number));
        }
    }
    Ok(points)
}

#[cfg(test)]
mod tests;

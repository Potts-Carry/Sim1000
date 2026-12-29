// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The reference of a waypoint in its line of the file, in brackets before what is written about it.
//!
//! `[RAD/DIS TOP VOR 39.137 -95.549 220.3 114.8]` has the name, the kind and the place of the other waypoint, the
//! radial and the distance. `[RAD/RAD …]` has two waypoints with a radial each, and `[RAD/DIS]` none that was known.
//! Without brackets the waypoint was entered by its latitude and longitude.

use std::str::SplitAsciiWhitespace;

use avionics_base::earth::LatLon;
use avionics_base::memory::Ident;
use avionics_base::navdata::PointKind;
use sim1000_avionics::user_points::{FARTHEST, Radial, Reference};

const DISTANCE: &str = "RAD/DIS";
const RADIALS: &str = "RAD/RAD";
/// Tenths of a degree in a circle.
const CIRCLE: u16 = 3_600;

/// The kinds of waypoints from which a radial can lead.
const KINDS: [(&str, PointKind); 6] = [
    ("APT", PointKind::Airport),
    ("VOR", PointKind::Vor),
    ("NDB", PointKind::Ndb),
    ("INT", PointKind::Fix),
    ("VRP", PointKind::VisualPoint),
    ("USR", PointKind::User),
];

/// The brackets with a blank behind them. Empty: there is nothing that the file could take back.
pub(super) fn written(reference: &Reference) -> String {
    let text = match reference {
        Reference::Place => None,
        Reference::Distance(None) => Some(String::new()),
        Reference::Distance(Some((from, far))) => {
            radial(from).map(|from| format!("{from} {}", tenths(*far)))
        }
        Reference::Radials(both) => {
            let [one, other] = both.each_ref().map(radial);
            one.zip(other).map(|(one, other)| format!("{one}{other}"))
        }
    };
    let kind = if matches!(reference, Reference::Radials(_)) {
        RADIALS
    } else {
        DISTANCE
    };
    text.map(|text| format!("[{kind}{text}] "))
        .unwrap_or_default()
}

fn radial(from: &Radial) -> Option<String> {
    let (word, _) = KINDS.iter().find(|(_, kind)| *kind == from.kind)?;
    let ident = from.ident.as_str();
    let is_word = !ident.is_empty()
        && ident
            .bytes()
            .all(|one| one.is_ascii_graphic() && one != b']');
    let LatLon { lat_deg, lon_deg } = from.at;
    let radial = tenths(from.tenths);
    is_word.then(|| format!(" {ident} {word} {lat_deg} {lon_deg} {radial}"))
}

fn tenths(tenths: u16) -> String {
    format!("{}.{}", tenths / 10, tenths % 10)
}

/// The reference at the beginning of `text`, and what is written behind it. What is no reference is all written about
/// the waypoint.
pub(super) fn read(text: &str) -> (Reference, &str) {
    let inside = text.strip_prefix('[').and_then(|text| text.split_once(']'));
    let told = inside.and_then(|(words, behind)| Some((read_words(words)?, behind.trim_start())));
    told.unwrap_or((Reference::Place, text))
}

fn read_words(words: &str) -> Option<Reference> {
    let mut words = words.split_ascii_whitespace();
    let kind = words.next()?;
    let reference = match kind {
        DISTANCE if words.clone().next().is_none() => Reference::Distance(None),
        DISTANCE => {
            let from = read_radial(&mut words)?;
            let far = read_tenths(words.next()?).filter(|far| *far <= FARTHEST)?;
            Reference::Distance(Some((from, far)))
        }
        RADIALS => Reference::Radials([read_radial(&mut words)?, read_radial(&mut words)?]),
        _ => return None,
    };
    words.next().is_none().then_some(reference)
}

fn read_radial(words: &mut SplitAsciiWhitespace<'_>) -> Option<Radial> {
    let ident = Ident::new(words.next()?).ok()?;
    let word = words.next()?;
    let (_, kind) = KINDS.iter().find(|(one, _)| *one == word)?;
    let mut degrees = || words.next()?.parse().ok();
    let at = LatLon::new(degrees()?, degrees()?);
    let tenths = read_tenths(words.next()?)?;
    (at.is_on_earth() && tenths < CIRCLE).then_some(Radial {
        ident,
        kind: *kind,
        at,
        tenths,
    })
}

/// So many tenths, written with one place behind the point.
fn read_tenths(word: &str) -> Option<u16> {
    let (whole, tenth) = word.split_once('.')?;
    let is_one = tenth.len() == 1 && word.bytes().all(|one| one.is_ascii_digit() || one == b'.');
    let whole: u16 = is_one.then(|| whole.parse().ok())??;
    whole.checked_mul(10)?.checked_add(tenth.parse().ok()?)
}

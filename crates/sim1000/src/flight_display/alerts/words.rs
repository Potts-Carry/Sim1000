// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the messages say: the head of each, and the sentence behind it.

use sim1000_avionics::messages::Came;
use sim1000_avionics::nearest::airspaces::Proximity;
use sim1000_avionics::radios::Which;
use sim1000_avionics::setup::North;
use sim1000_avionics::system_messages::{About, Bar, Lacks, Loss, SystemMessage};

use crate::direction;

/// The head and the sentence of a message on a display that counts directions from this `north`.
pub(super) fn of(came: &Came, north: North) -> [String; 2] {
    match came {
        Came::Scheduled { number, words } => [format!("SCHEDULER {number}"), words.to_string()],
        Came::TimerExpired => ["TIMER EXPIRD", "Timer has expired."].map(str::to_owned),
        Came::System(message) => system(message, north),
        Came::Fault(fault) => [fault.head, fault.words].map(str::to_owned),
    }
}

fn system(message: &SystemMessage, north: North) -> [String; 2] {
    let texts = match message.about {
        About::Magnetometer => ["HDG FAULT", "AHRS1 magnetometer fault has occurred."],
        About::TooFarNorthOrSouth => [
            "GEO LIMITS",
            "AHRS1 too far North/South, no magnetic compass.",
        ],
        About::NoAirspeed => ["AHRS1 TAS", "AHRS1 not receiving airspeed."],
        About::NoSatellites => ["AHRS1 GPS", "AHRS1 not receiving any GPS information."],
        About::ReceiverFailed => ["GPS NAV LOST", "Loss of GPS navigation. GPS fail."],
        About::PoorCoverage => ["LOSS OF GPS NAVIGATION", "Poor Satellite Coverage."],
        About::NotSure => ["LOI", "GPS integrity lost. Crosscheck with other NAVS."],
        About::CheckCourse(which) => {
            return ["CHECK CRS".to_owned(), course(which, message, north)];
        }
        About::Glideslope(Which::First) => ["G/S1 FAIL", "G/S1 is inoperative."],
        About::Glideslope(Which::Second) => ["G/S2 FAIL", "G/S2 is inoperative."],
        About::RadioSilent(Which::First) => {
            ["NAV #1 INOP - SERL", "Check NAV Serial Communication."]
        }
        About::RadioSilent(Which::Second) => {
            ["NAV #2 INOP - SERL", "Check NAV Serial Communication."]
        }
        About::KeyStuck(Which::First) => ["COM1 PTT", "COM1 push-to-talk key is stuck."],
        About::KeyStuck(Which::Second) => ["COM2 PTT", "COM2 push-to-talk key is stuck."],
        About::Transponder => ["XPDR1 FAIL", "XPDR1 is inoperative."],
        About::NoAltitudeSent => ["XPDR1 PRES ALT", "Transponder: ADS-B no pressure altitude."],
        About::NoPositionSent => [
            "XPDR1 ADS-B NO POS",
            "Transponder: ADS-B is not transmitting position.",
        ],
        About::TransponderTests => ["XPDR1 TEST MODE", "Transponder: Test mode active."],
        About::PathFailed => ["FAILED PATH", "A data path has failed."],
        About::NotMagnetic => [
            "NON-MAGNETIC UNITS",
            "Non-magnetic NAV ANGLE display units are active.",
        ],
        About::SteepTurn => ["STEEP TURN", "Steep turn ahead."],
        About::Airspace(Proximity::Inside) => ["INSIDE ARSPC", "Inside airspace."],
        About::Airspace(Proximity::AheadNear) => ["ARSPC NEAR", "Airspace near and ahead."],
        About::Airspace(Proximity::Ahead) => {
            ["ARSPC AHEAD", "Airspace ahead less than 10 minutes."]
        }
        About::Airspace(Proximity::Near) => ["ARSPC NEAR", "Airspace near - less than 2 nm."],
        About::AltitudeOutOfReach => ["UNABLE V WPT", "Can't reach current vertical waypoint."],
        About::NoWayDown(bar) => {
            let why = match bar {
                Bar::BesideCourse => "Excessive crosstrack error.",
                Bar::OffTrack => "Excessive track angle error.",
                Bar::Leg => "Unsupported leg type in flight plan.",
            };
            ["VNV UNAVAILABLE", why]
        }
        About::Lost(Loss::Abort) => ["ABORT APR", "Loss of GPS navigation. Abort approach."],
        About::Lost(Loss::Downgrade) => ["APR DWNGRADE", "Approach downgraded."],
        About::Lost(Loss::Advisory) => {
            ["APR ADVISORY", "SBAS VNAV not available. Using Baro VNAV."]
        }
        About::Approach(Lacks::Activation) => ["APR INACTV", "Approach is not active."],
        About::Approach(Lacks::Frequency) => {
            ["SLCT FREQ", "Select appropriate frequency for approach."]
        }
        About::Approach(Lacks::Source) => ["SLCT NAV", "Select NAV on CDI for approach."],
        About::Arrival => {
            let waypoint = message.waypoint;
            let waypoint = waypoint.map_or_else(|| "____".to_owned(), |is| is.to_string());
            let sentence = format!("Arriving at waypoint -{waypoint}");
            return ["WPT ARRIVAL".to_owned(), sentence];
        }
        About::HoldExpired => ["HOLD EXPIRED", "Holding EFC time expired."],
    };
    texts.map(str::to_owned)
}

/// Names the localizer and its published course. Dashes stand for what is not known.
fn course(which: Which, message: &SystemMessage, north: North) -> String {
    let radio = match which {
        Which::First => "LOC1",
        Which::Second => "LOC2",
    };
    let localizer = message.localizer;
    let letters = localizer.map_or_else(|| "____".to_owned(), |is| is.letters.to_string());
    let course = direction::figures(localizer.and_then(|is| is.course));
    let letter = direction::letter(north);
    format!("Database course for {radio} / {letters} is {course}{letter}.")
}

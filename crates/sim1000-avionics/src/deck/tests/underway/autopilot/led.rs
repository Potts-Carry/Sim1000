// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the autopilot does as its source changes: by the hand of the crew, by itself, by another station, and as the
//! controller leads to the final course. And the way down of the plan.

use avionics_base::navdata::AltitudeLimit;
use avionics_base::readings::{Deflection, Heard};
use avionics_plan::CrewAltitude;

use super::*;
use crate::deck::tests::underway::approaches::from_a_final_fix;
use crate::deck::tests::underway::procedure_loading::on_the_line;
use crate::navigation_source::Source;
use crate::radios::Which;
use AutopilotKey::{Approach, Heading, Navigation, VerticalNavigation};

const FIRST: Source = Source::Radio(Which::First);
/// The localizer of the approach, and two omnidirectional ranges, in kilohertz.
const LOCALIZER: f64 = 110_300.0;
const RANGE: u32 = 113_400;
const ANOTHER: u32 = 115_000;
/// Longer than what comes by itself takes to come.
const SOON: Duration = Duration::from_secs(2);

/// By full scales from the middle.
fn off(by: f64) -> Deflection {
    Deflection {
        by: is(Some(by), -2.0, 2.0),
        is_least: false,
    }
}

/// The localizer and its glideslope: where the beam lies, to the right and above.
fn ils(right: f64, above: f64) -> NavSignal {
    NavSignal {
        khz: is(Some(LOCALIZER), 0.0, 200_000.0),
        heard: Reading::told(Heard::Localizer),
        inbound: is(Some(0.0), 0.0, 360.0),
        beam: off(right),
        hears_slope: Reading::told(true),
        slope: off(above),
        ..NavSignal::default()
    }
}

fn range(khz: u32, radial: f64) -> NavSignal {
    NavSignal {
        khz: is(Some(f64::from(khz)), 0.0, 200_000.0),
        heard: Reading::told(Heard::Vor),
        radial: is(Some(radial), 0.0, 360.0),
        ..NavSignal::default()
    }
}

impl Aboard {
    /// On the way to the final fix of this approach, 17 miles before it, with both radios tuned to its localizer.
    fn approaching(title: &str) -> Self {
        let mut aboard = Self::of(on_the_line(title));
        aboard.goes_on(TESTED);
        aboard.presses(Navigation);
        assert_eq!(aboard.modes(), Some((Lateral::Gps, Vertical::Pitch)));
        aboard
    }

    fn source(&self) -> Source {
        self.crew.flight.deck.counted.instruments.source()
    }

    /// The modes that wait: that of the bank, and that of the path of the approach.
    fn waits(&self) -> (Option<Lateral>, Option<Vertical>) {
        let director = self.autopilot().director.unwrap();
        (director.lateral_armed, director.vertical_armed.path)
    }

    fn lateral(&self) -> Lateral {
        self.modes().unwrap().0
    }

    /// Flies so many miles north, or back south.
    fn goes_north(&mut self, nm: f64) {
        let flight = &mut self.crew.flight;
        flight.at = flight.at.map(|at| at.moved(0.0, nm));
    }

    /// The crew activates the vectors to the final course.
    fn asks_for_vectors(&mut self) {
        self.works(&[Act::Procedures, Act::LargeFms(-1)]);
        self.works(&[Act::Enter]);
        assert_eq!(self.crew.flight.goal(), "FINAL");
    }
}

/// The plan leads on after the source has changed by itself, until the localizer is met.
///
/// [2: AFC-019] [2: AFC-186] [2: AFC-189] [2: AFC-343] [2: AFC-361] [2: AFC-362] [2: AFC-320] [2: PFD-123]
#[test]
fn an_approach_that_is_armed_on_the_plan_goes_over_to_its_localizer() {
    let mut aboard = Aboard::approaching("ILS 36");
    aboard.signals = [Some(ils(0.9, 0.9)); 2];
    aboard.presses(Approach);
    let armed = (Some(Lateral::Localizer), Some(Vertical::Glideslope));
    assert_eq!((aboard.lateral(), aboard.waits()), (Lateral::Gps, armed));
    aboard.goes_on(SOON);
    assert_eq!(aboard.source(), Source::Satellites);
    aboard.goes_north(7.0);
    aboard.goes_on(SOON);
    assert_eq!(aboard.source(), FIRST);
    assert_eq!((aboard.lateral(), aboard.waits()), (Lateral::Gps, armed));
    aboard.signals = [Some(ils(0.1, 0.9)); 2];
    aboard.goes_on(SOON);
    assert_eq!(aboard.modes(), Some((Lateral::Localizer, Vertical::Pitch)));
    aboard.signals = [Some(ils(0.0, 0.0)); 2];
    aboard.goes_on(SOON);
    let flies = (Lateral::Localizer, Vertical::Glideslope);
    assert_eq!(aboard.modes(), Some(flies));
}

/// [2: AFC-360] [2: AFC-363]
#[test]
fn without_the_localizer_the_plan_leads_no_further_than_the_final_fix() {
    let mut aboard = Aboard::approaching("ILS 36");
    aboard.signals = [Some(ils(0.9, 0.9)); 2];
    aboard.goes_north(7.0);
    aboard.goes_on(SOON);
    assert_eq!(aboard.source(), FIRST);
    let armed = (Some(Lateral::Localizer), None);
    assert_eq!((aboard.lateral(), aboard.waits()), (Lateral::Gps, armed));
    aboard.goes_north(10.5);
    aboard.goes_on(SOON);
    assert_eq!(aboard.crew.flight.goal(), "RW36");
    assert_eq!(aboard.lateral(), Lateral::Roll);
}

/// [2: AFC-358] [2: AFC-359]
#[test]
fn a_source_that_the_crew_chooses_ends_the_course_and_no_other_mode() {
    for (key, was, is) in [
        (Navigation, Lateral::Gps, Lateral::Roll),
        (Heading, Lateral::Heading, Lateral::Heading),
    ] {
        let mut aboard = Aboard::new();
        aboard.crew.flight.says.nav = [Some([RANGE, ANOTHER]); 2];
        aboard.signals = [Some(range(RANGE, 180.0)); 2];
        aboard.presses(key);
        assert_eq!(aboard.lateral(), was);
        aboard.works(&[Act::Softkey(6)]);
        assert_eq!(aboard.source(), FIRST);
        assert_eq!((aboard.lateral(), aboard.waits()), (is, (None, None)));
    }
}

/// What the crew has armed on the plan for the localizer goes on waiting when it chooses that itself, and ends when it
/// goes on to another source.
///
/// [2: AFC-358] [2: AFC-359]
#[test]
fn an_approach_that_is_armed_waits_for_the_localizer_that_the_crew_chooses() {
    let mut aboard = Aboard::approaching("ILS 36");
    aboard.signals = [Some(ils(0.9, 0.9)); 2];
    aboard.presses(Approach);
    let armed = (Some(Lateral::Localizer), Some(Vertical::Glideslope));
    assert_eq!((aboard.lateral(), aboard.waits()), (Lateral::Gps, armed));
    aboard.works(&[Act::Softkey(6)]);
    assert_eq!(aboard.source(), FIRST);
    assert_eq!((aboard.lateral(), aboard.waits()), (Lateral::Roll, armed));
    aboard.works(&[Act::Softkey(6)]);
    assert_eq!(aboard.source(), Source::Radio(Which::Second));
    assert_eq!(aboard.waits(), (None, None));
}

/// Nothing is lost for want of a signal: it waits for the other station, also while that is not heard yet.
///
/// [2: AFC-364] [2: AFC-054 normal]
#[test]
fn another_station_is_armed_until_it_is_met() {
    let mut aboard = Aboard::new();
    aboard.crew.flight.says.nav = [Some([RANGE, ANOTHER]); 2];
    aboard.signals = [Some(range(RANGE, 180.0)); 2];
    aboard.works(&[Act::Softkey(6)]);
    aboard.presses(Navigation);
    assert_eq!((aboard.lateral(), aboard.waits().0), (Lateral::Vor, None));
    aboard.crew.flight.says.nav = [Some([ANOTHER, RANGE]); 2];
    let waits = (Lateral::Roll, Some(Lateral::Vor));
    // At first the radio still gives what it has heard before.
    for signal in [Some(range(RANGE, 180.0)), None, Some(range(ANOTHER, 150.0))] {
        aboard.signals = [signal; 2];
        aboard.goes_on(SOON);
        assert_eq!((aboard.lateral(), aboard.waits().0), waits, "{signal:?}");
    }
    aboard.signals = [Some(range(ANOTHER, 180.0)); 2];
    aboard.goes_on(SOON);
    assert_eq!((aboard.lateral(), aboard.waits().0), (Lateral::Vor, None));
}

/// The aircraft is not to turn to where the plan leads now. A course that the crew has chosen by the key for that
/// goes on.
///
/// [2: AFC-367]
#[test]
fn vectors_to_the_final_course_end_an_approach_by_satellites() {
    for (key, is) in [(Approach, Lateral::Roll), (Navigation, Lateral::Gps)] {
        let mut aboard = Aboard::of(on_the_line("RNAV 18"));
        aboard.goes_on(TESTED);
        aboard.presses(key);
        assert_eq!(aboard.lateral(), Lateral::Gps, "{key:?}");
        aboard.asks_for_vectors();
        aboard.goes_on(SOON);
        assert_eq!(aboard.lateral(), is, "{key:?}");
    }
}

/// The localizer becomes the source at once, and what the crew has armed for it goes on waiting.
///
/// [2: PFD-124]
#[test]
fn vectors_to_a_localizer_end_what_the_plan_leads() {
    let mut aboard = Aboard::approaching("ILS 36");
    aboard.signals = [Some(ils(0.9, 0.9)); 2];
    aboard.presses(Approach);
    aboard.asks_for_vectors();
    aboard.goes_on(SOON);
    assert_eq!(aboard.source(), FIRST);
    let armed = (Some(Lateral::Localizer), Some(Vertical::Glideslope));
    assert_eq!((aboard.lateral(), aboard.waits()), (Lateral::Roll, armed));
    aboard.signals = [Some(ils(0.1, 0.9)); 2];
    aboard.goes_on(SOON);
    assert_eq!(aboard.lateral(), Lateral::Localizer);
}

/// A course along the plan ends too: the plan does not lead on behind the change to the localizer.
///
/// [2: PFD-124]
#[test]
fn with_vectors_to_a_localizer_the_plan_leads_no_further() {
    let mut aboard = Aboard::approaching("ILS 36");
    aboard.signals = [Some(ils(0.9, 0.9)); 2];
    assert_eq!(aboard.lateral(), Lateral::Gps);
    aboard.asks_for_vectors();
    aboard.goes_on(SOON);
    assert_eq!(aboard.source(), FIRST);
    let is = (aboard.lateral(), aboard.waits());
    assert_eq!(is, (Lateral::Roll, (None, None)));
}

/// [2: AFC-144] [2: AFC-178] [2: AFC-182] [2: AFC-319] [2: AFC-341]
#[test]
fn the_glidepath_is_armed_with_the_approach_and_flown_when_it_is_met() {
    let (crew, path_ft) = from_a_final_fix(-7.0);
    let mut aboard = Aboard::of(crew);
    aboard.goes_on(TESTED);
    let above = |aboard: &mut Aboard, feet: f64| {
        aboard.crew.flight.says.height_ft = Some(path_ft + feet);
        aboard.goes_on(SOON);
    };
    above(&mut aboard, -800.0);
    aboard.presses(Approach);
    let armed = (None, Some(Vertical::Glidepath));
    assert_eq!((aboard.lateral(), aboard.waits()), (Lateral::Gps, armed));
    above(&mut aboard, 0.0);
    let flies = (Lateral::Gps, Vertical::Glidepath);
    assert_eq!(aboard.modes(), Some(flies));
    // Down by three degrees at 120 knots.
    let path = aboard.reads().plan.unwrap().glidepath.unwrap();
    assert!((path.path_fpm + 637.0).abs() < 20.0, "{path:?}");
}

/// Without corrections the altimeter gives the path once the crew has read of it, and that one is flown too.
///
/// [2: AFC-144] [2: AFC-183]
#[test]
fn the_glidepath_of_the_altimeter_is_flown_when_the_crew_has_read_of_it() {
    let (crew, path_ft) = from_a_final_fix(-7.0);
    let mut aboard = Aboard::of(crew);
    let says = &mut aboard.crew.flight.says;
    // Less than a minute before the final fix, in the standard atmosphere.
    says.ground_kt = Some(600.0);
    says.celsius = Some(15.0 - path_ft * 0.001_981_2);
    says.altitude_ft = Some(path_ft - 800.0);
    says.is_corrected = Some(false);
    aboard.goes_on(TESTED);
    aboard.presses(Approach);
    let armed = (None, Some(Vertical::Glidepath));
    assert_eq!((aboard.lateral(), aboard.waits()), (Lateral::Gps, armed));
    aboard.crew.flight.says.altitude_ft = Some(path_ft);
    aboard.goes_on(SOON);
    assert_eq!(aboard.waits(), armed);
    // The window with the messages opens and closes.
    aboard.works(&[Act::Softkey(12)]);
    aboard.works(&[Act::Softkey(12)]);
    aboard.goes_on(SOON);
    let flies = (Lateral::Gps, Vertical::Glidepath);
    assert_eq!(aboard.modes(), Some(flies));
}

/// Behind the final fix the approach has lost its path for good when the corrections are gone, and the key of the
/// approach arms none.
///
/// [2: AFC-180 failure] [2: AFC-183 failure]
#[test]
fn a_glidepath_that_is_lost_behind_the_final_fix_is_not_armed_again() {
    let (crew, path_ft) = from_a_final_fix(1.0);
    let mut aboard = Aboard::of(crew);
    let says = &mut aboard.crew.flight.says;
    says.height_ft = Some(path_ft - 300.0);
    says.is_corrected = Some(true);
    aboard.goes_on(TESTED);
    aboard.presses(Approach);
    let armed = (None, Some(Vertical::Glidepath));
    assert_eq!((aboard.lateral(), aboard.waits()), (Lateral::Gps, armed));
    aboard.crew.flight.says.height_ft = Some(path_ft);
    aboard.goes_on(SOON);
    let flies = (Lateral::Gps, Vertical::Glidepath);
    assert_eq!(aboard.modes(), Some(flies));
    aboard.crew.flight.says.is_corrected = Some(false);
    aboard.goes_on(Duration::from_secs(20));
    assert_eq!(aboard.modes(), Some((Lateral::Gps, Vertical::Pitch)));
    aboard.presses(Approach);
    assert_eq!(aboard.waits(), (None, None));
}

/// From 5,000 feet down to 3,000 at ONE. The aircraft follows its path here by itself.
///
/// [2: AFC-025] [2: AFC-053 normal] [2: AFC-277] [2: AFC-284] [2: AFC-309] [2: AFC-311]
#[test]
fn the_way_down_of_the_plan_is_armed_flown_and_ends_at_its_altitude() {
    let mut aboard = Aboard::new();
    let plan = &mut aboard.crew.flight.deck.counted.plan;
    let leg = plan.navigation().plan().legs()[1].id();
    let altitude = CrewAltitude::Own(AltitudeLimit::At(3_000.0));
    let here = Here {
        at: aboard.crew.flight.at,
    };
    plan.command_at(&PlanCommand::SetAltitude { leg, altitude }, here);
    let at = |aboard: &mut Aboard, to_go_nm: f64| {
        let flight = &mut aboard.crew.flight;
        flight.at = Some(LatLon::new(1.0, 0.0).moved(180.0, to_go_nm));
        // The usual angle takes 2,000 feet in 7.539 miles.
        flight.says.altitude_ft = Some((3_000.0 + to_go_nm * 265.3).min(5_000.0));
        aboard.works(&[]);
    };
    aboard.crew.flight.says.altitude_ft = Some(5_000.0);
    aboard.works(&[Act::SelectAltitude(2_000)]);
    at(&mut aboard, 8.0);
    aboard.goes_on(SOON);
    aboard.presses(VerticalNavigation);
    let director = aboard.autopilot().director.unwrap();
    assert_eq!(director.vertical, Vertical::Pitch);
    assert!(director.vertical_armed.descent);
    let mut modes = Vec::new();
    // A mile in half a minute.
    for step in 0..12_000 {
        at(&mut aboard, 8.0 - f64::from(step) / 1_500.0);
        if step == 6_000 {
            // Two miles in a minute.
            let path = aboard.reads().descent.unwrap().path.unwrap();
            assert!((path.path_fpm + 530.6).abs() < 5.0, "{path:?}");
        }
        let director = aboard.autopilot().director.unwrap();
        let is_new = modes
            .last()
            .is_none_or(|(mode, _)| *mode != director.vertical);
        if is_new {
            modes.push((director.vertical, director.reference));
        }
    }
    let [_, down, capture, level] = modes[..] else {
        panic!("{modes:?}");
    };
    assert_eq!(down.0, Vertical::Descent);
    let there = Some(Reference::Altitude(3_000.0));
    assert_eq!(capture, (Vertical::DescentCapture, there));
    assert_eq!(level, (Vertical::Altitude, there));
}

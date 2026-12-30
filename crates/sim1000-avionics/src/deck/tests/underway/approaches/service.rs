// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What is left of an approach when the satellites are not corrected any more, or tell no place.

mod by_air;
mod segments;
mod unread;

use avionics_base::time::STEP;

use super::glidepath::{LENGTH_NM, path_ft};
use super::*;
use crate::flight_plan::{Glidepath, Lies};
use crate::system_messages::{About, Loss};

/// The display that shows the messages.
const ALERTS: Act = Act::Softkey(12);
/// A minute is a mile at this speed.
const SLOW_KT: f64 = 60.0;

/// Where the corrections are lost: so far behind the final fix.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Lost {
    /// More than a minute before it.
    Ahead,
    Near,
    Behind,
}

use Lost::{Ahead, Behind, Near};

impl Lost {
    const ALL: [Self; 3] = [Ahead, Near, Behind];

    const fn nm(self) -> f64 {
        match self {
            Ahead => -1.1,
            Near => -0.9,
            Behind => 1.0,
        }
    }
}

/// What leads down.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Path {
    Without,
    Satellites,
    /// The words that it is lost.
    Missing,
    Air,
}

/// What the crew sees of an approach: the level, whether its name is amber, whether the bar of the course is there,
/// what leads down and what it has to read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Sees {
    level: Approach,
    is_amber: bool,
    has_bar: bool,
    path: Path,
    says: Option<Loss>,
}

/// It is flown as it is published.
fn whole(level: Approach) -> Sees {
    let has_path = !matches!(level, Approach::Lnav | Approach::Lp);
    Sees {
        level,
        is_amber: false,
        has_bar: true,
        path: if has_path {
            Path::Satellites
        } else {
            Path::Without
        },
        says: None,
    }
}

impl Approaching {
    /// Flown slowly to there, on the path, with satellites that are corrected.
    fn slowly(guidance: ApproachGuidance, lost: Lost) -> Self {
        let mut flown = Self::new(guidance, LENGTH_NM);
        if guidance == ApproachGuidance::Visual {
            // No database has a path point for one that is flown by sight.
            flown.database.0 = Ok(None);
        }
        flown.flight.says.ground_kt = Some(SLOW_KT);
        flown.flight.says.is_corrected = Some(true);
        flown.goes_to(lost);
        flown.lasts(lost, 4.0);
        flown
    }

    fn goes_to(&mut self, lost: Lost) {
        self.lead_to(if lost == Behind { "MISSED" } else { "FINAL" });
        let height_ft = path_ft(lost.nm());
        self.flight.says.height_ft = Some(height_ft);
        self.flight.says.altitude_ft = Some(height_ft);
    }

    /// So many seconds go by there.
    fn lasts(&mut self, lost: Lost, seconds: f64) {
        self.lasts_at(Some(behind(lost.nm())), seconds);
    }

    fn lasts_at(&mut self, at: Option<LatLon>, seconds: f64) {
        let end = self.flight.now.after(Duration::from_secs_f64(seconds));
        while self.flight.now < end {
            self.step(at);
        }
    }

    /// The crew opens the window with the messages and closes it again.
    fn reads(&mut self) {
        let on = Display::Flight;
        for _opens_and_closes in 0..2 {
            let flight = &mut self.flight;
            flight.now = flight.now.after(STEP);
            let (now, deck, last) = (flight.now, &mut flight.deck, flight.events.last());
            flight.says.hand(flight.at, now, |readings| {
                let handed = HandedOver::new(last, readings);
                deck.step(now, handed, &[Hand { on, act: ALERTS }], &self.database)
                    .unwrap();
            });
        }
        self.step(self.flight.at);
    }

    /// What is to be read of the approach.
    fn told_loss(&self) -> Option<Loss> {
        let notices = self.flight.deck.counted.utility.messages().system.notices;
        let mut told = About::ALL.into_iter().zip(notices);
        told.find_map(|(about, notice)| match (about, notice) {
            (About::Lost(loss), Some(_)) => Some(loss),
            _ => None,
        })
    }

    /// What the last step has shown.
    fn sees(&self) -> Sees {
        let unit = &self.flight.deck.flight_display().unwrap().unit;
        let course = unit.shown().course.either();
        let Some(Phase::Approach(level)) = course.phase else {
            panic!("{course:?}");
        };
        Sees {
            level,
            is_amber: course.is_doubtful,
            has_bar: course.deviation.is_some(),
            path: match unit.shown().navigation.glidepath {
                None | Some(Glidepath::Preview(_)) => Path::Without,
                Some(Glidepath::Missing) => Path::Missing,
                Some(Glidepath::Guides(lies)) if lies.is_by_air => Path::Air,
                Some(Glidepath::Guides(_)) => Path::Satellites,
            },
            says: self.told_loss(),
        }
    }

    fn led_by_air(&self) -> Lies {
        let unit = &self.flight.deck.flight_display().unwrap().unit;
        match unit.shown().navigation.glidepath {
            Some(Glidepath::Guides(lies)) if lies.is_by_air => lies,
            other => panic!("{other:?}"),
        }
    }
}

/// What the crew sees once the corrections are gone there, and what when it has read the message.
fn without_corrections(guidance: ApproachGuidance, lost: Lost) -> [Sees; 2] {
    use Approach::{LnavPlusV, LnavVnav, Lp, LpPlusV, Lpv};
    let level = Approach::of(guidance).unwrap();
    let is = |level, is_amber, path| Sees {
        level,
        is_amber,
        path,
        ..whole(level)
    };
    let without_bar = |says, sees: Sees| {
        let before = Sees {
            has_bar: false,
            says: Some(says),
            ..sees
        };
        [before, sees]
    };
    let by_air = |says, level| {
        let before = Sees {
            says: Some(says),
            ..is(level, true, Path::Missing)
        };
        [before, is(level, true, Path::Air)]
    };
    let to_lnav = is(Approach::Lnav, false, Path::Missing);
    match (level, lost) {
        (Approach::Lnav, _) => [whole(level); 2],
        (Approach::Visual, _) => [is(level, false, Path::Missing); 2],
        (LnavPlusV | LnavVnav | Lpv, Behind) => [to_lnav; 2],
        (LnavPlusV | LnavVnav, Ahead | Near) => by_air(Loss::Advisory, level),
        (Lpv, Near) => by_air(Loss::Downgrade, LnavVnav),
        (Lpv | LpPlusV, Ahead) => [is(level, true, Path::Missing); 2],
        (Lp, Ahead) => [is(level, true, Path::Without); 2],
        (Lp, Near) => without_bar(Loss::Downgrade, is(Approach::Lnav, false, Path::Without)),
        (LpPlusV, Near) => without_bar(Loss::Downgrade, to_lnav),
        (Lp, Behind) => without_bar(Loss::Abort, is(level, true, Path::Without)),
        (LpPlusV, Behind) => without_bar(Loss::Abort, is(level, true, Path::Missing)),
    }
}

const ALL: [ApproachGuidance; 7] = [
    ApproachGuidance::Lnav,
    ApproachGuidance::LnavPlusV,
    ApproachGuidance::LnavVnav,
    ApproachGuidance::Lp,
    ApproachGuidance::LpPlusV,
    ApproachGuidance::Lpv,
    ApproachGuidance::Visual,
];

/// The table of the guide, line by line.
///
/// [2: PRC-053] [2: PRC-054] [2: PRC-055] [2: PRC-056] [2: PRC-057] [2: PRC-058] [2: PRC-059] [2: PRC-060]
/// [2: PRC-061] [2: PRC-062] [2: PRC-063] [2: PRC-064] [2: PRC-065] [2: PRC-066] [2: PRC-125] [2: PRC-126]
/// [2: PFD-071] [2: PFD-076] [2: ANN-063] [2: ANN-076] [2: ANN-077]
#[test]
fn without_corrections_an_approach_goes_on_as_in_the_table() {
    for guidance in ALL {
        for lost in Lost::ALL {
            let mut flown = Approaching::slowly(guidance, lost);
            let published = Approach::of(guidance).unwrap();
            assert_eq!(flown.sees(), whole(published), "{guidance:?} {lost:?}");
            let [before, after] = without_corrections(guidance, lost);
            flown.flight.says.is_corrected = Some(false);
            flown.lasts(lost, 3.5);
            assert_eq!(flown.sees(), before, "{guidance:?} {lost:?}");
            flown.lasts(lost, 10.0);
            assert_eq!(flown.sees(), before, "{guidance:?} {lost:?} later");
            flown.reads();
            assert_eq!(flown.sees(), after, "{guidance:?} {lost:?} read");
            flown.lasts(lost, 10.0);
            assert_eq!(flown.sees(), after, "{guidance:?} {lost:?} read, later");
        }
    }
}

/// A service that the crew turns off is one that is lost. On this meridian it is that of Europe, the first of them.
///
/// [2: PFD-073] [2: SYS-473]
#[test]
fn a_service_that_is_turned_off_leaves_the_altimeter_to_lead_down() {
    for guidance in [ApproachGuidance::LnavVnav, ApproachGuidance::Lpv] {
        let mut flown = Approaching::slowly(guidance, Near);
        let turn = [Act::LargeFms(3), Act::SmallFms(2), Act::PushFms, Act::Enter];
        flown.flight.work_on(Display::MultiFunction, &turn);
        flown.lasts(Near, 3.5);
        let [before, after] = without_corrections(guidance, Near);
        assert_eq!(flown.sees(), before, "{guidance:?}");
        flown.reads();
        assert_eq!(flown.sees(), after, "{guidance:?}");
        assert_eq!(after.path, Path::Air);
    }
}

/// Outside the area with corrections there are none from the beginning.
///
/// [2: PFD-072] [2: PRC-052]
#[test]
fn an_approach_that_never_had_corrections_is_led_down_by_the_altimeter() {
    let mut flown = Approaching::new(ApproachGuidance::LnavVnav, LENGTH_NM);
    flown.flight.says.ground_kt = Some(SLOW_KT);
    flown.flight.says.is_corrected = Some(false);
    flown.goes_to(Ahead);
    flown.lasts(Ahead, 3.5);
    assert_eq!(flown.sees().says, Some(Loss::Advisory));
    flown.reads();
    flown.passes_the_fix();
    flown.lasts(Behind, 10.0);
    let sees = flown.sees();
    assert_eq!((sees.level, sees.path), (Approach::LnavVnav, Path::Air));
    assert!(sees.is_amber && sees.has_bar);
    assert_eq!(sees.says, None);
}

/// [2: PRC-122]
#[test]
fn a_gap_between_two_words_of_the_receiver_takes_no_approach_away() {
    let mut flown = Approaching::slowly(ApproachGuidance::Lpv, Behind);
    for (is_corrected, is_vouched_for) in [
        (false, true),
        (true, true),
        (true, false),
        (true, true),
        (false, true),
    ] {
        flown.flight.says.is_corrected = Some(is_corrected);
        flown.flight.says.is_vouched_for = Some(is_vouched_for);
        flown.lasts(Behind, 2.9);
        let mut wanted = whole(Approach::Lpv);
        if !(is_corrected && is_vouched_for) {
            wanted.path = Path::Missing;
        }
        assert_eq!(flown.sees(), wanted);
    }
    flown.lasts(Behind, 0.2);
    assert_eq!(flown.sees().level, Approach::Lnav);
}

/// Before the final fix the approach is whole again with the corrections.
///
/// [2: PRC-123]
#[test]
fn corrections_that_come_back_before_the_final_fix_give_the_approach_back() {
    for guidance in ALL {
        for has_read in [false, true] {
            let mut flown = Approaching::slowly(guidance, Ahead);
            flown.flight.says.is_corrected = Some(false);
            flown.lasts(Ahead, 4.0);
            if has_read {
                flown.reads();
            }
            flown.flight.says.is_corrected = Some(true);
            flown.step(Some(behind(Ahead.nm())));
            let wanted = whole(Approach::of(guidance).unwrap());
            let sees = flown.sees();
            // A message that was not read stays until it is.
            assert_eq!(
                Sees { says: None, ..sees },
                wanted,
                "{guidance:?} {has_read}"
            );
            flown.reads();
            flown.step(Some(behind(Ahead.nm())));
            assert_eq!(flown.sees(), wanted, "{guidance:?} {has_read}");
            // They are lost anew, and the crew has to read it anew.
            flown.flight.says.is_corrected = Some(false);
            flown.lasts(Ahead, 4.0);
            let [before, _] = without_corrections(guidance, Ahead);
            assert_eq!(flown.sees(), before, "{guidance:?} {has_read}");
        }
    }
}

/// [2: PRC-123 limit]
#[test]
fn what_was_downgraded_stays_so_until_a_leg_is_activated() {
    let mut flown = Approaching::slowly(ApproachGuidance::Lpv, Near);
    flown.flight.says.is_corrected = Some(false);
    flown.lasts(Near, 4.0);
    flown.reads();
    flown.flight.says.is_corrected = Some(true);
    flown.lasts(Near, 10.0);
    let [_, after] = without_corrections(ApproachGuidance::Lpv, Near);
    assert_eq!(flown.sees(), after);
    flown.lead_to("FINAL");
    flown.lasts(Near, 0.1);
    assert_eq!(flown.sees(), whole(Approach::Lpv));
}

/// The altimeter leads on behind the final fix, also when the corrections come back there.
///
/// [2: PRC-123 normal] [2: PFD-069 failure]
#[test]
fn behind_the_final_fix_the_path_does_not_change_back() {
    for guidance in [ApproachGuidance::LnavPlusV, ApproachGuidance::LnavVnav] {
        let mut flown = Approaching::slowly(guidance, Near);
        flown.flight.says.is_corrected = Some(false);
        flown.lasts(Near, 4.0);
        flown.reads();
        let [_, by_air] = without_corrections(guidance, Near);
        flown.passes_the_fix();
        assert_eq!(flown.sees(), by_air, "{guidance:?}");
        let has_limits = flown.led_by_air().limits.is_some();
        assert_eq!(has_limits, guidance == ApproachGuidance::LnavVnav);
        flown.flight.says.is_corrected = Some(true);
        flown.lasts(Behind, 10.0);
        assert_eq!(flown.sees(), by_air, "{guidance:?}");
    }
}

impl Approaching {
    /// The aircraft flies over the final fix, and the plan goes on by itself.
    fn passes_the_fix(&mut self) {
        for nm in [-0.2, -0.05, 0.02, 0.1, 0.3, 0.6, 1.0] {
            let height_ft = path_ft(nm);
            self.flight.says.height_ft = Some(height_ft);
            self.flight.says.altitude_ft = Some(height_ft);
            self.lasts_at(Some(behind(nm)), 0.5);
        }
        assert_eq!(self.flight.goal(), "MISSED");
    }
}

/// Whoever has not read the message at the final fix goes on without a path down.
///
/// [2: PRC-124]
#[test]
fn a_message_that_is_not_read_at_the_final_fix_leaves_the_course_alone() {
    use ApproachGuidance::{LnavPlusV, LnavVnav, Lpv};
    for guidance in [LnavPlusV, LnavVnav, Lpv] {
        let mut flown = Approaching::slowly(guidance, Near);
        flown.flight.says.is_corrected = Some(false);
        flown.lasts(Near, 4.0);
        flown.passes_the_fix();
        let wanted = Sees {
            path: Path::Missing,
            ..whole(Approach::Lnav)
        };
        // What was said has the altimeter leading down, but for the one that names the level.
        let says = (guidance == Lpv).then_some(Loss::Downgrade);
        assert_eq!(flown.sees(), Sees { says, ..wanted }, "{guidance:?}");
        flown.reads();
        assert_eq!(flown.sees(), wanted, "{guidance:?}");
    }
}

/// The name turns amber, and behind the final fix the approach has to be given up. The bar comes back when the crew
/// has read that, where there is still a place.
///
/// [2: PRC-068] [2: PRC-069] [2: PRC-070] [2: PRC-070 failure]
#[test]
fn without_a_place_that_counts_the_approach_cannot_be_relied_on() {
    for guidance in ALL {
        for lost in Lost::ALL {
            for is_there in [true, false] {
                let mut flown = Approaching::slowly(guidance, lost);
                let whole = flown.sees();
                let at = is_there.then(|| behind(lost.nm()));
                flown.flight.says.is_vouched_for = Some(false);
                flown.lasts_at(at, 4.0);
                let path = if whole.path == Path::Without {
                    Path::Without
                } else {
                    Path::Missing
                };
                let wanted = Sees {
                    is_amber: true,
                    has_bar: is_there && lost != Behind,
                    path,
                    says: (lost == Behind).then_some(Loss::Abort),
                    ..whole
                };
                assert_eq!(flown.sees(), wanted, "{guidance:?} {lost:?} {is_there}");
                flown.reads();
                let wanted = Sees {
                    has_bar: is_there,
                    says: None,
                    ..wanted
                };
                assert_eq!(flown.sees(), wanted, "{guidance:?} {lost:?} {is_there}");
                // With the place the approach comes back, unless it had to be given up.
                flown.flight.says.is_vouched_for = None;
                flown.lasts(lost, 4.0);
                let wanted = if lost == Behind {
                    Sees {
                        has_bar: true,
                        ..wanted
                    }
                } else {
                    whole
                };
                assert_eq!(flown.sees(), wanted, "{guidance:?} {lost:?} {is_there}");
            }
        }
    }
}

/// An approach that does without corrections is whole again with the place alone.
///
/// [2: PRC-053 normal]
#[test]
fn a_place_that_comes_back_without_corrections_is_enough_for_a_course_alone() {
    let mut flown = Approaching::slowly(ApproachGuidance::Lnav, Ahead);
    flown.lasts_at(None, 4.0);
    assert!(flown.sees().is_amber);
    flown.flight.says.is_corrected = Some(false);
    flown.lasts(Ahead, 4.0);
    assert_eq!(flown.sees(), whole(Approach::Lnav));
}

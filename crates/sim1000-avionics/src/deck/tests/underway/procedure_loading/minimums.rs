// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The minimum altitude is set while an approach is loaded, and belongs to that approach.

use super::super::altitude_without_pfd::step;
use super::*;
use crate::minimum_altitude::MinimumAltitude;

impl Crew {
    /// The minimum altitude as the flight display has it, in feet.
    fn minimum_ft(&self) -> Option<f64> {
        let instruments = &self.flight.deck.counted.instruments;
        instruments.minimum.shown().map(|shown| shown.feet.into())
    }

    fn page_minimum(&self) -> Option<MinimumAltitude> {
        self.loading().minimum.unwrap().set
    }

    /// Opens the page with this approach chosen, and the cursor on the minimum altitude.
    fn choose_with_minimum(&mut self, title: &str) {
        self.open(ProcedureKind::Approach);
        self.work(&[Act::Enter]);
        self.pick(title);
        if self.loading().list.is_some() {
            self.work(&[Act::Enter]);
        }
        assert_eq!(self.loading().cursor, Cursor::Minimum);
    }

    /// Sets so many steps of a hundred feet above the first that is offered.
    fn set_minimum(&mut self, clicks: i8) -> f64 {
        self.work(&[Act::SmallFms(1)]);
        self.work(&[Act::Enter]);
        assert_eq!(self.loading().cursor, Cursor::MinimumFeet);
        self.work(&[Act::SmallFms(clicks)]);
        self.page_minimum().unwrap().feet.into()
    }
}

/// Off, by the barometer, and by the temperature, which has a box of its own then. `ENT` passes over it all.
///
/// [2: PRC-081]
#[test]
fn the_minimum_altitude_is_set_on_the_page() {
    for on in BOTH {
        let (mut crew, _) = crew(on, &[&two_points]);
        crew.choose_with_minimum("RNAV 18");
        assert_eq!(crew.page_minimum(), None);
        crew.work(&[Act::Enter]);
        assert_eq!(crew.loading().cursor, Cursor::Load);
        // Between them are the legs.
        crew.work(&[Act::LargeFms(-2)]);
        assert_eq!(crew.loading().cursor, Cursor::Minimum);
        crew.work(&[Act::SmallFms(1)]);
        let first = crew.page_minimum().unwrap();
        assert_eq!(first.compensated, None);
        crew.work(&[Act::LargeFms(1)]);
        assert_eq!(crew.loading().cursor, Cursor::MinimumFeet);
        crew.work(&[Act::SmallFms(3)]);
        assert!(crew.page_minimum().unwrap().feet > first.feet);
        crew.work(&[Act::Enter]);
        assert_eq!(crew.loading().cursor, Cursor::Load);
        // By the temperature at the airport of the page.
        crew.work(&[Act::LargeFms(-3)]);
        crew.work(&[Act::SmallFms(1)]);
        crew.go_to(Cursor::MinimumCelsius);
        crew.work(&[Act::SmallFms(-5)]);
        let air = crew.loading().minimum.unwrap().air.unwrap();
        assert_eq!(air.airport.as_str(), "BBBB");
        assert!(air.celsius.is_some());
        let compensated = crew.page_minimum().unwrap().compensated.unwrap();
        assert_eq!(compensated.air, Some(air));
        crew.work(&[Act::Enter]);
        assert_eq!(crew.loading().cursor, Cursor::Load);
    }
}

/// The page of a departure and that of an arrival have none.
///
/// [2: PRC-081 invalid]
#[test]
fn only_an_approach_has_a_minimum_altitude() {
    for on in BOTH {
        let (mut crew, _) = crew(on, &[&two_points]);
        for kind in [ProcedureKind::Departure, ProcedureKind::Arrival] {
            crew.open(kind);
            assert_eq!(crew.loading().minimum, None);
            crew.work(&[Act::Clear]);
        }
    }
}

/// What was entered on the page while the approach was chosen stays when it begins to be flown. The next approach
/// begins without one, and so does the system when it gets its power again.
///
/// [2: PFD-194]
#[test]
fn another_approach_sets_the_minimum_altitude_back() {
    for on in BOTH {
        let (mut crew, _) = crew(on, &[&two_points]);
        crew.choose_with_minimum("RNAV 18");
        let set = crew.set_minimum(4);
        crew.go_to(Cursor::Activate);
        crew.work(&[Act::Enter]);
        crew.work(&[]);
        assert_eq!(crew.minimum_ft(), Some(set));
        // Loading another one is not flying it.
        crew.flight.activate(1);
        crew.load_approach("RNAV Y 36", "OTHER", Cursor::Load);
        crew.work(&[]);
        assert_eq!(crew.minimum_ft(), Some(set));
        crew.load_approach("RNAV Y 36", "OTHER", Cursor::Activate);
        crew.work(&[]);
        assert_eq!(crew.minimum_ft(), None);
        crew.choose_with_minimum("RNAV Y 36");
        let set = crew.set_minimum(4);
        crew.go_to(Cursor::Load);
        crew.work(&[Act::Enter]);
        assert_eq!(crew.minimum_ft(), Some(set));
        for volts in [0.0, 28.0, 28.0] {
            step(&mut crew.flight, None, [volts; 2], &[]);
        }
        assert_eq!(crew.minimum_ft(), None);
    }
}

/// On the flight display it is set for the approach of the plan, or without one for the first that is flown. The
/// aircraft comes to the next approach by itself when it has flown over the airport.
///
/// [2: PRC-112]
#[test]
fn a_minimum_altitude_belongs_to_one_approach() {
    for on in BOTH {
        let (mut crew, _) = crew(on, &[&two_points]);
        let on_the_flight_display = |crew: &mut Crew| {
            for act in [
                Act::Softkey(10),
                Act::LargeFms(20),
                Act::LargeFms(-1),
                Act::SmallFms(1),
            ] {
                crew.work_on(Display::Flight, &[act]);
            }
            crew.work_on(Display::Flight, &[Act::Softkey(10)]);
        };
        on_the_flight_display(&mut crew);
        let set = crew.minimum_ft();
        assert!(set.is_some());
        crew.load_approach("RNAV Y 36", "OTHER", Cursor::Activate);
        crew.work(&[]);
        assert_eq!(crew.minimum_ft(), set);
        crew.load_approach("RNAV 18", "BEGIN", Cursor::Load);
        let airport = crew.legs().iter().position(|name| name == "BBBB");
        crew.flight.activate(airport.unwrap());
        for north in [3.9, 3.95, 4.0, 4.02] {
            crew.flight.at = Some(LatLon::new(north, 0.0));
            crew.work(&[]);
        }
        assert_eq!(crew.flight.goal(), "BEGIN");
        assert_eq!(crew.minimum_ft(), None);
        // Set now, it is for the approach of the plan.
        on_the_flight_display(&mut crew);
        crew.load_approach("RNAV Y 36", "OTHER", Cursor::Activate);
        crew.work(&[]);
        assert_eq!(crew.minimum_ft(), None);
    }
}

/// The flight display has the altitude that the temperature makes of it once the approach is loaded.
///
/// [2: PRC-102]
#[test]
fn a_compensated_minimum_goes_with_the_approach() {
    for on in BOTH {
        let (mut crew, _) = crew(on, &[]);
        // The airport comes from the database, which knows how high it lies.
        crew.open(ProcedureKind::Approach);
        crew.work(&[Act::SmallFms(1)]);
        crew.work(&[Act::SmallFms(2), Act::Enter]);
        crew.pick("RNAV 18");
        crew.pick("BEGIN");
        crew.work(&[Act::SmallFms(2)]);
        crew.go_to(Cursor::MinimumFeet);
        crew.work(&[Act::SmallFms(120)]);
        crew.go_to(Cursor::MinimumCelsius);
        crew.work(&[Act::SmallFms(-30)]);
        crew.go_to(Cursor::Load);
        crew.work(&[Act::Enter]);
        assert!(!crew.is_open());
        let shown = crew
            .flight
            .deck
            .counted
            .instruments
            .minimum
            .shown()
            .unwrap();
        let compensated = shown.compensated.unwrap();
        assert_eq!(compensated.air.unwrap().airport.as_str(), "BBBB");
        assert!(compensated.feet.unwrap() > shown.feet);
    }
}

/// Set for the one that is loaded and not yet flown, and then flown by the option of the window.
#[test]
fn the_minimum_altitude_waits_for_its_approach() {
    for on in BOTH {
        let (mut crew, _) = crew(on, &[&two_points]);
        crew.load_approach("RNAV Y 36", "OTHER", Cursor::Activate);
        crew.choose_with_minimum("RNAV 18");
        let set = crew.set_minimum(2);
        crew.go_to(Cursor::Load);
        crew.work(&[Act::Enter]);
        crew.work(&[]);
        assert_eq!(crew.minimum_ft(), Some(set));
        crew.work(&[Act::Procedures]);
        crew.work(&[Act::Enter]);
        crew.work(&[]);
        assert_eq!(crew.minimum_ft(), Some(set));
    }
}

/// Set for one approach that is loaded, in the place of which the crew flies another one then.
///
/// [2: PFD-194 limit]
#[test]
fn a_minimum_altitude_does_not_go_over_to_another_approach() {
    for on in BOTH {
        let (mut crew, _) = crew(on, &[&two_points]);
        crew.choose_with_minimum("RNAV 18");
        let set = crew.set_minimum(2);
        crew.go_to(Cursor::Load);
        crew.work(&[Act::Enter]);
        assert_eq!(crew.minimum_ft(), Some(set));
        crew.load_approach("RNAV Y 36", "OTHER", Cursor::Activate);
        crew.work(&[]);
        assert_eq!(crew.minimum_ft(), None);
    }
}

impl Crew {
    /// The minimum altitude in force, and the temperature at the end of the plan.
    fn in_force(&self) -> (Option<f64>, Option<i8>) {
        let air = self.flight.deck.counted.plan.destination_air();
        (self.minimum_ft(), air.and_then(|air| air.celsius))
    }

    /// Sets a minimum by the temperature with so many clicks for the height and for the degrees, and goes to the button.
    fn set_by_temperature(&mut self, [feet, celsius]: [i8; 2], button: Cursor) {
        self.work(&[Act::SmallFms(2)]);
        self.go_to(Cursor::MinimumFeet);
        self.work(&[Act::SmallFms(feet)]);
        self.go_to(Cursor::MinimumCelsius);
        self.work(&[Act::SmallFms(celsius)]);
        self.go_to(button);
    }
}

/// What is set on the page for one approach is not shown with another one, and the first has it no more when the crew
/// comes back to that.
///
/// [2: PRC-112]
#[test]
fn a_minimum_altitude_is_not_shown_with_another_approach() {
    for on in BOTH {
        let (mut crew, _) = crew(on, &[&two_points]);
        crew.choose_with_minimum("RNAV 18");
        crew.set_by_temperature([40, -5], Cursor::Load);
        assert_eq!(crew.page_minimum().unwrap().feet, 400);
        for title in ["RNAV Y 36", "RNAV 18"] {
            crew.work(&[Act::LargeFms(-20), Act::Enter]);
            crew.pick(title);
            assert_eq!(crew.page_minimum(), None);
            let air = crew.loading().minimum.unwrap().air.unwrap();
            assert_eq!(air.celsius, None);
            crew.work(&[Act::Clear]);
        }
    }
}

/// The approach that is flown keeps its own while the crew looks at another one, until that is loaded or flown.
///
/// [2: PRC-102 limit] [2: PRC-112 limit]
#[test]
fn a_page_that_is_left_changes_no_minimum_altitude() {
    for on in BOTH {
        for button in [Cursor::Load, Cursor::Activate] {
            let (mut crew, _) = crew(on, &[&two_points]);
            crew.choose_with_minimum("RNAV Y 36");
            crew.set_by_temperature([60, -10], Cursor::Activate);
            assert_eq!(crew.in_force(), (None, None));
            crew.work(&[Act::Enter]);
            crew.work(&[]);
            let own = (Some(600.0), Some(-10));
            assert_eq!(crew.in_force(), own);
            crew.choose_with_minimum("RNAV 18");
            crew.set_by_temperature([90, -20], button);
            assert_eq!(crew.in_force(), own);
            crew.work(&[Act::Clear]);
            crew.work(&[]);
            assert_eq!(crew.in_force(), own);
            // The page of the one that is flown begins with what that has.
            crew.choose_with_minimum("RNAV Y 36");
            assert_eq!(crew.page_minimum().unwrap().feet, 600);
            let air = crew.loading().minimum.unwrap().air.unwrap();
            assert_eq!(air.celsius, Some(-10));
            crew.work(&[Act::Clear]);
            // The temperature is that of the airport, which both have in common.
            crew.choose_with_minimum("RNAV 18");
            assert_eq!(crew.page_minimum(), None);
            crew.set_by_temperature([90, -10], button);
            crew.work(&[Act::Enter]);
            crew.work(&[]);
            assert!(!crew.is_open());
            assert_eq!(crew.in_force(), (Some(900.0), Some(-20)));
        }
    }
}

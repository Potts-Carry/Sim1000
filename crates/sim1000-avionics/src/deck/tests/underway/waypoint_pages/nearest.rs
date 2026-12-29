// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The pages with the nearest waypoints, with the knobs, the softkeys and the menu of the display.

use avionics_base::navdata::{ApproachGuidance, WantedSurface};

use std::iter;

use super::*;
use crate::load_frequency::LoadWindow;
use crate::nearest::Nobody;
use crate::nearest_page::{self, FREQUENCIES, NearestPage, Selected, Sort};
use crate::setup::{NearAirports, North, Setup};
use crate::tuning::Kind;

mod keys;
mod told;

type Place = nearest_page::Cursor;

/// The titles of the group, in the order of the small ring, of the pages that have a list of waypoints.
const NEAREST: [&str; 6] = [
    "Nearest Airports",
    "Nearest Intersections",
    "Nearest NDB",
    "Nearest VOR",
    "Nearest VRP",
    "Nearest User WPTS",
];
const AIRPORTS: usize = 0;
const VORS: usize = 3;

const APT: Act = Act::Softkey(5);
const RNWY: Act = Act::Softkey(6);
const FREQ: Act = Act::Softkey(7);
const APR: Act = Act::Softkey(8);
/// Those of the page with the VORs.
const VOR: Act = Act::Softkey(5);
const ITS_FREQ: Act = Act::Softkey(6);

/// An airport so many nautical miles to the south, with one runway that is long enough.
fn small(place: usize) -> world::Field {
    let ident = std::format!("K{place:02}");
    let mut field = bare(&ident, Site::Land, [-0.1 * place as f64, 0.0]);
    field.runways = world::large().runways;
    field.runways.truncate(1);
    field
}

impl Crew {
    /// Goes from the first page of all to this one of the nearest waypoints.
    fn open_nearest(&mut self, page: usize) {
        self.work(&[]);
        for _ in 0..12 {
            if self.display().title == NEAREST[0] {
                break;
            }
            self.work(&[Act::LargeFms(1)]);
        }
        assert_eq!(self.display().title, NEAREST[0]);
        self.work(&[Act::SmallFms(page as i8)]);
        assert_eq!(self.display().title, NEAREST[page]);
    }

    /// Leaves the page and comes back.
    fn open_anew(&mut self) {
        let title = self.display().title;
        self.work(&[Act::FlightPlan]);
        assert_ne!(self.display().title, title);
        self.work(&[Act::FlightPlan]);
        assert_eq!(self.display().title, title);
    }

    /// With the page of the airports open, of which there are five around the aircraft.
    fn among_airports() -> Self {
        let mut crew = Self::new(&[]);
        crew.world.fields.extend((1..=4).map(small));
        crew.open_nearest(AIRPORTS);
        crew
    }

    fn nearest(&self) -> NearestPage {
        self.display().nearest.unwrap()
    }

    fn selected(&self) -> Selected {
        self.nearest().selected.unwrap()
    }

    /// The waypoint that is selected, and where the cursor stands.
    fn at(&self) -> (String, Option<Place>) {
        let page = self.nearest();
        let ident = self.selected().waypoint.ident;
        let list = page.list;
        let line = list.selected.checked_sub(list.above).unwrap();
        let near = list.lines.unwrap()[line].unwrap();
        assert_eq!(near.ident, ident, "the arrow stands at another one");
        (ident.as_str().to_owned(), page.cursor)
    }

    fn listed(&self) -> Vec<String> {
        let lines = self.nearest().list.lines.unwrap();
        let idents = lines.iter().flatten().map(|near| near.ident);
        idents.map(|ident| ident.as_str().to_owned()).collect()
    }

    /// The airport that is selected.
    fn its(&self) -> AirportFacts {
        match self.selected().facts {
            Some(Facts::Airport(airport)) => airport,
            other => panic!("{other:?}"),
        }
    }

    /// Presses this option of the page menu, counted from the first.
    fn choose_option(&mut self, option: &str) {
        self.work(&[Act::Menu]);
        for _ in 0..12 {
            let menu = self.display().menu.unwrap();
            if menu.chosen() == Some(option) {
                break;
            }
            self.work(&[Act::SmallFms(1)]);
        }
        let menu = self.display().menu.unwrap();
        assert_eq!(menu.chosen(), Some(option));
        self.work(&[Act::Enter]);
    }
}

fn on(ident: &str, cursor: Option<Place>) -> (String, Option<Place>) {
    (ident.to_owned(), cursor)
}

/// [2: WPT-040] [2: SYS-294] [2: SYS-295] [2: SYS-296] [2: SYS-297] [2: SYS-298] [2: SYS-299]
#[test]
fn the_group_has_a_page_for_each_kind_of_waypoint() {
    let sorts = [
        Sort::Airports,
        Sort::Intersections,
        Sort::Ndbs,
        Sort::Vors,
        Sort::VisualPoints,
        Sort::UserPoints,
    ];
    let mut crew = Crew::new(&[]);
    crew.open_nearest(0);
    for (page, sort) in sorts.into_iter().enumerate() {
        assert_eq!(crew.display().title, NEAREST[page]);
        assert_eq!(crew.nearest().sort, sort);
        crew.work(&[Act::SmallFms(1)]);
    }
    // The two pages behind them have nothing yet.
    assert_eq!(crew.display().title, "Nearest Frequencies");
    assert_eq!(crew.display().nearest, None);
}

/// It goes when the last waypoint does, so that the knob leads to other pages again.
#[test]
fn an_empty_list_takes_the_cursor_away() {
    let mut crew = Crew::among_airports();
    crew.work(&[Act::PushFms]);
    assert_eq!(crew.at(), on("K01", Some(Place::Waypoint)));
    crew.flight.at = None;
    crew.work(&[]);
    let page = crew.nearest();
    assert_eq!((page.selected, page.cursor), (None, None));
    crew.work(&[Act::SmallFms(1)]);
    crew.work(&[Act::SmallFms(1)]);
    assert_eq!(crew.display().title, NEAREST[1]);
}

/// Where there is one runway, no frequency and no approach the keys for these are dark, and do nothing.
///
/// [2: WPT-114 invalid]
#[test]
fn a_box_without_a_choice_has_no_cursor() {
    let mut crew = Crew::new(&[]);
    crew.world.fields = std::vec![small(1)];
    crew.open_nearest(AIRPORTS);
    for key in [RNWY, FREQ, APR] {
        crew.work(&[key]);
        assert_eq!(crew.at(), on("K01", None), "{key:?}");
    }
    // Nor is there one in an empty list.
    crew.world.fields.clear();
    crew.open_anew();
    crew.work(&[Act::PushFms, APT]);
    let page = crew.nearest();
    assert_eq!((page.selected, page.cursor), (None, None));
}

/// [2: WPT-048]
#[test]
fn the_enter_key_and_both_rings_go_on_to_the_next_airport() {
    for on_to_the_next in [Act::Enter, Act::LargeFms(1), Act::SmallFms(1)] {
        let mut crew = Crew::among_airports();
        crew.work(&[Act::PushFms]);
        assert_eq!(crew.at(), on("K01", Some(Place::Waypoint)));
        for ident in ["K02", "K03", "K04", "KLSD", "KLSD"] {
            crew.work(&[on_to_the_next]);
            assert_eq!(crew.at(), on(ident, Some(Place::Waypoint)));
        }
    }
    // Without the cursor the key does nothing, and the knob leads to other pages.
    let mut crew = Crew::among_airports();
    crew.work(&[Act::Enter]);
    assert_eq!(crew.at(), on("K01", None));
}

/// It stays though others are nearer, and goes with the page.
///
/// [2: WPT-042]
#[test]
fn the_airport_that_is_selected_stays_until_another_one_is() {
    let mut crew = Crew::among_airports();
    crew.work(&[Act::PushFms, Act::LargeFms(1), Act::PushFms]);
    assert_eq!(crew.at(), on("K02", None));
    // Far in the north, where only the large one is near.
    crew.flight.at = Some(LatLon::new(3.3, 0.0));
    crew.work(&[]);
    assert_eq!(crew.at(), on("K02", None));
    // That one is no longer near.
    assert_eq!(crew.listed(), ["KLSD", "K02"]);
    crew.open_anew();
    assert_eq!(crew.at(), on("KLSD", None));
}

/// The small ones have a runway of 3,901 feet, and the large one has a longer one too.
///
/// [2: WPT-049] [2: WPT-117]
#[test]
fn the_page_has_the_airports_that_the_crew_wants() {
    let mut crew = Crew::among_airports();
    let wants = |crew: &mut Crew, surface, runway_ft| {
        crew.flight.deck.take_setup(Setup {
            near_airports: NearAirports { surface, runway_ft },
            ..Setup::default()
        });
        crew.work(&[]);
    };
    let all = ["K01", "K02", "K03", "K04", "KLSD"];
    assert_eq!(crew.listed(), all);
    wants(&mut crew, WantedSurface::HardOnly, 3_902);
    assert_eq!(crew.listed(), ["KLSD"]);
    wants(&mut crew, WantedSurface::HardOnly, 3_901);
    assert_eq!(crew.listed(), all);
    // The one that is selected stays until the page is left.
    crew.work(&[Act::PushFms, Act::LargeFms(1)]);
    wants(&mut crew, WantedSurface::HardOnly, 3_902);
    assert_eq!(crew.listed(), ["K02", "KLSD"]);
    assert_eq!(crew.at().0, "K02");
    crew.open_anew();
    assert_eq!(crew.listed(), ["KLSD"]);
    crew.open_nearest(AIRPORTS);
    wants(&mut crew, WantedSurface::WaterOnly, 0);
    crew.open_anew();
    assert_eq!(crew.nearest().list.lines, Err(Nobody::NoneNear));
}

/// [2: WPT-114 normal]
#[test]
fn the_small_ring_alone_turns_to_another_runway() {
    let mut crew = Crew::new(&[]);
    crew.open_nearest(AIRPORTS);
    let runway = |crew: &Crew| crew.its().runway.unwrap().ends[0].as_str().to_owned();
    assert_eq!(
        (crew.at().0, runway(&crew)),
        (String::from("KLSD"), String::from("01"))
    );
    crew.work(&[RNWY, Act::LargeFms(1), Act::Enter]);
    assert_eq!(runway(&crew), "01");
    crew.work(&[Act::SmallFms(1)]);
    assert_eq!(runway(&crew), "15");
    crew.work(&[Act::SmallFms(1), Act::Enter]);
    assert_eq!(
        (runway(&crew), crew.at()),
        (String::from("15"), on("KLSD", Some(Place::Runway)))
    );
    crew.work(&[Act::SmallFms(-3)]);
    assert_eq!(runway(&crew), "01");
    // Another airport begins with its own first one.
    let mut second = small(6);
    second.runways = world::large().runways;
    crew.world.fields.push(second);
    crew.work(&[Act::SmallFms(1)]);
    assert_eq!(runway(&crew), "15");
    crew.open_anew();
    crew.work(&[RNWY, Act::SmallFms(1), APT, Act::SmallFms(1)]);
    assert_eq!(
        (crew.at().0, runway(&crew)),
        (String::from("K06"), String::from("01"))
    );
}

/// The one at the top may change before the crew touches the page, and not under its hand.
///
/// [2: WPT-042 normal]
#[test]
fn a_cursor_holds_the_waypoint_on_which_it_stands() {
    for (hand, stays) in [(&[][..], "K04"), (&[Act::PushFms], "K01"), (&[RNWY], "K04")] {
        let mut crew = Crew::among_airports();
        crew.work(hand);
        assert_eq!(crew.at().0, "K01");
        crew.flight.at = Some(LatLon::new(-0.4, 0.0));
        crew.work(&[]);
        assert_eq!(crew.at().0, stays, "{hand:?}");
    }
}

/// What is at the cursor is in sight, and the cursor goes with the airport.
///
/// [2: WPT-043 limit]
#[test]
fn the_boxes_show_the_line_at_the_cursor() {
    let mut crew = Crew::new(&[]);
    crew.world.fields[0].frequencies = frequencies(7);
    let ways = (1..=6).map(|_| ("VOR 15", ApproachGuidance::Vor));
    crew.world.fields[0].approaches = Some(ways.collect());
    crew.world.fields.push(small(6));
    crew.open_nearest(AIRPORTS);
    let sight = |crew: &Crew| {
        let sent = crew.its();
        let lines = sent.frequencies.iter().flatten().count();
        (sent.above, lines, crew.selected().approaches.unwrap().above)
    };
    assert_eq!(sight(&crew), (0, 7, 0));
    crew.work(&[FREQ, Act::LargeFms(2)]);
    assert_eq!(sight(&crew), (0, 7, 0));
    crew.work(&[Act::SmallFms(1)]);
    assert_eq!(sight(&crew).0, 1);
    crew.work(&[Act::LargeFms(9)]);
    assert_eq!(crew.at().1, Some(Place::Frequency(6)));
    assert_eq!(sight(&crew).0, 7 - FREQUENCIES);
    crew.work(&[Act::SmallFms(-3)]);
    assert_eq!(sight(&crew).0, 3);
    crew.work(&[APR, Act::LargeFms(4)]);
    assert_eq!((crew.at().1, sight(&crew).2), (Some(Place::Approach(4)), 1));
    // The other airport begins with its first lines.
    crew.work(&[APT, Act::LargeFms(1)]);
    assert_eq!(crew.at().0, "K06");
    assert_eq!(crew.its().above, 0);
}

/// A frequency goes to a radio as from the page of the airport.
///
/// [2: CNS-062] [2: CNS-084]
#[test]
fn a_frequency_is_loaded_into_the_field_that_is_chosen() {
    let (com, nav) = (UnitKind::Com, UnitKind::Nav);
    let talk = (Kind::Com, 125_300);
    let landing = (Kind::Nav, 108_900);
    let range = (Kind::Nav, 117_800);
    let had = [Some(108_000), Some(109_000)];
    for (page, key, place, (kind, khz), clicks, to) in [
        (AIRPORTS, FREQ, 1, talk, 0, (com, 1, [None, Some(125_300)])),
        (
            AIRPORTS,
            FREQ,
            2,
            landing,
            0,
            (nav, 1, [None, Some(108_900)]),
        ),
        (
            AIRPORTS,
            FREQ,
            2,
            landing,
            1,
            (nav, 2, [Some(108_900), had[1]]),
        ),
        (
            VORS,
            ITS_FREQ,
            0,
            range,
            -1,
            (nav, 1, [Some(117_800), had[0]]),
        ),
        (VORS, ITS_FREQ, 0, range, 2, (nav, 2, [None, Some(117_800)])),
    ] {
        let mut crew = Crew::new(&[]);
        crew.open_nearest(page);
        crew.work(&[key, Act::LargeFms(place), Act::Enter]);
        let window = crew.display().load.unwrap();
        assert_eq!((window.kind, window.khz), (kind, khz));
        assert_eq!(Some(window), LoadWindow::of(khz));
        assert_eq!(crew.asks(), []);
        crew.work(&[Act::SmallFms(clicks), Act::Enter]);
        assert_eq!(crew.asks(), [to]);
        assert_eq!(crew.display().load, None);
        crew.work(&[]);
        assert_eq!(crew.asks(), []);
        let place = Place::Frequency(usize::from(place.unsigned_abs()));
        assert_eq!(crew.at().1, Some(place));
    }
}

/// One in the list that no radio has goes nowhere.
///
/// [2: CNS-062 invalid]
#[test]
fn a_frequency_that_no_radio_has_is_not_loaded() {
    let mut crew = Crew::new(&[]);
    crew.world.fields[0].frequencies[0].khz = 257_800;
    crew.open_nearest(AIRPORTS);
    crew.work(&[FREQ, Act::Enter]);
    assert_eq!(crew.display().load, None);
    assert_eq!(crew.at(), on("KLSD", Some(Place::Frequency(0))));
}

/// [2: FPL-034 normal]
#[test]
fn the_direct_to_key_takes_the_waypoint_that_is_selected() {
    let mut crew = Crew::among_airports();
    crew.work(&[Act::PushFms, Act::LargeFms(2)]);
    crew.work(&[Act::DirectTo]);
    let window = *crew.display().direct().unwrap();
    assert_eq!(window.found.unwrap().waypoint.ident, *"K03");
}

/// A page that is opened anew begins with the nearest, without the cursor.
///
/// [2: WPT-114 normal]
#[test]
fn nothing_stays_when_a_page_is_left() {
    let mut crew = Crew::among_airports();
    crew.work(&[Act::PushFms, Act::LargeFms(3)]);
    assert_eq!(crew.at(), on("K04", Some(Place::Waypoint)));
    crew.open_anew();
    assert_eq!(crew.at(), on("K01", None));
}

/// The cursor flashes, but the list and what is told of the waypoint do not.
#[test]
fn the_cursor_is_dark_in_every_second_half_second() {
    let mut crew = Crew::among_airports();
    crew.work(&[Act::PushFms]);
    let dark: Vec<_> = iter::repeat_with(|| {
        crew.work(&[]);
        assert_eq!(crew.at(), on("K01", Some(Place::Waypoint)));
        crew.nearest().is_dark
    })
    .take(20)
    .collect();
    assert!(dark.contains(&true) && dark.contains(&false));
}

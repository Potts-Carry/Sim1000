// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the pages tell of the waypoint that is selected, and why there is none.

use avionics_base::navdata::NavDbError;

use super::*;
use crate::nearest::{MOST, Nobody};
use crate::nearest_page::{APPROACHES, LINES};
use crate::user_points::{Comment, Radial, Reference, UserPoint, UserPoints};
use crate::waypoint::tests::Few;

/// The words of the selected waypoint: its name, its city and its region.
fn words(crew: &Crew) -> [String; 3] {
    let waypoint = crew.selected().waypoint;
    [&*waypoint.name, &*waypoint.city, &*waypoint.region].map(str::to_owned)
}

/// [2: WPT-070]
#[test]
fn a_list_has_twenty_five_waypoints_within_two_hundred_miles() {
    let mut crew = Crew::new(&[]);
    // Three miles from one another, and one beyond the reach.
    crew.world.navaids.clear();
    let fix = |place: usize| {
        let ident = std::format!("FIX{place:02}");
        at(&ident, PointKind::Fix, [-0.05 * place as f64, 0.0])
    };
    crew.world.others = (1..=30).rev().map(fix).collect();
    crew.open_nearest(1);
    let page = crew.nearest();
    assert_eq!((page.list.all, MOST), (25, 25));
    assert_eq!(crew.listed().len(), LINES);
    assert_eq!(crew.listed()[0], "FIX01");
    assert_eq!(crew.at(), on("FIX01", None));
    let ways = page.list.lines.unwrap().map(|near| near.unwrap().way);
    let far = ways.map(|way| way.distance_nm.unwrap());
    assert!(far.is_sorted());
    assert!((far[0] - 3.0).abs() < 0.01, "{far:?}");
    // To the south, where magnetic north lies ten degrees to the east.
    assert!((ways[0].bearing.unwrap().0 - 170.0).abs() < 1e-6);
    crew.work(&[Act::PushFms, Act::LargeFms(24)]);
    assert_eq!(crew.at(), on("FIX25", Some(Place::Waypoint)));

    let mut alone = Crew::new(&[]);
    alone.world.others = std::vec![at("FAR", PointKind::Fix, [-3.4, 0.0])];
    alone.open_nearest(1);
    let page = alone.nearest();
    assert_eq!(page.list.lines, Err(Nobody::NoneNear));
    assert_eq!(page.selected, None);
}

/// The radial on which a waypoint of the crew lies is counted from the north of its station, whatever is set.
///
/// [2: SYS-448]
#[test]
fn the_ways_of_the_list_count_from_the_north_that_is_set() {
    let mut points = UserPoints::default();
    assert!(points.add(UserPoint {
        ident: Ident::new("POND").unwrap(),
        at: LatLon::new(0.9, 0.0),
        reference: Reference::Place,
        comment: Comment::default(),
        is_temporary: false,
    }));
    let seen = |page, north| {
        let mut crew = Crew::new(&[]);
        crew.flight.deck.take_user_points(&points);
        crew.open_nearest(page);
        let mut setup = *crew.flight.deck.setup();
        setup.units.north = north;
        crew.flight.deck.take_setup(setup);
        crew.work(&[]);
        let first = crew.nearest().list.lines.unwrap()[0].unwrap();
        let selected = crew.selected();
        let of_the_list = first.way.bearing.unwrap().0;
        (of_the_list, selected.references[0], selected.facts)
    };
    for page in [1, 2, 5] {
        let [magnetic, by_true] = [North::Magnetic, North::True].map(|north| seen(page, north));
        // Magnetic north lies ten degrees to the east of the aircraft.
        let turned = wrap_360(by_true.0 - magnetic.0);
        assert!((turned - 10.0).abs() < 1e-6, "{page} {turned}");
        assert_eq!(magnetic.1, by_true.1);
        assert_eq!(magnetic.1.is_some(), page == 5);
        // The airport beside a beacon is told from there.
        let beside = |facts: Option<Facts>| match facts {
            Some(Facts::Navaid { airport, .. }) => airport.and_then(|airport| airport.way.bearing),
            _ => None,
        };
        let [magnetic, by_true] = [magnetic.2, by_true.2].map(beside);
        assert_eq!(magnetic.is_some(), page == 2);
        assert_eq!(magnetic.is_some(), magnetic != by_true);
    }
}

/// The page of the airports has room for fewer lines. What is not in sight is not told to the display.
///
/// [2: WPT-043 normal]
#[test]
fn an_airport_is_told_with_all_its_boxes() {
    let mut crew = Crew::new(&[]);
    crew.world.fields.extend((6..=12).map(small));
    let ways = [
        ("ILS 33", ApproachGuidance::Ils),
        ("RNAV 15", ApproachGuidance::Lpv),
    ];
    crew.world.fields[0].approaches = Some(ways.to_vec());
    crew.open_nearest(AIRPORTS);
    assert_eq!(crew.listed(), ["KLSD", "K06", "K07", "K08", "K09"]);
    assert_eq!(words(&crew), ["Lake Side", "Lakes", "N CEN USA"]);
    assert_eq!(crew.selected().waypoint.elevation_ft(), Some(833.0));
    let airport = crew.its();
    assert_eq!((airport.runway.unwrap().all, airport.all), (2, 3));
    let approaches = crew.selected().approaches.unwrap();
    // The departure is none.
    assert_eq!((approaches.all, APPROACHES), (2, 4));
    let shown = approaches.lines.iter().flatten();
    let shown: Vec<_> = shown
        .map(|way| (way.title.as_str().to_owned(), way.guidance))
        .collect();
    let ways = ways.map(|(title, guidance)| (title.to_owned(), guidance));
    assert_eq!(shown, ways);
    // Of the next one the database does not say how it can be approached.
    crew.work(&[Act::PushFms, Act::LargeFms(1)]);
    assert_eq!(crew.at().0, "K06");
    assert_eq!(crew.selected().approaches, None);
    assert_eq!(crew.its().all, 0);
}

/// A database that may lack some does not say that there are none.
///
/// [2: WPT-116 normal]
#[test]
fn an_airport_without_approaches_is_told_only_when_all_are_known() {
    let ils = ("ILS 33", ApproachGuidance::Ils);
    for (ways, knows_all_ways, all) in [
        (Vec::new(), true, Some(0)),
        (Vec::new(), false, None),
        (std::vec![ils], false, Some(1)),
    ] {
        let mut crew = Crew::new(&[]);
        crew.world.fields[0].approaches = Some(ways);
        crew.world.knows_all_ways = knows_all_ways;
        crew.open_nearest(AIRPORTS);
        let list = crew.selected().approaches;
        assert_eq!(list.map(|list| list.all), all);
    }
}

/// [2: WPT-115 normal] [2: WPT-071 normal] [2: WPT-072 normal] [2: WPT-073 normal] [2: WPT-074 normal]
#[test]
fn each_page_tells_of_its_waypoint_what_the_database_has() {
    let mut crew = Crew::new(&[]);
    crew.open_nearest(1);
    assert_eq!(crew.at().0, "HORRO");
    let Some(Facts::Intersection(Some(range))) = crew.selected().facts else {
        panic!("{:?}", crew.selected().facts);
    };
    assert_eq!(range.waypoint.ident, *"TOP");
    assert_eq!(range.waypoint.khz(), Some(117_800));

    crew.work(&[Act::SmallFms(1)]);
    assert_eq!(
        (crew.at().0, words(&crew)[1].as_str()),
        (String::from("TO"), "Lakes")
    );
    let class = |crew: &Crew| match crew.selected().facts {
        Some(Facts::Navaid {
            class,
            variation_deg,
            ..
        }) => (class, variation_deg),
        other => panic!("{other:?}"),
    };
    assert_eq!(class(&crew).0, Some(StationClass::Locator));
    assert_eq!(crew.selected().waypoint.khz(), Some(521));

    crew.work(&[Act::SmallFms(1)]);
    assert_eq!(
        (crew.at().0, words(&crew)[1].as_str()),
        (String::from("TOP"), "Tops")
    );
    let [there, _] = EAST_DEG;
    assert_eq!(class(&crew), (Some(StationClass::Low), Some(there)));
    assert_eq!(crew.selected().waypoint.khz(), Some(117_800));

    crew.work(&[Act::SmallFms(1)]);
    assert_eq!(
        (crew.at().0, words(&crew)[0].as_str()),
        (String::from("AADIV"), "Old Mill")
    );
}

/// [2: WPT-115 normal] [2: WPT-075 normal]
#[test]
fn a_waypoint_of_the_crew_has_its_comment_and_a_navaid() {
    let mut crew = Crew::new(&[]);
    let mut points = UserPoints::default();
    let own = |ident: &str, north: f64, comment: &str| UserPoint {
        ident: Ident::new(ident).unwrap(),
        at: LatLon::new(north, 0.0),
        reference: Reference::Place,
        comment: Comment::new(comment).unwrap(),
        is_temporary: false,
    };
    assert!(points.add(own("POND", 0.9, "Our pond")));
    crew.flight.deck.take_user_points(&points);
    crew.open_nearest(5);
    assert_eq!(crew.at(), on("POND", None));
    assert_eq!(words(&crew)[0], "Our pond");
    let selected = crew.selected();
    assert_eq!(selected.facts, None);
    let from = selected.references[0].unwrap();
    assert_eq!(from.waypoint.ident, *"TOP");
    // South of the VOR, by the magnetic north there.
    let [there, _] = EAST_DEG;
    assert!((from.way.bearing.unwrap().0 - (180.0 - there)).abs() < 1e-6);
    assert!((from.way.distance_nm.unwrap() - 6.0).abs() < 0.01);
    // Farther than any list goes there is none.
    crew.world.navaids.clear();
    crew.open_anew();
    assert_eq!(crew.selected().references, [None; 2]);
}

/// As the crew has told where it is, and not by the nearest VOR. The database need not have those any more.
///
/// [2: WPT-082] [2: WPT-115 normal]
#[test]
fn a_waypoint_of_the_crew_has_the_references_that_it_was_told_from() {
    let radial = |ident: &str, place: [f64; 2], tenths| Radial {
        ident: Ident::new(ident).unwrap(),
        kind: PointKind::Vor,
        at: LatLon::new(place[0], place[1]),
        tenths,
    };
    let (one, other) = (
        radial("ONE", [0.9, 1.0], 2_600),
        radial("TWO", [2.9, 0.0], 0),
    );
    for (reference, wanted) in [
        (
            Reference::Distance(Some((one, 123))),
            [Some(("ONE", 260.0, 12.3)), None],
        ),
        // How far these are is measured.
        (
            Reference::Radials([one, other]),
            [Some(("ONE", 260.0, 60.0)), Some(("TWO", 0.0, 120.1))],
        ),
        (Reference::Place, [Some(("TOP", 160.0, 6.0)), None]),
        (Reference::Distance(None), [Some(("TOP", 160.0, 6.0)), None]),
    ] {
        let mut crew = Crew::new(&[]);
        let mut points = UserPoints::default();
        assert!(points.add(UserPoint {
            ident: Ident::new("POND").unwrap(),
            at: LatLon::new(0.9, 0.0),
            reference,
            comment: Comment::EMPTY,
            is_temporary: false,
        }));
        crew.flight.deck.take_user_points(&points);
        crew.open_nearest(5);
        for (its, wanted) in crew.selected().references.iter().zip(wanted) {
            assert_eq!(its.is_some(), wanted.is_some());
            let Some((beside, (ident, bearing, nm))) = its.as_ref().zip(wanted) else {
                continue;
            };
            assert_eq!(beside.waypoint.ident, *ident);
            assert!((beside.way.bearing.unwrap().0 - bearing).abs() < 0.05);
            assert!(
                (beside.way.distance_nm.unwrap() - nm).abs() < 0.1,
                "{ident}"
            );
        }
    }
}

/// [2: WPT-076 normal]
#[test]
fn a_page_says_why_its_list_is_empty() {
    let mut crew = Crew::new(&[]);
    crew.open_nearest(5);
    let page = crew.nearest();
    assert_eq!(page.list.lines, Err(Nobody::NoneNear));
    assert_eq!((page.selected, page.cursor), (None, None));

    let mut lost = Crew::new(&[]);
    lost.flight.at = None;
    lost.open_nearest(AIRPORTS);
    assert_eq!(lost.nearest().list.lines, Err(Nobody::NoPosition));

    let mut broken = Crew::new(&[]);
    broken.broken = Some(Failing(Few(Vec::new()), 0, NavDbError::Unreadable));
    broken.open_nearest(VORS);
    assert_eq!(broken.nearest().list.lines, Err(Nobody::Unreadable));
}

/// What stands at the selected waypoint is not that of another one, and what may have more says so.
#[test]
fn an_entry_that_cannot_be_read_is_told() {
    // The nearest VOR of an intersection.
    let mut crew = Crew::new(&[]);
    crew.world.unread = Some("TOP");
    crew.open_nearest(1);
    let selected = crew.selected();
    assert_eq!((selected.facts, selected.is_unreadable), (None, true));
    // One of the list itself.
    crew.work(&[Act::SmallFms(2)]);
    assert!(crew.nearest().list.may_lack);
    assert_eq!(crew.at().0, "BVO");
    // The nearest airport is another box, and is not on the page.
    crew.world.unread = Some("KLSD");
    crew.work(&[Act::SmallFms(-1)]);
    assert_eq!(crew.at().0, "TO");
}

/// Two other navaids have the name of the one that the database no longer has. The list was made before that.
#[test]
fn a_waypoint_that_is_gone_is_not_told_as_a_namesake() {
    let mut crew = Crew::new(&[]);
    // The other beacon is so near that it stands in the list too.
    let far = crew.world.navaids.last_mut().unwrap();
    assert_eq!((&*far.0.ident, far.0.kind), ("TO", PointKind::Ndb));
    far.0.at = LatLon::new(2.0, 0.0);
    crew.open_nearest(2);
    let before = crew.selected().waypoint;
    crew.work(&[Act::PushFms, Act::LargeFms(1)]);
    assert_ne!(crew.selected().waypoint.at, before.at);
    crew.world.navaids.retain(|navaid| navaid.0.at != before.at);
    crew.work(&[Act::LargeFms(-1)]);
    assert_eq!(crew.at().0, "TO");
    let waypoint = crew.selected().waypoint;
    assert_eq!((waypoint.kind, waypoint.at), (before.kind, before.at));
    assert_eq!((before.khz(), waypoint.khz()), (Some(521), None));
}

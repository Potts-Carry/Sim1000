// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The lines of each group, the way of the cursor through them, and the lists.

use super::*;

/// A line of the window: its name, what stands in its two fields, and whether the crew can set it.
type Said = (&'static str, &'static str, &'static str, bool);

const MAP: [Said; 15] = [
    ("Orientation", "North up", "", true),
    ("North Up Above", "Off", "1000NM", true),
    ("Terrain Display", "Off", "1000NM", false),
    ("Topo Scale", "Off", "", false),
    ("Point Obstacle", "Off", "10NM", false),
    ("Wire Obstacle", "Off", "10NM", false),
    ("Auto Zoom", "Off", "All", true),
    ("> Max Look FWD", "", "30min", true),
    ("> Min Look FWD", "", "5min", true),
    ("> Time Out", "", "0min", true),
    ("Track Vector", "Off", "60 sec", true),
    ("Select ALT Arc", "Off", "", true),
    ("Wind Vector", "Off", "", true),
    ("Fuel Range (RSV)", "Off", "0+45", true),
    ("Field of View", "Off", "", false),
];
const LAND: [Said; 12] = [
    ("User Waypoint", "On", "25NM", true),
    ("Freeway", "Off", "50NM", false),
    ("National Highway", "Off", "15NM", false),
    ("Local Highway", "Off", "2.5NM", false),
    ("Local Road", "Off", "4NM", false),
    ("Railroad", "Off", "7.5NM", false),
    ("Large City", "Off", "100NM", false),
    ("Medium City", "Off", "50NM", false),
    ("Small City", "Off", "25NM", false),
    ("State/Province", "Off", "400NM", false),
    ("River/Lake", "Off", "75NM", false),
    ("LAT/LON", "Off", "1NM", false),
];
const AVIATION: [Said; 14] = [
    ("Large Airport", "On", "100NM", true),
    ("Medium Airport", "On", "50NM", true),
    ("Small Airport", "On", "25NM", true),
    ("Taxi Diagram", "Off", "1.5NM", false),
    ("Runway Extension", "Off", "7.5NM", true),
    ("Missed APPR", "On", "", true),
    ("INT", "Off", "25NM", true),
    ("NDB", "On", "25NM", true),
    ("VOR", "On", "50NM", true),
    ("> Compass Rose", "On", "", true),
    ("VRP", "On", "25NM", true),
    ("TFR", "Off", "250NM", false),
    ("VNAV Constraints", "On", "1000NM", true),
    ("> Show All", "Off", "", true),
];
const AIRSPACE: [Said; 8] = [
    ("Smart Airspace", "Off", "", false),
    ("Airspace ALT LBL", "Off", "", false),
    ("CL B/TMA/AWY", "Off", "50NM", false),
    ("CL C/CTA", "Off", "50NM", false),
    ("CL A/D", "Off", "10NM", false),
    ("Restricted", "Off", "50NM", false),
    ("MOA (Military)", "Off", "50NM", false),
    ("Other", "Off", "50NM", false),
];
const AIRWAYS: [Said; 2] = [
    ("Low ALT Airways", "Off", "50NM", true),
    ("High ALT Airways", "Off", "50NM", true),
];
const WEATHER: [Said; 5] = [
    ("NEXRAD", "Off", "", true),
    ("METAR", "Off", "", true),
    ("Lightning", "Off", "", true),
    ("Cloud Tops", "Off", "", true),
    ("WX Legend", "Off", "", true),
];
const TRAFFIC: [Said; 4] = [
    ("Traffic", "Off", "", true),
    ("Traffic Mode", "All Traffic", "", true),
    ("ALT Mode", "NORMAL", "", true),
    ("Motion Vector", "Off", "", true),
];
const GROUPS: [(&str, &[Said]); 7] = [
    ("Map", &MAP),
    ("Land", &LAND),
    ("Aviation", &AVIATION),
    ("Airspace", &AIRSPACE),
    ("Airways", &AIRWAYS),
    ("Weather", &WEATHER),
    ("Traffic", &TRAFFIC),
];

/// Each line of every group stands in its place, and what the maps do not show is subdued there.
///
/// [2: MAP-294]
#[test]
fn every_group_has_its_lines_in_their_order() {
    let mut flight = opened();
    for (group, wanted) in GROUPS {
        let shown = window(&flight).unwrap();
        assert_eq!(shown.group.name(), group);
        let lines = shown.lines.into_iter().flatten().map(|line| {
            let name = if line.is_indented { "> " } else { "" };
            let name = format!("{name}{}", line.name);
            let fields = [line.word, line.value].map(written);
            (name, fields, line.is_available)
        });
        let wanted = wanted.iter().map(|(name, word, value, is_there)| {
            let fields = [String::from(*word), String::from(*value)];
            (String::from(*name), fields, *is_there)
        });
        assert_eq!(lines.collect::<Vec<_>>(), wanted.collect::<Vec<_>>());
        flight.work_on(ON, &[Act::SmallFms(1)]);
    }
}

/// The large knob goes from field to field over every line that can be set and over no other, and `ENT` takes what the
/// small one has chosen and goes on. The push leads back to the map.
///
/// [2: MAP-190] [2: MAP-294]
#[test]
fn the_knobs_go_through_every_field_that_can_be_set() {
    for (number, (_, wanted)) in (0..).zip(GROUPS) {
        let there = |(name, word, value, is_there): &Said| {
            let name = String::from(name.trim_start_matches("> "));
            let fields = [(SettingPart::Word, *word), (SettingPart::Value, *value)];
            let fields = fields
                .into_iter()
                .filter(|(_, said)| *is_there && !said.is_empty());
            fields
                .map(|(part, _)| (name.clone(), part))
                .collect::<Vec<_>>()
        };
        let wanted: Vec<_> = wanted.iter().flat_map(there).collect();
        let at = |flight: &Flight| {
            let lines = window(flight).unwrap().lines.into_iter().flatten();
            let mut at = lines.filter_map(|line| Some((String::from(line.name), line.cursor?)));
            (at.next(), at.next())
        };
        for key in [Act::LargeFms(1), Act::Enter] {
            let mut flight = opened();
            flight.work_on(ON, &[Act::SmallFms(number), Act::Enter]);
            for field in &wanted {
                assert_eq!(at(&flight), (Some(field.clone()), None), "{key:?}");
                flight.work_on(ON, &[key]);
            }
            // Behind the last one there is none, and before the first is the group.
            assert_eq!(at(&flight).0.as_ref(), wanted.last());
            flight.work_on(ON, &[Act::LargeFms(-128)]);
            assert!(window(&flight).unwrap().is_on_group);
            assert_eq!(flight.deck.setup().map, MapSetup::default());
        }
        let mut flight = opened();
        flight.work_on(ON, &[Act::SmallFms(number), Act::Enter]);
        for _ in &wanted {
            // Of a switch that is on, and of one that is off, one of the two is something else;
            // groups whose defaults all sit at index zero move forward with `+1`.
            let step = if number >= 5 { 1 } else { -1 };
            flight.work_on(ON, &[Act::SmallFms(step), Act::Enter]);
        }
        let is_changed = flight.deck.setup().map != MapSetup::default();
        assert_eq!(is_changed, !wanted.is_empty());
        flight.work_on(ON, &[Act::PushFms]);
        assert_eq!(window(&flight), None);
        assert_eq!(flight.right().page, "Navigation Map");
    }
}

/// The first click opens the list and chooses the next group. Those for which the maps have nothing stand in it and are
/// passed over.
///
/// [2: MAP-187] [2: MAP-293, MAP-294]
#[test]
fn a_group_is_chosen_from_a_list() {
    let mut flight = opened();
    assert_eq!(list(&flight), None);
    let names = [
        "Map", "Land", "Aviation", "Airspace", "Airways", "Weather", "Traffic", "(VSD)",
    ];
    for name in [
        "Land", "Aviation", "Airspace", "Airways", "Weather", "Traffic", "Traffic",
    ] {
        flight.work_on(ON, &[Act::SmallFms(1)]);
        let (seen, lit) = list(&flight).unwrap();
        assert_eq!((seen, lit.as_str()), (names.map(String::from).into(), name));
        assert_eq!(window(&flight).unwrap().group.name(), name);
    }
    // The large knob goes through it too, and what is not confirmed is lost.
    flight.work_on(ON, &[Act::LargeFms(-2)]);
    assert_eq!(list(&flight).unwrap().1, "Airways");
    flight.work_on(ON, &[Act::Clear]);
    let shown = window(&flight).unwrap();
    assert_eq!((shown.group, shown.list), (SettingGroup::Map, None));
    assert!(shown.is_on_group);
    flight.work_on(ON, &[Act::SmallFms(2), Act::Enter]);
    let shown = window(&flight).unwrap();
    assert_eq!((shown.group, shown.list), (SettingGroup::Aviation, None));
    assert_eq!(lines(&flight)[0].2, Some(SettingPart::Word));
}

/// The list has the ranges from one nautical mile to the longest that can be set. More than have room are seen part by
/// part. Either knob goes through it, `CLR` closes it without a change and `ENT` with it.
///
/// [2: MAP-293]
#[test]
fn a_range_is_chosen_from_a_list() {
    let mut flight = opened();
    flight.work_on(ON, &[Act::SmallFms(2), Act::Enter]);
    go_to(&mut flight, "INT");
    flight.work_on(ON, &[Act::LargeFms(1)]);
    assert_eq!(list(&flight), None);
    let longest = |flight: &Flight| flight.deck.setup().map.symbols.intersection.longest;
    flight.work_on(ON, &[Act::SmallFms(-1)]);
    let all = [
        "1NM", "1.5NM", "2.5NM", "4NM", "5NM", "7.5NM", "10NM", "15NM", "25NM", "40NM",
    ];
    let seen = |from: usize, lit: &str| {
        let seen = all.iter().skip(from).take(MOST_CHOICES);
        Some((seen.copied().map(String::from).collect(), String::from(lit)))
    };
    assert_eq!(list(&flight), seen(2, "15NM"));
    flight.work_on(ON, &[Act::LargeFms(-3)]);
    assert_eq!(list(&flight), seen(0, "5NM"));
    let shown = window(&flight).unwrap().list.unwrap();
    assert_eq!((shown.above, shown.all), (0, all.len()));
    assert_eq!(shown.field, Some((6, SettingPart::Value)));
    flight.work_on(ON, &[Act::Clear]);
    assert_eq!((list(&flight), longest(&flight)), (None, MapRange::FIRST));
    // It ends at both ends.
    flight.work_on(ON, &[Act::SmallFms(-128)]);
    assert_eq!(list(&flight), seen(0, "1NM"));
    flight.work_on(ON, &[Act::LargeFms(127)]);
    assert_eq!(list(&flight), seen(2, "40NM"));
    flight.work_on(ON, &[Act::Enter]);
    assert_eq!(list(&flight), None);
    assert_eq!(longest(&flight).figure(), 40.0);
    // Which way is up has one too, and a switch has none.
    let mut flight = opened();
    flight.work_on(ON, &[Act::Enter, Act::SmallFms(1)]);
    let ways = ["North up", "Track up", "HDG up"].map(String::from);
    assert_eq!(list(&flight), Some((ways.into(), "Track up".into())));
    flight.work_on(ON, &[Act::Clear, Act::LargeFms(1), Act::SmallFms(1)]);
    assert_eq!((lines(&flight)[1].1, list(&flight)), ("On", None));
}

/// Weather and Traffic settings groups mutate `MapSetup` directly (`TFC-133..136`).
#[test]
fn weather_and_traffic_groups_update_map_setup() {
    let mut flight = opened();
    // Group 5 is Weather: toggle NEXRAD and WX Legend on.
    flight.work_on(ON, &[Act::SmallFms(5), Act::Enter]);
    assert_eq!(window(&flight).unwrap().group, SettingGroup::Weather);
    flight.work_on(ON, &[Act::SmallFms(1), Act::Enter]); // NEXRAD On -> METAR
    flight.work_on(ON, &[Act::LargeFms(3), Act::SmallFms(1), Act::Enter]); // WX Legend On
    let wx = flight.deck.setup().map.weather;
    assert!(wx.nexrad && !wx.metar && !wx.lightning && !wx.cloud_tops && wx.wx_legend);

    // Return to group selector and open Traffic (group 6).
    let mut flight = opened();
    flight.work_on(ON, &[Act::SmallFms(6), Act::Enter]);
    assert_eq!(window(&flight).unwrap().group, SettingGroup::Traffic);
    flight.work_on(ON, &[Act::SmallFms(1), Act::Enter]); // Traffic On -> Traffic Mode
    flight.work_on(ON, &[Act::SmallFms(2), Act::Enter]); // TA Only -> ALT Mode
    flight.work_on(ON, &[Act::SmallFms(1), Act::Enter]); // Above -> Motion Vector
    flight.work_on(ON, &[Act::SmallFms(2), Act::Enter]); // REL
    let tfc = flight.deck.setup().map.traffic;
    assert!(tfc.overlay_on);
    assert_eq!(tfc.filter, crate::traffic::TrafficFilter::TaOnly);
    assert_eq!(tfc.altitude, crate::traffic::AltitudeMode::Above);
    assert_eq!(tfc.vectors, crate::traffic::VectorMode::Relative);
}

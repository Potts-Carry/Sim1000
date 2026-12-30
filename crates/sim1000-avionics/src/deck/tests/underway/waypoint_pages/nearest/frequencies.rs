// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Tests for the `NRST - Nearest Frequencies` page.

use avionics_base::navdata::{AirportFrequency, FrequencyUse, PlaceName, PointKind};

use super::*;
use crate::nearest_page::{FREQ_SHOWN, FreqSection, FreqService};

const ARTCC_KEY: Act = Act::Softkey(5);
const FSS_KEY: Act = Act::Softkey(6);
const WX_KEY: Act = Act::Softkey(7);
const FREQ_PAGE: usize = 6;

fn radio_site(
    ident: &str,
    name: &str,
    kind: PointKind,
    [north, east]: [f64; 2],
    khz: Option<u32>,
) -> avionics_base::navdata::NavPoint {
    avionics_base::navdata::NavPoint {
        name: PlaceName::new(name).unwrap(),
        khz,
        ..world::at(ident, kind, [north, east])
    }
}

fn wx_field(ident: &str, name: &str, north: f64, freqs: &[(&'static str, u32)]) -> world::Field {
    let mut field = world::bare(ident, Site::Land, [north, 0.0]);
    field.point.name = PlaceName::new(name).unwrap();
    field.frequencies = freqs
        .iter()
        .map(|(service, khz)| AirportFrequency {
            service,
            khz: *khz,
            usable: FrequencyUse::ReceiveOnly,
            part_time: false,
            notes: &[],
        })
        .collect();
    field
}

fn populated_crew() -> Crew {
    let mut crew = Crew::new(&[]);
    crew.world.others.extend([
        radio_site(
            "ZNY",
            "New York Center",
            PointKind::Centre,
            [0.4, 0.0],
            Some(132_175),
        ),
        radio_site(
            "ZDC",
            "Washington Center",
            PointKind::Centre,
            [0.15, 0.0],
            Some(125_450),
        ),
        radio_site(
            "NOHZ",
            "Silent Center",
            PointKind::Centre,
            [0.05, 0.0],
            None,
        ),
        radio_site(
            "FAR",
            "Beyond Range",
            PointKind::Centre,
            [4.5, 0.0],
            Some(120_100),
        ),
        radio_site(
            "MIV",
            "Millville Radio",
            PointKind::FlightService,
            [0.2, 0.0],
            Some(122_200),
        ),
        radio_site(
            "ENO",
            "Smyrna RCO",
            PointKind::FlightService,
            [0.35, 0.0],
            Some(111_400),
        ),
    ]);
    crew.world.fields.extend([
        wx_field(
            "KDOV",
            "Dover AFB",
            0.3,
            &[("Tower", 126_350), ("ASOS", 127_875)],
        ),
        wx_field(
            "KILG",
            "New Castle",
            0.1,
            &[("ATIS", 123_950), ("Ground", 121_700), ("AWOS", 118_325)],
        ),
    ]);
    crew.open_nearest(FREQ_PAGE);
    crew
}

fn entries(crew: &Crew, section: FreqSection) -> Vec<(String, FreqService, u32)> {
    let freqs = crew.nearest().frequencies.unwrap();
    freqs
        .section(section)
        .lines
        .unwrap()
        .iter()
        .flatten()
        .map(|entry| (entry.ident.as_str().to_owned(), entry.service, entry.khz))
        .collect()
}

/// [2: SYS-300]
#[test]
fn nearest_frequencies_lists_artcc_fss_and_wx_sorted_by_distance() {
    let crew = populated_crew();
    assert_eq!(crew.display().title, "Nearest Frequencies");
    assert_eq!(crew.nearest().sort, Sort::Frequencies);
    assert_eq!(
        entries(&crew, FreqSection::Artcc),
        std::vec![
            ("ZDC".to_owned(), FreqService::Artcc, 125_450),
            ("ZNY".to_owned(), FreqService::Artcc, 132_175),
        ]
    );
    assert_eq!(
        entries(&crew, FreqSection::Fss),
        std::vec![
            ("MIV".to_owned(), FreqService::Fss, 122_200),
            ("ENO".to_owned(), FreqService::Fss, 111_400),
        ]
    );
    assert_eq!(
        entries(&crew, FreqSection::Wx),
        std::vec![
            ("KILG".to_owned(), FreqService::Awos, 118_325),
            ("KILG".to_owned(), FreqService::Atis, 123_950),
            ("KDOV".to_owned(), FreqService::Asos, 127_875),
            ("KLSD".to_owned(), FreqService::Asos, 121_225),
        ]
    );
}

/// [2: CNS-063] [2: CNS-066] [2: CNS-067] [2: CNS-068] [2: CNS-082]
#[test]
fn nearest_frequencies_menu_softkeys_and_load_window_tune_com_and_nav() {
    let mut crew = populated_crew();
    // Verify the three page menu entries from Figure 4-12.
    crew.work(&[Act::Menu]);
    let menu = crew.display().menu.unwrap();
    let options: Vec<_> = menu.options().map(|item| item.label).collect();
    assert_eq!(
        options,
        [
            "Select ARTCC Window",
            "Select FSS Window",
            "Select WX Window",
        ]
    );

    // Select ARTCC via page menu, confirm -> Load Frequency -> COM2 standby.
    crew.work(&[Act::Enter]);
    assert_eq!(crew.nearest().cursor, Some(Place::Artcc(0)));
    crew.work(&[Act::Enter]);
    let load = crew.display().load.unwrap();
    assert_eq!((load.kind, load.khz), (Kind::Com, 125_450));
    crew.work(&[Act::SmallFms(2), Act::Enter]);
    assert_eq!(crew.display().load, None);
    assert_eq!(crew.asks(), [(UnitKind::Com, 2, [None, Some(125_450)])]);

    // Select FSS via softkey, step to NAV frequency (ENO 111.400), load into NAV1 standby.
    crew.work(&[FSS_KEY, Act::SmallFms(1), Act::Enter]);
    let load = crew.display().load.unwrap();
    assert_eq!((load.kind, load.khz), (Kind::Nav, 111_400));
    crew.work(&[Act::Enter]);
    assert_eq!(crew.asks(), [(UnitKind::Nav, 1, [None, Some(111_400)])]);

    // Select WX via softkey, move to KDOV ASOS (index 2), open Load Frequency.
    crew.work(&[WX_KEY, Act::LargeFms(2), Act::Enter]);
    let load = crew.display().load.unwrap();
    assert_eq!((load.kind, load.khz), (Kind::Com, 127_875));
}

#[test]
fn nearest_frequencies_handles_push_empty_sections_and_scrolling() {
    let mut crew = Crew::new(&[]);
    crew.world.fields.clear();
    for i in 0u16..6 {
        let ident = std::format!("Z{i:02}");
        crew.world.others.push(radio_site(
            &ident,
            "Center",
            PointKind::Centre,
            [0.1 + 0.05 * f64::from(i), 0.0],
            Some(124_000 + u32::from(i) * 25),
        ));
    }
    crew.open_nearest(FREQ_PAGE);
    // Only ARTCC is populated; FSS and WX softkeys stay unavailable.
    assert!(crew.display().softkeys[4].is_some());
    crew.work(&[FSS_KEY]);
    assert_eq!(crew.nearest().cursor, None);
    crew.work(&[WX_KEY]);
    assert_eq!(crew.nearest().cursor, None);

    // PushFms lands on the first non-empty window and scrolls past FREQ_SHOWN.
    crew.work(&[Act::PushFms]);
    assert_eq!(crew.nearest().cursor, Some(Place::Artcc(0)));
    crew.work(&[Act::LargeFms(5)]);
    assert_eq!(crew.nearest().cursor, Some(Place::Artcc(5)));
    let artcc = crew.nearest().frequencies.unwrap().artcc;
    assert_eq!(artcc.above, 6usize.saturating_sub(FREQ_SHOWN));
    assert_eq!(artcc.all, 6);

    // Losing GPS position clears the cursor and reports NoPosition.
    crew.flight.at = None;
    crew.work(&[]);
    assert_eq!(crew.nearest().cursor, None);
    assert_eq!(
        crew.nearest().frequencies.unwrap().artcc.lines,
        Err(Nobody::NoPosition)
    );
    // Re-acquiring position works via ARTCC softkey.
    crew.flight.at = Some(LatLon::new(0.0, 0.0));
    crew.work(&[ARTCC_KEY]);
    assert_eq!(crew.nearest().cursor, Some(Place::Artcc(0)));
}

#[test]
fn nearest_frequencies_scans_past_twelve_unusable_sites_and_holds_cursor_on_resort() {
    let mut crew = Crew::new(&[]);
    crew.world.fields.clear();
    // Thirteen closer airports without WX, followed by a 14th with ASOS.
    for i in 0u8..13 {
        let ident = std::format!("A{i:02}");
        let north = 0.02 + 0.01 * f64::from(i);
        crew.world
            .fields
            .push(wx_field(&ident, "Strip", north, &[("Tower", 118_500)]));
    }
    crew.world
        .fields
        .push(wx_field("KWX1", "Weather", 0.25, &[("ASOS", 128_125)]));

    // Thirteen closer silent ARTCC sites, followed by two active ones.
    for i in 0u8..13 {
        let ident = std::format!("S{i:02}");
        let north = 0.01 + 0.005 * f64::from(i);
        crew.world.others.push(radio_site(
            &ident,
            "Silent",
            PointKind::Centre,
            [north, 0.0],
            None,
        ));
    }
    crew.world.others.extend([
        radio_site(
            "ZNAR",
            "Near Center",
            PointKind::Centre,
            [0.10, 0.0],
            Some(124_100),
        ),
        radio_site(
            "ZFAR",
            "Far Center",
            PointKind::Centre,
            [0.40, 0.0],
            Some(126_200),
        ),
    ]);
    crew.open_nearest(FREQ_PAGE);
    // Page-group popup closes when a nearest softkey places the cursor.
    assert!(crew.display().window.is_some());
    crew.work(&[ARTCC_KEY]);
    assert_eq!(crew.display().window, None);
    assert_eq!(crew.nearest().cursor, Some(Place::Artcc(0)));
    assert_eq!(
        entries(&crew, FreqSection::Wx),
        std::vec![("KWX1".to_owned(), FreqService::Asos, 128_125)]
    );
    assert_eq!(
        entries(&crew, FreqSection::Artcc),
        std::vec![
            ("ZNAR".to_owned(), FreqService::Artcc, 124_100),
            ("ZFAR".to_owned(), FreqService::Artcc, 126_200),
        ]
    );

    // Move north past ZFAR so ZFAR becomes nearer than ZNAR; cursor stays on ZNAR.
    crew.flight.at = Some(LatLon::new(0.38, 0.0));
    crew.work(&[]);
    assert_eq!(
        entries(&crew, FreqSection::Artcc)[0].0,
        "ZFAR",
        "list should re-sort with ZFAR first"
    );
    assert_eq!(crew.nearest().cursor, Some(Place::Artcc(1)));
    crew.work(&[Act::Enter]);
    assert_eq!(crew.display().load.unwrap().khz, 124_100);
}

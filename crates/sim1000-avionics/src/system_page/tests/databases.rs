// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use super::*;

const DAY_S: i64 = 86_400;
/// The first day of the edition, and the day after its last.
const BEGINS_S: i64 = 20_000 * DAY_S;
const ENDS_S: i64 = BEGINS_S + 28 * DAY_S;

const NAVIGATION: Edition<'static> = Edition {
    holds: Holds::Navigation,
    coverage: "K1",
    cycle: "2410",
    effective: "04-OCT-24",
    effective_utc_s: Some(BEGINS_S),
    expires: "01-NOV-24",
    expires_utc_s: Some(ENDS_S),
};

/// The lines in sight in words. A star stands behind a day on which the database is not good.
fn said(aircraft: &Aircraft) -> Vec<String> {
    let lines = aircraft.page().databases.into_iter().flatten();
    lines
        .map(|line| match line {
            DatabaseLine::Head(name) => name.into(),
            DatabaseLine::Says(label, shown) => {
                let words = shown
                    .words
                    .map_or("-".into(), |words| String::from(&*words));
                let star = if shown.is_out { "*" } else { "" };
                std::format!("{label} {words}{star}")
            }
        })
        .collect()
}

/// [2: DBM-011]
#[test]
fn a_day_is_out_before_the_first_and_after_the_last() {
    let mut aircraft = Aircraft::new();
    aircraft.aboard.0 = [NAVIGATION].to_vec();
    for (utc_s, marks) in [
        (None, ["", ""]),
        (Some(BEGINS_S - 1), ["*", ""]),
        (Some(BEGINS_S), ["", ""]),
        (Some(ENDS_S - 1), ["", ""]),
        (Some(ENDS_S), ["", "*"]),
    ] {
        aircraft.utc_s = utc_s.map(|utc| utc as f64);
        aircraft.step(&[]);
        let [begins, ends] = marks;
        let lines = [
            "Navigation - INTERNAL".into(),
            "Region K1".into(),
            "Cycle 2410".into(),
            std::format!("Effective 04-OCT-24{begins}"),
            std::format!("Expires 01-NOV-24{ends}"),
        ];
        assert_eq!(said(&aircraft), lines, "{utc_s:?}");
    }
}

/// [2: SYS-455 invalid]
#[test]
fn without_a_database_and_without_words_there_is_nothing_to_say() {
    let mut aircraft = Aircraft::new();
    let nothing = [
        "Navigation - INTERNAL",
        "Region -",
        "Cycle -",
        "Effective -",
        "Expires -",
    ];
    assert_eq!(said(&aircraft), nothing);
    let too_long = "from the first of the first to the last";
    aircraft.aboard.0 = [Edition {
        cycle: too_long,
        ..Edition::default()
    }]
    .to_vec();
    aircraft.step(&[]);
    assert_eq!(said(&aircraft), nothing);
    // Both displays have the same.
    aircraft.aboard.0 = [NAVIGATION].to_vec();
    for _ in 0..2 {
        aircraft.step(&[DATABASES]);
        assert_eq!(said(&aircraft)[1], "Region K1");
    }
}

/// What it has said before may be as wrong as what it could not say.
///
/// [2: SYS-455 failure]
#[test]
fn a_database_that_fails_on_the_way_counts_as_none() {
    let mut aircraft = Aircraft::new();
    aircraft.aboard = Aboard(
        [NAVIGATION, NAVIGATION.holding(Holds::Terrain)].to_vec(),
        Some(NavDbError::Unreadable),
    );
    aircraft.step(&[]);
    assert_eq!(aircraft.page().databases_of, [0, 5]);
    assert!(said(&aircraft)[1..].iter().all(|line| line.ends_with(" -")));
    // It can be read again.
    aircraft.aboard.1 = None;
    aircraft.step(&[]);
    assert_eq!(aircraft.page().databases_of, [0, 10]);
    assert_eq!(said(&aircraft)[1], "Region K1");
}

/// Seven databases of five lines are more than the box has.
///
/// [2: SYS-455] [2: DBM-013]
#[test]
fn the_box_goes_with_the_cursor_through_all_databases() {
    let all = [
        (Holds::Navigation, "Navigation - INTERNAL"),
        (Holds::TerminalCharts, "Terminal Charts - INTERNAL"),
        (Holds::Taxiways, "Taxiways - INTERNAL"),
        (Holds::Obstacles, "Obstacle - INTERNAL"),
        (Holds::Terrain, "Terrain - INTERNAL"),
        (Holds::Directory, "Airport Directory - INTERNAL"),
        (Holds::Charts, "IFR/VFR Charts - INTERNAL"),
    ];
    let mut aircraft = Aircraft::new();
    let editions = all.map(|(holds, _)| NAVIGATION.holding(holds));
    aircraft.aboard.0 = editions.to_vec();
    aircraft.step(&[DATABASES]);
    assert_eq!(aircraft.page().databases_of, [0, 35]);
    for (number, (_, head)) in all.into_iter().enumerate() {
        let line = number * 5;
        assert_eq!(aircraft.cursor(), Some(Cursor::Database(line)));
        let [above, _] = aircraft.page().databases_of;
        assert!((above..above + DATABASE_LINES).contains(&line));
        assert_eq!(said(&aircraft)[line - above], head);
        aircraft.step(&[Act::SmallFms(4), Act::Enter]);
    }
    assert_eq!(aircraft.cursor(), Some(Cursor::Database(34)));
    assert_eq!(aircraft.page().databases_of, [22, 35]);
    // One more than there are kinds is left out, and with fewer the box goes back.
    aircraft.aboard.0.push(NAVIGATION);
    aircraft.step(&[]);
    assert_eq!(aircraft.page().databases_of, [22, 35]);
    aircraft.aboard.0.truncate(3);
    aircraft.step(&[]);
    assert_eq!(aircraft.cursor(), Some(Cursor::Database(14)));
    assert_eq!(aircraft.page().databases_of, [2, 15]);
}

/// Multiple sub-packs of the same `Holds` kind collapse into a single row with the strictest
/// validity window (latest effective date, earliest expiry date, out-of-date if any sub-pack is
/// out) so all seven `Holds` kinds stay visible without truncation.
///
/// [2: SYS-455] [2: DBM-011]
#[test]
fn multiple_editions_of_same_kind_aggregate_to_strictest_window() {
    let mut aircraft = Aircraft::new();
    let later_eff = Edition {
        coverage: "Procedures, US",
        effective: "26-DEC-24",
        effective_utc_s: Some(BEGINS_S + 2 * DAY_S),
        ..NAVIGATION
    };
    let earlier_exp = Edition {
        coverage: "Airspace Areas",
        expires: "20-DEC-24",
        expires_utc_s: Some(BEGINS_S + 10 * DAY_S),
        ..NAVIGATION
    };
    let sub_a = Edition {
        coverage: "Navaids",
        ..NAVIGATION
    };
    let sub_b = Edition {
        coverage: "Airspace",
        ..NAVIGATION
    };
    aircraft.aboard.0 = [
        NAVIGATION,
        sub_a,
        later_eff,
        sub_b,
        NAVIGATION.holding(Holds::Obstacles),
        NAVIGATION.holding(Holds::Directory),
        NAVIGATION.holding(Holds::Taxiways),
        NAVIGATION.holding(Holds::TerminalCharts),
        NAVIGATION.holding(Holds::Terrain),
        NAVIGATION.holding(Holds::Charts),
        // Arrives after all seven slots are full; must still merge into Navigation.
        earlier_exp,
    ]
    .to_vec();
    aircraft.utc_s = Some((BEGINS_S + 11 * DAY_S) as f64);
    aircraft.step(&[]);
    assert_eq!(aircraft.page().databases_of, [0, 35]);
    assert_eq!(
        said(&aircraft)[..5],
        [
            "Navigation - INTERNAL",
            "Region K1",
            "Cycle 2410",
            "Effective 26-DEC-24",
            "Expires 20-DEC-24*",
        ]
    );
}

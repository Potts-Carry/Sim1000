// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use std::rc::Rc;

use sim_avionics_bay::AirData;
use sim_avionics_panel::ScreenPicture;
use sim_render::HeadlessGpu;
use sim1000_aircraft as aircraft;
use sim1000_avionics::unit::Act;

use super::*;
use crate::sensed::tests::{AIR, LIES, fly as step_at};
use crate::set::tests::fly;

fn flown() -> Set {
    let mut set = Set::switched_on(Rc::default());
    fly(&mut set, 3);
    set
}

/// What each display has to show of `set`, from the flight display on: the steps behind it, and whether one can
/// fly by it.
fn offered(panel: &mut Panel, set: &Set) -> [Option<(u64, bool)>; 2] {
    panel.offers(Some(set)).map(|(_, offer)| {
        let offer = offer?;
        assert!(!offer.frame.sheets.is_empty());
        Some((offer.steps, offer.is_flown_by))
    })
}

#[test]
fn the_screens_have_the_names_that_the_aircraft_gives_them() {
    assert_eq!(FLIGHT, aircraft::FLIGHT_DISPLAY.name);
    assert_eq!(MULTI_FUNCTION, aircraft::MULTI_FUNCTION_DISPLAY.name);
}

/// The simulator hides its own instruments only with all that one flies by.
#[test]
fn each_display_offers_what_it_has_with_its_steps() {
    let (mut set, mut panel) = (flown(), Panel::new().unwrap());
    assert_eq!(
        offered(&mut panel, &set),
        [Some((3, true)), Some((3, false))]
    );
    // Without an airspeed.
    let blocked = AirData {
        impact_pa: None,
        ..AIR
    };
    step_at(&mut set, 80, Some(LIES), Some(blocked));
    assert_eq!(
        offered(&mut panel, &set),
        [Some((4, false)), Some((4, false))]
    );
}

/// One can fly by the other display too while that shows the instruments.
#[test]
fn in_reversion_both_displays_offer_what_one_flies_by() {
    let (mut set, mut panel) = (flown(), Panel::new().unwrap());
    set.work(Act::DisplayBackup);
    step_at(&mut set, 80, Some(LIES), Some(AIR));
    assert_eq!(
        offered(&mut panel, &set),
        [Some((4, true)), Some((4, true))]
    );
}

#[test]
fn a_set_that_has_not_stepped_yet_has_nothing_to_show() {
    let mut panel = Panel::new().unwrap();
    let set = Set::switched_on(Rc::default());
    assert_eq!(offered(&mut panel, &set), [None, None]);
    assert!(panel.offers(None).iter().all(|(_, offer)| offer.is_none()));
}

#[test]
fn a_panel_in_an_aircraft_without_this_deck_is_dark() {
    let mut panel = Panel::new().unwrap();
    panel.is_aboard = true;
    panel.attend(None);
    assert!(!panel.is_aboard && panel.cockpit_screens().is_empty());
    assert!(panel.quads().is_empty());
}

fn places() -> Vec<ScreenPlace> {
    [
        (MULTI_FUNCTION, [300, 200]),
        (FLIGHT, [200, 100]),
        ("another", [100, 100]),
    ]
    .map(|(name, size_px)| ScreenPlace {
        name: name.to_owned(),
        size_px,
        in_view: true,
        in_view_ahead: true,
    })
    .to_vec()
}

/// Which screens are lit, with the size of the picture on each.
fn lit(panel: &Panel) -> Vec<(&str, [u32; 2])> {
    let mut lit = Vec::new();
    for screen in panel.cockpit_screens() {
        let ScreenPicture::Texture { texture, .. } = screen.picture else {
            panic!("{} has another picture", screen.name);
        };
        lit.push((screen.name, [texture.width(), texture.height()]));
    }
    lit
}

#[test]
fn weather_is_forwarded_when_offering_frames() {
    use avionics_base::earth::LatLon;
    use avionics_weather::{RadarLoop, Weather, WeatherGrid};

    let (mut set, mut panel) = (flown(), Panel::new().unwrap());
    let wx = Weather {
        regional: RadarLoop {
            newest: Some(WeatherGrid {
                south_west: LatLon::new(59.0, -31.0),
                cell_lon_deg: 2.0,
                cell_lat_deg: 2.0,
                columns: 1,
                levels: vec![5],
                age_min: 1.0,
            }),
            ..RadarLoop::default()
        },
        ..Weather::default()
    };
    // Open the inset map with NEXRAD and the weather legend enabled so weather changes the frame.
    let setup = {
        let mut s = *set.deck().setup();
        s.map.weather.nexrad = true;
        s.map.weather.wx_legend = true;
        s
    };
    let mut with_wx_set = Set::switched_on(Rc::default());
    with_wx_set.set_weather(Some(wx));
    with_wx_set.deck_take_setup(setup);
    for slot in [2, 1, 2] {
        with_wx_set.work(Act::Softkey(slot));
    }
    crate::sensed::tests::fly_over(&mut with_wx_set, 1_000, [60.0, -30.0]);
    crate::sensed::tests::fly_over(&mut with_wx_set, 1_020, [60.0, -30.0]);
    let [left_wx, _] = panel.offers(Some(&with_wx_set)).map(|(_, o)| o.unwrap());
    with_wx_set.set_weather(None);
    let [left_none, _] = panel.offers(Some(&with_wx_set)).map(|(_, o)| o.unwrap());
    assert_ne!(
        left_wx.frame, left_none.frame,
        "expected weather payload to reach Panel::offers"
    );
    // Keep default set offering cleanly with no weather.
    set.set_weather(None);
    assert_eq!(
        offered(&mut panel, &set),
        [Some((3, true)), Some((3, false))]
    );
}

#[test]
#[ignore = "it draws on a graphics card, which the runner of the checks has not"]
fn each_display_is_on_its_own_screen_in_the_size_of_that() {
    let gpu = pollster::block_on(HeadlessGpu::new()).unwrap();
    let gpu = (&gpu.device, &gpu.queue);
    let (set, mut panel, mut places) = (flown(), Panel::new().unwrap(), places());
    panel.show(gpu, Some(&set), &places);
    let both = [(FLIGHT, [200, 100]), (MULTI_FUNCTION, [300, 200])];
    assert_eq!(lit(&panel), both);
    places.retain(|place| place.name != FLIGHT);
    panel.show(gpu, Some(&set), &places);
    assert_eq!(lit(&panel), both[1..]);
    panel.show(gpu, None, &places);
    assert!(lit(&panel).is_empty());
}

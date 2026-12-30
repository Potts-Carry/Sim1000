// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::readings::{Message, Range, Reading, Satellite};

use super::*;

const GPS: UnitKind = UnitKind::SatelliteReceiver;
const AMERICA: LatLon = LatLon {
    lat_deg: 38.0,
    lon_deg: -97.0,
};

fn position(at: Option<LatLon>, is_corrected: Option<bool>) -> Position {
    let range = Range::new(-180.0, 180.0).unwrap();
    Position {
        latitude: at.map_or(Reading::no_data(), |at| {
            Reading::measured(at.lat_deg, range)
        }),
        longitude: at.map_or(Reading::no_data(), |at| {
            Reading::measured(at.lon_deg, range)
        }),
        is_corrected: is_corrected.map_or(Reading::no_data(), Reading::told),
        ..Position::default()
    }
}

/// What receiver 1 tells of the place, and one of the two of a satellite.
struct Says {
    position: Position,
    satellite: Option<(u8, Reception)>,
    receiver: u8,
}

impl Says {
    fn tell(&self, augmentation: &mut Augmentation, now: Time) {
        let satellite = self.satellite.map(|(number, reception)| {
            let one = Satellite {
                reception: Reading::told(reception),
                ..Satellite::of(number)
            };
            Message::measured(now, GPS, self.receiver, one)
        });
        augmentation.step(
            now,
            &Readings {
                position: &[Message::measured(now, GPS, 1, self.position)],
                satellites: satellite.as_slice(),
                ..Readings::NONE
            },
        );
    }

    fn status(&self) -> Status {
        let mut augmentation = Augmentation::default();
        self.tell(&mut augmentation, Time::START);
        augmentation.status(Time::START)
    }
}

fn at(ms: u64) -> Time {
    Time::from_micros(ms.saturating_mul(1_000))
}

/// [2: SYS-127] [2: SYS-127 limit] [2: SYS-127 failure]
#[test]
fn four_seconds_without_a_message_make_it_inactive() {
    let mut augmentation = Augmentation::default();
    assert_eq!(augmentation.status(at(0)), Status::Inactive);
    let mut says = Says {
        position: position(Some(AMERICA), Some(true)),
        satellite: None,
        receiver: 1,
    };
    says.tell(&mut augmentation, at(0));
    assert_eq!(augmentation.status(at(0)), Status::Active);
    says.position = position(Some(AMERICA), Some(false));
    says.tell(&mut augmentation, at(3_980));
    assert_eq!(augmentation.status(at(3_980)), Status::Active);
    says.tell(&mut augmentation, at(4_000));
    assert_eq!(augmentation.status(at(4_000)), Status::Inactive);
    says.position = position(Some(AMERICA), Some(true));
    says.tell(&mut augmentation, at(4_020));
    assert_eq!(augmentation.status(at(4_020)), Status::Active);
    // The clock begins anew with another flight.
    says.position = position(None, None);
    says.tell(&mut augmentation, at(0));
    assert_eq!(augmentation.status(at(0)), Status::Inactive);
}

/// [2: SYS-127] [2: SYS-127 invalid]
#[test]
fn without_a_place_the_satellites_that_send_them_tell_it() {
    let heard = |satellite, receiver| {
        let says = Says {
            position: position(None, None),
            satellite,
            receiver,
        };
        says.status()
    };
    for reception in [Reception::Ready, Reception::Used] {
        assert_eq!(heard(Some((131, reception)), 1), Status::Active);
        // One that tells how far it is away, and one of the other receiver, say nothing of them.
        assert_eq!(heard(Some((31, reception)), 1), Status::Inactive);
        assert_eq!(heard(Some((131, reception)), 2), Status::Inactive);
    }
    for reception in [Reception::Sought, Reception::Collecting] {
        assert_eq!(heard(Some((131, reception)), 1), Status::Inactive);
    }
    assert_eq!(heard(None, 1), Status::Inactive);
}

/// [2: SYS-127] [2: SYS-139] [2: SYS-473]
#[test]
fn the_service_of_the_region_counts_and_none_at_all_is_disabled() {
    let places = [
        (Service::Waas, [38.0, -97.0]),
        (Service::Waas, [60.0, -150.0]),
        (Service::Egnos, [51.0, 0.0]),
        (Service::Gagan, [22.0, 78.0]),
        (Service::Msas, [36.0, 140.0]),
    ];
    for (its, [lat_deg, lon_deg]) in places {
        let told = position(Some(LatLon { lat_deg, lon_deg }), Some(true));
        for service in Service::ALL {
            let mut augmentation = Augmentation::default();
            assert!(augmentation.services.has(service));
            augmentation.services.turn(service);
            assert!(!augmentation.services.has(service));
            assert_eq!(augmentation.corrects(&told), service != its, "{its:?}");
            let says = Says {
                position: told,
                satellite: Some((131, Reception::Used)),
                receiver: 1,
            };
            says.tell(&mut augmentation, at(0));
            let wanted = if service == its {
                Status::Inactive
            } else {
                Status::Active
            };
            assert_eq!(augmentation.status(at(0)), wanted, "{its:?} {service:?}");
            for other in Service::ALL.into_iter().filter(|other| *other != service) {
                augmentation.services.turn(other);
            }
            assert_eq!(augmentation.status(at(0)), Status::Disabled);
        }
    }
}

/// [2: SYS-126] [2: PFD-302]
#[test]
fn a_receiver_that_says_nothing_of_them_is_believed() {
    let augmentation = Augmentation::default();
    for (told, wanted) in [(None, true), (Some(true), true), (Some(false), false)] {
        assert_eq!(
            augmentation.corrects(&position(Some(AMERICA), told)),
            wanted
        );
    }
}

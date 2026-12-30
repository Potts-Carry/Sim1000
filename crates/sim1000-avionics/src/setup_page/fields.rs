// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The fields in which the crew sets something, and what the knob does in each.

use super::airspaces::AirspaceField;
use super::entry::{ALTITUDE, DISTANCE, ELEVATION, Entry, LENGTH, LEVEL, OFFSET};
use super::second::{AudioField, PageField};
use super::{Part, Settings, Task};
use avionics_base::navdata::WantedSurface;

use crate::data_bar::Item;
use crate::setup::limits::{FARTHEST, HIGHEST_FT, HIGHEST_LEVEL, LONGEST_FT, WIDEST_FT};
use crate::setup::{
    AirspaceKind, ChannelSpacing, DataBar, North, PositionFormat, QfeReference, ScaleChoice, Setup,
    TemperatureUnit, TimeFormat, TimeSetting, Transition, Units, elevation,
};

/// Where the cursor can stand, in the order of the large ring: through the box with the profiles, and then down each
/// column of boxes, from the left. Basis of the order: assumed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Default)]
pub enum Field {
    /// The profile of the crew whose settings count. It and the buttons beside it are on both pages.
    #[default]
    Profile,
    /// The button that makes one.
    CreateProfile,
    /// The button that deletes one.
    DeleteProfile,
    /// The button that gives one another name.
    RenameProfile,
    /// The form of the time.
    TimeFormat,
    /// How far local time is from universal time.
    TimeOffset,
    /// The north from which directions are counted.
    Angle,
    /// The unit of the temperatures.
    Temperature,
    /// How a position is written.
    Position,
    /// Whether the altimeter setting flashes at the transition altitude.
    AltitudeAlert,
    /// That altitude, in feet.
    TransitionAltitude,
    /// Whether it flashes at the transition level.
    LevelAlert,
    /// That flight level.
    TransitionLevel,
    /// One of the alerts of the airspaces.
    Airspace(AirspaceField),
    /// Whether the crew wants to hear of the arrival.
    ArrivalAlert,
    /// How far before the end of the flight.
    ArrivalDistance,
    /// From where the elevation for heights above a field comes.
    QfeReference,
    /// That elevation.
    QfeElevation,
    /// Whether the altimeter is to show such heights.
    Qfe,
    /// What the first field of the data bar tells.
    DataFirst,
    /// The second one.
    DataSecond,
    /// The third one.
    DataThird,
    /// The fourth one.
    DataFourth,
    /// The scale of the course from the satellites.
    Scale,
    /// How far apart the channels of the radios to talk with are.
    Channels,
    /// The surface of a runway where an airport is among the nearest.
    Surface,
    /// The least length of it.
    RunwayLength,
    /// Whether the autopilot pushes against unusual attitudes. It is no part of what is kept: 02177-03b#s8-11 has it on
    /// again with each start.
    Protection,
    /// One of the way from page to page.
    Pages(PageField),
    /// One of what is heard.
    Audio(AudioField),
}

const FIELDS: [Field; 41] = [
    Field::Profile,
    Field::CreateProfile,
    Field::DeleteProfile,
    Field::RenameProfile,
    Field::TimeFormat,
    Field::TimeOffset,
    Field::Angle,
    Field::Temperature,
    Field::Position,
    Field::AltitudeAlert,
    Field::TransitionAltitude,
    Field::LevelAlert,
    Field::TransitionLevel,
    Field::Airspace(AirspaceField::Buffer),
    Field::Airspace(AirspaceField::Alert(AirspaceKind::ClassB)),
    Field::Airspace(AirspaceField::Alert(AirspaceKind::ClassC)),
    Field::Airspace(AirspaceField::Alert(AirspaceKind::ClassD)),
    Field::Airspace(AirspaceField::Alert(AirspaceKind::Restricted)),
    Field::Airspace(AirspaceField::Alert(AirspaceKind::Military)),
    Field::Airspace(AirspaceField::Alert(AirspaceKind::Other)),
    Field::ArrivalAlert,
    Field::ArrivalDistance,
    Field::QfeReference,
    Field::QfeElevation,
    Field::Qfe,
    Field::DataFirst,
    Field::DataSecond,
    Field::DataThird,
    Field::DataFourth,
    Field::Scale,
    Field::Channels,
    Field::Surface,
    Field::RunwayLength,
    Field::Protection,
    Field::Pages(PageField::FirstClick),
    Field::Pages(PageField::Timeout),
    Field::Audio(AudioField::Voice),
    Field::Audio(AudioField::PilotSpatial),
    Field::Audio(AudioField::PilotSwap),
    Field::Audio(AudioField::CopilotSpatial),
    Field::Audio(AudioField::CopilotSwap),
];

const TIMES: [TimeFormat; 3] = [
    TimeFormat::LocalTwelve,
    TimeFormat::LocalTwentyFour,
    TimeFormat::Utc,
];
const NORTHS: [North; 2] = [North::Magnetic, North::True];
const TEMPERATURES: [TemperatureUnit; 2] = [TemperatureUnit::Celsius, TemperatureUnit::Fahrenheit];
const REFERENCES: [QfeReference; 3] = [
    QfeReference::Manual,
    QfeReference::Origin,
    QfeReference::Destination,
];
const SCALES: [ScaleChoice; 4] = [
    ScaleChoice::Automatic,
    ScaleChoice::Two,
    ScaleChoice::One,
    ScaleChoice::ThreeTenths,
];
const SPACINGS: [ChannelSpacing; 2] = [ChannelSpacing::Wide, ChannelSpacing::Narrow];
/// As 02177-03b#s5-3-selecting-nearest-airport-surface-and-minimum-runway-length has them.
const SURFACES: [WantedSurface; 4] = [
    WantedSurface::Any,
    WantedSurface::HardOnly,
    WantedSurface::HardOrSoft,
    WantedSurface::WaterOnly,
];
const POSITIONS: [PositionFormat; 2] = [PositionFormat::Minutes, PositionFormat::Seconds];

/// So many clicks on from `is` among `all`, and not beyond the first and the last. Basis of the ends: assumed,
/// as on the page with the timers.
fn moved<T: Copy + PartialEq>(all: &[T], is: T, clicks: i8) -> T {
    let place = all.iter().position(|one| *one == is).unwrap_or_default();
    let last = all.len().saturating_sub(1);
    let to = place.saturating_add_signed(isize::from(clicks)).min(last);
    all.get(to).copied().unwrap_or(is)
}

/// Sets `it` to this number, if that is not above the `highest`.
fn set(it: &mut u16, number: i32, highest: u16) -> bool {
    let number = u16::try_from(number).ok();
    let number = number.filter(|number| *number <= highest);
    *it = number.unwrap_or(*it);
    number.is_some()
}

impl Field {
    /// The four of the data bar, from the left.
    pub const OF_THE_BAR: [Self; 4] = [
        Self::DataFirst,
        Self::DataSecond,
        Self::DataThird,
        Self::DataFourth,
    ];

    /// What the field of the bar tells for which this one is.
    fn of_the_bar(self, DataBar(items): &mut DataBar) -> Option<&mut Item> {
        let mut all = Self::OF_THE_BAR.into_iter().zip(items);
        all.find(|(field, _)| *field == self).map(|(_, item)| item)
    }

    /// The page that has it. None: both have it.
    const fn part(self) -> Option<Part> {
        match self {
            Self::Profile | Self::CreateProfile | Self::DeleteProfile | Self::RenameProfile => None,
            Self::Protection | Self::Pages(_) | Self::Audio(_) => Some(Part::Second),
            _ => Some(Part::First),
        }
    }

    /// Whether the cursor can go there while this is set.
    fn is_open(self, set: &Settings<'_>) -> bool {
        let setup = &set.setup;
        if let Some(task) = Task::of(self) {
            return task.is_possible(set.profiles.len());
        }
        match self {
            _ if self.part().is_some_and(|part| part != set.part) => false,
            Self::TimeOffset => setup.time.format != TimeFormat::Utc,
            Self::QfeElevation => setup.qfe.reference == QfeReference::Manual,
            // Without an elevation it cannot be switched: 02177-03b#fig-1-14 has both of its arrows dark.
            Self::Qfe => setup.qfe.elevation_ft.is_some(),
            Self::Protection => set.protections.stability.is_some(),
            _ => true,
        }
    }

    /// The field so many clicks of the large ring further, and not beyond the first and the last.
    pub(super) fn after(self, clicks: i8, set: &Settings<'_>) -> Self {
        let mut at = self;
        for _ in 0..clicks.unsigned_abs() {
            let mut open = FIELDS.into_iter().filter(|field| field.is_open(set));
            let next = if clicks > 0 {
                open.find(|field| *field > at)
            } else {
                open.take_while(|field| *field < at).last()
            };
            at = next.unwrap_or(at);
        }
        at
    }

    /// This field, or the one before when the cursor cannot stay here.
    pub(super) fn or_before(self, set: &Settings<'_>) -> Self {
        if self.is_open(set) {
            self
        } else {
            self.after(-1, set)
        }
    }

    /// Where the cursor goes when this field is confirmed. By itself it goes on from the form of the time to what
    /// that needs, and through the box for heights above a field to its switch:
    /// 02177-03b#s1-4-configuring-the-system-time, 02177-03b#s2-1-setting-baro-qfe-while-on-the-ground. And from the surface to the length of a runway.
    pub(super) fn next(self, set: &Settings<'_>) -> Self {
        match self {
            Self::TimeFormat if Self::TimeOffset.is_open(set) => Self::TimeOffset,
            Self::QfeReference if Self::QfeElevation.is_open(set) => Self::QfeElevation,
            Self::QfeReference | Self::QfeElevation if Self::Qfe.is_open(set) => Self::Qfe,
            Self::Surface => Self::RunwayLength,
            _ => self,
        }
    }

    /// Whether something is switched here, which the small ring does at once.
    pub(super) const fn is_switch(self) -> bool {
        matches!(
            self,
            Self::AltitudeAlert
                | Self::LevelAlert
                | Self::ArrivalAlert
                | Self::Airspace(AirspaceField::Alert(_))
                | Self::Qfe
                | Self::Pages(_)
        )
    }

    /// Chooses in this field what lies so many clicks further. A number is entered instead.
    pub(super) fn turn(self, setup: &mut Setup, clicks: i8) {
        let Setup {
            units,
            time,
            transition,
            airspaces,
            arrival,
            data_bar,
            scale,
            channels,
            near_airports,
            pages,
            audio,
            // The pages with a map and with the waypoints of the crew have these.
            map: _,
            storage: _,
            // The tuning window of the distance measuring equipment has it.
            dme: _,
            // The menu of the flight display has it.
            backlights: _,
            qfe,
        } = setup;
        match self {
            Self::TimeFormat => time.format = moved(&TIMES, time.format, clicks),
            Self::Angle => units.north = moved(&NORTHS, units.north, clicks),
            Self::Temperature => {
                units.temperature = moved(&TEMPERATURES, units.temperature, clicks)
            }
            Self::Position => units.position = moved(&POSITIONS, units.position, clicks),
            Self::AltitudeAlert => transition.altitude.is_on = clicks > 0,
            Self::LevelAlert => transition.level.is_on = clicks > 0,
            Self::Airspace(field) => field.turn(airspaces, clicks),
            Self::ArrivalAlert => arrival.is_on = clicks > 0,
            Self::DataFirst | Self::DataSecond | Self::DataThird | Self::DataFourth => {
                if let Some(item) = self.of_the_bar(data_bar) {
                    *item = moved(&Item::ALL, *item, clicks);
                }
            }
            Self::Scale => *scale = moved(&SCALES, *scale, clicks),
            Self::Channels => *channels = moved(&SPACINGS, *channels, clicks),
            Self::Pages(field) => field.turn(pages, clicks),
            Self::Audio(field) => field.turn(audio, clicks),
            Self::Surface => {
                near_airports.surface = moved(&SURFACES, near_airports.surface, clicks);
            }
            Self::QfeReference => qfe.reference = moved(&REFERENCES, qfe.reference, clicks),
            Self::Qfe => qfe.is_on = clicks > 0 && qfe.elevation_ft.is_some(),
            // They are not set here.
            Self::Profile
            | Self::CreateProfile
            | Self::DeleteProfile
            | Self::RenameProfile
            | Self::Protection => {}
            Self::TimeOffset
            | Self::TransitionAltitude
            | Self::TransitionLevel
            | Self::ArrivalDistance
            | Self::RunwayLength
            | Self::QfeElevation => {}
        }
    }

    /// Sets what stands in this field of `chosen`, and nothing else.
    pub(super) fn put(self, chosen: &Setup, to: &mut Setup) {
        let Setup {
            units:
                Units {
                    north,
                    temperature,
                    position,
                },
            time: TimeSetting { format, offset_min },
            transition: Transition { altitude, level },
            airspaces,
            arrival,
            mut data_bar,
            scale,
            channels,
            near_airports,
            pages,
            audio,
            // The pages with a map and with the waypoints of the crew have these.
            map: _,
            storage: _,
            // The tuning window of the distance measuring equipment has it.
            dme: _,
            // The menu of the flight display has it.
            backlights: _,
            qfe,
        } = *chosen;
        match self {
            Self::Profile
            | Self::CreateProfile
            | Self::DeleteProfile
            | Self::RenameProfile
            | Self::Protection => {}
            Self::TimeFormat => to.time.format = format,
            Self::TimeOffset => to.time.offset_min = offset_min,
            Self::Angle => to.units.north = north,
            Self::Temperature => to.units.temperature = temperature,
            Self::Position => to.units.position = position,
            Self::AltitudeAlert => to.transition.altitude.is_on = altitude.is_on,
            Self::TransitionAltitude => to.transition.altitude.at = altitude.at,
            Self::LevelAlert => to.transition.level.is_on = level.is_on,
            Self::TransitionLevel => to.transition.level.at = level.at,
            Self::Airspace(field) => field.put(&airspaces, &mut to.airspaces),
            Self::ArrivalAlert => to.arrival.is_on = arrival.is_on,
            Self::ArrivalDistance => to.arrival.tenths_nm = arrival.tenths_nm,
            // The elevation of another reference is not known before that is confirmed.
            Self::QfeReference if to.qfe.reference != qfe.reference => {
                to.qfe.reference = qfe.reference;
                to.qfe.elevation_ft = None;
            }
            Self::QfeReference => {}
            Self::QfeElevation => to.qfe.elevation_ft = qfe.elevation_ft,
            Self::Qfe => to.qfe.is_on = qfe.is_on,
            Self::DataFirst | Self::DataSecond | Self::DataThird | Self::DataFourth => {
                let chosen = self.of_the_bar(&mut data_bar);
                if let Some((to, chosen)) = self.of_the_bar(&mut to.data_bar).zip(chosen) {
                    *to = *chosen;
                }
            }
            Self::Scale => to.scale = scale,
            Self::Channels => to.channels = channels,
            Self::Pages(_) => to.pages = pages,
            Self::Audio(field) => field.put(&audio, &mut to.audio),
            Self::Surface => to.near_airports.surface = near_airports.surface,
            Self::RunwayLength => to.near_airports.runway_ft = near_airports.runway_ft,
        }
    }

    /// What is entered here begins with this. None: one chooses here.
    pub(super) fn entry(self, setup: &Setup) -> Option<Entry> {
        match self {
            Self::TimeOffset => {
                let minutes = i32::from(setup.time.offset_min);
                let figures = (minutes / 60).saturating_mul(100);
                let figures = figures.saturating_add(minutes % 60);
                Some(Entry::of(Some(figures), OFFSET))
            }
            Self::TransitionAltitude => {
                let its = i32::from(setup.transition.altitude.at);
                Some(Entry::of(Some(its), ALTITUDE))
            }
            Self::TransitionLevel => {
                let its = i32::from(setup.transition.level.at);
                Some(Entry::of(Some(its), LEVEL))
            }
            Self::Airspace(field) => field.entry(&setup.airspaces),
            Self::ArrivalDistance => {
                let its = i32::from(setup.arrival.tenths_nm);
                Some(Entry::of(Some(its), DISTANCE))
            }
            Self::RunwayLength => {
                let its = i32::from(setup.near_airports.runway_ft);
                Some(Entry::of(Some(its), LENGTH))
            }
            Self::QfeElevation => {
                let its = setup.qfe.elevation_ft.map(i32::from);
                let mut entry = Entry::of(its, ELEVATION);
                // At the first figure, so that nobody sets a field below the sea with the first click.
                entry.go(1);
                Some(entry)
            }
            _ => None,
        }
    }

    /// Sets the number that was entered here. False: it cannot be, and nothing has changed.
    pub(super) fn accept(self, number: i32, setup: &mut Setup) -> bool {
        match self {
            Self::TimeOffset => {
                let minutes = (number / 100).saturating_mul(60);
                let minutes = i16::try_from(minutes.saturating_add(number % 100));
                let minutes = minutes.ok().filter(|is| TimeSetting::is_offset(*is));
                setup.time.offset_min = minutes.unwrap_or(setup.time.offset_min);
                minutes.is_some()
            }
            Self::TransitionAltitude => set(&mut setup.transition.altitude.at, number, HIGHEST_FT),
            Self::TransitionLevel => set(&mut setup.transition.level.at, number, HIGHEST_LEVEL),
            Self::Airspace(_) => set(&mut setup.airspaces.buffer_ft, number, WIDEST_FT),
            Self::ArrivalDistance => set(&mut setup.arrival.tenths_nm, number, FARTHEST),
            Self::RunwayLength => set(&mut setup.near_airports.runway_ft, number, LONGEST_FT),
            Self::QfeElevation => {
                let feet = elevation(f64::from(number));
                if feet.is_some() {
                    setup.qfe.refer(QfeReference::Manual, feet);
                }
                feet.is_some()
            }
            _ => false,
        }
    }

    /// Takes the reference for heights above a field, and with it the elevation that it has now of the two `ends`
    /// of the plan. One that the crew has entered stays until it comes from elsewhere.
    pub(super) fn refer(to: QfeReference, setup: &mut Setup, ends: [Option<i16>; 2]) {
        let [origin, destination] = ends;
        let qfe = &mut setup.qfe;
        let entered = qfe.elevation_ft.filter(|_| qfe.reference == to);
        let feet = match to {
            QfeReference::Manual => entered,
            QfeReference::Origin => origin,
            QfeReference::Destination => destination,
        };
        qfe.refer(to, feet);
    }
}

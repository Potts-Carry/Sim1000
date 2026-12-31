// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! A set of these avionics that has power.

use std::cell::{Cell, RefCell};
use std::fmt;
use std::rc::Rc;
use std::time::Duration;

use avionics_base::readings::Volts;
use avionics_base::step::{EventNumber, Events, HandedOver, Happening, Of};
use avionics_base::time::Time;
use avionics_simulate::{
    ElectricSignals, Hands, MarkerSensitivity, OnYoke, Sensed, Sensors, servo_demand,
};
use avionics_systems::light::by_dimmer;
use avionics_weather::Weather;
use sim_avionics_bay::{Ground, LampLight, ServoDemand, Signal};
use sim1000_avionics::audio_panel::{self, Seat, lamps};
use sim1000_avionics::checklists::Checklists;
use sim1000_avionics::deck::{Deck, DeckError, Hand, Lent};
use sim1000_avionics::flight_display::standby::StandbyUnit;
use sim1000_avionics::map::Layers;
use sim1000_avionics::setup::Setup;
use sim1000_avionics::setup::profiles::{CrewProfiles, ProfileCard};
use sim1000_avionics::softkeys::Display;
use sim1000_avionics::stored_plans::StoredPlans;
use sim1000_avionics::tuning;
use sim1000_avionics::unit::Act;
use sim1000_avionics::user_points::UserPoints;
use sim1000_cockpit::{Database, FlightLogQueue, TrafficInput, clock_s, variation};
use tracing::{error, info, warn};

use crate::grounded_db::GroundedDb;
use crate::sensed::with_yoke;
use crate::{almanac, controls};

mod extras;

/// So many non-coalesceable hands count in one step, and the rest is lost. Release events keep
/// headroom up to twice this cap in total so up to `MOST_HANDS` trailing releases survive a full
/// non-release burst. Basis: assumed.
pub(crate) const MOST_HANDS: usize = 256;

/// Combines consecutive same-sign additive turn acts on the same display when their sum fits in `i8`.
/// Altitude knob turns are excluded because `Alerter::turn` clamps once at the end of each call.
fn merge_hand(prev: &mut Hand, next: Hand) -> bool {
    if prev.on != next.on {
        return false;
    }
    let add = |a: &mut i8, b: i8| {
        let same_sign = (*a > 0 && b > 0) || (*a < 0 && b < 0);
        let sum = same_sign.then(|| a.checked_add(b)).flatten()?;
        *a = sum;
        Some(())
    };
    let merged = match (&mut prev.act, next.act) {
        (Act::AltimeterSetting(a), Act::AltimeterSetting(b))
        | (Act::SelectedCourse(a), Act::SelectedCourse(b))
        | (Act::SelectedHeading(a), Act::SelectedHeading(b)) => add(a, b),
        (Act::Radios(tuning::Hand::Large(ka, a)), Act::Radios(tuning::Hand::Large(kb, b)))
        | (Act::Radios(tuning::Hand::Small(ka, a)), Act::Radios(tuning::Hand::Small(kb, b)))
            if *ka == kb =>
        {
            add(a, b)
        }
        // The simulator tells of a key for talking as often as it likes while that is held.
        (Act::Audio(a), Act::Audio(b))
            if *a == b && matches!(b, audio_panel::Hand::Talk(_) | audio_panel::Hand::Hush(_)) =>
        {
            Some(())
        }
        _ => None,
    };
    merged.is_some()
}

const fn is_release(act: Act) -> bool {
    matches!(
        act,
        Act::Radios(tuning::Hand::Release(_) | tuning::Hand::Gone)
            | Act::Audio(
                audio_panel::Hand::Release(_)
                    | audio_panel::Hand::Hush(_)
                    | audio_panel::Hand::Gone
                    | audio_panel::Hand::GoneFrom(_)
            )
            | Act::ClearReleased
    )
}

/// The voltage behind the dimmer of the avionics when that is turned up all the way: this aircraft has 28 volts.
const FULL: Volts = Volts(28.0);

/// A set of these avionics that has power. A copy goes on from the same moment.
pub struct Set {
    /// It is large, and a set is handed about.
    deck: Box<Deck>,
    /// What lies on the maps of the deck. A copy begins with the same, or its maps would be empty for some steps.
    layers: Box<Layers>,
    /// The sensors, with what each of them said last. When a flight is taken back, the copy that goes on
    /// has what they had said by then, so the event need not be told to them.
    sensors: Sensors,
    /// How the keys and knobs in the cockpit stood at the last step.
    controls: Hands,
    /// Where the aircraft tells of its electric system, if it does.
    electrics: ElectricSignals,
    /// How far the dimmer of the avionics is turned up.
    dimmer: Option<f32>,
    /// Optional host-supplied traffic feed for the next step.
    traffic: Option<TrafficInput>,
    /// Optional host-supplied FIS-B weather payload for map rendering.
    weather: Option<Box<Weather>>,
    /// Optional standalone standby instrument state.
    standby: Option<Box<StandbyUnit>>,
    /// Live terrain elevation source supplied by the simulator.
    ground: Option<Ground>,
    /// What the crew held on the yoke at the last step.
    on_yoke: OnYoke,
    /// What the units said at the last step.
    sensed: Sensed,
    /// The most of the servos with which these push against the pilot. None: the aircraft has no autopilot.
    greatest_push: Option<f64>,
    /// What the crew has done since the last step.
    hands: Vec<Hand>,
    /// How the lamps of the audio panel are lit after the last step.
    lights: [LampLight; lamps::COUNT],
    /// The instant of its last step.
    now: Time,
    /// The last event that the deck has heard of.
    heard: EventNumber,
    shared: Rc<Shared>,
}

/// What a set and all copies of it have in common. A flight that is taken back does not take it back.
struct Shared {
    /// The instant of the last step that any of them took.
    last: Cell<Time>,
    events: Cell<Events>,
    /// The log has been told that a step went wrong, and none has gone well since.
    told: Cell<bool>,
    kept: Rc<Lasting>,
}

/// What the next set of the same maker goes on with, by the last step that any set took. Of this the stored flight
/// plans alone are in no deck, so a flight that is taken back leaves those as they are; the active one follows on the
/// next step.
#[derive(Default)]
pub(crate) struct Lasting {
    /// How long the engine has been in service.
    in_service: Cell<Duration>,
    /// The waypoints of the crew. None before the first step.
    points: Cell<Option<Box<UserPoints>>>,
    /// What the crew has set on the pages for that, and the light of the displays.
    setup: Cell<Setup>,
    /// Its profiles. None before the first step.
    profiles: Cell<Option<Box<CrewProfiles>>>,
    /// The flight plans that it has stored. None before the first set, and without a memory for them.
    stored: Cell<Option<Box<StoredPlans>>>,
    /// Where the crew finds waypoints.
    database: Database,
    /// The checklists of the aircraft. None: their file cannot be used.
    checklists: Option<Box<Checklists>>,
    /// Whether a flight-log card is inserted.
    has_card: Cell<bool>,
    /// Crew profile card in the top slot of the multi-function display.
    profile_card: RefCell<Option<Box<dyn ProfileCard + Send>>>,
    /// Buffered flight-log lines waiting for a host to drain them.
    logged: RefCell<FlightLogQueue>,
}

impl fmt::Debug for Lasting {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Lasting")
            .field("in_service", &self.in_service)
            .finish_non_exhaustive()
    }
}

impl Lasting {
    /// Nothing yet but a database and checklists.
    pub(crate) fn new(database: Database, checklists: Option<Box<Checklists>>) -> Self {
        Self {
            database,
            checklists,
            ..Self::default()
        }
    }

    /// A new deck that goes on with it.
    fn deck(&self) -> Box<Deck> {
        let mut deck = Box::new(Deck::default());
        deck.set_engine_in_service(self.in_service.get());
        deck.set_variation(variation());
        let setup = self.setup.get();
        deck.take_setup(setup);
        deck.take_backlights(setup.backlights);
        let points = self.points.take();
        if let Some(points) = &points {
            deck.take_user_points(points);
        }
        self.points.set(points);
        let profiles = self.profiles.take();
        if let Some(profiles) = &profiles {
            deck.take_crew_profiles(profiles);
        }
        self.profiles.set(profiles);
        self.stored
            .set(self.stored.take().or_else(sim1000_cockpit::stored_plans));
        deck
    }

    /// Notes what `deck` has. The waypoints and the profiles are copied only when they have changed.
    fn note(&self, deck: &Deck) {
        self.in_service.set(deck.engine_in_service());
        self.setup.set(*deck.setup());
        let mut points = self.points.take().unwrap_or_default();
        if *points != *deck.user_points() {
            (*points).clone_from(deck.user_points());
        }
        self.points.set(Some(points));
        let mut profiles = self.profiles.take().unwrap_or_default();
        if *profiles != *deck.crew_profiles() {
            (*profiles).clone_from(deck.crew_profiles());
        }
        self.profiles.set(Some(profiles));
    }
}

impl Clone for Set {
    fn clone(&self) -> Self {
        let mut deck = Box::new(Deck::default());
        deck.copy_from(&self.deck);
        Self {
            deck,
            layers: self.layers.clone(),
            sensors: self.sensors.clone(),
            controls: self.controls.clone(),
            electrics: self.electrics.clone(),
            dimmer: self.dimmer,
            traffic: self.traffic.clone(),
            weather: self.weather.clone(),
            standby: self.standby.clone(),
            ground: self.ground.clone(),
            on_yoke: self.on_yoke.clone(),
            sensed: self.sensed.clone(),
            greatest_push: self.greatest_push,
            hands: self.hands.clone(),
            lights: self.lights,
            now: self.now,
            heard: self.heard,
            shared: Rc::clone(&self.shared),
        }
    }
}

impl Set {
    /// A set that has just got its power, with these `sensors`, which goes on with what was
    /// `kept` of the set before it.
    pub(crate) fn with(sensors: Sensors, kept: Rc<Lasting>) -> Self {
        let mut deck = kept.deck();
        let greatest_push = sim1000_cockpit::install_autopilot(&mut deck);
        Self {
            deck,
            layers: Box::new(Layers::NONE),
            sensors,
            controls: Hands::new(&[], &[]),
            electrics: ElectricSignals::new(&[]),
            dimmer: None,
            traffic: None,
            weather: None,
            standby: None,
            ground: None,
            on_yoke: OnYoke::new(&[]),
            sensed: Sensed::default(),
            greatest_push,
            hands: Vec::new(),
            lights: [LampLight::default(); lamps::COUNT],
            now: Time::START,
            heard: Events::new().last(),
            shared: Rc::new(Shared {
                last: Cell::default(),
                events: Cell::default(),
                told: Cell::default(),
                kept,
            }),
        }
    }

    pub(crate) const fn deck(&self) -> &Deck {
        &self.deck
    }

    pub(crate) const fn layers(&self) -> &Layers {
        &self.layers
    }

    pub(crate) const fn sensors_mut(&mut self) -> &mut Sensors {
        &mut self.sensors
    }

    /// The same set with its keys and knobs in a cockpit that tells of them among the signals `told`.
    pub(crate) fn with_controls(mut self, told: &[Signal]) -> Self {
        self.controls = Hands::new(&controls::fitted(), told);
        self.electrics = ElectricSignals::new(told);
        self.on_yoke = OnYoke::new(told);
        let missing = [self.controls.untold(), self.on_yoke.untold()];
        let missing = missing.map(<[_]>::len).iter().sum::<usize>();
        if missing > 0 {
            warn!(
                missing,
                "the cockpit has not all keys and knobs of this deck"
            );
        }
        self
    }

    /// Appends one hand, coalescing consecutive same-sign additive turns and reserving headroom for releases.
    fn push_hand(&mut self, hand: Hand) {
        if let Some(last) = self.hands.last_mut()
            && merge_hand(last, hand)
        {
            return;
        }
        let limit = if is_release(hand.act) {
            MOST_HANDS.saturating_mul(2)
        } else {
            MOST_HANDS
        };
        if self.hands.len() < limit {
            self.hands.push(hand);
        }
    }

    /// Takes the hands on the keys and knobs from how these stand at the next step, by the `values` of the
    /// signals, and how far the dimmer of the avionics is turned up.
    pub(crate) fn take_hands(&mut self, values: &[Option<f64>]) {
        let line = self.electrics.read(values).radio_lights;
        self.dimmer = line.map(|line| by_dimmer(line, FULL));
        // The deck makes its own presses of what is held.
        self.on_yoke.since_last(values);
        let moved = self.controls.since_last(values);
        for hand in moved.iter().filter_map(sim1000_cockpit::hand) {
            self.push_hand(hand);
        }
    }

    /// The hands that wait for the next step.
    #[cfg(test)]
    pub(crate) fn waiting(&self) -> &[Hand] {
        &self.hands
    }

    /// Works a knob of the flight display with the next step.
    pub(crate) fn work(&mut self, act: Act) {
        self.push_hand(Hand {
            on: Display::Flight,
            act,
        });
    }

    /// The pilot holds the key for talking, or has let it go.
    pub(crate) fn talk(&mut self, is_held: bool) {
        self.work(Act::Audio(if is_held {
            audio_panel::Hand::Talk(Seat::Pilot)
        } else {
            audio_panel::Hand::Hush(Seat::Pilot)
        }));
    }

    /// How the lamps of the audio panel are lit.
    pub(crate) const fn lights(&self) -> &[LampLight] {
        &self.lights
    }

    /// Goes on to `now`, by the clock of the flight, with what is `sensed` then. When the last step of
    /// this set is not the last that it or a copy of it took, the flight has been taken back, and the
    /// deck hears of it first.
    ///
    /// After a step that is refused the count of steps stands still, so the simulator makes the screens
    /// dark.
    ///
    /// What the servos are to do then. After such a step the controls are the pilot's.
    pub(crate) fn go_on(&mut self, now: Time, sensed: Sensed) -> ServoDemand {
        let yokes = [self.on_yoke.message(now)];
        let went = self.look_back().and_then(|()| {
            let readings = with_yoke(&sensed, &yokes);
            let handed = HandedOver::new(self.heard, &readings);
            let hands = std::mem::take(&mut self.hands);
            let kept = &self.shared.kept.stored;
            let mut stored = kept.take();
            let has_card = self.shared.kept.has_card.get();
            let traffic = self.traffic.as_ref().map(TrafficInput::as_feed);
            let mut profile_card = self.shared.kept.profile_card.borrow_mut();
            let lent = Lent {
                stored: stored.as_deref_mut(),
                checklists: self.shared.kept.checklists.as_deref(),
                has_bad_checklists: self.shared.kept.checklists.is_none(),
                has_card,
                dimmer: self.dimmer,
                layers: Some(&mut self.layers),
                almanac: Some(almanac::foresee),
                traffic: traffic.as_ref(),
                profile_card: profile_card
                    .as_deref_mut()
                    .map(|card| card as &mut (dyn ProfileCard + 'static)),
            };
            let database = GroundedDb::new(self.shared.kept.database.get(), self.ground.as_ref());
            let step = self.deck.step_with(now, handed, &hands, &database, lent);
            drop(profile_card);
            kept.set(stored);
            // A step that was not taken asks for nothing.
            if !matches!(step, Err(DeckError::Step(_) | DeckError::HandedOver(_))) {
                if has_card && let Some(line) = self.deck.log(&readings, &database, clock_s()) {
                    self.shared.kept.logged.borrow_mut().push_logged(line);
                }
                self.hand_on();
            }
            step
        });
        let is_taken = !matches!(went, Err(DeckError::Step(_) | DeckError::HandedOver(_)));
        self.lights = controls::audio::lights(self.deck.audio_panel());
        if is_taken {
            self.sensed = sensed;
            self.now = now;
            self.shared.last.set(now);
            self.shared.kept.note(&self.deck);
        }
        let had_trouble = self.shared.told.replace(went.is_err());
        if let (Err(why), false) = (went, had_trouble) {
            error!(%why, "the avionics missed a step or a part of it");
        }
        let asked = self.deck.servo_demand().filter(|_| is_taken);
        let asked = asked.zip(self.greatest_push);
        let [yoke] = yokes.map(|yoke| yoke.read_at(now));
        asked.map_or_else(ServoDemand::default, |(asked, greatest_push)| {
            servo_demand(&asked, &yoke, greatest_push)
        })
    }

    /// Goes on for another autopilot that has let go. Whether this one flies the aircraft now.
    pub(crate) fn fly_on(&mut self) -> bool {
        let yokes = [self.on_yoke.message(self.now)];
        let readings = with_yoke(&self.sensed, &yokes);
        let database = GroundedDb::new(self.shared.kept.database.get(), self.ground.as_ref());
        self.deck.fly_on(&readings, &database)
    }

    /// Hands on what the deck asks of its radios and its transponder, once. No radio here tells how loud it is, so the
    /// deck asks for no volume. The receiver for the marker beacons hears as far as the audio panel says.
    fn hand_on(&mut self) {
        let hears = if self.deck.audio_panel().is_sensitive() {
            MarkerSensitivity::High
        } else {
            MarkerSensitivity::Low
        };
        if let Err(why) = self.sensors.listen_for_markers(hears) {
            error!(%why, "the receiver for the marker beacons is not set");
        }
        for tune in self.deck.asks() {
            crate::sensed::tune(&mut self.sensors, &tune);
        }
        let Some(squawk) = self.deck.squawks() else {
            return;
        };
        if let Err(why) = self.sensors.squawk(&squawk) {
            error!(%why, "the transponder is not set");
        }
    }

    fn look_back(&mut self) -> Result<(), DeckError> {
        if self.shared.last.get() == self.now {
            return Ok(());
        }
        let mut events = self.shared.events.take();
        let event = events.happen(self.now, Of::Deck, Happening::Rewind);
        self.heard = events.last();
        self.shared.events.set(events);
        info!(at_us = self.now.micros(), "the flight was taken back");
        Ok(self.deck.hear(&event)?)
    }
}

#[cfg(test)]
pub(crate) mod tests;

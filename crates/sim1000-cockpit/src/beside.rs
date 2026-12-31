// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The steps of the deck beside a simulator.

mod servos;

use std::time::Duration;

use avionics_afcs::demand::ServoDemand;
use avionics_base::readings::{self, Message, Range, Reading, Readings, UnitKind, Volts};
use avionics_base::step::{Event, Events, HandedOver, Pacer, Steps};
use avionics_base::time::Time;
use avionics_base::transponder::Squawk;
use avionics_base::tuning::{Listen, Tune};
use avionics_weather::Weather;
use cockpit_link::Power;
use sim1000_avionics::audio_panel::{self, AudioPanel};
use sim1000_avionics::checklists::Checklists;
use sim1000_avionics::chimes::Sounds;
use sim1000_avionics::deck::{Almanac, Deck, DeckError, Hand, Lent, Running, Screen};
use sim1000_avionics::map::Layers;
use sim1000_avionics::multi_function_unit::MultiFunctionUnit;
use sim1000_avionics::setup::profiles::ProfileCard;
use sim1000_avionics::softkeys::Display;
use sim1000_avionics::stored_plans::StoredPlans;
use sim1000_avionics::tuning;
use sim1000_avionics::unit::Act;

use crate::database::Database;
use crate::logged::{LoggedLine, Waiting, clock_s};
use crate::stored_plans::stored_plans;
use crate::traffic::TrafficInput;
use crate::variation::variation;

mod given;

/// What the bus of this aircraft should have, for a cockpit that tells only a share of it. Basis: assumed.
pub const NOMINAL_V: f64 = 28.0;
/// What a bus can have at all. Basis: assumed.
const SUPPLY_V: [f64; 2] = [0.0, 60.0];

/// So many hands count in one step. A wheel may send more, and the rest is lost. Basis: assumed.
const MOST_HANDS: usize = 64;

/// What the sensors of a simulated aircraft have said at one moment.
pub trait Observation {
    /// It as the deck takes it.
    fn readings(&self) -> Readings<'_>;
}

/// What a turn of the simulator brought.
#[derive(Debug, Clone)]
pub struct Turn<O> {
    /// The steps to take, by the clock of the simulator.
    pub steps: Steps,
    /// The clock was set.
    pub clock_set: Option<Event>,
    /// A new flight began in the simulator.
    pub is_new_flight: bool,
    /// What the sensors say now, or none if they have said nothing since the turn before.
    pub seen: Option<O>,
    /// Dial changes reported by the simulator cockpit for this turn.
    pub changes: Vec<Act>,
}

/// The deck beside a simulator, stepped by the simulator's clock.
#[derive(Debug)]
pub struct Beside<O> {
    /// It is large, and this is handed about.
    deck: Box<Deck>,
    /// Where the crew finds waypoints.
    database: Database,
    /// The flight plans that the crew has stored.
    stored: Option<Box<StoredPlans>>,
    /// The checklists of the aircraft.
    checklists: Option<Box<Checklists>>,
    /// The file for them cannot be used.
    has_bad_checklists: bool,
    /// There is a card for the data of the flight.
    has_card: bool,
    /// The crew profile files on the card in the top slot of the multi-function display.
    profile_card: Option<Box<dyn ProfileCard + Send>>,
    /// What tells what the satellites will give at another place and time.
    almanac: Option<Almanac>,
    /// Optional host-supplied traffic receiver feed for the next step.
    traffic: Option<TrafficInput>,
    /// Optional host-supplied FIS-B weather payload for map rendering.
    weather: Option<Box<Weather>>,
    /// What is to be written to it since the host has taken it last.
    logged: Waiting,
    /// What lies on the maps of the deck.
    layers: Box<Layers>,
    events: Events,
    pacer: Pacer,
    /// The sensors have been heard, so there is an aircraft to be in.
    is_aboard: bool,
    /// What the sensors said last since the clock was set. It gets older with every step.
    last: Option<O>,
    /// What the crew has done since the last step.
    hands: Vec<Hand>,
    /// The dials of the simulator, each as it was told last. It tells each value only once.
    dials: Vec<Act>,
    /// Those of them that were turned since the last step, kept separate from bezel hands.
    changes: Vec<Act>,
    /// A step of the last turn took some of it.
    has_acted: bool,
    /// What the deck has asked of the radios in the last turn.
    asks: Vec<Tune>,
    /// What it has asked of how they are listened to.
    listens: Vec<Listen>,
    /// The same of the transponder.
    squawks: Vec<Squawk>,
    /// What it asks of the servos.
    servo_demand: ServoDemand,
    /// What the crew was to hear in its steps.
    sounds: Sounds,
    /// What the cockpit says of the supply of the displays, from the left.
    power: [Power; 2],
}

impl<O: Observation> Default for Beside<O> {
    fn default() -> Self {
        Self::new()
    }
}

impl<O: Observation> Beside<O> {
    /// A deck that has not heard of any simulator. Its displays are dark until the first step.
    #[must_use]
    pub fn new() -> Self {
        Self::with_engine(Duration::ZERO)
    }

    /// The same in an aircraft whose engine has been in service for so long.
    #[must_use]
    pub fn with_engine(in_service: Duration) -> Self {
        let mut deck = Box::new(Deck::default());
        deck.set_engine_in_service(in_service);
        deck.set_variation(variation());
        Self {
            deck,
            database: Database::default(),
            stored: stored_plans(),
            checklists: None,
            has_bad_checklists: false,
            has_card: false,
            profile_card: None,
            almanac: None,
            traffic: None,
            weather: None,
            logged: Waiting::default(),
            layers: Box::new(Layers::NONE),
            events: Events::new(),
            pacer: Pacer::new(0),
            is_aboard: false,
            last: None,
            hands: Vec::new(),
            dials: Vec::new(),
            changes: Vec::new(),
            has_acted: false,
            asks: Vec::new(),
            listens: Vec::new(),
            servo_demand: ServoDemand::default(),
            sounds: Sounds::default(),
            squawks: Vec::new(),
            power: [Power::Unknown; 2],
        }
    }

    /// Takes what the crew has done, for the next step. Before there is an aircraft to be in it is lost, as
    /// on a display without power.
    pub fn take(&mut self, hand: Hand) {
        // A key whose release is lost would be held for ever, so there is room left for that.
        let let_go = matches!(
            hand.act,
            Act::Radios(tuning::Hand::Release(_) | tuning::Hand::Gone)
                | Act::Audio(
                    audio_panel::Hand::Release(_)
                        | audio_panel::Hand::Hush(_)
                        | audio_panel::Hand::Gone
                        | audio_panel::Hand::GoneFrom(_)
                )
                | Act::ClearReleased
        );
        let most = if let_go {
            MOST_HANDS.saturating_mul(2)
        } else {
            MOST_HANDS
        };
        if self.is_aboard && self.hands.len() < most {
            self.hands.push(hand);
        }
    }

    /// Hears that a cockpit on `on` has ended, and with it the hands on its keys.
    pub fn leave(&mut self, on: Display) {
        for act in [Act::Radios(tuning::Hand::Gone), Act::ClearReleased] {
            self.take(Hand { on, act });
        }
    }

    /// Hears that an audio panel has ended, and with it the hands on its keys.
    pub fn leave_audio(&mut self) {
        self.take(Hand {
            on: Display::Flight,
            act: Act::Audio(audio_panel::Hand::Gone),
        });
    }

    /// The audio panel, with its lamps, after the last step.
    #[must_use]
    pub const fn audio_panel(&self) -> &AudioPanel {
        self.deck.audio_panel()
    }

    /// Whether the deck took something the crew has done in the last turn. A host shows it at once.
    #[must_use]
    pub const fn has_acted(&self) -> bool {
        self.has_acted
    }

    /// What the deck asked of the radios in the last turn, the first of it first. A host hands it on
    /// before the next turn, or not at all.
    #[must_use]
    pub fn asks(&self) -> &[Tune] {
        &self.asks
    }

    /// What the deck asked of how the radios are listened to in the last turn, handed on in the same way.
    #[must_use]
    pub fn listens(&self) -> &[Listen] {
        &self.listens
    }

    /// What the deck asked of the transponder in the last turn, the first of it first. It is handed on as
    /// what is asked of the radios, and each only once: an identification that is handed on again begins
    /// anew.
    #[must_use]
    pub fn squawks(&self) -> &[Squawk] {
        &self.squawks
    }

    /// Says whether there is a card for the data of the flight. Whoever says so writes what [`logged`](Self::logged)
    /// gives to it, and takes that at least once a minute.
    pub const fn put_card(&mut self, is_there: bool) {
        self.has_card = is_there;
    }

    /// What is to be written to the card since the last call, the first of it first. No more than the last sixty lines
    /// wait here, which are those of a minute, and those before them are lost.
    pub fn logged(&mut self) -> impl Iterator<Item = LoggedLine> {
        self.logged.take()
    }

    /// Hears what the cockpit says of the supply of a display. It counts more than what the sensors say of
    /// the buses, which do not know the switches between.
    pub const fn supply(&mut self, which: Display, power: Power) {
        let [left, right] = &mut self.power;
        match which {
            Display::Flight => *left = power,
            Display::MultiFunction => *right = power,
        }
    }

    /// Goes on by one turn. `listen` moves the clock of the deck on by what the simulator says, and reads
    /// the sensors at the moment that the clock then shows.
    ///
    /// Before the sensors have said anything there is no aircraft to be in, and the deck stays dark. What
    /// they said before the clock was set is forgotten: it may be of another flight. So is what the crew has
    /// done and the deck has not taken yet. The dials of the simulator still stand where they stood.
    pub fn go_on(
        &mut self,
        listen: impl FnOnce(&mut Pacer, &mut Events) -> Turn<O>,
    ) -> Result<(), DeckError> {
        self.asks.clear();
        self.listens.clear();
        self.sounds = Sounds::default();
        self.squawks.clear();
        self.has_acted = false;
        let turn = listen(&mut self.pacer, &mut self.events);
        if let Some(event) = &turn.clock_set {
            self.last = None;
            // Nor is what the crew did in the flight before for this one. A key that is let go in it needs
            // no word either: the deck forgets with the event that one is held.
            self.hands.clear();
            self.deck.hear(event)?;
        }
        for act in turn.changes {
            turn_dial(&mut self.dials, act);
            turn_dial(&mut self.changes, act);
        }
        if turn.is_new_flight {
            self.last = None;
            self.deck.new_flight();
        }
        self.is_aboard |= turn.seen.is_some();
        self.step(turn.steps, turn.seen)
    }

    /// Nobody hears the simulator any more. What its sensors said last is not for the time that goes on from
    /// here.
    pub fn fall_silent(&mut self) {
        self.last = None;
        self.servo_demand = ServoDemand::default();
    }

    /// What the crew is to hear after the last turn. What goes on does so in a turn without a step too.
    #[must_use]
    pub fn sounds(&self) -> Sounds {
        self.sounds.and_then(self.deck.sounds().that_goes_on())
    }

    /// The simulator says that it is paused.
    pub const fn pause(&mut self) {
        self.deck.pause();
    }

    /// Whether the simulator is paused.
    #[must_use]
    pub const fn is_paused(&self) -> bool {
        self.deck.is_paused()
    }

    /// The display on the left, if it has power.
    #[must_use]
    pub fn left(&self) -> Option<Running<'_>> {
        self.deck.flight_display()
    }

    /// The display on the right while it shows its pages: it has power, is not in reversion, and the crew has read what
    /// it says when it begins.
    #[must_use]
    pub fn right(&self) -> Option<Running<'_, MultiFunctionUnit>> {
        self.deck.multi_function_display()
    }

    /// What the screen of this display shows, if it has power.
    #[must_use]
    pub fn screen(&self, which: Display) -> Option<Screen<'_>> {
        self.deck.screen(which)
    }

    /// What lies on the maps of the displays.
    #[must_use]
    pub fn layers(&self) -> &Layers {
        &self.layers
    }

    /// Takes the `steps` of a turn. What the sensors have `seen` was measured at its end, so it is for the
    /// last step: to one before that it would seem to be ahead of the clock, and so not to be believed.
    fn step(&mut self, steps: Steps, mut seen: Option<O>) -> Result<(), DeckError> {
        if !self.is_aboard {
            return Ok(());
        }
        let mut result = Ok(());
        let mut steps = steps.peekable();
        while let Some(now) = steps.next() {
            if steps.peek().is_none() && seen.is_some() {
                self.last = seen.take();
            }
            let mut readings = self.last.as_ref().map_or(Readings::NONE, O::readings);
            let told = Display::ALL.into_iter().zip(self.power);
            let supplies = told.filter_map(|(which, power)| supplied(which, power, now));
            // The first word on a display counts.
            let supplies: Vec<_> = supplies.chain(readings.displays.iter().copied()).collect();
            readings.displays = &supplies;
            let handed = HandedOver::new(self.events.last(), &readings);
            // A deck that gets power begins as the cockpit is set. While either display has power it keeps what is
            // selected: a dial that rests would turn a knob on that one back.
            let mut screens = Display::ALL.iter().map(|which| self.deck.screen(*which));
            let is_dark = screens.all(|screen| screen.is_none());
            if is_dark {
                for act in &self.dials {
                    turn_dial(&mut self.changes, *act);
                }
            }
            // Each hand and simulator dial change counts in one step only.
            let changes = std::mem::take(&mut self.changes);
            let hands = std::mem::take(&mut self.hands);
            self.has_acted |= !hands.is_empty();
            let all: Vec<Hand> = changes
                .into_iter()
                .map(|act| Hand {
                    on: Display::Flight,
                    act,
                })
                .chain(hands)
                .collect();
            let traffic = self.traffic.as_ref().map(TrafficInput::as_feed);
            let lent = Lent {
                stored: self.stored.as_deref_mut(),
                checklists: self.checklists.as_deref(),
                has_bad_checklists: self.has_bad_checklists,
                has_card: self.has_card,
                // Beside another simulator nobody tells how far the dimmer is turned up.
                dimmer: None,
                layers: Some(&mut self.layers),
                almanac: self.almanac,
                traffic: traffic.as_ref(),
                profile_card: self
                    .profile_card
                    .as_mut()
                    .map(|card| &mut **card as &mut (dyn ProfileCard + 'static)),
            };
            let database = self.database.get();
            let step = self.deck.step_with(now, handed, &all, database, lent);
            // A step that was not taken asks for nothing.
            let is_taken = !matches!(step, Err(DeckError::Step(_) | DeckError::HandedOver(_)));
            let demand = self.deck.servo_demand().filter(|_| is_taken);
            self.servo_demand = demand.unwrap_or_default();
            if is_taken {
                self.asks.extend(self.deck.asks());
                self.listens.extend(self.deck.listens());
                self.sounds = self.sounds.and_then(self.deck.sounds());
                self.squawks.extend(self.deck.squawks());
                if let Some(line) = self.deck.log(&readings, database, clock_s()) {
                    self.logged.push(LoggedLine::of(line));
                }
            }
            result = result.and(step);
        }
        if seen.is_some() {
            // There was no step, so it is for the first one of the next turn.
            self.last = seen;
        }
        result
    }
}

/// Puts `act` in the place of what was told of the same dial before.
fn turn_dial(dials: &mut Vec<Act>, act: Act) {
    if let Some(dial) = dials.iter_mut().find(|seen| same_dial(**seen, act)) {
        *dial = act;
    } else if dials.len() < MOST_HANDS {
        dials.push(act);
    }
}

/// Whether two simulator dial changes target the same last-write-wins dial.
const fn same_dial(left: Act, right: Act) -> bool {
    match (left, right) {
        (Act::SelectAltimeter(_), Act::SelectAltimeter(_))
        | (Act::SelectHeading(_), Act::SelectHeading(_))
        | (Act::SelectAltitude(_), Act::SelectAltitude(_)) => true,
        (Act::SelectCourse { nav: a, .. }, Act::SelectCourse { nav: b, .. }) => a == b,
        _ => false,
    }
}

/// What `power` says of a display at `now`, if it says anything.
fn supplied(which: Display, power: Power, now: Time) -> Option<Message<readings::Display>> {
    let volts = match power {
        Power::Unknown => return None,
        Power::Switched(on) => {
            if on {
                NOMINAL_V
            } else {
                0.0
            }
        }
        Power::Volts(volts) => f64::from(volts),
        Power::Share(share) => f64::from(share) * NOMINAL_V,
    };
    let [least, greatest] = SUPPLY_V;
    let range: Range<Volts> = Range::new(least, greatest)?;
    let display = readings::Display {
        supply: Reading::measured(volts, range),
        ..readings::Display::default()
    };
    Some(Message::measured(
        now,
        UnitKind::Display,
        which.number(),
        display,
    ))
}

#[cfg(test)]
mod tests;

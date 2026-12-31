// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_plan::Direct;

use super::*;

impl Tried {
    fn open_menu(&mut self) {
        self.work.open_menu(&self.plan, true, false).unwrap();
    }

    fn chosen(&self) -> Option<&'static str> {
        self.work.menu().and_then(|menu| menu.chosen())
    }

    /// Opens the menu and confirms this option in it.
    fn choose(&mut self, label: &str) {
        self.open_menu();
        let is_there = (0..18).any(|_| {
            let is_it = self.chosen() == Some(label);
            self.large(i8::from(!is_it));
            is_it
        });
        assert!(is_there, "{label}");
        self.enter();
    }
}

/// [2: FPL-153] [2: FPL-154]
#[test]
fn the_menu_offers_what_can_be_done_with_the_plan() {
    let mut tried = Tried::new();
    tried.small(1);
    tried.open_menu();
    // What was being entered is gone.
    assert_eq!(
        (tried.window(), tried.chosen()),
        (None, Some("Hold At Waypoint"))
    );
    let menu = tried.work.menu().unwrap();
    let options = menu.options();
    let there: Vec<_> = options
        .filter(|option| option.is_available)
        .map(|option| option.label)
        .collect();
    let offered = [
        "Hold At Waypoint",
        "Create ATK Offset Waypoint",
        "Delete Flight Plan",
        "Store Flight Plan",
        "Invert Flight Plan",
    ];
    assert_eq!(there, offered);
    assert_eq!(menu.options().count(), 18);
    // The knobs belong to it, and not to the list. Opened again it stays as it is.
    tried.large(4);
    tried.open_menu();
    assert_eq!(
        (tried.chosen(), tried.at()),
        (Some("Invert Flight Plan"), String::from("AAAA"))
    );
    tried.small(-2);
    assert_eq!(tried.chosen(), Some("Delete Flight Plan"));
    // It closes alone.
    assert!(tried.clear());
    assert_eq!((tried.work.menu(), tried.window()), (None, None));
    tried.open_menu();
    tried.work.close_menu();
    assert_eq!(
        (tried.work.menu(), tried.at()),
        (None, String::from("AAAA"))
    );

    // Without the window there is none.
    tried.work.leave();
    tried.open_menu();
    assert_eq!(tried.work.menu(), None);
}

/// [2: FPL-154 limit]
#[test]
fn an_empty_plan_can_neither_be_inverted_nor_deleted() {
    let mut tried = Tried::empty();
    tried.open_menu();
    assert_eq!(tried.chosen(), None);
    tried.large(1);
    tried.enter();
    assert!(tried.work.menu().is_some());
    assert_eq!(tried.window(), None);
}

/// [2: FPL-199]
#[test]
fn the_plan_is_inverted_when_the_crew_confirms_it() {
    let mut tried = Tried::new();
    let question = |is_yes| Some((PlanQuestion::Chosen(PlanOption::Invert), is_yes));
    let there = ["AAAA", "ONE", "TWO", "BBBB"];
    let ask = |tried: &mut Tried| {
        tried.choose("Invert Flight Plan");
        assert_eq!((tried.work.menu(), tried.asks()), (None, question(true)));
    };
    ask(&mut tried);
    assert!(tried.clear());
    assert_eq!(
        (tried.asks(), tried.names()),
        (None, there.map(String::from).to_vec())
    );
    ask(&mut tried);
    tried.large(1);
    assert_eq!(tried.asks(), question(false));
    tried.enter();
    assert_eq!(
        (tried.asks(), tried.names()),
        (None, there.map(String::from).to_vec())
    );
    ask(&mut tried);
    tried.enter();
    assert_eq!(
        (tried.window(), tried.names()),
        (
            None,
            ["BBBB", "TWO", "ONE", "AAAA"].map(String::from).to_vec()
        )
    );
    assert_eq!(tried.active(), Some(1));
}

/// No leg is flown any more either.
///
/// [2: FPL-203]
#[test]
fn everything_goes_out_when_the_crew_confirms_it() {
    let mut tried = Tried::new();
    let one = tried.plan.navigation().plan().legs()[1].id();
    tried
        .plan
        .command_at(&PlanCommand::Activate(one), tried.here);
    tried.choose("Delete Flight Plan");
    let question = |is_yes| Some((PlanQuestion::Chosen(PlanOption::Delete), is_yes));
    assert_eq!(tried.asks(), question(true));
    tried.large(1);
    tried.enter();
    assert_eq!((tried.names().len(), tried.asks()), (4, None));
    assert!(tried.plan.navigation().active().is_some());
    tried.choose("Delete Flight Plan");
    tried.enter();
    assert_eq!((tried.names().len(), tried.window()), (0, None));
    assert_eq!(tried.plan.navigation().active(), None);
    assert_eq!(tried.at(), "room");
}

/// The other display may have emptied the plan in the meantime.
///
/// [2: FPL-203 failure]
#[test]
fn what_can_no_longer_be_done_is_said() {
    let mut tried = Tried::new();
    tried.choose("Delete Flight Plan");
    tried.plan.command(&PlanCommand::Clear);
    tried.enter();
    assert_eq!(tried.window(), Some(PlanWindow::Fault(PlanFault::Invalid)));
}

impl Tried {
    /// Opens the menu with the cursor on the leg to the point at `place`, and says whether that can be activated.
    fn offers_leg(&mut self, place: usize) -> bool {
        self.large(-127);
        let id = self.id(place);
        while self.work.spot(self.plan.navigation()) != Some(Spot::Leg(id)) {
            self.large(1);
        }
        self.open_menu();
        let menu = self.work.menu().unwrap();
        let mut options = menu.options();
        let option = options.find(|option| option.label == "Activate Leg");
        option.unwrap().is_available
    }

    fn id(&self, place: usize) -> LegId {
        self.plan.navigation().plan().legs()[place].id()
    }

    fn active(&self) -> Option<usize> {
        self.plan.navigation().active_place()
    }
}

/// The question is about the leg at the cursor, and nothing but its first answer activates that.
#[test]
fn a_leg_is_activated_when_the_crew_confirms_it() {
    let mut tried = Tried::new();
    let changes = tried.plan.changes();
    let option = PlanOption::Activate(tried.id(1));
    let question = |is_yes| Some((PlanQuestion::Chosen(option), is_yes));
    let ask = |tried: &mut Tried| {
        assert!(tried.offers_leg(1));
        assert_eq!(tried.chosen(), Some("Activate Leg"));
        tried.enter();
        assert_eq!((tried.work.menu(), tried.asks()), (None, question(true)));
    };
    ask(&mut tried);
    assert!(tried.clear());
    assert_eq!((tried.asks(), tried.active()), (None, None));
    ask(&mut tried);
    tried.large(1);
    assert_eq!(tried.asks(), question(false));
    tried.enter();
    assert_eq!((tried.asks(), tried.active()), (None, None));
    ask(&mut tried);
    tried.enter();
    assert_eq!((tried.window(), tried.active()), (None, Some(1)));
    // The cursor stays, and the plan is as it was.
    assert_eq!((tried.at(), tried.names().len()), (String::from("ONE"), 4));
    assert_eq!(tried.plan.changes(), changes);
}

/// The guide lets the crew choose a leg behind the one that is flown. The first point is where the plan begins,
/// so no leg leads there.
///
/// [2: FPL-123]
#[test]
fn only_a_leg_that_is_still_ahead_can_be_activated() {
    let mut tried = Tried::new();
    let offered = |tried: &mut Tried| {
        [0, 1, 2, 3].map(|place| {
            let is_offered = tried.offers_leg(place);
            assert!(tried.clear());
            is_offered
        })
    };
    assert_eq!(offered(&mut tried), [false, true, true, true]);
    let two = tried.id(2);
    for (active, expected) in [
        (tried.id(1), [false, false, true, true]),
        (two, [false, false, false, true]),
    ] {
        let activate = PlanCommand::Activate(active);
        tried.plan.command_at(&activate, tried.here);
        assert_eq!(offered(&mut tried), expected);
    }
    // Flown direct to, it can be flown as the plan has it.
    let direct = PlanCommand::DirectTo {
        leg: two,
        direct: Direct::default(),
    };
    tried.plan.command_at(&direct, tried.here);
    assert_eq!(offered(&mut tried), [false, false, true, true]);
    assert!(tried.offers_leg(2));
    tried.enter();
    tried.enter();
    let active = tried.plan.navigation().active().unwrap();
    assert_eq!(active.direct(), None);
    // On the line for another point there is no leg.
    tried.large(-127);
    while tried.at() != "room" {
        tried.large(1);
    }
    tried.open_menu();
    assert_eq!(tried.chosen(), Some("Delete Flight Plan"));
}

/// Another one is not activated in its place, although the cursor goes to one.
#[test]
fn a_leg_that_the_other_display_took_out_is_not_activated() {
    let mut tried = Tried::new();
    assert!(tried.offers_leg(1));
    tried.enter();
    let one = tried.id(1);
    tried.plan.command(&PlanCommand::Remove(one));
    tried.enter();
    assert_eq!(tried.window(), Some(PlanWindow::Fault(PlanFault::Invalid)));
    assert_eq!(tried.active(), None);
}

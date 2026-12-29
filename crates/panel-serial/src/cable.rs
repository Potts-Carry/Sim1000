// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! For the tests: a pseudo terminal in place of a cable with a unit at its end.

use serialport::{SerialPort as _, TTYPort};

use crate::units::Wanted;

/// The end of the unit, and what has to be wanted to hear it at the other end. It has no speed.
pub(crate) fn cable() -> (TTYPort, Wanted) {
    let (unit, mut port) = TTYPort::pair().unwrap();
    port.set_exclusive(false).unwrap();
    let wanted = Wanted {
        ports: vec![port.name().unwrap()],
        speed: 0,
    };
    // The unit's end lives on although nobody holds the other one now.
    drop(port);
    (unit, wanted)
}

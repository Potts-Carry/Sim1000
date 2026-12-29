// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use serialport::UsbPortInfo;

use super::*;

fn info(path: &str, port_type: SerialPortType) -> SerialPortInfo {
    SerialPortInfo {
        port_name: path.to_string(),
        port_type,
    }
}

fn usb(vid: u16, pid: u16) -> SerialPortType {
    SerialPortType::UsbPort(UsbPortInfo {
        vid,
        pid,
        serial_number: None,
        manufacturer: None,
        product: Some("a unit".to_string()),
    })
}

#[test]
fn only_the_known_units_are_known() {
    let port = |vid, pid| Port::of(info("/dev/cu.usbmodem1101", usb(vid, pid))).unwrap();
    assert!(port(0x32B6, 0x02F8).is_known() && port(0x32B6, 0x0016).is_known());
    // A flight controller, and another product of the same vendor.
    assert!(!port(0x26AC, 0x0011).is_known() && !port(0x32B6, 0x0001).is_known());
}

#[test]
fn a_port_is_listed_once_and_only_on_usb() {
    assert_eq!(
        Port::of(info("/dev/tty.usbmodem1101", usb(0x32B6, 0x02F8))),
        None
    );
    let paths = ["/dev/cu.usbmodem1101", "/dev/ttyACM0", "COM3"];
    for path in paths {
        let port = Port::of(info(path, usb(0x32B6, 0x02F8))).unwrap();
        assert_eq!((port.path.as_str(), port.numbers), (path, (0x32B6, 0x02F8)));
    }
    assert_eq!(
        Port::of(info("/dev/cu.debug", SerialPortType::Unknown)),
        None
    );
    assert_eq!(
        Port::of(info("/dev/cu.a", SerialPortType::BluetoothPort)),
        None
    );
}

/// It asks the system, whatever is plugged in here.
#[test]
fn this_computer_can_be_asked() {
    let ports = ports_blocking().unwrap();
    assert!(ports.iter().all(|port| !port.path.is_empty()));
    for numbers in without_port_blocking(&ports).unwrap() {
        assert!(KNOWN.contains(&numbers));
    }
}

#[test]
fn a_unit_without_a_port_is_missed_and_nothing_else() {
    let port = |(vid, pid)| Port::of(info("COM3", usb(vid, pid))).unwrap();
    let [new, old] = KNOWN;
    let keyboard = (0x05AC, 0x0250);
    let left =
        |plugged: &[(u16, u16)], ports: &[Port]| without_port(plugged.iter().copied(), ports);
    assert_eq!(left(&[keyboard, new], &[port(new)]), []);
    assert_eq!(left(&[keyboard, old, new], &[port(new)]), [old]);
    assert_eq!(left(&[old, old], &[]), [old, old]);
    // The two units of a cockpit are of the same make: one port is not enough for both.
    assert_eq!(left(&[new, new], &[port(new)]), [new]);
    assert_eq!(left(&[new, new], &[port(new), port(new)]), []);
}

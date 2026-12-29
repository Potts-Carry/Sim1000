// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The serial ports of this computer.

use nusb::MaybeFuture;
use serialport::{SerialPortInfo, SerialPortType};

/// The USB numbers, vendor and product, of the units that are known: the display unit, and an earlier make of it
/// with another chip. Basis: assumed, from the reports of others who have them.
pub const KNOWN: [(u16, u16); 2] = [(0x32B6, 0x02F8), (0x32B6, 0x0016)];

/// The ports cannot be listed.
#[derive(Debug, thiserror::Error)]
#[error("the serial ports of this computer cannot be listed")]
pub struct PortsError(#[from] serialport::Error);

/// What is plugged into USB cannot be listed.
#[derive(Debug, thiserror::Error)]
#[error("what is plugged into this computer's USB cannot be listed")]
pub struct PluggedError(#[from] nusb::Error);

/// A serial port on USB.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Port {
    /// Its name for the system, such as `/dev/cu.usbmodem1101` or `COM3`. It can be another one when the plug was
    /// pulled and put back.
    pub path: String,
    /// The USB numbers of the vendor and the product.
    pub numbers: (u16, u16),
    /// What the device calls itself.
    pub product: Option<String>,
    /// Its serial number, which the display units do not have.
    pub serial_number: Option<String>,
}

impl Port {
    /// Whether it is one of the units that are [`KNOWN`].
    #[must_use]
    pub fn is_known(&self) -> bool {
        KNOWN.contains(&self.numbers)
    }

    fn of(info: SerialPortInfo) -> Option<Self> {
        // A Mac has a second name for each port, and opening that one waits for a carrier that never comes.
        if info.port_name.starts_with("/dev/tty.") {
            return None;
        }
        let SerialPortType::UsbPort(usb) = info.port_type else {
            return None;
        };
        Some(Self {
            path: info.port_name,
            numbers: (usb.vid, usb.pid),
            product: usb.product,
            serial_number: usb.serial_number,
        })
    }
}

/// Every serial port on USB. None is opened for that.
pub fn ports_blocking() -> Result<Vec<Port>, PortsError> {
    let ports = serialport::available_ports()?;
    Ok(ports.into_iter().filter_map(Port::of).collect())
}

/// The USB numbers of the [`KNOWN`] units that are plugged in and have none of the `ports`: a computer that has no
/// driver for the chip in the unit makes no port for it, and nothing it sends can be heard. No device is opened.
pub fn without_port_blocking(ports: &[Port]) -> Result<Vec<(u16, u16)>, PluggedError> {
    let plugged = nusb::list_devices().wait()?;
    let numbers = plugged.map(|device| (device.vendor_id(), device.product_id()));
    Ok(without_port(numbers, ports))
}

fn without_port(plugged: impl Iterator<Item = (u16, u16)>, ports: &[Port]) -> Vec<(u16, u16)> {
    let mut served: Vec<_> = ports.iter().map(|port| port.numbers).collect();
    let mut left = Vec::new();
    for numbers in plugged.filter(|numbers| KNOWN.contains(numbers)) {
        // Two units of the same make have the same numbers, so each port stands for one of them.
        match served.iter().position(|each| *each == numbers) {
            Some(its) => drop(served.swap_remove(its)),
            None => left.push(numbers),
        }
    }
    left
}

#[cfg(test)]
mod tests;

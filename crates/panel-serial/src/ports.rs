// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The serial ports of this computer.

use serialport::{SerialPortInfo, SerialPortType};

/// The USB numbers, vendor and product, of the units that are known: the display unit, and an earlier make of it
/// with another chip. Basis: assumed, from the reports of others who have them.
pub const KNOWN: [(u16, u16); 2] = [(0x32B6, 0x02F8), (0x32B6, 0x0016)];

/// The ports cannot be listed.
#[derive(Debug, thiserror::Error)]
#[error("the serial ports of this computer cannot be listed")]
pub struct PortsError(#[from] serialport::Error);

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

#[cfg(test)]
mod tests;

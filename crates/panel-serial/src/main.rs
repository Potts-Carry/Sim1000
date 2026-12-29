// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! `panel-keys`: writes down what a hardware display unit sends.

use std::error::Error;
use std::io::{Write, stdin, stdout};
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::mpsc::channel;
use std::time::{SystemTime, UNIX_EPOCH};

use panel_serial::arguments::{Asked, USAGE, parse};
use panel_serial::{
    Units, Wanted, capture_blocking, new_file_blocking, ports_blocking, without_port_blocking,
};
use tracing_subscriber::EnvFilter;

fn main() -> ExitCode {
    let filter = EnvFilter::try_from_default_env();
    tracing_subscriber::fmt()
        .with_env_filter(filter.unwrap_or_else(|_| EnvFilter::new("info")))
        .with_writer(std::io::stderr)
        .init();
    let done = match parse(std::env::args().skip(1)) {
        Ok(Asked::Help) => writeln!(stdout(), "{USAGE}").map_err(Into::into),
        Ok(Asked::List) => list_blocking(),
        Ok(Asked::Capture { wanted, file }) => write_down_blocking(wanted, file),
        Err(error) => {
            tracing::error!("{error}");
            return ExitCode::from(2);
        }
    };
    let Err(error) = done else {
        return ExitCode::SUCCESS;
    };
    tracing::error!(error = &*error, "it ends");
    ExitCode::FAILURE
}

/// Lists the serial ports on USB, and the units that have none.
fn list_blocking() -> Result<(), Box<dyn Error>> {
    let mut screen = stdout();
    let ports = ports_blocking()?;
    if ports.is_empty() {
        writeln!(screen, "There is no serial port on USB.")?;
    }
    let without = without_port_blocking(&ports).unwrap_or_else(|error| {
        tracing::warn!(%error, "nobody can tell whether a display unit without a port is plugged in");
        Vec::new()
    });
    for (vendor, product) in without {
        writeln!(
            screen,
            "A display unit {vendor:04x}:{product:04x} is plugged in and has no serial port, so nothing it sends can \
             be heard. If that stays so, this computer has no driver for its chip."
        )?;
    }
    for port in ports {
        let (vendor, product) = port.numbers;
        let name = port.product.as_deref().unwrap_or("without a name");
        let is_known = if port.is_known() {
            "a display unit"
        } else {
            "not known here, and not opened unless --port names it"
        };
        writeln!(
            screen,
            "{} {vendor:04x}:{product:04x} {name}: {is_known}",
            port.path
        )?;
    }
    Ok(())
}

fn write_down_blocking(wanted: Wanted, file: Option<PathBuf>) -> Result<(), Box<dyn Error>> {
    list_blocking()?;
    let path = match file {
        Some(path) => path,
        None => {
            let seconds = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs();
            format!("panel-keys-{seconds}.txt").into()
        }
    };
    let mut file = new_file_blocking(&path)?;
    let mut screen = stdout();
    writeln!(
        screen,
        "\nPress each key and turn each knob both ways once, in any order. Hold one key for three seconds, and \
         turn one knob as fast as you can. Then press Enter on the keyboard.\n"
    )?;
    let units = Units::listen(wanted)?;
    let (tells, enough) = channel();
    std::thread::spawn(move || {
        // Without a keyboard there is no line to be read, and the program goes on until it is ended.
        if stdin()
            .read_line(&mut String::new())
            .is_ok_and(|count| count > 0)
        {
            tells.send(()).ok();
        }
    });
    capture_blocking(&units, &enough, &mut screen, &mut file)?;
    writeln!(screen, "It is all in {}.", path.display())?;
    Ok(())
}

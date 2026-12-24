//! Beep Boop: 1960s-style computer sounds that follow the CPU load.

// On Windows, do not open a console alongside the window.
#![windows_subsystem = "windows"]

mod audio;
#[cfg(windows)]
mod console;
mod load;
mod synth;
mod ui;

use std::error::Error;
use std::time::Duration;

use audio::Controls;

const USAGE: &str = "usage: beepboop [SECONDS] [--terminal] [--load PERCENT]

Opens a window, unless given SECONDS to play for or --terminal, which plays
until Ctrl-C. --load sounds as if the CPU were that busy, from 0 to 100,
instead of measuring it.";

#[derive(Debug, Default, PartialEq)]
struct Options {
    duration: Option<Duration>,
    terminal: bool,
    /// Load to use in place of the real one, from 0 to 1.
    fixed_load: Option<f32>,
}

fn parse_args(mut args: impl Iterator<Item = String>) -> Option<Options> {
    let mut options = Options::default();
    while let Some(arg) = args.next() {
        if arg == "--load" {
            let percent: f32 = args.next()?.parse().ok()?;
            if !(0.0..=100.0).contains(&percent) {
                return None;
            }
            options.fixed_load = Some(percent / 100.0);
        } else if arg == "--terminal" {
            options.terminal = true;
        } else if options.duration.is_none() {
            let secs = arg.parse().ok()?;
            options.duration = Some(Duration::try_from_secs_f64(secs).ok()?);
        } else {
            return None;
        }
    }
    Some(options)
}

fn main() -> Result<(), Box<dyn Error>> {
    #[cfg(windows)]
    let has_console = console::attach();

    let result = run();

    #[cfg(windows)]
    if let Err(err) = &result
        && !has_console
    {
        console::show_error(&format!("Beep Boop could not start.\n\n{err}"));
    }
    result
}

fn run() -> Result<(), Box<dyn Error>> {
    let Some(options) = parse_args(std::env::args().skip(1)) else {
        eprintln!("{USAGE}");
        std::process::exit(2);
    };

    // Until the first reading arrives, a load of zero keeps things silent.
    let controls = Controls::new(options.fixed_load.unwrap_or(0.0));
    if options.fixed_load.is_none() {
        load::follow(controls.clone())?;
    }

    if options.duration.is_none() && !options.terminal {
        ui::run(controls, options.fixed_load.is_some())?;
        return Ok(());
    }

    #[cfg(windows)]
    if options.terminal && options.duration.is_none() {
        console::open();
        println!("Playing. Press Ctrl-C or close this window to stop.");
    }

    let _stream = audio::play(controls)?;
    match options.duration {
        Some(duration) => std::thread::sleep(duration),
        None => loop {
            std::thread::park();
        },
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(args: &str) -> Option<Options> {
        parse_args(args.split_whitespace().map(String::from))
    }

    #[test]
    fn arguments() {
        let options = |secs: Option<u64>, terminal, fixed_load| {
            Some(Options {
                duration: secs.map(Duration::from_secs),
                terminal,
                fixed_load,
            })
        };
        assert_eq!(parse(""), options(None, false, None));
        assert_eq!(parse("10"), options(Some(10), false, None));
        assert_eq!(parse("--terminal"), options(None, true, None));
        assert_eq!(parse("10 --load 50"), options(Some(10), false, Some(0.5)));
        assert_eq!(parse("--load 100 5"), options(Some(5), false, Some(1.0)));
        for bad in ["x", "-1", "1 2", "--load", "--load 101", "--load nan"] {
            assert_eq!(parse(bad), None, "{bad}");
        }
    }
}

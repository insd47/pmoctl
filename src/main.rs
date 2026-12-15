use anyhow::{Result, bail};
use clap::{CommandFactory, Parser, Subcommand, ValueEnum};
use clap_complete::Shell;
use keyboard::{Key, Keyboard, Layer, Os, Position};
use std::io::{self, Write};
use std::process::ExitCode;

mod keyboard;

/// Control a PMO keyboard running PMOHUB firmware
#[derive(Parser)]
#[command(version)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Show the keyboard, its OS layout and its lights
    Status,
    /// Read or switch the OS layout, as Fn+A (win) and Fn+S (mac) do
    #[command(subcommand)]
    Os(OsCommand),
    /// Read or switch the lights without changing their brightness, effect or color
    #[command(subcommand)]
    Light(LightCommand),
    /// Read or remap the keys stored on the keyboard
    #[command(subcommand)]
    Key(KeyCommand),
    /// Read or set how long the keyboard waits idle before it sleeps
    #[command(subcommand)]
    Sleep(SleepCommand),
    /// Print a completion script for a shell, such as `pmoctl completions zsh > ~/.zfunc/_pmoctl`
    Completions { shell: Shell },
}

#[derive(Subcommand)]
enum OsCommand {
    /// Print the current OS layout
    Get,
    /// Switch to the Windows or macOS layout
    Set { os: Os },
}

#[derive(Subcommand)]
enum LightCommand {
    /// Print whether each light zone is on
    Get,
    /// Turn every light zone on or off
    Set { state: Switch },
}

#[derive(Subcommand)]
enum KeyCommand {
    /// Print the key at a position, such as base:15 or fn:0,15
    Get { position: Position },
    /// Store a key at a position, such as `LCtrl+LGui+Q` or `VolumeIncrement`
    Set {
        position: Position,
        key: Key,
        /// Overwrite a vendor function key, such as Fn or a Bluetooth switch
        #[arg(long)]
        force: bool,
    },
    /// Restore the factory key at a position
    Reset { position: Position },
    /// Print every assigned key of a layer: base, fn, 2 or 3
    List { layer: Layer },
    /// Print the key names `key set` accepts
    Names,
}

#[derive(Subcommand)]
enum SleepCommand {
    /// Print the sleep and deep sleep times
    Get,
    /// Sleep after this many idle minutes, as the PMOHUB app offers
    Set {
        #[arg(value_parser = clap::value_parser!(u32).range(1..=60))]
        minutes: u32,
    },
}

#[derive(Clone, Copy, PartialEq, ValueEnum)]
enum Switch {
    On,
    Off,
}

fn main() -> ExitCode {
    let Err(error) = run(Cli::parse()) else {
        return ExitCode::SUCCESS;
    };

    // A reader that stops early, like `head`, closes the pipe; that is not a failure of pmoctl.
    if error
        .downcast_ref::<io::Error>()
        .is_some_and(|error| error.kind() == io::ErrorKind::BrokenPipe)
    {
        return ExitCode::SUCCESS;
    }

    eprintln!("error: {error:#}");
    ExitCode::FAILURE
}

fn run(cli: Cli) -> Result<()> {
    let mut out = io::stdout().lock();

    if let Command::Completions { shell } = cli.command {
        clap_complete::generate(shell, &mut Cli::command(), "pmoctl", &mut out);
        return Ok(());
    }

    if let Command::Key(KeyCommand::Names) = cli.command {
        writeln!(out, "Keyboard keys, which combine with modifiers as LCtrl+LGui+Q:")?;
        for name in Key::keyboard_names() {
            writeln!(out, "  {name}")?;
        }

        writeln!(out, "Media keys, which take no modifiers:")?;
        for name in Key::consumer_names() {
            writeln!(out, "  {name}")?;
        }

        return Ok(());
    }

    let keyboard = Keyboard::open()?;

    match cli.command {
        Command::Status => {
            let settings = keyboard.settings()?;
            let Keyboard { name, info, .. } = &keyboard;

            writeln!(out, "{name} ({:04X}:{:04X})", info.vendor_id, info.product_id)?;
            writeln!(out, "{:<10}{}, protocol {}", "firmware", info.firmware, info.protocol)?;
            writeln!(out, "{:<10}{}", "os", settings.os()?)?;

            for &zone in &info.zones {
                let state = if settings.light(zone) { "on" } else { "off" };
                writeln!(out, "{:<10}{state}", zone.to_string())?;
            }
        }

        Command::Os(OsCommand::Get) => writeln!(out, "{}", keyboard.settings()?.os()?)?,
        Command::Os(OsCommand::Set { os }) => keyboard.update(|settings| settings.set_os(os))?,

        Command::Light(LightCommand::Get) => {
            let settings = keyboard.settings()?;

            for &zone in &keyboard.info.zones {
                let state = if settings.light(zone) { "on" } else { "off" };
                writeln!(out, "{:<10}{state}", zone.to_string())?;
            }
        }

        Command::Light(LightCommand::Set { state }) => keyboard.update(|settings| {
            for &zone in &keyboard.info.zones {
                settings.set_light(zone, state == Switch::On);
            }
        })?,

        Command::Key(KeyCommand::Get { position }) => writeln!(out, "{}", keyboard.key(position)?)?,

        Command::Key(KeyCommand::Set { position, key, force }) => {
            let current = keyboard.key(position)?;
            if let Key::Other(_) = current
                && !force
            {
                bail!("{position} holds {current}, which pmoctl cannot name; pass --force to overwrite it");
            }

            keyboard.set_key(position, key)?;
        }

        Command::Key(KeyCommand::Reset { position }) => {
            let factory = keyboard.factory_key(position)?;
            keyboard.set_key(position, factory)?;
        }

        Command::Key(KeyCommand::List { layer }) => {
            for (slot, key) in keyboard.layer(layer)?.into_iter().enumerate() {
                if key != Key::None {
                    writeln!(out, "{:<9}{key}", format!("{layer}:{slot}"))?;
                }
            }
        }

        Command::Sleep(SleepCommand::Get) => {
            let settings = keyboard.settings()?;
            let describe = |seconds: Option<u32>| match seconds {
                Some(seconds) if seconds % 60 == 0 => format!("{} min", seconds / 60),
                Some(seconds) => format!("{seconds} s"),
                None => "never".to_owned(),
            };

            writeln!(out, "{:<11}{}", "sleep", describe(settings.sleep()))?;
            writeln!(out, "{:<11}{}", "deep sleep", describe(settings.deep_sleep()))?;
        }

        Command::Sleep(SleepCommand::Set { minutes }) => {
            keyboard.update(|settings| settings.set_sleep(minutes * 60))?
        }

        Command::Key(KeyCommand::Names) | Command::Completions { .. } => {
            unreachable!("handled before opening the keyboard")
        }
    }

    Ok(())
}

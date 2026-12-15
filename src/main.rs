use anyhow::Result;
use clap::{Parser, Subcommand, ValueEnum};
use keyboard::{Keyboard, Os, Zone};

mod keyboard;

/// PMOHUB 펌웨어를 쓰는 PMO 키보드를 제어합니다
#[derive(Parser)]
#[command(version)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// 키보드 정보와 OS 배열, 조명 상태를 출력합니다
    Status,
    /// OS 배열을 출력하거나, Fn+A(win)와 Fn+S(mac)처럼 전환합니다
    Os { os: Option<Os> },
    /// 조명 상태를 출력하거나, 밝기는 그대로 두고 모든 조명 영역을 켜고 끕니다
    Light { state: Option<Switch> },
}

#[derive(Clone, Copy, PartialEq, ValueEnum)]
enum Switch {
    On,
    Off,
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let keyboard = Keyboard::open()?;

    match cli.command {
        Command::Status => {
            let settings = keyboard.settings()?;
            let Keyboard { name, info, .. } = &keyboard;

            println!("{name} ({:04X}:{:04X})", info.vendor_id, info.product_id);
            println!("{:<10}{:#06X}, protocol {}", "firmware", info.firmware, info.protocol);
            println!("{:<10}{}", "os", settings.os()?);

            for zone in Zone::ALL {
                println!(
                    "{:<10}{}",
                    zone.to_string(),
                    if settings.light(zone) { "on" } else { "off" }
                );
            }
        }

        Command::Os { os: None } => println!("{}", keyboard.settings()?.os()?),
        Command::Os { os: Some(os) } => keyboard.update(|settings| settings.set_os(os))?,

        Command::Light { state: None } => {
            let settings = keyboard.settings()?;

            for zone in Zone::ALL {
                println!(
                    "{:<10}{}",
                    zone.to_string(),
                    if settings.light(zone) { "on" } else { "off" }
                );
            }
        }

        Command::Light { state: Some(state) } => keyboard.update(|settings| {
            for zone in Zone::ALL {
                settings.set_light(zone, state == Switch::On);
            }
        })?,
    }

    Ok(())
}

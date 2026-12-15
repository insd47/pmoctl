use super::protocol::{
    BACKLIGHT_SWITCH, DEEP_SLEEP, LIGHT_OFF, LIGHT_ON, LOGO_SWITCH, NEVER, OS, OS_MAC, OS_WIN, SETTINGS_BYTES,
    SIDE_SWITCH, SLEEP, SLEEP_BYTES,
};
use anyhow::{Result, bail};
use clap::ValueEnum;
use std::fmt;

// Only the fields pmoctl changes are interpreted; every other byte is written back as it was read.
pub struct Settings(pub [u8; SETTINGS_BYTES]);

impl Settings {
    pub fn os(&self) -> Result<Os> {
        match self.0[OS] {
            OS_WIN => Ok(Os::Win),
            OS_MAC => Ok(Os::Mac),
            value => bail!("unknown OS layout value {value}"),
        }
    }

    pub fn set_os(&mut self, os: Os) {
        self.0[OS] = match os {
            Os::Win => OS_WIN,
            Os::Mac => OS_MAC,
        };
    }

    pub fn light(&self, zone: Zone) -> bool {
        self.0[zone.switch()] == LIGHT_ON
    }

    pub fn set_light(&mut self, zone: Zone, on: bool) {
        self.0[zone.switch()] = if on { LIGHT_ON } else { LIGHT_OFF };
    }

    /// Idle seconds before the keyboard sleeps, or `None` when it never does.
    pub fn sleep(&self) -> Option<u32> {
        self.seconds(SLEEP)
    }

    pub fn set_sleep(&mut self, seconds: u32) {
        let [first, second, third, _] = seconds.min(NEVER - 1).to_le_bytes();
        self.0[SLEEP..][..SLEEP_BYTES].copy_from_slice(&[first, second, third]);
    }

    /// Idle seconds before the keyboard sleeps deeply, or `None` when it never does.
    pub fn deep_sleep(&self) -> Option<u32> {
        self.seconds(DEEP_SLEEP)
    }

    fn seconds(&self, at: usize) -> Option<u32> {
        let [first, second, third] = self.0[at..][..SLEEP_BYTES] else {
            unreachable!("three bytes")
        };
        let seconds = u32::from_le_bytes([first, second, third, 0]);
        (seconds != NEVER).then_some(seconds)
    }
}

#[derive(Clone, Copy, PartialEq, Debug, ValueEnum)]
pub enum Os {
    Win,
    Mac,
}

impl fmt::Display for Os {
    fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        formatter.write_str(match self {
            Os::Win => "win",
            Os::Mac => "mac",
        })
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Zone {
    Backlight,
    Logo,
    Side,
}

impl Zone {
    fn switch(self) -> usize {
        match self {
            Zone::Backlight => BACKLIGHT_SWITCH,
            Zone::Logo => LOGO_SWITCH,
            Zone::Side => SIDE_SWITCH,
        }
    }
}

impl fmt::Display for Zone {
    fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        formatter.write_str(match self {
            Zone::Backlight => "backlight",
            Zone::Logo => "logo",
            Zone::Side => "side",
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ZONES: [Zone; 3] = [Zone::Backlight, Zone::Logo, Zone::Side];

    // Read from an Aurora 80 (firmware v1.13, protocol 3) in macOS layout with every light on.
    fn aurora80() -> Settings {
        let mut block = [0; SETTINGS_BYTES];
        block[..30].copy_from_slice(&[
            0x00, 0x00, 0x01, 0xA0, 0x03, 0x01, 0x00, 0xFF, 0x00, 0x00, //
            0x00, 0x00, 0x01, 0xA0, 0x03, 0x01, 0x00, 0xFF, 0x00, 0x00, //
            0x00, 0x01, 0xA0, 0x03, 0x01, 0x00, 0xFF, 0x00, 0x00, 0x00,
        ]);
        block[38..52].copy_from_slice(&[1, 1, 0, 0, 2, 0, 0, 0, 180, 0, 0, 255, 255, 255]);
        Settings(block)
    }

    #[test]
    fn reads_the_captured_layout() {
        let settings = aurora80();

        assert_eq!(settings.os().unwrap(), Os::Mac);
        assert!(ZONES.iter().all(|&zone| settings.light(zone)));
    }

    #[test]
    fn switching_touches_only_the_switch_bytes() {
        let mut settings = aurora80();
        let before = settings.0;

        settings.set_os(Os::Win);
        ZONES.iter().for_each(|&zone| settings.set_light(zone, false));

        let changed: Vec<usize> = (0..SETTINGS_BYTES)
            .filter(|&index| settings.0[index] != before[index])
            .collect();
        assert_eq!(changed, [BACKLIGHT_SWITCH, LOGO_SWITCH, SIDE_SWITCH, OS]);
        assert_eq!(settings.0[3], 0xA0, "brightness survives turning the backlight off");
    }

    #[test]
    fn reads_and_writes_sleep_times_in_seconds() {
        let mut settings = aurora80();
        assert_eq!((settings.sleep(), settings.deep_sleep()), (Some(180), None));

        settings.set_sleep(600);
        assert_eq!(settings.0[SLEEP..SLEEP + 3], [0x58, 0x02, 0x00]);
        assert_eq!(settings.sleep(), Some(600));
        assert_eq!(settings.deep_sleep(), None, "deep sleep stays untouched");
    }

    #[test]
    fn unknown_os_value_is_an_error() {
        let mut settings = aurora80();
        settings.0[OS] = 2;

        assert!(settings.os().is_err());
    }
}

use super::protocol::{
    BACKLIGHT_SWITCH, LIGHT_OFF, LIGHT_ON, LOGO_SWITCH, OS, OS_MAC, OS_WIN, SETTINGS_BYTES, SIDE_SWITCH,
};
use anyhow::{Result, bail};
use clap::ValueEnum;
use std::fmt;

// 바꾸는 필드만 해석하고, 나머지 바이트는 읽은 그대로 다시 씁니다.
pub struct Settings(pub [u8; SETTINGS_BYTES]);

impl Settings {
    pub fn os(&self) -> Result<Os> {
        match self.0[OS] {
            OS_WIN => Ok(Os::Win),
            OS_MAC => Ok(Os::Mac),
            value => bail!("알 수 없는 OS 배열 값 {value}입니다"),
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

#[derive(Clone, Copy)]
pub enum Zone {
    Backlight,
    Logo,
    Side,
}

impl Zone {
    pub const ALL: [Zone; 3] = [Zone::Backlight, Zone::Logo, Zone::Side];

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

    // Aurora 80(펌웨어 0x0113, 프로토콜 3)에서 Mac 배열에 조명을 모두 켠 상태로 읽은 값입니다.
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
        assert!(Zone::ALL.iter().all(|&zone| settings.light(zone)));
    }

    #[test]
    fn switching_touches_only_the_switch_bytes() {
        let mut settings = aurora80();
        let before = settings.0;

        settings.set_os(Os::Win);
        Zone::ALL.iter().for_each(|&zone| settings.set_light(zone, false));

        let changed: Vec<usize> = (0..SETTINGS_BYTES)
            .filter(|&index| settings.0[index] != before[index])
            .collect();
        assert_eq!(changed, [BACKLIGHT_SWITCH, LOGO_SWITCH, SIDE_SWITCH, OS]);
        assert_eq!(settings.0[3], 0xA0, "brightness survives turning the backlight off");
    }

    #[test]
    fn unknown_os_value_is_an_error() {
        let mut settings = aurora80();
        settings.0[OS] = 2;

        assert!(settings.os().is_err());
    }
}

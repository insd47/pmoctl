use super::protocol::{INFO_BACKLIGHT, INFO_BYTES, INFO_LOGO_LIGHT, INFO_SIDE_LIGHT};
use super::settings::Zone;
use std::fmt;

pub struct Info {
    pub vendor_id: u16,
    pub product_id: u16,
    pub firmware: Firmware,
    pub protocol: u8,
    pub zones: Vec<Zone>,
}

impl Info {
    pub fn parse(block: &[u8; INFO_BYTES]) -> Self {
        let zones = [
            (INFO_BACKLIGHT, Zone::Backlight),
            (INFO_LOGO_LIGHT, Zone::Logo),
            (INFO_SIDE_LIGHT, Zone::Side),
        ]
        .into_iter()
        .filter(|&(flag, _)| block[flag] == 1)
        .map(|(_, zone)| zone)
        .collect();

        Info {
            vendor_id: u16::from_le_bytes([block[2], block[3]]),
            product_id: u16::from_le_bytes([block[4], block[5]]),
            firmware: Firmware(u16::from_le_bytes([block[6], block[7]])),
            protocol: block[8],
            zones,
        }
    }
}

// The vendor writes firmware 0x0113 as v1.13: the bytes read as hexadecimal digits.
pub struct Firmware(pub u16);

impl fmt::Display for Firmware {
    fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        let [minor, major] = self.0.to_le_bytes();
        write!(formatter, "v{major:x}.{minor:02x}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // The device info an Aurora 80 on firmware v1.13 returns over USB.
    const AURORA80: [u8; 32] = [
        0xAA, 0xBB, 0xB0, 0x36, 0x04, 0x30, 0x13, 0x01, 0x03, 0x01, 0x00, 0x00, 0x80, 0x0C, 0x01, 0x15, //
        0xA0, 0x06, 0x01, 0x01, 0x04, 0xA0, 0x06, 0x06, 0x00, 0x01, 0x04, 0x2B, 0xA0, 0x06, 0x01, 0x00,
    ];

    fn parse(prefix: &[u8]) -> Info {
        let mut block = [0; INFO_BYTES];
        block[..prefix.len()].copy_from_slice(prefix);
        Info::parse(&block)
    }

    #[test]
    fn parses_the_aurora80_reply() {
        let info = parse(&AURORA80);

        assert_eq!((info.vendor_id, info.product_id, info.protocol), (0x36B0, 0x3004, 3));
        assert_eq!(info.firmware.to_string(), "v1.13");
        assert_eq!(info.zones, [Zone::Backlight, Zone::Logo, Zone::Side]);
    }

    #[test]
    fn a_board_without_side_lights_lists_only_its_zones() {
        let mut block = AURORA80;
        block[INFO_SIDE_LIGHT] = 0;

        assert_eq!(parse(&block).zones, [Zone::Backlight, Zone::Logo]);
    }
}

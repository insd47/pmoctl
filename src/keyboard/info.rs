use super::protocol::INFO_BYTES;

pub struct Info {
    pub vendor_id: u16,
    pub product_id: u16,
    pub firmware: u16,
    pub protocol: u8,
}

impl Info {
    pub fn parse(block: &[u8; INFO_BYTES]) -> Self {
        Info {
            vendor_id: u16::from_le_bytes([block[2], block[3]]),
            product_id: u16::from_le_bytes([block[4], block[5]]),
            firmware: u16::from_le_bytes([block[6], block[7]]),
            protocol: block[8],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_the_aurora80_reply() {
        let mut block = [0; INFO_BYTES];
        block[..9].copy_from_slice(&[0xAA, 0xBB, 0xB0, 0x36, 0x04, 0x30, 0x13, 0x01, 0x03]);

        let info = Info::parse(&block);
        assert_eq!((info.vendor_id, info.product_id), (0x36B0, 0x3004));
        assert_eq!((info.firmware, info.protocol), (0x0113, 3));
    }
}

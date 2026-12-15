// The keyboard answers with reports of its own size: 64 bytes over USB, 32 bytes through the 2.4G receiver.

const OUTPUT: u8 = 0x90;
const REPORT_SIZE: u8 = 0x74;
const REPORT_COUNT: u8 = 0x94;
const REPORT_ID: u8 = 0x84;
const LONG_ITEM: u8 = 0xFE;

/// The payload size of the first output report in a HID report descriptor, without the report ID.
pub fn output_bytes(descriptor: &[u8]) -> Option<usize> {
    let (mut size_bits, mut count) = (0, 0);
    let mut rest = descriptor;

    while let [prefix, tail @ ..] = rest {
        if *prefix == LONG_ITEM {
            let length = usize::from(*tail.first()?);
            rest = tail.get(2 + length..)?;
            continue;
        }

        let length = match prefix & 0x03 {
            3 => 4,
            short => usize::from(short),
        };
        let data = tail.get(..length)?;
        let value = data.iter().rev().fold(0, |value, &byte| value << 8 | usize::from(byte));

        match prefix & 0xFC {
            REPORT_SIZE => size_bits = value,
            REPORT_COUNT => count = value,
            OUTPUT => return Some(size_bits * count / 8),
            REPORT_ID => return None,
            _ => {}
        }

        rest = &tail[length..];
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    // The vendor collection of QMK's raw HID interface, as the Aurora 80 reports it over USB.
    const USB: [u8; 34] = [
        0x06, 0x60, 0xFF, 0x09, 0x61, 0xA1, 0x01, 0x09, 0x62, 0x15, 0x00, 0x26, 0xFF, 0x00, 0x95, 0x40, 0x75, 0x08,
        0x81, 0x02, 0x09, 0x63, 0x15, 0x00, 0x26, 0xFF, 0x00, 0x95, 0x40, 0x75, 0x08, 0x91, 0x02, 0xC0,
    ];

    #[test]
    fn reads_the_output_report_size() {
        assert_eq!(output_bytes(&USB), Some(64));
    }

    #[test]
    fn follows_a_smaller_report_count() {
        let mut receiver = USB;
        receiver[28] = 0x20;

        assert_eq!(output_bytes(&receiver), Some(32));
    }

    #[test]
    fn numbered_or_truncated_descriptors_have_no_answer() {
        assert_eq!(output_bytes(&[0x85, 0x01, 0x95, 0x40, 0x75, 0x08, 0x91, 0x02]), None);
        assert_eq!(output_bytes(&USB[..20]), None);
        assert_eq!(output_bytes(&[0x95]), None);
    }
}

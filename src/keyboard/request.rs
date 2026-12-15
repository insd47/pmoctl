use super::protocol::{HEADER_BYTES, MAGIC, SUCCESS, VIA_UNHANDLED};
use anyhow::{Result, anyhow};

// A request is the header `MAGIC command offset(LE16) length`, with any data from byte 8.
pub struct Request {
    pub command: u8,
    offset: u16,
    length: u8,
}

impl Request {
    pub fn new(command: u8, offset: usize, length: usize) -> Self {
        let offset = u16::try_from(offset).expect("protocol blocks are far shorter than 64 KiB");
        let length = u8::try_from(length).expect("a chunk fits one report");
        Request {
            command,
            offset,
            length,
        }
    }

    // hidapi expects the report ID 0 in front of unnumbered reports.
    pub fn encode(&self, data: &[u8], report_bytes: usize) -> Vec<u8> {
        let mut report = vec![0; report_bytes + 1];
        let [offset_low, offset_high] = self.offset.to_le_bytes();
        report[1..6].copy_from_slice(&[MAGIC, self.command, offset_low, offset_high, self.length]);
        report[1 + HEADER_BYTES..][..data.len()].copy_from_slice(data);
        report
    }

    // `None` marks a late reply to an earlier request, which the caller skips.
    pub fn accepts(&self, reply: &[u8]) -> Option<Result<()>> {
        let Request { command, offset, .. } = *self;
        let [offset_low, offset_high] = offset.to_le_bytes();

        match *reply {
            [VIA_UNHANDLED, echoed, ..] if echoed == command => {
                Some(Err(anyhow!("the keyboard runs VIA firmware, not PMOHUB firmware")))
            }
            [MAGIC, echoed, low, high, _, _, _, flag, ..]
                if echoed == command && low == offset_low && high == offset_high =>
            {
                let rejected = || anyhow!("the keyboard rejected command {command:#04X} with status {flag:#04X}");
                Some((flag == SUCCESS).then_some(()).ok_or_else(rejected))
            }
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_an_offset_past_one_byte_little_endian() {
        let report = Request::new(0x15, 0x0138, 8).encode(&[1, 2, 3, 4, 5, 6, 7, 8], 64);

        assert_eq!(report.len(), 65);
        assert_eq!(report[..6], [0x00, MAGIC, 0x15, 0x38, 0x01, 8]);
        assert_eq!(report[9..17], [1, 2, 3, 4, 5, 6, 7, 8]);
        assert!(report[17..].iter().all(|&byte| byte == 0));
    }

    #[test]
    fn a_full_chunk_fills_the_report() {
        let report = Request::new(0x15, 0, 24).encode(&[0xEE; 24], 32);

        assert_eq!(report.len(), 33);
        assert_eq!(report[32], 0xEE);
    }

    #[test]
    fn matches_only_the_echoed_command_and_offset() {
        let request = Request::new(0x14, 56, 8);

        assert!(matches!(
            request.accepts(&[MAGIC, 0x14, 56, 0, 8, 0, 0, SUCCESS]),
            Some(Ok(()))
        ));
        assert!(request.accepts(&[MAGIC, 0x14, 0, 0, 56, 0, 0, SUCCESS]).is_none());
        assert!(request.accepts(&[MAGIC, 0x12, 56, 0, 8, 0, 0, SUCCESS]).is_none());
        assert!(request.accepts(&[MAGIC, 0x14, 56]).is_none());
    }

    #[test]
    fn failure_flag_and_via_firmware_are_errors() {
        let request = Request::new(0x10, 0, 56);

        assert!(matches!(
            request.accepts(&[MAGIC, 0x10, 0, 0, 56, 0, 0, 0x0F]),
            Some(Err(_))
        ));
        assert!(matches!(
            request.accepts(&[VIA_UNHANDLED, 0x10, 0, 0, 56]),
            Some(Err(_))
        ));
    }
}

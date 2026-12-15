use super::protocol::{HEADER_BYTES, MAGIC, REPORT_BYTES, SUCCESS, VIA_UNHANDLED};
use anyhow::{Result, anyhow};

// 요청 하나는 `MAGIC command offset(LE16) length` 헤더와, 8번 바이트부터 시작하는 데이터로 이루어집니다.
pub struct Request {
    pub command: u8,
    offset: u16,
    length: u8,
}

impl Request {
    pub fn new(command: u8, offset: usize, length: usize) -> Self {
        let offset = u16::try_from(offset).expect("정보와 설정 블록은 64KiB보다 훨씬 짧습니다");
        let length = u8::try_from(length).expect("청크 하나는 리포트 하나에 들어갑니다");
        Request {
            command,
            offset,
            length,
        }
    }

    // hidapi는 번호 없는 리포트에도 맨 앞에 리포트 ID 0을 요구합니다.
    pub fn encode(&self, data: &[u8]) -> [u8; REPORT_BYTES + 1] {
        let mut report = [0; REPORT_BYTES + 1];
        let [offset_low, offset_high] = self.offset.to_le_bytes();
        report[1..6].copy_from_slice(&[MAGIC, self.command, offset_low, offset_high, self.length]);
        report[1 + HEADER_BYTES..][..data.len()].copy_from_slice(data);
        report
    }

    // `None`은 이전 요청에 대한 늦은 응답이므로 건너뛰라는 뜻입니다.
    pub fn accepts(&self, reply: &[u8]) -> Option<Result<()>> {
        let Request { command, offset, .. } = *self;
        let [offset_low, offset_high] = offset.to_le_bytes();

        match *reply {
            [VIA_UNHANDLED, echoed, ..] if echoed == command => {
                Some(Err(anyhow!("PMOHUB 펌웨어가 아닌 VIA 펌웨어가 응답했습니다")))
            }
            [MAGIC, echoed, low, high, _, _, _, flag, ..]
                if echoed == command && low == offset_low && high == offset_high =>
            {
                let rejected = || anyhow!("키보드가 {command:#04X} 명령을 상태 {flag:#04X}로 거부했습니다");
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
        let request = Request::new(0x15, 0x0138, 8);
        let report = request.encode(&[1, 2, 3, 4, 5, 6, 7, 8]);

        assert_eq!(report[..6], [0x00, MAGIC, 0x15, 0x38, 0x01, 8]);
        assert_eq!(report[9..17], [1, 2, 3, 4, 5, 6, 7, 8]);
        assert!(report[17..].iter().all(|&byte| byte == 0));
    }

    #[test]
    fn a_full_chunk_fills_the_report() {
        let request = Request::new(0x15, 0, REPORT_BYTES - HEADER_BYTES);
        let report = request.encode(&[0xEE; REPORT_BYTES - HEADER_BYTES]);

        assert_eq!(report[REPORT_BYTES], 0xEE);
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

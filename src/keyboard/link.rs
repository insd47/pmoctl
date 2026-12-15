use super::protocol::{CHUNK_BYTES, HEADER_BYTES, REPORT_BYTES, START, STOP};
use super::request::Request;
use anyhow::{Result, bail};
use hidapi::HidDevice;
use std::time::{Duration, Instant};

const REPLY_TIMEOUT: Duration = Duration::from_secs(1);

pub struct Link {
    device: HidDevice,
}

impl Link {
    pub fn new(device: HidDevice) -> Self {
        Link { device }
    }

    pub fn session<T>(&self, work: impl FnOnce(&Self) -> Result<T>) -> Result<T> {
        self.exchange(&Request::new(START, 0, CHUNK_BYTES), &[])?;
        let result = work(self);
        let stopped = self.exchange(&Request::new(STOP, 0, CHUNK_BYTES), &[]);

        let value = result?;
        stopped?;
        Ok(value)
    }

    pub fn read<const BYTES: usize>(&self, command: u8) -> Result<[u8; BYTES]> {
        let mut block = [0; BYTES];

        for (index, chunk) in block.chunks_mut(CHUNK_BYTES).enumerate() {
            let reply = self.exchange(&Request::new(command, index * CHUNK_BYTES, chunk.len()), &[])?;
            chunk.copy_from_slice(&reply[HEADER_BYTES..][..chunk.len()]);
        }

        Ok(block)
    }

    pub fn write(&self, command: u8, block: &[u8]) -> Result<()> {
        for (index, chunk) in block.chunks(CHUNK_BYTES).enumerate() {
            self.exchange(&Request::new(command, index * CHUNK_BYTES, chunk.len()), chunk)?;
        }

        Ok(())
    }

    fn exchange(&self, request: &Request, data: &[u8]) -> Result<[u8; REPORT_BYTES]> {
        self.device.write(&request.encode(data))?;
        let deadline = Instant::now() + REPLY_TIMEOUT;

        loop {
            let remaining = deadline.saturating_duration_since(Instant::now());
            let timeout_ms = i32::try_from(remaining.as_millis()).unwrap_or(i32::MAX);

            let mut reply = [0; REPORT_BYTES];
            let read = self.device.read_timeout(&mut reply, timeout_ms)?;
            if read == 0 {
                bail!("{:#04X} 명령에 대한 응답이 없습니다", request.command);
            }

            if let Some(verdict) = request.accepts(&reply[..read]) {
                return verdict.map(|()| reply);
            }
        }
    }
}

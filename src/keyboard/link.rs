use super::protocol::{HEADER_BYTES, START, STOP};
use super::request::Request;
use anyhow::{Result, bail};
use hidapi::HidDevice;
use std::time::{Duration, Instant};

const REPLY_TIMEOUT: Duration = Duration::from_secs(1);
const ATTEMPTS: usize = 3;

pub struct Link {
    device: HidDevice,
    report_bytes: usize,
}

impl Link {
    pub fn new(device: HidDevice, report_bytes: usize) -> Self {
        Link { device, report_bytes }
    }

    pub fn session<T>(&self, work: impl FnOnce(&Self) -> Result<T>) -> Result<T> {
        self.exchange(&Request::new(START, 0, self.chunk_bytes()), &[])?;
        let result = work(self);
        let stopped = self.exchange(&Request::new(STOP, 0, self.chunk_bytes()), &[]);

        let value = result?;
        stopped?;
        Ok(value)
    }

    pub fn read<const BYTES: usize>(&self, command: u8, offset: usize) -> Result<[u8; BYTES]> {
        let mut block = [0; BYTES];
        let chunk_bytes = self.chunk_bytes();

        for (index, chunk) in block.chunks_mut(chunk_bytes).enumerate() {
            let request = Request::new(command, offset + index * chunk_bytes, chunk.len());
            let reply = self.exchange(&request, &[])?;
            chunk.copy_from_slice(&reply[HEADER_BYTES..][..chunk.len()]);
        }

        Ok(block)
    }

    pub fn write(&self, command: u8, offset: usize, block: &[u8]) -> Result<()> {
        let chunk_bytes = self.chunk_bytes();

        for (index, chunk) in block.chunks(chunk_bytes).enumerate() {
            let request = Request::new(command, offset + index * chunk_bytes, chunk.len());
            self.exchange(&request, chunk)?;
        }

        Ok(())
    }

    fn chunk_bytes(&self) -> usize {
        self.report_bytes - HEADER_BYTES
    }

    // Resending is safe: every command reads, or writes the same bytes to the same place.
    fn exchange(&self, request: &Request, data: &[u8]) -> Result<Vec<u8>> {
        let report = request.encode(data, self.report_bytes);

        for _ in 0..ATTEMPTS {
            self.device.write(&report)?;

            if let Some(reply) = self.reply(request)? {
                return Ok(reply);
            }
        }

        bail!("no reply to command {:#04X}", request.command)
    }

    fn reply(&self, request: &Request) -> Result<Option<Vec<u8>>> {
        let deadline = Instant::now() + REPLY_TIMEOUT;

        loop {
            let remaining = deadline.saturating_duration_since(Instant::now());
            let timeout_ms = i32::try_from(remaining.as_millis()).unwrap_or(i32::MAX);

            let mut reply = vec![0; self.report_bytes];
            let read = self.device.read_timeout(&mut reply, timeout_ms)?;
            if read == 0 {
                return Ok(None);
            }

            if let Some(verdict) = request.accepts(&reply[..read]) {
                return verdict.map(|()| Some(reply));
            }
        }
    }
}

use anyhow::{Context, Result, bail};
use hidapi::{DeviceInfo, HidApi, MAX_REPORT_DESCRIPTOR_SIZE};
use link::Link;
use protocol::{
    GET_FACTORY_LAYER, GET_INFO, GET_LAYER, GET_SETTINGS, HEADER_BYTES, LAYER_BYTES, P75_FIRMWARE_WITHOUT_SLOT_WRITES,
    P75_PRODUCT_ID, SET_LAYER, SET_SETTINGS, SETTINGS_LAYOUT_VERSION, SLOT_BYTES, USAGE, USAGE_PAGE, VENDOR_ID,
};

pub use info::Info;
pub use key::Key;
pub use position::{Layer, Position};
pub use settings::{Os, Settings};

mod descriptor;
mod info;
mod key;
mod link;
mod position;
mod protocol;
mod request;
mod settings;

pub struct Keyboard {
    pub name: String,
    pub info: Info,
    link: Link,
}

impl Keyboard {
    /// Opens the first PMO interface that answers the PMOHUB protocol, over USB or the 2.4G receiver.
    pub fn open() -> Result<Self> {
        let api = HidApi::new()?;
        let candidates = api
            .device_list()
            .filter(|device| device.vendor_id() == VENDOR_ID)
            .filter(|device| device.usage_page() == USAGE_PAGE && device.usage() == USAGE);

        let mut refusals = Vec::new();

        for candidate in candidates {
            match Keyboard::probe(&api, candidate) {
                Ok(keyboard) => return Ok(keyboard),
                Err(error) => refusals.push(format!("{:04X}: {error:#}", candidate.product_id())),
            }
        }

        if refusals.is_empty() {
            bail!("no PMO keyboard is connected");
        }

        bail!(
            "no connected PMO keyboard answers the PMOHUB protocol\n  {}",
            refusals.join("\n  ")
        )
    }

    pub fn settings(&self) -> Result<Settings> {
        self.link.session(|link| link.read(GET_SETTINGS, 0).map(Settings))
    }

    /// Reads the settings block, lets `change` edit it, and writes the whole block back if anything changed.
    pub fn update(&self, change: impl FnOnce(&mut Settings)) -> Result<()> {
        self.link.session(|link| {
            let mut settings = Settings(link.read(GET_SETTINGS, 0)?);
            let before = settings.0;
            change(&mut settings);

            // The block lives in the keyboard's flash; rewriting an unchanged block only wears it.
            if settings.0 == before {
                return Ok(());
            }

            link.write(SET_SETTINGS, 0, &settings.0)
        })
    }

    pub fn key(&self, position: Position) -> Result<Key> {
        let (command, offset) = (GET_LAYER + 2 * position.layer.0, Keyboard::offset(position));
        self.link.session(|link| link.read(command, offset).map(Key::decode))
    }

    pub fn factory_key(&self, position: Position) -> Result<Key> {
        let (command, offset) = (GET_FACTORY_LAYER + position.layer.0, Keyboard::offset(position));
        self.link.session(|link| link.read(command, offset).map(Key::decode))
    }

    pub fn layer(&self, layer: Layer) -> Result<Vec<Key>> {
        let block: [u8; LAYER_BYTES] = self.link.session(|link| link.read(GET_LAYER + 2 * layer.0, 0))?;
        let slots = block.as_chunks::<SLOT_BYTES>().0;
        Ok(slots.iter().map(|&slot| Key::decode(slot)).collect())
    }

    pub fn set_key(&self, position: Position, key: Key) -> Result<()> {
        let Info {
            product_id, firmware, ..
        } = &self.info;
        if (*product_id, firmware.0) == (P75_PRODUCT_ID, P75_FIRMWARE_WITHOUT_SLOT_WRITES) {
            bail!("the P75 on firmware {firmware} does not take single-key writes; use the PMOHUB app");
        }

        let offset = Keyboard::offset(position);
        let (get, set) = (GET_LAYER + 2 * position.layer.0, SET_LAYER + 2 * position.layer.0);

        self.link.session(|link| {
            let current: [u8; SLOT_BYTES] = link.read(get, offset)?;
            if current == key.encode() {
                return Ok(());
            }

            link.write(set, offset, &key.encode())
        })
    }

    fn offset(position: Position) -> usize {
        usize::from(position.slot) * SLOT_BYTES
    }

    fn probe(api: &HidApi, candidate: &DeviceInfo) -> Result<Self> {
        let device = candidate.open_device(api)?;

        let mut descriptor = [0; MAX_REPORT_DESCRIPTOR_SIZE];
        let length = device.get_report_descriptor(&mut descriptor)?;
        let report_bytes = descriptor::output_bytes(&descriptor[..length])
            .filter(|&bytes| bytes > HEADER_BYTES)
            .context("the interface has no output report large enough for the protocol")?;

        let link = Link::new(device, report_bytes);
        let info = Info::parse(&link.session(|link| link.read(GET_INFO, 0))?);

        let protocol = info.protocol;
        if protocol < SETTINGS_LAYOUT_VERSION {
            bail!("protocol version {protocol} predates the settings layout pmoctl knows");
        }

        let name = candidate.product_string().unwrap_or("PMO keyboard").to_owned();
        Ok(Keyboard { name, info, link })
    }
}

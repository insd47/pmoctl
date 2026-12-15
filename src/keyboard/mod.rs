use anyhow::{Result, bail};
use hidapi::{DeviceInfo, HidApi};
use link::Link;
use protocol::{GET_INFO, GET_SETTINGS, SET_SETTINGS, SETTINGS_LAYOUT_VERSION, USAGE, USAGE_PAGE, VENDOR_ID};

pub use info::Info;
pub use settings::{Os, Settings, Zone};

mod info;
mod link;
mod protocol;
mod request;
mod settings;

pub struct Keyboard {
    pub name: String,
    pub info: Info,
    link: Link,
}

impl Keyboard {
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
            bail!("연결된 PMO 키보드가 없습니다");
        }

        bail!(
            "PMOHUB 프로토콜에 응답한 키보드가 없습니다\n  {}",
            refusals.join("\n  ")
        )
    }

    pub fn settings(&self) -> Result<Settings> {
        self.link.session(|link| link.read(GET_SETTINGS).map(Settings))
    }

    pub fn update(&self, change: impl FnOnce(&mut Settings)) -> Result<()> {
        self.link.session(|link| {
            let mut settings = Settings(link.read(GET_SETTINGS)?);
            change(&mut settings);
            link.write(SET_SETTINGS, &settings.0)
        })
    }

    fn probe(api: &HidApi, candidate: &DeviceInfo) -> Result<Self> {
        let link = Link::new(candidate.open_device(api)?);
        let info = Info::parse(&link.session(|link| link.read(GET_INFO))?);

        let protocol = info.protocol;
        if protocol < SETTINGS_LAYOUT_VERSION {
            bail!("프로토콜 버전 {protocol}은 pmoctl이 아는 설정 구조보다 오래되었습니다");
        }

        let name = candidate.product_string().unwrap_or("PMO keyboard").to_owned();
        Ok(Keyboard { name, info, link })
    }
}

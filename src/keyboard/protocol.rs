// PMOHUB 펌웨어가 쓰는 Raw HID 프로토콜이며, 제조사는 RDR이라고 부릅니다. 값은 pmohub.cn 웹 드라이버에서 확인했습니다.

pub const VENDOR_ID: u16 = 0x36B0;
pub const USAGE_PAGE: u16 = 0xFF60;
pub const USAGE: u16 = 0x61;

pub const REPORT_BYTES: usize = 64;
pub const HEADER_BYTES: usize = 8;
pub const CHUNK_BYTES: usize = REPORT_BYTES - HEADER_BYTES;

pub const MAGIC: u8 = 0xAA;
pub const SUCCESS: u8 = 0x55;
pub const VIA_UNHANDLED: u8 = 0xFF;

pub const START: u8 = 0x10;
pub const STOP: u8 = 0x11;
pub const GET_INFO: u8 = 0x12;
pub const GET_SETTINGS: u8 = 0x14;
pub const SET_SETTINGS: u8 = 0x15;

pub const INFO_BYTES: usize = 56;
pub const SETTINGS_BYTES: usize = 64;

// 아래 설정 블록 구조는 이 프로토콜 버전부터 유효합니다. 이전 펌웨어는 같은 값을 다른 위치에 둡니다.
pub const SETTINGS_LAYOUT_VERSION: u8 = 2;
pub const BACKLIGHT_SWITCH: usize = 1;
pub const LOGO_SWITCH: usize = 11;
pub const SIDE_SWITCH: usize = 20;
pub const OS: usize = 39;

pub const LIGHT_ON: u8 = 0;
pub const LIGHT_OFF: u8 = 1;
pub const OS_WIN: u8 = 0;
pub const OS_MAC: u8 = 1;

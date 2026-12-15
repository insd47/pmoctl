// The raw HID protocol of PMOHUB firmware, which the vendor calls RDR. The values come from the pmohub.cn web driver
// and were verified on an Aurora 80.

pub const VENDOR_ID: u16 = 0x36B0;
pub const USAGE_PAGE: u16 = 0xFF60;
pub const USAGE: u16 = 0x61;

pub const HEADER_BYTES: usize = 8;

pub const MAGIC: u8 = 0xAA;
pub const SUCCESS: u8 = 0x55;
pub const VIA_UNHANDLED: u8 = 0xFF;

pub const START: u8 = 0x10;
pub const STOP: u8 = 0x11;
pub const GET_INFO: u8 = 0x12;
pub const GET_SETTINGS: u8 = 0x14;
pub const SET_SETTINGS: u8 = 0x15;
pub const GET_FACTORY_LAYER: u8 = 0x16;
pub const GET_LAYER: u8 = 0x1A;
pub const SET_LAYER: u8 = 0x1B;

pub const INFO_BYTES: usize = 56;
pub const SETTINGS_BYTES: usize = 64;

pub const LAYERS: u8 = 4;
pub const SLOTS: u8 = 128;
pub const SLOT_BYTES: usize = 3;
pub const LAYER_BYTES: usize = SLOTS as usize * SLOT_BYTES;

// The P75 on firmware v1.15 drops single-slot writes; the web driver rewrites all four layers for it instead.
pub const P75_PRODUCT_ID: u16 = 0x302B;
pub const P75_FIRMWARE_WITHOUT_SLOT_WRITES: u16 = 0x0115;

pub const KEYBOARD_KEY: u8 = 0x10;
pub const CONSUMER_KEY: u8 = 0x30;

pub const INFO_BACKLIGHT: usize = 14;
pub const INFO_LOGO_LIGHT: usize = 19;
pub const INFO_SIDE_LIGHT: usize = 25;

// The settings layout below holds from this protocol version on; older firmware keeps the same values elsewhere.
pub const SETTINGS_LAYOUT_VERSION: u8 = 2;
pub const BACKLIGHT_SWITCH: usize = 1;
pub const LOGO_SWITCH: usize = 11;
pub const SIDE_SWITCH: usize = 20;
pub const OS: usize = 39;
pub const SLEEP: usize = 46;
pub const DEEP_SLEEP: usize = 49;

pub const LIGHT_ON: u8 = 0;
pub const LIGHT_OFF: u8 = 1;
pub const OS_WIN: u8 = 0;
pub const OS_MAC: u8 = 1;

// Sleep times are seconds in three little-endian bytes; all ones means never.
pub const SLEEP_BYTES: usize = 3;
pub const NEVER: u32 = 0xFF_FFFF;

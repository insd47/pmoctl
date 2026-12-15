use super::protocol::{CONSUMER_KEY, KEYBOARD_KEY, SLOT_BYTES};
use anyhow::{Context, Error, Result, bail};
use rmk_types::keycode::{ConsumerKey, HidKeyCode};
use serde::Deserialize;
use serde::de::value::{Error as ValueError, StrDeserializer};
use std::collections::BTreeSet;
use std::fmt;
use std::ops::RangeInclusive;
use std::str::FromStr;

// Key names are the variant names of rmk-types, so `LCtrl+LGui+Q` and `VolumeIncrement` read the same in and out.
const FIRST_MODIFIER: u8 = HidKeyCode::LCtrl as u8;
const MODIFIER_COUNT: u8 = 8;
const CONSUMER_USAGES: u16 = 0x0400;

// Usages below `A` report keyboard errors rather than keys.
const FIRST_KEY: u8 = HidKeyCode::A as u8;

// rmk-types follows QMK and fills this range with its own media, system and mouse codes. They are not keyboard usages
// on the wire, so a media name from here is stored as its Consumer usage and the rest cannot be stored at all.
const RMK_CODES: RangeInclusive<u8> = HidKeyCode::SystemPower as u8..=HidKeyCode::MouseAccel2 as u8;

/// What one key slot holds. `Other` keeps vendor functions and anything pmoctl cannot name, byte for byte.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Key {
    None,
    Keyboard { modifiers: u8, key: HidKeyCode },
    Consumer(ConsumerKey),
    Other([u8; SLOT_BYTES]),
}

impl Key {
    pub fn decode(slot: [u8; SLOT_BYTES]) -> Self {
        match slot {
            [0, 0, 0] => Key::None,
            [KEYBOARD_KEY, modifiers, code] if !RMK_CODES.contains(&code) => match HidKeyCode::from_repr(code) {
                Some(key) if modifiers != 0 || key != HidKeyCode::No => Key::Keyboard { modifiers, key },
                _ => Key::Other(slot),
            },
            [CONSUMER_KEY, low, high] => {
                let usage = u16::from_le_bytes([low, high]);
                let key = ConsumerKey::from(usage);
                let named = key != ConsumerKey::No && u16::from(key) == usage;
                if named { Key::Consumer(key) } else { Key::Other(slot) }
            }
            _ => Key::Other(slot),
        }
    }

    pub fn encode(self) -> [u8; SLOT_BYTES] {
        match self {
            Key::None => [0; SLOT_BYTES],
            Key::Keyboard { modifiers, key } => [KEYBOARD_KEY, modifiers, key as u8],
            Key::Consumer(key) => {
                let [low, high] = u16::from(key).to_le_bytes();
                [CONSUMER_KEY, low, high]
            }
            Key::Other(slot) => slot,
        }
    }

    pub fn keyboard_names() -> impl Iterator<Item = String> {
        (FIRST_KEY..=u8::MAX)
            .filter(|code| !RMK_CODES.contains(code))
            .filter_map(HidKeyCode::from_repr)
            .map(|key| format!("{key:?}"))
    }

    pub fn consumer_names() -> impl Iterator<Item = String> {
        let aliases = RMK_CODES
            .filter_map(HidKeyCode::from_repr)
            .map(|key| (key, key.process_as_consumer()));
        let aliases = aliases
            .filter(|(_, consumer)| consumer.is_some())
            .map(|(key, _)| format!("{key:?}"));
        let consumers = (1..CONSUMER_USAGES)
            .map(ConsumerKey::from)
            .map(|key| format!("{key:?}"));

        let stored_as_consumer = |name: &String| matches!(name.parse::<Key>(), Ok(Key::Consumer(_)));
        let names: BTreeSet<String> = aliases.chain(consumers).filter(stored_as_consumer).collect();
        names.into_iter()
    }

    fn modifier_bit(key: HidKeyCode) -> Option<u8> {
        let offset = (key as u8).checked_sub(FIRST_MODIFIER)?;
        (offset < MODIFIER_COUNT).then(|| 1 << offset)
    }

    fn named<'name, T: Deserialize<'name>>(name: &'name str) -> Option<T> {
        T::deserialize(StrDeserializer::<ValueError>::new(name)).ok()
    }

    // A Consumer usage may share its name with a keyboard key (`Home`), so print the first name that reads back to it.
    fn consumer_name(key: ConsumerKey) -> Option<String> {
        let aliases = RMK_CODES
            .filter_map(HidKeyCode::from_repr)
            .filter(|alias| alias.process_as_consumer() == Some(key));
        let names = std::iter::once(format!("{key:?}")).chain(aliases.map(|alias| format!("{alias:?}")));
        names
            .into_iter()
            .find(|name| name.parse::<Key>().ok() == Some(Key::Consumer(key)))
    }
}

impl FromStr for Key {
    type Err = Error;

    fn from_str(text: &str) -> Result<Self> {
        if text == "None" {
            return Ok(Key::None);
        }

        if let Some(hex) = text.strip_prefix('#') {
            let value = u32::from_str_radix(hex, 16).ok().filter(|_| hex.len() == 6);
            let [_, kind, first, second] = value
                .context("a raw slot is six hex digits, like #503400")?
                .to_be_bytes();
            return Ok(Key::decode([kind, first, second]));
        }

        let names: Vec<&str> = text.split('+').collect();
        let Some((last, modifier_names)) = names.split_last() else {
            unreachable!("split yields one part")
        };

        let mut modifiers = 0;
        for name in modifier_names {
            let key = Key::named(name).with_context(|| format!("unknown key `{name}`"))?;
            modifiers |= Key::modifier_bit(key).with_context(|| format!("`{name}` is not a modifier"))?;
        }

        let consumer = match Key::named::<HidKeyCode>(last) {
            Some(key) if RMK_CODES.contains(&(key as u8)) => key
                .process_as_consumer()
                .with_context(|| format!("`{last}` cannot be stored in a key slot"))?,
            Some(key) => {
                return Ok(match Key::modifier_bit(key) {
                    Some(bit) => Key::Keyboard {
                        modifiers: modifiers | bit,
                        key: HidKeyCode::No,
                    },
                    None if key == HidKeyCode::No && modifiers == 0 => Key::None,
                    None => Key::Keyboard { modifiers, key },
                });
            }
            None => Key::named(last).with_context(|| format!("unknown key `{last}`; `pmoctl key names` lists them"))?,
        };

        if modifiers != 0 {
            bail!("a media key cannot carry modifiers");
        }

        Ok(Key::Consumer(consumer))
    }
}

impl fmt::Display for Key {
    fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        match *self {
            Key::None => formatter.write_str("None"),
            Key::Keyboard { modifiers, key } => {
                let held = (0..MODIFIER_COUNT).filter(|bit| modifiers & 1 << bit != 0);
                let mut names: Vec<String> = held
                    .filter_map(|bit| HidKeyCode::from_repr(FIRST_MODIFIER + bit))
                    .map(|modifier| format!("{modifier:?}"))
                    .collect();

                if key != HidKeyCode::No {
                    names.push(format!("{key:?}"));
                }

                formatter.write_str(&names.join("+"))
            }
            Key::Consumer(key) => match Key::consumer_name(key) {
                Some(name) => formatter.write_str(&name),
                None => Key::Other(self.encode()).fmt(formatter),
            },
            Key::Other([kind, first, second]) => write!(formatter, "#{kind:02X}{first:02X}{second:02X}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(text: &str) -> [u8; SLOT_BYTES] {
        text.parse::<Key>().unwrap().encode()
    }

    #[test]
    fn encodes_names_as_the_firmware_stores_them() {
        assert_eq!(parse("Escape"), [0x10, 0x00, 0x29]);
        assert_eq!(parse("LCtrl+LGui+Q"), [0x10, 0x09, 0x14]);
        assert_eq!(
            parse("LCtrl"),
            [0x10, 0x01, 0x00],
            "a lone modifier is stored as its mask"
        );
        assert_eq!(parse("RGui"), [0x10, 0x80, 0x00]);
        assert_eq!(parse("BrightnessDown"), [0x30, 0x70, 0x00]);
        assert_eq!(parse("VolumeIncrement"), [0x30, 0xE9, 0x00]);
        assert_eq!(parse("None"), [0, 0, 0]);
        assert_eq!(parse("#503400"), [0x50, 0x34, 0x00]);
    }

    #[test]
    fn rmk_media_codes_are_stored_as_consumer_usages() {
        assert_eq!(parse("AudioVolUp"), [0x30, 0xE9, 0x00]);
        assert_eq!(parse("Calculator"), [0x30, 0x92, 0x01]);
        assert_eq!(parse("Home"), [0x10, 0x00, 0x4A], "the keyboard key wins a shared name");
        assert_eq!(parse("WwwHome"), [0x30, 0x23, 0x02]);
    }

    #[test]
    fn every_slot_read_from_the_aurora80_prints_back_to_itself() {
        let slots = [
            [0x10, 0x00, 0x29],
            [0x10, 0x09, 0x14],
            [0x10, 0x01, 0x00],
            [0x10, 0x20, 0x00],
            [0x30, 0xE9, 0x00],
            [0x30, 0x23, 0x02],
            [0x30, 0x92, 0x01],
            [0x30, 0x8A, 0x01],
            [0x50, 0x34, 0x00],
            [0x50, 0x02, 0x00],
            [0x00, 0x00, 0x00],
        ];

        for slot in slots {
            let text = Key::decode(slot).to_string();
            assert_eq!(parse(&text), slot, "{text}");
        }
    }

    #[test]
    fn names_what_it_knows_and_keeps_the_rest_raw() {
        assert_eq!(Key::decode([0x10, 0x09, 0x14]).to_string(), "LCtrl+LGui+Q");
        assert_eq!(Key::decode([0x30, 0xE9, 0x00]).to_string(), "VolumeIncrement");
        assert_eq!(Key::decode([0x50, 0x02, 0x00]).to_string(), "#500200");
        assert_eq!(Key::decode([0x30, 0xFF, 0x03]).to_string(), "#30FF03");
        assert_eq!(
            Key::decode([0x10, 0x00, 0xB2]).to_string(),
            "#1000B2",
            "not a keyboard usage on the wire"
        );
    }

    #[test]
    fn rejects_what_a_slot_cannot_hold() {
        assert!("LCtrl+VolumeIncrement".parse::<Key>().is_err());
        assert!("Q+LCtrl".parse::<Key>().is_err());
        assert!("MouseBtn1".parse::<Key>().is_err());
        assert!("ctrl+q".parse::<Key>().is_err());
        assert!("#5034".parse::<Key>().is_err());
    }
}

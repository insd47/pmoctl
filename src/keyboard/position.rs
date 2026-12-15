use super::protocol::{LAYERS, SLOTS};
use anyhow::{Context, Error, Result, bail};
use std::fmt;
use std::str::FromStr;

// Slots follow the switch matrix row by row, so `row,col` is the same slot as `row * 16 + col`.
const COLUMNS: u8 = 16;

/// A keymap layer. PMOHUB firmware shares layer 0 between the Windows and macOS layouts and puts Fn on layer 1.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Layer(pub u8);

impl FromStr for Layer {
    type Err = Error;

    fn from_str(text: &str) -> Result<Self> {
        let number = match text {
            "base" => 0,
            "fn" => 1,
            _ => text
                .parse()
                .ok()
                .filter(|&number| number < LAYERS)
                .context("a layer is base, fn, or 0 to 3")?,
        };

        Ok(Layer(number))
    }
}

impl fmt::Display for Layer {
    fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        match self.0 {
            0 => formatter.write_str("base"),
            1 => formatter.write_str("fn"),
            number => write!(formatter, "{number}"),
        }
    }
}

/// One key slot: `base:15`, `fn:0,15`, or `2:15`.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Position {
    pub layer: Layer,
    pub slot: u8,
}

impl FromStr for Position {
    type Err = Error;

    fn from_str(text: &str) -> Result<Self> {
        let (layer, slot) = text
            .split_once(':')
            .context("a position is <layer>:<slot>, like base:15 or fn:0,15")?;
        let layer = layer.parse()?;

        let slot = match slot.split_once(',') {
            Some((row, column)) => {
                let (row, column): (u8, u8) = (row.parse()?, column.parse()?);
                if column >= COLUMNS {
                    bail!("a column is 0 to {}", COLUMNS - 1);
                }
                row.checked_mul(COLUMNS)
                    .and_then(|start| start.checked_add(column))
                    .context("row out of range")?
            }
            None => slot.parse()?,
        };

        if slot >= SLOTS {
            bail!("a slot is 0 to {}", SLOTS - 1);
        }

        Ok(Position { layer, slot })
    }
}

impl fmt::Display for Position {
    fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        write!(formatter, "{}:{}", self.layer, self.slot)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn position(text: &str) -> Option<(u8, u8)> {
        text.parse::<Position>()
            .ok()
            .map(|position| (position.layer.0, position.slot))
    }

    #[test]
    fn names_numbers_and_rows_address_the_same_slots() {
        assert_eq!(position("base:15"), Some((0, 15)));
        assert_eq!(position("fn:0,15"), Some((1, 15)));
        assert_eq!(position("3:7,15"), Some((3, 127)));
        assert_eq!("fn:15".parse::<Position>().unwrap().to_string(), "fn:15");
    }

    #[test]
    fn rejects_slots_outside_the_layer() {
        assert_eq!(position("base:128"), None);
        assert_eq!(position("base:8,0"), None);
        assert_eq!(position("base:0,16"), None);
        assert_eq!(position("4:0"), None);
        assert_eq!(position("15"), None);
    }
}

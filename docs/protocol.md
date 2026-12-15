# The PMOHUB protocol

PMOHUB firmware speaks a vendor protocol, which the vendor calls RDR, over the keyboard's raw HID interface (usage page
`0xFF60`, usage `0x61`). The values below come from the JavaScript of the [pmohub.cn](https://pmohub.cn/) web driver.
Unless a line says otherwise, they were also checked on an Aurora 80 (firmware v1.13, protocol 3) over USB.

## Frames

A report is 64 bytes over USB. The web driver reads 32-byte reports through the 2.4G receiver (`36B0:3002`); pmoctl
takes the size from the HID report descriptor, but has not been tested on the receiver.

| Byte | Request | Reply |
|---|---|---|
| 0 | `0xAA` | `0xAA` |
| 1 | command | the same command |
| 2–3 | offset into the block (LE16) | the same offset |
| 4 | length of this chunk | the same length |
| 7 | | `0x55` on success, `0x0F` on failure |
| 8– | data to write | data read |

A chunk carries at most the report size minus 8 bytes: 56 over USB, 24 through the receiver. Longer blocks travel as
several requests at increasing offsets.

The VIA firmware answers every frame on the same interface by turning its first byte into `0xFF`.

## Commands

| Command | Meaning | Block |
|---|---|---|
| `0x10` / `0x11` | start / stop a session | |
| `0x12` | read device info | 56 bytes |
| `0x14` / `0x15` | read / write the settings block | 64 bytes |
| `0x16`–`0x19` | read factory layers 0–3 | 384 bytes each |
| `0x1A` + 2n / `0x1B` + 2n | read / write user layer n (0–3) | 384 bytes each |

The web driver wraps every operation in a session, and so does pmoctl, sending the stop command even when the work
fails. Any offset and length inside a block may be read or written, so a single key slot is one 3-byte request. The
exception the web driver names is the P75 (`36B0:302B`) on firmware v1.15, where it rewrites all four layers from the
factory layers instead of writing one slot.

The web driver also uses commands for macros (`0x2C`/`0x2D`), per-key colors (`0x22`–`0x2B`), real-time lighting
(`0x2E`/`0x2F`), battery (`0x30`) and factory reset (`0x31`). pmoctl implements none of them and never sends the
factory reset.

## Device info

| Byte | Value |
|---|---|
| 2–3 | vendor ID (LE16) |
| 4–5 | product ID (LE16) |
| 6–7 | firmware (LE16), written as hexadecimal digits: `0x0113` is v1.13 |
| 8 | protocol version |
| 14 | 1 when the keyboard has a backlight |
| 19 | 1 when the keyboard has a logo light |
| 25 | 1 when the keyboard has side lights |

## Settings block

From protocol version 2 the block is laid out as below. Version 1 keeps the same values elsewhere, so pmoctl refuses
those keyboards.

| Byte | Value |
|---|---|
| 1 | backlight switch: 0 on, 1 off |
| 3 | backlight brightness |
| 11 | logo light switch |
| 13 | logo light brightness |
| 20 | side light switch |
| 22 | side light brightness |
| 38 | NKRO |
| 39 | OS layout: 0 Windows, 1 macOS |
| 40 | Windows key lock |
| 46–48 | seconds before sleep (LE24) |
| 49–51 | seconds before deep sleep (LE24); `0xFFFFFF` disables it |

Writing the OS layout switches the key layout at once, and Fn+A and Fn+S change the same byte. Sleep times read and
write as stored; over USB, an Aurora 80 left idle past a one-minute sleep time kept its lights on, so sleep there does
not turn the lights off and probably only matters on battery. The light switches were
checked by writing them, and brightness by seeing it survive a switch. The remaining bytes are known only by their names
in the web driver.

## Key slots

A layer is 128 slots of 3 bytes in switch-matrix order, so slot = row × 16 + column. The first byte gives the kind:

| Kind | Bytes 1–2 |
|---|---|
| `0x10` keyboard key | modifier mask (bit 0 LCtrl … bit 3 LGui, bit 4 RCtrl … bit 7 RGui), then the HID keyboard usage. A lone modifier is stored as its mask with usage 0. |
| `0x30` media key | the HID Consumer usage (LE16) |
| `0x50` vendor function | function number, then 0. `0x50 0x02` is the Fn key; the rest (Bluetooth, 2.4G, USB, Win/Mac, lighting) are not decoded. |

An empty slot is `00 00 00`. Unlike the VIA firmware, PMOHUB firmware does not keep a separate macOS layer: layer 0 is
the base layer for both layouts and layer 1 is the Fn layer. Layers 2 and 3 come as copies of layer 0.

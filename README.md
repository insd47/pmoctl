# pmoctl

Command-line control for PMO keyboards running PMOHUB firmware: switch the Windows/macOS layout, turn the lights on and
off, and remap keys from a script.

`pmoctl` only talks to the keyboard. Running a command when the keyboard connects or the screen locks is left to your
operating system or automation tool.

> pmoctl is an unofficial tool and is not affiliated with PMO or WOBKEY. It writes to the keyboard's own storage, so
> check a command before you run it.

## Requirements

- A PMO keyboard on PMOHUB firmware. The VIA firmware does not answer this protocol.
- A USB cable. The 2.4G receiver should work but has not been tested; Bluetooth does not carry this protocol.
- macOS, Windows or Linux. Linux needs a udev rule that gives your user access to the keyboard's hidraw device.

Tested on a PMOKEY Aurora 80 (`36B0:3004`, firmware v1.13) under macOS. The PMO P75, PMO 80 and WAVE 75 use the same
protocol but are untested. The P75 on firmware v1.15 ignores single-key writes, so pmoctl refuses `key set` and
`key reset` there.

> Installing the PMOHUB firmware disables VIA. Get it from the
> [WOBKEY wiki](https://wiki.wobkey.com/en/Products/PMOKEY-Aurora-80/Driver-Firmware), hold Esc while plugging the
> keyboard in, and copy the file onto the drive that appears.

## Install

```sh
cargo install pmoctl
```

`pmoctl completions <shell>` prints a completion script for bash, zsh, fish, PowerShell or elvish. Commands and
options complete; key names and positions do not.

```sh
pmoctl completions zsh > ~/.zfunc/_pmoctl     # with ~/.zfunc in fpath before compinit
pmoctl completions powershell >> $PROFILE     # PowerShell
```

## Usage

```sh
pmoctl status               # name, firmware, OS layout, and each light zone
pmoctl os get               # win or mac
pmoctl os set mac           # what Fn+S does; Fn+A switches back to win
pmoctl light set off        # every light zone off; brightness, effect and color stay stored
pmoctl light set on         # back to how they were
pmoctl sleep get            # idle time before the keyboard sleeps, and deep sleep
pmoctl sleep set 5          # sleep after 5 idle minutes (1 to 60)
```

Over USB, sleep does not turn the lights off; it matters for the battery when the keyboard runs wireless.

### Keys

The keyboard stores four layers of 128 slots each. Layer 0 (`base`) is shared by the Windows and macOS layouts and
layer 1 (`fn`) holds what a key does with Fn. Layers 2 and 3 are copies of the base layer.

```sh
pmoctl key list base             # every assigned slot of a layer
pmoctl key get base:15           # one slot, addressed as layer:slot
pmoctl key get base:0,15         # the same slot as layer:row,column (slot = row * 16 + column)
pmoctl key set base:15 LCtrl+LGui+Q   # Pause locks the screen on macOS
pmoctl key set fn:1 BrightnessDown
pmoctl key reset base:15         # back to the factory key
pmoctl key names                 # every name key set accepts
```

Key names are those of the [`rmk-types`](https://docs.rs/rmk-types) crate and are case-sensitive. A keyboard key may
carry modifiers joined with `+` (`LShift+RAlt+K`); a media key such as `VolumeIncrement` cannot.

Slots that hold something pmoctl cannot name, such as the Fn key or a Bluetooth switch, print as raw bytes like
`#503400`. `key set` refuses to overwrite them unless you pass `--force`, because losing the Fn key also loses every
Fn-layer switch. A raw value such as `#503400` is also accepted, so you can put one back.

## Automation

On Windows, Task Scheduler's "On workstation lock" and "On workstation unlock" triggers can run `pmoctl light set off`
and `pmoctl light set on`.

## License

MIT

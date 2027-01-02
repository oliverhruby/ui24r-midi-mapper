# UI24R MIDI Mapper

[![CI](https://github.com/oliverhruby/ui24r-midi-mapper/actions/workflows/ci.yml/badge.svg)](https://github.com/oliverhruby/ui24r-midi-mapper/actions/workflows/ci.yml)
[![Security](https://github.com/oliverhruby/ui24r-midi-mapper/actions/workflows/security.yml/badge.svg)](https://github.com/oliverhruby/ui24r-midi-mapper/actions/workflows/security.yml)
[![Latest release](https://img.shields.io/github/v/release/oliverhruby/ui24r-midi-mapper?display_name=tag&label=latest%20release)](https://github.com/oliverhruby/ui24r-midi-mapper/releases/latest)

Map the faders, knobs, and buttons on a MIDI controller to a **Soundcraft Ui24R**.
Connect your controller and mixer, choose what each control does, and let the app handle
the messages between them.

[![Donate with PayPal](https://img.shields.io/badge/Donate-PayPal-00457C?logo=paypal&logoColor=white)](https://www.paypal.me/oliverhruby/)

> Independent, unofficial project. The Ui24R protocol is not officially published, and this
> app has not yet been verified with a physical mixer. Test it away from a live show before
> relying on it.

## What is it?

- **Learn mappings:** move a control and the app adds it to the mapping list.
- **Control the mix:** faders and knobs can drive fader level or pan; buttons can toggle mute.
- **Keep setups:** profiles save the mixer address, controller, and mappings for each setup.
- **Recover automatically:** the app reconnects when the mixer or controller returns.
- **Stay out of the way:** click **Minimize to tray** to keep running in the background. Close
  the window to exit; reopen or quit a hidden app from the tray menu.

### Overview

```mermaid
flowchart LR
    midi["MIDI controller"] -->|MIDI messages| app["UI24R MIDI Mapper<br/>Learn and map controls"]
    app <-->|"WebSocket over local network, port 80"| mixer["Soundcraft Ui24R"]
    app <--> profiles["Saved profiles on this computer"]
```

### Interface preview

![Conceptual preview of the app interface; this is not a real screenshot](docs/screenshots/ui-concept.svg)

*Conceptual preview only. A real screenshot will replace it after testing with a physical
Ui24R and MIDI controller.*

## Install

Download the latest build from [GitHub Releases](https://github.com/oliverhruby/ui24r-midi-mapper/releases/latest).

| System | Download |
|---|---|
| Windows x64 | `.msi` installer or portable `.zip` |
| macOS | Intel or Apple silicon `.tar.gz` |
| Linux | x64 or ARM64 `.tar.gz` (ARM64 needs a 64-bit OS) |

Each release includes `SHA256SUMS` and a GitHub build-provenance attestation. To verify a
download, get the archive and `SHA256SUMS` from the same release, then compare its hash:

```sh
sha256sum -c SHA256SUMS
```

On macOS, use `shasum -a 256 -c SHA256SUMS` if `sha256sum` is unavailable. On Windows,
compare `Get-FileHash .\ui24r-midi-mapper-v*-windows-x86_64.* -Algorithm SHA256` with the
matching entry in `SHA256SUMS`. Advanced provenance verification:
`gh attestation verify <downloaded-file> --repo oliverhruby/ui24r-midi-mapper`.

Windows packages are currently unsigned, so Windows may show an "Unknown publisher" warning.
Download only from the Releases page and verify the file before running it. On Linux, the
app needs ALSA; its tray icon requires a StatusNotifierItem-compatible desktop panel. GNOME
may need an AppIndicator extension.

## First use

1. Connect the computer and Ui24R to the same local network; connect your MIDI controller
   to the computer.
2. Open the app, enter the mixer's IP address, and select your controller. A single
   connected controller is selected automatically.
3. Click **Learn**, move a fader, knob, or button, then choose a target for the new mapping.
   Changes save automatically.

For a Korg nanoKONTROL2, choose **From template…** to create a customizable profile. The
template expects KORG Native Mode and MIDI channel 16; see Korg's
[MIDI implementation](https://www.korg.com/us/support/download/manual/0/159/2710/).

Faders and knobs can control fader level or pan. When mixer state is known, pickup waits
until the control reaches or crosses that value to avoid a sudden jump; **Max** limits its
range. Buttons toggle mute using the mixer's current state, and pads can only control mute.
If the tray is unavailable, the app warns you, closing the window exits normally, and the
tray button is disabled.

## Advanced

- [Run headless on a Raspberry Pi](docs/headless.md)
- [Behavior specifications](specs/README.md)
- [Development and pull-request guide](CONTRIBUTING.md)
- [Report a security issue](SECURITY.md)

The app connects to the mixer address and MIDI controller you select; it does not send
telemetry. Profiles are stored on your computer. See [LICENSE](LICENSE) for license terms.

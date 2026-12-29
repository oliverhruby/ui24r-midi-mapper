# Headless use on a Raspberry Pi

The headless mode runs a saved profile without opening the desktop window. Use the Linux
ARM64 release archive on a Raspberry Pi with a 64-bit operating system.

Set up the profile in the desktop app first, then copy its JSON file to the Pi:

```text
~/.config/ui24r-midi-mapper/profiles/
```

List profiles (`*` marks the one used last), then run one by name:

```sh
ui24r-midi-mapper profiles
ui24r-midi-mapper run stage
```

Omit the profile name to run the last-used profile. The process prints connection changes
and stops with Ctrl-C. Set `UI24R_CONFIG_DIR` to use a different settings directory.

To start a profile at boot, create
`/etc/systemd/system/ui24r-midi-mapper.service`, adjusting the user and executable path:

```ini
[Unit]
Description=UI24R MIDI Mapper
After=network-online.target
Wants=network-online.target

[Service]
User=pi
ExecStart=/usr/local/bin/ui24r-midi-mapper run stage
Restart=on-failure
RestartSec=3

[Install]
WantedBy=multi-user.target
```

Enable the service and inspect its output:

```sh
sudo systemctl enable --now ui24r-midi-mapper
journalctl -u ui24r-midi-mapper -f
```

This service example has not been validated on Raspberry Pi hardware. Test the setup before
using it in a live environment.

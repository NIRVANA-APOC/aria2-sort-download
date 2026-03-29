# aria2-sort-download

Local Rust hook for `aria2` that sorts completed downloads into folders by file type.

## What it does

- Sorts files after `aria2` download completion via `on-download-complete`
- Supports batch re-scan with `--scan-downloads`
- Places `.iso` files into `ISOs`
- Places compressed files into `Compressed`
- Places installers/packages into `Programs/<Platform>`
- Writes an uncertainty report to `Downloads/Others/unclassified-files.txt`

## Folder layout

The sorter creates and uses these folders under your `aria2` download directory:

- `Compressed`
- `Audio`
- `Documents`
- `Images`
- `ISOs`
- `Programs/Linux`
- `Programs/Windows`
- `Programs/Android`
- `Programs/iOS`
- `Programs/HarmonyOS`
- `Programs/macOS`
- `Programs/Other`
- `Subtitles`
- `Torrents`
- `Videos`
- `Others`

## Build

```bash
cargo build --release
```

The compiled binary will be:

```bash
target/release/aria2-sort-download
```

## Install

```bash
install -m 0755 target/release/aria2-sort-download ~/.local/bin/aria2-sort-download
```

## aria2 configuration

Add this line to your `aria2.conf`:

```ini
on-download-complete=/home/your-user/.local/bin/aria2-sort-download
```

A minimal example is provided in [aria2.conf.example](./aria2.conf.example).

## Example aria2 setup

1. Create config directories:

```bash
mkdir -p ~/.config/aria2 ~/.config/systemd/user ~/.local/bin
touch ~/.config/aria2/aria2.session
```

2. Build and install the sorter:

```bash
cd aria2-sort-download-rs
cargo build --release
install -m 0755 target/release/aria2-sort-download ~/.local/bin/aria2-sort-download
```

3. Put your `aria2.conf` in place:

```bash
cp aria2.conf.example ~/.config/aria2/aria2.conf
```

4. Update the `dir=` path and `on-download-complete=` path for your user.

5. If you run `aria2` through `systemd --user`, a simple service file looks like:

```ini
[Unit]
Description=Aria2 download daemon
After=network-online.target
Wants=network-online.target

[Service]
Type=simple
ExecStart=/usr/bin/aria2c --conf-path=%h/.config/aria2/aria2.conf
WorkingDirectory=%h
Restart=on-failure
RestartSec=5

[Install]
WantedBy=default.target
```

Then:

```bash
systemctl --user daemon-reload
systemctl --user enable --now aria2.service
```

## Batch re-sort existing files

```bash
~/.local/bin/aria2-sort-download --scan-downloads
```

## Notes

- The sorter uses the local `aria2` RPC endpoint to fetch full file lists for multi-file downloads.
- If RPC metadata is unavailable, it falls back to the path passed by `aria2`.
- Unknown file types remain in `Others` and are recorded in `Others/unclassified-files.txt`.

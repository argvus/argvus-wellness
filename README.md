# ARGVUS Wellness

A private, local wellness assistant for the Linux desktop: reminders for eye breaks, water and movement, in a window (GTK 4) or in the terminal (Ratatui). Everything stays on your computer.

[![CI](https://github.com/argvus/argvus-wellness/actions/workflows/ci.yml/badge.svg)](https://github.com/argvus/argvus-wellness/actions/workflows/ci.yml)
[![Release](https://github.com/argvus/argvus-wellness/actions/workflows/release.yml/badge.svg)](https://github.com/argvus/argvus-wellness/actions/workflows/release.yml)
[![License](https://img.shields.io/badge/License-GPL--3.0-blue.svg)](LICENSE)

ARGVUS Wellness is an independent project. It works without the ARGVUS desktop. When the `argvus` package is installed, `argvus wellness` runs it too, and the terminal interface can open in a terminal window through `argvus tui-terminal`.

## Features

- Three reminders: **Eye Care** (every 20 minutes, a 20-second break), **Hydration** (every 45 minutes, a glass of water) and **Movement** (every 60 minutes, a 2-minute break).
- Answers with **Done**, **Snooze** or **Skip**, and **Start break** for the breaks.
- Reminders as desktop notifications, as a card on screen, or as a full-screen break.
- Do not disturb is respected in Dunst, and reminders can be paused.
- After 5 minutes of suspension, Eye Care and Movement start again: you were away from the screen.
- A water log for the day, and a history of answers.
- A GTK 4 window and a terminal interface with the same data and actions.
- A command line with exit codes for scripts.
- Interface strings in 18 locales.
- Autostart is off by default; it is offered the first time an interface opens.

## Architecture

The Rust workspace has eight crates:

| Crate | Package | Role |
|---|---|---|
| `crates/core` | `argvus-wellness-core` | The reminder rules (scheduler), settings, XDG paths, timers file and translated texts |
| `crates/storage` | `argvus-wellness-storage` | The SQLite history and its migrations |
| `crates/ipc` | `argvus-wellness-ipc` | The D-Bus contract `org.argvus.Wellness1` |
| `crates/client` | `argvus-wellness-client` | Connection to the service, settings, formatting and session state for the interfaces |
| `crates/daemon` | `argvus-wellness-daemon` | The service `argvus-wellnessd`, which owns the bus name and runs the rules |
| `crates/gtk` | `argvus-wellness-gtk` | The GTK 4 window, and the overlay process `argvus-wellness-overlay` |
| `crates/tui` | `argvus-wellness-tui` | The Ratatui terminal interface |
| `crates/main` | `argvus-wellness` | The `argvus-wellness` command: command line and choice of interface |

The service is the only writer of the settings and the history. The interfaces and the command line talk to it over D-Bus.

## Dependencies

Runtime (from the Arch Linux package): `dbus`, `gcc-libs`, `glib2`, `glibc`, `gtk4`, `gtk4-layer-shell` and `hicolor-icon-theme`. Optional: `argvus`, which adds the ARGVUS theme and language, the `argvus wellness` command and the terminal window; `dunst`, which shows the reminders as notifications and provides do not disturb. SQLite is compiled into the binary.

Build time: `cargo` and `pkgconf`, and the toolchain pinned in `rust-toolchain.toml`.

## Build

ARGVUS Wellness uses shared ARGVUS crates through relative paths (`../argvus/crates/...`). Check out the `argvus` repository next to this one:

```sh
cargo build --workspace --locked
```

See [DEVELOPMENT.md](DEVELOPMENT.md) for the checks, the local package and the release process.

## Installation

Install the package on Arch Linux:

```sh
make install     # builds the local package and installs it with pacman
```

The package installs `/usr/bin/argvus-wellness`, the service and the overlay under `/usr/lib/argvus-wellness/`, the systemd user unit `argvus-wellness.service`, the D-Bus activation file for `org.argvus.Wellness1`, the desktop entry `org.argvus.Wellness.desktop` with its icons, and the interface catalogs under `/usr/share/argvus/i18n/`. The package does not enable the service, and installing it never writes to your home directory.

## Usage

```sh
argvus-wellness            # window, or the terminal interface without a display
argvus-wellness --gui      # window
argvus-wellness --tui      # terminal interface
argvus-wellness status     # timers and water of today
```

The full user guide, with the keys, the settings, the command line and the exit codes, is in [`docs/en/index.md`](docs/en/index.md). Other languages are in the folders under [`docs/`](docs/).

## Data location

```text
$XDG_CONFIG_HOME/argvus/wellness/config.toml   (default: ~/.config/argvus/wellness/config.toml)
$XDG_DATA_HOME/argvus/wellness/wellness.db     (default: ~/.local/share/argvus/wellness/wellness.db)
$XDG_STATE_HOME/argvus/wellness/timers.json    (default: ~/.local/state/argvus/wellness/timers.json)
```

The folders are private to your user. The data never leaves your computer, and the application makes no network connection.

## Development

See [DEVELOPMENT.md](DEVELOPMENT.md) for the crate layout, the D-Bus contract, the scheduler rules, the database migrations, the translation catalogs, the tests and the release process. Contributions are described in [CONTRIBUTING.md](CONTRIBUTING.md).

## License

SPDX: `GPL-3.0-only`. See [LICENSE](LICENSE).

# Development

Guide for developers who build, test and package ARGVUS Wellness (part of the [ARGVUS](https://github.com/argvus) organization).

## Layout

```text
crates/
  core/     argvus-wellness-core: scheduler (the reminder rules), settings
            (config.rs), XDG paths (paths.rs), timers file (timers.rs),
            translated texts (texts.rs, phrases.rs), atomic writes (atomic.rs)
  storage/  argvus-wellness-storage: SQLite history and migrations (lib.rs)
  ipc/      argvus-wellness-ipc: the D-Bus contract (lib.rs)
  client/   argvus-wellness-client: connection, settings, formatting, session
            state, autostart (systemd --user), worker thread
  daemon/   argvus-wellness-daemon: the service argvus-wellnessd (controller.rs,
            service.rs, presenter.rs, overlay.rs, notifications.rs, quiet.rs,
            sleep.rs, history.rs, board.rs)
  gtk/      argvus-wellness-gtk: GTK 4 window (ui.rs, pages.rs, widgets.rs,
            style.rs) and the overlay process (overlay.rs, bin/overlay.rs)
  tui/      argvus-wellness-tui: Ratatui interface (app.rs state and keys,
            draw.rs rendering, rows.rs rows of each page)
  main/     argvus-wellness: the command (main.rs, commands.rs, duration.rs),
            the choice of interface (interface.rs), the launch (launch.rs)
            and the taskbar indicator (taskbar.rs)
packaging/
  archlinux/
    pkgbuilds/
      local/   PKGBUILD for local builds (from the working tree)
      remote/  PKGBUILD for release builds (from a version tag)
    src/       package-owned files: systemd user unit, D-Bus activation file,
               desktop entry, AppStream metadata, icons and the i18n catalogs
               (usr/share/argvus/i18n/<locale>/wellness.json)
docs/         user guide, one folder per locale (index.md)
tools/sh/     source archive and makepkg driver (pkgbuild_local.sh)
hooks/        optional git hooks (see hooks/README.md)
```

The binaries are `/usr/bin/argvus-wellness` (the command), `argvus-wellnessd` (the service) and `argvus-wellness-overlay` (the reminder card and the full-screen break). The last two are private and live in `/usr/lib/argvus-wellness/`.

`taskbar.rs` prints the taskbar indicator for `status --taskbar`: one JSON line with `text`, `tooltip` and `class` (`running`, `reminder`, `paused` or `stopped`). With `--follow` it prints again only when the line changes, and it reads the service without starting it.

## Process model

- `argvus-wellnessd` owns `org.argvus.Wellness1` on the session bus. One controller thread applies every command to the scheduler, the history and the settings, and carries out the effects. The D-Bus dispatcher, the watchers of do not disturb and of suspension, and the short-lived threads for the overlay and for the notification server only send commands to it.
- The controller waits at most 60 seconds before it looks at the clocks again. This bounds the delay when logind cannot report a suspension.
- The overlay process is started per occurrence. It shows what the service has on screen, follows the status by itself and exits when the occurrence is answered, here or elsewhere. Only one overlay runs at a time. If it cannot start, the reminder is sent as a notification.
- Notifications use `org.freedesktop.Notifications`, with the actions `break`, `done`, `snooze` and `skip`.
- Do not disturb is read from the `paused` property of Dunst (`org.dunstproject.cmd0`), and the service follows its changes. Other notification servers always count as "off".
- Suspension is read from the logind signal `PrepareForSleep`.
- The unit `argvus-wellness.service` has `Type=dbus`, `BusName=org.argvus.Wellness1`, `Restart=on-failure`, `RestartSec=5` and `RestrictAddressFamilies=AF_UNIX`, so the service has no network access. `WantedBy=graphical-session.target` makes "Start with the session" work. The D-Bus activation file starts the unit when a client calls the service.

## D-Bus contract

Defined in `crates/ipc/src/lib.rs`.

- Bus name `org.argvus.Wellness1`, object path `/org/argvus/Wellness1`, interface `org.argvus.Wellness1`.
- Methods: `Version`, `Status`, `GetConfig`, `UpdateConfig(config, revision)`, `StartBreak`, `Complete`, `Snooze`, `Skip`, `Pause`, `Resume`, `AddWater`, `EditWater`, `RemoveWater`, `WaterEntries`, `DaySummary` and `ClearData`.
- Signals: `StatusChanged(status)` and `ReminderDue(occurrence)`.
- Errors use the prefix `org.argvus.Wellness1.Error`: `InvalidArgument`, `Conflict` (the settings changed since they were read), `AlreadyResolved`, `NotFound` and `Failed`.
- Instants are absolute, in milliseconds since the Unix epoch. Durations are in seconds, and a value of 0 means "the default" or "until resume", as the method says.
- Enum values travel as kebab-case names (for example `eye`, `completed`, `gentle`), which are also the names stored in the database.
- The test `the_types_have_stable_signatures` fixes the D-Bus signatures of `Status`, `Config` and `DaySummary`. Changing a type changes the signature, so every client must be rebuilt with the service. Once another client exists, change the interface name instead.

## Scheduler rules

`crates/core/src/scheduler.rs` is a state machine with no clock of its own: every call receives a `Moment`. Countdowns use the boot-time clock, so a wall-clock or time-zone change neither fires nor delays a reminder.

| Constant | Value | Meaning |
|---|---|---|
| `GAP` | 60 s | Quiet time between the end of a reminder and the next one |
| `REMINDER_LIFETIME` | 120 s | How long a reminder waits for an answer; then it ends as `expired` |
| `ABSENCE` | 5 min | Suspension, or a stopped service, that counts as leaving the screen |
| `REMEMBERED_ANSWERS` | 32 | Answered occurrences kept, to tell a late answer from a wrong ID |
| `CLOCK_TOLERANCE` | 1 s | Wall-clock changes below this are noise |

The rules:

- One occurrence is on screen at a time, and a module is never queued twice.
- A module counts again only after its occurrence was answered or expired.
- The next reminder is the waiting module with the longest interval.
- A break that ends is recorded as `completed`. A reminder that runs out is recorded as `expired`.
- Eye Care and Movement start again after `ABSENCE` of suspension, and also when the service restarts with a due time more than `ABSENCE` in the past. Hydration never does (`Module::is_satisfied_by_absence`).
- A pause freezes every countdown. Do not disturb only holds reminders back, while the countdowns keep running.
- With `delivery = "immersive"`, Eye Care and Movement are presented at once as a break (`Stage::Break`); Hydration is always a reminder card.

`crates/core/src/scheduler/tests.rs` covers these rules with a fake clock.

## Settings

`crates/core/src/config.rs` owns the model, the defaults and the ranges.

- Every key is optional. Eye and Movement share a type but have their own defaults, through the `PartialBreak` table.
- Ranges are constants: `INTERVAL_MINUTES` 1–480, `BREAK_SECONDS` 5–3600, `SNOOZE_MINUTES` 1–120, `GLASS_ML` 10–5000, `GOAL_ML` 0–20000. `Config::validate` checks them on load and on save.
- An invalid file leaves the defaults in use (`Problem::Configuration`). The controller keeps the file and copies it before it saves over it.
- Saving uses `atomic.rs`, which writes the file with mode 0600.

To add a setting: add it to `Config` with its range and default, to `crates/client/src/settings.rs` (the row in the window and the terminal interface), to the catalogs, and update the signature test and the user guide in every locale.

## Storage and migrations

`crates/storage/src/lib.rs` keeps the history in `wellness.db`.

- `application_id` is `0x4157454C` ("AWEL"). A file with another ID and any content is refused (`Foreign`), and a file with a higher schema version is refused (`NewerSchema`).
- The schema is version 1: the table `reminder_events` (`id`, `module`, `outcome`, `at_ms`, `day`) and the table `water_entries` (`id`, `amount_ml`, `at_ms`, `day`), both `STRICT`, with an index on `day`.
- Every row keeps the instant in UTC and the local day it happened on.
- The directories are created with mode 0700, and the database file with mode 0600.

### Adding a migration

1. Append a new SQL string to `MIGRATIONS`. The schema version is the length of that list.
2. Never change a string that was released.
3. Pending scripts run in one transaction, which also writes `application_id` and `user_version`, so an interrupted upgrade leaves the old version.
4. Keep the tests of `crates/storage/src/lib.rs` passing: the history survives reopening, the file is private, and foreign, newer and damaged files are left alone.

## Timers file

`crates/core/src/timers.rs` stores the countdowns in `timers.json` (version 1). A counting timer keeps its due time as a UTC instant; a held timer keeps the milliseconds left. The file changes only when the schedule changes.

## Translations

The interface strings are in `packaging/archlinux/src/usr/share/argvus/i18n/<locale>/wellness.json`, one catalog per locale: `ar`, `bn-BD`, `de-DE`, `en-US` (canonical fallback), `es-ES`, `fr-FR`, `hi-IN`, `id-ID`, `it-IT`, `ja-JP`, `ko-KR`, `pt-BR`, `pt-PT`, `ru-RU`, `tr-TR`, `ur-PK`, `vi-VN`, `zh-CN`.

- The language comes from the ARGVUS language file when it exists, otherwise from `LC_ALL`, `LC_MESSAGES` or `LANG` (`crates/core/src/texts.rs`).
- `.cargo/config.toml` sets `ARGVUS_I18N_DIR` to the catalogs of this tree, so `cargo run` and `cargo test` use them before the package is installed. A value already set in the environment wins.
- `crates/core/tests/catalogs.rs` checks the catalogs. Its header states that they pass `argvus i18n validate` and that every key the code uses is in the English catalog.
- Add or change a key in every catalog in the same change.

## Feature `gui`

The `argvus-wellness` command has the feature `gui` on by default, which links the GTK window. Without it, the window command opens the terminal interface:

```sh
cargo build -p argvus-wellness --no-default-features
```

## Requirements

- Arch Linux with `base-devel`, `cargo`, `git`, `make`, `pacman-contrib` and `shellcheck`.
- The `argvus` repository checked out next to this one, for the shared crates.
- Optional: `namcap` (package linting), `git-cliff` (`make changelog`), `cargo-audit`, `cargo-deny` and `cargo-machete`.

```sh
sudo pacman -S --needed base-devel cargo git make pacman-contrib shellcheck
```

## Build and check

```sh
cargo build --workspace --locked   # make rust-build
make check                         # lint-shell, fmt-check, clippy (-D warnings), test
make release                       # check, then the release build
make build                         # the local package in build/dist/
```

Makefile targets:

| Target | Purpose |
|---|---|
| `make rust-build` | Debug build of the workspace |
| `make release` | Runs `make check`, then the release build |
| `make check` | `lint-shell`, `fmt-check`, `clippy` and `test` |
| `make fmt`, `make fmt-check` | Format the code, or check the formatting |
| `make clippy`, `make test` | Clippy with all targets and features, or the workspace tests |
| `make audit`, `make deny`, `make machete` | Security advisories, licenses and sources, unused dependencies |
| `make package` (`make build`) | The local package in `build/dist/`. Checks run first unless nothing changed since the last build |
| `make build FORCE=1` | Runs the checks and builds again |
| `make install` | Installs the local package with `sudo pacman -U` |
| `make validate` | Checks the shared packaging files against their template (`tools/sh/sync-skeleton.sh --check`), shellcheck, `cargo metadata --locked` and `makepkg --printsrcinfo` for both PKGBUILDs |
| `make changelog` | Regenerates `CHANGELOG.md` with git-cliff |
| `make clean` | Removes `build/` and the Cargo outputs |

## Tests

- Unit tests next to the code: scheduler rules (`crates/core/src/scheduler/tests.rs`), settings, paths, the D-Bus signatures (`crates/ipc/src/lib.rs`), the storage (`crates/storage/src/lib.rs`), the durations (`crates/main/src/duration.rs`) and the choice of interface (`crates/main/src/interface.rs`).
- `crates/core/tests/catalogs.rs`: the translation catalogs.
- `crates/daemon/tests/service.rs`: the service on a private session bus, with isolated XDG directories and a stand-in notification server.

Run them with `make test`, or one crate with `cargo test -p argvus-wellness-core`.

## Dependency strategy

- The shared ARGVUS crates are path dependencies on `../argvus/crates/...`: `argvus-i18n-core`, `argvus-single-instance`, `argvus-theme`, `argvus-theme-selector`, `argvus-time-core` and `argvus-tui`. A checkout of the `argvus` repository must sit next to this one.
- `Cargo.lock` is committed. Builds and tests use `--locked`.
- SQLite is compiled in (`rusqlite` with the `bundled` feature).
- The toolchain is pinned in `rust-toolchain.toml`.
- The package runtime dependencies are listed in the PKGBUILDs. `argvus` and `dunst` are optional.

## Packaging

- Both PKGBUILDs install the binaries with `install -Dm755` and the files with `install -Dm644`. `package()` never calls `make install` and never writes to `$HOME`. The package has no install script and enables nothing.
- The local PKGBUILD builds the workspace from the working tree, with the shared crates from `../argvus`.
- The remote PKGBUILD downloads the release tag and a pinned `argvus` commit (`_argvus_commit`), and both sources are listed with their `sha256sums` empty in the repository: the checksums are computed at build time.
- The package README is installed under `/usr/share/doc/argvus-wellness/`, and the license under `/usr/share/licenses/argvus-wellness/`.

## Documentation

- The user guide is `docs/<locale>/index.md`, one page per language, in the same 18 locales as the catalogs: `ar`, `bn-BD`, `de`, `en`, `es`, `fr`, `hi-IN`, `id-ID`, `it`, `ja`, `ko`, `pt-br`, `pt-pt`, `ru`, `tr-TR`, `ur-PK`, `vi-VN` and `zh-cn`. The English page is the reference.
- Every language page has the same headings and the same tables. The product name stays "ARGVUS Wellness" in every language.
- Update every language folder in the same change whenever a setting, a key, a command, a path, an exit code or a behavior changes.

## Changelog and release

`CHANGELOG.md` is generated from Conventional Commits with git-cliff (`cliff.toml`, `make changelog`). Run it before tagging a release, commit the result, then tag:

```sh
make changelog
git add CHANGELOG.md
git commit -m "docs(changelog): update for v0.1.0"
git tag v0.1.0
git push origin v0.1.0
```

The version is `0.1.0` in `Cargo.toml` and in both PKGBUILDs (`pkgver`). Keep them in step before tagging.

Pushing a tag `v*` starts `.github/workflows/release.yml`:

1. The `package` job validates the repository, builds the package from the remote PKGBUILD, lints it with `namcap`, writes `SHA256SUMS` and uploads both as a workflow artifact kept for one day. It then creates a GitHub Release for the tag with generated notes. The release carries no package file.
2. The `publish` job sends a `publish-package` request to `orbitbits/packaging`, using the secret `ORBITBITS_PACKAGING_TOKEN`. That repository downloads the artifact of the run, validates the package and publishes it. If the secret is missing, the job fails.

The workflow can also be started by hand with an existing `v*` tag in its `tag` input. Pull requests never publish.

CI (`.github/workflows/ci.yml`) lints both PKGBUILDs and the built package with `namcap`, and runs the cspell spell check (`cspell.json`).

## GitLab CI

`.gitlab-ci.yml` includes `ci/gitlab/arch-package.yml` from the GitLab project `orbitbits/packaging` (branch `main`). It sets only the inputs that differ from the defaults, such as `pkgbuild_dir` and `validate_command`.

- Merge request: `validate` runs `validate_command` as an unprivileged user, and `spellcheck` runs cspell on the changed files.
- Push to the default branch: the same two jobs are manual, to save GitLab compute minutes.
- Tag `v*`: `package` runs `make validate`, builds the Arch package, writes `SHA256SUMS` and keeps the artifact for one day. `release` creates the GitLab release. `publish` asks `orbitbits/packaging` to publish the package.

If the PKGBUILD names ARGVUS sources as GitHub archives, `package` creates them from the GitLab clones with `git archive`, so the PKGBUILD does not change. No secret is needed: `publish` uses `CI_JOB_TOKEN`.

GitLab and GitHub are independent. Push a tag to each platform to release there. Each platform builds its own copy, so the files of one version can differ. Configure only one of the two repositories as a package source.

## Troubleshooting

- **No reminder appears**: run `argvus-wellness status`. It does not start the service. To check the service, run `systemctl --user status argvus-wellness.service`.
- **Do not disturb is not respected**: only Dunst is detected. See the user guide.
- **Logs**: the command logs warnings by default and the service logs at `info`. Set `RUST_LOG` (for example `RUST_LOG=debug`) to change the level.
- **`sudo` inside `make install` during the build**: `package()` installs the files directly and never calls `make install`. If an older PKGBUILD shows this error, update it.

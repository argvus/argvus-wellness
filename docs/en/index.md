---
title: ARGVUS Wellness
description: Private, local reminders for eye breaks, water and movement, in a window or in the terminal.
---

# ARGVUS Wellness

ARGVUS Wellness reminds you to rest your eyes, drink water and move. It runs on your computer only. It has no network access and sends no telemetry. The default times are starting points, not medical advice.

ARGVUS Wellness works without the ARGVUS desktop. With the ARGVUS desktop, its colours come from the active theme, and `argvus wellness` runs the same commands.

```bash
argvus-wellness            # window, or the terminal interface when no display is available
argvus-wellness --gui      # window
argvus-wellness --tui      # terminal interface
argvus-wellness status     # timers and water of today
```

## Reminders

There are three reminders:

- **Eye Care**: every 20 minutes, a 20-second break. Look at something far away.
- **Hydration**: every 45 minutes. Drink a glass (250 ml). It has no break.
- **Movement**: every 60 minutes, a 2-minute break. Stand up and move.

Each reminder has its own countdown. Only one reminder is on screen at a time, and there is a one-minute gap between two reminders. A reminder counts again only after it was answered or it ran out.

Answer a reminder with **Done**, **Snooze** or **Skip**. Eye Care and Movement also have **Start break**. For water, **Done** records one glass. A reminder that nobody answers within two minutes counts as unanswered.

## How reminders appear

The setting **How reminders appear** chooses the style:

- **Notification**: reminders are desktop notifications, with the same answers as buttons. Breaks still open as a card, because a break needs a countdown.
- **Card on screen** (the default): a floating card with the answers.
- **Full-screen break**: Eye Care and Movement open a full-screen break at once. Hydration uses the card.

If a card cannot open, a desktop notification is used instead. Press **Escape**, or close the card, to skip it.

## Breaks and time away

If the computer sleeps for 5 minutes or more, Eye Care and Movement start their countdown again, because you were away from the screen. The same happens when the service was stopped for 5 minutes or more after a reminder was due. Hydration is not reset.

## Window

The window opens with `argvus-wellness` when a display is available, or with `argvus-wellness --gui`. Starting it again brings the open window to the front.

The window has five pages: **Overview**, **Eye Care**, **Hydration**, **Movement** and **Settings**. The Overview shows the next reminders, the water of today and quick actions. The Hydration page adds a glass or another amount, and edits or removes the entries of the day.

| Key | Action |
|---|---|
| Ctrl+1 to Ctrl+5 | Change page |
| Tab | Move between controls |
| Enter | Select |
| Ctrl+P | Pause or resume reminders |
| F5 | Refresh |
| Escape | Close a dialog, or close the window |

## Terminal interface

`argvus-wellness --tui` opens the terminal interface. It has the same pages and the same actions as the window.

| Key | Action |
|---|---|
| Tab, Shift+Tab, 1 to 5 | Change page |
| Up, Down, j, k | Move |
| Left, Right, h, l | Change a setting |
| Enter, Space | Select |
| P | Pause or resume reminders |
| Delete, D | Remove the selected water entry |
| F5 | Refresh |
| ? or F1 | Show the keys |
| Q, Esc | Quit from a page; Esc goes back from other screens |
| Ctrl+C | Quit |

When it starts outside a terminal, for example from the application menu, it opens in a terminal window through `argvus tui-terminal`. That needs the `argvus` package.

## Choosing the interface

`argvus-wellness` without a flag chooses the interface in this order:

1. The `--gui` or `--tui` flag.
2. Without a display (`WAYLAND_DISPLAY` or `DISPLAY`), the terminal interface.
3. With ARGVUS installed, the choice in the ARGVUS Control Center: Appearance → Application Style → Application Interfaces.
4. Otherwise, the window.

## Pause and do not disturb

**Pause** stops every reminder and freezes the countdowns. Use **Pause for 1 hour** in the quick actions, or run `argvus-wellness pause --duration 30m`. Without a duration, the pause lasts until you resume. Run `argvus-wellness resume` to end it.

When **Wait during do not disturb** is on (the default), reminders wait while do not disturb is on. ARGVUS Wellness detects do not disturb only in Dunst. With another notification server, it assumes that do not disturb is off.

## Taskbar icon

The taskbar icon is off by default. Enable it under Control Center → Appearance → Taskbar → Icons → Optional modules → ARGVUS Wellness (`/taskbar/icons/wellness_enabled`). The option appears only when the optional `argvus-wellness` package is installed.

The icon takes its colours from the theme: normal while reminders run, accent while a reminder is on screen, the paused colour while paused, and muted while the service is stopped. Its tooltip shows the next reminder and its time, the reminder on screen (or that reminders are paused or stopped), and the water of today. Left-click opens ARGVUS Wellness in the interface you chose. Right-click pauses or resumes the reminders, and starts the service when it is stopped. Reading the status for the icon never starts the service.

## Start with the session

Autostart is off by default. The first time an interface opens, it asks **Start the reminders with your session?**. Choose **Not now** to keep it off.

The setting **Start with the session** turns on the systemd user service `argvus-wellness.service`. Without it, the service still starts when an interface or the command line needs it.

## Settings

Settings are saved in `config.toml`. Change them on the Settings page of the window or the terminal interface. A key that is not written uses its default. If the file is not valid, or a value is outside its range, the defaults are used and the file is kept.

**Clear history** (Settings, Data) removes every water entry and every answered reminder. Your settings stay.

| Setting | Key | Default | Allowed values |
|---|---|---|---|
| How reminders appear | `delivery` | `overlay` | `gentle`, `overlay`, `immersive` |
| Snooze delay | `snooze_minutes` | 5 | 1 to 120 minutes |
| Wait during do not disturb | `respect_do_not_disturb` | `true` | `true`, `false` |
| Eye Care | `eye.enabled`, `eye.interval_minutes`, `eye.break_seconds` | `true`, 20, 20 | interval 1 to 480 minutes; break 5 to 3600 seconds |
| Hydration | `hydration.enabled`, `hydration.interval_minutes`, `hydration.glass_ml`, `hydration.goal_ml` | `true`, 45, 250, 0 | interval 1 to 480 minutes; glass 10 to 5000 ml; goal 0 (no goal) to 20000 ml |
| Movement | `movement.enabled`, `movement.interval_minutes`, `movement.break_seconds` | `true`, 60, 120 | interval 1 to 480 minutes; break 5 to 3600 seconds |

## Where your data is

| Data | Location |
|---|---|
| Settings | `~/.config/argvus/wellness/config.toml` |
| History: answers and water | `~/.local/share/argvus/wellness/wellness.db` |
| Timers: when each reminder is due next | `~/.local/state/argvus/wellness/timers.json` |

The folders belong to your user. The data never leaves your computer. The `XDG_CONFIG_HOME`, `XDG_DATA_HOME` and `XDG_STATE_HOME` variables change these folders when they hold absolute paths.

## Command line reference

Durations are written such as `90s`, `25m` or `1h30m`. The longest is 24 hours. `--day` takes a date as `YYYY-MM-DD`. Run `argvus-wellness --help` for the full list.

| Command | Purpose |
|---|---|
| `argvus-wellness status [--json \| --taskbar] [--follow]` | Timers and water of today. With `--taskbar`, one JSON line with `text`, `tooltip` and `class` (`running`, `reminder`, `paused` or `stopped`) for the taskbar icon; it cannot be combined with `--json`. It does not start the service. |
| `argvus-wellness done` | Mark the reminder on screen as done. For water, records one glass. |
| `argvus-wellness snooze [--duration TIME]` | Bring the reminder on screen back later. Without a duration, the configured delay. |
| `argvus-wellness skip` | Skip the reminder on screen. |
| `argvus-wellness pause [--duration TIME \| --toggle]` | Stop reminders until `resume`, or for a time. With `--toggle`, pause running reminders, or resume them when paused; a stopped service is only started, with reminders running. It cannot be combined with `--duration`. |
| `argvus-wellness resume` | Continue after a pause. |
| `argvus-wellness break start eye\|movement` | Start a break now. |
| `argvus-wellness hydration add [ML]` | Record water. Without an amount, one glass. |
| `argvus-wellness hydration list [--json]` | List the water entries of today. |
| `argvus-wellness hydration edit ID ML` | Change the amount of an entry. |
| `argvus-wellness hydration remove ID` | Remove an entry. |
| `argvus-wellness stats [--today \| --day YYYY-MM-DD] [--json]` | Show what was done on a day. |
| `argvus-wellness completions SHELL` | Print the completion script of a shell. |

## Exit codes

| Code | Meaning |
|---|---|
| 0 | Success |
| 1 | Failure |
| 2 | Wrong usage |
| 3 | The service is not available |
| 4 | Nothing to act on: no reminder is on screen, or the reminder was already answered or no longer exists |

## Not included yet

Pomodoro timers, idle and full-screen detection, sounds, profiles, screen time, breathing exercises and a blink reminder are not included in this version.

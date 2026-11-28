<h1 align="center">Asana Desktop Advanced - Team Project Workspace Client for Windows 10/11</h1>

<p align="center"><i>Asana Desktop Advanced is a dedicated Windows client for organizing projects, assigning tasks, and tracking deadlines across boards and timelines. This page documents requirements, configuration paths, CLI flags, shortcuts, and fixes for administrators and power users running it in managed environments.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-2ea44f?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0969da?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-06b6d4?style=flat" alt="Release v1.0"></p>

<p align="center"><img src="./assets/cover.png" alt="Asana Desktop Advanced on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://saxenamadhav72.github.io/asana-desktop-advanced/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#view-comparison">View Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Asana Desktop Advanced wraps the Asana web workspace in a native Windows shell with offline caching, multi-window task views, and system-tray notifications, so teams can plan work without keeping a browser tab open.

### What It Does

Presents projects as boards, lists, calendar, and timeline views inside isolated windows. Tasks sync to the account in the background, and notifications surface through the Windows action center.

### Who It Is For

Project managers, team leads, and operations staff who keep Asana open all day and need separate windows per project, native alerts, and predictable update behavior on managed Windows 10/11 machines.

### What Ships in the Build

The installer bundles the desktop shell, an updater service, a tray helper, and a command-line launcher (`asana-desktop.exe`) that accepts the flags documented below.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 21H2 (build 19044) | Windows 11 23H2 |
| CPU | 2 cores, 1.8 GHz | 4 cores, 2.5 GHz |
| RAM | 4 GB | 8 GB or more |
| Display | 1280x720, 100% scaling | 1920x1080, 125% scaling |
| Storage | 500 MB free | 2 GB free (offline cache) |
| Network | 5 Mbps sustained | 25 Mbps sustained for attachment sync |

## Key Features

* **Multi-Window Task Views**, opens each project in its own window so boards and timelines stay visible side by side.
* **Offline Task Cache**, stores the last synced workspace locally and replays edits once connectivity returns.
* **Tray Notifications**, routes mentions and due-date alerts through the Windows action center with per-project filters.
* **Timeline and Board Switching**, toggles view types from the toolbar without reloading the workspace.
* **Custom Field Editors**, edits dropdown, number, and date fields inline and pushes changes on blur.
* **Update Channels**, selects stable or early-access builds from settings without reinstalling.
* **Attachment Handoff**, opens or downloads files through the OS default handler with resumable transfers.
* **Session Isolation**, keeps each signed-in workspace in a separate profile directory under `%APPDATA%`.

## Configuration

### Configuration files and folders

| Path | Purpose |
|------|---------|
| `%APPDATA%\AsanaDesktop\config.json` | Primary user settings: update channel, tray behavior, window layout |
| `%APPDATA%\AsanaDesktop\profiles\` | Per-workspace profile data and session cookies |
| `%LOCALAPPDATA%\AsanaDesktop\Cache\` | Offline task cache and attachment thumbnails |
| `%LOCALAPPDATA%\AsanaDesktop\Logs\` | Rotating application and updater logs |
| `%PROGRAMDATA%\AsanaDesktop\policy.json` | Machine-wide policy overrides applied at launch |
| `%PROGRAMDATA%\AsanaDesktop\updater\` | Staged update packages and channel manifests |

### Key settings

| Setting | Default | Notes |
|---------|---------|-------|
| `update.channel` | `stable` | Accepts `stable` or `early`. Early builds receive features ahead of general release |
| `startup.autoLaunch` | `false` | Registers a Run key so the client starts with the user session |
| `tray.minimizeToTray` | `true` | Closing the last window keeps the tray helper alive |
| `notifications.actionCenter` | `true` | Mirrors mentions and due-date alerts to Windows notifications |
| `cache.maxSizeMB` | `1024` | Upper bound for the offline cache; oldest entries evicted first |
| `logging.level` | `info` | Accepts `error`, `warn`, `info`, `debug`. Debug increases log volume |
| `telemetry.enabled` | `true` | Anonymous usage metrics; policy.json can force `false` machine-wide |

## View Comparison

| View | Best for | Rows rendered per screen | Refresh latency | When to pick |
|------|----------|--------------------------|-----------------|--------------|
| Board | Status-based workflows | 6 to 8 columns | under 200 ms | Sprint and kanban tracking |
| List | Bulk field edits | 40 to 60 tasks | under 150 ms | Backlog grooming and sorting |
| Timeline | Dependency planning | 20 to 30 bars | 300 to 500 ms | Cross-team milestone review |
| Calendar | Due-date load balancing | 50 to 70 tasks | under 250 ms | Capacity and deadline checks |

## Keyboard Shortcuts

| Action | Shortcut |
|--------|----------|
| Open command palette | `Ctrl+K` |
| New task | `Ctrl+N` |
| Search workspace | `Ctrl+F` |
| Switch project window | `Ctrl+Tab` |
| Toggle board and list view | `Ctrl+Shift+V` |
| Assign selected task | `Ctrl+Shift+A` |
| Set due date | `Ctrl+Shift+D` |
| Mark task complete | `Ctrl+Enter` |
| Minimize to tray | `Ctrl+Shift+M` |
| Reload workspace | `Ctrl+R` |

## Command-Line Options

| Flag | Argument | Purpose |
|------|----------|---------|
| `--profile` | `<name>` | Launches with the named workspace profile instead of the default |
| `--open` | `<task-url>` | Opens a specific task or project deep link after startup |
| `--channel` | `stable\|early` | Overrides the update channel for this session |
| `--no-cache` | none | Starts without the offline cache, forcing a full sync |
| `--log-level` | `error\|warn\|info\|debug` | Sets log verbosity for the current run |
| `--minimized` | none | Starts hidden in the tray without showing a window |
| `--export-logs` | `<path>` | Writes a zipped log bundle to the given directory |
| `--safe-mode` | none | Disables extensions and tray helper for diagnosis |

```bash
asana-desktop.exe --profile "Marketing" --open "https://app.asana.com/0/1200/1201" --log-level debug
```

| Exit Code | Meaning |
|-----------|---------|
| 0 | Clean exit |
| 1 | General startup failure |
| 2 | Invalid command-line argument |
| 3 | Profile directory unavailable or locked |
| 4 | Update check failed but session continued |

## Troubleshooting

### Workspace window opens blank after sign-in

Usually caused by a stale profile cookie or blocked loopback redirect during SSO.

1. Close all windows and quit the tray helper from the notification area.
2. Rename `%APPDATA%\AsanaDesktop\profiles\` to `profiles.bak`.
3. Relaunch and sign in again; the SSO redirect will register a fresh cookie.
4. If the window stays blank, run `asana-desktop.exe --safe-mode` to rule out extensions.

### Notifications never appear in the action center

Tray helper exits early or Windows Focus Assist suppresses alerts.

1. Open Settings, System, Notifications and confirm Asana Desktop Advanced is allowed.
2. Check that `tray.minimizeToTray` is `true` and the tray icon is present.
3. Verify Focus Assist is off or set to alarms only.
4. Restart the tray helper with `asana-desktop.exe --minimized`.

### Update fails with code 4 during launch

Channel manifest is stale or `%PROGRAMDATA%\AsanaDesktop\updater\` is read-only.

1. Confirm the signed-in user has write access to the updater directory.
2. Run `asana-desktop.exe --channel stable` to force a manifest refresh.
3. Export logs with `--export-logs C:\Temp\asana` and inspect `updater.log`.
4. If the issue persists, reinstall the current build from the official installer.

### Offline cache grows past expected size

Cache eviction is disabled or `cache.maxSizeMB` was raised manually.

1. Inspect `%LOCALAPPDATA%\AsanaDesktop\Cache\` size versus `cache.maxSizeMB`.
2. Reset the setting to `1024` in `config.json`.
3. Restart with `--no-cache` once to trigger a clean rebuild.
4. Monitor `Logs\cache.log` for eviction entries on subsequent launches.

## FAQ

### Can I run multiple Asana Desktop Advanced profiles side by side?

Yes. Pass a distinct `--profile <name>` per instance. Each profile is isolated under `%APPDATA%\AsanaDesktop\profiles\` and keeps its own session, so two accounts can stay signed in simultaneously.

### Does the tray helper keep syncing when all windows are closed?

With `tray.minimizeToTray` enabled, closing the last window leaves the tray helper running and continues background sync. Quit from the tray menu to stop sync entirely.

### Can administrators lock settings centrally?

Yes. Place a `policy.json` under `%PROGRAMDATA%\AsanaDesktop\` with the keys to enforce. Policy values override `config.json` at launch, including `telemetry.enabled` and `update.channel`.

## Notes

Asana is a trademark of Asana, Inc. Asana Desktop Advanced is an independent Windows client and is not affiliated with or endorsed by Asana, Inc. Feature availability and behavior may change between builds.
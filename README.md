# AtlasES

Cross-platform Windows and Linux desktop shell built on Qt Quick (QML), featuring a dynamic top notch, a crash-safe translucent bottom taskbar replacement, and a unified 9-page control hub.

---

## Showcase

[![AtlasES Walkthrough Video](screenshots/showcase-thumb.png)](https://github.com/EverVerity/AtlasES/releases/download/v2.0.5/AtlasES-Showcase.mp4)

> Click the preview above to watch or download the full walkthrough video ([AtlasES-Showcase.mp4](https://github.com/EverVerity/AtlasES/releases/download/v2.0.5/AtlasES-Showcase.mp4)).

---

## Interface Overview

### Control Center & Appearance

| Control Center | Appearance & Themes |
| :---: | :---: |
| ![Control Center](screenshots/control-center.png) | ![Appearance & Themes](screenshots/appearance-themes.png) |

### Productivity & Media

| SMTC Media Controller | Multi-Note Notebook | Calendar |
| :---: | :---: | :---: |
| ![Music](screenshots/music-smtc.png) | ![Notes](screenshots/notes.png) | ![Calendar](screenshots/calendar.png) |

### System Integration & Companion Workflows

| Notification History | Raphael Pairing | Support Tickets | Evidence Builder |
| :---: | :---: | :---: | :---: |
| ![Notifications](screenshots/notifications.png) | ![Raphael Link](screenshots/raphael-link.png) | ![Tickets](screenshots/tickets.png) | ![Evidence Builder](screenshots/evidence-builder.png) |

---

## Architecture & Capabilities

### Dynamic Top Notch
- Fixed-geometry `380x40` camera-pill overlay anchored to the top display edge.
- **Smart Auto-Hide Mode**: Retracts cleanly above the viewport and reveals after a `650ms` top-edge hover dwell without moving, resizing, or altering third-party application windows.
- Displays live branding, active media metadata, and transient 8-second system notification toasts.

### Custom Bottom Taskbar & TaskbarGuard
- Translucent dock-style Windows taskbar replacement featuring native application icons, drag-to-reorder pinned items, active window tracking, and automatic fullscreen hiding.
- Automatically pins the default browser and detected desktop apps (Discord, Spotify, Steam); right-click unpin states persist across restarts.
- **Crash-Safe Watchdog (`AtlasES-TaskbarGuard.exe`)**: Monitors the main shell process and automatically restores the native Windows Explorer taskbar if the shell exits unexpectedly or is force-terminated.

### 9-Page Qt Quick Control Hub
1. **Control Center** — Master audio volume slider, microphone mute, network and Bluetooth status, battery indicator, and display brightness controls via native Windows APIs (`pycaw`, `winrt`, `screen_brightness_control`).
2. **Media (SMTC)** — Live track title, artist, album artwork, session selector, and playback transport controls integrated with Windows System Media Transport Controls.
3. **Calendar** — Monthly navigation and date selection.
4. **Notes** — Multi-note workspace with color tags, embedded images, archiving, auto-save, and file export.
5. **Appearance & Themes** — Six desktop shell themes (`Atlas Okyanus`, `Stoik Grafit`, `Kutup Buzu`, `Kuzey Isiklari`, and more), seasonal particle/wave overlays, 14 bundled cursor packs, and custom `.CUR` / `.ANI` / `.ZIP` cursor import.
6. **Notifications** — Windows notification listener integration (`Enable-Notifications.ps1`) with unread filtering, 8-second notch toast popups, and a persistent 200-item history.
7. **Raphael Companion Link** — One-time pairing code workflow with persistent local trust and automatic reconnection to the Raphael companion application.
8. **Tickets** — Live ticket list, threaded conversations, avatars, and direct handoff to Raphael.
9. **Evidence Builder** — Structured evidence template generator with cryptographic device-bound activation codes (asymmetric public-key verification; no embedded signing keys).

---

## Installation & Updates

Download the latest release binaries from the [Releases](https://github.com/EverVerity/AtlasES/releases/latest) page:

1. **Fresh Install**: Run `AtlasES-Setup.exe` (installs to `%LOCALAPPDATA%\Programs\AtlasES` without requiring administrator privileges) or extract `AtlasES-Windows-Portable.zip`.
2. **Update to v2.0.5**: Run `AtlasES-Guncelle-2.0.5.exe` after installation. The offline delta updater patches `2.0.3-rc1` / `2.0.4-rc1` to `2.0.5` while preserving notes, pairing state, and settings, backing up the previous binary as `AtlasES.previous.exe`.
3. **System Notifications (Optional)**: Run `Enable-Notifications.ps1` once to register the MSIX package identity required by Windows 11 for system notification history access.

### Lifecycle & Removal
- Closing the Control Hub (`X` or `Alt+F4`) dismisses only the hub window while keeping the top notch and bottom taskbar active.
- Full exit is available via the system tray menu, restoring the native Windows taskbar cleanly.
- Run `Uninstall.exe` to remove the application cleanly. User configuration and notes remain stored locally under `%LOCALAPPDATA%\AtlasES`.

---

## System Requirements

- **OS**: Windows 10 / Windows 11 (64-bit) or Linux (KDE Plasma / Qt Quick)
- **Runtime**: Self-contained executable (no external Python or Qt installation required)
- **Privileges**: Standard user account (no elevation required for normal operation)

---

## Security & Privacy

- All telemetry-free local execution; no user notes, notification history, or system state are transmitted externally.
- Companion pairing operates exclusively over local machine IPC.
- Device activation codes are verified asymmetrically using an embedded public key; private signing keys are never distributed with client builds.

---

## Contacts

**Creator**: EverVerity

- GitHub: [EverVerity](https://github.com/EverVerity)

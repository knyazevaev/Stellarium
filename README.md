# STELARIUM

STELARIUM is a privacy-first Windows browser prototype built with Rust, Tao and Wry (Microsoft Edge WebView2, based on Chromium).

## Current foundation

- First-run setup with dark, light and system themes.
- Accent color selection.
- Search engine selection (Google, DuckDuckGo, Bing).
- Settings screen with appearance, startup, search, privacy and performance sections.
- Preferences are stored locally in the browser UI profile.
- No usage telemetry or automatic crash-report uploads.
- Native browser shell and address bar with back, forward, reload and home commands.
- Rust host controls the page surface and the full-window setup/settings surface.

## Build

Requirements:
- Windows 10/11
- Rust stable
- Microsoft Edge WebView2 Runtime

Run locally:

```powershell
cargo run
```

Release build:

```powershell
cargo build --release
```

GitHub Actions builds `Stelarium.exe` for Windows and uploads it as an artifact.

## Security principles

- Do not commit API keys, passwords, cookies or browser profiles.
- No hidden telemetry, analytics beacons or automatic diagnostic uploads.
- The current prototype does not yet include a password manager. Do not use it to store important passwords.
- Downloaded executables should be built from source and checked before use.

## Roadmap

The current branch is the UI and host foundation, not a feature-complete browser. Real multi-process tabs, session restore, history, bookmarks, downloads, site permissions, sleeping tabs, workspaces, extension support and encrypted password storage still need separate implementation and tests.

Chrome Web Store extension compatibility is not provided automatically by WebView2. It needs a dedicated extension architecture and must not be presented as working until verified.

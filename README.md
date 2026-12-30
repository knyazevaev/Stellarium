# STELARIUM

STELARIUM is a privacy-first Windows browser built with a Rust host (Tao + Wry) and Microsoft Edge WebView2, which uses Chromium.

## Current foundation (0.5.0)

- First-run setup with dark, light and system themes.
- Accent color selection and search engine selection (DuckDuckGo, Google, Bing, Yandex, Brave Search, Startpage and Ecosia); DuckDuckGo is the initial default.
- Redesigned browser chrome and settings layout with an Axiom-inspired visual language: refined tab strip, address bar, sidebar navigation, layered settings cards and animated transitions.
- Settings screen for appearance, startup, search, privacy and performance, with configurable UI density and motion controls.
- Preferences are read, validated and persisted by the Rust host in the user's local application configuration directory.
- Native tab manager: create, switch and close up to 30 tabs, each with its own WebView surface.
- Tab titles follow the real document title; the active address and tab strip stay synchronized.
- Tabs display a loading indicator while their page is navigating.
- Links that request a new window are routed into a new STELARIUM tab instead of opening an unmanaged popup.
- Top-level navigation is restricted to HTTP/HTTPS and `about:blank`; automatic media playback is disabled by default.
- Website permission requests are denied by default until a per-site permission manager is implemented.
- The native window is branded consistently as STELARIUM rather than adopting the active website's title.
- Find-in-page panel with Ctrl+F, Enter / Shift+Enter navigation, and Escape to close.
- Page zoom controls (Ctrl++, Ctrl+-, Ctrl+0) with per-site levels persisted locally and restored when a site is reopened.
- Axiom-derived ad-blocking domain resolver and Brave adblock engine dependency are present as a foundation; request interception and filter lists are not yet enabled.
- Searchable tab switcher (Ctrl+Shift+A) filters by page title or URL and jumps to the selected tab.
- Bookmark button toggles saved state and stores the page title instead of only its URL.
- Visit history (bounded to 5,000 entries) and bookmarks are stored locally by a dedicated Rust data module.
- Download started/completed events are handled by Wry/WebView2 and recorded by Rust; the library shows file names, URLs and completion status.
- All normal tabs share one persistent WebView2 profile for cookies, cache and site storage; the browser chrome runs in a separate WebView.
- The last set of up to 50 tabs and the active tab are restored from a local Rust-managed session file.
- Keyboard shortcuts: Ctrl+T, Ctrl+W, Ctrl+L, Ctrl+R, Ctrl+H, Ctrl+D, Ctrl+F, Ctrl+J, Ctrl+P, Ctrl+Tab / Ctrl+Shift+Tab, Ctrl+1…9, Alt+Left and Alt+Right.
- History can be cleared; bookmarks can be opened and removed from the library screen.
- Rust owns navigation commands, active-tab state, window layout and preference persistence.
- JavaScript is limited to rendering the browser chrome and forwarding UI actions over IPC; CSS handles presentation.
- No usage telemetry or automatic crash-report uploads.

## Architecture direction

The browser core is intentionally Rust-first. Browser state and feature logic belong in Rust modules; the web UI is a presentation layer, not the source of truth. The current tabs are separate WebView instances, but this is not yet a hardened multi-process browser architecture.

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
- The current prototype does not include a password manager. Do not use it to store important passwords.
- Downloaded executables should be built from source and checked before use.

## Roadmap

The current branch is an actively developed browser foundation, not yet a feature-complete replacement for Axiom. Session restore, history, bookmarks, downloads management, site permissions, sleeping tabs, workspaces, extension support and encrypted password storage still need separate implementation and tests.

Chrome Web Store extension compatibility is not provided automatically by WebView2. It needs a dedicated extension architecture and must not be presented as working until verified.

## Axiom port security boundary

The staged Axiom migration and excluded network/diagnostic components are documented in [PORTING_SECURITY.md](PORTING_SECURITY.md). This is a review boundary, not a claim that the full port is complete.

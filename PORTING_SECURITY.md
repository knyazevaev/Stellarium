# STELARIUM: Axiom port and security review

This document records the first-pass boundary for reusing the MIT-licensed Axiom source in STELARIUM. It is not a claim that the port is complete or that every upstream component has been audited.

## Reuse approach

STELARIUM keeps its own branch, application identity, build workflow, and browser profile. Axiom modules are ported in dependency-sized groups and adapted to STELARIUM's existing host/IPC architecture. Upstream copyright and license notices must remain with reused code.

## Keep or evaluate for porting

- Browser UI and settings, after mapping every UI action to implemented native IPC.
- Tab groups, pinned tabs, history, bookmarks, session and per-site zoom.
- Ad/tracker filtering, after checking filter sources, update behavior and WebView2 interception.
- Download management and site permission controls, after adapting native WebView2 APIs.
- Translation and other user-triggered browser features, with clear disclosure of any external service.

## Exclude from the STELARIUM build unless separately reviewed and explicitly approved

- WARP client installation/registration and proxy/tunnel services.
- DPI manipulation, traffic relays, peer networking and proxy infrastructure.
- Automatic crash dumps, diagnostic uploads, telemetry and usage-statistics collection.
- Automatic self-update/download/replace mechanisms.
- Any feature that silently changes system networking, installs services, persists background processes, or sends browsing data to third parties.

These exclusions are a product/security decision, not an allegation that upstream Axiom is malicious.

## Required checks before enabling a module

1. Trace startup hooks, background threads, subprocess creation, registry/service changes and scheduled tasks.
2. Enumerate outbound network destinations and identify what data is sent, when and under whose control.
3. Confirm that settings and data stay local unless a feature clearly explains a user-initiated external request.
4. Review dependencies and their build scripts; do not copy the upstream Cargo manifest wholesale.
5. Connect every UI control to a real implementation; remove or label unsupported controls.
6. Build and test on Windows 10/11, including navigation, downloads, permissions, session restore and clean shutdown.

## Current status

The existing STELARIUM browser foundation remains in place. The Axiom application is substantially larger and has a different module/IPC architecture, so replacing only the UI or copying the upstream `main.rs` would not produce a working port.

Ported or adapted so far:
- Axiom's domain resolver and the Brave `adblock` engine dependency. The WebView2 request interception and filter-list packaging are not enabled yet, so this is not an active ad blocker.
- Axiom-style per-site zoom persistence and stepped zoom controls, stored locally in the STELARIUM profile.
- Existing STELARIUM tab groups, pinned tabs, searchable history and bookmarks remain native to this branch.

This document establishes the security boundary for the staged migration.

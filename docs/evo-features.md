# EVO-specific experience roadmap

This document separates EVO product work from functionality already inherited from
Cinnabar. It is a product/engineering plan, not a claim that the items below have
already shipped.

## Existing baseline — preserve, do not duplicate

The current Cinnabar baseline already provides:
- Microsoft multi-account management and switching from the launcher.
- Live resource-pack add/remove/reorder while remaining in a world.
- FPS/debug diagnostics, custom skins, Discord integration, preview mods and shader-pack support.

EVO should retain these capabilities, improve their discoverability and usability, and
add the workflows below. Do not build a second account-token store or a parallel
resource-pack runtime.

## EVO additions

### 1. Server Profiles

A profile is attached to a server identity and stores client-side preferences only:
- Preferred Microsoft account (a reference to the existing account entry, never copied credentials).
- Resource-pack selection and order, plus a saved loadout.
- Client-side video, HUD, input and accessibility preferences.
- Optional local notes and tags.

Profiles must be portable through an explicit export/import file that excludes access
tokens, passwords, device codes and other credentials. A server changing its advertised
identity must not silently inherit another server's profile.

### 2. In-game Quick Panel

Add a compact pause-menu/overlay entry point for:
- Current account and connection details.
- Resource-pack loadout selection, enable/disable and ordering.
- FPS, frame time, ping and memory readings where the platform exposes reliable values.
- Fast access to controls, video and accessibility settings.

The panel must not block the render/input loop or perform disk/network work on the
render thread. On Android it must be touch-friendly; on Windows it must support keyboard
and mouse navigation.

### 3. Pack Loadouts and Safe Reload

Build on the existing live resource-pack system:
- Save named pack loadouts and associate one with a Server Profile.
- Preview the resulting order and detect duplicate identifiers or obvious dependency
  conflicts before applying.
- Keep the currently working pack set active if a new set fails to compile/load.
- Offer a clear reload-required notice when the engine cannot safely apply a change live.
- Provide a restore-previous-loadout action.

This is pack management and configuration, not a promise of unrestricted in-game editing
of arbitrary pack source files.

### 4. Connection Diagnostics

Add a player-readable diagnostics screen with:
- Server address/name, protocol target and transport type.
- Connection phase and elapsed join time.
- Ping/latency samples and recent reconnect events when available.
- A sanitized copy/export of diagnostic logs.

Never include Microsoft tokens, device codes, private chat, or other credentials in an
export. Diagnostics must not expose packet injection or anti-cheat evasion controls.

### 5. Control Presets

Save named input presets for:
- Windows keyboard/mouse.
- Android touch layouts.
- Per-server overrides, with a one-tap restore to global defaults.

Presets must be versioned and validated on import so an invalid file cannot leave controls
unusable.

### 6. Session Quality-of-Life

Add:
- Recent servers and favorites with user-defined tags.
- Last-used account/profile shown before joining, with an explicit confirmation if the
  selected profile references a different account.
- A safe reconnect action after an ordinary disconnect.
- A session summary showing play duration and connection quality, stored locally.

## Delivery order

1. Audit the inherited account and live-pack flows; add regression tests before changing
   their UI. Preserve the existing authentication and pack-loading owners.
2. Implement the pure Server Profile model, schema versioning, validation, and
   credential-free import/export with Rust unit tests.
3. Connect profile selection to the existing launcher account and pack state.
4. Add Pack Loadouts and rollback on top of the existing live pack runtime.
5. Add the in-game Quick Panel and Connection Diagnostics.
6. Add platform-specific Control Presets and Session Quality-of-Life.
7. Run formatting, focused Rust tests, the full Rust test suite, Go tests, Windows and
   Android builds, then real-device sign-in and server-join checks.

## Acceptance gates

- Switching profiles never logs out the user and never copies or serializes credentials.
- A profile for one server is never applied to a different server without an explicit
  user action.
- A failed pack reload leaves the last known-good pack set usable.
- Quick Panel actions preserve normal gameplay input, screen focus and session lifecycle.
- Imported profiles/presets reject unknown future schema versions and malformed values
  without changing current settings.
- Diagnostics exports are checked for secrets before they are written.
- All new pure model/serialization behavior has Rust tests; UI integration has regression
  tests; Windows and Android receive separate acceptance runs.
- No feature is marked complete solely because it compiles. Runtime behavior and
  platform-specific acceptance must be recorded separately.

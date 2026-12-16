# Orrune Studio

**Make Time Yours.**

Orrune Studio is a lightweight Windows settings application for the StretchedClock Rainmeter skin. Rainmeter remains responsible for the always-visible desktop clock and its Lua glass/animation engine. Orrune Studio runs only while you customize the clock and exits when closed.

## Project status

**Phase 01 — Foundation prototype**

This first phase proves the Windows-to-Rainmeter connection before the full customization studio is built. It includes:

- A Windows desktop UI written in Rust + Slint.
- Rainmeter window detection through its documented window-message interface.
- Automatic discovery of common StretchedClock installation folders.
- A reconnect action that asks Rainmeter to activate the existing clock.
- Live clock-size updates.
- Live glass-tint updates using the skin's existing `GlassHex`, `GlassR`, `GlassG`, and `GlassB` variables.
- Persistence to the existing `@Resources/Variables.inc`, with a `.orrune-backup` copy made before edits.
- A Windows x64 GitHub Actions build, tests, and downloadable build artifact.

The preview card inside Studio is illustrative. The actual desktop clock is still rendered by Rainmeter.

## Important: use your existing skin for Phase 01

This repository contains the companion application, not a replacement Rainmeter skin installer. Keep your current StretchedClock 2.2 skin installed exactly where it is. Orrune Studio locates that installation and edits only the existing `Variables.inc` values listed above. It does not replace your skin files.

The app currently checks these common locations:

- `%USERPROFILE%\\Documents\\Rainmeter\\Skins\\StretchedClock`
- `%USERPROFILE%\\OneDrive\\Documents\\Rainmeter\\Skins\\StretchedClock`
- The configured OneDrive Documents folder
- `%APPDATA%\\Rainmeter\\Skins\\StretchedClock`

Custom Rainmeter skin paths will be supported with a folder picker in a later phase.

## Build from source

Requires the stable Rust toolchain and a Windows x64 C++ build environment supplied by the MSVC toolchain.

```powershell
cargo fmt --all
cargo test --all-targets
cargo build --release
```

GitHub Actions builds `OrruneStudio.exe` on `windows-latest` and uploads it as the `OrruneStudio-Windows-x64` workflow artifact. You do not need Rust installed to test that downloaded build.

## Phase 01 manual test

1. Start Rainmeter and confirm your current StretchedClock skin is loaded.
2. Run `OrruneStudio.exe`.
3. Confirm the app detects Rainmeter and the skin.
4. Move the Clock Size slider and confirm the actual desktop clock changes.
5. Enter a HEX colour such as `#B9E8FF`, press Apply, and confirm the clock tint changes.
6. Close Orrune Studio and confirm the clock keeps running.
7. Reopen Studio and confirm it reads the saved size and tint.
8. Check that `Variables.inc.orrune-backup` exists beside `Variables.inc`.

If any step fails, take a screenshot and note which step failed. Do not delete your existing Rainmeter backup.

## Performance goal

The settings app is designed to be an on-demand process: it should not run in the background after its window closes. Slint is configured to use its Winit backend with the software renderer for this first prototype, avoiding a bundled browser runtime and a GPU renderer. Real memory and CPU use still need to be measured on a Windows machine; no RAM figure is assumed.

## Current limitations

- Windows is the supported target for the Rainmeter bridge.
- Only clock size and glass tint are wired in Phase 01.
- The preview does not yet reproduce the Rainmeter font or exact glass rendering.
- Actual Windows/Rainmeter interaction and resource use must be tested on a Windows machine.
- The old Rainmeter settings panel remains installed as a rollback path. It will not be removed until the Studio replacement is tested and accepted.

## Font assets

Your existing skin's font files should be left untouched. The app does not install, move, or redistribute fonts.

## Slint attribution

The About / Credits button opens an About window containing Slint's official `AboutSlint` widget. Keep this attribution available in distributed builds and review Slint's current licensing terms before public or commercial distribution: https://slint.dev/faqs

## Versioning

- `0.1.0` — Phase 01 foundation prototype.

# Orrune Studio

**Make Time Yours.**

Orrune Studio is a lightweight Windows settings application for the StretchedClock Rainmeter skin. Rainmeter remains responsible for the always-visible desktop clock and its Lua glass/animation engine. Orrune Studio runs only while the user customizes the clock and exits when closed.

## Project status

**Phase 03 — Typography editor**

The current native application includes three active workspaces:

### Overview
- Rainmeter connection status.
- Live clock-size adjustment.
- Quick clock tint control.

### Appearance
- Generated HSV hue/saturation wheel and a separate brightness slider.
- HEX and numeric RGB inputs.
- Live tint updates to the running Rainmeter clock.
- Glass diffusion/frost, gloss/specular, warmth/bounce, light angle, and ambient sheen controls connected to the existing LiquidGlass.lua parameters.

### Typography
- Separate Clock and Date editing targets.
- Searchable font catalogue combining Windows-installed families and family names found in the skin's bundled TTF/OTF files.
- Font family selection and a type sample.
- Independent clock/date weight controls.
- Clock size and date size.
- Independent clock/date character spacing.
- 12-hour, padded 12-hour, and 24-hour time formats.
- Long, short, numeric, and weekday date formats.
- Date casing and show/hide controls.

The clock itself is still rendered by Rainmeter. The preview card inside Studio is illustrative and does not replace the actual desktop clock.

## Important: use your existing skin

This repository contains the companion application, not a replacement Rainmeter skin installer. Keep your current StretchedClock skin installed. Orrune Studio locates that installation and edits only the supported values in its existing Variables.inc file. It does not replace your clock INI, fonts, Lua engine, or the original Rainmeter settings skin.

The app currently checks these common locations:

- %USERPROFILE%\Documents\Rainmeter\Skins\StretchedClock
- %USERPROFILE%\OneDrive\Documents\Rainmeter\Skins\StretchedClock
- The configured OneDrive Documents folder
- %APPDATA%\Rainmeter\Skins\StretchedClock

Custom Rainmeter skin paths will be supported with a folder picker in a later phase.

## Rainmeter variables used

The app reads and writes the existing values in @Resources/Variables.inc, including:

| Variable group | Values |
|---|---|
| Clock typography | ClockFont, ClockSize, ClockFontWeight, ClockCharacterSpacing |
| Date typography | DateFont, DateSize, DateFontWeight, DateCharacterSpacing |
| Formatting | TimeFormat, DateFormat, DateCase, ShowDate |
| Appearance | GlassHex, GlassR, GlassG, GlassB, GlassClarity, GlassGloss, GlassWarmth, LightAngle, SheenPower |

Live edits are sent through Rainmeter's window-message command interface. Committed settings are written back to the existing Variables.inc, with a Variables.inc.orrune-backup recovery copy made before each write batch. Time/date format edits explicitly update their corresponding Rainmeter measures so the new formats appear immediately.

## Build from source

Requires the stable Rust toolchain and the Windows MSVC build environment.

~~~powershell
cargo fmt --all -- --check
cargo test --all-targets
cargo build --release
~~~

GitHub Actions builds OrruneStudio.exe on windows-latest and uploads it as the OrruneStudio-Windows-x64 workflow artifact. You do not need Rust installed to test a downloaded build.

## Manual Windows test

1. Start Rainmeter and confirm StretchedClock is loaded.
2. Open OrruneStudio.exe.
3. Open Appearance and drag the HSV wheel; confirm the actual desktop clock tint changes.
4. Adjust each glass control and verify the existing glass rendering responds.
5. Open Typography and switch between Clock and Date targets.
6. Search for a font, select it, and confirm the corresponding clock/date text changes.
7. Adjust font weight, size and character spacing.
8. Change time/date formats, date case and date visibility.
9. Close Orrune Studio, reload Rainmeter, and confirm the selected settings remain.
10. Confirm Variables.inc.orrune-backup exists beside the original file.

Do not delete your existing Rainmeter backup. If a font is listed from a bundled file but does not render, note the filename and selected family; font registration behaviour will be addressed separately from font discovery.

## Performance goal

The settings app is designed as an on-demand process: it should not run in the background after its window closes. Slint uses the Winit backend with the software renderer in this prototype, avoiding an embedded browser runtime. Real memory and CPU use still need to be measured on a Windows machine; no RAM figure is assumed.

## Current limitations

- Windows is the supported target for the Rainmeter bridge.
- Layout, Effects, and Presets remain upcoming workspaces.
- The Typography catalogue discovers names from bundled files, but it does not yet provide an Add Font file-picker workflow.
- A type sample is shown in Studio; actual clock rendering remains in Rainmeter.
- Glass controls use the existing LiquidGlass.lua parameters; this phase does not add true wallpaper blur or per-pixel refraction.
- Actual Windows/Rainmeter interaction and resource use must be tested on Windows.
- The original Rainmeter settings panel remains installed as a rollback path. It will not be removed until the Studio replacement is fully tested and accepted.

## Font assets

Your existing skin's font files should remain untouched. Orrune Studio reads font-family names from TTF/OTF metadata; it does not move or redistribute font files.

## Slint attribution

The About / Credits button opens an About window containing Slint's official AboutSlint widget. Keep this attribution available in distributed builds and review Slint's current licensing terms before public or commercial distribution: https://slint.dev/faqs

## Versioning

- 0.1.0 — Foundation: Rainmeter detection, clock-size and tint controls.
- 0.2.0 — Appearance: HSV wheel, brightness, HEX/RGB and glass material controls.
- 0.3.0 — Typography: searchable font catalogue, separate clock/date controls and formatting.

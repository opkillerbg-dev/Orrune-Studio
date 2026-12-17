# Orrune Studio

**Make Time Yours.**

Orrune Studio is a lightweight, on-demand Windows settings application for the StretchedClock Rainmeter skin. Rainmeter remains responsible for the always-visible desktop clock and its renderer. Orrune Studio opens only when the user customizes the clock and exits when closed.

## Product direction

Orrune is an all-rounder desktop clock, not a glass-only clock. Solid colour, typography, gradients, layout, shadows, and other visual treatments are first-class directions. Glass is an optional finish that can be enabled or tuned independently.

## Project status

**Phase 04 — Custom skin discovery and connection setup**

The current native application has three active workspaces:

### Overview
- Rainmeter connection status.
- Native folder picker for custom StretchedClock installations.
- Selected skin path validation before it is saved.
- Persistent custom path under `%APPDATA%\OrruneStudio\skin-path.txt`, with an Auto Detect reset.
- Live clock-size adjustment.
- Quick glass-tint shortcut.
- Shared live clock/date preview showing the currently selected typography and formatting.

### Appearance
- Generated HSV hue/saturation wheel and separate brightness slider.
- HEX and numeric RGB inputs.
- Existing Rainmeter glass material controls (optional finish).
- The broader solid-colour, gradient, shadow, and material editor is planned separately; Orrune is not intended to require glass.

### Typography
- Separate Clock and Date editing targets.
- Searchable font catalogue combining Windows-installed families and fonts bundled in StretchedClock.
- Bundled TTF/OTF files are registered in Slint at runtime for the native preview, without installing them system-wide.
- Independent clock/date font family, weight, size, and letter spacing.
- 12-hour, padded 12-hour, and 24-hour time formats.
- Long, short, numeric, and weekday date formats.
- Date casing and show/hide controls.
- A per-family weight selector based on actual font faces. When a family only contains Regular, the choices are Regular (400) and Rainmeter's simulated Bold (700), with that limitation explained beside the selector.

## Live preview behaviour

Overview and Typography use the same clock-face preview component. It updates once per second and reflects the current local time/date, clock and date font families, sizes, supported weights, character spacing, date colour, date format, case, and visibility.

The preview is a native approximation of Rainmeter typography, not a pixel-perfect copy of Rainmeter's own gradient, shadow, or glass rendering. The real desktop clock continues to render in Rainmeter.

## Important: use your existing skin

This repository contains the companion application, not a replacement Rainmeter skin installer. Keep your current StretchedClock skin installed. Orrune Studio locates that installation and edits only supported values in its existing Variables.inc file. It does not replace your clock INI, Lua engine, fonts, or original Rainmeter settings panel.

The app currently checks these common locations:

- %USERPROFILE%\Documents\Rainmeter\Skins\StretchedClock
- %USERPROFILE%\OneDrive\Documents\Rainmeter\Skins\StretchedClock
- The configured OneDrive Documents folder
- %APPDATA%\Rainmeter\Skins\StretchedClock

Custom Rainmeter skin paths can be selected with Browse on Overview. Orrune validates that the selected folder contains `Stretched Clock.ini` and `@Resources/Variables.inc` before saving it. The selection is stored in `%APPDATA%\OrruneStudio\skin-path.txt`; use Auto Detect to clear it. Restart Orrune Studio after changing the folder so the skin configuration, font catalogue, and Rainmeter bridge are reloaded together.

## Rainmeter variables used

The app reads and writes existing values in @Resources/Variables.inc, including:

| Variable group | Values |
|---|---|
| Clock typography | ClockFont, ClockSize, ClockFontWeight, ClockCharacterSpacing |
| Date typography | DateFont, DateSize, DateFontWeight, DateCharacterSpacing |
| Formatting | TimeFormat, DateFormat, DateCase, ShowDate |
| Date colour | DateColorR, DateColorG, DateColorB |
| Glass (optional) | GlassHex, GlassR, GlassG, GlassB, GlassClarity, GlassGloss, GlassWarmth, LightAngle, SheenPower |

Live edits are sent through Rainmeter's window-message command interface. Committed settings are written back to the existing Variables.inc, with a Variables.inc.orrune-backup recovery copy made before each write batch. Time/date format edits explicitly update their corresponding Rainmeter measures so the changes appear immediately.

## Build from source

Requires the stable Rust toolchain and the Windows MSVC build environment.

~~~powershell
cargo fmt --all -- --check
cargo test --all-targets
cargo build --release
~~~

GitHub Actions builds OrruneStudio.exe on windows-latest and uploads it as the OrruneStudio-Windows-x64 workflow artifact. You do not need Rust installed to test a downloaded build.

## Manual Windows test

1. On Overview, choose Browse and select the root of the existing StretchedClock folder. A folder without `Stretched Clock.ini` or `@Resources/Variables.inc` must be rejected.
2. Close and reopen Orrune Studio; confirm the selected folder is used. Choose Auto Detect, reopen the app, and confirm common-folder discovery is restored.
3. Start Rainmeter and confirm StretchedClock is loaded.
2. Open OrruneStudio.exe.
3. On Overview, confirm the time and date update and reflect the current selected clock/date fonts.
4. Open Typography. Confirm it shows the same full clock/date preview.
5. Switch Clock/Date targets; verify the corresponding family, supported weight choices and tracking controls update.
6. Select a bundled font such as Turb0lence Expanded; verify it renders in the preview without installing it into Windows.
7. Change date/clock size, letter spacing, time/date format, date case and date visibility; confirm both previews update immediately.
8. Test 400 and 700 on a Regular-only font. 700 should show Rainmeter's simulated bold treatment; unsupported intermediate weights should not be offered.
9. Change a setting and confirm the actual desktop clock still updates.
10. Close Orrune Studio, reload Rainmeter, and confirm the selected settings remain.
11. Confirm Variables.inc.orrune-backup exists beside the original file.

Do not delete your existing Rainmeter backup. If a font is listed but fails to preview, note the selected family and the actual meter behaviour. The original Rainmeter settings panel remains available as a rollback path.

## Performance goal

The settings app is designed as an on-demand process: it should not run in the background after its window closes. Slint uses the Winit backend with the software renderer, avoiding an embedded browser runtime. Runtime font registration reads only the skin's bundled font files during startup; no font files are copied into Windows. Actual memory and CPU use still need to be measured on Windows; no RAM figure is assumed.

## Current limitations

- Windows is the supported target for the Rainmeter bridge.
- Layout, Effects, and Presets remain upcoming workspaces.
- The preview reproduces typography, formatting, date colour and visibility, but does not yet mirror Rainmeter's gradient, shadow, or glass renderer pixel-for-pixel.
- The full all-rounder Appearance system (solid/gradient text and surfaces, independent clock/date colours, shadows and material options) is still being developed.
- Adding new external font files through a file picker is not implemented yet.
- Actual Windows/Rainmeter interaction and resource use must be tested on Windows.
- The original Rainmeter settings panel remains installed as a rollback path. It will not be removed until the Studio replacement is fully tested and accepted.

## Font assets

Your existing skin's font files remain untouched. Orrune Studio reads bundled TTF/OTF files into its own runtime font collection for preview; it does not install, move, or redistribute fonts.

## Slint attribution

The About / Credits button opens an About window containing Slint's official AboutSlint widget. Keep this attribution available in distributed builds and review Slint's current licensing terms before public or commercial distribution: https://slint.dev/faqs

## Versioning

- 0.1.0 — Foundation: Rainmeter detection, clock-size and tint controls.
- 0.2.0 — Appearance: HSV wheel, brightness, HEX/RGB and glass material controls.
- 0.3.0 — Typography: font catalogue, separate clock/date controls and formatting.
- 0.3.1 — Shared live clock preview, runtime bundled-font registration and truthful per-font weight choices.
- 0.4.0 — Validated custom StretchedClock folder selection, persistent path preference and automatic-discovery reset.

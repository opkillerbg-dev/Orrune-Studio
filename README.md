# Orrune Studio

**Make Time Yours.**

Orrune Studio is an on-demand Windows settings application for the Orrune Rainmeter clock. Rainmeter remains responsible for the always-visible desktop clock and rendering. Studio is intended to become the main settings experience; the Rainmeter settings panel remains as a temporary fallback until feature parity is verified.

## Project status

**Phase 12 — Midnight navy and warm cream theme**

The Studio combines the simpler Phase 11 settings layout with a new Midnight Navy palette: `#010736`, `#0D1C42`, `#22396F`, and Warm Cream `#FCF1D0`. Muted blue-cream text keeps secondary labels readable. Standard controls use Slint Fluent Dark so buttons, inputs, and sliders stay in a dark scheme regardless of the Windows appearance setting. The clock preview and selectable material swatches retain their own colours. Controls remain grouped into open sections instead of dozens of separate cards. The window remains resizable from its edges, with a protected 1040 × 720 minimum. The application recognizes Orrune skins using the new `Clock.ini` entry point and continues to support previous `Orrune.ini` and legacy `Stretched Clock.ini` installations. The workspaces are Home, Appearance, Text, Position, Effects, and Styles.

### Home
- Rainmeter connection status.
- Folder picker and validation for a custom Rainmeter skin path.
- Saved custom path under %APPDATA%\OrruneStudio\skin-path.txt, with Auto Detect reset.
- Live clock-size adjustment and quick tint controls.
- Shared live clock/date preview.

### Appearance
- HSV colour wheel and separate brightness slider.
- HEX and numeric RGB entry.
- Optional glass finish toggle with a solid, high-contrast mode.
- Existing LiquidGlass renderer controls: clarity, gloss, warmth, light angle, and sheen power.

### Text
- Separate Time and Date editing targets.
- Searchable font catalogue using Windows-installed families and fonts bundled with the skin.
- Independent clock/date font, weight, and size controls.
- Expanded clock digit spacing, including negative tracking to tighten and positive tracking to widen the clock.
- Time/date formatting and date visibility controls.
- A per-family weight selector based on actual font faces.
- Independent date-colour editor with HEX and numeric RGB input.
- Date colour is saved separately from the glass tint and changes only the Rainmeter date meter.

### Position
- Left, center, and right clock alignment, with matching date alignment.
- Top, middle, and bottom placement presets.
- Fine horizontal and vertical position controls on the 1100 × 500 Rainmeter canvas.
- Adjustable gap between the date and time.
- Proportional canvas map, live Rainmeter preview, committed persistence, and a one-click reset.

### Effects
- Independent shadow enable/disable control for the clock and date.
- Shadow opacity, softness/blur, distance, and light-direction controls.
- Optional minute light sweep with adjustable animation duration.
- Live Rainmeter updates and persistent settings through the LiquidGlass.lua engine.

### Styles
- Four material presets: Crystal, Frosted, Solar, and Pure.
- A compact style list shows each finish and its colour, blur, shine, and warmth values.
- The active material is detected from the saved skin settings and highlighted in the list.
- Applying a preset updates the live clock, persists the values, and triggers the existing light sweep when enabled.
- Presets change only GlassHex/RGB, GlassClarity, GlassGloss, and GlassWarmth. Typography, layout, shadows, and sweep configuration are preserved.

The native preview reflects the controls shown in Studio. A preview change is not proof that the Rainmeter skin itself consumes the same setting; see the integration status below.

## Install and connect the Orrune skin

The renamed Rainmeter skin uses this structure:

- Orrune/Clock.ini
- Orrune/@Resources/Variables.inc
- Orrune/@Resources/LiquidGlass.lua
- Orrune/@Resources/SettingsLogic.lua
- Orrune/Settings/Settings.ini

Extract the supplied Orrune.zip into your Rainmeter Skins folder, then load Orrune/Clock.ini through Rainmeter Manage. Start Rainmeter before opening Orrune Studio.

On Home, choose Auto Detect to find the new Orrune skin automatically, or use Browse to select its root folder. The selected folder must contain Clock.ini and @Resources/Variables.inc. Existing folders with the previous Orrune.ini or legacy Stretched Clock.ini remain accepted. Restart Orrune Studio after changing the selected folder so its configuration, font catalogue, and Rainmeter bridge are reloaded together.

## Existing StretchedClock installations

Existing installations are still supported without renaming them manually. The previous Orrune package used Orrune/Orrune.ini; older StretchedClock installations use StretchedClock/Stretched Clock.ini. Studio accepts both while preferring Clock.ini whenever it is present. Automatic discovery checks Orrune locations first, then falls back to legacy StretchedClock locations. A saved custom folder continues to take precedence until Auto Detect is selected.

## Skin integration status

The supplied Orrune skin source currently consumes these variables:

| Group | Confirmed variables |
|---|---|
| Clock/date basics | ClockFont, ClockSize, DateFont, DateSize, TimeFormat, DateFormat, DateCase, ShowDate, UpdateRate |
| Typography styling | ClockFontWeight, DateFontWeight, ClockCharacterSpacing, DateCharacterSpacing |
| Independent date colour | DateColor, DateColorR, DateColorG, DateColorB |
| Layout | LayoutX, LayoutY, LayoutAlignment, DateGap |
| Effects | ShadowEnabled, ShadowOpacity, ShadowBlur, ShadowDistance, ShadowAngle, SweepEnabled, SweepDuration |
| Glass renderer | GlassHex, GlassR, GlassG, GlassB, GlassClarity, GlassGloss, GlassWarmth, LightAngle, SheenPower |
| Depth | DepthShadow |

The supplied Orrune skin consumes the Studio controls for typography, layout, Effects, material presets, and independent date colour. DateColor is the date meter FontColor in Rainmeter RGBA form (the app keeps the existing alpha at 220); DateColorR, DateColorG, and DateColorB provide persistent RGB readback for Studio. Studio refreshes only MeterDate when this colour changes. GlassHex/GlassR/G/B remain the separate glass material tint and do not affect the date text. The legacy Rainmeter Settings panel remains available as a fallback while Studio-to-skin migration is validated on Windows.

The main skin still opens its original Settings panel when the clock is clicked. That panel and its Lua logic are intentionally retained as a rollback path. Do not remove or disconnect it until Studio can control every supported setting, restore saved values correctly, and pass Windows/Rainmeter testing.

## Live preview and persistence

Overview and Typography share the same clock-face preview. The Typography preview now reflects its independently selected date colour. Layout uses a proportional 1100 × 500 canvas map. Effects update the actual Rainmeter meters and Lua engine live; Presets apply the four curated material recipes to the real skin. Rainmeter remains the authoritative renderer for shadow, light, glass and date text.

Committed settings are written to the selected skin's Variables.inc. Before each write batch, Studio creates a Variables.inc.orrune-backup recovery copy beside the file. Live edits are sent through Rainmeter's window-message command interface.

## Build from source

Requires the stable Rust toolchain and the Windows MSVC build environment.

~~~powershell
cargo fmt --all -- --check
cargo test --all-targets
cargo build --release
~~~

GitHub Actions builds OrruneStudio.exe on windows-latest and uploads it as the OrruneStudio-Windows-x64 workflow artifact.

## Manual Windows test

1. Install the Orrune skin and load Orrune/Clock.ini in Rainmeter.
2. Start Rainmeter, then open OrruneStudio.exe.
3. On Home, confirm Orrune is discovered. Use Browse to select the Orrune root and restart the app; use Auto Detect to restore automatic discovery.
4. Confirm clock size, font families and weights, date size and format/case, time/date spacing, date visibility, and glass controls update the actual skin. Test all four window resize edges and verify the 1040 × 720 minimum. In Appearance, toggle between Glass on and Solid mode and verify the saved mode survives restart. In Text, test negative and positive time spacing.
5. In Text, apply a date HEX colour and an RGB colour. Confirm the date changes while the clock and glass tint stay unchanged. Verify the date colour is restored after restarting Studio and reloading Rainmeter.
6. In Position, test Left/Center/Right, Top/Middle/Bottom, both fine-position sliders, and the date-gap slider. Confirm both clock and date move as expected.
7. In Effects, test shadows on/off, opacity, blur, distance, direction, minute sweep on/off, and sweep duration. Confirm changes apply to the live skin.
8. In Styles, apply Crystal, Frosted, Solar, and Pure one by one. Confirm the active row updates, the live tint/material changes, and the seven material variables are persisted.
9. Change one Appearance colour or glass slider and confirm the preset indicator returns to Custom. Confirm typography, layout, shadow and sweep values are not overwritten by a material preset.
10. Close Studio, reload Rainmeter, and confirm all committed typography, date colour, layout, appearance, effects, and material settings remain.
11. Confirm Variables.inc.orrune-backup exists beside Variables.inc.
12. Repeat discovery with a previous Orrune.ini installation and a legacy StretchedClock installation to verify filename compatibility.

Keep the existing Rainmeter backup and Settings panel intact throughout migration.

## Current limitations

- The Rainmeter bridge is Windows-only.
- The native preview approximates Rainmeter typography and effects.
- Full Rainmeter canvas resizing, independent date placement, and broader material/layout editing remain planned work. The Studio application window itself is resizable.

- Actual Windows/Rainmeter interaction and resource use must be tested on Windows.
- The legacy Rainmeter Settings panel is still required as a fallback until the Studio replacement is accepted.

## Font assets

The Studio reads bundled TTF/OTF files into its runtime font collection for preview. It does not install, move, or redistribute fonts into Windows.

## Slint attribution

The About / Credits button opens an About window containing Slint's official AboutSlint widget. Keep this attribution available in distributed builds and review Slint's current licensing terms before public or commercial distribution: https://slint.dev/faqs

## Versioning

- 0.1.0 — Foundation: Rainmeter detection, clock-size and tint controls.
- 0.2.0 — Appearance: HSV wheel, brightness, HEX/RGB and glass material controls.
- 0.3.0 — Typography: font catalogue, separate clock/date controls and formatting.
- 0.3.1 — Shared live clock preview, runtime bundled-font registration and truthful per-font weight choices.
- 0.4.0 — Validated custom skin folder selection, persistent path preference and automatic-discovery reset.
- 0.5.0 — Orrune skin identity, config-aware Rainmeter commands, and legacy StretchedClock compatibility.
- 0.6.0 — Layout editor with persisted alignment, placement, fine positioning, and date spacing.
- 0.7.0 — Effects editor with shadow depth, opacity, direction, optional minute sweep, and Clock.ini as the first-time install entry point.
- 0.8.0 — Presets gallery matching the four legacy material presets with active-state detection, live application, and persistent Glass* variable updates.
- 0.9.0 — Independent date colour with HEX/RGB inputs, live date-meter-only refresh, and persistent DateColor variables.

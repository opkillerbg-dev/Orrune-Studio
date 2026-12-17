# Changelog

## 0.14.1 — Reconnect status edge case

- Reset the cached connection state after a Reconnect request so the status timer re-confirms Orrune even when the skin was already active.
- Preserve the explicit waiting state until Rainmeter confirms the loaded skin window.

## 0.14.0 — Connection-state and error-reporting reliability

- Added Rainmeter query 5101 to verify that the selected Orrune config is actually loaded before Studio reports an active connection.
- Reconnect now waits for the active-skin check before showing the connected state; the status indicator tracks later load/unload changes while Studio is open.
- Clock-size commits now surface live Rainmeter update errors instead of discarding the result and reporting unconditional success.
- Added bridge coverage for the no-skin-configured inactive state.
- Preserved both Studio themes, local theme persistence, developer credits and existing clock-setting behaviour.

## 0.13.0 — Studio settings and selectable themes

- Added a Settings workspace with Midnight Navy and Burgundy & Sand palettes.
- Applied themes through one shared Slint palette so navigation, workspace surfaces, text, borders and selection states update together.
- Saved the selected Studio theme separately under %APPDATA%/OrruneStudio/studio-settings.ini; no Rainmeter variables are changed.
- Added a Credits section naming Arya Sheladiya as developer.
- Added unit coverage for theme defaults, parsing, fallback behaviour and theme ID round-tripping.
- Preserved existing Rainmeter clock settings, glass presets, user-selected clock colours and the Phase 12 dark widget style.

## 0.12.0 — Midnight navy theme

- Replaced the Studio’s forest-green UI with the reference palette: `#010736`, `#0D1C42`, `#22396F`, and `#FCF1D0`.
- Reworked surface, navigation, border, selection, and text tones for a consistent navy-and-cream interface.
- Locked Slint standard controls to Fluent Dark so buttons, inputs, and sliders remain dark regardless of the Windows appearance setting.
- Kept the live clock text colours, colour-wheel selection, and Crystal/Frosted/Solar/Pure material swatches independent from the Studio theme.
- Preserved the Phase 11 simplified layout, all existing controls, and Rainmeter integration.

## 0.11.0 — Simpler Studio interface

- Reworked workspace names and navigation around familiar terms: Home, Text, Position, and Styles.
- Removed repeated boxed cards across Appearance, Text, Position and Effects; settings now sit in open, clearly separated groups.
- Kept the live clock preview as the main visual focus on Home and removed the duplicate Effects summary panel.
- Replaced technical labels and helper text with plain language and improved the readability of small labels.
- Rebuilt Crystal, Frosted, Solar and Pure as a compact selectable list without changing their values or actions.
- Preserved existing controls, callback bindings, settings persistence and Rainmeter integration.


## 0.10.0 — Resizable Studio and solid clock mode

- Made the Studio window resizable with a protected 1040 × 720 minimum and responsive page/card widths.
- Added a persisted Glass On / Solid Mode toggle; solid mode removes text gradients and uses fully opaque clock text while keeping shadows independently configurable.
- Expanded clock digit spacing into a negative-to-positive range so the clock can be tightened or widened.
- Corrected Rainmeter's CharacterSpacing minimum-advance-width argument so clock spacing values are applied reliably.
- Added regression coverage for the default-on glass setting and explicit solid mode.


## 0.9.0 — Independent date-colour editor

- Added HEX and numeric RGB date-colour inputs to Typography.
- Bound the actual Rainmeter date meter to the persisted DateColor RGBA variable.
- Persisted DateColorR, DateColorG, and DateColorB for reliable startup readback.
- Date colour changes refresh MeterDate only and do not modify the glass tint or clock text colour.
- Added regression coverage for default date colour and independence from GlassR/G/B.

## 0.8.0 — Presets gallery and material application

- Replaced the Presets workspace placeholder with a four-card material gallery: Crystal, Frosted, Solar, and Pure.
- Matched the existing Rainmeter SettingsLogic.lua preset values exactly.
- Added active-preset detection from the current saved material variables and a Custom state after manual material edits.
- Applying a preset writes GlassHex, GlassR, GlassG, GlassB, GlassClarity, GlassGloss, and GlassWarmth through the existing recovery-backed persistence path.
- Extended the Rainmeter bridge to reload LiquidGlass.lua for Glass* changes and trigger the optional sweep after a full material preset is applied.
- Added tests for preset variable mapping and unknown preset rejection.

## 0.7.0 — Effects editor and Clock.ini entry point

- Added a dedicated Effects workspace for shadow enablement, opacity, softness, distance, and direction.
- Added an optional minute light sweep with an adjustable duration.
- Extended LiquidGlass.lua to consume ShadowEnabled, ShadowOpacity, ShadowBlur, ShadowDistance, ShadowAngle, SweepEnabled, and SweepDuration.
- Connected Effects preview and committed writes to the existing Variables.inc backup workflow and explicit Lua variable reload.
- Renamed the primary Rainmeter entry point from Orrune.ini to Clock.ini; Studio now prefers Clock.ini while accepting the previous Orrune.ini and legacy Stretched Clock.ini names.
- Updated first-time installation instructions to load Orrune/Clock.ini.

## 0.6.0 — Layout editor and Rainmeter placement bindings

- Added a dedicated Layout workspace with horizontal alignment and vertical placement presets.
- Added fine horizontal/vertical position sliders and adjustable date-to-clock spacing.
- Added a scaled canvas map and a one-click layout reset.
- Added LayoutX, LayoutY, LayoutAlignment, and DateGap to the Orrune skin variables and bound them to both text meters.
- Connected live preview, committed persistence, and the existing Variables.inc recovery backup workflow.
- Retained the original Rainmeter Settings panel and legacy StretchedClock discovery as fallback paths.

## 0.5.0 — Orrune skin identity and migration support

- Renamed the Rainmeter skin identity to Orrune: the skin folder is Orrune and its main config is Orrune.ini.
- Updated Studio discovery to prefer Orrune across common Rainmeter locations.
- Made Rainmeter bang commands target the selected config path and main INI instead of hardcoding StretchedClock.
- Preserved support for existing StretchedClock installs using Stretched Clock.ini.
- Kept the original Rainmeter Settings panel and Lua logic as a temporary fallback; removal is deferred until Studio feature parity is tested.
- Documented the source-verified gap between current Studio typography controls and variables consumed by the supplied skin.

## 0.4.0 — Custom skin discovery and connection setup

- Added a native Windows folder picker for custom StretchedClock installations.
- Validate the selected folder before saving: both `Stretched Clock.ini` and `@Resources/Variables.inc` must exist.
- Persist the selected folder in `%APPDATA%\OrruneStudio\skin-path.txt` without modifying the Rainmeter skin.
- Prefer the saved custom folder at startup, then fall back to common Rainmeter locations if it is unavailable.
- Added an Auto Detect action to clear the saved folder preference.
- Added explicit restart messaging so the configuration, font catalogue, and Rainmeter bridge reload as one consistent set.
- Added tests for valid and invalid skin-root selection.


## 0.3.1 — Shared live preview and font-weight corrections

- Replaced the static Overview clock sample with a shared clock-face preview driven by current local time/date and selected typography settings.
- Reused the same live preview component on Overview and Typography.
- Preview now reflects clock/date font families, sizes, weights, character spacing, date colour, date format, case and visibility.
- Registered the skin's bundled TTF/OTF fonts in Slint at startup, so the preview can render the actual clock fonts without installing them system-wide.
- Replaced the fixed six-weight row with a per-family weight profile based on actual installed/bundled font faces.
- Regular-only fonts now expose Regular (400) and simulated Bold (700), with an explanatory note; unsupported intermediate choices are hidden.
- Added the existing independent DateColor RGB values to preview configuration.
- Reframed glass as an optional visual finish; the product direction is a broader all-rounder clock.

## 0.3.0 — Typography editor

- Added a searchable font catalogue combining installed Windows font families and family names parsed from bundled TrueType/OpenType files.
- Added separate Clock and Date font targets.
- Added independent clock/date font weights, date size, and tracking controls.
- Added 12-hour, padded 12-hour, and 24-hour formats.
- Added long, short, numeric, and weekday date formats.
- Added date casing and visibility controls.
- Added grouped Rainmeter variable updates and explicit time/date measure refreshes.
- Extended configuration parsing and startup initialization for existing StretchedClock typography variables.

## 0.2.0 — Appearance editor

- Added a generated HSV colour wheel with a live selection marker.
- Added HSV brightness adjustment and HEX/RGB entry.
- Connected live tint preview to the existing Rainmeter LiquidGlass.lua engine.
- Added controls for GlassClarity, GlassGloss, GlassWarmth, LightAngle, and SheenPower.
- Persisted committed appearance settings through the existing Variables.inc workflow with a recovery copy.
- Connected workspace navigation and added upcoming-workspace placeholders.

## 0.1.0 — Foundation

- Created the Rust + Slint Windows desktop application shell.
- Added Rainmeter detection and WM_COPYDATA bang sending.
- Added automatic discovery of common StretchedClock skin installation folders.
- Added live clock-size and tint controls.
- Added configuration persistence with a recovery copy.
- Added a Windows x64 GitHub Actions build, tests, and artifact upload.
- Kept the existing Rainmeter skin and old settings panel separate and untouched.

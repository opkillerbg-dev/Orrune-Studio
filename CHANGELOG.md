# Changelog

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
- Connected the workspace navigation and added clear upcoming-workspace placeholders.
- Expanded configuration parsing and unit tests for the existing Rainmeter glass variables.

## 0.1.0 — Foundation

- Created the Rust + Slint Windows desktop application shell.
- Added Rainmeter window detection and WM_COPYDATA bang sending.
- Added automatic discovery of common StretchedClock skin installation folders.
- Added live clock-size and tint controls.
- Added configuration persistence with a recovery copy.
- Added a Windows x64 GitHub Actions build, tests, and artifact upload.
- Kept the existing Rainmeter skin and old settings panel separate and untouched.

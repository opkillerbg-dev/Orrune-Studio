# Rainmeter integration

Orrune Studio is a companion application for an existing StretchedClock Rainmeter installation. It does not replace the skin, install fonts, or take over rendering. Keep the original skin and its settings panel intact as a rollback path.

## Skin folder contract

The selected folder must contain both:

- `Stretched Clock.ini`
- `@Resources/Variables.inc`

The app can discover common Rainmeter locations automatically or use a user-selected folder. The selected path is stored by Orrune Studio under `%APPDATA%\OrruneStudio\skin-path.txt`; it is not written into the skin folder. The Browse action validates the folder before storing it. Auto Detect clears the custom path preference.

## Existing variables used by the companion

The app reads and updates the existing values listed below. It does not create a new visual effect unless the installed skin already consumes the corresponding variable and measure.

- Clock size: `ClockSize`
- Clock typography: `ClockFont`, `ClockSize`, `ClockFontWeight`, `ClockCharacterSpacing`
- Date typography and colour: `DateFont`, `DateSize`, `DateFontWeight`, `DateCharacterSpacing`, `DateColorR`, `DateColorG`, `DateColorB`
- Formatting: `TimeFormat`, `DateFormat`, `DateCase`, `ShowDate`
- Optional LiquidGlass finish: `GlassHex`, `GlassR`, `GlassG`, `GlassB`, `GlassClarity`, `GlassGloss`, `GlassWarmth`, `LightAngle`, `SheenPower`

Before a settings batch is written, Orrune makes `Variables.inc.orrune-backup` beside the original file. Live changes are sent through Rainmeter's `WM_COPYDATA` bang interface. Format changes refresh their corresponding measures; other changes refresh only the affected meter or material engine.

Glass is optional and is not the product's only appearance direction. Solid colour, gradients, layout, shadows and broader material treatments must be tied to verified variables/measures in the installed skin before controls are exposed for them.

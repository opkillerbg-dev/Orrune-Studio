# Orrune Rainmeter skin

Orrune Studio is being developed as the primary settings experience for the Orrune Rainmeter clock. The Rainmeter skin remains responsible for desktop rendering. Its existing Rainmeter Settings panel is retained temporarily as a fallback until Studio's controls have verified parity with the skin.

## Skin identity

The renamed skin uses this layout:

- Orrune/Clock.ini
- Orrune/@Resources/Variables.inc
- Orrune/@Resources/LiquidGlass.lua
- Orrune/@Resources/SettingsLogic.lua
- Orrune/Settings/Settings.ini

Previous package and legacy installations remain accepted during migration:

- Orrune/Orrune.ini (previous Orrune package)
- StretchedClock/Stretched Clock.ini (legacy package)
- Their existing @Resources/Variables.inc files

Orrune Studio prefers Clock.ini in the Orrune folder. It still accepts the previous Orrune.ini filename and legacy Stretched Clock.ini installations. A manually selected folder is validated and saved under %APPDATA%\OrruneStudio\skin-path.txt. Use Auto Detect to clear the custom path and return to automatic discovery.

## Variables confirmed in the supplied skin source

The current main INI and Lua engine consume these settings:

- Clock and date basics: ClockFont, ClockSize, DateFont, DateSize, ClockFontWeight, DateFontWeight, ClockCharacterSpacing, DateCharacterSpacing, TimeFormat, DateFormat, DateCase, ShowDate, UpdateRate
- Glass renderer: GlassHex, GlassR, GlassG, GlassB, GlassClarity, GlassGloss, GlassWarmth, LightAngle, SheenPower
- Clock/date depth: DepthShadow
- Layout: LayoutX, LayoutY, LayoutAlignment, DateGap
- Effects: ShadowEnabled, ShadowOpacity, ShadowBlur, ShadowDistance, ShadowAngle, SweepEnabled, SweepDuration
- Material presets: GlassHex, GlassR, GlassG, GlassB, GlassClarity, GlassGloss, GlassWarmth
- Independent date colour: DateColor (RGBA), DateColorR, DateColorG, DateColorB

Do not expose a control simply because the Studio preview can display it. The Orrune skin consumes typography, layout, Effects, material preset values, and independent date colour through Variables.inc and its Rainmeter meters/Lua engine. The date meter uses FontColor=#DateColor#; DateColor stores R,G,B,A with the existing alpha of 220, while DateColorR/G/B are used by Studio for colour readback. Studio refreshes MeterDate only for date-colour changes. Glass tint remains independent. Shadow settings control opacity, softness, distance, and direction for the clock and date; sweep settings control the optional minute highlight. The Studio Presets workspace mirrors the original SettingsLogic.lua material recipes: Crystal (#B9E8FF, 34/85/62), Frosted (#E6F4FF, 78/60/20), Solar (#FFE6B8, 42/88/92), and Pure (#FFFFFF, 52/95/0), where the three numeric values are clarity, gloss, and warmth percentages. Presets update only the material tint and three material sliders. Keep the existing Settings panel and Lua logic intact as a fallback until Studio feature parity and Windows/Rainmeter validation are accepted.

## Transition policy

Keep Settings/Settings.ini and its Lua logic intact during the transition. The main Clock.ini continues to open the existing panel, so it remains available if Studio is unavailable or a control has not yet reached parity. The fallback panel should only be removed or disconnected after the Studio replacement has been tested against the actual skin and accepted.

The renamed skin is installed separately from the Orrune Studio executable. Clock.ini is the main Rainmeter entry point; the enclosing skin folder remains Orrune. Extract the supplied Orrune.zip into the Rainmeter Skins folder, then load Orrune/Clock.ini from Rainmeter Manage. Existing StretchedClock installations do not need to be renamed manually; the Studio still recognizes them.

## Safety of edits

Orrune Studio edits @Resources/Variables.inc with a recovery copy named Variables.inc.orrune-backup before each committed batch. Keep that backup until the new Studio workflow has been verified on Windows.

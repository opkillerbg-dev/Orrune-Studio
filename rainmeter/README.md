# Orrune Rainmeter skin

Orrune Studio is being developed as the primary settings experience for the Orrune Rainmeter clock. The Rainmeter skin remains responsible for desktop rendering. Its existing Rainmeter Settings panel is retained temporarily as a fallback until Studio's controls have verified parity with the skin.

## Skin identity

The renamed skin uses this layout:

- Orrune/Orrune.ini
- Orrune/@Resources/Variables.inc
- Orrune/@Resources/LiquidGlass.lua
- Orrune/@Resources/SettingsLogic.lua
- Orrune/Settings/Settings.ini

The old installation is still accepted during migration:

- StretchedClock/Stretched Clock.ini
- StretchedClock/@Resources/Variables.inc

Orrune Studio searches for the new Orrune folder first across common Rainmeter locations, then searches for the legacy StretchedClock folder. A manually selected folder is validated and saved under %APPDATA%\OrruneStudio\skin-path.txt. Use Auto Detect to clear the custom path and return to automatic discovery.

## Variables confirmed in the supplied skin source

The current main INI and Lua engine consume these settings:

- Clock and date basics: ClockFont, ClockSize, DateFont, DateSize, ClockFontWeight, DateFontWeight, ClockCharacterSpacing, DateCharacterSpacing, TimeFormat, DateFormat, DateCase, ShowDate, UpdateRate
- Glass renderer: GlassHex, GlassR, GlassG, GlassB, GlassClarity, GlassGloss, GlassWarmth, LightAngle, SheenPower
- Clock/date depth: DepthShadow
- Layout: LayoutX, LayoutY, LayoutAlignment, DateGap

Do not expose a control simply because the Studio preview can display it. The Orrune skin consumes clock/date font weights, clock/date character spacing, date format, date case, and layout positioning through Variables.inc and dynamic meter bindings. LayoutX and LayoutAlignment drive both text meters; LayoutY positions the clock; DateGap keeps the date above it. Independent date colour remains pending and must not be presented as applied to the real desktop clock. Keep the existing Settings panel and Lua logic intact as a fallback until Studio feature parity and Windows/Rainmeter validation are accepted.

## Transition policy

Keep Settings/Settings.ini and its Lua logic intact during the transition. The main Orrune.ini continues to open the existing panel, so it remains available if Studio is unavailable or a control has not yet reached parity. The fallback panel should only be removed or disconnected after the Studio replacement has been tested against the actual skin and accepted.

The renamed skin is installed separately from the Orrune Studio executable. Extract the supplied Orrune.zip into the Rainmeter Skins folder, then load Orrune/Orrune.ini from Rainmeter Manage. Existing StretchedClock installations do not need to be renamed manually; the Studio still recognizes them.

## Safety of edits

Orrune Studio edits @Resources/Variables.inc with a recovery copy named Variables.inc.orrune-backup before each committed batch. Keep that backup until the new Studio workflow has been verified on Windows.

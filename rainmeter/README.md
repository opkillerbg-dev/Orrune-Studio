# Rainmeter integration

Orrune Studio is a companion application for the existing StretchedClock 2.2 Rainmeter installation. For the first prototype, do not replace or reinstall your skin from this folder. Keep your current `StretchedClock` folder and its fonts intact.

The app reads and updates only these entries in `@Resources/Variables.inc`:

- `ClockSize`
- `GlassHex`
- `GlassR`
- `GlassG`
- `GlassB`

Before saving any value, it creates or refreshes `Variables.inc.orrune-backup` next to the original file. Live updates are sent using Rainmeter's documented `WM_COPYDATA` bang interface.

The old Rainmeter settings skin remains available as a rollback path until the native Studio has passed Windows testing.

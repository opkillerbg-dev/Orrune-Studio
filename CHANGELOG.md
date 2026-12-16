# Changelog

## 0.1.0 — Phase 01 foundation

- Created the Rust + Slint Windows desktop application shell.
- Added Rainmeter window detection and `WM_COPYDATA` bang sending.
- Added automatic discovery of common StretchedClock skin installation folders.
- Added live clock-size and glass-tint controls.
- Added safe `Variables.inc` updates with a backup copy.
- Added a Windows x64 GitHub Actions build, packaging, and test workflow.
- Selected Slint's Winit + software-renderer configuration for the initial lightweight prototype.
- Kept the existing Rainmeter skin and old settings panel separate and untouched.

# Changelog

Each entry lists the files changed, the behaviour change, the default and what is still untested. The commit is the one that adds the entry.

## Unreleased

### LarpBob: native 1440p modes for the RTX 5060 Ti 8 GB and RTX 5070

- **Files:** `launcher/apps/larp-launcher/src/native_modes.rs` (new), `preset_library.rs`, `lib.rs`, `main.rs`, `window.rs`, `gui.rs`, `gui/paint.rs`, `gui/theme.rs`, `gui/smoke.rs`, `launcher/apps/larp-launcher/build.rs`, `launcher/crates/larp-settings-core/src/presets.rs`, `launcher/README.md`.
- **Behaviour:** Home has two new buttons above the quality presets. Both set 2560x1440, native rendering (DLSS used only for anti-aliasing), no frame generation, no frame cap, Series X mode and Reflex off. Picture quality settings are not changed. The 5060 Ti mode also caps video memory at 95%, the lightest cap. The launcher window calls itself LarpBob. The program is still `larp-launcher.exe`, and desktop and Steam shortcuts keep their names.
- **Default:** neither mode is applied or recommended until it is chosen. The five existing presets, the engine and the F10 menu are unchanged. Unlike those presets, the new modes change the resolution and frame cap, and these stay changed when another preset is chosen. They also keep the quality settings of the preset chosen before them.
- **Measured:** on an RTX 5070 with a Ryzen 7 9800X3D, standing still at native 1440p with that user's own picture settings: 41.5 FPS with Reflex off (99% of frames under 26.2 ms) and 39.5 with it on (under 28.4 ms), with no frame over 33 ms in either. Lowered quality settings gave 39.2 FPS with Reflex on. The 100 FPS goal needs 10 ms a frame, so these modes do not reach it.
- **Untested:** hitches while driving, and the RTX 5060 Ti 8 GB.

### Clear message when the launcher is in the wrong folder

- **Files:** `launcher/apps/larp-launcher/src/discover.rs`, `gui.rs`, `window.rs`, `gui/tests.rs`.
- **Behaviour:** opened without a `bin` folder beside it, the launcher now says to move it next to the LarpMoreBetter `bin` folder, both on Home and when a click fails. It used to say only "Read only" for each click.
- **Default:** always on.
- **Untested:** on a Windows desktop.

### Vice City launcher theme

- **Files:** `launcher/apps/larp-launcher/src/gui/theme.rs` (new), `gui.rs`, `gui/paint.rs`, `gui/smoke.rs`, `gui/tests.rs`, `launcher/crates/larp-settings/src/lmb_config.rs`, `preset_io.rs` (test only), `launcher/README.md`.
- **Behaviour:** Tools has a new "Vice City theme" switch. It changes the launcher window's colours and draws a neon sunset backdrop. The game, the F10 overlay and launch settings are unchanged.
- **Default:** off. `[launcher] vice_city_theme` is written to `lmb.toml` only while the theme is on.
- **Untested:** a real graphics card and in-game use. On a GitHub Windows machine the launcher's smoke test passed with D3D12 on Microsoft's software adapter.

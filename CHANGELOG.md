# Changelog

Each entry lists the files changed, the behaviour change, the default and what is still untested. The commit is the one that adds the entry.

## Unreleased

### LarpBob: 1440p modes for the RTX 5060 Ti 8 GB and RTX 5070

- **Files:** `launcher/apps/larp-launcher/src/native_modes.rs` (new), `preset_library.rs`, `lib.rs`, `main.rs`, `window.rs`, `gui.rs`, `gui/paint.rs`, `gui/theme.rs`, `gui/smoke.rs`, `launcher/apps/larp-launcher/build.rs`, `launcher/crates/larp-settings-core/src/presets.rs`, `launcher/README.md`.
- **Behaviour:** Home has three new buttons above the quality presets. All set 2560x1440, native rendering (DLSS used only for anti-aliasing), no frame cap and Series X mode, and none changes picture quality settings. The two native modes, one per card, turn frame generation and Reflex off. The 100 FPS mode for the RTX 5070 uses frame generation at 3x with Reflex on. Video memory is capped at 95% in the 5060 Ti mode and 90% in the 100 FPS mode. The launcher window calls itself LarpBob. The program is still `larp-launcher.exe`, and desktop and Steam shortcuts keep their names.
- **Default:** no mode is applied or recommended until it is chosen. The five existing presets, the engine and the F10 menu are unchanged. Unlike those presets, the new modes change the resolution and frame cap, and these stay changed when another preset is chosen. They also keep the quality settings of the preset chosen before them.
- **Measured:** on an RTX 5070 with a Ryzen 7 9800X3D, standing still at native 1440p with that user's own picture settings: 41.5 FPS with Reflex off (99% of frames under 26.2 ms) and 39.5 with it on (under 28.4 ms), with no frame over 33 ms in either. Lowered quality settings gave 39.2 FPS with Reflex on. 100 drawn FPS needs 10 ms a frame, and even 1280x720 took about 17 ms, so the 100 FPS mode needs generated frames.
- **Untested:** the 100 FPS mode in game, hitches while driving, and the RTX 5060 Ti 8 GB.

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

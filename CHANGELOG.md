# Changelog

Each entry lists the files changed, the behaviour change, the default and what is still untested. The commit is the one that adds the entry.

## Unreleased

### Vice City launcher theme

- **Files:** `launcher/apps/larp-launcher/src/gui/theme.rs` (new), `gui.rs`, `gui/paint.rs`, `gui/smoke.rs`, `gui/tests.rs`, `launcher/crates/larp-settings/src/lmb_config.rs`, `preset_io.rs` (test only), `launcher/README.md`.
- **Behaviour:** Tools has a new "Vice City theme" switch. It changes the launcher window's colours and draws a neon sunset backdrop. The game, the F10 overlay and launch settings are unchanged.
- **Default:** off. `[launcher] vice_city_theme` is written to `lmb.toml` only while the theme is on.
- **Untested:** a real graphics card and in-game use. On a GitHub Windows machine the launcher's smoke test passed with D3D12 on Microsoft's software adapter.

//! LarpBob's 1440p modes. They are launcher templates, not built-in presets,
//! so the engine, the F10 menu and the five shared presets stay as they are.
//!
//! They never lower picture quality: every picture setting stays as the user has it.
//! The frame rates in the names are goals. On an RTX 5070 the game ran at about
//! 39 to 42 FPS at native 1440p, and lower quality settings gained almost nothing.
use larp_settings_core::{presets::Preset, toml::LmbDoc};

pub const RTX_5060_TI: &str = "native_1440p_5060ti";
pub const RTX_5070: &str = "native_1440p_5070";
pub const RTX_5070_100: &str = "smooth_1440p_5070";
/// Template name and the label of its button on Home, in library order.
pub const MODES: [(&str, &str); 3] = [
    (RTX_5060_TI, "5060 Ti · 1440p native 60"),
    (RTX_5070, "5070 · 1440p native"),
    (RTX_5070_100, "5070 · 1440p 100 (frame gen)"),
];

/// Shared by all modes. Series X, because Series S mode crashes at boot with
/// native rendering (docs/troubleshooting-and-crashes.md, `+0x2219650`).
/// DLSS stays on: with it off the title renders at two thirds of the output size.
const NATIVE: &[(&str, &str, &str)] = &[
    ("meta", "console", "series-x"),
    ("display", "resolution", "2560x1440"),
    ("graphics", "upscaler", "dlss"),
    ("graphics", "upscaler_mode", "native"),
    ("graphics", "rr_mode", "default"),
];

/// Only frames the game draws itself.
const DRAWN: &[(&str, &str, &str)] = &[
    ("graphics", "fg_backend", "off"),
    ("graphics", "fg_multiplier", "off"),
    // Measured on an RTX 5070: 41.5 FPS and steadier frames with Reflex off, 39.5 with it on.
    ("graphics", "latency_mode", "off"),
];

/// No setting draws 100 frames a second on an RTX 5070: even 1280x720 takes about
/// 17 ms a frame. This shows two generated frames after each native one instead.
const GENERATED: &[(&str, &str, &str)] = &[
    ("graphics", "fg_backend", "auto"),
    ("graphics", "fg_multiplier", "3x"),
    ("graphics", "latency_mode", "reflex"),
];

/// Reset to their defaults (no cap, every refresh): a saved cap or sync
/// interval would hold the frame rate under the goal.
const UNCAPPED: &[(&str, &str)] = &[("display", "frame_rate"), ("display", "sync_interval")];

fn mode(name: &str, vram_limit: &str, frames: &[(&str, &str, &str)]) -> Preset {
    let mut doc = LmbDoc::new();
    for &(section, key, value) in NATIVE.iter().chain(frames) {
        doc.set(section, key, value);
    }
    doc.set("graphics", "vram_limit", vram_limit);
    Preset::with_resets(name, doc, UNCAPPED)
}

pub fn presets() -> [Preset; 3] {
    // 8 GB gets the lightest cap there is, to leave Windows some video memory.
    // Frame generation needs video memory of its own, so the 100 FPS mode has a cap
    // too. The game used about 7 of 11 GB on an RTX 5070 without it.
    [
        mode(RTX_5060_TI, "95", DRAWN),
        mode(RTX_5070, "off", DRAWN),
        mode(RTX_5070_100, "90", GENERATED),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use larp_settings_core::{
        presets::{BUILTIN_PRESETS, apply_preset, detect_active_preset},
        registry::REGISTRY,
        toml::LmbValue,
    };

    #[test]
    fn every_mode_renders_native_1440p_and_only_the_100_fps_one_generates_frames() {
        for preset in presets() {
            let get = |section, key| preset.settings.get(section, key).cloned();
            let text = |value: &str| Some(LmbValue::from(value));
            assert_eq!(get("display", "resolution"), text("2560x1440"));
            assert_eq!(get("graphics", "upscaler_mode"), text("native"));
            let (backend, multiplier) = if preset.name == RTX_5070_100 {
                ("auto", "3x")
            } else {
                ("off", "off")
            };
            assert_eq!(get("graphics", "fg_backend"), text(backend));
            assert_eq!(get("graphics", "fg_multiplier"), text(multiplier));
            // Native rendering crashes in Series S mode.
            assert_eq!(get("meta", "console"), text("series-x"));
        }
    }

    #[test]
    fn a_saved_frame_cap_is_removed() {
        for preset in presets() {
            let mut doc = LmbDoc::new();
            doc.set("display", "frame_rate", LmbValue::Int(60));
            doc.set("display", "sync_interval", LmbValue::Int(2));
            doc.set("display", "vsync", LmbValue::Bool(true));
            apply_preset(&mut doc, &preset);
            assert_eq!(doc.get("display", "frame_rate"), None);
            assert_eq!(doc.get("display", "sync_interval"), None);
            assert_eq!(doc.get("display", "vsync"), Some(&LmbValue::Bool(true)));
        }
    }

    #[test]
    fn every_value_is_one_the_engine_accepts() {
        for preset in presets() {
            for section in ["display", "graphics"] {
                for (key, value) in preset.settings.section(section) {
                    let text = value.scalar_text().unwrap();
                    let def = REGISTRY
                        .iter()
                        .find(|def| def.section == section && def.key == key)
                        .unwrap_or_else(|| panic!("{section}.{key} is not a setting"));
                    assert!(def.accepts(&text), "{key} = {text}");
                }
            }
        }
    }

    #[test]
    fn picture_settings_stay_as_the_user_has_them() {
        let own = NATIVE
            .iter()
            .chain(DRAWN)
            .map(|&(section, key, _)| (section, key));
        let own: Vec<_> = own.chain([("graphics", "vram_limit")]).collect();
        for mode in presets() {
            for start in BUILTIN_PRESETS.iter() {
                let mut before = LmbDoc::new();
                apply_preset(&mut before, start);
                before.set("graphics", "view_distance", LmbValue::Float(1.5));
                before.set("raw_block", "tree_quality", "high");
                let mut after = before.clone();
                apply_preset(&mut after, &mode);
                for &(section, key) in &own {
                    before.remove(section, key);
                    after.remove(section, key);
                }
                for section in ["graphics", "raw_block"] {
                    let left: Vec<_> = before.section(section).collect();
                    let kept: Vec<_> = after.section(section).collect();
                    assert_eq!(kept, left, "{} after {}", mode.name, start.name);
                }
            }
        }
    }

    #[test]
    fn the_chosen_mode_is_the_one_shown() {
        let modes = presets();
        let library: Vec<_> = BUILTIN_PRESETS.iter().chain(&modes).cloned().collect();
        for mode in &modes {
            for other in &library {
                let mut doc = LmbDoc::new();
                apply_preset(&mut doc, other);
                apply_preset(&mut doc, mode);
                assert_eq!(detect_active_preset(&doc, &library), mode.name);
                apply_preset(&mut doc, other);
                assert_eq!(detect_active_preset(&doc, &library), other.name);
            }
        }
    }
}

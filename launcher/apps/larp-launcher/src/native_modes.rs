//! LarpBob's native 1440p modes. They are launcher templates, not built-in
//! presets, so the engine, the F10 menu and the five shared presets stay as they are.
//!
//! The frame rates in the names are targets. Nothing here has been measured.
use larp_settings_core::{
    presets::Preset,
    toml::{LmbDoc, LmbValue},
};

pub const RTX_5060_TI: &str = "native_1440p_5060ti";
pub const RTX_5070: &str = "native_1440p_5070";
/// Template name and the label of its button on Home, in library order.
pub const MODES: [(&str, &str); 2] = [
    (RTX_5060_TI, "5060 Ti 8GB · 1440p native · 60 FPS goal"),
    (RTX_5070, "5070 · 1440p native · 100 FPS goal"),
];

/// Shared by both modes. Series X, because Series S mode crashes at boot with
/// native rendering (docs/troubleshooting-and-crashes.md, `+0x2219650`).
const NATIVE: &[(&str, &str, &str)] = &[
    ("meta", "console", "series-x"),
    ("display", "resolution", "2560x1440"),
    ("graphics", "upscaler", "dlss"),
    ("graphics", "upscaler_mode", "native"),
    ("graphics", "rr_mode", "default"),
    ("graphics", "fg_backend", "off"),
    ("graphics", "fg_multiplier", "off"),
    ("graphics", "latency_mode", "reflex_boost"),
    ("graphics", "low_memory", "auto"),
    ("graphics", "rt_ultra", "off"),
    ("graphics", "local_shadow_quality", "low"),
    ("graphics", "soft_shadows", "low"),
    ("graphics", "volumetrics_quality", "low"),
    ("raw_block", "global_illumination_quality", "low"),
    ("raw_block", "mirror_quality", "low"),
    ("raw_block", "particle_lighting_quality", "low"),
    ("raw_block", "bvh_quality", "low"),
    ("raw_block", "rt_directional_shadows", "low"),
    ("raw_block", "rt_local_shadows", "low"),
    ("raw_block", "rt_lod_light_shadows", "off"),
    ("raw_block", "rt_dynamic_shadows", "off"),
    ("raw_block", "shadow_grass_shadows", "low"),
    ("raw_block", "volumetrics_lighting_quality", "low"),
    ("raw_block", "volumetrics_raymarch_quality", "low"),
    (
        "raw_block",
        "volumetrics_raymarch_resolution_unclamped",
        "off",
    ),
    ("raw_block", "water_lighting_quality", "low"),
    ("raw_block", "water_simulation_quality", "low"),
];

/// 8 GB: hold video memory back as Low-Spec 8GB does.
const FOR_5060_TI: &[(&str, &str, &str)] = &[
    ("graphics", "vram_limit", "85"),
    ("graphics", "directional_shadow_quality", "medium"),
    ("graphics", "reflection_quality", "medium"),
    ("graphics", "water_quality", "medium"),
    ("raw_block", "lighting_quality", "medium"),
    ("raw_block", "tree_quality", "medium"),
    ("raw_block", "ssro_sample_count", "2"),
];

/// 100 FPS asks for more than the faster card gives, so this mode is lighter,
/// and draws fewer distant objects to spare the processor too.
const FOR_5070: &[(&str, &str, &str)] = &[
    ("graphics", "vram_limit", "off"),
    ("graphics", "directional_shadow_quality", "low"),
    ("graphics", "reflection_quality", "low"),
    ("graphics", "water_quality", "low"),
    ("graphics", "lod_scale", "0.75"),
    ("raw_block", "lighting_quality", "low"),
    ("raw_block", "tree_quality", "low"),
    ("raw_block", "grass_lod", "0.5"),
    ("raw_block", "ssro_sample_count", "1"),
    ("raw_block", "vehicle_hd_count", "1"),
];

/// Reset to their defaults (no cap, every refresh): a saved cap or sync
/// interval would hold the frame rate under the goal.
const UNCAPPED: &[(&str, &str)] = &[("display", "frame_rate"), ("display", "sync_interval")];

fn mode(name: &str, own: &[(&str, &str, &str)], stream_budget: i64, view_distance: f64) -> Preset {
    let mut doc = LmbDoc::new();
    for &(section, key, value) in NATIVE.iter().chain(own) {
        doc.set(section, key, value);
    }
    doc.set("graphics", "ray_reconstruction", LmbValue::Bool(false));
    doc.set("graphics", "rt_gi_ultra", LmbValue::Bool(false));
    doc.set("graphics", "tree_tessellation", LmbValue::Bool(false));
    doc.set("graphics", "stream_budget", LmbValue::Int(stream_budget));
    doc.set("graphics", "view_distance", LmbValue::Float(view_distance));
    Preset::owning_quality(name, doc, UNCAPPED)
}

pub fn presets() -> [Preset; 2] {
    [
        mode(RTX_5060_TI, FOR_5060_TI, 3200, 1.0),
        mode(RTX_5070, FOR_5070, 0, 0.75),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use larp_settings_core::{
        presets::{BUILTIN_PRESETS, apply_preset, detect_active_preset},
        registry::{BlockKind, RAW_BLOCK_REGISTRY, REGISTRY},
    };

    #[test]
    fn both_modes_render_1440p_without_upscaling_or_generated_frames() {
        for preset in presets() {
            let get = |section, key| preset.settings.get(section, key).cloned();
            let text = |value: &str| Some(LmbValue::from(value));
            assert_eq!(get("display", "resolution"), text("2560x1440"));
            assert_eq!(get("graphics", "upscaler_mode"), text("native"));
            assert_eq!(get("graphics", "fg_backend"), text("off"));
            assert_eq!(get("graphics", "fg_multiplier"), text("off"));
            assert_eq!(
                get("graphics", "ray_reconstruction"),
                Some(LmbValue::Bool(false))
            );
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
            let entries = ["display", "graphics", "raw_block"]
                .into_iter()
                .flat_map(|s| {
                    let entries = preset.settings.section(s);
                    entries.map(move |(key, value)| (s, key, value))
                });
            for (section, key, value) in entries {
                let text = value.scalar_text().unwrap();
                if section == "raw_block" {
                    let raw = RAW_BLOCK_REGISTRY.iter().find(|raw| raw.key == key);
                    let raw = raw.unwrap_or_else(|| panic!("{key} is not a raw key"));
                    assert!(
                        raw.kind == BlockKind::Bool || raw.choices.iter().any(|c| c.text == text),
                        "{key} = {text}"
                    );
                } else {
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
    fn switching_between_modes_and_presets_leaves_no_quality_setting_behind() {
        let modes = presets();
        for mode in &modes {
            for other in BUILTIN_PRESETS.iter().chain(&modes) {
                let mut fresh = LmbDoc::new();
                apply_preset(&mut fresh, mode);
                let mut switched = LmbDoc::new();
                apply_preset(&mut switched, other);
                apply_preset(&mut switched, mode);
                assert_eq!(switched, fresh, "{} after {}", mode.name, other.name);
                assert_eq!(detect_active_preset(&switched, &modes), mode.name);
                apply_preset(&mut switched, other);
                let library: Vec<_> = BUILTIN_PRESETS.iter().chain(&modes).cloned().collect();
                assert_eq!(detect_active_preset(&switched, &library), other.name);
            }
        }
    }
}

//! Flag catalog. Only flags on Roblox's FFlag allowlist (Sep 2025) that Sober honours:
//! https://devforum.roblox.com/t/allowlist-for-local-client-configuration-via-fast-flags/3966569
//! Windows-only allowlisted flags (D3D11, Alt+Enter, DPI scale) are left out.

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Val {
    Bool(bool),
    Int(i64),
}

pub struct Tweak {
    pub id: &'static str,
    pub name: &'static str,
    pub category: &'static str,
    pub desc: &'static str,
    /// 1..=3, shown as stars. Higher = bigger FPS win.
    pub perf: u8,
    pub flags: &'static [(&'static str, Val)],
}

use Val::*;

/// Ordered best first: stable and big FPS win at the top.
pub const TWEAKS: &[Tweak] = &[
    Tweak {
        id: "low_textures",
        name: "Lowest texture quality",
        category: "Textures",
        desc: "Smallest textures. Big VRAM saving, also prevents OutOfMemory crashes on Sober.",
        perf: 3,
        flags: &[("DFFlagTextureQualityOverrideEnabled", Bool(true)), ("DFIntTextureQualityOverride", Int(0))],
    },
    Tweak {
        id: "no_grass",
        name: "No grass",
        category: "Environment",
        desc: "Stops terrain grass from rendering.",
        perf: 3,
        flags: &[("FIntFRMMaxGrassDistance", Int(0)), ("FIntFRMMinGrassDistance", Int(0))],
    },
    Tweak {
        id: "low_geometry",
        name: "Low geometry detail",
        category: "Geometry",
        desc: "Unions/CSG switch to simpler meshes closer to the camera.",
        perf: 3,
        flags: &[
            ("DFIntCSGLevelOfDetailSwitchingDistance", Int(100)),
            ("DFIntCSGLevelOfDetailSwitchingDistanceL12", Int(75)),
            ("DFIntCSGLevelOfDetailSwitchingDistanceL23", Int(100)),
            ("DFIntCSGLevelOfDetailSwitchingDistanceL34", Int(150)),
        ],
    },
    Tweak {
        id: "lowest_quality",
        name: "Force lowest graphics level",
        category: "Rendering",
        desc: "Locks graphics quality to level 1. The in-game slider stops working.",
        perf: 3,
        flags: &[("DFIntDebugFRMQualityLevelOverride", Int(1))],
    },
    Tweak {
        id: "no_msaa",
        name: "No anti-aliasing",
        category: "Rendering",
        desc: "Forces 1 MSAA sample (off).",
        perf: 2,
        flags: &[("FIntDebugForceMSAASamples", Int(1))],
    },
    Tweak {
        id: "gray_sky",
        name: "No sky (gray)",
        category: "Environment",
        desc: "Replaces the skybox with flat gray, no stars.",
        perf: 1,
        flags: &[("FFlagDebugSkyGray", Bool(true))],
    },
    Tweak {
        id: "still_grass",
        name: "Still grass",
        category: "Environment",
        desc: "Grass does not sway.",
        perf: 1,
        flags: &[("FIntGrassMovementReducedMotionFactor", Int(0))],
    },
    Tweak {
        id: "pause_voxelizer",
        name: "Freeze voxel lighting",
        category: "Rendering",
        desc: "Stops lighting updates. Faster, but lighting can look wrong when the map changes.",
        perf: 2,
        flags: &[("DFFlagDebugPauseVoxelizer", Bool(true))],
    },
    // Quality side, for the Quality preset. Texture 3 is skipped: OutOfMemory crashes on Sober.
    Tweak {
        id: "high_textures",
        name: "High texture quality",
        category: "Quality",
        desc: "Texture level 2 (level 3 crashes Sober on many GPUs).",
        perf: 0,
        flags: &[("DFFlagTextureQualityOverrideEnabled", Bool(true)), ("DFIntTextureQualityOverride", Int(2))],
    },
    Tweak {
        id: "msaa4",
        name: "4x anti-aliasing",
        category: "Quality",
        desc: "Smoother edges, costs GPU time.",
        perf: 0,
        flags: &[("FIntDebugForceMSAASamples", Int(4))],
    },
];

pub const CATEGORIES: &[&str] = &["Textures", "Environment", "Geometry", "Rendering", "Quality"];

pub struct Preset {
    pub name: &'static str,
    pub tweaks: &'static [&'static str],
    /// Sober's own `graphics_optimization_mode`.
    pub sober_mode: &'static str,
}

pub const PRESETS: &[Preset] = &[
    Preset {
        name: "Performance",
        tweaks: &["low_textures", "no_grass", "low_geometry", "lowest_quality", "no_msaa", "gray_sky", "still_grass", "pause_voxelizer"],
        sober_mode: "performance",
    },
    Preset { name: "Balanced", tweaks: &["no_grass", "low_geometry", "still_grass"], sober_mode: "balanced" },
    Preset { name: "Quality", tweaks: &["high_textures", "msaa4"], sober_mode: "quality" },
];

pub fn find(id: &str) -> Option<&'static Tweak> {
    TWEAKS.iter().find(|t| t.id == id)
}

/// Tweaks that set at least one of the same flags (can't be on together).
pub fn conflicts(a: &Tweak, b: &Tweak) -> bool {
    a.id != b.id && a.flags.iter().any(|(k, _)| b.flags.iter().any(|(k2, _)| k == k2))
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALLOWLIST: &[&str] = &[
        "DFIntCSGLevelOfDetailSwitchingDistance", "DFIntCSGLevelOfDetailSwitchingDistanceL12",
        "DFIntCSGLevelOfDetailSwitchingDistanceL23", "DFIntCSGLevelOfDetailSwitchingDistanceL34",
        "FFlagHandleAltEnterFullscreenManually", "DFFlagTextureQualityOverrideEnabled",
        "DFIntTextureQualityOverride", "FIntDebugForceMSAASamples", "DFFlagDisableDPIScale",
        "FFlagDebugGraphicsPreferD3D11", "FFlagDebugSkyGray", "DFFlagDebugPauseVoxelizer",
        "DFIntDebugFRMQualityLevelOverride", "FIntFRMMaxGrassDistance", "FIntFRMMinGrassDistance",
        "FFlagDebugGraphicsPreferVulkan", "FFlagDebugGraphicsPreferOpenGL", "FIntGrassMovementReducedMotionFactor",
    ];

    #[test]
    fn catalog_is_consistent() {
        for (i, t) in TWEAKS.iter().enumerate() {
            assert!(CATEGORIES.contains(&t.category), "{}", t.id);
            assert!(TWEAKS[..i].iter().all(|o| o.id != t.id), "duplicate {}", t.id);
            for (k, _) in t.flags {
                assert!(ALLOWLIST.contains(k), "{k} is not allowlisted");
            }
        }
        for p in PRESETS {
            for id in p.tweaks {
                let t = find(id).unwrap();
                assert!(p.tweaks.iter().all(|o| !conflicts(t, find(o).unwrap())), "{} conflicts in {}", id, p.name);
            }
        }
    }
}

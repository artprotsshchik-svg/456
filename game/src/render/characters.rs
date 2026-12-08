//! Персонаж игрока, экипировка (инструменты/рюкзаки/маски/пояса/гварды/ботинки),
//! 27 видов пчёл роя, стена улья с сотами, 9 полевых мобов, 7 боссов, Robo- и Ant-мобы
//! (`src/game/render/characters.ts` L1–2543 → Bevy 3D гибридный рендер).

use std::collections::hash_map::DefaultHasher;
use std::collections::{HashMap, HashSet};
use std::hash::{Hash, Hasher};

use bevy::asset::RenderAssetUsages;
use bevy::gltf::GltfAssetLabel;
use bevy::image::{Image, ImageSampler, ImageSamplerDescriptor};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, Face, TextureDimension, TextureFormat};
use roymed_core::catalog::GameCatalog;
use roymed_core::engine::{
    get_hive_cell_3d_position, BeeActor, BeeState, WORLD_HIVE_WALL_FRONT_OFFSET_Y,
};
use roymed_core::i18n::{boss_name, mob_name, pick};
use roymed_core::logic::{
    format_num, get_active_buff_stacks, get_backpack, get_backpack_capacity, get_current_tool,
    get_hive_slot_map, resolve_equipped_guards,
};
use roymed_core::types::{
    AntMobVariantKind, BackpackId, BeeSpecies, BeeSpeciesId, BeltId, BootsId, BossKind, BuffId,
    GamePhase, GuardId, MaskId, MobKind, RarityTier, RoboMobKind, ToolId,
};

use crate::app::{PendingRenderEvents, RobloxControlsState, SimEngineResource};
use crate::theme::{parse_theme_color_or, GraphicsSettings, HIVE_ZONE_RADIUS, THEME};

use super::mesh_builder::{
    create_roblox_metal_texture, create_roblox_smooth_plastic_texture,
    create_roblox_stud_plastic_texture, ColorMeshBuilder,
};
use super::types::{sim_to_world_xz, BillboardSprite, GameUpdateSet, MainWorldCameraMarker, SIM_TO_WORLD};

const INK_DARK: Color = Color::srgb_u8(0x23, 0x17, 0x0F);
const WORLD_HIVE_COLS: usize = 5;
const WORLD_HIVE_CELL_X: f32 = 64.0;
const WORLD_HIVE_HEX_R: f32 = 32.0;

#[inline]
fn is_large_mob(kind: MobKind) -> bool {
    matches!(
        kind,
        MobKind::Werewolf
            | MobKind::Mantis
            | MobKind::Spider
            | MobKind::Scorpion
            | MobKind::CaveMonster
            | MobKind::MiniCrab
    )
}

#[inline]
fn darken(c: Color, factor: f32) -> Color {
    let s = Srgba::from(c);
    Color::srgba(
        (s.red * factor).clamp(0.0, 1.0),
        (s.green * factor).clamp(0.0, 1.0),
        (s.blue * factor).clamp(0.0, 1.0),
        s.alpha,
    )
}

/// Экранная точка клика по значку `(i)` над мобом/боссом (`EntityInfoHotspot`).
#[derive(Debug, Clone, PartialEq)]
pub struct EntityInfoHotspot {
    pub x: f64,
    pub y: f64,
    pub r: f64,
    pub kind_label: String,
    pub is_boss: bool,
    pub level: u32,
}

#[derive(Resource, Default)]
pub struct EntityHotspotRegistry {
    pub frame_hotspots: Vec<EntityInfoHotspot>,
}

/// Относительный путь к `.glb`-модели инструмента для `AssetServer`.
pub fn tool_model_asset_path(id: ToolId) -> &'static str {
    match id {
        ToolId::Scoop => "models/tool_scoop.glb",
        ToolId::Rake => "models/tool_rake.glb",
        ToolId::Clippers => "models/tool_clippers.glb",
        ToolId::Magnet => "models/tool_magnet.glb",
        ToolId::Vacuum => "models/tool_vacuum.glb",
        ToolId::SuperScooper => "models/tool_super_scooper.glb",
        ToolId::Pulsar => "models/tool_pulsar.glb",
        ToolId::ElectroMagnet => "models/tool_electro_magnet.glb",
        ToolId::HoneyDipper => "models/tool_honey_dipper.glb",
        ToolId::BubbleWand => "models/tool_bubble_wand.glb",
        ToolId::Scythe => "models/tool_scythe.glb",
        ToolId::PorcelainDipper => "models/tool_porcelain_dipper.glb",
        ToolId::PetalWand => "models/tool_petal_wand.glb",
        ToolId::TidePopper => "models/tool_tide_popper.glb",
        ToolId::DarkScythe => "models/tool_dark_scythe.glb",
        ToolId::Gummyballer => "models/tool_gummyballer.glb",
    }
}

/// Относительный путь к `.glb`-модели рюкзака для `AssetServer`.
pub fn backpack_model_asset_path(id: BackpackId) -> &'static str {
    match id {
        BackpackId::Pouch => "models/backpack_pouch.glb",
        BackpackId::Jar => "models/backpack_jar.glb",
        BackpackId::Backpack => "models/backpack_backpack.glb",
        BackpackId::Canister => "models/backpack_canister.glb",
        BackpackId::MegaJug => "models/backpack_mega_jug.glb",
        BackpackId::Compressor => "models/backpack_compressor.glb",
        BackpackId::EliteBarrel => "models/backpack_elite_barrel.glb",
        BackpackId::PortOHive => "models/backpack_port_o_hive.glb",
        BackpackId::PorcelainPortOHive => "models/backpack_porcelain_port_o_hive.glb",
        BackpackId::CoconutCanister => "models/backpack_coconut_canister.glb",
    }
}

/// Относительный путь к `.glb`-модели босса для `AssetServer`.
pub fn boss_model_asset_path(kind: BossKind) -> &'static str {
    match kind {
        BossKind::KingBeetle => "models/boss_king_beetle.glb",
        BossKind::TunnelGolem => "models/boss_tunnel_golem.glb",
        BossKind::StumpSnail => "models/boss_stump_snail.glb",
        BossKind::CoconutCrab => "models/boss_coconut_crab.glb",
        BossKind::MondoChick => "models/boss_mondo_chick.glb",
    }
}

/// Относительный путь к `.glb`-модели полевого моба для `AssetServer`.
pub fn mob_model_asset_path(kind: MobKind) -> &'static str {
    match kind {
        MobKind::Ladybug => "models/mob_ladybug.glb",
        MobKind::RhinoBeetle => "models/mob_rhino_beetle.glb",
        MobKind::Spider => "models/mob_spider.glb",
        MobKind::Mantis => "models/mob_mantis.glb",
        MobKind::Scorpion => "models/mob_scorpion.glb",
        MobKind::Werewolf => "models/mob_werewolf.glb",
        MobKind::Ant => "models/mob_ant.glb",
        MobKind::CaveMonster => "models/mob_cave_monster.glb",
        MobKind::MiniCrab => "models/mob_mini_crab.glb",
    }
}

/// Относительный путь к `.glb`-модели Robo-моба для `AssetServer`.
pub fn robo_mob_model_asset_path(kind: RoboMobKind) -> &'static str {
    match kind {
        RoboMobKind::Cogmower => "models/robo_cogmower.glb",
        RoboMobKind::GoldenCogmower => "models/robo_golden_cogmower.glb",
        RoboMobKind::Mechsquito => "models/robo_mechsquito.glb",
        RoboMobKind::MegaMechsquito => "models/robo_mega_mechsquito.glb",
    }
}

/// Относительный путь к `.glb`-модели Ant-моба для `AssetServer`.
pub fn ant_mob_model_asset_path(kind: AntMobVariantKind) -> &'static str {
    match kind {
        AntMobVariantKind::WorkerAnt => "models/ant_worker.glb",
        AntMobVariantKind::ArmyAnt => "models/ant_army.glb",
        AntMobVariantKind::FireAnt => "models/ant_fire.glb",
        AntMobVariantKind::FlyingAnt => "models/ant_flying.glb",
        AntMobVariantKind::GiantAnt => "models/ant_giant.glb",
    }
}

/// Относительный путь к `.glb`-модели маски игрока для `AssetServer`.
pub fn mask_model_asset_path(id: MaskId) -> &'static str {
    match id {
        MaskId::HoneyMask => "models/mask_honey.glb",
        MaskId::FireMask => "models/mask_fire.glb",
        MaskId::BubbleMask => "models/mask_bubble.glb",
        MaskId::GummyMask => "models/mask_gummy.glb",
        MaskId::DemonMask => "models/mask_demon.glb",
        MaskId::DiamondMask => "models/mask_diamond.glb",
    }
}

/// Относительный путь к `.glb`-модели сапог игрока для `AssetServer`.
pub fn boots_model_asset_path(id: BootsId) -> &'static str {
    match id {
        BootsId::BeekeepersBoots => "models/boots_beekeepers.glb",
        BootsId::HikingBoots => "models/boots_hiking.glb",
        BootsId::FlameTreads => "models/boots_flame.glb",
        BootsId::BubbleTreads => "models/boots_bubble.glb",
        BootsId::CoconutClogs => "models/boots_coconut.glb",
        BootsId::GummyBoots => "models/boots_gummy.glb",
    }
}

/// Относительный путь к `.glb`-модели пояса игрока для `AssetServer`.
pub fn belt_model_asset_path(id: BeltId) -> &'static str {
    match id {
        BeltId::MondoBelt => "models/belt_mondo.glb",
        BeltId::HoneycombBelt => "models/belt_honeycomb.glb",
        BeltId::FlameBelt => "models/belt_flame.glb",
        BeltId::TideBelt => "models/belt_tide.glb",
        BeltId::PetalBelt => "models/belt_petal.glb",
        BeltId::CoconutBelt => "models/belt_coconut.glb",
    }
}

/// Относительный путь к `.glb`-модели наплечника (гварда) игрока для `AssetServer`.
pub fn guard_model_asset_path(id: GuardId) -> &'static str {
    match id {
        GuardId::BraveLeftGuard => "models/guard_brave_left.glb",
        GuardId::BraveGuard => "models/guard_brave.glb",
        GuardId::BuckoGuard => "models/guard_bucko.glb",
        GuardId::RubyLeftGuard => "models/guard_ruby_left.glb",
        GuardId::SilkLeftGuard => "models/guard_silk_left.glb",
        GuardId::RileyGuard => "models/guard_riley.glb",
        GuardId::AquaRightGuard => "models/guard_aqua_right.glb",
        GuardId::HoneyRightGuard => "models/guard_honey_right.glb",
        GuardId::CobaltGuard => "models/guard_cobalt.glb",
        GuardId::CrimsonGuard => "models/guard_crimson.glb",
        GuardId::PetalLeftGuard => "models/guard_petal_left.glb",
        GuardId::GummyRightGuard => "models/guard_gummy_right.glb",
    }
}

/// Строит чистый low-poly 3D-меш инструмента игрока из базовых геометрических примитивов
/// (цилиндр, куб, конус, сфера) в локальных координатах руки (вдоль `+Y`).
pub fn build_equipped_tool_mesh(catalog: &GameCatalog, tool_id: ToolId) -> Mesh {
    let mut mb = ColorMeshBuilder::new();
    let s = SIM_TO_WORLD;
    let tool = catalog.tool_by_id.get(&tool_id);
    let body_col = tool
        .map(|t| parse_theme_color_or(&t.color, THEME.ui.amber_warm))
        .unwrap_or(THEME.ui.amber_warm);
    let handle_col = tool
        .map(|t| parse_theme_color_or(&t.handle_color, Color::srgb_u8(0x92, 0x40, 0x0E)))
        .unwrap_or(Color::srgb_u8(0x92, 0x40, 0x0E));

    // Базовая прямая рукоять-цилиндр, муфта и куб кисти руки
    mb.push_tapered_cylinder(Vec2::ZERO, 0.0, 26.0 * s, 2.3 * s, 2.1 * s, 12, handle_col, true);
    mb.push_tapered_cylinder(Vec2::ZERO, -1.5 * s, 0.4 * s, 3.0 * s, 2.6 * s, 10, darken(handle_col, 0.78), true);
    mb.push_tapered_cylinder(Vec2::ZERO, 22.0 * s, 24.4 * s, 3.0 * s, 3.0 * s, 12, THEME.characters.brass_trim, true);
    mb.push_box(Vec3::new(0.0, 5.2 * s, 0.0), Vec3::new(6.8 * s, 6.2 * s, 6.8 * s), THEME.characters.player_skin);

    match tool_id {
        ToolId::Scoop | ToolId::SuperScooper => {
            let w = if tool_id == ToolId::SuperScooper { 16.5 * s } else { 12.8 * s };
            let h = if tool_id == ToolId::SuperScooper { 14.5 * s } else { 11.2 * s };
            mb.push_box(Vec3::new(0.0, 31.0 * s, 0.0), Vec3::new(w, h, 3.4 * s), body_col);
            mb.push_box(Vec3::new(0.0, 31.0 * s, 2.2 * s), Vec3::new(w * 0.84, h * 0.78, 1.4 * s), darken(body_col, 0.76));
            mb.push_box(Vec3::new(0.0, 25.0 * s, 0.0), Vec3::new(6.0 * s, 3.6 * s, 4.6 * s), THEME.characters.metal_trim);
            if tool_id == ToolId::SuperScooper {
                mb.push_box(Vec3::new(0.0, 37.8 * s, 0.0), Vec3::new(w * 1.04, 2.4 * s, 4.2 * s), THEME.characters.brass_trim);
            }
        }
        ToolId::Rake => {
            mb.push_box(Vec3::new(0.0, 27.0 * s, 0.0), Vec3::new(28.0 * s, 4.4 * s, 4.6 * s), body_col);
            for t in [-11.0_f32, -5.5, 0.0, 5.5, 11.0] {
                mb.push_tapered_cylinder(Vec2::new(t * s, 1.2 * s), 28.5 * s, 38.5 * s, 1.5 * s, 0.45 * s, 8, THEME.characters.metal_trim, true);
            }
        }
        ToolId::Clippers => {
            mb.push_tapered_cylinder(Vec2::ZERO, 24.0 * s, 27.0 * s, 3.8 * s, 3.8 * s, 12, THEME.characters.brass_trim, true);
            for side in [-1.0_f32, 1.0] {
                mb.push_box(Vec3::new(side * 4.4 * s, 21.5 * s, 0.0), Vec3::new(4.2 * s, 4.2 * s, 2.4 * s), THEME.characters.brass_trim);
                mb.push_box(Vec3::new(side * 4.2 * s, 32.5 * s, 0.0), Vec3::new(4.0 * s, 12.0 * s, 1.8 * s), body_col);
                mb.push_tapered_cylinder(Vec2::new(side * 3.8 * s, 0.0), 38.0 * s, 43.5 * s, 1.9 * s, 0.35 * s, 8, Color::srgb_u8(0xF8, 0xFA, 0xFC), true);
            }
        }
        ToolId::Magnet | ToolId::ElectroMagnet => {
            let span = if tool_id == ToolId::ElectroMagnet { 15.6 * s } else { 13.6 * s };
            let is_electro = tool_id == ToolId::ElectroMagnet;
            let tip_col = if is_electro {
                Color::srgb_u8(0xFA, 0xCC, 0x15)
            } else {
                THEME.characters.magnet_tips
            };
            // Изогнутая U-образная подкова магнита через тороидальную дугу в плоскости XY
            mb.push_tapered_cylinder(Vec2::ZERO, 22.0 * s, 26.5 * s, 3.6 * s, 4.4 * s, 12, THEME.characters.metal_trim, true);
            mb.push_torus_arc(
                Vec3::new(0.0, 29.5 * s, 0.0),
                span * 0.5,
                2.7 * s,
                0.0,
                std::f32::consts::PI,
                14,
                8,
                0.0,
                std::f32::consts::FRAC_PI_2,
                0.0,
                body_col,
            );
            for side in [-1.0_f32, 1.0] {
                let arm_x = side * span * 0.5;
                mb.push_tapered_cylinder(Vec2::new(arm_x, 0.0), 22.5 * s, 29.8 * s, 2.75 * s, 2.75 * s, 10, body_col, true);
                mb.push_beveled_box(Vec3::new(arm_x, 20.4 * s, 0.0), Vec3::new(5.8 * s, 4.6 * s, 5.8 * s), 0.7 * s, tip_col);
                if is_electro {
                    for cy in [23.8 * s, 26.4 * s, 29.0 * s] {
                        mb.push_ring_band(Vec3::new(arm_x, cy, 0.0), 2.7 * s, 3.85 * s, 1.4 * s, 10, THEME.characters.copper_coil);
                    }
                }
            }
            if is_electro {
                mb.push_capsule_segment(
                    Vec3::new(-span * 0.42, 20.4 * s, 0.0),
                    Vec3::new(0.0, 21.8 * s, 0.9 * s),
                    0.9 * s,
                    1.15 * s,
                    6,
                    THEME.characters.crystal_cyan,
                );
                mb.push_capsule_segment(
                    Vec3::new(0.0, 21.8 * s, 0.9 * s),
                    Vec3::new(span * 0.42, 20.4 * s, 0.0),
                    1.15 * s,
                    0.9 * s,
                    6,
                    Color::WHITE,
                );
            }
        }
        ToolId::Vacuum => {
            mb.push_tapered_cylinder(Vec2::ZERO, 17.0 * s, 27.5 * s, 6.4 * s, 6.4 * s, 14, body_col, true);
            mb.push_tapered_cylinder(Vec2::ZERO, 27.5 * s, 39.5 * s, 5.8 * s, 11.2 * s, 14, THEME.characters.vacuum_nozzle, true);
            mb.push_ring_band(Vec3::new(0.0, 22.0 * s, 0.0), 6.2 * s, 7.2 * s, 2.0 * s, 14, THEME.characters.metal_trim);
            mb.push_ring_band(Vec3::new(0.0, 39.2 * s, 0.0), 9.6 * s, 12.0 * s, 1.8 * s, 14, THEME.characters.brass_trim);
        }
        ToolId::Pulsar => {
            mb.push_beveled_box(Vec3::new(0.0, 30.0 * s, 0.0), Vec3::splat(11.4 * s), 1.6 * s, body_col);
            mb.push_ring_band(Vec3::new(0.0, 30.0 * s, 0.0), 10.2 * s, 12.8 * s, 2.2 * s, 16, Color::WHITE);
            mb.push_ring_band(Vec3::new(0.0, 34.8 * s, 0.0), 7.2 * s, 9.4 * s, 1.7 * s, 14, THEME.characters.crystal_cyan);
            mb.push_faceted_gem(Vec3::new(0.0, 39.5 * s, 0.0), 4.6 * s, 9.2 * s, 6, Color::srgb_u8(0xFE, 0xF0, 0x8A), THEME.characters.crystal_cyan);
        }
        ToolId::HoneyDipper | ToolId::PorcelainDipper => {
            let is_porcelain = tool_id == ToolId::PorcelainDipper;
            let groove = if is_porcelain {
                Color::srgb_u8(0xCB, 0xD5, 0xE1)
            } else {
                THEME.characters.leather_light
            };
            let honey = THEME.world.hive_honey;
            mb.push_tapered_cylinder(Vec2::ZERO, 20.5 * s, 23.0 * s, 3.8 * s, 5.6 * s, 12, THEME.characters.brass_trim, true);
            mb.push_tapered_cylinder(Vec2::ZERO, 22.5 * s, 37.5 * s, 7.6 * s, 7.6 * s, 14, body_col, true);
            for gy in [24.0 * s, 27.5 * s, 31.0 * s, 34.5 * s] {
                mb.push_ring_band(Vec3::new(0.0, gy, 0.0), 7.4 * s, 9.8 * s, 1.7 * s, 14, groove);
            }
            mb.push_dome(Vec3::new(0.0, 37.3 * s, 0.0), Vec3::new(8.2 * s, 4.4 * s, 8.2 * s), 0.0, 0.0, 0.0, 3, 12, body_col);
            // Стекающая золотая капля мёда с бокового ребра черпака
            mb.push_capsule_segment(Vec3::new(7.4 * s, 31.0 * s, 3.4 * s), Vec3::new(8.6 * s, 22.0 * s, 4.2 * s), 1.6 * s, 0.9 * s, 8, honey);
            mb.push_oriented_ellipsoid(Vec3::new(8.7 * s, 20.4 * s, 4.2 * s), Vec3::new(2.2 * s, 2.8 * s, 2.2 * s), 0.0, 0.0, 0.0, 2, 8, honey);
            if is_porcelain {
                mb.push_ring_band(Vec3::new(0.0, 31.0 * s, 0.0), 8.2 * s, 10.2 * s, 1.4 * s, 14, THEME.characters.brass_trim);
            }
        }
        ToolId::BubbleWand => {
            mb.push_tapered_cylinder(Vec2::ZERO, 21.0 * s, 25.0 * s, 3.2 * s, 4.4 * s, 10, THEME.characters.brass_trim, true);
            mb.push_torus_arc(
                Vec3::new(0.0, 32.8 * s, 0.0),
                8.4 * s,
                1.75 * s,
                0.0,
                std::f32::consts::TAU,
                18,
                7,
                0.0,
                std::f32::consts::FRAC_PI_2,
                0.0,
                body_col,
            );
            mb.push_oriented_ellipsoid(Vec3::new(0.0, 32.8 * s, 0.0), Vec3::new(7.2 * s, 7.2 * s, 1.0 * s), 0.0, 0.0, 0.0, 3, 12, THEME.characters.bee_bubble_tint);
            for (bx, by, bz, br) in [
                (10.0 * s, 40.5 * s, 1.6 * s, 2.6 * s),
                (-9.0 * s, 26.8 * s, 1.4 * s, 2.0 * s),
                (4.2 * s, 43.8 * s, -1.2 * s, 1.5 * s),
            ] {
                mb.push_oriented_ellipsoid(Vec3::new(bx, by, bz), Vec3::splat(br), 0.0, 0.0, 0.0, 3, 10, Color::srgb_u8(0xE0, 0xF2, 0xFE));
            }
        }
        ToolId::Scythe | ToolId::DarkScythe => {
            let is_dark = tool_id == ToolId::DarkScythe;
            let collar = if is_dark {
                THEME.characters.brass_trim
            } else {
                Color::srgb_u8(0x47, 0x55, 0x69)
            };
            let edge = if is_dark {
                Color::srgb_u8(0xFD, 0xA4, 0xAF)
            } else {
                Color::srgb_u8(0xFE, 0xF0, 0x8A)
            };
            mb.push_tapered_cylinder(Vec2::ZERO, 23.0 * s, 27.5 * s, 4.2 * s, 4.8 * s, 10, collar, true);
            mb.push_faceted_gem(Vec3::new(0.0, 29.8 * s, 0.0), 4.0 * s, 6.2 * s, 6, edge, body_col);
            // Изогнутый многосегментный серп с обухом и острым лезвием
            mb.push_rotated_box(Vec3::new(6.8 * s, 27.2 * s, 0.0), Vec3::new(14.5 * s, 4.8 * s, 2.5 * s), 0.0, 0.14, body_col);
            mb.push_rotated_box(Vec3::new(16.8 * s, 26.8 * s, 0.0), Vec3::new(10.5 * s, 4.0 * s, 2.2 * s), 0.0, -0.32, body_col);
            mb.push_capsule_segment(
                Vec3::new(20.6 * s, 25.0 * s, 0.0),
                Vec3::new(23.5 * s, 12.2 * s, 0.0),
                2.1 * s,
                0.35 * s,
                8,
                edge,
            );
            mb.push_rotated_box(Vec3::new(11.0 * s, 29.8 * s, 0.0), Vec3::new(14.8 * s, 1.5 * s, 2.8 * s), 0.0, 0.14, edge);
        }
        ToolId::PetalWand => {
            mb.push_tapered_cylinder(Vec2::ZERO, 21.0 * s, 27.5 * s, 3.2 * s, 5.2 * s, 10, THEME.characters.brass_trim, true);
            let p_tip = ColorMeshBuilder::mix_color(body_col, Color::WHITE, 0.42);
            for i in 0..5usize {
                let a = (i as f32) * std::f32::consts::TAU / 5.0;
                mb.push_rotated_box(
                    Vec3::new(a.cos() * 7.8 * s, 31.2 * s + a.sin() * 7.4 * s, 0.0),
                    Vec3::new(8.2 * s, 5.6 * s, 2.4 * s),
                    0.0,
                    a,
                    if i % 2 == 0 { body_col } else { p_tip },
                );
                mb.push_oriented_ellipsoid(
                    Vec3::new(a.cos() * 10.6 * s, 31.2 * s + a.sin() * 10.0 * s, 0.0),
                    Vec3::new(3.4 * s, 3.4 * s, 1.5 * s),
                    0.0,
                    0.0,
                    0.0,
                    2,
                    8,
                    p_tip,
                );
            }
            mb.push_faceted_gem(Vec3::new(0.0, 31.2 * s, 0.0), 4.8 * s, 6.4 * s, 6, Color::srgb_u8(0xFE, 0xF0, 0x8A), Color::srgb_u8(0xF5, 0x9E, 0x0B));
        }
        ToolId::TidePopper => {
            mb.push_tapered_cylinder(Vec2::ZERO, 22.0 * s, 26.0 * s, 3.4 * s, 5.4 * s, 12, THEME.characters.brass_trim, true);
            mb.push_beveled_box(Vec3::new(0.0, 28.0 * s, 0.0), Vec3::new(19.2 * s, 6.2 * s, 6.2 * s), 1.2 * s, body_col);
            mb.push_faceted_gem(Vec3::new(0.0, 28.0 * s, 3.2 * s), 3.6 * s, 5.8 * s, 6, Color::srgb_u8(0xE0, 0xF2, 0xFE), THEME.characters.crystal_cyan);
            for (ox, h) in [(-7.8 * s, 13.0 * s), (0.0, 18.0 * s), (7.8 * s, 13.0 * s)] {
                mb.push_tapered_cylinder(Vec2::new(ox, 0.0), 31.0 * s, 31.0 * s + h, 3.0 * s, 0.4 * s, 8, Color::srgb_u8(0xBA, 0xE6, 0xFD), true);
                mb.push_ring_band(Vec3::new(ox, 32.0 * s, 0.0), 2.8 * s, 3.6 * s, 1.2 * s, 10, body_col);
            }
        }
        ToolId::Gummyballer => {
            mb.push_beveled_box(Vec3::new(0.0, 24.5 * s, 0.0), Vec3::new(13.2 * s, 11.2 * s, 9.4 * s), 1.6 * s, Color::srgb_u8(0xC0, 0x26, 0xD3));
            mb.push_ring_band(Vec3::new(0.0, 30.2 * s, 0.0), 5.8 * s, 8.2 * s, 1.8 * s, 12, THEME.characters.brass_trim);
            mb.push_oriented_ellipsoid(Vec3::new(0.0, 37.8 * s, 0.0), Vec3::splat(9.4 * s), 0.0, 0.0, 0.0, 4, 14, body_col);
            for (gx, gy, gz, gc) in [
                (-3.6 * s, 39.2 * s, 6.4 * s, Color::srgb_u8(0xFD, 0xE0, 0x47)),
                (3.6 * s, 35.8 * s, 6.4 * s, THEME.characters.candy_mint),
                (0.0, 43.5 * s, 4.2 * s, Color::srgb_u8(0x38, 0xBD, 0xF8)),
                (0.0, 36.2 * s, -6.4 * s, Color::srgb_u8(0xFB, 0x71, 0x85)),
            ] {
                mb.push_oriented_ellipsoid(Vec3::new(gx, gy, gz), Vec3::splat(2.5 * s), 0.0, 0.0, 0.0, 2, 8, gc);
            }
        }
    }

    mb.build()
}

/// Строит 3D-меш корпуса рюкзака (`BackpackId` — все 10 уровней, в локальной системе на спине игрока).
pub fn build_backpack_shell_mesh(catalog: &GameCatalog, backpack_id: BackpackId) -> Mesh {
    let mut mb = ColorMeshBuilder::new();
    let s = SIM_TO_WORLD;
    let bp = catalog.backpack_by_id.get(&backpack_id);
    let col = bp
        .map(|b| parse_theme_color_or(&b.color, THEME.ui.amber_warm))
        .unwrap_or(THEME.ui.amber_warm);
    let accent = bp
        .map(|b| parse_theme_color_or(&b.accent_color, THEME.ui.gold))
        .unwrap_or(THEME.ui.gold);

    let (w, h, d) = match backpack_id {
        BackpackId::Pouch => (13.0 * s, 21.0 * s, 10.0 * s),
        BackpackId::Jar => (16.0 * s, 26.0 * s, 14.0 * s),
        BackpackId::MegaJug => (17.0 * s, 30.0 * s, 15.0 * s),
        BackpackId::Compressor | BackpackId::EliteBarrel => (20.0 * s, 30.0 * s, 16.0 * s),
        BackpackId::PortOHive | BackpackId::PorcelainPortOHive | BackpackId::CoconutCanister => {
            (23.0 * s, 34.0 * s, 18.0 * s)
        }
        _ => (17.0 * s, 26.0 * s, 13.0 * s),
    };

    if matches!(backpack_id, BackpackId::Jar | BackpackId::CoconutCanister) {
        mb.push_oriented_ellipsoid(Vec3::ZERO, Vec3::new(w * 0.52, h * 0.5, d * 0.52), 0.0, 0.0, 0.0, 4, 16, col);
    } else {
        mb.push_beveled_box(Vec3::ZERO, Vec3::new(w, h, d), 2.2 * s, col);
    }

    match backpack_id {
        BackpackId::Pouch => {
            mb.push_beveled_box(Vec3::new(0.0, h * 0.5 - 4.0 * s, 0.0), Vec3::new(w + 0.03, 8.0 * s, d + 0.03), 1.4 * s, THEME.characters.leather_light);
            mb.push_beveled_box(Vec3::new(-w * 0.52, h * 0.25, 0.0), Vec3::new(2.2 * s, 3.6 * s, 3.6 * s), 0.5 * s, THEME.characters.brass_trim);
            mb.push_oriented_ellipsoid(Vec3::new(0.0, -h * 0.14, d * 0.54), Vec3::new(4.2 * s, 4.6 * s, 2.2 * s), 0.0, 0.0, 0.0, 3, 10, darken(col, 0.85));
        }
        BackpackId::Jar => {
            mb.push_dome(Vec3::new(0.0, h * 0.36, 0.0), Vec3::new(w * 0.44, 4.8 * s, d * 0.44), 0.0, 0.0, 0.0, 3, 14, ColorMeshBuilder::mix_color(col, Color::WHITE, 0.25));
            mb.push_tapered_cylinder(Vec2::ZERO, h * 0.44, h * 0.57, w * 0.45, w * 0.45, 14, THEME.characters.metal_trim, true);
            mb.push_ring_band(Vec3::new(0.0, h * 0.42, 0.0), w * 0.40, w * 0.48, 1.8 * s, 14, THEME.characters.brass_trim);
        }
        BackpackId::Canister => {
            mb.push_ring_band(Vec3::new(0.0, h * 0.22, 0.0), w * 0.48, w * 0.54, 1.8 * s, 14, THEME.characters.metal_trim);
            mb.push_oriented_ellipsoid(Vec3::new(-w * 0.35, h * 0.28, d * 0.46), Vec3::splat(3.4 * s), 0.0, 0.0, 0.0, 3, 12, Color::srgb_u8(0xF8, 0xFA, 0xFC));
            mb.push_torus_arc(Vec3::new(0.0, h * 0.52, 0.0), 4.6 * s, 1.1 * s, 0.0, std::f32::consts::PI, 8, 6, 0.0, std::f32::consts::FRAC_PI_2, 0.0, accent);
        }
        BackpackId::MegaJug => {
            mb.push_dome(Vec3::new(0.0, h * 0.42, 0.0), Vec3::new(w * 0.42, 4.6 * s, d * 0.42), 0.0, 0.0, 0.0, 3, 14, darken(col, 0.92));
            mb.push_tapered_cylinder(Vec2::ZERO, h * 0.46, h * 0.62, w * 0.36, w * 0.34, 14, THEME.characters.brass_trim, true);
            mb.push_torus_arc(Vec3::new(0.0, h * 0.24, d * 0.52), 5.6 * s, 1.3 * s, -0.4, std::f32::consts::PI + 0.4, 10, 6, std::f32::consts::FRAC_PI_2, 0.0, std::f32::consts::FRAC_PI_2, accent);
        }
        BackpackId::PortOHive | BackpackId::PorcelainPortOHive => {
            let is_porcelain = backpack_id == BackpackId::PorcelainPortOHive;
            mb.push_tapered_cylinder(Vec2::ZERO, h * 0.5, h * 0.5 + 9.2 * s, w * 0.66, 0.08, 6, accent, true);
            mb.push_ring_band(Vec3::new(0.0, h * 0.5, 0.0), w * 0.50, w * 0.60, 2.0 * s, 16, THEME.characters.brass_trim);
            let hex_c = if is_porcelain {
                THEME.characters.brass_trim
            } else {
                THEME.characters.leather_light
            };
            // Объёмные шестиугольные сотовые медальоны по бокам и на внешней грани
            for hy_off in [-4.5 * s, 4.5 * s] {
                mb.push_beveled_box(Vec3::new(-w * 0.50, hy_off, 0.0), Vec3::new(1.8 * s, 5.0 * s, 5.4 * s), 0.9 * s, hex_c);
                mb.push_beveled_box(Vec3::new(-w * 0.53, hy_off, 0.0), Vec3::new(1.4 * s, 3.0 * s, 3.2 * s), 0.5 * s, THEME.world.hive_honey);
            }
            for sz_hex in [-4.8 * s, 4.8 * s] {
                mb.push_beveled_box(Vec3::new(0.0, h * 0.14, sz_hex.signum() * d * 0.51), Vec3::new(6.2 * s, 5.8 * s, 1.4 * s), 1.0 * s, hex_c);
                mb.push_oriented_ellipsoid(Vec3::new(0.0, h * 0.14, sz_hex.signum() * d * 0.54), Vec3::new(2.0 * s, 2.0 * s, 1.2 * s), 0.0, 0.0, 0.0, 2, 8, THEME.world.hive_honey);
            }
            // Мини-дверца улья сбоку + капля мёда
            mb.push_beveled_box(Vec3::new(0.0, -h * 0.14, d * 0.52), Vec3::new(5.6 * s, 7.6 * s, 2.0 * s), 1.0 * s, INK_DARK);
            mb.push_oriented_ellipsoid(Vec3::new(-w * 0.48, h * 0.34, 3.4 * s), Vec3::new(1.9 * s, 3.0 * s, 1.9 * s), 0.0, 0.0, 0.0, 2, 8, THEME.world.hive_honey);
        }
        BackpackId::EliteBarrel | BackpackId::Compressor => {
            mb.push_beveled_box(Vec3::new(0.0, h * 0.22, 0.0), Vec3::new(w + 0.05, 3.4 * s, d + 0.05), 0.8 * s, accent);
            mb.push_beveled_box(Vec3::new(0.0, -h * 0.22, 0.0), Vec3::new(w + 0.05, 3.4 * s, d + 0.05), 0.8 * s, accent);
            if backpack_id == BackpackId::Compressor {
                mb.push_tapered_cylinder(Vec2::ZERO, h * 0.48, h * 0.64, 4.4 * s, 4.0 * s, 12, Color::srgb_u8(0x64, 0x74, 0x8B), true);
                mb.push_torus_arc(Vec3::new(0.0, h * 0.65, 0.0), 4.6 * s, 1.0 * s, 0.0, std::f32::consts::TAU, 12, 6, 0.0, 0.0, 0.0, THEME.characters.brass_trim);
                for sz in [-4.5 * s, 4.5 * s] {
                    mb.push_capsule_segment(Vec3::new(0.0, h * 0.56, sz), Vec3::new(-w * 0.34, h * 0.28, sz), 1.2 * s, 1.2 * s, 8, THEME.characters.crystal_cyan);
                }
            } else {
                // Краник мёда и вертикальные клепки бочки
                mb.push_capsule_segment(Vec3::new(-w * 0.50, -h * 0.28, 0.0), Vec3::new(-w * 0.64, -h * 0.28, 0.0), 1.6 * s, 1.3 * s, 8, THEME.characters.brass_trim);
                mb.push_oriented_ellipsoid(Vec3::new(-w * 0.64, -h * 0.34, 0.0), Vec3::new(1.5 * s, 2.2 * s, 1.5 * s), 0.0, 0.0, 0.0, 2, 8, THEME.world.hive_honey);
            }
        }
        BackpackId::CoconutCanister => {
            for f_idx in 0..6usize {
                let ang = (f_idx as f32) * std::f32::consts::TAU / 6.0;
                mb.push_petal_blade(
                    Vec3::new(0.0, h * 0.46, 0.0),
                    ang,
                    11.5 * s,
                    4.6 * s,
                    2.6 * s,
                    -1.4 * s,
                    Color::srgb_u8(0x16, 0xA3, 0x4A),
                    Color::srgb_u8(0x4A, 0xDE, 0x80),
                );
            }
            mb.push_ring_band(Vec3::ZERO, w * 0.48, w * 0.56, 3.8 * s, 18, THEME.characters.brass_trim);
            mb.push_tapered_cylinder(Vec2::new(3.0 * s, 0.0), h * 0.48, h * 0.64, 1.0 * s, 0.8 * s, 8, THEME.characters.leather_light, true);
            mb.push_dome(Vec3::new(3.0 * s, h * 0.63, 0.0), Vec3::new(5.8 * s, 2.4 * s, 5.8 * s), 0.0, 0.0, 0.2, 3, 12, Color::srgb_u8(0xF4, 0x3F, 0x5E));
        }
        BackpackId::Backpack => {
            mb.push_beveled_box(Vec3::new(0.0, h * 0.4, 0.0), Vec3::new(w + 0.03, 4.8 * s, d + 0.03), 1.0 * s, accent);
            mb.push_beveled_box(Vec3::new(0.0, -h * 0.14, d * 0.52), Vec3::new(8.2 * s, 6.2 * s, 2.2 * s), 0.8 * s, darken(col, 0.82));
            mb.push_beveled_box(Vec3::new(0.0, -h * 0.06, d * 0.58), Vec3::new(5.2 * s, 1.4 * s, 1.0 * s), 0.3 * s, THEME.characters.brass_trim);
        }
    }

    // Металлическая рамка с угловыми заклёпками, тёмная подложка и стеклянный блик смотрового окна (-X)
    mb.push_beveled_box(
        Vec3::new(-w * 0.50, 0.0, 0.0),
        Vec3::new(1.8 * s, (h - 7.0 * s).max(0.45), 10.2 * s),
        0.5 * s,
        THEME.characters.metal_trim,
    );
    mb.push_beveled_box(
        Vec3::new(-w * 0.53, 0.0, 0.0),
        Vec3::new(2.0 * s, (h - 9.0 * s).max(0.4), 8.2 * s),
        0.5 * s,
        THEME.characters.backpack_window_bg,
    );
    for r_y in [-h * 0.26, h * 0.26] {
        for r_z in [-4.2 * s, 4.2 * s] {
            mb.push_oriented_ellipsoid(Vec3::new(-w * 0.53, r_y, r_z), Vec3::splat(0.75 * s), 0.0, 0.0, 0.0, 2, 6, THEME.characters.brass_trim);
        }
    }
    // Плечевые лямки со стороны спины (+X в локале рюкзака) + пряжки
    for sz in [-4.5 * s, 4.5 * s] {
        mb.push_capsule_segment(
            Vec3::new(w * 0.44, h * 0.34, sz),
            Vec3::new(w * 0.46, -h * 0.34, sz),
            1.6 * s,
            1.5 * s,
            8,
            darken(col, 0.72),
        );
        mb.push_beveled_box(
            Vec3::new(w * 0.48, 0.0, sz),
            Vec3::new(1.4 * s, 2.8 * s, 3.2 * s),
            0.3 * s,
            THEME.characters.brass_trim,
        );
    }

    mb.build()
}

/// Строит блочный 3D-меш пчеловода в классических пропорциях Roblox R6 (ноги, торс, руки, голова/маска, гварды).
fn build_player_chassis_mesh(
    catalog: &GameCatalog,
    mask_id: Option<MaskId>,
    boots_id: Option<BootsId>,
    belt_id: Option<BeltId>,
    left_guard_id: Option<GuardId>,
    right_guard_id: Option<GuardId>,
) -> Mesh {
    build_player_chassis_mesh_with_glb_options(
        catalog,
        mask_id,
        boots_id,
        belt_id,
        left_guard_id,
        right_guard_id,
        false,
    )
}

fn build_player_chassis_mesh_with_glb_options(
    catalog: &GameCatalog,
    mask_id: Option<MaskId>,
    boots_id: Option<BootsId>,
    belt_id: Option<BeltId>,
    left_guard_id: Option<GuardId>,
    right_guard_id: Option<GuardId>,
    glb_worn_mode: bool,
) -> Mesh {
    let mut mb = ColorMeshBuilder::new();
    let s = SIM_TO_WORLD;
    let sc = THEME.scales.player as f32;
    let u = s * sc;

    // 1. Ноги (Roblox R6: два чётких блока + сапоги или внутренний стержень под GLB-сапоги)
    let boots_col = boots_id
        .and_then(|id| catalog.boots_by_id.get(&id))
        .map(|b| parse_theme_color_or(&b.color, Color::srgb_u8(0x78, 0x35, 0x0F)))
        .unwrap_or(Color::srgb_u8(0x78, 0x35, 0x0F));
    let boots_acc = boots_id
        .and_then(|id| catalog.boots_by_id.get(&id))
        .map(|b| parse_theme_color_or(&b.accent_color, boots_col))
        .unwrap_or(boots_col);
    for sx in [-5.2 * u, 5.2 * u] {
        // Штанина
        mb.push_box(Vec3::new(sx, 13.5 * u, 0.0), Vec3::new(9.2 * u, 11.0 * u, 9.6 * u), Color::srgb_u8(0x47, 0x55, 0x69));
        if glb_worn_mode && boots_id.is_some() {
            // Тёмная голень под .glb-сапогом без просветов до завершения асинхронной загрузки
            mb.push_box(Vec3::new(sx, 4.6 * u, 0.0), Vec3::new(6.8 * u, 7.6 * u, 7.2 * u), INK_DARK);
        } else {
            // Сапог + подошва + отворот
            mb.push_box(Vec3::new(sx, 4.8 * u, 0.8 * u), Vec3::new(9.8 * u, 7.6 * u, 11.2 * u), boots_col);
            mb.push_box(Vec3::new(sx, 1.0 * u, 0.8 * u), Vec3::new(10.2 * u, 2.0 * u, 11.6 * u), INK_DARK);
            mb.push_box(Vec3::new(sx, 8.8 * u, 0.4 * u), Vec3::new(10.0 * u, 2.0 * u, 10.4 * u), boots_acc);
        }
    }

    // 2. Торс (Roblox R6 2x2x1 блок) + белый воротник + карман
    mb.push_beveled_box(Vec3::new(0.0, 31.0 * u, 0.0), Vec3::new(20.5 * u, 24.0 * u, 12.0 * u), 0.9 * u, THEME.characters.player_tunic);
    mb.push_box(Vec3::new(0.0, 41.2 * u, 6.2 * u), Vec3::new(10.5 * u, 4.4 * u, 1.2 * u), Color::srgb_u8(0xE2, 0xE8, 0xF0));
    mb.push_box(Vec3::new(-5.4 * u, 29.0 * u, 6.2 * u), Vec3::new(4.8 * u, 4.6 * u, 1.0 * u), THEME.characters.player_tunic_shade);

    // 3. Пояс (Belt)
    if !(glb_worn_mode && belt_id.is_some()) {
        let belt_def = belt_id.and_then(|id| catalog.belt_by_id.get(&id));
        let belt_col = belt_def
            .map(|b| parse_theme_color_or(&b.color, THEME.characters.player_default_belt))
            .unwrap_or(THEME.characters.player_default_belt);
        mb.push_box(Vec3::new(0.0, 21.0 * u, 0.0), Vec3::new(21.4 * u, 5.2 * u, 12.8 * u), belt_col);
        let buckle_col = belt_def
            .map(|b| parse_theme_color_or(&b.accent_color, THEME.ui.gold))
            .unwrap_or(THEME.characters.king_beetle_gold);
        mb.push_box(Vec3::new(0.0, 21.0 * u, 6.7 * u), Vec3::new(7.4 * u, 6.2 * u, 1.6 * u), buckle_col);
    }

    // 4. Левая и правая блочные руки R6
    mb.push_beveled_box(Vec3::new(-14.8 * u, 31.0 * u, 0.0), Vec3::new(8.2 * u, 21.5 * u, 9.2 * u), 0.7 * u, THEME.characters.player_tunic_shade);
    mb.push_box(Vec3::new(-14.8 * u, 20.0 * u, 0.0), Vec3::new(8.0 * u, 5.2 * u, 8.8 * u), THEME.characters.player_skin);
    mb.push_beveled_box(Vec3::new(14.8 * u, 31.8 * u, 1.8 * u), Vec3::new(8.2 * u, 18.0 * u, 9.2 * u), 0.7 * u, THEME.characters.player_tunic_shade);

    // 5. Независимые левый (-X) и правый (+X) наплечники (Guards)
    if !glb_worn_mode {
        for (side, guard_opt) in [(-1.0_f32, left_guard_id), (1.0_f32, right_guard_id)] {
            if let Some(g_id) = guard_opt {
                if let Some(gdef) = catalog.guard_by_id.get(&g_id) {
                    let gcol = parse_theme_color_or(&gdef.color, THEME.ui.amber);
                    let gacc = parse_theme_color_or(&gdef.accent_color, THEME.ui.gold);
                    let gx = side * 15.2 * u;
                    mb.push_beveled_box(Vec3::new(gx, 39.8 * u, 0.0), Vec3::new(10.0 * u, 9.6 * u, 10.6 * u), 1.0 * u, gcol);
                    mb.push_box(Vec3::new(gx, 43.4 * u, 0.0), Vec3::new(8.2 * u, 3.0 * u, 9.0 * u), gacc);
                    if matches!(
                        g_id,
                        GuardId::CrimsonGuard
                            | GuardId::CobaltGuard
                            | GuardId::PetalLeftGuard
                            | GuardId::GummyRightGuard
                    ) {
                        mb.push_tapered_cylinder(Vec2::new(gx, 0.0), 44.5 * u, 51.5 * u, 2.8 * u, 0.4 * u, 6, gacc, true);
                    }
                }
            }
        }
    }

    // 6. Голова Roblox (цилиндр-голова с фаской)
    mb.push_beveled_box(Vec3::new(0.0, 52.0 * u, 0.0), Vec3::new(17.6 * u, 16.8 * u, 17.6 * u), 2.2 * u, THEME.characters.player_skin);

    // 7. Маска (Mask) или классическая кепка пчеловода
    if let Some(m_id) = mask_id {
        if !glb_worn_mode {
            if let Some(mdef) = catalog.mask_by_id.get(&m_id) {
                let mcol = parse_theme_color_or(&mdef.color, THEME.ui.gold);
                let macc = parse_theme_color_or(&mdef.accent_color, THEME.ui.cream_text);
                if m_id == MaskId::BubbleMask {
                    mb.push_ring_band(Vec3::new(0.0, 44.0 * u, 0.0), 8.6 * u, 12.2 * u, 2.6 * u, 14, THEME.characters.copper_coil);
                    mb.push_oriented_ellipsoid(
                        Vec3::new(0.0, 54.5 * u, 0.0),
                        Vec3::new(11.4 * u, 11.0 * u, 11.4 * u),
                        0.0,
                        0.0,
                        0.0,
                        4,
                        14,
                        Color::srgb_u8(0x7D, 0xD3, 0xFC),
                    );
                    mb.push_box(Vec3::new(0.0, 53.5 * u, 10.6 * u), Vec3::new(13.2 * u, 5.4 * u, 2.0 * u), Color::srgb_u8(0x02, 0x84, 0xC7));
                    for side in [-1.0_f32, 1.0] {
                        mb.push_box(Vec3::new(side * 3.8 * u, 53.5 * u, 11.8 * u), Vec3::splat(2.4 * u), THEME.characters.player_eye);
                    }
                } else {
                    mb.push_beveled_box(Vec3::new(0.0, 53.0 * u, 0.5 * u), Vec3::new(19.0 * u, 16.0 * u, 18.2 * u), 1.6 * u, mcol);
                    mb.push_box(Vec3::new(0.0, 53.2 * u, 9.6 * u), Vec3::new(12.8 * u, 5.2 * u, 2.0 * u), macc);
                    match m_id {
                        MaskId::DemonMask | MaskId::FireMask => {
                            let horn_c = if m_id == MaskId::DemonMask { INK_DARK } else { macc };
                            for side in [-1.0_f32, 1.0] {
                                mb.push_tapered_cylinder(Vec2::new(side * 8.5 * u, 0.0), 60.5 * u, 70.5 * u, 2.6 * u, 0.5 * u, 8, horn_c, true);
                                mb.push_box(Vec3::new(side * 3.8 * u, 53.4 * u, 10.8 * u), Vec3::new(2.8 * u, 2.0 * u, 1.2 * u), Color::srgb_u8(0xFE, 0xF0, 0x8A));
                            }
                        }
                        MaskId::DiamondMask => {
                            mb.push_tapered_cylinder(Vec2::ZERO, 61.0 * u, 73.0 * u, 4.8 * u, 0.4 * u, 6, THEME.characters.crystal_cyan, true);
                            for side in [-1.0_f32, 1.0] {
                                mb.push_box(Vec3::new(side * 3.8 * u, 53.4 * u, 10.8 * u), Vec3::splat(2.2 * u), Color::srgb_u8(0xE0, 0xF2, 0xFE));
                            }
                        }
                        MaskId::GummyMask => {
                            mb.push_box(Vec3::new(0.0, 61.5 * u, 0.5 * u), Vec3::new(19.4 * u, 3.0 * u, 18.4 * u), THEME.characters.candy_mint);
                            for side in [-1.0_f32, 1.0] {
                                mb.push_oriented_ellipsoid(Vec3::new(side * 6.8 * u, 65.0 * u, 0.0), Vec3::splat(4.0 * u), 0.0, 0.0, 0.0, 3, 10, Color::srgb_u8(0xF4, 0x72, 0xB6));
                                mb.push_box(Vec3::new(side * 3.8 * u, 53.4 * u, 10.8 * u), Vec3::splat(2.4 * u), INK_DARK);
                            }
                        }
                        MaskId::HoneyMask => {
                            for side in [-1.0_f32, 1.0] {
                                mb.push_tapered_cylinder(Vec2::new(side * 5.0 * u, 1.0 * u), 60.5 * u, 68.0 * u, 1.0 * u, 1.0 * u, 6, INK_DARK, true);
                                mb.push_oriented_ellipsoid(Vec3::new(side * 5.0 * u, 68.5 * u, 1.0 * u), Vec3::splat(2.2 * u), 0.0, 0.0, 0.0, 2, 8, Color::srgb_u8(0xFE, 0xF0, 0x8A));
                                mb.push_box(Vec3::new(side * 3.8 * u, 53.4 * u, 10.8 * u), Vec3::splat(2.2 * u), INK_DARK);
                            }
                        }
                        MaskId::BubbleMask => {}
                    }
                }
            }
        }
    } else {
        // Классическая кепка пчеловода (козырёк + тулья) + чёткое лицо Roblox
        mb.push_box(Vec3::new(0.0, 61.0 * u, 2.2 * u), Vec3::new(22.0 * u, 3.6 * u, 21.5 * u), THEME.characters.player_hat_brim);
        mb.push_beveled_box(Vec3::new(0.0, 65.5 * u, -0.4 * u), Vec3::new(18.2 * u, 6.4 * u, 18.0 * u), 1.2 * u, THEME.characters.player_hat);
        for side in [-1.0_f32, 1.0] {
            mb.push_box(Vec3::new(side * 4.0 * u, 53.2 * u, 9.1 * u), Vec3::new(2.4 * u, 3.4 * u, 1.2 * u), THEME.characters.player_eye);
            mb.push_box(Vec3::new(side * 4.0 * u + 0.5 * u, 54.0 * u, 9.8 * u), Vec3::new(0.9 * u, 0.9 * u, 0.5 * u), THEME.characters.eye_glint);
        }
        mb.push_box(Vec3::new(0.0, 48.2 * u, 9.1 * u), Vec3::new(5.6 * u, 1.4 * u, 1.0 * u), INK_DARK);
    }

    mb.build()
}

/// Строит чистый блочный 3D-меш пчелы в стиле Bee Swarm Simulator (`+X` мордочка, `-X` жало, `+Y` верх).
pub fn build_bee_body_mesh(species: &BeeSpecies, gifted: bool) -> Mesh {
    let mut mb = ColorMeshBuilder::new();
    let s = SIM_TO_WORLD;
    let body_col = parse_theme_color_or(&species.body_color, THEME.ui.gold);
    let stripe_col = parse_theme_color_or(&species.stripe_color, INK_DARK);
    let is_royal = species.id == BeeSpeciesId::Royal;
    let is_mythic = species.rarity == RarityTier::Mythic;

    // 1) Чёткое коническое жало (-X)
    let stinger_col = if species.id == BeeSpeciesId::Spicy {
        Color::srgb_u8(0xF9, 0x73, 0x16)
    } else {
        INK_DARK
    };
    mb.push_box(Vec3::new(-16.0 * s, 0.0, 0.0), Vec3::new(6.5 * s, 3.2 * s, 3.2 * s), stinger_col);

    // 2) Плащ у Crimson / Cobalt
    if matches!(species.id, BeeSpeciesId::Crimson | BeeSpeciesId::Cobalt) {
        let cape_col = if species.id == BeeSpeciesId::Crimson {
            Color::srgb_u8(0x99, 0x1B, 0x1B)
        } else {
            Color::srgb_u8(0x1E, 0x40, 0xAF)
        };
        mb.push_box(Vec3::new(-11.0 * s, 3.2 * s, 0.0), Vec3::new(12.5 * s, 2.2 * s, 16.0 * s), cape_col);
    }

    // 3) Одарённая золотая рамка корпуса
    if gifted {
        mb.push_beveled_box(Vec3::ZERO, Vec3::new(28.6 * s, 20.6 * s, 20.6 * s), 1.4 * s, THEME.world.hive_gifted_border);
    }

    // 4) Классический блочный кубо-корпус BSS + 2 широкие полосы
    mb.push_beveled_box(Vec3::ZERO, Vec3::new(27.0 * s, 19.0 * s, 19.0 * s), 1.2 * s, body_col);
    mb.push_box(Vec3::new(-7.5 * s, 0.0, 0.0), Vec3::new(4.4 * s, 19.3 * s, 19.3 * s), stripe_col);
    mb.push_box(Vec3::new(-0.5 * s, 0.0, 0.0), Vec3::new(4.4 * s, 19.3 * s, 19.3 * s), stripe_col);

    // Пушистость у Fuzzy / Bumble как аккуратные блоки
    if matches!(species.id, BeeSpeciesId::Fuzzy | BeeSpeciesId::Bumble) {
        let fluff = if species.id == BeeSpeciesId::Fuzzy {
            Color::srgb_u8(0xF8, 0xFA, 0xFC)
        } else {
            body_col
        };
        mb.push_box(Vec3::new(-4.0 * s, 10.0 * s, 0.0), Vec3::new(14.0 * s, 3.2 * s, 14.0 * s), fluff);
    }

    // 5) Нимб Photon
    if species.id == BeeSpeciesId::Photon {
        mb.push_ring_band(Vec3::new(2.0 * s, 14.5 * s, 0.0), 7.0 * s, 9.5 * s, 2.0 * s, 16, Color::srgb_u8(0xFE, 0xF0, 0x8A));
    }

    // 6) Простые чёткие усики сверху
    if !matches!(species.id, BeeSpeciesId::Festive | BeeSpeciesId::Digital) {
        for sz in [-4.0 * s, 4.0 * s] {
            mb.push_tapered_cylinder(Vec2::new(9.5 * s, sz), 9.0 * s, 15.0 * s, 1.0 * s, 0.8 * s, 6, INK_DARK, true);
            mb.push_box(Vec3::new(10.0 * s, 15.5 * s, sz), Vec3::splat(2.4 * s), INK_DARK);
        }
    }

    // 7) Мордочка на передней грани (+X = 13.7 * s): чёткие блочные глаза BSS
    let fx = 13.7 * s;
    match species.id {
        BeeSpeciesId::Cool => {
            mb.push_box(Vec3::new(fx, 2.5 * s, 0.0), Vec3::new(2.0 * s, 4.8 * s, 14.2 * s), THEME.characters.bee_cool_sunglasses);
            for sz in [-3.8 * s, 3.8 * s] {
                mb.push_box(Vec3::new(fx + 0.6 * s, 2.5 * s, sz), Vec3::new(1.4 * s, 2.8 * s, 4.4 * s), THEME.characters.bee_cool_lens);
            }
        }
        BeeSpeciesId::Digital => {
            mb.push_box(Vec3::new(fx, 2.2 * s, 0.0), Vec3::new(2.0 * s, 6.0 * s, 14.6 * s), Color::srgb_u8(0x0F, 0x17, 0x2A));
            mb.push_box(Vec3::new(fx + 0.6 * s, 2.2 * s, -3.5 * s), Vec3::new(1.4 * s, 2.8 * s, 3.6 * s), Color::srgb_u8(0x22, 0xD3, 0xEE));
            mb.push_box(Vec3::new(fx + 0.6 * s, 2.2 * s, 3.5 * s), Vec3::new(1.4 * s, 2.8 * s, 3.6 * s), Color::srgb_u8(0xE8, 0x79, 0xF9));
            mb.push_tapered_cylinder(Vec2::new(4.0 * s, 0.0), 9.5 * s, 16.5 * s, 1.0 * s, 0.8 * s, 6, Color::srgb_u8(0x38, 0xBD, 0xF8), true);
        }
        BeeSpeciesId::Crimson | BeeSpeciesId::Cobalt => {
            let visor = if species.id == BeeSpeciesId::Crimson {
                Color::srgb_u8(0xFD, 0xE0, 0x47)
            } else {
                Color::srgb_u8(0x38, 0xBD, 0xF8)
            };
            mb.push_box(Vec3::new(fx, 2.5 * s, 0.0), Vec3::new(2.0 * s, 5.2 * s, 14.6 * s), Color::srgb_u8(0x0F, 0x17, 0x2A));
            mb.push_box(Vec3::new(fx + 0.6 * s, 2.5 * s, 0.0), Vec3::new(1.4 * s, 2.8 * s, 12.0 * s), visor);
        }
        _ => {
            let eye_col = if matches!(species.id, BeeSpeciesId::Spicy | BeeSpeciesId::Photon) {
                THEME.characters.bee_spicy_eyes
            } else {
                INK_DARK
            };
            let eye_sz = if matches!(species.id, BeeSpeciesId::Honey | BeeSpeciesId::Looker) {
                4.8 * s
            } else {
                3.8 * s
            };
            for side in [-1.0_f32, 1.0] {
                mb.push_box(Vec3::new(fx, 2.0 * s, side * 4.2 * s), Vec3::new(1.6 * s, eye_sz, eye_sz), eye_col);
                mb.push_box(Vec3::new(fx + 0.8 * s, 2.8 * s, side * 4.2 * s - 0.5 * s), Vec3::new(0.8 * s, 1.2 * s, 1.2 * s), THEME.characters.eye_glint);
            }
            if species.id == BeeSpeciesId::Shocked {
                mb.push_box(Vec3::new(fx + 0.3 * s, -2.5 * s, 0.0), Vec3::new(1.4 * s, 3.6 * s, 3.6 * s), INK_DARK);
            }
        }
    }

    // 8) Аксессуары видов (простые блоки/конусы)
    match species.id {
        BeeSpeciesId::Bomber | BeeSpeciesId::Rascal => {
            let cap_col = if species.id == BeeSpeciesId::Rascal {
                THEME.characters.bee_rascal_helmet
            } else {
                THEME.characters.bee_bomber_helmet
            };
            mb.push_box(Vec3::new(5.5 * s, 10.6 * s, 0.0), Vec3::new(11.8 * s, 4.6 * s, 14.4 * s), cap_col);
        }
        BeeSpeciesId::Brave => {
            mb.push_box(Vec3::new(0.0, 7.2 * s, 0.0), Vec3::new(27.6 * s, 3.2 * s, 19.6 * s), Color::srgb_u8(0xDC, 0x26, 0x26));
        }
        BeeSpeciesId::Stubborn => {
            mb.push_box(Vec3::new(5.5 * s, 10.6 * s, 0.0), Vec3::new(13.0 * s, 4.4 * s, 15.0 * s), Color::srgb_u8(0x94, 0xA3, 0xB8));
        }
        BeeSpeciesId::Shocked => {
            mb.push_tapered_cylinder(Vec2::new(6.0 * s, 0.0), 9.2 * s, 19.5 * s, 2.6 * s, 0.4 * s, 8, THEME.characters.bee_shocked_horn, true);
        }
        BeeSpeciesId::Spicy => {
            for (ox, h, col) in [
                (6.0 * s, 19.2 * s, Color::srgb_u8(0xFB, 0x92, 0x3C)),
                (3.0 * s, 15.8 * s, Color::srgb_u8(0xEF, 0x44, 0x44)),
                (8.6 * s, 15.6 * s, Color::srgb_u8(0xFA, 0xCC, 0x15)),
            ] {
                mb.push_tapered_cylinder(Vec2::new(ox, 0.0), 9.0 * s, h, 3.0 * s, 0.4 * s, 8, col, true);
            }
        }
        BeeSpeciesId::Bubble | BeeSpeciesId::Tadpole => {
            mb.push_oriented_ellipsoid(Vec3::new(5.0 * s, 13.0 * s, 2.5 * s), Vec3::splat(3.6 * s), 0.0, 0.0, 0.0, 3, 10, THEME.characters.bee_bubble_tint);
        }
        BeeSpeciesId::Tabby => {
            for sz in [-4.8 * s, 4.8 * s] {
                mb.push_tapered_cylinder(Vec2::new(7.8 * s, sz), 9.0 * s, 17.5 * s, 3.2 * s, 0.4 * s, 4, Color::srgb_u8(0xEA, 0x58, 0x0C), true);
                mb.push_tapered_cylinder(Vec2::new(8.2 * s, sz), 9.6 * s, 15.0 * s, 1.8 * s, 0.3 * s, 4, Color::srgb_u8(0xFD, 0xA4, 0xAF), true);
            }
            // Розовый носик и пара усов
            mb.push_oriented_ellipsoid(Vec3::new(fx + 0.5 * s, -0.8 * s, 0.0), Vec3::new(1.2 * s, 1.3 * s, 1.8 * s), 0.0, 0.0, 0.0, 2, 8, Color::srgb_u8(0xFB, 0x71, 0x85));
            for sz in [-1.0_f32, 1.0] {
                mb.push_box(Vec3::new(fx + 0.3 * s, -1.0 * s, sz * 4.5 * s), Vec3::new(0.8 * s, 0.6 * s, 3.6 * s), INK_DARK);
            }
        }
        BeeSpeciesId::Gummy => {
            mb.push_beveled_box(Vec3::new(6.5 * s, 11.2 * s, -4.5 * s), Vec3::splat(5.0 * s), 0.9 * s, Color::srgb_u8(0xF4, 0x72, 0xB6));
            mb.push_beveled_box(Vec3::new(6.5 * s, 11.2 * s, 4.5 * s), Vec3::splat(5.0 * s), 0.9 * s, Color::srgb_u8(0x2D, 0xD4, 0xBF));
        }
        BeeSpeciesId::Festive => {
            mb.push_tapered_cylinder(Vec2::new(5.5 * s, 0.0), 9.5 * s, 19.8 * s, 6.2 * s, 0.8 * s, 12, Color::srgb_u8(0xDC, 0x26, 0x26), true);
            mb.push_ring_band(Vec3::new(5.5 * s, 10.2 * s, 0.0), 5.6 * s, 7.0 * s, 2.4 * s, 12, Color::WHITE);
            mb.push_oriented_ellipsoid(Vec3::new(5.5 * s, 20.5 * s, 0.0), Vec3::splat(2.6 * s), 0.0, 0.0, 0.0, 2, 8, Color::WHITE);
        }
        BeeSpeciesId::Music => {
            for sz in [-9.8 * s, 9.8 * s] {
                mb.push_beveled_box(Vec3::new(-1.0 * s, 2.0 * s, sz), Vec3::new(7.2 * s, 7.8 * s, 3.4 * s), 1.0 * s, Color::srgb_u8(0x22, 0xD3, 0xEE));
                mb.push_oriented_ellipsoid(Vec3::new(-1.0 * s, 2.0 * s, sz + sz.signum() * 1.4 * s), Vec3::new(2.6 * s, 2.8 * s, 1.0 * s), 0.0, 0.0, 0.0, 2, 8, Color::srgb_u8(0x0E, 0x74, 0x90));
            }
            mb.push_torus_arc(
                Vec3::new(-1.0 * s, 2.5 * s, 0.0),
                10.2 * s,
                1.3 * s,
                0.0,
                std::f32::consts::PI,
                12,
                6,
                std::f32::consts::FRAC_PI_2,
                std::f32::consts::FRAC_PI_2,
                0.0,
                INK_DARK,
            );
        }
        BeeSpeciesId::Rad | BeeSpeciesId::Hasty => {
            let crest = if species.id == BeeSpeciesId::Rad {
                Color::srgb_u8(0xFB, 0x71, 0x85)
            } else {
                Color::srgb_u8(0xFA, 0xCC, 0x15)
            };
            mb.push_tapered_cylinder(Vec2::new(6.0 * s, 0.0), 9.0 * s, 15.8 * s, 3.8 * s, 0.5 * s, 8, crest, true);
        }
        _ => {}
    }

    if is_royal || is_mythic {
        let crown = if is_mythic {
            THEME.characters.bee_mythic_crown
        } else {
            THEME.characters.bee_royal_crown
        };
        mb.push_star_prism(Vec3::new(4.5 * s, 12.0 * s, 0.0), 10, 7.2 * s, 4.6 * s, 5.2 * s, 0.0, crown, darken(crown, 0.78));
    }

    if gifted {
        mb.push_box(Vec3::new(fx + 0.02, 7.6 * s, 0.0), Vec3::new(1.6 * s, 3.8 * s, 3.8 * s), THEME.characters.bee_gifted_star);
        mb.push_star_prism(
            Vec3::new(2.0 * s, 14.5 * s, 0.0),
            10,
            4.8 * s,
            2.2 * s,
            1.6 * s,
            0.0,
            THEME.characters.bee_gifted_star,
            Color::srgb_u8(0xCA, 0x8A, 0x04),
        );
    }

    mb.build()
}

pub fn build_bee_wing_mesh() -> Mesh {
    let mut mb = ColorMeshBuilder::new();
    let s = SIM_TO_WORLD;
    let k = THEME.scales.bee_wing_scale;
    let tint = Color::srgba(1.0, 1.0, 1.0, THEME.scales.bee_wing_alpha);
    let vein = Color::srgba(224.0 / 255.0, 242.0 / 255.0, 254.0 / 255.0, (THEME.scales.bee_wing_alpha * 0.95).min(1.0));
    let rim = Color::srgba(186.0 / 255.0, 230.0 / 255.0, 253.0 / 255.0, (THEME.scales.bee_wing_alpha * 0.90).min(1.0));
    // Основные верхние и малые нижние крылышки + хитиновая жилка и перелив
    for side in [-1.0_f32, 1.0] {
        mb.push_oriented_ellipsoid(Vec3::new(-4.5 * s, 0.0, side * 7.2 * s * k), Vec3::new(7.4 * s * k, 0.9 * s, 5.0 * s * k), 0.0, side * 0.32, 0.0, 3, 14, tint);
        mb.push_oriented_ellipsoid(Vec3::new(-4.2 * s, 0.25 * s, side * 6.5 * s * k), Vec3::new(4.9 * s * k, 0.55 * s, 1.8 * s * k), 0.0, side * 0.32, 0.0, 2, 10, vein);
        mb.push_capsule_segment(Vec3::new(-0.5 * s, 0.3 * s, side * 2.0 * s), Vec3::new(-5.8 * s, 0.4 * s, side * 11.4 * s * k), 0.48 * s, 0.26 * s, 6, rim);
        mb.push_oriented_ellipsoid(Vec3::new(-7.5 * s, -0.8 * s, side * 5.2 * s * k), Vec3::new(4.4 * s * k, 0.7 * s, 3.2 * s * k), 0.0, side * 0.55, 0.0, 3, 10, tint);
    }
    mb.build()
}

/// Строит классическую вертикальную 3D-стену улья в стиле Roblox BSS (золотая блочная рама,
/// ступенчатый козырёк с потёками мёда, металлическая задняя панель, ступени и медовый бак).
fn build_hive_wall_mesh(visible_rows: usize) -> Mesh {
    let mut mb = ColorMeshBuilder::new();
    let s = SIM_TO_WORLD;
    let panel_w = (WORLD_HIVE_COLS as f32) * WORLD_HIVE_CELL_X + 76.0;
    let panel_h = (visible_rows as f32) * 52.0 + 72.0;
    let pw = panel_w * s;
    let ph = panel_h * s;
    let pd = 44.0 * s;

    let gold_frame = Color::srgb_u8(0xFA, 0xCC, 0x15);
    let gold_dark = Color::srgb_u8(0xCA, 0x8A, 0x04);
    let steel_back = Color::srgb_u8(0x47, 0x55, 0x69);

    // 1. Блочный каменный подиум и ступени входа
    mb.push_box(Vec3::new(0.0, 0.35, -pd * 0.42), Vec3::new(pw + 26.0 * s, 0.70, pd + 22.0 * s), Color::srgb_u8(0x64, 0x74, 0x8B));
    mb.push_box(Vec3::new(0.0, 0.16, pd * 0.14 + 4.0 * s), Vec3::new(pw * 0.64, 0.32, 28.0 * s), THEME.world.hive_step);

    // 2. Классическая жёлто-золотая блочная рамка улья BSS + боковые колонны
    mb.push_box(Vec3::new(0.0, ph * 0.5 + 0.45, -pd * 0.5), Vec3::new(pw, ph, pd), gold_frame);
    for sx in [-pw * 0.5 - 6.0 * s, pw * 0.5 + 6.0 * s] {
        mb.push_box(Vec3::new(sx, ph * 0.5 + 0.45, -pd * 0.44), Vec3::new(18.0 * s, ph + 0.45, pd + 8.0 * s), gold_dark);
    }

    // 3. Металлическая задняя/внутренняя панель под сотами
    mb.push_box(Vec3::new(0.0, ph * 0.5 + 0.45, 0.02), Vec3::new(pw - 22.0 * s, ph - 22.0 * s, 0.22), steel_back);

    // 4. Ступенчатый блочный козырёк сверху + потёки мёда-кубики
    let roof_y = ph + 0.85;
    mb.push_box(Vec3::new(0.0, roof_y, -pd * 0.42), Vec3::new(pw + 34.0 * s, 0.90, pd + 24.0 * s), gold_frame);
    mb.push_box(Vec3::new(0.0, roof_y + 0.62, -pd * 0.45), Vec3::new(pw + 12.0 * s, 0.48, pd + 8.0 * s), gold_dark);
    mb.push_box(Vec3::new(0.0, roof_y + 1.00, -pd * 0.45), Vec3::new(pw * 0.65, 0.38, pd * 0.72), THEME.world.hive_roof_ridge);

    for drip_x in [-140.0_f32, -85.0, -30.0, 25.0, 80.0, 135.0] {
        let len = (18.0 + (((drip_x.abs() as i32) & 3) as f32) * 5.0) * s;
        mb.push_box(
            Vec3::new(drip_x * s, ph + 0.40 - len * 0.5, 0.20),
            Vec3::new(12.0 * s, len, 6.0 * s),
            THEME.world.hive_honey,
        );
    }

    // 5. Классический медовый бак и труба сбоку
    for sx in [-pw * 0.5 - 42.0 * s, pw * 0.5 + 42.0 * s] {
        let dir_s = sx.signum();
        let c = Vec2::new(sx, pd * 0.06);
        mb.push_tapered_cylinder(c, 0.0, 1.45, 16.0 * s, 16.0 * s, 12, THEME.world.hive_barrel_wood, true);
        mb.push_ring_band(Vec3::new(sx, 0.42, pd * 0.06), 15.0 * s, 17.0 * s, 0.12, 12, THEME.characters.metal_trim);
        mb.push_ring_band(Vec3::new(sx, 1.02, pd * 0.06), 15.0 * s, 17.0 * s, 0.12, 12, THEME.characters.metal_trim);
        mb.push_tapered_cylinder(c, 1.42, 1.56, 14.2 * s, 14.2 * s, 12, THEME.world.hive_honey, true);
        mb.push_box(
            Vec3::new(sx - dir_s * 14.0 * s, 1.65, pd * 0.06),
            Vec3::new(26.0 * s, 5.0 * s, 5.0 * s),
            THEME.characters.metal_trim,
        );
    }

    mb.build()
}

/// Строит вертикальную 3D-стену улья в плоскости XY, обращённую вперёд (`+Z`), с двухуровневой фаской.
fn build_hex_cell_mesh(fill: Color, border: Color, border_thick: f32) -> Mesh {
    let mut mb = ColorMeshBuilder::new();
    let s = SIM_TO_WORLD;
    let r = WORLD_HIVE_HEX_R * s * 0.94;
    let inner = (r - border_thick * s).max(0.2);
    let inner_rim = inner * 0.86;

    // Заполненный 6-угольник в плоскости XY + внутренний мягкий скос для глубины соты
    let z_fill = 0.08_f32;
    let z_center = 0.105_f32;
    let c = Vec3::new(0.0, 0.0, z_center);
    let center_fill = ColorMeshBuilder::mix_color(fill, Color::WHITE, 0.10);
    for i in 0..6usize {
        let a0 = (i as f32) * std::f32::consts::TAU / 6.0 + std::f32::consts::FRAC_PI_6;
        let a1 = ((i + 1) as f32) * std::f32::consts::TAU / 6.0 + std::f32::consts::FRAC_PI_6;
        let p0 = Vec3::new(a0.cos() * inner_rim, a0.sin() * inner_rim, z_center);
        let p1 = Vec3::new(a1.cos() * inner_rim, a1.sin() * inner_rim, z_center);
        let q0 = Vec3::new(a0.cos() * inner, a0.sin() * inner, z_fill);
        let q1 = Vec3::new(a1.cos() * inner, a1.sin() * inner, z_fill);
        mb.push_tri_oriented(c, p0, p1, Vec3::Z, center_fill);
        mb.push_quad_oriented(p0, q0, q1, p1, Vec3::Z, fill);
    }

    // Объёмная 6-угольная окантовка соты вдоль +Z
    let z_back = 0.02_f32;
    let z_front = 0.145_f32;
    for i in 0..6usize {
        let a0 = (i as f32) * std::f32::consts::TAU / 6.0 + std::f32::consts::FRAC_PI_6;
        let a1 = ((i + 1) as f32) * std::f32::consts::TAU / 6.0 + std::f32::consts::FRAC_PI_6;
        let (s0, c0) = a0.sin_cos();
        let (s1, c1) = a1.sin_cos();

        let if0 = Vec3::new(c0 * inner, s0 * inner, z_front);
        let if1 = Vec3::new(c1 * inner, s1 * inner, z_front);
        let of0 = Vec3::new(c0 * r, s0 * r, z_front);
        let of1 = Vec3::new(c1 * r, s1 * r, z_front);
        let ob0 = Vec3::new(c0 * r, s0 * r, z_back);
        let ob1 = Vec3::new(c1 * r, s1 * r, z_back);
        let ib0 = Vec3::new(c0 * inner, s0 * inner, z_back);
        let ib1 = Vec3::new(c1 * inner, s1 * inner, z_back);

        let mid = Vec3::new((c0 + c1) * 0.5, (s0 + s1) * 0.5, 0.0);
        mb.push_quad_oriented(if0, of0, of1, if1, Vec3::Z, border);
        mb.push_quad_oriented(ob0, of0, of1, ob1, mid, darken(border, 0.85));
        mb.push_quad_oriented(ib1, if1, if0, ib0, -mid, darken(border, 0.78));
    }

    mb.build()
}

/// Строит детализированный высокополигональный 3D-меш полевого моба (все 9 видов).
pub fn build_mob_mesh(kind: MobKind, fill_body: Color) -> Mesh {
    let mut mb = ColorMeshBuilder::new();
    let s = SIM_TO_WORLD * 1.18;
    let dark = darken(fill_body, 0.72);
    let accent = darken(fill_body, 1.15);

    match kind {
        MobKind::Spider => {
            // Головогрудь + крупное брюшко + красные песочные часы
            mb.push_oriented_ellipsoid(Vec3::new(0.0, 12.0 * s, 7.5 * s), Vec3::new(10.5 * s, 8.2 * s, 10.2 * s), 0.0, 0.0, 0.0, 5, 18, fill_body);
            mb.push_oriented_ellipsoid(Vec3::new(0.0, 13.0 * s, -7.0 * s), Vec3::new(14.0 * s, 11.2 * s, 14.5 * s), 0.0, 0.14, 0.0, 5, 20, fill_body);
            mb.push_beveled_box(Vec3::new(0.0, 23.6 * s, -6.5 * s), Vec3::new(6.4 * s, 2.2 * s, 7.4 * s), 0.6 * s, Color::srgb_u8(0xEF, 0x44, 0x44));
            // 8 суставчатых 2-сегментных лап
            for leg in [-1.5_f32, -0.5, 0.5, 1.5] {
                for side in [-1.0_f32, 1.0] {
                    let hip = Vec3::new(side * 8.5 * s, 11.5 * s, leg * 4.5 * s);
                    let knee = Vec3::new(side * 18.0 * s, 16.5 * s, leg * 7.2 * s);
                    let foot = Vec3::new(side * 22.5 * s, 2.0 * s, leg * 8.4 * s);
                    mb.push_capsule_segment(hip, knee, 2.2 * s, 1.7 * s, 10, dark);
                    mb.push_capsule_segment(knee, foot, 1.7 * s, 0.8 * s, 10, dark);
                }
            }
            // Кластер глаз с бликами + изогнутые хелицеры
            for (ex, ey, r) in [(-4.2 * s, 14.5 * s, 2.5 * s), (4.2 * s, 14.5 * s, 2.5 * s), (-7.2 * s, 13.2 * s, 1.7 * s), (7.2 * s, 13.2 * s, 1.7 * s)] {
                mb.push_oriented_ellipsoid(Vec3::new(ex, ey, 16.2 * s), Vec3::splat(r), 0.0, 0.0, 0.0, 3, 12, THEME.characters.mob_eye_dark);
                if r > 2.0 * s {
                    mb.push_oriented_ellipsoid(Vec3::new(ex + 0.6 * s, ey + 0.8 * s, 18.2 * s), Vec3::splat(0.75 * s), 0.0, 0.0, 0.0, 2, 6, THEME.characters.eye_glint);
                }
            }
            for sx in [-3.4 * s, 3.4 * s] {
                mb.push_capsule_segment(
                    Vec3::new(sx, 10.5 * s, 16.2 * s),
                    Vec3::new(sx * 0.65, 4.2 * s, 18.5 * s),
                    1.9 * s,
                    0.35 * s,
                    10,
                    Color::srgb_u8(0xF8, 0xFA, 0xFC),
                );
            }
        }
        MobKind::Mantis => {
            mb.push_oriented_ellipsoid(Vec3::new(0.0, 12.0 * s, -5.0 * s), Vec3::new(12.2 * s, 9.6 * s, 15.0 * s), 0.0, 0.18, 0.0, 5, 18, fill_body);
            mb.push_capsule_segment(Vec3::new(0.0, 15.0 * s, 4.0 * s), Vec3::new(0.0, 24.0 * s, 9.5 * s), 5.8 * s, 5.0 * s, 12, fill_body);
            mb.push_oriented_ellipsoid(Vec3::new(0.0, 27.5 * s, 11.0 * s), Vec3::new(8.2 * s, 6.2 * s, 6.4 * s), 0.0, -0.2, 0.0, 4, 14, accent);
            for side in [-1.0_f32, 1.0] {
                // Суставчатые когти-косы спереди + 4 опорные лапы
                let shoulder = Vec3::new(side * 6.5 * s, 21.0 * s, 9.0 * s);
                let elbow = Vec3::new(side * 15.0 * s, 13.5 * s, 15.0 * s);
                let blade = Vec3::new(side * 9.5 * s, 6.0 * s, 21.0 * s);
                mb.push_capsule_segment(shoulder, elbow, 2.4 * s, 2.0 * s, 10, Color::srgb_u8(0x15, 0x80, 0x3D));
                mb.push_capsule_segment(elbow, blade, 2.2 * s, 0.45 * s, 10, Color::srgb_u8(0x16, 0x65, 0x34));
                for oz in [-11.0 * s, -3.0 * s] {
                    let leg_mid = Vec3::new(side * 15.5 * s, 11.0 * s, oz);
                    let leg_tip = Vec3::new(side * 18.5 * s, 1.5 * s, oz - 2.0 * s);
                    mb.push_capsule_segment(Vec3::new(side * 8.0 * s, 9.5 * s, oz), leg_mid, 1.8 * s, 1.4 * s, 8, dark);
                    mb.push_capsule_segment(leg_mid, leg_tip, 1.4 * s, 0.7 * s, 8, dark);
                }
                mb.push_oriented_ellipsoid(Vec3::new(side * 6.6 * s, 29.0 * s, 15.0 * s), Vec3::splat(3.4 * s), 0.0, 0.0, 0.0, 3, 12, Color::srgb_u8(0xFE, 0xF0, 0x8A));
                mb.push_oriented_ellipsoid(Vec3::new(side * 6.6 * s + 0.7 * s, 29.8 * s, 17.8 * s), Vec3::splat(1.0 * s), 0.0, 0.0, 0.0, 2, 6, THEME.characters.eye_glint);
                mb.push_capsule_segment(Vec3::new(side * 3.0 * s, 32.0 * s, 12.0 * s), Vec3::new(side * 8.0 * s, 40.0 * s, 17.0 * s), 0.9 * s, 0.35 * s, 8, Color::srgb_u8(0x15, 0x80, 0x3D));
            }
        }
        _ => {
            mb.push_oriented_ellipsoid(Vec3::new(0.0, 12.2 * s, 0.0), Vec3::new(16.8 * s, 11.8 * s, 14.5 * s), 0.0, 0.0, 0.0, 5, 20, fill_body);
            if matches!(
                kind,
                MobKind::Ladybug | MobKind::RhinoBeetle | MobKind::Scorpion | MobKind::Ant | MobKind::MiniCrab
            ) {
                for side in [-1.0_f32, 1.0] {
                    for oz in [-7.0 * s, 0.0, 7.0 * s] {
                        let root = Vec3::new(side * 12.5 * s, 8.8 * s, oz);
                        let knee = Vec3::new(side * 19.5 * s, 10.5 * s, oz * 1.15);
                        let foot = Vec3::new(side * 22.0 * s, 1.5 * s, oz * 1.2);
                        mb.push_capsule_segment(root, knee, 1.9 * s, 1.5 * s, 8, INK_DARK);
                        mb.push_capsule_segment(knee, foot, 1.5 * s, 0.7 * s, 8, INK_DARK);
                    }
                }
            }
            match kind {
                MobKind::Ladybug => {
                    mb.push_beveled_box(Vec3::new(0.0, 23.2 * s, -1.0 * s), Vec3::new(2.2 * s, 1.4 * s, 24.5 * s), 0.4 * s, INK_DARK);
                    mb.push_oriented_ellipsoid(Vec3::new(0.0, 13.0 * s, 12.2 * s), Vec3::new(9.5 * s, 6.8 * s, 6.2 * s), 0.0, 0.0, 0.0, 4, 14, Color::srgb_u8(0x1E, 0x29, 0x3B));
                    for side in [-1.0_f32, 1.0] {
                        mb.push_capsule_segment(Vec3::new(side * 3.5 * s, 18.2 * s, 14.0 * s), Vec3::new(side * 5.8 * s, 23.0 * s, 17.0 * s), 0.9 * s, 0.5 * s, 6, INK_DARK);
                        mb.push_oriented_ellipsoid(Vec3::new(side * 6.8 * s, 12.2 * s, 14.6 * s), Vec3::splat(2.1 * s), 0.0, 0.0, 0.0, 2, 8, Color::srgb_u8(0xFF, 0xFB, 0xEB));
                    }
                    mb.push_oriented_ellipsoid(Vec3::new(-4.8 * s, 22.2 * s, 1.0 * s), Vec3::new(4.2 * s, 1.4 * s, 5.5 * s), 0.2, 0.0, 0.0, 2, 8, Color::srgba(1.0, 1.0, 1.0, 0.35));
                    for (sx, sz) in [(-6.5 * s, -3.5 * s), (6.5 * s, -3.5 * s), (-5.2 * s, 5.5 * s), (5.2 * s, 5.5 * s), (-3.0 * s, -9.5 * s), (3.0 * s, -9.5 * s)] {
                        mb.push_oriented_ellipsoid(Vec3::new(sx, 22.0 * s, sz), Vec3::splat(2.7 * s), 0.0, 0.0, 0.0, 3, 12, THEME.characters.mob_ladybug_spot);
                    }
                }
                MobKind::RhinoBeetle => {
                    mb.push_oriented_ellipsoid(Vec3::new(0.0, 18.2 * s, -2.0 * s), Vec3::new(14.0 * s, 7.6 * s, 12.2 * s), 0.0, 0.0, 0.0, 4, 16, dark);
                    mb.push_beveled_box(Vec3::new(0.0, 24.5 * s, -2.5 * s), Vec3::new(1.8 * s, 1.2 * s, 19.0 * s), 0.3 * s, INK_DARK);
                    mb.push_ring_band(Vec3::new(0.0, 14.8 * s, 7.8 * s), 9.5 * s, 12.2 * s, 2.0 * s, 12, THEME.characters.brass_trim);
                    mb.push_capsule_segment(Vec3::new(0.0, 12.5 * s, 12.5 * s), Vec3::new(0.0, 21.0 * s, 21.0 * s), 4.0 * s, 2.4 * s, 12, THEME.characters.mob_rhino_horn);
                    mb.push_capsule_segment(Vec3::new(0.0, 21.0 * s, 21.0 * s), Vec3::new(0.0, 31.0 * s, 18.5 * s), 2.4 * s, 0.45 * s, 12, THEME.characters.mob_rhino_horn);
                    mb.push_capsule_segment(Vec3::new(0.0, 17.5 * s, 11.0 * s), Vec3::new(0.0, 23.0 * s, 14.5 * s), 2.0 * s, 0.45 * s, 8, THEME.characters.mob_rhino_horn);
                }
                MobKind::Scorpion => {
                    for side in [-1.0_f32, 1.0] {
                        mb.push_capsule_segment(Vec3::new(side * 12.0 * s, 11.0 * s, 8.0 * s), Vec3::new(side * 18.5 * s, 12.0 * s, 14.0 * s), 2.6 * s, 2.2 * s, 10, fill_body);
                        mb.push_capsule_segment(Vec3::new(side * 18.5 * s, 12.0 * s, 14.0 * s), Vec3::new(side * 22.5 * s, 13.5 * s, 20.5 * s), 2.4 * s, 0.6 * s, 8, fill_body);
                        mb.push_capsule_segment(Vec3::new(side * 18.5 * s, 12.0 * s, 14.0 * s), Vec3::new(side * 16.5 * s, 11.0 * s, 20.5 * s), 2.1 * s, 0.6 * s, 8, fill_body);
                    }
                    for r_z in [-6.0 * s, 0.0, 6.0 * s] {
                        mb.push_beveled_box(Vec3::new(0.0, 21.5 * s, r_z), Vec3::new(19.0 * s, 2.6 * s, 4.2 * s), 0.7 * s, dark);
                    }
                    // Изогнутый многосегментный хвост-жало над спиной
                    let t0 = Vec3::new(0.0, 14.0 * s, -12.0 * s);
                    let t1 = Vec3::new(0.0, 23.0 * s, -16.0 * s);
                    let t2 = Vec3::new(0.0, 30.5 * s, -10.0 * s);
                    let t3 = Vec3::new(0.0, 29.0 * s, -2.5 * s);
                    mb.push_capsule_segment(t0, t1, 3.4 * s, 2.9 * s, 10, fill_body);
                    mb.push_capsule_segment(t1, t2, 2.9 * s, 2.4 * s, 10, fill_body);
                    mb.push_oriented_ellipsoid(t2, Vec3::splat(4.4 * s), 0.0, 0.0, 0.0, 3, 12, THEME.characters.mob_scorpion_stinger);
                    mb.push_capsule_segment(t2, t3, 2.1 * s, 0.35 * s, 10, THEME.characters.mob_scorpion_stinger);
                }
                MobKind::Werewolf => {
                    for sx in [-10.0 * s, 10.0 * s] {
                        mb.push_capsule_segment(Vec3::new(sx, 18.0 * s, 2.0 * s), Vec3::new(sx * 1.15, 32.0 * s, -2.0 * s), 4.0 * s, 0.5 * s, 10, fill_body);
                        mb.push_capsule_segment(Vec3::new(sx * 0.9, 6.0 * s, 12.0 * s), Vec3::new(sx * 1.1, 1.5 * s, 17.0 * s), 2.8 * s, 1.4 * s, 8, dark);
                    }
                    mb.push_star_prism(Vec3::new(0.0, 14.5 * s, 7.2 * s), 12, 16.5 * s, 12.0 * s, 4.5 * s, 0.2, dark, fill_body);
                    mb.push_oriented_ellipsoid(Vec3::new(0.0, 11.0 * s, 13.5 * s), Vec3::new(7.8 * s, 5.8 * s, 6.8 * s), 0.0, 0.0, 0.0, 4, 14, Color::srgb_u8(0xCB, 0xD5, 0xE1));
                    for side in [-1.0_f32, 1.0] {
                        mb.push_capsule_segment(Vec3::new(side * 3.2 * s, 9.0 * s, 18.0 * s), Vec3::new(side * 3.0 * s, 6.2 * s, 18.8 * s), 1.0 * s, 0.25 * s, 6, Color::WHITE);
                    }
                    mb.push_capsule_segment(Vec3::new(0.0, 10.0 * s, -13.0 * s), Vec3::new(0.0, 16.5 * s, -22.0 * s), 3.6 * s, 1.5 * s, 10, dark);
                }
                MobKind::Ant => {
                    mb.push_oriented_ellipsoid(Vec3::new(0.0, 13.5 * s, 13.5 * s), Vec3::splat(7.2 * s), 0.0, 0.0, 0.0, 4, 14, fill_body);
                    for sx in [-5.5 * s, 5.5 * s] {
                        mb.push_capsule_segment(Vec3::new(sx, 11.0 * s, 18.0 * s), Vec3::new(sx * 0.55, 10.5 * s, 25.0 * s), 2.3 * s, 0.4 * s, 10, THEME.characters.mob_ant_mandible);
                    }
                }
                MobKind::CaveMonster => {
                    for (ox, oz, rad, h) in [
                        (-6.8 * s, 0.0, 5.4 * s, 21.0 * s),
                        (6.8 * s, 0.0, 5.6 * s, 22.5 * s),
                        (0.0, -5.2 * s, 4.6 * s, 18.0 * s),
                    ] {
                        mb.push_faceted_gem(
                            Vec3::new(ox, 17.0 * s + h * 0.4, oz),
                            rad,
                            h,
                            6,
                            Color::srgb_u8(0xBA, 0xE6, 0xFD),
                            THEME.characters.mob_cave_crystal,
                        );
                    }
                    for side in [-1.0_f32, 1.0] {
                        mb.push_faceted_gem(
                            Vec3::new(side * 15.5 * s, 13.0 * s, 3.0 * s),
                            3.8 * s,
                            10.0 * s,
                            5,
                            Color::srgb_u8(0xBA, 0xE6, 0xFD),
                            THEME.characters.mob_cave_crystal,
                        );
                    }
                    mb.push_beveled_box(Vec3::new(0.0, 8.0 * s, 0.0), Vec3::new(28.0 * s, 12.0 * s, 22.0 * s), 2.6 * s, dark);
                }
                MobKind::MiniCrab => {
                    for side in [-1.0_f32, 1.0] {
                        mb.push_capsule_segment(Vec3::new(side * 14.0 * s, 11.0 * s, 4.0 * s), Vec3::new(side * 20.5 * s, 12.5 * s, 7.0 * s), 3.0 * s, 2.5 * s, 10, dark);
                        mb.push_capsule_segment(Vec3::new(side * 20.5 * s, 12.5 * s, 7.0 * s), Vec3::new(side * 25.0 * s, 14.5 * s, 14.0 * s), 2.9 * s, 0.8 * s, 10, THEME.characters.mob_crab_claw);
                        mb.push_capsule_segment(Vec3::new(side * 20.5 * s, 12.5 * s, 7.0 * s), Vec3::new(side * 18.5 * s, 11.0 * s, 14.0 * s), 2.4 * s, 0.8 * s, 10, THEME.characters.mob_crab_claw);
                    }
                }
                _ => {}
            }
            let eye_c = if matches!(kind, MobKind::Werewolf | MobKind::CaveMonster | MobKind::Scorpion) {
                THEME.characters.mob_eye_dark
            } else {
                THEME.characters.mob_eye_light
            };
            for side in [-1.0_f32, 1.0] {
                mb.push_oriented_ellipsoid(Vec3::new(side * 5.0 * s, 15.0 * s, 14.0 * s), Vec3::splat(2.6 * s), 0.0, 0.0, 0.0, 3, 12, eye_c);
                mb.push_oriented_ellipsoid(Vec3::new(side * 5.0 * s + 0.6 * s, 15.8 * s, 16.2 * s), Vec3::splat(0.8 * s), 0.0, 0.0, 0.0, 2, 6, THEME.characters.eye_glint);
            }
        }
    }

    mb.build()
}

/// Строит детализированный высокополигональный 3D-меш босса (все 5 `BossKind` + Phase 2 + hit_flash).
pub fn build_boss_mesh(catalog: &GameCatalog, kind: BossKind, phase: u8, hit_flash: bool) -> Mesh {
    let mut mb = ColorMeshBuilder::new();
    let s = SIM_TO_WORLD * 1.16;
    let def = catalog.boss_by_id.get(&kind);
    let body_raw = def
        .map(|b| parse_theme_color_or(&b.body_color, THEME.ui.amber_warm))
        .unwrap_or(THEME.ui.amber_warm);
    let accent = def
        .map(|b| parse_theme_color_or(&b.accent_color, THEME.ui.gold))
        .unwrap_or(THEME.ui.gold);
    let body_fill = if hit_flash {
        THEME.characters.boss_hit_flash
    } else {
        body_raw
    };

    match kind {
        BossKind::KingBeetle => {
            mb.push_beveled_box(Vec3::new(0.0, 12.0 * s, -18.0 * s), Vec3::new(62.0 * s, 6.6 * s, 34.0 * s), 1.8 * s, Color::srgb_u8(0xDC, 0x26, 0x26));
            mb.push_oriented_ellipsoid(Vec3::new(0.0, 22.0 * s, 0.0), Vec3::new(37.5 * s, 26.5 * s, 33.5 * s), 0.0, 0.0, 0.0, 6, 22, body_fill);
            mb.push_beveled_box(Vec3::new(0.0, 47.0 * s, 0.0), Vec3::new(5.4 * s, 4.4 * s, 52.0 * s), 1.0 * s, THEME.characters.king_beetle_stripe);
            // Позолоченные рёбра надкрылий и боевые мандибулы спереди
            for side in [-1.0_f32, 1.0] {
                mb.push_torus_arc(Vec3::new(side * 12.0 * s, 27.0 * s, -2.0 * s), 23.0 * s, 2.2 * s, -0.8, 0.9, 10, 6, side * 0.45, 0.35, 0.0, THEME.characters.king_beetle_gold);
                mb.push_capsule_segment(Vec3::new(side * 11.0 * s, 16.0 * s, 29.0 * s), Vec3::new(side * 5.0 * s, 15.0 * s, 42.0 * s), 3.6 * s, 0.7 * s, 8, THEME.characters.king_beetle_gold);
            }
            // 6 мощных лап жука-короля
            for side in [-1.0_f32, 1.0] {
                for oz in [-16.0 * s, 0.0, 16.0 * s] {
                    let hip = Vec3::new(side * 28.0 * s, 14.0 * s, oz);
                    let knee = Vec3::new(side * 42.0 * s, 18.0 * s, oz * 1.1);
                    let foot = Vec3::new(side * 47.0 * s, 2.0 * s, oz * 1.15);
                    mb.push_capsule_segment(hip, knee, 3.8 * s, 3.0 * s, 10, INK_DARK);
                    mb.push_capsule_segment(knee, foot, 3.0 * s, 1.4 * s, 10, INK_DARK);
                }
            }
            // Изогнутые золотые рога оленя + многозубчатая корона с гранёными самоцветами
            for side in [-1.0_f32, 1.0] {
                let h0 = Vec3::new(side * 16.0 * s, 33.0 * s, 16.0 * s);
                let h1 = Vec3::new(side * 23.0 * s, 50.0 * s, 20.0 * s);
                let h2 = Vec3::new(side * 16.5 * s, 66.0 * s, 23.0 * s);
                mb.push_capsule_segment(h0, h1, 5.8 * s, 3.8 * s, 12, THEME.characters.king_beetle_gold);
                mb.push_capsule_segment(h1, h2, 3.8 * s, 0.9 * s, 12, THEME.characters.king_beetle_gold);
            }
            mb.push_tapered_cylinder(Vec2::ZERO, 44.0 * s, 55.0 * s, 15.0 * s, 17.2 * s, 14, THEME.characters.king_beetle_gold, true);
            for i in 0..6usize {
                let a = (i as f32) * std::f32::consts::TAU / 6.0;
                let px = a.cos() * 14.5 * s;
                let pz = a.sin() * 14.5 * s;
                mb.push_tapered_cylinder(Vec2::new(px, pz), 54.5 * s, 63.0 * s, 3.2 * s, 0.5 * s, 8, THEME.characters.king_beetle_gold, true);
                mb.push_faceted_gem(Vec3::new(px, 64.2 * s, pz), 2.2 * s, 4.0 * s, 6, THEME.characters.eye_glint, THEME.characters.king_beetle_stripe);
            }
            for side in [-1.0_f32, 1.0] {
                mb.push_oriented_ellipsoid(Vec3::new(side * 12.0 * s, 28.0 * s, 31.5 * s), Vec3::splat(4.0 * s), 0.0, 0.0, 0.0, 3, 12, Color::srgb_u8(0xFE, 0xF0, 0x8A));
                mb.push_oriented_ellipsoid(Vec3::new(side * 12.0 * s + 1.0 * s, 29.2 * s, 34.8 * s), Vec3::splat(1.2 * s), 0.0, 0.0, 0.0, 2, 6, THEME.characters.eye_glint);
            }
        }
        BossKind::StumpSnail => {
            mb.push_oriented_ellipsoid(Vec3::new(0.0, 12.0 * s, 0.0), Vec3::new(42.0 * s, 12.5 * s, 22.0 * s), 0.0, 0.0, 0.0, 5, 18, body_fill);
            mb.push_oriented_ellipsoid(Vec3::new(-6.0 * s, 36.0 * s, -4.0 * s), Vec3::splat(30.5 * s), 0.0, 0.0, 0.0, 6, 22, THEME.characters.snail_shell);
            mb.push_torus_arc(Vec3::new(-6.0 * s, 36.0 * s, 26.2 * s), 16.0 * s, 3.2 * s, 0.0, std::f32::consts::TAU, 20, 7, 0.0, std::f32::consts::FRAC_PI_2, 0.0, THEME.characters.snail_shell_spiral);
            mb.push_torus_arc(Vec3::new(-6.0 * s, 36.0 * s, 28.2 * s), 7.4 * s, 2.2 * s, 0.0, std::f32::consts::TAU, 16, 6, 0.0, std::f32::consts::FRAC_PI_2, 0.0, darken(THEME.characters.snail_shell_spiral, 0.85));
            // Пучки мха, золотой грибок и трутовик на раковине улитки-пня
            mb.push_oriented_ellipsoid(Vec3::new(-18.0 * s, 60.0 * s, -6.0 * s), Vec3::new(9.5 * s, 4.2 * s, 7.5 * s), 0.0, 0.0, 0.25, 3, 10, Color::srgb_u8(0x16, 0xA3, 0x4A));
            mb.push_tapered_cylinder(Vec2::new(-10.0 * s, -12.0 * s), 61.0 * s, 70.0 * s, 2.8 * s, 2.2 * s, 8, Color::srgb_u8(0xFF, 0xFB, 0xEB), true);
            mb.push_dome(Vec3::new(-10.0 * s, 69.5 * s, -12.0 * s), Vec3::new(7.4 * s, 5.0 * s, 7.4 * s), 0.0, 0.0, 0.0, 3, 10, THEME.characters.king_beetle_gold);
            mb.push_dome(Vec3::new(-28.0 * s, 41.0 * s, 4.0 * s), Vec3::new(9.0 * s, 3.2 * s, 6.5 * s), 0.3, 0.0, 0.0, 3, 10, Color::srgb_u8(0xFB, 0xBF, 0x24));
            mb.push_oriented_ellipsoid(Vec3::new(24.0 * s, 28.0 * s, 8.0 * s), Vec3::new(12.0 * s, 13.5 * s, 12.0 * s), 0.0, 0.0, 0.0, 4, 16, body_fill);
            mb.push_beveled_box(Vec3::new(25.0 * s, 22.0 * s, 19.2 * s), Vec3::new(8.0 * s, 2.2 * s, 2.0 * s), 0.5 * s, INK_DARK);
            for sx in [20.0 * s, 30.0 * s] {
                mb.push_capsule_segment(Vec3::new(sx, 37.0 * s, 10.0 * s), Vec3::new(sx, 49.0 * s, 11.5 * s), 2.1 * s, 1.6 * s, 10, INK_DARK);
                mb.push_oriented_ellipsoid(Vec3::new(sx, 50.5 * s, 11.5 * s), Vec3::splat(4.0 * s), 0.0, 0.0, 0.0, 3, 12, Color::WHITE);
                mb.push_oriented_ellipsoid(Vec3::new(sx, 50.5 * s, 14.8 * s), Vec3::splat(1.9 * s), 0.0, 0.0, 0.0, 2, 8, INK_DARK);
                mb.push_oriented_ellipsoid(Vec3::new(sx + 0.6 * s, 51.3 * s, 16.4 * s), Vec3::splat(0.75 * s), 0.0, 0.0, 0.0, 2, 6, THEME.characters.eye_glint);
            }
        }
        BossKind::MondoChick => {
            let c = s * 1.24;
            mb.push_oriented_ellipsoid(Vec3::new(0.0, 24.0 * c, 0.0), Vec3::new(30.0 * c, 27.0 * c, 26.0 * c), 0.0, 0.0, 0.0, 6, 22, body_fill);
            mb.push_oriented_ellipsoid(Vec3::new(0.0, 51.0 * c, 0.0), Vec3::splat(22.5 * c), 0.0, 0.0, 0.0, 5, 20, body_fill);
            // Скульптурный веер хвостовых перьев сзади
            for tail_ang in [-2.0_f32, -1.57, -1.14] {
                mb.push_petal_blade(
                    Vec3::new(0.0, 24.0 * c, -22.0 * c),
                    tail_ang,
                    22.0 * c,
                    9.0 * c,
                    8.0 * c,
                    3.0 * c,
                    accent,
                    THEME.characters.mondo_crown,
                );
            }
            // Воротник из треснутой яичной скорлупы у основания цыплёнка
            mb.push_star_prism(Vec3::new(0.0, 12.5 * c, 0.0), 16, 33.0 * c, 26.5 * c, 12.0 * c, 0.2, Color::srgb_u8(0xFF, 0xFB, 0xEB), Color::srgb_u8(0xE2, 0xE8, 0xF0));
            mb.push_oriented_ellipsoid(Vec3::new(-29.0 * c, 24.0 * c, 0.0), Vec3::new(9.8 * c, 15.5 * c, 10.2 * c), 0.0, 0.0, 0.35, 4, 14, accent);
            mb.push_oriented_ellipsoid(Vec3::new(29.0 * c, 24.0 * c, 0.0), Vec3::new(9.8 * c, 15.5 * c, 10.2 * c), 0.0, 0.0, -0.35, 4, 14, accent);
            // Лапки с пальцами
            for side in [-1.0_f32, 1.0] {
                mb.push_capsule_segment(Vec3::new(side * 11.0 * c, 6.0 * c, 2.0 * c), Vec3::new(side * 11.0 * c, 1.5 * c, 4.0 * c), 3.0 * c, 2.2 * c, 8, THEME.characters.chick_beak);
                for toe in [-0.35_f32, 0.0, 0.35] {
                    mb.push_capsule_segment(
                        Vec3::new(side * 11.0 * c, 1.5 * c, 4.0 * c),
                        Vec3::new(side * 11.0 * c + toe * 10.0 * c, 1.2 * c, 12.5 * c),
                        1.7 * c,
                        0.7 * c,
                        6,
                        THEME.characters.chick_beak,
                    );
                }
            }
            mb.push_tapered_cylinder(Vec2::ZERO, 68.0 * c, 82.0 * c, 15.0 * c, 17.2 * c, 14, THEME.characters.mondo_crown, true);
            for i in 0..6usize {
                let a = (i as f32) * std::f32::consts::TAU / 6.0;
                mb.push_tapered_cylinder(Vec2::new(a.cos() * 14.5 * c, a.sin() * 14.5 * c), 81.5 * c, 90.0 * c, 3.0 * c, 0.4 * c, 8, THEME.characters.mondo_crown, true);
                mb.push_faceted_gem(Vec3::new(a.cos() * 14.5 * c, 91.0 * c, a.sin() * 14.5 * c), 1.8 * c, 3.2 * c, 5, Color::srgb_u8(0xFB, 0x71, 0x85), Color::srgb_u8(0xE1, 0x1D, 0x48));
            }
            mb.push_capsule_segment(Vec3::new(0.0, 49.0 * c, 20.5 * c), Vec3::new(0.0, 46.5 * c, 32.5 * c), 6.2 * c, 0.8 * c, 12, THEME.characters.chick_beak);
            mb.push_capsule_segment(Vec3::new(0.0, 45.0 * c, 20.5 * c), Vec3::new(0.0, 43.2 * c, 29.0 * c), 4.4 * c, 0.7 * c, 10, darken(THEME.characters.chick_beak, 0.82));
            for side in [-1.0_f32, 1.0] {
                mb.push_oriented_ellipsoid(Vec3::new(side * 8.8 * c, 54.0 * c, 20.4 * c), Vec3::splat(3.6 * c), 0.0, 0.0, 0.0, 3, 12, INK_DARK);
                mb.push_oriented_ellipsoid(Vec3::new(side * 8.8 * c + 1.0 * c, 55.2 * c, 23.4 * c), Vec3::splat(1.2 * c), 0.0, 0.0, 0.0, 2, 6, THEME.characters.eye_glint);
                mb.push_oriented_ellipsoid(Vec3::new(side * 12.2 * c, 48.0 * c, 19.0 * c), Vec3::new(3.4 * c, 2.2 * c, 2.0 * c), 0.0, 0.0, 0.0, 2, 8, THEME.characters.cheek_blush);
            }
        }
        BossKind::CoconutCrab => {
            for side in [-1.0_f32, 1.0] {
                for oz in [-14.0 * s, 0.0, 12.0 * s] {
                    let hip = Vec3::new(side * 28.0 * s, 14.0 * s, oz);
                    let knee = Vec3::new(side * 45.0 * s, 18.0 * s, oz * 1.1);
                    let foot = Vec3::new(side * 52.0 * s, 2.0 * s, oz * 1.2);
                    mb.push_capsule_segment(hip, knee, 3.8 * s, 3.0 * s, 10, body_fill);
                    mb.push_capsule_segment(knee, foot, 3.0 * s, 1.4 * s, 10, body_fill);
                }
                mb.push_capsule_segment(Vec3::new(side * 26.0 * s, 22.0 * s, 8.0 * s), Vec3::new(side * 41.0 * s, 26.0 * s, 14.0 * s), 4.5 * s, 3.8 * s, 10, body_fill);
                // Двухстворчатые раскрытые клешни кокосового краба
                mb.push_capsule_segment(Vec3::new(side * 41.0 * s, 26.0 * s, 14.0 * s), Vec3::new(side * 50.0 * s, 31.0 * s, 26.0 * s), 7.4 * s, 2.2 * s, 12, body_fill);
                mb.push_capsule_segment(Vec3::new(side * 41.0 * s, 26.0 * s, 14.0 * s), Vec3::new(side * 35.0 * s, 22.0 * s, 25.0 * s), 5.6 * s, 1.8 * s, 10, body_fill);
            }
            mb.push_oriented_ellipsoid(Vec3::new(0.0, 26.0 * s, 0.0), Vec3::new(36.5 * s, 28.5 * s, 32.5 * s), 0.0, 0.0, 0.0, 6, 22, THEME.characters.coconut_shell);
            mb.push_oriented_ellipsoid(Vec3::new(0.0, 18.0 * s, 18.5 * s), Vec3::new(24.5 * s, 14.5 * s, 14.5 * s), 0.0, 0.0, 0.0, 4, 16, THEME.characters.coconut_meat);
            // Тропические ракушки-наросты на кокосовом панцире
            for (bx, by, bz) in [(-22.0 * s, 40.0 * s, 8.0 * s), (24.0 * s, 36.0 * s, -6.0 * s), (-10.0 * s, 47.0 * s, -16.0 * s)] {
                mb.push_faceted_gem(Vec3::new(bx, by, bz), 3.6 * s, 5.2 * s, 5, Color::WHITE, THEME.characters.crystal_cyan);
            }
            // Кокосовые глазки сверху скорлупы + глаза краба на стебельках
            for (gx, gz) in [(-7.5 * s, -6.0 * s), (7.5 * s, -6.0 * s), (0.0, -14.0 * s)] {
                mb.push_oriented_ellipsoid(Vec3::new(gx, 52.8 * s, gz), Vec3::new(3.8 * s, 1.8 * s, 3.8 * s), 0.0, 0.0, 0.0, 2, 8, INK_DARK);
            }
            for side in [-1.0_f32, 1.0] {
                mb.push_capsule_segment(Vec3::new(side * 9.0 * s, 26.0 * s, 27.0 * s), Vec3::new(side * 11.2 * s, 33.5 * s, 31.0 * s), 2.2 * s, 1.8 * s, 8, body_fill);
                mb.push_oriented_ellipsoid(Vec3::new(side * 11.2 * s, 34.8 * s, 31.5 * s), Vec3::splat(4.4 * s), 0.0, 0.0, 0.0, 3, 12, THEME.characters.mob_eye_dark);
                mb.push_oriented_ellipsoid(Vec3::new(side * 11.2 * s + 1.1 * s, 36.0 * s, 35.0 * s), Vec3::splat(1.3 * s), 0.0, 0.0, 0.0, 2, 6, THEME.characters.eye_glint);
            }
        }
        BossKind::TunnelGolem => {
            let shard_col = if phase == 2 {
                Color::srgb_u8(0xF4, 0x3F, 0x5E)
            } else {
                Color::srgb_u8(0x38, 0xBD, 0xF8)
            };
            let core_col = if phase == 2 {
                Color::srgb_u8(0xFB, 0x71, 0x85)
            } else {
                Color::srgb_u8(0x7D, 0xD3, 0xFC)
            };
            // Гранёные кристаллы, наплечники и массивные руки-кулаки голема
            for side in [-1.0_f32, 1.0] {
                mb.push_faceted_gem(Vec3::new(side * 36.0 * s, 52.0 * s, 0.0), 10.2 * s, 38.0 * s, 6, core_col, shard_col);
                mb.push_beveled_box(Vec3::new(side * 35.0 * s, 44.0 * s, 0.0), Vec3::new(16.0 * s, 12.0 * s, 20.0 * s), 2.6 * s, body_fill);
                mb.push_beveled_box(Vec3::new(side * 35.0 * s, 20.0 * s, 6.0 * s), Vec3::new(17.0 * s, 32.0 * s, 17.0 * s), 2.8 * s, Color::srgb_u8(0x1E, 0x29, 0x3B));
                mb.push_beveled_box(Vec3::new(side * 35.0 * s, 7.5 * s, 9.5 * s), Vec3::new(20.0 * s, 12.0 * s, 20.0 * s), 2.6 * s, body_fill);
                mb.push_faceted_gem(Vec3::new(side * 35.0 * s, 8.5 * s, 19.5 * s), 3.4 * s, 6.2 * s, 4, Color::WHITE, shard_col);
            }
            // Массивный торс + руническое кольцо вокруг ядра + шлем с надбровьем
            mb.push_beveled_box(Vec3::new(0.0, 26.0 * s, 0.0), Vec3::new(58.0 * s, 48.0 * s, 32.0 * s), 4.8 * s, body_fill);
            mb.push_oriented_ellipsoid(Vec3::new(0.0, 24.0 * s, 16.5 * s), Vec3::splat(11.4 * s), 0.0, 0.0, 0.0, 4, 16, Color::srgb_u8(0x0F, 0x17, 0x2A));
            mb.push_torus_arc(Vec3::new(0.0, 24.0 * s, 16.8 * s), 13.5 * s, 1.8 * s, 0.0, std::f32::consts::TAU, 18, 6, 0.0, std::f32::consts::FRAC_PI_2, 0.0, THEME.characters.brass_trim);
            mb.push_faceted_gem(Vec3::new(0.0, 24.0 * s, 18.2 * s), 7.2 * s, 12.8 * s, 6, Color::WHITE, core_col);
            mb.push_beveled_box(Vec3::new(0.0, 62.0 * s, 0.0), Vec3::new(42.0 * s, 28.0 * s, 28.0 * s), 3.6 * s, body_fill);
            mb.push_beveled_box(Vec3::new(0.0, 70.0 * s, 13.8 * s), Vec3::new(34.0 * s, 5.2 * s, 6.0 * s), 1.4 * s, THEME.characters.tunnel_arch);
            mb.push_faceted_gem(Vec3::new(0.0, 82.0 * s, 0.0), 6.8 * s, 17.0 * s, 6, core_col, shard_col);
            mb.push_beveled_box(Vec3::new(0.0, 62.0 * s, 14.2 * s), Vec3::new(28.0 * s, 8.8 * s, 2.8 * s), 0.8 * s, Color::srgb_u8(0x0F, 0x17, 0x2A));
            mb.push_oriented_ellipsoid(Vec3::new(-7.0 * s, 62.0 * s, 15.8 * s), Vec3::splat(3.2 * s), 0.0, 0.0, 0.0, 3, 12, shard_col);
            mb.push_oriented_ellipsoid(Vec3::new(7.0 * s, 62.0 * s, 15.8 * s), Vec3::splat(3.2 * s), 0.0, 0.0, 0.0, 3, 12, shard_col);
        }
    }

    mb.build()
}

/// Строит 3D-меш Robo-моба (`drawRoboMobs` L2347–2444).
pub fn build_robo_mob_mesh(catalog: &GameCatalog, kind: RoboMobKind, hit_flash: bool) -> Mesh {
    let mut mb = ColorMeshBuilder::new();
    let s = SIM_TO_WORLD * 1.16;
    let def = catalog.robo.robo_mobs.get(&kind);
    let body_raw = def
        .map(|d| parse_theme_color_or(&d.body_color, THEME.ui.sky))
        .unwrap_or(THEME.ui.sky);
    let accent = def
        .map(|d| parse_theme_color_or(&d.accent_color, Color::srgb_u8(0x22, 0xD3, 0xEE)))
        .unwrap_or(Color::srgb_u8(0x22, 0xD3, 0xEE));
    let body_fill = if hit_flash {
        THEME.characters.mob_hit_flash
    } else {
        body_raw
    };

    if matches!(kind, RoboMobKind::Cogmower | RoboMobKind::GoldenCogmower) {
        mb.push_tapered_cylinder(Vec2::ZERO, 4.0 * s, 14.5 * s, 15.6 * s, 15.6 * s, 24, body_fill, true);
        mb.push_tapered_cylinder(Vec2::ZERO, 14.5 * s, 18.0 * s, 7.0 * s, 6.2 * s, 16, accent, true);
        mb.push_dome(Vec3::new(0.0, 17.8 * s, 0.0), Vec3::new(6.0 * s, 4.2 * s, 6.0 * s), 0.0, 0.0, 0.0, 3, 12, THEME.characters.brass_trim);
        mb.push_ring_band(Vec3::new(0.0, 14.5 * s, 0.0), 10.5 * s, 15.8 * s, 1.8 * s, 24, darken(body_fill, 0.78));
        mb.push_torus_arc(Vec3::new(0.0, 6.2 * s, 0.0), 15.8 * s, 1.2 * s, 0.0, std::f32::consts::TAU, 20, 6, 0.0, 0.0, 0.0, THEME.characters.metal_trim);
        mb.push_beveled_box(Vec3::new(0.0, 10.2 * s, 14.2 * s), Vec3::new(14.0 * s, 4.2 * s, 3.2 * s), 0.7 * s, Color::srgb_u8(0x0F, 0x17, 0x2A));
        for side in [-1.0_f32, 1.0] {
            mb.push_oriented_ellipsoid(Vec3::new(side * 3.8 * s, 10.2 * s, 15.6 * s), Vec3::splat(1.7 * s), 0.0, 0.0, 0.0, 2, 8, accent);
            mb.push_oriented_ellipsoid(Vec3::new(side * 3.8 * s + 0.45 * s, 10.7 * s, 17.0 * s), Vec3::splat(0.55 * s), 0.0, 0.0, 0.0, 2, 6, THEME.characters.eye_glint);
        }
        for t in 0..10usize {
            let a = (t as f32) * std::f32::consts::TAU / 10.0;
            let base = Vec3::new(a.cos() * 14.0 * s, 9.0 * s, a.sin() * 14.0 * s);
            let tip = Vec3::new((a + 0.14).cos() * 22.0 * s, 9.0 * s, (a + 0.14).sin() * 22.0 * s);
            mb.push_capsule_segment(base, tip, 3.0 * s, 1.4 * s, 8, accent);
        }
    } else {
        let sc = if kind == RoboMobKind::MegaMechsquito { 1.28 * s } else { s };
        mb.push_beveled_box(Vec3::new(0.0, 18.0 * sc, 0.0), Vec3::new(30.4 * sc, 20.4 * sc, 22.4 * sc), 3.2 * sc, body_fill);
        mb.push_beveled_box(Vec3::new(0.0, 20.0 * sc, 11.4 * sc), Vec3::new(20.4 * sc, 6.4 * sc, 2.6 * sc), 0.7 * sc, Color::srgb_u8(0x0F, 0x17, 0x2A));
        mb.push_faceted_gem(Vec3::new(0.0, 13.0 * sc, 11.8 * sc), 3.2 * sc, 5.4 * sc, 6, Color::WHITE, accent);
        for side in [-1.0_f32, 1.0] {
            mb.push_oriented_ellipsoid(Vec3::new(side * 4.5 * sc, 20.0 * sc, 12.8 * sc), Vec3::splat(2.3 * sc), 0.0, 0.0, 0.0, 3, 10, accent);
            mb.push_oriented_ellipsoid(Vec3::new(side * 4.5 * sc + 0.55 * sc, 20.6 * sc, 14.8 * sc), Vec3::splat(0.75 * sc), 0.0, 0.0, 0.0, 2, 6, THEME.characters.eye_glint);
            mb.push_beveled_box(Vec3::new(side * 15.6 * sc, 18.0 * sc, 0.0), Vec3::new(2.4 * sc, 9.6 * sc, 8.6 * sc), 0.5 * sc, THEME.characters.metal_trim);
            mb.push_capsule_segment(Vec3::new(side * 6.0 * sc, 28.0 * sc, -2.5 * sc), Vec3::new(side * 22.0 * sc, 29.8 * sc, -5.5 * sc), 0.8 * sc, 0.35 * sc, 6, THEME.characters.metal_trim);
        }
        mb.push_oriented_ellipsoid(Vec3::new(-14.5 * sc, 28.0 * sc, -4.0 * sc), Vec3::new(11.2 * sc, 2.0 * sc, 5.6 * sc), 0.0, -0.35, 0.25, 3, 14, Color::srgba(56.0 / 255.0, 189.0 / 255.0, 248.0 / 255.0, 0.74));
        mb.push_oriented_ellipsoid(Vec3::new(14.5 * sc, 28.0 * sc, -4.0 * sc), Vec3::new(11.2 * sc, 2.0 * sc, 5.6 * sc), 0.0, 0.35, -0.25, 3, 14, Color::srgba(56.0 / 255.0, 189.0 / 255.0, 248.0 / 255.0, 0.74));
        mb.push_capsule_segment(Vec3::new(0.0, 14.0 * sc, -11.0 * sc), Vec3::new(0.0, 16.5 * sc, -19.0 * sc), 3.0 * sc, 0.4 * sc, 10, accent);
        for sx in [-5.5 * sc, 5.5 * sc] {
            mb.push_capsule_segment(Vec3::new(sx, 27.5 * sc, 3.0 * sc), Vec3::new(sx * 1.25, 34.0 * sc, 5.0 * sc), 1.0 * sc, 0.7 * sc, 8, accent);
            mb.push_oriented_ellipsoid(Vec3::new(sx * 1.25, 34.6 * sc, 5.0 * sc), Vec3::splat(1.3 * sc), 0.0, 0.0, 0.0, 2, 6, THEME.characters.brass_trim);
        }
    }

    mb.build()
}

/// Строит детализированный 3D-меш муравья из Ant Challenge (`drawAntChallengeMobs` L2446–2542).
pub fn build_ant_mob_mesh(catalog: &GameCatalog, kind: AntMobVariantKind, hit_flash: bool) -> Mesh {
    let mut mb = ColorMeshBuilder::new();
    let is_giant = kind == AntMobVariantKind::GiantAnt;
    let is_flying = kind == AntMobVariantKind::FlyingAnt;
    let scale = if is_giant {
        1.44 * 1.08
    } else if kind == AntMobVariantKind::ArmyAnt {
        1.18 * 1.08
    } else {
        1.04 * 1.08
    };
    let s = SIM_TO_WORLD * scale;

    let def = catalog.ant_mob_by_kind.get(&kind);
    let fill = if hit_flash {
        THEME.characters.mob_hit_flash
    } else {
        def.map(|d| parse_theme_color_or(&d.body_color, THEME.ui.danger))
            .unwrap_or(THEME.ui.danger)
    };
    let accent = if hit_flash {
        THEME.characters.mob_hit_flash
    } else {
        def.map(|d| parse_theme_color_or(&d.accent_color, THEME.ui.amber))
            .unwrap_or(THEME.ui.amber)
    };

    // 6 суставчатых ножек
    for l in [-1.0_f32, 0.0, 1.0] {
        for side in [-1.0_f32, 1.0] {
            let root = Vec3::new(side * 6.5 * s, 9.0 * s, l * 4.5 * s);
            let knee = Vec3::new(side * 12.5 * s, 10.5 * s, l * 6.5 * s);
            let foot = Vec3::new(side * 16.0 * s, 1.5 * s, l * 7.5 * s);
            mb.push_capsule_segment(root, knee, 1.7 * s, 1.3 * s, 8, INK_DARK);
            mb.push_capsule_segment(knee, foot, 1.3 * s, 0.65 * s, 8, INK_DARK);
        }
    }
    if is_flying {
        for side in [-1.0_f32, 1.0] {
            mb.push_oriented_ellipsoid(Vec3::new(side * 12.5 * s, 20.5 * s, -2.0 * s), Vec3::new(10.5 * s, 2.0 * s, 5.0 * s), 0.0, side * 0.35, -side * 0.25, 3, 14, Color::srgba(224.0 / 255.0, 242.0 / 255.0, 254.0 / 255.0, 0.85));
            mb.push_capsule_segment(Vec3::new(side * 4.5 * s, 20.0 * s, -0.5 * s), Vec3::new(side * 20.0 * s, 22.0 * s, -3.5 * s), 0.75 * s, 0.3 * s, 6, INK_DARK);
        }
    }

    // Брюшко, грудь, голова, жвалы и антенны
    mb.push_oriented_ellipsoid(Vec3::new(0.0, 11.5 * s, -9.5 * s), Vec3::new(9.6 * s, 9.0 * s, 10.8 * s), 0.0, 0.0, 0.0, 5, 18, fill);
    mb.push_ring_band(Vec3::new(0.0, 12.0 * s, -9.5 * s), 7.2 * s, 9.9 * s, 3.6 * s, 18, accent);
    mb.push_capsule_segment(Vec3::new(0.0, 11.0 * s, -18.5 * s), Vec3::new(0.0, 13.0 * s, -24.5 * s), 1.6 * s, 0.3 * s, 8, INK_DARK);
    mb.push_oriented_ellipsoid(Vec3::new(0.0, 13.0 * s, 0.5 * s), Vec3::splat(7.2 * s), 0.0, 0.0, 0.0, 4, 14, fill);
    mb.push_oriented_ellipsoid(Vec3::new(0.0, 15.0 * s, 10.5 * s), Vec3::new(8.0 * s, 7.2 * s, 7.2 * s), 0.0, 0.0, 0.0, 4, 16, fill);
    for sx in [-4.5 * s, 4.5 * s] {
        mb.push_capsule_segment(Vec3::new(sx, 19.5 * s, 12.5 * s), Vec3::new(sx * 1.4, 27.5 * s, 15.5 * s), 1.4 * s, 0.45 * s, 8, accent);
        mb.push_capsule_segment(Vec3::new(sx * 0.8, 12.0 * s, 16.0 * s), Vec3::new(sx * 0.45, 11.0 * s, 21.5 * s), 1.7 * s, 0.35 * s, 8, INK_DARK);
    }
    if matches!(kind, AntMobVariantKind::ArmyAnt | AntMobVariantKind::GiantAnt) {
        mb.push_tapered_cylinder(Vec2::new(0.0, 0.5 * s), 18.0 * s, 26.5 * s, 3.0 * s, 0.4 * s, 8, accent, true);
        mb.push_ring_band(Vec3::new(0.0, 18.0 * s, 0.5 * s), 2.8 * s, 4.2 * s, 1.4 * s, 10, THEME.characters.metal_trim);
    }
    for side in [-1.0_f32, 1.0] {
        mb.push_oriented_ellipsoid(Vec3::new(side * 2.8 * s, 17.0 * s, 16.6 * s), Vec3::splat(2.1 * s), 0.0, 0.0, 0.0, 3, 10, THEME.effects.token_bg);
        mb.push_oriented_ellipsoid(Vec3::new(side * 2.8 * s, 17.0 * s, 18.1 * s), Vec3::splat(1.05 * s), 0.0, 0.0, 0.0, 2, 8, INK_DARK);
        mb.push_oriented_ellipsoid(Vec3::new(side * 2.8 * s + 0.35 * s, 17.5 * s, 19.0 * s), Vec3::splat(0.45 * s), 0.0, 0.0, 0.0, 2, 6, THEME.characters.eye_glint);
    }

    mb.build()
}

fn build_disc_mesh(radius: f32, y: f32, segs: usize, color: Color) -> Mesh {
    let mut mb = ColorMeshBuilder::new();
    let s = segs.max(8);
    let c = Vec3::new(0.0, y, 0.0);
    for i in 0..s {
        let a0 = (i as f32) * std::f32::consts::TAU / (s as f32);
        let a1 = ((i + 1) as f32) * std::f32::consts::TAU / (s as f32);
        mb.push_tri_oriented(
            c,
            Vec3::new(a1.cos() * radius, y, a1.sin() * radius),
            Vec3::new(a0.cos() * radius, y, a0.sin() * radius),
            Vec3::Y,
            color,
        );
    }
    mb.build()
}

fn build_ring_mesh(inner_r: f32, outer_r: f32, y: f32, segs: usize, color: Color) -> Mesh {
    let mut mb = ColorMeshBuilder::new();
    mb.push_ring_band(Vec3::new(0.0, y, 0.0), inner_r, outer_r, 0.03, segs, color);
    mb.build()
}

#[inline]
fn is_metallic_tool(tool_id: ToolId) -> bool {
    matches!(
        tool_id,
        ToolId::Rake
            | ToolId::Clippers
            | ToolId::Magnet
            | ToolId::ElectroMagnet
            | ToolId::Vacuum
            | ToolId::Pulsar
    )
}

/// Строит 160x20 текстурный атлас цифр `'0'..='9'` для 3D-уровней пчёл на сотах улья (`AlphaMode::Mask`).
fn create_hive_digits_atlas_texture() -> Image {
    const CELL_W: usize = 16;
    const CELL_H: usize = 20;
    const ATLAS_W: usize = CELL_W * 10;
    const GLYPHS: [[u8; 7]; 10] = [
        [0b01110, 0b10001, 0b10011, 0b10101, 0b11001, 0b10001, 0b01110], // 0
        [0b00100, 0b01100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110], // 1
        [0b01110, 0b10001, 0b00001, 0b00110, 0b01000, 0b10000, 0b11111], // 2
        [0b11110, 0b00001, 0b00001, 0b01110, 0b00001, 0b00001, 0b11110], // 3
        [0b00010, 0b00110, 0b01010, 0b10010, 0b11111, 0b00010, 0b00010], // 4
        [0b11111, 0b10000, 0b11110, 0b00001, 0b00001, 0b10001, 0b01110], // 5
        [0b01110, 0b10000, 0b11110, 0b10001, 0b10001, 0b10001, 0b01110], // 6
        [0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b01000, 0b01000], // 7
        [0b01110, 0b10001, 0b10001, 0b01110, 0b10001, 0b10001, 0b01110], // 8
        [0b01110, 0b10001, 0b10001, 0b01111, 0b00001, 0b00001, 0b01110], // 9
    ];

    let mut mask = vec![false; ATLAS_W * CELL_H];
    for digit in 0..10usize {
        let base_x = digit * CELL_W + 3;
        let base_y = 3usize;
        for (row_idx, &bits) in GLYPHS[digit].iter().enumerate() {
            for col_idx in 0..5usize {
                if (bits >> (4 - col_idx)) & 1 == 1 {
                    let gx = base_x + col_idx * 2;
                    let gy = base_y + row_idx * 2;
                    for dy in 0..2usize {
                        for dx in 0..2usize {
                            let x = gx + dx;
                            let y = gy + dy;
                            if x < (digit + 1) * CELL_W && y < CELL_H {
                                mask[y * ATLAS_W + x] = true;
                            }
                        }
                    }
                }
            }
        }
    }

    let mut buf = vec![0u8; ATLAS_W * CELL_H * 4];
    for y in 0..CELL_H {
        for x in 0..ATLAS_W {
            let idx = (y * ATLAS_W + x) * 4;
            let digit_left = (x / CELL_W) * CELL_W;
            let digit_right = digit_left + CELL_W;
            if mask[y * ATLAS_W + x] {
                buf[idx..idx + 4].copy_from_slice(&[0xFE, 0xF9, 0xC3, 255]);
            } else {
                let mut border = false;
                for oy in -1_i32..=1 {
                    for ox in -1_i32..=1 {
                        if ox == 0 && oy == 0 {
                            continue;
                        }
                        let nx = x as i32 + ox;
                        let ny = y as i32 + oy;
                        if nx >= digit_left as i32
                            && nx < digit_right as i32
                            && ny >= 0
                            && ny < CELL_H as i32
                            && mask[(ny as usize) * ATLAS_W + (nx as usize)]
                        {
                            border = true;
                        }
                    }
                }
                if border {
                    buf[idx..idx + 4].copy_from_slice(&[0x1E, 0x12, 0x0A, 255]);
                }
            }
        }
    }

    let mut img = Image::new(
        Extent3d {
            width: ATLAS_W as u32,
            height: CELL_H as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        buf,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    img.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor::nearest());
    img
}

/// Строит 3D-плашку числа уровня пчелы для depth-tested отображения на соте улья.
fn build_hive_level_digits_mesh(level: u32) -> Mesh {
    let mut mb = ColorMeshBuilder::new();
    let s = level.to_string();
    let chars: Vec<usize> = s
        .chars()
        .filter_map(|ch| ch.to_digit(10).map(|d| d as usize))
        .collect();
    if chars.is_empty() {
        return mb.build();
    }
    let w = 0.36_f32;
    let h = 0.48_f32;
    let stride = 0.30_f32;
    let total_w = (chars.len().saturating_sub(1) as f32) * stride + w;
    let start_x = -total_w * 0.5;
    for (idx, digit) in chars.into_iter().enumerate() {
        let x0 = start_x + (idx as f32) * stride;
        let x1 = x0 + w;
        let y0 = -h * 0.5;
        let y1 = h * 0.5;
        let u0 = (digit as f32) / 10.0 + 0.002;
        let u1 = ((digit + 1) as f32) / 10.0 - 0.002;
        mb.push_quad_oriented_uv(
            Vec3::new(x0, y0, 0.0),
            Vec3::new(x1, y0, 0.0),
            Vec3::new(x1, y1, 0.0),
            Vec3::new(x0, y1, 0.0),
            [u0, 1.0],
            [u1, 1.0],
            [u1, 0.0],
            [u0, 0.0],
            Vec3::Z,
            Color::WHITE,
        );
    }
    mb.build()
}

#[derive(Resource, Default)]
struct CharactersAssetCache {
    initialized: bool,
    player_chassis_cache: HashMap<(Option<MaskId>, Option<BootsId>, Option<BeltId>, Option<GuardId>, Option<GuardId>), Handle<Mesh>>,
    backpack_cache: HashMap<BackpackId, Handle<Mesh>>,
    tool_cache: HashMap<ToolId, Handle<Mesh>>,
    bee_body_cache: HashMap<(BeeSpeciesId, bool), Handle<Mesh>>,
    hive_wall_cache: HashMap<usize, Handle<Mesh>>,
    hex_cell_cache: HashMap<(u32, u32, u8), Handle<Mesh>>,
    hive_level_mesh_cache: HashMap<u32, Handle<Mesh>>,
    mob_cache: HashMap<(MobKind, u8), Handle<Mesh>>,
    boss_cache: HashMap<(BossKind, u8, bool), Handle<Mesh>>,
    robo_mob_cache: HashMap<(RoboMobKind, bool), Handle<Mesh>>,
    ant_mob_cache: HashMap<(AntMobVariantKind, bool), Handle<Mesh>>,
    unlit_mat_cache: HashMap<(u32, u8), Handle<StandardMaterial>>,
    tex_stud_plastic: Handle<Image>,
    tex_smooth_plastic: Handle<Image>,
    tex_metal: Handle<Image>,
    tex_hive_digits: Handle<Image>,
    mat_vtx_opaque: Handle<StandardMaterial>,
    mat_hive_unlit: Handle<StandardMaterial>,
    mat_stud_plastic: Handle<StandardMaterial>,
    mat_metal: Handle<StandardMaterial>,
    mat_hive_digits: Handle<StandardMaterial>,
    mat_vtx_transparent: Handle<StandardMaterial>,
    mat_shadow: Handle<StandardMaterial>,
    mat_outline: Handle<StandardMaterial>,
    mesh_bee_wings: Handle<Mesh>,
    mesh_shadow_disc: Handle<Mesh>,
    mesh_unit_box: Handle<Mesh>,
    mesh_unit_sphere: Handle<Mesh>,
    mesh_ring_unit: Handle<Mesh>,
    last_hive_cells_hash: Option<u64>,
}

#[derive(bevy::ecs::system::SystemParam)]
struct CharAssetsParam<'w> {
    cache: ResMut<'w, CharactersAssetCache>,
    meshes: ResMut<'w, Assets<Mesh>>,
    materials: ResMut<'w, Assets<StandardMaterial>>,
    images: ResMut<'w, Assets<Image>>,
}

#[derive(Resource)]
struct EntityRotationCache {
    player_yaw: f32,
    prev_player_pos: Option<(f64, f64)>,
    tool_spin: f32,
    mob_yaws: HashMap<usize, (f64, f64, f32)>,
    boss_yaws: HashMap<BossKind, (f64, f64, f32)>,
    robo_yaws: HashMap<usize, (f64, f64, f32)>,
    ant_yaws: HashMap<usize, (f64, f64, f32)>,
}

impl Default for EntityRotationCache {
    fn default() -> Self {
        Self {
            player_yaw: std::f32::consts::PI,
            prev_player_pos: None,
            tool_spin: 0.0,
            mob_yaws: HashMap::new(),
            boss_yaws: HashMap::new(),
            robo_yaws: HashMap::new(),
            ant_yaws: HashMap::new(),
        }
    }
}

#[inline]
fn lerp_angle_yaw(cur: f32, target: f32, t: f32) -> f32 {
    let mut diff = (target - cur).rem_euclid(std::f32::consts::TAU);
    if diff > std::f32::consts::PI {
        diff -= std::f32::consts::TAU;
    }
    cur + diff * t.clamp(0.0, 1.0)
}

impl CharactersAssetCache {
    fn ensure_shared(
        &mut self,
        meshes: &mut Assets<Mesh>,
        materials: &mut Assets<StandardMaterial>,
        images: &mut Assets<Image>,
    ) {
        if self.initialized {
            return;
        }
        self.initialized = true;
        self.tex_stud_plastic = images.add(create_roblox_stud_plastic_texture());
        self.tex_smooth_plastic = images.add(create_roblox_smooth_plastic_texture());
        self.tex_metal = images.add(create_roblox_metal_texture());
        self.tex_hive_digits = images.add(create_hive_digits_atlas_texture());
        self.mat_vtx_opaque = materials.add(StandardMaterial {
            base_color: Color::WHITE,
            base_color_texture: Some(self.tex_smooth_plastic.clone()),
            perceptual_roughness: 0.62,
            ..default()
        });
        self.mat_hive_unlit = materials.add(StandardMaterial {
            base_color: Color::WHITE,
            base_color_texture: Some(self.tex_smooth_plastic.clone()),
            unlit: true,
            ..default()
        });
        self.mat_stud_plastic = materials.add(StandardMaterial {
            base_color: Color::WHITE,
            base_color_texture: Some(self.tex_stud_plastic.clone()),
            perceptual_roughness: 0.45,
            ..default()
        });
        self.mat_metal = materials.add(StandardMaterial {
            base_color: Color::WHITE,
            base_color_texture: Some(self.tex_metal.clone()),
            metallic: 0.45,
            perceptual_roughness: 0.32,
            ..default()
        });
        self.mat_hive_digits = materials.add(StandardMaterial {
            base_color: Color::WHITE,
            base_color_texture: Some(self.tex_hive_digits.clone()),
            alpha_mode: AlphaMode::Mask(0.5),
            unlit: true,
            cull_mode: None,
            ..default()
        });
        self.mat_vtx_transparent = materials.add(StandardMaterial {
            base_color: Color::srgba(1.0, 1.0, 1.0, 0.78),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        });
        self.mat_shadow = materials.add(StandardMaterial {
            base_color: THEME.characters.shadow,
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        });
        self.mat_outline = materials.add(StandardMaterial {
            base_color: THEME.characters.outline_color,
            unlit: true,
            cull_mode: Some(Face::Front),
            ..default()
        });
        self.mesh_bee_wings = meshes.add(build_bee_wing_mesh());
        self.mesh_shadow_disc = meshes.add(build_disc_mesh(1.0, 0.02, 20, Color::WHITE));
        self.mesh_unit_box = meshes.add(Cuboid::new(1.0, 1.0, 1.0));
        self.mesh_unit_sphere = meshes.add(Sphere::new(1.0));
        self.mesh_ring_unit = meshes.add(build_ring_mesh(0.86, 1.0, 0.03, 24, Color::WHITE));
    }

    fn get_unlit_mat(
        &mut self,
        materials: &mut Assets<StandardMaterial>,
        color: Color,
        alpha: f32,
    ) -> Handle<StandardMaterial> {
        let rgba = Srgba::from(color).to_u8_array();
        let rgb_key = u32::from_be_bytes([rgba[0], rgba[1], rgba[2], 255]);
        let a_bucket = (alpha.clamp(0.0, 1.0) * 16.0).round() as u8;
        let qa = (a_bucket as f32) / 16.0;
        self.unlit_mat_cache
            .entry((rgb_key, a_bucket))
            .or_insert_with(|| {
                materials.add(StandardMaterial {
                    base_color: Color::srgba_u8(rgba[0], rgba[1], rgba[2], (qa * 255.0).round() as u8),
                    alpha_mode: if a_bucket < 16 {
                        AlphaMode::Blend
                    } else {
                        AlphaMode::Opaque
                    },
                    unlit: true,
                    ..default()
                })
            })
            .clone()
    }
}

fn color_u32(c: Color) -> u32 {
    u32::from_be_bytes(Srgba::from(c).to_u8_array())
}

#[derive(Component)]
struct PlayerRootMarker {
    last_chassis_key: (Option<MaskId>, Option<BootsId>, Option<BeltId>, Option<GuardId>, Option<GuardId>),
    last_backpack_id: BackpackId,
    last_tool_id: ToolId,
}

#[derive(Component)]
struct PlayerChassisChildMarker;

#[derive(Component)]
struct PlayerOutlineChildMarker;

#[derive(Component)]
struct PlayerBackpackChildMarker;

#[derive(Component)]
struct PlayerBackpackFallbackChildMarker;

#[derive(Component)]
struct PlayerBackpackGlbChildMarker;

#[derive(Component)]
struct PlayerToolPivotMarker;

#[derive(Component)]
struct PlayerToolFallbackChildMarker;

#[derive(Component)]
struct PlayerToolGlbChildMarker;

#[derive(Component)]
struct PlayerMaskGlbChildMarker;

#[derive(Component)]
struct PlayerLeftBootGlbChildMarker;

#[derive(Component)]
struct PlayerRightBootGlbChildMarker;

#[derive(Component)]
struct PlayerBeltGlbChildMarker;

#[derive(Component)]
struct PlayerLeftGuardGlbChildMarker;

#[derive(Component)]
struct PlayerRightGuardGlbChildMarker;

#[derive(Component)]
struct PlayerShadowChildMarker;

#[derive(Component)]
struct BossGlbMarker {
    kind: BossKind,
}

#[derive(Component)]
struct MobGlbMarker {
    mob_idx: usize,
    kind: MobKind,
}

#[derive(Component)]
struct RoboMobGlbMarker {
    idx: usize,
    kind: RoboMobKind,
}

#[derive(Component)]
struct AntMobGlbMarker {
    idx: usize,
    kind: AntMobVariantKind,
}

#[derive(Component)]
struct BeeRootMarker {
    uid: String,
    last_species: BeeSpeciesId,
    last_gifted: bool,
}

#[derive(Component)]
struct BeeBodyChildMarker;

#[derive(Component)]
struct BeeOutlineChildMarker;

#[derive(Component)]
struct BeeWingChildMarker;

#[derive(Component)]
struct BeePollenOrbChildMarker;

#[derive(Component)]
struct HiveStaticWallMarker {
    last_key: u64,
}

#[derive(Component)]
struct DynamicCharFxMarker;

#[derive(Component)]
struct CharHpBarRootMarker;

#[derive(Component)]
struct CharHpBarPartMarker;

#[derive(Component)]
struct PlayerHpBarRootMarker {
    border: Entity,
    track: Entity,
    fill: Entity,
}

#[derive(Component)]
struct PlayerHpBarPartMarker;

#[derive(Resource, Default)]
struct CharFxPool {
    entities: Vec<Entity>,
    cursor: usize,
}

struct HpBarPoolEntry {
    root: Entity,
    border: Entity,
    track: Entity,
    fill: Entity,
}

#[derive(Resource, Default)]
struct HpBarPool {
    entries: Vec<HpBarPoolEntry>,
    cursor: usize,
}

#[derive(Component)]
struct HiveCellFxMarker {
    base_pos: Vec3,
    base_rot: Quat,
}

#[derive(Component)]
struct CharLabelUiSlot(usize);

const MAX_CHAR_LABEL_SLOTS: usize = 240;

type CharFxQuery<'w, 's> = Query<
    'w,
    's,
    (
        &'static mut Mesh3d,
        &'static mut MeshMaterial3d<StandardMaterial>,
        &'static mut Transform,
        &'static mut Visibility,
    ),
    (
        With<DynamicCharFxMarker>,
        (
            Without<CharHpBarRootMarker>,
            Without<CharHpBarPartMarker>,
            Without<PlayerHpBarRootMarker>,
            Without<PlayerHpBarPartMarker>,
            Without<PlayerRootMarker>,
            Without<PlayerChassisChildMarker>,
            Without<PlayerOutlineChildMarker>,
            Without<PlayerBackpackChildMarker>,
            Without<PlayerBackpackFallbackChildMarker>,
            Without<PlayerBackpackGlbChildMarker>,
            Without<PlayerToolPivotMarker>,
            Without<PlayerToolFallbackChildMarker>,
            Without<PlayerToolGlbChildMarker>,
        ),
        (
            Without<BossGlbMarker>,
            Without<MobGlbMarker>,
            Without<RoboMobGlbMarker>,
            Without<AntMobGlbMarker>,
            Without<PlayerShadowChildMarker>,
            Without<BeeRootMarker>,
            Without<BeeBodyChildMarker>,
            Without<BeeOutlineChildMarker>,
            Without<BeeWingChildMarker>,
            Without<BeePollenOrbChildMarker>,
            Without<HiveStaticWallMarker>,
            Without<HiveCellFxMarker>,
        ),
    ),
>;

type HpBarRootQuery<'w, 's> = Query<
    'w,
    's,
    (&'static mut Transform, &'static mut Visibility),
    (
        With<CharHpBarRootMarker>,
        Without<CharHpBarPartMarker>,
        Without<DynamicCharFxMarker>,
        Without<PlayerHpBarRootMarker>,
        Without<PlayerHpBarPartMarker>,
        Without<BossGlbMarker>,
        Without<MobGlbMarker>,
        Without<RoboMobGlbMarker>,
        Without<AntMobGlbMarker>,
    ),
>;

type HpBarPartQuery<'w, 's> = Query<
    'w,
    's,
    (
        &'static mut MeshMaterial3d<StandardMaterial>,
        &'static mut Transform,
        &'static mut Visibility,
    ),
    (
        With<CharHpBarPartMarker>,
        Without<CharHpBarRootMarker>,
        Without<DynamicCharFxMarker>,
        Without<PlayerHpBarRootMarker>,
        Without<PlayerHpBarPartMarker>,
        Without<BossGlbMarker>,
        Without<MobGlbMarker>,
        Without<RoboMobGlbMarker>,
        Without<AntMobGlbMarker>,
    ),
>;

#[derive(Debug, Clone, Copy, PartialEq)]
struct HpBarLayout {
    outer_scale: Vec3,
    track_scale: Vec3,
    fill_scale: Vec3,
    fill_offset: Vec3,
    pct: f32,
}

fn compute_hp_bar_layout(
    width_sim_px: f32,
    height: f32,
    depth: f32,
    hp: f64,
    max_hp: f64,
) -> HpBarLayout {
    let bw = (width_sim_px * SIM_TO_WORLD).max(1.2);
    let pct = (hp / max_hp.max(1.0)).clamp(0.0, 1.0) as f32;
    let fill_w = (bw * pct).max(0.08);
    HpBarLayout {
        outer_scale: Vec3::new(bw + 0.16, height + 0.14, depth + 0.08),
        track_scale: Vec3::new(bw, height, depth),
        fill_scale: Vec3::new(fill_w, height * 0.86, depth + 0.06),
        fill_offset: Vec3::new(-bw * 0.5 + fill_w * 0.5, 0.01, 0.05),
        pct,
    }
}

fn format_hp_readout(hp: f64, max_hp: f64) -> String {
    let cur = format_num(hp.max(0.0)).replace('\u{00a0}', " ");
    let max = format_num(max_hp.max(1.0)).replace('\u{00a0}', " ");
    format!("{cur}/{max}")
}

fn emit_char_fx(
    commands: &mut Commands,
    pool: &mut CharFxPool,
    fx_q: &mut CharFxQuery,
    mesh: Handle<Mesh>,
    mat: Handle<StandardMaterial>,
    transform: Transform,
) {
    while pool.cursor < pool.entities.len() {
        let ent = pool.entities[pool.cursor];
        pool.cursor += 1;
        if let Ok((mut m3d, mut mat3d, mut tf, mut vis)) = fx_q.get_mut(ent) {
            if m3d.0 != mesh {
                m3d.0 = mesh;
            }
            if mat3d.0 != mat {
                mat3d.0 = mat;
            }
            if *tf != transform {
                *tf = transform;
            }
            if *vis != Visibility::Inherited {
                *vis = Visibility::Inherited;
            }
            return;
        }
    }
    let ent = commands
        .spawn((
            DynamicCharFxMarker,
            Mesh3d(mesh),
            MeshMaterial3d(mat),
            transform,
            Visibility::Inherited,
        ))
        .id();
    pool.entities.push(ent);
    pool.cursor = pool.entities.len();
}

#[allow(clippy::too_many_arguments)]
fn emit_world_hp_bar(
    commands: &mut Commands,
    pool: &mut HpBarPool,
    hp_root_q: &mut HpBarRootQuery,
    hp_part_q: &mut HpBarPartQuery,
    cache: &mut CharactersAssetCache,
    materials: &mut Assets<StandardMaterial>,
    bar_pos: Vec3,
    width_sim_px: f32,
    height: f32,
    depth: f32,
    hp: f64,
    max_hp: f64,
    fill_color: Color,
    border_color: Color,
) {
    let layout = compute_hp_bar_layout(width_sim_px, height, depth, hp, max_hp);
    let border_mat = cache.get_unlit_mat(materials, border_color, 0.96);
    let bg_mat = cache.get_unlit_mat(materials, THEME.characters.mob_hp_bg, 0.95);
    let fg_mat = cache.get_unlit_mat(materials, fill_color, 1.0);
    let fill_vis = if layout.pct > 0.0 {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };

    while pool.cursor < pool.entries.len() {
        let entry = &pool.entries[pool.cursor];
        pool.cursor += 1;
        if let Ok((mut rtf, mut rvis)) = hp_root_q.get_mut(entry.root) {
            if rtf.translation != bar_pos {
                rtf.translation = bar_pos;
            }
            if rtf.scale != Vec3::ONE {
                rtf.scale = Vec3::ONE;
            }
            if *rvis != Visibility::Inherited {
                *rvis = Visibility::Inherited;
            }
            if let Ok((mut pm, mut ptf, mut pvis)) = hp_part_q.get_mut(entry.border) {
                if pm.0 != border_mat {
                    pm.0 = border_mat.clone();
                }
                let target_tf = Transform::from_xyz(0.0, 0.0, -0.04).with_scale(layout.outer_scale);
                if *ptf != target_tf {
                    *ptf = target_tf;
                }
                if *pvis != Visibility::Inherited {
                    *pvis = Visibility::Inherited;
                }
            }
            if let Ok((mut pm, mut ptf, mut pvis)) = hp_part_q.get_mut(entry.track) {
                if pm.0 != bg_mat {
                    pm.0 = bg_mat.clone();
                }
                let target_tf = Transform::IDENTITY.with_scale(layout.track_scale);
                if *ptf != target_tf {
                    *ptf = target_tf;
                }
                if *pvis != Visibility::Inherited {
                    *pvis = Visibility::Inherited;
                }
            }
            if let Ok((mut pm, mut ptf, mut pvis)) = hp_part_q.get_mut(entry.fill) {
                if pm.0 != fg_mat {
                    pm.0 = fg_mat.clone();
                }
                let target_tf =
                    Transform::from_translation(layout.fill_offset).with_scale(layout.fill_scale);
                if *ptf != target_tf {
                    *ptf = target_tf;
                }
                if *pvis != fill_vis {
                    *pvis = fill_vis;
                }
            }
            return;
        }
    }

    let unit_box = cache.mesh_unit_box.clone();
    let mut border_id = Entity::PLACEHOLDER;
    let mut track_id = Entity::PLACEHOLDER;
    let mut fill_id = Entity::PLACEHOLDER;
    let root_id = commands
        .spawn((
            CharHpBarRootMarker,
            BillboardSprite,
            Transform::from_translation(bar_pos),
            Visibility::Inherited,
        ))
        .with_children(|p| {
            border_id = p
                .spawn((
                    CharHpBarPartMarker,
                    Mesh3d(unit_box.clone()),
                    MeshMaterial3d(border_mat),
                    Transform::from_xyz(0.0, 0.0, -0.04).with_scale(layout.outer_scale),
                    Visibility::Inherited,
                ))
                .id();
            track_id = p
                .spawn((
                    CharHpBarPartMarker,
                    Mesh3d(unit_box.clone()),
                    MeshMaterial3d(bg_mat),
                    Transform::IDENTITY.with_scale(layout.track_scale),
                    Visibility::Inherited,
                ))
                .id();
            fill_id = p
                .spawn((
                    CharHpBarPartMarker,
                    Mesh3d(unit_box),
                    MeshMaterial3d(fg_mat),
                    Transform::from_translation(layout.fill_offset).with_scale(layout.fill_scale),
                    fill_vis,
                ))
                .id();
        })
        .id();

    pool.entries.push(HpBarPoolEntry {
        root: root_id,
        border: border_id,
        track: track_id,
        fill: fill_id,
    });
    pool.cursor = pool.entries.len();
}

#[derive(Resource, Default)]
struct PendingCharLabels {
    items: Vec<(Vec3, String, Color, f32)>,
}

fn begin_char_fx_frame_system(
    mut fx_pool: ResMut<CharFxPool>,
    mut hp_pool: ResMut<HpBarPool>,
    mut hotspots: ResMut<EntityHotspotRegistry>,
    mut labels: ResMut<PendingCharLabels>,
) {
    fx_pool.cursor = 0;
    hp_pool.cursor = 0;
    hotspots.frame_hotspots.clear();
    labels.items.clear();
}

fn finish_char_fx_frame_system(
    fx_pool: Res<CharFxPool>,
    hp_pool: Res<HpBarPool>,
    mut fx_q: Query<&mut Visibility, (With<DynamicCharFxMarker>, Without<CharHpBarRootMarker>)>,
    mut hp_root_q: Query<&mut Visibility, (With<CharHpBarRootMarker>, Without<DynamicCharFxMarker>)>,
) {
    for &ent in fx_pool.entities.iter().skip(fx_pool.cursor) {
        if let Ok(mut vis) = fx_q.get_mut(ent) {
            if *vis != Visibility::Hidden {
                *vis = Visibility::Hidden;
            }
        }
    }
    for entry in hp_pool.entries.iter().skip(hp_pool.cursor) {
        if let Ok(mut vis) = hp_root_q.get_mut(entry.root) {
            if *vis != Visibility::Hidden {
                *vis = Visibility::Hidden;
            }
        }
    }
}

fn setup_char_labels_ui(mut commands: Commands) {
    for idx in 0..MAX_CHAR_LABEL_SLOTS {
        commands.spawn((
            CharLabelUiSlot(idx),
            Pickable::IGNORE,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                top: Val::Px(0.0),
                ..default()
            },
            Text::new(""),
            TextFont {
                font_size: FontSize::Px(11.5),
                ..default()
            },
            TextColor(THEME.ui.cream_text),
            TextShadow {
                offset: Vec2::splat(THEME.scales.world_label_shadow_offset),
                color: THEME.characters.bear_name_stroke,
            },
            Visibility::Hidden,
        ));
    }
}

type WithoutGearGlbMarkers = (
    Without<PlayerMaskGlbChildMarker>,
    Without<PlayerLeftBootGlbChildMarker>,
    Without<PlayerRightBootGlbChildMarker>,
    Without<PlayerBeltGlbChildMarker>,
    Without<PlayerLeftGuardGlbChildMarker>,
    Without<PlayerRightGuardGlbChildMarker>,
);

#[derive(bevy::ecs::system::SystemParam)]
struct PlayerChildQueries<'w, 's> {
    root_q: Query<
        'w,
        's,
        (Entity, &'static mut Transform, &'static mut PlayerRootMarker, &'static Children),
        (
            (
                Without<PlayerChassisChildMarker>,
                Without<PlayerOutlineChildMarker>,
                Without<PlayerBackpackChildMarker>,
                Without<PlayerBackpackFallbackChildMarker>,
                Without<PlayerBackpackGlbChildMarker>,
                Without<PlayerToolPivotMarker>,
                Without<PlayerToolFallbackChildMarker>,
                Without<PlayerToolGlbChildMarker>,
                Without<PlayerShadowChildMarker>,
                Without<DynamicCharFxMarker>,
                Without<PlayerHpBarRootMarker>,
                Without<PlayerHpBarPartMarker>,
            ),
            WithoutGearGlbMarkers,
        ),
    >,
    chassis_q: Query<
        'w,
        's,
        &'static mut Mesh3d,
        (
            (
                With<PlayerChassisChildMarker>,
                Without<PlayerOutlineChildMarker>,
                Without<PlayerRootMarker>,
                Without<PlayerBackpackChildMarker>,
                Without<PlayerBackpackFallbackChildMarker>,
                Without<PlayerBackpackGlbChildMarker>,
                Without<PlayerToolPivotMarker>,
                Without<PlayerToolFallbackChildMarker>,
                Without<PlayerToolGlbChildMarker>,
                Without<PlayerShadowChildMarker>,
                Without<DynamicCharFxMarker>,
                Without<PlayerHpBarRootMarker>,
                Without<PlayerHpBarPartMarker>,
            ),
            WithoutGearGlbMarkers,
        ),
    >,
    outline_q: Query<
        'w,
        's,
        (&'static mut Mesh3d, &'static mut Visibility),
        (
            (
                With<PlayerOutlineChildMarker>,
                Without<PlayerChassisChildMarker>,
                Without<PlayerRootMarker>,
                Without<PlayerBackpackChildMarker>,
                Without<PlayerBackpackFallbackChildMarker>,
                Without<PlayerBackpackGlbChildMarker>,
                Without<PlayerToolPivotMarker>,
                Without<PlayerToolFallbackChildMarker>,
                Without<PlayerToolGlbChildMarker>,
                Without<PlayerShadowChildMarker>,
                Without<DynamicCharFxMarker>,
                Without<PlayerHpBarRootMarker>,
                Without<PlayerHpBarPartMarker>,
            ),
            WithoutGearGlbMarkers,
        ),
    >,
    bp_q: Query<
        'w,
        's,
        (Entity, &'static mut Transform),
        (
            (
                With<PlayerBackpackChildMarker>,
                Without<PlayerChassisChildMarker>,
                Without<PlayerOutlineChildMarker>,
                Without<PlayerBackpackFallbackChildMarker>,
                Without<PlayerBackpackGlbChildMarker>,
                Without<PlayerToolPivotMarker>,
                Without<PlayerToolFallbackChildMarker>,
                Without<PlayerToolGlbChildMarker>,
                Without<PlayerRootMarker>,
                Without<PlayerShadowChildMarker>,
                Without<DynamicCharFxMarker>,
                Without<PlayerHpBarRootMarker>,
                Without<PlayerHpBarPartMarker>,
            ),
            WithoutGearGlbMarkers,
        ),
    >,
    bp_fb_q: Query<
        'w,
        's,
        (&'static mut Mesh3d, &'static mut Visibility),
        (
            (
                With<PlayerBackpackFallbackChildMarker>,
                Without<PlayerBackpackChildMarker>,
                Without<PlayerBackpackGlbChildMarker>,
                Without<PlayerChassisChildMarker>,
                Without<PlayerOutlineChildMarker>,
                Without<PlayerToolPivotMarker>,
                Without<PlayerToolFallbackChildMarker>,
                Without<PlayerToolGlbChildMarker>,
                Without<PlayerRootMarker>,
                Without<PlayerShadowChildMarker>,
                Without<DynamicCharFxMarker>,
                Without<PlayerHpBarRootMarker>,
                Without<PlayerHpBarPartMarker>,
            ),
            WithoutGearGlbMarkers,
        ),
    >,
    bp_glb_q: Query<
        'w,
        's,
        Entity,
        (
            (
                With<PlayerBackpackGlbChildMarker>,
                Without<PlayerBackpackChildMarker>,
                Without<PlayerBackpackFallbackChildMarker>,
                Without<PlayerToolPivotMarker>,
                Without<PlayerToolFallbackChildMarker>,
                Without<PlayerToolGlbChildMarker>,
                Without<PlayerChassisChildMarker>,
                Without<PlayerOutlineChildMarker>,
                Without<PlayerRootMarker>,
                Without<PlayerShadowChildMarker>,
                Without<DynamicCharFxMarker>,
                Without<PlayerHpBarRootMarker>,
                Without<PlayerHpBarPartMarker>,
            ),
            WithoutGearGlbMarkers,
        ),
    >,
    tool_q: Query<
        'w,
        's,
        (Entity, &'static mut Transform),
        (
            (
                With<PlayerToolPivotMarker>,
                Without<PlayerChassisChildMarker>,
                Without<PlayerOutlineChildMarker>,
                Without<PlayerBackpackChildMarker>,
                Without<PlayerBackpackFallbackChildMarker>,
                Without<PlayerBackpackGlbChildMarker>,
                Without<PlayerToolFallbackChildMarker>,
                Without<PlayerToolGlbChildMarker>,
                Without<PlayerRootMarker>,
                Without<PlayerShadowChildMarker>,
                Without<DynamicCharFxMarker>,
                Without<PlayerHpBarRootMarker>,
                Without<PlayerHpBarPartMarker>,
            ),
            WithoutGearGlbMarkers,
        ),
    >,
    tool_fb_q: Query<
        'w,
        's,
        (&'static mut Mesh3d, &'static mut MeshMaterial3d<StandardMaterial>, &'static mut Visibility),
        (
            (
                With<PlayerToolFallbackChildMarker>,
                Without<PlayerToolPivotMarker>,
                Without<PlayerToolGlbChildMarker>,
                Without<PlayerChassisChildMarker>,
                Without<PlayerOutlineChildMarker>,
                Without<PlayerBackpackChildMarker>,
                Without<PlayerBackpackFallbackChildMarker>,
                Without<PlayerBackpackGlbChildMarker>,
                Without<PlayerRootMarker>,
                Without<PlayerShadowChildMarker>,
                Without<DynamicCharFxMarker>,
                Without<PlayerHpBarRootMarker>,
                Without<PlayerHpBarPartMarker>,
            ),
            WithoutGearGlbMarkers,
        ),
    >,
    tool_glb_q: Query<
        'w,
        's,
        Entity,
        (
            (
                With<PlayerToolGlbChildMarker>,
                Without<PlayerToolPivotMarker>,
                Without<PlayerToolFallbackChildMarker>,
                Without<PlayerBackpackChildMarker>,
                Without<PlayerBackpackFallbackChildMarker>,
                Without<PlayerBackpackGlbChildMarker>,
                Without<PlayerChassisChildMarker>,
                Without<PlayerOutlineChildMarker>,
                Without<PlayerRootMarker>,
                Without<PlayerShadowChildMarker>,
                Without<DynamicCharFxMarker>,
                Without<PlayerHpBarRootMarker>,
                Without<PlayerHpBarPartMarker>,
            ),
            WithoutGearGlbMarkers,
        ),
    >,
    mask_glb_q: Query<
        'w,
        's,
        Entity,
        (
            With<PlayerMaskGlbChildMarker>,
            Without<PlayerLeftBootGlbChildMarker>,
            Without<PlayerRightBootGlbChildMarker>,
            Without<PlayerBeltGlbChildMarker>,
            Without<PlayerLeftGuardGlbChildMarker>,
            Without<PlayerRightGuardGlbChildMarker>,
            Without<PlayerRootMarker>,
            Without<PlayerChassisChildMarker>,
            Without<PlayerOutlineChildMarker>,
        ),
    >,
    lboot_glb_q: Query<
        'w,
        's,
        Entity,
        (
            With<PlayerLeftBootGlbChildMarker>,
            Without<PlayerMaskGlbChildMarker>,
            Without<PlayerRightBootGlbChildMarker>,
            Without<PlayerBeltGlbChildMarker>,
            Without<PlayerLeftGuardGlbChildMarker>,
            Without<PlayerRightGuardGlbChildMarker>,
            Without<PlayerRootMarker>,
            Without<PlayerChassisChildMarker>,
            Without<PlayerOutlineChildMarker>,
        ),
    >,
    rboot_glb_q: Query<
        'w,
        's,
        Entity,
        (
            With<PlayerRightBootGlbChildMarker>,
            Without<PlayerMaskGlbChildMarker>,
            Without<PlayerLeftBootGlbChildMarker>,
            Without<PlayerBeltGlbChildMarker>,
            Without<PlayerLeftGuardGlbChildMarker>,
            Without<PlayerRightGuardGlbChildMarker>,
            Without<PlayerRootMarker>,
            Without<PlayerChassisChildMarker>,
            Without<PlayerOutlineChildMarker>,
        ),
    >,
    belt_glb_q: Query<
        'w,
        's,
        Entity,
        (
            With<PlayerBeltGlbChildMarker>,
            Without<PlayerMaskGlbChildMarker>,
            Without<PlayerLeftBootGlbChildMarker>,
            Without<PlayerRightBootGlbChildMarker>,
            Without<PlayerLeftGuardGlbChildMarker>,
            Without<PlayerRightGuardGlbChildMarker>,
            Without<PlayerRootMarker>,
            Without<PlayerChassisChildMarker>,
            Without<PlayerOutlineChildMarker>,
        ),
    >,
    lguard_glb_q: Query<
        'w,
        's,
        Entity,
        (
            With<PlayerLeftGuardGlbChildMarker>,
            Without<PlayerMaskGlbChildMarker>,
            Without<PlayerLeftBootGlbChildMarker>,
            Without<PlayerRightBootGlbChildMarker>,
            Without<PlayerBeltGlbChildMarker>,
            Without<PlayerRightGuardGlbChildMarker>,
            Without<PlayerRootMarker>,
            Without<PlayerChassisChildMarker>,
            Without<PlayerOutlineChildMarker>,
        ),
    >,
    rguard_glb_q: Query<
        'w,
        's,
        Entity,
        (
            With<PlayerRightGuardGlbChildMarker>,
            Without<PlayerMaskGlbChildMarker>,
            Without<PlayerLeftBootGlbChildMarker>,
            Without<PlayerRightBootGlbChildMarker>,
            Without<PlayerBeltGlbChildMarker>,
            Without<PlayerLeftGuardGlbChildMarker>,
            Without<PlayerRootMarker>,
            Without<PlayerChassisChildMarker>,
            Without<PlayerOutlineChildMarker>,
        ),
    >,
    shadow_q: Query<
        'w,
        's,
        &'static mut Transform,
        (
            (
                With<PlayerShadowChildMarker>,
                Without<PlayerRootMarker>,
                Without<PlayerChassisChildMarker>,
                Without<PlayerOutlineChildMarker>,
                Without<PlayerBackpackChildMarker>,
                Without<PlayerBackpackFallbackChildMarker>,
                Without<PlayerBackpackGlbChildMarker>,
                Without<PlayerToolPivotMarker>,
                Without<PlayerToolFallbackChildMarker>,
                Without<PlayerToolGlbChildMarker>,
                Without<DynamicCharFxMarker>,
                Without<PlayerHpBarRootMarker>,
                Without<PlayerHpBarPartMarker>,
            ),
            WithoutGearGlbMarkers,
        ),
    >,
    hp_root_q: Query<
        'w,
        's,
        (&'static PlayerHpBarRootMarker, &'static mut Transform, &'static mut Visibility),
        (
            (
                Without<PlayerRootMarker>,
                Without<PlayerChassisChildMarker>,
                Without<PlayerOutlineChildMarker>,
                Without<PlayerBackpackChildMarker>,
                Without<PlayerBackpackFallbackChildMarker>,
                Without<PlayerBackpackGlbChildMarker>,
                Without<PlayerToolPivotMarker>,
                Without<PlayerToolFallbackChildMarker>,
                Without<PlayerToolGlbChildMarker>,
                Without<PlayerShadowChildMarker>,
                Without<DynamicCharFxMarker>,
                Without<PlayerHpBarPartMarker>,
            ),
            WithoutGearGlbMarkers,
        ),
    >,
    hp_part_q: Query<
        'w,
        's,
        (&'static mut MeshMaterial3d<StandardMaterial>, &'static mut Transform, &'static mut Visibility),
        (
            (
                With<PlayerHpBarPartMarker>,
                Without<PlayerHpBarRootMarker>,
                Without<PlayerRootMarker>,
                Without<PlayerChassisChildMarker>,
                Without<PlayerOutlineChildMarker>,
                Without<PlayerBackpackChildMarker>,
                Without<PlayerBackpackFallbackChildMarker>,
                Without<PlayerBackpackGlbChildMarker>,
                Without<PlayerToolPivotMarker>,
                Without<PlayerToolFallbackChildMarker>,
                Without<PlayerToolGlbChildMarker>,
                Without<PlayerShadowChildMarker>,
                Without<DynamicCharFxMarker>,
            ),
            WithoutGearGlbMarkers,
        ),
    >,
}

/// Синхронизирует 3D-модель игрока, рюкзак с цветной пыльцой, броню, маску, HP-бар и инструмент.
fn sync_player_render_system(
    mut commands: Commands,
    time: Res<Time>,
    sim: Res<SimEngineResource>,
    pending: Res<PendingRenderEvents>,
    graphics: Res<GraphicsSettings>,
    asset_server: Option<Res<AssetServer>>,
    mut roblox_ctrl: ResMut<RobloxControlsState>,
    mut rot_cache: ResMut<EntityRotationCache>,
    mut assets: CharAssetsParam,
    mut fx_pool: ResMut<CharFxPool>,
    mut fx_q: CharFxQuery,
    mut pq: PlayerChildQueries,
) {
    let CharAssetsParam {
        ref mut cache,
        ref mut meshes,
        ref mut materials,
        ref mut images,
    } = assets;
    cache.ensure_shared(meshes, materials, images);
    let w = sim.engine.world();
    let save = sim.engine.save();
    let cat = sim.engine.catalog();

    let walk_bob = if w.player_altitude > 1.0 {
        0.0
    } else if w.is_walking {
        w.run_cycle.sin().abs() * 5.0 * w.walk_speed_ratio
    } else {
        (w.elapsed_sec * 2.6).sin().abs() * 1.3
    };
    let jump_alt = w.player_altitude.max(0.0);
    let body_y = ((walk_bob + jump_alt) as f32) * SIM_TO_WORLD;
    let alt_shadow_scale = (1.0 - (jump_alt as f32) / 220.0).max(0.45);
    let alt_scale_boost = 1.0 + ((jump_alt as f32) / 480.0).min(0.22);
    let dt = time.delta_secs().clamp(0.0, 0.1);
    let (move_dx, move_dy) = match rot_cache.prev_player_pos {
        Some((px, py)) => (w.player_x - px, w.player_y - py),
        None => (0.0, 0.0),
    };
    rot_cache.prev_player_pos = Some((w.player_x, w.player_y));

    // При атаке/клике сзади персонаж не поворачивается назад и машет строго вперёд
    let desired_yaw = if roblox_ctrl.shift_lock {
        (w.camera_yaw as f32) + std::f32::consts::PI
    } else if w.is_walking && move_dx.hypot(move_dy) > 0.05 {
        (move_dx as f32).atan2(move_dy as f32)
    } else {
        rot_cache.player_yaw
    };
    rot_cache.player_yaw = lerp_angle_yaw(
        rot_cache.player_yaw,
        desired_yaw,
        dt * THEME.scales.player_turn_speed,
    );
    roblox_ctrl.hero_yaw = rot_cache.player_yaw;
    let yaw_rot = Quat::from_rotation_y(rot_cache.player_yaw);

    let spin_speed = if w.swing_anim_timer > 0.0 {
        THEME.scales.player_tool_spin_swing
    } else {
        THEME.scales.player_tool_spin_idle
    };
    rot_cache.tool_spin = if spin_speed.abs() < 1e-5 {
        0.0
    } else {
        (rot_cache.tool_spin + dt * spin_speed).rem_euclid(std::f32::consts::TAU)
    };

    let (left_guard_id, right_guard_id) = resolve_equipped_guards(cat, save);
    let chassis_key = (
        save.mask_id,
        save.boots_id,
        save.belt_id,
        left_guard_id,
        right_guard_id,
    );
    let backpack_id = save.backpack_id;
    let tool_id = get_current_tool(cat, save).map(|t| t.id).unwrap_or(ToolId::Scoop);
    let tool_mat = if is_metallic_tool(tool_id) {
        cache.mat_metal.clone()
    } else {
        cache.mat_vtx_opaque.clone()
    };

    let has_glb = asset_server.is_some();
    let fb_vis = if has_glb {
        Visibility::Hidden
    } else {
        Visibility::Inherited
    };

    let chassis_mesh = cache
        .player_chassis_cache
        .entry(chassis_key)
        .or_insert_with(|| {
            meshes.add(build_player_chassis_mesh_with_glb_options(
                cat,
                save.mask_id,
                save.boots_id,
                save.belt_id,
                left_guard_id,
                right_guard_id,
                has_glb,
            ))
        })
        .clone();
    let bp_mesh = cache
        .backpack_cache
        .entry(backpack_id)
        .or_insert_with(|| meshes.add(build_backpack_shell_mesh(cat, backpack_id)))
        .clone();
    let tool_mesh = cache
        .tool_cache
        .entry(tool_id)
        .or_insert_with(|| meshes.add(build_equipped_tool_mesh(cat, tool_id)))
        .clone();

    let swing_prog = if w.swing_anim_timer > 0.0 {
        ((1.0 - w.swing_anim_timer / w.swing_anim_duration.max(0.05)) * std::f64::consts::PI).sin() as f32
    } else {
        0.0
    };
    let pack_scale = (1.0 + (pending.backpack_pulse as f32) * 0.12) * (THEME.scales.player as f32);
    let player_world = sim_to_world_xz(w.player_x, w.player_y, 0.0);

    if let Ok((root_ent, mut root_tf, mut marker, children)) = pq.root_q.single_mut() {
        let target_root_tf = Transform::from_translation(player_world + Vec3::new(0.0, body_y, 0.0))
            .with_rotation(yaw_rot)
            .with_scale(Vec3::new(
                (w.scale_x as f32) * alt_scale_boost,
                (w.scale_y as f32) * alt_scale_boost,
                alt_scale_boost,
            ));
        if *root_tf != target_root_tf {
            *root_tf = target_root_tf;
        }

        let chassis_changed = marker.last_chassis_key != chassis_key;
        let bp_changed = marker.last_backpack_id != backpack_id;
        let tool_changed = marker.last_tool_id != tool_id;
        marker.last_chassis_key = chassis_key;
        marker.last_backpack_id = backpack_id;
        marker.last_tool_id = tool_id;

        let outline_vis = if graphics.low_preset {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        };
        let u = SIM_TO_WORLD * (THEME.scales.player as f32);
        if chassis_changed {
            if let Some(server) = asset_server.as_deref() {
                for old in pq
                    .mask_glb_q
                    .iter()
                    .chain(pq.lboot_glb_q.iter())
                    .chain(pq.rboot_glb_q.iter())
                    .chain(pq.belt_glb_q.iter())
                    .chain(pq.lguard_glb_q.iter())
                    .chain(pq.rguard_glb_q.iter())
                {
                    commands.entity(old).despawn();
                }
                commands.entity(root_ent).with_children(|p| {
                    if let Some(m_id) = save.mask_id {
                        let path = mask_model_asset_path(m_id);
                        p.spawn((
                            PlayerMaskGlbChildMarker,
                            WorldAssetRoot(server.load(GltfAssetLabel::Scene(0).from_asset(path))),
                            Transform::from_xyz(0.0, 53.0 * u, 0.0),
                            Visibility::Inherited,
                        ));
                    }
                    if let Some(b_id) = save.boots_id {
                        let path = boots_model_asset_path(b_id);
                        let scene = server.load(GltfAssetLabel::Scene(0).from_asset(path));
                        p.spawn((
                            PlayerLeftBootGlbChildMarker,
                            WorldAssetRoot(scene.clone()),
                            Transform::from_xyz(-5.2 * u, 0.0, 0.0),
                            Visibility::Inherited,
                        ));
                        p.spawn((
                            PlayerRightBootGlbChildMarker,
                            WorldAssetRoot(scene),
                            Transform::from_xyz(5.2 * u, 0.0, 0.0),
                            Visibility::Inherited,
                        ));
                    }
                    if let Some(bt_id) = save.belt_id {
                        let path = belt_model_asset_path(bt_id);
                        p.spawn((
                            PlayerBeltGlbChildMarker,
                            WorldAssetRoot(server.load(GltfAssetLabel::Scene(0).from_asset(path))),
                            Transform::from_xyz(0.0, 21.0 * u, 0.0),
                            Visibility::Inherited,
                        ));
                    }
                    if let Some(lg_id) = left_guard_id {
                        let path = guard_model_asset_path(lg_id);
                        p.spawn((
                            PlayerLeftGuardGlbChildMarker,
                            WorldAssetRoot(server.load(GltfAssetLabel::Scene(0).from_asset(path))),
                            Transform::from_xyz(-15.2 * u, 39.8 * u, 0.0),
                            Visibility::Inherited,
                        ));
                    }
                    if let Some(rg_id) = right_guard_id {
                        let path = guard_model_asset_path(rg_id);
                        p.spawn((
                            PlayerRightGuardGlbChildMarker,
                            WorldAssetRoot(server.load(GltfAssetLabel::Scene(0).from_asset(path))),
                            Transform::from_xyz(15.2 * u, 39.8 * u, 0.0),
                            Visibility::Inherited,
                        ));
                    }
                });
            }
        }
        for child in children.iter() {
            if chassis_changed {
                if let Ok(mut m) = pq.chassis_q.get_mut(child) {
                    m.0 = chassis_mesh.clone();
                }
            }
            if let Ok((mut m, mut ovis)) = pq.outline_q.get_mut(child) {
                if chassis_changed {
                    m.0 = chassis_mesh.clone();
                }
                if *ovis != outline_vis {
                    *ovis = outline_vis;
                }
            }
            if let Ok((bp_ent, mut tf)) = pq.bp_q.get_mut(child) {
                let target_bp_tf = Transform::from_xyz(0.0, 32.0 * u, -13.5 * u)
                    .with_rotation(Quat::from_rotation_y(-std::f32::consts::FRAC_PI_2))
                    .with_scale(Vec3::splat(pack_scale));
                if *tf != target_bp_tf {
                    *tf = target_bp_tf;
                }
                if bp_changed {
                    if let Ok((mut m, mut vis)) = pq.bp_fb_q.single_mut() {
                        m.0 = bp_mesh.clone();
                        if *vis != fb_vis {
                            *vis = fb_vis;
                        }
                    }
                    if let Some(server) = asset_server.as_deref() {
                        for old_glb in &pq.bp_glb_q {
                            commands.entity(old_glb).despawn();
                        }
                        let path = backpack_model_asset_path(backpack_id);
                        commands.entity(bp_ent).with_child((
                            PlayerBackpackGlbChildMarker,
                            WorldAssetRoot(server.load(GltfAssetLabel::Scene(0).from_asset(path))),
                            Transform::IDENTITY,
                            Visibility::Inherited,
                        ));
                    }
                }
            }
            if let Ok((tool_ent, mut tf)) = pq.tool_q.get_mut(child) {
                // Положительный угол вокруг +X наклоняет +Y вперёд (+Z) и вниз к цветам
                let target_tool_tf = Transform::from_xyz(12.5 * u, 27.5 * u, 5.2 * u)
                    .with_rotation(
                        Quat::from_rotation_x(0.38 + swing_prog * 1.15)
                            * Quat::from_rotation_y(rot_cache.tool_spin),
                    )
                    .with_scale(Vec3::splat(THEME.scales.player_tool_scale));
                if *tf != target_tool_tf {
                    *tf = target_tool_tf;
                }
                if tool_changed {
                    if let Ok((mut m, mut mt, mut vis)) = pq.tool_fb_q.single_mut() {
                        m.0 = tool_mesh.clone();
                        mt.0 = tool_mat.clone();
                        if *vis != fb_vis {
                            *vis = fb_vis;
                        }
                    }
                    if let Some(server) = asset_server.as_deref() {
                        for old_glb in &pq.tool_glb_q {
                            commands.entity(old_glb).despawn();
                        }
                        let path = tool_model_asset_path(tool_id);
                        commands.entity(tool_ent).with_child((
                            PlayerToolGlbChildMarker,
                            WorldAssetRoot(server.load(GltfAssetLabel::Scene(0).from_asset(path))),
                            Transform::IDENTITY,
                            Visibility::Inherited,
                        ));
                    }
                }
            }
            if let Ok(mut stf) = pq.shadow_q.get_mut(child) {
                let root_sy = ((w.scale_y as f32) * alt_scale_boost).max(0.1);
                let root_sx = ((w.scale_x as f32) * alt_scale_boost).max(0.1);
                let root_sz = alt_scale_boost.max(0.1);
                let target_stf = Transform::from_xyz(0.0, (-body_y + 0.02) / root_sy, 0.0)
                    .with_scale(Vec3::new(
                        (THEME.scales.player_shadow_rx as f32) * SIM_TO_WORLD * alt_shadow_scale / root_sx,
                        1.0 / root_sy,
                        (THEME.scales.player_shadow_ry as f32) * SIM_TO_WORLD * alt_shadow_scale / root_sz,
                    ));
                if *stf != target_stf {
                    *stf = target_stf;
                }
            }
        }
    } else {
        commands
            .spawn((
                PlayerRootMarker {
                    last_chassis_key: chassis_key,
                    last_backpack_id: backpack_id,
                    last_tool_id: tool_id,
                },
                Transform::from_translation(player_world + Vec3::new(0.0, body_y, 0.0))
                    .with_rotation(yaw_rot),
                Visibility::Inherited,
            ))
            .with_children(|p| {
                let outline_k = THEME.scales.outline_scale;
                let pivot_y = 35.0 * SIM_TO_WORLD * (THEME.scales.player as f32);
                p.spawn((
                    PlayerChassisChildMarker,
                    Mesh3d(chassis_mesh.clone()),
                    MeshMaterial3d(cache.mat_vtx_opaque.clone()),
                    Transform::default(),
                ));
                p.spawn((
                    PlayerOutlineChildMarker,
                    Mesh3d(chassis_mesh),
                    MeshMaterial3d(cache.mat_outline.clone()),
                    Transform::from_translation(Vec3::new(0.0, (1.0 - outline_k) * pivot_y, 0.0))
                        .with_scale(Vec3::splat(outline_k)),
                    if graphics.low_preset {
                        Visibility::Hidden
                    } else {
                        Visibility::Inherited
                    },
                ));
                let u = SIM_TO_WORLD * (THEME.scales.player as f32);
                if let Some(server) = asset_server.as_deref() {
                    if let Some(m_id) = save.mask_id {
                        let path = mask_model_asset_path(m_id);
                        p.spawn((
                            PlayerMaskGlbChildMarker,
                            WorldAssetRoot(server.load(GltfAssetLabel::Scene(0).from_asset(path))),
                            Transform::from_xyz(0.0, 53.0 * u, 0.0),
                            Visibility::Inherited,
                        ));
                    }
                    if let Some(b_id) = save.boots_id {
                        let path = boots_model_asset_path(b_id);
                        let scene = server.load(GltfAssetLabel::Scene(0).from_asset(path));
                        p.spawn((
                            PlayerLeftBootGlbChildMarker,
                            WorldAssetRoot(scene.clone()),
                            Transform::from_xyz(-5.2 * u, 0.0, 0.0),
                            Visibility::Inherited,
                        ));
                        p.spawn((
                            PlayerRightBootGlbChildMarker,
                            WorldAssetRoot(scene),
                            Transform::from_xyz(5.2 * u, 0.0, 0.0),
                            Visibility::Inherited,
                        ));
                    }
                    if let Some(bt_id) = save.belt_id {
                        let path = belt_model_asset_path(bt_id);
                        p.spawn((
                            PlayerBeltGlbChildMarker,
                            WorldAssetRoot(server.load(GltfAssetLabel::Scene(0).from_asset(path))),
                            Transform::from_xyz(0.0, 21.0 * u, 0.0),
                            Visibility::Inherited,
                        ));
                    }
                    if let Some(lg_id) = left_guard_id {
                        let path = guard_model_asset_path(lg_id);
                        p.spawn((
                            PlayerLeftGuardGlbChildMarker,
                            WorldAssetRoot(server.load(GltfAssetLabel::Scene(0).from_asset(path))),
                            Transform::from_xyz(-15.2 * u, 39.8 * u, 0.0),
                            Visibility::Inherited,
                        ));
                    }
                    if let Some(rg_id) = right_guard_id {
                        let path = guard_model_asset_path(rg_id);
                        p.spawn((
                            PlayerRightGuardGlbChildMarker,
                            WorldAssetRoot(server.load(GltfAssetLabel::Scene(0).from_asset(path))),
                            Transform::from_xyz(15.2 * u, 39.8 * u, 0.0),
                            Visibility::Inherited,
                        ));
                    }
                }
                let bp_z = -13.5 * u;
                let bp_y = 32.0 * u;
                p.spawn((
                    PlayerBackpackChildMarker,
                    Transform::from_xyz(0.0, bp_y, bp_z)
                        .with_rotation(Quat::from_rotation_y(-std::f32::consts::FRAC_PI_2))
                        .with_scale(Vec3::splat(pack_scale)),
                    Visibility::Inherited,
                ))
                .with_children(|bp_p| {
                    bp_p.spawn((
                        PlayerBackpackFallbackChildMarker,
                        Mesh3d(bp_mesh),
                        MeshMaterial3d(cache.mat_vtx_opaque.clone()),
                        Transform::IDENTITY,
                        fb_vis,
                    ));
                    if let Some(server) = asset_server.as_deref() {
                        let path = backpack_model_asset_path(backpack_id);
                        bp_p.spawn((
                            PlayerBackpackGlbChildMarker,
                            WorldAssetRoot(server.load(GltfAssetLabel::Scene(0).from_asset(path))),
                            Transform::IDENTITY,
                            Visibility::Inherited,
                        ));
                    }
                });
                let hand_x = 12.5 * u;
                let hand_y = 27.5 * u;
                let hand_z = 5.2 * u;
                p.spawn((
                    PlayerToolPivotMarker,
                    Transform::from_xyz(hand_x, hand_y, hand_z)
                        .with_rotation(
                            Quat::from_rotation_x(0.38)
                                * Quat::from_rotation_y(rot_cache.tool_spin),
                        )
                        .with_scale(Vec3::splat(THEME.scales.player_tool_scale)),
                    Visibility::Inherited,
                ))
                .with_children(|tool_p| {
                    tool_p.spawn((
                        PlayerToolFallbackChildMarker,
                        Mesh3d(tool_mesh),
                        MeshMaterial3d(tool_mat),
                        Transform::IDENTITY,
                        fb_vis,
                    ));
                    if let Some(server) = asset_server.as_deref() {
                        let path = tool_model_asset_path(tool_id);
                        tool_p.spawn((
                            PlayerToolGlbChildMarker,
                            WorldAssetRoot(server.load(GltfAssetLabel::Scene(0).from_asset(path))),
                            Transform::IDENTITY,
                            Visibility::Inherited,
                        ));
                    }
                });
                p.spawn((
                    PlayerShadowChildMarker,
                    Mesh3d(cache.mesh_shadow_disc.clone()),
                    MeshMaterial3d(cache.mat_shadow.clone()),
                    Transform::from_xyz(0.0, 0.02, 0.0).with_scale(Vec3::new(
                        (THEME.scales.player_shadow_rx as f32) * SIM_TO_WORLD,
                        1.0,
                        (THEME.scales.player_shadow_ry as f32) * SIM_TO_WORLD,
                    )),
                ));
            });
    }

    // Статичный billboard HP-бар над игроком (виден строго когда HP < max_hp)
    let (player_hp, player_max_hp) = if let Some(snap) = sim.engine.latest_hud_snapshot() {
        (snap.player_hp, snap.player_max_hp.max(1.0))
    } else {
        (sim.engine.mobs_and_bosses().player_hp, 100.0)
    };
    let show_player_hp = player_hp < player_max_hp - 0.05 && player_max_hp > 0.0;
    let p_bw = THEME.scales.player_hp_bar_width.max(1.0);
    let p_bh = THEME.scales.player_hp_bar_height.max(0.12);
    let p_pct = (player_hp / player_max_hp).clamp(0.0, 1.0) as f32;
    let p_fill_w = (p_bw * p_pct).max(0.05);
    let p_bar_pos = player_world + Vec3::new(0.0, body_y + 4.05, 0.0);
    let p_fill_col = if p_pct <= 0.35 {
        THEME.ui.danger
    } else {
        THEME.characters.player_hp_fill
    };
    let p_border_mat = cache.get_unlit_mat(materials, Color::srgb_u8(0x14, 0x0B, 0x06), 0.96);
    let p_bg_mat = cache.get_unlit_mat(materials, THEME.characters.mob_hp_bg, 0.95);
    let p_fg_mat = cache.get_unlit_mat(materials, p_fill_col, 1.0);
    if let Ok((refs, mut rtf, mut rvis)) = pq.hp_root_q.single_mut() {
        if show_player_hp {
            if rtf.translation != p_bar_pos {
                rtf.translation = p_bar_pos;
            }
            if *rvis != Visibility::Inherited {
                *rvis = Visibility::Inherited;
            }
            if let Ok((mut pm, mut ptf, mut pvis)) = pq.hp_part_q.get_mut(refs.border) {
                if pm.0 != p_border_mat {
                    pm.0 = p_border_mat;
                }
                let target_tf = Transform::from_xyz(0.0, 0.0, -0.025)
                    .with_scale(Vec3::new(p_bw + 0.14, p_bh + 0.12, 0.04));
                if *ptf != target_tf {
                    *ptf = target_tf;
                }
                if *pvis != Visibility::Inherited {
                    *pvis = Visibility::Inherited;
                }
            }
            if let Ok((mut pm, mut ptf, mut pvis)) = pq.hp_part_q.get_mut(refs.track) {
                if pm.0 != p_bg_mat {
                    pm.0 = p_bg_mat;
                }
                let target_tf = Transform::IDENTITY.with_scale(Vec3::new(p_bw, p_bh, 0.045));
                if *ptf != target_tf {
                    *ptf = target_tf;
                }
                if *pvis != Visibility::Inherited {
                    *pvis = Visibility::Inherited;
                }
            }
            if let Ok((mut pm, mut ptf, mut pvis)) = pq.hp_part_q.get_mut(refs.fill) {
                if pm.0 != p_fg_mat {
                    pm.0 = p_fg_mat;
                }
                let target_tf = Transform::from_xyz(-p_bw * 0.5 + p_fill_w * 0.5, 0.0, 0.025)
                    .with_scale(Vec3::new(p_fill_w, p_bh * 0.82, 0.05));
                if *ptf != target_tf {
                    *ptf = target_tf;
                }
                let target_vis = if p_pct > 0.0 {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                };
                if *pvis != target_vis {
                    *pvis = target_vis;
                }
            }
        } else if *rvis != Visibility::Hidden {
            *rvis = Visibility::Hidden;
        }
    } else {
        let unit_box = cache.mesh_unit_box.clone();
        let mut border_id = Entity::PLACEHOLDER;
        let mut track_id = Entity::PLACEHOLDER;
        let mut fill_id = Entity::PLACEHOLDER;
        commands
            .spawn((
                Transform::from_translation(p_bar_pos),
                BillboardSprite,
                if show_player_hp { Visibility::Inherited } else { Visibility::Hidden },
            ))
            .with_children(|p| {
                border_id = p
                    .spawn((
                        PlayerHpBarPartMarker,
                        Mesh3d(unit_box.clone()),
                        MeshMaterial3d(p_border_mat),
                        Transform::from_xyz(0.0, 0.0, -0.025).with_scale(Vec3::new(p_bw + 0.14, p_bh + 0.12, 0.04)),
                        Visibility::Inherited,
                    ))
                    .id();
                track_id = p
                    .spawn((
                        PlayerHpBarPartMarker,
                        Mesh3d(unit_box.clone()),
                        MeshMaterial3d(p_bg_mat),
                        Transform::IDENTITY.with_scale(Vec3::new(p_bw, p_bh, 0.045)),
                        Visibility::Inherited,
                    ))
                    .id();
                fill_id = p
                    .spawn((
                        PlayerHpBarPartMarker,
                        Mesh3d(unit_box),
                        MeshMaterial3d(p_fg_mat),
                        Transform::from_xyz(-p_bw * 0.5 + p_fill_w * 0.5, 0.0, 0.025)
                            .with_scale(Vec3::new(p_fill_w, p_bh * 0.82, 0.05)),
                        if p_pct > 0.0 { Visibility::Inherited } else { Visibility::Hidden },
                    ))
                    .id();
            })
            .insert(PlayerHpBarRootMarker {
                border: border_id,
                track: track_id,
                fill: fill_id,
            });
    }

    // Цветной индикатор заполнения рюкзака + бафф-ауры игрока (через пул)
    let cap = get_backpack_capacity(cat, save, Some(&w.buffs), w.elapsed_sec).max(1.0);
    let fill_ratio = (save.pollen / cap).clamp(0.0, 1.0) as f32;
    if fill_ratio > 0.01 {
        let bp_def = get_backpack(cat, save.backpack_id).ok();
        let pack_h = match save.backpack_id {
            BackpackId::Pouch => 21.0,
            BackpackId::MegaJug | BackpackId::Compressor | BackpackId::EliteBarrel => 30.0,
            BackpackId::PortOHive | BackpackId::PorcelainPortOHive | BackpackId::CoconutCanister => 34.0,
            _ => 26.0,
        };
        let pack_w = match save.backpack_id {
            BackpackId::Pouch => 13.0,
            BackpackId::Jar => 16.0,
            BackpackId::Compressor | BackpackId::EliteBarrel => 20.0,
            BackpackId::PortOHive | BackpackId::PorcelainPortOHive | BackpackId::CoconutCanister => 23.0,
            _ => 17.0,
        };
        let _ = bp_def;
        let s = SIM_TO_WORLD * (THEME.scales.player as f32);
        let win_h = (pack_h - 11.0) * s;
        let filled_h = (win_h * fill_ratio).max(0.08);
        let local_z = -(13.5 + pack_w * 0.56) * s * alt_scale_boost;
        let by_base = body_y + 32.0 * s * (w.scale_y as f32) * alt_scale_boost - win_h * 0.5;
        let total_c = w.backpack_pollen_colors.white + w.backpack_pollen_colors.blue + w.backpack_pollen_colors.red;
        if total_c > 0.01 {
            let mut cursor_y = by_base;
            for (amt, col) in [
                (w.backpack_pollen_colors.white, Color::WHITE),
                (w.backpack_pollen_colors.blue, Color::srgb_u8(0x38, 0xBD, 0xF8)),
                (w.backpack_pollen_colors.red, Color::srgb_u8(0xFB, 0x71, 0x85)),
            ] {
                let frac = (amt / total_c) as f32;
                let sh = filled_h * frac;
                if sh < 0.02 {
                    continue;
                }
                let mat = cache.get_unlit_mat(materials, col, 1.0);
                let pos = player_world + yaw_rot * Vec3::new(0.0, cursor_y + sh * 0.5, local_z);
                emit_char_fx(
                    &mut commands,
                    &mut fx_pool,
                    &mut fx_q,
                    cache.mesh_unit_box.clone(),
                    mat,
                    Transform::from_translation(pos)
                        .with_rotation(yaw_rot)
                        .with_scale(Vec3::new(6.5 * s, sh, 0.08)),
                );
                cursor_y += sh;
            }
        } else {
            let mat = cache.get_unlit_mat(materials, THEME.ui.gold, 1.0);
            let pos = player_world + yaw_rot * Vec3::new(0.0, by_base + filled_h * 0.5, local_z);
            emit_char_fx(
                &mut commands,
                &mut fx_pool,
                &mut fx_q,
                cache.mesh_unit_box.clone(),
                mat,
                Transform::from_translation(pos)
                    .with_rotation(yaw_rot)
                    .with_scale(Vec3::new(6.5 * s, filled_h, 0.08)),
            );
        }
    }

    let pollen_mark = get_active_buff_stacks(Some(&w.buffs), BuffId::PollenMark, w.elapsed_sec) > 0
        || get_active_buff_stacks(Some(&w.buffs), BuffId::Inspire, w.elapsed_sec) > 0;
    let honey_mark = get_active_buff_stacks(Some(&w.buffs), BuffId::HoneyMark, w.elapsed_sec) > 0;
    if pollen_mark && w.player_altitude < 20.0 {
        let mat = cache.get_unlit_mat(materials, THEME.effects.pollen_mark_aura, 0.85);
        emit_char_fx(
            &mut commands,
            &mut fx_pool,
            &mut fx_q,
            cache.mesh_ring_unit.clone(),
            mat,
            Transform::from_translation(player_world + Vec3::new(0.0, 0.06, 0.0))
                .with_scale(Vec3::splat(46.0 * SIM_TO_WORLD)),
        );
    }
    if honey_mark && w.player_altitude < 20.0 {
        let mat = cache.get_unlit_mat(materials, THEME.effects.honey_mark_aura, 0.85);
        emit_char_fx(
            &mut commands,
            &mut fx_pool,
            &mut fx_q,
            cache.mesh_ring_unit.clone(),
            mat,
            Transform::from_translation(player_world + Vec3::new(0.0, 0.1, 0.0))
                .with_scale(Vec3::splat(38.0 * SIM_TO_WORLD)),
        );
    }
}

fn compute_bee_3d_rotation(bee: &BeeActor, current_rot: Quat) -> Quat {
    let speed = bee.vx.hypot(bee.vy) as f32;
    let current_yaw = current_rot.to_euler(EulerRot::YXZ).0;
    let yaw = if speed > 4.0 {
        (-bee.vy as f32).atan2(bee.vx as f32)
    } else {
        current_yaw
    };
    let speed_frac = (speed / 220.0).clamp(0.0, 1.0);
    let pitch = match bee.state {
        BeeState::Dive => -0.44,
        BeeState::Harvesting => 0.10 + (bee.zig_phase as f32 * 0.6).sin() * 0.06,
        _ => -0.14 * speed_frac,
    };
    let bank = (bee.zig_phase as f32 * 0.7).sin() * 0.09 * speed_frac;
    Quat::from_rotation_y(yaw) * Quat::from_rotation_z(pitch) * Quat::from_rotation_x(bank)
}

/// Синхронизирует всех пчёл роя в 3D (корпус, крылья, переносимая пыльца, ауры, лучи сбора).
fn sync_bees_render_system(
    mut commands: Commands,
    time: Res<Time>,
    sim: Res<SimEngineResource>,
    graphics: Res<GraphicsSettings>,
    mut assets: CharAssetsParam,
    mut fx_pool: ResMut<CharFxPool>,
    mut fx_q: CharFxQuery,
    mut bees_q: Query<
        (Entity, &mut Transform, &mut BeeRootMarker, &Children),
        (
            Without<BeeBodyChildMarker>,
            Without<BeeOutlineChildMarker>,
            Without<BeeWingChildMarker>,
            Without<BeePollenOrbChildMarker>,
            Without<DynamicCharFxMarker>,
        ),
    >,
    mut body_q: Query<
        &mut Mesh3d,
        (
            With<BeeBodyChildMarker>,
            Without<BeeOutlineChildMarker>,
            Without<BeeRootMarker>,
            Without<BeeWingChildMarker>,
            Without<BeePollenOrbChildMarker>,
            Without<DynamicCharFxMarker>,
        ),
    >,
    mut bee_outline_q: Query<
        (&mut Mesh3d, &mut Visibility),
        (
            With<BeeOutlineChildMarker>,
            Without<BeeBodyChildMarker>,
            Without<BeeRootMarker>,
            Without<BeeWingChildMarker>,
            Without<BeePollenOrbChildMarker>,
            Without<DynamicCharFxMarker>,
        ),
    >,
    mut wing_q: Query<
        &mut Transform,
        (
            With<BeeWingChildMarker>,
            Without<BeeRootMarker>,
            Without<BeeBodyChildMarker>,
            Without<BeeOutlineChildMarker>,
            Without<BeePollenOrbChildMarker>,
            Without<DynamicCharFxMarker>,
        ),
    >,
    mut orb_q: Query<
        &mut Visibility,
        (
            With<BeePollenOrbChildMarker>,
            Without<BeeRootMarker>,
            Without<BeeBodyChildMarker>,
            Without<BeeOutlineChildMarker>,
            Without<BeeWingChildMarker>,
            Without<DynamicCharFxMarker>,
        ),
    >,
) {
    let CharAssetsParam {
        ref mut cache,
        ref mut meshes,
        ref mut materials,
        ref mut images,
    } = assets;
    cache.ensure_shared(meshes, materials, images);
    let w = sim.engine.world();
    let cat = sim.engine.catalog();
    let swarm = &sim.engine.swarm().bee_actors;
    let rot_blend = (time.delta_secs() * 11.0).clamp(0.0, 1.0);

    let mut active_by_uid: HashMap<&str, &BeeActor> = HashMap::with_capacity(swarm.len());
    for b in swarm {
        active_by_uid.insert(b.uid.as_str(), b);
    }

    let mut existing_uids = HashSet::with_capacity(swarm.len());
    for (ent, mut root_tf, mut marker, children) in &mut bees_q {
        let Some(&bee) = active_by_uid.get(marker.uid.as_str()) else {
            commands.entity(ent).despawn();
            continue;
        };
        existing_uids.insert(bee.uid.clone());
        let Some(sp) = cat.bee_species.get(&bee.species_id) else {
            continue;
        };
        let is_royal = bee.species_id == BeeSpeciesId::Royal;
        let is_mythic = sp.rarity == RarityTier::Mythic;
        let base_scale = if is_royal || is_mythic {
            THEME.scales.bee_royal_or_mythic
        } else if matches!(bee.species_id, BeeSpeciesId::Bomber | BeeSpeciesId::Bumble) {
            THEME.scales.bee_bomber
        } else {
            THEME.scales.bee_base
        };
        let sc = (base_scale * if bee.gifted { THEME.scales.bee_gifted_mult } else { 1.0 }) as f32;
        let y_up = 0.72 + (bee.altitude as f32) * SIM_TO_WORLD;
        let target_pos = sim_to_world_xz(bee.x, bee.y, y_up);
        let desired_rot = compute_bee_3d_rotation(bee, root_tf.rotation);
        let target_rot = root_tf.rotation.slerp(desired_rot, rot_blend);
        let target_scale = Vec3::splat(sc);
        if root_tf.translation != target_pos {
            root_tf.translation = target_pos;
        }
        if root_tf.rotation != target_rot {
            root_tf.rotation = target_rot;
        }
        if root_tf.scale != target_scale {
            root_tf.scale = target_scale;
        }

        let needs_mesh = marker.last_species != bee.species_id || marker.last_gifted != bee.gifted;
        marker.last_species = bee.species_id;
        marker.last_gifted = bee.gifted;

        let flap = (bee.wing_phase.sin() as f32) * 0.45;
        let carry_vis = if bee.convert_pollen_carry > 0.0 {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        let new_bee_mesh = if needs_mesh {
            Some(
                cache
                    .bee_body_cache
                    .entry((bee.species_id, bee.gifted))
                    .or_insert_with(|| meshes.add(build_bee_body_mesh(sp, bee.gifted)))
                    .clone(),
            )
        } else {
            None
        };
        let outline_vis = if graphics.low_preset {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        };
        for child in children.iter() {
            if let Some(ref mh) = new_bee_mesh {
                if let Ok(mut m) = body_q.get_mut(child) {
                    if m.0 != *mh {
                        m.0 = mh.clone();
                    }
                }
            }
            if let Ok((mut m, mut ovis)) = bee_outline_q.get_mut(child) {
                if let Some(ref mh) = new_bee_mesh {
                    if m.0 != *mh {
                        m.0 = mh.clone();
                    }
                }
                if *ovis != outline_vis {
                    *ovis = outline_vis;
                }
            }
            if let Ok(mut wtf) = wing_q.get_mut(child) {
                let target_wing_rot = Quat::from_rotation_x(flap);
                if wtf.rotation != target_wing_rot {
                    wtf.rotation = target_wing_rot;
                }
            }
            if let Ok(mut ovis) = orb_q.get_mut(child) {
                if *ovis != carry_vis {
                    *ovis = carry_vis;
                }
            }
        }
    }

    for bee in swarm {
        let Some(sp) = cat.bee_species.get(&bee.species_id) else {
            continue;
        };
        let is_royal = bee.species_id == BeeSpeciesId::Royal;
        let is_mythic = sp.rarity == RarityTier::Mythic;
        let base_scale = if is_royal || is_mythic {
            THEME.scales.bee_royal_or_mythic
        } else if matches!(bee.species_id, BeeSpeciesId::Bomber | BeeSpeciesId::Bumble) {
            THEME.scales.bee_bomber
        } else {
            THEME.scales.bee_base
        };
        let sc = (base_scale * if bee.gifted { THEME.scales.bee_gifted_mult } else { 1.0 }) as f32;
        let y_up = 0.72 + (bee.altitude as f32) * SIM_TO_WORLD;

        if !existing_uids.contains(&bee.uid) {
            let mh = cache
                .bee_body_cache
                .entry((bee.species_id, bee.gifted))
                .or_insert_with(|| meshes.add(build_bee_body_mesh(sp, bee.gifted)))
                .clone();
            let orb_mat = cache.get_unlit_mat(materials, Color::srgb_u8(0xFA, 0xCC, 0x15), 1.0);
            let init_rot = compute_bee_3d_rotation(bee, Quat::IDENTITY);
            commands
                .spawn((
                    BeeRootMarker {
                        uid: bee.uid.clone(),
                        last_species: bee.species_id,
                        last_gifted: bee.gifted,
                    },
                    Transform::from_translation(sim_to_world_xz(bee.x, bee.y, y_up))
                        .with_rotation(init_rot)
                        .with_scale(Vec3::splat(sc)),
                    Visibility::Inherited,
                ))
                .with_children(|p| {
                    p.spawn((
                        BeeBodyChildMarker,
                        Mesh3d(mh.clone()),
                        MeshMaterial3d(cache.mat_vtx_opaque.clone()),
                        Transform::default(),
                    ));
                    p.spawn((
                        BeeOutlineChildMarker,
                        Mesh3d(mh),
                        MeshMaterial3d(cache.mat_outline.clone()),
                        Transform::from_scale(Vec3::splat(THEME.scales.outline_scale)),
                        if graphics.low_preset {
                            Visibility::Hidden
                        } else {
                            Visibility::Inherited
                        },
                    ));
                    p.spawn((
                        BeeWingChildMarker,
                        Mesh3d(cache.mesh_bee_wings.clone()),
                        MeshMaterial3d(cache.mat_vtx_transparent.clone()),
                        Transform::from_xyz(-0.15, 0.56, 0.0),
                    ));
                    p.spawn((
                        BeePollenOrbChildMarker,
                        Mesh3d(cache.mesh_unit_sphere.clone()),
                        MeshMaterial3d(orb_mat),
                        Transform::from_xyz(0.1, -0.62, 0.0).with_scale(Vec3::splat(5.2 * SIM_TO_WORLD)),
                        if bee.convert_pollen_carry > 0.0 {
                            Visibility::Inherited
                        } else {
                            Visibility::Hidden
                        },
                    ));
                });
        }

        // Тень под пчелой + ауры (Gifted, Royal) + луч сбора пыльцы + шлейф рывка (через пул)
        let shadow_scale = (1.0 - (bee.altitude as f32) / 84.0).max(0.45) * sc;
        emit_char_fx(
            &mut commands,
            &mut fx_pool,
            &mut fx_q,
            cache.mesh_shadow_disc.clone(),
            cache.mat_shadow.clone(),
            Transform::from_translation(sim_to_world_xz(bee.x, bee.y + 12.0, 0.02))
                .with_scale(Vec3::new(13.0 * SIM_TO_WORLD * shadow_scale, 1.0, 5.2 * SIM_TO_WORLD * shadow_scale)),
        );

        if bee.gifted {
            let pulse = (19.0 + (w.elapsed_sec * 5.0 + bee.wing_phase * 0.1).sin() * 2.5) * ((sc as f64) / 1.15);
            let mat = cache.get_unlit_mat(materials, THEME.characters.bee_gifted_aura_stroke, 0.72);
            emit_char_fx(
                &mut commands,
                &mut fx_pool,
                &mut fx_q,
                cache.mesh_ring_unit.clone(),
                mat,
                Transform::from_translation(sim_to_world_xz(bee.x, bee.y, y_up - 0.15))
                    .with_scale(Vec3::splat((pulse as f32) * SIM_TO_WORLD)),
            );
        }
        if is_royal {
            let mat = cache.get_unlit_mat(materials, THEME.characters.bee_royal_aura, 0.55);
            emit_char_fx(
                &mut commands,
                &mut fx_pool,
                &mut fx_q,
                cache.mesh_ring_unit.clone(),
                mat,
                Transform::from_translation(sim_to_world_xz(bee.x, bee.y, 0.04))
                    .with_scale(Vec3::splat(185.0 * SIM_TO_WORLD)),
            );
        }
        if bee.state == BeeState::Harvesting {
            if let Some(target_key) = &bee.target_flower_key {
                if let Some(fl) = w.flowers.get(target_key) {
                    let a = sim_to_world_xz(bee.x, bee.y, y_up - 0.1);
                    let b = sim_to_world_xz(fl.x, fl.y, 0.3);
                    let mid = (a + b) * 0.5;
                    let len = a.distance(b).max(0.1);
                    let accent = parse_theme_color_or(&sp.accent_color, THEME.ui.gold);
                    let mat = cache.get_unlit_mat(materials, accent, 0.9);
                    emit_char_fx(
                        &mut commands,
                        &mut fx_pool,
                        &mut fx_q,
                        cache.mesh_unit_box.clone(),
                        mat,
                        Transform::from_translation(mid)
                            .looking_at(b, Vec3::Y)
                            .with_scale(Vec3::new(0.14, 0.14, len)),
                    );
                }
            }
        }
        // Боевое визуальное сопровождение атак пчёл: аура наведения, светящееся жало, шлейфы и вспышка удара
        if bee.combat_target_key.is_some() || bee.combat_dash_phase > 0.05 || bee.combat_overshoot_timer > 0.05 {
            let accent = parse_theme_color_or(&sp.accent_color, THEME.ui.gold);
            let vm = bee.vx.hypot(bee.vy).max(1.0);
            let ux = bee.vx / vm;
            let uy = bee.vy / vm;
            let px = -uy;
            let py = ux;

            // 1. Боевая кольцевая аура вокруг пчелы в бою
            let lock_alpha = if bee.combat_dash_phase > 0.05 { 0.85 } else { 0.42 };
            let lock_mat = cache.get_unlit_mat(materials, Color::srgb_u8(0xF8, 0x71, 0x71), lock_alpha);
            emit_char_fx(
                &mut commands,
                &mut fx_pool,
                &mut fx_q,
                cache.mesh_ring_unit.clone(),
                lock_mat,
                Transform::from_translation(sim_to_world_xz(bee.x, bee.y, y_up - 0.12))
                    .with_scale(Vec3::splat((15.0 * sc) * SIM_TO_WORLD)),
            );

            // 2. Светящееся вперёд копьё-жало на пике атаки
            if bee.combat_dash_phase > 0.08 || bee.combat_overshoot_timer > 0.04 {
                let lance_a = sim_to_world_xz(bee.x + ux * 6.0, bee.y + uy * 6.0, y_up);
                let lance_b = sim_to_world_xz(bee.x + ux * 26.0, bee.y + uy * 26.0, y_up);
                let l_mid = (lance_a + lance_b) * 0.5;
                let l_len = lance_a.distance(lance_b).max(0.1);
                let lance_mat = cache.get_unlit_mat(materials, Color::srgb_u8(0xFE, 0xF0, 0x8A), 0.94);
                emit_char_fx(
                    &mut commands,
                    &mut fx_pool,
                    &mut fx_q,
                    cache.mesh_unit_box.clone(),
                    lance_mat,
                    Transform::from_translation(l_mid)
                        .looking_at(lance_b, Vec3::Y)
                        .with_scale(Vec3::new(0.11, 0.11, l_len)),
                );
            }

            // 3. Двойной реактивный шлейф рывка + вспышка удара при контакте
            if bee.combat_dash_phase > 0.08 {
                let trail_alpha = bee.combat_dash_phase.clamp(0.25, 0.92) as f32;
                let mat = cache.get_unlit_mat(materials, accent, trail_alpha);
                for side_off in [-4.5_f64, 4.5_f64] {
                    let a = sim_to_world_xz(bee.x - ux * 8.0 + px * side_off, bee.y - uy * 8.0 + py * side_off, y_up);
                    let b = sim_to_world_xz(bee.x - ux * 38.0 + px * side_off, bee.y - uy * 38.0 + py * side_off, y_up);
                    let mid = (a + b) * 0.5;
                    let len = a.distance(b).max(0.1);
                    emit_char_fx(
                        &mut commands,
                        &mut fx_pool,
                        &mut fx_q,
                        cache.mesh_unit_box.clone(),
                        mat.clone(),
                        Transform::from_translation(mid)
                            .looking_at(b, Vec3::Y)
                            .with_scale(Vec3::new(0.10, 0.10, len)),
                    );
                }
            }

            if bee.combat_overshoot_timer > 0.08 {
                let slash_prog = (bee.combat_overshoot_timer / 0.25).clamp(0.1, 1.0) as f32;
                let center_pos = sim_to_world_xz(bee.x, bee.y, y_up);
                let impact_mat = cache.get_unlit_mat(
                    materials,
                    Color::srgb_u8(0xFB, 0x71, 0x85),
                    slash_prog * 0.82,
                );
                emit_char_fx(
                    &mut commands,
                    &mut fx_pool,
                    &mut fx_q,
                    cache.mesh_ring_unit.clone(),
                    impact_mat,
                    Transform::from_translation(center_pos)
                        .with_scale(Vec3::splat((25.0 * (1.25 - slash_prog * 0.45)) * SIM_TO_WORLD)),
                );

                let core_mat = cache.get_unlit_mat(
                    materials,
                    Color::srgb_u8(0xFE, 0xF0, 0x8A),
                    slash_prog * 0.95,
                );
                emit_char_fx(
                    &mut commands,
                    &mut fx_pool,
                    &mut fx_q,
                    cache.mesh_unit_sphere.clone(),
                    core_mat.clone(),
                    Transform::from_translation(center_pos)
                        .with_scale(Vec3::splat((8.5 * slash_prog) * SIM_TO_WORLD)),
                );

                let spark_len = (28.0 * (1.15 - slash_prog * 0.3)) * SIM_TO_WORLD;
                for ang in [0.45_f32, -0.45_f32, 1.57_f32] {
                    emit_char_fx(
                        &mut commands,
                        &mut fx_pool,
                        &mut fx_q,
                        cache.mesh_unit_box.clone(),
                        core_mat.clone(),
                        Transform::from_translation(center_pos)
                            .with_rotation(Quat::from_rotation_y(ang) * Quat::from_rotation_z(0.28))
                            .with_scale(Vec3::new(spark_len, 0.09, 0.09)),
                    );
                }
            }
        }
    }
}

/// Синхронизирует 3D-улей (`drawBssHive` L1414–1597): площадку конвертации, стену и до 60 сот с 3D-цифрами уровня.
fn sync_hive_render_system(
    mut commands: Commands,
    sim: Res<SimEngineResource>,
    mut assets: CharAssetsParam,
    mut fx_pool: ResMut<CharFxPool>,
    mut fx_q: CharFxQuery,
    mut labels: ResMut<PendingCharLabels>,
    mut wall_q: Query<
        (&mut Mesh3d, &mut Transform, &mut HiveStaticWallMarker),
        (Without<HiveCellFxMarker>, Without<DynamicCharFxMarker>),
    >,
    mut hive_fx_q: Query<
        (Entity, &HiveCellFxMarker, &mut Transform),
        (Without<HiveStaticWallMarker>, Without<DynamicCharFxMarker>),
    >,
) {
    let CharAssetsParam {
        ref mut cache,
        ref mut meshes,
        ref mut materials,
        ref mut images,
    } = assets;
    cache.ensure_shared(meshes, materials, images);
    let w = sim.engine.world();
    let save = sim.engine.save();
    let lang = save.resolved_language();
    let cat = sim.engine.catalog();
    let plaza = &cat.constants.hive_plaza;

    // 1) Площадка конвертации улья на площади (через пул)
    let dist_to_pad = (w.player_x - plaza.pad_x).hypot(w.player_y - plaza.pad_y);
    let in_zone = dist_to_pad <= HIVE_ZONE_RADIUS;
    let pad_pulse = (1.0 + (w.elapsed_sec * 3.5).sin() * 0.04) as f32;
    let pad_fill = if in_zone {
        THEME.world.hive_pad_active_fill
    } else {
        THEME.world.hive_pad_idle_fill
    };
    let pad_stroke = if in_zone {
        THEME.world.hive_pad_active_stroke
    } else {
        THEME.world.hive_pad_idle_stroke
    };
    let rx = (HIVE_ZONE_RADIUS as f32) * SIM_TO_WORLD * pad_pulse;
    let rz = rx * 0.54;
    let pad_mat = cache.get_unlit_mat(materials, pad_fill, 0.65);
    let stroke_mat = cache.get_unlit_mat(materials, pad_stroke, 1.0);
    let pad_pos = sim_to_world_xz(plaza.pad_x, plaza.pad_y, 0.04);
    emit_char_fx(
        &mut commands,
        &mut fx_pool,
        &mut fx_q,
        cache.mesh_shadow_disc.clone(),
        pad_mat,
        Transform::from_translation(pad_pos).with_scale(Vec3::new(rx, 1.0, rz)),
    );
    emit_char_fx(
        &mut commands,
        &mut fx_pool,
        &mut fx_q,
        cache.mesh_ring_unit.clone(),
        stroke_mat,
        Transform::from_translation(pad_pos + Vec3::new(0.0, 0.03, 0.0))
            .with_scale(Vec3::new(rx, 1.0, rz)),
    );
    let pad_text = if w.converting {
        pick(lang, "ПЧЁЛЫ ПЕРЕРАБАТЫВАЮТ МЁД...", "BEES CONVERTING HONEY...")
    } else if in_zone {
        pick(lang, "УЛЕЙ: КОНВЕРТАЦИЯ [E]", "HIVE: CONVERT [E]")
    } else {
        pick(lang, "УЛЕЙ: ВСТАНЬТЕ СЮДА", "HIVE: STAND HERE")
    };
    let pad_text_col = if in_zone {
        THEME.world.hive_pad_active_text
    } else {
        THEME.world.hive_pad_idle_text
    };
    labels.items.push((pad_pos + Vec3::new(0.0, 0.4, 0.0), pad_text.to_string(), pad_text_col, 12.0));

    // 2) Стена улья (пересоздаётся только при изменении visible_rows, материал Roblox Studs)
    let max_slots = cat.constants.max_hive_slots.max(10) as usize;
    let unlocked_slots = save.hive_slots.clamp(10, cat.constants.max_hive_slots) as usize;
    let max_rows = max_slots.div_ceil(WORLD_HIVE_COLS);
    let visible_rows = ((unlocked_slots + WORLD_HIVE_COLS).div_ceil(WORLD_HIVE_COLS))
        .max(4)
        .min(max_rows);
    let visible_slots = max_slots.min(visible_rows * WORLD_HIVE_COLS);

    let wall_world_pos = sim_to_world_xz(
        plaza.hive_x,
        plaza.hive_y + WORLD_HIVE_WALL_FRONT_OFFSET_Y,
        0.0,
    );
    let sway_ang =
        ((w.elapsed_sec as f32) * THEME.scales.hive_sway_speed).sin() * THEME.scales.hive_sway_amp_rad;
    let sway_rot = Quat::from_rotation_z(sway_ang);

    if let Some((mut wall_mesh, mut wall_tf, mut wall_marker)) = wall_q.iter_mut().next() {
        if wall_marker.last_key != visible_rows as u64 {
            let mh = cache
                .hive_wall_cache
                .entry(visible_rows)
                .or_insert_with(|| meshes.add(build_hive_wall_mesh(visible_rows)))
                .clone();
            wall_mesh.0 = mh;
            wall_marker.last_key = visible_rows as u64;
        }
        if wall_tf.translation != wall_world_pos {
            wall_tf.translation = wall_world_pos;
        }
        if wall_tf.rotation != sway_rot {
            wall_tf.rotation = sway_rot;
        }
    } else {
        let mh = cache
            .hive_wall_cache
            .entry(visible_rows)
            .or_insert_with(|| meshes.add(build_hive_wall_mesh(visible_rows)))
            .clone();
        commands.spawn((
            HiveStaticWallMarker {
                last_key: visible_rows as u64,
            },
            Mesh3d(mh),
            MeshMaterial3d(cache.mat_stud_plastic.clone()),
            Transform::from_translation(wall_world_pos).with_rotation(sway_rot),
        ));
    }

    // 3) Соты улья + миниатюры пчёл + depth-tested 3D-цифры уровней (AlphaMode::Mask)
    let slot_map = get_hive_slot_map(cat, &save.bees, cat.constants.max_hive_slots);
    let mut hasher = DefaultHasher::new();
    unlocked_slots.hash(&mut hasher);
    visible_slots.hash(&mut hasher);
    w.selected_bee_uid.hash(&mut hasher);
    for (idx, maybe_bee) in slot_map.iter().enumerate().take(visible_slots) {
        idx.hash(&mut hasher);
        let owned = if idx < unlocked_slots { *maybe_bee } else { None };
        if let Some(bee) = owned {
            true.hash(&mut hasher);
            bee.uid.hash(&mut hasher);
            bee.species_id.hash(&mut hasher);
            bee.gifted.hash(&mut hasher);
            bee.level.hash(&mut hasher);
        } else {
            false.hash(&mut hasher);
        }
    }
    let hive_hash = hasher.finish();

    if cache.last_hive_cells_hash != Some(hive_hash) {
        cache.last_hive_cells_hash = Some(hive_hash);
        for (ent, _, _) in &hive_fx_q {
            commands.entity(ent).despawn();
        }

        for (idx, maybe_bee) in slot_map.iter().enumerate().take(visible_slots) {
            let (cell_pos, cell_alt) = get_hive_cell_3d_position(cat, idx);
            let is_unlocked = idx < unlocked_slots;
            let owned = if is_unlocked { *maybe_bee } else { None };
            let is_selected = owned
                .zip(w.selected_bee_uid.as_ref())
                .is_some_and(|(b, sel)| &b.uid == sel);
            let is_gifted = owned.and_then(|b| b.gifted).unwrap_or(false);

            let fill_col = if owned.is_some() {
                if is_gifted {
                    Color::srgb_u8(0xD9, 0x77, 0x06)
                } else {
                    Color::srgb_u8(0xB4, 0x53, 0x09)
                }
            } else if is_unlocked {
                THEME.world.hive_empty_cell
            } else {
                Color::srgba(120.0 / 255.0, 53.0 / 255.0, 15.0 / 255.0, 0.55)
            };
            let border_col = if is_selected {
                Color::srgb_u8(0x22, 0xD3, 0xEE)
            } else if is_gifted {
                THEME.world.hive_gifted_border
            } else if owned.is_some() {
                Color::srgb_u8(0x78, 0x35, 0x0F)
            } else if is_unlocked {
                THEME.world.hive_empty_highlight
            } else {
                Color::srgba(202.0 / 255.0, 138.0 / 255.0, 4.0 / 255.0, 0.35)
            };
            let border_thick = if is_selected { 4u8 } else if is_gifted { 3u8 } else { 2u8 };
            let hex_mh = cache
                .hex_cell_cache
                .entry((color_u32(fill_col), color_u32(border_col), border_thick))
                .or_insert_with(|| meshes.add(build_hex_cell_mesh(fill_col, border_col, border_thick as f32)))
                .clone();

            let cell_world = sim_to_world_xz(
                cell_pos.x,
                cell_pos.y,
                0.45 + (cell_alt as f32) * SIM_TO_WORLD,
            );
            let cell_base_pos = cell_world + Vec3::new(0.0, 0.0, 0.08);
            let cell_pos_swayed = wall_world_pos + sway_rot * (cell_base_pos - wall_world_pos);
            commands.spawn((
                HiveCellFxMarker {
                    base_pos: cell_base_pos,
                    base_rot: Quat::IDENTITY,
                },
                Mesh3d(hex_mh),
                MeshMaterial3d(cache.mat_hive_unlit.clone()),
                Transform::from_translation(cell_pos_swayed).with_rotation(sway_rot),
            ));

            if let Some(bee) = owned {
                if let Some(sp) = cat.bee_species.get(&bee.species_id) {
                    let bee_mh = cache
                        .bee_body_cache
                        .entry((bee.species_id, is_gifted))
                        .or_insert_with(|| meshes.add(build_bee_body_mesh(sp, is_gifted)))
                        .clone();
                    let bee_base_pos = cell_world + Vec3::new(0.0, 0.08, 0.90);
                    let bee_base_rot = Quat::from_euler(EulerRot::XYZ, 0.14, -0.92, 0.0);
                    let bee_pos_swayed = wall_world_pos + sway_rot * (bee_base_pos - wall_world_pos);
                    commands.spawn((
                        HiveCellFxMarker {
                            base_pos: bee_base_pos,
                            base_rot: bee_base_rot,
                        },
                        Mesh3d(bee_mh),
                        MeshMaterial3d(cache.mat_hive_unlit.clone()),
                        Transform::from_translation(bee_pos_swayed)
                            .with_rotation(sway_rot * bee_base_rot)
                            .with_scale(Vec3::splat(0.98)),
                    ));

                    let wing_offset = bee_base_rot * Vec3::new(-0.15, 0.56 * 0.98, 0.0);
                    let wing_base_pos = bee_base_pos + wing_offset;
                    let wing_pos_swayed = wall_world_pos + sway_rot * (wing_base_pos - wall_world_pos);
                    commands.spawn((
                        HiveCellFxMarker {
                            base_pos: wing_base_pos,
                            base_rot: bee_base_rot,
                        },
                        Mesh3d(cache.mesh_bee_wings.clone()),
                        MeshMaterial3d(cache.mat_vtx_transparent.clone()),
                        Transform::from_translation(wing_pos_swayed)
                            .with_rotation(sway_rot * bee_base_rot)
                            .with_scale(Vec3::splat(0.98)),
                    ));

                    let digits_mh = cache
                        .hive_level_mesh_cache
                        .entry(bee.level)
                        .or_insert_with(|| meshes.add(build_hive_level_digits_mesh(bee.level)))
                        .clone();
                    let digits_base_pos = cell_world + Vec3::new(0.0, -0.60, 0.34);
                    let digits_pos_swayed = wall_world_pos + sway_rot * (digits_base_pos - wall_world_pos);
                    commands.spawn((
                        HiveCellFxMarker {
                            base_pos: digits_base_pos,
                            base_rot: Quat::IDENTITY,
                        },
                        Mesh3d(digits_mh),
                        MeshMaterial3d(cache.mat_hive_digits.clone()),
                        Transform::from_translation(digits_pos_swayed).with_rotation(sway_rot),
                    ));
                }
            }
        }
    } else {
        for (_, marker, mut fx_tf) in &mut hive_fx_q {
            let target_pos = wall_world_pos + sway_rot * (marker.base_pos - wall_world_pos);
            let target_rot = sway_rot * marker.base_rot;
            if fx_tf.translation != target_pos {
                fx_tf.translation = target_pos;
            }
            if fx_tf.rotation != target_rot {
                fx_tf.rotation = target_rot;
            }
        }
    }
}

#[derive(bevy::ecs::system::SystemParam)]
struct MobGlbQueries<'w, 's> {
    boss_glb_q: Query<
        'w,
        's,
        (&'static BossGlbMarker, &'static mut Transform, &'static mut Visibility),
        (
            Without<DynamicCharFxMarker>,
            Without<CharHpBarRootMarker>,
            Without<CharHpBarPartMarker>,
            Without<PlayerRootMarker>,
            Without<MobGlbMarker>,
            Without<RoboMobGlbMarker>,
            Without<AntMobGlbMarker>,
        ),
    >,
    mob_glb_q: Query<
        'w,
        's,
        (Entity, &'static MobGlbMarker, &'static mut Transform, &'static mut Visibility),
        (
            Without<DynamicCharFxMarker>,
            Without<CharHpBarRootMarker>,
            Without<CharHpBarPartMarker>,
            Without<PlayerRootMarker>,
            Without<BossGlbMarker>,
            Without<RoboMobGlbMarker>,
            Without<AntMobGlbMarker>,
        ),
    >,
    robo_glb_q: Query<
        'w,
        's,
        (Entity, &'static RoboMobGlbMarker, &'static mut Transform, &'static mut Visibility),
        (
            Without<DynamicCharFxMarker>,
            Without<CharHpBarRootMarker>,
            Without<CharHpBarPartMarker>,
            Without<PlayerRootMarker>,
            Without<BossGlbMarker>,
            Without<MobGlbMarker>,
            Without<AntMobGlbMarker>,
        ),
    >,
    ant_glb_q: Query<
        'w,
        's,
        (Entity, &'static AntMobGlbMarker, &'static mut Transform, &'static mut Visibility),
        (
            Without<DynamicCharFxMarker>,
            Without<CharHpBarRootMarker>,
            Without<CharHpBarPartMarker>,
            Without<PlayerRootMarker>,
            Without<BossGlbMarker>,
            Without<MobGlbMarker>,
            Without<RoboMobGlbMarker>,
        ),
    >,
}

/// Синхронизирует полевых мобов (с увеличением крупных видов), боссов, Robo- и Ant-мобов + billboard HP-бары.
fn sync_mobs_bosses_and_challenge_chars_system(
    mut commands: Commands,
    time: Res<Time>,
    sim: Res<SimEngineResource>,
    asset_server: Option<Res<AssetServer>>,
    mut rot_cache: ResMut<EntityRotationCache>,
    mut assets: CharAssetsParam,
    mut fx_pool: ResMut<CharFxPool>,
    mut fx_q: CharFxQuery,
    mut hp_pool: ResMut<HpBarPool>,
    mut hp_root_q: HpBarRootQuery,
    mut hp_part_q: HpBarPartQuery,
    mob_glbs: MobGlbQueries,
    mut hotspots: ResMut<EntityHotspotRegistry>,
    mut labels: ResMut<PendingCharLabels>,
) {
    let MobGlbQueries {
        mut boss_glb_q,
        mut mob_glb_q,
        mut robo_glb_q,
        mut ant_glb_q,
    } = mob_glbs;
    let CharAssetsParam {
        ref mut cache,
        ref mut meshes,
        ref mut materials,
        ref mut images,
    } = assets;
    cache.ensure_shared(meshes, materials, images);

    let w = sim.engine.world();
    let lang = sim.engine.save().resolved_language();
    let cat = sim.engine.catalog();
    if w.phase != GamePhase::Playing && w.phase != GamePhase::Paused {
        return;
    }
    let dt = time.delta_secs().clamp(0.0, 0.1);
    let turn_alpha = (dt * THEME.scales.mob_turn_speed).clamp(0.0, 1.0);
    let zoom = w.camera_zoom.max(0.25);
    let pad = THEME.scales.render_cull_radius_sim.max(480.0);
    let view_min_x = w.camera_x - pad;
    let view_max_x = w.camera_x + w.width / zoom + pad;
    let view_min_y = w.camera_y - pad;
    let view_max_y = w.camera_y + w.height / zoom + pad;

    let ctrl = sim.engine.mobs_and_bosses();

    // 1) Полевые мобы
    for (mob_idx, mob) in ctrl.mobs.iter().enumerate() {
        if mob.hp <= 0.0
            || mob.x < view_min_x
            || mob.x > view_max_x
            || mob.y < view_min_y
            || mob.y > view_max_y
        {
            continue;
        }
        let target_yaw = if let Some((tx, ty)) = mob.target_x.zip(mob.target_y) {
            let (dx, dy) = (tx - mob.x, ty - mob.y);
            if dx.hypot(dy) > 4.0 {
                (dx as f32).atan2(dy as f32)
            } else {
                ((w.player_x - mob.x) as f32).atan2((w.player_y - mob.y) as f32)
            }
        } else if let Some(&(px, py, _)) = rot_cache.mob_yaws.get(&mob_idx) {
            let (dx, dy) = (mob.x - px, mob.y - py);
            let d = dx.hypot(dy);
            if d > 0.25 && d < 120.0 {
                (dx as f32).atan2(dy as f32)
            } else {
                ((w.player_x - mob.x) as f32).atan2((w.player_y - mob.y) as f32)
            }
        } else {
            ((w.player_x - mob.x) as f32).atan2((w.player_y - mob.y) as f32)
        };
        let mob_yaw = {
            let entry = rot_cache.mob_yaws.entry(mob_idx).or_insert((mob.x, mob.y, target_yaw));
            entry.0 = mob.x;
            entry.1 = mob.y;
            entry.2 = lerp_angle_yaw(entry.2, target_yaw, turn_alpha);
            entry.2
        };
        let Some(def) = cat.entities.mobs.get(&mob.kind) else {
            continue;
        };
        let mob_scale = if is_large_mob(mob.kind) {
            THEME.scales.large_mob_mult as f32
        } else {
            1.0
        };
        let bob = (mob.bob_phase.sin() * 2.5) as f32 * SIM_TO_WORLD;
        let tint_bucket: u8 = if mob.hit_flash > 0.0 {
            1
        } else if mob.windup_timer.is_some_and(|t| t > 0.0) {
            2
        } else {
            0
        };
        let fill_body = match tint_bucket {
            1 => THEME.characters.mob_hit_flash,
            2 => Color::srgb_u8(0xFB, 0x92, 0x3C),
            _ => parse_theme_color_or(&def.body_color, THEME.ui.danger),
        };
        let mh = cache
            .mob_cache
            .entry((mob.kind, tint_bucket))
            .or_insert_with(|| meshes.add(build_mob_mesh(mob.kind, fill_body)))
            .clone();

        // Индикатор телеграфа выпада моба (через пул)
        if let (Some(wt), Some(wd)) = (mob.windup_timer, mob.windup_duration) {
            if wt > 0.0 && wd > 0.0 {
                let prog = (1.0 - wt / wd).clamp(0.0, 1.0) as f32;
                let mat = cache.get_unlit_mat(materials, Color::srgb_u8(0xEF, 0x44, 0x44), 0.75);
                emit_char_fx(
                    &mut commands,
                    &mut fx_pool,
                    &mut fx_q,
                    cache.mesh_ring_unit.clone(),
                    mat,
                    Transform::from_translation(sim_to_world_xz(mob.x, mob.y, 0.05))
                        .with_scale(Vec3::splat((26.0 + prog * 8.0) * SIM_TO_WORLD * mob_scale)),
                );
                if let (Some(tx), Some(ty)) = (mob.target_x, mob.target_y) {
                    let d = (tx - mob.x).hypot(ty - mob.y);
                    if d > 8.0 {
                        let a = sim_to_world_xz(mob.x, mob.y, 0.1);
                        let dash_len = d.clamp(70.0, 185.0);
                        let ux = (tx - mob.x) / d;
                        let uz = (ty - mob.y) / d;
                        let b = sim_to_world_xz(mob.x + ux * dash_len, mob.y + uz * dash_len, 0.1);
                        let line_mat = cache.get_unlit_mat(materials, Color::srgb_u8(0xF9, 0x73, 0x16), 0.85);
                        emit_char_fx(
                            &mut commands,
                            &mut fx_pool,
                            &mut fx_q,
                            cache.mesh_unit_box.clone(),
                            line_mat,
                            Transform::from_translation((a + b) * 0.5)
                                .looking_at(b, Vec3::Y)
                                .with_scale(Vec3::new(0.22 * mob_scale, 0.08, a.distance(b).max(0.2))),
                        );
                    }
                }
            }
        }

        // Тень + 3D-модель моба (через GLB или пул процедурного меша)
        emit_char_fx(
            &mut commands,
            &mut fx_pool,
            &mut fx_q,
            cache.mesh_shadow_disc.clone(),
            cache.mat_shadow.clone(),
            Transform::from_translation(sim_to_world_xz(mob.x, mob.y, 0.02))
                .with_scale(Vec3::new(20.0 * SIM_TO_WORLD * mob_scale, 1.0, 12.0 * SIM_TO_WORLD * mob_scale)),
        );
        let mob_hit_flash = mob.hit_flash > 0.0;
        let mob_tf = Transform::from_translation(sim_to_world_xz(mob.x, mob.y, 0.08 + bob.max(0.0)))
            .with_rotation(Quat::from_rotation_y(mob_yaw))
            .with_scale(Vec3::splat(if mob_hit_flash { mob_scale * 1.07 } else { mob_scale }));
        if let Some(server) = asset_server.as_deref() {
            let mut found = false;
            for (ent, marker, mut mtf, mut mvis) in &mut mob_glb_q {
                if marker.mob_idx == mob_idx {
                    if marker.kind == mob.kind {
                        found = true;
                        if *mtf != mob_tf {
                            *mtf = mob_tf;
                        }
                        if *mvis != Visibility::Inherited {
                            *mvis = Visibility::Inherited;
                        }
                    } else {
                        commands.entity(ent).despawn();
                    }
                    break;
                }
            }
            if !found {
                let path = mob_model_asset_path(mob.kind);
                commands.spawn((
                    MobGlbMarker { mob_idx, kind: mob.kind },
                    WorldAssetRoot(server.load(GltfAssetLabel::Scene(0).from_asset(path))),
                    mob_tf,
                    Visibility::Inherited,
                ));
            }
            if mob_hit_flash {
                let flash_mat = cache.get_unlit_mat(materials, THEME.characters.mob_hit_flash, 0.72);
                emit_char_fx(
                    &mut commands,
                    &mut fx_pool,
                    &mut fx_q,
                    cache.mesh_ring_unit.clone(),
                    flash_mat,
                    Transform::from_translation(sim_to_world_xz(mob.x, mob.y, 0.12))
                        .with_scale(Vec3::splat(25.0 * SIM_TO_WORLD * mob_scale)),
                );
            }
        } else {
            emit_char_fx(
                &mut commands,
                &mut fx_pool,
                &mut fx_q,
                mh,
                cache.mat_vtx_opaque.clone(),
                mob_tf,
            );
        }

        // Крупный billboard HP-бар моба и читаемый счётчик
        let hp_fill = if mob.hp <= mob.max_hp * 0.35 {
            Color::srgb_u8(0xF9, 0x73, 0x16)
        } else {
            THEME.characters.mob_hp_fill
        };
        let bar_y = 2.48 * (1.0 + (mob_scale - 1.0) * 0.65);
        let bar_pos = sim_to_world_xz(mob.x, mob.y, bar_y);
        let mob_bar_w = (THEME.scales.hp_bar_width / SIM_TO_WORLD) * (1.0 + (mob_scale - 1.0) * 0.45);
        let mob_bar_h = (THEME.scales.hp_bar_height * 1.45).max(0.32);
        emit_world_hp_bar(
            &mut commands,
            &mut hp_pool,
            &mut hp_root_q,
            &mut hp_part_q,
            cache,
            materials,
            bar_pos,
            mob_bar_w,
            mob_bar_h,
            0.05,
            mob.hp,
            mob.max_hp,
            hp_fill,
            Color::srgb_u8(0x14, 0x0B, 0x06),
        );
        labels.items.push((
            sim_to_world_xz(mob.x, mob.y, bar_y + 0.50),
            format_hp_readout(mob.hp, mob.max_hp),
            Color::srgb_u8(0xFE, 0xF0, 0x8A),
            12.5,
        ));

        let lvl = mob.level.unwrap_or(1);
        let loc_name = mob_name(cat, mob.kind, lang);
        let title = if lvl > 1 {
            format!("{loc_name} (Lv.{lvl})")
        } else {
            loc_name.to_string()
        };
        labels.items.push((
            sim_to_world_xz(mob.x, mob.y, bar_y + 1.12),
            title,
            Color::srgb_u8(0xFF, 0xF8, 0xE7),
            13.0,
        ));
        hotspots.frame_hotspots.push(EntityInfoHotspot {
            x: mob.x,
            y: mob.y - 36.0 * (mob_scale as f64),
            r: 12.0 * (mob_scale as f64),
            kind_label: format!("{:?}", mob.kind),
            is_boss: false,
            level: lvl,
        });
    }

    if asset_server.is_some() {
        for (_, marker, _, mut mvis) in &mut mob_glb_q {
            let is_vis = ctrl.mobs.get(marker.mob_idx).is_some_and(|m| {
                m.kind == marker.kind
                    && m.hp > 0.0
                    && m.x >= view_min_x
                    && m.x <= view_max_x
                    && m.y >= view_min_y
                    && m.y <= view_max_y
            });
            let target = if is_vis {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            };
            if *mvis != target {
                *mvis = target;
            }
        }
    }

    // 2) Боссы
    for boss in &ctrl.bosses {
        if !boss.active
            || boss.hp <= 0.0
            || boss.x < view_min_x
            || boss.x > view_max_x
            || boss.y < view_min_y
            || boss.y > view_max_y
        {
            continue;
        }
        let Some(def) = cat.boss_by_id.get(&boss.kind) else {
            continue;
        };
        let bob = (boss.bob_phase.sin() * 3.8) as f32 * SIM_TO_WORLD;
        let ring_col = if boss.ai_state.is_some_and(|st| format!("{st:?}") == "Telegraph") {
            Color::srgb_u8(0xEF, 0x44, 0x44)
        } else if boss.phase == 2 {
            THEME.characters.boss_phase2_ring
        } else {
            parse_theme_color_or(&def.accent_color, THEME.ui.gold)
        };
        let ring_mat = cache.get_unlit_mat(materials, ring_col, 0.9);
        emit_char_fx(
            &mut commands,
            &mut fx_pool,
            &mut fx_q,
            cache.mesh_ring_unit.clone(),
            ring_mat,
            Transform::from_translation(sim_to_world_xz(boss.x, boss.y, 0.06))
                .with_scale(Vec3::splat(60.0 * SIM_TO_WORLD)),
        );
        let lair_mat = cache.get_unlit_mat(materials, THEME.characters.boss_lair_bg, 0.45);
        emit_char_fx(
            &mut commands,
            &mut fx_pool,
            &mut fx_q,
            cache.mesh_shadow_disc.clone(),
            lair_mat,
            Transform::from_translation(sim_to_world_xz(boss.x, boss.y, 0.03))
                .with_scale(Vec3::splat(56.0 * SIM_TO_WORLD)),
        );

        let boss_target_yaw = if let Some(&(px, py, _)) = rot_cache.boss_yaws.get(&boss.kind) {
            let (dx, dy) = (boss.x - px, boss.y - py);
            let d = dx.hypot(dy);
            if d > 0.25 && d < 160.0 {
                (dx as f32).atan2(dy as f32)
            } else {
                ((w.player_x - boss.x) as f32).atan2((w.player_y - boss.y) as f32)
            }
        } else {
            ((w.player_x - boss.x) as f32).atan2((w.player_y - boss.y) as f32)
        };
        let boss_yaw = {
            let entry = rot_cache.boss_yaws.entry(boss.kind).or_insert((boss.x, boss.y, boss_target_yaw));
            entry.0 = boss.x;
            entry.1 = boss.y;
            entry.2 = lerp_angle_yaw(entry.2, boss_target_yaw, turn_alpha);
            entry.2
        };
        let hit_flash = boss.hit_flash > 0.0;
        let boss_tf = Transform::from_translation(sim_to_world_xz(boss.x, boss.y, 0.08 + bob.max(0.0)))
            .with_rotation(Quat::from_rotation_y(boss_yaw))
            .with_scale(if hit_flash { Vec3::splat(1.05) } else { Vec3::ONE });

        if let Some(server) = asset_server.as_deref() {
            let mut found = false;
            for (marker, mut btf, mut bvis) in &mut boss_glb_q {
                if marker.kind == boss.kind {
                    found = true;
                    if *btf != boss_tf {
                        *btf = boss_tf;
                    }
                    if *bvis != Visibility::Inherited {
                        *bvis = Visibility::Inherited;
                    }
                    break;
                }
            }
            if !found {
                let path = boss_model_asset_path(boss.kind);
                commands.spawn((
                    BossGlbMarker { kind: boss.kind },
                    WorldAssetRoot(server.load(GltfAssetLabel::Scene(0).from_asset(path))),
                    boss_tf,
                    Visibility::Inherited,
                ));
            }
            if hit_flash {
                let flash_mat = cache.get_unlit_mat(materials, THEME.characters.boss_hit_flash, 0.78);
                emit_char_fx(
                    &mut commands,
                    &mut fx_pool,
                    &mut fx_q,
                    cache.mesh_ring_unit.clone(),
                    flash_mat,
                    Transform::from_translation(sim_to_world_xz(boss.x, boss.y, 0.14))
                        .with_scale(Vec3::splat(64.0 * SIM_TO_WORLD)),
                );
            }
        } else {
            let b_mesh = cache
                .boss_cache
                .entry((boss.kind, boss.phase, hit_flash))
                .or_insert_with(|| meshes.add(build_boss_mesh(cat, boss.kind, boss.phase, hit_flash)))
                .clone();
            emit_char_fx(
                &mut commands,
                &mut fx_pool,
                &mut fx_q,
                b_mesh,
                cache.mat_vtx_opaque.clone(),
                boss_tf,
            );
        }

        let boss_hp_col = if boss.phase == 2 {
            Color::srgb_u8(0xF4, 0x3F, 0x5E)
        } else {
            Color::srgb_u8(0xEF, 0x44, 0x44)
        };
        let boss_border_col = if boss.phase == 2 {
            Color::srgb_u8(0xF5, 0x9E, 0x0B)
        } else {
            Color::srgb_u8(0x14, 0x0B, 0x06)
        };
        emit_world_hp_bar(
            &mut commands,
            &mut hp_pool,
            &mut hp_root_q,
            &mut hp_part_q,
            cache,
            materials,
            sim_to_world_xz(boss.x, boss.y, 4.55),
            114.0,
            0.48,
            0.06,
            boss.hp,
            boss.max_hp,
            boss_hp_col,
            boss_border_col,
        );
        labels.items.push((
            sim_to_world_xz(boss.x, boss.y, 5.18),
            format!("{} HP", format_hp_readout(boss.hp, boss.max_hp)),
            Color::srgb_u8(0xFF, 0xFB, 0xEB),
            13.8,
        ));

        let loc_boss = boss_name(cat, boss.kind, lang);
        let label = format!(
            "{} (Lv.{}{})",
            loc_boss,
            boss.level,
            if boss.phase == 2 { " P2" } else { "" }
        );
        let label_col = if boss.phase == 2 {
            Color::srgb_u8(0xFC, 0xA5, 0xA5)
        } else {
            parse_theme_color_or(&def.accent_color, THEME.ui.gold)
        };
        labels.items.push((sim_to_world_xz(boss.x, boss.y, 5.88), label, label_col, 14.2));
        hotspots.frame_hotspots.push(EntityInfoHotspot {
            x: boss.x,
            y: boss.y - 70.0,
            r: 14.0,
            kind_label: format!("{:?}", boss.kind),
            is_boss: true,
            level: boss.level,
        });
    }

    if asset_server.is_some() {
        for (marker, _, mut bvis) in &mut boss_glb_q {
            let is_vis = ctrl.bosses.iter().any(|b| {
                b.kind == marker.kind
                    && b.active
                    && b.hp > 0.0
                    && b.x >= view_min_x
                    && b.x <= view_max_x
                    && b.y >= view_min_y
                    && b.y <= view_max_y
            });
            let target = if is_vis {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            };
            if *bvis != target {
                *bvis = target;
            }
        }
    }

    // 3) Robo Challenge мобы
    let events_ctrl = sim.engine.world_events();
    for (r_idx, rmob) in events_ctrl.robo_mobs.iter().enumerate() {
        if rmob.hp <= 0.0
            || rmob.x < view_min_x
            || rmob.x > view_max_x
            || rmob.y < view_min_y
            || rmob.y > view_max_y
        {
            continue;
        }
        let is_mega = rmob.kind == RoboMobKind::MegaMechsquito;
        let is_gear = matches!(rmob.kind, RoboMobKind::Cogmower | RoboMobKind::GoldenCogmower);
        let bob = if is_gear {
            (rmob.bob_phase.sin() * 1.5) as f32 * SIM_TO_WORLD
        } else {
            ((rmob.bob_phase * 1.3).sin() * 4.5 + 8.0) as f32 * SIM_TO_WORLD
        };
        let rot = if is_gear {
            Quat::from_rotation_y(-(w.elapsed_sec as f32) * if rmob.kind == RoboMobKind::GoldenCogmower { 3.4 } else { 2.3 })
        } else {
            let target_yaw = if let Some(&(px, py, _)) = rot_cache.robo_yaws.get(&r_idx) {
                let (dx, dy) = (rmob.x - px, rmob.y - py);
                let d = dx.hypot(dy);
                if d > 0.25 && d < 120.0 {
                    (dx as f32).atan2(dy as f32)
                } else {
                    ((w.player_x - rmob.x) as f32).atan2((w.player_y - rmob.y) as f32)
                }
            } else {
                ((w.player_x - rmob.x) as f32).atan2((w.player_y - rmob.y) as f32)
            };
            let entry = rot_cache.robo_yaws.entry(r_idx).or_insert((rmob.x, rmob.y, target_yaw));
            entry.0 = rmob.x;
            entry.1 = rmob.y;
            entry.2 = lerp_angle_yaw(entry.2, target_yaw, turn_alpha);
            Quat::from_rotation_y(entry.2)
        };
        let hit_flash = rmob.hit_flash > 0.0;
        let rm_tf = Transform::from_translation(sim_to_world_xz(rmob.x, rmob.y, bob.max(0.05)))
            .with_rotation(rot)
            .with_scale(Vec3::splat(if hit_flash { 1.07 } else { 1.0 }));
        if let Some(server) = asset_server.as_deref() {
            let mut found = false;
            for (ent, marker, mut rtf, mut rvis) in &mut robo_glb_q {
                if marker.idx == r_idx {
                    if marker.kind == rmob.kind {
                        found = true;
                        if *rtf != rm_tf {
                            *rtf = rm_tf;
                        }
                        if *rvis != Visibility::Inherited {
                            *rvis = Visibility::Inherited;
                        }
                    } else {
                        commands.entity(ent).despawn();
                    }
                    break;
                }
            }
            if !found {
                let path = robo_mob_model_asset_path(rmob.kind);
                commands.spawn((
                    RoboMobGlbMarker { idx: r_idx, kind: rmob.kind },
                    WorldAssetRoot(server.load(GltfAssetLabel::Scene(0).from_asset(path))),
                    rm_tf,
                    Visibility::Inherited,
                ));
            }
            if hit_flash {
                let flash_mat = cache.get_unlit_mat(materials, THEME.characters.mob_hit_flash, 0.72);
                emit_char_fx(
                    &mut commands,
                    &mut fx_pool,
                    &mut fx_q,
                    cache.mesh_ring_unit.clone(),
                    flash_mat,
                    Transform::from_translation(sim_to_world_xz(rmob.x, rmob.y, 0.12))
                        .with_scale(Vec3::splat(25.0 * SIM_TO_WORLD)),
                );
            }
        } else {
            let rm_mesh = cache
                .robo_mob_cache
                .entry((rmob.kind, hit_flash))
                .or_insert_with(|| meshes.add(build_robo_mob_mesh(cat, rmob.kind, hit_flash)))
                .clone();
            emit_char_fx(
                &mut commands,
                &mut fx_pool,
                &mut fx_q,
                rm_mesh,
                cache.mat_vtx_opaque.clone(),
                rm_tf,
            );
        }
        let width_px = if is_mega { 78.0 } else { 64.0 };
        emit_world_hp_bar(
            &mut commands,
            &mut hp_pool,
            &mut hp_root_q,
            &mut hp_part_q,
            cache,
            materials,
            sim_to_world_xz(rmob.x, rmob.y, 2.42),
            width_px,
            0.34,
            0.05,
            rmob.hp,
            rmob.max_hp,
            Color::srgb_u8(0x22, 0xD3, 0xEE),
            Color::srgb_u8(0x14, 0x0B, 0x06),
        );
        labels.items.push((
            sim_to_world_xz(rmob.x, rmob.y, 2.94),
            format_hp_readout(rmob.hp, rmob.max_hp),
            Color::srgb_u8(0xE0, 0xF2, 0xFE),
            12.2,
        ));
    }

    if asset_server.is_some() {
        for (_, marker, _, mut rvis) in &mut robo_glb_q {
            let is_vis = events_ctrl.robo_mobs.get(marker.idx).is_some_and(|m| {
                m.kind == marker.kind
                    && m.hp > 0.0
                    && m.x >= view_min_x
                    && m.x <= view_max_x
                    && m.y >= view_min_y
                    && m.y <= view_max_y
            });
            let target = if is_vis {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            };
            if *rvis != target {
                *rvis = target;
            }
        }
    }

    // 4) Ant Challenge мобы
    for (a_idx, amob) in events_ctrl.ant_mobs.iter().enumerate() {
        if amob.hp <= 0.0
            || amob.x < view_min_x
            || amob.x > view_max_x
            || amob.y < view_min_y
            || amob.y > view_max_y
        {
            continue;
        }
        let bob = if amob.kind == AntMobVariantKind::FlyingAnt {
            ((amob.bob_phase * 1.4).sin() * 5.2 + 8.0) as f32 * SIM_TO_WORLD
        } else {
            (amob.bob_phase.sin() * 2.0) as f32 * SIM_TO_WORLD
        };
        let target_yaw = if let Some(&(px, py, _)) = rot_cache.ant_yaws.get(&a_idx) {
            let (dx, dy) = (amob.x - px, amob.y - py);
            let d = dx.hypot(dy);
            if d > 0.25 && d < 120.0 {
                (dx as f32).atan2(dy as f32)
            } else {
                ((w.player_x - amob.x) as f32).atan2((w.player_y - amob.y) as f32)
            }
        } else {
            ((w.player_x - amob.x) as f32).atan2((w.player_y - amob.y) as f32)
        };
        let ant_yaw = {
            let entry = rot_cache.ant_yaws.entry(a_idx).or_insert((amob.x, amob.y, target_yaw));
            entry.0 = amob.x;
            entry.1 = amob.y;
            entry.2 = lerp_angle_yaw(entry.2, target_yaw, turn_alpha);
            entry.2
        };
        let hit_flash = amob.hit_flash > 0.0;
        let ant_tf = Transform::from_translation(sim_to_world_xz(amob.x, amob.y, bob.max(0.05)))
            .with_rotation(Quat::from_rotation_y(ant_yaw))
            .with_scale(Vec3::splat(if hit_flash { 1.07 } else { 1.0 }));
        if let Some(server) = asset_server.as_deref() {
            let mut found = false;
            for (ent, marker, mut atf, mut avis) in &mut ant_glb_q {
                if marker.idx == a_idx {
                    if marker.kind == amob.kind {
                        found = true;
                        if *atf != ant_tf {
                            *atf = ant_tf;
                        }
                        if *avis != Visibility::Inherited {
                            *avis = Visibility::Inherited;
                        }
                    } else {
                        commands.entity(ent).despawn();
                    }
                    break;
                }
            }
            if !found {
                let path = ant_mob_model_asset_path(amob.kind);
                commands.spawn((
                    AntMobGlbMarker { idx: a_idx, kind: amob.kind },
                    WorldAssetRoot(server.load(GltfAssetLabel::Scene(0).from_asset(path))),
                    ant_tf,
                    Visibility::Inherited,
                ));
            }
            if hit_flash {
                let flash_mat = cache.get_unlit_mat(materials, THEME.characters.mob_hit_flash, 0.72);
                emit_char_fx(
                    &mut commands,
                    &mut fx_pool,
                    &mut fx_q,
                    cache.mesh_ring_unit.clone(),
                    flash_mat,
                    Transform::from_translation(sim_to_world_xz(amob.x, amob.y, 0.12))
                        .with_scale(Vec3::splat(25.0 * SIM_TO_WORLD)),
                );
            }
        } else {
            let am_mesh = cache
                .ant_mob_cache
                .entry((amob.kind, hit_flash))
                .or_insert_with(|| meshes.add(build_ant_mob_mesh(cat, amob.kind, hit_flash)))
                .clone();
            emit_char_fx(
                &mut commands,
                &mut fx_pool,
                &mut fx_q,
                am_mesh,
                cache.mat_vtx_opaque.clone(),
                ant_tf,
            );
        }
        let width_px = if amob.kind == AntMobVariantKind::GiantAnt {
            80.0
        } else {
            62.0
        };
        emit_world_hp_bar(
            &mut commands,
            &mut hp_pool,
            &mut hp_root_q,
            &mut hp_part_q,
            cache,
            materials,
            sim_to_world_xz(amob.x, amob.y, 2.42),
            width_px,
            0.34,
            0.05,
            amob.hp,
            amob.max_hp,
            Color::srgb_u8(0xEF, 0x44, 0x44),
            Color::srgb_u8(0x14, 0x0B, 0x06),
        );
        labels.items.push((
            sim_to_world_xz(amob.x, amob.y, 2.94),
            format_hp_readout(amob.hp, amob.max_hp),
            Color::srgb_u8(0xFF, 0xF8, 0xE7),
            12.2,
        ));
    }

    if asset_server.is_some() {
        for (_, marker, _, mut avis) in &mut ant_glb_q {
            let is_vis = events_ctrl.ant_mobs.get(marker.idx).is_some_and(|m| {
                m.kind == marker.kind
                    && m.hp > 0.0
                    && m.x >= view_min_x
                    && m.x <= view_max_x
                    && m.y >= view_min_y
                    && m.y <= view_max_y
            });
            let target = if is_vis {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            };
            if *avis != target {
                *avis = target;
            }
        }
    }
}

fn sync_char_labels_ui_system(
    labels: Res<PendingCharLabels>,
    cam_q: Query<(&Camera, &GlobalTransform), With<MainWorldCameraMarker>>,
    mut ui_q: Query<(
        &CharLabelUiSlot,
        &mut Node,
        &mut Text,
        &mut TextFont,
        &mut TextColor,
        &mut TextShadow,
        &mut Visibility,
    )>,
) {
    let cam = cam_q.single().ok();
    for (slot, mut node, mut text, mut font, mut color, mut shadow, mut vis) in &mut ui_q {
        let Some((camera, cam_tf)) = cam else {
            if *vis != Visibility::Hidden {
                *vis = Visibility::Hidden;
            }
            continue;
        };
        let Some((world_pos, raw_label, col, px)) = labels.items.get(slot.0) else {
            if *vis != Visibility::Hidden {
                *vis = Visibility::Hidden;
            }
            continue;
        };
        if let Ok(vp) = camera.world_to_viewport(cam_tf, *world_pos) {
            let left = Val::Px(vp.x - 42.0);
            let top = Val::Px(vp.y - 10.0);
            if node.left != left || node.top != top {
                node.left = left;
                node.top = top;
            }
            if **text != *raw_label {
                **text = raw_label.clone();
            }
            let target_font = FontSize::Px(*px * (THEME.scales.world_label_font_mult as f32));
            if font.font_size != target_font {
                font.font_size = target_font;
            }
            // Плавное затухание подписи и её тени с расстоянием до камеры
            let dist = cam_tf.translation().distance(*world_pos) as f64;
            let fs = THEME.scales.world_label_fade_start;
            let fe = THEME.scales.world_label_fade_end.max(fs + 1.0);
            let fade = (1.0 - ((dist - fs) / (fe - fs)).clamp(0.0, 1.0)) as f32;
            let mut target_col = *col;
            if fade < 0.999 {
                let c = Srgba::from(*col);
                target_col = Color::srgba(c.red, c.green, c.blue, c.alpha * fade);
            }
            if color.0 != target_col {
                color.0 = target_col;
            }
            let base_shadow = Srgba::from(THEME.characters.bear_name_stroke);
            let target_shadow_col = Color::srgba(
                base_shadow.red,
                base_shadow.green,
                base_shadow.blue,
                base_shadow.alpha * fade,
            );
            if shadow.color != target_shadow_col {
                shadow.color = target_shadow_col;
            }
            if *vis != Visibility::Inherited {
                *vis = Visibility::Inherited;
            }
        } else if *vis != Visibility::Hidden {
            *vis = Visibility::Hidden;
        }
    }
}

/// Bevy-плагин рендера игрока, пчёл роя, стены улья, мобов, боссов и мини-ивентов (`GAME-RENDER-CHARS`).
pub struct CharactersRenderPlugin;

impl Plugin for CharactersRenderPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CharactersAssetCache>()
            .init_resource::<EntityRotationCache>()
            .init_resource::<EntityHotspotRegistry>()
            .init_resource::<PendingCharLabels>()
            .init_resource::<CharFxPool>()
            .init_resource::<HpBarPool>()
            .add_systems(Startup, setup_char_labels_ui)
            .add_systems(
                Update,
                (
                    begin_char_fx_frame_system,
                    sync_mobs_bosses_and_challenge_chars_system,
                    sync_player_render_system,
                    sync_bees_render_system,
                    sync_hive_render_system,
                    finish_char_fx_frame_system,
                )
                    .chain()
                    .in_set(GameUpdateSet::Render),
            )
            .add_systems(
                PostUpdate,
                sync_char_labels_ui_system.after(bevy::transform::TransformSystems::Propagate),
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use roymed_core::global_catalog;

    #[test]
    fn builds_meshes_for_all_tools_backpacks_bees_mobs_and_bosses() {
        let cat = global_catalog().expect("catalog");
        for tool in &cat.equipment.tools {
            let m = build_equipped_tool_mesh(cat, tool.id);
            assert!(m.count_vertices() > 80, "low-poly tool {:?}: {}", tool.id, m.count_vertices());
        }
        for bp in &cat.equipment.backpacks {
            let m = build_backpack_shell_mesh(cat, bp.id);
            assert!(m.count_vertices() > 80, "low-poly backpack {:?}: {}", bp.id, m.count_vertices());
        }
        for sp in cat.bee_species.values() {
            let m = build_bee_body_mesh(sp, false);
            assert!(m.count_vertices() > 140, "low-poly bee {:?}: {}", sp.id, m.count_vertices());
        }
        for mob_kind in cat.entities.mobs.keys() {
            let m = build_mob_mesh(*mob_kind, THEME.ui.danger);
            assert!(m.count_vertices() > 200, "low-poly mob {:?}: {}", mob_kind, m.count_vertices());
        }
        for boss in &cat.entities.bosses {
            let m = build_boss_mesh(cat, boss.kind, 2, false);
            assert!(m.count_vertices() > 200, "low-poly boss {:?}: {}", boss.kind, m.count_vertices());
        }
        for rm_kind in cat.robo.robo_mobs.keys() {
            let m = build_robo_mob_mesh(cat, *rm_kind, false);
            assert!(m.count_vertices() > 200, "low-poly robo mob {:?}: {}", rm_kind, m.count_vertices());
        }
        for am in &cat.events.ant_mob_variants {
            let m = build_ant_mob_mesh(cat, am.kind, false);
            assert!(m.count_vertices() > 200, "low-poly ant mob {:?}: {}", am.kind, m.count_vertices());
        }
    }

    #[test]
    fn builds_player_chassis_with_dual_left_and_right_guards() {
        let cat = global_catalog().expect("catalog");
        let bare = build_player_chassis_mesh(cat, None, None, None, None, None);
        let dual = build_player_chassis_mesh(
            cat,
            Some(MaskId::DemonMask),
            Some(BootsId::FlameTreads),
            Some(BeltId::FlameBelt),
            Some(GuardId::CobaltGuard),
            Some(GuardId::CrimsonGuard),
        );
        assert!(dual.count_vertices() > bare.count_vertices());
    }

    #[test]
    fn hp_bar_layout_scales_cleanly_and_formats_readout() {
        let half = compute_hp_bar_layout(114.0, 0.48, 0.30, 500.0, 1000.0);
        assert!(half.track_scale.x >= 5.0);
        assert!(half.outer_scale.x > half.track_scale.x);
        assert!(half.outer_scale.y > half.track_scale.y);
        assert!((half.pct - 0.5).abs() < 1e-4);
        assert!((half.fill_scale.x - half.track_scale.x * 0.5).abs() < 1e-3);
        assert_eq!(format_hp_readout(750.0, 1000.0), "750/1.00K");
    }

    #[test]
    fn vertical_hive_wall_mesh_extends_upward_along_y() {
        let wall = build_hive_wall_mesh(12);
        let pos_attr = wall
            .attribute(Mesh::ATTRIBUTE_POSITION)
            .expect("positions");
        let pts = pos_attr.as_float3().expect("float3");
        let mut min_y = f32::INFINITY;
        let mut max_y = f32::NEG_INFINITY;
        let mut min_z = f32::INFINITY;
        let mut max_z = f32::NEG_INFINITY;
        for p in pts {
            min_y = min_y.min(p[1]);
            max_y = max_y.max(p[1]);
            min_z = min_z.min(p[2]);
            max_z = max_z.max(p[2]);
        }
        assert!(max_y - min_y > (max_z - min_z) * 4.0);
        let hex = build_hex_cell_mesh(THEME.world.hive_empty_cell, INK_DARK, 2.0);
        assert!(hex.count_vertices() > 24);
    }

    #[test]
    fn all_tool_backpack_and_boss_glb_models_exist_on_disk() {
        let cat = global_catalog().expect("catalog");
        let assets_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
        for tool in &cat.equipment.tools {
            let p = assets_dir.join(tool_model_asset_path(tool.id));
            assert!(p.exists(), "missing tool GLB: {:?}", p);
            assert!(std::fs::metadata(&p).unwrap().len() > 256);
        }
        for bp in &cat.equipment.backpacks {
            let p = assets_dir.join(backpack_model_asset_path(bp.id));
            assert!(p.exists(), "missing backpack GLB: {:?}", p);
            assert!(std::fs::metadata(&p).unwrap().len() > 256);
        }
        for boss in &cat.entities.bosses {
            let p = assets_dir.join(boss_model_asset_path(boss.kind));
            assert!(p.exists(), "missing boss GLB: {:?}", p);
            assert!(std::fs::metadata(&p).unwrap().len() > 256);
        }
        for mob_kind in cat.entities.mobs.keys() {
            let p = assets_dir.join(mob_model_asset_path(*mob_kind));
            assert!(p.exists(), "missing mob GLB: {:?}", p);
            assert!(std::fs::metadata(&p).unwrap().len() > 256);
        }
        for rm_kind in cat.robo.robo_mobs.keys() {
            let p = assets_dir.join(robo_mob_model_asset_path(*rm_kind));
            assert!(p.exists(), "missing robo mob GLB: {:?}", p);
            assert!(std::fs::metadata(&p).unwrap().len() > 256);
        }
        for am in &cat.events.ant_mob_variants {
            let p = assets_dir.join(ant_mob_model_asset_path(am.kind));
            assert!(p.exists(), "missing ant mob GLB: {:?}", p);
            assert!(std::fs::metadata(&p).unwrap().len() > 256);
        }
        for mask in &cat.equipment.masks {
            let p = assets_dir.join(mask_model_asset_path(mask.id));
            assert!(p.exists(), "missing mask GLB: {:?}", p);
            assert!(std::fs::metadata(&p).unwrap().len() > 256);
        }
        for boots in &cat.equipment.boots {
            let p = assets_dir.join(boots_model_asset_path(boots.id));
            assert!(p.exists(), "missing boots GLB: {:?}", p);
            assert!(std::fs::metadata(&p).unwrap().len() > 256);
        }
        for belt in &cat.equipment.belts {
            let p = assets_dir.join(belt_model_asset_path(belt.id));
            assert!(p.exists(), "missing belt GLB: {:?}", p);
            assert!(std::fs::metadata(&p).unwrap().len() > 256);
        }
        for guard in &cat.equipment.guards {
            let p = assets_dir.join(guard_model_asset_path(guard.id));
            assert!(p.exists(), "missing guard GLB: {:?}", p);
            assert!(std::fs::metadata(&p).unwrap().len() > 256);
        }
    }
}

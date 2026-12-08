//! Модульный рендер цветов поля в стиле BSS: плотный ковёр кубиков без зазоров,
//! единая ровная высота `Full`, пул сущностей и широкий радиус видимости.

pub mod meshes;
#[cfg(test)]
mod tests;

use std::collections::{HashMap, HashSet};

use bevy::asset::RenderAssetUsages;
use bevy::image::{Image, ImageSampler};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use roymed_core::engine::FlowerEntity as SimFlowerEntity;
use roymed_core::logic::get_active_buff_stacks;
use roymed_core::types::{
    BuffId, FieldId, FlowerSpecialType, FlowerStyle, PollenColor,
};

use crate::app::SimEngineResource;
use crate::render::mesh_builder::ColorMeshBuilder;
use crate::theme::{GraphicsSettings, ParticleDensityTier, CHUNK_SIZE, FLOWERS_GRID, THEME};

use super::types::{
    sim_to_world_xz, BillboardSprite, FlowerPhase, FlowerRenderState, FlowerVisual, GameUpdateSet,
    SIM_TO_WORLD,
};

pub use meshes::*;

/// Детерминированное микро-смещение по Y в шахматном порядке `2x2` (в world-единицах)
/// для полного исключения Z-fighting между соседними блоками цветов при плотном примыкании.
#[inline]
pub fn compute_flower_grid_parity_y(x_sim: f64, y_sim: f64) -> f32 {
    let cell = (CHUNK_SIZE / (FLOWERS_GRID as f64)).max(1.0);
    let gx = (x_sim / cell).round() as i64;
    let gy = (y_sim / cell).round() as i64;
    let parity = (gx.rem_euclid(2) + gy.rem_euclid(2) * 2) as f32;
    parity * 0.0009
}

#[inline]
fn fnv1a_step(mut hash: u64, bytes: &[u8]) -> u64 {
    const FNV_PRIME: u64 = 0x100000001b3;
    for &b in bytes {
        hash ^= b as u64;
        hash = hash.wrapping_mul(FNV_PRIME);
    }
    hash
}

#[inline]
fn compute_phase_h_factor(phase: FlowerPhase) -> f32 {
    match phase {
        FlowerPhase::Empty => 0.14_f32,
        FlowerPhase::Sprout => 0.26,
        FlowerPhase::Bud => 0.38,
        FlowerPhase::Low => 0.48,
        FlowerPhase::Mid => 0.72,
        FlowerPhase::Full | FlowerPhase::BloomPop => 1.00,
    }
}

/// Возвращает базовый `drawSize` в пикселях TS-мира (`src/game/engine.ts` L834–839).
#[inline]
pub fn get_flower_draw_size(special_type: FlowerSpecialType) -> f64 {
    match special_type {
        FlowerSpecialType::Golden => THEME.scales.flower_draw_golden,
        FlowerSpecialType::Rich => THEME.scales.flower_draw_special,
        FlowerSpecialType::Normal => THEME.scales.flower_draw_normal,
    }
}

/// Вычисляет текущую фазу роста/сбора цветка (`src/game/render/flowers.ts` L671–687).
pub fn get_flower_phase(f: &SimFlowerEntity) -> FlowerPhase {
    if f.pollen > 0.5 && f.layers > 0 {
        if f.bloom_pop > 0.01 {
            return FlowerPhase::BloomPop;
        }
        let by_pollen = f.pollen / f.max_pollen.max(1.0);
        let by_layers = if f.max_layers > 0 {
            (f.layers as f64) / (f.max_layers as f64)
        } else {
            1.0
        };
        let ratio = by_pollen.max(by_layers);
        if ratio >= 0.67 {
            return FlowerPhase::Full;
        }
        if ratio >= 0.34 {
            return FlowerPhase::Mid;
        }
        return FlowerPhase::Low;
    }

    let regrow_progress =
        1.0 - (f.regrow_timer / f.regrow_duration.max(0.1)).clamp(0.0, 1.0);
    if regrow_progress < 0.32 {
        FlowerPhase::Empty
    } else if regrow_progress < 0.68 {
        FlowerPhase::Sprout
    } else {
        FlowerPhase::Bud
    }
}

/// Канонический ключ кеша визуала цветка (`src/game/render/flowers.ts` L689–702).
pub fn get_flower_phase_sprite_key(
    style: FlowerStyle,
    pollen_color: PollenColor,
    tier: u8,
    special_type: FlowerSpecialType,
    phase: FlowerPhase,
) -> String {
    let tier_clamped = tier.min(2);
    let effective_style = if special_type == FlowerSpecialType::Golden {
        FlowerStyle::Dandelion
    } else {
        style
    };
    let phase_s = flower_phase_key(phase);
    let style_s = flower_style_key(effective_style);
    if matches!(phase, FlowerPhase::Empty | FlowerPhase::Sprout) {
        return format!("{phase_s}_{style_s}_k{tier_clamped}");
    }
    let effective_color = if special_type == FlowerSpecialType::Golden {
        PollenColor::White
    } else {
        pollen_color
    };
    let special_s = flower_special_key(special_type);
    let color_s = pollen_color_key(effective_color);
    format!("{phase_s}_{special_s}_{style_s}_{color_s}_k{tier_clamped}")
}

/// Вычисляет итоговый масштаб цветка (`src/game/render/flowers.ts` L823–866).
pub fn compute_flower_scale(
    f: &SimFlowerEntity,
    phase: FlowerPhase,
    is_tool_target: bool,
) -> f64 {
    let active = is_flower_active_phase(phase);
    let mut scale = if phase == FlowerPhase::BloomPop {
        1.06 + (f.bloom_pop.min(1.0) * std::f64::consts::PI).sin() * 0.26
    } else if active {
        let ratio = (f.pollen / f.max_pollen.max(1.0)).clamp(0.20, 1.0);
        let layer_ratio = if f.max_layers > 0 {
            ((f.layers as f64) / (f.max_layers as f64)).max(0.24)
        } else {
            1.0
        };
        let fullness = ratio.max(layer_ratio);
        let layer_bonus = ((f.layers.saturating_sub(1)).min(6) as f64) * 0.055;
        match phase {
            FlowerPhase::Low => 0.70 + 0.10 * fullness + layer_bonus * 0.25,
            FlowerPhase::Mid => 0.84 + 0.10 * fullness + layer_bonus * 0.6,
            _ => 0.94 + 0.10 * fullness + layer_bonus,
        }
    } else if phase == FlowerPhase::Empty {
        0.58
    } else if phase == FlowerPhase::Sprout {
        0.74
    } else {
        0.86
    };

    if is_tool_target {
        scale *= 1.045;
    }
    if f.special_type == FlowerSpecialType::Golden {
        scale *= THEME.scales.flower_golden_scale_bonus;
    }

    let bounce = if f.bounce > 0.01 { f.bounce } else { 0.0 };
    scale *= 1.0 + bounce * 0.16;
    scale
}

/// В эталоне BSS все несобранные (`Full`) цветы лежат ровным плоским ковром одинаковой высоты,
/// а истощаемые (`Mid`/`Low`) заметно опускаются.
#[inline]
pub fn compute_flower_step_y_scale(f: &SimFlowerEntity, phase: FlowerPhase) -> f32 {
    let bounce_add = if f.bounce > 0.01 {
        (f.bounce as f32) * 0.06
    } else {
        0.0
    };
    match phase {
        FlowerPhase::Full | FlowerPhase::BloomPop => 1.0 + bounce_add,
        FlowerPhase::Mid => {
            let ratio = (f.pollen / f.max_pollen.max(1.0)).clamp(0.15, 1.0) as f32;
            0.84 + 0.14 * ratio + bounce_add
        }
        FlowerPhase::Low => {
            let ratio = (f.pollen / f.max_pollen.max(1.0)).clamp(0.15, 1.0) as f32;
            0.74 + 0.16 * ratio + bounce_add
        }
        _ => 1.0 + bounce_add,
    }
}

#[inline]
pub fn compute_flower_sway_angle(id: u64, elapsed_sec: f64, active: bool) -> f64 {
    (elapsed_sec * 2.1 + (id as f64) * 0.67).sin()
        * if active {
            THEME.scales.flower_sway_active
        } else {
            THEME.scales.flower_sway_idle
        }
}

#[inline]
pub fn compute_flower_hop_px(bounce: f64) -> f64 {
    if bounce > 0.01 {
        bounce * 4.0
    } else {
        0.0
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
struct FlowerBaseSpecKey {
    style: FlowerStyle,
    pollen_color: PollenColor,
    tier: u8,
    special_type: FlowerSpecialType,
    phase: FlowerPhase,
}

impl FlowerBaseSpecKey {
    #[inline]
    fn from_flower(
        style: FlowerStyle,
        pollen_color: PollenColor,
        tier: u8,
        special_type: FlowerSpecialType,
        phase: FlowerPhase,
    ) -> Self {
        let tier = tier.min(2);
        let effective_style = if special_type == FlowerSpecialType::Golden {
            FlowerStyle::Dandelion
        } else {
            style
        };
        let (effective_special, effective_color) =
            if matches!(phase, FlowerPhase::Empty | FlowerPhase::Sprout) {
                (FlowerSpecialType::Normal, PollenColor::White)
            } else if special_type == FlowerSpecialType::Golden {
                (special_type, PollenColor::White)
            } else {
                (special_type, pollen_color)
            };
        Self {
            style: effective_style,
            pollen_color: effective_color,
            tier,
            special_type: effective_special,
            phase,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
struct FlowerMeshSpecKey {
    base: FlowerBaseSpecKey,
    lush: u32,
}

/// Кеш общих 3D-мешей и процедурных 128x128 top-down текстур цветов (`FlowerAssetCache`).
#[derive(Resource, Default)]
pub struct FlowerAssetCache {
    initialized_shared: bool,
    meshes_by_key: HashMap<FlowerMeshSpecKey, Handle<Mesh>>,
    mats_by_tex_key: HashMap<FlowerBaseSpecKey, Handle<StandardMaterial>>,
    mesh_ring_unit: Handle<Mesh>,
    mat_sprinkler_ring: Handle<StandardMaterial>,
    mat_boost_ring: Handle<StandardMaterial>,
    mat_halo_white: Handle<StandardMaterial>,
    mat_halo_blue: Handle<StandardMaterial>,
    mat_halo_red: Handle<StandardMaterial>,
    mesh_sparkle: Handle<Mesh>,
    mat_sparkle_golden: Handle<StandardMaterial>,
    mat_sparkle_rich: Handle<StandardMaterial>,
    mat_sparkle_boost: Handle<StandardMaterial>,
    mesh_droplet: Handle<Mesh>,
    mat_droplet_1: Handle<StandardMaterial>,
    mat_droplet_2: Handle<StandardMaterial>,
    mesh_pip: Handle<Mesh>,
    mat_pip_white: Handle<StandardMaterial>,
    mat_pip_blue: Handle<StandardMaterial>,
    mat_pip_red: Handle<StandardMaterial>,
    mat_pip_golden: Handle<StandardMaterial>,
}

impl FlowerAssetCache {
    fn ensure_shared(
        &mut self,
        meshes: &mut Assets<Mesh>,
        materials: &mut Assets<StandardMaterial>,
    ) {
        if self.initialized_shared {
            return;
        }
        self.initialized_shared = true;

        self.mesh_ring_unit = meshes.add(build_ground_ring_mesh(
            15.0 * SIM_TO_WORLD,
            15.0 * SIM_TO_WORLD,
            17.2 * SIM_TO_WORLD,
            17.2 * SIM_TO_WORLD,
            0.015,
            16,
            Color::WHITE,
        ));
        self.mat_sprinkler_ring = materials.add(StandardMaterial {
            base_color: Color::srgba(56.0 / 255.0, 189.0 / 255.0, 248.0 / 255.0, 0.56),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        });
        self.mat_boost_ring = materials.add(StandardMaterial {
            base_color: Color::srgba(74.0 / 255.0, 222.0 / 255.0, 128.0 / 255.0, 0.68),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        });
        self.mat_halo_white = materials.add(StandardMaterial {
            base_color: Color::srgba(250.0 / 255.0, 204.0 / 255.0, 21.0 / 255.0, 0.42),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        });
        self.mat_halo_blue = materials.add(StandardMaterial {
            base_color: Color::srgba(59.0 / 255.0, 130.0 / 255.0, 246.0 / 255.0, 0.42),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        });
        self.mat_halo_red = materials.add(StandardMaterial {
            base_color: Color::srgba(239.0 / 255.0, 68.0 / 255.0, 68.0 / 255.0, 0.42),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        });

        self.mesh_sparkle = meshes.add(build_star_sparkle_billboard_mesh());
        self.mat_sparkle_golden = materials.add(StandardMaterial {
            base_color: THEME.flowers.sparkles.golden,
            emissive: LinearRgba::from(THEME.flowers.sparkles.golden) * 1.4,
            unlit: true,
            ..default()
        });
        self.mat_sparkle_rich = materials.add(StandardMaterial {
            base_color: THEME.flowers.sparkles.rich,
            emissive: LinearRgba::from(THEME.flowers.sparkles.rich) * 1.3,
            unlit: true,
            ..default()
        });
        self.mat_sparkle_boost = materials.add(StandardMaterial {
            base_color: Color::srgb_u8(0x86, 0xEF, 0xAC),
            emissive: LinearRgba::rgb(0.4, 0.95, 0.6) * 1.3,
            unlit: true,
            ..default()
        });

        self.mesh_droplet = meshes.add(Sphere::new(0.08));
        self.mat_droplet_1 = materials.add(StandardMaterial {
            base_color: Color::srgb_u8(0xBA, 0xE6, 0xFD),
            unlit: true,
            ..default()
        });
        self.mat_droplet_2 = materials.add(StandardMaterial {
            base_color: Color::srgb_u8(0xE0, 0xF2, 0xFE),
            unlit: true,
            ..default()
        });

        self.mesh_pip = meshes.add(Sphere::new(0.10));
        self.mat_pip_white = materials.add(StandardMaterial {
            base_color: Color::srgb_u8(0xFE, 0xF0, 0x8A),
            emissive: LinearRgba::rgb(0.85, 0.78, 0.35),
            perceptual_roughness: 0.35,
            ..default()
        });
        self.mat_pip_blue = materials.add(StandardMaterial {
            base_color: Color::srgb_u8(0x60, 0xA5, 0xFA),
            emissive: LinearRgba::rgb(0.25, 0.55, 0.95),
            perceptual_roughness: 0.35,
            ..default()
        });
        self.mat_pip_red = materials.add(StandardMaterial {
            base_color: Color::srgb_u8(0xF8, 0x71, 0x71),
            emissive: LinearRgba::rgb(0.92, 0.30, 0.35),
            perceptual_roughness: 0.35,
            ..default()
        });
        self.mat_pip_golden = materials.add(StandardMaterial {
            base_color: Color::srgb_u8(0xFA, 0xCC, 0x15),
            emissive: LinearRgba::rgb(0.95, 0.75, 0.15),
            perceptual_roughness: 0.25,
            ..default()
        });
    }

    fn get_or_create_flower_material(
        &mut self,
        materials: &mut Assets<StandardMaterial>,
        images: &mut Assets<Image>,
        base_key: FlowerBaseSpecKey,
    ) -> Handle<StandardMaterial> {
        if let Some(existing) = self.mats_by_tex_key.get(&base_key) {
            return existing.clone();
        }
        let rgba = generate_flower_top_texture_bytes(
            base_key.style,
            base_key.pollen_color,
            base_key.tier,
            base_key.special_type,
            base_key.phase,
        );
        let mut img = Image::new(
            Extent3d {
                width: 128,
                height: 128,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            rgba,
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::default(),
        );
        img.sampler = ImageSampler::linear();
        let tex_handle = images.add(img);
        let mat = materials.add(StandardMaterial {
            base_color: if base_key.phase == FlowerPhase::Low {
                Color::srgba(0.94, 0.94, 0.96, 0.88)
            } else {
                Color::WHITE
            },
            base_color_texture: Some(tex_handle),
            emissive: if base_key.special_type == FlowerSpecialType::Golden
                && is_flower_active_phase(base_key.phase)
            {
                LinearRgba::from(Color::srgb_u8(0xFF, 0xC8, 0x3A))
                    * THEME.scales.flower_golden_emissive
            } else {
                LinearRgba::BLACK
            },
            alpha_mode: if base_key.phase == FlowerPhase::Low {
                AlphaMode::Blend
            } else {
                AlphaMode::Opaque
            },
            perceptual_roughness: 0.84,
            ..default()
        });
        self.mats_by_tex_key.insert(base_key, mat.clone());
        mat
    }

    fn get_or_create_flower_visual_assets(
        &mut self,
        meshes: &mut Assets<Mesh>,
        materials: &mut Assets<StandardMaterial>,
        images: &mut Assets<Image>,
        f: &SimFlowerEntity,
        phase: FlowerPhase,
    ) -> (FlowerMeshSpecKey, Handle<Mesh>, Handle<StandardMaterial>) {
        let base_key = FlowerBaseSpecKey::from_flower(
            f.style,
            f.pollen_color,
            f.tier,
            f.special_type,
            phase,
        );
        let lush = f.max_layers.clamp(1, 7);
        let mesh_key = FlowerMeshSpecKey {
            base: base_key,
            lush,
        };

        let mesh_handle = if let Some(existing) = self.meshes_by_key.get(&mesh_key) {
            existing.clone()
        } else {
            let handle = meshes.add(build_flower_mesh_for_spec_layered(
                f.style,
                f.pollen_color,
                f.tier,
                f.special_type,
                phase,
                lush,
            ));
            self.meshes_by_key.insert(mesh_key, handle.clone());
            handle
        };

        let mat_handle = self.get_or_create_flower_material(materials, images, base_key);

        (mesh_key, mesh_handle, mat_handle)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct FlowerBatchKey {
    cx: i32,
    cy: i32,
    base_key: FlowerBaseSpecKey,
}

struct BatchChunkEntry {
    entity: Entity,
    mesh_handle: Handle<Mesh>,
    hash: u64,
    last_gen: u64,
}

struct StaticBatchItem {
    id: u64,
    x: f64,
    y: f64,
    special_type: FlowerSpecialType,
    phase: FlowerPhase,
    max_layers: u32,
    y_scale: f32,
    y_scale_q: i32,
}

#[derive(Default)]
struct PendingChunkBatch {
    items: Vec<StaticBatchItem>,
}

#[derive(Resource, Default)]
pub struct FlowerEntityIndex {
    batches_by_key: HashMap<FlowerBatchKey, BatchChunkEntry>,
    dyn_by_key: HashMap<u64, (Entity, u64)>,
    fx_by_key: HashMap<u64, (Entity, u64)>,
    frame_gen: u64,
    vis_sprinklers_buf: Vec<(FieldId, f64, f64, f64)>,
    boosted_fields_buf: HashSet<FieldId>,
    pending_batches: HashMap<FlowerBatchKey, PendingChunkBatch>,
    stale_batch_keys_buf: Vec<FlowerBatchKey>,
    stale_dyn_keys_buf: Vec<u64>,
    stale_fx_keys_buf: Vec<u64>,
}

#[derive(Component)]
pub struct FlowerBatchMarker;

#[derive(Component)]
pub struct FlowerFxRootMarker;

#[derive(Component)]
pub struct FlowerPartNode;

#[derive(Component)]
pub struct FlowerFxPartNode;

#[derive(Component)]
pub struct FlowerRenderParts {
    body: Entity,
}

#[derive(Component)]
pub struct FlowerFxParts {
    sprinkler_ring: Entity,
    boost_ring: Entity,
    halo_ring: Entity,
    sparkles: [Entity; 3],
    drops: [Entity; 2],
    boost_sparkle: Entity,
    pips: [Entity; 7],
}

#[derive(Component)]
pub struct FlowerSyncCache {
    initialized: bool,
    last_xz_scale: f32,
    last_y_scale: f32,
    last_hop_y: f32,
    last_vis_mask: u16,
    last_pip_count: u8,
}

impl Default for FlowerSyncCache {
    fn default() -> Self {
        Self {
            initialized: false,
            last_xz_scale: -1.0,
            last_y_scale: -1.0,
            last_hop_y: -1.0,
            last_vis_mask: 0,
            last_pip_count: 0,
        }
    }
}

#[derive(Component, Clone, Copy, PartialEq, Eq)]
struct FlowerCachedKey(FlowerMeshSpecKey);

const MASK_SPRINKLER: u16 = 1 << 1;
const MASK_BOOST: u16 = 1 << 2;
const MASK_HALO: u16 = 1 << 3;
const MASK_SPARKLES: u16 = 1 << 4;
const MASK_DROP0: u16 = 1 << 5;
const MASK_DROP1: u16 = 1 << 6;
const MASK_BOOST_SPARKLE: u16 = 1 << 7;

pub fn sync_flowers_state_system(
    sim: Res<SimEngineResource>,
    mut flower_state: ResMut<FlowerRenderState>,
    mut index: ResMut<FlowerEntityIndex>,
) {
    let w = sim.engine.world();
    let save = sim.engine.save();

    flower_state.placed_sprinklers.clear();
    flower_state
        .placed_sprinklers
        .extend(sim.engine.sprinklers().placed_sprinklers.iter().cloned());

    index.boosted_fields_buf.clear();
    if get_active_buff_stacks(Some(&w.buffs), BuffId::FieldBoost, w.elapsed_sec) > 0 {
        if let Some(fid) = save.field_booster_field_id {
            index.boosted_fields_buf.insert(fid);
        }
        if let Some(extra) = save.field_booster_extra_field_id {
            index.boosted_fields_buf.insert(extra);
        }
    }
    flower_state.boosted_field_ids.clear();
    flower_state
        .boosted_field_ids
        .extend(index.boosted_fields_buf.iter().copied());
    flower_state.tool_highlight = None;
}

fn spawn_dynamic_flower_entity(
    commands: &mut Commands,
    f: &SimFlowerEntity,
    phase: FlowerPhase,
    sprite_key: FlowerMeshSpecKey,
    body_mesh: Handle<Mesh>,
    body_mat: Handle<StandardMaterial>,
) -> Entity {
    let mut body = Entity::PLACEHOLDER;
    let parity_y = compute_flower_grid_parity_y(f.x, f.y);
    commands
        .spawn((
            FlowerVisual {
                key: f.key.clone(),
                id: f.id,
                field_id: f.field_id,
                style: f.style,
                tier: f.tier,
                pollen_color: f.pollen_color,
                special_type: f.special_type,
                phase,
                draw_size: get_flower_draw_size(f.special_type),
                bounce: f.bounce,
                bloom_pop: f.bloom_pop,
            },
            Transform::from_translation(sim_to_world_xz(f.x, f.y, parity_y)),
            Visibility::Inherited,
        ))
        .with_children(|parent| {
            body = parent
                .spawn((
                    FlowerPartNode,
                    Mesh3d(body_mesh),
                    MeshMaterial3d(body_mat),
                    Transform::default(),
                    Visibility::Inherited,
                ))
                .id();
        })
        .insert(FlowerCachedKey(sprite_key))
        .insert(FlowerSyncCache::default())
        .insert(FlowerRenderParts { body })
        .id()
}

fn spawn_flower_fx_entity(
    commands: &mut Commands,
    assets: &FlowerAssetCache,
    f: &SimFlowerEntity,
) -> Entity {
    let mut sprinkler_ring = Entity::PLACEHOLDER;
    let mut boost_ring = Entity::PLACEHOLDER;
    let mut halo_ring = Entity::PLACEHOLDER;
    let mut sparkles = [Entity::PLACEHOLDER; 3];
    let mut drops = [Entity::PLACEHOLDER; 2];
    let mut boost_sparkle = Entity::PLACEHOLDER;
    let mut pips = [Entity::PLACEHOLDER; 7];

    let parity_y = compute_flower_grid_parity_y(f.x, f.y);
    commands
        .spawn((
            FlowerFxRootMarker,
            Transform::from_translation(sim_to_world_xz(f.x, f.y, parity_y)),
            Visibility::Inherited,
        ))
        .with_children(|parent| {
            sprinkler_ring = parent
                .spawn((
                    FlowerFxPartNode,
                    Mesh3d(assets.mesh_ring_unit.clone()),
                    MeshMaterial3d(assets.mat_sprinkler_ring.clone()),
                    Transform::from_xyz(0.0, 0.016, 0.0),
                    Visibility::Hidden,
                ))
                .id();

            boost_ring = parent
                .spawn((
                    FlowerFxPartNode,
                    Mesh3d(assets.mesh_ring_unit.clone()),
                    MeshMaterial3d(assets.mat_boost_ring.clone()),
                    Transform::from_xyz(0.0, 0.020, 0.0),
                    Visibility::Hidden,
                ))
                .id();

            let halo_mat = match f.pollen_color {
                PollenColor::Blue => assets.mat_halo_blue.clone(),
                PollenColor::Red => assets.mat_halo_red.clone(),
                PollenColor::White => assets.mat_halo_white.clone(),
            };
            halo_ring = parent
                .spawn((
                    FlowerFxPartNode,
                    Mesh3d(assets.mesh_ring_unit.clone()),
                    MeshMaterial3d(halo_mat),
                    Transform::from_xyz(0.0, 0.024, 0.0),
                    Visibility::Hidden,
                ))
                .id();

            let sparkle_mat = match f.special_type {
                FlowerSpecialType::Golden => assets.mat_sparkle_golden.clone(),
                FlowerSpecialType::Rich | FlowerSpecialType::Normal => {
                    assets.mat_sparkle_rich.clone()
                }
            };
            for slot in &mut sparkles {
                *slot = parent
                    .spawn((
                        FlowerFxPartNode,
                        BillboardSprite,
                        Mesh3d(assets.mesh_sparkle.clone()),
                        MeshMaterial3d(sparkle_mat.clone()),
                        Transform::default(),
                        Visibility::Hidden,
                    ))
                    .id();
            }

            drops[0] = parent
                .spawn((
                    FlowerFxPartNode,
                    Mesh3d(assets.mesh_droplet.clone()),
                    MeshMaterial3d(assets.mat_droplet_1.clone()),
                    Transform::default(),
                    Visibility::Hidden,
                ))
                .id();
            drops[1] = parent
                .spawn((
                    FlowerFxPartNode,
                    Mesh3d(assets.mesh_droplet.clone()),
                    MeshMaterial3d(assets.mat_droplet_2.clone()),
                    Transform::default(),
                    Visibility::Hidden,
                ))
                .id();

            boost_sparkle = parent
                .spawn((
                    FlowerFxPartNode,
                    BillboardSprite,
                    Mesh3d(assets.mesh_sparkle.clone()),
                    MeshMaterial3d(assets.mat_sparkle_boost.clone()),
                    Transform::default(),
                    Visibility::Hidden,
                ))
                .id();

            let pip_mat = if f.special_type == FlowerSpecialType::Golden {
                assets.mat_pip_golden.clone()
            } else {
                match f.pollen_color {
                    PollenColor::Blue => assets.mat_pip_blue.clone(),
                    PollenColor::Red => assets.mat_pip_red.clone(),
                    PollenColor::White => assets.mat_pip_white.clone(),
                }
            };
            for pip in &mut pips {
                *pip = parent
                    .spawn((
                        FlowerFxPartNode,
                        Mesh3d(assets.mesh_pip.clone()),
                        MeshMaterial3d(pip_mat.clone()),
                        Transform::default(),
                        Visibility::Hidden,
                    ))
                    .id();
            }
        })
        .insert(FlowerSyncCache::default())
        .insert(FlowerFxParts {
            sprinkler_ring,
            boost_ring,
            halo_ring,
            sparkles,
            drops,
            boost_sparkle,
            pips,
        })
        .id()
}

pub fn sync_flower_entities_system(
    mut commands: Commands,
    sim: Res<SimEngineResource>,
    flower_state: Res<FlowerRenderState>,
    graphics: Res<GraphicsSettings>,
    mut index: ResMut<FlowerEntityIndex>,
    mut assets: ResMut<FlowerAssetCache>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut q_batch: Query<
        (&mut Mesh3d, &mut MeshMaterial3d<StandardMaterial>, &mut Visibility),
        (
            With<FlowerBatchMarker>,
            Without<FlowerVisual>,
            Without<FlowerPartNode>,
            Without<FlowerFxRootMarker>,
            Without<FlowerFxPartNode>,
        ),
    >,
    mut q_dyn_root: Query<
        (
            &mut FlowerVisual,
            &mut Visibility,
            &mut FlowerCachedKey,
            &mut FlowerSyncCache,
            &FlowerRenderParts,
        ),
        (
            Without<FlowerBatchMarker>,
            Without<FlowerFxRootMarker>,
            Without<FlowerPartNode>,
            Without<FlowerFxPartNode>,
        ),
    >,
    mut q_dyn_part: Query<
        (&mut Transform, &mut Mesh3d, &mut MeshMaterial3d<StandardMaterial>),
        (
            With<FlowerPartNode>,
            Without<FlowerVisual>,
            Without<FlowerBatchMarker>,
            Without<FlowerFxRootMarker>,
            Without<FlowerFxPartNode>,
        ),
    >,
    mut q_fx_root: Query<
        (&mut Visibility, &mut FlowerSyncCache, &FlowerFxParts),
        (
            With<FlowerFxRootMarker>,
            Without<FlowerVisual>,
            Without<FlowerBatchMarker>,
            Without<FlowerPartNode>,
            Without<FlowerFxPartNode>,
        ),
    >,
    mut q_fx_part: Query<
        (&mut Transform, &mut Visibility),
        (
            With<FlowerFxPartNode>,
            Without<FlowerFxRootMarker>,
            Without<FlowerVisual>,
            Without<FlowerBatchMarker>,
            Without<FlowerPartNode>,
        ),
    >,
) {
    assets.ensure_shared(&mut meshes, &mut materials);

    let w = sim.engine.world();
    let catalog = sim.engine.catalog();
    let zoom = w.camera_zoom.max(0.25);
    let view_w = w.width / zoom;
    let view_h = w.height / zoom;
    let cam_cx = w.camera_x + view_w * 0.5;
    let cam_cy = w.camera_y + view_h * 0.5;
    let cull_r = THEME.scales.flower_cull_radius_sim * graphics.draw_distance.cull_multiplier();
    let view_min_x = cam_cx - cull_r;
    let view_max_x = cam_cx + cull_r;
    let view_min_y = cam_cy - cull_r;
    let view_max_y = cam_cy + cull_r;

    index.vis_sprinklers_buf.clear();
    for sp in &flower_state.placed_sprinklers {
        let Some(def) = catalog.sprinkler_by_id.get(&sp.sprinkler_id) else {
            continue;
        };
        if sp.x + def.radius < view_min_x
            || sp.x - def.radius > view_max_x
            || sp.y + def.radius < view_min_y
            || sp.y - def.radius > view_max_y
        {
            continue;
        }
        index
            .vis_sprinklers_buf
            .push((sp.field_id, sp.x, sp.y, def.radius * def.radius));
    }

    let idx = &mut *index;
    idx.frame_gen = idx.frame_gen.wrapping_add(1);
    let current_gen = idx.frame_gen;
    let elapsed = w.elapsed_sec;
    let lod0_r_sq = 1180.0_f64 * 1180.0_f64;
    let h_full_world = (THEME.scales.flower_cube_height_full_sim as f32) * SIM_TO_WORLD;

    for batch in idx.pending_batches.values_mut() {
        batch.items.clear();
    }

    for key in &w.active_flower_keys {
        let Some(f) = w.flowers.get(key) else {
            continue;
        };
        if f.x < view_min_x || f.x > view_max_x || f.y < view_min_y || f.y > view_max_y {
            continue;
        }
        let d_player_sq = (f.x - w.player_x).powi(2) + (f.y - w.player_y).powi(2);
        let d_cam_sq = (f.x - cam_cx).powi(2) + (f.y - cam_cy).powi(2);
        let is_lod0 = d_player_sq.min(d_cam_sq) <= lod0_r_sq;

        let phase = get_flower_phase(f);
        let active = is_flower_active_phase(phase);
        let y_scale = compute_flower_step_y_scale(f, phase);
        let is_bouncing = f.bounce > 0.01 || phase == FlowerPhase::BloomPop;

        let under_sprinkler = is_lod0
            && idx.vis_sprinklers_buf.iter().any(|&(fid, sx, sy, r_sq)| {
                fid == f.field_id && {
                    let dx = f.x - sx;
                    let dy = f.y - sy;
                    dx * dx + dy * dy <= r_sq
                }
            });
        let is_field_boosted = is_lod0 && active && idx.boosted_fields_buf.contains(&f.field_id);
        let show_halo = is_lod0 && active && f.layers >= 2;
        let show_special_sparkles = is_lod0
            && !graphics.low_preset
            && graphics.particle_density != ParticleDensityTier::Low
            && active
            && f.special_type != FlowerSpecialType::Normal;
        let pip_count = if is_lod0 && active && f.max_layers > 1 && f.layers > 0 {
            (f.layers as usize).min(7)
        } else {
            0
        };
        let need_fx =
            under_sprinkler || is_field_boosted || show_halo || show_special_sparkles || pip_count > 0;

        let xz_scale = 1.0_f32
            + if is_lod0 && is_bouncing {
                (f.bounce.max(0.0) as f32) * 0.03
            } else {
                0.0
            };
        let hop_y = if is_lod0 && is_bouncing {
            (compute_flower_hop_px(f.bounce) as f32) * SIM_TO_WORLD
        } else {
            0.0
        };
        let block_top_y = hop_y + h_full_world * compute_phase_h_factor(phase) * y_scale;

        let base_key = FlowerBaseSpecKey::from_flower(
            f.style,
            f.pollen_color,
            f.tier,
            f.special_type,
            phase,
        );

        if is_bouncing {
            // 1А) Динамически анимируемый цветок (отскок от удара / BloomPop)
            if let Some(entry) = idx.dyn_by_key.get_mut(&f.id) {
                entry.1 = current_gen;
                let root_ent = entry.0;
                if let Ok((mut vis, mut root_vis, mut cached_key, mut sync_cache, parts)) =
                    q_dyn_root.get_mut(root_ent)
                {
                    if *root_vis != Visibility::Inherited {
                        *root_vis = Visibility::Inherited;
                    }
                    if vis.phase != phase {
                        vis.phase = phase;
                    }
                    vis.bounce = f.bounce;
                    vis.bloom_pop = f.bloom_pop;

                    let next_key = FlowerMeshSpecKey {
                        base: base_key,
                        lush: f.max_layers.clamp(1, 7),
                    };
                    let need_mat_swap = cached_key.0 != next_key;
                    let force = !sync_cache.initialized;
                    let xz_changed = force || (xz_scale - sync_cache.last_xz_scale).abs() > 1e-4;
                    let y_changed = force || (y_scale - sync_cache.last_y_scale).abs() > 1e-4;
                    let hop_changed = force || (hop_y - sync_cache.last_hop_y).abs() > 1e-4;

                    if need_mat_swap || xz_changed || y_changed || hop_changed {
                        if let Ok((mut b_tf, mut mesh3d, mut mat3d)) = q_dyn_part.get_mut(parts.body) {
                            if need_mat_swap {
                                let (_, next_mesh, next_mat) =
                                    assets.get_or_create_flower_visual_assets(
                                        &mut meshes,
                                        &mut materials,
                                        &mut images,
                                        f,
                                        phase,
                                    );
                                if mesh3d.0 != next_mesh {
                                    mesh3d.0 = next_mesh;
                                }
                                if mat3d.0 != next_mat {
                                    mat3d.0 = next_mat;
                                }
                                cached_key.0 = next_key;
                            }
                            if hop_changed && (b_tf.translation.y - hop_y).abs() > 1e-5 {
                                b_tf.translation.y = hop_y;
                            }
                            let target_scale = Vec3::new(xz_scale, y_scale, xz_scale);
                            if b_tf.scale != target_scale {
                                b_tf.scale = target_scale;
                            }
                        }
                        sync_cache.initialized = true;
                        sync_cache.last_xz_scale = xz_scale;
                        sync_cache.last_y_scale = y_scale;
                        sync_cache.last_hop_y = hop_y;
                    }
                }
            } else {
                let (sprite_key, body_mesh, body_mat) = assets.get_or_create_flower_visual_assets(
                    &mut meshes,
                    &mut materials,
                    &mut images,
                    f,
                    phase,
                );
                let root = spawn_dynamic_flower_entity(
                    &mut commands,
                    f,
                    phase,
                    sprite_key,
                    body_mesh,
                    body_mat,
                );
                idx.dyn_by_key.insert(f.id, (root, current_gen));
            }
        } else {
            // 1Б) Спокойный статичный цветок: кладём в батч своего чанка `(cx, cy, base_key)`
            let cx = (f.x / CHUNK_SIZE).floor() as i32;
            let cy = (f.y / CHUNK_SIZE).floor() as i32;
            let batch_key = FlowerBatchKey { cx, cy, base_key };
            let y_scale_q = (y_scale * 20.0).round() as i32;
            let pending = idx
                .pending_batches
                .entry(batch_key)
                .or_insert_with(|| PendingChunkBatch {
                    items: Vec::with_capacity(16),
                });
            pending.items.push(StaticBatchItem {
                id: f.id,
                x: f.x,
                y: f.y,
                special_type: f.special_type,
                phase,
                max_layers: f.max_layers,
                y_scale: (y_scale_q as f32) / 20.0,
                y_scale_q,
            });
        }

        // 2) Пул FX-оверлеев (только для LOD0 и только при активных эффектах)
        if need_fx {
            let fx_ent = if let Some(entry) = idx.fx_by_key.get_mut(&f.id) {
                entry.1 = current_gen;
                entry.0
            } else {
                let ent = spawn_flower_fx_entity(&mut commands, &assets, f);
                idx.fx_by_key.insert(f.id, (ent, current_gen));
                ent
            };

            if let Ok((mut fx_vis, mut sync_cache, parts)) = q_fx_root.get_mut(fx_ent) {
                if *fx_vis != Visibility::Inherited {
                    *fx_vis = Visibility::Inherited;
                }
                let force = !sync_cache.initialized;
                let xz_changed = force || (xz_scale - sync_cache.last_xz_scale).abs() > 1e-4;
                let y_changed = force || (y_scale - sync_cache.last_y_scale).abs() > 1e-4;
                let hop_changed = force || (hop_y - sync_cache.last_hop_y).abs() > 1e-4;
                let prev_mask = sync_cache.last_vis_mask;

                let was_spr = (prev_mask & MASK_SPRINKLER) != 0;
                if under_sprinkler {
                    if !was_spr || xz_changed || y_changed || hop_changed {
                        if let Ok((mut sr_tf, mut sr_vis)) = q_fx_part.get_mut(parts.sprinkler_ring) {
                            let sy = block_top_y + 0.015;
                            let sc = Vec3::splat(xz_scale);
                            if (sr_tf.translation.y - sy).abs() > 1e-5 {
                                sr_tf.translation.y = sy;
                            }
                            if sr_tf.scale != sc {
                                sr_tf.scale = sc;
                            }
                            if *sr_vis != Visibility::Inherited {
                                *sr_vis = Visibility::Inherited;
                            }
                        }
                    }
                } else if was_spr {
                    if let Ok((_, mut sr_vis)) = q_fx_part.get_mut(parts.sprinkler_ring) {
                        if *sr_vis != Visibility::Hidden {
                            *sr_vis = Visibility::Hidden;
                        }
                    }
                }

                let was_boost = (prev_mask & MASK_BOOST) != 0;
                if is_field_boosted {
                    if let Ok((mut br_tf, mut br_vis)) = q_fx_part.get_mut(parts.boost_ring) {
                        let pulse =
                            1.02 + 0.04 * ((elapsed * 3.8 + (f.id as f64) * 0.5).sin() as f32);
                        let sy = block_top_y + 0.025;
                        let sc = Vec3::splat(xz_scale * pulse);
                        if (br_tf.translation.y - sy).abs() > 1e-5 {
                            br_tf.translation.y = sy;
                        }
                        if br_tf.scale != sc {
                            br_tf.scale = sc;
                        }
                        if *br_vis != Visibility::Inherited {
                            *br_vis = Visibility::Inherited;
                        }
                    }
                } else if was_boost {
                    if let Ok((_, mut br_vis)) = q_fx_part.get_mut(parts.boost_ring) {
                        if *br_vis != Visibility::Hidden {
                            *br_vis = Visibility::Hidden;
                        }
                    }
                }

                let was_halo = (prev_mask & MASK_HALO) != 0;
                if show_halo {
                    if !was_halo
                        || xz_changed
                        || y_changed
                        || sync_cache.last_pip_count != (f.layers as u8)
                    {
                        if let Ok((mut hr_tf, mut hr_vis)) = q_fx_part.get_mut(parts.halo_ring) {
                            let sc = Vec3::splat(xz_scale);
                            if (hr_tf.translation.y - 0.028).abs() > 1e-5 {
                                hr_tf.translation.y = 0.028;
                            }
                            if hr_tf.scale != sc {
                                hr_tf.scale = sc;
                            }
                            if *hr_vis != Visibility::Inherited {
                                *hr_vis = Visibility::Inherited;
                            }
                        }
                    }
                } else if was_halo {
                    if let Ok((_, mut hr_vis)) = q_fx_part.get_mut(parts.halo_ring) {
                        if *hr_vis != Visibility::Hidden {
                            *hr_vis = Visibility::Hidden;
                        }
                    }
                }

                let was_sparkles = (prev_mask & MASK_SPARKLES) != 0;
                if show_special_sparkles {
                    let base_phase = elapsed * 3.2 + (f.id as f64) * 1.17;
                    for (k, &sp_ent) in parts.sparkles.iter().enumerate() {
                        if let Ok((mut sp_tf, mut sp_vis)) = q_fx_part.get_mut(sp_ent) {
                            let kf = k as f64;
                            let p = base_phase + kf * 2.094;
                            let pulse = 0.5 + 0.5 * (p * 1.9).sin();
                            let sr = ((if k == 0 { 2.0 } else { 1.4 }) + 1.1 * pulse) as f32;
                            let sx =
                                ((p + kf * 0.7).cos() * (8.5 + kf * 1.6)) as f32 * SIM_TO_WORLD;
                            let sy = block_top_y + 0.25 + ((p * 1.3).sin() as f32) * 0.14;
                            let sz =
                                ((p + kf * 0.7).sin() * (8.5 + kf * 1.6)) as f32 * SIM_TO_WORLD;
                            let target_pos = Vec3::new(sx, sy, sz);
                            let target_sc = Vec3::splat(sr * 0.045);
                            if sp_tf.translation != target_pos {
                                sp_tf.translation = target_pos;
                            }
                            if sp_tf.scale != target_sc {
                                sp_tf.scale = target_sc;
                            }
                            if *sp_vis != Visibility::Inherited {
                                *sp_vis = Visibility::Inherited;
                            }
                        }
                    }
                } else if was_sparkles {
                    for &sp_ent in &parts.sparkles {
                        if let Ok((_, mut sp_vis)) = q_fx_part.get_mut(sp_ent) {
                            if *sp_vis != Visibility::Hidden {
                                *sp_vis = Visibility::Hidden;
                            }
                        }
                    }
                }

                let was_drop0 = (prev_mask & MASK_DROP0) != 0;
                let dx_offset = (((f.id % 3) as f32) - 1.0) * 5.2 * SIM_TO_WORLD;
                if under_sprinkler {
                    let drop_phase_1 = ((elapsed * 1.9 + (f.id as f64) * 0.37) % 1.0) as f32;
                    if let Ok((mut d1_tf, mut d1_vis)) = q_fx_part.get_mut(parts.drops[0]) {
                        let y = block_top_y + 0.45 - drop_phase_1 * 0.35;
                        let target_pos = Vec3::new(dx_offset, y, 0.15);
                        if d1_tf.translation != target_pos {
                            d1_tf.translation = target_pos;
                        }
                        if *d1_vis != Visibility::Inherited {
                            *d1_vis = Visibility::Inherited;
                        }
                    }
                } else if was_drop0 {
                    if let Ok((_, mut d1_vis)) = q_fx_part.get_mut(parts.drops[0]) {
                        if *d1_vis != Visibility::Hidden {
                            *d1_vis = Visibility::Hidden;
                        }
                    }
                }

                let show_drop_2 =
                    under_sprinkler && ((f.id + (elapsed * 4.0).floor() as u64) % 2 == 0);
                let was_drop1 = (prev_mask & MASK_DROP1) != 0;
                if show_drop_2 {
                    let drop_phase_2 =
                        ((elapsed * 2.3 + (f.id as f64) * 0.61 + 0.45) % 1.0) as f32;
                    if let Ok((mut d2_tf, mut d2_vis)) = q_fx_part.get_mut(parts.drops[1]) {
                        let y = block_top_y + 0.40 - drop_phase_2 * 0.32;
                        let target_pos = Vec3::new(-dx_offset * 0.85, y, -0.1);
                        if d2_tf.translation != target_pos {
                            d2_tf.translation = target_pos;
                        }
                        if *d2_vis != Visibility::Inherited {
                            *d2_vis = Visibility::Inherited;
                        }
                    }
                } else if was_drop1 {
                    if let Ok((_, mut d2_vis)) = q_fx_part.get_mut(parts.drops[1]) {
                        if *d2_vis != Visibility::Hidden {
                            *d2_vis = Visibility::Hidden;
                        }
                    }
                }

                let show_boost_sparkle = !graphics.low_preset
                    && graphics.particle_density != ParticleDensityTier::Low
                    && is_field_boosted
                    && ((f.id + (elapsed * 3.0).floor() as u64) % 3 == 0);
                let was_boost_sparkle = (prev_mask & MASK_BOOST_SPARKLE) != 0;
                if show_boost_sparkle {
                    if let Ok((mut bs_tf, mut bs_vis)) = q_fx_part.get_mut(parts.boost_sparkle) {
                        let rise_phase = ((elapsed * 1.35 + (f.id as f64) * 0.29) % 1.0) as f32;
                        let gx = ((rise_phase as f64 * std::f64::consts::TAU + (f.id as f64))
                            .sin()
                            * 4.5) as f32
                            * SIM_TO_WORLD;
                        let gy = block_top_y + 0.16 + rise_phase * 0.55;
                        let target_pos = Vec3::new(gx, gy, 0.15);
                        let target_sc = Vec3::splat((2.2 * (1.0 - rise_phase * 0.45)) * 0.045);
                        if bs_tf.translation != target_pos {
                            bs_tf.translation = target_pos;
                        }
                        if bs_tf.scale != target_sc {
                            bs_tf.scale = target_sc;
                        }
                        if *bs_vis != Visibility::Inherited {
                            *bs_vis = Visibility::Inherited;
                        }
                    }
                } else if was_boost_sparkle {
                    if let Ok((_, mut bs_vis)) = q_fx_part.get_mut(parts.boost_sparkle) {
                        if *bs_vis != Visibility::Hidden {
                            *bs_vis = Visibility::Hidden;
                        }
                    }
                }

                let pip_count_u8 = pip_count as u8;
                if force
                    || sync_cache.last_pip_count != pip_count_u8
                    || (pip_count > 0 && (y_changed || hop_changed))
                {
                    let spacing = 5.0 * SIM_TO_WORLD;
                    let start_x = -((pip_count.saturating_sub(1) as f32) * spacing) * 0.5;
                    let base_y = block_top_y + 0.12;
                    for (p_idx, &pip_ent) in parts.pips.iter().enumerate() {
                        if let Ok((mut pip_tf, mut pip_vis)) = q_fx_part.get_mut(pip_ent) {
                            if p_idx < pip_count {
                                let target_pos = Vec3::new(
                                    start_x + (p_idx as f32) * spacing,
                                    base_y,
                                    10.5 * SIM_TO_WORLD,
                                );
                                if pip_tf.translation != target_pos {
                                    pip_tf.translation = target_pos;
                                }
                                if *pip_vis != Visibility::Inherited {
                                    *pip_vis = Visibility::Inherited;
                                }
                            } else if *pip_vis != Visibility::Hidden {
                                *pip_vis = Visibility::Hidden;
                            }
                        }
                    }
                }

                let mut next_mask = 0u16;
                if under_sprinkler {
                    next_mask |= MASK_SPRINKLER | MASK_DROP0;
                }
                if is_field_boosted {
                    next_mask |= MASK_BOOST;
                }
                if show_halo {
                    next_mask |= MASK_HALO;
                }
                if show_special_sparkles {
                    next_mask |= MASK_SPARKLES;
                }
                if show_drop_2 {
                    next_mask |= MASK_DROP1;
                }
                if show_boost_sparkle {
                    next_mask |= MASK_BOOST_SPARKLE;
                }

                sync_cache.initialized = true;
                sync_cache.last_xz_scale = xz_scale;
                sync_cache.last_y_scale = y_scale;
                sync_cache.last_hop_y = hop_y;
                sync_cache.last_vis_mask = next_mask;
                sync_cache.last_pip_count = pip_count_u8;
            }
        }
    }

    // 3) Сборка/обновление батчей по `(cx, cy, base_key)` только при изменении FNV-1a хеша
    for (&batch_key, pending) in idx.pending_batches.iter_mut() {
        if pending.items.is_empty() {
            continue;
        }
        pending.items.sort_unstable_by_key(|it| it.id);

        let mut h = 0xcbf29ce484222325_u64;
        for it in &pending.items {
            h = fnv1a_step(h, &it.id.to_le_bytes());
            h = fnv1a_step(h, &((it.x * 10.0).round() as i64).to_le_bytes());
            h = fnv1a_step(h, &((it.y * 10.0).round() as i64).to_le_bytes());
            h = fnv1a_step(h, &[it.special_type as u8, it.phase as u8]);
            h = fnv1a_step(h, &it.max_layers.to_le_bytes());
            h = fnv1a_step(h, &it.y_scale_q.to_le_bytes());
        }

        if let Some(existing) = idx.batches_by_key.get_mut(&batch_key) {
            existing.last_gen = current_gen;
            if existing.hash != h {
                let mut mb = ColorMeshBuilder::new();
                for it in &pending.items {
                    let offset = sim_to_world_xz(
                        it.x,
                        it.y,
                        compute_flower_grid_parity_y(it.x, it.y),
                    );
                    append_flower_block_mesh(
                        &mut mb,
                        offset,
                        it.special_type,
                        it.phase,
                        it.max_layers,
                        it.y_scale,
                    );
                }
                let new_mesh = meshes.add(mb.build());
                let mat = assets.get_or_create_flower_material(
                    &mut materials,
                    &mut images,
                    batch_key.base_key,
                );
                if let Ok((mut mesh3d, mut mat3d, mut vis)) = q_batch.get_mut(existing.entity) {
                    if mesh3d.0 != new_mesh {
                        mesh3d.0 = new_mesh.clone();
                    }
                    if mat3d.0 != mat {
                        mat3d.0 = mat;
                    }
                    if *vis != Visibility::Inherited {
                        *vis = Visibility::Inherited;
                    }
                }
                let old_mesh = std::mem::replace(&mut existing.mesh_handle, new_mesh);
                meshes.remove(&old_mesh);
                existing.hash = h;
            } else if let Ok((_, _, mut vis)) = q_batch.get_mut(existing.entity) {
                if *vis != Visibility::Inherited {
                    *vis = Visibility::Inherited;
                }
            }
        } else {
            let mut mb = ColorMeshBuilder::new();
            for it in &pending.items {
                let offset = sim_to_world_xz(
                    it.x,
                    it.y,
                    compute_flower_grid_parity_y(it.x, it.y),
                );
                append_flower_block_mesh(
                    &mut mb,
                    offset,
                    it.special_type,
                    it.phase,
                    it.max_layers,
                    it.y_scale,
                );
            }
            let mesh_handle = meshes.add(mb.build());
            let mat = assets.get_or_create_flower_material(
                &mut materials,
                &mut images,
                batch_key.base_key,
            );
            let entity = commands
                .spawn((
                    FlowerBatchMarker,
                    Mesh3d(mesh_handle.clone()),
                    MeshMaterial3d(mat),
                    Transform::IDENTITY,
                    Visibility::Inherited,
                ))
                .id();
            idx.batches_by_key.insert(
                batch_key,
                BatchChunkEntry {
                    entity,
                    mesh_handle,
                    hash: h,
                    last_gen: current_gen,
                },
            );
        }
    }

    // 4) Скрытие / подчистка пулов чанков, динамики и FX
    let batch_over_cap = idx.batches_by_key.len() > 650;
    idx.stale_batch_keys_buf.clear();
    for (&k, entry) in &idx.batches_by_key {
        if entry.last_gen != current_gen {
            if batch_over_cap || current_gen.saturating_sub(entry.last_gen) > 240 {
                idx.stale_batch_keys_buf.push(k);
            } else if let Ok((_, _, mut vis)) = q_batch.get_mut(entry.entity) {
                if *vis != Visibility::Hidden {
                    *vis = Visibility::Hidden;
                }
            }
        }
    }
    for k in idx.stale_batch_keys_buf.drain(..) {
        if let Some(entry) = idx.batches_by_key.remove(&k) {
            meshes.remove(&entry.mesh_handle);
            commands.entity(entry.entity).despawn();
        }
    }

    let dyn_over_cap = idx.dyn_by_key.len() > 380;
    idx.stale_dyn_keys_buf.clear();
    for (&k, &(ent, last_gen)) in &idx.dyn_by_key {
        if last_gen != current_gen {
            if dyn_over_cap || current_gen.saturating_sub(last_gen) > 240 {
                idx.stale_dyn_keys_buf.push(k);
            } else if let Ok((_, mut vis, _, _, _)) = q_dyn_root.get_mut(ent) {
                if *vis != Visibility::Hidden {
                    *vis = Visibility::Hidden;
                }
            }
        }
    }
    for k in idx.stale_dyn_keys_buf.drain(..) {
        if let Some((ent, _)) = idx.dyn_by_key.remove(&k) {
            commands.entity(ent).despawn();
        }
    }

    let fx_over_cap = idx.fx_by_key.len() > 950;
    idx.stale_fx_keys_buf.clear();
    for (&k, &(ent, last_gen)) in &idx.fx_by_key {
        if last_gen != current_gen {
            if fx_over_cap || current_gen.saturating_sub(last_gen) > 240 {
                idx.stale_fx_keys_buf.push(k);
            } else if let Ok((mut vis, _, _)) = q_fx_root.get_mut(ent) {
                if *vis != Visibility::Hidden {
                    *vis = Visibility::Hidden;
                }
            }
        }
    }
    for k in idx.stale_fx_keys_buf.drain(..) {
        if let Some((ent, _)) = idx.fx_by_key.remove(&k) {
            commands.entity(ent).despawn();
        }
    }
}

/// Bevy-плагин рендера цветов полей (`GAME-RENDER-FLOWERS`).
pub struct FlowerRenderPlugin;

impl Plugin for FlowerRenderPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<FlowerRenderState>()
            .init_resource::<FlowerAssetCache>()
            .init_resource::<FlowerEntityIndex>()
            .add_systems(
                Update,
                (sync_flowers_state_system, sync_flower_entities_system)
                    .chain()
                    .in_set(GameUpdateSet::Render),
            );
    }
}

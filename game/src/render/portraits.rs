//! Оффлайн-студия 3D-портретов (45° 3/4) для меню, индекса, сумки, магазина и HUD.
//! Предзагружает 160x160 `Image` handles в `Startup` и поэтапно рендерит 3D-модели на
//! изолированных `RenderLayers` (7, 8, 9), после чего отключает студийные камеры (0 ms в рантайме).

use std::collections::HashMap;

use bevy::camera::visibility::RenderLayers;
use bevy::camera::{ClearColorConfig, RenderTarget};
use bevy::image::{Image, ImageSampler, ImageSamplerDescriptor};
use bevy::mesh::VertexAttributeValues;
use bevy::prelude::*;
use bevy::render::render_resource::TextureFormat;
use bevy::render::view::Tonemapping;
use roymed_core::catalog::GameCatalog;
use roymed_core::types::{
    AmuletKind, BackpackId, BeeSpeciesId, BeltId, BootsId, BossKind, GuardId, ItemId, MaskId,
    MobKind, SprinklerId, ToolId,
};

use crate::app::SimEngineResource;
use crate::theme::{parse_theme_color_or, THEME};

use super::characters::{
    build_backpack_shell_mesh, build_bee_body_mesh, build_bee_wing_mesh, build_boss_mesh,
    build_equipped_tool_mesh, build_mob_mesh,
};
use super::mesh_builder::ColorMeshBuilder;
use super::types::{GameUpdateSet, SIM_TO_WORLD};
use super::world::build_sprinkler_body_mesh;

const PORTRAIT_SIZE_PX: u32 = 224;
const STUDIO_LAYERS: [usize; 3] = [7, 8, 9];
const STUDIO_STAGE_X_BASE: f32 = 420.0;
const STUDIO_STAGE_Y: f32 = 180.0;
const STUDIO_STAGE_SPACING_X: f32 = 120.0;
const STUDIO_INK: Color = Color::srgb_u8(0x23, 0x17, 0x0F);

/// Ключ кэшированного 3D-портрета 45° (3/4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum PortraitKey {
    Bee(BeeSpeciesId, bool),
    Tool(ToolId),
    Backpack(BackpackId),
    Mask(MaskId),
    Boots(BootsId),
    Belt(BeltId),
    Guard(GuardId),
    Sprinkler(SprinklerId),
    Amulet(AmuletKind),
    Item(ItemId),
    Mob(MobKind),
    Boss(BossKind),
    HoneyPot,
    Ticket,
}

#[derive(Component)]
pub struct StudioStageCamera;

#[derive(Component)]
struct StudioCameraStage(usize);

#[derive(Component)]
struct StudioPrimaryMesh(usize);

#[derive(Component)]
struct StudioWingMesh(usize);

/// Предвыделенный read-only кэш `Handle<Image>` всех 3D-портретов UI.
#[derive(Resource, Default)]
pub struct StudioPortraitCache {
    pub images: HashMap<PortraitKey, Handle<Image>>,
}

impl StudioPortraitCache {
    #[inline]
    pub fn get(&self, key: PortraitKey) -> Option<Handle<Image>> {
        self.images.get(&key).cloned()
    }
}

struct PreparedPortrait {
    #[allow(dead_code)]
    key: PortraitKey,
    image: Handle<Image>,
    mesh: Handle<Mesh>,
    wings_mesh: Option<Handle<Mesh>>,
    rot: Quat,
    center: Vec3,
    cam_dist: f32,
}

#[derive(Resource, Default)]
struct StudioRenderQueue {
    items: Vec<PreparedPortrait>,
    cursor: usize,
    stage_current: [Option<usize>; 3],
    stage_frames_held: [u8; 3],
    warmup_frames: u8,
    warmup_target: Option<Handle<Image>>,
    done: bool,
}

struct StudioSharedMaterials {
    opaque: Handle<StandardMaterial>,
    wing: Handle<StandardMaterial>,
    wing_mesh: Handle<Mesh>,
}

/// Плагин offscreen 3D-портретов 45° для UI.
pub struct StudioPortraitsPlugin;

impl Plugin for StudioPortraitsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<StudioPortraitCache>()
            .init_resource::<StudioRenderQueue>()
            .add_systems(Startup, setup_studio_portraits_system)
            .add_systems(Update, pump_studio_portraits_system.in_set(GameUpdateSet::Render));
    }
}

fn darken(c: Color, factor: f32) -> Color {
    let s = Srgba::from(c);
    Color::srgba(
        (s.red * factor).clamp(0.0, 1.0),
        (s.green * factor).clamp(0.0, 1.0),
        (s.blue * factor).clamp(0.0, 1.0),
        s.alpha,
    )
}

fn mix_col(a: Color, b: Color, t: f32) -> Color {
    ColorMeshBuilder::mix_color(a, b, t)
}

/// Вычисляет повёрнутый AABB-центр и расстояние перспективной камеры (`fov = 30°`)
/// так, чтобы объект занимал ~86% квадратного кадра 45° без обрезания углов.
fn compute_rotated_framing(mesh: &Mesh, rot: Quat, fill_fraction: f32) -> (Vec3, f32) {
    let Some(VertexAttributeValues::Float32x3(positions)) =
        mesh.attribute(Mesh::ATTRIBUTE_POSITION)
    else {
        return (Vec3::ZERO, 3.2);
    };
    if positions.is_empty() {
        return (Vec3::ZERO, 3.2);
    }

    let mut min_v = Vec3::splat(f32::MAX);
    let mut max_v = Vec3::splat(f32::MIN);
    for &[x, y, z] in positions {
        let p = rot * Vec3::new(x, y, z);
        min_v = min_v.min(p);
        max_v = max_v.max(p);
    }
    let center = (min_v + max_v) * 0.5;
    let extents = (max_v - min_v).max(Vec3::splat(0.15));
    let span = extents.x.max(extents.y);
    let half_fov = (30.0_f32 * 0.5).to_radians();
    let dist = ((span * 0.5) / fill_fraction.clamp(0.55, 0.94)) / half_fov.tan()
        + extents.z * 0.52;
    (center, dist.max(0.85))
}

fn portrait_orientation_and_fill(key: PortraitKey) -> (Quat, f32) {
    match key {
        PortraitKey::Bee(_, _) => (Quat::from_euler(EulerRot::XYZ, 0.26, -0.78, 0.0), 0.88),
        PortraitKey::Backpack(_) => (Quat::from_euler(EulerRot::XYZ, 0.24, 2.40, 0.0), 0.87),
        PortraitKey::Tool(_) => (Quat::from_euler(EulerRot::XYZ, 0.16, -0.58, -0.44), 0.87),
        PortraitKey::Mob(_) | PortraitKey::Boss(_) => {
            (Quat::from_euler(EulerRot::XYZ, 0.22, -0.62, 0.0), 0.87)
        }
        PortraitKey::Sprinkler(_) => (Quat::from_euler(EulerRot::XYZ, 0.30, -0.64, 0.0), 0.86),
        PortraitKey::Amulet(_) => (Quat::from_euler(EulerRot::XYZ, 0.24, -0.52, 0.0), 0.89),
        PortraitKey::Mask(_) | PortraitKey::Guard(_) => {
            (Quat::from_euler(EulerRot::XYZ, 0.22, -0.64, 0.0), 0.87)
        }
        PortraitKey::Boots(_) | PortraitKey::Belt(_) => {
            (Quat::from_euler(EulerRot::XYZ, 0.26, -0.66, 0.0), 0.87)
        }
        PortraitKey::Item(_) | PortraitKey::HoneyPot | PortraitKey::Ticket => {
            (Quat::from_euler(EulerRot::XYZ, 0.26, -0.64, 0.0), 0.88)
        }
    }
}

fn collect_all_portrait_keys(catalog: &GameCatalog) -> Vec<PortraitKey> {
    let mut keys = Vec::with_capacity(180);

    for sp in &catalog.bees.bee_species_list {
        keys.push(PortraitKey::Bee(sp.id, false));
        keys.push(PortraitKey::Bee(sp.id, true));
    }
    for t in &catalog.equipment.tools {
        keys.push(PortraitKey::Tool(t.id));
    }
    for bp in &catalog.equipment.backpacks {
        keys.push(PortraitKey::Backpack(bp.id));
    }
    for m in &catalog.equipment.masks {
        keys.push(PortraitKey::Mask(m.id));
    }
    for b in &catalog.equipment.boots {
        keys.push(PortraitKey::Boots(b.id));
    }
    for bl in &catalog.equipment.belts {
        keys.push(PortraitKey::Belt(bl.id));
    }
    for g in &catalog.equipment.guards {
        keys.push(PortraitKey::Guard(g.id));
    }
    for s in &catalog.equipment.sprinklers {
        keys.push(PortraitKey::Sprinkler(s.id));
    }
    for &kind in &catalog.amulets.amulet_kinds {
        keys.push(PortraitKey::Amulet(kind));
    }
    for &item_id in catalog.equipment.unified_item_defs.keys() {
        keys.push(PortraitKey::Item(item_id));
    }
    for &mob_kind in catalog.entities.mobs.keys() {
        keys.push(PortraitKey::Mob(mob_kind));
    }
    for boss in &catalog.entities.bosses {
        keys.push(PortraitKey::Boss(boss.kind));
    }
    keys.push(PortraitKey::HoneyPot);
    keys.push(PortraitKey::Ticket);
    keys
}

/// Строит 3D-меш для маски/шлема (`MaskId` — 6 видов).
pub fn build_mask_portrait_mesh(catalog: &GameCatalog, mask_id: MaskId) -> Mesh {
    let mut mb = ColorMeshBuilder::new();
    let s = SIM_TO_WORLD * 1.35;
    let mdef = catalog.mask_by_id.get(&mask_id);
    let mcol = mdef
        .map(|d| parse_theme_color_or(&d.color, THEME.ui.gold))
        .unwrap_or(THEME.ui.gold);
    let macc = mdef
        .map(|d| parse_theme_color_or(&d.accent_color, THEME.ui.cream_text))
        .unwrap_or(THEME.ui.cream_text);

    if mask_id == MaskId::BubbleMask {
        mb.push_ring_band(
            Vec3::new(0.0, -7.0 * s, 0.0),
            9.2 * s,
            12.8 * s,
            2.6 * s,
            16,
            THEME.characters.copper_coil,
        );
        mb.push_oriented_ellipsoid(
            Vec3::new(0.0, 2.0 * s, 0.0),
            Vec3::new(12.2 * s, 11.4 * s, 12.2 * s),
            0.0,
            0.0,
            0.0,
            5,
            16,
            Color::srgb_u8(0x7D, 0xD3, 0xFC),
        );
        mb.push_beveled_box(
            Vec3::new(0.0, 1.5 * s, 11.2 * s),
            Vec3::new(14.0 * s, 5.8 * s, 2.6 * s),
            0.6 * s,
            Color::srgb_u8(0x02, 0x84, 0xC7),
        );
        for side in [-1.0_f32, 1.0] {
            mb.push_box(
                Vec3::new(side * 4.0 * s, 1.5 * s, 12.6 * s),
                Vec3::splat(2.8 * s),
                STUDIO_INK,
            );
        }
    } else {
        mb.push_beveled_box(
            Vec3::ZERO,
            Vec3::new(20.0 * s, 17.5 * s, 19.0 * s),
            1.8 * s,
            mcol,
        );
        mb.push_beveled_box(
            Vec3::new(0.0, 0.4 * s, 9.8 * s),
            Vec3::new(14.0 * s, 5.6 * s, 2.2 * s),
            0.6 * s,
            macc,
        );
        match mask_id {
            MaskId::DemonMask | MaskId::FireMask => {
                let horn_c = if mask_id == MaskId::DemonMask {
                    STUDIO_INK
                } else {
                    macc
                };
                for side in [-1.0_f32, 1.0] {
                    mb.push_capsule_segment(
                        Vec3::new(side * 8.5 * s, 7.5 * s, 0.0),
                        Vec3::new(side * 12.0 * s, 18.0 * s, 2.5 * s),
                        2.8 * s,
                        0.45 * s,
                        8,
                        horn_c,
                    );
                    mb.push_box(
                        Vec3::new(side * 4.0 * s, 0.6 * s, 11.1 * s),
                        Vec3::new(3.0 * s, 2.2 * s, 1.2 * s),
                        Color::srgb_u8(0xFE, 0xF0, 0x8A),
                    );
                }
            }
            MaskId::DiamondMask => {
                mb.push_faceted_gem(
                    Vec3::new(0.0, 13.0 * s, 2.0 * s),
                    5.0 * s,
                    11.0 * s,
                    6,
                    Color::srgb_u8(0xE0, 0xF2, 0xFE),
                    THEME.characters.crystal_cyan,
                );
                for side in [-1.0_f32, 1.0] {
                    mb.push_box(
                        Vec3::new(side * 4.0 * s, 0.6 * s, 11.1 * s),
                        Vec3::splat(2.4 * s),
                        Color::srgb_u8(0xE0, 0xF2, 0xFE),
                    );
                }
            }
            MaskId::GummyMask => {
                mb.push_beveled_box(
                    Vec3::new(0.0, 8.8 * s, 0.0),
                    Vec3::new(20.6 * s, 3.4 * s, 19.4 * s),
                    0.8 * s,
                    THEME.characters.candy_mint,
                );
                for side in [-1.0_f32, 1.0] {
                    mb.push_oriented_ellipsoid(
                        Vec3::new(side * 7.2 * s, 12.8 * s, 0.0),
                        Vec3::splat(4.2 * s),
                        0.0,
                        0.0,
                        0.0,
                        3,
                        10,
                        Color::srgb_u8(0xF4, 0x72, 0xB6),
                    );
                    mb.push_box(
                        Vec3::new(side * 4.0 * s, 0.6 * s, 11.1 * s),
                        Vec3::splat(2.4 * s),
                        STUDIO_INK,
                    );
                }
            }
            MaskId::HoneyMask => {
                for side in [-1.0_f32, 1.0] {
                    mb.push_tapered_cylinder(
                        Vec2::new(side * 5.0 * s, 1.0 * s),
                        8.5 * s,
                        16.0 * s,
                        1.0 * s,
                        1.0 * s,
                        6,
                        STUDIO_INK,
                        true,
                    );
                    mb.push_oriented_ellipsoid(
                        Vec3::new(side * 5.0 * s, 16.8 * s, 1.0 * s),
                        Vec3::splat(2.4 * s),
                        0.0,
                        0.0,
                        0.0,
                        2,
                        8,
                        Color::srgb_u8(0xFE, 0xF0, 0x8A),
                    );
                    mb.push_box(
                        Vec3::new(side * 4.0 * s, 0.6 * s, 11.1 * s),
                        Vec3::splat(2.4 * s),
                        STUDIO_INK,
                    );
                }
            }
            MaskId::BubbleMask => {}
        }
    }
    mb.build()
}

/// Строит 3D-меш пары сапог (`BootsId` — 6 видов).
pub fn build_boots_portrait_mesh(catalog: &GameCatalog, boots_id: BootsId) -> Mesh {
    let mut mb = ColorMeshBuilder::new();
    let s = SIM_TO_WORLD * 1.45;
    let bdef = catalog.boots_by_id.get(&boots_id);
    let col = bdef
        .map(|d| parse_theme_color_or(&d.color, Color::srgb_u8(0x78, 0x35, 0x0F)))
        .unwrap_or(Color::srgb_u8(0x78, 0x35, 0x0F));
    let acc = bdef
        .map(|d| parse_theme_color_or(&d.accent_color, THEME.ui.gold))
        .unwrap_or(THEME.ui.gold);

    for (idx, sx) in [-6.8 * s, 6.8 * s].into_iter().enumerate() {
        let z_off = if idx == 0 { -2.2 * s } else { 2.2 * s };
        mb.push_beveled_box(
            Vec3::new(sx, 7.0 * s, z_off - 1.5 * s),
            Vec3::new(9.2 * s, 12.0 * s, 9.6 * s),
            1.0 * s,
            col,
        );
        mb.push_beveled_box(
            Vec3::new(sx, 2.2 * s, z_off + 2.4 * s),
            Vec3::new(9.6 * s, 5.2 * s, 14.5 * s),
            1.1 * s,
            col,
        );
        mb.push_box(
            Vec3::new(sx, -0.6 * s, z_off + 2.4 * s),
            Vec3::new(10.2 * s, 2.0 * s, 15.2 * s),
            STUDIO_INK,
        );
        mb.push_beveled_box(
            Vec3::new(sx, 12.8 * s, z_off - 1.5 * s),
            Vec3::new(10.2 * s, 2.8 * s, 10.6 * s),
            0.6 * s,
            acc,
        );
        // Поперечная пряжка и мысок сапога
        mb.push_beveled_box(
            Vec3::new(sx, 5.2 * s, z_off + 3.4 * s),
            Vec3::new(9.8 * s, 2.0 * s, 2.4 * s),
            0.4 * s,
            acc,
        );
        mb.push_beveled_box(
            Vec3::new(sx, 2.0 * s, z_off + 8.6 * s),
            Vec3::new(8.6 * s, 3.8 * s, 3.2 * s),
            0.8 * s,
            mix_col(col, acc, 0.35),
        );
    }
    mb.build()
}

/// Строит 3D-меш пояса (`BeltId` — 6 видов).
pub fn build_belt_portrait_mesh(catalog: &GameCatalog, belt_id: BeltId) -> Mesh {
    let mut mb = ColorMeshBuilder::new();
    let s = SIM_TO_WORLD * 1.45;
    let bdef = catalog.belt_by_id.get(&belt_id);
    let col = bdef
        .map(|d| parse_theme_color_or(&d.color, THEME.characters.player_default_belt))
        .unwrap_or(THEME.characters.player_default_belt);
    let acc = bdef
        .map(|d| parse_theme_color_or(&d.accent_color, THEME.ui.gold))
        .unwrap_or(THEME.ui.gold);

    mb.push_ring_band(
        Vec3::ZERO,
        9.0 * s,
        12.4 * s,
        6.2 * s,
        20,
        col,
    );
    mb.push_beveled_box(
        Vec3::new(0.0, 0.0, 12.8 * s),
        Vec3::new(9.4 * s, 8.0 * s, 2.8 * s),
        0.9 * s,
        acc,
    );
    mb.push_beveled_box(
        Vec3::new(0.0, 0.0, 14.2 * s),
        Vec3::new(5.2 * s, 4.4 * s, 1.4 * s),
        0.4 * s,
        darken(col, 0.65),
    );
    for side in [-1.0_f32, 1.0] {
        mb.push_beveled_box(
            Vec3::new(side * 12.2 * s, -0.6 * s, 4.0 * s),
            Vec3::new(3.2 * s, 6.2 * s, 6.4 * s),
            0.7 * s,
            mix_col(col, acc, 0.28),
        );
    }
    mb.build()
}

/// Строит 3D-меш наплечника (`GuardId` — 12 видов).
pub fn build_guard_portrait_mesh(catalog: &GameCatalog, guard_id: GuardId) -> Mesh {
    let mut mb = ColorMeshBuilder::new();
    let s = SIM_TO_WORLD * 1.48;
    let gdef = catalog.guard_by_id.get(&guard_id);
    let col = gdef
        .map(|d| parse_theme_color_or(&d.color, THEME.ui.amber))
        .unwrap_or(THEME.ui.amber);
    let acc = gdef
        .map(|d| parse_theme_color_or(&d.accent_color, THEME.ui.gold))
        .unwrap_or(THEME.ui.gold);

    mb.push_beveled_box(
        Vec3::new(0.0, -2.0 * s, 0.0),
        Vec3::new(16.0 * s, 12.0 * s, 15.0 * s),
        1.8 * s,
        col,
    );
    mb.push_beveled_box(
        Vec3::new(0.0, 4.2 * s, 0.0),
        Vec3::new(13.6 * s, 4.2 * s, 13.0 * s),
        1.0 * s,
        acc,
    );
    mb.push_beveled_box(
        Vec3::new(0.0, -2.0 * s, 7.6 * s),
        Vec3::new(8.2 * s, 6.8 * s, 2.0 * s),
        0.7 * s,
        acc,
    );
    if matches!(
        guard_id,
        GuardId::CrimsonGuard
            | GuardId::CobaltGuard
            | GuardId::PetalLeftGuard
            | GuardId::GummyRightGuard
    ) {
        mb.push_tapered_cylinder(
            Vec2::new(0.0, 0.0),
            6.0 * s,
            15.5 * s,
            3.6 * s,
            0.4 * s,
            8,
            acc,
            true,
        );
    }
    mb.build()
}

/// Строит 3D-меш инвентарного предмета (`ItemId` — все 36 предметов: яйца, желе, плоды, колбы, кубики, билеты, драйвы).
pub fn build_item_portrait_mesh(catalog: &GameCatalog, item_id: ItemId) -> Mesh {
    let mut mb = ColorMeshBuilder::new();
    let s = SIM_TO_WORLD * 1.55;
    let def = catalog.equipment.unified_item_defs.get(&item_id);
    let col = def
        .map(|d| parse_theme_color_or(&d.color, THEME.ui.gold))
        .unwrap_or(THEME.ui.gold);

    match item_id {
        ItemId::BasicEgg
        | ItemId::SilverEgg
        | ItemId::GoldEgg
        | ItemId::DiamondEgg
        | ItemId::MythicEgg => {
            let accent = match item_id {
                ItemId::BasicEgg => Color::srgb_u8(0xE2, 0xE8, 0xF0),
                ItemId::SilverEgg => Color::srgb_u8(0xF8, 0xFA, 0xFC),
                ItemId::GoldEgg => Color::srgb_u8(0xFE, 0xF0, 0x8A),
                ItemId::DiamondEgg => THEME.characters.crystal_cyan,
                ItemId::MythicEgg => Color::srgb_u8(0xF5, 0xD0, 0xFE),
                _ => Color::WHITE,
            };
            mb.push_oriented_ellipsoid(
                Vec3::ZERO,
                Vec3::new(11.0 * s, 14.5 * s, 11.0 * s),
                0.0,
                0.0,
                0.0,
                6,
                18,
                col,
            );
            mb.push_ring_band(
                Vec3::new(0.0, -1.5 * s, 0.0),
                9.8 * s,
                11.6 * s,
                3.2 * s,
                16,
                accent,
            );
            if matches!(item_id, ItemId::DiamondEgg | ItemId::MythicEgg) {
                for a_idx in 0..4usize {
                    let a = (a_idx as f32) * std::f32::consts::FRAC_PI_2;
                    mb.push_faceted_gem(
                        Vec3::new(a.cos() * 10.6 * s, 4.5 * s, a.sin() * 10.6 * s),
                        2.6 * s,
                        4.2 * s,
                        5,
                        Color::WHITE,
                        accent,
                    );
                }
            }
        }
        ItemId::RoyalJelly | ItemId::StarJelly => {
            let is_star = item_id == ItemId::StarJelly;
            let jar_col = if is_star {
                Color::srgb_u8(0x22, 0xD3, 0xEE)
            } else {
                col
            };
            mb.push_tapered_cylinder(
                Vec2::ZERO,
                -10.0 * s,
                7.0 * s,
                10.5 * s,
                10.2 * s,
                16,
                jar_col,
                true,
            );
            mb.push_ring_band(
                Vec3::new(0.0, -1.5 * s, 0.0),
                10.0 * s,
                11.0 * s,
                4.2 * s,
                16,
                Color::srgb_u8(0xFF, 0xFB, 0xEB),
            );
            mb.push_tapered_cylinder(
                Vec2::ZERO,
                7.0 * s,
                12.0 * s,
                9.2 * s,
                9.2 * s,
                16,
                if is_star {
                    THEME.ui.gold
                } else {
                    Color::srgb_u8(0xE2, 0xE8, 0xF0)
                },
                true,
            );
            if is_star {
                mb.push_star_prism(
                    Vec3::new(0.0, -1.5 * s, 10.8 * s),
                    5,
                    4.8 * s,
                    2.1 * s,
                    1.6 * s,
                    0.0,
                    THEME.ui.gold,
                    THEME.characters.brass_trim,
                );
            }
        }
        ItemId::Strawberry | ItemId::Blueberry => {
            let is_berry = item_id == ItemId::Strawberry;
            let radii = if is_berry {
                Vec3::new(10.5 * s, 12.2 * s, 10.5 * s)
            } else {
                Vec3::splat(11.4 * s)
            };
            mb.push_oriented_ellipsoid(Vec3::new(0.0, -1.0 * s, 0.0), radii, 0.0, 0.0, 0.0, 5, 16, col);
            if is_berry {
                // Характерные золотистые зёрнышки клубники на видимых гранях
                for &(ang, y_off) in &[
                    (0.35_f32, 3.2 * s),
                    (1.20, 0.8 * s),
                    (2.05, 3.5 * s),
                    (-0.45, -2.5 * s),
                    (0.75, -5.0 * s),
                    (1.65, -3.5 * s),
                ] {
                    let r_ring = if y_off.abs() > 3.0 * s { 8.4 * s } else { 9.9 * s };
                    mb.push_oriented_ellipsoid(
                        Vec3::new(ang.cos() * r_ring, -1.0 * s + y_off, ang.sin() * r_ring),
                        Vec3::splat(1.1 * s),
                        0.0,
                        0.0,
                        0.0,
                        2,
                        6,
                        Color::srgb_u8(0xFE, 0xF0, 0x8A),
                    );
                }
            }
            for i in 0..5usize {
                let a = (i as f32) * std::f32::consts::TAU / 5.0;
                mb.push_petal_blade(
                    Vec3::new(0.0, 10.4 * s, 0.0),
                    a,
                    8.5 * s,
                    3.6 * s,
                    1.5 * s,
                    -0.8 * s,
                    Color::srgb_u8(0x16, 0xA3, 0x4A),
                    Color::srgb_u8(0x4A, 0xDE, 0x80),
                );
            }
            mb.push_tapered_cylinder(
                Vec2::ZERO,
                10.2 * s,
                14.5 * s,
                1.4 * s,
                1.1 * s,
                6,
                Color::srgb_u8(0x15, 0x80, 0x3D),
                true,
            );
        }
        ItemId::Pineapple => {
            mb.push_oriented_ellipsoid(
                Vec3::new(0.0, -3.0 * s, 0.0),
                Vec3::new(9.6 * s, 12.5 * s, 9.6 * s),
                0.0,
                0.0,
                0.0,
                5,
                14,
                col,
            );
            for y_off in [-6.5 * s, -2.5 * s, 1.5 * s] {
                mb.push_ring_band(
                    Vec3::new(0.0, y_off, 0.0),
                    8.8 * s,
                    10.0 * s,
                    1.2 * s,
                    12,
                    darken(col, 0.78),
                );
            }
            for i in 0..6usize {
                let a = (i as f32) * std::f32::consts::TAU / 6.0;
                mb.push_petal_blade(
                    Vec3::new(0.0, 9.0 * s, 0.0),
                    a,
                    9.0 * s,
                    3.2 * s,
                    5.5 * s,
                    1.5 * s,
                    Color::srgb_u8(0x16, 0xA3, 0x4A),
                    Color::srgb_u8(0x4A, 0xDE, 0x80),
                );
            }
        }
        ItemId::SunflowerSeed => {
            // Тёмно-графитовая пухлая каплевидная оболочка семечки с бежевыми продольными полосками
            mb.push_oriented_ellipsoid(
                Vec3::new(0.0, -3.6 * s, 0.0),
                Vec3::new(7.4 * s, 8.6 * s, 5.2 * s),
                0.0,
                0.0,
                0.0,
                5,
                16,
                Color::srgb_u8(0x1E, 0x29, 0x3B),
            );
            mb.push_tapered_cylinder(
                Vec2::ZERO,
                -2.0 * s,
                12.8 * s,
                7.0 * s,
                1.6 * s,
                14,
                Color::srgb_u8(0x1E, 0x29, 0x3B),
                true,
            );
            // Три кремовые продольные полоски на скорлупе + светлый кончик
            for x_off in [-3.2 * s, 0.0, 3.2 * s] {
                mb.push_capsule_segment(
                    Vec3::new(x_off, -9.2 * s, 4.4 * s - x_off.abs() * 0.25),
                    Vec3::new(x_off * 0.35, 10.6 * s, 1.8 * s),
                    1.15 * s,
                    0.55 * s,
                    8,
                    col,
                );
                mb.push_capsule_segment(
                    Vec3::new(x_off, -9.2 * s, -(4.4 * s - x_off.abs() * 0.25)),
                    Vec3::new(x_off * 0.35, 10.6 * s, -1.8 * s),
                    1.15 * s,
                    0.55 * s,
                    8,
                    col,
                );
            }
            mb.push_oriented_ellipsoid(
                Vec3::new(0.0, 12.2 * s, 0.0),
                Vec3::new(2.0 * s, 2.2 * s, 1.8 * s),
                0.0,
                0.0,
                0.0,
                3,
                10,
                mix_col(col, Color::WHITE, 0.45),
            );
        }
        ItemId::Treat | ItemId::StarTreat => {
            let is_star = item_id == ItemId::StarTreat;
            let body_c = if is_star {
                THEME.ui.gold
            } else {
                mix_col(THEME.ui.amber_warm, THEME.characters.leather_light, 0.35)
            };
            mb.push_beveled_box(
                Vec3::ZERO,
                Vec3::new(18.0 * s, 7.6 * s, 9.0 * s),
                1.6 * s,
                body_c,
            );
            for sx in [-8.5 * s, 8.5 * s] {
                for sz in [-4.0 * s, 4.0 * s] {
                    mb.push_oriented_ellipsoid(
                        Vec3::new(sx, 0.0, sz),
                        Vec3::splat(4.0 * s),
                        0.0,
                        0.0,
                        0.0,
                        3,
                        10,
                        body_c,
                    );
                }
            }
            if is_star {
                mb.push_star_prism(
                    Vec3::new(0.0, 4.8 * s, 0.0),
                    5,
                    6.8 * s,
                    3.0 * s,
                    2.6 * s,
                    0.0,
                    Color::srgb_u8(0xFE, 0xF0, 0x8A),
                    THEME.characters.brass_trim,
                );
            }
        }
        ItemId::Stinger => {
            // Острый полосатый шип с золотой гардой, тёмной рукоятью и гранёным навершием
            mb.push_tapered_cylinder(
                Vec2::ZERO,
                -7.2 * s,
                13.5 * s,
                5.8 * s,
                0.45 * s,
                12,
                col,
                true,
            );
            for (y_band, r_in, r_out) in [(-1.5 * s, 3.8 * s, 5.2 * s), (3.6 * s, 2.5 * s, 3.9 * s)] {
                mb.push_ring_band(
                    Vec3::new(0.0, y_band, 0.0),
                    r_in,
                    r_out,
                    1.6 * s,
                    12,
                    mix_col(col, Color::WHITE, 0.30),
                );
            }
            mb.push_ring_band(
                Vec3::new(0.0, -7.2 * s, 0.0),
                5.6 * s,
                7.6 * s,
                2.4 * s,
                12,
                THEME.ui.gold,
            );
            mb.push_tapered_cylinder(
                Vec2::ZERO,
                -12.5 * s,
                -7.2 * s,
                2.8 * s,
                3.6 * s,
                10,
                STUDIO_INK,
                true,
            );
            mb.push_faceted_gem(
                Vec3::new(0.0, -13.2 * s, 0.0),
                3.4 * s,
                2.8 * s,
                6,
                THEME.ui.gold,
                Color::srgb_u8(0xFE, 0xF0, 0x8A),
            );
        }
        ItemId::MoonCharm => {
            mb.push_torus_arc(
                Vec3::ZERO,
                9.8 * s,
                3.7 * s,
                -1.45,
                1.45,
                16,
                10,
                0.0,
                std::f32::consts::FRAC_PI_2,
                0.0,
                col,
            );
            mb.push_faceted_gem(
                Vec3::new(-3.4 * s, 0.0, 0.0),
                3.8 * s,
                6.4 * s,
                6,
                Color::WHITE,
                THEME.characters.crystal_cyan,
            );
            mb.push_star_prism(
                Vec3::new(-7.6 * s, 7.2 * s, 1.4 * s),
                5,
                3.4 * s,
                1.5 * s,
                1.6 * s,
                0.25,
                Color::srgb_u8(0xFE, 0xF0, 0x8A),
                THEME.ui.gold,
            );
            mb.push_star_prism(
                Vec3::new(-7.4 * s, -7.0 * s, 1.4 * s),
                5,
                2.8 * s,
                1.2 * s,
                1.4 * s,
                -0.25,
                THEME.characters.crystal_cyan,
                Color::WHITE,
            );
        }
        ItemId::Gumdrops => {
            mb.push_dome(
                Vec3::new(0.0, -8.0 * s, 0.0),
                Vec3::new(11.2 * s, 16.5 * s, 11.2 * s),
                0.0,
                0.0,
                0.0,
                6,
                18,
                col,
            );
            mb.push_tapered_cylinder(
                Vec2::ZERO,
                -9.5 * s,
                -7.2 * s,
                11.8 * s,
                11.8 * s,
                18,
                mix_col(col, Color::WHITE, 0.42),
                true,
            );
            // Искристые сахарные кристаллы по куполу мармеладки
            for (sx, sy, sz) in [
                (-5.6 * s, -2.5 * s, 7.6 * s),
                (5.2 * s, -1.8 * s, 7.8 * s),
                (0.2 * s, 4.8 * s, 6.2 * s),
                (-6.2 * s, 2.2 * s, 3.8 * s),
                (6.0 * s, 2.6 * s, 3.6 * s),
                (-2.4 * s, -4.6 * s, 9.2 * s),
                (2.8 * s, 6.8 * s, 2.6 * s),
                (-2.2 * s, 7.2 * s, -2.2 * s),
            ] {
                mb.push_faceted_gem(
                    Vec3::new(sx, sy, sz),
                    1.35 * s,
                    1.35 * s,
                    5,
                    Color::WHITE,
                    mix_col(col, Color::WHITE, 0.72),
                );
            }
        }
        ItemId::MagicBean => {
            mb.push_oriented_ellipsoid(
                Vec3::new(0.0, -2.5 * s, 0.0),
                Vec3::new(9.5 * s, 11.2 * s, 8.2 * s),
                0.0,
                0.0,
                0.28,
                5,
                16,
                col,
            );
            mb.push_petal_blade(
                Vec3::new(1.0 * s, 8.8 * s, 0.0),
                0.5,
                9.2 * s,
                4.2 * s,
                4.0 * s,
                1.2 * s,
                Color::srgb_u8(0x22, 0xC5, 0x5E),
                Color::srgb_u8(0x86, 0xEF, 0xAC),
            );
        }
        ItemId::CloudVial => {
            mb.push_tapered_cylinder(
                Vec2::ZERO,
                -10.5 * s,
                5.5 * s,
                9.6 * s,
                8.8 * s,
                16,
                mix_col(col, Color::srgb_u8(0xBA, 0xE6, 0xFD), 0.45),
                true,
            );
            mb.push_tapered_cylinder(
                Vec2::ZERO,
                5.5 * s,
                11.2 * s,
                5.0 * s,
                5.4 * s,
                12,
                THEME.characters.leather_light,
                true,
            );
            mb.push_oriented_ellipsoid(
                Vec3::new(0.0, -1.5 * s, 7.6 * s),
                Vec3::new(6.8 * s, 4.2 * s, 3.8 * s),
                0.0,
                0.0,
                0.0,
                3,
                10,
                Color::WHITE,
            );
        }
        ItemId::TropicalDrink | ItemId::SuperSmoothie => {
            let cup_c = col;
            mb.push_tapered_cylinder(
                Vec2::ZERO,
                -11.0 * s,
                6.5 * s,
                7.2 * s,
                9.4 * s,
                16,
                cup_c,
                true,
            );
            mb.push_dome(
                Vec3::new(0.0, 6.2 * s, 0.0),
                Vec3::new(9.6 * s, 5.4 * s, 9.6 * s),
                0.0,
                0.0,
                0.0,
                4,
                14,
                Color::WHITE,
            );
            mb.push_capsule_segment(
                Vec3::new(3.2 * s, 6.0 * s, 0.0),
                Vec3::new(7.5 * s, 16.5 * s, 2.0 * s),
                1.3 * s,
                1.2 * s,
                8,
                if item_id == ItemId::SuperSmoothie {
                    THEME.characters.crystal_cyan
                } else {
                    Color::srgb_u8(0xEF, 0x44, 0x44)
                },
            );
        }
        ItemId::MicroConverter => {
            mb.push_beveled_box(
                Vec3::ZERO,
                Vec3::new(15.2 * s, 18.2 * s, 11.8 * s),
                2.0 * s,
                Color::srgb_u8(0xF8, 0xFA, 0xFC),
            );
            // Боковые рёбра радиатора
            for side in [-1.0_f32, 1.0] {
                for ry in [-4.5 * s, 0.0, 4.5 * s] {
                    mb.push_beveled_box(
                        Vec3::new(side * 7.8 * s, ry, 0.0),
                        Vec3::new(1.4 * s, 2.2 * s, 7.6 * s),
                        0.4 * s,
                        Color::srgb_u8(0x94, 0xA3, 0xB8),
                    );
                }
            }
            // Золотой ободок и циферблат конвертера с циановым ядром
            mb.push_ring_band(
                Vec3::new(0.0, 1.2 * s, 6.0 * s),
                4.2 * s,
                5.8 * s,
                1.8 * s,
                14,
                THEME.ui.gold,
            );
            mb.push_oriented_ellipsoid(
                Vec3::new(0.0, 1.2 * s, 6.0 * s),
                Vec3::new(4.2 * s, 4.2 * s, 1.2 * s),
                0.0,
                0.0,
                0.0,
                3,
                12,
                STUDIO_INK,
            );
            mb.push_faceted_gem(
                Vec3::new(0.0, 1.2 * s, 6.8 * s),
                2.4 * s,
                1.8 * s,
                6,
                THEME.characters.crystal_cyan,
                Color::WHITE,
            );
            // Верхнее сопло с энергетическим кольцом
            mb.push_tapered_cylinder(
                Vec2::ZERO,
                8.8 * s,
                13.8 * s,
                3.6 * s,
                2.6 * s,
                12,
                THEME.characters.brass_trim,
                true,
            );
            mb.push_ring_band(
                Vec3::new(0.0, 11.4 * s, 0.0),
                3.2 * s,
                4.2 * s,
                1.3 * s,
                12,
                THEME.characters.crystal_cyan,
            );
        }
        ItemId::FieldDice | ItemId::SmoothDice | ItemId::LoadedDice => {
            mb.push_beveled_box(
                Vec3::ZERO,
                Vec3::splat(18.0 * s),
                2.2 * s,
                col,
            );
            let pip_col = if item_id == ItemId::LoadedDice {
                THEME.ui.gold
            } else {
                STUDIO_INK
            };
            for (px, py) in [(-4.4 * s, 4.4 * s), (0.0, 0.0), (4.4 * s, -4.4 * s)] {
                mb.push_oriented_ellipsoid(
                    Vec3::new(px, py, 9.2 * s),
                    Vec3::new(2.0 * s, 2.0 * s, 0.8 * s),
                    0.0,
                    0.0,
                    0.0,
                    2,
                    8,
                    pip_col,
                );
            }
            for (px, pz) in [(-4.2 * s, 4.2 * s), (4.2 * s, -4.2 * s)] {
                mb.push_oriented_ellipsoid(
                    Vec3::new(px, 9.2 * s, pz),
                    Vec3::new(2.0 * s, 0.8 * s, 2.0 * s),
                    0.0,
                    0.0,
                    0.0,
                    2,
                    8,
                    pip_col,
                );
            }
            // Грань +X (4 точки), видимая в ракурсе 3/4
            for (py, pz) in [
                (-4.2 * s, -4.2 * s),
                (4.2 * s, -4.2 * s),
                (-4.2 * s, 4.2 * s),
                (4.2 * s, 4.2 * s),
            ] {
                mb.push_oriented_ellipsoid(
                    Vec3::new(9.2 * s, py, pz),
                    Vec3::new(0.8 * s, 1.9 * s, 1.9 * s),
                    0.0,
                    0.0,
                    0.0,
                    2,
                    8,
                    pip_col,
                );
            }
        }
        ItemId::Oil
        | ItemId::Enzymes
        | ItemId::RedExtract
        | ItemId::BlueExtract
        | ItemId::Glue
        | ItemId::Glitter => {
            mb.push_oriented_ellipsoid(
                Vec3::new(0.0, -3.5 * s, 0.0),
                Vec3::new(10.5 * s, 10.2 * s, 10.5 * s),
                0.0,
                0.0,
                0.0,
                5,
                16,
                col,
            );
            mb.push_tapered_cylinder(
                Vec2::ZERO,
                5.5 * s,
                11.0 * s,
                4.2 * s,
                4.8 * s,
                12,
                mix_col(col, Color::WHITE, 0.30),
                true,
            );
            mb.push_tapered_cylinder(
                Vec2::ZERO,
                10.5 * s,
                14.5 * s,
                3.6 * s,
                3.9 * s,
                10,
                THEME.characters.leather_light,
                true,
            );
            mb.push_ring_band(
                Vec3::new(0.0, -3.5 * s, 0.0),
                10.0 * s,
                11.0 * s,
                2.6 * s,
                16,
                THEME.characters.brass_trim,
            );
        }
        ItemId::RoboPass | ItemId::AntPass => {
            let holo_col = if item_id == ItemId::RoboPass {
                THEME.characters.crystal_cyan
            } else {
                THEME.ui.gold
            };
            mb.push_beveled_box(
                Vec3::ZERO,
                Vec3::new(20.6 * s, 13.0 * s, 3.0 * s),
                1.1 * s,
                col,
            );
            mb.push_beveled_box(
                Vec3::new(-3.2 * s, 0.4 * s, 1.6 * s),
                Vec3::new(9.6 * s, 7.2 * s, 1.0 * s),
                0.6 * s,
                THEME.ui.cream_text,
            );
            mb.push_beveled_box(
                Vec3::new(6.2 * s, 0.0, 1.6 * s),
                Vec3::new(4.0 * s, 9.2 * s, 1.2 * s),
                0.5 * s,
                STUDIO_INK,
            );
            mb.push_faceted_gem(
                Vec3::new(-3.2 * s, 0.4 * s, 2.2 * s),
                2.8 * s,
                1.8 * s,
                6,
                holo_col,
                Color::WHITE,
            );
            mb.push_ring_band(
                Vec3::new(-8.0 * s, 4.4 * s, 1.6 * s),
                0.9 * s,
                1.6 * s,
                1.2 * s,
                10,
                THEME.ui.gold,
            );
        }
        ItemId::RedDrive | ItemId::BlueDrive | ItemId::WhiteDrive | ItemId::GlitchedDrive => {
            let core = if item_id == ItemId::GlitchedDrive {
                THEME.characters.crystal_cyan
            } else {
                col
            };
            mb.push_beveled_box(
                Vec3::ZERO,
                Vec3::new(17.5 * s, 17.5 * s, 5.2 * s),
                1.6 * s,
                Color::srgb_u8(0x1E, 0x29, 0x3B),
            );
            mb.push_ring_band(
                Vec3::new(0.0, 0.0, 2.8 * s),
                4.2 * s,
                6.4 * s,
                1.6 * s,
                14,
                core,
            );
            mb.push_faceted_gem(
                Vec3::new(0.0, 0.0, 3.4 * s),
                3.4 * s,
                4.2 * s,
                6,
                Color::WHITE,
                core,
            );
            if item_id == ItemId::GlitchedDrive {
                mb.push_beveled_box(
                    Vec3::new(7.5 * s, 4.5 * s, 2.8 * s),
                    Vec3::new(8.2 * s, 2.8 * s, 2.6 * s),
                    0.4 * s,
                    Color::srgb_u8(0xEC, 0x48, 0x99),
                );
                mb.push_beveled_box(
                    Vec3::new(-7.5 * s, -4.2 * s, 2.8 * s),
                    Vec3::new(7.4 * s, 2.6 * s, 2.6 * s),
                    0.4 * s,
                    THEME.characters.crystal_cyan,
                );
            }
            for pin_x in [-3.4 * s, 0.0, 3.4 * s] {
                mb.push_beveled_box(
                    Vec3::new(pin_x, -10.0 * s, 0.0),
                    Vec3::new(2.2 * s, 3.2 * s, 3.6 * s),
                    0.35 * s,
                    THEME.characters.brass_trim,
                );
            }
        }
    }

    mb.build()
}

/// Строит 3D-меш амулета босса / челленджа (`AmuletKind` — все 7 видов).
pub fn build_amulet_portrait_mesh(catalog: &GameCatalog, kind: AmuletKind) -> Mesh {
    let mut mb = ColorMeshBuilder::new();
    let s = SIM_TO_WORLD * 1.55;
    let meta = catalog.amulets.amulet_meta.get(&kind);
    let col = meta
        .map(|m| parse_theme_color_or(&m.color, THEME.ui.gold))
        .unwrap_or(THEME.ui.gold);
    let acc = meta
        .map(|m| parse_theme_color_or(&m.accent_color, Color::WHITE))
        .unwrap_or(Color::WHITE);

    // Восьмиугольный базовый медальон амулета с золотистым/тематическим ободком
    mb.push_tapered_cylinder(
        Vec2::ZERO,
        -2.0 * s,
        2.0 * s,
        12.4 * s,
        12.4 * s,
        8,
        darken(col, 0.52),
        true,
    );
    mb.push_ring_band(
        Vec3::new(0.0, 1.8 * s, 0.0),
        9.4 * s,
        12.6 * s,
        2.2 * s,
        8,
        acc,
    );
    mb.push_tapered_cylinder(
        Vec2::ZERO,
        1.4 * s,
        2.6 * s,
        9.6 * s,
        9.6 * s,
        8,
        col,
        true,
    );
    // Ушко подвески сверху
    mb.push_ring_band(
        Vec3::new(0.0, 2.2 * s, -13.2 * s),
        2.2 * s,
        4.0 * s,
        1.8 * s,
        10,
        acc,
    );

    match kind {
        AmuletKind::Star => {
            mb.push_star_prism(
                Vec3::new(0.0, 3.8 * s, 0.0),
                5,
                8.2 * s,
                3.6 * s,
                2.2 * s,
                0.0,
                THEME.ui.gold,
                acc,
            );
            mb.push_faceted_gem(
                Vec3::new(0.0, 5.4 * s, 0.0),
                3.0 * s,
                3.6 * s,
                6,
                Color::WHITE,
                THEME.characters.crystal_cyan,
            );
        }
        AmuletKind::Moon => {
            mb.push_torus_arc(
                Vec3::new(0.0, 3.6 * s, 0.0),
                6.8 * s,
                2.4 * s,
                -1.35,
                1.35,
                12,
                8,
                std::f32::consts::FRAC_PI_2,
                0.0,
                0.0,
                Color::srgb_u8(0xFE, 0xF0, 0x8A),
            );
            mb.push_faceted_gem(
                Vec3::new(3.6 * s, 4.2 * s, 0.0),
                2.6 * s,
                3.8 * s,
                6,
                Color::WHITE,
                acc,
            );
        }
        AmuletKind::KingBeetle => {
            mb.push_oriented_ellipsoid(
                Vec3::new(0.0, 3.6 * s, 0.5 * s),
                Vec3::new(6.8 * s, 3.2 * s, 7.6 * s),
                0.0,
                0.0,
                0.0,
                4,
                12,
                Color::srgb_u8(0x1D, 0x4E, 0xD8),
            );
            for side in [-1.0_f32, 1.0] {
                mb.push_capsule_segment(
                    Vec3::new(side * 3.0 * s, 3.8 * s, -5.0 * s),
                    Vec3::new(side * 5.8 * s, 5.4 * s, -11.0 * s),
                    1.6 * s,
                    0.5 * s,
                    6,
                    THEME.characters.king_beetle_gold,
                );
            }
            mb.push_faceted_gem(
                Vec3::new(0.0, 5.6 * s, 0.5 * s),
                2.6 * s,
                3.0 * s,
                5,
                Color::WHITE,
                THEME.characters.king_beetle_gold,
            );
        }
        AmuletKind::StickBug => {
            for a in [0.5_f32, -0.5] {
                mb.push_capsule_segment(
                    Vec3::new(a.cos() * -7.5 * s, 3.6 * s, a.sin() * -7.5 * s),
                    Vec3::new(a.cos() * 7.5 * s, 3.6 * s, a.sin() * 7.5 * s),
                    1.5 * s,
                    1.5 * s,
                    6,
                    Color::srgb_u8(0x84, 0xCC, 0x16),
                );
            }
            mb.push_faceted_gem(
                Vec3::new(0.0, 4.6 * s, 0.0),
                3.2 * s,
                4.2 * s,
                6,
                Color::srgb_u8(0xBB, 0xF7, 0xD0),
                acc,
            );
        }
        AmuletKind::Cog => {
            for i in 0..8usize {
                let a = (i as f32) * std::f32::consts::TAU / 8.0;
                mb.push_beveled_box(
                    Vec3::new(a.cos() * 12.5 * s, 1.4 * s, a.sin() * 12.5 * s),
                    Vec3::new(3.2 * s, 3.4 * s, 3.2 * s),
                    0.5 * s,
                    acc,
                );
            }
            mb.push_ring_band(
                Vec3::new(0.0, 3.6 * s, 0.0),
                4.6 * s,
                7.6 * s,
                2.2 * s,
                12,
                THEME.characters.crystal_cyan,
            );
            mb.push_faceted_gem(
                Vec3::new(0.0, 4.4 * s, 0.0),
                3.2 * s,
                3.8 * s,
                6,
                Color::WHITE,
                THEME.characters.crystal_cyan,
            );
        }
        AmuletKind::Ant => {
            for (z_off, rx) in [(-4.0 * s, 3.4 * s), (0.5 * s, 2.8 * s), (5.0 * s, 4.4 * s)] {
                mb.push_oriented_ellipsoid(
                    Vec3::new(0.0, 3.6 * s, z_off),
                    Vec3::new(rx, 2.8 * s, rx * 1.1),
                    0.0,
                    0.0,
                    0.0,
                    3,
                    10,
                    Color::srgb_u8(0xEA, 0x58, 0x0C),
                );
            }
            mb.push_faceted_gem(
                Vec3::new(0.0, 5.4 * s, 5.0 * s),
                2.2 * s,
                2.6 * s,
                5,
                Color::WHITE,
                acc,
            );
        }
        AmuletKind::Shell => {
            for i in 0..5usize {
                let a = -0.8 + (i as f32) * 0.4;
                mb.push_petal_blade(
                    Vec3::new(0.0, 3.2 * s, 4.0 * s),
                    a - std::f32::consts::FRAC_PI_2,
                    10.5 * s,
                    3.0 * s,
                    2.6 * s,
                    -0.5 * s,
                    col,
                    acc,
                );
            }
            mb.push_oriented_ellipsoid(
                Vec3::new(0.0, 4.4 * s, 2.5 * s),
                Vec3::splat(3.4 * s),
                0.0,
                0.0,
                0.0,
                4,
                12,
                Color::srgb_u8(0xF8, 0xFA, 0xFC),
            );
        }
    }

    mb.build()
}

/// Строит 3D-меш золотого горшочка мёда с деревянной медовой палочкой для HUD/Магазина.
pub fn build_honey_pot_portrait_mesh() -> Mesh {
    let mut mb = ColorMeshBuilder::new();
    let s = SIM_TO_WORLD * 1.55;
    mb.push_oriented_ellipsoid(
        Vec3::new(0.0, -3.2 * s, 0.0),
        Vec3::new(12.2 * s, 10.2 * s, 12.2 * s),
        0.0,
        0.0,
        0.0,
        5,
        18,
        THEME.characters.leather_light,
    );
    mb.push_ring_band(
        Vec3::new(0.0, 5.6 * s, 0.0),
        8.2 * s,
        10.8 * s,
        3.0 * s,
        16,
        THEME.characters.brass_trim,
    );
    mb.push_tapered_cylinder(
        Vec2::ZERO,
        5.5 * s,
        7.8 * s,
        9.4 * s,
        9.4 * s,
        16,
        THEME.world.hive_honey,
        true,
    );
    mb.push_oriented_ellipsoid(
        Vec3::new(0.0, 8.8 * s, 0.0),
        Vec3::new(6.8 * s, 2.8 * s, 6.8 * s),
        0.0,
        0.0,
        0.0,
        3,
        12,
        THEME.ui.gold,
    );
    // Две золотые капли мёда, стекающие по краям горшочка
    mb.push_capsule_segment(
        Vec3::new(8.2 * s, 5.5 * s, 6.2 * s),
        Vec3::new(9.4 * s, -0.4 * s, 7.0 * s),
        2.1 * s,
        1.4 * s,
        8,
        THEME.ui.gold,
    );
    mb.push_capsule_segment(
        Vec3::new(-6.4 * s, 5.6 * s, 8.0 * s),
        Vec3::new(-7.4 * s, 1.4 * s, 9.2 * s),
        1.7 * s,
        1.1 * s,
        8,
        THEME.world.hive_honey,
    );
    // Деревянная медовая палочка (dipper) со ступенчатой головкой
    mb.push_capsule_segment(
        Vec3::new(-1.0 * s, 7.0 * s, 0.0),
        Vec3::new(9.5 * s, 16.5 * s, -2.5 * s),
        1.4 * s,
        1.2 * s,
        8,
        Color::srgb_u8(0xD9, 0x77, 0x06),
    );
    for (step, rad_out) in [(-0.2_f32, 3.4 * s), (0.6, 4.0 * s), (1.4, 3.3 * s)] {
        mb.push_ring_band(
            Vec3::new((0.4 + step * 0.9) * s, (8.2 + step * 1.1) * s, (-0.3 - step * 0.3) * s),
            2.2 * s,
            rad_out,
            1.4 * s,
            12,
            THEME.ui.gold,
        );
    }
    mb.build()
}

/// Строит 3D-меш золотого билета (Ticket) с рельефной рамкой и перфорацией для HUD/Значков/Магазина.
pub fn build_ticket_portrait_mesh() -> Mesh {
    let mut mb = ColorMeshBuilder::new();
    let s = SIM_TO_WORLD * 1.55;
    mb.push_beveled_box(
        Vec3::ZERO,
        Vec3::new(21.0 * s, 12.8 * s, 2.8 * s),
        1.0 * s,
        THEME.ui.gold,
    );
    mb.push_beveled_box(
        Vec3::ZERO,
        Vec3::new(16.2 * s, 8.8 * s, 3.2 * s),
        0.7 * s,
        Color::srgb_u8(0xB4, 0x53, 0x09),
    );
    for side in [-1.0_f32, 1.0] {
        for py in [-3.4 * s, 0.0, 3.4 * s] {
            mb.push_oriented_ellipsoid(
                Vec3::new(side * 9.8 * s, py, 1.5 * s),
                Vec3::splat(1.1 * s),
                0.0,
                0.0,
                0.0,
                2,
                6,
                Color::srgb_u8(0xFE, 0xF0, 0x8A),
            );
        }
    }
    mb.push_star_prism(
        Vec3::new(0.0, 0.0, 2.0 * s),
        5,
        4.6 * s,
        2.1 * s,
        1.4 * s,
        0.0,
        Color::srgb_u8(0xFE, 0xF0, 0x8A),
        THEME.characters.brass_trim,
    );
    mb.build()
}

fn build_mesh_for_key(catalog: &GameCatalog, key: PortraitKey) -> Mesh {
    match key {
        PortraitKey::Bee(species_id, gifted) => {
            if let Some(sp) = catalog.bee_species.get(&species_id) {
                build_bee_body_mesh(sp, gifted)
            } else {
                Cuboid::new(0.8, 0.6, 0.6).into()
            }
        }
        PortraitKey::Tool(id) => build_equipped_tool_mesh(catalog, id),
        PortraitKey::Backpack(id) => build_backpack_shell_mesh(catalog, id),
        PortraitKey::Mask(id) => build_mask_portrait_mesh(catalog, id),
        PortraitKey::Boots(id) => build_boots_portrait_mesh(catalog, id),
        PortraitKey::Belt(id) => build_belt_portrait_mesh(catalog, id),
        PortraitKey::Guard(id) => build_guard_portrait_mesh(catalog, id),
        PortraitKey::Sprinkler(id) => build_sprinkler_body_mesh(catalog, id),
        PortraitKey::Amulet(kind) => build_amulet_portrait_mesh(catalog, kind),
        PortraitKey::Item(id) => build_item_portrait_mesh(catalog, id),
        PortraitKey::Mob(kind) => {
            let fill = catalog
                .entities
                .mobs
                .get(&kind)
                .map(|m| parse_theme_color_or(&m.body_color, THEME.ui.amber_warm))
                .unwrap_or(THEME.ui.amber_warm);
            build_mob_mesh(kind, fill)
        }
        PortraitKey::Boss(kind) => build_boss_mesh(catalog, kind, 1, false),
        PortraitKey::HoneyPot => build_honey_pot_portrait_mesh(),
        PortraitKey::Ticket => build_ticket_portrait_mesh(),
    }
}

fn allocate_portrait_target_image(images: &mut Assets<Image>) -> Handle<Image> {
    let mut img = Image::new_target_texture(
        PORTRAIT_SIZE_PX,
        PORTRAIT_SIZE_PX,
        TextureFormat::Rgba8Unorm,
        Some(TextureFormat::Rgba8UnormSrgb),
    );
    img.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor::linear());
    images.add(img)
}

fn setup_studio_portraits_system(
    mut commands: Commands,
    sim: Res<SimEngineResource>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut cache: ResMut<StudioPortraitCache>,
    mut queue: ResMut<StudioRenderQueue>,
) {
    let catalog = sim.engine.catalog();
    let shared = StudioSharedMaterials {
        opaque: materials.add(StandardMaterial {
            base_color: Color::WHITE,
            perceptual_roughness: 0.42,
            metallic: 0.08,
            ..default()
        }),
        wing: materials.add(StandardMaterial {
            base_color: Color::srgba(1.0, 1.0, 1.0, 0.88),
            alpha_mode: AlphaMode::Blend,
            perceptual_roughness: 0.25,
            cull_mode: None,
            ..default()
        }),
        wing_mesh: meshes.add(build_bee_wing_mesh()),
    };

    let all_layers = RenderLayers::layer(STUDIO_LAYERS[0])
        .with(STUDIO_LAYERS[1])
        .with(STUDIO_LAYERS[2]);

    // Ключевой студийный свет спереди-справа-сверху + холодный контровой + тёплый золотистый рим-лайт + нижний заполняющий
    commands.spawn((
        DirectionalLight {
            illuminance: 14_500.0,
            color: Color::srgb_u8(0xFF, 0xFB, 0xF0),
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_xyz(12.0, 18.0, 22.0).looking_at(Vec3::ZERO, Vec3::Y),
        all_layers.clone(),
    ));
    commands.spawn((
        DirectionalLight {
            illuminance: 6_200.0,
            color: Color::srgb_u8(0xBF, 0xDB, 0xFE),
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_xyz(-16.0, 9.0, -14.0).looking_at(Vec3::ZERO, Vec3::Y),
        all_layers.clone(),
    ));
    commands.spawn((
        DirectionalLight {
            illuminance: 5_200.0,
            color: Color::srgb_u8(0xFD, 0xE6, 0x8A),
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_xyz(-10.0, 12.0, -16.0).looking_at(Vec3::ZERO, Vec3::Y),
        all_layers.clone(),
    ));
    commands.spawn((
        DirectionalLight {
            illuminance: 4_200.0,
            color: Color::srgb_u8(0xFE, 0xF3, 0xC7),
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_xyz(4.0, -18.0, 14.0).looking_at(Vec3::ZERO, Vec3::Y),
        all_layers,
    ));

    let keys = collect_all_portrait_keys(catalog);
    let mut prepared = Vec::with_capacity(keys.len());
    for key in keys {
        let image = allocate_portrait_target_image(&mut images);
        cache.images.insert(key, image.clone());
        let raw_mesh = build_mesh_for_key(catalog, key);
        let (rot, fill_frac) = portrait_orientation_and_fill(key);
        let (center, cam_dist) = compute_rotated_framing(&raw_mesh, rot, fill_frac);
        let wings_mesh = if matches!(key, PortraitKey::Bee(_, _)) {
            Some(shared.wing_mesh.clone())
        } else {
            None
        };
        prepared.push(PreparedPortrait {
            key,
            image,
            mesh: meshes.add(raw_mesh),
            wings_mesh,
            rot,
            center,
            cam_dist,
        });
    }

    let warmup_target = allocate_portrait_target_image(&mut images);
    let warmup_mesh = prepared
        .first()
        .map(|p| p.mesh.clone())
        .unwrap_or_else(|| shared.wing_mesh.clone());

    // Спавним 3 студийные сцены (слои 7, 8, 9) с активным прогревом шейдеров
    for (stage_idx, &layer_id) in STUDIO_LAYERS.iter().enumerate() {
        let stage_origin = Vec3::new(
            STUDIO_STAGE_X_BASE + (stage_idx as f32) * STUDIO_STAGE_SPACING_X,
            STUDIO_STAGE_Y,
            0.0,
        );
        let layer = RenderLayers::layer(layer_id);

        commands.spawn((
            StudioStageCamera,
            StudioCameraStage(stage_idx),
            Camera3d::default(),
            Camera {
                order: -10 - (stage_idx as isize),
                clear_color: ClearColorConfig::Custom(Color::srgba(0.0, 0.0, 0.0, 0.0)),
                is_active: true,
                ..default()
            },
            RenderTarget::Image(warmup_target.clone().into()),
            Projection::Perspective(PerspectiveProjection {
                fov: 30.0_f32.to_radians(),
                near: 0.05,
                far: 80.0,
                ..default()
            }),
            Msaa::Off,
            Tonemapping::TonyMcMapface,
            Transform::from_translation(stage_origin + Vec3::new(0.0, 0.0, 4.0))
                .looking_at(stage_origin, Vec3::Y),
            layer.clone(),
        ));

        commands.spawn((
            StudioPrimaryMesh(stage_idx),
            Mesh3d(warmup_mesh.clone()),
            MeshMaterial3d(shared.opaque.clone()),
            Transform::from_translation(stage_origin),
            Visibility::Visible,
            layer.clone(),
        ));

        commands.spawn((
            StudioWingMesh(stage_idx),
            Mesh3d(shared.wing_mesh.clone()),
            MeshMaterial3d(shared.wing.clone()),
            Transform::from_translation(stage_origin + Vec3::new(-0.15, 0.56, 0.0)),
            Visibility::Visible,
            layer,
        ));
    }

    queue.items = prepared;
    queue.warmup_target = Some(warmup_target);
    queue.warmup_frames = 14;
}

fn pump_studio_portraits_system(
    mut queue: ResMut<StudioRenderQueue>,
    mut cam_q: Query<(&StudioCameraStage, &mut Camera, &mut RenderTarget, &mut Transform)>,
    mut primary_q: Query<
        (&StudioPrimaryMesh, &mut Mesh3d, &mut Transform, &mut Visibility),
        (Without<StudioCameraStage>, Without<StudioWingMesh>),
    >,
    mut wing_q: Query<
        (&StudioWingMesh, &mut Mesh3d, &mut Transform, &mut Visibility),
        (Without<StudioCameraStage>, Without<StudioPrimaryMesh>),
    >,
) {
    if queue.done {
        return;
    }
    if queue.warmup_frames > 0 {
        queue.warmup_frames -= 1;
        return;
    }
    // Освобождаем прогревочную цель рендера после завершения прогрева
    queue.warmup_target = None;

    // Даём активным сценам удерживать кадр >= 3 такта, чтобы гарантировать extract + render
    for stage_idx in 0..STUDIO_LAYERS.len() {
        if queue.stage_current[stage_idx].is_some() {
            queue.stage_frames_held[stage_idx] = queue.stage_frames_held[stage_idx].saturating_add(1);
        }
    }

    let mut all_stages_idle = true;
    for stage_idx in 0..STUDIO_LAYERS.len() {
        let ready_for_next = queue.stage_current[stage_idx].is_none()
            || queue.stage_frames_held[stage_idx] >= 3;
        if !ready_for_next {
            all_stages_idle = false;
            continue;
        }

        if queue.cursor < queue.items.len() {
            let item_idx = queue.cursor;
            queue.cursor += 1;
            queue.stage_current[stage_idx] = Some(item_idx);
            queue.stage_frames_held[stage_idx] = 0;
            all_stages_idle = false;

            let stage_origin = Vec3::new(
                STUDIO_STAGE_X_BASE + (stage_idx as f32) * STUDIO_STAGE_SPACING_X,
                STUDIO_STAGE_Y,
                0.0,
            );
            let item = &queue.items[item_idx];
            let obj_translation = stage_origin - item.center;

            for (st, mut cam, mut target, mut ctf) in &mut cam_q {
                if st.0 == stage_idx {
                    cam.is_active = true;
                    *target = RenderTarget::Image(item.image.clone().into());
                    *ctf = Transform::from_translation(stage_origin + Vec3::new(0.0, 0.0, item.cam_dist))
                        .looking_at(stage_origin, Vec3::Y);
                }
            }
            for (pm, mut mesh3d, mut ptf, mut vis) in &mut primary_q {
                if pm.0 == stage_idx {
                    mesh3d.0 = item.mesh.clone();
                    *ptf = Transform::from_translation(obj_translation).with_rotation(item.rot);
                    *vis = Visibility::Visible;
                }
            }
            for (wm, mut mesh3d, mut wtf, mut vis) in &mut wing_q {
                if wm.0 == stage_idx {
                    if let Some(ref wmesh) = item.wings_mesh {
                        mesh3d.0 = wmesh.clone();
                        let wing_world_offset = item.rot * Vec3::new(-0.15, 0.56, 0.0);
                        *wtf = Transform::from_translation(obj_translation + wing_world_offset)
                            .with_rotation(item.rot);
                        *vis = Visibility::Visible;
                    } else {
                        *vis = Visibility::Hidden;
                    }
                }
            }
        } else {
            queue.stage_current[stage_idx] = None;
            for (st, mut cam, _, _) in &mut cam_q {
                if st.0 == stage_idx {
                    cam.is_active = false;
                }
            }
            for (pm, _, _, mut vis) in &mut primary_q {
                if pm.0 == stage_idx {
                    *vis = Visibility::Hidden;
                }
            }
            for (wm, _, _, mut vis) in &mut wing_q {
                if wm.0 == stage_idx {
                    *vis = Visibility::Hidden;
                }
            }
        }
    }

    if all_stages_idle && queue.cursor >= queue.items.len() {
        queue.done = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use roymed_core::global_catalog;

    #[test]
    fn studio_portraits_cover_all_items_gear_bees_and_entities() {
        let cat = global_catalog().expect("catalog loads");
        let keys = collect_all_portrait_keys(cat);
        assert!(keys.contains(&PortraitKey::HoneyPot));
        assert!(keys.contains(&PortraitKey::Ticket));
        assert!(keys.contains(&PortraitKey::Bee(BeeSpeciesId::Basic, false)));
        assert!(keys.contains(&PortraitKey::Bee(BeeSpeciesId::Basic, true)));
        assert!(keys.contains(&PortraitKey::Item(ItemId::RoyalJelly)));
        assert!(keys.contains(&PortraitKey::Item(ItemId::GlitchedDrive)));
        assert!(keys.contains(&PortraitKey::Mask(MaskId::GummyMask)));
        assert!(keys.contains(&PortraitKey::Boss(BossKind::CoconutCrab)));
        assert!(keys.contains(&PortraitKey::Amulet(AmuletKind::Star)));
        assert!(keys.contains(&PortraitKey::Amulet(AmuletKind::Shell)));

        for key in keys {
            let mesh = build_mesh_for_key(cat, key);
            let (rot, fill) = portrait_orientation_and_fill(key);
            let (_, dist) = compute_rotated_framing(&mesh, rot, fill);
            assert!(dist.is_finite() && dist > 0.5, "bad dist for {key:?}: {dist}");
        }
    }
}

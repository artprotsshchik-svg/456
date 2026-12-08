//! Постройки мира, спринклеры, Блендер, Робо-Терминал, ворота/блокировки полей и мировые текстовые метки (`PostUpdate`).

use std::collections::HashMap;

use bevy::asset::RenderAssetUsages;
use bevy::gltf::GltfAssetLabel;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use roymed_core::catalog::GameCatalog;
use roymed_core::logic::{is_blender_ready, is_field_gate_open};
use roymed_core::types::{AppLanguage, GameSaveState, SprinklerId};

use crate::app::SimEngineResource;
use crate::i18n::pick;
use crate::render::mesh_builder::{
    create_roblox_metal_texture, create_roblox_smooth_plastic_texture,
    create_roblox_stud_plastic_texture, ColorMeshBuilder,
};
use crate::render::types::{sim_to_world_xz, GameUpdateSet, MainWorldCameraMarker, SIM_TO_WORLD};
use crate::theme::{parse_theme_color_or, GraphicsSettings, CHUNK_SIZE, THEME};

use super::terrain::{
    build_distant_horizon_ring_mesh, build_hive_plaza_mesh, build_world_macro_chunk_mesh,
    MACRO_CHUNK_SPAN_CHUNKS,
};
use super::decor::build_field_structure_mesh;

const MAX_WORLD_LABEL_SLOTS: usize = 64;

pub const BLENDER_STATION_MODEL_PATH: &str = "models/blender_station.glb";
pub const ROBO_STATION_MODEL_PATH: &str = "models/robo_station.glb";

/// Относительный путь к `.glb`-модели спринклера для `AssetServer`.
pub fn sprinkler_model_asset_path(id: SprinklerId) -> &'static str {
    match id {
        SprinklerId::BasicSprinkler => "models/sprinkler_basic.glb",
        SprinklerId::SilverSprinkler => "models/sprinkler_silver.glb",
        SprinklerId::GoldenSprinkler => "models/sprinkler_golden.glb",
        SprinklerId::DiamondSprinkler => "models/sprinkler_diamond.glb",
    }
}

/// Строит 3D-меш неподвижной части спринклера (подставка + окрашенный корпус).
pub fn build_sprinkler_body_mesh(catalog: &GameCatalog, id: SprinklerId) -> Mesh {
    let mut mb = ColorMeshBuilder::new();
    let s = SIM_TO_WORLD;
    let body_col = catalog
        .sprinkler_by_id
        .get(&id)
        .map_or(THEME.ui.sky, |d| parse_theme_color_or(&d.color, THEME.ui.sky));

    mb.push_tapered_cylinder(
        Vec2::ZERO,
        0.02,
        0.24,
        17.5 * s,
        15.0 * s,
        14,
        Color::srgb_u8(0x33, 0x41, 0x55),
        true,
    );
    mb.push_tapered_cylinder(Vec2::ZERO, 0.22, 0.52, 14.5 * s, 11.5 * s, 14, body_col, true);
    mb.push_ring_band(
        Vec3::new(0.0, 0.22, 0.0),
        14.2 * s,
        16.4 * s,
        0.06,
        14,
        THEME.characters.brass_trim,
    );
    mb.push_ring_band(
        Vec3::new(0.0, 0.36, 0.0),
        12.8 * s,
        14.4 * s,
        0.07,
        14,
        Color::srgb_u8(0xE2, 0xE8, 0xF0),
    );
    mb.build()
}

fn build_sprinkler_arm_mesh(accent_col: Color) -> Mesh {
    let mut mb = ColorMeshBuilder::new();
    let s = SIM_TO_WORLD;
    mb.push_beveled_box(
        Vec3::new(0.0, 0.58, 0.0),
        Vec3::new(34.0 * s, 0.16, 6.4 * s),
        0.04,
        accent_col,
    );
    mb.push_beveled_box(
        Vec3::new(0.0, 0.58, 0.0),
        Vec3::new(6.4 * s, 0.16, 34.0 * s),
        0.04,
        accent_col,
    );
    for (nx, nz) in [(-16.0 * s, 0.0), (16.0 * s, 0.0), (0.0, -16.0 * s), (0.0, 16.0 * s)] {
        mb.push_tapered_cylinder(
            Vec2::new(nx, nz),
            0.54,
            0.72,
            2.8 * s,
            2.0 * s,
            8,
            Color::srgb_u8(0xBA, 0xE6, 0xFD),
            true,
        );
        mb.push_ring_band(
            Vec3::new(nx, 0.62, nz),
            2.1 * s,
            3.2 * s,
            0.05,
            8,
            THEME.characters.brass_trim,
        );
    }
    mb.push_dome(
        Vec3::new(0.0, 0.64, 0.0),
        Vec3::splat(5.0 * s),
        0.0,
        0.0,
        0.0,
        3,
        12,
        Color::WHITE,
    );
    mb.build()
}

pub(super) fn build_blender_chassis_mesh() -> Mesh {
    let mut mb = ColorMeshBuilder::new();
    let s = SIM_TO_WORLD;
    for (fx, fz) in [
        (-24.0 * s, -12.0 * s),
        (24.0 * s, -12.0 * s),
        (-24.0 * s, 12.0 * s),
        (24.0 * s, 12.0 * s),
    ] {
        mb.push_tapered_cylinder(
            Vec2::new(fx, fz),
            0.0,
            0.20,
            4.6 * s,
            3.8 * s,
            8,
            Color::srgb_u8(0x1E, 0x29, 0x3B),
            true,
        );
    }
    mb.push_beveled_box(
        Vec3::new(0.0, 0.48, 0.0),
        Vec3::new(60.0 * s, 0.86, 36.0 * s),
        0.14,
        Color::srgb_u8(0x33, 0x41, 0x55),
    );
    mb.push_beveled_box(
        Vec3::new(0.0, 0.96, 0.0),
        Vec3::new(52.0 * s, 0.62, 31.0 * s),
        0.12,
        Color::srgb_u8(0xD9, 0x77, 0x06),
    );
    mb.push_beveled_box(
        Vec3::new(0.0, 1.34, 0.0),
        Vec3::new(43.0 * s, 0.28, 27.0 * s),
        0.08,
        Color::srgb_u8(0xCB, 0xD5, 0xE1),
    );
    mb.push_oriented_ellipsoid(
        Vec3::new(-14.0 * s, 0.96, 15.8 * s),
        Vec3::splat(3.4 * s),
        0.0,
        0.0,
        0.0,
        3,
        10,
        Color::srgb_u8(0x22, 0xC5, 0x5E),
    );
    mb.push_oriented_ellipsoid(
        Vec3::new(0.0, 0.96, 16.0 * s),
        Vec3::splat(4.0 * s),
        0.0,
        0.0,
        0.0,
        3,
        10,
        Color::WHITE,
    );
    mb.push_oriented_ellipsoid(
        Vec3::new(14.0 * s, 0.96, 15.8 * s),
        Vec3::splat(3.4 * s),
        0.0,
        0.0,
        0.0,
        3,
        10,
        Color::srgb_u8(0xFA, 0xCC, 0x15),
    );
    mb.push_torus_arc(
        Vec3::new(24.0 * s, 2.50, 0.0),
        12.0 * s,
        2.2 * s,
        -std::f32::consts::FRAC_PI_2,
        std::f32::consts::FRAC_PI_2,
        10,
        6,
        0.0,
        0.0,
        std::f32::consts::FRAC_PI_2,
        Color::srgb_u8(0x78, 0x35, 0x0F),
    );
    mb.push_beveled_box(
        Vec3::new(0.0, 3.65, 0.0),
        Vec3::new(46.0 * s, 0.42, 32.0 * s),
        0.12,
        Color::srgb_u8(0x78, 0x35, 0x0F),
    );
    mb.push_dome(
        Vec3::new(0.0, 3.86, 0.0),
        Vec3::new(14.0 * s, 0.46, 12.0 * s),
        0.0,
        0.0,
        0.0,
        3,
        12,
        THEME.characters.brass_trim,
    );
    mb.build()
}

pub(super) fn build_robo_station_chassis_mesh() -> Mesh {
    let mut mb = ColorMeshBuilder::new();
    let s = SIM_TO_WORLD;
    mb.push_beveled_box(
        Vec3::new(0.0, 0.42, 0.0),
        Vec3::new(62.0 * s, 0.84, 38.0 * s),
        0.14,
        Color::srgb_u8(0x1E, 0x29, 0x3B),
    );
    mb.push_beveled_box(
        Vec3::new(0.0, 1.00, 0.0),
        Vec3::new(52.0 * s, 0.44, 31.0 * s),
        0.10,
        Color::srgb_u8(0x0E, 0x74, 0x90),
    );
    mb.push_beveled_box(
        Vec3::new(0.0, 2.35, -2.0 * s),
        Vec3::new(46.0 * s, 2.35, 25.0 * s),
        0.18,
        Color::srgb_u8(0x33, 0x41, 0x55),
    );
    mb.push_beveled_box(
        Vec3::new(0.0, 2.55, 11.0 * s),
        Vec3::new(40.0 * s, 1.65, 4.4 * s),
        0.09,
        Color::srgb_u8(0x0F, 0x17, 0x2A),
    );
    mb.push_beveled_box(
        Vec3::new(0.0, 2.55, 13.0 * s),
        Vec3::new(32.0 * s, 1.15, 0.8 * s),
        0.04,
        Color::srgb_u8(0x16, 0x4E, 0x63),
    );
    mb.push_beveled_box(
        Vec3::new(0.0, 2.65, 13.3 * s),
        Vec3::new(22.0 * s, 0.16, 0.5 * s),
        0.02,
        Color::srgb_u8(0x22, 0xD3, 0xEE),
    );
    mb.push_beveled_box(
        Vec3::new(0.0, 1.24, 15.0 * s),
        Vec3::new(34.0 * s, 0.18, 9.0 * s),
        0.05,
        Color::srgb_u8(0x47, 0x55, 0x69),
    );
    mb.push_beveled_box(
        Vec3::new(-24.0 * s, 2.35, 0.0),
        Vec3::new(6.4 * s, 1.85, 18.0 * s),
        0.08,
        Color::srgb_u8(0x06, 0xB6, 0xD4),
    );
    mb.push_beveled_box(
        Vec3::new(24.0 * s, 2.35, 0.0),
        Vec3::new(6.4 * s, 1.85, 18.0 * s),
        0.08,
        Color::srgb_u8(0x06, 0xB6, 0xD4),
    );
    for (bx, bcol) in [
        (-10.0 * s, Color::srgb_u8(0x22, 0xD3, 0xEE)),
        (0.0, Color::srgb_u8(0xFA, 0xCC, 0x15)),
        (10.0 * s, Color::srgb_u8(0xF4, 0x3F, 0x5E)),
    ] {
        mb.push_oriented_ellipsoid(
            Vec3::new(bx, 1.48, 12.8 * s),
            Vec3::splat(2.6 * s),
            0.0,
            0.0,
            0.0,
            2,
            8,
            bcol,
        );
    }
    mb.push_beveled_box(
        Vec3::new(0.0, 3.62, 0.0),
        Vec3::new(50.0 * s, 0.34, 29.0 * s),
        0.10,
        Color::srgb_u8(0x47, 0x55, 0x69),
    );
    mb.push_capsule_segment(
        Vec3::new(0.0, 3.78, -2.0 * s),
        Vec3::new(0.0, 4.95, -2.0 * s),
        2.4 * s,
        1.4 * s,
        8,
        Color::srgb_u8(0x94, 0xA3, 0xB8),
    );
    mb.push_faceted_gem(
        Vec3::new(0.0, 5.15, -2.0 * s),
        4.6 * s,
        8.8 * s,
        6,
        Color::WHITE,
        Color::srgb_u8(0x22, 0xD3, 0xEE),
    );
    mb.build()
}

/// Строит единичную стенку барьера (x: -0.5..0.5, y: 0..1) с вертикальным градиентом прозрачности:
/// плотный красный у земли и мягкое растворение вверх.
fn build_unit_gradient_barrier_wall_mesh() -> Mesh {
    let bottom = LinearRgba::new(0.95, 0.14, 0.14, 0.68).to_f32_array();
    let mid = LinearRgba::new(0.95, 0.16, 0.16, 0.28).to_f32_array();
    let top = LinearRgba::new(0.98, 0.20, 0.20, 0.0).to_f32_array();

    let positions = vec![
        [-0.5, 0.0, 0.0],
        [0.5, 0.0, 0.0],
        [-0.5, 0.42, 0.0],
        [0.5, 0.42, 0.0],
        [-0.5, 1.0, 0.0],
        [0.5, 1.0, 0.0],
    ];
    let normals = vec![[0.0, 0.0, 1.0]; 6];
    let uvs = vec![
        [0.0, 0.0],
        [1.0, 0.0],
        [0.0, 0.42],
        [1.0, 0.42],
        [0.0, 1.0],
        [1.0, 1.0],
    ];
    let colors = vec![bottom, bottom, mid, mid, top, top];
    let indices = vec![0, 1, 3, 0, 3, 2, 2, 3, 5, 2, 5, 4];

    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

fn build_world_unit_cylinder_mesh(segments: usize, color: Color) -> Mesh {
    let mut mb = ColorMeshBuilder::new();
    mb.push_tapered_cylinder(Vec2::ZERO, -0.5, 0.5, 0.5, 0.5, segments, color, true);
    mb.build()
}

fn build_blender_blade_mesh() -> Mesh {
    let mut mb = ColorMeshBuilder::new();
    let s = SIM_TO_WORLD;
    let blade_col = Color::srgb_u8(0xE2, 0xE8, 0xF0);
    mb.push_beveled_box(Vec3::ZERO, Vec3::new(22.0 * s, 3.4 * s, 4.4 * s), 0.7 * s, blade_col);
    mb.push_beveled_box(Vec3::ZERO, Vec3::new(4.4 * s, 3.4 * s, 22.0 * s), 0.7 * s, blade_col);
    mb.push_tapered_cylinder(
        Vec2::ZERO,
        -2.5 * s,
        3.8 * s,
        4.0 * s,
        3.2 * s,
        10,
        Color::srgb_u8(0x64, 0x74, 0x8B),
        true,
    );
    mb.build()
}

fn build_world_disc_mesh(radius: f32, height: f32, segments: usize, color: Color) -> Mesh {
    let mut mb = ColorMeshBuilder::new();
    mb.push_tapered_cylinder(Vec2::ZERO, 0.0, height, radius, radius, segments, color, true);
    mb.build()
}

fn build_world_ring_mesh(
    inner_r: f32,
    outer_r: f32,
    thickness: f32,
    segments: usize,
    color: Color,
) -> Mesh {
    let mut mb = ColorMeshBuilder::new();
    mb.push_ring_band(Vec3::ZERO, inner_r, outer_r, thickness, segments, color);
    mb.build()
}

#[derive(Resource, Default)]
struct WorldAssetCache {
    initialized: bool,
    static_spawned: bool,
    using_glb_stations: bool,
    tex_stud_plastic: Handle<Image>,
    tex_smooth_plastic: Handle<Image>,
    tex_metal: Handle<Image>,
    mat_stud_plastic: Handle<StandardMaterial>,
    mat_vtx_opaque: Handle<StandardMaterial>,
    mat_metal: Handle<StandardMaterial>,
    mat_glass: Handle<StandardMaterial>,
    mat_red_barrier: Handle<StandardMaterial>,
    unlit_mat_cache: HashMap<(u32, u8), Handle<StandardMaterial>>,
    sprinkler_bodies: HashMap<SprinklerId, Handle<Mesh>>,
    sprinkler_arms: HashMap<SprinklerId, Handle<Mesh>>,
    mesh_unit_box: Handle<Mesh>,
    mesh_unit_cyl: Handle<Mesh>,
    mesh_blender_blade: Handle<Mesh>,
    mesh_disc: Handle<Mesh>,
    mesh_ring: Handle<Mesh>,
    mesh_sphere: Handle<Mesh>,
    mesh_blender_chassis: Handle<Mesh>,
    mesh_robo_chassis: Handle<Mesh>,
    mesh_gradient_wall: Handle<Mesh>,
}

impl WorldAssetCache {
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

        self.mat_stud_plastic = materials.add(StandardMaterial {
            base_color: Color::WHITE,
            base_color_texture: Some(self.tex_stud_plastic.clone()),
            perceptual_roughness: 0.72,
            ..default()
        });
        self.mat_vtx_opaque = materials.add(StandardMaterial {
            base_color: Color::WHITE,
            base_color_texture: Some(self.tex_smooth_plastic.clone()),
            perceptual_roughness: 0.45,
            ..default()
        });
        self.mat_metal = materials.add(StandardMaterial {
            base_color: Color::WHITE,
            base_color_texture: Some(self.tex_metal.clone()),
            metallic: 0.85,
            perceptual_roughness: 0.30,
            ..default()
        });
        self.mat_glass = materials.add(StandardMaterial {
            base_color: Color::srgba(224.0 / 255.0, 242.0 / 255.0, 254.0 / 255.0, 0.42),
            alpha_mode: AlphaMode::Blend,
            perceptual_roughness: 0.15,
            ..default()
        });
        self.mat_red_barrier = materials.add(StandardMaterial {
            base_color: Color::WHITE,
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            cull_mode: None,
            ..default()
        });
        self.mesh_unit_box = meshes.add(Cuboid::new(1.0, 1.0, 1.0));
        self.mesh_unit_cyl = meshes.add(build_world_unit_cylinder_mesh(18, Color::WHITE));
        self.mesh_blender_blade = meshes.add(build_blender_blade_mesh());
        self.mesh_disc = meshes.add(build_world_disc_mesh(1.0, 0.02, 24, Color::WHITE));
        self.mesh_ring = meshes.add(build_world_ring_mesh(0.88, 1.0, 0.03, 28, Color::WHITE));
        self.mesh_sphere = meshes.add(Sphere::new(1.0));
        self.mesh_blender_chassis = meshes.add(build_blender_chassis_mesh());
        self.mesh_robo_chassis = meshes.add(build_robo_station_chassis_mesh());
        self.mesh_gradient_wall = meshes.add(build_unit_gradient_barrier_wall_mesh());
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
                    base_color: Color::srgba_u8(
                        rgba[0],
                        rgba[1],
                        rgba[2],
                        (qa * 255.0).round() as u8,
                    ),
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

#[derive(Component)]
struct StaticWorldMarker;

#[derive(Component)]
struct DynamicWorldFxMarker;

#[derive(Resource, Default)]
struct WorldFxPool {
    entities: Vec<Entity>,
    cursor: usize,
}

#[derive(Component)]
struct StationGlbMarker {
    is_robo: bool,
}

#[derive(Component)]
struct SprinklerGlbMarker {
    idx: usize,
    id: SprinklerId,
}

type WorldFxQuery<'w, 's> = Query<
    'w,
    's,
    (
        &'static mut Mesh3d,
        &'static mut MeshMaterial3d<StandardMaterial>,
        &'static mut Transform,
        &'static mut Visibility,
    ),
    (
        With<DynamicWorldFxMarker>,
        Without<StationGlbMarker>,
        Without<SprinklerGlbMarker>,
    ),
>;

fn emit_world_fx(
    commands: &mut Commands,
    pool: &mut WorldFxPool,
    fx_q: &mut WorldFxQuery,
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
            DynamicWorldFxMarker,
            Mesh3d(mesh),
            MeshMaterial3d(mat),
            transform,
            Visibility::Inherited,
        ))
        .id();
    pool.entities.push(ent);
    pool.cursor = pool.entities.len();
}

#[derive(Component)]
struct WorldLabelUiSlot(usize);

#[derive(Resource, Default)]
struct PendingWorldLabels {
    items: Vec<(Vec3, String, Color, f32)>,
}

fn setup_world_labels_ui(mut commands: Commands) {
    for idx in 0..MAX_WORLD_LABEL_SLOTS {
        commands.spawn((
            WorldLabelUiSlot(idx),
            Pickable::IGNORE,
            Node {
                position_type: PositionType::Absolute,
                width: Val::Px(260.0),
                left: Val::Px(0.0),
                top: Val::Px(0.0),
                ..default()
            },
            Text::new(""),
            TextFont {
                font_size: FontSize::Px(14.5),
                ..default()
            },
            TextLayout::justify(Justify::Center),
            TextColor(THEME.ui.cream_text),
            TextShadow {
                offset: Vec2::splat(THEME.scales.world_label_shadow_offset),
                color: THEME.characters.bear_name_stroke,
            },
            Visibility::Hidden,
        ));
    }
}

fn setup_static_world_once(
    commands: &mut Commands,
    sim: &SimEngineResource,
    cache: &mut WorldAssetCache,
    meshes: &mut Assets<Mesh>,
    asset_server: Option<&AssetServer>,
) {
    if cache.static_spawned {
        return;
    }
    cache.static_spawned = true;
    let cat = sim.engine.catalog();

    let min_world_chunk = (-cat.constants.world_half_size / CHUNK_SIZE).floor() as i32;
    let max_world_chunk = (cat.constants.world_half_size / CHUNK_SIZE).ceil() as i32 - 1;
    let min_macro = min_world_chunk.div_euclid(MACRO_CHUNK_SPAN_CHUNKS);
    let max_macro = max_world_chunk.div_euclid(MACRO_CHUNK_SPAN_CHUNKS);

    for my in min_macro..=max_macro {
        for mx in min_macro..=max_macro {
            let chunk_mesh = meshes.add(build_world_macro_chunk_mesh(cat, mx, my));
            commands.spawn((
                StaticWorldMarker,
                Mesh3d(chunk_mesh),
                MeshMaterial3d(cache.mat_stud_plastic.clone()),
                Transform::IDENTITY,
            ));
        }
    }

    commands.spawn((
        StaticWorldMarker,
        Mesh3d(meshes.add(build_distant_horizon_ring_mesh(cat))),
        MeshMaterial3d(cache.mat_vtx_opaque.clone()),
        Transform::IDENTITY,
    ));

    commands.spawn((
        StaticWorldMarker,
        Mesh3d(meshes.add(build_hive_plaza_mesh(cat))),
        MeshMaterial3d(cache.mat_vtx_opaque.clone()),
        Transform::IDENTITY,
    ));

    for field in &cat.world.fields {
        commands.spawn((
            StaticWorldMarker,
            Mesh3d(meshes.add(build_field_structure_mesh(cat, field))),
            MeshMaterial3d(cache.mat_stud_plastic.clone()),
            Transform::IDENTITY,
        ));
    }

    if let Some(server) = asset_server {
        cache.using_glb_stations = true;
        let bpos = &cat.constants.blender_station_pos;
        commands.spawn((
            StaticWorldMarker,
            StationGlbMarker { is_robo: false },
            WorldAssetRoot(server.load(GltfAssetLabel::Scene(0).from_asset(BLENDER_STATION_MODEL_PATH))),
            Transform::from_translation(sim_to_world_xz(bpos.x, bpos.y, 0.12)),
            Visibility::Inherited,
        ));
        let rpos = &cat.constants.robo_station_pos;
        commands.spawn((
            StaticWorldMarker,
            StationGlbMarker { is_robo: true },
            WorldAssetRoot(server.load(GltfAssetLabel::Scene(0).from_asset(ROBO_STATION_MODEL_PATH))),
            Transform::from_translation(sim_to_world_xz(rpos.x, rpos.y, 0.12)),
            Visibility::Inherited,
        ));
    }
}

#[allow(clippy::too_many_arguments)]
fn sync_world_dynamic_system(
    mut commands: Commands,
    sim: Res<SimEngineResource>,
    graphics: Res<GraphicsSettings>,
    asset_server: Option<Res<AssetServer>>,
    mut cache: ResMut<WorldAssetCache>,
    mut pool: ResMut<WorldFxPool>,
    mut labels: ResMut<PendingWorldLabels>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut existing_fx: WorldFxQuery,
    mut station_glb_q: Query<
        (&StationGlbMarker, &mut Visibility),
        (Without<DynamicWorldFxMarker>, Without<SprinklerGlbMarker>),
    >,
    mut sprinkler_glb_q: Query<
        (Entity, &SprinklerGlbMarker, &mut Transform, &mut Visibility),
        (Without<DynamicWorldFxMarker>, Without<StationGlbMarker>),
    >,
) {
    cache.ensure_shared(&mut meshes, &mut materials, &mut images);
    setup_static_world_once(
        &mut commands,
        &sim,
        &mut cache,
        &mut meshes,
        asset_server.as_deref(),
    );

    pool.cursor = 0;
    labels.items.clear();

    let w = sim.engine.world();
    let save = sim.engine.save();
    let lang = save.resolved_language();
    let cat = sim.engine.catalog();
    let zoom = w.camera_zoom.max(0.35);
    let cull_r = THEME.scales.render_cull_radius_sim * graphics.draw_distance.cull_multiplier();
    let cam_cx = w.camera_x + (w.width / zoom) * 0.5;
    let cam_cy = w.camera_y + (w.height / zoom) * 0.5;
    let view_min_x = w.player_x.min(cam_cx) - cull_r;
    let view_max_x = w.player_x.max(cam_cx) + cull_r;
    let view_min_y = w.player_y.min(cam_cy) - cull_r;
    let view_max_y = w.player_y.max(cam_cy) + cull_r;
    let s = SIM_TO_WORLD;

    for (st, mut vis) in &mut station_glb_q {
        let pos = if st.is_robo {
            &cat.constants.robo_station_pos
        } else {
            &cat.constants.blender_station_pos
        };
        let target = if pos.x >= view_min_x && pos.x <= view_max_x && pos.y >= view_min_y && pos.y <= view_max_y {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        if *vis != target {
            *vis = target;
        }
    }

    sync_fields_gates_and_locks(
        &mut commands,
        &mut pool,
        &mut existing_fx,
        cat,
        save,
        lang,
        w.elapsed_sec,
        view_min_x,
        view_max_x,
        view_min_y,
        view_max_y,
        &mut cache,
        &mut labels,
        &mut materials,
    );

    sync_blender_station(
        &mut commands,
        &mut pool,
        &mut existing_fx,
        cat,
        save,
        lang,
        w.near_blender,
        w.elapsed_sec,
        view_min_x,
        view_max_x,
        view_min_y,
        view_max_y,
        &mut cache,
        &mut labels,
        &mut materials,
    );

    sync_robo_station(
        &mut commands,
        &mut pool,
        &mut existing_fx,
        cat,
        save,
        lang,
        w.near_robo_station,
        w.elapsed_sec,
        view_min_x,
        view_max_x,
        view_min_y,
        view_max_y,
        &mut cache,
        &mut labels,
        &mut materials,
    );

    let spr_ctrl = sim.engine.sprinklers();
    for (sp_idx, sp) in spr_ctrl.placed_sprinklers.iter().enumerate() {
        let Some(def) = cat.sprinkler_by_id.get(&sp.sprinkler_id) else {
            continue;
        };
        if sp.x + def.radius < view_min_x
            || sp.x - def.radius > view_max_x
            || sp.y + def.radius < view_min_y
            || sp.y - def.radius > view_max_y
        {
            continue;
        }
        let body_col = parse_theme_color_or(&def.color, THEME.ui.sky);
        let accent_col = parse_theme_color_or(&def.accent_color, THEME.ui.gold);
        let ring_mat = cache.get_unlit_mat(&mut materials, accent_col, 0.42);
        let fill_mat = cache.get_unlit_mat(&mut materials, body_col, 0.10);
        let radius_world = (def.radius as f32) * s;

        emit_world_fx(
            &mut commands,
            &mut pool,
            &mut existing_fx,
            cache.mesh_disc.clone(),
            fill_mat,
            Transform::from_translation(sim_to_world_xz(sp.x, sp.y, 0.15))
                .with_scale(Vec3::new(radius_world, 1.0, radius_world)),
        );
        emit_world_fx(
            &mut commands,
            &mut pool,
            &mut existing_fx,
            cache.mesh_ring.clone(),
            ring_mat,
            Transform::from_translation(sim_to_world_xz(sp.x, sp.y, 0.16))
                .with_scale(Vec3::new(radius_world, 1.0, radius_world)),
        );

        let drop_mat = cache.get_unlit_mat(&mut materials, accent_col, 0.72);
        for k in 0..4usize {
            let ang = spr_ctrl.anim_phase + (k as f64) * std::f64::consts::FRAC_PI_2;
            for d in 0..2usize {
                let r = 20.0
                    + ((w.elapsed_sec * 65.0 + (k as f64) * 24.0 + (d as f64) * 42.0)
                        % (def.radius * 0.72));
                emit_world_fx(
                    &mut commands,
                    &mut pool,
                    &mut existing_fx,
                    cache.mesh_sphere.clone(),
                    drop_mat.clone(),
                    Transform::from_translation(sim_to_world_xz(
                        sp.x + ang.cos() * r,
                        sp.y + ang.sin() * r,
                        0.45,
                    ))
                    .with_scale(Vec3::splat(3.5 * s)),
                );
            }
        }

        let base_tf = Transform::from_translation(sim_to_world_xz(sp.x, sp.y, 0.14));
        if let Some(server) = asset_server.as_deref() {
            let mut found = false;
            for (ent, marker, mut stf, mut svis) in &mut sprinkler_glb_q {
                if marker.idx == sp_idx {
                    if marker.id == sp.sprinkler_id {
                        found = true;
                        if *stf != base_tf {
                            *stf = base_tf;
                        }
                        if *svis != Visibility::Inherited {
                            *svis = Visibility::Inherited;
                        }
                    } else {
                        commands.entity(ent).despawn();
                    }
                    break;
                }
            }
            if !found {
                let path = sprinkler_model_asset_path(sp.sprinkler_id);
                commands.spawn((
                    SprinklerGlbMarker {
                        idx: sp_idx,
                        id: sp.sprinkler_id,
                    },
                    WorldAssetRoot(server.load(GltfAssetLabel::Scene(0).from_asset(path))),
                    base_tf,
                    Visibility::Inherited,
                ));
            }
        } else {
            let body_mesh = cache
                .sprinkler_bodies
                .entry(sp.sprinkler_id)
                .or_insert_with(|| meshes.add(build_sprinkler_body_mesh(cat, sp.sprinkler_id)))
                .clone();
            emit_world_fx(
                &mut commands,
                &mut pool,
                &mut existing_fx,
                body_mesh,
                cache.mat_vtx_opaque.clone(),
                base_tf,
            );
        }

        let arm_mesh = cache
            .sprinkler_arms
            .entry(sp.sprinkler_id)
            .or_insert_with(|| meshes.add(build_sprinkler_arm_mesh(accent_col)))
            .clone();
        emit_world_fx(
            &mut commands,
            &mut pool,
            &mut existing_fx,
            arm_mesh,
            cache.mat_metal.clone(),
            base_tf.with_rotation(Quat::from_rotation_y(-(spr_ctrl.anim_phase as f32))),
        );
    }

    if asset_server.is_some() {
        for (_, marker, _, mut svis) in &mut sprinkler_glb_q {
            let is_vis = spr_ctrl
                .placed_sprinklers
                .get(marker.idx)
                .is_some_and(|sp| {
                    sp.sprinkler_id == marker.id
                        && cat.sprinkler_by_id.get(&sp.sprinkler_id).is_some_and(|def| {
                            sp.x + def.radius >= view_min_x
                                && sp.x - def.radius <= view_max_x
                                && sp.y + def.radius >= view_min_y
                                && sp.y - def.radius <= view_max_y
                        })
                });
            let target = if is_vis {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            };
            if *svis != target {
                *svis = target;
            }
        }
    }

    for &ent in pool.entities.iter().skip(pool.cursor) {
        if let Ok((_, _, _, mut vis)) = existing_fx.get_mut(ent) {
            if *vis != Visibility::Hidden {
                *vis = Visibility::Hidden;
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn sync_fields_gates_and_locks(
    commands: &mut Commands,
    pool: &mut WorldFxPool,
    fx_q: &mut WorldFxQuery,
    cat: &GameCatalog,
    save: &GameSaveState,
    lang: AppLanguage,
    _elapsed_sec: f64,
    view_min_x: f64,
    view_max_x: f64,
    view_min_y: f64,
    view_max_y: f64,
    cache: &mut WorldAssetCache,
    labels: &mut PendingWorldLabels,
    _materials: &mut Assets<StandardMaterial>,
) {
    let s = SIM_TO_WORLD;

    for field in &cat.world.fields {
        let f_left = field.cx - field.half_w;
        let f_right = field.cx + field.half_w;
        let f_top = field.cy - field.half_h;
        let f_bot = field.cy + field.half_h;
        if f_right < view_min_x || f_left > view_max_x || f_bot < view_min_y || f_top > view_max_y
        {
            continue;
        }

        let field_name = roymed_core::i18n::field_short_name(cat, field.id, lang).to_string();
        let closed = !is_field_gate_open(save, field.required_bees);

        // Название поля / локации показывается немного крупнее и по центру над полем
        let name_col = if closed {
            THEME.ui.cream_text
        } else {
            parse_theme_color_or(&field.accent_color, THEME.ui.cream_text)
        };
        let name_y = if closed { 2.95 } else { 2.05 };
        labels.items.push((
            sim_to_world_xz(field.cx, field.cy, name_y),
            field_name,
            name_col,
            14.5,
        ));

        if !closed {
            continue;
        }

        // Полупрозрачный красный барьер по периметру закрытого поля с вертикальным градиентом
        let wall_w = ((field.half_w * 2.0 + 12.0) as f32) * s;
        let wall_d = ((field.half_h * 2.0 + 12.0) as f32) * s;
        let wall_h = 1.85_f32;
        let wall_mat = cache.mat_red_barrier.clone();
        let wall_mesh = cache.mesh_gradient_wall.clone();
        let base_z_off = 0.14_f32;

        // Северный / Южный бортики (вдоль X)
        for wall_y in [f_top - 6.0, f_bot + 6.0] {
            emit_world_fx(
                commands,
                pool,
                fx_q,
                wall_mesh.clone(),
                wall_mat.clone(),
                Transform::from_translation(sim_to_world_xz(field.cx, wall_y, base_z_off))
                    .with_scale(Vec3::new(wall_w, wall_h, 1.0)),
            );
        }
        // Западный / Восточный бортики (вдоль Z)
        for wall_x in [f_left - 6.0, f_right + 6.0] {
            emit_world_fx(
                commands,
                pool,
                fx_q,
                wall_mesh.clone(),
                wall_mat.clone(),
                Transform::from_translation(sim_to_world_xz(wall_x, field.cy, base_z_off))
                    .with_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_2))
                    .with_scale(Vec3::new(wall_d, wall_h, 1.0)),
            );
        }

        // Крупная чистая надпись требования над закрытым полем
        labels.items.push((
            sim_to_world_xz(field.cx, field.cy, 1.95),
            match lang {
                AppLanguage::Ru => format!("Нужно {} пчёл", field.required_bees),
                AppLanguage::En => format!("Need {} bees", field.required_bees),
            },
            Color::srgb_u8(0xFC, 0xA5, 0xA5),
            18.5,
        ));
    }
}

#[allow(clippy::too_many_arguments)]
fn sync_blender_station(
    commands: &mut Commands,
    pool: &mut WorldFxPool,
    fx_q: &mut WorldFxQuery,
    cat: &GameCatalog,
    save: &GameSaveState,
    lang: AppLanguage,
    near_blender: bool,
    elapsed_sec: f64,
    view_min_x: f64,
    view_max_x: f64,
    view_min_y: f64,
    view_max_y: f64,
    cache: &mut WorldAssetCache,
    labels: &mut PendingWorldLabels,
    materials: &mut Assets<StandardMaterial>,
) {
    let bpos = &cat.constants.blender_station_pos;
    if bpos.x < view_min_x || bpos.x > view_max_x || bpos.y < view_min_y || bpos.y > view_max_y {
        return;
    }
    let s = SIM_TO_WORLD;
    let job = save.blender_queue.as_ref();
    let ready = is_blender_ready(job);
    let recipe = job.and_then(|j| cat.blender_recipe_by_id.get(&j.recipe_id));
    let out_def = recipe.and_then(|r| cat.equipment.unified_item_defs.get(&r.output_item_id));
    let liquid_col = out_def
        .map(|d| parse_theme_color_or(&d.color, THEME.ui.sky))
        .unwrap_or(THEME.ui.sky);
    let pct = job
        .filter(|j| j.duration_sec > 0.0)
        .map_or(0, |j| ((j.progress_sec / j.duration_sec) * 100.0).round().clamp(0.0, 100.0) as u32);

    let ring_fill = if ready {
        Color::srgb_u8(0x22, 0xC5, 0x5E)
    } else if job.is_some() {
        Color::srgb_u8(0x38, 0xBD, 0xF8)
    } else {
        Color::srgb_u8(0xF5, 0x9E, 0x0B)
    };
    let ring_stroke = if near_blender {
        Color::srgb_u8(0xFD, 0xE0, 0x47)
    } else if ready {
        Color::srgb_u8(0x4A, 0xDE, 0x80)
    } else if job.is_some() {
        Color::srgb_u8(0x38, 0xBD, 0xF8)
    } else {
        Color::srgb_u8(0xB4, 0x8A, 0x5A)
    };
    let fill_mat = cache.get_unlit_mat(materials, ring_fill, 0.20);
    let stroke_mat = cache.get_unlit_mat(materials, ring_stroke, 0.90);

    emit_world_fx(
        commands,
        pool,
        fx_q,
        cache.mesh_disc.clone(),
        fill_mat,
        Transform::from_translation(sim_to_world_xz(bpos.x, bpos.y + 8.0, 0.14))
            .with_scale(Vec3::new(52.0 * s, 1.0, 30.0 * s)),
    );
    emit_world_fx(
        commands,
        pool,
        fx_q,
        cache.mesh_ring.clone(),
        stroke_mat,
        Transform::from_translation(sim_to_world_xz(bpos.x, bpos.y + 8.0, 0.16))
            .with_scale(Vec3::new(52.0 * s, 1.0, 30.0 * s)),
    );

    if !cache.using_glb_stations {
        emit_world_fx(
            commands,
            pool,
            fx_q,
            cache.mesh_blender_chassis.clone(),
            cache.mat_vtx_opaque.clone(),
            Transform::from_translation(sim_to_world_xz(bpos.x, bpos.y, 0.12)),
        );
    }

    emit_world_fx(
        commands,
        pool,
        fx_q,
        cache.mesh_unit_cyl.clone(),
        cache.mat_glass.clone(),
        Transform::from_translation(sim_to_world_xz(bpos.x, bpos.y, 2.45))
            .with_scale(Vec3::new(42.0 * s, 44.0 * s, 28.0 * s)),
    );

    let fill_px = if job.is_some() {
        if ready {
            34.0
        } else {
            (32.0 * (pct as f64) / 100.0).max(12.0)
        }
    } else {
        15.0
    };
    let wobble = if job.is_some() && !ready {
        (elapsed_sec * 9.0).sin() * 2.5
    } else {
        0.0
    };
    let liq_h = ((fill_px - wobble * 0.35).max(8.0) as f32) * s;
    let liq_mat = cache.get_unlit_mat(materials, liquid_col, 0.88);
    emit_world_fx(
        commands,
        pool,
        fx_q,
        cache.mesh_unit_cyl.clone(),
        liq_mat,
        Transform::from_translation(sim_to_world_xz(bpos.x, bpos.y, 1.48 + liq_h * 0.5))
            .with_scale(Vec3::new(34.0 * s, liq_h, 21.0 * s)),
    );

    let spin = if job.is_some() && !ready { elapsed_sec * 14.0 } else { 0.4 } as f32;
    emit_world_fx(
        commands,
        pool,
        fx_q,
        cache.mesh_blender_blade.clone(),
        cache.mat_metal.clone(),
        Transform::from_translation(sim_to_world_xz(bpos.x, bpos.y, 1.65))
            .with_rotation(Quat::from_rotation_y(spin)),
    );
    if job.is_some() && !ready {
        let bob_a = (elapsed_sec * 7.5).sin() * 4.5;
        let bob_b = (elapsed_sec * 6.8).cos() * 4.0;
        let white_mat = cache.get_unlit_mat(materials, Color::WHITE, 1.0);
        let accent_mat = cache.get_unlit_mat(materials, liquid_col, 1.0);
        emit_world_fx(
            commands,
            pool,
            fx_q,
            cache.mesh_sphere.clone(),
            white_mat.clone(),
            Transform::from_translation(sim_to_world_xz(
                bpos.x - 7.0,
                bpos.y,
                2.05 + (bob_a as f32) * s,
            ))
            .with_scale(Vec3::splat(2.8 * s)),
        );
        emit_world_fx(
            commands,
            pool,
            fx_q,
            cache.mesh_sphere.clone(),
            white_mat,
            Transform::from_translation(sim_to_world_xz(
                bpos.x + 8.0,
                bpos.y,
                2.45 - (bob_a as f32) * s,
            ))
            .with_scale(Vec3::splat(2.2 * s)),
        );
        emit_world_fx(
            commands,
            pool,
            fx_q,
            cache.mesh_sphere.clone(),
            accent_mat,
            Transform::from_translation(sim_to_world_xz(
                bpos.x + bob_b,
                bpos.y,
                2.25 + (bob_a as f32) * 0.6 * s,
            ))
            .with_scale(Vec3::splat(3.2 * s)),
        );
    } else if ready {
        let ready_pulse = ((elapsed_sec * 4.2).sin() * 0.5 + 0.5) as f32;
        let ready_ring_mat = cache.get_unlit_mat(materials, THEME.ui.gold, 0.52 + 0.30 * ready_pulse);
        emit_world_fx(
            commands,
            pool,
            fx_q,
            cache.mesh_ring.clone(),
            ready_ring_mat,
            Transform::from_translation(sim_to_world_xz(bpos.x, bpos.y + 8.0, 0.18))
                .with_scale(Vec3::new(
                    (57.0 + ready_pulse * 5.0) * s,
                    1.0,
                    (34.5 + ready_pulse * 3.2) * s,
                )),
        );
        let gold_mat = cache.get_unlit_mat(materials, THEME.ui.gold, 0.96);
        let mint_mat = cache.get_unlit_mat(materials, THEME.ui.emerald_light, 0.96);
        for idx in 0..3usize {
            let phase = (elapsed_sec as f32) * 2.4 + (idx as f32) * std::f32::consts::TAU / 3.0;
            let ox = phase.cos() * 14.0;
            let oy = phase.sin() * 9.5;
            let oz = 4.18 + (phase * 1.7).sin() * 0.24;
            let mat = if idx % 2 == 0 { gold_mat.clone() } else { mint_mat.clone() };
            emit_world_fx(
                commands,
                pool,
                fx_q,
                cache.mesh_sphere.clone(),
                mat,
                Transform::from_translation(sim_to_world_xz(
                    bpos.x + ox as f64,
                    bpos.y + oy as f64,
                    oz,
                ))
                .with_scale(Vec3::splat((2.5 + if idx == 0 { 0.6 } else { 0.0 }) * s)),
            );
        }
    }

    let dial_col = if ready {
        Color::srgb_u8(0x4A, 0xDE, 0x80)
    } else if job.is_some() {
        Color::srgb_u8(0x38, 0xBD, 0xF8)
    } else {
        Color::srgb_u8(0xFD, 0xE0, 0x47)
    };
    let dial_mat = cache.get_unlit_mat(materials, dial_col, 1.0);
    emit_world_fx(
        commands,
        pool,
        fx_q,
        cache.mesh_sphere.clone(),
        dial_mat.clone(),
        Transform::from_translation(sim_to_world_xz(bpos.x - 14.0, bpos.y + 16.0, 0.85))
            .with_scale(Vec3::splat(3.8 * s)),
    );
    let bar_bg = cache.get_unlit_mat(materials, Color::srgb_u8(0x1E, 0x29, 0x3B), 1.0);
    emit_world_fx(
        commands,
        pool,
        fx_q,
        cache.mesh_unit_box.clone(),
        bar_bg,
        Transform::from_translation(sim_to_world_xz(bpos.x + 7.0, bpos.y + 16.0, 0.85))
            .with_scale(Vec3::new(26.0 * s, 6.0 * s, 2.0 * s)),
    );
    if job.is_some() {
        let p_fill =
            (24.0 * (if ready { 100.0 } else { pct as f64 }) / 100.0).max(4.0) as f32 * s;
        emit_world_fx(
            commands,
            pool,
            fx_q,
            cache.mesh_unit_box.clone(),
            dial_mat,
            Transform::from_translation(
                sim_to_world_xz(bpos.x + 7.0, bpos.y + 16.5, 0.85)
                    - Vec3::new((24.0 * s - p_fill) * 0.5, 0.0, 0.0),
            )
            .with_scale(Vec3::new(p_fill, 4.0 * s, 2.0 * s)),
        );
    }

    let label = if ready {
        pick(lang, "Блендер - ГОТОВО! [E]", "Blender - READY! [E]").to_string()
    } else if job.is_some() {
        if near_blender {
            match lang {
                AppLanguage::Ru => format!("Блендер - {pct}% [E]"),
                AppLanguage::En => format!("Blender - {pct}% [E]"),
            }
        } else {
            match lang {
                AppLanguage::Ru => format!("Блендер - {pct}%"),
                AppLanguage::En => format!("Blender - {pct}%"),
            }
        }
    } else if near_blender {
        pick(lang, "Блендер - [E]", "Blender - [E]").to_string()
    } else {
        pick(lang, "Блендер", "Blender").to_string()
    };
    let text_col = if ready {
        THEME.ui.emerald_light
    } else if near_blender {
        Color::srgb_u8(0xFD, 0xE0, 0x47)
    } else {
        THEME.ui.cream_text
    };
    labels
        .items
        .push((sim_to_world_xz(bpos.x, bpos.y, 4.45), label, text_col, 14.5));
}

#[allow(clippy::too_many_arguments)]
fn sync_robo_station(
    commands: &mut Commands,
    pool: &mut WorldFxPool,
    fx_q: &mut WorldFxQuery,
    cat: &GameCatalog,
    save: &GameSaveState,
    lang: AppLanguage,
    near_robo: bool,
    elapsed_sec: f64,
    view_min_x: f64,
    view_max_x: f64,
    view_min_y: f64,
    view_max_y: f64,
    cache: &mut WorldAssetCache,
    labels: &mut PendingWorldLabels,
    materials: &mut Assets<StandardMaterial>,
) {
    let rpos = &cat.constants.robo_station_pos;
    if rpos.x < view_min_x || rpos.x > view_max_x || rpos.y < view_min_y || rpos.y > view_max_y {
        return;
    }
    let s = SIM_TO_WORLD;
    let enough_bees = (save.bees.len() as u32) >= cat.robo.robo_required_bees;
    let run_active = save
        .robo_challenge
        .as_ref()
        .and_then(|r| r.active_run.as_ref())
        .is_some_and(|r| r.active);

    let ring_fill = if run_active {
        Color::srgb_u8(0x22, 0xD3, 0xEE)
    } else if enough_bees {
        Color::srgb_u8(0x06, 0xB6, 0xD4)
    } else {
        Color::srgb_u8(0x64, 0x74, 0x8B)
    };
    let ring_stroke = if near_robo {
        Color::srgb_u8(0xFD, 0xE0, 0x47)
    } else if run_active {
        Color::srgb_u8(0x67, 0xE8, 0xF9)
    } else if enough_bees {
        Color::srgb_u8(0x22, 0xD3, 0xEE)
    } else {
        Color::srgb_u8(0x94, 0xA3, 0xB8)
    };
    let fill_mat = cache.get_unlit_mat(materials, ring_fill, 0.20);
    let stroke_mat = cache.get_unlit_mat(materials, ring_stroke, 0.90);

    emit_world_fx(
        commands,
        pool,
        fx_q,
        cache.mesh_disc.clone(),
        fill_mat,
        Transform::from_translation(sim_to_world_xz(rpos.x, rpos.y + 8.0, 0.14))
            .with_scale(Vec3::new(54.0 * s, 1.0, 32.0 * s)),
    );
    emit_world_fx(
        commands,
        pool,
        fx_q,
        cache.mesh_ring.clone(),
        stroke_mat,
        Transform::from_translation(sim_to_world_xz(rpos.x, rpos.y + 8.0, 0.16))
            .with_scale(Vec3::new(54.0 * s, 1.0, 32.0 * s)),
    );

    if !cache.using_glb_stations {
        emit_world_fx(
            commands,
            pool,
            fx_q,
            cache.mesh_robo_chassis.clone(),
            cache.mat_metal.clone(),
            Transform::from_translation(sim_to_world_xz(rpos.x, rpos.y, 0.12)),
        );
    }

    let pulse = (elapsed_sec * 4.5).sin() * 0.5 + 0.5;
    let screen_col = if run_active {
        Color::srgb_u8(0x38, 0xBD, 0xF8)
    } else if near_robo {
        Color::srgb_u8(0xFD, 0xE0, 0x47)
    } else if enough_bees {
        Color::srgb_u8(0x22, 0xD3, 0xEE)
    } else {
        Color::srgb_u8(0x47, 0x55, 0x69)
    };
    let screen_mat = cache.get_unlit_mat(materials, screen_col, 0.78 + 0.22 * (pulse as f32));
    emit_world_fx(
        commands,
        pool,
        fx_q,
        cache.mesh_unit_box.clone(),
        screen_mat,
        Transform::from_translation(sim_to_world_xz(rpos.x, rpos.y + 13.5, 2.68))
            .with_scale(Vec3::new(34.0 * s, 1.32, 2.0 * s)),
    );

    let spin = (elapsed_sec * if run_active { 6.0 } else { 2.0 }) as f32;
    let beacon_col = if run_active {
        Color::srgb_u8(0x4A, 0xDE, 0x80)
    } else if enough_bees {
        Color::srgb_u8(0x22, 0xD3, 0xEE)
    } else {
        Color::srgb_u8(0xF8, 0x71, 0x71)
    };
    let beacon_mat = cache.get_unlit_mat(materials, beacon_col, 0.96);
    emit_world_fx(
        commands,
        pool,
        fx_q,
        cache.mesh_sphere.clone(),
        beacon_mat.clone(),
        Transform::from_translation(sim_to_world_xz(rpos.x, rpos.y - 2.0, 4.92))
            .with_scale(Vec3::splat(5.2 * s)),
    );
    emit_world_fx(
        commands,
        pool,
        fx_q,
        cache.mesh_unit_box.clone(),
        beacon_mat,
        Transform::from_translation(sim_to_world_xz(rpos.x, rpos.y - 2.0, 4.45))
            .with_rotation(Quat::from_rotation_y(spin))
            .with_scale(Vec3::new(22.0 * s, 2.5 * s, 3.5 * s)),
    );

    let pulse_f = pulse as f32;
    let holo_col_mat = cache.get_unlit_mat(materials, screen_col, 0.18 + 0.09 * pulse_f);
    emit_world_fx(
        commands,
        pool,
        fx_q,
        cache.mesh_unit_cyl.clone(),
        holo_col_mat,
        Transform::from_translation(sim_to_world_xz(rpos.x, rpos.y - 2.0, 5.55))
            .with_scale(Vec3::new(9.5 * s, 1.45 + 0.25 * pulse_f, 9.5 * s)),
    );
    let holo_ring_mat = cache.get_unlit_mat(materials, ring_stroke, 0.86);
    emit_world_fx(
        commands,
        pool,
        fx_q,
        cache.mesh_ring.clone(),
        holo_ring_mat,
        Transform::from_translation(sim_to_world_xz(rpos.x, rpos.y - 2.0, 5.18))
            .with_rotation(
                Quat::from_rotation_y(
                    -(elapsed_sec as f32) * THEME.atmosphere.station_holo_ring_speed,
                ) * Quat::from_rotation_x(0.26),
            )
            .with_scale(Vec3::splat((16.5 + pulse_f * 2.4) * s)),
    );
    if run_active {
        let active_ring_mat = cache.get_unlit_mat(materials, THEME.ui.gold, 0.88);
        emit_world_fx(
            commands,
            pool,
            fx_q,
            cache.mesh_ring.clone(),
            active_ring_mat,
            Transform::from_translation(sim_to_world_xz(rpos.x, rpos.y - 2.0, 5.42))
                .with_rotation(
                    Quat::from_rotation_y(
                        (elapsed_sec as f32) * (THEME.atmosphere.station_holo_ring_speed * 1.4),
                    ) * Quat::from_rotation_x(-0.24),
                )
                .with_scale(Vec3::splat((12.5 + (1.0 - pulse_f) * 2.2) * s)),
        );
    }

    let label = if run_active {
        if near_robo {
            pick(lang, "Робо-Терминал (Активен) [E]", "Robo Terminal (Active) [E]").to_string()
        } else {
            pick(lang, "Робо-Терминал (Активен)", "Robo Terminal (Active)").to_string()
        }
    } else if !enough_bees {
        match lang {
            AppLanguage::Ru => format!("Робо-Терминал (Нужно {} пчёл)", cat.robo.robo_required_bees),
            AppLanguage::En => format!("Robo Terminal (Need {} bees)", cat.robo.robo_required_bees),
        }
    } else if near_robo {
        pick(lang, "Робо-Терминал - [E]", "Robo Terminal - [E]").to_string()
    } else {
        pick(lang, "Робо-Терминал", "Robo Terminal").to_string()
    };
    let text_col = if near_robo {
        Color::srgb_u8(0xFD, 0xE0, 0x47)
    } else if enough_bees {
        Color::srgb_u8(0x67, 0xE8, 0xF9)
    } else {
        THEME.ui.cream_text
    };
    labels
        .items
        .push((sim_to_world_xz(rpos.x, rpos.y, 5.25), label, text_col, 14.5));
}

fn sync_world_labels_ui_system(
    labels: Res<PendingWorldLabels>,
    cam_q: Query<(&Camera, &GlobalTransform), With<MainWorldCameraMarker>>,
    mut ui_q: Query<(
        &WorldLabelUiSlot,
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
            let left = Val::Px(vp.x - 130.0);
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

/// Bevy-плагин рендера статического и динамического 3D-мира (`GAME-RENDER-WORLD`).
pub struct WorldRenderPlugin;

impl Plugin for WorldRenderPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<WorldAssetCache>()
            .init_resource::<WorldFxPool>()
            .init_resource::<PendingWorldLabels>()
            .add_systems(Startup, setup_world_labels_ui)
            .add_systems(
                Update,
                sync_world_dynamic_system.in_set(GameUpdateSet::Render),
            )
            .add_systems(
                PostUpdate,
                sync_world_labels_ui_system.after(bevy::transform::TransformSystems::Propagate),
            );
    }
}

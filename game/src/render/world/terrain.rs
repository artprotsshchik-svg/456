//! Ландшафт макро-чанков, сланцевые квадратные плиты тропинок (эталон BSS), декор мира в стиле Roblox и площадь улья.

use bevy::prelude::*;
use roymed_core::catalog::GameCatalog;
use roymed_core::random::hash2d;
use roymed_core::types::FieldId;

use crate::render::mesh_builder::ColorMeshBuilder;
use crate::render::types::{sim_to_world_xz, SIM_TO_WORLD};
use crate::theme::{CHUNK_SIZE, THEME, TILE_GRID};

use super::decor::is_clear_decor_spot;

pub(super) const MACRO_CHUNK_SPAN_CHUNKS: i32 = 3;

#[inline]
pub(super) fn field_lawn_palette(_id: FieldId) -> (Color, Color) {
    (
        THEME.world.grass_uniform_base,
        THEME.world.grass_uniform_alt,
    )
}

#[inline]
pub(super) fn lerp_color(a: Color, b: Color, t: f32) -> Color {
    let sa = LinearRgba::from(a);
    let sb = LinearRgba::from(b);
    let u = t.clamp(0.0, 1.0);
    Color::LinearRgba(LinearRgba::new(
        sa.red + (sb.red - sa.red) * u,
        sa.green + (sb.green - sa.green) * u,
        sa.blue + (sb.blue - sa.blue) * u,
        sa.alpha + (sb.alpha - sa.alpha) * u,
    ))
}

#[inline]
fn smooth01(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn value_noise(x: f64, y: f64) -> f64 {
    let x0 = x.floor();
    let y0 = y.floor();
    let (ix, iy) = (x0 as i32, y0 as i32);
    let (fx, fy) = (smooth01(x - x0), smooth01(y - y0));
    let a = hash2d(ix, iy);
    let b = hash2d(ix + 1, iy);
    let c = hash2d(ix, iy + 1);
    let d = hash2d(ix + 1, iy + 1);
    let top = a + (b - a) * fx;
    let bot = c + (d - c) * fx;
    top + (bot - top) * fy
}

fn ground_patch_weight(gx: i32, gy: i32) -> f32 {
    let (x, y) = (gx as f64 + 0.5, gy as f64 + 0.5);
    let k = THEME.world.ground_blob_tiles.max(1.0);
    let big = value_noise(x / k, y / k);
    let fine = value_noise(x / (k * 0.4) + 17.0, y / (k * 0.4) + 31.0);
    let m = THEME.world.ground_detail_mix.clamp(0.0, 1.0);
    let n = big * (1.0 - m) + fine * m;
    smooth01((n - 0.30) / 0.40) as f32
}

/// Однородная яркая зелёная роблоксовская трава для всей карты.
fn sample_blended_ground_color(
    _catalog: &GameCatalog,
    _wx: f64,
    _wy: f64,
    gx: i32,
    gy: i32,
) -> Color {
    let patch_w = ground_patch_weight(gx, gy);
    lerp_color(
        THEME.world.grass_uniform_base,
        THEME.world.grass_uniform_alt,
        patch_w,
    )
}

#[inline]
pub(super) fn push_ground_rect(
    mb: &mut ColorMeshBuilder,
    x1: f64,
    y1: f64,
    x2: f64,
    y2: f64,
    y_up: f32,
    color: Color,
) {
    let a = sim_to_world_xz(x1, y1, y_up);
    let b = sim_to_world_xz(x2, y1, y_up);
    let c = sim_to_world_xz(x2, y2, y_up);
    let d = sim_to_world_xz(x1, y2, y_up);
    mb.push_quad_oriented(a, b, c, d, Vec3::Y, color);
}

/// Добавляет 3D квадратную сланцевую плитку тропинки с лёгким поворотом (`yaw_rad`),
/// как на эталонном скриншоте BSS.
fn push_rotated_ground_tile(
    mb: &mut ColorMeshBuilder,
    wx: f64,
    wy: f64,
    half_x_sim: f64,
    half_z_sim: f64,
    height: f32,
    yaw_rad: f32,
    top_col: Color,
    edge_col: Color,
) {
    let center = sim_to_world_xz(wx, wy, 0.0);
    let rot = Quat::from_rotation_y(yaw_rad);
    let hx = (half_x_sim as f32) * SIM_TO_WORLD;
    let hz = (half_z_sim as f32) * SIM_TO_WORLD;
    let y0 = -0.015_f32;
    let y1 = y0 + height;

    let corners = [
        Vec3::new(-hx, 0.0, -hz),
        Vec3::new(hx, 0.0, -hz),
        Vec3::new(hx, 0.0, hz),
        Vec3::new(-hx, 0.0, hz),
    ];
    let bot: [Vec3; 4] = std::array::from_fn(|i| center + rot * (corners[i] + Vec3::Y * y0));
    let top: [Vec3; 4] = std::array::from_fn(|i| center + rot * (corners[i] + Vec3::Y * y1));

    mb.push_quad_oriented(top[0], top[1], top[2], top[3], Vec3::Y, top_col);
    for i in 0..4 {
        let j = (i + 1) % 4;
        let mid = (top[i] + top[j]) * 0.5 - center;
        let out = Vec3::new(mid.x, 0.0, mid.z).normalize_or_zero();
        mb.push_quad_oriented(bot[i], top[i], top[j], bot[j], out, edge_col);
    }
}

#[inline]
pub(super) fn push_ellipse_disc(
    mb: &mut ColorMeshBuilder,
    wx: f64,
    wy: f64,
    y_up: f32,
    rx: f64,
    ry: f64,
    segments: usize,
    color: Color,
) {
    let segs = segments.max(6);
    let center = sim_to_world_xz(wx, wy, y_up);
    for i in 0..segs {
        let a0 = (i as f64) * std::f64::consts::TAU / (segs as f64);
        let a1 = ((i + 1) as f64) * std::f64::consts::TAU / (segs as f64);
        let p0 = sim_to_world_xz(wx + a0.cos() * rx, wy + a0.sin() * ry, y_up);
        let p1 = sim_to_world_xz(wx + a1.cos() * rx, wy + a1.sin() * ry, y_up);
        mb.push_tri_oriented(center, p1, p0, Vec3::Y, color);
    }
}

#[inline]
pub(super) fn push_world_segment_bar(
    mb: &mut ColorMeshBuilder,
    x1: f64,
    y1: f64,
    x2: f64,
    y2: f64,
    y_up: f32,
    width_sim: f64,
    height_sim: f64,
    color: Color,
) {
    let dx = x2 - x1;
    let dy = y2 - y1;
    let len = dx.hypot(dy);
    if len < 0.1 {
        return;
    }
    let nx = (-dy / len) * (width_sim * 0.5);
    let ny = (dx / len) * (width_sim * 0.5);
    let s = SIM_TO_WORLD;
    let h = (height_sim as f32) * s;
    let hy = h * 0.5;

    let p00 = sim_to_world_xz(x1 - nx, y1 - ny, y_up);
    let p10 = sim_to_world_xz(x2 - nx, y2 - ny, y_up);
    let p11 = sim_to_world_xz(x2 + nx, y2 + ny, y_up);
    let p01 = sim_to_world_xz(x1 + nx, y1 + ny, y_up);

    let b00 = p00 - Vec3::Y * hy;
    let b10 = p10 - Vec3::Y * hy;
    let b11 = p11 - Vec3::Y * hy;
    let b01 = p01 - Vec3::Y * hy;
    let t00 = p00 + Vec3::Y * hy;
    let t10 = p10 + Vec3::Y * hy;
    let t11 = p11 + Vec3::Y * hy;
    let t01 = p01 + Vec3::Y * hy;

    mb.push_quad_oriented(t00, t10, t11, t01, Vec3::Y, color);
    if h > 0.002 {
        let side_n = (sim_to_world_xz(x1 + nx, y1 + ny, 0.0) - sim_to_world_xz(x1, y1, 0.0))
            .normalize_or_zero();
        let fwd = (p10 - p00).normalize_or_zero();
        mb.push_quad_oriented(b01, b11, t11, t01, side_n, color);
        mb.push_quad_oriented(b10, b00, t00, t10, -side_n, color);
        mb.push_quad_oriented(b00, b01, t01, t00, -fwd, color);
        mb.push_quad_oriented(b11, b10, t10, t11, fwd, color);
    }
}

/// Строит статический меш макро-чанка `3×3` (`1080×1080` px) с яркой зелёной травой,
/// разбросанными сланцевыми квадратными плитами-шагами на дорогах, внешними стенами мира
/// и крупным блочным декором Roblox в свободных зонах.
pub fn build_world_macro_chunk_mesh(catalog: &GameCatalog, macro_x: i32, macro_y: i32) -> Mesh {
    let mut mb = ColorMeshBuilder::new();
    let base_cx = macro_x * MACRO_CHUNK_SPAN_CHUNKS;
    let base_cy = macro_y * MACRO_CHUNK_SPAN_CHUNKS;
    let macro_min_x = (base_cx as f64) * CHUNK_SIZE;
    let macro_min_y = (base_cy as f64) * CHUNK_SIZE;
    let macro_max_x = ((base_cx + MACRO_CHUNK_SPAN_CHUNKS) as f64) * CHUNK_SIZE;
    let macro_max_y = ((base_cy + MACRO_CHUNK_SPAN_CHUNKS) as f64) * CHUNK_SIZE;
    let tile_sz = CHUNK_SIZE / (TILE_GRID as f64);
    let wall_inset = catalog.constants.world_half_size - 56.0;
    let s = SIM_TO_WORLD;

    for scy in 0..MACRO_CHUNK_SPAN_CHUNKS {
        for scx in 0..MACRO_CHUNK_SPAN_CHUNKS {
            let cx = base_cx + scx;
            let cy = base_cy + scy;
            let chunk_x0 = (cx as f64) * CHUNK_SIZE;
            let chunk_y0 = (cy as f64) * CHUNK_SIZE;

            // 1. Однородная зелёная трава Roblox
            for ty in 0..TILE_GRID {
                for tx in 0..TILE_GRID {
                    let wx = chunk_x0 + ((tx as f64) + 0.5) * tile_sz;
                    let wy = chunk_y0 + ((ty as f64) + 0.5) * tile_sz;
                    let col = sample_blended_ground_color(
                        catalog,
                        wx,
                        wy,
                        cx * TILE_GRID + tx,
                        cy * TILE_GRID + ty,
                    );
                    let x1 = chunk_x0 + (tx as f64) * tile_sz;
                    let y1 = chunk_y0 + (ty as f64) * tile_sz;
                    push_ground_rect(&mut mb, x1, y1, x1 + tile_sz, y1 + tile_sz, -0.025, col);
                }
            }

            // 2. Внешние блочные стены мира по периметру
            let chunk_x1 = chunk_x0 + CHUNK_SIZE;
            let chunk_y1 = chunk_y0 + CHUNK_SIZE;
            if chunk_x0 < -wall_inset {
                let x_end = (-wall_inset).min(chunk_x1);
                let cx_mid = ((chunk_x0 + x_end) * 0.5) as f32 * s;
                let cy_mid = ((chunk_y0 + chunk_y1) * 0.5) as f32 * s;
                let w = ((x_end - chunk_x0) as f32) * s;
                let d = (CHUNK_SIZE as f32) * s;
                mb.push_box(Vec3::new(cx_mid, 0.35, cy_mid), Vec3::new(w, 0.72, d), THEME.world.outer_wall);
                mb.push_box(
                    Vec3::new(((x_end - 8.0).max(chunk_x0 + 4.0) as f32) * s, 0.74, cy_mid),
                    Vec3::new(16.0 * s, 0.16, d),
                    THEME.world.outer_wall_top,
                );
            }
            if chunk_x1 > wall_inset {
                let x_start = wall_inset.max(chunk_x0);
                let cx_mid = ((x_start + chunk_x1) * 0.5) as f32 * s;
                let cy_mid = ((chunk_y0 + chunk_y1) * 0.5) as f32 * s;
                let w = ((chunk_x1 - x_start) as f32) * s;
                let d = (CHUNK_SIZE as f32) * s;
                mb.push_box(Vec3::new(cx_mid, 0.35, cy_mid), Vec3::new(w, 0.72, d), THEME.world.outer_wall);
                mb.push_box(
                    Vec3::new(((x_start + 8.0).min(chunk_x1 - 4.0) as f32) * s, 0.74, cy_mid),
                    Vec3::new(16.0 * s, 0.16, d),
                    THEME.world.outer_wall_top,
                );
            }
            if chunk_y0 < -wall_inset {
                let y_end = (-wall_inset).min(chunk_y1);
                let cx_mid = ((chunk_x0 + chunk_x1) * 0.5) as f32 * s;
                let cy_mid = ((chunk_y0 + y_end) * 0.5) as f32 * s;
                let w = (CHUNK_SIZE as f32) * s;
                let d = ((y_end - chunk_y0) as f32) * s;
                mb.push_box(Vec3::new(cx_mid, 0.35, cy_mid), Vec3::new(w, 0.72, d), THEME.world.outer_wall);
                mb.push_box(
                    Vec3::new(cx_mid, 0.74, ((y_end - 8.0).max(chunk_y0 + 4.0) as f32) * s),
                    Vec3::new(w, 0.16, 16.0 * s),
                    THEME.world.outer_wall_top,
                );
            }
            if chunk_y1 > wall_inset {
                let y_start = wall_inset.max(chunk_y0);
                let cx_mid = ((chunk_x0 + chunk_x1) * 0.5) as f32 * s;
                let cy_mid = ((y_start + chunk_y1) * 0.5) as f32 * s;
                let w = (CHUNK_SIZE as f32) * s;
                let d = ((chunk_y1 - y_start) as f32) * s;
                mb.push_box(Vec3::new(cx_mid, 0.35, cy_mid), Vec3::new(w, 0.72, d), THEME.world.outer_wall);
                mb.push_box(
                    Vec3::new(cx_mid, 0.74, ((y_start + 8.0).min(chunk_y1 - 4.0) as f32) * s),
                    Vec3::new(w, 0.16, 16.0 * s),
                    THEME.world.outer_wall_top,
                );
            }

            // 3. Детерминированный разнообразный декор из детализированных параллелепипедов (случайный размер и поворот)
            let specs = sample_chunk_decor_specs(catalog, cx, cy, wall_inset);
            for spec in &specs {
                append_detailed_cuboid_decor(&mut mb, spec);
            }
        }
    }

    // 4. Разрозненные, слегка повёрнутые квадратные сланцевые плиты тропинок (эталон BSS)
    for (road_idx, road) in catalog.road_segments.iter().enumerate() {
        if road.x2 < macro_min_x - 80.0
            || road.x1 > macro_max_x + 80.0
            || road.y2 < macro_min_y - 80.0
            || road.y1 > macro_max_y + 80.0
        {
            continue;
        }
        let step = 62.0;
        let col_start = (road.x1 / step).floor() as i32;
        let col_end = (road.x2 / step).ceil() as i32;
        let row_start = (road.y1 / step).floor() as i32;
        let row_end = (road.y2 / step).ceil() as i32;

        for row in row_start..=row_end {
            for col in col_start..=col_end {
                let h_presence = hash2d(
                    col * 41 + (road_idx as i32) * 17,
                    row * 67 - (road_idx as i32) * 29,
                );
                if h_presence < 0.24 {
                    continue;
                }
                let jx = (hash2d(col * 13 + 7, row * 23) - 0.5) * 26.0;
                let jy = (hash2d(col * 31 - 3, row * 19) - 0.5) * 26.0;
                let tx = (col as f64 + 0.5) * step + jx;
                let ty = (row as f64 + 0.5) * step + jy;
                if tx < road.x1 - 12.0
                    || tx > road.x2 + 12.0
                    || ty < road.y1 - 12.0
                    || ty > road.y2 + 12.0
                {
                    continue;
                }
                // Каждая плита спавнится строго одним макро-чанком (без дублей на границах)
                if tx < macro_min_x || tx >= macro_max_x || ty < macro_min_y || ty >= macro_max_y {
                    continue;
                }
                let size_x = 18.0 + hash2d(col * 11, row * 5) * 10.0;
                let size_z = 16.0 + hash2d(col * 5, row * 11) * 10.0;
                let yaw = ((hash2d(col * 29 + 3, row * 37 - 1) - 0.5) * 0.56) as f32;
                let shade = hash2d(col * 19, row * 43) as f32;
                let top_col = lerp_color(
                    THEME.world.road_slate_tile,
                    THEME.world.road_slate_highlight,
                    shade * 0.65,
                );
                let h_tile = 0.065 + shade * 0.035;
                push_rotated_ground_tile(
                    &mut mb,
                    tx,
                    ty,
                    size_x,
                    size_z,
                    h_tile,
                    yaw,
                    top_col,
                    THEME.world.road_slate_dark,
                );
            }
        }
    }

    mb.build()
}

#[derive(Debug, Clone, Copy)]
pub(super) enum CuboidDecorKind {
    OakTree,
    SpruceTree,
    BoulderCluster,
    BerryBush,
    HoneyCrateBarrel,
    MushroomClump,
    LanternWaypost,
    TimberFence,
    CrystalOutcrop,
    PlanterBox,
}

#[derive(Debug, Clone, Copy)]
pub(super) struct ChunkDecorSpec {
    pub wx: f64,
    pub wy: f64,
    pub scale_mul: f64,
    pub yaw: f32,
    pub kind: CuboidDecorKind,
    pub min_x_sim: f64,
    pub max_x_sim: f64,
    pub min_y_sim: f64,
    pub max_y_sim: f64,
    pub top_alt: f64,
    pub walkable_top: bool,
}

#[derive(Debug, Clone, Copy)]
struct DecorFootprint {
    min_x: f64,
    max_x: f64,
    min_y: f64,
    max_y: f64,
}

impl DecorFootprint {
    fn empty() -> Self {
        Self {
            min_x: f64::INFINITY,
            max_x: f64::NEG_INFINITY,
            min_y: f64::INFINITY,
            max_y: f64::NEG_INFINITY,
        }
    }

    fn include_rot_box(&mut self, ox: f64, oz: f64, w: f64, d: f64, box_yaw: f32) {
        let (sn, cs) = (box_yaw as f64).sin_cos();
        let abs_cs = cs.abs();
        let abs_sn = sn.abs();
        let hx = 0.5 * (w * abs_cs + d * abs_sn);
        let hz = 0.5 * (w * abs_sn + d * abs_cs);
        self.min_x = self.min_x.min(ox - hx);
        self.max_x = self.max_x.max(ox + hx);
        self.min_y = self.min_y.min(oz - hz);
        self.max_y = self.max_y.max(oz + hz);
    }
}

#[inline]
fn next_decor_rand(state: &mut u64) -> f64 {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^= z >> 31;
    ((z >> 11) as f64) * (1.0 / ((1u64 << 53) as f64))
}

fn pick_location_decor_kind(
    roll: f64,
    wx: f64,
    wy: f64,
    region_bias: f64,
) -> CuboidDecorKind {
    // Выраженная региональная и широтная вариативность амбиента по карте
    if wy < -1500.0 {
        // Северный горный пояс: хвойные массивы, валуны, кристаллы, деревянные изгороди
        if roll < 0.34 {
            CuboidDecorKind::SpruceTree
        } else if roll < 0.56 {
            CuboidDecorKind::BoulderCluster
        } else if roll < 0.70 {
            CuboidDecorKind::CrystalOutcrop
        } else if roll < 0.78 {
            CuboidDecorKind::OakTree
        } else if roll < 0.86 {
            CuboidDecorKind::TimberFence
        } else if roll < 0.92 {
            CuboidDecorKind::LanternWaypost
        } else if roll < 0.96 {
            CuboidDecorKind::MushroomClump
        } else {
            CuboidDecorKind::HoneyCrateBarrel
        }
    } else if wy > 1250.0 {
        // Тёплый южный пояс: пышные дубы, ягодные кусты, грибные поляны, клумбы и бочки мёда
        if roll < 0.25 {
            CuboidDecorKind::OakTree
        } else if roll < 0.42 {
            CuboidDecorKind::BerryBush
        } else if roll < 0.56 {
            CuboidDecorKind::MushroomClump
        } else if roll < 0.68 {
            CuboidDecorKind::HoneyCrateBarrel
        } else if roll < 0.78 {
            CuboidDecorKind::PlanterBox
        } else if roll < 0.87 {
            CuboidDecorKind::BoulderCluster
        } else if roll < 0.93 {
            CuboidDecorKind::LanternWaypost
        } else if roll < 0.97 {
            CuboidDecorKind::SpruceTree
        } else {
            CuboidDecorKind::TimberFence
        }
    } else if region_bias < 0.33 {
        // Локальные рощи и грибные опушки
        if roll < 0.28 {
            CuboidDecorKind::OakTree
        } else if roll < 0.48 {
            CuboidDecorKind::SpruceTree
        } else if roll < 0.64 {
            CuboidDecorKind::BerryBush
        } else if roll < 0.76 {
            CuboidDecorKind::MushroomClump
        } else if roll < 0.86 {
            CuboidDecorKind::BoulderCluster
        } else if roll < 0.92 {
            CuboidDecorKind::TimberFence
        } else if roll < 0.96 {
            CuboidDecorKind::LanternWaypost
        } else {
            CuboidDecorKind::HoneyCrateBarrel
        }
    } else if region_bias < 0.66 {
        // Открытые луга с пасечными ящиками, клумбами и фонарями вдоль зон
        let edge_boost = (wx.abs() / 4800.0).clamp(0.0, 0.14);
        if roll < 0.18 + edge_boost {
            CuboidDecorKind::OakTree
        } else if roll < 0.34 {
            CuboidDecorKind::BerryBush
        } else if roll < 0.48 {
            CuboidDecorKind::HoneyCrateBarrel
        } else if roll < 0.60 {
            CuboidDecorKind::PlanterBox
        } else if roll < 0.72 {
            CuboidDecorKind::BoulderCluster
        } else if roll < 0.82 {
            CuboidDecorKind::LanternWaypost
        } else if roll < 0.90 {
            CuboidDecorKind::SpruceTree
        } else if roll < 0.96 {
            CuboidDecorKind::TimberFence
        } else {
            CuboidDecorKind::CrystalOutcrop
        }
    } else {
        // Каменистые поляны с елями и кристаллами
        if roll < 0.26 {
            CuboidDecorKind::SpruceTree
        } else if roll < 0.48 {
            CuboidDecorKind::BoulderCluster
        } else if roll < 0.62 {
            CuboidDecorKind::CrystalOutcrop
        } else if roll < 0.74 {
            CuboidDecorKind::OakTree
        } else if roll < 0.84 {
            CuboidDecorKind::MushroomClump
        } else if roll < 0.92 {
            CuboidDecorKind::BerryBush
        } else if roll < 0.96 {
            CuboidDecorKind::TimberFence
        } else {
            CuboidDecorKind::PlanterBox
        }
    }
}

fn make_chunk_decor_spec(
    wx: f64,
    wy: f64,
    scale_mul: f64,
    yaw: f32,
    kind: CuboidDecorKind,
) -> ChunkDecorSpec {
    let s = SIM_TO_WORLD as f64;
    let m = scale_mul;
    let (sn_y, cs_y) = (yaw as f64).sin_cos();
    let rot_off_sim = |ox: f64, oz: f64| -> (f64, f64) {
        (ox * cs_y - oz * sn_y, ox * sn_y + oz * cs_y)
    };
    let mut fp = DecorFootprint::empty();

    let (top_alt, walkable_top) = match kind {
        CuboidDecorKind::OakTree => {
            fp.include_rot_box(0.0, 0.0, 14.5 * m, 14.5 * m, yaw);
            for &(rx, rz, a) in &[
                (9.0 * m, 0.0, 0.0_f32),
                (-9.0 * m, 0.0, 0.0),
                (0.0, 9.0 * m, 1.57),
                (0.0, -9.0 * m, 1.57),
            ] {
                let (ox, oz) = rot_off_sim(rx, rz);
                fp.include_rot_box(ox, oz, 11.0 * m, 7.0 * m, yaw + a);
            }
            ((6.18 * m) / s, false)
        }
        CuboidDecorKind::SpruceTree => {
            fp.include_rot_box(0.0, 0.0, 13.0 * m, 13.0 * m, yaw);
            for &(rx, rz) in &[(7.0 * m, 0.0), (-7.0 * m, 0.0), (0.0, 7.0 * m), (0.0, -7.0 * m)] {
                let (ox, oz) = rot_off_sim(rx, rz);
                fp.include_rot_box(ox, oz, 8.0 * m, 6.0 * m, yaw);
            }
            ((5.75 * m) / s, false)
        }
        CuboidDecorKind::BoulderCluster => {
            fp.include_rot_box(0.0, 0.0, 40.0 * m, 34.0 * m, yaw);
            let (p2x, p2z) = rot_off_sim(14.0 * m, -9.0 * m);
            fp.include_rot_box(p2x, p2z, 24.0 * m, 22.0 * m, yaw + 0.55);
            let (p3x, p3z) = rot_off_sim(-11.0 * m, 8.0 * m);
            fp.include_rot_box(p3x, p3z, 20.0 * m, 18.0 * m, yaw - 0.35);
            let (px, pz) = rot_off_sim(-19.0 * m, -12.0 * m);
            fp.include_rot_box(px, pz, 10.0 * m, 9.0 * m, yaw + 0.9);
            ((1.62 * m) / s, true)
        }
        CuboidDecorKind::BerryBush => {
            fp.include_rot_box(0.0, 0.0, 32.0 * m, 28.0 * m, yaw);
            let (sx, sz) = rot_off_sim(8.0 * m, 6.0 * m);
            fp.include_rot_box(sx, sz, 22.0 * m, 20.0 * m, yaw + 0.45);
            ((1.72 * m) / s, false)
        }
        CuboidDecorKind::HoneyCrateBarrel => {
            let (c1x, c1z) = rot_off_sim(-8.0 * m, 0.0);
            fp.include_rot_box(c1x, c1z, 23.2 * m, 23.2 * m, yaw + 0.15);
            let (c2x, c2z) = rot_off_sim(11.0 * m, 4.0 * m);
            fp.include_rot_box(c2x, c2z, 16.0 * m, 16.0 * m, yaw - 0.25);
            ((1.35 * m) / s, true)
        }
        CuboidDecorKind::MushroomClump => {
            for &(mx, mz, cw) in &[
                (0.0, 0.0, 26.0 * m),
                (13.0 * m, 8.0 * m, 18.0 * m),
                (-12.0 * m, -7.0 * m, 15.0 * m),
            ] {
                let (px, pz) = rot_off_sim(mx, mz);
                fp.include_rot_box(px, pz, cw, cw, yaw + 0.3);
            }
            ((1.65 * m) / s, false)
        }
        CuboidDecorKind::LanternWaypost => {
            fp.include_rot_box(0.0, 0.0, 14.0 * m, 14.0 * m, yaw);
            ((2.75 * m) / s, false)
        }
        CuboidDecorKind::TimberFence => {
            fp.include_rot_box(0.0, 0.0, 42.0 * m, 5.5 * m, yaw);
            ((1.44 * m) / s, false)
        }
        CuboidDecorKind::CrystalOutcrop => {
            fp.include_rot_box(0.0, 0.0, 28.0 * m, 26.0 * m, yaw);
            let (c2x, c2z) = rot_off_sim(9.0 * m, -4.0 * m);
            fp.include_rot_box(c2x, c2z, 7.5 * m, 7.5 * m, yaw - 0.5);
            let (c3x, c3z) = rot_off_sim(-8.0 * m, 5.0 * m);
            fp.include_rot_box(c3x, c3z, 7.0 * m, 7.0 * m, yaw + 0.9);
            ((2.50 * m) / s, false)
        }
        CuboidDecorKind::PlanterBox => {
            fp.include_rot_box(0.0, 0.0, 40.0 * m, 24.0 * m, yaw);
            ((0.77 * m) / s, true)
        }
    };

    ChunkDecorSpec {
        wx,
        wy,
        scale_mul,
        yaw,
        kind,
        min_x_sim: wx + fp.min_x,
        max_x_sim: wx + fp.max_x,
        min_y_sim: wy + fp.min_y,
        max_y_sim: wy + fp.max_y,
        top_alt,
        walkable_top,
    }
}

pub(super) fn sample_chunk_decor_specs(
    catalog: &GameCatalog,
    cx: i32,
    cy: i32,
    wall_inset: f64,
) -> Vec<ChunkDecorSpec> {
    let mut out: Vec<ChunkDecorSpec> = Vec::with_capacity(10);
    let chunk_x0 = (cx as f64) * CHUNK_SIZE;
    let chunk_y0 = (cy as f64) * CHUNK_SIZE;
    let base_mult = THEME.scales.decor_scale_mult;

    // Независимое стохастическое рассеивание без решётки 3×3: разная плотность по зонам и органические кластеры
    let mut rng = ((cx as i64).wrapping_mul(73_856_093) ^ (cy as i64).wrapping_mul(19_349_663)) as u64
        ^ 0xA24B_AED4_963E_E407;
    let region_bias = hash2d(cx.div_euclid(2) * 31 + 7, cy.div_euclid(2) * 47 - 11);
    let density_roll = next_decor_rand(&mut rng);
    let attempts = 4 + ((density_roll * 7.5 + region_bias * 2.5).floor() as usize).min(9);

    let margin = 22.0_f64;
    let span = (CHUNK_SIZE - margin * 2.0).max(40.0);

    for _ in 0..attempts {
        let wx = chunk_x0 + margin + next_decor_rand(&mut rng) * span;
        let wy = chunk_y0 + margin + next_decor_rand(&mut rng) * span;
        if !is_clear_decor_spot(catalog, wx, wy, wall_inset) {
            continue;
        }
        if out.iter().any(|p| (p.wx - wx).hypot(p.wy - wy) < 56.0) {
            continue;
        }

        let rand_sz = 0.58 + next_decor_rand(&mut rng) * 1.16;
        let scale_mul = (0.52 + 0.48 * base_mult * 0.5) * rand_sz;
        let yaw = (next_decor_rand(&mut rng) * std::f64::consts::TAU) as f32;
        let kind_roll = next_decor_rand(&mut rng);
        let kind = pick_location_decor_kind(kind_roll, wx, wy, region_bias);

        out.push(make_chunk_decor_spec(wx, wy, scale_mul, yaw, kind));

        // Спутники-кластеры рядом с крупными деревьями и скалами (без привязки к сетке)
        let is_anchor = matches!(
            kind,
            CuboidDecorKind::OakTree | CuboidDecorKind::SpruceTree | CuboidDecorKind::BoulderCluster
        );
        if is_anchor && next_decor_rand(&mut rng) < 0.48 {
            let sat_count = if next_decor_rand(&mut rng) < 0.35 { 2 } else { 1 };
            for _ in 0..sat_count {
                let s_ang = next_decor_rand(&mut rng) * std::f64::consts::TAU;
                let s_dist = 36.0 + next_decor_rand(&mut rng) * 34.0;
                let sx = (wx + s_ang.cos() * s_dist).clamp(chunk_x0 + 16.0, chunk_x0 + CHUNK_SIZE - 16.0);
                let sy = (wy + s_ang.sin() * s_dist).clamp(chunk_y0 + 16.0, chunk_y0 + CHUNK_SIZE - 16.0);
                if !is_clear_decor_spot(catalog, sx, sy, wall_inset) {
                    continue;
                }
                if out.iter().any(|p| (p.wx - sx).hypot(p.wy - sy) < 32.0) {
                    continue;
                }
                let sat_scale = scale_mul * (0.50 + next_decor_rand(&mut rng) * 0.28);
                let sat_yaw = (next_decor_rand(&mut rng) * std::f64::consts::TAU) as f32;
                let sat_pick = next_decor_rand(&mut rng);
                let sat_kind = if sat_pick < 0.34 {
                    CuboidDecorKind::BerryBush
                } else if sat_pick < 0.64 {
                    CuboidDecorKind::MushroomClump
                } else if sat_pick < 0.82 {
                    CuboidDecorKind::BoulderCluster
                } else if sat_pick < 0.92 {
                    CuboidDecorKind::HoneyCrateBarrel
                } else {
                    CuboidDecorKind::CrystalOutcrop
                };
                out.push(make_chunk_decor_spec(sx, sy, sat_scale, sat_yaw, sat_kind));
            }
        }
    }
    out
}

fn append_detailed_cuboid_decor(mb: &mut ColorMeshBuilder, spec: &ChunkDecorSpec) {
    let s = SIM_TO_WORLD;
    let m = spec.scale_mul as f32;
    let ds = s * m;
    let xz = Vec2::new((spec.wx as f32) * s, (spec.wy as f32) * s);
    let yaw = spec.yaw;
    let rot_off = |ox: f32, oz: f32| -> Vec2 {
        let (sn, cs) = yaw.sin_cos();
        Vec2::new(xz.x + ox * cs - oz * sn, xz.y + ox * sn + oz * cs)
    };

    match spec.kind {
        CuboidDecorKind::OakTree => {
            let bark = THEME.world.stump_bark;
            let bark_dark = ColorMeshBuilder::shade_color(bark, 0.80);
            // Корневые лапы-параллелепипеды
            for (rx, rz, a) in [(9.0 * ds, 0.0, 0.0), (-9.0 * ds, 0.0, 0.0), (0.0, 9.0 * ds, 1.57), (0.0, -9.0 * ds, 1.57)] {
                let p = rot_off(rx, rz);
                mb.push_rotated_box(Vec3::new(p.x, 0.35 * m, p.y), Vec3::new(11.0 * ds, 0.70 * m, 7.0 * ds), yaw + a, 0.16, bark_dark);
            }
            // Ствол и кроновые ветви
            mb.push_rotated_box(Vec3::new(xz.x, 1.75 * m, xz.y), Vec3::new(14.5 * ds, 3.5 * m, 14.5 * ds), yaw, 0.0, bark);
            let b1 = rot_off(12.0 * ds, 2.0 * ds);
            mb.push_rotated_box(Vec3::new(b1.x, 2.8 * m, b1.y), Vec3::new(16.0 * ds, 6.0 * ds, 6.0 * ds), yaw + 0.25, 0.42, bark_dark);
            let b2 = rot_off(-11.0 * ds, -4.0 * ds);
            mb.push_rotated_box(Vec3::new(b2.x, 2.55 * m, b2.y), Vec3::new(15.0 * ds, 5.5 * ds, 5.5 * ds), yaw - 0.3, -0.38, bark_dark);
            // Многоярусная пышная крона из перекрывающихся параллелепипедов
            let l1 = Color::srgb_u8(0x2E, 0x7D, 0x32);
            let l2 = Color::srgb_u8(0x43, 0xA0, 0x47);
            let l3 = Color::srgb_u8(0x66, 0xBB, 0x6A);
            mb.push_rotated_box(Vec3::new(xz.x, 3.85 * m, xz.y), Vec3::new(48.0 * ds, 1.85 * m, 44.0 * ds), yaw + 0.12, 0.0, l1);
            let c2 = rot_off(10.0 * ds, -8.0 * ds);
            mb.push_rotated_box(Vec3::new(c2.x, 4.75 * m, c2.y), Vec3::new(34.0 * ds, 1.55 * m, 34.0 * ds), yaw - 0.28, 0.0, l2);
            let c3 = rot_off(-9.0 * ds, 8.0 * ds);
            mb.push_rotated_box(Vec3::new(c3.x, 4.35 * m, c3.y), Vec3::new(30.0 * ds, 1.35 * m, 30.0 * ds), yaw + 0.42, 0.0, l2);
            mb.push_rotated_box(Vec3::new(xz.x, 5.65 * m, xz.y), Vec3::new(22.0 * ds, 1.05 * m, 22.0 * ds), yaw + 0.2, 0.0, l3);
            // Яркие плоды/цветки на ветках
            let fruit = rot_off(17.0 * ds, 10.0 * ds);
            mb.push_box(Vec3::new(fruit.x, 3.4 * m, fruit.y), Vec3::splat(5.5 * ds), Color::srgb_u8(0xFB, 0x71, 0x85));
        }
        CuboidDecorKind::SpruceTree => {
            mb.push_rotated_box(Vec3::new(xz.x, 1.55 * m, xz.y), Vec3::new(13.0 * ds, 3.1 * m, 13.0 * ds), yaw, 0.0, THEME.world.pine_trunk);
            for (rx, rz) in [(7.0 * ds, 0.0), (-7.0 * ds, 0.0), (0.0, 7.0 * ds), (0.0, -7.0 * ds)] {
                let p = rot_off(rx, rz);
                mb.push_rotated_box(Vec3::new(p.x, 0.28 * m, p.y), Vec3::new(8.0 * ds, 0.56 * m, 6.0 * ds), yaw, 0.0, THEME.world.pine_trunk);
            }
            let tiers = [
                (2.25 * m, 52.0 * ds, 1.15 * m, Color::srgb_u8(0x1B, 0x5E, 0x20)),
                (3.20 * m, 41.0 * ds, 1.05 * m, THEME.world.pine_foliage),
                (4.05 * m, 30.0 * ds, 0.95 * m, THEME.world.pine_foliage_light),
                (4.80 * m, 18.0 * ds, 0.85 * m, Color::srgb_u8(0x81, 0xC7, 0x84)),
            ];
            for (i, &(yy, ww, hh, col)) in tiers.iter().enumerate() {
                mb.push_rotated_box(Vec3::new(xz.x, yy, xz.y), Vec3::new(ww, hh, ww), yaw + (i as f32) * 0.38, 0.0, col);
            }
            mb.push_rotated_box(Vec3::new(xz.x, 5.45 * m, xz.y), Vec3::new(8.0 * ds, 0.60 * m, 8.0 * ds), yaw, 0.0, Color::srgb_u8(0xE2, 0xE8, 0xF0));
        }
        CuboidDecorKind::BoulderCluster => {
            let r_main = THEME.world.mountain_rock;
            let r_light = THEME.world.mountain_rock_light;
            let r_moss = Color::srgb_u8(0x4A, 0xDE, 0x80);
            mb.push_rotated_box(Vec3::new(xz.x, 0.72 * m, xz.y), Vec3::new(40.0 * ds, 1.44 * m, 34.0 * ds), yaw, 0.04, r_main);
            let p2 = rot_off(14.0 * ds, -9.0 * ds);
            mb.push_rotated_box(Vec3::new(p2.x, 0.48 * m, p2.y), Vec3::new(24.0 * ds, 0.96 * m, 22.0 * ds), yaw + 0.55, -0.06, r_light);
            let p3 = rot_off(-11.0 * ds, 8.0 * ds);
            mb.push_rotated_box(Vec3::new(p3.x, 1.38 * m, p3.y), Vec3::new(20.0 * ds, 0.65 * m, 18.0 * ds), yaw - 0.35, 0.0, r_light);
            mb.push_rotated_box(Vec3::new(xz.x, 1.50 * m, xz.y), Vec3::new(28.0 * ds, 0.18 * m, 22.0 * ds), yaw + 0.1, 0.0, r_moss);
            let peb = rot_off(-19.0 * ds, -12.0 * ds);
            mb.push_rotated_box(Vec3::new(peb.x, 0.22 * m, peb.y), Vec3::new(10.0 * ds, 0.44 * m, 9.0 * ds), yaw + 0.9, 0.0, r_main);
        }
        CuboidDecorKind::BerryBush => {
            let b1 = Color::srgb_u8(0x16, 0xA3, 0x4A);
            let b2 = Color::srgb_u8(0x22, 0xC5, 0x5E);
            mb.push_rotated_box(Vec3::new(xz.x, 0.68 * m, xz.y), Vec3::new(32.0 * ds, 1.36 * m, 28.0 * ds), yaw, 0.0, b1);
            let sub = rot_off(8.0 * ds, 6.0 * ds);
            mb.push_rotated_box(Vec3::new(sub.x, 1.25 * m, sub.y), Vec3::new(22.0 * ds, 0.95 * m, 20.0 * ds), yaw + 0.45, 0.0, b2);
            for (bx, by, bz, col) in [
                (12.0 * ds, 0.95 * m, 9.0 * ds, Color::srgb_u8(0xF4, 0x3F, 0x5E)),
                (-11.0 * ds, 1.05 * m, -8.0 * ds, Color::srgb_u8(0x38, 0xBD, 0xF8)),
                (4.0 * ds, 1.65 * m, -5.0 * ds, Color::srgb_u8(0xFA, 0xCC, 0x15)),
            ] {
                let bp = rot_off(bx, bz);
                mb.push_box(Vec3::new(bp.x, by, bp.y), Vec3::splat(5.0 * ds), col);
            }
        }
        CuboidDecorKind::HoneyCrateBarrel => {
            let wood = Color::srgb_u8(0x92, 0x40, 0x0E);
            let wood_hi = Color::srgb_u8(0xB4, 0x53, 0x09);
            let iron = Color::srgb_u8(0x33, 0x41, 0x55);
            // Нижний ящик
            let c1 = rot_off(-8.0 * ds, 0.0);
            mb.push_rotated_box(Vec3::new(c1.x, 0.56 * m, c1.y), Vec3::new(22.0 * ds, 1.12 * m, 22.0 * ds), yaw + 0.15, 0.0, wood);
            mb.push_rotated_box(Vec3::new(c1.x, 0.56 * m, c1.y), Vec3::new(23.2 * ds, 0.22 * m, 23.2 * ds), yaw + 0.15, 0.0, wood_hi);
            // Бочка рядом + железные обручи + медовая шапка
            let c2 = rot_off(11.0 * ds, 4.0 * ds);
            mb.push_rotated_box(Vec3::new(c2.x, 0.62 * m, c2.y), Vec3::new(15.0 * ds, 1.24 * m, 15.0 * ds), yaw - 0.25, 0.0, wood_hi);
            mb.push_rotated_box(Vec3::new(c2.x, 0.35 * m, c2.y), Vec3::new(16.0 * ds, 0.14 * m, 16.0 * ds), yaw - 0.25, 0.0, iron);
            mb.push_rotated_box(Vec3::new(c2.x, 0.92 * m, c2.y), Vec3::new(16.0 * ds, 0.14 * m, 16.0 * ds), yaw - 0.25, 0.0, iron);
            mb.push_rotated_box(Vec3::new(c2.x, 1.28 * m, c2.y), Vec3::new(11.0 * ds, 0.14 * m, 11.0 * ds), yaw - 0.25, 0.0, THEME.world.hive_honey);
        }
        CuboidDecorKind::MushroomClump => {
            let stem = Color::srgb_u8(0xF5, 0xEC, 0xD8);
            let cap_a = Color::srgb_u8(0xEF, 0x44, 0x44);
            let cap_b = Color::srgb_u8(0xF5, 0x9E, 0x0B);
            for (ox, oz, h, cw, ccol) in [
                (0.0, 0.0, 1.45 * m, 26.0 * ds, cap_a),
                (13.0 * ds, 8.0 * ds, 0.95 * m, 18.0 * ds, cap_b),
                (-12.0 * ds, -7.0 * ds, 0.80 * m, 15.0 * ds, cap_a),
            ] {
                let mp = rot_off(ox, oz);
                mb.push_rotated_box(Vec3::new(mp.x, h * 0.45, mp.y), Vec3::new(cw * 0.42, h * 0.9, cw * 0.42), yaw, 0.0, stem);
                mb.push_rotated_box(Vec3::new(mp.x, h * 0.95, mp.y), Vec3::new(cw, h * 0.38, cw), yaw + 0.3, 0.0, ccol);
                mb.push_box(Vec3::new(mp.x + cw * 0.22, h * 1.15, mp.y - cw * 0.15), Vec3::new(cw * 0.20, 0.12 * m, cw * 0.20), Color::WHITE);
            }
        }
        CuboidDecorKind::LanternWaypost => {
            let post = THEME.world.sign_post;
            let stone = Color::srgb_u8(0x64, 0x74, 0x8B);
            mb.push_rotated_box(Vec3::new(xz.x, 0.24 * m, xz.y), Vec3::new(14.0 * ds, 0.48 * m, 14.0 * ds), yaw, 0.0, stone);
            mb.push_rotated_box(Vec3::new(xz.x, 1.45 * m, xz.y), Vec3::new(6.0 * ds, 2.5 * m, 6.0 * ds), yaw, 0.0, post);
            let arm = rot_off(8.0 * ds, 0.0);
            mb.push_rotated_box(Vec3::new(arm.x, 2.55 * m, arm.y), Vec3::new(16.0 * ds, 4.0 * ds, 4.0 * ds), yaw, 0.0, post);
            let lan = rot_off(14.0 * ds, 0.0);
            mb.push_rotated_box(Vec3::new(lan.x, 2.15 * m, lan.y), Vec3::new(8.5 * ds, 10.5 * ds, 8.5 * ds), yaw, 0.0, THEME.world.lantern_warm);
            let plank = rot_off(-6.0 * ds, 0.0);
            mb.push_rotated_box(Vec3::new(plank.x, 1.75 * m, plank.y), Vec3::new(16.0 * ds, 5.5 * ds, 3.0 * ds), yaw + 0.2, 0.0, THEME.world.plaza_planter_wood);
        }
        CuboidDecorKind::TimberFence => {
            let wood = Color::srgb_u8(0x92, 0x40, 0x0E);
            let rail = Color::srgb_u8(0xB4, 0x53, 0x09);
            for ox in [-18.0 * ds, 0.0, 18.0 * ds] {
                let pp = rot_off(ox, 0.0);
                mb.push_rotated_box(Vec3::new(pp.x, 0.72 * m, pp.y), Vec3::new(5.5 * ds, 1.44 * m, 5.5 * ds), yaw, 0.0, wood);
            }
            mb.push_rotated_box(Vec3::new(xz.x, 0.55 * m, xz.y), Vec3::new(42.0 * ds, 3.6 * ds, 3.2 * ds), yaw, 0.0, rail);
            mb.push_rotated_box(Vec3::new(xz.x, 1.08 * m, xz.y), Vec3::new(42.0 * ds, 3.6 * ds, 3.2 * ds), yaw, 0.0, rail);
        }
        CuboidDecorKind::CrystalOutcrop => {
            let base_stone = Color::srgb_u8(0x33, 0x41, 0x55);
            let crystal_a = THEME.world.crystal_vein;
            let crystal_b = THEME.world.lantern_warm;
            mb.push_rotated_box(Vec3::new(xz.x, 0.40 * m, xz.y), Vec3::new(28.0 * ds, 0.80 * m, 26.0 * ds), yaw, 0.0, base_stone);
            mb.push_rotated_box(Vec3::new(xz.x, 1.45 * m, xz.y), Vec3::new(9.0 * ds, 2.1 * m, 9.0 * ds), yaw + 0.3, 0.22, crystal_a);
            let c2 = rot_off(9.0 * ds, -4.0 * ds);
            mb.push_rotated_box(Vec3::new(c2.x, 1.05 * m, c2.y), Vec3::new(7.5 * ds, 1.45 * m, 7.5 * ds), yaw - 0.5, -0.32, crystal_b);
            let c3 = rot_off(-8.0 * ds, 5.0 * ds);
            mb.push_rotated_box(Vec3::new(c3.x, 0.95 * m, c3.y), Vec3::new(7.0 * ds, 1.3 * m, 7.0 * ds), yaw + 0.9, 0.28, crystal_a);
        }
        CuboidDecorKind::PlanterBox => {
            let frame = THEME.world.plaza_planter_wood;
            let soil = Color::srgb_u8(0x45, 0x1A, 0x03);
            let leaf = Color::srgb_u8(0x22, 0xC5, 0x5E);
            mb.push_rotated_box(Vec3::new(xz.x, 0.35 * m, xz.y), Vec3::new(40.0 * ds, 0.70 * m, 24.0 * ds), yaw, 0.0, frame);
            mb.push_rotated_box(Vec3::new(xz.x, 0.72 * m, xz.y), Vec3::new(34.0 * ds, 0.10 * m, 18.0 * ds), yaw, 0.0, soil);
            for (fx, fcol) in [
                (-10.0 * ds, Color::srgb_u8(0xFA, 0xCC, 0x15)),
                (0.0, Color::srgb_u8(0xF4, 0x3F, 0x5E)),
                (10.0 * ds, Color::srgb_u8(0x38, 0xBD, 0xF8)),
            ] {
                let fp = rot_off(fx, 0.0);
                mb.push_rotated_box(Vec3::new(fp.x, 0.95 * m, fp.y), Vec3::new(7.0 * ds, 0.45 * m, 7.0 * ds), yaw, 0.0, leaf);
                mb.push_rotated_box(Vec3::new(fp.x, 1.25 * m, fp.y), Vec3::new(8.5 * ds, 0.28 * m, 8.5 * ds), yaw + 0.3, 0.0, fcol);
            }
        }
    }
}

/// Строит безграничный фоновый пояс горизонта (LOD1) за пределами `world_half_size`:
/// луга, ступенчатые дальние хребты и упрощённые силуэты хвойных массивов,
/// чтобы при опускании камеры или взгляде вдаль карта ощущалась непрерывной.
pub fn build_distant_horizon_ring_mesh(catalog: &GameCatalog) -> Mesh {
    let mut mb = ColorMeshBuilder::new();
    let half = catalog.constants.world_half_size;
    let outer = half * 2.35;
    let skirt_y = -0.045_f32;
    let skirt_col = lerp_color(THEME.world.grass_uniform_base, THEME.world.grass_uniform_alt, 0.35);

    // 4 широких кольца-сегмента земли, обрамляющих игровую зону без перекрытия
    push_ground_rect(&mut mb, -outer, -outer, outer, -half, skirt_y, skirt_col);
    push_ground_rect(&mut mb, -outer, half, outer, outer, skirt_y, skirt_col);
    push_ground_rect(&mut mb, -outer, -half, -half, half, skirt_y, skirt_col);
    push_ground_rect(&mut mb, half, -half, outer, half, skirt_y, skirt_col);

    // Далёкие ступенчатые хребты и силуэтные ели вдоль внешнего периметра (LOD1)
    let s = SIM_TO_WORLD;
    let ridge_steps = 28i32;
    let span = outer * 2.0;
    let step_w = span / (ridge_steps as f64);
    for side in 0..4i32 {
        for i in 0..ridge_steps {
            let h = hash2d(side * 101 + i * 19, i * 47 - side * 13);
            let h2 = hash2d(side * 31 - i * 11, i * 29 + 7);
            let dist = half + 680.0 + h * 4200.0;
            let along = -outer + (i as f64 + 0.5) * step_w;
            let (wx, wy) = match side {
                0 => (along, -dist),
                1 => (along, dist),
                2 => (-dist, along),
                _ => (dist, along),
            };
            let bw = (420.0 + h * 540.0) as f32 * s;
            let bd = (380.0 + h2 * 460.0) as f32 * s;
            let bh = (2.6 + h2 * 7.5) as f32;
            let xz = Vec2::new((wx as f32) * s, (wy as f32) * s);
            let col = lerp_color(
                THEME.world.mountain_rock,
                Color::srgb_u8(0x3B, 0x6E, 0x5C),
                (h as f32) * 0.65,
            );
            mb.push_box(Vec3::new(xz.x, bh * 0.5 - 0.05, xz.y), Vec3::new(bw, bh, bd), col);
            if bh > 6.5 {
                mb.push_box(
                    Vec3::new(xz.x, bh + 0.45, xz.y),
                    Vec3::new(bw * 0.56, 1.1, bd * 0.54),
                    Color::srgb_u8(0xE2, 0xE8, 0xF0),
                );
            } else if i % 2 == 0 {
                // Дальний упрощённый хвойный блок (LOD1)
                let tx = xz.x + (h as f32 - 0.5) * bw * 0.4;
                let tz = xz.y + (h2 as f32 - 0.5) * bd * 0.4;
                mb.push_box(Vec3::new(tx, bh + 1.4, tz), Vec3::new(140.0 * s, 2.8, 140.0 * s), THEME.world.pine_foliage);
            }
        }
    }

    mb.build()
}

/// Строит 3D-террасу центральной площади улья `HIVE_PLAZA` (`world.ts` L290–392).
pub fn build_hive_plaza_mesh(catalog: &GameCatalog) -> Mesh {
    let mut mb = ColorMeshBuilder::new();
    let p = &catalog.constants.hive_plaza;
    let x1 = p.cx - p.half_w;
    let x2 = p.cx + p.half_w;
    let y1 = p.cy - p.half_h;
    let y2 = p.cy + p.half_h;
    let s = SIM_TO_WORLD;

    push_ground_rect(
        &mut mb,
        x1 - 6.0,
        y1 + 14.0,
        x2 + 6.0,
        y2 + 22.0,
        -0.014,
        THEME.world.plaza_shadow,
    );
    mb.push_box(
        sim_to_world_xz(p.cx, p.cy + 6.0, 0.02),
        Vec3::new((p.half_w * 2.0) as f32 * s, 0.14, (p.half_h * 2.0) as f32 * s),
        THEME.world.plaza_skirt,
    );
    mb.push_box(
        sim_to_world_xz(p.cx, p.cy, 0.06),
        Vec3::new((p.half_w * 2.0) as f32 * s, 0.10, (p.half_h * 2.0) as f32 * s),
        THEME.world.plaza_surface,
    );
    push_ground_rect(
        &mut mb,
        x1 + 14.0,
        y1 + 14.0,
        x2 - 14.0,
        y2 - 14.0,
        0.116,
        THEME.world.plaza_trim,
    );

    let seam_col = lerp_color(THEME.world.plaza_trim, Color::srgb_u8(0xD4, 0xC3, 0x9D), 0.34);
    let mut px = -p.half_w + 90.0;
    while px < p.half_w {
        push_world_segment_bar(
            &mut mb,
            p.cx + px,
            y1 + 16.0,
            p.cx + px,
            y2 - 16.0,
            0.120,
            2.0,
            0.5,
            seam_col,
        );
        px += 90.0;
    }
    let mut py = -p.half_h + 75.0;
    while py < p.half_h {
        push_world_segment_bar(
            &mut mb,
            x1 + 16.0,
            p.cy + py,
            x2 - 16.0,
            p.cy + py,
            0.120,
            2.0,
            0.5,
            seam_col,
        );
        py += 75.0;
    }

    // Угловые роблоксовские тумбы с медовыми фонарями
    for &(bx, by) in &[
        (x1 + 26.0, y1 + 26.0),
        (x2 - 26.0, y1 + 26.0),
        (x1 + 26.0, y2 - 26.0),
        (x2 - 26.0, y2 - 26.0),
    ] {
        let xz = Vec2::new((bx as f32) * s, (by as f32) * s);
        mb.push_box(Vec3::new(xz.x, 0.28, xz.y), Vec3::new(22.0 * s, 0.34, 22.0 * s), THEME.world.plaza_skirt);
        mb.push_box(Vec3::new(xz.x, 0.56, xz.y), Vec3::new(18.0 * s, 0.24, 18.0 * s), THEME.world.plaza_surface);
        mb.push_box(Vec3::new(xz.x, 0.80, xz.y), Vec3::new(12.0 * s, 0.26, 12.0 * s), THEME.world.lantern_warm);
    }

    // Южные и северные ступени
    mb.push_box(
        sim_to_world_xz(0.0, y2 + 1.0, 0.04),
        Vec3::new(128.0 * s, 0.12, 26.0 * s),
        THEME.world.plaza_steps,
    );
    mb.push_box(
        sim_to_world_xz(0.0, y2 - 6.0, 0.09),
        Vec3::new(116.0 * s, 0.10, 12.0 * s),
        THEME.world.plaza_steps_light,
    );
    mb.push_box(
        sim_to_world_xz(0.0, y1 - 1.0, 0.04),
        Vec3::new(128.0 * s, 0.12, 22.0 * s),
        THEME.world.plaza_steps,
    );
    mb.push_box(
        sim_to_world_xz(0.0, y1 + 5.0, 0.09),
        Vec3::new(116.0 * s, 0.10, 10.0 * s),
        THEME.world.plaza_steps_light,
    );

    mb.build()
}

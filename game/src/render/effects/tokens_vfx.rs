//! Построители 3D-мешей для жетонов способностей, бабочек, капель мёда,
//! гамдропов, метеоров, тотемов, Жука-палочника, стрелки к улью и утилит VFX.

use bevy::prelude::*;
use roymed_core::types::{AbilityKind, ToolDef, ToolId, ToolZoneShape};

use crate::theme::THEME;

use super::super::mesh_builder::ColorMeshBuilder;
use super::super::types::SIM_TO_WORLD;

pub(super) const INK_DARK: Color = Color::srgb_u8(0x23, 0x17, 0x0F);

/// Простой детерминированный xorshift PRNG для визуального джиттера без системного RNG.
#[inline]
pub(super) fn next_vfx_rand(state: &mut u64) -> f64 {
    let mut x = *state;
    if x == 0 {
        x = 0x9E37_79B9_7F4A_7C15;
    }
    x ^= x << 13;
    x ^= x >> 7;
    x ^= x << 17;
    *state = x;
    ((x >> 11) as f64) / ((1_u64 << 53) as f64)
}

#[inline]
pub(super) fn bezier_quadratic_2d(p0: Vec2, ctrl: Vec2, p1: Vec2, t: f32) -> Vec2 {
    let inv = 1.0 - t;
    p0 * (inv * inv) + ctrl * (2.0 * inv * t) + p1 * (t * t)
}

#[inline]
pub(super) fn wrap_coord(val: f64, min: f64, span: f64) -> f64 {
    if span <= 0.001 {
        return val;
    }
    let rel = (val - min).rem_euclid(span);
    min + rel
}

/// Нормализует текст всплывающего VFX-эффекта без потери кириллицы (DejaVuSans поддерживает UTF-8).
#[inline]
pub(super) fn normalize_vfx_text(raw: &str) -> String {
    if !raw.contains('\u{00a0}') {
        return raw.to_string();
    }
    raw.replace('\u{00a0}', " ")
}

#[inline]
pub(super) fn color_hash_key(c: Color) -> u32 {
    let rgba = Srgba::from(c).to_u8_array();
    u32::from_be_bytes(rgba)
}

/// Строит 3D-меш зоны инструмента (`drawToolZoneIndicator` из `effects.ts` L27–140) в локальной XZ плоскости.
/// В игровом мире индикатор зоны поражения больше не спавнится, но хелпер сохранён для тестов и совместимости API.
pub fn build_tool_zone_mesh(tool: &ToolDef, fill: Color, stroke: Color) -> Mesh {
    let mut mb = ColorMeshBuilder::new();
    let y_fill = 0.014_f32;
    let y_ring = 0.022_f32;
    let r = (tool.range as f32) * SIM_TO_WORLD;
    let ring_w = (2.8 * SIM_TO_WORLD).max(0.08);

    let push_disc_arc = |mb: &mut ColorMeshBuilder,
                         cx: f32,
                         cz: f32,
                         r_in: f32,
                         r_out: f32,
                         a0: f32,
                         a1: f32,
                         segs: usize| {
        for i in 0..segs {
            let t0 = (i as f32) / (segs as f32);
            let t1 = ((i + 1) as f32) / (segs as f32);
            let ang0 = a0 + (a1 - a0) * t0;
            let ang1 = a0 + (a1 - a0) * t1;
            let p0_in = Vec3::new(cx + ang0.cos() * r_in, y_fill, cz + ang0.sin() * r_in);
            let p1_in = Vec3::new(cx + ang1.cos() * r_in, y_fill, cz + ang1.sin() * r_in);
            let p0_out = Vec3::new(cx + ang0.cos() * r_out, y_fill, cz + ang0.sin() * r_out);
            let p1_out = Vec3::new(cx + ang1.cos() * r_out, y_fill, cz + ang1.sin() * r_out);
            if r_in <= 0.001 {
                let c = Vec3::new(cx, y_fill, cz);
                mb.push_tri_oriented(c, p1_out, p0_out, Vec3::Y, fill);
            } else {
                mb.push_quad_oriented(p0_in, p0_out, p1_out, p1_in, Vec3::Y, fill);
            }
            let r_s0 = (r_out - ring_w * 0.5).max(0.0);
            let r_s1 = r_out + ring_w * 0.5;
            mb.push_quad_oriented(
                Vec3::new(cx + ang0.cos() * r_s0, y_ring, cz + ang0.sin() * r_s0),
                Vec3::new(cx + ang0.cos() * r_s1, y_ring, cz + ang0.sin() * r_s1),
                Vec3::new(cx + ang1.cos() * r_s1, y_ring, cz + ang1.sin() * r_s1),
                Vec3::new(cx + ang1.cos() * r_s0, y_ring, cz + ang1.sin() * r_s0),
                Vec3::Y,
                stroke,
            );
        }
    };

    if matches!(
        tool.shape,
        ToolZoneShape::MagnetCircle | ToolZoneShape::PulseRing
    ) || tool.arc_deg >= 360.0
    {
        push_disc_arc(&mut mb, 0.0, 0.0, 0.0, r, 0.0, std::f32::consts::TAU, 32);
    } else if tool.id == ToolId::Rake {
        for i in [-1.5_f32, -0.5, 0.5, 1.5] {
            let sy = i * 34.0 * SIM_TO_WORLD;
            let r_sim = tool.range as f32;
            let lane_len = (r_sim * r_sim - (i * 34.0) * (i * 34.0))
                .max(1600.0)
                .sqrt()
                * SIM_TO_WORLD;
            let len = (lane_len - 10.0 * SIM_TO_WORLD).max(24.0 * SIM_TO_WORLD);
            let x0 = 10.0 * SIM_TO_WORLD;
            let x1 = x0 + len;
            let hw = 12.0 * SIM_TO_WORLD;
            mb.push_quad_oriented(
                Vec3::new(x0, y_fill, sy - hw),
                Vec3::new(x1, y_fill, sy - hw),
                Vec3::new(x1, y_fill, sy + hw),
                Vec3::new(x0, y_fill, sy + hw),
                Vec3::Y,
                fill,
            );
            mb.push_quad_oriented(
                Vec3::new(x1 - ring_w, y_ring, sy - hw),
                Vec3::new(x1 + ring_w * 0.5, y_ring, sy - hw),
                Vec3::new(x1 + ring_w * 0.5, y_ring, sy + hw),
                Vec3::new(x1 - ring_w, y_ring, sy + hw),
                Vec3::Y,
                stroke,
            );
        }
    } else if tool.id == ToolId::Clippers {
        let half_edge = (30.0 + (tool.range as f32) * 0.22) * SIM_TO_WORLD;
        let tip0 = Vec3::new(0.0, y_fill, -24.0 * SIM_TO_WORLD);
        let tip1 = Vec3::new(0.0, y_fill, 24.0 * SIM_TO_WORLD);
        let far0 = Vec3::new(r, y_fill, -half_edge);
        let far1 = Vec3::new(r, y_fill, half_edge);
        mb.push_quad_oriented(tip0, far0, far1, tip1, Vec3::Y, fill);
        push_disc_arc(&mut mb, 0.0, 0.0, r * 0.85, r, -0.45, 0.45, 14);
    } else if tool.id == ToolId::HoneyDipper {
        push_disc_arc(
            &mut mb,
            r * 0.48,
            0.0,
            0.0,
            r * 0.54,
            0.0,
            std::f32::consts::TAU,
            24,
        );
    } else if matches!(tool.id, ToolId::BubbleWand | ToolId::TidePopper) {
        let half_rad = ((tool.arc_deg as f32) * 0.5).to_radians();
        push_disc_arc(
            &mut mb,
            0.0,
            0.0,
            0.0,
            r * 0.68,
            -half_rad * 0.72,
            half_rad * 0.72,
            18,
        );
        push_disc_arc(
            &mut mb,
            0.0,
            0.0,
            r * 0.58,
            r,
            -half_rad * 1.18,
            half_rad * 1.18,
            22,
        );
    } else if tool.shape == ToolZoneShape::ScytheArc {
        let half_rad = ((tool.arc_deg as f32) * 0.5).to_radians();
        push_disc_arc(&mut mb, 0.0, 0.0, r * 0.34, r, -half_rad, half_rad, 20);
    } else if tool.shape == ToolZoneShape::PetalWave {
        let half_rad = ((tool.arc_deg as f32) * 0.5).to_radians();
        let steps = 28usize;
        let c = Vec3::new(0.0, y_fill, 0.0);
        for i in 0..steps {
            let off0 = -half_rad + (i as f32 / steps as f32) * (half_rad * 2.0);
            let off1 = -half_rad + ((i + 1) as f32 / steps as f32) * (half_rad * 2.0);
            let r0 = r * (0.72 + 0.28 * (off0 * 2.5).cos().abs());
            let r1 = r * (0.72 + 0.28 * (off1 * 2.5).cos().abs());
            let p0 = Vec3::new(off0.cos() * r0, y_fill, off0.sin() * r0);
            let p1 = Vec3::new(off1.cos() * r1, y_fill, off1.sin() * r1);
            mb.push_tri_oriented(c, p1, p0, Vec3::Y, fill);
            mb.push_quad_oriented(
                Vec3::new(off0.cos() * (r0 - ring_w), y_ring, off0.sin() * (r0 - ring_w)),
                Vec3::new(off0.cos() * r0, y_ring, off0.sin() * r0),
                Vec3::new(off1.cos() * r1, y_ring, off1.sin() * r1),
                Vec3::new(off1.cos() * (r1 - ring_w), y_ring, off1.sin() * (r1 - ring_w)),
                Vec3::Y,
                stroke,
            );
        }
    } else if tool.id == ToolId::Gummyballer {
        let half_rad = ((tool.arc_deg as f32) * 0.5).to_radians();
        push_disc_arc(&mut mb, 0.0, 0.0, 0.0, r, -half_rad, half_rad, 20);
        push_disc_arc(
            &mut mb,
            r * 0.62,
            0.0,
            0.0,
            r * 0.44,
            0.0,
            std::f32::consts::TAU,
            20,
        );
    } else {
        let half_rad = ((tool.arc_deg as f32) * 0.5).to_radians();
        push_disc_arc(&mut mb, 0.0, 0.0, 0.0, r, -half_rad, half_rad, 20);
    }

    mb.build()
}

fn push_octa_slab_xy(
    mb: &mut ColorMeshBuilder,
    r: f32,
    z_half: f32,
    front_col: Color,
    edge_col: Color,
) {
    let segs = 8usize;
    let cf = Vec3::new(0.0, 0.0, z_half);
    let cb = Vec3::new(0.0, 0.0, -z_half);
    let f_lit = ColorMeshBuilder::lit_color(front_col, Vec3::Z);
    let b_lit = ColorMeshBuilder::lit_color(front_col, Vec3::NEG_Z);
    for i in 0..segs {
        let a0 = (i as f32) * std::f32::consts::TAU / (segs as f32) + std::f32::consts::FRAC_PI_8;
        let a1 = ((i + 1) as f32) * std::f32::consts::TAU / (segs as f32) + std::f32::consts::FRAC_PI_8;
        let f0 = Vec3::new(a0.cos() * r, a0.sin() * r, z_half);
        let f1 = Vec3::new(a1.cos() * r, a1.sin() * r, z_half);
        let b0 = Vec3::new(a0.cos() * r, a0.sin() * r, -z_half);
        let b1 = Vec3::new(a1.cos() * r, a1.sin() * r, -z_half);
        let mid_a = (a0 + a1) * 0.5;
        let out = Vec3::new(mid_a.cos(), mid_a.sin(), 0.0);
        mb.push_tri_oriented(cf, f0, f1, Vec3::Z, f_lit);
        mb.push_tri_oriented(cb, b1, b0, Vec3::NEG_Z, b_lit);
        mb.push_quad_oriented(b0, f0, f1, b1, out, ColorMeshBuilder::lit_color(edge_col, out));
    }
}

/// Строит объёмный двусторонний восьмиугольный 3D-жетон способности для вращения вокруг оси Y.
pub fn build_ability_token_mesh(kind: AbilityKind, token_color: Color) -> Mesh {
    let mut mb = ColorMeshBuilder::new();
    let s = SIM_TO_WORLD;

    // Внешний тёмный кант + цветной восьмигранный корпус жетона
    push_octa_slab_xy(&mut mb, 21.8 * s, 0.028, INK_DARK, INK_DARK);
    push_octa_slab_xy(
        &mut mb,
        19.6 * s,
        0.048,
        token_color,
        ColorMeshBuilder::shade_color(token_color, 0.78),
    );
    // Внутренний медальон под иконку
    push_octa_slab_xy(
        &mut mb,
        14.8 * s,
        0.068,
        THEME.effects.token_inner_bg,
        THEME.effects.token_inner_bg,
    );

    for &side_sign in &[1.0_f32, -1.0_f32] {
        mb.push_torus_arc(
            Vec3::new(0.0, 0.0, side_sign * 0.052),
            16.2 * s,
            1.7 * s,
            0.0,
            std::f32::consts::TAU,
            24,
            6,
            0.0,
            std::f32::consts::FRAC_PI_2,
            0.0,
            ColorMeshBuilder::mix_color(token_color, THEME.effects.token_rim_highlight, 0.68),
        );
        mb.push_beveled_box(
            Vec3::new(0.0, 14.4 * s, side_sign * 0.066),
            Vec3::new(16.0 * s, 2.8 * s, 0.020),
            0.010,
            Color::srgba(1.0, 1.0, 1.0, 0.65),
        );

        let sym_z = side_sign * 0.085;
        let dz = |d: f32| sym_z + side_sign * d;
        let sx = |x: f32| x * side_sign;
        match kind {
            AbilityKind::Haste => {
                let gold = Color::srgb_u8(0xFD, 0xE0, 0x47);
                for ox in [-5.8 * s, 3.2 * s] {
                    mb.push_box(Vec3::new(sx(ox), 3.4 * s, sym_z), Vec3::new(6.8 * s, 2.4 * s, 0.03), Color::WHITE);
                    mb.push_box(Vec3::new(sx(ox + 2.4 * s), 0.0, dz(0.01)), Vec3::new(3.2 * s, 4.4 * s, 0.03), gold);
                    mb.push_box(Vec3::new(sx(ox), -3.4 * s, sym_z), Vec3::new(6.8 * s, 2.4 * s, 0.03), Color::WHITE);
                }
            }
            AbilityKind::Focus => {
                let lime = Color::srgb_u8(0xA3, 0xE6, 0x35);
                mb.push_torus_arc(
                    Vec3::new(0.0, 0.0, sym_z),
                    8.0 * s,
                    1.5 * s,
                    0.0,
                    std::f32::consts::TAU,
                    18,
                    5,
                    0.0,
                    std::f32::consts::FRAC_PI_2,
                    0.0,
                    lime,
                );
                mb.push_faceted_gem(
                    Vec3::new(0.0, 0.0, dz(0.02)),
                    3.0 * s,
                    5.4 * s,
                    4,
                    Color::WHITE,
                    lime,
                );
                mb.push_box(Vec3::new(-9.0 * s, 0.0, dz(0.02)), Vec3::new(4.2 * s, 1.8 * s, 0.02), lime);
                mb.push_box(Vec3::new(9.0 * s, 0.0, dz(0.02)), Vec3::new(4.2 * s, 1.8 * s, 0.02), lime);
                mb.push_box(Vec3::new(0.0, -9.0 * s, dz(0.02)), Vec3::new(1.8 * s, 4.2 * s, 0.02), lime);
                mb.push_box(Vec3::new(0.0, 9.0 * s, dz(0.02)), Vec3::new(1.8 * s, 4.2 * s, 0.02), lime);
            }
            AbilityKind::Melody => {
                let pink = Color::srgb_u8(0xF4, 0x72, 0xB6);
                mb.push_oriented_ellipsoid(Vec3::new(sx(-4.5 * s), -4.8 * s, sym_z), Vec3::new(3.8 * s, 3.0 * s, 0.03), 0.0, 0.0, 0.0, 2, 8, pink);
                mb.push_oriented_ellipsoid(Vec3::new(sx(4.2 * s), -3.2 * s, sym_z), Vec3::new(3.8 * s, 3.0 * s, 0.03), 0.0, 0.0, 0.0, 2, 8, pink);
                mb.push_box(Vec3::new(sx(-1.8 * s), 1.0 * s, sym_z), Vec3::new(2.2 * s, 11.2 * s, 0.03), pink);
                mb.push_box(Vec3::new(sx(6.8 * s), 2.5 * s, sym_z), Vec3::new(2.2 * s, 11.2 * s, 0.03), pink);
                mb.push_box(Vec3::new(sx(2.5 * s), 7.2 * s, sym_z), Vec3::new(10.8 * s, 2.8 * s, 0.03), Color::WHITE);
            }
            AbilityKind::Bomb => {
                mb.push_oriented_ellipsoid(
                    Vec3::new(sx(-0.5 * s), -2.0 * s, sym_z),
                    Vec3::new(7.8 * s, 7.8 * s, 0.04),
                    0.0,
                    0.0,
                    0.0,
                    3,
                    12,
                    Color::srgb_u8(0x1E, 0x29, 0x3B),
                );
                mb.push_oriented_ellipsoid(
                    Vec3::new(sx(-3.0 * s), 0.6 * s, dz(0.03)),
                    Vec3::new(2.4 * s, 2.4 * s, 0.02),
                    0.0,
                    0.0,
                    0.0,
                    2,
                    8,
                    Color::srgb_u8(0xFB, 0x92, 0x3C),
                );
                mb.push_box(
                    Vec3::new(sx(3.4 * s), 5.2 * s, sym_z),
                    Vec3::new(2.4 * s, 4.6 * s, 0.03),
                    Color::srgb_u8(0xFD, 0xE0, 0x47),
                );
                mb.push_faceted_gem(
                    Vec3::new(sx(5.4 * s), 8.2 * s, dz(0.02)),
                    3.2 * s,
                    5.0 * s,
                    4,
                    Color::srgb_u8(0xFE, 0xF0, 0x8A),
                    Color::srgb_u8(0xEF, 0x44, 0x44),
                );
            }
            AbilityKind::HoneyMark => {
                mb.push_oriented_ellipsoid(
                    Vec3::new(0.0, -2.0 * s, sym_z),
                    Vec3::new(7.2 * s, 7.2 * s, 0.04),
                    0.0,
                    0.0,
                    0.0,
                    3,
                    10,
                    THEME.effects.honey_drop_core,
                );
                mb.push_tapered_cylinder(
                    Vec2::new(0.0, sym_z),
                    1.5 * s,
                    9.2 * s,
                    5.2 * s,
                    0.6 * s,
                    8,
                    THEME.effects.honey_drop_core,
                    true,
                );
                mb.push_box(
                    Vec3::new(sx(-2.0 * s), 1.0 * s, dz(0.03)),
                    Vec3::new(2.2 * s, 4.0 * s, 0.02),
                    Color::WHITE,
                );
            }
            AbilityKind::PollenMark => {
                for p in 0..5usize {
                    let a = (p as f32) * std::f32::consts::TAU / 5.0 - std::f32::consts::FRAC_PI_2;
                    mb.push_oriented_ellipsoid(
                        Vec3::new(a.cos() * 5.2 * s, a.sin() * 5.2 * s, sym_z),
                        Vec3::new(3.4 * s, 3.4 * s, 0.03),
                        0.0,
                        0.0,
                        0.0,
                        2,
                        8,
                        THEME.ui.pale_yellow,
                    );
                }
                mb.push_faceted_gem(
                    Vec3::new(0.0, 0.0, dz(0.02)),
                    3.8 * s,
                    5.6 * s,
                    6,
                    Color::WHITE,
                    THEME.ui.gold,
                );
            }
            AbilityKind::Inspire => {
                let star_c = Color::srgb_u8(0xFD, 0xE0, 0x47);
                mb.push_box(Vec3::new(0.0, 0.0, sym_z), Vec3::new(16.0 * s, 4.4 * s, 0.03), star_c);
                mb.push_box(Vec3::new(0.0, 0.0, sym_z), Vec3::new(4.4 * s, 16.0 * s, 0.03), star_c);
                mb.push_faceted_gem(
                    Vec3::new(0.0, 0.0, dz(0.02)),
                    5.6 * s,
                    9.0 * s,
                    4,
                    Color::WHITE,
                    star_c,
                );
            }
            AbilityKind::TabbyLove => {
                let cat_c = Color::srgb_u8(0xFB, 0x92, 0x3C);
                mb.push_oriented_ellipsoid(
                    Vec3::new(0.0, -1.0 * s, sym_z),
                    Vec3::new(7.5 * s, 6.8 * s, 0.04),
                    0.0,
                    0.0,
                    0.0,
                    3,
                    10,
                    cat_c,
                );
                mb.push_capsule_segment(Vec3::new(-5.6 * s, 3.6 * s, sym_z), Vec3::new(-6.6 * s, 8.8 * s, sym_z), 2.4 * s, 0.5 * s, 6, cat_c);
                mb.push_capsule_segment(Vec3::new(5.6 * s, 3.6 * s, sym_z), Vec3::new(6.6 * s, 8.8 * s, sym_z), 2.4 * s, 0.5 * s, 6, cat_c);
                mb.push_oriented_ellipsoid(Vec3::new(-2.8 * s, 0.2 * s, dz(0.03)), Vec3::new(1.3 * s, 1.3 * s, 0.02), 0.0, 0.0, 0.0, 2, 6, INK_DARK);
                mb.push_oriented_ellipsoid(Vec3::new(2.8 * s, 0.2 * s, dz(0.03)), Vec3::new(1.3 * s, 1.3 * s, 0.02), 0.0, 0.0, 0.0, 2, 6, INK_DARK);
                mb.push_oriented_ellipsoid(Vec3::new(0.0, -2.0 * s, dz(0.03)), Vec3::new(1.5 * s, 1.2 * s, 0.02), 0.0, 0.0, 0.0, 2, 6, Color::srgb_u8(0xFB, 0x71, 0x85));
            }
            AbilityKind::Beamstorm => {
                for i in 0..3usize {
                    let a = (i as f32) * std::f32::consts::PI / 3.0;
                    mb.push_box(
                        Vec3::new(a.cos() * 4.5 * s, a.sin() * 4.5 * s, sym_z),
                        Vec3::new(14.5 * s, 2.4 * s, 0.03),
                        THEME.ui.pale_yellow,
                    );
                }
                mb.push_faceted_gem(
                    Vec3::new(0.0, 0.0, dz(0.02)),
                    4.4 * s,
                    7.2 * s,
                    6,
                    Color::WHITE,
                    THEME.ui.gold,
                );
            }
            AbilityKind::GumdropBarrage => {
                let pink = Color::srgb_u8(0xF4, 0x72, 0xB6);
                let teal = Color::srgb_u8(0x2D, 0xD4, 0xBF);
                mb.push_oriented_ellipsoid(Vec3::new(-4.5 * s, -2.5 * s, sym_z), Vec3::new(4.4 * s, 4.4 * s, 0.03), 0.0, 0.0, 0.0, 2, 8, pink);
                mb.push_oriented_ellipsoid(Vec3::new(4.5 * s, -2.5 * s, sym_z), Vec3::new(4.4 * s, 4.4 * s, 0.03), 0.0, 0.0, 0.0, 2, 8, pink);
                mb.push_oriented_ellipsoid(Vec3::new(0.0, 2.8 * s, dz(0.01)), Vec3::new(4.8 * s, 4.8 * s, 0.03), 0.0, 0.0, 0.0, 2, 8, teal);
            }
            AbilityKind::RedPulse | AbilityKind::BluePulse => {
                let col = if kind == AbilityKind::RedPulse {
                    Color::srgb_u8(0xFB, 0x71, 0x85)
                } else {
                    Color::srgb_u8(0x60, 0xA5, 0xFA)
                };
                mb.push_torus_arc(
                    Vec3::new(0.0, 0.0, sym_z),
                    8.4 * s,
                    1.5 * s,
                    0.0,
                    std::f32::consts::TAU,
                    18,
                    5,
                    0.0,
                    std::f32::consts::FRAC_PI_2,
                    0.0,
                    col,
                );
                mb.push_faceted_gem(
                    Vec3::new(0.0, 0.0, dz(0.02)),
                    4.8 * s,
                    7.6 * s,
                    6,
                    Color::WHITE,
                    col,
                );
            }
            AbilityKind::FestiveGift => {
                mb.push_box(Vec3::new(0.0, -1.5 * s, sym_z), Vec3::new(14.0 * s, 11.0 * s, 0.03), THEME.ui.danger);
                mb.push_box(Vec3::new(0.0, -1.5 * s, dz(0.02)), Vec3::new(3.6 * s, 11.0 * s, 0.02), THEME.ui.emerald);
                mb.push_box(Vec3::new(0.0, -1.5 * s, dz(0.02)), Vec3::new(14.0 * s, 3.0 * s, 0.02), THEME.ui.emerald);
                for side in [-1.0_f32, 1.0] {
                    mb.push_torus_arc(
                        Vec3::new(side * 3.0 * s, 6.0 * s, dz(0.02)),
                        2.8 * s,
                        1.0 * s,
                        0.0,
                        std::f32::consts::TAU,
                        12,
                        5,
                        0.0,
                        std::f32::consts::FRAC_PI_2,
                        0.0,
                        THEME.ui.gold,
                    );
                }
            }
            AbilityKind::MindHack => {
                let cyan = Color::srgb_u8(0x22, 0xD3, 0xEE);
                let mag = Color::srgb_u8(0xE8, 0x79, 0xF9);
                mb.push_box(Vec3::new(0.0, 0.0, sym_z), Vec3::new(14.0 * s, 14.0 * s, 0.025), cyan);
                mb.push_box(Vec3::new(sx(-2.5 * s), 2.5 * s, dz(0.02)), Vec3::new(4.5 * s, 4.5 * s, 0.025), mag);
                mb.push_box(Vec3::new(sx(2.5 * s), -2.5 * s, dz(0.02)), Vec3::new(4.5 * s, 4.5 * s, 0.025), cyan);
            }
            AbilityKind::BlueBoost | AbilityKind::RedBoost | AbilityKind::WhiteBoost => {
                mb.push_box(Vec3::new(0.0, -4.2 * s, sym_z), Vec3::new(5.4 * s, 7.6 * s, 0.03), token_color);
                mb.push_box(Vec3::new(0.0, 2.4 * s, sym_z), Vec3::new(14.2 * s, 4.4 * s, 0.03), token_color);
                mb.push_box(Vec3::new(0.0, 6.4 * s, dz(0.015)), Vec3::new(8.2 * s, 3.6 * s, 0.03), Color::WHITE);
            }
        }
    }

    mb.build()
}

pub(super) fn build_disc_mesh_xz(radius: f32, y: f32, segs: usize, color: Color) -> Mesh {
    let mut mb = ColorMeshBuilder::new();
    let s = segs.max(8);
    let c = Vec3::new(0.0, y, 0.0);
    for i in 0..s {
        let a0 = (i as f32) * std::f32::consts::TAU / (s as f32);
        let a1 = ((i + 1) as f32) * std::f32::consts::TAU / (s as f32);
        let p0 = Vec3::new(a0.cos() * radius, y, a0.sin() * radius);
        let p1 = Vec3::new(a1.cos() * radius, y, a1.sin() * radius);
        mb.push_tri_oriented(c, p1, p0, Vec3::Y, color);
    }
    mb.build()
}

pub(super) fn build_ring_mesh_xz(
    inner_r: f32,
    outer_r: f32,
    y: f32,
    segs: usize,
    color: Color,
) -> Mesh {
    let mut mb = ColorMeshBuilder::new();
    mb.push_ring_band(Vec3::new(0.0, y, 0.0), inner_r, outer_r, 0.02, segs, color);
    mb.build()
}

pub(super) fn build_butterfly_mesh(wing_flap: f32) -> Mesh {
    let mut mb = ColorMeshBuilder::new();
    let s = SIM_TO_WORLD;
    let span = (4.2 * wing_flap + 1.4) * s;
    mb.push_capsule_segment(
        Vec3::new(0.0, 0.0, -3.2 * s),
        Vec3::new(0.0, 0.2 * s, 3.2 * s),
        0.85 * s,
        1.0 * s,
        6,
        INK_DARK,
    );
    for side in [-1.0_f32, 1.0] {
        mb.push_capsule_segment(
            Vec3::new(0.0, 0.3 * s, 2.8 * s),
            Vec3::new(side * 1.8 * s, 2.0 * s, 5.2 * s),
            0.35 * s,
            0.2 * s,
            6,
            INK_DARK,
        );
        mb.push_oriented_ellipsoid(
            Vec3::new(side * span * 0.72, 0.06 * wing_flap, 0.4 * s),
            Vec3::new(span, 0.025, 2.5 * s),
            side * 0.35,
            0.0,
            -side * 0.25 * wing_flap,
            2,
            8,
            Color::WHITE,
        );
        mb.push_oriented_ellipsoid(
            Vec3::new(side * span * 0.56, 0.03 * wing_flap, -1.8 * s),
            Vec3::new(span * 0.72, 0.022, 1.8 * s),
            -side * 0.22,
            0.0,
            -side * 0.20 * wing_flap,
            2,
            8,
            ColorMeshBuilder::mix_color(Color::WHITE, THEME.effects.butterfly_spot, 0.25),
        );
        mb.push_oriented_ellipsoid(
            Vec3::new(side * span * 0.86, 0.09 * wing_flap, 0.5 * s),
            Vec3::new(span * 0.24, 0.032, 0.85 * s),
            side * 0.35,
            0.0,
            -side * 0.25 * wing_flap,
            2,
            6,
            THEME.effects.butterfly_spot,
        );
    }
    mb.build()
}

pub(super) fn build_honey_drop_mesh() -> Mesh {
    let mut mb = ColorMeshBuilder::new();
    let s = SIM_TO_WORLD;
    mb.push_oriented_ellipsoid(
        Vec3::new(0.0, 0.0, 0.0),
        Vec3::new(11.0 * s, 13.5 * s, 11.0 * s),
        0.0,
        0.0,
        0.0,
        4,
        12,
        THEME.effects.honey_drop_core,
    );
    mb.push_tapered_cylinder(
        Vec2::ZERO,
        6.0 * s,
        20.0 * s,
        8.5 * s,
        1.0 * s,
        10,
        THEME.effects.honey_drop_core,
        true,
    );
    mb.push_ring_band(
        Vec3::new(0.0, -9.5 * s, 0.0),
        9.5 * s,
        14.0 * s,
        2.2 * s,
        12,
        ColorMeshBuilder::mix_color(
            THEME.effects.honey_drop_core,
            THEME.effects.honey_drop_shine,
            0.4,
        ),
    );
    mb.push_oriented_ellipsoid(
        Vec3::new(-3.2 * s, 3.0 * s, 6.0 * s),
        Vec3::new(3.0 * s, 5.0 * s, 2.5 * s),
        0.0,
        0.0,
        -0.3,
        2,
        6,
        THEME.effects.honey_drop_shine,
    );
    mb.build()
}

pub(super) fn build_gumdrop_mesh(color: Color) -> Mesh {
    let mut mb = ColorMeshBuilder::new();
    let s = SIM_TO_WORLD;
    mb.push_tapered_cylinder(Vec2::ZERO, 0.0, 14.0 * s, 10.8 * s, 6.5 * s, 12, color, true);
    mb.push_dome(
        Vec3::new(0.0, 13.8 * s, 0.0),
        Vec3::new(6.6 * s, 5.4 * s, 6.6 * s),
        0.0,
        0.0,
        0.0,
        3,
        10,
        ColorMeshBuilder::mix_color(color, Color::WHITE, 0.18),
    );
    mb.push_ring_band(
        Vec3::new(0.0, 1.0 * s, 0.0),
        9.2 * s,
        11.6 * s,
        2.0 * s,
        12,
        ColorMeshBuilder::mix_color(color, Color::WHITE, 0.45),
    );
    mb.push_oriented_ellipsoid(
        Vec3::new(-2.8 * s, 15.2 * s, 3.2 * s),
        Vec3::new(2.8 * s, 1.8 * s, 2.0 * s),
        0.0,
        0.0,
        0.0,
        2,
        6,
        Color::srgba(1.0, 1.0, 1.0, 0.72),
    );
    mb.build()
}

pub(super) fn build_meteor_orb_mesh(landed: bool) -> Mesh {
    let mut mb = ColorMeshBuilder::new();
    let s = SIM_TO_WORLD;
    if !landed {
        mb.push_oriented_ellipsoid(
            Vec3::ZERO,
            Vec3::splat(14.5 * s),
            0.0,
            0.0,
            0.0,
            4,
            12,
            THEME.effects.meteor_core,
        );
        mb.push_faceted_gem(
            Vec3::new(4.0 * s, 10.0 * s, 2.0 * s),
            5.2 * s,
            12.0 * s,
            5,
            THEME.effects.meteor_glow,
            THEME.effects.meteor_core,
        );
        mb.push_oriented_ellipsoid(
            Vec3::new(-3.5 * s, 3.5 * s, 6.0 * s),
            Vec3::splat(6.0 * s),
            0.0,
            0.0,
            0.0,
            2,
            6,
            THEME.effects.meteor_glow,
        );
    } else {
        mb.push_faceted_gem(
            Vec3::ZERO,
            13.5 * s,
            32.0 * s,
            6,
            THEME.effects.meteor_core,
            THEME.effects.meteor_glow,
        );
        mb.push_faceted_gem(
            Vec3::new(-8.5 * s, -4.0 * s, 4.0 * s),
            6.2 * s,
            18.0 * s,
            5,
            THEME.effects.meteor_glow,
            THEME.effects.meteor_core,
        );
        mb.push_faceted_gem(
            Vec3::new(8.5 * s, -4.0 * s, -3.5 * s),
            5.8 * s,
            16.0 * s,
            5,
            THEME.effects.meteor_glow,
            THEME.effects.meteor_core,
        );
    }
    mb.build()
}

pub(super) fn build_stick_totem_mesh(hit_flash: bool) -> Mesh {
    let mut mb = ColorMeshBuilder::new();
    let s = SIM_TO_WORLD;
    let body_c = if hit_flash {
        THEME.characters.mob_hit_flash
    } else {
        THEME.effects.stick_totem_wood
    };
    mb.push_beveled_box(
        Vec3::new(0.0, 21.5 * s, 0.0),
        Vec3::new(24.0 * s, 43.0 * s, 20.0 * s),
        2.4 * s,
        body_c,
    );
    mb.push_beveled_box(
        Vec3::new(0.0, 42.5 * s, 0.0),
        Vec3::new(28.0 * s, 6.0 * s, 24.0 * s),
        1.4 * s,
        Color::srgb_u8(0x15, 0x80, 0x3D),
    );
    mb.push_faceted_gem(
        Vec3::new(0.0, 50.0 * s, 0.0),
        5.2 * s,
        11.0 * s,
        6,
        Color::srgb_u8(0x86, 0xEF, 0xAC),
        THEME.effects.stick_totem_glow,
    );
    for side in [-1.0_f32, 1.0] {
        mb.push_capsule_segment(
            Vec3::new(side * 11.0 * s, 26.0 * s, 0.0),
            Vec3::new(side * 19.0 * s, 33.0 * s, 0.0),
            2.2 * s,
            1.2 * s,
            8,
            body_c,
        );
        mb.push_petal_blade(
            Vec3::new(side * 18.0 * s, 33.5 * s, 0.0),
            if side > 0.0 { 0.0 } else { std::f32::consts::PI },
            11.0 * s,
            5.2 * s,
            2.2 * s,
            -0.5 * s,
            Color::srgb_u8(0x16, 0xA3, 0x4A),
            Color::srgb_u8(0x4A, 0xDE, 0x80),
        );
    }
    mb.push_oriented_ellipsoid(
        Vec3::new(0.0, 25.0 * s, 10.6 * s),
        Vec3::splat(6.5 * s),
        0.0,
        0.0,
        0.0,
        3,
        12,
        THEME.effects.stick_totem_glow,
    );
    mb.push_oriented_ellipsoid(
        Vec3::new(0.0, 25.0 * s, 15.8 * s),
        Vec3::splat(2.4 * s),
        0.0,
        0.0,
        0.0,
        2,
        8,
        THEME.characters.eye_glint,
    );
    mb.build()
}

pub(super) fn build_stick_bug_mesh(hit_flash: bool, has_shield: bool) -> Mesh {
    let mut mb = ColorMeshBuilder::new();
    let s = SIM_TO_WORLD;
    let body_c = if hit_flash {
        THEME.characters.mob_hit_flash
    } else {
        THEME.effects.stick_bug_body
    };
    let hi_c = if hit_flash {
        THEME.characters.mob_hit_flash
    } else {
        THEME.effects.stick_bug_highlight
    };
    if has_shield {
        mb.push_ring_band(
            Vec3::new(0.0, 0.06, 0.0),
            40.0 * s,
            45.0 * s,
            0.06,
            24,
            Color::srgba(132.0 / 255.0, 204.0 / 255.0, 22.0 / 255.0, 0.8),
        );
    }
    for (side, sz) in [
        (-1.0_f32, 12.0_f32),
        (1.0, 12.0),
        (-1.0, 0.0),
        (1.0, 0.0),
        (-1.0, -12.0),
        (1.0, -12.0),
    ] {
        let hip = Vec3::new(side * 7.0 * s, 14.0 * s, sz * s);
        let knee = Vec3::new(side * 19.0 * s, 17.0 * s, sz * 1.2 * s);
        let foot = Vec3::new(side * 25.0 * s, 2.0 * s, sz * 1.3 * s);
        mb.push_capsule_segment(hip, knee, 2.2 * s, 1.7 * s, 8, body_c);
        mb.push_capsule_segment(knee, foot, 1.7 * s, 0.8 * s, 8, body_c);
    }
    mb.push_tapered_cylinder(Vec2::ZERO, 6.0 * s, 52.0 * s, 9.8 * s, 7.6 * s, 12, body_c, true);
    mb.push_ring_band(Vec3::new(0.0, 22.0 * s, 0.0), 8.2 * s, 10.2 * s, 2.2 * s, 12, hi_c);
    mb.push_ring_band(Vec3::new(0.0, 38.0 * s, 0.0), 7.6 * s, 9.4 * s, 2.2 * s, 12, hi_c);
    mb.push_tapered_cylinder(Vec2::ZERO, 50.0 * s, 68.0 * s, 6.4 * s, 5.6 * s, 10, hi_c, true);
    for side in [-1.0_f32, 1.0] {
        mb.push_capsule_segment(
            Vec3::new(side * 4.5 * s, 67.0 * s, 0.0),
            Vec3::new(side * 9.5 * s, 79.0 * s, 2.5 * s),
            1.3 * s,
            0.6 * s,
            8,
            hi_c,
        );
        mb.push_oriented_ellipsoid(
            Vec3::new(side * 9.5 * s, 79.5 * s, 2.5 * s),
            Vec3::splat(1.5 * s),
            0.0,
            0.0,
            0.0,
            2,
            8,
            hi_c,
        );
        mb.push_oriented_ellipsoid(
            Vec3::new(side * 3.8 * s, 60.0 * s, 5.5 * s),
            Vec3::splat(2.6 * s),
            0.0,
            0.0,
            0.0,
            3,
            10,
            THEME.effects.stick_bug_eye,
        );
        mb.push_oriented_ellipsoid(
            Vec3::new(side * 3.8 * s + 0.6 * s, 60.7 * s, 7.8 * s),
            Vec3::splat(0.85 * s),
            0.0,
            0.0,
            0.0,
            2,
            6,
            THEME.characters.eye_glint,
        );
    }
    mb.push_petal_blade(
        Vec3::new(-8.0 * s, 28.0 * s, 0.0),
        std::f32::consts::PI,
        14.0 * s,
        6.0 * s,
        2.5 * s,
        -0.5 * s,
        Color::srgb_u8(0x16, 0xA3, 0x4A),
        Color::srgb_u8(0x4A, 0xDE, 0x80),
    );
    mb.push_petal_blade(
        Vec3::new(8.0 * s, 40.0 * s, 0.0),
        0.0,
        12.0 * s,
        5.2 * s,
        2.2 * s,
        -0.5 * s,
        Color::srgb_u8(0x16, 0xA3, 0x4A),
        Color::srgb_u8(0x22, 0xC5, 0x5E),
    );
    mb.build()
}

pub(super) fn build_hive_arrow_mesh() -> Mesh {
    let mut mb = ColorMeshBuilder::new();
    let s = SIM_TO_WORLD;
    let gold = Color::srgb_u8(0xFA, 0xCC, 0x15);
    let hi = Color::srgb_u8(0xFE, 0xF0, 0x8A);
    // Объёмный хвост и двойной шеврон указателя улья
    mb.push_beveled_box(
        Vec3::new(-9.5 * s, 0.055, 0.0),
        Vec3::new(15.0 * s, 0.09, 6.8 * s),
        0.025,
        INK_DARK,
    );
    mb.push_beveled_box(
        Vec3::new(-9.5 * s, 0.075, 0.0),
        Vec3::new(13.6 * s, 0.07, 5.2 * s),
        0.02,
        gold,
    );
    // Наконечник-пирамида (верх и тёмный контур снизу)
    let tip_top = Vec3::new(20.0 * s, 0.13, 0.0);
    let left_top = Vec3::new(-3.0 * s, 0.11, -13.0 * s);
    let right_top = Vec3::new(-3.0 * s, 0.11, 13.0 * s);
    let mid_spine = Vec3::new(2.0 * s, 0.16, 0.0);
    mb.push_tri_oriented(tip_top, left_top, mid_spine, Vec3::Y, hi);
    mb.push_tri_oriented(tip_top, mid_spine, right_top, Vec3::Y, gold);
    mb.push_tri_oriented(mid_spine, left_top, right_top, Vec3::Y, gold);
    mb.push_tri_oriented(
        Vec3::new(21.5 * s, 0.02, 0.0),
        Vec3::new(-4.5 * s, 0.02, 14.5 * s),
        Vec3::new(-4.5 * s, 0.02, -14.5 * s),
        Vec3::NEG_Y,
        INK_DARK,
    );
    mb.build()
}

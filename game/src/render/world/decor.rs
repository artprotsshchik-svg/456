//! Декор полей, проверка свободных зон для декора и 3D-структуры 17 полей (лужайки, ограда, достопримечательности).

use bevy::prelude::*;
use roymed_core::catalog::GameCatalog;
use roymed_core::engine::StaticCollider;
use roymed_core::random::hash2d;
use roymed_core::types::{BossSpawnMode, FieldDef, FieldId, FieldLandmark};

use crate::render::mesh_builder::ColorMeshBuilder;
use crate::render::types::{sim_to_world_xz, SIM_TO_WORLD};
use crate::theme::{CHUNK_SIZE, THEME};

use super::terrain::{
    field_lawn_palette, lerp_color, push_ellipse_disc, push_ground_rect, push_world_segment_bar,
    sample_chunk_decor_specs,
};

/// Проверяет, свободна ли точка `(wx, wy)` от полей, дорог, площади улья и боссов (`world.ts` L115–159).
pub fn is_clear_decor_spot(catalog: &GameCatalog, wx: f64, wy: f64, wall_inset: f64) -> bool {
    if wx.abs() >= wall_inset - 40.0 || wy.abs() >= wall_inset - 40.0 {
        return false;
    }
    let plaza = &catalog.constants.hive_plaza;
    if wx >= plaza.cx - plaza.half_w - 44.0
        && wx <= plaza.cx + plaza.half_w + 44.0
        && wy >= plaza.cy - plaza.half_h - 56.0
        && wy <= plaza.cy + plaza.half_h + 44.0
    {
        return false;
    }
    for f in &catalog.world.fields {
        if wx >= f.cx - f.half_w - 82.0
            && wx <= f.cx + f.half_w + 82.0
            && wy >= f.cy - f.half_h - 82.0
            && wy <= f.cy + f.half_h + 82.0
        {
            return false;
        }
    }
    for b in &catalog.entities.bosses {
        if b.spawn_mode.unwrap_or(BossSpawnMode::Fixed) != BossSpawnMode::Fixed {
            continue;
        }
        let dx = wx - b.x;
        let dy = wy - b.y;
        if dx * dx + dy * dy < 105.0 * 105.0 {
            return false;
        }
    }
    for r in &catalog.road_segments {
        if wx >= r.x1 - 28.0 && wx <= r.x2 + 28.0 && wy >= r.y1 - 28.0 && wy <= r.y2 + 28.0 {
            return false;
        }
    }
    true
}

/// Строит полный статический 3D-комплекс поля: однородную зелёную лужайку (плюс альпийские террасы
/// и скалы по краям для `MountainTop`), бордюры, паутину, 7 `FieldLandmark` и крупный роблоксовский декор углов.
/// Деревянные таблички у входа убраны по эталону BSS.
pub fn build_field_structure_mesh(_catalog: &GameCatalog, field: &FieldDef) -> Mesh {
    let mut mb = ColorMeshBuilder::new();
    let s = SIM_TO_WORLD;
    let rx = field.cx - field.half_w;
    let ry = field.cy - field.half_h;
    let rw = field.half_w * 2.0;
    let rh = field.half_h * 2.0;
    let r_right = field.cx + field.half_w;
    let r_bot = field.cy + field.half_h;

    // 1. Тень и бордюр поля
    push_ground_rect(
        &mut mb,
        rx - 18.0,
        ry - 4.0,
        r_right + 18.0,
        r_bot + 24.0,
        -0.012,
        THEME.world.field_shadow,
    );
    let (curb_side, curb_top) = if field.id == FieldId::MountainTop {
        (THEME.world.curb_mountain, THEME.world.curb_mountain_top)
    } else {
        (THEME.world.curb_timber, THEME.world.curb_timber_top)
    };
    mb.push_box(
        sim_to_world_xz(field.cx, field.cy + 4.0, 0.04),
        Vec3::new(((rw + 24.0) as f32) * s, 0.16, ((rh + 20.0) as f32) * s),
        curb_side,
    );
    push_ground_rect(
        &mut mb,
        rx - 12.0,
        ry - 9.0,
        r_right + 12.0,
        r_bot + 8.0,
        0.125,
        curb_top,
    );

    // 2. Однородная яркая зелёная лужайка поля (включая MountainTop)
    let (col_a, col_b) = field_lawn_palette(field.id);
    push_ground_rect(&mut mb, rx - 4.0, ry - 4.0, r_right + 4.0, r_bot + 4.0, 0.132, col_a);
    let stripe_w = 54.0;
    let mut sx_w = (rx / stripe_w).floor() * stripe_w;
    while sx_w < r_right + stripe_w {
        let sx1 = sx_w.max(rx - 4.0);
        let sx2 = (sx_w + stripe_w).min(r_right + 4.0);
        if sx2 > sx1 {
            push_ground_rect(&mut mb, sx1, ry - 4.0, sx2, r_bot + 4.0, 0.136, col_b);
        }
        sx_w += stripe_w * 2.0;
    }
    let rim = lerp_color(col_a, Color::WHITE, THEME.world.field_rim_lighten * 0.65);
    let w = THEME.world.field_rim_width;
    let (x1, y1, x2, y2) = (rx - 4.0, ry - 4.0, r_right + 4.0, r_bot + 4.0);
    let y_rim = 0.139;
    push_ground_rect(&mut mb, x1, y1, x2, y1 + w, y_rim, rim);
    push_ground_rect(&mut mb, x1, y2 - w, x2, y2, y_rim, rim);
    push_ground_rect(&mut mb, x1, y1 + w, x1 + w, y2 - w, y_rim, rim);
    push_ground_rect(&mut mb, x2 - w, y1 + w, x2, y2 - w, y_rim, rim);

    // Альпийский камень/террасы и флагшток для MountainTop без перекрытия зелёного газона
    if field.id == FieldId::MountainTop {
        let terraces = [(0.68_f64, 110.0_f64, false), (0.38, -115.0, true), (0.16, 55.0, true)];
        for &(y_frac, gate_off, snow_cap) in &terraces {
            let ty = ry + rh * y_frac;
            let pass_x = field.cx + gate_off;
            let pass_half = 68.0;
            for &(seg_start, seg_end) in
                &[(rx - 6.0, pass_x - pass_half), (pass_x + pass_half, r_right + 6.0)]
            {
                if seg_end <= seg_start {
                    continue;
                }
                let seg_cx = (seg_start + seg_end) * 0.5;
                let sw = ((seg_end - seg_start) as f32) * s;
                mb.push_box(
                    sim_to_world_xz(seg_cx, ty + 4.0, 0.30),
                    Vec3::new(sw, 0.36, 18.0 * s),
                    Color::srgb_u8(0x47, 0x55, 0x69),
                );
                mb.push_box(
                    sim_to_world_xz(seg_cx, ty + 2.0, 0.50),
                    Vec3::new(sw, 0.08, 20.0 * s),
                    if snow_cap {
                        Color::srgb_u8(0xE2, 0xE8, 0xF0)
                    } else {
                        Color::srgb_u8(0x94, 0xA3, 0xB8)
                    },
                );
            }
        }

        let d = THEME.scales.decor_scale_mult as f32;
        let push_crag = |mb: &mut ColorMeshBuilder, cx_l: f64, cy_l: f64, sz: f64, snowy: bool| {
            let xz = Vec2::new((cx_l as f32) * s, (cy_l as f32) * s);
            let bs = (sz as f32) * s * (0.75 + 0.25 * d);
            mb.push_box(
                Vec3::new(xz.x, bs * 0.70, xz.y),
                Vec3::new(bs * 1.4, bs * 1.4, bs * 1.3),
                Color::srgb_u8(0x47, 0x55, 0x69),
            );
            mb.push_box(
                Vec3::new(xz.x + bs * 0.45, bs * 0.45, xz.y),
                Vec3::new(bs * 0.9, bs * 0.9, bs * 0.9),
                Color::srgb_u8(0x64, 0x74, 0x8B),
            );
            if snowy {
                mb.push_box(
                    Vec3::new(xz.x, bs * 1.46, xz.y),
                    Vec3::new(bs * 1.1, bs * 0.24, bs * 1.0),
                    Color::srgb_u8(0xF8, 0xFA, 0xFC),
                );
            }
        };
        for i in 0..8 {
            let y_off = ry + 95.0 + (i as f64) * 160.0;
            let snowy = i < 5;
            push_crag(&mut mb, rx - 34.0, y_off, 22.0 + hash2d(i * 17, 101) * 12.0, snowy);
            push_crag(&mut mb, r_right + 34.0, y_off, 22.0 + hash2d(i * 23, 202) * 12.0, snowy);
        }
        for i in 0..9 {
            let x_off = rx + 95.0 + (i as f64) * 210.0;
            push_crag(&mut mb, x_off, ry - 32.0, 24.0 + hash2d(i * 31, 303) * 12.0, true);
        }

        // Каирн и флаг на северном краю
        let fx = field.cx;
        let fy = ry - 12.0;
        let cairn_xz = Vec2::new((fx as f32) * s, (fy as f32) * s);
        mb.push_box(
            Vec3::new(cairn_xz.x, 0.50, cairn_xz.y),
            Vec3::new(48.0 * s, 0.9, 44.0 * s),
            Color::srgb_u8(0x64, 0x74, 0x8B),
        );
        mb.push_box(
            Vec3::new(cairn_xz.x, 1.15, cairn_xz.y),
            Vec3::new(30.0 * s, 0.45, 28.0 * s),
            Color::srgb_u8(0xCB, 0xD5, 0xE1),
        );
        mb.push_box(
            Vec3::new(cairn_xz.x, 2.85, cairn_xz.y),
            Vec3::new(4.5 * s, 3.2, 4.5 * s),
            Color::srgb_u8(0xF8, 0xFA, 0xFC),
        );
        mb.push_box(
            Vec3::new(cairn_xz.x + 25.0 * s, 3.65, cairn_xz.y),
            Vec3::new(46.0 * s, 22.0 * s, 3.0 * s),
            Color::srgb_u8(0xE1, 0x1D, 0x48),
        );
    }

    // 3. Паутины в углах (Spider Field)
    let f_top = ry - 13.0;
    let f_bot = r_bot + 13.0;
    let f_left = rx - 13.0;
    let f_right = r_right + 13.0;
    if field.landmark == Some(FieldLandmark::Webs) {
        for &(wx, wy, sxd, syd) in &[
            (f_left + 6.0, f_top + 6.0, 1.0, 1.0),
            (f_right - 6.0, f_top + 6.0, -1.0, 1.0),
            (f_left + 6.0, f_bot - 6.0, 1.0, -1.0),
            (f_right - 6.0, f_bot - 6.0, -1.0, -1.0),
        ] {
            push_world_segment_bar(&mut mb, wx, wy, wx + 68.0 * sxd, wy + 20.0 * syd, 0.56, 2.5, 1.2, THEME.world.spider_web);
            push_world_segment_bar(&mut mb, wx, wy, wx + 52.0 * sxd, wy + 52.0 * syd, 0.56, 2.5, 1.2, THEME.world.spider_web);
            push_world_segment_bar(&mut mb, wx, wy, wx + 20.0 * sxd, wy + 68.0 * syd, 0.56, 2.5, 1.2, THEME.world.spider_web);
            push_world_segment_bar(&mut mb, wx + 30.0 * sxd, wy + 8.0 * syd, wx + 8.0 * sxd, wy + 30.0 * syd, 0.56, 2.0, 1.1, THEME.world.spider_web);
            push_world_segment_bar(&mut mb, wx + 52.0 * sxd, wy + 15.0 * syd, wx + 15.0 * sxd, wy + 52.0 * syd, 0.56, 2.0, 1.1, THEME.world.spider_web);
        }
    }

    // 4. Крупные роблоксовские достопримечательности (`FieldLandmark`) + декор углов
    append_field_landmark_props(&mut mb, field, rx, r_right, ry, r_bot);

    mb.build()
}

fn append_field_landmark_props(
    mb: &mut ColorMeshBuilder,
    field: &FieldDef,
    f_left: f64,
    f_right: f64,
    f_top: f64,
    f_bot: f64,
) {
    let d = THEME.scales.decor_scale_mult as f32;
    let s = SIM_TO_WORLD * (0.70 + 0.30 * d);
    let sd = SIM_TO_WORLD * d;

    match field.landmark {
        Some(FieldLandmark::Stump) => {
            let sx = field.cx;
            let sy = f_top - 72.0;
            let xz = Vec2::new((sx as f32) * SIM_TO_WORLD, (sy as f32) * SIM_TO_WORLD);
            push_ellipse_disc(mb, sx, sy + 24.0, 0.01, 118.0, 42.0, 18, THEME.world.stump_shadow);
            // Монументальный ребристый пень (усечённый цилиндр с кольцами роста, корнями-контрфорсами и грибами)
            let h_top = 3.05 * d * 0.55;
            let r_base = 56.0 * sd * 0.65;
            let r_top = 47.0 * sd * 0.65;
            mb.push_tapered_cylinder(xz, 0.0, h_top, r_base, r_top, 14, THEME.world.stump_bark, true);
            mb.push_tapered_cylinder(xz, h_top, h_top + 0.14 * d * 0.55, r_top * 0.90, r_top * 0.90, 14, THEME.world.stump_top, true);
            mb.push_ring_band(Vec3::new(xz.x, h_top + 0.16 * d * 0.55, xz.y), r_top * 0.44, r_top * 0.66, 0.06, 14, THEME.world.stump_ring);
            mb.push_ring_band(Vec3::new(xz.x, h_top + 0.18 * d * 0.55, xz.y), r_top * 0.18, r_top * 0.30, 0.06, 12, THEME.world.stump_ring);
            // Выступающие корни-лапы по 5 сторонам
            for ri in 0..5usize {
                let a = (ri as f32) * std::f32::consts::TAU / 5.0 + 0.2;
                let dir = Vec2::new(a.cos(), a.sin());
                mb.push_capsule_segment(
                    Vec3::new(xz.x + dir.x * r_top * 0.72, 1.35 * d * 0.55, xz.y + dir.y * r_top * 0.72),
                    Vec3::new(xz.x + dir.x * (r_base + 24.0 * sd * 0.65), 0.25 * d * 0.55, xz.y + dir.y * (r_base + 24.0 * sd * 0.65)),
                    13.0 * sd * 0.65,
                    6.5 * sd * 0.65,
                    8,
                    THEME.world.stump_bark,
                );
            }
            // Грибы-полки и пучки зелёного мха на боку пня
            mb.push_dome(Vec3::new(xz.x - 46.0 * sd * 0.65, 1.8 * d * 0.55, xz.y + 34.0 * sd * 0.65), Vec3::new(16.0 * sd * 0.65, 0.36 * d * 0.55, 12.0 * sd * 0.65), 0.3, 0.0, 0.0, 3, 10, Color::srgb_u8(0xF5, 0x9E, 0x0B));
            mb.push_dome(Vec3::new(xz.x + 44.0 * sd * 0.65, 2.15 * d * 0.55, xz.y + 28.0 * sd * 0.65), Vec3::new(14.0 * sd * 0.65, 0.32 * d * 0.55, 11.0 * sd * 0.65), -0.4, 0.0, 0.0, 3, 10, Color::srgb_u8(0x22, 0xC5, 0x5E));
        }
        Some(FieldLandmark::Pine) => {
            for (idx, &(px, py)) in [
                (f_left - 64.0, f_top - 36.0),
                (f_right + 64.0, f_top - 36.0),
                (f_left - 64.0, f_bot + 36.0),
                (f_right + 64.0, f_bot + 36.0),
            ]
            .iter()
            .enumerate()
            {
                let xz = Vec2::new((px as f32) * SIM_TO_WORLD, (py as f32) * SIM_TO_WORLD);
                let sz = 0.92 + (hash2d(idx as i32 * 13, 77) as f32) * 0.36;
                let h_sc = d * 0.5 * sz;
                push_ellipse_disc(mb, px, py + 18.0, 0.01, 48.0, 18.0, 12, THEME.world.pine_shadow);
                mb.push_tapered_cylinder(xz, 0.0, 2.3 * h_sc, 9.5 * sd * 0.6 * sz, 6.2 * sd * 0.6 * sz, 10, THEME.world.pine_trunk, true);
                // Четыре конических яруса хвои + заснеженная макушка
                mb.push_tapered_cylinder(xz, 1.85 * h_sc, 3.35 * h_sc, 31.0 * s * sz, 5.5 * s * sz, 10, Color::srgb_u8(0x23, 0x6B, 0x43), true);
                mb.push_tapered_cylinder(xz, 2.95 * h_sc, 4.45 * h_sc, 24.5 * s * sz, 4.5 * s * sz, 10, THEME.world.pine_foliage, true);
                mb.push_tapered_cylinder(xz, 3.95 * h_sc, 5.35 * h_sc, 17.5 * s * sz, 2.8 * s * sz, 10, THEME.world.pine_foliage_light, true);
                mb.push_tapered_cylinder(xz, 4.85 * h_sc, 5.95 * h_sc, 9.6 * s * sz, 0.8 * s * sz, 8, Color::srgb_u8(0xE2, 0xE8, 0xF0), true);
            }
        }
        Some(FieldLandmark::Mountain) => {
            for &(mx, my, sc) in &[
                (f_left - 68.0, f_top - 32.0, 1.05_f32),
                (f_right + 68.0, f_top - 32.0, 1.05),
                (field.cx, f_top - 72.0, 1.35),
            ] {
                let xz = Vec2::new((mx as f32) * SIM_TO_WORLD, (my as f32) * SIM_TO_WORLD);
                let bsc = sc * d * 0.65;
                push_ellipse_disc(mb, mx, my + 14.0, 0.01, 60.0 * (sc as f64), 20.0 * (sc as f64), 12, THEME.world.mountain_shadow);
                // Гранёные пики гор + снежные вершины + голубой кристалл
                mb.push_tapered_cylinder(xz, 0.0, 4.2 * bsc, 36.0 * SIM_TO_WORLD * bsc, 16.0 * SIM_TO_WORLD * bsc, 7, THEME.world.mountain_rock, true);
                mb.push_tapered_cylinder(xz, 4.0 * bsc, 5.65 * bsc, 17.0 * SIM_TO_WORLD * bsc, 2.2 * SIM_TO_WORLD * bsc, 7, THEME.world.mountain_snow, true);
                mb.push_tapered_cylinder(
                    xz + Vec2::new(15.0 * s * sc, 10.0 * s * sc),
                    0.0,
                    3.0 * bsc,
                    20.0 * SIM_TO_WORLD * bsc,
                    6.5 * SIM_TO_WORLD * bsc,
                    6,
                    THEME.world.mountain_rock_light,
                    true,
                );
                mb.push_faceted_gem(
                    Vec3::new(xz.x - 19.0 * s * sc, 1.45 * bsc, xz.y + 20.0 * s * sc),
                    7.5 * s * sc,
                    2.6 * bsc,
                    6,
                    Color::srgb_u8(0xE0, 0xF2, 0xFE),
                    THEME.world.crystal_vein,
                );
            }
        }
        Some(FieldLandmark::Cactus) => {
            for (idx, &(cx_p, cy_p)) in [
                (f_left - 58.0, f_top - 26.0),
                (f_right + 58.0, f_top - 26.0),
                (f_left - 58.0, f_bot + 26.0),
                (f_right + 58.0, f_bot + 26.0),
            ]
            .iter()
            .enumerate()
            {
                let xz = Vec2::new((cx_p as f32) * SIM_TO_WORLD, (cy_p as f32) * SIM_TO_WORLD);
                let sz = 0.90 + (hash2d(idx as i32 * 19, 31) as f32) * 0.32;
                let h_k = d * 0.62 * sz;
                push_ellipse_disc(mb, cx_p, cy_p + 15.0, 0.01, 36.0, 14.0, 10, THEME.world.pine_shadow);
                mb.push_tapered_cylinder(xz, 0.0, 0.45, 16.5 * s * sz, 15.0 * s * sz, 10, Color::srgb_u8(0xD9, 0x77, 0x06), true);
                // Ребристый ствол сагуаро + скруглённая макушка + изогнутые руки
                mb.push_tapered_cylinder(xz, 0.4, 4.35 * h_k, 8.6 * s * sz, 7.8 * s * sz, 8, THEME.world.cactus_body, true);
                mb.push_dome(Vec3::new(xz.x, 4.32 * h_k, xz.y), Vec3::new(7.8 * s * sz, 0.72 * h_k, 7.8 * s * sz), 0.0, 0.0, 0.0, 3, 10, THEME.world.cactus_body);
                for (side, arm_y, top_y) in [(-1.0_f32, 2.0 * h_k, 3.55 * h_k), (1.0, 1.7 * h_k, 3.2 * h_k)] {
                    let sh = Vec3::new(xz.x + side * 6.5 * s * sz, arm_y, xz.y);
                    let el = Vec3::new(xz.x + side * 17.5 * s * sz, arm_y + 0.18 * h_k, xz.y);
                    let tip = Vec3::new(xz.x + side * 18.0 * s * sz, top_y, xz.y);
                    mb.push_capsule_segment(sh, el, 4.8 * s * sz, 4.5 * s * sz, 8, Color::srgb_u8(0x15, 0x80, 0x3D));
                    mb.push_capsule_segment(el, tip, 4.5 * s * sz, 4.2 * s * sz, 8, Color::srgb_u8(0x15, 0x80, 0x3D));
                }
                // Цветущий розовый цветок кактуса на вершине
                mb.push_dome(Vec3::new(xz.x, 4.82 * h_k, xz.y), Vec3::new(6.8 * s * sz, 0.58 * h_k, 6.8 * s * sz), 0.0, 0.0, 0.0, 3, 10, THEME.world.cactus_bloom);
            }
        }
        Some(FieldLandmark::Coconut) => {
            for (idx, &(px, py)) in [
                (f_left - 62.0, f_top - 26.0),
                (f_right + 62.0, f_top - 26.0),
                (f_left - 62.0, f_bot + 30.0),
                (f_right + 62.0, f_bot + 30.0),
            ]
            .iter()
            .enumerate()
            {
                let xz = Vec2::new((px as f32) * SIM_TO_WORLD, (py as f32) * SIM_TO_WORLD);
                let sz = 0.92 + (hash2d(idx as i32 * 29, 43) as f32) * 0.30;
                let h_k = d * 0.65 * sz;
                push_ellipse_disc(mb, px, py + 17.0, 0.01, 42.0, 16.0, 12, THEME.world.pine_shadow);
                mb.push_tapered_cylinder(xz, 0.0, 0.30, 21.0 * s * sz, 19.0 * s * sz, 12, Color::srgb_u8(0xFD, 0xE6, 0x8A), true);
                for seg in 0..4usize {
                    let y0 = (seg as f32) * 0.98 * h_k + 0.2;
                    let y1 = y0 + 1.08 * h_k;
                    let sx_off = (seg as f32) * 2.1 * s * sz;
                    let rb = (7.2 - seg as f32 * 0.65) * s * sz;
                    let rt = (6.6 - seg as f32 * 0.65) * s * sz;
                    mb.push_tapered_cylinder(Vec2::new(xz.x + sx_off, xz.y), y0, y1, rb, rt, 9, THEME.world.coconut_trunk, true);
                }
                let top = Vec3::new(xz.x + 6.8 * s * sz, 4.18 * h_k, xz.y);
                for f_idx in 0..7usize {
                    let ang = (f_idx as f32) / 7.0 * std::f32::consts::TAU + 0.15 * (idx as f32);
                    mb.push_petal_blade(
                        top,
                        ang,
                        34.0 * s * sz,
                        13.5 * s * sz,
                        0.48 * h_k,
                        -0.65 * h_k,
                        if f_idx % 2 == 0 { THEME.world.coconut_frond } else { THEME.world.coconut_frond_light },
                        THEME.world.coconut_frond_light,
                    );
                }
                for &(ox, oz) in &[(-4.5_f32, 4.5_f32), (6.5, 2.0), (1.0, -5.0)] {
                    mb.push_oriented_ellipsoid(
                        top + Vec3::new(ox * s * sz, -0.35, oz * s * sz),
                        Vec3::splat(5.4 * s * sz),
                        0.0,
                        0.0,
                        0.0,
                        3,
                        10,
                        THEME.world.coconut_fruit,
                    );
                }
            }
        }
        Some(FieldLandmark::Pepper) => {
            for (idx, &(px, py)) in [
                (f_left - 58.0, f_top - 26.0),
                (f_right + 58.0, f_top - 26.0),
                (f_left - 58.0, f_bot + 26.0),
                (f_right + 58.0, f_bot + 26.0),
            ]
            .iter()
            .enumerate()
            {
                let xz = Vec2::new((px as f32) * SIM_TO_WORLD, (py as f32) * SIM_TO_WORLD);
                let sz = 0.94 + (hash2d(idx as i32 * 37, 17) as f32) * 0.28;
                push_ellipse_disc(mb, px, py + 14.0, 0.01, 38.0, 14.0, 12, THEME.world.pine_shadow);
                // Базальтовый вулканический постамент + пышная куполообразная крона + острые перцы
                mb.push_tapered_cylinder(xz, 0.0, 0.65, 22.0 * s * sz, 19.5 * s * sz, 8, Color::srgb_u8(0x27, 0x27, 0x2A), true);
                mb.push_dome(Vec3::new(xz.x, 0.60, xz.y), Vec3::new(20.0 * s * sz, 1.85 * sz, 19.0 * s * sz), 0.0, 0.0, 0.0, 3, 12, THEME.world.pepper_bush);
                mb.push_dome(Vec3::new(xz.x, 2.05 * sz, xz.y), Vec3::new(14.0 * s * sz, 1.15 * sz, 13.5 * s * sz), 0.0, 0.0, 0.0, 3, 10, Color::srgb_u8(0x16, 0xA3, 0x4A));
                // Огромный центральный тотем-перец наверху куста
                mb.push_capsule_segment(
                    Vec3::new(xz.x - 1.5 * s * sz, 2.9 * sz, xz.y),
                    Vec3::new(xz.x + 2.5 * s * sz, 4.35 * sz, xz.y),
                    5.2 * s * sz,
                    1.2 * s * sz,
                    10,
                    THEME.world.pepper_pod_hot,
                );
                mb.push_tapered_cylinder(Vec2::new(xz.x - 1.5 * s * sz, xz.y), 2.55 * sz, 3.05 * sz, 4.2 * s * sz, 2.2 * s * sz, 8, Color::srgb_u8(0x16, 0xA3, 0x4A), true);
                for (ox, oy, pcol) in [(-11.0 * s * sz, 1.35 * sz, THEME.world.pepper_pod), (10.0 * s * sz, 1.45 * sz, THEME.world.pepper_pod), (0.0, 1.95 * sz, THEME.world.pepper_pod_hot)] {
                    mb.push_tapered_cylinder(Vec2::new(xz.x + ox, xz.y + 15.0 * s * sz), oy, oy + 0.95 * sz, 3.8 * s * sz, 0.9 * s * sz, 8, pcol, true);
                }
            }
        }
        _ => append_non_landmark_field_corners(mb, field.id, f_left, f_right, f_top, f_bot),
    }
}

fn append_non_landmark_field_corners(
    mb: &mut ColorMeshBuilder,
    field_id: FieldId,
    f_left: f64,
    f_right: f64,
    f_top: f64,
    f_bot: f64,
) {
    let d = THEME.scales.decor_scale_mult as f32;
    let s = SIM_TO_WORLD * (0.72 + 0.28 * d);
    let corners = [
        (f_left - 54.0, f_top - 24.0),
        (f_right + 54.0, f_top - 24.0),
        (f_left - 54.0, f_bot + 26.0),
        (f_right + 54.0, f_bot + 26.0),
    ];

    match field_id {
        FieldId::Dandelion | FieldId::Sunflower => {
            let is_sun = field_id == FieldId::Sunflower;
            let head_col = if is_sun { Color::srgb_u8(0xFA, 0xCC, 0x15) } else { Color::srgb_u8(0xFF, 0xFC, 0xF0) };
            for (idx, &(cx, cy)) in corners.iter().enumerate() {
                let xz = Vec2::new((cx as f32) * SIM_TO_WORLD, (cy as f32) * SIM_TO_WORLD);
                let sz = 0.90 + (hash2d(idx as i32 * 11, 5) as f32) * 0.30;
                mb.push_tapered_cylinder(xz, 0.0, 0.42, 12.0 * s * sz, 10.5 * s * sz, 10, Color::srgb_u8(0x15, 0x80, 0x3D), true);
                mb.push_tapered_cylinder(xz, 0.4, 2.85 * sz, 3.4 * s * sz, 2.8 * s * sz, 8, Color::srgb_u8(0x16, 0xA3, 0x4A), true);
                mb.push_petal_blade(Vec3::new(xz.x, 1.05 * sz, xz.y), 0.4, 15.0 * s * sz, 7.2 * s * sz, 0.32 * sz, -0.1 * sz, Color::srgb_u8(0x15, 0x80, 0x3D), Color::srgb_u8(0x22, 0xC5, 0x5E));
                if is_sun {
                    for p in 0..8usize {
                        let a = (p as f32) * std::f32::consts::TAU / 8.0 + 0.15 * (idx as f32);
                        mb.push_petal_blade(Vec3::new(xz.x, 2.85 * sz, xz.y), a, 17.5 * s * sz, 7.0 * s * sz, 0.25 * sz, -0.08 * sz, head_col, Color::srgb_u8(0xFE, 0xF0, 0x8A));
                    }
                    mb.push_dome(Vec3::new(xz.x, 2.95 * sz, xz.y), Vec3::new(8.2 * s * sz, 0.55 * sz, 8.2 * s * sz), 0.0, 0.0, 0.0, 3, 12, Color::srgb_u8(0x78, 0x35, 0x0F));
                } else {
                    mb.push_oriented_ellipsoid(Vec3::new(xz.x, 3.25 * sz, xz.y), Vec3::new(13.5 * s * sz, 1.05 * sz, 13.5 * s * sz), 0.0, 0.0, 0.0, 4, 14, head_col);
                }
            }
        }
        FieldId::Mushroom => {
            for (idx, &(mx, my)) in corners.iter().enumerate() {
                let xz = Vec2::new((mx as f32) * SIM_TO_WORLD, (my as f32) * SIM_TO_WORLD);
                let sz = 0.92 + (hash2d(idx as i32 * 23, 9) as f32) * 0.30;
                mb.push_tapered_cylinder(xz, 0.0, 1.85 * sz, 9.2 * s * sz, 7.2 * s * sz, 10, Color::srgb_u8(0xF5, 0xEC, 0xD8), true);
                mb.push_dome(Vec3::new(xz.x, 1.75 * sz, xz.y), Vec3::new(20.5 * s * sz, 1.25 * sz, 20.5 * s * sz), 0.0, 0.0, 0.0, 4, 14, Color::srgb_u8(0xEF, 0x44, 0x44));
                for (ox, oz) in [(-9.5 * s * sz, 8.5 * s * sz), (9.5 * s * sz, -6.5 * s * sz), (-3.5 * s * sz, -9.5 * s * sz)] {
                    mb.push_oriented_ellipsoid(Vec3::new(xz.x + ox, 2.55 * sz, xz.y + oz), Vec3::new(4.2 * s * sz, 0.25 * sz, 4.2 * s * sz), 0.0, 0.0, 0.0, 2, 8, Color::srgb_u8(0xFF, 0xFB, 0xEB));
                }
            }
        }
        FieldId::BlueFlower | FieldId::Clover => {
            let is_blue = field_id == FieldId::BlueFlower;
            let cap_col = if is_blue { Color::srgb_u8(0x38, 0xBD, 0xF8) } else { Color::srgb_u8(0x4A, 0xDE, 0x80) };
            let accent = if is_blue { Color::srgb_u8(0x1D, 0x4E, 0xD8) } else { Color::srgb_u8(0xFA, 0xCC, 0x15) };
            for (idx, &(bx, by)) in corners.iter().enumerate() {
                let xz = Vec2::new((bx as f32) * SIM_TO_WORLD, (by as f32) * SIM_TO_WORLD);
                let sz = 0.90 + (hash2d(idx as i32 * 17, 41) as f32) * 0.30;
                mb.push_dome(Vec3::new(xz.x, 0.0, xz.y), Vec3::new(16.0 * s * sz, 1.65 * sz, 15.0 * s * sz), 0.0, 0.0, 0.0, 3, 12, Color::srgb_u8(0x16, 0xA3, 0x4A));
                if is_blue {
                    for p in 0..5usize {
                        let a = (p as f32) * std::f32::consts::TAU / 5.0;
                        mb.push_petal_blade(Vec3::new(xz.x, 1.65 * sz, xz.y), a, 15.0 * s * sz, 7.6 * s * sz, 0.45 * sz, 0.1 * sz, accent, cap_col);
                    }
                    mb.push_faceted_gem(Vec3::new(xz.x, 2.15 * sz, xz.y), 4.6 * s * sz, 0.85 * sz, 6, Color::srgb_u8(0xE0, 0xF2, 0xFE), accent);
                } else {
                    for (lx, lz) in [(-7.5, -7.5), (7.5, -7.5), (-7.5, 7.5), (7.5, 7.5)] {
                        mb.push_dome(Vec3::new(xz.x + lx * s * sz, 1.55 * sz, xz.y + lz * s * sz), Vec3::new(7.4 * s * sz, 0.55 * sz, 7.4 * s * sz), 0.0, 0.0, 0.0, 3, 10, cap_col);
                    }
                    mb.push_dome(Vec3::new(xz.x, 1.95 * sz, xz.y), Vec3::new(4.8 * s * sz, 0.45 * sz, 4.8 * s * sz), 0.0, 0.0, 0.0, 2, 8, accent);
                }
            }
        }
        FieldId::Strawberry => {
            for (idx, &(sx, sy)) in corners.iter().enumerate() {
                let xz = Vec2::new((sx as f32) * SIM_TO_WORLD, (sy as f32) * SIM_TO_WORLD);
                let sz = 0.92 + (hash2d(idx as i32 * 7, 19) as f32) * 0.28;
                mb.push_tapered_cylinder(xz, 0.0, 1.05 * sz, 18.0 * s * sz, 15.0 * s * sz, 8, Color::srgb_u8(0x92, 0x40, 0x0E), true);
                mb.push_oriented_ellipsoid(Vec3::new(xz.x, 1.85 * sz, xz.y), Vec3::new(11.5 * s * sz, 0.95 * sz, 11.5 * s * sz), 0.0, 0.0, 0.0, 3, 12, Color::srgb_u8(0xF4, 0x3F, 0x5E));
                mb.push_star_prism(Vec3::new(xz.x, 2.75 * sz, xz.y), 10, 9.8 * s * sz, 5.2 * s * sz, 0.35 * sz, 0.0, Color::srgb_u8(0x22, 0xC5, 0x5E), Color::srgb_u8(0x15, 0x80, 0x3D));
            }
        }
        FieldId::Bamboo => {
            for (idx, &(bx, by)) in corners.iter().enumerate() {
                let xz = Vec2::new((bx as f32) * SIM_TO_WORLD, (by as f32) * SIM_TO_WORLD);
                let sz = 0.92 + (hash2d(idx as i32 * 31, 3) as f32) * 0.30;
                mb.push_tapered_cylinder(xz, 0.0, 0.44, 18.5 * s * sz, 16.5 * s * sz, 10, Color::srgb_u8(0x33, 0x41, 0x55), true);
                for &(ox, oz, h) in &[(-10.0 * s * sz, 4.0 * s * sz, 3.6_f32), (0.0, -4.0 * s * sz, 4.5), (10.0 * s * sz, 3.0 * s * sz, 3.2)] {
                    let stalk = Vec2::new(xz.x + ox, xz.y + oz);
                    mb.push_tapered_cylinder(stalk, 0.4, h * sz, 4.5 * s * sz, 4.0 * s * sz, 8, Color::srgb_u8(0x16, 0xA3, 0x4A), true);
                    mb.push_ring_band(Vec3::new(stalk.x, h * 0.52 * sz, stalk.y), 4.2 * s * sz, 5.2 * s * sz, 0.16, 10, Color::srgb_u8(0xBB, 0xF7, 0xD0));
                    mb.push_ring_band(Vec3::new(stalk.x, h * 0.84 * sz, stalk.y), 4.0 * s * sz, 5.0 * s * sz, 0.16, 10, Color::srgb_u8(0xBB, 0xF7, 0xD0));
                }
            }
        }
        FieldId::Pineapple => {
            for (idx, &(px, py)) in corners.iter().enumerate() {
                let xz = Vec2::new((px as f32) * SIM_TO_WORLD, (py as f32) * SIM_TO_WORLD);
                let sz = 0.92 + (hash2d(idx as i32 * 41, 13) as f32) * 0.30;
                mb.push_oriented_ellipsoid(Vec3::new(xz.x, 1.55 * sz, xz.y), Vec3::new(13.5 * s * sz, 1.55 * sz, 13.5 * s * sz), 0.0, 0.0, 0.0, 4, 14, Color::srgb_u8(0xFA, 0xCC, 0x15));
                mb.push_ring_band(Vec3::new(xz.x, 1.55 * sz, xz.y), 12.8 * s * sz, 14.5 * s * sz, 0.32 * sz, 14, Color::srgb_u8(0xD9, 0x77, 0x06));
                for p in 0..6usize {
                    let a = (p as f32) * std::f32::consts::TAU / 6.0;
                    mb.push_petal_blade(Vec3::new(xz.x, 2.95 * sz, xz.y), a, 15.0 * s * sz, 6.2 * s * sz, 0.95 * sz, 0.5 * sz, Color::srgb_u8(0x16, 0xA3, 0x4A), Color::srgb_u8(0x4A, 0xDE, 0x80));
                }
            }
        }
        FieldId::Pumpkin => {
            for (idx, &(px, py)) in corners.iter().enumerate() {
                let xz = Vec2::new((px as f32) * SIM_TO_WORLD, (py as f32) * SIM_TO_WORLD);
                let sz = 0.92 + (hash2d(idx as i32 * 47, 29) as f32) * 0.30;
                mb.push_oriented_ellipsoid(Vec3::new(xz.x, 1.35 * sz, xz.y), Vec3::new(16.0 * s * sz, 1.25 * sz, 16.0 * s * sz), 0.0, 0.0, 0.0, 4, 14, Color::srgb_u8(0xF9, 0x73, 0x16));
                mb.push_oriented_ellipsoid(Vec3::new(xz.x, 1.35 * sz, xz.y), Vec3::new(17.2 * s * sz, 1.15 * sz, 9.5 * s * sz), 0.78, 0.0, 0.0, 3, 12, Color::srgb_u8(0xEA, 0x58, 0x0C));
                mb.push_tapered_cylinder(xz, 2.35 * sz, 3.25 * sz, 4.2 * s * sz, 2.4 * s * sz, 8, Color::srgb_u8(0x15, 0x80, 0x3D), true);
            }
        }
        FieldId::Rose => {
            for (idx, &(rx, ry)) in corners.iter().enumerate() {
                let xz = Vec2::new((rx as f32) * SIM_TO_WORLD, (ry as f32) * SIM_TO_WORLD);
                let sz = 0.92 + (hash2d(idx as i32 * 53, 61) as f32) * 0.30;
                mb.push_dome(Vec3::new(xz.x, 0.0, xz.y), Vec3::new(17.5 * s * sz, 1.75 * sz, 17.5 * s * sz), 0.0, 0.0, 0.0, 3, 12, Color::srgb_u8(0x14, 0x53, 0x2D));
                for p in 0..6usize {
                    let a = (p as f32) * std::f32::consts::TAU / 6.0;
                    mb.push_petal_blade(Vec3::new(xz.x, 1.75 * sz, xz.y), a, 13.5 * s * sz, 7.6 * s * sz, 0.55 * sz, 0.12 * sz, Color::srgb_u8(0xE1, 0x1D, 0x48), Color::srgb_u8(0xFB, 0x71, 0x85));
                }
                mb.push_dome(Vec3::new(xz.x, 1.95 * sz, xz.y), Vec3::new(6.8 * s * sz, 0.75 * sz, 6.8 * s * sz), 0.0, 0.0, 0.0, 3, 10, Color::srgb_u8(0xFB, 0x71, 0x85));
            }
        }
        FieldId::Spider => {
            for (idx, &(sx, sy)) in corners.iter().enumerate() {
                let xz = Vec2::new((sx as f32) * SIM_TO_WORLD, (sy as f32) * SIM_TO_WORLD);
                let sz = 0.92 + (hash2d(idx as i32 * 59, 83) as f32) * 0.30;
                mb.push_tapered_cylinder(xz, 0.0, 1.75 * sz, 18.0 * s * sz, 13.0 * s * sz, 7, Color::srgb_u8(0x47, 0x55, 0x69), true);
                mb.push_faceted_gem(Vec3::new(xz.x + 6.0 * s * sz, 2.25 * sz, xz.y - 4.0 * s * sz), 5.6 * s * sz, 1.9 * sz, 6, Color::srgb_u8(0xE0, 0xF2, 0xFE), THEME.world.crystal_vein);
                mb.push_ring_band(Vec3::new(xz.x - 6.0 * s * sz, 1.82 * sz, xz.y + 4.0 * s * sz), 3.0 * s * sz, 7.2 * s * sz, 0.25 * sz, 8, THEME.world.spider_web);
            }
        }
        _ => {}
    }
}

/// Генерирует пространственный индекс коллайдеров (`StaticCollider`) для ВСЕХ 3D-объектов карты
/// (деревья, скалы, кусты, бочки, ящики, фонари, достопримечательности полей, террасы, станции),
/// строго ИСКЛЮЧАЯ цветы на полях.
pub fn build_world_colliders(catalog: &GameCatalog) -> Vec<StaticCollider> {
    let mut out = Vec::with_capacity(1400);
    let wall_inset = catalog.constants.world_half_size - 56.0;
    let s = SIM_TO_WORLD as f64;

    // 1. Все объекты процедурного декора мира (в точном соответствии с macro-чанками и поворотом)
    let min_world_chunk = (-catalog.constants.world_half_size / CHUNK_SIZE).floor() as i32;
    let max_world_chunk = (catalog.constants.world_half_size / CHUNK_SIZE).ceil() as i32 - 1;
    for cy in min_world_chunk..=max_world_chunk {
        for cx in min_world_chunk..=max_world_chunk {
            for spec in sample_chunk_decor_specs(catalog, cx, cy, wall_inset) {
                out.push(StaticCollider {
                    min_x: spec.min_x_sim,
                    max_x: spec.max_x_sim,
                    min_y: spec.min_y_sim,
                    max_y: spec.max_y_sim,
                    top_alt: spec.top_alt.max(1.0),
                    walkable_top: spec.walkable_top,
                });
            }
        }
    }

    // 2. Угловые тумбы-фонари на площади улья (основание 22×22, высота 0.93)
    let plaza = &catalog.constants.hive_plaza;
    let px1 = plaza.cx - plaza.half_w;
    let px2 = plaza.cx + plaza.half_w;
    let py1 = plaza.cy - plaza.half_h;
    let py2 = plaza.cy + plaza.half_h;
    for &(bx, by) in &[
        (px1 + 26.0, py1 + 26.0),
        (px2 - 26.0, py1 + 26.0),
        (px1 + 26.0, py2 - 26.0),
        (px2 - 26.0, py2 - 26.0),
    ] {
        out.push(StaticCollider::from_center(bx, by, 11.0, 11.0, 0.93 / s, true));
    }

    // 3. Станции мира: Блендер (60×36) и Робо-Терминал (62×38)
    let bpos = &catalog.constants.blender_station_pos;
    out.push(StaticCollider::from_center(bpos.x, bpos.y, 30.0, 18.0, 4.1 / s, false));
    let rpos = &catalog.constants.robo_station_pos;
    out.push(StaticCollider::from_center(rpos.x, rpos.y, 31.0, 19.0, 4.2 / s, false));

    // 4. Все 3D-достопримечательности и угловые пропы 17 полей + террасы MountainTop (кроме цветов)
    let d = THEME.scales.decor_scale_mult;
    let lm_scale = 0.70 + 0.30 * d;
    let non_lm_scale = 0.72 + 0.28 * d;
    let crag_scale = 0.75 + 0.25 * d;

    for field in &catalog.world.fields {
        let rx = field.cx - field.half_w;
        let ry = field.cy - field.half_h;
        let r_right = field.cx + field.half_w;
        let r_bot = field.cy + field.half_h;

        if field.id == FieldId::MountainTop {
            let rh = field.half_h * 2.0;
            let terraces = [(0.68_f64, 110.0_f64), (0.38, -115.0), (0.16, 55.0)];
            for &(y_frac, gate_off) in &terraces {
                let ty = ry + rh * y_frac;
                let pass_x = field.cx + gate_off;
                let pass_half = 68.0;
                for &(seg_start, seg_end) in &[
                    (rx - 6.0, pass_x - pass_half),
                    (pass_x + pass_half, r_right + 6.0),
                ] {
                    if seg_end <= seg_start {
                        continue;
                    }
                    let seg_cx = (seg_start + seg_end) * 0.5;
                    let half_w = (seg_end - seg_start) * 0.5;
                    out.push(StaticCollider::from_center(
                        seg_cx,
                        ty + 3.0,
                        half_w,
                        10.0,
                        0.54 / s,
                        true,
                    ));
                }
            }
            // Каирн на северном краю
            out.push(StaticCollider::from_center(field.cx, ry - 12.0, 24.0, 22.0, 3.5 / s, false));
            let push_crag_col = |out: &mut Vec<StaticCollider>, cx_l: f64, cy_l: f64, sz: f64, snowy: bool| {
                let bs = sz * crag_scale;
                let h_fac = if snowy { 1.58 } else { 1.40 };
                out.push(StaticCollider {
                    min_x: cx_l - 0.70 * bs,
                    max_x: cx_l + 0.90 * bs,
                    min_y: cy_l - 0.65 * bs,
                    max_y: cy_l + 0.65 * bs,
                    top_alt: (h_fac * bs).max(1.0),
                    walkable_top: false,
                });
            };
            for i in 0..8 {
                let y_off = ry + 95.0 + (i as f64) * 160.0;
                let snowy = i < 5;
                push_crag_col(&mut out, rx - 34.0, y_off, 22.0 + hash2d(i * 17, 101) * 12.0, snowy);
                push_crag_col(&mut out, r_right + 34.0, y_off, 22.0 + hash2d(i * 23, 202) * 12.0, snowy);
            }
            for i in 0..9 {
                let x_off = rx + 95.0 + (i as f64) * 210.0;
                push_crag_col(&mut out, x_off, ry - 32.0, 24.0 + hash2d(i * 31, 303) * 12.0, true);
            }
        }

        match field.landmark {
            Some(FieldLandmark::Stump) => {
                let r_base = 56.0 * d * 0.65;
                out.push(StaticCollider::from_center(
                    field.cx,
                    ry - 72.0,
                    r_base,
                    r_base,
                    (3.19 * d * 0.55) / s,
                    true,
                ));
            }
            Some(FieldLandmark::Pine) => {
                for (idx, &(px, py)) in [
                    (rx - 64.0, ry - 36.0),
                    (r_right + 64.0, ry - 36.0),
                    (rx - 64.0, r_bot + 36.0),
                    (r_right + 64.0, r_bot + 36.0),
                ]
                .iter()
                .enumerate()
                {
                    let sz = 0.92 + hash2d(idx as i32 * 13, 77) * 0.36;
                    let half = 24.0 * lm_scale * sz;
                    out.push(StaticCollider::from_center(
                        px,
                        py,
                        half,
                        half,
                        (5.95 * d * 0.5 * sz) / s,
                        false,
                    ));
                }
            }
            Some(FieldLandmark::Mountain) => {
                for &(mx, my, sc) in &[
                    (rx - 68.0, ry - 32.0, 1.05_f64),
                    (r_right + 68.0, ry - 32.0, 1.05),
                    (field.cx, ry - 72.0, 1.35),
                ] {
                    let bsc = sc * d * 0.65;
                    let r_main = 36.0 * bsc;
                    let side_cx = mx + 15.0 * lm_scale * sc;
                    let side_cy = my + 10.0 * lm_scale * sc;
                    let r_side = 20.0 * bsc;
                    let gem_min_x = mx - 19.0 * lm_scale * sc - 7.5 * lm_scale * sc;
                    out.push(StaticCollider {
                        min_x: (mx - r_main).min(gem_min_x),
                        max_x: (mx + r_main).max(side_cx + r_side),
                        min_y: my - r_main,
                        max_y: (my + r_main).max(side_cy + r_side),
                        top_alt: ((5.65 * bsc) / s).max(1.0),
                        walkable_top: false,
                    });
                }
            }
            Some(FieldLandmark::Cactus) => {
                for (idx, &(px, py)) in [
                    (rx - 58.0, ry - 26.0),
                    (r_right + 58.0, ry - 26.0),
                    (rx - 58.0, r_bot + 26.0),
                    (r_right + 58.0, r_bot + 26.0),
                ]
                .iter()
                .enumerate()
                {
                    let sz = 0.90 + hash2d(idx as i32 * 19, 31) * 0.32;
                    let hx = 22.5 * lm_scale * sz;
                    let hz = 16.5 * lm_scale * sz;
                    out.push(StaticCollider::from_center(
                        px,
                        py,
                        hx,
                        hz,
                        (5.40 * d * 0.62 * sz) / s,
                        false,
                    ));
                }
            }
            Some(FieldLandmark::Coconut) => {
                for (idx, &(px, py)) in [
                    (rx - 62.0, ry - 26.0),
                    (r_right + 62.0, ry - 26.0),
                    (rx - 62.0, r_bot + 30.0),
                    (r_right + 62.0, r_bot + 30.0),
                ]
                .iter()
                .enumerate()
                {
                    let sz = 0.92 + hash2d(idx as i32 * 29, 43) * 0.30;
                    let r_mound = 21.0 * lm_scale * sz;
                    out.push(StaticCollider::from_center(
                        px,
                        py,
                        r_mound,
                        r_mound,
                        (4.5 * d * 0.65 * sz) / s,
                        false,
                    ));
                }
            }
            Some(FieldLandmark::Pepper) => {
                for (idx, &(px, py)) in [
                    (rx - 58.0, ry - 26.0),
                    (r_right + 58.0, ry - 26.0),
                    (rx - 58.0, r_bot + 26.0),
                    (r_right + 58.0, r_bot + 26.0),
                ]
                .iter()
                .enumerate()
                {
                    let sz = 0.94 + hash2d(idx as i32 * 37, 17) * 0.28;
                    let r_base = 22.0 * lm_scale * sz;
                    out.push(StaticCollider::from_center(
                        px,
                        py,
                        r_base,
                        r_base,
                        (4.5 * sz) / s,
                        false,
                    ));
                }
            }
            _ => {
                let corners = [
                    (rx - 54.0, ry - 24.0),
                    (r_right + 54.0, ry - 24.0),
                    (rx - 54.0, r_bot + 26.0),
                    (r_right + 54.0, r_bot + 26.0),
                ];
                match field.id {
                    FieldId::Dandelion | FieldId::Sunflower => {
                        for (idx, &(px, py)) in corners.iter().enumerate() {
                            let sz = 0.90 + hash2d(idx as i32 * 11, 5) * 0.30;
                            let r = 12.0 * non_lm_scale * sz;
                            out.push(StaticCollider::from_center(px, py, r, r, (3.3 * sz) / s, false));
                        }
                    }
                    FieldId::Mushroom => {
                        for (idx, &(px, py)) in corners.iter().enumerate() {
                            let sz = 0.92 + hash2d(idx as i32 * 23, 9) * 0.30;
                            let r = 20.5 * non_lm_scale * sz;
                            out.push(StaticCollider::from_center(px, py, r, r, (3.0 * sz) / s, true));
                        }
                    }
                    FieldId::BlueFlower | FieldId::Clover => {
                        for (idx, &(px, py)) in corners.iter().enumerate() {
                            let sz = 0.90 + hash2d(idx as i32 * 17, 41) * 0.30;
                            out.push(StaticCollider::from_center(
                                px,
                                py,
                                16.0 * non_lm_scale * sz,
                                15.0 * non_lm_scale * sz,
                                (2.8 * sz) / s,
                                false,
                            ));
                        }
                    }
                    FieldId::Strawberry => {
                        for (idx, &(px, py)) in corners.iter().enumerate() {
                            let sz = 0.92 + hash2d(idx as i32 * 7, 19) * 0.28;
                            let r = 18.0 * non_lm_scale * sz;
                            out.push(StaticCollider::from_center(px, py, r, r, (3.1 * sz) / s, true));
                        }
                    }
                    FieldId::Bamboo => {
                        for (idx, &(px, py)) in corners.iter().enumerate() {
                            let sz = 0.92 + hash2d(idx as i32 * 31, 3) * 0.30;
                            let r = 18.5 * non_lm_scale * sz;
                            out.push(StaticCollider::from_center(px, py, r, r, (4.5 * sz) / s, false));
                        }
                    }
                    FieldId::Pineapple => {
                        for (idx, &(px, py)) in corners.iter().enumerate() {
                            let sz = 0.92 + hash2d(idx as i32 * 41, 13) * 0.30;
                            let r = 13.5 * non_lm_scale * sz;
                            out.push(StaticCollider::from_center(px, py, r, r, (3.4 * sz) / s, false));
                        }
                    }
                    FieldId::Pumpkin => {
                        for (idx, &(px, py)) in corners.iter().enumerate() {
                            let sz = 0.92 + hash2d(idx as i32 * 47, 29) * 0.30;
                            let r = 16.0 * non_lm_scale * sz;
                            out.push(StaticCollider::from_center(px, py, r, r, (3.25 * sz) / s, true));
                        }
                    }
                    FieldId::Rose => {
                        for (idx, &(px, py)) in corners.iter().enumerate() {
                            let sz = 0.92 + hash2d(idx as i32 * 53, 61) * 0.30;
                            let r = 17.5 * non_lm_scale * sz;
                            out.push(StaticCollider::from_center(px, py, r, r, (2.7 * sz) / s, false));
                        }
                    }
                    FieldId::Spider => {
                        for (idx, &(px, py)) in corners.iter().enumerate() {
                            let sz = 0.92 + hash2d(idx as i32 * 59, 83) * 0.30;
                            let r = 18.0 * non_lm_scale * sz;
                            out.push(StaticCollider::from_center(px, py, r, r, (3.2 * sz) / s, true));
                        }
                    }
                    _ => {}
                }
            }
        }
    }

    out
}

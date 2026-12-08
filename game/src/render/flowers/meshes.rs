//! Построение 3D-мешей и процедурных 64x64 top-down текстур цветов.

use bevy::prelude::*;
use roymed_core::types::{FlowerSpecialType, FlowerStyle, PollenColor};

use crate::render::mesh_builder::ColorMeshBuilder;
use crate::render::types::{FlowerPhase, SIM_TO_WORLD};
use crate::theme::{FlowerPalette, THEME};

pub(super) const BLOCK_SIDE_ACTIVE: Color = Color::srgb_u8(0x16, 0x48, 0x18);
pub(super) const BLOCK_SIDE_WILTED: Color = Color::srgb_u8(0x14, 0x3A, 0x16);
pub(super) const BLOCK_SIDE_EMPTY: Color = Color::srgb_u8(0x11, 0x30, 0x13);
pub(super) const BLOCK_SIDE_GOLDEN: Color = Color::srgb_u8(0xA6, 0x7A, 0x12);
pub(super) const BLOCK_PLINTH_ACTIVE: Color = Color::srgb_u8(0x12, 0x3A, 0x14);

#[inline]
pub fn flower_style_key(style: FlowerStyle) -> &'static str {
    match style {
        FlowerStyle::Dandelion => "dandelion",
        FlowerStyle::Sunflower => "sunflower",
        FlowerStyle::Mushroom => "mushroom",
        FlowerStyle::BlueFlower => "blue_flower",
        FlowerStyle::Clover => "clover",
        FlowerStyle::Spider => "spider",
        FlowerStyle::Strawberry => "strawberry",
        FlowerStyle::Bamboo => "bamboo",
        FlowerStyle::Pineapple => "pineapple",
        FlowerStyle::Stump => "stump",
        FlowerStyle::Pumpkin => "pumpkin",
        FlowerStyle::PineTree => "pine_tree",
        FlowerStyle::Cactus => "cactus",
        FlowerStyle::Rose => "rose",
        FlowerStyle::Coconut => "coconut",
        FlowerStyle::MountainTop => "mountain_top",
        FlowerStyle::Pepper => "pepper",
    }
}

#[inline]
pub fn pollen_color_key(color: PollenColor) -> &'static str {
    match color {
        PollenColor::White => "white",
        PollenColor::Blue => "blue",
        PollenColor::Red => "red",
    }
}

#[inline]
pub fn flower_special_key(special: FlowerSpecialType) -> &'static str {
    match special {
        FlowerSpecialType::Normal => "normal",
        FlowerSpecialType::Rich => "rich",
        FlowerSpecialType::Golden => "golden",
    }
}

#[inline]
pub fn flower_phase_key(phase: FlowerPhase) -> &'static str {
    match phase {
        FlowerPhase::Full => "full",
        FlowerPhase::Mid => "mid",
        FlowerPhase::Low => "low",
        FlowerPhase::Empty => "empty",
        FlowerPhase::Sprout => "sprout",
        FlowerPhase::Bud => "bud",
        FlowerPhase::BloomPop => "bloomPop",
    }
}

#[inline]
pub fn is_flower_active_phase(phase: FlowerPhase) -> bool {
    matches!(
        phase,
        FlowerPhase::Full | FlowerPhase::Mid | FlowerPhase::Low | FlowerPhase::BloomPop
    )
}

#[inline]
fn color_to_rgba8(c: Color) -> [u8; 4] {
    let s = Srgba::from(c);
    [
        (s.red.clamp(0.0, 1.0) * 255.0).round() as u8,
        (s.green.clamp(0.0, 1.0) * 255.0).round() as u8,
        (s.blue.clamp(0.0, 1.0) * 255.0).round() as u8,
        (s.alpha.clamp(0.0, 1.0) * 255.0).round() as u8,
    ]
}

fn blend_color(a: Color, b: Color, t: f32) -> Color {
    let sa = Srgba::from(a);
    let sb = Srgba::from(b);
    let u = t.clamp(0.0, 1.0);
    Color::srgba(
        sa.red + (sb.red - sa.red) * u,
        sa.green + (sb.green - sa.green) * u,
        sa.blue + (sb.blue - sa.blue) * u,
        sa.alpha + (sb.alpha - sa.alpha) * u,
    )
}

fn blend_flower_palette(a: FlowerPalette, b: FlowerPalette, t: f32) -> FlowerPalette {
    FlowerPalette {
        petal: blend_color(a.petal, b.petal, t),
        highlight: blend_color(a.highlight, b.highlight, t),
        shade: blend_color(a.shade, b.shade, t),
        core: blend_color(a.core, b.core, t),
        core_shine: blend_color(a.core_shine, b.core_shine, t),
    }
}

fn pick_flower_palette(pollen_color: PollenColor, special_type: FlowerSpecialType) -> FlowerPalette {
    if special_type == FlowerSpecialType::Golden {
        THEME.flowers.palettes.golden
    } else {
        THEME.flowers.palettes.by_pollen_color(pollen_color)
    }
}

fn core_color_for(
    style: FlowerStyle,
    pal: FlowerPalette,
    special_type: FlowerSpecialType,
    is_wilted: bool,
) -> Color {
    if is_wilted {
        return pal.core;
    }
    match special_type {
        FlowerSpecialType::Rich => THEME.flowers.special_cores.rich,
        _ => match style {
            FlowerStyle::Sunflower => THEME.flowers.special_cores.sunflower,
            FlowerStyle::Pumpkin => THEME.flowers.special_cores.pumpkin,
            FlowerStyle::Pineapple => THEME.flowers.special_cores.pineapple,
            FlowerStyle::Cactus => THEME.flowers.special_cores.cactus,
            FlowerStyle::Coconut => THEME.flowers.special_cores.coconut,
            FlowerStyle::Pepper => THEME.flowers.special_cores.pepper,
            _ => pal.core,
        },
    }
}

#[inline]
fn blend_px_aa(buf: &mut [u8], x: i32, y: i32, col: [u8; 4], cov: f32) {
    let a = (cov.clamp(0.0, 1.0) * (col[3] as f32 / 255.0)).clamp(0.0, 1.0);
    if a <= 0.002 || !(0..123).contains(&x) || !(0..123).contains(&y) {
        return;
    }
    let idx = ((y as usize) * 128 + (x as usize)) * 4;
    let inv = 1.0 - a;
    buf[idx] = ((buf[idx] as f32) * inv + (col[0] as f32) * a).round().clamp(0.0, 255.0) as u8;
    buf[idx + 1] = ((buf[idx + 1] as f32) * inv + (col[1] as f32) * a)
        .round()
        .clamp(0.0, 255.0) as u8;
    buf[idx + 2] = ((buf[idx + 2] as f32) * inv + (col[2] as f32) * a)
        .round()
        .clamp(0.0, 255.0) as u8;
    buf[idx + 3] = 255;
}

fn fill_circle_aa(buf: &mut [u8], cx: f32, cy: f32, r: f32, col: [u8; 4]) {
    let x0 = (cx - r - 1.5).floor() as i32;
    let x1 = (cx + r + 1.5).ceil() as i32;
    let y0 = (cy - r - 1.5).floor() as i32;
    let y1 = (cy + r + 1.5).ceil() as i32;
    for y in y0..=y1 {
        for x in x0..=x1 {
            let dx = (x as f32) + 0.5 - cx;
            let dy = (y as f32) + 0.5 - cy;
            let d = (dx * dx + dy * dy).sqrt();
            let cov = (r - d + 0.5).clamp(0.0, 1.0);
            if cov > 0.0 {
                blend_px_aa(buf, x, y, col, cov);
            }
        }
    }
}

fn fill_ellipse_aa(
    buf: &mut [u8],
    cx: f32,
    cy: f32,
    rx: f32,
    ry: f32,
    angle: f32,
    col: [u8; 4],
) {
    let (sa, ca) = angle.sin_cos();
    let bound = rx.max(ry) + 2.0;
    let x0 = (cx - bound).floor() as i32;
    let x1 = (cx + bound).ceil() as i32;
    let y0 = (cy - bound).floor() as i32;
    let y1 = (cy + bound).ceil() as i32;
    let inv_rx = 1.0 / rx.max(0.25);
    let inv_ry = 1.0 / ry.max(0.25);
    let min_r = rx.min(ry);
    for y in y0..=y1 {
        for x in x0..=x1 {
            let dx = (x as f32) + 0.5 - cx;
            let dy = (y as f32) + 0.5 - cy;
            let lx = dx * ca + dy * sa;
            let ly = -dx * sa + dy * ca;
            let k = ((lx * inv_rx).powi(2) + (ly * inv_ry).powi(2)).sqrt();
            let dist = (1.0 - k) * min_r;
            let cov = (dist + 0.5).clamp(0.0, 1.0);
            if cov > 0.0 {
                blend_px_aa(buf, x, y, col, cov);
            }
        }
    }
}

fn fill_capsule_aa(
    buf: &mut [u8],
    ax: f32,
    ay: f32,
    bx: f32,
    by: f32,
    r: f32,
    col: [u8; 4],
) {
    let x0 = (ax.min(bx) - r - 1.5).floor() as i32;
    let x1 = (ax.max(bx) + r + 1.5).ceil() as i32;
    let y0 = (ay.min(by) - r - 1.5).floor() as i32;
    let y1 = (ay.max(by) + r + 1.5).ceil() as i32;
    let vx = bx - ax;
    let vy = by - ay;
    let len2 = (vx * vx + vy * vy).max(1e-5);
    for y in y0..=y1 {
        for x in x0..=x1 {
            let px = (x as f32) + 0.5 - ax;
            let py = (y as f32) + 0.5 - ay;
            let t = ((px * vx + py * vy) / len2).clamp(0.0, 1.0);
            let dx = px - vx * t;
            let dy = py - vy * t;
            let d = (dx * dx + dy * dy).sqrt();
            let cov = (r - d + 0.5).clamp(0.0, 1.0);
            if cov > 0.0 {
                blend_px_aa(buf, x, y, col, cov);
            }
        }
    }
}

#[inline]
fn rgba_with_alpha(c: [u8; 4], alpha: u8) -> [u8; 4] {
    [c[0], c[1], c[2], alpha]
}

#[allow(clippy::too_many_arguments)]
fn draw_top_blossom(
    buf: &mut [u8],
    cx: f32,
    cy: f32,
    radius: f32,
    style: FlowerStyle,
    petal_rgba: [u8; 4],
    shade_rgba: [u8; 4],
    hi_rgba: [u8; 4],
    core_rgba: [u8; 4],
) {
    let leaf_dark = [0x15, 0x80, 0x3D, 255];
    let leaf_mid = [0x22, 0xC5, 0x5E, 255];
    let leaf_hi = [0x86, 0xEF, 0xAC, 255];
    let base_angle = -std::f32::consts::FRAC_PI_2;

    // Мягкая тень под венчиком цветка
    fill_circle_aa(buf, cx + 1.2, cy + 1.8, radius * 0.96, [0x14, 0x4A, 0x1A, 78]);

    match style {
        FlowerStyle::Mushroom => {
            // Пятнистая шляпка мухомора / гриба с объёмным ободком и мягким бликом
            fill_circle_aa(buf, cx, cy, radius * 1.02, shade_rgba);
            fill_circle_aa(buf, cx, cy, radius * 0.90, petal_rgba);
            fill_ellipse_aa(
                buf,
                cx - radius * 0.16,
                cy - radius * 0.18,
                radius * 0.54,
                radius * 0.42,
                -0.4,
                rgba_with_alpha(hi_rgba, 120),
            );
            for &(ox, oy, sr) in &[
                (-0.36, -0.28, 0.20),
                (0.35, -0.22, 0.17),
                (-0.14, 0.36, 0.19),
                (0.30, 0.28, 0.15),
                (0.02, -0.44, 0.12),
            ] {
                fill_circle_aa(buf, cx + ox * radius, cy + oy * radius, radius * sr, core_rgba);
            }
            return;
        }
        FlowerStyle::Dandelion => {
            // Пушистый одуванчик: 14 лучевых лепестков + плотная солнечная серединка
            for i in 0..14usize {
                let a = base_angle + (i as f32) * std::f32::consts::TAU / 14.0;
                fill_ellipse_aa(
                    buf,
                    cx + a.cos() * radius * 0.56,
                    cy + a.sin() * radius * 0.56,
                    radius * 0.46,
                    radius * 0.17,
                    a,
                    shade_rgba,
                );
                fill_ellipse_aa(
                    buf,
                    cx + a.cos() * radius * 0.54,
                    cy + a.sin() * radius * 0.54,
                    radius * 0.41,
                    radius * 0.13,
                    a,
                    if i % 2 == 0 { petal_rgba } else { hi_rgba },
                );
            }
            fill_circle_aa(buf, cx, cy, radius * 0.34, shade_rgba);
            fill_circle_aa(buf, cx, cy, radius * 0.27, core_rgba);
            fill_circle_aa(buf, cx - radius * 0.08, cy - radius * 0.08, radius * 0.10, hi_rgba);
            return;
        }
        FlowerStyle::Sunflower => {
            // Подсолнух: двойная корона острых лепестков + большая семенная корзинка
            for i in 0..12usize {
                let a = base_angle + (i as f32) * std::f32::consts::TAU / 12.0;
                fill_ellipse_aa(
                    buf,
                    cx + a.cos() * radius * 0.62,
                    cy + a.sin() * radius * 0.62,
                    radius * 0.40,
                    radius * 0.17,
                    a,
                    shade_rgba,
                );
                fill_ellipse_aa(
                    buf,
                    cx + a.cos() * radius * 0.60,
                    cy + a.sin() * radius * 0.60,
                    radius * 0.36,
                    radius * 0.13,
                    a,
                    petal_rgba,
                );
                fill_ellipse_aa(
                    buf,
                    cx + a.cos() * radius * 0.52,
                    cy + a.sin() * radius * 0.52,
                    radius * 0.20,
                    radius * 0.07,
                    a,
                    hi_rgba,
                );
            }
            let cr = radius * 0.43;
            fill_circle_aa(buf, cx, cy, cr + 1.2, shade_rgba);
            fill_circle_aa(buf, cx, cy, cr, core_rgba);
            for i in 0..6usize {
                let a = (i as f32) * std::f32::consts::TAU / 6.0;
                fill_circle_aa(
                    buf,
                    cx + a.cos() * cr * 0.52,
                    cy + a.sin() * cr * 0.52,
                    (cr * 0.14).max(1.2),
                    rgba_with_alpha(hi_rgba, 150),
                );
            }
            return;
        }
        FlowerStyle::Clover => {
            // Четырёхлистный клевер с парными сердцевидными долями и центральной жилкой
            for i in 0..4usize {
                let a = base_angle + 0.39 + (i as f32) * std::f32::consts::FRAC_PI_2;
                let pa = a + 0.30;
                let pb = a - 0.30;
                for sub_a in [pa, pb] {
                    fill_circle_aa(
                        buf,
                        cx + sub_a.cos() * radius * 0.54,
                        cy + sub_a.sin() * radius * 0.54,
                        radius * 0.33,
                        shade_rgba,
                    );
                }
                for sub_a in [pa, pb] {
                    fill_circle_aa(
                        buf,
                        cx + sub_a.cos() * radius * 0.53,
                        cy + sub_a.sin() * radius * 0.53,
                        radius * 0.28,
                        petal_rgba,
                    );
                    fill_circle_aa(
                        buf,
                        cx + sub_a.cos() * radius * 0.48,
                        cy + sub_a.sin() * radius * 0.48,
                        radius * 0.14,
                        hi_rgba,
                    );
                }
                fill_capsule_aa(
                    buf,
                    cx,
                    cy,
                    cx + a.cos() * radius * 0.46,
                    cy + a.sin() * radius * 0.46,
                    (radius * 0.06).max(1.0),
                    rgba_with_alpha(hi_rgba, 190),
                );
            }
            fill_circle_aa(buf, cx, cy, radius * 0.24, shade_rgba);
            fill_circle_aa(buf, cx, cy, radius * 0.19, core_rgba);
            return;
        }
        FlowerStyle::BlueFlower => {
            // 5 колокольчатых сердцевидных лепестков с нектарными прожилками
            for i in 0..5usize {
                let a = base_angle + (i as f32) * std::f32::consts::TAU / 5.0;
                fill_ellipse_aa(
                    buf,
                    cx + a.cos() * radius * 0.54,
                    cy + a.sin() * radius * 0.54,
                    radius * 0.44,
                    radius * 0.31,
                    a,
                    shade_rgba,
                );
                fill_ellipse_aa(
                    buf,
                    cx + a.cos() * radius * 0.53,
                    cy + a.sin() * radius * 0.53,
                    radius * 0.39,
                    radius * 0.26,
                    a,
                    petal_rgba,
                );
                fill_capsule_aa(
                    buf,
                    cx,
                    cy,
                    cx + a.cos() * radius * 0.62,
                    cy + a.sin() * radius * 0.62,
                    (radius * 0.07).max(1.0),
                    hi_rgba,
                );
            }
            fill_circle_aa(buf, cx, cy, radius * 0.27, shade_rgba);
            fill_circle_aa(buf, cx, cy, radius * 0.22, core_rgba);
            fill_circle_aa(buf, cx - radius * 0.07, cy - radius * 0.07, radius * 0.09, hi_rgba);
            return;
        }
        FlowerStyle::Spider => {
            // Паучья лилия: 6 узких изящных лепестков + лучистая паутинка тычинок
            for i in 0..6usize {
                let a = base_angle + (i as f32) * std::f32::consts::TAU / 6.0;
                fill_ellipse_aa(
                    buf,
                    cx + a.cos() * radius * 0.58,
                    cy + a.sin() * radius * 0.58,
                    radius * 0.44,
                    radius * 0.18,
                    a,
                    shade_rgba,
                );
                fill_ellipse_aa(
                    buf,
                    cx + a.cos() * radius * 0.57,
                    cy + a.sin() * radius * 0.57,
                    radius * 0.39,
                    radius * 0.14,
                    a,
                    petal_rgba,
                );
                let tip_x = cx + a.cos() * radius * 0.90;
                let tip_y = cy + a.sin() * radius * 0.90;
                fill_capsule_aa(
                    buf,
                    cx,
                    cy,
                    tip_x,
                    tip_y,
                    (radius * 0.045).max(0.8),
                    rgba_with_alpha(hi_rgba, 210),
                );
                fill_circle_aa(buf, tip_x, tip_y, (radius * 0.08).max(1.2), hi_rgba);
            }
            fill_circle_aa(buf, cx, cy, radius * 0.25, shade_rgba);
            fill_circle_aa(buf, cx, cy, radius * 0.19, core_rgba);
            return;
        }
        FlowerStyle::Strawberry => {
            // Клубничный цветок с зелёными чашелистиками между лепестками
            for i in 0..5usize {
                let sa = base_angle + ((i as f32) + 0.5) * std::f32::consts::TAU / 5.0;
                fill_ellipse_aa(
                    buf,
                    cx + sa.cos() * radius * 0.56,
                    cy + sa.sin() * radius * 0.56,
                    radius * 0.28,
                    radius * 0.13,
                    sa,
                    leaf_dark,
                );
            }
            for i in 0..5usize {
                let a = base_angle + (i as f32) * std::f32::consts::TAU / 5.0;
                fill_circle_aa(
                    buf,
                    cx + a.cos() * radius * 0.50,
                    cy + a.sin() * radius * 0.50,
                    radius * 0.36,
                    shade_rgba,
                );
                fill_circle_aa(
                    buf,
                    cx + a.cos() * radius * 0.49,
                    cy + a.sin() * radius * 0.49,
                    radius * 0.32,
                    petal_rgba,
                );
                fill_circle_aa(
                    buf,
                    cx + a.cos() * radius * 0.42,
                    cy + a.sin() * radius * 0.42,
                    radius * 0.14,
                    hi_rgba,
                );
            }
            fill_circle_aa(buf, cx, cy, radius * 0.33, shade_rgba);
            fill_circle_aa(buf, cx, cy, radius * 0.27, core_rgba);
            for i in 0..5usize {
                let a = base_angle + (i as f32) * std::f32::consts::TAU / 5.0;
                fill_circle_aa(
                    buf,
                    cx + a.cos() * radius * 0.16,
                    cy + a.sin() * radius * 0.16,
                    (radius * 0.055).max(0.9),
                    [0xFE, 0xF0, 0x8A, 255],
                );
            }
            return;
        }
        FlowerStyle::Bamboo => {
            // Бамбуковая веерообразная розетка из 4 узких заострённых листьев
            for i in 0..4usize {
                let a = base_angle + 0.35 + (i as f32) * std::f32::consts::FRAC_PI_2;
                fill_ellipse_aa(
                    buf,
                    cx + a.cos() * radius * 0.54,
                    cy + a.sin() * radius * 0.54,
                    radius * 0.48,
                    radius * 0.20,
                    a,
                    shade_rgba,
                );
                fill_ellipse_aa(
                    buf,
                    cx + a.cos() * radius * 0.53,
                    cy + a.sin() * radius * 0.53,
                    radius * 0.43,
                    radius * 0.15,
                    a,
                    petal_rgba,
                );
                fill_capsule_aa(
                    buf,
                    cx,
                    cy,
                    cx + a.cos() * radius * 0.78,
                    cy + a.sin() * radius * 0.78,
                    (radius * 0.04).max(0.9),
                    hi_rgba,
                );
            }
            fill_circle_aa(buf, cx, cy, radius * 0.26, shade_rgba);
            fill_circle_aa(buf, cx, cy, radius * 0.20, leaf_mid);
            fill_circle_aa(buf, cx, cy, radius * 0.12, core_rgba);
            return;
        }
        FlowerStyle::Pineapple => {
            // Геометрическая ананасовая розетка + ромбовидный золотистый центр
            for i in 0..8usize {
                let a = base_angle + (i as f32) * std::f32::consts::TAU / 8.0;
                let outer = if i % 2 == 0 { petal_rgba } else { leaf_mid };
                fill_ellipse_aa(
                    buf,
                    cx + a.cos() * radius * 0.56,
                    cy + a.sin() * radius * 0.56,
                    radius * 0.40,
                    radius * 0.19,
                    a,
                    shade_rgba,
                );
                fill_ellipse_aa(
                    buf,
                    cx + a.cos() * radius * 0.54,
                    cy + a.sin() * radius * 0.54,
                    radius * 0.35,
                    radius * 0.15,
                    a,
                    outer,
                );
            }
            fill_circle_aa(buf, cx, cy, radius * 0.38, shade_rgba);
            fill_circle_aa(buf, cx, cy, radius * 0.32, core_rgba);
            fill_circle_aa(buf, cx - radius * 0.10, cy - radius * 0.10, radius * 0.12, hi_rgba);
            return;
        }
        FlowerStyle::Stump => {
            // Пнёвый цветок со светлым древесным кольцом и пучками лесных лепестков
            for i in 0..6usize {
                let a = base_angle + (i as f32) * std::f32::consts::TAU / 6.0;
                fill_circle_aa(
                    buf,
                    cx + a.cos() * radius * 0.55,
                    cy + a.sin() * radius * 0.55,
                    radius * 0.34,
                    shade_rgba,
                );
                fill_circle_aa(
                    buf,
                    cx + a.cos() * radius * 0.54,
                    cy + a.sin() * radius * 0.54,
                    radius * 0.29,
                    petal_rgba,
                );
            }
            fill_circle_aa(buf, cx, cy, radius * 0.42, [0x78, 0x35, 0x0F, 255]);
            fill_circle_aa(buf, cx, cy, radius * 0.33, core_rgba);
            fill_circle_aa(buf, cx, cy, radius * 0.17, hi_rgba);
            return;
        }
        FlowerStyle::Pumpkin => {
            // Тыквенный цветок: 6 пухлых ребристых долек + изумрудный усик
            for i in 0..6usize {
                let a = base_angle + (i as f32) * std::f32::consts::TAU / 6.0;
                fill_ellipse_aa(
                    buf,
                    cx + a.cos() * radius * 0.50,
                    cy + a.sin() * radius * 0.50,
                    radius * 0.44,
                    radius * 0.34,
                    a,
                    shade_rgba,
                );
                fill_ellipse_aa(
                    buf,
                    cx + a.cos() * radius * 0.49,
                    cy + a.sin() * radius * 0.49,
                    radius * 0.39,
                    radius * 0.29,
                    a,
                    petal_rgba,
                );
                fill_ellipse_aa(
                    buf,
                    cx + a.cos() * radius * 0.45,
                    cy + a.sin() * radius * 0.45,
                    radius * 0.20,
                    radius * 0.14,
                    a,
                    hi_rgba,
                );
            }
            fill_circle_aa(buf, cx, cy, radius * 0.26, leaf_dark);
            fill_circle_aa(buf, cx, cy, radius * 0.20, core_rgba);
            return;
        }
        FlowerStyle::PineTree => {
            // Двухъярусная хвойная розетка с морозным блеском
            for i in 0..6usize {
                let a = base_angle + (i as f32) * std::f32::consts::TAU / 6.0;
                fill_ellipse_aa(
                    buf,
                    cx + a.cos() * radius * 0.58,
                    cy + a.sin() * radius * 0.58,
                    radius * 0.42,
                    radius * 0.22,
                    a,
                    leaf_dark,
                );
                fill_ellipse_aa(
                    buf,
                    cx + a.cos() * radius * 0.56,
                    cy + a.sin() * radius * 0.56,
                    radius * 0.36,
                    radius * 0.17,
                    a,
                    petal_rgba,
                );
            }
            for i in 0..6usize {
                let a = base_angle + 0.52 + (i as f32) * std::f32::consts::TAU / 6.0;
                fill_ellipse_aa(
                    buf,
                    cx + a.cos() * radius * 0.36,
                    cy + a.sin() * radius * 0.36,
                    radius * 0.28,
                    radius * 0.14,
                    a,
                    hi_rgba,
                );
            }
            fill_circle_aa(buf, cx, cy, radius * 0.23, shade_rgba);
            fill_circle_aa(buf, cx, cy, radius * 0.18, core_rgba);
            return;
        }
        FlowerStyle::Cactus => {
            // Ребристый суккулент + цветущий бутон кактуса
            for i in 0..8usize {
                let a = base_angle + (i as f32) * std::f32::consts::TAU / 8.0;
                fill_ellipse_aa(
                    buf,
                    cx + a.cos() * radius * 0.52,
                    cy + a.sin() * radius * 0.52,
                    radius * 0.40,
                    radius * 0.24,
                    a,
                    leaf_dark,
                );
                fill_ellipse_aa(
                    buf,
                    cx + a.cos() * radius * 0.48,
                    cy + a.sin() * radius * 0.48,
                    radius * 0.32,
                    radius * 0.18,
                    a,
                    leaf_mid,
                );
                fill_circle_aa(
                    buf,
                    cx + a.cos() * radius * 0.78,
                    cy + a.sin() * radius * 0.78,
                    (radius * 0.07).max(1.0),
                    [0xFE, 0xF9, 0xC3, 255],
                );
            }
            for i in 0..5usize {
                let a = base_angle + (i as f32) * std::f32::consts::TAU / 5.0;
                fill_circle_aa(
                    buf,
                    cx + a.cos() * radius * 0.28,
                    cy + a.sin() * radius * 0.28,
                    radius * 0.20,
                    petal_rgba,
                );
            }
            fill_circle_aa(buf, cx, cy, radius * 0.22, core_rgba);
            fill_circle_aa(buf, cx - radius * 0.06, cy - radius * 0.06, radius * 0.08, hi_rgba);
            return;
        }
        FlowerStyle::Rose => {
            // Многослойная роза со спиральными чашечками лепестков
            for i in 0..3usize {
                let sa = base_angle + (i as f32) * std::f32::consts::TAU / 3.0;
                fill_ellipse_aa(
                    buf,
                    cx + sa.cos() * radius * 0.72,
                    cy + sa.sin() * radius * 0.72,
                    radius * 0.26,
                    radius * 0.14,
                    sa,
                    leaf_dark,
                );
            }
            for i in 0..5usize {
                let a = base_angle + (i as f32) * std::f32::consts::TAU / 5.0;
                fill_circle_aa(
                    buf,
                    cx + a.cos() * radius * 0.48,
                    cy + a.sin() * radius * 0.48,
                    radius * 0.42,
                    shade_rgba,
                );
                fill_circle_aa(
                    buf,
                    cx + a.cos() * radius * 0.46,
                    cy + a.sin() * radius * 0.46,
                    radius * 0.37,
                    petal_rgba,
                );
            }
            for i in 0..4usize {
                let a = base_angle + 0.40 + (i as f32) * std::f32::consts::FRAC_PI_2;
                fill_circle_aa(
                    buf,
                    cx + a.cos() * radius * 0.22,
                    cy + a.sin() * radius * 0.22,
                    radius * 0.26,
                    shade_rgba,
                );
                fill_circle_aa(
                    buf,
                    cx + a.cos() * radius * 0.21,
                    cy + a.sin() * radius * 0.21,
                    radius * 0.21,
                    hi_rgba,
                );
            }
            fill_circle_aa(buf, cx, cy, radius * 0.19, shade_rgba);
            fill_circle_aa(buf, cx, cy, radius * 0.14, core_rgba);
            return;
        }
        FlowerStyle::Coconut => {
            // Пять пальмовых перьев и глянцевый тропический центр
            for i in 0..5usize {
                let a = base_angle + (i as f32) * std::f32::consts::TAU / 5.0;
                fill_ellipse_aa(
                    buf,
                    cx + a.cos() * radius * 0.54,
                    cy + a.sin() * radius * 0.54,
                    radius * 0.48,
                    radius * 0.23,
                    a + 0.18,
                    shade_rgba,
                );
                fill_ellipse_aa(
                    buf,
                    cx + a.cos() * radius * 0.52,
                    cy + a.sin() * radius * 0.52,
                    radius * 0.43,
                    radius * 0.18,
                    a + 0.18,
                    petal_rgba,
                );
                fill_capsule_aa(
                    buf,
                    cx,
                    cy,
                    cx + a.cos() * radius * 0.78,
                    cy + a.sin() * radius * 0.78,
                    (radius * 0.04).max(0.9),
                    hi_rgba,
                );
            }
            fill_circle_aa(buf, cx, cy, radius * 0.30, [0x45, 0x1A, 0x03, 255]);
            fill_circle_aa(buf, cx, cy, radius * 0.24, core_rgba);
            fill_circle_aa(buf, cx - radius * 0.08, cy - radius * 0.08, radius * 0.09, leaf_hi);
            return;
        }
        FlowerStyle::MountainTop => {
            // Горный альпийский цветок с 6 кристальными заострёнными лепестками
            for i in 0..6usize {
                let a = base_angle + (i as f32) * std::f32::consts::TAU / 6.0;
                fill_ellipse_aa(
                    buf,
                    cx + a.cos() * radius * 0.54,
                    cy + a.sin() * radius * 0.54,
                    radius * 0.46,
                    radius * 0.22,
                    a,
                    shade_rgba,
                );
                fill_ellipse_aa(
                    buf,
                    cx + a.cos() * radius * 0.52,
                    cy + a.sin() * radius * 0.52,
                    radius * 0.41,
                    radius * 0.18,
                    a,
                    petal_rgba,
                );
                fill_ellipse_aa(
                    buf,
                    cx + a.cos() * radius * 0.46,
                    cy + a.sin() * radius * 0.46,
                    radius * 0.26,
                    radius * 0.08,
                    a,
                    hi_rgba,
                );
            }
            fill_circle_aa(buf, cx, cy, radius * 0.28, shade_rgba);
            fill_circle_aa(buf, cx, cy, radius * 0.22, core_rgba);
            return;
        }
        FlowerStyle::Pepper => {
            // Огненная вертушка из 4 стручковых лепестков с золотым венчиком
            for i in 0..4usize {
                let a = base_angle + (i as f32) * std::f32::consts::FRAC_PI_2;
                fill_ellipse_aa(
                    buf,
                    cx + a.cos() * radius * 0.52,
                    cy + a.sin() * radius * 0.52,
                    radius * 0.46,
                    radius * 0.24,
                    a + 0.28,
                    shade_rgba,
                );
                fill_ellipse_aa(
                    buf,
                    cx + a.cos() * radius * 0.50,
                    cy + a.sin() * radius * 0.50,
                    radius * 0.41,
                    radius * 0.19,
                    a + 0.28,
                    petal_rgba,
                );
                fill_circle_aa(
                    buf,
                    cx + (a + 0.28).cos() * radius * 0.72,
                    cy + (a + 0.28).sin() * radius * 0.72,
                    (radius * 0.11).max(1.2),
                    hi_rgba,
                );
            }
            fill_circle_aa(buf, cx, cy, radius * 0.27, leaf_dark);
            fill_circle_aa(buf, cx, cy, radius * 0.21, core_rgba);
            return;
        }
    }
}

/// Генерирует 128x128 RGBA процедурную текстуру верхней грани травяного кубика без тёмной внешней окантовки,
/// чтобы соседние кубики стыковались в единый ровный зелёный ковёр поля.
pub fn generate_flower_top_texture_bytes(
    style: FlowerStyle,
    pollen_color: PollenColor,
    tier: u8,
    special_type: FlowerSpecialType,
    phase: FlowerPhase,
) -> Vec<u8> {
    let effective_style = if special_type == FlowerSpecialType::Golden {
        FlowerStyle::Dandelion
    } else {
        style
    };
    let tier = tier.min(2);
    let base_pal = pick_flower_palette(pollen_color, special_type);
    let (pal, is_wilted) = match phase {
        FlowerPhase::Low => (
            blend_flower_palette(base_pal, THEME.flowers.wilted_palette, 0.42),
            true,
        ),
        FlowerPhase::Mid => (
            blend_flower_palette(base_pal, THEME.flowers.wilted_palette, 0.14),
            false,
        ),
        _ => (base_pal, false),
    };

    let base_u8 = color_to_rgba8(THEME.world.grass_uniform_base);
    let alt_u8 = color_to_rgba8(THEME.world.grass_uniform_alt);
    let (grass_main, grass_alt) = match (special_type, phase) {
        (FlowerSpecialType::Golden, ph) if is_flower_active_phase(ph) => (
            [0x5A, 0xB8, 0x32, 255],
            [0x6A, 0xC6, 0x3C, 255],
        ),
        (_, FlowerPhase::Empty) => (
            [0x24, 0x7A, 0x2B, 255],
            [0x2A, 0x86, 0x32, 255],
        ),
        (_, FlowerPhase::Low) => (
            [0x2B, 0x8E, 0x34, 255],
            [0x33, 0x9B, 0x3C, 255],
        ),
        _ => (base_u8, alt_u8),
    };

    let mut buf = vec![0u8; 128 * 128 * 4];
    for y in 0..128i32 {
        for x in 0..128i32 {
            let idx = ((y as usize) * 128 + (x as usize)) * 4;
            let checker = ((x / 8 + y / 8) % 2) == 0;
            let mut col = if checker { grass_main } else { grass_alt };
            // Тонкая микро-фактура травяных штрихов (не портит бесшовность стыковки)
            let hash = (x as u32)
                .wrapping_mul(374_761_393)
                .wrapping_add((y as u32).wrapping_mul(668_265_263))
                ^ 0x5BF0_3635;
            if ((hash >> 24) & 15) == 0 && (4..120).contains(&x) && (4..120).contains(&y) {
                col[0] = col[0].saturating_add(5);
                col[1] = col[1].saturating_add(7);
            }
            buf[idx..idx + 4].copy_from_slice(&col);
        }
    }

    // Чисто белые угловые тексели [123..128, 123..128] для вершинного цвета боковых стенок и фасок (UV = 0.992)
    for by in 123..128usize {
        for bx in 123..128usize {
            let idx = (by * 128 + bx) * 4;
            buf[idx..idx + 4].copy_from_slice(&[255, 255, 255, 255]);
        }
    }

    let petal_rgba = color_to_rgba8(pal.petal);
    let shade_rgba = color_to_rgba8(pal.shade);
    let hi_rgba = color_to_rgba8(pal.highlight);
    let core_rgba = color_to_rgba8(core_color_for(effective_style, pal, special_type, is_wilted));

    match phase {
        FlowerPhase::Empty => {
            fill_circle_aa(&mut buf, 61.0, 61.0, 9.2, [0x4B, 0x36, 0x21, 255]);
            fill_circle_aa(&mut buf, 61.0, 61.0, 4.6, [0x78, 0x55, 0x33, 255]);
            fill_circle_aa(&mut buf, 59.0, 59.0, 2.2, [0x92, 0x6A, 0x42, 255]);
        }
        FlowerPhase::Sprout => {
            let leaf_hi = [0x6E, 0xE7, 0x87, 255];
            let leaf_lo = [0x15, 0x80, 0x3D, 255];
            fill_ellipse_aa(&mut buf, 50.0, 61.0, 11.0, 7.2, -0.35, leaf_lo);
            fill_ellipse_aa(&mut buf, 72.0, 61.0, 11.0, 7.2, 0.35, leaf_lo);
            fill_ellipse_aa(&mut buf, 50.0, 61.0, 8.2, 5.0, -0.35, leaf_hi);
            fill_ellipse_aa(&mut buf, 72.0, 61.0, 8.2, 5.0, 0.35, leaf_hi);
            fill_circle_aa(&mut buf, 61.0, 61.0, 5.0, [0xBB, 0xF7, 0xD0, 255]);
        }
        FlowerPhase::Bud => {
            let sepal = [0x15, 0x80, 0x3D, 255];
            for i in 0..4usize {
                let a = (i as f32) * std::f32::consts::FRAC_PI_2;
                fill_ellipse_aa(
                    &mut buf,
                    61.0 + a.cos() * 11.5,
                    61.0 + a.sin() * 11.5,
                    9.0,
                    5.8,
                    a,
                    sepal,
                );
            }
            fill_circle_aa(&mut buf, 61.0, 61.0, 14.5, shade_rgba);
            fill_circle_aa(&mut buf, 61.0, 61.0, 11.5, petal_rgba);
            fill_circle_aa(&mut buf, 56.5, 56.5, 5.2, hi_rgba);
        }
        _ => {
            let scale_f = match phase {
                FlowerPhase::Low => 0.80,
                FlowerPhase::Mid => 0.92,
                FlowerPhase::BloomPop => 1.08,
                _ => 1.0,
            };
            if special_type == FlowerSpecialType::Rich {
                let gem = [0x6E, 0xE7, 0xB7, 255];
                let gem_hi = [0xEC, 0xFD, 0xF5, 255];
                for &(gx, gy) in &[(18.0, 18.0), (104.0, 18.0), (18.0, 104.0), (104.0, 104.0)] {
                    fill_circle_aa(&mut buf, gx, gy, 5.5, [0x05, 0x96, 0x69, 255]);
                    fill_circle_aa(&mut buf, gx, gy, 4.0, gem);
                    fill_circle_aa(&mut buf, gx - 1.2, gy - 1.2, 1.5, gem_hi);
                }
            } else if special_type == FlowerSpecialType::Golden {
                let gold_dot = [0xFE, 0xF0, 0x8A, 255];
                for &(gx, gy) in &[(17.0, 17.0), (105.0, 105.0), (105.0, 17.0), (17.0, 105.0)] {
                    fill_ellipse_aa(&mut buf, gx, gy, 5.6, 2.0, 0.0, gold_dot);
                    fill_ellipse_aa(&mut buf, gx, gy, 2.0, 5.6, 0.0, gold_dot);
                }
            }

            match tier {
                0 => {
                    draw_top_blossom(
                        &mut buf,
                        61.0,
                        61.0,
                        30.5 * scale_f,
                        effective_style,
                        petal_rgba,
                        shade_rgba,
                        hi_rgba,
                        core_rgba,
                    );
                }
                1 => {
                    draw_top_blossom(
                        &mut buf,
                        40.0,
                        42.0,
                        23.5 * scale_f,
                        effective_style,
                        petal_rgba,
                        shade_rgba,
                        hi_rgba,
                        core_rgba,
                    );
                    draw_top_blossom(
                        &mut buf,
                        82.0,
                        80.0,
                        23.5 * scale_f,
                        effective_style,
                        petal_rgba,
                        shade_rgba,
                        hi_rgba,
                        core_rgba,
                    );
                }
                _ => {
                    if matches!(
                        effective_style,
                        FlowerStyle::Sunflower | FlowerStyle::Rose | FlowerStyle::Cactus
                    ) {
                        let leaf = [0x15, 0x80, 0x3D, 255];
                        let leaf_b = [0x22, 0xC5, 0x5E, 255];
                        fill_ellipse_aa(&mut buf, 25.0, 96.0, 14.0, 8.5, -0.7, leaf);
                        fill_ellipse_aa(&mut buf, 96.0, 26.0, 14.0, 8.5, -0.7, leaf);
                        fill_ellipse_aa(&mut buf, 25.0, 96.0, 10.0, 5.2, -0.7, leaf_b);
                        fill_ellipse_aa(&mut buf, 96.0, 26.0, 10.0, 5.2, -0.7, leaf_b);
                        draw_top_blossom(
                            &mut buf,
                            61.0,
                            61.0,
                            39.5 * scale_f,
                            effective_style,
                            petal_rgba,
                            shade_rgba,
                            hi_rgba,
                            core_rgba,
                        );
                    } else {
                        draw_top_blossom(
                            &mut buf,
                            37.0,
                            40.0,
                            19.5 * scale_f,
                            effective_style,
                            petal_rgba,
                            shade_rgba,
                            hi_rgba,
                            core_rgba,
                        );
                        draw_top_blossom(
                            &mut buf,
                            85.0,
                            42.0,
                            19.5 * scale_f,
                            effective_style,
                            petal_rgba,
                            shade_rgba,
                            hi_rgba,
                            core_rgba,
                        );
                        draw_top_blossom(
                            &mut buf,
                            61.0,
                            83.0,
                            21.8 * scale_f,
                            effective_style,
                            petal_rgba,
                            shade_rgba,
                            hi_rgba,
                            core_rgba,
                        );
                    }
                }
            }
        }
    }

    buf
}

/// Строит полный 3D-меш кубика цветка для `(style, pollen_color, tier, special_type, phase)`.
pub fn build_flower_mesh_for_spec(
    style: FlowerStyle,
    pollen_color: PollenColor,
    tier: u8,
    special_type: FlowerSpecialType,
    phase: FlowerPhase,
) -> Mesh {
    build_flower_mesh_for_spec_layered(style, pollen_color, tier, special_type, phase, 1)
}

/// Добавляет 3D-геометрию одного кубика цветка со смещением `offset` (для батчинга по чанкам и динамики).
pub fn append_flower_block_mesh(
    mb: &mut ColorMeshBuilder,
    offset: Vec3,
    special_type: FlowerSpecialType,
    phase: FlowerPhase,
    max_layers: u32,
    y_scale: f32,
) {
    let lush_layers = max_layers.clamp(1, 7);

    let w = (THEME.scales.flower_cube_width_sim as f32) * SIM_TO_WORLD;
    let h_full = (THEME.scales.flower_cube_height_full_sim as f32) * SIM_TO_WORLD;
    let phase_height_ratio = match phase {
        FlowerPhase::Empty => 0.14_f32,
        FlowerPhase::Sprout => 0.26,
        FlowerPhase::Bud => 0.38,
        FlowerPhase::Low => 0.48,
        FlowerPhase::Mid => 0.72,
        FlowerPhase::Full | FlowerPhase::BloomPop => 1.00,
    };
    let total_h = (h_full * phase_height_ratio * y_scale.max(0.25)).max(0.05);

    let side_col = if special_type == FlowerSpecialType::Golden && is_flower_active_phase(phase) {
        BLOCK_SIDE_GOLDEN
    } else if phase == FlowerPhase::Empty {
        BLOCK_SIDE_EMPTY
    } else if phase == FlowerPhase::Low {
        BLOCK_SIDE_WILTED
    } else {
        BLOCK_SIDE_ACTIVE
    };

    let mut base_y = 0.0_f32;
    if lush_layers >= 2 && is_flower_active_phase(phase) {
        let plinth_h = (total_h * 0.22).max(0.05).min(total_h * 0.45);
        let plinth_col = if special_type == FlowerSpecialType::Golden {
            ColorMeshBuilder::shade_color(BLOCK_SIDE_GOLDEN, 0.84)
        } else {
            BLOCK_PLINTH_ACTIVE
        };
        mb.push_solid_white_uv_box(
            offset + Vec3::new(0.0, plinth_h * 0.5, 0.0),
            Vec3::new(w * 0.96, plinth_h, w * 0.96),
            plinth_col,
        );
        base_y = plinth_h;
        if lush_layers >= 4 {
            let mid_h = (total_h * 0.16).min((total_h - base_y) * 0.5);
            if mid_h > 0.02 {
                mb.push_solid_white_uv_box(
                    offset + Vec3::new(0.0, base_y + mid_h * 0.5, 0.0),
                    Vec3::new(w * 0.985, mid_h, w * 0.985),
                    ColorMeshBuilder::shade_color(side_col, 0.90),
                );
                base_y += mid_h;
            }
        }
    }

    let body_h = (total_h - base_y).max(0.04);
    mb.push_textured_top_box(
        offset + Vec3::new(0.0, base_y + body_h * 0.5, 0.0),
        Vec3::new(w, body_h, w),
        side_col,
        Color::WHITE,
    );
}

/// Строит плотный тёмно-зелёный ступенчатый кубик цветка с плоским текстурированным верхом в стиле BSS.
pub fn build_flower_mesh_for_spec_layered(
    _style: FlowerStyle,
    _pollen_color: PollenColor,
    _tier: u8,
    special_type: FlowerSpecialType,
    phase: FlowerPhase,
    max_layers: u32,
) -> Mesh {
    let mut mb = ColorMeshBuilder::new();
    append_flower_block_mesh(&mut mb, Vec3::ZERO, special_type, phase, max_layers, 1.0);
    mb.build()
}

#[allow(dead_code)]
pub(super) fn build_ground_disc_mesh(
    rx: f32,
    rz: f32,
    y: f32,
    segments: usize,
    color: Color,
) -> Mesh {
    let mut mb = ColorMeshBuilder::new();
    let segs = segments.max(10);
    let c = Vec3::new(0.0, y, 0.0);
    for i in 0..segs {
        let a0 = (i as f32) * std::f32::consts::TAU / (segs as f32);
        let a1 = ((i + 1) as f32) * std::f32::consts::TAU / (segs as f32);
        let p0 = Vec3::new(a0.cos() * rx, y, a0.sin() * rz);
        let p1 = Vec3::new(a1.cos() * rx, y, a1.sin() * rz);
        mb.push_tri_oriented(c, p1, p0, Vec3::Y, color);
    }
    mb.build()
}

pub(super) fn build_ground_ring_mesh(
    inner_rx: f32,
    inner_rz: f32,
    outer_rx: f32,
    outer_rz: f32,
    y: f32,
    segments: usize,
    color: Color,
) -> Mesh {
    let mut mb = ColorMeshBuilder::new();
    let segs = segments.max(12);
    for i in 0..segs {
        let a0 = (i as f32) * std::f32::consts::TAU / (segs as f32);
        let a1 = ((i + 1) as f32) * std::f32::consts::TAU / (segs as f32);
        let (s0, c0) = a0.sin_cos();
        let (s1, c1) = a1.sin_cos();
        let i0 = Vec3::new(c0 * inner_rx, y, s0 * inner_rz);
        let i1 = Vec3::new(c1 * inner_rx, y, s1 * inner_rz);
        let o0 = Vec3::new(c0 * outer_rx, y, s0 * outer_rz);
        let o1 = Vec3::new(c1 * outer_rx, y, s1 * outer_rz);
        mb.push_quad_oriented(i0, o0, o1, i1, Vec3::Y, color);
    }
    mb.build()
}

pub(super) fn build_star_sparkle_billboard_mesh() -> Mesh {
    let mut mb = ColorMeshBuilder::new();
    let pts = 8usize;
    let c = Vec3::ZERO;
    for i in 0..pts {
        let a0 = (i as f32) * std::f32::consts::TAU / (pts as f32);
        let a1 = ((i + 1) as f32) * std::f32::consts::TAU / (pts as f32);
        let r0 = if i % 2 == 0 { 1.45 } else { 0.42 };
        let r1 = if (i + 1) % 2 == 0 { 1.45 } else { 0.42 };
        let p0 = Vec3::new(a0.cos() * r0, a0.sin() * r0, 0.0);
        let p1 = Vec3::new(a1.cos() * r1, a1.sin() * r1, 0.0);
        mb.push_tri_oriented(c, p0, p1, Vec3::Z, Color::WHITE);
    }
    mb.build()
}

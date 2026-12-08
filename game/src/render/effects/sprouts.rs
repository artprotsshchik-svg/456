//! Гигантский 3D-росток (Sprout) и его статичный экранно-ориентированный билборд HP-бара (x3.5 от моб-бара).

use bevy::prelude::*;
use roymed_core::types::SproutTierId;

use crate::theme::THEME;

use super::super::mesh_builder::ColorMeshBuilder;
use super::super::types::{BillboardSprite, SIM_TO_WORLD};

#[derive(Component)]
pub(super) struct SproutVisualMarker {
    pub last_tier: SproutTierId,
    pub last_bucket: u8,
}

#[derive(Component)]
pub(super) struct SproutHpBarRootMarker;

#[derive(Component)]
pub(super) struct SproutHpBarFillMarker;

/// Строит полностью переработанный 3D-меш гигантского ростка:
/// замшелый каменный холмик, изогнутый узловой стебель, двойная розетка листьев и раскрывающийся кристальный лотос.
pub(super) fn build_sprout_mesh(tier_color: Color, glow_color: Color, progress: f32) -> Mesh {
    let mut mb = ColorMeshBuilder::new();
    let s = SIM_TO_WORLD;
    let p = progress.clamp(0.0, 1.0);

    // 1. Аура поля, корневая подушка мха и почвенный холм с базальтовыми камнями
    mb.push_ring_band(Vec3::new(0.0, 0.03, 0.0), 33.0 * s, 41.0 * s, 0.04, 24, glow_color);
    mb.push_dome(
        Vec3::new(0.0, 0.01, 0.0),
        Vec3::new(20.0 * s, 5.2 * s, 18.5 * s),
        0.0,
        0.0,
        0.0,
        3,
        14,
        Color::srgb_u8(0x14, 0x53, 0x2D),
    );
    mb.push_dome(
        Vec3::new(0.0, 0.03, 0.0),
        Vec3::new(13.5 * s, 7.2 * s, 12.5 * s),
        0.0,
        0.0,
        0.0,
        3,
        12,
        Color::srgb_u8(0x6D, 0x3B, 0x16),
    );
    for i in 0..5usize {
        let ang = (i as f32) * std::f32::consts::TAU / 5.0 + 0.25;
        let rx = ang.cos() * 15.5 * s;
        let rz = ang.sin() * 14.5 * s;
        mb.push_rotated_box(
            Vec3::new(rx, 2.4 * s, rz),
            Vec3::new(7.2 * s, 4.6 * s, 6.2 * s),
            ang + 0.4,
            0.18,
            if i % 2 == 0 {
                Color::srgb_u8(0x47, 0x55, 0x69)
            } else {
                Color::srgb_u8(0x64, 0x74, 0x8B)
            },
        );
    }

    // 2. Изогнутый многосуставный стебель с узловыми воротничками
    let stem_dark = Color::srgb_u8(0x15, 0x80, 0x3D);
    let stem_bright = Color::srgb_u8(0x22, 0xC5, 0x5E);
    let p0 = Vec3::new(0.0, 2.5 * s, 0.0);
    let p1 = Vec3::new(2.8 * s, 15.0 * s, 1.4 * s);
    let p2 = Vec3::new(-1.8 * s, 27.5 * s, -1.0 * s);
    let p3 = Vec3::new(0.0, 38.0 * s, 0.0);
    mb.push_capsule_segment(p0, p1, 6.0 * s, 4.8 * s, 10, stem_dark);
    mb.push_capsule_segment(p1, p2, 4.8 * s, 4.0 * s, 10, stem_bright);
    mb.push_capsule_segment(p2, p3, 4.0 * s, 4.8 * s, 10, stem_bright);
    mb.push_ring_band(p1, 4.6 * s, 6.3 * s, 1.6 * s, 12, Color::srgb_u8(0x86, 0xEF, 0xAC));
    mb.push_ring_band(p2, 3.8 * s, 5.5 * s, 1.4 * s, 12, Color::srgb_u8(0x86, 0xEF, 0xAC));

    // 3. Нижняя розетка крупных изогнутых листьев и верхняя чашечка прицветников
    for i in 0..5usize {
        let ang = (i as f32) * std::f32::consts::TAU / 5.0 + 0.18;
        mb.push_petal_blade(
            Vec3::new(0.0, 11.5 * s, 0.0),
            ang,
            29.0 * s,
            12.5 * s,
            7.8 * s,
            -2.4 * s,
            stem_dark,
            Color::srgb_u8(0x4A, 0xDE, 0x80),
        );
    }
    for i in 0..5usize {
        let ang = (i as f32) * std::f32::consts::TAU / 5.0 + 0.80;
        mb.push_petal_blade(
            Vec3::new(0.0, 35.0 * s, 0.0),
            ang,
            18.5 * s,
            8.8 * s,
            5.8 * s,
            9.5 * s,
            stem_bright,
            Color::srgb_u8(0xBE, 0xF2, 0x64),
        );
    }

    // 4. Раскрывающийся по прогрессу кристальный лотос вместо шарообразного бутона
    let cup_center = Vec3::new(0.0, 38.5 * s, 0.0);
    mb.push_tapered_cylinder(
        Vec2::ZERO,
        34.0 * s,
        40.0 * s,
        5.5 * s,
        10.5 * s,
        12,
        Color::srgb_u8(0x16, 0xA3, 0x4A),
        true,
    );
    let inner_glow = ColorMeshBuilder::mix_color(tier_color, glow_color, 0.45);
    let petal_tip = ColorMeshBuilder::mix_color(tier_color, Color::WHITE, 0.55);

    // Внешний венок из 6 лепестков лотоса (плавно раскрывается при заполнении прогресса)
    let outer_len = (12.5 + p * 12.5) * s;
    let outer_arch = (13.5 - p * 4.0) * s;
    let outer_tip_y = (22.5 - p * 11.5) * s;
    for i in 0..6usize {
        let ang = (i as f32) * std::f32::consts::TAU / 6.0;
        mb.push_petal_blade(
            cup_center,
            ang,
            outer_len,
            (9.8 + p * 2.2) * s,
            outer_arch,
            outer_tip_y,
            tier_color,
            petal_tip,
        );
    }

    // Внутренний ярус из 6 сияющих лепестков с разворотом на пол-шага
    let inner_len = (9.5 + p * 8.0) * s;
    let inner_arch = (16.5 - p * 3.0) * s;
    let inner_tip_y = (25.0 - p * 7.5) * s;
    for i in 0..6usize {
        let ang = (i as f32) * std::f32::consts::TAU / 6.0 + std::f32::consts::FRAC_PI_6;
        mb.push_petal_blade(
            cup_center + Vec3::Y * (2.0 * s),
            ang,
            inner_len,
            7.4 * s,
            inner_arch,
            inner_tip_y,
            inner_glow,
            Color::WHITE,
        );
    }

    // 5. Центральный гранёный кристалл-шпиль и светящаяся корона пыльцы
    let core_h = (21.0 + p * 7.0) * s;
    let core_r = (6.8 + p * 2.4) * s;
    mb.push_faceted_gem(
        Vec3::new(0.0, 48.0 * s + core_h * 0.25, 0.0),
        core_r,
        core_h,
        6,
        THEME.effects.sprout_crystal_tip,
        tier_color,
    );
    mb.push_ring_band(
        Vec3::new(0.0, 44.5 * s, 0.0),
        (9.5 + p * 3.0) * s,
        (11.8 + p * 3.2) * s,
        1.5 * s,
        16,
        glow_color,
    );
    for i in 0..3usize {
        let ang = (i as f32) * std::f32::consts::TAU / 3.0 + 0.35;
        let r = (13.0 + p * 3.5) * s;
        mb.push_faceted_gem(
            Vec3::new(ang.cos() * r, 48.0 * s + ((i % 2) as f32) * 3.5 * s, ang.sin() * r),
            2.4 * s,
            7.5 * s,
            5,
            Color::WHITE,
            glow_color,
        );
    }
    mb.build()
}

pub(super) fn spawn_giant_sprout_hp_bar(
    commands: &mut Commands,
    unit_box: &Handle<Mesh>,
    bg_mat: &Handle<StandardMaterial>,
    fill_mat: &Handle<StandardMaterial>,
    border_mat: &Handle<StandardMaterial>,
) {
    let sc = THEME.scales.sprout_hp_bar_scale;
    let bar_w = 1.65 * sc;
    let bar_h = 0.20 * sc;
    let pad = 0.06 * sc;

    commands
        .spawn((
            SproutHpBarRootMarker,
            BillboardSprite,
            Transform::from_xyz(0.0, 8.2, 0.0),
            Visibility::Hidden,
        ))
        .with_children(|parent| {
            // Тёмная внешняя рамка HP-бара ростка
            parent.spawn((
                Mesh3d(unit_box.clone()),
                MeshMaterial3d(border_mat.clone()),
                Transform::from_xyz(0.0, 0.0, -0.02)
                    .with_scale(Vec3::new(bar_w + pad * 2.0, bar_h + pad * 2.0, 0.04)),
            ));
            // Подложка полосы HP ростка
            parent.spawn((
                Mesh3d(unit_box.clone()),
                MeshMaterial3d(bg_mat.clone()),
                Transform::from_xyz(0.0, 0.0, 0.0).with_scale(Vec3::new(bar_w, bar_h, 0.045)),
            ));
            // Полоса оставшейся пыльцы ростка (сдвигается/масштабируется слева направо)
            parent.spawn((
                SproutHpBarFillMarker,
                Mesh3d(unit_box.clone()),
                MeshMaterial3d(fill_mat.clone()),
                Transform::from_xyz(0.0, 0.0, 0.025)
                    .with_scale(Vec3::new(bar_w * 0.96, bar_h * 0.78, 0.05)),
            ));
        });
}

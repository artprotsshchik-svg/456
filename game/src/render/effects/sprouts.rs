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

/// Строит 3D-меш гигантского ростка с почвенным холмом, мощными листьями и кристаллом.
pub(super) fn build_sprout_mesh(tier_color: Color, glow_color: Color, progress: f32) -> Mesh {
    let mut mb = ColorMeshBuilder::new();
    let s = SIM_TO_WORLD;

    // Аура на поле и почвенный холмик
    mb.push_ring_band(Vec3::new(0.0, 0.03, 0.0), 34.0 * s, 42.0 * s, 0.04, 24, glow_color);
    mb.push_dome(
        Vec3::new(0.0, 0.01, 0.0),
        Vec3::new(16.0 * s, 6.0 * s, 14.0 * s),
        0.0,
        0.0,
        0.0,
        3,
        12,
        Color::srgb_u8(0x78, 0x35, 0x0F),
    );
    // Стебель, чашечка и четыре крупных изогнутых листа
    mb.push_tapered_cylinder(
        Vec2::ZERO,
        0.02,
        34.0 * s,
        5.5 * s,
        4.6 * s,
        10,
        Color::srgb_u8(0x16, 0xA3, 0x4A),
        true,
    );
    mb.push_tapered_cylinder(
        Vec2::ZERO,
        24.0 * s,
        31.0 * s,
        6.0 * s,
        12.5 * s,
        10,
        Color::srgb_u8(0x15, 0x80, 0x3D),
        true,
    );
    for i in 0..4usize {
        let ang = (i as f32) * std::f32::consts::FRAC_PI_2 + 0.35;
        mb.push_petal_blade(
            Vec3::new(0.0, 14.0 * s, 0.0),
            ang,
            27.0 * s,
            11.5 * s,
            6.0 * s,
            -2.0 * s,
            Color::srgb_u8(0x15, 0x80, 0x3D),
            Color::srgb_u8(0x4A, 0xDE, 0x80),
        );
    }
    // Крупный светящийся бутон ростка с гранёным кристаллом на макушке
    let bulb_r = (15.5 + progress * 4.5) * s;
    mb.push_oriented_ellipsoid(
        Vec3::new(0.0, 35.0 * s, 0.0),
        Vec3::splat(bulb_r),
        0.0,
        0.0,
        0.0,
        4,
        14,
        tier_color,
    );
    mb.push_faceted_gem(
        Vec3::new(0.0, 35.0 * s + bulb_r * 1.15, 0.0),
        bulb_r * 0.44,
        bulb_r * 0.94,
        6,
        THEME.effects.sprout_crystal_tip,
        tier_color,
    );
    mb.push_oriented_ellipsoid(
        Vec3::new(-bulb_r * 0.32, 35.0 * s + bulb_r * 0.42, bulb_r * 0.55),
        Vec3::splat(bulb_r * 0.25),
        0.0,
        0.0,
        0.0,
        2,
        8,
        THEME.characters.eye_glint,
    );
    for i in 0..4usize {
        let ang = (i as f32) * std::f32::consts::FRAC_PI_2 + 0.5;
        let orb_r = bulb_r * 1.52;
        mb.push_faceted_gem(
            Vec3::new(
                ang.cos() * orb_r,
                35.0 * s + ((i % 2) as f32) * 5.0 * s,
                ang.sin() * orb_r,
            ),
            2.8 * s,
            4.8 * s,
            4,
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

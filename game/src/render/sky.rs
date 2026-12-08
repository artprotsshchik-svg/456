//! Процедурное небо Roblox: купол с вертикальным градиентом (`sky_zenith` -> `sky_horizon`),
//! квадратное солнце и дрейфующие блочные облака.

use bevy::prelude::*;

use crate::theme::THEME;

use super::mesh_builder::ColorMeshBuilder;
use super::types::{GameUpdateSet, MainWorldCameraMarker};

#[derive(Component)]
struct SkyDomeRoot;

#[derive(Component)]
struct SkyCloudNode {
    base_angle: f32,
    orbit_radius: f32,
    height_y: f32,
    speed: f32,
    bob_phase: f32,
}

fn build_sky_dome_mesh(radius: f32) -> Mesh {
    let mut mb = ColorMeshBuilder::new();
    let rings = 10usize;
    let sectors = 24usize;
    let atmo = THEME.atmosphere;

    let sample_col = |t_up: f32| -> Color {
        if t_up <= 0.0 {
            atmo.sky_horizon
        } else {
            let k = t_up.powf(0.65).clamp(0.0, 1.0);
            ColorMeshBuilder::mix_color(atmo.sky_horizon, atmo.sky_zenith, k)
        }
    };

    let pt = |r_idx: usize, s_idx: usize| -> (Vec3, Color) {
        // От -0.25*PI (ниже горизонта) до +0.5*PI (зенит)
        let frac = (r_idx as f32) / (rings as f32);
        let lat = -0.22 * std::f32::consts::FRAC_PI_2 + frac * (1.22 * std::f32::consts::FRAC_PI_2);
        let lon = (s_idx as f32) * std::f32::consts::TAU / (sectors as f32);
        let y = lat.sin() * radius;
        let horiz = lat.cos() * radius;
        let p = Vec3::new(lon.cos() * horiz, y, lon.sin() * horiz);
        let t_up = (lat / std::f32::consts::FRAC_PI_2).clamp(0.0, 1.0);
        (p, sample_col(t_up))
    };

    for r in 0..rings {
        for s in 0..sectors {
            let (p00, c00) = pt(r, s);
            let (p10, c10) = pt(r + 1, s);
            let (p11, c11) = pt(r + 1, s + 1);
            let (p01, c01) = pt(r, s + 1);
            let mid = (p00 + p10 + p11 + p01) * 0.25;
            let inward = -mid.normalize_or_zero();
            let avg_col = ColorMeshBuilder::mix_color(
                ColorMeshBuilder::mix_color(c00, c10, 0.5),
                ColorMeshBuilder::mix_color(c11, c01, 0.5),
                0.5,
            );
            if r + 1 == rings {
                mb.push_tri_oriented(p00, p01, p10, inward, avg_col);
            } else {
                mb.push_quad_oriented(p00, p01, p11, p10, inward, avg_col);
            }
        }
    }

    mb.build()
}

fn build_roblox_cloud_mesh(variant: usize) -> Mesh {
    let mut mb = ColorMeshBuilder::new();
    let col = THEME.atmosphere.sky_cloud;
    let shade = ColorMeshBuilder::mix_color(col, THEME.atmosphere.sky_horizon, 0.26);
    let highlight = ColorMeshBuilder::mix_color(col, THEME.atmosphere.sun_color, 0.14);

    match variant % 3 {
        0 => {
            // Классическое широкое плоское облако
            mb.push_box(Vec3::new(0.0, 0.0, 0.0), Vec3::new(42.0, 7.5, 22.0), col);
            mb.push_box(Vec3::new(-12.0, 4.5, 2.0), Vec3::new(22.0, 7.0, 15.0), highlight);
            mb.push_box(Vec3::new(11.0, 3.8, -2.0), Vec3::new(19.0, 6.2, 14.0), col);
            mb.push_box(Vec3::new(0.0, -3.5, 0.0), Vec3::new(36.0, 2.0, 18.0), shade);
        }
        1 => {
            // Высокий ступенчатый кучевой замок
            mb.push_box(Vec3::new(0.0, -0.5, 0.0), Vec3::new(34.0, 7.2, 24.0), col);
            mb.push_box(Vec3::new(-2.0, 5.2, 0.5), Vec3::new(20.0, 9.5, 16.5), highlight);
            mb.push_box(Vec3::new(13.0, 2.8, -1.5), Vec3::new(14.0, 6.4, 13.0), col);
            mb.push_box(Vec3::new(-12.5, 2.2, 2.0), Vec3::new(12.0, 5.2, 12.0), col);
            mb.push_box(Vec3::new(0.0, -4.0, 0.0), Vec3::new(28.0, 2.2, 19.0), shade);
        }
        _ => {
            // Двойная гряда пушистых облаков с мостиком
            mb.push_box(Vec3::new(-14.0, 1.0, 1.5), Vec3::new(24.0, 8.0, 18.0), highlight);
            mb.push_box(Vec3::new(14.5, 0.2, -1.5), Vec3::new(22.0, 7.0, 17.0), col);
            mb.push_box(Vec3::new(0.0, -0.6, 0.0), Vec3::new(22.0, 4.6, 13.0), col);
            mb.push_box(Vec3::new(-14.0, -3.2, 1.5), Vec3::new(20.0, 2.0, 14.0), shade);
            mb.push_box(Vec3::new(14.5, -3.4, -1.5), Vec3::new(18.0, 1.8, 13.0), shade);
        }
    }

    mb.build()
}

fn spawn_sky_system(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let dome_mesh = meshes.add(build_sky_dome_mesh(1750.0));
    let dome_mat = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        unlit: true,
        fog_enabled: false,
        ..default()
    });

    let sun_mesh = meshes.add(Cuboid::new(120.0, 120.0, 18.0));
    let sun_halo_inner_mesh = meshes.add(Cuboid::new(178.0, 178.0, 6.0));
    let sun_halo_diamond_mesh = meshes.add(Cuboid::new(196.0, 196.0, 3.5));
    let sun_halo_outer_mesh = meshes.add(Cuboid::new(256.0, 256.0, 3.0));

    let sun_mat = materials.add(StandardMaterial {
        base_color: THEME.atmosphere.sun_color,
        emissive: LinearRgba::from(THEME.atmosphere.sun_color) * 1.4,
        unlit: true,
        fog_enabled: false,
        ..default()
    });
    let sun_halo_inner_mat = materials.add(StandardMaterial {
        base_color: THEME.atmosphere.sun_halo_inner,
        emissive: LinearRgba::from(THEME.atmosphere.sun_halo_inner) * 0.85,
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        fog_enabled: false,
        ..default()
    });
    let sun_halo_outer_mat = materials.add(StandardMaterial {
        base_color: THEME.atmosphere.sun_halo_outer,
        emissive: LinearRgba::from(THEME.atmosphere.sun_halo_outer) * 0.55,
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        fog_enabled: false,
        ..default()
    });

    let cloud_meshes = [
        meshes.add(build_roblox_cloud_mesh(0)),
        meshes.add(build_roblox_cloud_mesh(1)),
        meshes.add(build_roblox_cloud_mesh(2)),
    ];
    let cloud_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(1.0, 1.0, 1.0, 0.94),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        fog_enabled: false,
        ..default()
    });

    commands
        .spawn((
            SkyDomeRoot,
            Transform::default(),
            Visibility::Inherited,
        ))
        .with_children(|root| {
            root.spawn((
                Mesh3d(dome_mesh),
                MeshMaterial3d(dome_mat),
                Transform::default(),
            ));
            // Квадратное солнце Roblox и многослойный ореол за диском (+Z от камеры)
            root.spawn((
                Mesh3d(sun_mesh),
                MeshMaterial3d(sun_mat),
                Transform::from_xyz(480.0, 560.0, -980.0)
                    .looking_at(Vec3::ZERO, Vec3::Y),
            ))
            .with_children(|sun| {
                sun.spawn((
                    Mesh3d(sun_halo_inner_mesh),
                    MeshMaterial3d(sun_halo_inner_mat.clone()),
                    Transform::from_xyz(0.0, 0.0, 12.0),
                ));
                sun.spawn((
                    Mesh3d(sun_halo_diamond_mesh),
                    MeshMaterial3d(sun_halo_inner_mat),
                    Transform::from_xyz(0.0, 0.0, 17.0)
                        .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_4)),
                ));
                sun.spawn((
                    Mesh3d(sun_halo_outer_mesh),
                    MeshMaterial3d(sun_halo_outer_mat),
                    Transform::from_xyz(0.0, 0.0, 22.0),
                ));
            });
            // Дрейфующие блочные облака 3 силуэтов
            for i in 0..14usize {
                let ang = (i as f32) * std::f32::consts::TAU / 14.0;
                let r = 520.0 + ((i % 4) as f32) * 160.0;
                let h = 210.0 + ((i % 3) as f32) * 38.0;
                let scale = 1.2 + ((i % 3) as f32) * 0.4;
                let bob_phase = (i as f32) * 0.95;
                root.spawn((
                    SkyCloudNode {
                        base_angle: ang,
                        orbit_radius: r,
                        height_y: h,
                        speed: 0.008 + ((i % 3) as f32) * 0.003,
                        bob_phase,
                    },
                    Mesh3d(cloud_meshes[i % 3].clone()),
                    MeshMaterial3d(cloud_mat.clone()),
                    Transform::from_xyz(ang.cos() * r, h, ang.sin() * r)
                        .with_rotation(Quat::from_rotation_y(-ang))
                        .with_scale(Vec3::splat(scale)),
                ));
            }
        });
}

fn sync_sky_follow_system(
    time: Res<Time>,
    cam_q: Query<
        &Transform,
        (
            With<MainWorldCameraMarker>,
            Without<SkyDomeRoot>,
            Without<SkyCloudNode>,
        ),
    >,
    mut sky_q: Query<
        &mut Transform,
        (
            With<SkyDomeRoot>,
            Without<MainWorldCameraMarker>,
            Without<SkyCloudNode>,
        ),
    >,
    mut clouds_q: Query<
        (&SkyCloudNode, &mut Transform),
        (Without<SkyDomeRoot>, Without<MainWorldCameraMarker>),
    >,
) {
    if let Ok(cam_tf) = cam_q.single() {
        if let Ok(mut sky_tf) = sky_q.single_mut() {
            if (sky_tf.translation.x - cam_tf.translation.x).abs() > 1e-4 {
                sky_tf.translation.x = cam_tf.translation.x;
            }
            if (sky_tf.translation.z - cam_tf.translation.z).abs() > 1e-4 {
                sky_tf.translation.z = cam_tf.translation.z;
            }
        }
    }
    let t = time.elapsed_secs();
    let bob_amp = THEME.atmosphere.cloud_bob_amp;
    let bob_speed = THEME.atmosphere.cloud_bob_speed;
    for (cloud, mut tf) in &mut clouds_q {
        let ang = cloud.base_angle + t * cloud.speed;
        let bob_y = (t * bob_speed + cloud.bob_phase).sin() * bob_amp;
        let target_pos = Vec3::new(
            ang.cos() * cloud.orbit_radius,
            cloud.height_y + bob_y,
            ang.sin() * cloud.orbit_radius,
        );
        if tf.translation.distance_squared(target_pos) > 1e-8 {
            tf.translation = target_pos;
        }
        let target_rot = Quat::from_rotation_y(-ang);
        if !tf.rotation.abs_diff_eq(target_rot, 1e-5) {
            tf.rotation = target_rot;
        }
    }
}

/// Плагин процедурного 3D-неба Roblox с квадратным солнцем и облаками.
pub struct SkyPlugin;

impl Plugin for SkyPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_sky_system).add_systems(
            Update,
            sync_sky_follow_system.in_set(GameUpdateSet::Render),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sky_dome_and_cloud_variants_build_non_empty_meshes() {
        let dome = build_sky_dome_mesh(120.0);
        assert!(dome.count_vertices() > 100);

        let v0 = build_roblox_cloud_mesh(0).count_vertices();
        let v1 = build_roblox_cloud_mesh(1).count_vertices();
        let v2 = build_roblox_cloud_mesh(2).count_vertices();
        assert!(v0 >= 96 && v1 >= 120 && v2 >= 120);
        assert_ne!(v0, v1);
    }
}

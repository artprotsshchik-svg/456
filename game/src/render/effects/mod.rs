//! Модульный рендер эффектов поля, жетонов способностей, гигантских ростков и мировых событий (`GAME-RENDER-EFFECTS`).

use std::collections::HashMap;

use bevy::gltf::GltfAssetLabel;
use bevy::prelude::*;
use roymed_core::engine::{CombatAiState, FloatGroupKey, TelegraphShape};
use roymed_core::types::{AbilityKind, AppLanguage, GamePhase, SproutTierId, ToolId, ToolZoneShape};

pub const STICK_BUG_MODEL_PATH: &str = "models/mob_stick_bug.glb";

use crate::app::{PendingRenderEvents, SimEngineResource};
use crate::theme::{parse_theme_color_or, GraphicsSettings, THEME};

use super::mesh_builder::ColorMeshBuilder;
use super::types::{
    sim_to_world_xz, ButterflyVfx, FloatingTextPriority, FloatingTextVfx, FlyingOrbVfx,
    GameUpdateSet, HiveFlowOrbVfx, LightningArcVfx, MainWorldCameraMarker, ParticleVfx,
    ShockwaveVfx, SwingArcVfx, SIM_TO_WORLD,
};

mod sprouts;
#[cfg(test)]
mod tests;
mod tokens_vfx;

use sprouts::{
    build_sprout_mesh, spawn_giant_sprout_hp_bar, SproutHpBarFillMarker, SproutHpBarRootMarker,
    SproutVisualMarker,
};
use tokens_vfx::{
    bezier_quadratic_2d, build_butterfly_mesh, build_disc_mesh_xz, build_gumdrop_mesh,
    build_hive_arrow_mesh, build_honey_drop_mesh, build_meteor_orb_mesh, build_ring_mesh_xz,
    build_stick_bug_mesh, build_stick_totem_mesh, color_hash_key, next_vfx_rand,
    normalize_vfx_text, wrap_coord,
};
pub use tokens_vfx::{build_ability_token_mesh, build_tool_zone_mesh};

#[derive(Resource)]
pub struct EffectsStateResource {
    pub butterflies: Vec<ButterflyVfx>,
    pub particles: Vec<ParticleVfx>,
    pub shockwaves: Vec<ShockwaveVfx>,
    pub lightning_arcs: Vec<LightningArcVfx>,
    pub swing_arcs: Vec<SwingArcVfx>,
    pub floating_texts: Vec<FloatingTextVfx>,
    pub hive_flow_orbs: Vec<HiveFlowOrbVfx>,
    pub screen_honey_orbs: Vec<FlyingOrbVfx>,
    pub prng: u64,
    butterflies_seeded: bool,
}

impl Default for EffectsStateResource {
    fn default() -> Self {
        Self {
            butterflies: Vec::with_capacity(6),
            particles: Vec::with_capacity(128),
            shockwaves: Vec::with_capacity(16),
            lightning_arcs: Vec::with_capacity(16),
            swing_arcs: Vec::with_capacity(16),
            floating_texts: Vec::with_capacity(64),
            hive_flow_orbs: Vec::with_capacity(48),
            screen_honey_orbs: Vec::with_capacity(32),
            prng: 0x517C_C1B7_2722_0A95,
            butterflies_seeded: false,
        }
    }
}

#[derive(Resource, Default)]
struct EffectsAssetCache {
    initialized: bool,
    #[allow(dead_code)]
    tool_mesh_cache: HashMap<(ToolId, bool), Handle<Mesh>>,
    token_mesh_cache: HashMap<(AbilityKind, u32), Handle<Mesh>>,
    sprout_mesh_cache: HashMap<(SproutTierId, u8), Handle<Mesh>>,
    gumdrop_mesh_cache: HashMap<u32, Handle<Mesh>>,
    unlit_mat_cache: HashMap<(u32, u8), Handle<StandardMaterial>>,
    emissive_mat_cache: HashMap<(u32, u8, u8), Handle<StandardMaterial>>,
    mat_vtx_opaque: Handle<StandardMaterial>,
    mat_vtx_unlit: Handle<StandardMaterial>,
    mat_vtx_transparent: Handle<StandardMaterial>,
    mat_sprout_hp_border: Handle<StandardMaterial>,
    mat_sprout_hp_bg: Handle<StandardMaterial>,
    mat_sprout_hp_fill: Handle<StandardMaterial>,
    mesh_sphere_unit: Handle<Mesh>,
    mesh_ring_unit: Handle<Mesh>,
    mesh_unit_box: Handle<Mesh>,
    mesh_disc_unit: Handle<Mesh>,
    mesh_swing_arc_narrow: Handle<Mesh>,
    mesh_swing_arc_mid: Handle<Mesh>,
    mesh_swing_arc_wide: Handle<Mesh>,
    mesh_butterfly_open: Handle<Mesh>,
    mesh_honey_drop: Handle<Mesh>,
    mesh_meteor_fly: Handle<Mesh>,
    mesh_meteor_landed: Handle<Mesh>,
    mesh_totem_normal: Handle<Mesh>,
    mesh_totem_flash: Handle<Mesh>,
    mesh_stick_normal: Handle<Mesh>,
    mesh_stick_shield: Handle<Mesh>,
    mesh_stick_flash: Handle<Mesh>,
    mesh_hive_arrow: Handle<Mesh>,
    mat_honeystorm_streak: Handle<StandardMaterial>,
}

fn build_swing_arc_unit_mesh(half_rad: f32) -> Mesh {
    let mut mb = ColorMeshBuilder::new();
    let segs = 18usize;
    let tip_col = Color::WHITE;
    let mid_col = Color::srgba(0.95, 0.98, 1.0, 0.86);
    let tail_col = Color::srgba(0.75, 0.90, 1.0, 0.35);

    for i in 0..segs {
        let t0 = (i as f32) / (segs as f32);
        let t1 = ((i + 1) as f32) / (segs as f32);
        let env0 = (t0 * std::f32::consts::PI).sin().powf(0.55);
        let env1 = (t1 * std::f32::consts::PI).sin().powf(0.55);
        let a0 = -half_rad + t0 * (half_rad * 2.0);
        let a1 = -half_rad + t1 * (half_rad * 2.0);

        let r_out = 1.0_f32;
        let r_mid0 = (1.0 - 0.14 * env0).max(0.45);
        let r_mid1 = (1.0 - 0.14 * env1).max(0.45);
        let r_in0 = (1.0 - 0.36 * env0).max(0.28);
        let r_in1 = (1.0 - 0.36 * env1).max(0.28);

        let y_out0 = 0.22 + 0.05 * env0;
        let y_out1 = 0.22 + 0.05 * env1;
        let y_mid0 = 0.24 + 0.06 * env0;
        let y_mid1 = 0.24 + 0.06 * env1;
        let y_in0 = 0.16;
        let y_in1 = 0.16;
        let y_bot = 0.13;

        let o0 = Vec3::new(a0.cos() * r_out, y_out0, a0.sin() * r_out);
        let o1 = Vec3::new(a1.cos() * r_out, y_out1, a1.sin() * r_out);
        let m0 = Vec3::new(a0.cos() * r_mid0, y_mid0, a0.sin() * r_mid0);
        let m1 = Vec3::new(a1.cos() * r_mid1, y_mid1, a1.sin() * r_mid1);
        let i0 = Vec3::new(a0.cos() * r_in0, y_in0, a0.sin() * r_in0);
        let i1 = Vec3::new(a1.cos() * r_in1, y_in1, a1.sin() * r_in1);
        let ob0 = Vec3::new(a0.cos() * r_out, y_bot, a0.sin() * r_out);
        let ob1 = Vec3::new(a1.cos() * r_out, y_bot, a1.sin() * r_out);

        // Внешняя режущая кромка + мягкий шлейф + обратная грань
        mb.push_quad_oriented(m0, o0, o1, m1, Vec3::Y, tip_col);
        mb.push_quad_oriented(i0, m0, m1, i1, Vec3::Y, tail_col);
        let out_n = Vec3::new(((a0 + a1) * 0.5).cos(), 0.2, ((a0 + a1) * 0.5).sin());
        mb.push_quad_oriented(ob0, o0, o1, ob1, out_n, mid_col);
        mb.push_quad_oriented(o0, i0, i1, o1, Vec3::NEG_Y, mid_col);
    }
    mb.build()
}

impl EffectsAssetCache {
    fn ensure_shared(
        &mut self,
        meshes: &mut Assets<Mesh>,
        materials: &mut Assets<StandardMaterial>,
    ) {
        if self.initialized {
            return;
        }
        self.initialized = true;
        self.mat_vtx_opaque = materials.add(StandardMaterial {
            base_color: Color::WHITE,
            perceptual_roughness: 0.72,
            ..default()
        });
        self.mat_vtx_unlit = materials.add(StandardMaterial {
            base_color: Color::WHITE,
            unlit: true,
            ..default()
        });
        self.mat_vtx_transparent = materials.add(StandardMaterial {
            base_color: Color::srgba(1.0, 1.0, 1.0, 0.82),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        });
        self.mat_sprout_hp_border = materials.add(StandardMaterial {
            base_color: THEME.ui.dark_stroke,
            unlit: true,
            ..default()
        });
        self.mat_sprout_hp_bg = materials.add(StandardMaterial {
            base_color: THEME.characters.mob_hp_bg,
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        });
        self.mat_sprout_hp_fill = materials.add(StandardMaterial {
            base_color: THEME.characters.sprout_hp_fill,
            unlit: true,
            ..default()
        });

        self.mesh_sphere_unit = meshes.add(Sphere::new(1.0));
        self.mesh_ring_unit = meshes.add(build_ring_mesh_xz(0.84, 1.0, 0.025, 24, Color::WHITE));
        self.mesh_unit_box = meshes.add(Cuboid::new(1.0, 1.0, 1.0));
        self.mesh_disc_unit = meshes.add(build_disc_mesh_xz(1.0, 0.02, 24, Color::WHITE));
        self.mesh_swing_arc_narrow = meshes.add(build_swing_arc_unit_mesh(24.0_f32.to_radians()));
        self.mesh_swing_arc_mid = meshes.add(build_swing_arc_unit_mesh(48.0_f32.to_radians()));
        self.mesh_swing_arc_wide = meshes.add(build_swing_arc_unit_mesh(80.0_f32.to_radians()));
        self.mesh_butterfly_open = meshes.add(build_butterfly_mesh(1.0));
        self.mesh_honey_drop = meshes.add(build_honey_drop_mesh());
        self.mesh_meteor_fly = meshes.add(build_meteor_orb_mesh(false));
        self.mesh_meteor_landed = meshes.add(build_meteor_orb_mesh(true));
        self.mesh_totem_normal = meshes.add(build_stick_totem_mesh(false));
        self.mesh_totem_flash = meshes.add(build_stick_totem_mesh(true));
        self.mesh_stick_normal = meshes.add(build_stick_bug_mesh(false, false));
        self.mesh_stick_shield = meshes.add(build_stick_bug_mesh(false, true));
        self.mesh_stick_flash = meshes.add(build_stick_bug_mesh(true, false));
        self.mesh_hive_arrow = meshes.add(build_hive_arrow_mesh());
        self.mat_honeystorm_streak = materials.add(StandardMaterial {
            base_color: THEME.effects.honeystorm_streak,
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        });
    }

    fn get_unlit_material(
        &mut self,
        materials: &mut Assets<StandardMaterial>,
        color: Color,
        alpha: f32,
    ) -> Handle<StandardMaterial> {
        let rgba = Srgba::from(color).to_u8_array();
        let rgb_key = u32::from_be_bytes([rgba[0], rgba[1], rgba[2], 255]);
        let a_bucket = (alpha.clamp(0.0, 1.0) * 16.0).round() as u8;
        let q_alpha = (a_bucket as f32) / 16.0;
        self.unlit_mat_cache
            .entry((rgb_key, a_bucket))
            .or_insert_with(|| {
                let c = Color::srgba_u8(rgba[0], rgba[1], rgba[2], (q_alpha * 255.0).round() as u8);
                materials.add(StandardMaterial {
                    base_color: c,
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

    fn get_emissive_material(
        &mut self,
        materials: &mut Assets<StandardMaterial>,
        color: Color,
        alpha: f32,
        emissive_mul: f32,
    ) -> Handle<StandardMaterial> {
        let rgba = Srgba::from(color).to_u8_array();
        let rgb_key = u32::from_be_bytes([rgba[0], rgba[1], rgba[2], 255]);
        let a_bucket = (alpha.clamp(0.0, 1.0) * 16.0).round() as u8;
        let e_bucket = (emissive_mul.clamp(0.0, 4.0) * 4.0).round() as u8;
        let q_alpha = (a_bucket as f32) / 16.0;
        self.emissive_mat_cache
            .entry((rgb_key, a_bucket, e_bucket))
            .or_insert_with(|| {
                let c = Color::srgba_u8(rgba[0], rgba[1], rgba[2], (q_alpha * 255.0).round() as u8);
                materials.add(StandardMaterial {
                    base_color: c,
                    emissive: LinearRgba::from(color) * emissive_mul,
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
struct HiveArrowEntityMarker;

#[derive(Component)]
struct AbilityTokenEntityMarker(u64);

#[derive(Component)]
struct StickBugGlbMarker;

#[derive(Component)]
struct EventFxPoolMarker;

#[derive(Component)]
struct TransientVfxPoolMarker;

#[derive(Resource, Default)]
struct EventFxPool {
    entities: Vec<Entity>,
    cursor: usize,
}

#[derive(Resource, Default)]
struct TransientVfxPool {
    entities: Vec<Entity>,
    cursor: usize,
}

type EventFxQuery<'w, 's> = Query<
    'w,
    's,
    (
        &'static mut Mesh3d,
        &'static mut MeshMaterial3d<StandardMaterial>,
        &'static mut Transform,
        &'static mut Visibility,
    ),
    (
        With<EventFxPoolMarker>,
        Without<TransientVfxPoolMarker>,
        Without<SproutVisualMarker>,
        Without<SproutHpBarRootMarker>,
        Without<SproutHpBarFillMarker>,
        Without<AbilityTokenEntityMarker>,
        Without<StickBugGlbMarker>,
    ),
>;

type TransientVfxQuery<'w, 's> = Query<
    'w,
    's,
    (
        &'static mut Mesh3d,
        &'static mut MeshMaterial3d<StandardMaterial>,
        &'static mut Transform,
        &'static mut Visibility,
    ),
    (With<TransientVfxPoolMarker>, Without<EventFxPoolMarker>),
>;

fn emit_event_fx(
    commands: &mut Commands,
    pool: &mut EventFxPool,
    fx_q: &mut EventFxQuery,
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
            EventFxPoolMarker,
            Mesh3d(mesh),
            MeshMaterial3d(mat),
            transform,
            Visibility::Inherited,
        ))
        .id();
    pool.entities.push(ent);
    pool.cursor = pool.entities.len();
}

fn emit_transient_vfx(
    commands: &mut Commands,
    pool: &mut TransientVfxPool,
    fx_q: &mut TransientVfxQuery,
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
            TransientVfxPoolMarker,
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
struct FloatingTextUiSlot(usize);

#[derive(Component)]
struct ScreenHoneyOrbUiSlot(usize);

#[derive(Component)]
struct ElectricFlashOverlayUi;

const MAX_FLOAT_UI_SLOTS: usize = 40;
const MAX_SCREEN_ORB_SLOTS: usize = 24;

fn spawn_float_ui_and_overlays(mut commands: Commands) {
    commands.spawn((
        ElectricFlashOverlayUi,
        Pickable::IGNORE,
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(0.0),
            top: Val::Px(0.0),
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            ..default()
        },
        BackgroundColor(Color::srgba(
            186.0 / 255.0,
            230.0 / 255.0,
            253.0 / 255.0,
            0.0,
        )),
        Visibility::Hidden,
    ));

    for idx in 0..MAX_SCREEN_ORB_SLOTS {
        commands.spawn((
            ScreenHoneyOrbUiSlot(idx),
            Pickable::IGNORE,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                top: Val::Px(0.0),
                width: Val::Px(10.0),
                height: Val::Px(10.0),
                border_radius: BorderRadius::all(Val::Px(5.0)),
                ..default()
            },
            BackgroundColor(THEME.ui.gold),
            Visibility::Hidden,
        ));
    }

    for idx in 0..MAX_FLOAT_UI_SLOTS {
        commands.spawn((
            FloatingTextUiSlot(idx),
            Pickable::IGNORE,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                top: Val::Px(0.0),
                ..default()
            },
            Text::new(""),
            TextFont {
                font_size: FontSize::Px(THEME.effects.routine_font_px),
                ..default()
            },
            TextColor(THEME.ui.cream_text),
            TextShadow {
                offset: Vec2::splat(THEME.scales.world_label_shadow_offset),
                color: THEME.effects.float_stroke,
            },
            Visibility::Hidden,
        ));
    }
}

fn resolve_float_y(existing: &[FloatingTextVfx], x: f64, base_y: f64, cam_y: f64) -> f64 {
    let mut y = base_y;
    for _pass in 0..3 {
        let mut shifted = false;
        for other in existing {
            if !other.active {
                continue;
            }
            if (other.x - x).abs() < 100.0 && (other.y - y).abs() < 26.0 {
                y -= 26.0;
                shifted = true;
            }
        }
        if !shifted {
            break;
        }
    }
    y.max(cam_y + 92.0)
}

fn push_or_merge_routine_text(
    fx: &mut EffectsStateResource,
    x: f64,
    y: f64,
    amount: f64,
    group_key: FloatGroupKey,
    color: Color,
    cam_y: f64,
    lang: AppLanguage,
) {
    let rounded = amount.round();
    if rounded <= 0.0 {
        return;
    }
    let honey_suffix = match lang {
        AppLanguage::Ru => " мёда",
        AppLanguage::En => " honey",
    };
    for existing in &mut fx.floating_texts {
        if existing.active
            && existing.priority == FloatingTextPriority::Routine
            && existing.group_key == group_key
            && existing.life > 0.15
        {
            existing.numeric_value += rounded;
            let val_i = existing.numeric_value.round() as i64;
            existing.text = if group_key == FloatGroupKey::Honey {
                format!("+{val_i}{honey_suffix}")
            } else {
                format!("+{val_i}")
            };
            existing.life = existing.max_life.min(existing.life + 0.35);
            existing.scale = (0.92 + (existing.numeric_value + 1.0).log10() * 0.12).min(1.25);
            existing.x = x;
            return;
        }
    }
    let resolved_y = resolve_float_y(&fx.floating_texts, x, y, cam_y);
    let val_i = rounded as i64;
    let text = if group_key == FloatGroupKey::Honey {
        format!("+{val_i}{honey_suffix}")
    } else {
        format!("+{val_i}")
    };
    let ft = FloatingTextVfx {
        active: true,
        x,
        y: resolved_y,
        vy: -34.0,
        text,
        color,
        life: 0.74,
        max_life: 0.74,
        scale: 0.95,
        priority: FloatingTextPriority::Routine,
        group_key,
        numeric_value: rounded,
    };
    if let Some(slot) = fx.floating_texts.iter_mut().find(|v| !v.active) {
        *slot = ft;
    } else if fx.floating_texts.len() < MAX_FLOAT_UI_SLOTS {
        fx.floating_texts.push(ft);
    }
}

/// Дренирует `PendingRenderEvents`, обновляет физику/время жизни VFX и бабочек.
fn sync_effects_drain_and_step_system(
    time: Res<Time>,
    sim: Res<SimEngineResource>,
    graphics: Res<GraphicsSettings>,
    mut pending: ResMut<PendingRenderEvents>,
    mut fx: ResMut<EffectsStateResource>,
) {
    let dt = time.delta_secs_f64().clamp(0.0, 0.1);
    let lang = sim.engine.save().resolved_language();
    let w = sim.engine.world();
    let zoom = w.camera_zoom.max(0.25);
    let view_w = w.width / zoom;
    let view_h = w.height / zoom;
    let spawn_ratio = graphics.particle_density.spawn_ratio().clamp(0.1, 1.0) as f64;

    if !fx.butterflies_seeded {
        fx.butterflies_seeded = true;
        let palette = THEME.effects.butterfly_colors;
        for i in 0..6usize {
            let rx = next_vfx_rand(&mut fx.prng);
            let ry = next_vfx_rand(&mut fx.prng);
            let rvy = next_vfx_rand(&mut fx.prng);
            fx.butterflies.push(ButterflyVfx {
                x: w.camera_x + rx * view_w,
                y: w.camera_y + ry * view_h,
                vx: (if i % 2 == 0 { 1.0 } else { -1.0 }) * (18.0 + ((i % 3) as f64) * 5.0),
                vy: (rvy - 0.5) * 14.0,
                wing_phase: (i as f64) * 1.4,
                color: palette[i % palette.len()],
            });
        }
    }

    for p in pending.particles.drain(..) {
        if spawn_ratio < 0.99 && next_vfx_rand(&mut fx.prng) > spawn_ratio {
            continue;
        }
        if let Some(slot) = fx.particles.iter_mut().find(|v| !v.active) {
            *slot = p;
        } else if fx.particles.len() < 180 {
            fx.particles.push(p);
        }
    }
    for sw in pending.shockwaves.drain(..) {
        if let Some(slot) = fx.shockwaves.iter_mut().find(|v| !v.active) {
            *slot = sw;
        } else if fx.shockwaves.len() < 16 {
            fx.shockwaves.push(sw);
        }
    }
    for arc in pending.lightning_arcs.drain(..) {
        if let Some(slot) = fx.lightning_arcs.iter_mut().find(|v| !v.active) {
            *slot = arc;
        } else if fx.lightning_arcs.len() < 16 {
            fx.lightning_arcs.push(arc);
        }
    }
    for sa in pending.swing_arcs.drain(..) {
        if let Some(slot) = fx.swing_arcs.iter_mut().find(|v| !v.active) {
            *slot = sa;
        } else if fx.swing_arcs.len() < 6 {
            fx.swing_arcs.push(sa);
        } else if let Some(oldest) = fx
            .swing_arcs
            .iter_mut()
            .min_by(|a, b| a.life.partial_cmp(&b.life).unwrap_or(std::cmp::Ordering::Equal))
        {
            *oldest = sa;
        }
    }
    for orb_pt in pending.honey_orbs.drain(..) {
        let sx = (orb_pt.x - w.camera_x) * zoom;
        let sy = (orb_pt.y - w.camera_y) * zoom;
        let jitter = (next_vfx_rand(&mut fx.prng) - 0.5) * 80.0;
        let gold_alt = next_vfx_rand(&mut fx.prng) < 0.5;
        let orb = FlyingOrbVfx {
            active: true,
            start_x: sx,
            start_y: sy,
            ctrl_x: (sx + 76.0) * 0.5 + jitter,
            ctrl_y: sy.min(44.0) - 50.0,
            target_x: 76.0,
            target_y: 38.0,
            progress: 0.0,
            duration: 0.5,
            color: if gold_alt {
                THEME.ui.amber_warm
            } else {
                THEME.ui.gold
            },
            radius: 5.0,
        };
        if let Some(slot) = fx.screen_honey_orbs.iter_mut().find(|v| !v.active) {
            *slot = orb;
        } else if fx.screen_honey_orbs.len() < MAX_SCREEN_ORB_SLOTS {
            fx.screen_honey_orbs.push(orb);
        }
    }
    for (start_pt, end_pt) in pending.hive_flow_orbs.drain(..) {
        let jx = (next_vfx_rand(&mut fx.prng) - 0.5) * 52.0;
        let gold_alt = next_vfx_rand(&mut fx.prng) < 0.4;
        let orb = HiveFlowOrbVfx {
            active: true,
            start_x: start_pt.x,
            start_y: start_pt.y,
            ctrl_x: (start_pt.x + end_pt.x) * 0.5 + jx,
            ctrl_y: start_pt.y.min(end_pt.y) - 42.0,
            target_x: end_pt.x,
            target_y: end_pt.y,
            progress: 0.0,
            duration: 0.38,
            color: if gold_alt {
                THEME.ui.amber
            } else {
                Color::srgb_u8(0xFD, 0xE0, 0x47)
            },
            radius: 4.6,
        };
        if let Some(slot) = fx.hive_flow_orbs.iter_mut().find(|v| !v.active) {
            *slot = orb;
        } else if fx.hive_flow_orbs.len() < 48 {
            fx.hive_flow_orbs.push(orb);
        }
    }

    let drained_texts: Vec<FloatingTextVfx> = pending.floating_texts.drain(..).collect();
    for ft in drained_texts {
        if ft.priority == FloatingTextPriority::Routine && ft.group_key != FloatGroupKey::None {
            push_or_merge_routine_text(
                &mut fx,
                ft.x,
                ft.y,
                ft.numeric_value,
                ft.group_key,
                ft.color,
                w.camera_y,
                lang,
            );
        } else {
            let clamped_x = ft.x.clamp(w.camera_x + 90.0, w.camera_x + view_w - 90.0);
            let resolved_y = resolve_float_y(&fx.floating_texts, clamped_x, ft.y, w.camera_y);
            let mut next = ft;
            next.x = clamped_x;
            next.y = resolved_y;
            if let Some(slot) = fx.floating_texts.iter_mut().find(|v| !v.active) {
                *slot = next;
            } else if fx.floating_texts.len() < MAX_FLOAT_UI_SLOTS {
                fx.floating_texts.push(next);
            }
        }
    }

    let min_x = w.camera_x - 80.0;
    let min_y = w.camera_y - 80.0;
    let span_x = view_w + 160.0;
    let span_y = view_h + 160.0;
    for bf in &mut fx.butterflies {
        bf.wing_phase += dt * 15.0;
        bf.x = wrap_coord(bf.x + bf.vx * dt, min_x, span_x);
        bf.y = wrap_coord(
            bf.y + bf.vy * dt + (w.elapsed_sec * 2.5 + bf.wing_phase * 0.2).sin() * 14.0 * dt,
            min_y,
            span_y,
        );
    }

    for p in &mut fx.particles {
        if !p.active {
            continue;
        }
        p.life -= dt;
        if p.life <= 0.0 {
            p.active = false;
            continue;
        }
        p.x += p.vx * dt;
        p.y += p.vy * dt;
        p.z_height = (p.z_height + p.vz * dt).max(0.0);
        p.vz -= p.gravity * dt;
        if p.z_height <= 0.01 && p.vz < 0.0 {
            p.vz = -p.vz * 0.4;
        }
    }
    for orb in &mut fx.screen_honey_orbs {
        if !orb.active {
            continue;
        }
        orb.progress += dt / orb.duration.max(0.05);
        if orb.progress >= 1.0 {
            orb.active = false;
        }
    }
    for ft in &mut fx.floating_texts {
        if !ft.active {
            continue;
        }
        ft.life -= dt;
        if ft.life <= 0.0 {
            ft.active = false;
            continue;
        }
        ft.y += ft.vy * dt;
    }
    for sw in &mut fx.shockwaves {
        if !sw.active {
            continue;
        }
        sw.life -= dt;
        if sw.life <= 0.0 {
            sw.active = false;
            continue;
        }
        let prog = 1.0 - sw.life / sw.max_life.max(0.01);
        sw.radius = 14.0 + (sw.max_radius - 14.0) * prog;
    }
    for arc in &mut fx.lightning_arcs {
        if !arc.active {
            continue;
        }
        arc.life -= dt;
        if arc.life <= 0.0 {
            arc.active = false;
        }
    }
    let mut arrived_orbs = Vec::new();
    for orb in &mut fx.hive_flow_orbs {
        if !orb.active {
            continue;
        }
        orb.progress += dt / orb.duration.max(0.05);
        if orb.progress >= 1.0 {
            orb.active = false;
            arrived_orbs.push((orb.target_x, orb.target_y));
        }
    }
    for (tx, ty) in arrived_orbs {
        for idx in 0..2 {
            let ang = (idx as f64) * std::f64::consts::PI + 0.5;
            let p = ParticleVfx {
                active: true,
                x: tx,
                y: ty,
                z_height: 12.0,
                vx: ang.cos() * 60.0,
                vy: ang.sin() * 60.0,
                vz: 45.0,
                size: 4.5,
                color: THEME.ui.amber_warm,
                life: 0.35,
                max_life: 0.35,
                gravity: 160.0,
            };
            if let Some(slot) = fx.particles.iter_mut().find(|v| !v.active) {
                *slot = p;
            } else if fx.particles.len() < 180 {
                fx.particles.push(p);
            }
        }
    }
    for sa in &mut fx.swing_arcs {
        if !sa.active {
            continue;
        }
        sa.life -= dt;
        if sa.life <= 0.0 {
            sa.active = false;
        }
    }

    pending.electric_flash_alpha = (pending.electric_flash_alpha - dt * 3.5).max(0.0);
    pending.backpack_pulse = (pending.backpack_pulse - dt * 3.5).max(0.0);
}

/// Синхронизирует только золотую стрелку к улью (индикатор зоны поражения палкой убран).
fn sync_tool_zone_and_hive_arrow_system(
    mut commands: Commands,
    sim: Res<SimEngineResource>,
    mut cache: ResMut<EffectsAssetCache>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut arrow_q: Query<
        (
            &mut Transform,
            &mut Visibility,
            &mut Mesh3d,
            &mut MeshMaterial3d<StandardMaterial>,
        ),
        With<HiveArrowEntityMarker>,
    >,
) {
    cache.ensure_shared(&mut meshes, &mut materials);
    let w = sim.engine.world();
    let catalog = sim.engine.catalog();

    let plaza = &catalog.constants.hive_plaza;
    let dx = plaza.pad_x - w.player_x;
    let dy = plaza.pad_y - w.player_y;
    let dist = dx.hypot(dy);
    let show_arrow = w.phase == GamePhase::Playing && dist >= 130.0;
    let angle = dy.atan2(dx);
    let pulse = 74.0 + (w.elapsed_sec * 7.0).sin() * 6.0;
    let ax = w.player_x + angle.cos() * pulse;
    let ay = w.player_y + angle.sin() * pulse;
    let arrow_tf = Transform::from_translation(sim_to_world_xz(ax, ay, 0.35))
        .with_rotation(Quat::from_rotation_y(-(angle as f32)));
    let arrow_vis = if show_arrow {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };

    if let Ok((mut atf, mut avis, mut amesh, mut amat)) = arrow_q.single_mut() {
        if amesh.0 != cache.mesh_hive_arrow {
            amesh.0 = cache.mesh_hive_arrow.clone();
            amat.0 = cache.mat_vtx_unlit.clone();
        }
        if *atf != arrow_tf {
            *atf = arrow_tf;
        }
        if *avis != arrow_vis {
            *avis = arrow_vis;
        }
    } else {
        commands.spawn((
            HiveArrowEntityMarker,
            Mesh3d(cache.mesh_hive_arrow.clone()),
            MeshMaterial3d(cache.mat_vtx_unlit.clone()),
            arrow_tf,
            arrow_vis,
        ));
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn sync_world_event_fx_entities_system(
    mut commands: Commands,
    sim: Res<SimEngineResource>,
    graphics: Res<GraphicsSettings>,
    asset_server: Option<Res<AssetServer>>,
    mut cache: ResMut<EffectsAssetCache>,
    mut pool: ResMut<EventFxPool>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut tokens_q: Query<
        (Entity, &AbilityTokenEntityMarker, &mut Transform),
        (
            Without<SproutVisualMarker>,
            Without<SproutHpBarRootMarker>,
            Without<SproutHpBarFillMarker>,
            Without<EventFxPoolMarker>,
            Without<TransientVfxPoolMarker>,
            Without<StickBugGlbMarker>,
        ),
    >,
    mut sprout_q: Query<
        (
            &mut SproutVisualMarker,
            &mut Mesh3d,
            &mut Transform,
            &mut Visibility,
        ),
        (
            Without<SproutHpBarRootMarker>,
            Without<SproutHpBarFillMarker>,
            Without<AbilityTokenEntityMarker>,
            Without<EventFxPoolMarker>,
            Without<TransientVfxPoolMarker>,
            Without<StickBugGlbMarker>,
        ),
    >,
    mut sprout_hp_root_q: Query<
        (&mut Transform, &mut Visibility),
        (
            With<SproutHpBarRootMarker>,
            Without<SproutHpBarFillMarker>,
            Without<SproutVisualMarker>,
            Without<AbilityTokenEntityMarker>,
            Without<EventFxPoolMarker>,
            Without<TransientVfxPoolMarker>,
            Without<StickBugGlbMarker>,
        ),
    >,
    mut sprout_hp_fill_q: Query<
        &mut Transform,
        (
            With<SproutHpBarFillMarker>,
            Without<SproutHpBarRootMarker>,
            Without<SproutVisualMarker>,
            Without<AbilityTokenEntityMarker>,
            Without<EventFxPoolMarker>,
            Without<TransientVfxPoolMarker>,
            Without<StickBugGlbMarker>,
        ),
    >,
    mut stick_bug_glb_q: Query<
        (&mut Transform, &mut Visibility),
        (
            With<StickBugGlbMarker>,
            Without<SproutVisualMarker>,
            Without<SproutHpBarRootMarker>,
            Without<SproutHpBarFillMarker>,
            Without<AbilityTokenEntityMarker>,
            Without<EventFxPoolMarker>,
            Without<TransientVfxPoolMarker>,
        ),
    >,
    mut pooled_fx_q: EventFxQuery,
) {
    cache.ensure_shared(&mut meshes, &mut materials);
    pool.cursor = 0;
    let w = sim.engine.world();
    let catalog = sim.engine.catalog();
    let cull_r = THEME.scales.render_cull_radius_sim * graphics.draw_distance.cull_multiplier();
    let view_min_x = w.player_x - cull_r;
    let view_max_x = w.player_x + cull_r;
    let view_min_y = w.player_y - cull_r;
    let view_max_y = w.player_y + cull_r;
    let zoom = w.camera_zoom.max(0.25);

    // 1) Жетоны способностей (AbilityTokens) с дедупликацией по ID и 3D-вращением вокруг Y
    let mut existing_tokens: HashMap<u64, Entity> = HashMap::new();
    for (ent, marker, mut tf) in &mut tokens_q {
        if let Some(tok) = sim.engine.tokens().tokens.iter().find(|t| t.id == marker.0) {
            if tok.x >= view_min_x
                && tok.x <= view_max_x
                && tok.y >= view_min_y
                && tok.y <= view_max_y
            {
                let hover = (tok.pulse.sin() * 4.5) as f32 * SIM_TO_WORLD;
                let spin = (w.elapsed_sec * 2.4 + tok.pulse * 0.5) as f32;
                let target_pos = sim_to_world_xz(tok.x, tok.y, 0.95 + hover);
                let target_rot = Quat::from_rotation_y(spin);
                if tf.translation != target_pos {
                    tf.translation = target_pos;
                }
                if tf.rotation != target_rot {
                    tf.rotation = target_rot;
                }
                existing_tokens.insert(tok.id, ent);
                continue;
            }
        }
        commands.entity(ent).despawn();
    }

    for tok in &sim.engine.tokens().tokens {
        if tok.x < view_min_x || tok.x > view_max_x || tok.y < view_min_y || tok.y > view_max_y
        {
            continue;
        }
        let t_color = parse_theme_color_or(&tok.color, THEME.effects.token_bg);
        let ring_pulse = (0.5 + 0.5 * (w.elapsed_sec * 4.2 + tok.pulse).sin()) as f32;
        let ring_rad = (20.0 + ring_pulse * 5.0) * SIM_TO_WORLD;
        let ring_mat = cache.get_emissive_material(
            &mut materials,
            t_color,
            0.44 + 0.28 * ring_pulse,
            0.75,
        );
        emit_event_fx(
            &mut commands,
            &mut pool,
            &mut pooled_fx_q,
            cache.mesh_ring_unit.clone(),
            ring_mat,
            Transform::from_translation(sim_to_world_xz(tok.x, tok.y, 0.04))
                .with_scale(Vec3::splat(ring_rad)),
        );
        if existing_tokens.contains_key(&tok.id) {
            continue;
        }
        let mesh_h = cache
            .token_mesh_cache
            .entry((tok.kind, color_hash_key(t_color)))
            .or_insert_with(|| meshes.add(build_ability_token_mesh(tok.kind, t_color)))
            .clone();
        let hover = (tok.pulse.sin() * 4.5) as f32 * SIM_TO_WORLD;
        let spin = (w.elapsed_sec * 2.4 + tok.pulse * 0.5) as f32;
        commands.spawn((
            AbilityTokenEntityMarker(tok.id),
            Mesh3d(mesh_h),
            MeshMaterial3d(cache.mat_vtx_unlit.clone()),
            Transform::from_translation(sim_to_world_xz(tok.x, tok.y, 0.95 + hover))
                .with_rotation(Quat::from_rotation_y(spin)),
        ));
    }

    // 2) Гигантский росток (Sprout) + 3.5x экранный билборд HP-бара над ним (pooled!)
    let events_ctrl = sim.engine.world_events();
    if let Some(sp) = &events_ctrl.active_sprout {
        let in_range = sp.x >= view_min_x - 160.0
            && sp.x <= view_max_x + 160.0
            && sp.y >= view_min_y - 160.0
            && sp.y <= view_max_y + 160.0;
        if in_range {
            if let Some(tier) = catalog.sprout_tier_by_id.get(&sp.tier_id) {
                let progress = (1.0 - sp.pollen_remaining / sp.pollen_max.max(1.0)).clamp(0.0, 1.0);
                let bucket = (progress * 4.0).round() as u8;
                let t_col = parse_theme_color_or(&tier.color, THEME.ui.emerald);
                let g_col = parse_theme_color_or(&tier.glow_color, THEME.ui.gold);
                let mesh_h = cache
                    .sprout_mesh_cache
                    .entry((sp.tier_id, bucket))
                    .or_insert_with(|| meshes.add(build_sprout_mesh(t_col, g_col, progress as f32)))
                    .clone();
                let pulse = (1.0 + (w.elapsed_sec * 4.5 + sp.pulse).sin() * 0.05 + sp.pop_hit * 0.22)
                    as f32
                    * (THEME.scales.sprout_scale_mult as f32);
                let sprout_tf = Transform::from_translation(sim_to_world_xz(sp.x, sp.y, 0.0))
                    .with_rotation(Quat::from_rotation_y((w.elapsed_sec * 0.8 + sp.pulse) as f32))
                    .with_scale(Vec3::splat(pulse));

                if let Ok((mut marker, mut mesh3d, mut tf, mut vis)) = sprout_q.single_mut() {
                    if marker.last_tier != sp.tier_id || marker.last_bucket != bucket {
                        marker.last_tier = sp.tier_id;
                        marker.last_bucket = bucket;
                        if mesh3d.0 != mesh_h {
                            mesh3d.0 = mesh_h;
                        }
                    }
                    if *tf != sprout_tf {
                        *tf = sprout_tf;
                    }
                    if *vis != Visibility::Inherited {
                        *vis = Visibility::Inherited;
                    }
                } else {
                    commands.spawn((
                        SproutVisualMarker {
                            last_tier: sp.tier_id,
                            last_bucket: bucket,
                        },
                        Mesh3d(mesh_h),
                        MeshMaterial3d(cache.mat_vtx_opaque.clone()),
                        sprout_tf,
                    ));
                }

                // Надголовый билборд HP/пыльцы ростка (3.5x от моб-бара)
                let remain_ratio = (sp.pollen_remaining / sp.pollen_max.max(1.0)).clamp(0.0, 1.0) as f32;
                let bar_y = 3.18 * (THEME.scales.sprout_scale_mult as f32) + 0.95;
                if let Ok((mut rtf, mut rvis)) = sprout_hp_root_q.single_mut() {
                    let target_pos = sim_to_world_xz(sp.x, sp.y, bar_y);
                    if rtf.translation != target_pos {
                        rtf.translation = target_pos;
                    }
                    if *rvis != Visibility::Inherited {
                        *rvis = Visibility::Inherited;
                    }
                    if let Ok(mut ftf) = sprout_hp_fill_q.single_mut() {
                        let sc = THEME.scales.sprout_hp_bar_scale;
                        let max_fill_w = 1.65 * sc * 0.96;
                        let cur_fill_w = (max_fill_w * remain_ratio).max(0.01);
                        let target_ox = -(max_fill_w - cur_fill_w) * 0.5;
                        if ftf.scale.x != cur_fill_w {
                            ftf.scale.x = cur_fill_w;
                        }
                        if ftf.translation.x != target_ox {
                            ftf.translation.x = target_ox;
                        }
                    }
                } else {
                    spawn_giant_sprout_hp_bar(
                        &mut commands,
                        &cache.mesh_unit_box,
                        &cache.mat_sprout_hp_bg,
                        &cache.mat_sprout_hp_fill,
                        &cache.mat_sprout_hp_border,
                    );
                }

                // Пулируемое напольное кольцо и 3 орбитальные искры вокруг активного Ростка
                let sp_ring_pulse = (0.5 + 0.5 * (w.elapsed_sec * 3.2 + sp.pulse).sin()) as f32;
                let sp_ring_r = (52.0 * (THEME.scales.sprout_scale_mult as f32 * 0.52))
                    * SIM_TO_WORLD
                    * (1.0 + 0.08 * sp_ring_pulse);
                let sp_ring_mat = cache.get_emissive_material(
                    &mut materials,
                    g_col,
                    0.40 + 0.25 * sp_ring_pulse,
                    0.85,
                );
                emit_event_fx(
                    &mut commands,
                    &mut pool,
                    &mut pooled_fx_q,
                    cache.mesh_ring_unit.clone(),
                    sp_ring_mat,
                    Transform::from_translation(sim_to_world_xz(sp.x, sp.y, 0.05))
                        .with_scale(Vec3::splat(sp_ring_r)),
                );
                let spark_a_mat = cache.get_emissive_material(&mut materials, g_col, 0.94, 1.25);
                let spark_b_mat = cache.get_emissive_material(
                    &mut materials,
                    THEME.effects.sprout_crystal_tip,
                    0.94,
                    1.25,
                );
                for idx in 0..3usize {
                    let ang = (w.elapsed_sec * 1.9 + sp.pulse) as f32
                        + (idx as f32) * std::f32::consts::TAU / 3.0;
                    let orbit_r = 34.0 * (THEME.scales.sprout_scale_mult as f32 * 0.45);
                    let sx = sp.x + (ang.cos() * orbit_r) as f64;
                    let sy = sp.y + (ang.sin() * orbit_r) as f64;
                    let sz = 1.45 + (ang * 1.5).sin() * 0.55;
                    let spark_mat = if idx % 2 == 0 {
                        spark_a_mat.clone()
                    } else {
                        spark_b_mat.clone()
                    };
                    let spark_sz = if idx == 0 { 5.2 } else { 4.0 } * SIM_TO_WORLD;
                    emit_event_fx(
                        &mut commands,
                        &mut pool,
                        &mut pooled_fx_q,
                        cache.mesh_sphere_unit.clone(),
                        spark_mat,
                        Transform::from_translation(sim_to_world_xz(sx, sy, sz))
                            .with_scale(Vec3::splat(spark_sz)),
                    );
                }
            }
        } else {
            for (_, _, _, mut vis) in &mut sprout_q {
                if *vis != Visibility::Hidden {
                    *vis = Visibility::Hidden;
                }
            }
            for (_, mut rvis) in &mut sprout_hp_root_q {
                if *rvis != Visibility::Hidden {
                    *rvis = Visibility::Hidden;
                }
            }
        }
    } else {
        for (_, _, _, mut vis) in &mut sprout_q {
            if *vis != Visibility::Hidden {
                *vis = Visibility::Hidden;
            }
        }
        for (_, mut rvis) in &mut sprout_hp_root_q {
            if *rvis != Visibility::Hidden {
                *rvis = Visibility::Hidden;
            }
        }
    }

    // 3) Пулированные мировые FX (телеграфы без генерации мешей в Update, события)
    if w.phase == GamePhase::Playing {
        for s in &sim.engine.mobs_and_bosses().telegraphs {
            if !s.active {
                continue;
            }
            let shape = s.shape.unwrap_or(TelegraphShape::Circle);
            let p = (s.progress / s.duration.max(0.05)).clamp(0.0, 1.0) as f32;
            let rad = (s.radius as f32) * SIM_TO_WORLD;
            let base_col = parse_theme_color_or(&s.color, THEME.effects.telegraph_ring);
            let fill_col = if s.is_wind {
                THEME.effects.telegraph_wind_fill
            } else {
                THEME.effects.telegraph_fill
            };
            let fill_mat = cache.get_unlit_material(&mut materials, fill_col, 0.28);
            let prog_mat = cache.get_unlit_material(&mut materials, base_col, 0.45);
            let ring_mat = cache.get_unlit_material(&mut materials, base_col, 0.88);

            match shape {
                TelegraphShape::Line => {
                    if let (Some(ex), Some(ey)) = (s.end_x, s.end_y) {
                        let dx = (ex - s.x) as f32 * SIM_TO_WORLD;
                        let dz = (ey - s.y) as f32 * SIM_TO_WORLD;
                        let len = dx.hypot(dz).max(1.0);
                        let lw = (s.width.unwrap_or(52.0) as f32) * SIM_TO_WORLD;
                        let ang = dz.atan2(dx);
                        let (sa, ca) = ang.sin_cos();
                        let prog_len = (len * p).max(0.4);
                        emit_event_fx(
                            &mut commands,
                            &mut pool,
                            &mut pooled_fx_q,
                            cache.mesh_unit_box.clone(),
                            fill_mat,
                            Transform::from_translation(
                                sim_to_world_xz(s.x, s.y, 0.025)
                                    + Vec3::new(ca * len * 0.5, 0.0, sa * len * 0.5),
                            )
                            .with_rotation(Quat::from_rotation_y(-ang))
                            .with_scale(Vec3::new(len, 0.02, lw)),
                        );
                        emit_event_fx(
                            &mut commands,
                            &mut pool,
                            &mut pooled_fx_q,
                            cache.mesh_unit_box.clone(),
                            prog_mat,
                            Transform::from_translation(
                                sim_to_world_xz(s.x, s.y, 0.035)
                                    + Vec3::new(ca * prog_len * 0.5, 0.0, sa * prog_len * 0.5),
                            )
                            .with_rotation(Quat::from_rotation_y(-ang))
                            .with_scale(Vec3::new(prog_len, 0.02, lw * 0.92)),
                        );
                    }
                }
                TelegraphShape::Cross => {
                    let arm = rad * 0.94;
                    let lw = 26.0 * SIM_TO_WORLD;
                    for rot in [std::f32::consts::FRAC_PI_4, -std::f32::consts::FRAC_PI_4] {
                        emit_event_fx(
                            &mut commands,
                            &mut pool,
                            &mut pooled_fx_q,
                            cache.mesh_unit_box.clone(),
                            fill_mat.clone(),
                            Transform::from_translation(sim_to_world_xz(s.x, s.y, 0.025))
                                .with_rotation(Quat::from_rotation_y(rot))
                                .with_scale(Vec3::new(arm * 2.0, 0.02, lw)),
                        );
                        emit_event_fx(
                            &mut commands,
                            &mut pool,
                            &mut pooled_fx_q,
                            cache.mesh_unit_box.clone(),
                            prog_mat.clone(),
                            Transform::from_translation(sim_to_world_xz(s.x, s.y, 0.035))
                                .with_rotation(Quat::from_rotation_y(rot))
                                .with_scale(Vec3::new((arm * 2.0 * p).max(0.4), 0.02, lw * 0.9)),
                        );
                    }
                    let outer_ring_mat =
                        cache.get_unlit_material(&mut materials, THEME.effects.telegraph_ring, 0.85);
                    emit_event_fx(
                        &mut commands,
                        &mut pool,
                        &mut pooled_fx_q,
                        cache.mesh_ring_unit.clone(),
                        outer_ring_mat,
                        Transform::from_translation(sim_to_world_xz(s.x, s.y, 0.03))
                            .with_scale(Vec3::splat(rad.max(0.2))),
                    );
                }
                TelegraphShape::Ring => {
                    let cur_r = (rad * p).max(0.4);
                    emit_event_fx(
                        &mut commands,
                        &mut pool,
                        &mut pooled_fx_q,
                        cache.mesh_ring_unit.clone(),
                        ring_mat.clone(),
                        Transform::from_translation(sim_to_world_xz(s.x, s.y, 0.025))
                            .with_scale(Vec3::splat(rad.max(0.2))),
                    );
                    emit_event_fx(
                        &mut commands,
                        &mut pool,
                        &mut pooled_fx_q,
                        cache.mesh_ring_unit.clone(),
                        prog_mat,
                        Transform::from_translation(sim_to_world_xz(s.x, s.y, 0.04))
                            .with_scale(Vec3::splat(cur_r)),
                    );
                }
                TelegraphShape::Circle => {
                    let cur_r = (rad * p).max(0.2);
                    emit_event_fx(
                        &mut commands,
                        &mut pool,
                        &mut pooled_fx_q,
                        cache.mesh_disc_unit.clone(),
                        fill_mat,
                        Transform::from_translation(sim_to_world_xz(s.x, s.y, 0.025))
                            .with_scale(Vec3::new(rad.max(0.2), 1.0, rad.max(0.2))),
                    );
                    emit_event_fx(
                        &mut commands,
                        &mut pool,
                        &mut pooled_fx_q,
                        cache.mesh_disc_unit.clone(),
                        prog_mat,
                        Transform::from_translation(sim_to_world_xz(s.x, s.y, 0.035))
                            .with_scale(Vec3::new(cur_r, 1.0, cur_r)),
                    );
                    emit_event_fx(
                        &mut commands,
                        &mut pool,
                        &mut pooled_fx_q,
                        cache.mesh_ring_unit.clone(),
                        ring_mat,
                        Transform::from_translation(sim_to_world_xz(s.x, s.y, 0.04))
                            .with_scale(Vec3::splat(rad.max(0.2))),
                    );
                }
            }
        }
    }

    for drop in &events_ctrl.honey_drops {
        if drop.x < view_min_x || drop.x > view_max_x || drop.y < view_min_y || drop.y > view_max_y {
            continue;
        }
        let height_y = ((1.0 - drop.fall_progress) * 140.0
            + if drop.fall_progress >= 1.0 {
                drop.pulse.sin() * 3.5 + 16.0
            } else {
                0.0
            }) as f32
            * SIM_TO_WORLD;
        emit_event_fx(
            &mut commands,
            &mut pool,
            &mut pooled_fx_q,
            cache.mesh_honey_drop.clone(),
            cache.mat_vtx_opaque.clone(),
            Transform::from_translation(sim_to_world_xz(drop.x, drop.y, height_y.max(0.3)))
                .with_rotation(Quat::from_rotation_y((w.elapsed_sec * 2.5 + drop.pulse) as f32)),
        );
    }
    if events_ctrl.honeystorm_remaining_sec > 0.0 {
        let span_x = w.width / zoom;
        let span_y = w.height / zoom;
        let streak_count = ((18.0 * graphics.particle_density.spawn_ratio()).round() as usize).max(1);
        for i in 0..streak_count {
            let rx = w.camera_x + ((i as f64 * 197.0 + w.elapsed_sec * 120.0).rem_euclid(span_x.max(100.0)));
            let ry = w.camera_y + ((i as f64 * 251.0 + w.elapsed_sec * 460.0).rem_euclid(span_y.max(100.0)));
            emit_event_fx(
                &mut commands,
                &mut pool,
                &mut pooled_fx_q,
                cache.mesh_unit_box.clone(),
                cache.mat_honeystorm_streak.clone(),
                Transform::from_translation(sim_to_world_xz(rx, ry, 2.2))
                    .with_scale(Vec3::new(0.08, 1.1, 0.08))
                    .with_rotation(Quat::from_rotation_z(0.28)),
            );
        }
    }

    let mut has_shield = false;
    for t in &events_ctrl.stick_totems {
        if t.hp <= 0.0 {
            continue;
        }
        has_shield = true;
        if t.x < view_min_x || t.x > view_max_x || t.y < view_min_y || t.y > view_max_y {
            continue;
        }
        let mesh_h = if t.hit_flash > 0.0 {
            cache.mesh_totem_flash.clone()
        } else {
            cache.mesh_totem_normal.clone()
        };
        let totem_yaw = ((w.player_x - t.x) as f32).atan2((w.player_y - t.y) as f32);
        emit_event_fx(
            &mut commands,
            &mut pool,
            &mut pooled_fx_q,
            mesh_h,
            cache.mat_vtx_opaque.clone(),
            Transform::from_translation(sim_to_world_xz(t.x, t.y, 0.0))
                .with_rotation(Quat::from_rotation_y(totem_yaw)),
        );
    }
    let mut stick_bug_drawn = false;
    if let Some(sb) = &events_ctrl.stick_bug {
        if sb.active
            && sb.x >= view_min_x - 80.0
            && sb.x <= view_max_x + 80.0
            && sb.y >= view_min_y - 80.0
            && sb.y <= view_max_y + 80.0
        {
            stick_bug_drawn = true;
            let sway = (w.elapsed_sec * 5.0).sin() as f32 * 0.08;
            let sb_yaw = ((w.player_x - sb.x) as f32).atan2((w.player_y - sb.y) as f32);
            let sb_tf = Transform::from_translation(sim_to_world_xz(sb.x, sb.y, 0.0))
                .with_rotation(Quat::from_rotation_y(sb_yaw) * Quat::from_rotation_z(sway))
                .with_scale(Vec3::splat(if sb.hit_flash > 0.0 { 1.07 } else { 1.0 }));
            if let Some(server) = asset_server.as_deref() {
                if let Ok((mut stf, mut svis)) = stick_bug_glb_q.single_mut() {
                    if *stf != sb_tf {
                        *stf = sb_tf;
                    }
                    if *svis != Visibility::Inherited {
                        *svis = Visibility::Inherited;
                    }
                } else {
                    commands.spawn((
                        StickBugGlbMarker,
                        WorldAssetRoot(
                            server.load(GltfAssetLabel::Scene(0).from_asset(STICK_BUG_MODEL_PATH)),
                        ),
                        sb_tf,
                        Visibility::Inherited,
                    ));
                }
                if has_shield {
                    let shield_mat = cache.get_unlit_material(
                        &mut materials,
                        Color::srgb_u8(132, 204, 22),
                        0.72,
                    );
                    emit_event_fx(
                        &mut commands,
                        &mut pool,
                        &mut pooled_fx_q,
                        cache.mesh_ring_unit.clone(),
                        shield_mat,
                        Transform::from_translation(sim_to_world_xz(sb.x, sb.y, 0.06))
                            .with_scale(Vec3::splat(45.0 * SIM_TO_WORLD)),
                    );
                }
                if sb.hit_flash > 0.0 {
                    let flash_mat = cache.get_unlit_material(
                        &mut materials,
                        THEME.characters.mob_hit_flash,
                        0.78,
                    );
                    emit_event_fx(
                        &mut commands,
                        &mut pool,
                        &mut pooled_fx_q,
                        cache.mesh_ring_unit.clone(),
                        flash_mat,
                        Transform::from_translation(sim_to_world_xz(sb.x, sb.y, 0.12))
                            .with_scale(Vec3::splat(38.0 * SIM_TO_WORLD)),
                    );
                }
            } else {
                let mesh_h = if sb.hit_flash > 0.0 {
                    cache.mesh_stick_flash.clone()
                } else if has_shield {
                    cache.mesh_stick_shield.clone()
                } else {
                    cache.mesh_stick_normal.clone()
                };
                emit_event_fx(
                    &mut commands,
                    &mut pool,
                    &mut pooled_fx_q,
                    mesh_h,
                    cache.mat_vtx_opaque.clone(),
                    sb_tf,
                );
            }
        }
    }
    if !stick_bug_drawn && asset_server.is_some() {
        for (_, mut svis) in &mut stick_bug_glb_q {
            if *svis != Visibility::Hidden {
                *svis = Visibility::Hidden;
            }
        }
    }

    for m in &events_ctrl.meteors {
        if m.x < view_min_x - 80.0
            || m.x > view_max_x + 80.0
            || m.y < view_min_y - 80.0
            || m.y > view_max_y + 80.0
        {
            continue;
        }
        if !m.landed {
            let p = m.fall_progress.clamp(0.0, 1.0) as f32;
            let rad = (m.radius as f32) * SIM_TO_WORLD;
            emit_event_fx(
                &mut commands,
                &mut pool,
                &mut pooled_fx_q,
                cache.mesh_ring_unit.clone(),
                cache.mat_vtx_transparent.clone(),
                Transform::from_translation(sim_to_world_xz(m.x, m.y, 0.02))
                    .with_scale(Vec3::splat(rad * (0.35 + p * 0.65))),
            );
            let drop_x = m.x + (1.0 - p as f64) * 60.0;
            let drop_h = ((1.0 - p) * 260.0) * SIM_TO_WORLD + 0.6;
            emit_event_fx(
                &mut commands,
                &mut pool,
                &mut pooled_fx_q,
                cache.mesh_meteor_fly.clone(),
                cache.mat_vtx_opaque.clone(),
                Transform::from_translation(sim_to_world_xz(drop_x, m.y, drop_h)),
            );
        } else {
            let bob = ((w.elapsed_sec * 5.0 + m.pulse).sin() * 3.0 + 18.0) as f32 * SIM_TO_WORLD;
            emit_event_fx(
                &mut commands,
                &mut pool,
                &mut pooled_fx_q,
                cache.mesh_meteor_landed.clone(),
                cache.mat_vtx_opaque.clone(),
                Transform::from_translation(sim_to_world_xz(m.x, m.y, bob))
                    .with_rotation(Quat::from_rotation_y((w.elapsed_sec * 2.2) as f32)),
            );
        }
    }

    for gd in &events_ctrl.gumdrops {
        if gd.x < view_min_x || gd.x > view_max_x || gd.y < view_min_y || gd.y > view_max_y {
            continue;
        }
        let col = parse_theme_color_or(&gd.color, THEME.effects.gumdrop_palette[0]);
        let gd_mesh = cache
            .gumdrop_mesh_cache
            .entry(color_hash_key(col))
            .or_insert_with(|| meshes.add(build_gumdrop_mesh(col)))
            .clone();
        let fall_y = ((1.0 - gd.fall_progress.min(1.0)) * 130.0) as f32 * SIM_TO_WORLD;
        emit_event_fx(
            &mut commands,
            &mut pool,
            &mut pooled_fx_q,
            gd_mesh,
            cache.mat_vtx_opaque.clone(),
            Transform::from_translation(sim_to_world_xz(gd.x, gd.y, fall_y.max(0.05)))
                .with_rotation(Quat::from_rotation_y((w.elapsed_sec * 2.2 + gd.pulse) as f32)),
        );
    }

    for &ent in pool.entities.iter().skip(pool.cursor) {
        if let Ok((_, _, _, mut vis)) = pooled_fx_q.get_mut(ent) {
            if *vis != Visibility::Hidden {
                *vis = Visibility::Hidden;
            }
        }
    }

    let _ = CombatAiState::Patrol;
}

fn sync_transient_vfx_meshes_system(
    mut commands: Commands,
    fx: Res<EffectsStateResource>,
    mut cache: ResMut<EffectsAssetCache>,
    mut pool: ResMut<TransientVfxPool>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut pooled_fx_q: TransientVfxQuery,
) {
    cache.ensure_shared(&mut meshes, &mut materials);
    pool.cursor = 0;

    for bf in &fx.butterflies {
        let flap = (bf.wing_phase.sin().abs() as f32).clamp(0.2, 1.0);
        let mat = cache.get_unlit_material(&mut materials, bf.color, 1.0);
        let bf_yaw = (bf.vx as f32).atan2(bf.vy as f32);
        emit_transient_vfx(
            &mut commands,
            &mut pool,
            &mut pooled_fx_q,
            cache.mesh_butterfly_open.clone(),
            mat,
            Transform::from_translation(sim_to_world_xz(bf.x, bf.y, 1.35))
                .with_rotation(Quat::from_rotation_y(bf_yaw))
                .with_scale(Vec3::new(flap.max(0.35), 1.0, 1.0)),
        );
    }

    for p in &fx.particles {
        if !p.active {
            continue;
        }
        let alpha = (p.life / p.max_life.max(0.01)).clamp(0.0, 1.0) as f32;
        let mat = cache.get_unlit_material(&mut materials, p.color, alpha);
        let r = (p.size as f32 * 0.55) * SIM_TO_WORLD;
        emit_transient_vfx(
            &mut commands,
            &mut pool,
            &mut pooled_fx_q,
            cache.mesh_sphere_unit.clone(),
            mat,
            Transform::from_translation(sim_to_world_xz(
                p.x,
                p.y,
                (p.z_height as f32) * SIM_TO_WORLD + 0.15,
            ))
            .with_scale(Vec3::splat(r)),
        );
    }

    for sw in &fx.shockwaves {
        if !sw.active {
            continue;
        }
        let alpha = ((sw.life / sw.max_life.max(0.01)) * 0.85).clamp(0.0, 1.0) as f32;
        let mat = cache.get_unlit_material(&mut materials, sw.color, alpha);
        let rad = (sw.radius as f32) * SIM_TO_WORLD;
        emit_transient_vfx(
            &mut commands,
            &mut pool,
            &mut pooled_fx_q,
            cache.mesh_ring_unit.clone(),
            mat,
            Transform::from_translation(sim_to_world_xz(sw.x, sw.y, 0.04))
                .with_scale(Vec3::splat(rad.max(0.2))),
        );
    }

    for sa in &fx.swing_arcs {
        if !sa.active {
            continue;
        }
        let p = (1.0 - sa.life / sa.max_life.max(0.01)).clamp(0.0, 1.0) as f32;
        let ease = 1.0 - (1.0 - p).powi(2);
        let alpha = (1.0 - p).powf(0.85) * 0.84;
        let cur_r = (sa.radius as f32) * (0.58 + ease * 0.42) * SIM_TO_WORLD;
        let mat = cache.get_unlit_material(&mut materials, sa.color, alpha);
        if matches!(
            sa.shape,
            ToolZoneShape::MagnetCircle | ToolZoneShape::PulseRing
        ) {
            emit_transient_vfx(
                &mut commands,
                &mut pool,
                &mut pooled_fx_q,
                cache.mesh_ring_unit.clone(),
                mat,
                Transform::from_translation(sim_to_world_xz(sa.x, sa.y, 0.18))
                    .with_scale(Vec3::splat(cur_r.max(0.2))),
            );
        } else {
            let arc_mesh = if sa.arc_deg <= 65.0 {
                cache.mesh_swing_arc_narrow.clone()
            } else if sa.arc_deg <= 125.0 {
                cache.mesh_swing_arc_mid.clone()
            } else {
                cache.mesh_swing_arc_wide.clone()
            };
            emit_transient_vfx(
                &mut commands,
                &mut pool,
                &mut pooled_fx_q,
                arc_mesh,
                mat,
                Transform::from_translation(sim_to_world_xz(sa.x, sa.y, 0.0))
                    .with_rotation(Quat::from_rotation_y(-(sa.look_angle as f32)))
                    .with_scale(Vec3::new(cur_r.max(0.2), 1.0, cur_r.max(0.2))),
            );
        }
    }

    for arc in &fx.lightning_arcs {
        if !arc.active || arc.points.len() < 2 {
            continue;
        }
        let alpha = (arc.life / arc.max_life.max(0.01)).clamp(0.0, 1.0) as f32;
        let mat = cache.get_emissive_material(&mut materials, arc.color, alpha, 2.0);
        for pair in arc.points.windows(2) {
            let a = sim_to_world_xz(pair[0].x, pair[0].y, 0.65);
            let b = sim_to_world_xz(pair[1].x, pair[1].y, 0.65);
            let mid = (a + b) * 0.5;
            let len = a.distance(b).max(0.05);
            let ang = (b.z - a.z).atan2(b.x - a.x);
            emit_transient_vfx(
                &mut commands,
                &mut pool,
                &mut pooled_fx_q,
                cache.mesh_unit_box.clone(),
                mat.clone(),
                Transform::from_translation(mid)
                    .with_rotation(Quat::from_rotation_y(-ang))
                    .with_scale(Vec3::new(len, 0.16, 0.16)),
            );
        }
    }

    for orb in &fx.hive_flow_orbs {
        if !orb.active {
            continue;
        }
        let pos_2d = bezier_quadratic_2d(
            Vec2::new(orb.start_x as f32, orb.start_y as f32),
            Vec2::new(orb.ctrl_x as f32, orb.ctrl_y as f32),
            Vec2::new(orb.target_x as f32, orb.target_y as f32),
            orb.progress.clamp(0.0, 1.0) as f32,
        );
        let mat = cache.get_emissive_material(&mut materials, orb.color, 1.0, 1.4);
        emit_transient_vfx(
            &mut commands,
            &mut pool,
            &mut pooled_fx_q,
            cache.mesh_sphere_unit.clone(),
            mat,
            Transform::from_translation(Vec3::new(
                pos_2d.x * SIM_TO_WORLD,
                0.95 + (orb.progress as f32 * std::f32::consts::PI).sin() * 1.1,
                pos_2d.y * SIM_TO_WORLD,
            ))
            .with_scale(Vec3::splat((orb.radius as f32) * SIM_TO_WORLD * 1.4)),
        );
    }

    for &ent in pool.entities.iter().skip(pool.cursor) {
        if let Ok((_, _, _, mut vis)) = pooled_fx_q.get_mut(ent) {
            if *vis != Visibility::Hidden {
                *vis = Visibility::Hidden;
            }
        }
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn sync_floating_text_and_flash_ui_system(
    fx: Res<EffectsStateResource>,
    pending: Res<PendingRenderEvents>,
    cam_q: Query<(&Camera, &GlobalTransform), With<MainWorldCameraMarker>>,
    mut flash_q: Query<
        (&mut BackgroundColor, &mut Visibility),
        (
            With<ElectricFlashOverlayUi>,
            Without<FloatingTextUiSlot>,
            Without<ScreenHoneyOrbUiSlot>,
        ),
    >,
    mut orb_ui_q: Query<
        (
            &ScreenHoneyOrbUiSlot,
            &mut Node,
            &mut BackgroundColor,
            &mut Visibility,
        ),
        (
            Without<ElectricFlashOverlayUi>,
            Without<FloatingTextUiSlot>,
        ),
    >,
    mut float_ui_q: Query<
        (
            &FloatingTextUiSlot,
            &mut Node,
            &mut Text,
            &mut TextFont,
            &mut TextColor,
            &mut TextShadow,
            &mut Visibility,
        ),
        (
            Without<ElectricFlashOverlayUi>,
            Without<ScreenHoneyOrbUiSlot>,
        ),
    >,
) {
    if let Ok((mut bg, mut vis)) = flash_q.single_mut() {
        let a = (pending.electric_flash_alpha * 0.28).clamp(0.0, 0.45) as f32;
        if a > 0.008 {
            let (r, g, b) = THEME.effects.electric_flash_rgb;
            let target_bg = Color::srgba(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0, a);
            if bg.0 != target_bg {
                bg.0 = target_bg;
            }
            if *vis != Visibility::Inherited {
                *vis = Visibility::Inherited;
            }
        } else if *vis != Visibility::Hidden {
            *vis = Visibility::Hidden;
        }
    }

    for (slot, mut node, mut bg, mut vis) in &mut orb_ui_q {
        if let Some(orb) = fx.screen_honey_orbs.get(slot.0).filter(|o| o.active) {
            let pos = bezier_quadratic_2d(
                Vec2::new(orb.start_x as f32, orb.start_y as f32),
                Vec2::new(orb.ctrl_x as f32, orb.ctrl_y as f32),
                Vec2::new(orb.target_x as f32, orb.target_y as f32),
                orb.progress.clamp(0.0, 1.0) as f32,
            );
            let left = Val::Px(pos.x);
            let top = Val::Px(pos.y);
            if node.left != left {
                node.left = left;
            }
            if node.top != top {
                node.top = top;
            }
            if bg.0 != orb.color {
                bg.0 = orb.color;
            }
            if *vis != Visibility::Inherited {
                *vis = Visibility::Inherited;
            }
        } else if *vis != Visibility::Hidden {
            *vis = Visibility::Hidden;
        }
    }

    let cam = cam_q.single().ok();
    for (slot, mut node, mut text, mut font, mut color, mut shadow, mut vis) in &mut float_ui_q {
        let Some((camera, cam_tf)) = cam else {
            if *vis != Visibility::Hidden {
                *vis = Visibility::Hidden;
            }
            continue;
        };
        let Some(ft) = fx.floating_texts.get(slot.0).filter(|f| f.active) else {
            if *vis != Visibility::Hidden {
                *vis = Visibility::Hidden;
            }
            continue;
        };
        let world_pos = sim_to_world_xz(ft.x, ft.y, 1.45);
        if let Ok(vp) = camera.world_to_viewport(cam_tf, world_pos) {
            let life_ratio = (ft.life / ft.max_life.max(0.01)).clamp(0.0, 1.0) as f32;
            let alpha = if life_ratio < 0.25 {
                life_ratio / 0.25
            } else {
                1.0
            };
            let base_px = if ft.priority == FloatingTextPriority::Crit {
                THEME.effects.crit_font_px
            } else {
                THEME.effects.routine_font_px
            };
            let left = Val::Px(vp.x - 24.0);
            let top = Val::Px(vp.y - 12.0);
            if node.left != left {
                node.left = left;
            }
            if node.top != top {
                node.top = top;
            }
            let safe = normalize_vfx_text(&ft.text);
            if **text != safe {
                **text = safe;
            }
            let target_font = FontSize::Px((base_px * (ft.scale as f32)).clamp(11.0, 32.0));
            if font.font_size != target_font {
                font.font_size = target_font;
            }
            let target_col = ft.color.with_alpha(alpha);
            if color.0 != target_col {
                color.0 = target_col;
            }
            let target_shadow = THEME.effects.float_stroke.with_alpha(alpha * 0.92);
            if shadow.color != target_shadow {
                shadow.color = target_shadow;
            }
            if *vis != Visibility::Inherited {
                *vis = Visibility::Inherited;
            }
        } else if *vis != Visibility::Hidden {
            *vis = Visibility::Hidden;
        }
    }
}

/// Bevy-плагин рендера всех эффектов поля, жетонов, ростков, телеграфов и мировых событий (`GAME-RENDER-EFFECTS`).
pub struct EffectsRenderPlugin;

impl Plugin for EffectsRenderPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<EffectsStateResource>()
            .init_resource::<EffectsAssetCache>()
            .init_resource::<EventFxPool>()
            .init_resource::<TransientVfxPool>()
            .add_systems(Startup, spawn_float_ui_and_overlays)
            .add_systems(
                Update,
                (
                    sync_effects_drain_and_step_system,
                    sync_tool_zone_and_hive_arrow_system,
                    sync_world_event_fx_entities_system,
                    sync_transient_vfx_meshes_system,
                )
                    .chain()
                    .in_set(GameUpdateSet::Render),
            )
            .add_systems(
                PostUpdate,
                sync_floating_text_and_flash_ui_system
                    .after(bevy::transform::TransformSystems::Propagate),
            );
    }
}

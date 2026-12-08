//! Основной цикл Bevy `0.20.1`: связь ввода, камеры, 3D-рендера, аудио и полного `bevy_ui`
//! с детерминированной симуляцией `roymed_core::engine::SwarmSimulationEngine`.

use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll};
use bevy::pbr::{DistanceFog, FogFalloff};
use bevy::picking::hover::Hovered;
use bevy::post_process::bloom::Bloom;
use bevy::prelude::*;
#[cfg(target_os = "windows")]
use bevy::render::settings::Backends;
use bevy::render::settings::{PowerPreference, RenderCreation, WgpuSettings};
use bevy::render::view::Tonemapping;
use bevy::render::RenderPlugin;
use bevy::ui::Pressed;
use bevy::ui_widgets::Button as UiButton;
use bevy::window::{PresentMode, PrimaryWindow, WindowResolution};
use roymed_core::engine::{SimEvent, SwarmSimulationEngine};
use roymed_core::logic::apply_memory_match_completion;
use roymed_core::types::{
    BossKind, EntityInspectKind, GamePhase, HudSnapshot, MobKind, WorldPoint,
};
use roymed_core::{global_catalog, CoreResult};

use crate::audio::{play_sim_sound, GameAudioPlugin, SoundBank, SoundEngineState};
use crate::font::GameFontPlugin;
use crate::i18n::{format_num_ui, pick, window_title};
use crate::render::{
    sim_to_world_xz, sync_billboards_to_camera, world_xz_to_sim, CharactersRenderPlugin,
    EffectsRenderPlugin, EntityHotspotRegistry, FloatingTextPriority, FloatingTextVfx,
    FlowerRenderPlugin, GameUpdateSet, LightningArcVfx, MainWorldCameraMarker, ParticleVfx,
    ShockwaveVfx, SkyPlugin, StudioPortraitsPlugin, SwingArcVfx, WorldRenderPlugin, SIM_TO_WORLD,
};
use crate::theme::{parse_theme_color_or, GraphicsSettings, MsaaTier, ShadowQuality, THEME};
use crate::ui::artwork::UiArtworkPlugin;
use crate::ui::common::{load_save_from_disk, now_epoch_ms, read_save_from_clipboard, UiPalette};
use crate::ui::{
    apply_imported_save_json_text, ActiveBannerToast, GameUiPlugin, UiDrawerPanel, UiState,
    WorkshopTab,
};

const BASE_CAM_HEIGHT: f32 = 38.0;
const BASE_CAM_Z_BACK: f32 = 25.0;

#[derive(Resource)]
pub struct SimEngineResource {
    pub engine: SwarmSimulationEngine,
}

#[derive(Resource, Default, Clone)]
pub struct HudSnapshotState {
    pub latest: Option<HudSnapshot>,
    pub dirty: bool,
}

#[derive(Resource, Default)]
pub struct PendingRenderEvents {
    pub particles: Vec<ParticleVfx>,
    pub shockwaves: Vec<ShockwaveVfx>,
    pub lightning_arcs: Vec<LightningArcVfx>,
    pub swing_arcs: Vec<SwingArcVfx>,
    pub floating_texts: Vec<FloatingTextVfx>,
    pub honey_orbs: Vec<WorldPoint>,
    pub hive_flow_orbs: Vec<(WorldPoint, WorldPoint)>,
    pub electric_flash_alpha: f64,
    pub backpack_pulse: f64,
}

#[derive(Resource, Clone, Copy, Debug)]
pub struct RobloxControlsState {
    pub shift_lock: bool,
    pub auto_swing: bool,
    pub hero_yaw: f32,
}

impl Default for RobloxControlsState {
    fn default() -> Self {
        Self {
            shift_lock: false,
            auto_swing: false,
            hero_yaw: std::f32::consts::PI,
        }
    }
}

#[derive(Component)]
struct MainCameraRig;

fn parse_inspect_kind(kind_label: &str, is_boss: bool) -> Option<EntityInspectKind> {
    if is_boss {
        let boss = match kind_label {
            "KingBeetle" => BossKind::KingBeetle,
            "TunnelGolem" => BossKind::TunnelGolem,
            "StumpSnail" => BossKind::StumpSnail,
            "CoconutCrab" => BossKind::CoconutCrab,
            "MondoChick" => BossKind::MondoChick,
            _ => return None,
        };
        Some(EntityInspectKind::Boss(boss))
    } else {
        let mob = match kind_label {
            "Ladybug" => MobKind::Ladybug,
            "RhinoBeetle" => MobKind::RhinoBeetle,
            "Spider" => MobKind::Spider,
            "Scorpion" => MobKind::Scorpion,
            "Werewolf" => MobKind::Werewolf,
            "Mantis" => MobKind::Mantis,
            "Ant" => MobKind::Ant,
            "CaveMonster" => MobKind::CaveMonster,
            "MiniCrab" => MobKind::MiniCrab,
            _ => return None,
        };
        Some(EntityInspectKind::Mob(mob))
    }
}

/// Запускает Bevy 3D приложение с подключённым ядром `roymed_core` и полным `bevy_ui`.
pub fn run() -> CoreResult<()> {
    let catalog = global_catalog()?.clone();
    let now_ms = now_epoch_ms();
    let (loaded_save, has_saved_progress, offline_summary) = load_save_from_disk(&catalog, now_ms);
    let initial_muted = loaded_save.muted;
    let initial_lang = loaded_save.resolved_language();
    let mut engine = SwarmSimulationEngine::with_catalog(catalog, loaded_save, 1337, now_ms);
    engine.set_phase(GamePhase::Playing);
    engine.resize(1280.0, 720.0);
    engine.set_world_colliders(crate::render::world::build_world_colliders(engine.catalog()));
    engine.emit_hud_snapshot();

    let initial_hud = engine.latest_hud_snapshot().cloned();
    let mut sound_state = SoundEngineState::default();
    sound_state.set_muted(initial_muted);

    let ui_state = UiState {
        has_saved_progress,
        offline_summary,
        ..default()
    };

    #[cfg(target_os = "windows")]
    if std::env::var_os("DISABLE_LAYER_AMD_SWITCHABLE_GRAPHICS_1").is_none() {
        // Избегаем VK_INCOMPLETE в Vulkan loader на гибридных ноутбуках AMD + NVIDIA.
        std::env::set_var("DISABLE_LAYER_AMD_SWITCHABLE_GRAPHICS_1", "1");
    }

    let preferred_backends = {
        #[cfg(target_os = "windows")]
        {
            if std::env::var_os("WGPU_BACKEND").is_none() {
                // Предпочитаем Vulkan по умолчанию на Windows, чтобы избежать DX12 ResizeBuffers (0x887A0001).
                Some(Backends::VULKAN)
            } else {
                None
            }
        }
        #[cfg(not(target_os = "windows"))]
        {
            None
        }
    };

    App::new()
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: window_title(initial_lang).to_string(),
                        resolution: WindowResolution::new(1280, 720),
                        ..default()
                    }),
                    ..default()
                })
                .set(RenderPlugin {
                    render_creation: RenderCreation::Automatic(Box::new(WgpuSettings {
                        backends: preferred_backends,
                        power_preference: PowerPreference::HighPerformance,
                        ..default()
                    })),
                    ..default()
                }),
        )
        .add_plugins((
            GameFontPlugin,
            GameAudioPlugin,
            SkyPlugin,
            WorldRenderPlugin,
            FlowerRenderPlugin,
            EffectsRenderPlugin,
            CharactersRenderPlugin,
            StudioPortraitsPlugin,
            UiArtworkPlugin,
            GameUiPlugin,
        ))
        .insert_resource(sound_state)
        .init_resource::<GraphicsSettings>()
        .init_resource::<RobloxControlsState>()
        .insert_resource(ui_state)
        .insert_resource(ClearColor(THEME.atmosphere.sky_horizon))
        .insert_resource(GlobalAmbientLight {
            color: THEME.atmosphere.ambient_color,
            brightness: THEME.atmosphere.ambient_brightness,
            ..default()
        })
        .insert_resource(SimEngineResource { engine })
        .insert_resource(HudSnapshotState {
            latest: initial_hud,
            dirty: true,
        })
        .insert_resource(PendingRenderEvents::default())
        .configure_sets(
            Update,
            (
                GameUpdateSet::Input,
                GameUpdateSet::Sim,
                GameUpdateSet::Camera,
                GameUpdateSet::Render,
            )
                .chain(),
        )
        .add_systems(Startup, setup_camera_and_lighting)
        .add_systems(
            Update,
            (
                (
                    sync_viewport_and_zoom_system,
                    keyboard_input_system,
                    pointer_input_system,
                )
                    .chain()
                    .in_set(GameUpdateSet::Input),
                step_simulation_system.in_set(GameUpdateSet::Sim),
                (camera_follow_system, sync_graphics_settings_system).in_set(GameUpdateSet::Camera),
            ),
        )
        .add_systems(
            PostUpdate,
            sync_billboards_to_camera.before(bevy::transform::TransformSystems::Propagate),
        )
        .add_systems(Last, fps_cap_limiter_system)
        .run();

    Ok(())
}

fn setup_camera_and_lighting(mut commands: Commands, sim: Res<SimEngineResource>) {
    let world = sim.engine.world();

    commands.spawn((
        DirectionalLight {
            illuminance: THEME.atmosphere.sun_illuminance,
            color: THEME.atmosphere.sun_color,
            // Все объекты уже рисуют собственные мягкие тени на земле; отключаем 4 каскадных shadow-pass.
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_xyz(35.0, 75.0, 45.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));

    let zoom = w_camera_zoom(world);
    let center_x = world.camera_x + (world.width / zoom) * 0.5;
    let center_y = world.camera_y + (world.height / zoom) * 0.5;
    let cam_target = sim_to_world_xz(center_x, center_y, 0.0);
    let offset = compute_orbit_camera_offset(zoom as f32, world.camera_yaw, world.camera_pitch);
    let atmo = THEME.atmosphere;
    let mut initial_cam_pos = cam_target + offset;
    initial_cam_pos.y = initial_cam_pos.y.max(THEME.camera.min_world_y);
    let camera = commands
        .spawn((
            MainCameraRig,
            MainWorldCameraMarker,
            Camera3d::default(),
            Projection::Perspective(PerspectiveProjection {
                far: atmo.camera_far,
                ..default()
            }),
            Msaa::Sample2,
            Tonemapping::TonyMcMapface,
            DistanceFog {
                color: atmo.fog_color,
                directional_light_color: Color::NONE,
                directional_light_exponent: 8.0,
                falloff: FogFalloff::Linear {
                    start: atmo.fog_start,
                    end: atmo.fog_end,
                },
            },
            Transform::from_translation(initial_cam_pos).looking_at(cam_target, Vec3::Y),
        ))
        .id();
    if atmo.bloom_enabled {
        // Bloom сам требует Hdr (#[require(Hdr)]); отключается флагом в теме.
        commands.entity(camera).insert(Bloom {
            intensity: atmo.bloom_intensity,
            ..default()
        });
    }
}

#[inline]
fn compute_orbit_camera_offset(zoom: f32, yaw: f64, pitch: f64) -> Vec3 {
    let base_dist = BASE_CAM_HEIGHT.hypot(BASE_CAM_Z_BACK) / zoom.max(0.2);
    let p = (pitch as f32).clamp(
        THEME.camera.min_pitch_rad as f32,
        THEME.camera.max_pitch_rad as f32,
    );
    let y = yaw as f32;
    let horiz = base_dist * p.cos();
    Vec3::new(horiz * y.sin(), base_dist * p.sin(), horiz * y.cos())
}

#[inline]
fn w_camera_zoom(w: &roymed_core::engine::SimWorldState) -> f64 {
    w.camera_zoom.clamp(0.35, 2.5)
}

fn sync_viewport_and_zoom_system(
    windows: Query<&Window, With<PrimaryWindow>>,
    scroll: Res<AccumulatedMouseScroll>,
    ui: Res<UiState>,
    drawer_q: Query<&Hovered, With<UiDrawerPanel>>,
    mut sim: ResMut<SimEngineResource>,
) {
    if let Ok(win) = windows.single() {
        let w = win.width() as f64;
        let h = win.height() as f64;
        if (sim.engine.world().width - w).abs() > 1.0
            || (sim.engine.world().height - h).abs() > 1.0
        {
            sim.engine.resize(w, h);
        }
    }
    let phase = sim.engine.world().phase;
    let over_drawer = ui.active_tab.is_some() && drawer_q.iter().any(|h| h.get());
    if !ui.is_blocking_world(phase) && !over_drawer && scroll.delta.y.abs() > 0.001 {
        sim.engine.adjust_zoom(scroll.delta.y as f64 * 0.08);
    }
}

fn toggle_tab_shortcut(ui: &mut UiState, tab: WorkshopTab) {
    ui.active_tab = if ui.active_tab == Some(tab) {
        None
    } else {
        Some(tab)
    };
    ui.treat_input_active = false;
    ui.treat_input_fresh = false;
    ui.saved_drawer_scroll_y = 0.0;
    ui.dirty = true;
}

#[allow(clippy::too_many_arguments)]
fn keyboard_input_system(
    mut windows: Query<&mut Window, With<PrimaryWindow>>,
    keys: Res<ButtonInput<KeyCode>>,
    mut char_ev: MessageReader<KeyboardInput>,
    mut sim: ResMut<SimEngineResource>,
    mut ui: ResMut<UiState>,
    mut roblox_ctrl: ResMut<RobloxControlsState>,
    mut sound_state: ResMut<SoundEngineState>,
) {
    if let Ok(win) = windows.single() {
        if !win.focused {
            sim.engine.clear_inputs();
            char_ev.clear();
            return;
        }
    }

    let phase = sim.engine.world().phase;

    if phase == GamePhase::Paused && ui.save_import_open {
        sim.engine.clear_inputs();
        if keys.just_pressed(KeyCode::Escape) {
            ui.save_import_open = false;
            ui.dirty = true;
            char_ev.clear();
            return;
        }
        let ctrl_held =
            keys.pressed(KeyCode::ControlLeft) || keys.pressed(KeyCode::ControlRight);
        if ctrl_held && keys.just_pressed(KeyCode::KeyV) {
            if let Ok(clip) = read_save_from_clipboard() {
                ui.save_import_buffer.push_str(&clip);
                ui.dirty = true;
            }
            char_ev.clear();
            return;
        }
        if keys.just_pressed(KeyCode::Enter) || keys.just_pressed(KeyCode::NumpadEnter) {
            let raw = ui.save_import_buffer.clone();
            apply_imported_save_json_text(
                &raw,
                None,
                &mut sim,
                &mut ui,
                &mut sound_state,
                &mut windows,
            );
            char_ev.clear();
            return;
        }
        for ev in char_ev.read() {
            if !ev.state.is_pressed() {
                continue;
            }
            match &ev.logical_key {
                Key::Backspace => {
                    ui.save_import_buffer.pop();
                    ui.dirty = true;
                }
                Key::Character(txt) => {
                    if !ctrl_held {
                        ui.save_import_buffer.push_str(txt.as_str());
                        ui.dirty = true;
                    }
                }
                Key::Space => {
                    ui.save_import_buffer.push(' ');
                    ui.dirty = true;
                }
                _ => {}
            }
        }
        return;
    }
    char_ev.clear();

    // Отключение звука (M) работает в любом активном режиме
    if keys.just_pressed(KeyCode::KeyM) {
        sound_state.toggle_muted();
        let muted = sound_state.is_muted();
        sim.engine.mutate_save(|_, s| {
            let mut next = s.clone();
            next.muted = muted;
            next
        });
        ui.dirty = true;
    }

    // Esc / P: сперва закрываем открытые инспектор/модалки/дроуэр, затем переключаем паузу
    if keys.just_pressed(KeyCode::Escape) || keys.just_pressed(KeyCode::KeyP) {
        sim.engine.clear_inputs();
        if ui.inspect_entity.is_some() {
            ui.inspect_entity = None;
            ui.dirty = true;
            return;
        }
        if ui.egg_hatch_result.is_some() {
            ui.egg_hatch_result = None;
            ui.dirty = true;
            return;
        }
        if ui.blender_open {
            ui.blender_open = false;
            ui.dirty = true;
            return;
        }
        if ui.robo_terminal_open {
            ui.robo_terminal_open = false;
            ui.dirty = true;
            return;
        }
        if let Some(mm) = ui.memory_match.take() {
            let catalog = sim.engine.catalog().clone();
            let next = apply_memory_match_completion(&catalog, sim.engine.save(), &mm.rewards);
            sim.engine.replace_save_state(next);
            ui.dirty = true;
            return;
        }
        if ui.treat_input_active {
            ui.treat_input_active = false;
            ui.treat_input_fresh = false;
            ui.dirty = true;
            return;
        }
        if ui.active_tab.is_some() {
            ui.active_tab = None;
            ui.saved_drawer_scroll_y = 0.0;
            ui.dirty = true;
            return;
        }
        let next_phase = match phase {
            GamePhase::Playing => GamePhase::Paused,
            GamePhase::Paused | GamePhase::Title => GamePhase::Playing,
        };
        ui.confirm_reset = false;
        ui.save_import_open = false;
        ui.save_notice = None;
        sim.engine.set_phase(next_phase);
        ui.dirty = true;
        return;
    }

    const MOVE_KEYS: &[(KeyCode, &str)] = &[
        (KeyCode::KeyW, "KeyW"),
        (KeyCode::KeyA, "KeyA"),
        (KeyCode::KeyS, "KeyS"),
        (KeyCode::KeyD, "KeyD"),
        (KeyCode::ArrowUp, "ArrowUp"),
        (KeyCode::ArrowDown, "ArrowDown"),
        (KeyCode::ArrowLeft, "ArrowLeft"),
        (KeyCode::ArrowRight, "ArrowRight"),
    ];
    for &(code, name) in MOVE_KEYS {
        if keys.just_released(code) {
            sim.engine.handle_key_up(name);
        }
    }

    if ui.is_blocking_world(phase) {
        sim.engine.clear_inputs();
    }

    if phase != GamePhase::Playing || ui.is_modal_open() {
        char_ev.clear();
        return;
    }

    if ui.active_tab != Some(WorkshopTab::Swarm) && ui.treat_input_active {
        ui.treat_input_active = false;
        ui.treat_input_fresh = false;
    }

    // Ввод количества угощений блокирует цифры только при открытой вкладке «Улей» и активном поле ввода
    if ui.active_tab == Some(WorkshopTab::Swarm) && ui.treat_input_active {
        char_ev.clear();
        const DIGIT_KEYS: &[(KeyCode, u64)] = &[
            (KeyCode::Digit0, 0),
            (KeyCode::Digit1, 1),
            (KeyCode::Digit2, 2),
            (KeyCode::Digit3, 3),
            (KeyCode::Digit4, 4),
            (KeyCode::Digit5, 5),
            (KeyCode::Digit6, 6),
            (KeyCode::Digit7, 7),
            (KeyCode::Digit8, 8),
            (KeyCode::Digit9, 9),
            (KeyCode::Numpad0, 0),
            (KeyCode::Numpad1, 1),
            (KeyCode::Numpad2, 2),
            (KeyCode::Numpad3, 3),
            (KeyCode::Numpad4, 4),
            (KeyCode::Numpad5, 5),
            (KeyCode::Numpad6, 6),
            (KeyCode::Numpad7, 7),
            (KeyCode::Numpad8, 8),
            (KeyCode::Numpad9, 9),
        ];
        for &(code, digit) in DIGIT_KEYS {
            if keys.just_pressed(code) {
                let base = if ui.treat_input_fresh {
                    0
                } else {
                    ui.custom_treat_amount
                };
                let next = base.saturating_mul(10).saturating_add(digit).min(10_000_000);
                ui.custom_treat_amount = next;
                ui.treat_input_fresh = false;
                ui.dirty = true;
            }
        }
        if keys.just_pressed(KeyCode::Backspace) {
            ui.custom_treat_amount = if ui.treat_input_fresh {
                0
            } else {
                ui.custom_treat_amount / 10
            };
            ui.treat_input_fresh = false;
            ui.dirty = true;
        }
        if keys.just_pressed(KeyCode::Enter) || keys.just_pressed(KeyCode::NumpadEnter) {
            if ui.custom_treat_amount == 0 {
                ui.custom_treat_amount = 1;
            }
            ui.treat_input_active = false;
            ui.treat_input_fresh = false;
            ui.dirty = true;
        }
        return;
    }

    // Горячие клавиши вкладок мастерской
    if keys.just_pressed(KeyCode::KeyH) {
        let in_hive = sim
            .engine
            .latest_hud_snapshot()
            .is_some_and(|s| s.in_hive_zone);
        if in_hive || ui.active_tab == Some(WorkshopTab::Swarm) {
            toggle_tab_shortcut(&mut ui, WorkshopTab::Swarm);
        }
        return;
    }
    if keys.just_pressed(KeyCode::KeyJ) {
        toggle_tab_shortcut(&mut ui, WorkshopTab::BeeIndex);
        return;
    }
    if keys.just_pressed(KeyCode::KeyB) {
        toggle_tab_shortcut(&mut ui, WorkshopTab::Shop);
        return;
    }
    if keys.just_pressed(KeyCode::KeyI) {
        toggle_tab_shortcut(&mut ui, WorkshopTab::Inventory);
        return;
    }
    if keys.just_pressed(KeyCode::KeyG) {
        toggle_tab_shortcut(&mut ui, WorkshopTab::Map);
        return;
    }
    if keys.just_pressed(KeyCode::KeyK) {
        toggle_tab_shortcut(&mut ui, WorkshopTab::Ranks);
        return;
    }

    // Управление камерой Roblox PC: Shift Lock, < / >, PageUp / PageDown, - / =, V
    if keys.just_pressed(KeyCode::ShiftLeft) || keys.just_pressed(KeyCode::ShiftRight) {
        roblox_ctrl.shift_lock = !roblox_ctrl.shift_lock;
        ui.dirty = true;
    }
    if keys.just_pressed(KeyCode::KeyT) {
        roblox_ctrl.auto_swing = !roblox_ctrl.auto_swing;
        ui.dirty = true;
    }
    if keys.just_pressed(KeyCode::Comma) {
        sim.engine.orbit_camera(-std::f64::consts::FRAC_PI_4, 0.0);
    }
    if keys.just_pressed(KeyCode::Period) {
        sim.engine.orbit_camera(std::f64::consts::FRAC_PI_4, 0.0);
    }
    if keys.pressed(KeyCode::PageUp) {
        sim.engine.orbit_camera(0.0, 0.045);
    }
    if keys.pressed(KeyCode::PageDown) {
        sim.engine.orbit_camera(0.0, -0.045);
    }
    if keys.just_pressed(KeyCode::Minus) || keys.just_pressed(KeyCode::NumpadSubtract) {
        sim.engine.adjust_zoom(-0.15);
    }
    if keys.just_pressed(KeyCode::Equal) || keys.just_pressed(KeyCode::NumpadAdd) {
        sim.engine.adjust_zoom(0.15);
    }
    if keys.just_pressed(KeyCode::KeyV) {
        let cur = sim.engine.world().camera_yaw;
        let target = (roblox_ctrl.hero_yaw as f64) - std::f64::consts::PI;
        let mut diff = (target - cur).rem_euclid(std::f64::consts::TAU);
        if diff > std::f64::consts::PI {
            diff -= std::f64::consts::TAU;
        }
        sim.engine.orbit_camera(diff, 0.0);
    }

    for &(code, name) in MOVE_KEYS {
        if keys.just_pressed(code) || keys.pressed(code) {
            sim.engine.handle_key_down(name);
        }
    }

    if keys.pressed(KeyCode::Space) {
        sim.engine.trigger_player_jump();
    }
    if keys.pressed(KeyCode::KeyQ) || roblox_ctrl.auto_swing {
        sim.engine.trigger_net_swing();
    }
    if keys.just_pressed(KeyCode::KeyE) || keys.just_pressed(KeyCode::KeyF) {
        sim.engine.interact_nearby();
    }
    if keys.just_pressed(KeyCode::KeyR) {
        sim.engine.place_sprinkler();
    }
    if keys.just_pressed(KeyCode::KeyC) {
        sim.engine.start_conversion();
    }

    // 1-based слоты хотбара (1..=10) 1:1 с SwarmSimulationEngine::use_hotbar_slot
    // Поддерживаем физические Digit1..0 / Numpad1..0 и символьные KeyboardInput для любых раскладок.
    const HOTBAR_KEYS: &[(KeyCode, usize)] = &[
        (KeyCode::Digit1, 1),
        (KeyCode::Digit2, 2),
        (KeyCode::Digit3, 3),
        (KeyCode::Digit4, 4),
        (KeyCode::Digit5, 5),
        (KeyCode::Digit6, 6),
        (KeyCode::Digit7, 7),
        (KeyCode::Digit8, 8),
        (KeyCode::Digit9, 9),
        (KeyCode::Digit0, 10),
        (KeyCode::Numpad1, 1),
        (KeyCode::Numpad2, 2),
        (KeyCode::Numpad3, 3),
        (KeyCode::Numpad4, 4),
        (KeyCode::Numpad5, 5),
        (KeyCode::Numpad6, 6),
        (KeyCode::Numpad7, 7),
        (KeyCode::Numpad8, 8),
        (KeyCode::Numpad9, 9),
        (KeyCode::Numpad0, 10),
    ];
    let mut fired_slots = [false; 11];
    for &(code, slot) in HOTBAR_KEYS {
        if keys.just_pressed(code) && !fired_slots[slot] {
            fired_slots[slot] = true;
            sim.engine.use_hotbar_slot(slot);
        }
    }
    for ev in char_ev.read() {
        if !ev.state.is_pressed() || ev.repeat {
            continue;
        }
        let ch_opt = match &ev.logical_key {
            Key::Character(txt) => Some(txt.as_str()),
            _ => ev.text.as_deref(),
        };
        let slot_opt = match ch_opt {
            Some("1") => Some(1usize),
            Some("2") => Some(2),
            Some("3") => Some(3),
            Some("4") => Some(4),
            Some("5") => Some(5),
            Some("6") => Some(6),
            Some("7") => Some(7),
            Some("8") => Some(8),
            Some("9") => Some(9),
            Some("0") => Some(10),
            _ => None,
        };
        if let Some(slot) = slot_opt {
            if !fired_slots[slot] {
                fired_slots[slot] = true;
                sim.engine.use_hotbar_slot(slot);
            }
        }
    }
}

fn pointer_input_system(
    mouse: Res<ButtonInput<MouseButton>>,
    mouse_motion: Res<AccumulatedMouseMotion>,
    windows: Query<&Window, With<PrimaryWindow>>,
    cameras: Query<(&Camera, &GlobalTransform), With<MainCameraRig>>,
    ui_buttons: Query<(&Hovered, Has<Pressed>), With<UiButton>>,
    drawer_q: Query<&Hovered, With<UiDrawerPanel>>,
    hotspots: Res<EntityHotspotRegistry>,
    roblox_ctrl: Res<RobloxControlsState>,
    mut ui: ResMut<UiState>,
    mut sim: ResMut<SimEngineResource>,
) {
    if mouse.just_released(MouseButton::Left) {
        sim.engine.handle_pointer_up();
    }

    let Ok(window) = windows.single() else {
        return;
    };
    if !window.focused {
        sim.engine.clear_inputs();
        return;
    }

    let phase = sim.engine.world().phase;
    if ui.is_blocking_world(phase) {
        sim.engine.clear_inputs();
        return;
    }

    if ui.active_tab.is_some() && drawer_q.iter().any(|h| h.get()) {
        return;
    }

    if (mouse.pressed(MouseButton::Right)
        || mouse.pressed(MouseButton::Middle)
        || roblox_ctrl.shift_lock)
        && mouse_motion.delta.length_squared() > 1e-6
    {
        sim.engine.orbit_camera(
            -(mouse_motion.delta.x as f64) * 0.0065,
            (mouse_motion.delta.y as f64) * 0.0055,
        );
    }

    if ui_buttons
        .iter()
        .any(|(hovered, pressed)| hovered.get() || pressed)
    {
        return;
    }

    let Ok((camera, cam_tf)) = cameras.single() else {
        return;
    };

    if let Some(cursor_pos) = window.cursor_position() {
        if let Ok(ray) = camera.viewport_to_world(cam_tf, cursor_pos) {
            if mouse.just_pressed(MouseButton::Left) {
                let hive_front_y = sim.engine.catalog().constants.hive_plaza.hive_y
                    + roymed_core::engine::WORLD_HIVE_WALL_FRONT_OFFSET_Y;
                let hive_front_z = (hive_front_y as f32) * SIM_TO_WORLD;
                if let Some(w_dist) = ray.intersect_plane(
                    Vec3::new(0.0, 0.0, hive_front_z),
                    InfinitePlane3d::new(Vec3::Z),
                ) {
                    let hit3 = ray.get_point(w_dist);
                    if hit3.y > 0.2 {
                        let sim_x = (hit3.x / SIM_TO_WORLD) as f64;
                        let sim_alt = ((hit3.y - 0.45) / SIM_TO_WORLD) as f64;
                        if sim.engine.handle_hive_wall_click(sim_x, sim_alt) {
                            return;
                        }
                    }
                }
            }

            if let Some(dist) = ray.intersect_plane(Vec3::ZERO, InfinitePlane3d::new(Vec3::Y)) {
                let hit = ray.get_point(dist);
                let (sx, sy) = world_xz_to_sim(hit);
                let is_down = mouse.pressed(MouseButton::Left);
                sim.engine.handle_pointer_move_world(sx, sy, is_down);

                if mouse.just_pressed(MouseButton::Left) {
                    // Проверяем клик по значку (i) над мобом/боссом
                    let mut best_hotspot: Option<(f64, crate::render::EntityInfoHotspot, EntityInspectKind)> =
                        None;
                    for hs in &hotspots.frame_hotspots {
                        let d = (sx - hs.x).hypot(sy - hs.y);
                        if d <= hs.r + 10.0 {
                            if let Some(kind) = parse_inspect_kind(&hs.kind_label, hs.is_boss) {
                                if best_hotspot.as_ref().is_none_or(|b| d < b.0) {
                                    best_hotspot = Some((d, hs.clone(), kind));
                                }
                            }
                        }
                    }

                    if let Some((_, hs, kind)) = best_hotspot {
                        ui.inspect_entity = Some((hs, kind));
                        ui.dirty = true;
                        return;
                    }

                    if ui.inspect_entity.is_some() {
                        ui.inspect_entity = None;
                        ui.dirty = true;
                    }
                    sim.engine.handle_pointer_down_world(sx, sy);
                } else if is_down && ui.inspect_entity.is_none() {
                    sim.engine.trigger_net_swing();
                }
            }
        }
    }
}

fn step_simulation_system(
    mut commands: Commands,
    time: Res<Time>,
    mut sim: ResMut<SimEngineResource>,
    mut hud: ResMut<HudSnapshotState>,
    mut ui: ResMut<UiState>,
    mut pending_vfx: ResMut<PendingRenderEvents>,
    sound_bank: Option<Res<SoundBank>>,
    mut sound_state: ResMut<SoundEngineState>,
    graphics: Res<GraphicsSettings>,
) {
    let dt = time.delta_secs_f64();
    let now_ms = now_epoch_ms();
    sim.engine.step_at(dt, now_ms);

    let events = sim.engine.drain_events();
    for event in events {
        match event {
            SimEvent::HudUpdated(snapshot) => {
                hud.latest = Some(*snapshot);
                hud.dirty = true;
            }
            SimEvent::Sound(sound) => {
                if let Some(bank) = sound_bank.as_deref() {
                    play_sim_sound(&mut commands, bank, &mut sound_state, sound);
                }
            }
            SimEvent::ShowBanner {
                text,
                subtext,
                color,
                duration,
            } => {
                if !text.trim().is_empty() {
                    ui.banner_toast = Some(ActiveBannerToast {
                        text,
                        subtext,
                        color: parse_theme_color_or(&color, UiPalette::ACCENT_GOLD),
                        timer: duration.unwrap_or(2.6).max(0.5) as f32,
                    });
                    ui.dirty = true;
                }
            }
            SimEvent::OpenBlender => {
                sim.engine.clear_inputs();
                ui.blender_open = true;
                ui.dirty = true;
            }
            SimEvent::OpenRoboTerminal => {
                sim.engine.clear_inputs();
                ui.robo_terminal_open = true;
                ui.dirty = true;
            }
            SimEvent::SelectHiveBee { bee_uid } => {
                if sim
                    .engine
                    .latest_hud_snapshot()
                    .is_some_and(|s| s.in_hive_zone)
                {
                    ui.selected_bee_uid = Some(bee_uid);
                    ui.active_tab = Some(WorkshopTab::Swarm);
                    ui.dirty = true;
                }
            }
            SimEvent::BossAmuletDrop(offer) => {
                sim.engine.clear_inputs();
                ui.boss_amulet_offer = Some(offer);
                ui.dirty = true;
            }
            SimEvent::PlayerDefeated => {
                let lang = sim.engine.save().resolved_language();
                ui.banner_toast = Some(ActiveBannerToast {
                    text: pick(
                        lang,
                        "Вы без сознания! Возвращение к улью...",
                        "Knocked Out! Returning to Hive...",
                    )
                    .to_string(),
                    subtext: None,
                    color: UiPalette::ACCENT_RED,
                    timer: 2.5,
                });
                ui.dirty = true;
            }
            SimEvent::SpawnParticles {
                x,
                y,
                color,
                count,
                speed,
            } => {
                let parsed = parse_theme_color_or(&color, THEME.ui.gold);
                for idx in 0..count.min(32) {
                    let angle = (idx as f64) * std::f64::consts::TAU / (count.max(1) as f64);
                    pending_vfx.particles.push(ParticleVfx {
                        active: true,
                        x,
                        y,
                        z_height: 8.0,
                        vx: angle.cos() * speed,
                        vy: angle.sin() * speed,
                        vz: speed * 0.45,
                        size: 5.0,
                        color: parsed,
                        life: 0.45,
                        max_life: 0.45,
                        gravity: 240.0,
                    });
                }
            }
            SimEvent::SpawnShockwave {
                x,
                y,
                max_radius,
                color,
            } => {
                pending_vfx.shockwaves.push(ShockwaveVfx {
                    active: true,
                    x,
                    y,
                    radius: 8.0,
                    max_radius,
                    color: parse_theme_color_or(&color, THEME.ui.gold),
                    life: 0.38,
                    max_life: 0.38,
                });
            }
            SimEvent::SpawnLightning { points, color } => {
                pending_vfx.lightning_arcs.push(LightningArcVfx {
                    active: true,
                    points,
                    color: parse_theme_color_or(&color, THEME.effects.lightning_stroke),
                    life: 0.22,
                    max_life: 0.22,
                });
            }
            SimEvent::SpawnSwingArc {
                x,
                y,
                look_angle,
                arc_deg,
                shape,
                radius,
                color,
                duration,
            } => {
                pending_vfx.swing_arcs.push(SwingArcVfx {
                    active: true,
                    x,
                    y,
                    look_angle,
                    arc_deg,
                    shape,
                    radius,
                    color: parse_theme_color_or(&color, THEME.ui.cream_text),
                    life: duration,
                    max_life: duration,
                });
            }
            SimEvent::SpawnHoneyOrbToCounter { world_x, world_y } => {
                pending_vfx.honey_orbs.push(WorldPoint {
                    x: world_x,
                    y: world_y,
                });
            }
            SimEvent::SpawnCritText { x, y, text, color } => {
                pending_vfx.floating_texts.push(FloatingTextVfx {
                    active: true,
                    x,
                    y,
                    vy: -42.0,
                    text,
                    color: parse_theme_color_or(&color, THEME.ui.gold),
                    life: 0.9,
                    max_life: 0.9,
                    scale: 1.25,
                    priority: FloatingTextPriority::Crit,
                    group_key: roymed_core::engine::FloatGroupKey::None,
                    numeric_value: 0.0,
                });
            }
            SimEvent::SpawnRoutineGroupedText {
                x,
                y,
                amount,
                group_key,
                color,
            } => {
                let lang = sim.engine.save().resolved_language();
                let parsed_col = parse_theme_color_or(&color, THEME.ui.cream_text);
                pending_vfx.floating_texts.push(FloatingTextVfx {
                    active: true,
                    x,
                    y,
                    vy: -28.0,
                    text: format!("+{}", format_num_ui(amount, lang)),
                    color: parsed_col,
                    life: 0.75,
                    max_life: 0.75,
                    scale: 1.0,
                    priority: FloatingTextPriority::Routine,
                    group_key,
                    numeric_value: amount,
                });
                if !graphics.low_preset
                    && matches!(
                        group_key,
                        roymed_core::engine::FloatGroupKey::PollenWhite
                            | roymed_core::engine::FloatGroupKey::PollenBlue
                            | roymed_core::engine::FloatGroupKey::PollenRed
                    )
                    && pending_vfx.particles.len() < 48
                {
                    let sparkle_col = parse_theme_color_or(&color, THEME.ui.gold);
                    let count = THEME.effects.pollen_sparkle_count.max(1);
                    let speed = THEME.effects.pollen_sparkle_speed;
                    let life = THEME.effects.pollen_sparkle_life;
                    for idx in 0..count {
                        let angle = (idx as f64) * std::f64::consts::TAU / (count as f64)
                            + (x + y).rem_euclid(std::f64::consts::TAU);
                        pending_vfx.particles.push(ParticleVfx {
                            active: true,
                            x,
                            y,
                            z_height: 10.0,
                            vx: angle.cos() * speed,
                            vy: angle.sin() * speed,
                            vz: speed * 0.65,
                            size: 4.2,
                            color: sparkle_col,
                            life,
                            max_life: life,
                            gravity: 210.0,
                        });
                    }
                }
            }
            SimEvent::TriggerElectricFlash { alpha } => {
                pending_vfx.electric_flash_alpha =
                    pending_vfx.electric_flash_alpha.max(alpha);
            }
            SimEvent::PulseBackpack { amount } => {
                pending_vfx.backpack_pulse = pending_vfx.backpack_pulse.max(amount);
            }
            SimEvent::BeeConvertedAtHive {
                bee_uid,
                cell_pos,
                ..
            } => {
                if let Some(actor) = sim.engine.swarm().bee_actors.iter().find(|b| b.uid == bee_uid)
                {
                    pending_vfx.hive_flow_orbs.push((
                        WorldPoint {
                            x: actor.x,
                            y: actor.y,
                        },
                        cell_pos,
                    ));
                }
            }
            SimEvent::EmitColoredPollenNumbers { .. }
            | SimEvent::AddTrauma { .. }
            | SimEvent::NotifyBackpackFull
            | SimEvent::EmitHudSnapshot => {}
        }
    }
}

fn camera_follow_system(
    time: Res<Time>,
    sim: Res<SimEngineResource>,
    mut cam_q: Query<&mut Transform, With<MainCameraRig>>,
) {
    let Ok(mut cam_tf) = cam_q.single_mut() else {
        return;
    };
    let w = sim.engine.world();
    let zoom_f64 = w_camera_zoom(w);
    let zoom = zoom_f64 as f32;
    let center_x = w.camera_x + (w.width / zoom_f64) * 0.5;
    let center_y = w.camera_y + (w.height / zoom_f64) * 0.5;
    let jump_follow_y = (w.player_altitude.max(0.0) as f32) * 0.36 * SIM_TO_WORLD;
    let under_t = ((-w.camera_pitch as f32) / 0.52).clamp(0.0, 1.0);
    let target = sim_to_world_xz(center_x, center_y, jump_follow_y + 0.55 + under_t * 1.45);

    let shake = (w.trauma as f32).powi(2) * (THEME.camera.shake_max_px as f32) * SIM_TO_WORLD;
    let shake_x = (w.elapsed_sec as f32 * 41.0).sin() * shake;
    let shake_z = (w.elapsed_sec as f32 * 53.0).cos() * shake;

    let orbit_offset = compute_orbit_camera_offset(zoom, w.camera_yaw, w.camera_pitch);
    let mut desired_pos = target + orbit_offset + Vec3::new(shake_x, 0.0, shake_z);
    desired_pos.y = desired_pos.y.max(THEME.camera.min_world_y);
    let blend = (time.delta_secs() * 12.0).clamp(0.0, 1.0);
    cam_tf.translation = cam_tf.translation.lerp(desired_pos, blend);
    cam_tf.translation.y = cam_tf.translation.y.max(THEME.camera.min_world_y);
    cam_tf.look_at(target, Vec3::Y);
}

fn sync_graphics_settings_system(
    mut commands: Commands,
    mut last: Local<Option<GraphicsSettings>>,
    graphics: Res<GraphicsSettings>,
    cam_q: Query<Entity, With<MainCameraRig>>,
    mut lights_q: Query<&mut DirectionalLight>,
    mut windows: Query<&mut Window, With<PrimaryWindow>>,
) {
    if last.as_ref() == Some(&*graphics) {
        return;
    }
    let is_first = last.is_none();
    *last = Some(*graphics);
    if is_first && *graphics == GraphicsSettings::default() {
        return;
    }

    let enable_shadows =
        !graphics.low_preset && graphics.shadow_quality == ShadowQuality::SoftDirectional;
    for mut light in &mut lights_q {
        if light.shadow_maps_enabled != enable_shadows {
            light.shadow_maps_enabled = enable_shadows;
        }
    }

    if let Ok(mut win) = windows.single_mut() {
        let desired_mode = if graphics.vsync {
            PresentMode::AutoVsync
        } else {
            PresentMode::AutoNoVsync
        };
        if win.present_mode != desired_mode {
            win.present_mode = desired_mode;
        }
    }

    let msaa = match (graphics.low_preset, graphics.msaa) {
        (true, _) | (_, MsaaTier::Off) => Msaa::Off,
        (false, MsaaTier::Sample2) => Msaa::Sample2,
        (false, MsaaTier::Sample4) => Msaa::Sample4,
    };

    let atmo = THEME.atmosphere;
    let fog_mult = graphics.draw_distance.fog_multiplier();
    for cam_ent in &cam_q {
        commands.entity(cam_ent).insert(msaa);
        if graphics.low_preset {
            commands
                .entity(cam_ent)
                .remove::<Bloom>()
                .remove::<DistanceFog>();
        } else {
            commands.entity(cam_ent).insert(DistanceFog {
                color: atmo.fog_color,
                directional_light_color: Color::NONE,
                directional_light_exponent: 8.0,
                falloff: FogFalloff::Linear {
                    start: atmo.fog_start * fog_mult,
                    end: atmo.fog_end * fog_mult,
                },
            });
            if atmo.bloom_enabled {
                commands.entity(cam_ent).insert(Bloom {
                    intensity: atmo.bloom_intensity,
                    ..default()
                });
            }
        }
    }
}

fn fps_cap_limiter_system(
    graphics: Res<GraphicsSettings>,
    mut last_frame: Local<Option<std::time::Instant>>,
) {
    let Some(target_fps) = graphics.fps_cap.target_fps() else {
        *last_frame = Some(std::time::Instant::now());
        return;
    };
    let target_dt = std::time::Duration::from_secs_f64(1.0 / target_fps as f64);
    let now = std::time::Instant::now();
    if let Some(prev) = *last_frame {
        let elapsed = now.saturating_duration_since(prev);
        if elapsed < target_dt {
            std::thread::sleep(target_dt - elapsed);
        }
    }
    *last_frame = Some(std::time::Instant::now());
}

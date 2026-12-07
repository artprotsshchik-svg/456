//! Ядро симуляции мира (1:1 порт `src/game/engine.ts` L1–3347 и `src/game/theme.ts` L1–12
//! без Canvas2D, DOM, `ResizeObserver` и `AudioContext`).

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::f64::consts::PI;

use rand::{RngExt, SeedableRng};
use rand_chacha::ChaCha8Rng;

use crate::catalog::{global_catalog, GameCatalog};
use crate::error::CoreResult;
use crate::logic::{
    add_colored_pollen_batch, add_direct_honey, add_sticker, advance_blender_queue,
    apply_buff_stack, can_teleport_to_field,
    compute_tool_swing_power, consume_hotbar_item, convert_pollen_amount,
    create_initial_active_buffs, discover_field, feed_bee_treats,
    get_active_buff_stacks, get_backpack, get_backpack_capacity,
    get_blender_speed_multiplier, get_buff_hud_entries, get_color_pollen_buff_multiplier,
    get_conversion_multiplier, get_convert_rate_per_sec, get_crit_stats, get_current_field,
    get_current_sprinkler, get_current_tool, get_field_at, get_field_base_flower_layers,
    get_field_flower_richness_mult, get_gather_coefficient,
    get_gumdrop_rain_cooldown_remaining_sec, get_hive_slot_map,
    get_honeystorm_cooldown_remaining_sec, get_hotbar_slots, get_instant_conversion_ratio,
    get_item_count, get_meteor_shower_cooldown_remaining_sec,
    get_player_stat_summary, get_pollen_multiplier_breakdown, get_scheduled_events_status,
    get_stick_bug_cooldown_remaining_sec, get_sticker_stack_bonuses,
    get_total_defense_and_hp_bonuses, get_total_speed_bonus,
    hotbar_assignable_to_item_id, is_backpack_full, is_blender_ready,
    is_field_gate_open, is_point_in_tool_zone, pick_flower_pollen_color,
    roll_sticker_drop, sample_flower_special_type,
    use_boost_item, ActiveWorldEventFlags, BoostUseResult, ConsumeHotbarResult,
    StickerDropSource, UseBoostOptions,
};
use crate::math::js_round;
use crate::random::hash2d;
use crate::types::{
    ActiveBuffs, AppLanguage, BannerMessage, BeeSpeciesId, BlenderRecipeId, BossAmuletDropOffer,
    BossKind, BossSpawnMode, BuffId, ConsumableItemId, FieldDef, FieldId, FlowerSpecialType,
    FlowerStyle, GamePhase, GameSaveState, HotbarAssignableId, HudActiveSprout, HudAntChallenge,
    HudBossBar, HudDebugStats, HudRoboChallenge, HudSnapshot, HudStickBugChallenge, ItemId,
    PollenByColor, PollenColor, RoboRunPhase, RoboUpgradeId, SproutTierId, ToolDef, ToolId,
    ToolZoneShape, WorldPoint,
};

use super::colliders::{SpatialHashColliderGrid, StaticCollider};
use super::ctx::{
    harvest_flower_entity_with_preserve, mark_flower_harvested_entity, EngineRuntimeContext,
    SimAbilitySound, SimEvent, SimSound, WorldCombatTarget, WorldCombatTargetKind,
};
use super::entities::{
    AbilityTokenEntity, BeeActor, BeeConvertPhase, BossEntity, FloatGroupKey, FlowerEntity,
    MobEntity, RoboMobEntity,
};
use super::mobs::MobBossController;
use super::sprinkler::SprinklerController;
use super::swarm::{
    get_hive_cell_3d_position, get_hive_cell_world_position, BeeSwarmController,
    WORLD_HIVE_WALL_FRONT_OFFSET_Y,
};
use super::token::TokenController;
use super::world_events::WorldEventController;

/// Базовый зум камеры на десктопе (`src/game/theme.ts` L3).
pub const CAMERA_ZOOM: f64 = 0.95;
/// Базовый зум камеры на мобильных (`src/game/theme.ts` L4).
pub const MOBILE_CAMERA_ZOOM: f64 = 0.78;
/// Размер мирового чанка в пикселях (`src/game/theme.ts` L5).
pub const CHUNK_SIZE: f64 = 360.0;
/// Размер сетки цветов в чанке `10×10` (`src/game/theme.ts` L6).
pub const FLOWERS_GRID: i32 = 10;
/// Радиус жёлтой площадки улья (`src/game/theme.ts` L8).
pub const HIVE_ZONE_RADIUS: f64 = 98.0;

/// Адаптивный базовый зум по ширине вьюпорта (`src/game/theme.ts` L10–12).
pub fn get_responsive_camera_zoom(viewport_width: f64) -> f64 {
    if viewport_width >= 768.0 {
        CAMERA_ZOOM
    } else {
        MOBILE_CAMERA_ZOOM
    }
}

/// Метаданные сгенерированного мирового чанка (без Canvas2D `bgCanvas`).
#[derive(Debug, Clone, PartialEq)]
pub struct WorldChunkMeta {
    pub cx: i32,
    pub cy: i32,
    pub key: String,
    pub world_x: f64,
    pub world_y: f64,
    pub flower_keys: Vec<String>,
}

/// Алиас для совместимости с `WorldChunk` из TS.
pub type WorldChunk = WorldChunkMeta;

#[derive(Debug, Clone)]
pub struct SimWorldState {
    pub save: GameSaveState,
    pub rng: ChaCha8Rng,
    pub now_ms: u64,

    pub elapsed_sec: f64,
    pub phase: GamePhase,
    pub width: f64,
    pub height: f64,
    pub user_zoom_scale: f64,
    pub camera_zoom: f64,
    pub selected_bee_uid: Option<String>,

    pub player_x: f64,
    pub player_y: f64,
    pub camera_x: f64,
    pub camera_y: f64,
    pub camera_yaw: f64,
    pub camera_pitch: f64,
    pub target_world_x: f64,
    pub target_world_y: f64,
    pub pointer_target_active: bool,
    pub player_facing: i8,
    pub look_angle: f64,
    pub last_move_dir_x: f64,
    pub last_move_dir_y: f64,
    pub is_walking: bool,
    pub walk_speed_ratio: f64,
    pub run_cycle: f64,
    pub scale_x: f64,
    pub scale_y: f64,
    pub swing_cooldown: f64,
    pub swing_anim_timer: f64,
    pub swing_anim_duration: f64,
    pub swing_counter: u64,
    pub backpack_pulse: f64,
    pub full_warn_cooldown: f64,
    pub gate_warn_cooldown: f64,
    pub trauma: f64,
    pub electric_flash: f64,
    pub backpack_pollen_colors: PollenByColor,

    pub keys: BTreeSet<String>,

    pub converting: bool,
    pub convert_sound_timer: f64,

    pub next_entity_id: u64,
    pub chunks: BTreeMap<(i32, i32), WorldChunkMeta>,
    pub visible_chunk_keys: Vec<(i32, i32)>,
    pub flowers: BTreeMap<String, FlowerEntity>,
    pub active_flower_keys: Vec<String>,
    pub active_flower_key_set: HashSet<String>,
    pub harvested_cooldowns: BTreeMap<String, f64>,
    pub last_chunk_range_key: String,
    pub prune_cooldown_accum: f64,

    pub near_blender: bool,
    pub near_robo_station: bool,
    pub player_altitude: f64,
    pub player_vz: f64,
    pub player_grounded: bool,
    pub ground_floor_alt: f64,
    pub colliders: SpatialHashColliderGrid,

    pub buffs: ActiveBuffs,

    pub active_banner: Option<BannerMessage>,
    pub banner_timer: f64,
    pub banner_seq: u64,
    pub last_announced_field_id: Option<FieldId>,
    pub field_check_accum: f64,

    pub hud_sync_accum: f64,
    pub blender_tick_accum: f64,
    pub last_hud_key: String,
    pub latest_hud_snapshot: Option<HudSnapshot>,
    pub is_debug_mode: bool,
    pub debug_fps: f64,
    pub debug_frame_ms: f64,

    pub events: Vec<SimEvent>,
    pending_hud_emit: bool,
    pending_reset_convert_phases: bool,
    ant_challenge_active_snapshot: bool,
    pending_challenge_defeat: bool,
    active_sprinkler_zones: Vec<(FieldId, f64, f64, f64, f64)>,
}

impl SimWorldState {
    fn new(catalog: &GameCatalog, initial_save: GameSaveState, seed: u64, now_ms: u64) -> Self {
        let width = 1280.0;
        let height = 720.0;
        let camera_zoom = get_responsive_camera_zoom(width);
        let player_x = 0.0;
        let player_y = catalog.constants.hive_plaza.pad_y + 24.0;
        let backpack_pollen_colors = if initial_save.pollen > 0.0 {
            PollenByColor {
                white: initial_save.pollen,
                blue: 0.0,
                red: 0.0,
            }
        } else {
            PollenByColor::default()
        };
        let last_announced_field_id = Some(initial_save.field_id);
        let buffs = create_initial_active_buffs(catalog);

        Self {
            save: initial_save,
            rng: ChaCha8Rng::seed_from_u64(seed),
            now_ms,
            elapsed_sec: 0.0,
            phase: GamePhase::Title,
            width,
            height,
            user_zoom_scale: 1.0,
            camera_zoom,
            selected_bee_uid: None,
            player_x,
            player_y,
            camera_x: player_x - (width / camera_zoom) * 0.5,
            camera_y: player_y - (height / camera_zoom) * 0.5,
            camera_yaw: 0.0,
            camera_pitch: 38.0_f64.atan2(25.0),
            target_world_x: player_x,
            target_world_y: player_y,
            pointer_target_active: false,
            player_facing: 1,
            look_angle: PI * 0.5,
            last_move_dir_x: 0.0,
            last_move_dir_y: 1.0,
            is_walking: false,
            walk_speed_ratio: 0.0,
            run_cycle: 0.0,
            scale_x: 1.0,
            scale_y: 1.0,
            swing_cooldown: 0.0,
            swing_anim_timer: 0.0,
            swing_anim_duration: 0.22,
            swing_counter: 0,
            backpack_pulse: 0.0,
            full_warn_cooldown: 0.0,
            gate_warn_cooldown: 0.0,
            trauma: 0.0,
            electric_flash: 0.0,
            backpack_pollen_colors,
            keys: BTreeSet::new(),
            converting: false,
            convert_sound_timer: 0.0,
            next_entity_id: 1,
            chunks: BTreeMap::new(),
            visible_chunk_keys: Vec::new(),
            flowers: BTreeMap::new(),
            active_flower_keys: Vec::new(),
            active_flower_key_set: HashSet::new(),
            harvested_cooldowns: BTreeMap::new(),
            last_chunk_range_key: String::new(),
            prune_cooldown_accum: 0.0,
            near_blender: false,
            near_robo_station: false,
            player_altitude: 0.0,
            player_vz: 0.0,
            player_grounded: true,
            ground_floor_alt: 0.0,
            colliders: SpatialHashColliderGrid::default(),
            buffs,
            active_banner: None,
            banner_timer: 0.0,
            banner_seq: 1,
            last_announced_field_id,
            field_check_accum: 0.0,
            hud_sync_accum: 0.0,
            blender_tick_accum: 0.0,
            last_hud_key: String::new(),
            latest_hud_snapshot: None,
            is_debug_mode: false,
            debug_fps: 60.0,
            debug_frame_ms: 0.0,
            events: Vec::new(),
            pending_hud_emit: false,
            pending_reset_convert_phases: false,
            ant_challenge_active_snapshot: false,
            pending_challenge_defeat: false,
            active_sprinkler_zones: Vec::new(),
        }
    }

    fn apply_banner(
        &mut self,
        text: String,
        subtext: Option<String>,
        color: String,
        duration: f64,
    ) {
        let id = self.banner_seq;
        self.banner_seq += 1;
        self.active_banner = Some(BannerMessage {
            id,
            text,
            subtext,
            color,
        });
        self.banner_timer = duration;
        self.pending_hud_emit = true;
    }

    fn show_banner(
        &mut self,
        text: &str,
        subtext: Option<&str>,
        color: &str,
        duration: f64,
    ) {
        let text_owned = text.to_string();
        let sub_owned = subtext.map(str::to_string);
        let color_owned = color.to_string();
        self.apply_banner(text_owned.clone(), sub_owned.clone(), color_owned.clone(), duration);
        self.events.push(SimEvent::ShowBanner {
            text: text_owned,
            subtext: sub_owned,
            color: color_owned,
            duration: Some(duration),
        });
    }

    fn add_backpack_colors(&mut self, added_by_color: PollenByColor) {
        self.backpack_pollen_colors.white += added_by_color.white;
        self.backpack_pollen_colors.blue += added_by_color.blue;
        self.backpack_pollen_colors.red += added_by_color.red;
    }

    fn drain_backpack_colors(&mut self, prev_pollen: f64, next_pollen: f64) {
        if next_pollen <= 0.01 {
            self.backpack_pollen_colors = PollenByColor::default();
            return;
        }
        if prev_pollen > 0.0 {
            let ratio = (next_pollen / prev_pollen).clamp(0.0, 1.0);
            self.backpack_pollen_colors.white *= ratio;
            self.backpack_pollen_colors.blue *= ratio;
            self.backpack_pollen_colors.red *= ratio;
        }
    }

    fn notify_backpack_full(&mut self) {
        if self.full_warn_cooldown > 0.0 {
            return;
        }
        self.full_warn_cooldown = 2.0;
        self.backpack_pulse = 1.0;
        self.events.push(SimEvent::NotifyBackpackFull);
    }

    fn notify_locked_gate(&mut self, catalog: &GameCatalog, field: &FieldDef) {
        if self.gate_warn_cooldown > 0.0 {
            return;
        }
        self.gate_warn_cooldown = 2.4;
        let lang = self.save.resolved_language();
        let loc_field = crate::i18n::field_name(catalog, field.id, lang).to_string();
        let title = match lang {
            AppLanguage::Ru => format!("Нужно {} пчёл!", field.required_bees),
            AppLanguage::En => format!("{} Bees Required!", field.required_bees),
        };
        let sub = match lang {
            AppLanguage::Ru => format!("{loc_field} откроется при расширении роя"),
            AppLanguage::En => format!("{loc_field} unlocks as your swarm grows"),
        };
        self.show_banner(&title, Some(&sub), "#FBBF24", 2.2);
    }

    fn spawn_particles(&mut self, x: f64, y: f64, color: &str, count: u32, speed: f64) {
        self.events.push(SimEvent::SpawnParticles {
            x,
            y,
            color: color.to_string(),
            count,
            speed,
        });
    }

    fn spawn_shockwave(&mut self, x: f64, y: f64, max_radius: f64, color: &str) {
        self.events.push(SimEvent::SpawnShockwave {
            x,
            y,
            max_radius,
            color: color.to_string(),
        });
    }

    fn spawn_lightning(&mut self, points: Vec<WorldPoint>, color: &str) {
        if points.len() < 2 {
            return;
        }
        self.events.push(SimEvent::SpawnLightning {
            points,
            color: color.to_string(),
        });
    }

    fn spawn_honey_orb_to_counter(&mut self, world_x: f64, world_y: f64) {
        self.events
            .push(SimEvent::SpawnHoneyOrbToCounter { world_x, world_y });
    }

    fn spawn_crit_text(&mut self, x: f64, y: f64, text: &str, color: &str) {
        self.events.push(SimEvent::SpawnCritText {
            x,
            y,
            text: text.to_string(),
            color: color.to_string(),
        });
    }

    fn spawn_routine_grouped_text(
        &mut self,
        x: f64,
        y: f64,
        amount: f64,
        group_key: FloatGroupKey,
        color: &str,
    ) {
        if js_round(amount) <= 0.0 {
            return;
        }
        self.events.push(SimEvent::SpawnRoutineGroupedText {
            x,
            y,
            amount,
            group_key,
            color: color.to_string(),
        });
    }

    fn emit_colored_pollen_numbers(
        &mut self,
        catalog: &GameCatalog,
        added_by_color: PollenByColor,
        x: f64,
        y: f64,
    ) {
        if added_by_color.white >= 0.5 {
            let color = catalog
                .constants
                .pollen_color_meta
                .get(&PollenColor::White)
                .map_or("#FFFFFF", |m| m.hex.as_str())
                .to_string();
            self.spawn_routine_grouped_text(
                x - 16.0,
                y,
                added_by_color.white,
                FloatGroupKey::PollenWhite,
                &color,
            );
        }
        if added_by_color.blue >= 0.5 {
            let color = catalog
                .constants
                .pollen_color_meta
                .get(&PollenColor::Blue)
                .map_or("#38BDF8", |m| m.hex.as_str())
                .to_string();
            self.spawn_routine_grouped_text(
                x + 8.0,
                y - 12.0,
                added_by_color.blue,
                FloatGroupKey::PollenBlue,
                &color,
            );
        }
        if added_by_color.red >= 0.5 {
            let color = catalog
                .constants
                .pollen_color_meta
                .get(&PollenColor::Red)
                .map_or("#FB7185", |m| m.hex.as_str())
                .to_string();
            self.spawn_routine_grouped_text(
                x + 28.0,
                y - 4.0,
                added_by_color.red,
                FloatGroupKey::PollenRed,
                &color,
            );
        }
    }

    fn get_layer_preserve_chance_at(&self, field_id: FieldId, fx: f64, fy: f64) -> f64 {
        let mut chance = 0.0_f64;
        for &(z_field, sx, sy, radius, preserve_chance) in &self.active_sprinkler_zones {
            if z_field == field_id && (fx - sx).hypot(fy - sy) <= radius {
                chance = chance.max(preserve_chance);
            }
        }
        chance
    }

    fn harvest_flower_by_key_with_preserve(
        &mut self,
        key: &str,
        raw_wanted_pollen: f64,
        layer_break: u32,
        min_preserve_chance: f64,
    ) -> f64 {
        let Some((field_id, fx, fy)) = self
            .flowers
            .get(key)
            .map(|f| (f.field_id, f.x, f.y))
        else {
            return 0.0;
        };
        let preserve_chance = self
            .get_layer_preserve_chance_at(field_id, fx, fy)
            .max(min_preserve_chance);
        let preserve_layer =
            preserve_chance > 0.0 && self.rng.random::<f64>() < preserve_chance;
        let Some(flower) = self.flowers.get_mut(key) else {
            return 0.0;
        };
        harvest_flower_entity_with_preserve(
            flower,
            &mut self.harvested_cooldowns,
            self.elapsed_sec,
            raw_wanted_pollen,
            layer_break,
            preserve_layer,
        )
    }

    fn harvest_flower_by_key(
        &mut self,
        key: &str,
        raw_wanted_pollen: f64,
        layer_break: u32,
    ) -> f64 {
        self.harvest_flower_by_key_with_preserve(key, raw_wanted_pollen, layer_break, 0.0)
    }

    fn mark_flower_harvested_by_key(&mut self, key: &str, regrow_dur: f64) {
        if let Some(flower) = self.flowers.get_mut(key) {
            mark_flower_harvested_entity(
                flower,
                &mut self.harvested_cooldowns,
                self.elapsed_sec,
                regrow_dur,
            );
        }
    }

    fn for_each_flower_in_box(
        &self,
        min_x: f64,
        max_x: f64,
        min_y: f64,
        max_y: f64,
        cb: &mut dyn FnMut(&FlowerEntity) -> bool,
    ) {
        let c_min_x = (min_x / CHUNK_SIZE).floor() as i32;
        let c_max_x = (max_x / CHUNK_SIZE).floor() as i32;
        let c_min_y = (min_y / CHUNK_SIZE).floor() as i32;
        let c_max_y = (max_y / CHUNK_SIZE).floor() as i32;

        for cy in c_min_y..=c_max_y {
            for cx in c_min_x..=c_max_x {
                let Some(chunk) = self.chunks.get(&(cx, cy)) else {
                    continue;
                };
                for f_key in &chunk.flower_keys {
                    let Some(f) = self.flowers.get(f_key) else {
                        continue;
                    };
                    if f.x < min_x || f.x > max_x || f.y < min_y || f.y > max_y {
                        continue;
                    }
                    if !cb(f) {
                        return;
                    }
                }
            }
        }
    }

    fn generate_chunk(
        &mut self,
        catalog: &GameCatalog,
        cx: i32,
        cy: i32,
        chunk_key: &str,
        coeff: f64,
    ) -> WorldChunkMeta {
        let base_x = (cx as f64) * CHUNK_SIZE;
        let base_y = (cy as f64) * CHUNK_SIZE;
        let cell = CHUNK_SIZE / (FLOWERS_GRID as f64);
        let mut flower_keys = Vec::new();
        let mut idx: usize = 0;

        for gy in 0..FLOWERS_GRID {
            for gx in 0..FLOWERS_GRID {
                let seed_x = cx * FLOWERS_GRID + gx;
                let seed_y = cy * FLOWERS_GRID + gy;
                let jx = hash2d(seed_x * 17 + 3, seed_y * 31 - 9);
                let jy = hash2d(seed_x * 41 - 5, seed_y * 13 + 7);
                let r_spec = hash2d(seed_x * 89 - 13, seed_y * 97 + 23);
                let r_col = hash2d(seed_x * 101 + 29, seed_y * 107 - 31);
                let r_kind = hash2d(seed_x * 127 - 37, seed_y * 131 + 41);

                let fx = base_x + ((gx as f64) + 0.5) * cell + (jx - 0.5) * 0.8;
                let fy = base_y + ((gy as f64) + 0.5) * cell + (jy - 0.5) * 0.8;

                let Some(field) = get_field_at(catalog, fx, fy) else {
                    continue;
                };

                let pollen_color = pick_flower_pollen_color(field, r_col);
                let special_type = sample_flower_special_type(r_spec, field.golden_chance_mult);
                let base_layers = get_field_base_flower_layers(field);
                let tier_bias = ((base_layers.saturating_sub(1)) as f64) * 0.12;
                let kind: u8 = if special_type != FlowerSpecialType::Normal
                    || r_kind < (0.25 + tier_bias).min(0.68)
                {
                    2
                } else if r_kind < (0.65 + tier_bias * 0.7).min(0.92) {
                    1
                } else {
                    0
                };

                let tier_mult = match kind {
                    2 => 2.15,
                    1 => 1.5,
                    _ => 1.0,
                };
                let type_mult = match special_type {
                    FlowerSpecialType::Golden => 7.2,
                    FlowerSpecialType::Rich => 2.7,
                    FlowerSpecialType::Normal => 1.0,
                };
                let layer_richness = get_field_flower_richness_mult(field);
                let pollen_scale = tier_mult * type_mult;
                let max_pollen = 4.0_f64.max(js_round(
                    13.5 * coeff * field.pollen_mult * layer_richness * pollen_scale,
                ));
                let style = if special_type == FlowerSpecialType::Golden {
                    FlowerStyle::Dandelion
                } else {
                    field.flower_style
                };

                let f_key = format!("{chunk_key}:{idx}");
                let special_layer_bonus: u32 = match special_type {
                    FlowerSpecialType::Golden => 2,
                    FlowerSpecialType::Rich => 1,
                    FlowerSpecialType::Normal => 0,
                };
                let max_layers = 7_u32.min(base_layers + special_layer_bonus);

                let mut pollen = max_pollen;
                let mut layers = max_layers;
                let mut regrow_timer = 0.0;
                let regrow_duration = match special_type {
                    FlowerSpecialType::Golden => 6.8,
                    FlowerSpecialType::Normal => 4.2,
                    FlowerSpecialType::Rich => 5.2,
                };

                if let Some(&until) = self.harvested_cooldowns.get(&f_key) {
                    if self.elapsed_sec >= until {
                        self.harvested_cooldowns.remove(&f_key);
                    } else {
                        pollen = 0.0;
                        layers = 0;
                        regrow_timer = until - self.elapsed_sec;
                    }
                }

                let entity_id = self.next_entity_id;
                self.next_entity_id += 1;

                self.flowers.insert(
                    f_key.clone(),
                    FlowerEntity {
                        key: f_key.clone(),
                        id: entity_id,
                        field_id: field.id,
                        style,
                        tier: kind,
                        pollen_color,
                        x: fx,
                        y: fy,
                        pollen,
                        max_pollen,
                        layers,
                        max_layers,
                        pollen_scale,
                        special_type,
                        regrow_timer,
                        regrow_duration,
                        bounce: 0.0,
                        bloom_pop: 0.0,
                    },
                );
                flower_keys.push(f_key);
                idx += 1;
            }
        }

        WorldChunkMeta {
            cx,
            cy,
            key: chunk_key.to_string(),
            world_x: base_x,
            world_y: base_y,
            flower_keys,
        }
    }

    fn sync_visible_chunks(&mut self, catalog: &GameCatalog, force_rebuild: bool) {
        let range_key = "ALL_FIELDS".to_string();
        if !force_rebuild && range_key == self.last_chunk_range_key && !self.chunks.is_empty() {
            return;
        }
        self.last_chunk_range_key = range_key;

        let world_half = catalog.constants.world_half_size;
        let min_world_cx = (-world_half / CHUNK_SIZE).floor() as i32;
        let max_world_cx = (world_half / CHUNK_SIZE).ceil() as i32 - 1;
        let coeff = get_gather_coefficient(catalog, &self.save);

        let mut field_chunks: BTreeSet<(i32, i32)> = BTreeSet::new();
        for f in &catalog.world.fields {
            let x0 = ((f.cx - f.half_w - 24.0) / CHUNK_SIZE).floor() as i32;
            let x1 = ((f.cx + f.half_w + 24.0) / CHUNK_SIZE).floor() as i32;
            let y0 = ((f.cy - f.half_h - 24.0) / CHUNK_SIZE).floor() as i32;
            let y1 = ((f.cy + f.half_h + 24.0) / CHUNK_SIZE).floor() as i32;
            for cy in y0.max(min_world_cx)..=y1.min(max_world_cx) {
                for cx in x0.max(min_world_cx)..=x1.min(max_world_cx) {
                    field_chunks.insert((cy, cx));
                }
            }
        }

        let mut rebuilt_chunks = Vec::with_capacity(field_chunks.len());
        let mut rebuilt_flower_keys: Vec<(f64, String)> = Vec::new();

        for (cy, cx) in field_chunks {
            let key = format!("{cx},{cy}");
            if !self.chunks.contains_key(&(cx, cy)) {
                let chunk = self.generate_chunk(catalog, cx, cy, &key, coeff);
                self.chunks.insert((cx, cy), chunk);
            }
            rebuilt_chunks.push((cx, cy));
            if let Some(chunk) = self.chunks.get(&(cx, cy)) {
                for f_key in &chunk.flower_keys {
                    if let Some(f) = self.flowers.get(f_key) {
                        rebuilt_flower_keys.push((f.y, f.key.clone()));
                    }
                }
            }
        }

        rebuilt_flower_keys.sort_by(|a, b| a.0.total_cmp(&b.0));
        self.active_flower_keys.clear();
        self.active_flower_key_set.clear();
        for (_, fk) in rebuilt_flower_keys {
            self.active_flower_key_set.insert(fk.clone());
            self.active_flower_keys.push(fk);
        }
        self.visible_chunk_keys = rebuilt_chunks;
    }

    fn resolve_collisions(&mut self, catalog: &GameCatalog) {
        let limit = catalog.constants.world_half_size - 64.0;
        self.player_x = self.player_x.clamp(-limit, limit);
        self.player_y = self.player_y.clamp(-limit, limit);

        let pad = 26.0;
        for field in &catalog.world.fields {
            if is_field_gate_open(&self.save, field.required_bees) {
                continue;
            }
            let min_x = field.cx - field.half_w - pad;
            let max_x = field.cx + field.half_w + pad;
            let min_y = field.cy - field.half_h - pad;
            let max_y = field.cy + field.half_h + pad;
            if self.player_x > min_x
                && self.player_x < max_x
                && self.player_y > min_y
                && self.player_y < max_y
            {
                let d_left = self.player_x - min_x;
                let d_right = max_x - self.player_x;
                let d_top = self.player_y - min_y;
                let d_bot = max_y - self.player_y;
                let m = d_left.min(d_right).min(d_top).min(d_bot);
                if m == d_left {
                    self.player_x = min_x;
                } else if m == d_right {
                    self.player_x = max_x;
                } else if m == d_top {
                    self.player_y = min_y;
                } else {
                    self.player_y = max_y;
                }
                self.pointer_target_active = false;
                self.notify_locked_gate(catalog, field);
            }
        }

        // Коллизия со стеной вертикального 3D-улья, чтобы персонаж не заходил внутрь конструкции
        let plaza = &catalog.constants.hive_plaza;
        let panel_w = 5.0 * 64.0 + 76.0;
        let wall_front_y = plaza.hive_y + WORLD_HIVE_WALL_FRONT_OFFSET_Y;
        let wall_depth = 52.0;
        let hive_pad = 16.0;
        let h_min_x = plaza.hive_x - panel_w * 0.5 - hive_pad;
        let h_max_x = plaza.hive_x + panel_w * 0.5 + hive_pad;
        let h_min_y = wall_front_y - wall_depth - hive_pad;
        let h_max_y = wall_front_y + hive_pad;
        if self.player_x > h_min_x
            && self.player_x < h_max_x
            && self.player_y > h_min_y
            && self.player_y < h_max_y
        {
            let d_left = self.player_x - h_min_x;
            let d_right = h_max_x - self.player_x;
            let d_top = self.player_y - h_min_y;
            let d_bot = h_max_y - self.player_y;
            let m = d_left.min(d_right).min(d_top).min(d_bot);
            if m == d_left {
                self.player_x = h_min_x;
            } else if m == d_right {
                self.player_x = h_max_x;
            } else if m == d_top {
                self.player_y = h_min_y;
            } else {
                self.player_y = h_max_y;
            }
        }

        // Spatial Hash O(1) коллизии со всеми 3D-объектами мира (деревья, скалы, кусты, бордюры, постройки, без цветов)
        self.ground_floor_alt = self.colliders.resolve_player_circle(
            &mut self.player_x,
            &mut self.player_y,
            16.0,
            self.player_altitude,
        );
        self.player_x = self.player_x.clamp(-limit, limit);
        self.player_y = self.player_y.clamp(-limit, limit);
    }

    fn handle_bee_converted_at_hive(
        &mut self,
        catalog: &GameCatalog,
        bee: &BeeActor,
        pollen_amount: f64,
        cell_pos: WorldPoint,
    ) {
        let mut gained = 0.0;
        let mut finished = false;
        let prev_pollen_snap = self.save.pollen;

        if self.save.pollen <= 0.0 {
            finished = true;
        } else {
            let res = convert_pollen_amount(
                catalog,
                &self.save,
                pollen_amount,
                Some(&self.buffs),
                self.elapsed_sec,
            );
            gained = res.honey_gained;
            if res.state.pollen <= 0.0 {
                finished = true;
            }
            self.save = res.state;
        }
        let next_pollen_snap = self.save.pollen;
        self.drain_backpack_colors(prev_pollen_snap, next_pollen_snap);

        if gained > 0.0 {
            if self.convert_sound_timer <= 0.0 {
                self.convert_sound_timer = 0.14;
                self.events.push(SimEvent::Sound(SimSound::ConvertTick));
            }
            self.spawn_particles(cell_pos.x, cell_pos.y, "#FDE047", 2, 70.0);
            self.spawn_honey_orb_to_counter(cell_pos.x, cell_pos.y);
            self.spawn_routine_grouped_text(
                cell_pos.x,
                cell_pos.y - 18.0,
                gained,
                FloatGroupKey::Honey,
                "#F59E0B",
            );
        }

        self.events.push(SimEvent::BeeConvertedAtHive {
            bee_uid: bee.uid.clone(),
            pollen_amount,
            cell_pos,
        });

        if finished {
            self.converting = false;
            self.pending_reset_convert_phases = true;
            self.events.push(SimEvent::Sound(SimSound::SellHoney));
        }
    }
}

/// Скоупированная проекция `EngineRuntimeContext` без пересечения `&mut` заимствований контроллеров.
struct EngineCtxSlice<'a> {
    catalog: &'a GameCatalog,
    world: &'a mut SimWorldState,
    swarm: Option<&'a mut BeeSwarmController>,
    mob_boss: Option<&'a mut MobBossController>,
    token: Option<&'a mut TokenController>,
    sprinkler: Option<&'a mut SprinklerController>,
    world_event: Option<&'a mut WorldEventController>,
}

impl<'a> EngineRuntimeContext for EngineCtxSlice<'a> {
    fn catalog(&self) -> &GameCatalog {
        self.catalog
    }

    fn random_f64(&mut self) -> f64 {
        self.world.rng.random::<f64>()
    }

    fn now_ms(&self) -> u64 {
        self.world.now_ms
    }

    fn get_phase(&self) -> GamePhase {
        self.world.phase
    }

    fn get_elapsed_sec(&self) -> f64 {
        self.world.elapsed_sec
    }

    fn get_player_pos(&self) -> WorldPoint {
        WorldPoint {
            x: self.world.player_x,
            y: self.world.player_y,
        }
    }

    fn get_player_altitude(&self) -> f64 {
        self.world.player_altitude
    }

    fn set_player_pos(&mut self, x: f64, y: f64) {
        self.world.player_x = x;
        self.world.player_y = y;
    }

    fn get_last_move_dir(&self) -> WorldPoint {
        WorldPoint {
            x: self.world.last_move_dir_x,
            y: self.world.last_move_dir_y,
        }
    }

    fn is_player_walking(&self) -> bool {
        self.world.is_walking
    }

    fn get_save_state(&self) -> &GameSaveState {
        &self.world.save
    }

    fn set_save_state(&mut self, updater: &mut dyn FnMut(&GameSaveState) -> GameSaveState) {
        let next = updater(&self.world.save);
        self.world.save = next;
    }

    fn mutate_save_with_env(
        &mut self,
        updater: &mut dyn FnMut(&GameCatalog, &ActiveBuffs, f64, &GameSaveState) -> GameSaveState,
    ) {
        let next = updater(
            self.catalog,
            &self.world.buffs,
            self.world.elapsed_sec,
            &self.world.save,
        );
        self.world.save = next;
    }

    fn get_buffs(&self) -> &ActiveBuffs {
        &self.world.buffs
    }

    fn apply_buff(&mut self, id: BuffId) {
        self.world.buffs = apply_buff_stack(
            self.catalog,
            &self.world.buffs,
            id,
            self.world.elapsed_sec,
            None,
        );
    }

    fn apply_buff_with_duration(&mut self, id: BuffId, duration_sec: Option<f64>) {
        self.world.buffs = apply_buff_stack(
            self.catalog,
            &self.world.buffs,
            id,
            self.world.elapsed_sec,
            duration_sec,
        );
    }

    fn get_max_player_hp(&self, save: &GameSaveState) -> f64 {
        100.0 + get_total_defense_and_hp_bonuses(self.catalog, Some(save)).max_hp_bonus
    }

    fn for_each_flower_in_box(
        &self,
        min_x: f64,
        max_x: f64,
        min_y: f64,
        max_y: f64,
        cb: &mut dyn FnMut(&FlowerEntity) -> bool,
    ) {
        self.world
            .for_each_flower_in_box(min_x, max_x, min_y, max_y, cb);
    }

    fn get_active_flower_by_key(&self, key: &str) -> Option<&FlowerEntity> {
        if self.world.active_flower_key_set.contains(key) {
            self.world.flowers.get(key)
        } else {
            None
        }
    }

    fn is_flower_accessible(&self, f: &FlowerEntity, save: &GameSaveState) -> bool {
        self.catalog
            .field_by_id
            .get(&f.field_id)
            .is_some_and(|fld| is_field_gate_open(save, fld.required_bees))
    }

    fn harvest_flower_by_key(
        &mut self,
        key: &str,
        raw_wanted_pollen: f64,
        layer_break: u32,
    ) -> f64 {
        self.world
            .harvest_flower_by_key(key, raw_wanted_pollen, layer_break)
    }

    fn harvest_flower_by_key_with_preserve(
        &mut self,
        key: &str,
        raw_wanted_pollen: f64,
        layer_break: u32,
        preserve_chance: f64,
    ) -> f64 {
        self.world.harvest_flower_by_key_with_preserve(
            key,
            raw_wanted_pollen,
            layer_break,
            preserve_chance,
        )
    }

    fn mark_flower_harvested_by_key(&mut self, key: &str, regrow_dur: f64) {
        self.world.mark_flower_harvested_by_key(key, regrow_dur);
    }

    fn add_backpack_colors(&mut self, added_by_color: PollenByColor) {
        self.world.add_backpack_colors(added_by_color);
    }

    fn pulse_backpack(&mut self, amount: f64) {
        self.world.backpack_pulse = amount;
        self.world.events.push(SimEvent::PulseBackpack { amount });
    }

    fn notify_backpack_full(&mut self) {
        self.world.notify_backpack_full();
    }

    fn emit_colored_pollen_numbers(&mut self, added_by_color: PollenByColor, x: f64, y: f64) {
        self.world
            .emit_colored_pollen_numbers(self.catalog, added_by_color, x, y);
    }

    fn push_event(&mut self, event: SimEvent) {
        match &event {
            SimEvent::EmitHudSnapshot => {
                self.world.pending_hud_emit = true;
                return;
            }
            SimEvent::ShowBanner {
                text,
                subtext,
                color,
                duration,
            } => {
                self.world.apply_banner(
                    text.clone(),
                    subtext.clone(),
                    color.clone(),
                    duration.unwrap_or(2.2),
                );
            }
            SimEvent::AddTrauma { amount } => {
                self.world.trauma = (self.world.trauma + *amount).min(1.0);
            }
            SimEvent::TriggerElectricFlash { alpha } => {
                self.world.electric_flash = *alpha;
            }
            SimEvent::PulseBackpack { amount } => {
                self.world.backpack_pulse = *amount;
            }
            _ => {}
        }
        self.world.events.push(event);
    }

    fn next_id(&mut self) -> u64 {
        let id = self.world.next_entity_id;
        self.world.next_entity_id += 1;
        id
    }

    fn on_player_defeated(&mut self) {
        self.world.player_x = 0.0;
        self.world.player_y = self.catalog.constants.hive_plaza.pad_y + 24.0;
        self.world.pointer_target_active = false;
        self.world.converting = false;
        self.world.backpack_pollen_colors = PollenByColor::default();
        self.world.save.pollen = 0.0;
        self.world.events.push(SimEvent::PlayerDefeated);
    }

    fn handle_player_defeated_in_challenge(&mut self) -> bool {
        if let Some(world_event) = self.world_event.as_deref_mut() {
            let mut sub = EngineCtxSlice {
                catalog: self.catalog,
                world: self.world,
                swarm: self.swarm.as_deref_mut(),
                mob_boss: self.mob_boss.as_deref_mut(),
                token: self.token.as_deref_mut(),
                sprinkler: self.sprinkler.as_deref_mut(),
                world_event: None,
            };
            world_event.handle_player_defeat_in_challenge(&mut sub)
        } else if self.world.ant_challenge_active_snapshot {
            self.world.pending_challenge_defeat = true;
            true
        } else {
            false
        }
    }

    fn on_boss_amulet_drop(&mut self, offer: BossAmuletDropOffer) {
        self.world.events.push(SimEvent::BossAmuletDrop(offer));
    }

    fn get_mobs(&self) -> &[MobEntity] {
        self.mob_boss.as_deref().map_or(&[], |m| &m.mobs)
    }

    fn get_bosses(&self) -> &[BossEntity] {
        self.mob_boss.as_deref().map_or(&[], |m| &m.bosses)
    }

    fn get_robo_mobs(&self) -> &[RoboMobEntity] {
        self.world_event.as_deref().map_or(&[], |w| &w.robo_mobs)
    }

    fn damage_mob_by_id(&mut self, mob_id: &str, dmg: f64) {
        if let Some(mob_boss) = self.mob_boss.as_deref_mut() {
            let mut sub = EngineCtxSlice {
                catalog: self.catalog,
                world: self.world,
                swarm: self.swarm.as_deref_mut(),
                mob_boss: None,
                token: self.token.as_deref_mut(),
                sprinkler: self.sprinkler.as_deref_mut(),
                world_event: self.world_event.as_deref_mut(),
            };
            mob_boss.damage_mob_by_id(mob_id, dmg, &mut sub);
        }
    }

    fn damage_boss_by_kind(&mut self, boss_kind: BossKind, dmg: f64) {
        if let Some(mob_boss) = self.mob_boss.as_deref_mut() {
            let mut sub = EngineCtxSlice {
                catalog: self.catalog,
                world: self.world,
                swarm: self.swarm.as_deref_mut(),
                mob_boss: None,
                token: self.token.as_deref_mut(),
                sprinkler: self.sprinkler.as_deref_mut(),
                world_event: self.world_event.as_deref_mut(),
            };
            mob_boss.damage_boss_by_kind(boss_kind, dmg, &mut sub);
        }
    }

    fn damage_robo_mob_by_id(&mut self, mob_id: u64, dmg: f64) {
        if let Some(world_event) = self.world_event.as_deref_mut() {
            let mut sub = EngineCtxSlice {
                catalog: self.catalog,
                world: self.world,
                swarm: self.swarm.as_deref_mut(),
                mob_boss: self.mob_boss.as_deref_mut(),
                token: self.token.as_deref_mut(),
                sprinkler: self.sprinkler.as_deref_mut(),
                world_event: None,
            };
            world_event.damage_robo_mob_by_id(mob_id, dmg, &mut sub);
        }
    }

    fn damage_player(&mut self, dmg: f64, attacker_name: &str) {
        if let Some(mob_boss) = self.mob_boss.as_deref_mut() {
            let mut sub = EngineCtxSlice {
                catalog: self.catalog,
                world: self.world,
                swarm: self.swarm.as_deref_mut(),
                mob_boss: None,
                token: self.token.as_deref_mut(),
                sprinkler: self.sprinkler.as_deref_mut(),
                world_event: self.world_event.as_deref_mut(),
            };
            mob_boss.damage_player(dmg, attacker_name, &mut sub);
        }
    }

    fn spawn_ability_token_near_player(&mut self, bee: &BeeActor) {
        if let Some(token) = self.token.as_deref_mut() {
            let mut sub = EngineCtxSlice {
                catalog: self.catalog,
                world: self.world,
                swarm: self.swarm.as_deref_mut(),
                mob_boss: self.mob_boss.as_deref_mut(),
                token: None,
                sprinkler: self.sprinkler.as_deref_mut(),
                world_event: self.world_event.as_deref_mut(),
            };
            token.spawn_near_player(bee, &mut sub);
        }
    }

    fn get_tokens(&self) -> &[AbilityTokenEntity] {
        self.token.as_deref().map_or(&[], |t| &t.tokens)
    }

    fn activate_token_by_id(&mut self, token_id: u64) {
        if let Some(token_ctrl) = self.token.as_deref_mut() {
            if let Some(found) = token_ctrl.tokens.iter().find(|t| t.id == token_id).cloned() {
                let mut sub = EngineCtxSlice {
                    catalog: self.catalog,
                    world: self.world,
                    swarm: self.swarm.as_deref_mut(),
                    mob_boss: self.mob_boss.as_deref_mut(),
                    token: None,
                    sprinkler: self.sprinkler.as_deref_mut(),
                    world_event: self.world_event.as_deref_mut(),
                };
                token_ctrl.activate_token(&found, &mut sub);
            }
        }
    }

    fn get_active_field(&self, save: &GameSaveState) -> CoreResult<FieldDef> {
        if let Some(field) = get_field_at(self.catalog, self.world.player_x, self.world.player_y) {
            return Ok(field.clone());
        }
        get_current_field(self.catalog, save).cloned()
    }

    fn is_player_on_field(&self) -> bool {
        get_field_at(self.catalog, self.world.player_x, self.world.player_y).is_some()
    }

    fn is_converting(&self) -> bool {
        self.world.converting
    }

    fn on_bee_converted_at_hive(
        &mut self,
        bee: &BeeActor,
        pollen_amount: f64,
        cell_pos: WorldPoint,
    ) {
        self.world
            .handle_bee_converted_at_hive(self.catalog, bee, pollen_amount, cell_pos);
    }

    fn on_field_pollen_gathered(&mut self, field_id: FieldId, amount: f64) {
        if let Some(world_event) = self.world_event.as_deref_mut() {
            let mut sub = EngineCtxSlice {
                catalog: self.catalog,
                world: self.world,
                swarm: self.swarm.as_deref_mut(),
                mob_boss: self.mob_boss.as_deref_mut(),
                token: self.token.as_deref_mut(),
                sprinkler: self.sprinkler.as_deref_mut(),
                world_event: None,
            };
            world_event.on_field_pollen_gathered(field_id, amount, &mut sub);
        }
    }

    fn get_world_combat_targets(&self) -> Vec<WorldCombatTarget> {
        let mut list = Vec::new();
        if let Some(world_event) = self.world_event.as_deref() {
            if world_event
                .ant_challenge
                .as_ref()
                .is_some_and(|c| c.active)
            {
                for mob in &world_event.ant_mobs {
                    if mob.hp <= 0.0 {
                        continue;
                    }
                    let speed = self
                        .catalog
                        .ant_mob_by_kind
                        .get(&mob.kind)
                        .map_or(110.0, |d| d.speed);
                    list.push(WorldCombatTarget {
                        key: format!("ant:{}", mob.id),
                        kind: WorldCombatTargetKind::AntMob(mob.id),
                        x: mob.x,
                        y: mob.y,
                        speed,
                        hit_radius: 30.0,
                        is_boss: false,
                    });
                }
            }
            if let Some(bug) = &world_event.stick_bug {
                if bug.active {
                    for totem in &world_event.stick_totems {
                        if totem.hp <= 0.0 {
                            continue;
                        }
                        list.push(WorldCombatTarget {
                            key: format!("totem:{}", totem.id),
                            kind: WorldCombatTargetKind::StickTotem(totem.id),
                            x: totem.x,
                            y: totem.y,
                            speed: 0.0,
                            hit_radius: 34.0,
                            is_boss: false,
                        });
                    }
                    list.push(WorldCombatTarget {
                        key: "stick_bug".to_string(),
                        kind: WorldCombatTargetKind::StickBug,
                        x: bug.x,
                        y: bug.y,
                        speed: 125.0,
                        hit_radius: 38.0,
                        is_boss: true,
                    });
                }
            }
        }
        list
    }

    fn apply_world_combat_target_damage(&mut self, kind: WorldCombatTargetKind, dmg: f64) {
        match kind {
            WorldCombatTargetKind::AntMob(mob_id) => {
                if let Some(world_event) = self.world_event.as_deref_mut() {
                    let mut sub = EngineCtxSlice {
                        catalog: self.catalog,
                        world: self.world,
                        swarm: self.swarm.as_deref_mut(),
                        mob_boss: self.mob_boss.as_deref_mut(),
                        token: self.token.as_deref_mut(),
                        sprinkler: self.sprinkler.as_deref_mut(),
                        world_event: None,
                    };
                    world_event.damage_ant_mob_by_id(mob_id, dmg, &mut sub);
                }
            }
            WorldCombatTargetKind::StickTotem(totem_id) => {
                if let Some(world_event) = self.world_event.as_deref_mut() {
                    let mut sub = EngineCtxSlice {
                        catalog: self.catalog,
                        world: self.world,
                        swarm: self.swarm.as_deref_mut(),
                        mob_boss: self.mob_boss.as_deref_mut(),
                        token: self.token.as_deref_mut(),
                        sprinkler: self.sprinkler.as_deref_mut(),
                        world_event: None,
                    };
                    world_event.damage_stick_totem_by_id(totem_id, dmg, &mut sub);
                }
            }
            WorldCombatTargetKind::StickBug => {
                if let Some(world_event) = self.world_event.as_deref_mut() {
                    let mut sub = EngineCtxSlice {
                        catalog: self.catalog,
                        world: self.world,
                        swarm: self.swarm.as_deref_mut(),
                        mob_boss: self.mob_boss.as_deref_mut(),
                        token: self.token.as_deref_mut(),
                        sprinkler: self.sprinkler.as_deref_mut(),
                        world_event: None,
                    };
                    world_event.damage_stick_bug(dmg, &mut sub);
                }
            }
        }
    }

    fn try_attack_world_event_target(
        &mut self,
        player_x: f64,
        player_y: f64,
        bee_x: f64,
        bee_y: f64,
        dmg: f64,
    ) -> bool {
        let Some(world_event) = self.world_event.as_deref_mut() else {
            return false;
        };
        if world_event
            .ant_challenge
            .as_ref()
            .is_some_and(|c| c.active)
        {
            let mut sub = EngineCtxSlice {
                catalog: self.catalog,
                world: self.world,
                swarm: self.swarm.as_deref_mut(),
                mob_boss: self.mob_boss.as_deref_mut(),
                token: self.token.as_deref_mut(),
                sprinkler: self.sprinkler.as_deref_mut(),
                world_event: None,
            };
            if world_event.damage_ant_target(bee_x, bee_y, 260.0, dmg, &mut sub) {
                return true;
            }
        }
        let Some(bug) = world_event.stick_bug.as_ref() else {
            return false;
        };
        if !bug.active {
            return false;
        }
        let near_totem = world_event.stick_totems.iter().any(|t| {
            t.hp > 0.0
                && (t.x - player_x).hypot(t.y - player_y) <= 280.0
                && (t.x - bee_x).hypot(t.y - bee_y) <= 260.0
        });
        let near_bug = (bug.x - player_x).hypot(bug.y - player_y) <= 300.0
            && (bug.x - bee_x).hypot(bug.y - bee_y) <= 280.0;
        if !near_totem && !near_bug {
            return false;
        }
        let mut sub = EngineCtxSlice {
            catalog: self.catalog,
            world: self.world,
            swarm: self.swarm.as_deref_mut(),
            mob_boss: self.mob_boss.as_deref_mut(),
            token: self.token.as_deref_mut(),
            sprinkler: self.sprinkler.as_deref_mut(),
            world_event: None,
        };
        world_event.damage_stick_target(bee_x, bee_y, 260.0, dmg, &mut sub)
    }
}

/// Чистый детерминированный движок симуляции мира (`SwarmCanvasEngine` без Canvas2D и DOM).
#[derive(Debug, Clone)]
pub struct SwarmSimulationEngine {
    catalog: GameCatalog,
    world: SimWorldState,
    swarm_ctrl: BeeSwarmController,
    mob_boss_ctrl: MobBossController,
    token_ctrl: TokenController,
    sprinkler_ctrl: SprinklerController,
    world_event_ctrl: WorldEventController,
}

impl SwarmSimulationEngine {
    /// Создаёт движок на глобальном каталоге с начальным сохранением.
    pub fn new(initial_save: GameSaveState) -> CoreResult<Self> {
        let catalog = global_catalog()?.clone();
        let now_ms = initial_save.last_saved_at_ms.unwrap_or(0);
        Ok(Self::with_catalog(
            catalog,
            initial_save,
            0xBEE5_0000_2026_0001,
            now_ms,
        ))
    }

    /// Создаёт движок с явным каталогом, seed ГСЧ и начальной временной меткой `now_ms`.
    pub fn with_catalog(
        catalog: GameCatalog,
        initial_save: GameSaveState,
        seed: u64,
        now_ms: u64,
    ) -> Self {
        let world = SimWorldState::new(&catalog, initial_save, seed, now_ms);
        let mut engine = Self {
            catalog,
            world,
            swarm_ctrl: BeeSwarmController::new(),
            mob_boss_ctrl: MobBossController::new(),
            token_ctrl: TokenController::new(),
            sprinkler_ctrl: SprinklerController::new(),
            world_event_ctrl: WorldEventController::new(),
        };

        let save_snap = engine.world.save.clone();
        engine.swarm_ctrl.init_from_save(&save_snap);
        engine.sync_bees(&save_snap);
        engine.world.sync_visible_chunks(&engine.catalog, true);
        {
            let mut ctx = EngineCtxSlice {
                catalog: &engine.catalog,
                world: &mut engine.world,
                swarm: Some(&mut engine.swarm_ctrl),
                mob_boss: None,
                token: Some(&mut engine.token_ctrl),
                sprinkler: Some(&mut engine.sprinkler_ctrl),
                world_event: Some(&mut engine.world_event_ctrl),
            };
            engine.mob_boss_ctrl.init(&save_snap, &mut ctx);
        }
        let max_hp = engine.get_max_player_hp(&save_snap);
        engine.mob_boss_ctrl.reset_player_hp(max_hp);
        engine.flush_pending();
        engine
    }

    /// Каталог игры.
    pub fn catalog(&self) -> &GameCatalog {
        &self.catalog
    }

    /// Текущее состояние мира симуляции (только для чтения).
    pub fn world(&self) -> &SimWorldState {
        &self.world
    }

    /// Текущее сохранение игры.
    pub fn save(&self) -> &GameSaveState {
        &self.world.save
    }

    /// Заменяет текущее сохранение (например, при действиях UI-магазина/инвентаря в `game`).
    pub fn replace_save_state(&mut self, next: GameSaveState) {
        self.world.save = next;
    }

    /// Изменяет сохранение через замыкание и помечает необходимость синхронизации HUD при изменении.
    pub fn mutate_save<F>(&mut self, updater: F)
    where
        F: FnOnce(&GameCatalog, &GameSaveState) -> GameSaveState,
    {
        self.world.save = updater(&self.catalog, &self.world.save);
        self.emit_hud_snapshot();
    }

    /// Обновляет текущую временную метку в миллисекундах (для реального времени UI/офлайна).
    pub fn set_now_ms(&mut self, now_ms: u64) {
        self.world.now_ms = now_ms;
    }

    /// Включает/выключает сбор `debug_stats` в `HudSnapshot`.
    pub fn set_debug_mode(&mut self, enabled: bool, fps: f64, frame_ms: f64) {
        self.world.is_debug_mode = enabled;
        self.world.debug_fps = fps;
        self.world.debug_frame_ms = frame_ms;
    }

    /// Read-only доступ к подконтроллерам и сущностям для слоя презентации (`game`).
    pub fn swarm(&self) -> &BeeSwarmController {
        &self.swarm_ctrl
    }

    pub fn mobs_and_bosses(&self) -> &MobBossController {
        &self.mob_boss_ctrl
    }

    pub fn tokens(&self) -> &TokenController {
        &self.token_ctrl
    }

    pub fn sprinklers(&self) -> &SprinklerController {
        &self.sprinkler_ctrl
    }

    pub fn world_events(&self) -> &WorldEventController {
        &self.world_event_ctrl
    }

    pub fn latest_hud_snapshot(&self) -> Option<&HudSnapshot> {
        self.world.latest_hud_snapshot.as_ref()
    }

    /// Забирает накопленные визуальные/звуковые/UI-события текущего тика.
    pub fn drain_events(&mut self) -> Vec<SimEvent> {
        std::mem::take(&mut self.world.events)
    }

    fn get_max_player_hp(&self, save: &GameSaveState) -> f64 {
        100.0 + get_total_defense_and_hp_bonuses(&self.catalog, Some(save)).max_hp_bonus
    }

    fn flush_pending(&mut self) {
        if self.world.pending_reset_convert_phases {
            self.world.pending_reset_convert_phases = false;
            for b in &mut self.swarm_ctrl.bee_actors {
                b.convert_phase = Some(BeeConvertPhase::ToPlayer);
                b.convert_pollen_carry = 0.0;
            }
        }
        if self.world.pending_challenge_defeat {
            self.world.pending_challenge_defeat = false;
            let mut ctx = EngineCtxSlice {
                catalog: &self.catalog,
                world: &mut self.world,
                swarm: Some(&mut self.swarm_ctrl),
                mob_boss: Some(&mut self.mob_boss_ctrl),
                token: Some(&mut self.token_ctrl),
                sprinkler: Some(&mut self.sprinkler_ctrl),
                world_event: None,
            };
            self.world_event_ctrl
                .handle_player_defeat_in_challenge(&mut ctx);
        }
        if self.world.pending_hud_emit {
            self.world.pending_hud_emit = false;
            self.emit_hud_snapshot();
        }
    }

    pub fn set_phase(&mut self, phase: GamePhase) {
        self.world.phase = phase;
        if phase != GamePhase::Playing {
            self.world.keys.clear();
            self.world.pointer_target_active = false;
            self.world.is_walking = false;
        }
        if phase == GamePhase::Paused {
            self.emit_hud_snapshot();
        }
    }

    pub fn clear_inputs(&mut self) {
        self.world.keys.clear();
        self.world.pointer_target_active = false;
    }

    pub fn handle_key_down(&mut self, code: &str) {
        self.world.keys.insert(code.to_string());
    }

    pub fn handle_key_up(&mut self, code: &str) {
        self.world.keys.remove(code);
    }

    pub fn handle_pointer_move_world(&mut self, world_x: f64, world_y: f64, is_down: bool) {
        if self.world.phase != GamePhase::Playing {
            return;
        }
        if is_down && self.world.save.click_to_move.unwrap_or(false) {
            self.world.target_world_x = world_x;
            self.world.target_world_y = world_y;
            self.world.pointer_target_active = true;
        }
    }

    pub fn handle_pointer_down_world(&mut self, world_x: f64, world_y: f64) {
        if self.world.phase != GamePhase::Playing {
            return;
        }

        let save_now = self.world.save.clone();
        let slot_map = get_hive_slot_map(
            &self.catalog,
            &save_now.bees,
            self.catalog.constants.max_hive_slots,
        );
        let unlocked = self.catalog.constants.max_hive_slots.min(save_now.hive_slots) as usize;
        for (idx, maybe_bee) in slot_map.iter().enumerate().take(unlocked) {
            let Some(bee_in_slot) = maybe_bee else {
                continue;
            };
            let cell_pos = get_hive_cell_world_position(&self.catalog, idx);
            if (world_x - cell_pos.x).hypot(world_y - cell_pos.y) <= 34.0 {
                self.world.pointer_target_active = false;
                self.world.selected_bee_uid = Some(bee_in_slot.uid.clone());
                self.world.events.push(SimEvent::SelectHiveBee {
                    bee_uid: bee_in_slot.uid.clone(),
                });
                self.emit_hud_snapshot();
                return;
            }
        }

        let bs = self.catalog.constants.blender_station_pos;
        if (world_x - bs.x).hypot(world_y - bs.y) <= 64.0
            && (self.world.player_x - bs.x).hypot(self.world.player_y - bs.y)
                <= bs.interact_radius + 150.0
        {
            self.world.pointer_target_active = false;
            self.world.events.push(SimEvent::OpenBlender);
            return;
        }

        let rs = self.catalog.constants.robo_station_pos;
        if (world_x - rs.x).hypot(world_y - rs.y) <= 64.0
            && (self.world.player_x - rs.x).hypot(self.world.player_y - rs.y)
                <= rs.interact_radius + 150.0
        {
            self.world.pointer_target_active = false;
            self.world.events.push(SimEvent::OpenRoboTerminal);
            return;
        }

        if save_now.click_to_move.unwrap_or(false) {
            self.world.target_world_x = world_x;
            self.world.target_world_y = world_y;
            self.world.pointer_target_active = true;
        } else {
            self.world.pointer_target_active = false;
            // Взмах всегда выполняется строго вперёд по текущему направлению героя
            // (клик сзади или сбоку никогда не разворачивает персонажа назад).
            if get_field_at(&self.catalog, self.world.player_x, self.world.player_y).is_some() {
                self.trigger_net_swing();
            }
        }
    }

    /// Поворачивает орбиту камеры (`yaw` и `pitch`) по дельте ПКМ.
    pub fn orbit_camera(&mut self, delta_yaw: f64, delta_pitch: f64) {
        if delta_yaw.is_finite() {
            let next = (self.world.camera_yaw + delta_yaw).rem_euclid(PI * 2.0);
            self.world.camera_yaw = if next > PI { next - PI * 2.0 } else { next };
        }
        if delta_pitch.is_finite() {
            self.world.camera_pitch = (self.world.camera_pitch + delta_pitch).clamp(-0.55, 1.42);
        }
    }

    /// Устанавливает список 3D-коллайдеров мира для быстрых Spatial Hash столкновений.
    pub fn set_world_colliders(&mut self, colliders: Vec<StaticCollider>) {
        self.world.colliders.rebuild(colliders);
    }

    /// Инициирует прыжок игрока (`Space`), если персонаж на земле или на опоре.
    pub fn trigger_player_jump(&mut self) -> bool {
        if self.world.phase != GamePhase::Playing {
            return false;
        }
        if !self.world.player_grounded
            && (self.world.player_altitude - self.world.ground_floor_alt) > 2.0
        {
            return false;
        }
        self.world.player_vz = 520.0;
        self.world.player_grounded = false;
        self.world.scale_x = 0.88;
        self.world.scale_y = 1.15;
        self.world.spawn_particles(
            self.world.player_x,
            self.world.player_y + 4.0,
            "#FDE68A",
            4,
            72.0,
        );
        true
    }

    pub fn handle_pointer_up(&mut self) {}

    /// Выбирает пчелу на вертикальной 3D-стене улья по попаданию луча `(sim_x, sim_altitude)`.
    pub fn handle_hive_wall_click(&mut self, sim_x: f64, sim_altitude: f64) -> bool {
        if self.world.phase != GamePhase::Playing {
            return false;
        }
        let save_now = self.world.save.clone();
        let slot_map = get_hive_slot_map(
            &self.catalog,
            &save_now.bees,
            self.catalog.constants.max_hive_slots,
        );
        let unlocked = self.catalog.constants.max_hive_slots.min(save_now.hive_slots) as usize;
        for (idx, maybe_bee) in slot_map.iter().enumerate().take(unlocked) {
            let Some(bee_in_slot) = maybe_bee else {
                continue;
            };
            let (cell_pos, cell_alt) = get_hive_cell_3d_position(&self.catalog, idx);
            if (sim_x - cell_pos.x).hypot(sim_altitude - cell_alt) <= 34.0 {
                self.world.pointer_target_active = false;
                self.world.selected_bee_uid = Some(bee_in_slot.uid.clone());
                self.world.events.push(SimEvent::SelectHiveBee {
                    bee_uid: bee_in_slot.uid.clone(),
                });
                self.emit_hud_snapshot();
                return true;
            }
        }
        false
    }

    pub fn announce_banner(&mut self, text: &str, color: Option<&str>, subtext: Option<&str>) {
        self.world
            .show_banner(text, subtext, color.unwrap_or("#FDE047"), 2.2);
        self.flush_pending();
    }

    pub fn resize(&mut self, viewport_width: f64, viewport_height: f64) {
        self.world.width = viewport_width.max(320.0);
        self.world.height = viewport_height.max(320.0);
        self.world.camera_zoom =
            get_responsive_camera_zoom(self.world.width) * self.world.user_zoom_scale;
        self.world.camera_x =
            self.world.player_x - (self.world.width / self.world.camera_zoom) * 0.5;
        self.world.camera_y =
            self.world.player_y - (self.world.height / self.world.camera_zoom) * 0.5;
        self.world.sync_visible_chunks(&self.catalog, true);
    }

    pub fn set_zoom_scale(&mut self, scale: f64) {
        let clamped = (js_round(scale * 20.0) / 20.0).clamp(0.5, 2.0);
        if (clamped - self.world.user_zoom_scale).abs() < 0.001 {
            return;
        }
        self.world.user_zoom_scale = clamped;
        self.world.camera_zoom =
            get_responsive_camera_zoom(self.world.width) * self.world.user_zoom_scale;
        self.world.camera_x =
            self.world.player_x - (self.world.width / self.world.camera_zoom) * 0.5;
        self.world.camera_y =
            self.world.player_y - (self.world.height / self.world.camera_zoom) * 0.5;
        self.world.sync_visible_chunks(&self.catalog, true);
        self.emit_hud_snapshot();
    }

    pub fn adjust_zoom(&mut self, delta: f64) {
        self.set_zoom_scale(self.world.user_zoom_scale + delta);
    }

    pub fn set_selected_bee_uid(&mut self, uid: Option<String>) {
        self.world.selected_bee_uid = uid;
        self.emit_hud_snapshot();
    }

    pub fn set_language(&mut self, lang: AppLanguage) {
        self.world.save.language = Some(lang);
        self.emit_hud_snapshot();
    }

    pub fn is_in_hive_zone(&self) -> bool {
        let plaza = &self.catalog.constants.hive_plaza;
        (self.world.player_x - plaza.pad_x).hypot(self.world.player_y - plaza.pad_y)
            <= HIVE_ZONE_RADIUS
    }

    pub fn notify_location_changed(&mut self) {
        let save_snap = self.world.save.clone();
        let pad_y = self.catalog.constants.hive_plaza.pad_y;
        self.world.player_x = 0.0;
        self.world.player_y = pad_y + 24.0;
        self.world.target_world_x = 0.0;
        self.world.target_world_y = pad_y + 24.0;
        self.world.pointer_target_active = false;
        self.world.player_altitude = 0.0;
        self.world.player_vz = 0.0;
        self.world.player_grounded = true;
        let max_hp = self.get_max_player_hp(&save_snap);
        self.mob_boss_ctrl.reset_player_hp(max_hp);
        self.world.backpack_pollen_colors = if save_snap.pollen > 0.0 {
            PollenByColor {
                white: save_snap.pollen,
                blue: 0.0,
                red: 0.0,
            }
        } else {
            PollenByColor::default()
        };
        self.sprinkler_ctrl.clear();
        self.world.active_sprinkler_zones.clear();
        self.world_event_ctrl.clear();
        self.world.camera_x =
            self.world.player_x - (self.world.width / self.world.camera_zoom) * 0.5;
        self.world.camera_y =
            self.world.player_y - (self.world.height / self.world.camera_zoom) * 0.5;
        self.world.last_announced_field_id = Some(save_snap.field_id);

        self.token_ctrl.clear();
        self.world.chunks.clear();
        self.world.flowers.clear();
        self.world.active_flower_keys.clear();
        self.world.active_flower_key_set.clear();
        self.world.harvested_cooldowns.clear();
        self.world.sync_visible_chunks(&self.catalog, true);
        {
            let mut ctx = EngineCtxSlice {
                catalog: &self.catalog,
                world: &mut self.world,
                swarm: Some(&mut self.swarm_ctrl),
                mob_boss: None,
                token: Some(&mut self.token_ctrl),
                sprinkler: Some(&mut self.sprinkler_ctrl),
                world_event: Some(&mut self.world_event_ctrl),
            };
            self.mob_boss_ctrl.init(&save_snap, &mut ctx);
        }
        self.sync_bees(&save_snap);
        self.swarm_ctrl
            .reset_positions_near(self.world.player_x, self.world.player_y);
        self.flush_pending();
        self.emit_hud_snapshot();
    }

    pub fn sync_bees(&mut self, state: &GameSaveState) {
        let mut ctx = EngineCtxSlice {
            catalog: &self.catalog,
            world: &mut self.world,
            swarm: None,
            mob_boss: Some(&mut self.mob_boss_ctrl),
            token: Some(&mut self.token_ctrl),
            sprinkler: Some(&mut self.sprinkler_ctrl),
            world_event: Some(&mut self.world_event_ctrl),
        };
        self.swarm_ctrl.sync_bees(state, &mut ctx);
        self.flush_pending();
    }

    /// Выполняет один шаг симуляции (`raw_dt` в секундах, сдвигает `now_ms`).
    pub fn step(&mut self, raw_dt: f64) {
        let dt = if raw_dt.is_finite() {
            raw_dt.clamp(0.0, 0.05)
        } else {
            0.0
        };
        let next_now = self
            .world
            .now_ms
            .saturating_add(js_round(dt * 1000.0).max(0.0) as u64);
        self.step_at(raw_dt, next_now);
    }

    /// Выполняет один шаг симуляции с явным epoch `now_ms`.
    pub fn step_at(&mut self, raw_dt: f64, now_ms: u64) {
        self.world.now_ms = now_ms;
        if self.world.phase == GamePhase::Paused {
            return;
        }
        let dt = if raw_dt.is_finite() {
            raw_dt.clamp(0.0, 0.05)
        } else {
            0.0
        };
        self.update(dt);
    }

    fn current_tool_cloned(&self, save: &GameSaveState) -> ToolDef {
        if let Ok(t) = get_current_tool(&self.catalog, save) {
            return t.clone();
        }
        self.catalog.equipment.tools[0].clone()
    }

    fn current_active_field(&self, save: &GameSaveState) -> FieldDef {
        if let Some(f) = get_field_at(&self.catalog, self.world.player_x, self.world.player_y) {
            return f.clone();
        }
        if let Ok(f) = get_current_field(&self.catalog, save) {
            return f.clone();
        }
        self.catalog.world.fields[0].clone()
    }

    fn update(&mut self, dt: f64) {
        if self.world.phase == GamePhase::Paused {
            return;
        }

        self.world.elapsed_sec += dt;
        self.world.full_warn_cooldown = (self.world.full_warn_cooldown - dt).max(0.0);
        self.world.gate_warn_cooldown = (self.world.gate_warn_cooldown - dt).max(0.0);

        if self.world.banner_timer > 0.0 {
            self.world.banner_timer -= dt;
            if self.world.banner_timer <= 0.0 {
                self.world.active_banner = None;
            }
        }

        let save = self.world.save.clone();
        let backpack_full = is_backpack_full(
            &self.catalog,
            &save,
            Some(&self.world.buffs),
            self.world.elapsed_sec,
        );
        let active_tool = self.current_tool_cloned(&save);

        let need_bee_sync = self.swarm_ctrl.bee_actors.len() != save.bees.len()
            || self.swarm_ctrl.bee_actors.iter().enumerate().any(|(i, b)| {
                save.bees.get(i).map(|sb| sb.uid.as_str()) != Some(b.uid.as_str())
            });
        if need_bee_sync {
            self.sync_bees(&save);
        }

        let haste_stacks =
            get_active_buff_stacks(Some(&self.world.buffs), BuffId::Haste, self.world.elapsed_sec);
        let oil_stacks = get_active_buff_stacks(
            Some(&self.world.buffs),
            BuffId::OilBoost,
            self.world.elapsed_sec,
        );
        let smoothie_stacks = get_active_buff_stacks(
            Some(&self.world.buffs),
            BuffId::SuperSmoothieBoost,
            self.world.elapsed_sec,
        );
        let glitched_drive_stacks = get_active_buff_stacks(
            Some(&self.world.buffs),
            BuffId::GlitchedDriveBoost,
            self.world.elapsed_sec,
        );
        let gifted_hasty = save
            .bees
            .iter()
            .any(|b| b.gifted.unwrap_or(false) && b.species_id == BeeSpeciesId::Hasty);
        let gear_speed_mult = 1.0 + get_total_speed_bonus(&self.catalog, Some(&save));
        let speed_factor = (1.0
            + (haste_stacks as f64) * self.catalog.constants.haste_player_speed_per_stack
            + if oil_stacks > 0 { 0.2 } else { 0.0 }
            + if smoothie_stacks > 0 { 0.15 } else { 0.0 }
            + if glitched_drive_stacks > 0 { 0.2 } else { 0.0 })
            * if gifted_hasty { 1.15 } else { 1.0 }
            * gear_speed_mult;

        let mut raw_right = 0.0_f64;
        let mut raw_fwd = 0.0_f64;

        if self.world.phase == GamePhase::Playing {
            if self.world.keys.contains("KeyW") || self.world.keys.contains("ArrowUp") {
                raw_fwd += 1.0;
            }
            if self.world.keys.contains("KeyS") || self.world.keys.contains("ArrowDown") {
                raw_fwd -= 1.0;
            }
            if self.world.keys.contains("KeyA") || self.world.keys.contains("ArrowLeft") {
                raw_right -= 1.0;
            }
            if self.world.keys.contains("KeyD") || self.world.keys.contains("ArrowRight") {
                raw_right += 1.0;
            }

            let cos_yaw = self.world.camera_yaw.cos();
            let sin_yaw = self.world.camera_yaw.sin();
            let dx_dir = raw_right * cos_yaw + raw_fwd * (-sin_yaw);
            let dy_dir = raw_right * (-sin_yaw) + raw_fwd * (-cos_yaw);

            if raw_right != 0.0 || raw_fwd != 0.0 {
                self.world.pointer_target_active = false;
                let len = dx_dir.hypot(dy_dir);
                let len = if len == 0.0 { 1.0 } else { len };
                let nx = dx_dir / len;
                let ny = dy_dir / len;
                let speed_px = self.catalog.constants.player_base_speed * speed_factor;
                self.world.player_x += nx * speed_px * dt;
                self.world.player_y += ny * speed_px * dt;
                self.world.last_move_dir_x = nx;
                self.world.last_move_dir_y = ny;
                self.world.look_angle = ny.atan2(nx);
                if raw_right != 0.0 {
                    self.world.player_facing = if raw_right > 0.0 { 1 } else { -1 };
                }
                self.world.is_walking = true;
                self.world.walk_speed_ratio = 1.0;
            } else if self.world.pointer_target_active && save.click_to_move.unwrap_or(false) {
                let diff_x = self.world.target_world_x - self.world.player_x;
                let diff_y = self.world.target_world_y - self.world.player_y;
                let dist_px = diff_x.hypot(diff_y);
                if dist_px <= 8.0 {
                    self.world.pointer_target_active = false;
                    self.world.is_walking = false;
                    self.world.walk_speed_ratio = 0.0;
                } else {
                    let step_px = dist_px.min(
                        self.catalog.constants.player_base_speed
                            * self.catalog.constants.player_click_speed_mult
                            * speed_factor
                            * dt,
                    );
                    let nx = diff_x / dist_px;
                    let ny = diff_y / dist_px;
                    self.world.player_x += nx * step_px;
                    self.world.player_y += ny * step_px;
                    self.world.last_move_dir_x = nx;
                    self.world.last_move_dir_y = ny;
                    self.world.look_angle = ny.atan2(nx);
                    let dot_right = nx * cos_yaw + ny * (-sin_yaw);
                    if dot_right.abs() > 0.12 {
                        self.world.player_facing = if dot_right > 0.0 { 1 } else { -1 };
                    }
                    self.world.is_walking = true;
                    self.world.walk_speed_ratio = 1.0;
                }
            } else {
                self.world.is_walking = false;
                self.world.walk_speed_ratio = (self.world.walk_speed_ratio - dt * 8.0).max(0.0);
            }

            self.world.resolve_collisions(&self.catalog);

            // Вертикальная физика прыжка и гравитация игрока (с опорой на проходимые 3D-объекты)
            let floor_alt = self.world.ground_floor_alt;
            if !self.world.player_grounded
                || self.world.player_altitude > floor_alt
                || self.world.player_vz.abs() > 1e-6
            {
                self.world.player_vz -= 1380.0 * dt;
                self.world.player_altitude += self.world.player_vz * dt;
                if self.world.player_altitude <= floor_alt {
                    if !self.world.player_grounded && self.world.player_vz < -120.0 {
                        self.world.scale_x = 1.16;
                        self.world.scale_y = 0.84;
                    }
                    self.world.player_altitude = floor_alt;
                    self.world.player_vz = 0.0;
                    self.world.player_grounded = true;
                } else {
                    self.world.player_grounded = false;
                }
            }

            if self.world.converting && !self.is_in_hive_zone() {
                self.world.converting = false;
            }

            self.world.field_check_accum += dt;
            if self.world.field_check_accum >= 0.2 {
                self.world.field_check_accum = 0.0;
                if let Some(cur_field) =
                    get_field_at(&self.catalog, self.world.player_x, self.world.player_y)
                {
                    if Some(cur_field.id) != self.world.last_announced_field_id {
                        self.world.last_announced_field_id = Some(cur_field.id);
                        let res = discover_field(&self.world.save, cur_field.id);
                        self.world.save = res.state;
                        if res.first_time {
                            self.world.events.push(SimEvent::Sound(SimSound::Success));
                        }
                    }
                } else {
                    self.world.last_announced_field_id = None;
                }
            }
        } else if self.world.phase == GamePhase::Title {
            self.world.player_x = (self.world.elapsed_sec * 0.35).sin() * 140.0;
            self.world.player_y = 640.0 + (self.world.elapsed_sec * 0.45).cos() * 70.0;
            let vx = (self.world.elapsed_sec * 0.35).cos();
            let vy = -(self.world.elapsed_sec * 0.45).sin();
            self.world.player_facing = if vx >= 0.0 { 1 } else { -1 };
            self.world.look_angle = vy.atan2(vx);
            self.world.is_walking = true;
            self.world.walk_speed_ratio = 0.45;
        } else {
            self.world.is_walking = false;
            self.world.walk_speed_ratio = 0.0;
        }

        let desired_cam_x =
            self.world.player_x - (self.world.width / self.world.camera_zoom) * 0.5;
        let desired_cam_y =
            self.world.player_y - (self.world.height / self.world.camera_zoom) * 0.5;
        let cam_lerp = (dt * 10.0).min(1.0);
        self.world.camera_x += (desired_cam_x - self.world.camera_x) * cam_lerp;
        self.world.camera_y += (desired_cam_y - self.world.camera_y) * cam_lerp;

        self.world.sync_visible_chunks(&self.catalog, false);
        self.world.active_sprinkler_zones = self
            .sprinkler_ctrl
            .collect_active_zones(&self.catalog);

        if self.world.is_walking {
            let cycle_rate = if self.world.phase == GamePhase::Title {
                5.0
            } else {
                10.5 * speed_factor
            };
            self.world.run_cycle += dt * cycle_rate;
        }

        let scale_lerp = (dt * 14.0).min(1.0);
        self.world.scale_x += (1.0 - self.world.scale_x) * scale_lerp;
        self.world.scale_y += (1.0 - self.world.scale_y) * scale_lerp;
        self.world.backpack_pulse = (self.world.backpack_pulse - dt * 3.0).max(0.0);
        self.world.trauma = (self.world.trauma - dt * 2.8).max(0.0);
        self.world.electric_flash = (self.world.electric_flash - dt * 3.8).max(0.0);
        self.world.swing_cooldown = (self.world.swing_cooldown - dt).max(0.0);
        self.world.swing_anim_timer = (self.world.swing_anim_timer - dt).max(0.0);

        let cur_coeff = get_gather_coefficient(&self.catalog, &self.world.save);
        let cloud_boost = if get_active_buff_stacks(
            Some(&self.world.buffs),
            BuffId::CloudBoost,
            self.world.elapsed_sec,
        ) > 0
        {
            1.2
        } else {
            1.0
        };
        let mut regrown_keys = Vec::new();
        for f_key in &self.world.active_flower_keys {
            if let Some(f) = self.world.flowers.get_mut(f_key) {
                if f.bounce > 0.0 {
                    f.bounce = (f.bounce - dt * 5.2).max(0.0);
                }
                if f.bloom_pop > 0.0 {
                    f.bloom_pop = (f.bloom_pop - dt * 2.8).max(0.0);
                }
                if f.pollen <= 0.0 && f.regrow_timer > 0.0 {
                    let regrow_boost = self.sprinkler_ctrl.get_regrow_boost_at(
                        &self.catalog,
                        f.field_id,
                        f.x,
                        f.y,
                    );
                    f.regrow_timer -= dt * regrow_boost * cloud_boost;
                    if f.regrow_timer <= 0.0 {
                        f.regrow_timer = 0.0;
                        let field_opt = self
                            .catalog
                            .field_by_id
                            .get(&f.field_id)
                            .or_else(|| self.catalog.world.fields.first());
                        let field_mult = field_opt.map_or(1.0, |fld| fld.pollen_mult);
                        let layer_richness =
                            field_opt.map_or(1.0, get_field_flower_richness_mult);
                        f.max_pollen = 4.0_f64.max(js_round(
                            10.5 * cur_coeff * field_mult * layer_richness * f.pollen_scale,
                        ));
                        f.pollen = f.max_pollen;
                        f.layers = f.max_layers;
                        f.bloom_pop = 1.0;
                        regrown_keys.push(f.key.clone());
                    }
                }
            }
        }
        for k in regrown_keys {
            self.world.harvested_cooldowns.remove(&k);
        }

        self.world.prune_cooldown_accum += dt;
        if self.world.prune_cooldown_accum >= 4.0 {
            self.world.prune_cooldown_accum = 0.0;
            let elapsed = self.world.elapsed_sec;
            self.world
                .harvested_cooldowns
                .retain(|_, until| elapsed < *until);
        }

        if self.world.phase == GamePhase::Playing
            && !self.world.converting
            && self.world.swing_cooldown <= 0.0
        {
            let gather_range = active_tool.range;
            let origin_x = self.world.player_x;
            let origin_y = self.world.player_y;
            let look_angle = self.world.look_angle;
            let save_ref = &self.world.save;
            let catalog_ref = &self.catalog;

            let mut has_flower_target = false;
            self.world.for_each_flower_in_box(
                origin_x - gather_range,
                origin_x + gather_range,
                origin_y - gather_range,
                origin_y + gather_range,
                &mut |f| {
                    let accessible = catalog_ref
                        .field_by_id
                        .get(&f.field_id)
                        .is_some_and(|fld| is_field_gate_open(save_ref, fld.required_bees));
                    if f.pollen <= 0.5 || !accessible {
                        return true;
                    }
                    if is_point_in_tool_zone(origin_x, origin_y, look_angle, &active_tool, f.x, f.y)
                    {
                        has_flower_target = true;
                        return false;
                    }
                    true
                },
            );

            if has_flower_target && backpack_full {
                self.world.notify_backpack_full();
            } else if has_flower_target {
                self.trigger_net_swing();
            }
        }

        if self.world.phase == GamePhase::Playing {
            {
                let mut ctx = EngineCtxSlice {
                    catalog: &self.catalog,
                    world: &mut self.world,
                    swarm: Some(&mut self.swarm_ctrl),
                    mob_boss: Some(&mut self.mob_boss_ctrl),
                    token: None,
                    sprinkler: Some(&mut self.sprinkler_ctrl),
                    world_event: Some(&mut self.world_event_ctrl),
                };
                self.token_ctrl.update(dt, &mut ctx);
            }
            self.flush_pending();

            let bs = self.catalog.constants.blender_station_pos;
            self.world.near_blender =
                (self.world.player_x - bs.x).hypot(self.world.player_y - bs.y) <= bs.interact_radius;
            let rs = self.catalog.constants.robo_station_pos;
            self.world.near_robo_station =
                (self.world.player_x - rs.x).hypot(self.world.player_y - rs.y) <= rs.interact_radius;

            let save_snap = self.world.save.clone();
            let bp_full_snap = is_backpack_full(
                &self.catalog,
                &save_snap,
                Some(&self.world.buffs),
                self.world.elapsed_sec,
            );
            {
                let mut ctx = EngineCtxSlice {
                    catalog: &self.catalog,
                    world: &mut self.world,
                    swarm: Some(&mut self.swarm_ctrl),
                    mob_boss: None,
                    token: Some(&mut self.token_ctrl),
                    sprinkler: Some(&mut self.sprinkler_ctrl),
                    world_event: Some(&mut self.world_event_ctrl),
                };
                self.mob_boss_ctrl.update(dt, &save_snap, &mut ctx);
            }
            self.flush_pending();

            let save_snap = self.world.save.clone();
            {
                let mut ctx = EngineCtxSlice {
                    catalog: &self.catalog,
                    world: &mut self.world,
                    swarm: Some(&mut self.swarm_ctrl),
                    mob_boss: Some(&mut self.mob_boss_ctrl),
                    token: Some(&mut self.token_ctrl),
                    sprinkler: None,
                    world_event: Some(&mut self.world_event_ctrl),
                };
                self.sprinkler_ctrl
                    .update(dt, &save_snap, bp_full_snap, &mut ctx);
            }
            self.flush_pending();

            let save_snap = self.world.save.clone();
            self.world.ant_challenge_active_snapshot = self
                .world_event_ctrl
                .ant_challenge
                .as_ref()
                .is_some_and(|c| c.active);
            {
                let mut ctx = EngineCtxSlice {
                    catalog: &self.catalog,
                    world: &mut self.world,
                    swarm: Some(&mut self.swarm_ctrl),
                    mob_boss: Some(&mut self.mob_boss_ctrl),
                    token: Some(&mut self.token_ctrl),
                    sprinkler: Some(&mut self.sprinkler_ctrl),
                    world_event: None,
                };
                self.world_event_ctrl.update(dt, &save_snap, &mut ctx);
            }
            self.flush_pending();

            self.world.blender_tick_accum += dt;
            if self.world.blender_tick_accum >= 1.0 {
                let tick_sec = self.world.blender_tick_accum;
                self.world.blender_tick_accum = 0.0;
                let has_active_blender = self.world.save.blender_queue.is_some()
                    && !is_blender_ready(self.world.save.blender_queue.as_ref());

                if has_active_blender {
                    let was_blender_ready =
                        is_blender_ready(self.world.save.blender_queue.as_ref());
                    let next = advance_blender_queue(&self.world.save, tick_sec);

                    let mut newly_finished_blender_name: Option<String> = None;
                    if !was_blender_ready && is_blender_ready(next.blender_queue.as_ref()) {
                        if let Some(job) = next.blender_queue.as_ref() {
                            let lang = next.resolved_language();
                            let out_name = self
                                .catalog
                                .blender_recipe_by_id
                                .get(&job.recipe_id)
                                .map_or_else(
                                    || crate::i18n::pick(lang, "Блендер", "Blender"),
                                    |r| {
                                        crate::i18n::item_name(
                                            &self.catalog,
                                            r.output_item_id,
                                            lang,
                                        )
                                    },
                                );
                            newly_finished_blender_name = Some(out_name.to_string());
                        }
                    }

                    self.world.save = next;

                    if let Some(name) = newly_finished_blender_name {
                        let lang = self.world.save.resolved_language();
                        self.world.events.push(SimEvent::Sound(SimSound::Success));
                        let title = match lang {
                            AppLanguage::Ru => format!("Блендер готов: {name}!"),
                            AppLanguage::En => format!("Blender Ready: {name}!"),
                        };
                        self.world.show_banner(
                            &title,
                            Some(crate::i18n::pick(
                                lang,
                                "Заберите предмет в Магазине → Блендер",
                                "Claim the item in Shop -> Blender",
                            )),
                            "#67E8F9",
                            2.6,
                        );
                    }
                }
            }
        }

        let save_snap = self.world.save.clone();
        let active_field = self.current_active_field(&save_snap);
        let bp_full_snap = is_backpack_full(
            &self.catalog,
            &save_snap,
            Some(&self.world.buffs),
            self.world.elapsed_sec,
        );
        let bee_haste_mult =
            1.0 + (haste_stacks as f64) * self.catalog.constants.haste_bee_bonus_per_stack;
        {
            let mut ctx = EngineCtxSlice {
                catalog: &self.catalog,
                world: &mut self.world,
                swarm: None,
                mob_boss: Some(&mut self.mob_boss_ctrl),
                token: Some(&mut self.token_ctrl),
                sprinkler: Some(&mut self.sprinkler_ctrl),
                world_event: Some(&mut self.world_event_ctrl),
            };
            self.swarm_ctrl.update(
                dt,
                &save_snap,
                &active_field,
                bee_haste_mult,
                bp_full_snap,
                &mut ctx,
            );
        }
        self.flush_pending();

        self.world.convert_sound_timer = (self.world.convert_sound_timer - dt).max(0.0);
        if self.world.phase == GamePhase::Playing
            && self.world.converting
            && (!self.is_in_hive_zone() || self.world.save.pollen <= 0.0)
        {
            self.world.converting = false;
        }

        self.world.hud_sync_accum += dt;
        if self.world.hud_sync_accum >= 0.08 {
            self.world.hud_sync_accum = 0.0;
            self.emit_hud_snapshot();
        }
    }

    pub fn trigger_net_swing(&mut self) {
        if self.world.phase != GamePhase::Playing || self.world.swing_cooldown > 0.0 {
            return;
        }

        let state = self.world.save.clone();
        let tool = self.current_tool_cloned(&state);
        let active_field = self.current_active_field(&state);
        let full = is_backpack_full(
            &self.catalog,
            &state,
            Some(&self.world.buffs),
            self.world.elapsed_sec,
        );

        let haste_stacks = get_active_buff_stacks(
            Some(&self.world.buffs),
            BuffId::Haste,
            self.world.elapsed_sec,
        );
        let haste_swing_mult =
            1.0 + (haste_stacks as f64) * self.catalog.constants.haste_player_swing_per_stack;
        let crit = get_crit_stats(
            &self.catalog,
            Some(&self.world.buffs),
            &state.bees,
            self.world.elapsed_sec,
            Some(&state),
        );

        self.world.swing_cooldown = tool.cooldown / haste_swing_mult;
        self.world.swing_anim_duration = (tool.cooldown * 0.45).clamp(0.18, 0.36);
        self.world.swing_anim_timer = self.world.swing_anim_duration;
        self.world.swing_counter += 1;
        let swing_idx = self.world.swing_counter;
        self.world.scale_x = 1.14;
        self.world.scale_y = 0.88;
        self.world.events.push(SimEvent::Sound(SimSound::Swing));

        let origin_x = self.world.player_x;
        let origin_y = self.world.player_y;

        self.world.events.push(SimEvent::SpawnSwingArc {
            x: origin_x,
            y: origin_y - 6.0,
            look_angle: self.world.look_angle,
            arc_deg: tool.arc_deg,
            shape: tool.shape,
            radius: tool.range,
            color: tool.color.clone(),
            duration: self.world.swing_anim_duration,
        });

        let coeff = get_gather_coefficient(&self.catalog, &state);
        let swing_power = compute_tool_swing_power(&self.catalog, tool.power, coeff, 1.0);
        let did_crit = self.world.rng.random::<f64>() < crit.crit_chance;
        let crit_mult = if did_crit { crit.crit_multiplier } else { 1.0 };

        let pulsar_wave = tool.id == ToolId::Pulsar && swing_idx % 4 == 0;
        let electro_chain = tool.id == ToolId::ElectroMagnet && swing_idx % 3 == 0;
        let bubble_wave = tool.id == ToolId::BubbleWand && swing_idx % 3 == 0;
        let scythe_flame = tool.id == ToolId::Scythe && swing_idx % 3 == 0;
        let porcelain_beam = tool.id == ToolId::PorcelainDipper && swing_idx % 8 == 0;
        let petal_shuriken = tool.id == ToolId::PetalWand && swing_idx % 3 == 0;
        let tide_wave = tool.id == ToolId::TidePopper && swing_idx % 4 == 0;
        let dark_slash = tool.id == ToolId::DarkScythe && swing_idx % 3 == 0;
        let gummy_orb = tool.id == ToolId::Gummyballer && swing_idx % 4 == 0;

        let mut effective_zone_tool = tool.clone();
        if pulsar_wave || porcelain_beam || tide_wave || gummy_orb {
            let range_mult = if porcelain_beam { 1.45 } else { 1.25 };
            effective_zone_tool.range = js_round(tool.range * range_mult);
            if pulsar_wave || porcelain_beam {
                effective_zone_tool.shape = ToolZoneShape::PulseRing;
            }
        }

        let mut hit_flowers: u32 = 0;
        let mut gathered_by_color = PollenByColor::default();
        let mut direct_honey_bonus = 0.0;
        let mut hit_golden = false;
        let mut electro_target_keys: Vec<(String, f64, f64, PollenColor)> = Vec::new();

        if !full {
            struct FlowerHit {
                key: String,
                pollen_color: PollenColor,
                field_id: FieldId,
                special_type: FlowerSpecialType,
                regrow_duration: f64,
                x: f64,
                y: f64,
            }

            let mut candidates = Vec::new();
            let look_angle = self.world.look_angle;
            let catalog_ref = &self.catalog;
            self.world.for_each_flower_in_box(
                origin_x - effective_zone_tool.range,
                origin_x + effective_zone_tool.range,
                origin_y - effective_zone_tool.range,
                origin_y + effective_zone_tool.range,
                &mut |f| {
                    let accessible = catalog_ref
                        .field_by_id
                        .get(&f.field_id)
                        .is_some_and(|fld| is_field_gate_open(&state, fld.required_bees));
                    if f.pollen <= 0.5 || !accessible {
                        return true;
                    }
                    if is_point_in_tool_zone(
                        origin_x,
                        origin_y,
                        look_angle,
                        &effective_zone_tool,
                        f.x,
                        f.y,
                    ) {
                        candidates.push(FlowerHit {
                            key: f.key.clone(),
                            pollen_color: f.pollen_color,
                            field_id: f.field_id,
                            special_type: f.special_type,
                            regrow_duration: f.regrow_duration,
                            x: f.x,
                            y: f.y,
                        });
                    }
                    true
                },
            );

            for hit in candidates {
                hit_flowers += 1;
                let color_buff = get_color_pollen_buff_multiplier(
                    &self.catalog,
                    Some(&self.world.buffs),
                    hit.pollen_color,
                    self.world.elapsed_sec,
                    Some(&state),
                    Some(hit.field_id),
                    self.world.now_ms,
                );
                let mut passive_color_mult = 1.0;
                if bubble_wave && hit.pollen_color == PollenColor::Blue {
                    passive_color_mult *= 1.5;
                }
                if scythe_flame && hit.pollen_color == PollenColor::Red {
                    passive_color_mult *= 1.5;
                }
                if tide_wave && hit.pollen_color == PollenColor::Blue {
                    passive_color_mult *= 2.2;
                }
                if dark_slash && hit.pollen_color == PollenColor::Red {
                    passive_color_mult *= 2.2;
                }
                if gummy_orb && hit.pollen_color == PollenColor::White {
                    passive_color_mult *= 1.8;
                }
                if porcelain_beam {
                    passive_color_mult *= 1.35;
                }

                let passive_extra_layers: u32 = if porcelain_beam
                    || tide_wave
                    || dark_slash
                    || gummy_orb
                    || petal_shuriken
                {
                    1
                } else {
                    0
                };
                let tool_layer_break = tool.layer_break.unwrap_or(1) + passive_extra_layers;
                let (cur_pollen, max_pollen) = self
                    .world
                    .flowers
                    .get(&hit.key)
                    .map_or((0.0, 1.0), |f| (f.pollen, f.max_pollen.max(1.0)));
                let max_swing_fraction =
                    (0.28 + 0.08 * (tool_layer_break.min(4) as f64)).min(0.60);
                let raw_wanted = swing_power * color_buff * passive_color_mult * crit_mult;
                let swing_wanted = if cur_pollen <= max_pollen * 0.22 || cur_pollen <= 2.5 {
                    raw_wanted
                } else {
                    raw_wanted.min((max_pollen * max_swing_fraction).max(2.0))
                };
                let take = self.world.harvest_flower_by_key(
                    &hit.key,
                    swing_wanted,
                    tool_layer_break,
                );

                let remaining_pollen = self
                    .world
                    .flowers
                    .get(&hit.key)
                    .map_or(0.0, |f| f.pollen);
                if electro_chain && electro_target_keys.len() < 4 && remaining_pollen > 0.5 {
                    electro_target_keys.push((hit.key.clone(), hit.x, hit.y, hit.pollen_color));
                }

                let mut yield_pollen = take;
                match hit.special_type {
                    FlowerSpecialType::Golden => {
                        hit_golden = true;
                        direct_honey_bonus +=
                            4.0_f64.max(js_round(yield_pollen * 0.22 * active_field.honey_mult));
                    }
                    FlowerSpecialType::Rich => {
                        yield_pollen *= 1.15;
                    }
                    FlowerSpecialType::Normal => {}
                }

                if remaining_pollen <= 0.5 {
                    self.world
                        .mark_flower_harvested_by_key(&hit.key, hit.regrow_duration);
                }

                let mut instant_ratio = get_instant_conversion_ratio(
                    &self.catalog,
                    &state,
                    hit.pollen_color,
                    Some(&self.world.buffs),
                    self.world.elapsed_sec,
                    Some(hit.field_id),
                    self.world.now_ms,
                );
                if tool.id == ToolId::HoneyDipper {
                    instant_ratio = 0.95_f64.min(instant_ratio + 0.12);
                } else if petal_shuriken {
                    instant_ratio = 0.95_f64.min(instant_ratio + 0.25);
                } else if gummy_orb {
                    instant_ratio = 0.95_f64.min(instant_ratio + 0.3);
                }
                let instant_honey = yield_pollen * instant_ratio;
                if instant_honey > 0.0 {
                    direct_honey_bonus += instant_honey;
                    yield_pollen -= instant_honey;
                }
                add_pollen_color(&mut gathered_by_color, hit.pollen_color, yield_pollen);

                if hit_flowers <= 4 {
                    let p_color = if did_crit {
                        "#4ADE80"
                    } else if hit.special_type == FlowerSpecialType::Golden {
                        "#FDE047"
                    } else {
                        self.catalog
                            .constants
                            .pollen_color_meta
                            .get(&hit.pollen_color)
                            .map_or("#FFFFFF", |m| m.hex.as_str())
                    };
                    let p_color_owned = p_color.to_string();
                    self.world.spawn_particles(
                        hit.x,
                        hit.y - 6.0,
                        &p_color_owned,
                        if did_crit { 3 } else { 2 },
                        115.0,
                    );
                }
            }

            if hit_flowers > 0 {
                if pulsar_wave {
                    self.world.spawn_shockwave(
                        origin_x,
                        origin_y - 8.0,
                        effective_zone_tool.range,
                        "#C084FC",
                    );
                } else if bubble_wave {
                    self.world.spawn_shockwave(
                        origin_x,
                        origin_y - 8.0,
                        tool.range * 1.15,
                        "#38BDF8",
                    );
                } else if scythe_flame {
                    self.world.spawn_shockwave(
                        origin_x,
                        origin_y - 8.0,
                        tool.range * 1.15,
                        "#EF4444",
                    );
                } else if porcelain_beam {
                    self.world.spawn_shockwave(
                        origin_x,
                        origin_y - 8.0,
                        effective_zone_tool.range,
                        "#F8FAFC",
                    );
                } else if petal_shuriken {
                    self.world.spawn_shockwave(
                        origin_x,
                        origin_y - 8.0,
                        tool.range * 1.15,
                        "#F472B6",
                    );
                } else if tide_wave {
                    self.world.spawn_shockwave(
                        origin_x,
                        origin_y - 8.0,
                        effective_zone_tool.range,
                        "#0284C7",
                    );
                } else if dark_slash {
                    self.world.spawn_shockwave(
                        origin_x,
                        origin_y - 8.0,
                        tool.range * 1.2,
                        "#BE123C",
                    );
                } else if gummy_orb {
                    self.world.spawn_shockwave(
                        origin_x,
                        origin_y - 8.0,
                        effective_zone_tool.range,
                        "#EC4899",
                    );
                }
            }

            if electro_chain && !electro_target_keys.is_empty() {
                let mut pts = vec![WorldPoint {
                    x: origin_x,
                    y: origin_y - 14.0,
                }];
                for (t_key, tx, ty, t_color) in electro_target_keys {
                    pts.push(WorldPoint {
                        x: tx,
                        y: ty - 8.0,
                    });
                    let arc_take = self
                        .world
                        .harvest_flower_by_key(&t_key, swing_power * 0.45, 1);
                    add_pollen_color(&mut gathered_by_color, t_color, arc_take);
                }
                self.world.spawn_lightning(pts, "#FACC15");
            }
        } else {
            self.world.notify_backpack_full();
        }

        let grabbed_token = {
            let mut ctx = EngineCtxSlice {
                catalog: &self.catalog,
                world: &mut self.world,
                swarm: Some(&mut self.swarm_ctrl),
                mob_boss: Some(&mut self.mob_boss_ctrl),
                token: None,
                sprinkler: Some(&mut self.sprinkler_ctrl),
                world_event: Some(&mut self.world_event_ctrl),
            };
            self.token_ctrl
                .collect_tokens_in_radius(origin_x, origin_y, tool.range * 1.05, &mut ctx)
        };
        self.flush_pending();

        let total_gathered =
            gathered_by_color.white + gathered_by_color.blue + gathered_by_color.red;

        if hit_flowers > 0 || grabbed_token {
            let field_sticker = if hit_flowers > 0 && (hit_golden || hit_flowers >= 3) {
                let r1 = if hit_golden {
                    self.world.rng.random::<f64>() * 0.25
                } else {
                    self.world.rng.random::<f64>()
                };
                let r2 = self.world.rng.random::<f64>();
                roll_sticker_drop(&self.catalog, StickerDropSource::Field, r1, r2).cloned()
            } else {
                None
            };

            let lang = self.world.save.resolved_language();
            if did_crit && hit_flowers > 0 && !hit_golden {
                let px = self.world.player_x + (self.world.player_facing as f64) * 10.0;
                let py = self.world.player_y - 94.0;
                let crit_label = match lang {
                    AppLanguage::Ru => format!("КРИТ! +{}", js_round(total_gathered) as i64),
                    AppLanguage::En => format!("CRIT! +{}", js_round(total_gathered) as i64),
                };
                self.world.spawn_crit_text(px, py, &crit_label, "#4ADE80");
            }

            if hit_golden {
                self.world.trauma = (self.world.trauma + 0.25).min(1.0);
                let px = self.world.player_x;
                let py = self.world.player_y;
                self.world
                    .spawn_shockwave(px, py - 10.0, 140.0, "#FACC15");
                let gold_label = match lang {
                    AppLanguage::Ru => format!("ЗОЛОТОЙ! +{}", js_round(total_gathered) as i64),
                    AppLanguage::En => format!("GOLDEN! +{}", js_round(total_gathered) as i64),
                };
                self.world
                    .spawn_crit_text(px, py - 94.0, &gold_label, "#FDE047");
            }

            if let Some(ref sticker) = field_sticker {
                let px = self.world.player_x;
                let py = self.world.player_y;
                let st_name = crate::i18n::sticker_name(&self.catalog, sticker.id, lang);
                let crit_st = match lang {
                    AppLanguage::Ru => format!("Стикер: {st_name}!"),
                    AppLanguage::En => format!("Sticker: {st_name}!"),
                };
                self.world
                    .spawn_crit_text(px, py - 118.0, &crit_st, &sticker.color);
                let banner_title = match lang {
                    AppLanguage::Ru => format!("Найден стикер: {st_name}!"),
                    AppLanguage::En => format!("Sticker Found: {st_name}!"),
                };
                self.world.show_banner(
                    &banner_title,
                    Some(crate::i18n::pick(
                        lang,
                        "Вклейте в Стопку наклеек во вкладке «Инвент.» → «Стикеры»",
                        "Stack it in Inventory -> Stickers",
                    )),
                    &sticker.color,
                    3.0,
                );
            }

            if total_gathered > 0.0 || direct_honey_bonus > 0.0 || field_sticker.is_some() {
                let mut added_by_color = PollenByColor::default();
                let mut actual_added = 0.0;
                let mut became_full = false;
                let mut next = self.world.save.clone();
                if total_gathered > 0.0 {
                    let res = add_colored_pollen_batch(
                        &self.catalog,
                        &next,
                        &gathered_by_color,
                        Some(&self.world.buffs),
                        self.world.elapsed_sec,
                    );
                    actual_added = res.added;
                    added_by_color = res.added_by_color;
                    became_full = res.is_full;
                    next = res.state;
                }
                if direct_honey_bonus > 0.0 {
                    next = add_direct_honey(&next, direct_honey_bonus);
                }
                if let Some(ref sticker) = field_sticker {
                    next = add_sticker(&self.catalog, &next, sticker.id, 1);
                }
                next.stats.tool_swings += 1;
                self.world.save = next;

                if actual_added > 0.0 {
                    self.world.add_backpack_colors(added_by_color);
                    self.world.backpack_pulse = 1.0;
                    {
                        let mut ctx = EngineCtxSlice {
                            catalog: &self.catalog,
                            world: &mut self.world,
                            swarm: Some(&mut self.swarm_ctrl),
                            mob_boss: Some(&mut self.mob_boss_ctrl),
                            token: Some(&mut self.token_ctrl),
                            sprinkler: Some(&mut self.sprinkler_ctrl),
                            world_event: None,
                        };
                        self.world_event_ctrl.on_field_pollen_gathered(
                            active_field.id,
                            actual_added,
                            &mut ctx,
                        );
                    }
                    let pitch = if did_crit { 1.18 } else { 1.04 };
                    self.world
                        .events
                        .push(SimEvent::Sound(SimSound::Gather(pitch)));
                    let num_x =
                        self.world.player_x + (self.world.player_facing as f64) * 14.0;
                    let num_y = self.world.player_y - 72.0;
                    self.world.emit_colored_pollen_numbers(
                        &self.catalog,
                        added_by_color,
                        num_x,
                        num_y,
                    );
                }
                if became_full {
                    self.world.notify_backpack_full();
                }
                if direct_honey_bonus > 0.0 {
                    let hx = self.world.player_x - 18.0;
                    let hy = self.world.player_y - 88.0;
                    self.world.spawn_routine_grouped_text(
                        hx,
                        hy,
                        direct_honey_bonus,
                        FloatGroupKey::Honey,
                        "#F59E0B",
                    );
                }
            }
        }
        self.flush_pending();
        self.emit_hud_snapshot();
    }

    pub fn place_sprinkler(&mut self) {
        {
            let mut ctx = EngineCtxSlice {
                catalog: &self.catalog,
                world: &mut self.world,
                swarm: Some(&mut self.swarm_ctrl),
                mob_boss: Some(&mut self.mob_boss_ctrl),
                token: Some(&mut self.token_ctrl),
                sprinkler: None,
                world_event: Some(&mut self.world_event_ctrl),
            };
            self.sprinkler_ctrl.place_sprinkler(&mut ctx);
        }
        self.flush_pending();
    }

    fn instant_teleport_to(
        &mut self,
        end_x: f64,
        end_y: f64,
        target_field_id: Option<FieldId>,
        accent_color: &str,
    ) -> bool {
        if self
            .world_event_ctrl
            .ant_challenge
            .as_ref()
            .is_some_and(|c| c.active)
        {
            let lang = self.world.save.resolved_language();
            self.world.show_banner(
                crate::i18n::pick(
                    lang,
                    "Завершите испытание муравьёв!",
                    "Finish the Ant Challenge!",
                ),
                Some(crate::i18n::pick(
                    lang,
                    "Нельзя покидать арену до конца таймера",
                    "Cannot leave the arena before the timer ends",
                )),
                "#EF4444",
                2.0,
            );
            return false;
        }
        self.clear_inputs();
        self.world.converting = false;
        if (end_x - self.world.player_x).abs() > 10.0 {
            self.world.player_facing = if end_x >= self.world.player_x { 1 } else { -1 };
        }
        self.world.look_angle = (end_y - self.world.player_y).atan2(end_x - self.world.player_x);
        let old_x = self.world.player_x;
        let old_y = self.world.player_y;
        self.world
            .spawn_shockwave(old_x, old_y, 72.0, accent_color);
        self.world
            .spawn_particles(old_x, old_y - 8.0, accent_color, 10, 145.0);

        self.world.player_x = end_x;
        self.world.player_y = end_y;
        self.world.player_altitude = 0.0;
        self.world.player_vz = 0.0;
        self.world.player_grounded = true;
        self.swarm_ctrl.reset_positions_near(end_x, end_y);
        let view_w = self.world.width / self.world.camera_zoom;
        let view_h = self.world.height / self.world.camera_zoom;
        self.world.camera_x = self.world.player_x - view_w * 0.5;
        self.world.camera_y = self.world.player_y - view_h * 0.5;
        self.world.sync_visible_chunks(&self.catalog, true);

        self.world
            .spawn_shockwave(end_x, end_y, 110.0, accent_color);
        self.world
            .spawn_particles(end_x, end_y - 10.0, accent_color, 12, 165.0);
        self.world
            .events
            .push(SimEvent::Sound(SimSound::TokenPickup));

        if let Some(fid) = target_field_id {
            if let Some(landed_field) = self.catalog.field_by_id.get(&fid) {
                self.world.last_announced_field_id = Some(landed_field.id);
                let res = discover_field(&self.world.save, landed_field.id);
                self.world.save = res.state;
                if res.first_time {
                    self.world.events.push(SimEvent::Sound(SimSound::Success));
                }
            }
        } else {
            self.world.last_announced_field_id = None;
        }
        self.emit_hud_snapshot();
        true
    }

    pub fn teleport_to_field(&mut self, field_id: FieldId) -> bool {
        let check = can_teleport_to_field(&self.catalog, &self.world.save, field_id);
        let Some(field) = check.field.cloned() else {
            return false;
        };
        if !check.ok {
            let lang = self.world.save.resolved_language();
            let loc_field = crate::i18n::field_name(&self.catalog, field.id, lang);
            let title = match lang {
                AppLanguage::Ru => format!("Нужно {} пчёл!", check.required_bees),
                AppLanguage::En => format!("{} Bees Required!", check.required_bees),
            };
            let sub = match lang {
                AppLanguage::Ru => format!("{loc_field} пока закрыто"),
                AppLanguage::En => format!("{loc_field} is still locked"),
            };
            self.world.show_banner(&title, Some(&sub), "#FB7185", 2.2);
            self.flush_pending();
            return false;
        }
        self.instant_teleport_to(field.cx, field.cy, Some(field.id), &field.accent_color)
    }

    pub fn teleport_to_hive(&mut self) -> bool {
        let pad_x = self.catalog.constants.hive_plaza.pad_x;
        let pad_y = self.catalog.constants.hive_plaza.pad_y;
        self.instant_teleport_to(pad_x, pad_y + 24.0, None, "#FACC15")
    }

    pub fn interact_nearby(&mut self) {
        if self.world.phase != GamePhase::Playing {
            return;
        }
        if self.world.near_blender {
            self.world.events.push(SimEvent::OpenBlender);
            return;
        }
        if self.world.near_robo_station {
            self.world.events.push(SimEvent::OpenRoboTerminal);
            return;
        }
        if self.is_in_hive_zone() {
            self.start_conversion();
        }
    }

    pub fn plant_magic_bean_on_current_field(&mut self) -> bool {
        let save_snap = self.world.save.clone();
        let target_field = self.current_active_field(&save_snap);
        let ok = {
            let mut ctx = EngineCtxSlice {
                catalog: &self.catalog,
                world: &mut self.world,
                swarm: Some(&mut self.swarm_ctrl),
                mob_boss: Some(&mut self.mob_boss_ctrl),
                token: Some(&mut self.token_ctrl),
                sprinkler: Some(&mut self.sprinkler_ctrl),
                world_event: None,
            };
            self.world_event_ctrl
                .plant_magic_bean(&target_field, &mut ctx)
        };
        self.flush_pending();
        ok
    }

    pub fn start_honeystorm_event(&mut self) -> bool {
        let ok = {
            let mut ctx = EngineCtxSlice {
                catalog: &self.catalog,
                world: &mut self.world,
                swarm: Some(&mut self.swarm_ctrl),
                mob_boss: Some(&mut self.mob_boss_ctrl),
                token: Some(&mut self.token_ctrl),
                sprinkler: Some(&mut self.sprinkler_ctrl),
                world_event: None,
            };
            self.world_event_ctrl.start_honeystorm(&mut ctx)
        };
        self.flush_pending();
        ok
    }

    pub fn start_stick_bug_challenge(&mut self) -> bool {
        let ok = {
            let mut ctx = EngineCtxSlice {
                catalog: &self.catalog,
                world: &mut self.world,
                swarm: Some(&mut self.swarm_ctrl),
                mob_boss: Some(&mut self.mob_boss_ctrl),
                token: Some(&mut self.token_ctrl),
                sprinkler: Some(&mut self.sprinkler_ctrl),
                world_event: None,
            };
            self.world_event_ctrl.start_stick_bug(&mut ctx)
        };
        self.flush_pending();
        ok
    }

    pub fn start_meteor_shower_event(&mut self) -> bool {
        let ok = {
            let mut ctx = EngineCtxSlice {
                catalog: &self.catalog,
                world: &mut self.world,
                swarm: Some(&mut self.swarm_ctrl),
                mob_boss: Some(&mut self.mob_boss_ctrl),
                token: Some(&mut self.token_ctrl),
                sprinkler: Some(&mut self.sprinkler_ctrl),
                world_event: None,
            };
            self.world_event_ctrl.start_meteor_shower(&mut ctx)
        };
        self.flush_pending();
        ok
    }

    pub fn start_gumdrop_rain_event(&mut self) -> bool {
        let ok = {
            let mut ctx = EngineCtxSlice {
                catalog: &self.catalog,
                world: &mut self.world,
                swarm: Some(&mut self.swarm_ctrl),
                mob_boss: Some(&mut self.mob_boss_ctrl),
                token: Some(&mut self.token_ctrl),
                sprinkler: Some(&mut self.sprinkler_ctrl),
                world_event: None,
            };
            self.world_event_ctrl.start_gumdrop_rain(&mut ctx)
        };
        self.flush_pending();
        ok
    }

    pub fn start_ant_challenge_event(&mut self) -> bool {
        let ok = {
            let mut ctx = EngineCtxSlice {
                catalog: &self.catalog,
                world: &mut self.world,
                swarm: Some(&mut self.swarm_ctrl),
                mob_boss: Some(&mut self.mob_boss_ctrl),
                token: Some(&mut self.token_ctrl),
                sprinkler: Some(&mut self.sprinkler_ctrl),
                world_event: None,
            };
            self.world_event_ctrl.start_ant_challenge(&mut ctx)
        };
        self.flush_pending();
        ok
    }

    pub fn start_robo_challenge(&mut self) -> bool {
        let ok = {
            let mut ctx = EngineCtxSlice {
                catalog: &self.catalog,
                world: &mut self.world,
                swarm: Some(&mut self.swarm_ctrl),
                mob_boss: Some(&mut self.mob_boss_ctrl),
                token: Some(&mut self.token_ctrl),
                sprinkler: Some(&mut self.sprinkler_ctrl),
                world_event: None,
            };
            self.world_event_ctrl.start_robo_challenge(&mut ctx)
        };
        self.flush_pending();
        ok
    }

    pub fn buy_robo_upgrade_choice(&mut self, upgrade_id: RoboUpgradeId) -> bool {
        let ok = {
            let mut ctx = EngineCtxSlice {
                catalog: &self.catalog,
                world: &mut self.world,
                swarm: Some(&mut self.swarm_ctrl),
                mob_boss: Some(&mut self.mob_boss_ctrl),
                token: Some(&mut self.token_ctrl),
                sprinkler: Some(&mut self.sprinkler_ctrl),
                world_event: None,
            };
            self.world_event_ctrl.buy_robo_upgrade(upgrade_id, &mut ctx)
        };
        self.flush_pending();
        ok
    }

    pub fn skip_robo_upgrade_choice(&mut self) -> bool {
        let ok = {
            let mut ctx = EngineCtxSlice {
                catalog: &self.catalog,
                world: &mut self.world,
                swarm: Some(&mut self.swarm_ctrl),
                mob_boss: Some(&mut self.mob_boss_ctrl),
                token: Some(&mut self.token_ctrl),
                sprinkler: Some(&mut self.sprinkler_ctrl),
                world_event: None,
            };
            self.world_event_ctrl.skip_robo_upgrade(&mut ctx)
        };
        self.flush_pending();
        ok
    }

    pub fn complete_robo_round_now(&mut self) -> bool {
        let ok = {
            let mut ctx = EngineCtxSlice {
                catalog: &self.catalog,
                world: &mut self.world,
                swarm: Some(&mut self.swarm_ctrl),
                mob_boss: Some(&mut self.mob_boss_ctrl),
                token: Some(&mut self.token_ctrl),
                sprinkler: Some(&mut self.sprinkler_ctrl),
                world_event: None,
            };
            self.world_event_ctrl.complete_robo_round_now(&mut ctx)
        };
        self.flush_pending();
        ok
    }

    pub fn start_next_robo_round(&mut self) -> bool {
        let ok = {
            let mut ctx = EngineCtxSlice {
                catalog: &self.catalog,
                world: &mut self.world,
                swarm: Some(&mut self.swarm_ctrl),
                mob_boss: Some(&mut self.mob_boss_ctrl),
                token: Some(&mut self.token_ctrl),
                sprinkler: Some(&mut self.sprinkler_ctrl),
                world_event: None,
            };
            self.world_event_ctrl.start_next_robo_round_now(&mut ctx)
        };
        self.flush_pending();
        ok
    }

    pub fn reroll_robo_upgrade_choices(&mut self) -> bool {
        let ok = {
            let mut ctx = EngineCtxSlice {
                catalog: &self.catalog,
                world: &mut self.world,
                swarm: Some(&mut self.swarm_ctrl),
                mob_boss: Some(&mut self.mob_boss_ctrl),
                token: Some(&mut self.token_ctrl),
                sprinkler: Some(&mut self.sprinkler_ctrl),
                world_event: None,
            };
            self.world_event_ctrl.reroll_robo_upgrades(&mut ctx)
        };
        self.flush_pending();
        ok
    }

    pub fn abandon_robo_challenge(&mut self) -> bool {
        let ok = {
            let mut ctx = EngineCtxSlice {
                catalog: &self.catalog,
                world: &mut self.world,
                swarm: Some(&mut self.swarm_ctrl),
                mob_boss: Some(&mut self.mob_boss_ctrl),
                token: Some(&mut self.token_ctrl),
                sprinkler: Some(&mut self.sprinkler_ctrl),
                world_event: None,
            };
            self.world_event_ctrl.abandon_robo_challenge(&mut ctx)
        };
        self.flush_pending();
        ok
    }

    pub fn use_inventory_boost(&mut self, item_id: ItemId) -> bool {
        if item_id == ItemId::MagicBean {
            return self.plant_magic_bean_on_current_field();
        }
        let save_snap = self.world.save.clone();
        let active_field = self.current_active_field(&save_snap);
        let conv_mult = get_conversion_multiplier(
            &self.catalog,
            &save_snap,
            Some(&self.world.buffs),
            self.world.elapsed_sec,
        );
        let rng_sample = self.world.rng.random::<f64>();
        let opts = UseBoostOptions {
            active_field_id: Some(active_field.id),
            conversion_mult: Some(conv_mult),
            rng: Some(rng_sample),
        };
        let res: BoostUseResult = use_boost_item(
            &self.catalog,
            &self.world.save,
            item_id,
            &opts,
            &mut self.world.rng,
        );
        let lang = self.world.save.resolved_language();
        self.world.save = res.state;
        if !res.ok {
            self.world.show_banner(
                crate::i18n::pick(lang, "Не удалось применить", "Failed to Use Item"),
                Some(&res.message),
                "#FBBF24",
                1.8,
            );
            self.flush_pending();
            return false;
        }

        if res.converted_honey.is_some_and(|h| h > 0.0) {
            self.world.backpack_pollen_colors = PollenByColor::default();
            self.world.converting = false;
            let px = self.world.player_x;
            let py = self.world.player_y;
            self.world.spawn_honey_orb_to_counter(px, py - 12.0);
            self.world
                .spawn_particles(px, py - 10.0, "#38BDF8", 12, 150.0);
            self.world
                .events
                .push(SimEvent::Sound(SimSound::SellHoney));
            self.world.show_banner(
                &res.message,
                Some(crate::i18n::pick(
                    lang,
                    "Рюкзак мгновенно очищен!",
                    "Backpack instantly emptied!",
                )),
                "#38BDF8",
                2.4,
            );
            self.emit_hud_snapshot();
            return true;
        }

        if let Some(buff_id) = res.buff_id {
            self.world.buffs = apply_buff_stack(
                &self.catalog,
                &self.world.buffs,
                buff_id,
                self.world.elapsed_sec,
                None,
            );
        }

        if res.refresh_flowers.unwrap_or(false) {
            let px = self.world.player_x;
            let py = self.world.player_y;
            let mut refreshed_keys = Vec::new();
            self.world.for_each_flower_in_box(
                px - 330.0,
                px + 330.0,
                py - 330.0,
                py + 330.0,
                &mut |f| {
                    if (f.x - px).hypot(f.y - py) <= 330.0 {
                        refreshed_keys.push(f.key.clone());
                    }
                    true
                },
            );
            for k in refreshed_keys {
                if let Some(f) = self.world.flowers.get_mut(&k) {
                    f.pollen = f.max_pollen;
                    f.layers = f.max_layers;
                    f.regrow_timer = 0.0;
                }
                self.world.harvested_cooldowns.remove(&k);
            }
            self.world.spawn_shockwave(px, py, 290.0, "#38BDF8");
        }

        let meta = res
            .buff_id
            .and_then(|bid| self.catalog.bees.buff_meta.get(&bid))
            .cloned();
        self.world
            .events
            .push(SimEvent::Sound(SimSound::Ability(SimAbilitySound::Buff)));
        let color = meta
            .as_ref()
            .map_or("#FDE047", |m| m.color.as_str())
            .to_string();
        let px = self.world.player_x;
        let py = self.world.player_y;
        self.world
            .spawn_particles(px, py - 12.0, &color, 10, 140.0);
        let buff_sub = res
            .buff_id
            .map(|bid| crate::i18n::buff_short_desc(&self.catalog, bid, lang));
        self.world
            .show_banner(&res.message, buff_sub, &color, 2.4);
        self.emit_hud_snapshot();
        true
    }

    pub fn use_hotbar_slot(&mut self, slot: usize) {
        if self.world.phase != GamePhase::Playing || slot == 0 {
            return;
        }
        let save = self.world.save.clone();
        let slots = get_hotbar_slots(&self.catalog, &save);
        let Some(&item_id) = slots.get(slot - 1) else {
            return;
        };

        if item_id == HotbarAssignableId::Sprinkler {
            self.place_sprinkler();
            return;
        }
        if item_id == HotbarAssignableId::Treat {
            let lang = save.resolved_language();
            if save.treats == 0 {
                self.world.show_banner(
                    crate::i18n::pick(lang, "Нет угощений!", "No Treats!"),
                    Some(crate::i18n::pick(
                        lang,
                        "Купите угощения в Магазине",
                        "Buy Treats in the Shop",
                    )),
                    "#FBBF24",
                    1.8,
                );
                self.flush_pending();
                return;
            }
            let target_bee = self
                .world
                .selected_bee_uid
                .as_ref()
                .and_then(|uid| save.bees.iter().find(|b| &b.uid == uid))
                .cloned();
            let Some(target_bee) = target_bee else {
                self.world.show_banner(
                    crate::i18n::pick(lang, "Выберите пчелу в улье!", "Select a Bee in Your Hive!"),
                    Some(crate::i18n::pick(
                        lang,
                        "Нажмите на пчелу в улье на карте или в панели «Улей»",
                        "Click a bee in the hive on the map or in the Hive tab",
                    )),
                    "#FBBF24",
                    2.2,
                );
                self.flush_pending();
                return;
            };
            if target_bee.level >= self.catalog.constants.max_bee_level {
                let max_lvl = self.catalog.constants.max_bee_level;
                let sub = match lang {
                    AppLanguage::Ru => format!("Эта пчела уже {max_lvl} ур."),
                    AppLanguage::En => format!("This bee is already Lv. {max_lvl}"),
                };
                self.world.show_banner(
                    crate::i18n::pick(lang, "Макс. уровень пчелы!", "Max Bee Level!"),
                    Some(&sub),
                    "#86EFAC",
                    1.8,
                );
                self.flush_pending();
                return;
            }
            let feed_res = feed_bee_treats(&self.catalog, &self.world.save, &target_bee.uid, 1);
            let leveled = feed_res.ok && feed_res.levels_gained > 0;
            let next_level = target_bee.level + feed_res.levels_gained;
            self.world.save = feed_res.state;
            self.world.events.push(SimEvent::Sound(SimSound::Success));
            let sp_name = crate::i18n::bee_name(&self.catalog, target_bee.species_id, lang).to_string();
            if leveled {
                let save_after = self.world.save.clone();
                self.sync_bees(&save_after);
                let title = match lang {
                    AppLanguage::Ru => format!("{sp_name} → Ур. {next_level}!"),
                    AppLanguage::En => format!("{sp_name} -> Lv. {next_level}!"),
                };
                self.world.show_banner(
                    &title,
                    Some(crate::i18n::pick(
                        lang,
                        "+10 XP от угощения",
                        "+10 XP from Treat",
                    )),
                    "#86EFAC",
                    2.0,
                );
            } else {
                let px = self.world.player_x;
                let py = self.world.player_y;
                self.world.spawn_crit_text(
                    px,
                    py - 68.0,
                    crate::i18n::pick(lang, "+10 XP пчеле", "+10 Bee XP"),
                    "#FDE047",
                );
            }
            self.emit_hud_snapshot();
            return;
        }

        let consumable_id = match item_id {
            HotbarAssignableId::Strawberry => Some(ConsumableItemId::Strawberry),
            HotbarAssignableId::Blueberry => Some(ConsumableItemId::Blueberry),
            HotbarAssignableId::Pineapple => Some(ConsumableItemId::Pineapple),
            HotbarAssignableId::SunflowerSeed => Some(ConsumableItemId::SunflowerSeed),
            HotbarAssignableId::Stinger => Some(ConsumableItemId::Stinger),
            _ => None,
        };
        if let Some(cid) = consumable_id {
            let lang = save.resolved_language();
            let res: ConsumeHotbarResult =
                consume_hotbar_item(&self.catalog, &self.world.save, cid);
            self.world.save = res.state;
            if !res.ok {
                let item_key: ItemId = cid.into();
                let name = crate::i18n::item_name(&self.catalog, item_key, lang);
                let title = match lang {
                    AppLanguage::Ru => format!("Закончились: {name}"),
                    AppLanguage::En => format!("Out of: {name}"),
                };
                self.world.show_banner(
                    &title,
                    Some(crate::i18n::pick(
                        lang,
                        "Добудьте на полях или купите в Магазине",
                        "Find on fields or buy in the Shop",
                    )),
                    "#FBBF24",
                    1.8,
                );
                self.flush_pending();
                return;
            }
            self.world.buffs = apply_buff_stack(
                &self.catalog,
                &self.world.buffs,
                res.buff_id,
                self.world.elapsed_sec,
                None,
            );
            if res.heal_hp > 0.0 {
                let max_hp = self.get_max_player_hp(&self.world.save);
                self.mob_boss_ctrl.player_hp =
                    (self.mob_boss_ctrl.player_hp + res.heal_hp).min(max_hp);
            }
            if let Some(meta) = self.catalog.bees.buff_meta.get(&res.buff_id).cloned() {
                self.world
                    .events
                    .push(SimEvent::Sound(SimSound::Ability(SimAbilitySound::Buff)));
                let px = self.world.player_x;
                let py = self.world.player_y;
                self.world
                    .spawn_particles(px, py - 12.0, &meta.color, 8, 140.0);
                let b_label = crate::i18n::buff_label(&self.catalog, res.buff_id, lang);
                let b_desc = crate::i18n::buff_short_desc(&self.catalog, res.buff_id, lang);
                self.world
                    .show_banner(&format!("{b_label}!"), Some(b_desc), &meta.color, 2.2);
            }
            self.emit_hud_snapshot();
            return;
        }

        if let Some(boost_item_id) = hotbar_assignable_to_item_id(item_id) {
            self.use_inventory_boost(boost_item_id);
        }
    }

    pub fn start_conversion(&mut self) {
        let lang = self.world.save.resolved_language();
        if !self.is_in_hive_zone() {
            self.world.show_banner(
                crate::i18n::pick(lang, "Подойдите к улью!", "Go to the Hive!"),
                Some(crate::i18n::pick(
                    lang,
                    "Встаньте на жёлтый круг улья [E]",
                    "Stand on the yellow hive pad [E]",
                )),
                "#FBBF24",
                2.0,
            );
            self.flush_pending();
            return;
        }
        if self.world.save.pollen <= 0.0 {
            self.world.show_banner(
                crate::i18n::pick(lang, "Рюкзак пуст!", "Backpack Empty!"),
                Some(crate::i18n::pick(
                    lang,
                    "Соберите пыльцу на полях",
                    "Gather pollen on the fields",
                )),
                "#FDE68A",
                1.6,
            );
            self.flush_pending();
            return;
        }
        for b in &mut self.swarm_ctrl.bee_actors {
            b.convert_phase = Some(BeeConvertPhase::ToPlayer);
            b.convert_pollen_carry = 0.0;
        }
        self.world.converting = true;
        self.emit_hud_snapshot();
    }

    /// Строит снимок HUD и ключ дедупликации (1:1 `emitHudSnapshot` из `engine.ts` L2740–3051).
    pub fn build_hud_snapshot(&self) -> (String, HudSnapshot) {
        let save = &self.world.save;
        let cur_field = get_field_at(&self.catalog, self.world.player_x, self.world.player_y);
        let coeff = get_gather_coefficient(&self.catalog, save);
        let backpack = get_backpack(&self.catalog, save.backpack_id)
            .unwrap_or(&self.catalog.equipment.backpacks[0]);
        let tool = get_current_tool(&self.catalog, save).unwrap_or(&self.catalog.equipment.tools[0]);
        let sprinkler = get_current_sprinkler(&self.catalog, save);
        let capacity = get_backpack_capacity(
            &self.catalog,
            save,
            Some(&self.world.buffs),
            self.world.elapsed_sec,
        );
        let full = save.pollen >= capacity;
        let in_hive_zone = self.is_in_hive_zone();
        let convert_rate = get_convert_rate_per_sec(
            &self.catalog,
            save,
            Some(&self.world.buffs),
            self.world.elapsed_sec,
        );
        let active_buffs =
            get_buff_hud_entries(&self.catalog, &self.world.buffs, self.world.elapsed_sec);

        let mx = js_round(self.world.player_x / 40.0);
        let my = js_round(-self.world.player_y / 40.0);

        let banner_key = self
            .world
            .active_banner
            .as_ref()
            .map_or_else(|| "none".to_string(), |b| format!("{}", b.id));

        let nearest_alive_boss = self.mob_boss_ctrl.get_nearest_alive_boss(
            &self.catalog,
            self.world.player_x,
            self.world.player_y,
            save,
            Some(880.0),
        );
        let boss_key = nearest_alive_boss.map_or_else(
            || "no".to_string(),
            |b| {
                format!(
                    "{}:{}/{}:p{}",
                    boss_kind_as_str(b.kind),
                    js_round(b.hp) as i64,
                    b.level,
                    b.phase
                )
            },
        );
        let lang = save.resolved_language();
        let location_name = if let Some(f) = cur_field {
            crate::i18n::field_name(&self.catalog, f.id, lang).to_string()
        } else if in_hive_zone {
            crate::i18n::pick(lang, "Улей (база)", "Hive (Base)").to_string()
        } else {
            crate::i18n::pick(lang, "Тропа парка", "Park Path").to_string()
        };
        let field_color_label = if let Some(f) = cur_field {
            crate::i18n::field_color_label(&self.catalog, f.id, lang).to_string()
        } else if in_hive_zone {
            crate::i18n::pick(lang, "Сдача мёда", "Honey Conversion").to_string()
        } else {
            crate::i18n::pick(lang, "Дорога к полям", "Road to Fields").to_string()
        };
        let field_mult_label = String::new();

        let buff_key = active_buffs
            .iter()
            .map(|b| format!("{}:{}:{:.1}", buff_id_as_str(b.id), b.stacks, b.sec))
            .collect::<Vec<_>>()
            .join(",");

        let hotbar_slots = get_hotbar_slots(&self.catalog, save);
        let mut hotbar_counts = BTreeMap::new();
        for &hid in &self.catalog.equipment.hotbar_assignable_items {
            let count = if hid == HotbarAssignableId::Sprinkler {
                sprinkler.map_or(0, |s| u64::from(s.max_placed))
            } else {
                hotbar_assignable_to_item_id(hid)
                    .map_or(0, |iid| get_item_count(&self.catalog, save, iid))
            };
            hotbar_counts.insert(hid, count);
        }

        let now_ms = self.world.now_ms;
        let active_sprout_snap = self.world_event_ctrl.active_sprout.as_ref().map(|sp| {
            let tier_def = self.catalog.sprout_tier_by_id.get(&sp.tier_id);
            let field_name = crate::i18n::field_short_name(&self.catalog, sp.field_id, lang).to_string();
            HudActiveSprout {
                tier_id: sp.tier_id,
                tier_name: crate::i18n::sprout_tier_name(&self.catalog, sp.tier_id, lang).to_string(),
                field_id: sp.field_id,
                field_name,
                pollen_remaining: sp.pollen_remaining.ceil(),
                pollen_max: sp.pollen_max,
                remaining_sec: 0.0_f64.max(sp.remaining_sec.ceil()),
                color: tier_def.map_or_else(|| "#4ADE80".to_string(), |t| t.color.clone()),
            }
        });
        let honeystorm_remaining_sec = self.world_event_ctrl.honeystorm_remaining_sec.ceil();
        let honeystorm_cooldown_sec =
            get_honeystorm_cooldown_remaining_sec(&self.catalog, save, now_ms);
        let stick_bug_snap = self
            .world_event_ctrl
            .stick_bug
            .as_ref()
            .filter(|b| b.active)
            .map(|bug| {
                let field_name =
                    crate::i18n::field_short_name(&self.catalog, bug.field_id, lang).to_string();
                let totems_alive = self
                    .world_event_ctrl
                    .stick_totems
                    .iter()
                    .filter(|t| t.hp > 0.0)
                    .count() as u32;
                HudStickBugChallenge {
                    active: true,
                    field_id: bug.field_id,
                    field_name,
                    hp: bug.hp.ceil(),
                    max_hp: bug.max_hp,
                    total_damage: bug.total_damage,
                    remaining_sec: 0.0_f64.max(bug.remaining_sec.ceil()),
                    totems_alive,
                }
            });
        let stick_bug_cooldown_sec =
            get_stick_bug_cooldown_remaining_sec(&self.catalog, save, now_ms);
        let magic_bean_count = get_item_count(&self.catalog, save, ItemId::MagicBean);

        let blender_queue = save.blender_queue.clone();
        let blender_rem_sec = blender_queue.as_ref().map_or(0.0, |q| {
            let spd = 1.0_f64.max(get_blender_speed_multiplier(save));
            0.0_f64.max(((q.duration_sec - q.progress_sec) / spd).ceil())
        });
        let blender_key = blender_queue.as_ref().map_or_else(
            || "no".to_string(),
            |q| {
                format!(
                    "{}:{}/{}",
                    blender_recipe_id_as_str(q.recipe_id),
                    blender_rem_sec as i64,
                    q.duration_sec
                )
            },
        );

        let robo_snap = save
            .robo_challenge
            .as_ref()
            .and_then(|rc| rc.active_run.as_ref())
            .filter(|run| run.active)
            .map(|run| {
                let target_field_name =
                    crate::i18n::field_short_name(&self.catalog, run.target_field_id, lang)
                        .to_string();
                let reroll_cost = crate::logic::get_robo_reroll_cost(&self.catalog, Some(run));
                HudRoboChallenge {
                    active: true,
                    phase: run.phase,
                    round: run.round,
                    remaining_sec: 0.0_f64.max(run.remaining_sec.ceil()),
                    max_round_sec: run.max_round_sec,
                    target_field_id: run.target_field_id,
                    target_field_name,
                    pollen_collected: js_round(run.pollen_collected),
                    target_pollen: run.target_pollen,
                    mobs_defeated: run.mobs_defeated,
                    target_mobs: run.target_mobs,
                    cogs_in_run: run.cogs_in_run,
                    offered_upgrades: run.offered_upgrades.clone(),
                    reroll_cost,
                }
            });
        let cogs = save.cogs.unwrap_or(0);
        let robo_pass_count = get_item_count(&self.catalog, save, ItemId::RoboPass);
        let sticker_bonuses = get_sticker_stack_bonuses(&self.catalog, Some(save));
        let robo_key = robo_snap.as_ref().map_or_else(
            || "no".to_string(),
            |r| {
                format!(
                    "{}:{}:{}:{}/{}:{}/{}:{}:{}:{}",
                    match r.phase {
                        RoboRunPhase::Round => "round",
                        RoboRunPhase::UpgradeChoice => "upgrade_choice",
                    },
                    r.round,
                    r.remaining_sec as i64,
                    r.pollen_collected as i64,
                    r.target_pollen,
                    r.mobs_defeated,
                    r.target_mobs,
                    r.cogs_in_run,
                    r.offered_upgrades.len(),
                    r.reroll_cost
                )
            },
        );

        let meteor_shower_remaining_sec =
            self.world_event_ctrl.meteor_shower_remaining_sec.ceil();
        let meteor_shower_cooldown_sec =
            get_meteor_shower_cooldown_remaining_sec(&self.catalog, save, now_ms);
        let gumdrop_rain_remaining_sec = self.world_event_ctrl.gumdrop_rain_remaining_sec.ceil();
        let gumdrop_rain_cooldown_sec =
            get_gumdrop_rain_cooldown_remaining_sec(&self.catalog, save, now_ms);
        let ant_challenge_snap = self
            .world_event_ctrl
            .ant_challenge
            .as_ref()
            .filter(|c| c.active)
            .map(|ant_ch| {
                let field_name =
                    crate::i18n::field_short_name(&self.catalog, ant_ch.field_id, lang).to_string();
                HudAntChallenge {
                    active: true,
                    wave: ant_ch.wave,
                    score: f64::from(ant_ch.score),
                    remaining_sec: 0.0_f64.max(ant_ch.remaining_sec.ceil()),
                    mobs_alive: self.world_event_ctrl.ant_mobs.len() as u32,
                    field_name,
                }
            });
        let ant_pass_count = get_item_count(&self.catalog, save, ItemId::AntPass);
        let scheduled_events = get_scheduled_events_status(
            &self.catalog,
            save,
            &ActiveWorldEventFlags {
                sprout_active: active_sprout_snap.is_some(),
                sprout_remaining_sec: active_sprout_snap
                    .as_ref()
                    .map_or(0.0, |s| s.remaining_sec),
                honeystorm_remaining_sec,
                meteor_shower_remaining_sec,
                gumdrop_rain_remaining_sec,
                stick_bug_remaining_sec: stick_bug_snap.as_ref().map_or(0.0, |s| s.remaining_sec),
                mondo_chick_active: self
                    .mob_boss_ctrl
                    .bosses
                    .iter()
                    .any(|b| b.active && b.kind == BossKind::MondoChick),
            },
            now_ms,
        );
        let ready_events_count = scheduled_events
            .iter()
            .filter(|e| e.unlocked && e.ready)
            .count() as u32;
        let phase7_events_key = format!(
            "ms:{meteor_shower_remaining_sec}/{meteor_shower_cooldown_sec}|gr:{gumdrop_rain_remaining_sec}/{gumdrop_rain_cooldown_sec}|ac:{}|ap:{ant_pass_count}|re:{ready_events_count}",
            ant_challenge_snap.as_ref().map_or_else(
                || "no".to_string(),
                |ac| format!("{}:{}:{}:{}", ac.wave, ac.score, ac.remaining_sec, ac.mobs_alive)
            )
        );

        let sprout_key = active_sprout_snap.as_ref().map_or_else(
            || "no".to_string(),
            |s| {
                format!(
                    "{}:{}:{}",
                    sprout_tier_id_as_str(s.tier_id),
                    s.pollen_remaining,
                    s.remaining_sec
                )
            },
        );
        let stick_key = stick_bug_snap.as_ref().map_or_else(
            || format!("cd{stick_bug_cooldown_sec}"),
            |s| format!("{}:{}:{}:{}", s.hp, s.total_damage, s.remaining_sec, s.totems_alive),
        );
        let events_key = format!(
            "{sprout_key}|hs:{honeystorm_remaining_sec}/{honeystorm_cooldown_sec}|sb:{stick_key}|mb:{magic_bean_count}|bl:{blender_key}:nb:{}:nr:{}|rc:{robo_key}|cg:{cogs}|rp:{robo_pass_count}|st:{}/{}|{phase7_events_key}",
            if self.world.near_blender { 1 } else { 0 },
            if self.world.near_robo_station { 1 } else { 0 },
            sticker_bonuses.stacked_count,
            sticker_bonuses.total_owned_count
        );

        let debug_stats = if self.world.is_debug_mode {
            Some(HudDebugStats {
                fps: self.world.debug_fps,
                frame_ms: self.world.debug_frame_ms,
                sprite_count: 0,
                chunk_count: self.world.visible_chunk_keys.len() as u32,
                bee_count: self.swarm_ctrl.bee_actors.len() as u32,
                mob_count: self
                    .mob_boss_ctrl
                    .mobs
                    .iter()
                    .filter(|m| m.hp > 0.0)
                    .count() as u32,
            })
        } else {
            None
        };
        let debug_key = debug_stats.map_or_else(String::new, |d| {
            format!(
                "|dbg:{}:{}:{}:{}:{}",
                d.fps, d.frame_ms, d.sprite_count, d.chunk_count, d.mob_count
            )
        });

        let live_field_id = cur_field.map(|f| f.id);
        let live_stats = get_player_stat_summary(
            &self.catalog,
            save,
            Some(&self.world.buffs),
            self.world.elapsed_sec,
            live_field_id,
            now_ms,
        );
        let mut pollen_breakdowns = BTreeMap::new();
        pollen_breakdowns.insert(
            PollenColor::White,
            get_pollen_multiplier_breakdown(
                &self.catalog,
                Some(save),
                Some(&self.world.buffs),
                PollenColor::White,
                self.world.elapsed_sec,
                live_field_id,
                now_ms,
            ),
        );
        pollen_breakdowns.insert(
            PollenColor::Blue,
            get_pollen_multiplier_breakdown(
                &self.catalog,
                Some(save),
                Some(&self.world.buffs),
                PollenColor::Blue,
                self.world.elapsed_sec,
                live_field_id,
                now_ms,
            ),
        );
        pollen_breakdowns.insert(
            PollenColor::Red,
            get_pollen_multiplier_breakdown(
                &self.catalog,
                Some(save),
                Some(&self.world.buffs),
                PollenColor::Red,
                self.world.elapsed_sec,
                live_field_id,
                now_ms,
            ),
        );
        let stats_key = format!(
            "{:.2}:{:.2}:{:.2}:{:.2}:{:.2}",
            live_stats.white_mult,
            live_stats.blue_mult,
            live_stats.red_mult,
            live_stats.speed_mult,
            live_stats.crit_chance
        );

        let p_color = self.world.backpack_pollen_colors;
        let hotbar_key = hotbar_slots
            .iter()
            .map(|id| {
                format!(
                    "{}:{}",
                    hotbar_id_as_str(*id),
                    hotbar_counts.get(id).copied().unwrap_or(0)
                )
            })
            .collect::<Vec<_>>()
            .join(",");

        let (left_guard_id, right_guard_id) =
            crate::systems::economy::resolve_equipped_guards(&self.catalog, save);
        let lang_code = match lang {
            AppLanguage::Ru => "ru",
            AppLanguage::En => "en",
        };
        let key = format!(
            "{lang_code}|{}|{}/{}|{}|{}|{}|{}:{}|{}:{}|{}|{}|{}|{}/{}|{}|{},{px_y}|{}|z:{:.2}|sb:{}|{buff_key}|{banner_key}|{boss_key}|{hotbar_key}|{events_key}|{stats_key}|{}:{}:{}{debug_key}",
            js_round(save.honey) as i64,
            js_round(save.pollen) as i64,
            capacity,
            backpack_id_as_str(backpack.id),
            save.tickets,
            tool_id_as_str(tool.id),
            left_guard_id.map_or("nol", guard_id_as_str),
            right_guard_id.map_or("nor", guard_id_as_str),
            save.sprinkler_id.map_or("none", sprinkler_id_as_str),
            self.sprinkler_ctrl.placed_sprinklers.len(),
            js_round(self.mob_boss_ctrl.player_hp) as i64,
            in_hive_zone,
            convert_rate,
            save.bees.len(),
            save.hive_slots,
            cur_field.map_or("road", |f| field_id_as_str(f.id)),
            mx,
            self.world.converting,
            self.world.user_zoom_scale,
            self.world.selected_bee_uid.as_deref().unwrap_or(""),
            js_round(p_color.white) as i64,
            js_round(p_color.blue) as i64,
            js_round(p_color.red) as i64,
            px_y = my,
        );

        let boss_bar = nearest_alive_boss.map(|b| {
            let def = self.catalog.boss_by_id.get(&b.kind);
            HudBossBar {
                kind: b.kind,
                name: crate::i18n::boss_name(&self.catalog, b.kind, lang).to_string(),
                hp: b.hp,
                max_hp: b.max_hp,
                level: b.level,
                color: def.map_or_else(|| "#EF4444".to_string(), |d| d.accent_color.clone()),
                phase: b.phase,
                is_rogue: Some(
                    def.and_then(|d| d.spawn_mode)
                        .unwrap_or(BossSpawnMode::Fixed)
                        != BossSpawnMode::Fixed,
                ),
            }
        });

        let snapshot = HudSnapshot {
            honey: save.honey,
            pollen: save.pollen,
            tickets: save.tickets,
            capacity,
            backpack_id: Some(backpack.id),
            backpack_name: crate::i18n::backpack_name(&self.catalog, backpack.id, lang).to_string(),
            is_backpack_full: full,
            in_hive_zone,
            convert_rate,
            tool_id: tool.id,
            tool_name: crate::i18n::tool_name(&self.catalog, tool.id, lang).to_string(),
            guard_id: right_guard_id.or(left_guard_id),
            left_guard_id,
            right_guard_id,
            sprinkler_id: save.sprinkler_id,
            placed_sprinklers_count: self.sprinkler_ctrl.placed_sprinklers.len() as u32,
            max_sprinklers: sprinkler.map_or(0, |s| s.max_placed),
            bee_count: save.bees.len() as u32,
            hive_slots: save.hive_slots,
            treats: save.treats,
            player_hp: js_round(self.mob_boss_ctrl.player_hp),
            player_max_hp: self.get_max_player_hp(save),
            field_id: cur_field.map(|f| f.id),
            location_name,
            field_color_label,
            field_mult_label,
            world_meters: WorldPoint { x: mx, y: my },
            player_world_pos: WorldPoint {
                x: js_round(self.world.player_x),
                y: js_round(self.world.player_y),
            },
            pollen_multiplier: coeff,
            pollen_by_color: PollenByColor {
                white: js_round(p_color.white),
                blue: js_round(p_color.blue),
                red: js_round(p_color.red),
            },
            live_stats: Some(live_stats),
            pollen_breakdowns: Some(pollen_breakdowns),
            buffs: active_buffs,
            hotbar_slots,
            hotbar_counts,
            blender_queue,
            converting: self.world.converting,
            banner: self.world.active_banner.clone(),
            zoom_scale: self.world.user_zoom_scale,
            selected_bee_uid: self.world.selected_bee_uid.clone(),
            boss_bar,
            active_sprout: active_sprout_snap,
            honeystorm_remaining_sec: Some(honeystorm_remaining_sec),
            honeystorm_cooldown_sec: Some(honeystorm_cooldown_sec),
            stick_bug_challenge: stick_bug_snap,
            stick_bug_cooldown_sec: Some(stick_bug_cooldown_sec),
            magic_bean_count: Some(magic_bean_count),
            cogs: Some(cogs),
            robo_pass_count: Some(robo_pass_count),
            stacked_stickers_count: Some(sticker_bonuses.stacked_count as u32),
            total_owned_stickers_count: Some(sticker_bonuses.total_owned_count),
            robo_challenge: robo_snap,
            near_blender: Some(self.world.near_blender),
            near_robo_station: Some(self.world.near_robo_station),
            meteor_shower_remaining_sec: Some(meteor_shower_remaining_sec),
            meteor_shower_cooldown_sec: Some(meteor_shower_cooldown_sec),
            gumdrop_rain_remaining_sec: Some(gumdrop_rain_remaining_sec),
            gumdrop_rain_cooldown_sec: Some(gumdrop_rain_cooldown_sec),
            ant_challenge: ant_challenge_snap,
            ant_pass_count: Some(ant_pass_count),
            ready_events_count: Some(ready_events_count),
            debug_stats,
        };

        (key, snapshot)
    }

    pub fn emit_hud_snapshot(&mut self) {
        let (key, snapshot) = self.build_hud_snapshot();
        if key == self.world.last_hud_key {
            return;
        }
        self.world.last_hud_key = key;
        self.world.latest_hud_snapshot = Some(snapshot.clone());
        self.world
            .events
            .push(SimEvent::HudUpdated(Box::new(snapshot)));
    }
}

fn add_pollen_color(target: &mut PollenByColor, color: PollenColor, amount: f64) {
    match color {
        PollenColor::White => target.white += amount,
        PollenColor::Blue => target.blue += amount,
        PollenColor::Red => target.red += amount,
    }
}

fn field_id_as_str(id: FieldId) -> &'static str {
    match id {
        FieldId::Sunflower => "sunflower",
        FieldId::Dandelion => "dandelion",
        FieldId::Mushroom => "mushroom",
        FieldId::BlueFlower => "blue_flower",
        FieldId::Clover => "clover",
        FieldId::Spider => "spider",
        FieldId::Bamboo => "bamboo",
        FieldId::Strawberry => "strawberry",
        FieldId::Pineapple => "pineapple",
        FieldId::Stump => "stump",
        FieldId::Cactus => "cactus",
        FieldId::Pumpkin => "pumpkin",
        FieldId::PineTree => "pine_tree",
        FieldId::Rose => "rose",
        FieldId::MountainTop => "mountain_top",
        FieldId::Pepper => "pepper",
        FieldId::Coconut => "coconut",
    }
}

fn boss_kind_as_str(kind: BossKind) -> &'static str {
    match kind {
        BossKind::KingBeetle => "king_beetle",
        BossKind::TunnelGolem => "tunnel_golem",
        BossKind::StumpSnail => "stump_snail",
        BossKind::CoconutCrab => "coconut_crab",
        BossKind::MondoChick => "mondo_chick",
    }
}

fn buff_id_as_str(id: BuffId) -> &'static str {
    match id {
        BuffId::Haste => "haste",
        BuffId::Focus => "focus",
        BuffId::Melody => "melody",
        BuffId::HoneyMark => "honey_mark",
        BuffId::PollenMark => "pollen_mark",
        BuffId::Inspire => "inspire",
        BuffId::BlueBoost => "blue_boost",
        BuffId::RedBoost => "red_boost",
        BuffId::WhiteBoost => "white_boost",
        BuffId::BerryRed => "berry_red",
        BuffId::BerryBlue => "berry_blue",
        BuffId::BerryWhite => "berry_white",
        BuffId::SeedBoost => "seed_boost",
        BuffId::StingerAttack => "stinger_attack",
        BuffId::GumdropsBoost => "gumdrops_boost",
        BuffId::FieldBoost => "field_boost",
        BuffId::OilBoost => "oil_boost",
        BuffId::EnzymesBoost => "enzymes_boost",
        BuffId::RedExtractBoost => "red_extract_boost",
        BuffId::BlueExtractBoost => "blue_extract_boost",
        BuffId::GlueBoost => "glue_boost",
        BuffId::TropicalBoost => "tropical_boost",
        BuffId::CloudBoost => "cloud_boost",
        BuffId::SuperSmoothieBoost => "super_smoothie_boost",
        BuffId::RedDriveBoost => "red_drive_boost",
        BuffId::BlueDriveBoost => "blue_drive_boost",
        BuffId::WhiteDriveBoost => "white_drive_boost",
        BuffId::GlitchedDriveBoost => "glitched_drive_boost",
        BuffId::FestiveBlessing => "festive_blessing",
    }
}

fn sprout_tier_id_as_str(tier: SproutTierId) -> &'static str {
    match tier {
        SproutTierId::Normal => "normal",
        SproutTierId::Rare => "rare",
        SproutTierId::Epic => "epic",
        SproutTierId::Legendary => "legendary",
        SproutTierId::Supreme => "supreme",
        SproutTierId::Gummy => "gummy",
        SproutTierId::Moon => "moon",
    }
}

fn blender_recipe_id_as_str(id: BlenderRecipeId) -> &'static str {
    match id {
        BlenderRecipeId::CraftOil => "craft_oil",
        BlenderRecipeId::CraftEnzymes => "craft_enzymes",
        BlenderRecipeId::CraftRedExtract => "craft_red_extract",
        BlenderRecipeId::CraftBlueExtract => "craft_blue_extract",
        BlenderRecipeId::CraftGlue => "craft_glue",
        BlenderRecipeId::CraftGlitter => "craft_glitter",
        BlenderRecipeId::CraftTropicalDrink => "craft_tropical_drink",
        BlenderRecipeId::CraftMicroConverter => "craft_micro_converter",
        BlenderRecipeId::CraftMoonCharm => "craft_moon_charm",
        BlenderRecipeId::CraftSmoothDice => "craft_smooth_dice",
        BlenderRecipeId::CraftLoadedDice => "craft_loaded_dice",
        BlenderRecipeId::CraftSuperSmoothie => "craft_super_smoothie",
    }
}

fn hotbar_id_as_str(id: HotbarAssignableId) -> &'static str {
    match id {
        HotbarAssignableId::Sprinkler => "sprinkler",
        HotbarAssignableId::Treat => "treat",
        HotbarAssignableId::Strawberry => "strawberry",
        HotbarAssignableId::Blueberry => "blueberry",
        HotbarAssignableId::Pineapple => "pineapple",
        HotbarAssignableId::SunflowerSeed => "sunflower_seed",
        HotbarAssignableId::Stinger => "stinger",
        HotbarAssignableId::MicroConverter => "micro_converter",
        HotbarAssignableId::Gumdrops => "gumdrops",
        HotbarAssignableId::FieldDice => "field_dice",
        HotbarAssignableId::SmoothDice => "smooth_dice",
        HotbarAssignableId::LoadedDice => "loaded_dice",
        HotbarAssignableId::MagicBean => "magic_bean",
        HotbarAssignableId::CloudVial => "cloud_vial",
        HotbarAssignableId::TropicalDrink => "tropical_drink",
        HotbarAssignableId::Oil => "oil",
        HotbarAssignableId::Enzymes => "enzymes",
        HotbarAssignableId::RedExtract => "red_extract",
        HotbarAssignableId::BlueExtract => "blue_extract",
        HotbarAssignableId::Glue => "glue",
        HotbarAssignableId::Glitter => "glitter",
        HotbarAssignableId::SuperSmoothie => "super_smoothie",
        HotbarAssignableId::RedDrive => "red_drive",
        HotbarAssignableId::BlueDrive => "blue_drive",
        HotbarAssignableId::WhiteDrive => "white_drive",
        HotbarAssignableId::GlitchedDrive => "glitched_drive",
    }
}

fn backpack_id_as_str(id: crate::types::BackpackId) -> &'static str {
    match id {
        crate::types::BackpackId::Pouch => "pouch",
        crate::types::BackpackId::Jar => "jar",
        crate::types::BackpackId::Backpack => "backpack",
        crate::types::BackpackId::Canister => "canister",
        crate::types::BackpackId::MegaJug => "mega_jug",
        crate::types::BackpackId::Compressor => "compressor",
        crate::types::BackpackId::EliteBarrel => "elite_barrel",
        crate::types::BackpackId::PortOHive => "port_o_hive",
        crate::types::BackpackId::PorcelainPortOHive => "porcelain_port_o_hive",
        crate::types::BackpackId::CoconutCanister => "coconut_canister",
    }
}

fn tool_id_as_str(id: ToolId) -> &'static str {
    match id {
        ToolId::Scoop => "scoop",
        ToolId::Rake => "rake",
        ToolId::Clippers => "clippers",
        ToolId::Magnet => "magnet",
        ToolId::Vacuum => "vacuum",
        ToolId::SuperScooper => "super_scooper",
        ToolId::Pulsar => "pulsar",
        ToolId::ElectroMagnet => "electro_magnet",
        ToolId::HoneyDipper => "honey_dipper",
        ToolId::BubbleWand => "bubble_wand",
        ToolId::Scythe => "scythe",
        ToolId::PorcelainDipper => "porcelain_dipper",
        ToolId::PetalWand => "petal_wand",
        ToolId::TidePopper => "tide_popper",
        ToolId::DarkScythe => "dark_scythe",
        ToolId::Gummyballer => "gummyballer",
    }
}

fn guard_id_as_str(id: crate::types::GuardId) -> &'static str {
    match id {
        crate::types::GuardId::BraveLeftGuard => "brave_left_guard",
        crate::types::GuardId::BraveGuard => "brave_guard",
        crate::types::GuardId::BuckoGuard => "bucko_guard",
        crate::types::GuardId::RubyLeftGuard => "ruby_left_guard",
        crate::types::GuardId::SilkLeftGuard => "silk_left_guard",
        crate::types::GuardId::RileyGuard => "riley_guard",
        crate::types::GuardId::AquaRightGuard => "aqua_right_guard",
        crate::types::GuardId::HoneyRightGuard => "honey_right_guard",
        crate::types::GuardId::CobaltGuard => "cobalt_guard",
        crate::types::GuardId::CrimsonGuard => "crimson_guard",
        crate::types::GuardId::PetalLeftGuard => "petal_left_guard",
        crate::types::GuardId::GummyRightGuard => "gummy_right_guard",
    }
}

fn sprinkler_id_as_str(id: crate::types::SprinklerId) -> &'static str {
    match id {
        crate::types::SprinklerId::BasicSprinkler => "basic_sprinkler",
        crate::types::SprinklerId::SilverSprinkler => "silver_sprinkler",
        crate::types::SprinklerId::GoldenSprinkler => "golden_sprinkler",
        crate::types::SprinklerId::DiamondSprinkler => "diamond_sprinkler",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::logic::{add_inventory_item, create_initial_save_state};

    #[test]
    fn chunk_generation_is_deterministic_with_hash2d() {
        let cat = global_catalog().expect("catalog");
        let save = create_initial_save_state(cat, 1000);
        let e1 = SwarmSimulationEngine::with_catalog(cat.clone(), save.clone(), 42, 1000);
        let e2 = SwarmSimulationEngine::with_catalog(cat.clone(), save, 42, 1000);

        assert!(!e1.world().flowers.is_empty());
        assert_eq!(e1.world().visible_chunk_keys, e2.world().visible_chunk_keys);
        assert_eq!(e1.world().active_flower_keys, e2.world().active_flower_keys);
        assert_eq!(e1.world().flowers, e2.world().flowers);
    }

    #[test]
    fn collision_pushes_player_out_of_locked_five_bee_gate() {
        let cat = global_catalog().expect("catalog");
        let save = create_initial_save_state(cat, 1000);
        let mut engine = SwarmSimulationEngine::with_catalog(cat.clone(), save, 7, 1000);
        engine.set_phase(GamePhase::Playing);

        let five_bee_field = cat
            .world
            .fields
            .iter()
            .find(|f| f.required_bees == 5)
            .expect("5-bee field");
        engine.world.player_x = five_bee_field.cx;
        engine.world.player_y = five_bee_field.cy;
        engine.step_at(0.016, 1016);

        let min_x = five_bee_field.cx - five_bee_field.half_w - 26.0;
        let max_x = five_bee_field.cx + five_bee_field.half_w + 26.0;
        let min_y = five_bee_field.cy - five_bee_field.half_h - 26.0;
        let max_y = five_bee_field.cy + five_bee_field.half_h + 26.0;
        let inside = engine.world().player_x > min_x
            && engine.world().player_x < max_x
            && engine.world().player_y > min_y
            && engine.world().player_y < max_y;
        assert!(!inside);
        assert!(engine.world().active_banner.is_some());
    }

    #[test]
    fn net_swing_gathers_pollen_and_increments_tool_swings() {
        let cat = global_catalog().expect("catalog");
        let mut save = create_initial_save_state(cat, 2000);
        let sunflower = cat.field(FieldId::Sunflower).expect("sunflower");
        save.field_id = FieldId::Sunflower;
        let mut engine = SwarmSimulationEngine::with_catalog(cat.clone(), save, 123, 2000);
        engine.set_phase(GamePhase::Playing);
        assert!(engine.teleport_to_field(FieldId::Sunflower));

        let swings_before = engine.save().stats.tool_swings;
        let pollen_before = engine.save().pollen;
        engine.world.swing_cooldown = 0.0;
        engine.trigger_net_swing();

        assert_eq!(engine.save().stats.tool_swings, swings_before + 1);
        assert!(engine.save().pollen > pollen_before);
        assert!(
            (engine.world().player_x - sunflower.cx).hypot(engine.world().player_y - sunflower.cy)
                < 5.0
        );
        let events = engine.drain_events();
        assert!(events
            .iter()
            .any(|e| matches!(e, SimEvent::SpawnSwingArc { .. })));
    }

    #[test]
    fn hive_conversion_drains_colored_pollen_and_completes() {
        let cat = global_catalog().expect("catalog");
        let mut save = create_initial_save_state(cat, 5000);
        save.pollen = 40.0;
        let mut engine = SwarmSimulationEngine::with_catalog(cat.clone(), save, 99, 5000);
        engine.set_phase(GamePhase::Playing);
        engine.world.backpack_pollen_colors = PollenByColor {
            white: 20.0,
            blue: 12.0,
            red: 8.0,
        };
        engine.start_conversion();
        assert!(engine.world().converting);

        let bee_clone = engine.swarm().bee_actors[0].clone();
        let cell_pos = get_hive_cell_world_position(cat, 0);
        engine
            .world
            .handle_bee_converted_at_hive(cat, &bee_clone, 50.0, cell_pos);
        engine.flush_pending();

        assert_eq!(engine.save().pollen, 0.0);
        assert!(!engine.world().converting);
        assert_eq!(engine.world().backpack_pollen_colors, PollenByColor::default());
        assert!(engine.save().honey > 0.0);
        assert!(engine
            .swarm()
            .bee_actors
            .iter()
            .all(|b| b.convert_phase == Some(BeeConvertPhase::ToPlayer)));
    }

    #[test]
    fn boost_and_hud_snapshot_dedup_work_cleanly() {
        let cat = global_catalog().expect("catalog");
        let mut save = create_initial_save_state(cat, 10_000);
        save = add_inventory_item(cat, &save, ItemId::Oil, 1);
        let mut engine = SwarmSimulationEngine::with_catalog(cat.clone(), save, 55, 10_000);
        engine.set_phase(GamePhase::Playing);

        assert!(engine.use_inventory_boost(ItemId::Oil));
        assert_eq!(get_item_count(cat, engine.save(), ItemId::Oil), 0);
        assert!(
            get_active_buff_stacks(Some(&engine.world().buffs), BuffId::OilBoost, engine.world().elapsed_sec) > 0
        );

        let _ = engine.drain_events();
        engine.emit_hud_snapshot();
        // Same state should deduplicate without emitting another HudUpdated event.
        assert!(!engine
            .drain_events()
            .iter()
            .any(|e| matches!(e, SimEvent::HudUpdated(_))));
    }

    #[test]
    fn normal_flowers_default_to_one_layer_and_single_swing_does_not_wipe_healthy_flower() {
        let cat = global_catalog().expect("catalog");
        let mut save = create_initial_save_state(cat, 2000);
        save.field_id = FieldId::Sunflower;
        let mut engine = SwarmSimulationEngine::with_catalog(cat.clone(), save, 321, 2000);
        engine.set_phase(GamePhase::Playing);
        assert!(engine.teleport_to_field(FieldId::Sunflower));

        let normal_flowers: Vec<&FlowerEntity> = engine
            .world()
            .flowers
            .values()
            .filter(|f| f.special_type == FlowerSpecialType::Normal && f.pollen > 0.5)
            .collect();
        assert!(!normal_flowers.is_empty());
        assert!(normal_flowers.iter().all(|f| f.max_layers == 1 && f.layers == 1));

        // Even a strong swing leaves healthy flowers alive instead of wiping the whole patch in 1 click.
        engine.world.swing_cooldown = 0.0;
        engine.trigger_net_swing();
        let remaining_near = engine
            .world()
            .flowers
            .values()
            .filter(|f| {
                f.field_id == FieldId::Sunflower
                    && (f.x - engine.world().player_x).hypot(f.y - engine.world().player_y) <= 112.0
                    && f.pollen > 0.5
            })
            .count();
        assert!(remaining_near > 0);
    }

    #[test]
    fn higher_gate_fields_spawn_multi_layer_richer_normal_flowers() {
        let cat = global_catalog().expect("catalog");
        let mut save = create_initial_save_state(cat, 2500);
        for idx in 1..35 {
            save.bees.push(crate::types::OwnedBee {
                uid: format!("bee-{idx}"),
                species_id: BeeSpeciesId::Basic,
                level: 1,
                xp: Some(0.0),
                hive_slot: Some(idx as u32),
                gifted: None,
            });
        }
        save.hive_slots = 35;
        let mut engine = SwarmSimulationEngine::with_catalog(cat.clone(), save, 321, 2500);
        engine.set_phase(GamePhase::Playing);
        assert!(engine.teleport_to_field(FieldId::Pepper));

        let pepper_normals: Vec<&FlowerEntity> = engine
            .world()
            .flowers
            .values()
            .filter(|f| {
                f.field_id == FieldId::Pepper
                    && f.special_type == FlowerSpecialType::Normal
                    && f.pollen > 0.5
            })
            .collect();
        assert!(!pepper_normals.is_empty());
        assert!(pepper_normals.iter().all(|f| f.max_layers == 5 && f.layers == 5));
        assert!(pepper_normals.iter().all(|f| f.max_pollen > 40.0));
        assert!(engine.hud_snapshot().field_mult_label.is_empty());
    }

    #[test]
    fn hive_wall_collision_keeps_player_out_of_cells_while_convert_pad_stays_clear() {
        let cat = global_catalog().expect("catalog");
        let save = create_initial_save_state(cat, 3000);
        let mut engine = SwarmSimulationEngine::with_catalog(cat.clone(), save, 77, 3000);
        engine.set_phase(GamePhase::Playing);

        let plaza = &cat.constants.hive_plaza;
        engine.world.player_x = plaza.hive_x;
        engine.world.player_y = plaza.hive_y + WORLD_HIVE_WALL_FRONT_OFFSET_Y - 10.0;
        engine.step_at(0.016, 3016);
        assert!(
            engine.world().player_y
                >= plaza.hive_y + WORLD_HIVE_WALL_FRONT_OFFSET_Y + 16.0 - 1e-6
        );

        engine.world.player_x = plaza.pad_x;
        engine.world.player_y = plaza.pad_y;
        engine.step_at(0.016, 3032);
        assert!((engine.world().player_y - plaza.pad_y).abs() < 1e-3);

        let (c0, alt0) = get_hive_cell_3d_position(cat, 0);
        assert!(engine.handle_hive_wall_click(c0.x, alt0));
    }

    #[test]
    fn robo_station_interaction_and_hud_snapshot() {
        let cat = global_catalog().expect("catalog");
        let mut save = create_initial_save_state(cat, 4000);
        for idx in 1..15 {
            save.bees.push(crate::types::OwnedBee {
                uid: format!("rb-{idx}"),
                species_id: BeeSpeciesId::Basic,
                level: 1,
                xp: Some(0.0),
                hive_slot: Some(idx as u32),
                gifted: None,
            });
        }
        save.hive_slots = 15;
        save = add_inventory_item(cat, &save, ItemId::RoboPass, 1);

        let mut engine = SwarmSimulationEngine::with_catalog(cat.clone(), save, 99, 4000);
        engine.set_phase(GamePhase::Playing);
        let rs = cat.constants.robo_station_pos;
        engine.world.player_x = rs.x;
        engine.world.player_y = rs.y;
        engine.step_at(0.016, 4016);
        assert!(engine.world().near_robo_station);
        assert_eq!(engine.hud_snapshot().near_robo_station, Some(true));

        let _ = engine.drain_events();
        engine.interact_nearby();
        assert!(engine
            .drain_events()
            .iter()
            .any(|e| matches!(e, SimEvent::OpenRoboTerminal)));

        assert!(engine.start_robo_challenge());
        let snap = engine.hud_snapshot();
        let rc = snap.robo_challenge.as_ref().expect("robo hud");
        assert_eq!(rc.round, 1);
        assert_eq!(rc.phase, RoboRunPhase::Round);
        assert!(rc.max_round_sec > 0.0);
    }

    #[test]
    fn camera_orbit_clamps_pitch_and_rotates_wasd_direction() {
        let cat = global_catalog().expect("catalog");
        let save = create_initial_save_state(cat, 5000);
        let mut engine = SwarmSimulationEngine::with_catalog(cat.clone(), save, 101, 5000);
        engine.set_phase(GamePhase::Playing);

        engine.orbit_camera(PI * 0.5, 5.0);
        assert!((engine.world().camera_yaw - PI * 0.5).abs() < 1e-6);
        assert!((engine.world().camera_pitch - 1.42).abs() < 1e-6);
        engine.orbit_camera(0.0, -5.0);
        assert!((engine.world().camera_pitch - (-0.55)).abs() < 1e-6);

        let start_x = engine.world().player_x;
        let start_y = engine.world().player_y;
        engine.handle_key_down("KeyW");
        engine.step_at(0.05, 5050);
        engine.handle_key_up("KeyW");

        assert!(engine.world().player_x < start_x - 1.0);
        assert!((engine.world().player_y - start_y).abs() < 1e-4);

        let mid_x = engine.world().player_x;
        let mid_y = engine.world().player_y;
        engine.handle_key_down("KeyD");
        engine.step_at(0.05, 5100);
        engine.handle_key_up("KeyD");

        assert!((engine.world().player_x - mid_x).abs() < 1e-4);
        assert!(engine.world().player_y < mid_y - 1.0);
    }

    #[test]
    fn clicking_behind_player_swings_forward_without_turning_back() {
        let cat = global_catalog().expect("catalog");
        let save = create_initial_save_state(cat, 5500);
        let mut engine = SwarmSimulationEngine::with_catalog(cat.clone(), save, 303, 5500);
        engine.set_phase(GamePhase::Playing);
        let sunflower = &cat.field_by_id[&FieldId::Sunflower];
        engine.instant_teleport_to(sunflower.cx, sunflower.cy, Some(FieldId::Sunflower), "#FACC15");

        let forward_angle = 0.25_f64;
        engine.world.look_angle = forward_angle;
        engine.world.player_facing = 1;

        // Клик позади игрока не должен разворачивать персонажа или его взмах назад
        let behind_x = sunflower.cx - forward_angle.cos() * 140.0;
        let behind_y = sunflower.cy - forward_angle.sin() * 140.0;
        engine.handle_pointer_down_world(behind_x, behind_y);

        assert!((engine.world().look_angle - forward_angle).abs() < 1e-6);
        assert_eq!(engine.world().player_facing, 1);
    }

    #[test]
    fn player_jump_integrates_arc_lands_and_dodges_low_telegraphs() {
        let cat = global_catalog().expect("catalog");
        let save = create_initial_save_state(cat, 6000);
        let mut engine = SwarmSimulationEngine::with_catalog(cat.clone(), save, 202, 6000);
        engine.set_phase(GamePhase::Playing);

        assert!(engine.world().player_grounded);
        assert!(engine.trigger_player_jump());
        assert!(!engine.world().player_grounded);
        // Повторный прыжок в воздухе запрещён до приземления
        assert!(!engine.trigger_player_jump());

        let mut max_alt = 0.0_f64;
        for step_idx in 1..=20 {
            engine.step_at(0.04, 6000 + step_idx * 40);
            max_alt = max_alt.max(engine.world().player_altitude);
        }
        assert!(max_alt > 80.0);
        assert!(engine.world().player_grounded);
        assert!((engine.world().player_altitude - 0.0).abs() < 1e-6);

        // Проверка уклонения в прыжке от наземного телеграфа
        let hp_before = engine.mobs_and_bosses().player_hp;
        assert!(engine.trigger_player_jump());
        for step_idx in 1..=8 {
            engine.step_at(0.04, 6900 + step_idx * 40);
        }
        assert!(engine.world().player_altitude >= 45.0);
        let px = engine.world().player_x;
        let py = engine.world().player_y;
        engine.mob_boss_ctrl.telegraphs[0] = super::entities::TelegraphStrike {
            active: true,
            x: px,
            y: py,
            radius: 90.0,
            progress: 0.99,
            duration: 1.0,
            damage: 35.0,
            color: "#EF4444".to_string(),
            is_wind: false,
            knockback: 60.0,
            source_name: "Test".to_string(),
            shape: Some(super::entities::TelegraphShape::Circle),
            end_x: None,
            end_y: None,
            width: None,
        };
        engine.step_at(0.02, 7240);
        assert!((engine.mobs_and_bosses().player_hp - hp_before).abs() < 1e-6);
    }
}

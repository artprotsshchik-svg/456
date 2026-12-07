//! Сериализация, десериализация, миграции v3–v10 и санитизация сохранений (`src/game/systems/save.ts`).

use std::collections::{BTreeMap, BTreeSet};

use serde::de::DeserializeOwned;
use serde_json::{Map, Value};

use crate::catalog::GameCatalog;
use crate::error::{CoreError, CoreResult};
use crate::i18n::pick;
use crate::types::GuardSlotSide;
use crate::math::js_round;
use crate::systems::economy::get_backpack_capacity;
use crate::systems::items::{
    RawInventoryInput, build_inventory_from_state, create_initial_consumable_items,
    create_initial_inventory, sync_legacy_containers_from_inventory, build_inventory_from_raw,
};
use crate::systems::realtime::clamp_now_ms;
use crate::systems::robo_challenge::create_initial_robo_challenge_state;
use crate::systems::stickers::create_initial_sticker_state;
use crate::types::{
    AchievementSaveState, AmuletKind, AmuletSaveState, AppLanguage, BackpackId,
    BeeSpeciesId, BeltId, BlenderJob,
    BlenderRecipeId, BootsId, BossKind, DigitalBeeEnhancements, EquippedAmuletEntry, FieldId,
    GameSaveState, GameStats, GuardId, HotbarAssignableId, MaskId,
    MemoryMatchTierId, MobKind, OwnedBee, PartialAmuletBonuses,
    PollenByColor, RarityTier, RoboChallengeSaveState, RoboRunPhase,
    RoboRunState, RoboUpgradeId, SprinklerId, StickerId, StickerSaveState, ToolId,
    WorldEventsSaveState,
};

pub const SAVE_VERSION: u32 = 10;
pub const SAVE_STORAGE_KEY: &str = "roy_i_med_save_v10";
pub const LEGACY_SAVE_STORAGE_KEY_V9: &str = "roy_i_med_save_v9";
pub const LEGACY_SAVE_STORAGE_KEY_V8: &str = "roy_i_med_save_v8";
pub const LEGACY_SAVE_STORAGE_KEY_V7: &str = "roy_i_med_save_v7";
pub const LEGACY_SAVE_STORAGE_KEY_V6: &str = "roy_i_med_save_v6";
pub const LEGACY_SAVE_STORAGE_KEY_V5: &str = "roy_i_med_save_v5";
pub const LEGACY_SAVE_STORAGE_KEY_V4: &str = "roy_i_med_save_v4";
pub const LEGACY_SAVE_STORAGE_KEY_V3: &str = "roy_i_med_save_v3";

#[derive(Debug, Clone, PartialEq)]
pub struct ImportSaveResult {
    pub ok: bool,
    pub state: Option<GameSaveState>,
    pub error: Option<String>,
}

fn as_finite_f64(v: &Value) -> Option<f64> {
    v.as_f64().filter(|n| n.is_finite())
}

fn parse_enum_str<T: DeserializeOwned>(v: &Value) -> Option<T> {
    let s = v.as_str()?;
    serde_json::from_value(Value::String(s.to_string())).ok()
}

fn amulet_kind_as_str(kind: AmuletKind) -> &'static str {
    match kind {
        AmuletKind::Star => "star",
        AmuletKind::Moon => "moon",
        AmuletKind::KingBeetle => "king_beetle",
        AmuletKind::StickBug => "stick_bug",
        AmuletKind::Cog => "cog",
        AmuletKind::Ant => "ant",
        AmuletKind::Shell => "shell",
    }
}

/// Создаёт стартовое состояние сохранения пасеки версии `SAVE_VERSION = 10` (1:1 `createInitialSaveState`).
pub fn create_initial_save_state(catalog: &GameCatalog, now_ms: u64) -> GameSaveState {
    GameSaveState {
        save_version: SAVE_VERSION,
        last_saved_at_ms: Some(clamp_now_ms(Some(now_ms as f64), 0)),
        honey: 0.0,
        pollen: 0.0,
        tickets: 5.0,
        backpack_id: BackpackId::Pouch,
        unlocked_backpacks: vec![BackpackId::Pouch],
        tool_id: ToolId::Scoop,
        unlocked_tools: vec![ToolId::Scoop],
        sprinkler_id: None,
        unlocked_sprinklers: Vec::new(),
        mask_id: None,
        unlocked_masks: Vec::new(),
        boots_id: None,
        unlocked_boots: Vec::new(),
        belt_id: None,
        unlocked_belts: Vec::new(),
        guard_id: None,
        left_guard_id: None,
        right_guard_id: None,
        unlocked_guards: Some(Vec::new()),
        hive_slots: catalog.constants.initial_hive_slots,
        treats: 5,
        star_treats: 0,
        egg_inventory: BTreeMap::new(),
        items: create_initial_consumable_items(),
        inventory: create_initial_inventory(),
        bees: vec![OwnedBee {
            uid: "bee-1".to_string(),
            species_id: BeeSpeciesId::Basic,
            level: 1,
            xp: Some(0.0),
            hive_slot: Some(0),
            gifted: None,
        }],
        purchased_event_bees: Some(Vec::new()),
        tabby_love_stacks: Some(0),
        amulets: Some(BTreeMap::new()),
        field_id: FieldId::Dandelion,
        discovered_fields: vec![FieldId::Dandelion],
        seen_fields: vec![
            FieldId::Dandelion,
            FieldId::Sunflower,
            FieldId::Mushroom,
            FieldId::BlueFlower,
            FieldId::Clover,
        ],
        field_booster_field_id: None,
        field_booster_extra_field_id: None,
        field_booster_mult: Some(2.0),
        hotbar_slots: Some(catalog.equipment.default_hotbar_slots.clone()),
        blender_queue: None,
        events: Some(WorldEventsSaveState::default()),
        achievements: Some(AchievementSaveState {
            unlocked_ids: Vec::new(),
            claimed_ids: Vec::new(),
        }),
        cogs: Some(0),
        robo_challenge: Some(create_initial_robo_challenge_state()),
        stickers: Some(create_initial_sticker_state()),
        stats: GameStats {
            total_pollen: 0.0,
            pollen_by_color: PollenByColor::default(),
            total_honey: 0.0,
            run_honey: 0.0,
            converted_honey: Some(0.0),
            abilities_triggered: 0,
            upgrades_bought: 0,
            tool_swings: 0,
            distance_walked: 0.0,
            bear_boss_defeats: 0,
            mobs_defeated: Some(0),
            bosses_defeated: Some(0),
            mobs_by_kind: Some(BTreeMap::new()),
            bosses_by_kind: Some(BTreeMap::new()),
            eggs_hatched: Some(0),
            treats_fed: Some(0),
        },
        muted: false,
        screen_shake: Some(true),
        click_to_move: Some(false),
        language: Some(AppLanguage::Ru),
    }
}

/// Синхронизирует инвентарь и сериализует сохранение в JSON (1:1 `serializeSaveState`).
pub fn serialize_save_state(
    catalog: &GameCatalog,
    state: &GameSaveState,
    now_ms: u64,
) -> CoreResult<String> {
    let rebuilt_inv = build_inventory_from_state(catalog, state);
    let synced = sync_legacy_containers_from_inventory(catalog, &rebuilt_inv);
    let mut next = state.clone();
    next.inventory = synced.inventory;
    next.items = synced.items;
    next.treats = synced.treats;
    next.star_treats = synced.star_treats;
    next.egg_inventory = synced.egg_inventory;
    next.save_version = SAVE_VERSION;
    next.last_saved_at_ms = Some(clamp_now_ms(
        Some(now_ms as f64),
        state.last_saved_at_ms.unwrap_or(0),
    ));
    serde_json::to_string(&next).map_err(CoreError::from)
}

pub fn sanitize_events(raw: Option<&Value>) -> WorldEventsSaveState {
    let Some(src) = raw.and_then(|v| v.as_object()) else {
        return WorldEventsSaveState::default();
    };
    let read_floored_u64 = |key: &str| -> Option<u64> {
        src.get(key)
            .and_then(as_finite_f64)
            .filter(|&v| v >= 0.0)
            .map(|v| v.floor() as u64)
    };
    let read_floored_f64 = |key: &str| -> Option<f64> {
        src.get(key)
            .and_then(as_finite_f64)
            .filter(|&v| v >= 0.0)
            .map(|v| v.floor())
    };

    let last_memory_match_at_ms = src
        .get("lastMemoryMatchAtMs")
        .and_then(|v| v.as_object())
        .and_then(|mm_src| {
            let mut mm = BTreeMap::new();
            for (tier_key, tier_id) in [
                ("normal", MemoryMatchTierId::Normal),
                ("night", MemoryMatchTierId::Night),
                ("extreme", MemoryMatchTierId::Extreme),
            ] {
                if let Some(val) = mm_src.get(tier_key).and_then(as_finite_f64) {
                    if val >= 0.0 {
                        mm.insert(tier_id, val.floor() as u64);
                    }
                }
            }
            if mm.is_empty() { None } else { Some(mm) }
        });

    WorldEventsSaveState {
        last_sprout_at_ms: read_floored_u64("lastSproutAtMs"),
        last_honeystorm_at_ms: read_floored_u64("lastHoneystormAtMs"),
        last_stick_bug_at_ms: read_floored_u64("lastStickBugAtMs"),
        best_stick_bug_damage: read_floored_f64("bestStickBugDamage"),
        last_meteor_shower_at_ms: read_floored_u64("lastMeteorShowerAtMs"),
        last_gumdrop_rain_at_ms: read_floored_u64("lastGumdropRainAtMs"),
        last_mondo_at_ms: read_floored_u64("lastMondoAtMs"),
        last_ant_challenge_at_ms: read_floored_u64("lastAntChallengeAtMs"),
        last_free_ant_pass_at_ms: read_floored_u64("lastFreeAntPassAtMs"),
        best_ant_score: read_floored_f64("bestAntScore"),
        last_memory_match_at_ms,
    }
}

pub fn sanitize_hotbar_slots(
    catalog: &GameCatalog,
    raw: Option<&Value>,
) -> Vec<HotbarAssignableId> {
    let mut slots = catalog.equipment.default_hotbar_slots.clone();
    let Some(Value::Array(arr)) = raw else {
        return slots;
    };
    for (i, slot) in slots.iter_mut().enumerate().take(10) {
        if let Some(candidate) = arr.get(i).and_then(parse_enum_str::<HotbarAssignableId>) {
            if catalog.equipment.hotbar_assignable_items.contains(&candidate) {
                *slot = candidate;
            }
        }
    }
    slots
}

pub fn sanitize_blender_queue(catalog: &GameCatalog, raw: Option<&Value>) -> Option<BlenderJob> {
    let src = raw.and_then(|v| v.as_object())?;
    let recipe_id = src.get("recipeId").and_then(parse_enum_str::<BlenderRecipeId>)?;
    let recipe = catalog.blender_recipe_by_id.get(&recipe_id)?;
    let count = src
        .get("count")
        .and_then(as_finite_f64)
        .filter(|&c| c >= 1.0)
        .map(|c| (c.floor() as u32).min(99))
        .unwrap_or(1);
    let duration_sec = src
        .get("durationSec")
        .and_then(as_finite_f64)
        .filter(|&d| d > 0.0)
        .unwrap_or(recipe.duration_sec * (count as f64));
    let progress_sec = src
        .get("progressSec")
        .and_then(as_finite_f64)
        .filter(|&p| p >= 0.0)
        .map(|p| p.min(duration_sec))
        .unwrap_or(0.0);
    Some(BlenderJob {
        recipe_id,
        count,
        duration_sec,
        progress_sec,
        started_at_ms: clamp_now_ms(src.get("startedAtMs").and_then(as_finite_f64), 0),
    })
}

fn dedup_string_array(raw: Option<&Value>) -> Vec<String> {
    let Some(Value::Array(arr)) = raw else {
        return Vec::new();
    };
    let mut seen = BTreeSet::new();
    let mut out = Vec::new();
    for item in arr {
        if let Some(s) = item.as_str() {
            if seen.insert(s.to_string()) {
                out.push(s.to_string());
            }
        }
    }
    out
}

pub fn sanitize_achievements(raw: Option<&Value>) -> AchievementSaveState {
    let Some(src) = raw.and_then(|v| v.as_object()) else {
        return AchievementSaveState::default();
    };
    AchievementSaveState {
        unlocked_ids: dedup_string_array(src.get("unlockedIds")),
        claimed_ids: dedup_string_array(src.get("claimedIds")),
    }
}

pub fn sanitize_amulets(catalog: &GameCatalog, raw: Option<&Value>) -> AmuletSaveState {
    let Some(src) = raw.and_then(|v| v.as_object()) else {
        return BTreeMap::new();
    };
    let mut out = BTreeMap::new();
    let read_capped_bonus = |b_src: &Map<String, Value>, key: &str| -> Option<f64> {
        b_src
            .get(key)
            .and_then(as_finite_f64)
            .filter(|&v| v >= 0.0)
            .map(|v| v.min(2.0))
    };

    for &kind in &catalog.amulets.amulet_kinds {
        let kind_str = amulet_kind_as_str(kind);
        let Some(obj) = src.get(kind_str).and_then(|v| v.as_object()) else {
            continue;
        };
        let clean_bonuses = match obj.get("bonuses").and_then(|v| v.as_object()) {
            Some(b_src) => PartialAmuletBonuses {
                capacity_bonus: read_capped_bonus(b_src, "capacityBonus"),
                pollen_bonus: read_capped_bonus(b_src, "pollenBonus"),
                white_pollen_bonus: read_capped_bonus(b_src, "whitePollenBonus"),
                blue_pollen_bonus: read_capped_bonus(b_src, "bluePollenBonus"),
                red_pollen_bonus: read_capped_bonus(b_src, "redPollenBonus"),
                convert_bonus: read_capped_bonus(b_src, "convertBonus"),
                speed_bonus: read_capped_bonus(b_src, "speedBonus"),
                attack_bonus: read_capped_bonus(b_src, "attackBonus"),
                defense_bonus: read_capped_bonus(b_src, "defenseBonus"),
                crit_chance_bonus: read_capped_bonus(b_src, "critChanceBonus"),
                crit_power_bonus: read_capped_bonus(b_src, "critPowerBonus"),
                instant_convert_ratio: read_capped_bonus(b_src, "instantConvertRatio"),
            },
            None => PartialAmuletBonuses::default(),
        };

        let tier = obj
            .get("tier")
            .and_then(as_finite_f64)
            .map(|t| (t.floor() as i64).clamp(1, 5) as u8)
            .unwrap_or(1);
        let tier_name = obj
            .get("tierName")
            .and_then(|v| v.as_str())
            .filter(|s| !s.is_empty())
            .unwrap_or(kind_str)
            .to_string();
        let rolls = obj
            .get("rolls")
            .and_then(as_finite_f64)
            .filter(|&r| r >= 1.0)
            .map(|r| r.floor() as u32)
            .unwrap_or(1);

        out.insert(
            kind,
            EquippedAmuletEntry {
                kind,
                tier,
                tier_name,
                rolls,
                bonuses: clean_bonuses,
            },
        );
    }
    out
}

pub fn sanitize_purchased_event_bees(
    catalog: &GameCatalog,
    raw: Option<&Value>,
    bees: &[OwnedBee],
) -> Vec<BeeSpeciesId> {
    let mut seen = BTreeSet::new();
    let mut out = Vec::new();
    if let Some(Value::Array(arr)) = raw {
        for v in arr {
            if let Some(id) = parse_enum_str::<BeeSpeciesId>(v) {
                if catalog
                    .bee_species
                    .get(&id)
                    .is_some_and(|sp| sp.rarity == RarityTier::Event)
                    && seen.insert(id)
                {
                    out.push(id);
                }
            }
        }
    }
    for b in bees {
        if catalog
            .bee_species
            .get(&b.species_id)
            .is_some_and(|sp| sp.rarity == RarityTier::Event)
            && seen.insert(b.species_id)
        {
            out.push(b.species_id);
        }
    }
    out
}

fn sanitize_mob_kill_counts(catalog: &GameCatalog, raw: Option<&Value>) -> BTreeMap<MobKind, u64> {
    let Some(src) = raw.and_then(|v| v.as_object()) else {
        return BTreeMap::new();
    };
    let mut out = BTreeMap::new();
    for (k, v) in src {
        let Some(kind) = serde_json::from_value::<MobKind>(Value::String(k.clone())).ok() else {
            continue;
        };
        if !catalog.entities.mobs.contains_key(&kind) {
            continue;
        }
        if let Some(count) = as_finite_f64(v) {
            if count >= 0.0 {
                out.insert(kind, count.floor() as u64);
            }
        }
    }
    out
}

fn sanitize_boss_kill_counts(
    catalog: &GameCatalog,
    raw: Option<&Value>,
) -> BTreeMap<BossKind, u64> {
    let Some(src) = raw.and_then(|v| v.as_object()) else {
        return BTreeMap::new();
    };
    let mut mapped = src.clone();
    if let Some(tunnel_bear_val) = src.get("tunnel_bear").and_then(as_finite_f64) {
        let existing_golem = mapped
            .get("tunnel_golem")
            .and_then(as_finite_f64)
            .unwrap_or(0.0);
        let merged = existing_golem + tunnel_bear_val.floor().max(0.0);
        mapped.insert("tunnel_golem".to_string(), Value::from(merged));
        mapped.remove("tunnel_bear");
    }

    let mut out = BTreeMap::new();
    for (k, v) in mapped {
        let Some(kind) = serde_json::from_value::<BossKind>(Value::String(k)).ok() else {
            continue;
        };
        if !catalog.boss_by_id.contains_key(&kind) {
            continue;
        }
        if let Some(count) = as_finite_f64(&v) {
            if count >= 0.0 {
                out.insert(kind, count.floor() as u64);
            }
        }
    }
    out
}

pub fn sanitize_robo_run_state(
    catalog: &GameCatalog,
    raw: Option<&Value>,
) -> Option<RoboRunState> {
    let src = raw.and_then(|v| v.as_object())?;
    if src.get("active").and_then(|v| v.as_bool()) != Some(true) {
        return None;
    }

    let round = src
        .get("round")
        .and_then(as_finite_f64)
        .filter(|&r| r >= 1.0)
        .map(|r| (r.floor() as u32).min(25))
        .unwrap_or(1);
    let max_round_sec = src
        .get("maxRoundSec")
        .and_then(as_finite_f64)
        .filter(|&m| m >= 20.0)
        .map(|m| js_round(m).min(180.0))
        .unwrap_or(65.0);
    let remaining_sec = src
        .get("remainingSec")
        .and_then(as_finite_f64)
        .filter(|&r| r >= 0.0)
        .map(|r| r.min(max_round_sec))
        .unwrap_or(max_round_sec);
    let target_field_id = src
        .get("targetFieldId")
        .and_then(parse_enum_str::<FieldId>)
        .filter(|fid| catalog.field_by_id.contains_key(fid))
        .unwrap_or(FieldId::Dandelion);
    let target_pollen = src
        .get("targetPollen")
        .and_then(as_finite_f64)
        .filter(|&p| p > 0.0)
        .map(js_round)
        .unwrap_or(500.0);
    let pollen_collected = src
        .get("pollenCollected")
        .and_then(as_finite_f64)
        .filter(|&p| p >= 0.0)
        .unwrap_or(0.0);
    let target_mobs = src
        .get("targetMobs")
        .and_then(as_finite_f64)
        .filter(|&m| m >= 1.0)
        .map(|m| m.floor() as u32)
        .unwrap_or(2);
    let mobs_defeated = src
        .get("mobsDefeated")
        .and_then(as_finite_f64)
        .filter(|&m| m >= 0.0)
        .map(|m| m.floor() as u32)
        .unwrap_or(0);

    let filter_upgrades = |key: &str| -> Vec<RoboUpgradeId> {
        let Some(Value::Array(arr)) = src.get(key) else {
            return Vec::new();
        };
        arr.iter()
            .filter_map(parse_enum_str::<RoboUpgradeId>)
            .filter(|id| catalog.robo_upgrade_by_id.contains_key(id))
            .collect()
    };

    let phase = match src.get("phase").and_then(|v| v.as_str()) {
        Some("upgrade_choice") => RoboRunPhase::UpgradeChoice,
        _ => RoboRunPhase::Round,
    };

    Some(RoboRunState {
        active: true,
        phase,
        round,
        remaining_sec,
        max_round_sec,
        target_field_id,
        target_pollen,
        pollen_collected,
        target_mobs,
        mobs_defeated,
        cogs_in_run: src
            .get("cogsInRun")
            .and_then(as_finite_f64)
            .filter(|&v| v >= 0.0)
            .map(|v| v.floor() as u64)
            .unwrap_or(0),
        selected_upgrades: filter_upgrades("selectedUpgrades"),
        offered_upgrades: filter_upgrades("offeredUpgrades"),
        rerolls_used: src
            .get("rerollsUsed")
            .and_then(as_finite_f64)
            .filter(|&v| v >= 0.0)
            .map(|v| v.floor() as u32)
            .unwrap_or(0),
        total_pollen_in_run: src
            .get("totalPollenInRun")
            .and_then(as_finite_f64)
            .filter(|&v| v >= 0.0)
            .unwrap_or(0.0),
        total_mobs_in_run: src
            .get("totalMobsInRun")
            .and_then(as_finite_f64)
            .filter(|&v| v >= 0.0)
            .map(|v| v.floor() as u32)
            .unwrap_or(0),
    })
}

pub fn sanitize_robo_challenge(
    catalog: &GameCatalog,
    raw: Option<&Value>,
) -> RoboChallengeSaveState {
    let base = create_initial_robo_challenge_state();
    let Some(src) = raw.and_then(|v| v.as_object()) else {
        return base;
    };
    let enh = src.get("digitalEnhancements").and_then(|v| v.as_object());
    let read_drive = |key: &str| -> u32 {
        enh.and_then(|m| m.get(key))
            .and_then(as_finite_f64)
            .filter(|&v| v >= 0.0)
            .map(|v| (v.floor() as u32).min(25))
            .unwrap_or(0)
    };

    RoboChallengeSaveState {
        best_round: src
            .get("bestRound")
            .and_then(as_finite_f64)
            .filter(|&v| v >= 0.0)
            .map(|v| (v.floor() as u32).min(25))
            .unwrap_or(0),
        total_cogs_earned: src
            .get("totalCogsEarned")
            .and_then(as_finite_f64)
            .filter(|&v| v >= 0.0)
            .map(|v| v.floor() as u64)
            .unwrap_or(0),
        runs_completed: src
            .get("runsCompleted")
            .and_then(as_finite_f64)
            .filter(|&v| v >= 0.0)
            .map(|v| v.floor() as u32)
            .unwrap_or(0),
        last_free_pass_at_ms: Some(clamp_now_ms(
            src.get("lastFreePassAtMs").and_then(as_finite_f64),
            0,
        )),
        active_run: sanitize_robo_run_state(catalog, src.get("activeRun")),
        digital_enhancements: Some(DigitalBeeEnhancements {
            red_drives: read_drive("redDrives"),
            blue_drives: read_drive("blueDrives"),
            white_drives: read_drive("whiteDrives"),
            glitched_drives: read_drive("glitchedDrives"),
        }),
    }
}

pub fn sanitize_stickers(catalog: &GameCatalog, raw: Option<&Value>) -> StickerSaveState {
    let base = create_initial_sticker_state();
    let Some(src) = raw.and_then(|v| v.as_object()) else {
        return base;
    };
    let mut owned = BTreeMap::new();
    if let Some(owned_obj) = src.get("owned").and_then(|v| v.as_object()) {
        for (k, v) in owned_obj {
            let Some(sid) = serde_json::from_value::<StickerId>(Value::String(k.clone())).ok()
            else {
                continue;
            };
            if !catalog.sticker_by_id.contains_key(&sid) {
                continue;
            }
            if let Some(count) = as_finite_f64(v) {
                if count > 0.0 {
                    owned.insert(sid, count.floor() as u64);
                }
            }
        }
    }

    let mut seen_stacked = BTreeSet::new();
    let mut stacked = Vec::new();
    if let Some(Value::Array(arr)) = src.get("stacked") {
        for item in arr {
            if let Some(sid) = parse_enum_str::<StickerId>(item) {
                if catalog.sticker_by_id.contains_key(&sid) && seen_stacked.insert(sid) {
                    stacked.push(sid);
                }
            }
        }
    }

    let total_discovered = src
        .get("totalDiscovered")
        .and_then(as_finite_f64)
        .filter(|&v| v >= 0.0)
        .map(|v| v.floor() as u64)
        .unwrap_or_else(|| (stacked.len() as u64) + owned.values().sum::<u64>());

    StickerSaveState {
        owned,
        stacked,
        total_discovered,
    }
}

fn filter_enum_vec<T: DeserializeOwned>(
    arr: Option<&Value>,
    is_valid: impl Fn(&T) -> bool,
) -> Option<Vec<T>> {
    let Value::Array(items) = arr? else {
        return None;
    };
    Some(
        items
            .iter()
            .filter_map(parse_enum_str::<T>)
            .filter(is_valid)
            .collect(),
    )
}

/// Десериализует JSON-строку сохранения с миграциями v3–v10 и санитизацией битых полей (1:1 `deserializeSaveState`).
pub fn deserialize_save_state(catalog: &GameCatalog, raw: Option<&str>) -> GameSaveState {
    let base = create_initial_save_state(catalog, 0);
    let Some(raw_str) = raw else {
        return base;
    };
    let Ok(parsed_val) = serde_json::from_str::<Value>(raw_str) else {
        return base;
    };
    let Some(parsed) = parsed_val.as_object() else {
        return base;
    };

    let mut unlocked_backpacks = filter_enum_vec::<BackpackId>(
        parsed.get("unlockedBackpacks"),
        |id| catalog.backpack_by_id.contains_key(id),
    )
    .unwrap_or_else(|| vec![BackpackId::Pouch]);
    if !unlocked_backpacks.contains(&BackpackId::Pouch) {
        unlocked_backpacks.insert(0, BackpackId::Pouch);
    }
    let backpack_id = parsed
        .get("backpackId")
        .and_then(parse_enum_str::<BackpackId>)
        .filter(|id| catalog.backpack_by_id.contains_key(id))
        .unwrap_or(BackpackId::Pouch);

    let mut unlocked_tools =
        filter_enum_vec::<ToolId>(parsed.get("unlockedTools"), |id| catalog.tool_by_id.contains_key(id))
            .unwrap_or_else(|| vec![ToolId::Scoop]);
    if !unlocked_tools.contains(&ToolId::Scoop) {
        unlocked_tools.insert(0, ToolId::Scoop);
    }
    let tool_id = parsed
        .get("toolId")
        .and_then(parse_enum_str::<ToolId>)
        .filter(|id| catalog.tool_by_id.contains_key(id))
        .unwrap_or(ToolId::Scoop);

    let unlocked_sprinklers = filter_enum_vec::<SprinklerId>(
        parsed.get("unlockedSprinklers"),
        |id| catalog.sprinkler_by_id.contains_key(id),
    )
    .unwrap_or_default();
    let sprinkler_id = parsed
        .get("sprinklerId")
        .and_then(parse_enum_str::<SprinklerId>)
        .filter(|id| catalog.sprinkler_by_id.contains_key(id))
        .or_else(|| unlocked_sprinklers.last().copied());

    let unlocked_masks =
        filter_enum_vec::<MaskId>(parsed.get("unlockedMasks"), |id| catalog.mask_by_id.contains_key(id))
            .unwrap_or_default();
    let mask_id = parsed
        .get("maskId")
        .and_then(parse_enum_str::<MaskId>)
        .filter(|id| catalog.mask_by_id.contains_key(id))
        .or_else(|| unlocked_masks.last().copied());

    let unlocked_boots = filter_enum_vec::<BootsId>(parsed.get("unlockedBoots"), |id| {
        catalog.boots_by_id.contains_key(id)
    })
    .unwrap_or_default();
    let boots_id = parsed
        .get("bootsId")
        .and_then(parse_enum_str::<BootsId>)
        .filter(|id| catalog.boots_by_id.contains_key(id))
        .or_else(|| unlocked_boots.last().copied());

    let unlocked_belts =
        filter_enum_vec::<BeltId>(parsed.get("unlockedBelts"), |id| catalog.belt_by_id.contains_key(id))
            .unwrap_or_default();
    let belt_id = parsed
        .get("beltId")
        .and_then(parse_enum_str::<BeltId>)
        .filter(|id| catalog.belt_by_id.contains_key(id))
        .or_else(|| unlocked_belts.last().copied());

    let unlocked_guards = filter_enum_vec::<GuardId>(parsed.get("unlockedGuards"), |id| {
        catalog.guard_by_id.contains_key(id)
    })
    .unwrap_or_default();
    let legacy_guard_id = parsed
        .get("guardId")
        .and_then(parse_enum_str::<GuardId>)
        .filter(|id| catalog.guard_by_id.contains_key(id))
        .or_else(|| unlocked_guards.last().copied());
    let mut left_guard_id = parsed
        .get("leftGuardId")
        .and_then(parse_enum_str::<GuardId>)
        .filter(|id| {
            catalog
                .guard_by_id
                .get(id)
                .is_some_and(|d| d.slot == GuardSlotSide::Left)
        });
    let mut right_guard_id = parsed
        .get("rightGuardId")
        .and_then(parse_enum_str::<GuardId>)
        .filter(|id| {
            catalog
                .guard_by_id
                .get(id)
                .is_some_and(|d| d.slot == GuardSlotSide::Right)
        });
    if left_guard_id.is_none() && right_guard_id.is_none() {
        if let Some(legacy_id) = legacy_guard_id {
            match catalog.guard_by_id.get(&legacy_id).map(|g| g.slot) {
                Some(GuardSlotSide::Left) => left_guard_id = Some(legacy_id),
                Some(GuardSlotSide::Right) => right_guard_id = Some(legacy_id),
                None => {}
            }
        }
    }
    let guard_id = right_guard_id.or(left_guard_id);

    let max_hive_slots = catalog.constants.max_hive_slots;
    let initial_hive_slots = catalog.constants.initial_hive_slots;
    let max_bee_level = catalog.constants.max_bee_level;

    let raw_bees: Vec<OwnedBee> = match parsed.get("bees").and_then(|v| v.as_array()) {
        Some(arr) if !arr.is_empty() => arr
            .iter()
            .take(max_hive_slots as usize)
            .enumerate()
            .map(|(idx, item)| {
                let obj = item.as_object();
                let species_id = obj
                    .and_then(|o| o.get("speciesId"))
                    .and_then(parse_enum_str::<BeeSpeciesId>)
                    .filter(|sp| catalog.bee_species.contains_key(sp))
                    .unwrap_or(BeeSpeciesId::Basic);
                let legacy_tier = obj
                    .and_then(|o| o.get("tier"))
                    .and_then(as_finite_f64)
                    .filter(|&t| t > 1.0)
                    .map(|t| t - 1.0)
                    .unwrap_or(0.0);
                let raw_level = obj
                    .and_then(|o| o.get("level"))
                    .and_then(as_finite_f64)
                    .filter(|&l| l >= 1.0)
                    .unwrap_or(1.0);
                let clamped_lvl =
                    (max_bee_level as f64).min(raw_level + legacy_tier * 2.0).floor() as u32;

                let clean_slot = obj
                    .and_then(|o| o.get("hiveSlot"))
                    .and_then(as_finite_f64)
                    .filter(|&s| s >= 0.0)
                    .map(|s| s.floor() as u32);

                let uid = obj
                    .and_then(|o| o.get("uid"))
                    .and_then(|v| v.as_str())
                    .filter(|s| !s.is_empty())
                    .map(|s| s.to_string())
                    .unwrap_or_else(|| format!("bee-m-{idx}"));

                let xp = obj
                    .and_then(|o| o.get("xp"))
                    .and_then(as_finite_f64)
                    .filter(|&x| x >= 0.0)
                    .unwrap_or(0.0);

                let gifted = if obj.and_then(|o| o.get("gifted")).and_then(|v| v.as_bool())
                    == Some(true)
                {
                    Some(true)
                } else {
                    None
                };

                OwnedBee {
                    uid,
                    species_id,
                    level: clamped_lvl,
                    xp: Some(xp),
                    hive_slot: clean_slot,
                    gifted,
                }
            })
            .collect(),
        _ => base.bees.clone(),
    };

    let raw_slots = parsed
        .get("hiveSlots")
        .and_then(as_finite_f64)
        .filter(|&s| s >= initial_hive_slots as f64)
        .map(|s| s.floor() as u32)
        .unwrap_or(initial_hive_slots);
    let hive_slots = max_hive_slots.min(
        initial_hive_slots
            .max(raw_bees.len() as u32)
            .max(raw_slots),
    );

    let mut used_hive_slots = BTreeSet::new();
    let bees_with_valid_slots: Vec<Option<OwnedBee>> = raw_bees
        .iter()
        .map(|b| {
            if let Some(slot) = b.hive_slot {
                if slot < hive_slots && used_hive_slots.insert(slot) {
                    return Some(b.clone());
                }
            }
            None
        })
        .collect();

    let mut next_free_hive_slot = 0u32;
    let bees: Vec<OwnedBee> = raw_bees
        .into_iter()
        .zip(bees_with_valid_slots)
        .map(|(mut b, assigned)| {
            if let Some(a) = assigned {
                return a;
            }
            while next_free_hive_slot < hive_slots && used_hive_slots.contains(&next_free_hive_slot)
            {
                next_free_hive_slot += 1;
            }
            let slot = hive_slots.saturating_sub(1).min(next_free_hive_slot);
            used_hive_slots.insert(slot);
            b.hive_slot = Some(slot);
            b
        })
        .collect();

    let field_id = parsed
        .get("fieldId")
        .and_then(parse_enum_str::<FieldId>)
        .filter(|id| catalog.field_by_id.contains_key(id))
        .unwrap_or(FieldId::Dandelion);

    let mut discovered_fields = parsed
        .get("discoveredFields")
        .and_then(|v| v.as_array())
        .filter(|arr| !arr.is_empty())
        .map(|arr| {
            arr.iter()
                .filter_map(parse_enum_str::<FieldId>)
                .filter(|id| catalog.field_by_id.contains_key(id))
                .collect::<Vec<_>>()
        })
        .unwrap_or_else(|| vec![FieldId::Dandelion]);
    if !discovered_fields.contains(&FieldId::Dandelion) {
        discovered_fields.insert(0, FieldId::Dandelion);
    }

    let seen_fields = parsed
        .get("seenFields")
        .and_then(|v| v.as_array())
        .filter(|arr| !arr.is_empty())
        .map(|arr| {
            arr.iter()
                .filter_map(parse_enum_str::<FieldId>)
                .filter(|id| catalog.field_by_id.contains_key(id))
                .collect::<Vec<_>>()
        })
        .unwrap_or_else(|| base.seen_fields.clone());

    let amulets = sanitize_amulets(catalog, parsed.get("amulets"));
    let purchased_event_bees =
        sanitize_purchased_event_bees(catalog, parsed.get("purchasedEventBees"), &bees);
    let tabby_love_stacks = parsed
        .get("tabbyLoveStacks")
        .and_then(as_finite_f64)
        .filter(|&v| v >= 0.0)
        .map(|v| (v.floor() as u32).min(catalog.bees.max_tabby_love_stacks))
        .unwrap_or(0);
    let cogs = parsed
        .get("cogs")
        .and_then(as_finite_f64)
        .filter(|&v| v >= 0.0)
        .map(|v| v.floor() as u64)
        .unwrap_or(0);
    let robo_challenge = sanitize_robo_challenge(catalog, parsed.get("roboChallenge"));
    let stickers = sanitize_stickers(catalog, parsed.get("stickers"));

    let mut cap_probe = base.clone();
    cap_probe.backpack_id = backpack_id;
    cap_probe.mask_id = mask_id;
    cap_probe.boots_id = boots_id;
    cap_probe.belt_id = belt_id;
    cap_probe.guard_id = guard_id;
    cap_probe.left_guard_id = left_guard_id;
    cap_probe.right_guard_id = right_guard_id;
    cap_probe.bees = bees.clone();
    cap_probe.amulets = Some(amulets.clone());
    cap_probe.robo_challenge = Some(robo_challenge.clone());
    cap_probe.stickers = Some(stickers.clone());
    let capacity = get_backpack_capacity(catalog, &cap_probe, None, 0.0);

    let raw_pollen = parsed
        .get("pollen")
        .and_then(as_finite_f64)
        .filter(|&p| p >= 0.0)
        .unwrap_or(0.0);
    let clamped_pollen = raw_pollen.min(capacity);

    let stats_obj = parsed.get("stats").and_then(|v| v.as_object());
    let legacy_total_pollen = stats_obj
        .and_then(|s| s.get("totalPollen"))
        .and_then(as_finite_f64)
        .filter(|&v| v >= 0.0)
        .unwrap_or(0.0);
    let pollen_by_color = match stats_obj
        .and_then(|s| s.get("pollenByColor"))
        .and_then(|v| v.as_object())
    {
        Some(raw_bc) => {
            match (
                raw_bc.get("white").and_then(as_finite_f64),
                raw_bc.get("blue").and_then(as_finite_f64),
                raw_bc.get("red").and_then(as_finite_f64),
            ) {
                (Some(w), Some(b), Some(r)) => PollenByColor {
                    white: w.max(0.0),
                    blue: b.max(0.0),
                    red: r.max(0.0),
                },
                _ => PollenByColor {
                    white: legacy_total_pollen,
                    blue: 0.0,
                    red: 0.0,
                },
            }
        }
        None => PollenByColor {
            white: legacy_total_pollen,
            blue: 0.0,
            red: 0.0,
        },
    };

    let mut merged_raw_inv = Map::new();
    for (k, &v) in &base.inventory {
        merged_raw_inv.insert(k.clone(), Value::from(v));
    }
    if let Some(parsed_inv) = parsed.get("inventory").and_then(|v| v.as_object()) {
        for (k, v) in parsed_inv {
            merged_raw_inv.insert(k.clone(), v.clone());
        }
    }
    let merged_inventory = build_inventory_from_raw(
        catalog,
        &RawInventoryInput {
            inventory: Some(&merged_raw_inv),
            items: parsed.get("items").and_then(|v| v.as_object()),
            treats: parsed
                .get("treats")
                .and_then(as_finite_f64)
                .filter(|&v| v >= 0.0),
            star_treats: parsed
                .get("starTreats")
                .and_then(as_finite_f64)
                .filter(|&v| v >= 0.0),
            egg_inventory: parsed.get("eggInventory").and_then(|v| v.as_object()),
        },
    );
    let synced_inv = sync_legacy_containers_from_inventory(catalog, &merged_inventory);

    let field_booster_field_id = parsed
        .get("fieldBoosterFieldId")
        .and_then(parse_enum_str::<FieldId>)
        .filter(|id| catalog.field_by_id.contains_key(id));
    let field_booster_extra_field_id = parsed
        .get("fieldBoosterExtraFieldId")
        .and_then(parse_enum_str::<FieldId>)
        .filter(|id| catalog.field_by_id.contains_key(id));
    let field_booster_mult = parsed
        .get("fieldBoosterMult")
        .and_then(as_finite_f64)
        .filter(|&m| m >= 1.0)
        .map(|m| m.min(5.0))
        .unwrap_or(2.0);

    let stat_f64 = |key: &str| -> Option<f64> { stats_obj.and_then(|s| s.get(key)).and_then(as_finite_f64) };
    let stat_u64 = |key: &str| -> Option<u64> {
        stats_obj
            .and_then(|s| s.get(key))
            .and_then(as_finite_f64)
            .map(|v| v.max(0.0).floor() as u64)
    };
    let total_honey = stat_f64("totalHoney").unwrap_or(0.0);
    let bear_boss_defeats = stat_u64("bearBossDefeats").unwrap_or(0);

    GameSaveState {
        save_version: SAVE_VERSION,
        last_saved_at_ms: Some(clamp_now_ms(
            parsed.get("lastSavedAtMs").and_then(as_finite_f64),
            0,
        )),
        honey: parsed
            .get("honey")
            .and_then(as_finite_f64)
            .filter(|&h| h >= 0.0)
            .unwrap_or(0.0),
        pollen: clamped_pollen,
        tickets: parsed
            .get("tickets")
            .and_then(as_finite_f64)
            .filter(|&t| t >= 0.0)
            .map(|t| t.floor())
            .unwrap_or(base.tickets),
        backpack_id,
        unlocked_backpacks,
        tool_id,
        unlocked_tools,
        sprinkler_id,
        unlocked_sprinklers,
        mask_id,
        unlocked_masks,
        boots_id,
        unlocked_boots,
        belt_id,
        unlocked_belts,
        guard_id,
        left_guard_id,
        right_guard_id,
        unlocked_guards: Some(unlocked_guards),
        hive_slots,
        treats: synced_inv.treats,
        star_treats: synced_inv.star_treats,
        egg_inventory: synced_inv.egg_inventory,
        items: synced_inv.items,
        inventory: synced_inv.inventory,
        bees,
        purchased_event_bees: Some(purchased_event_bees),
        tabby_love_stacks: Some(tabby_love_stacks),
        amulets: Some(amulets),
        field_id,
        discovered_fields,
        seen_fields,
        field_booster_field_id,
        field_booster_extra_field_id,
        field_booster_mult: Some(field_booster_mult),
        hotbar_slots: Some(sanitize_hotbar_slots(catalog, parsed.get("hotbarSlots"))),
        blender_queue: sanitize_blender_queue(catalog, parsed.get("blenderQueue")),
        events: Some(sanitize_events(parsed.get("events"))),
        achievements: Some(sanitize_achievements(parsed.get("achievements"))),
        cogs: Some(cogs),
        robo_challenge: Some(robo_challenge),
        stickers: Some(stickers),
        stats: GameStats {
            total_pollen: legacy_total_pollen,
            pollen_by_color,
            total_honey,
            run_honey: stat_f64("runHoney").unwrap_or(total_honey),
            converted_honey: Some(stat_f64("convertedHoney").unwrap_or(total_honey)),
            abilities_triggered: stat_u64("abilitiesTriggered").unwrap_or(0),
            upgrades_bought: stat_u64("upgradesBought").unwrap_or(0),
            tool_swings: stat_u64("toolSwings")
                .or_else(|| stat_u64("netSwings"))
                .unwrap_or(0),
            distance_walked: stat_f64("distanceWalked").unwrap_or(0.0),
            bear_boss_defeats,
            mobs_defeated: Some(stat_u64("mobsDefeated").unwrap_or(0)),
            bosses_defeated: Some(stat_u64("bossesDefeated").unwrap_or(bear_boss_defeats)),
            mobs_by_kind: Some(sanitize_mob_kill_counts(
                catalog,
                stats_obj.and_then(|s| s.get("mobsByKind")),
            )),
            bosses_by_kind: Some(sanitize_boss_kill_counts(
                catalog,
                stats_obj.and_then(|s| s.get("bossesByKind")),
            )),
            eggs_hatched: Some(stat_u64("eggsHatched").unwrap_or(0)),
            treats_fed: Some(stat_u64("treatsFed").unwrap_or(0)),
        },
        muted: parsed.get("muted").and_then(|v| v.as_bool()).unwrap_or(false),
        screen_shake: Some(
            parsed
                .get("screenShake")
                .and_then(|v| v.as_bool())
                .unwrap_or(true),
        ),
        click_to_move: Some(
            parsed
                .get("clickToMove")
                .and_then(|v| v.as_bool())
                .unwrap_or(false),
        ),
        language: Some(
            parsed
                .get("language")
                .and_then(parse_enum_str::<AppLanguage>)
                .unwrap_or(AppLanguage::Ru),
        ),
    }
}

/// Импортирует текстовое JSON-сохранение с валидацией структуры на заданном языке.
pub fn import_save_state_from_text_localized(
    catalog: &GameCatalog,
    raw: &str,
    lang: AppLanguage,
) -> ImportSaveResult {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return ImportSaveResult {
            ok: false,
            state: None,
            error: Some(
                pick(
                    lang,
                    "Вставьте строку сохранения в формате JSON.",
                    "Paste a JSON save string.",
                )
                .to_string(),
            ),
        };
    }
    let Ok(parsed) = serde_json::from_str::<Value>(trimmed) else {
        return ImportSaveResult {
            ok: false,
            state: None,
            error: Some(
                pick(
                    lang,
                    "Ошибка чтения JSON. Проверьте целостность строки.",
                    "Failed to parse JSON. Check the save string integrity.",
                )
                .to_string(),
            ),
        };
    };
    let Some(obj) = parsed.as_object() else {
        return ImportSaveResult {
            ok: false,
            state: None,
            error: Some(
                pick(
                    lang,
                    "Некорректный формат: ожидается JSON-объект сохранения.",
                    "Invalid format: expected a JSON save object.",
                )
                .to_string(),
            ),
        };
    };
    let looks_like_save = obj.contains_key("saveVersion")
        || obj.contains_key("honey")
        || obj.contains_key("bees")
        || obj.contains_key("backpackId")
        || obj.contains_key("stats");
    if !looks_like_save {
        return ImportSaveResult {
            ok: false,
            state: None,
            error: Some(
                pick(
                    lang,
                    "В JSON не найдены данные пасеки «Рой и Мёд».",
                    "JSON does not contain Swarm & Honey save data.",
                )
                .to_string(),
            ),
        };
    }
    ImportSaveResult {
        ok: true,
        state: Some(deserialize_save_state(catalog, Some(trimmed))),
        error: None,
    }
}

/// Импортирует текстовое JSON-сохранение с валидацией структуры (1:1 `importSaveStateFromText`).
pub fn import_save_state_from_text(catalog: &GameCatalog, raw: &str) -> ImportSaveResult {
    import_save_state_from_text_localized(catalog, raw, AppLanguage::Ru)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::global_catalog;
    use crate::systems::economy::{buy_or_equip_belt, buy_or_equip_boots, buy_or_equip_guard, buy_or_equip_mask};
    use crate::types::{ConsumableItemId, EggId};

    #[test]
    fn save_v4_roundtrips_cleanly_and_migrates_legacy_v3() {
        // Из `src/game/logic.test.ts` L744-820
        let cat = global_catalog().expect("load embedded catalog");
        let mut s = create_initial_save_state(cat, 0);
        s.honey = 900.0;
        s.pollen = 120.0;
        s.tickets = 14.0;
        s.hive_slots = 14;
        s.treats = 42;
        s.tool_id = ToolId::Rake;
        s.unlocked_tools = vec![ToolId::Scoop, ToolId::Rake];
        s.sprinkler_id = Some(SprinklerId::SilverSprinkler);
        s.unlocked_sprinklers = vec![SprinklerId::BasicSprinkler, SprinklerId::SilverSprinkler];
        s.egg_inventory = BTreeMap::from([(EggId::SilverEgg, 2)]);
        s.items.insert(ConsumableItemId::Strawberry, 5);
        s.items.insert(ConsumableItemId::Stinger, 3);
        s.field_booster_field_id = Some(FieldId::Clover);

        let raw = serialize_save_state(cat, &s, 1_700_000_000_000).expect("serialize");
        let restored = deserialize_save_state(cat, Some(&raw));
        assert_eq!(restored.save_version, SAVE_VERSION);
        assert_eq!(restored.last_saved_at_ms, Some(1_700_000_000_000));
        assert_eq!(restored.honey, 900.0);
        assert_eq!(restored.pollen, 120.0);
        assert_eq!(restored.tickets, 14.0);
        assert_eq!(restored.hive_slots, 14);
        assert_eq!(restored.treats, 42);
        assert_eq!(restored.tool_id, ToolId::Rake);
        assert_eq!(restored.sprinkler_id, Some(SprinklerId::SilverSprinkler));
        assert_eq!(restored.egg_inventory.get(&EggId::SilverEgg).copied(), Some(2));
        assert_eq!(
            restored.items.get(&ConsumableItemId::Strawberry).copied(),
            Some(5)
        );
        assert_eq!(restored.items.get(&ConsumableItemId::Stinger).copied(), Some(3));
        assert_eq!(restored.inventory.get("silver_egg").copied(), Some(2));
        assert_eq!(restored.inventory.get("treat").copied(), Some(42));
        assert_eq!(restored.field_booster_field_id, Some(FieldId::Clover));
        assert_eq!(restored.stats.pollen_by_color, PollenByColor::default());

        let legacy_v3 = r#"{
            "saveVersion": 3,
            "honey": 1200,
            "pollen": 5000,
            "netId": "none",
            "biomeId": "sunflower_grove",
            "bees": [{ "uid": "legacy-1", "speciesId": "royal", "level": 4, "tier": 2 }],
            "stats": { "totalPollen": 8000, "totalHoney": 6000, "netSwings": 42 },
            "muted": true
        }"#;
        let migrated = deserialize_save_state(cat, Some(legacy_v3));
        assert_eq!(migrated.save_version, SAVE_VERSION);
        assert_eq!(migrated.honey, 1200.0);
        assert_eq!(migrated.pollen, 200.0);
        assert_eq!(migrated.tickets, 5.0);
        assert_eq!(migrated.hive_slots, cat.constants.initial_hive_slots);
        assert_eq!(migrated.backpack_id, BackpackId::Pouch);
        assert_eq!(migrated.tool_id, ToolId::Scoop);
        assert_eq!(migrated.mask_id, None);
        assert_eq!(migrated.boots_id, None);
        assert_eq!(migrated.belt_id, None);
        assert!(migrated.unlocked_masks.is_empty());
        assert!(migrated.unlocked_boots.is_empty());
        assert!(migrated.unlocked_belts.is_empty());
        assert_eq!(migrated.field_id, FieldId::Dandelion);
        assert_eq!(migrated.bees[0].level, 6);
        assert_eq!(migrated.stats.tool_swings, 42);
        assert_eq!(migrated.stats.pollen_by_color.white, 8000.0);
        assert!(migrated.muted);
        assert_eq!(
            migrated.achievements,
            Some(AchievementSaveState::default())
        );
    }

    #[test]
    fn phase_5_gear_persists_in_roundtrip_save() {
        // Из `src/game/logic.test.ts` L891-900, L1897-1901
        let cat = global_catalog().expect("load embedded catalog");
        let mut s = create_initial_save_state(cat, 0);
        s.honey = 500_000_000.0;
        s = buy_or_equip_mask(cat, &s, MaskId::GummyMask).state;
        s = buy_or_equip_boots(cat, &s, BootsId::CoconutClogs).state;
        s = buy_or_equip_belt(cat, &s, BeltId::PetalBelt).state;
        s = buy_or_equip_mask(cat, &s, MaskId::FireMask).state;
        s = buy_or_equip_mask(cat, &s, MaskId::GummyMask).state;
        s = buy_or_equip_guard(cat, &s, GuardId::CrimsonGuard).state;
        s = buy_or_equip_guard(cat, &s, GuardId::CobaltGuard).state;

        let raw = serialize_save_state(cat, &s, 20_000).expect("serialize");
        let restored = deserialize_save_state(cat, Some(&raw));
        assert_eq!(restored.save_version, SAVE_VERSION);
        assert_eq!(restored.mask_id, Some(MaskId::GummyMask));
        assert_eq!(restored.boots_id, Some(BootsId::CoconutClogs));
        assert_eq!(restored.belt_id, Some(BeltId::PetalBelt));
        assert_eq!(restored.left_guard_id, Some(GuardId::CobaltGuard));
        assert_eq!(restored.right_guard_id, Some(GuardId::CrimsonGuard));
        assert_eq!(restored.guard_id, Some(GuardId::CrimsonGuard));
        assert!(restored.unlocked_masks.contains(&MaskId::FireMask));
        assert!(restored.unlocked_masks.contains(&MaskId::GummyMask));
        assert!(restored.unlocked_boots.contains(&BootsId::CoconutClogs));
        assert!(restored.unlocked_belts.contains(&BeltId::PetalBelt));
        assert!(
            restored
                .unlocked_guards
                .as_ref()
                .is_some_and(|g| g.contains(&GuardId::CrimsonGuard) && g.contains(&GuardId::CobaltGuard))
        );
    }

    #[test]
    fn phase_0_v4_to_v5_migration_and_malformed_save_sanitization() {
        // Из `src/game/logic.test.ts` L1017-1083
        let cat = global_catalog().expect("load embedded catalog");
        let legacy_v4 = r#"{
            "saveVersion": 4,
            "honey": 42500,
            "pollen": 190,
            "tickets": 28,
            "backpackId": "jar",
            "unlockedBackpacks": ["pouch", "jar"],
            "toolId": "rake",
            "unlockedTools": ["scoop", "rake"],
            "maskId": "honey_mask",
            "unlockedMasks": ["honey_mask"],
            "treats": 17,
            "starTreats": 1,
            "eggInventory": { "gold_egg": 2 },
            "items": { "strawberry": 4, "blueberry": 1, "pineapple": 0, "sunflower_seed": 2, "stinger": 3 },
            "bees": [
                { "uid": "b-1", "speciesId": "basic", "level": 3, "xp": 12, "gifted": true },
                { "uid": "b-2", "speciesId": "honey", "level": 2, "xp": 5 }
            ],
            "hiveSlots": 7,
            "fieldId": "clover"
        }"#;
        let migrated_v4 = deserialize_save_state(cat, Some(legacy_v4));
        assert_eq!(migrated_v4.save_version, SAVE_VERSION);
        assert_eq!(migrated_v4.honey, 42_500.0);
        assert_eq!(migrated_v4.pollen, 190.0);
        assert_eq!(migrated_v4.tickets, 28.0);
        assert_eq!(migrated_v4.backpack_id, BackpackId::Jar);
        assert_eq!(migrated_v4.mask_id, Some(MaskId::HoneyMask));
        assert_eq!(migrated_v4.treats, 17);
        assert_eq!(migrated_v4.star_treats, 1);
        assert_eq!(
            migrated_v4.egg_inventory.get(&EggId::GoldEgg).copied(),
            Some(2)
        );
        assert_eq!(migrated_v4.inventory.get("gold_egg").copied(), Some(2));
        assert_eq!(migrated_v4.inventory.get("star_treat").copied(), Some(1));
        assert_eq!(
            migrated_v4.items.get(&ConsumableItemId::Stinger).copied(),
            Some(3)
        );
        assert_eq!(migrated_v4.bees[0].gifted, Some(true));
        assert_eq!(migrated_v4.events, Some(WorldEventsSaveState::default()));
        assert_eq!(
            migrated_v4.achievements,
            Some(AchievementSaveState::default())
        );

        let corrupt = deserialize_save_state(cat, Some("{not valid json"));
        assert_eq!(corrupt.save_version, SAVE_VERSION);
        assert_eq!(corrupt.backpack_id, BackpackId::Pouch);

        let dirty_v5 = deserialize_save_state(
            cat,
            Some(
                r#"{
                    "saveVersion": 5,
                    "planters": [null, { "slot": 0, "planterId": "paper", "fieldId": "clover", "durationSec": 60, "progressSec": 10 }, { "slot": 1, "planterId": "bad", "fieldId": "unknown_field" }],
                    "nectars": { "comforting": 120, "invalid_nectar": 50, "satisfying": -10 },
                    "beequips": [{ "uid": "bq-1", "beequipId": "thimble", "equippedBeeUid": "b-1", "level": 2 }, { "bad": true }],
                    "achievements": { "unlockedIds": ["first_honey", 123], "claimedIds": ["first_honey"] }
                }"#,
            ),
        );
        assert_eq!(
            dirty_v5.achievements,
            Some(AchievementSaveState {
                unlocked_ids: vec!["first_honey".to_string()],
                claimed_ids: vec!["first_honey".to_string()],
            })
        );
    }

    #[test]
    fn phase_1_kill_count_sanitization_drops_invalid_keys() {
        // Из `src/game/logic.test.ts` L1144-1156
        let cat = global_catalog().expect("load embedded catalog");
        let sanitized = deserialize_save_state(
            cat,
            Some(
                r#"{
                    "saveVersion": 5,
                    "stats": {
                        "mobsByKind": { "ant": 4, "bogus_mob": 9, "ladybug": -2 },
                        "bossesByKind": { "coconut_crab": 2, "fake_boss": 5, "vicious_bee": -1 }
                    }
                }"#,
            ),
        );
        assert_eq!(
            sanitized.stats.mobs_by_kind,
            Some(BTreeMap::from([(MobKind::Ant, 4)]))
        );
        assert_eq!(
            sanitized.stats.bosses_by_kind,
            Some(BTreeMap::from([(BossKind::CoconutCrab, 2)]))
        );
    }

    #[test]
    fn phase_3_v5_save_event_persistence() {
        // Из `src/game/logic.test.ts` L1524-1549
        let cat = global_catalog().expect("load embedded catalog");
        let mut s = create_initial_save_state(cat, 10_000);
        let mut ev = s.events.clone().unwrap_or_default();
        ev.last_honeystorm_at_ms = Some(50_000);
        ev.best_stick_bug_damage = Some(3500.0);
        s.events = Some(ev);

        let raw = serialize_save_state(cat, &s, 140_000).expect("serialize");
        let restored = deserialize_save_state(cat, Some(&raw));
        assert_eq!(
            restored.events.as_ref().and_then(|e| e.last_honeystorm_at_ms),
            Some(50_000)
        );
        assert_eq!(
            restored.events.as_ref().and_then(|e| e.best_stick_bug_damage),
            Some(3500.0)
        );

        let sanitized = deserialize_save_state(
            cat,
            Some(
                r#"{
                    "saveVersion": 5,
                    "bees": [
                        { "uid": "x1", "speciesId": "basic", "level": 1, "mutation": { "kind": "invalid_kind", "valuePct": 50 } },
                        { "uid": "x2", "speciesId": "cool", "level": 2, "mutation": { "kind": "gather", "valuePct": 999 } }
                    ],
                    "events": {
                        "lastHoneystormAtMs": -5,
                        "bestStickBugDamage": 4210.7
                    }
                }"#,
            ),
        );
        assert_eq!(sanitized.bees.len(), 2);
        assert_eq!(
            sanitized.events.as_ref().and_then(|e| e.last_honeystorm_at_ms),
            None
        );
        assert_eq!(
            sanitized.events.as_ref().and_then(|e| e.best_stick_bug_damage),
            Some(4210.0)
        );
    }

    #[test]
    fn phase_4_save_v5_achievements_sanitization() {
        let cat = global_catalog().expect("load embedded catalog");
        let mut s = create_initial_save_state(cat, 10_000);
        s.honey = 5_000.0;
        s.achievements = Some(AchievementSaveState {
            unlocked_ids: vec!["pollen:1".to_string(), "pollen:2".to_string()],
            claimed_ids: vec!["pollen:1".to_string(), "pollen:2".to_string()],
        });
        let raw = serialize_save_state(cat, &s, 25_000).expect("serialize");
        let restored = deserialize_save_state(cat, Some(&raw));
        assert_eq!(
            restored.achievements.as_ref().map(|a| a.claimed_ids.clone()),
            Some(vec!["pollen:1".to_string(), "pollen:2".to_string()])
        );

        let sanitized = deserialize_save_state(
            cat,
            Some(
                r#"{
                    "saveVersion": 5,
                    "beequips": [
                        { "uid": "bad", "beequipId": "nonexistent", "equippedBeeUid": null, "level": 2 }
                    ],
                    "achievements": {
                        "unlockedIds": ["pollen:1", "pollen:1", 42],
                        "claimedIds": ["pollen:1", null]
                    }
                }"#,
            ),
        );
        assert_eq!(
            sanitized.achievements.as_ref().map(|a| a.unlocked_ids.clone()),
            Some(vec!["pollen:1".to_string()])
        );
        assert_eq!(
            sanitized.achievements.as_ref().map(|a| a.claimed_ids.clone()),
            Some(vec!["pollen:1".to_string()])
        );
    }

    #[test]
    fn phase_6_v6_to_v7_save_migration_and_sanitization() {
        // Из `src/game/logic.test.ts` L1982-2015
        let cat = global_catalog().expect("load embedded catalog");
        let migrated = deserialize_save_state(
            cat,
            Some(
                r#"{
                    "saveVersion": 6,
                    "honey": 5000,
                    "cogs": -12,
                    "roboChallenge": {
                        "bestRound": 8,
                        "totalCogsEarned": 99,
                        "runsCompleted": 2,
                        "digitalEnhancements": {
                            "redDrives": 40,
                            "blueDrives": -5,
                            "whiteDrives": 3,
                            "glitchedDrives": 99
                        }
                    },
                    "stickers": {
                        "owned": { "simple_sun": 2, "fake_sticker": 10 },
                        "stacked": ["simple_sun", "fake_sticker"],
                        "totalDiscovered": 4
                    }
                }"#,
            ),
        );
        assert_eq!(migrated.save_version, SAVE_VERSION);
        assert_eq!(migrated.cogs, Some(0));
        let rc = migrated.robo_challenge.as_ref().expect("roboChallenge");
        assert_eq!(rc.best_round, 8);
        let enh = rc.digital_enhancements.expect("digitalEnhancements");
        assert_eq!(enh.red_drives, 25);
        assert_eq!(enh.blue_drives, 0);
        assert_eq!(enh.white_drives, 3);
        assert_eq!(enh.glitched_drives, 25);

        let st = migrated.stickers.as_ref().expect("stickers");
        assert_eq!(st.owned, BTreeMap::from([(StickerId::SimpleSun, 2)]));
        assert_eq!(st.stacked, vec![StickerId::SimpleSun]);
    }

    #[test]
    fn phase_7_v8_to_v9_event_sanitization() {
        // Из `src/game/logic.test.ts` L2379-2400
        let cat = global_catalog().expect("load embedded catalog");
        let migrated_v8 = deserialize_save_state(
            cat,
            Some(
                r#"{
                    "saveVersion": 8,
                    "honey": 9000,
                    "events": {
                        "lastMeteorShowerAtMs": 123000,
                        "lastGumdropRainAtMs": 234000,
                        "lastMemoryMatchAtMs": { "normal": 400000, "bad_tier": 999 },
                        "lastFreeAntPassAtMs": 450000,
                        "lastAntChallengeAtMs": 500000,
                        "bestAntScore": 360.8
                    }
                }"#,
            ),
        );
        assert_eq!(migrated_v8.save_version, SAVE_VERSION);
        let ev = migrated_v8.events.as_ref().expect("events");
        assert_eq!(ev.last_meteor_shower_at_ms, Some(123_000));
        assert_eq!(ev.last_gumdrop_rain_at_ms, Some(234_000));
        assert_eq!(
            ev.last_memory_match_at_ms,
            Some(BTreeMap::from([(MemoryMatchTierId::Normal, 400_000)]))
        );
        assert_eq!(ev.best_ant_score, Some(360.0));
    }

    #[test]
    fn phase_8_save_json_import_validation_and_roundtrip() {
        // Из `src/game/logic.test.ts` L2534-2543
        let cat = global_catalog().expect("load embedded catalog");
        let mut s = create_initial_save_state(cat, 100_000);
        s.honey = 500_000.0;
        assert!(!import_save_state_from_text(cat, "").ok);
        assert!(!import_save_state_from_text(cat, "not json").ok);
        assert!(!import_save_state_from_text(cat, r#"{"foo": 1}"#).ok);

        let exported = serialize_save_state(cat, &s, 100_000).expect("serialize");
        let imported = import_save_state_from_text(cat, &exported);
        assert!(imported.ok);
        assert_eq!(
            imported.state.as_ref().map(|st| st.bees.len()),
            Some(s.bees.len())
        );
        assert_eq!(imported.state.as_ref().map(|st| st.honey), Some(s.honey));
    }

    #[test]
    fn legacy_tunnel_bear_migrates_to_tunnel_golem() {
        // Из `src/game/logic.test.ts` L2725-2735
        let cat = global_catalog().expect("load embedded catalog");
        let migrated = deserialize_save_state(
            cat,
            Some(
                r#"{
                    "saveVersion": 9,
                    "stats": { "bossesByKind": { "tunnel_bear": 3, "king_beetle": 2 } }
                }"#,
            ),
        );
        assert_eq!(migrated.save_version, SAVE_VERSION);
        assert_eq!(
            migrated
                .stats
                .bosses_by_kind
                .as_ref()
                .and_then(|m| m.get(&BossKind::TunnelGolem))
                .copied(),
            Some(3)
        );
        assert_eq!(
            migrated
                .stats
                .bosses_by_kind
                .as_ref()
                .and_then(|m| m.get(&BossKind::KingBeetle))
                .copied(),
            Some(2)
        );
    }

    #[test]
    fn click_to_move_defaults_to_false_and_roundtrips() {
        // Из `src/game/logic.test.ts` L2756-2768
        let cat = global_catalog().expect("load embedded catalog");
        let initial = create_initial_save_state(cat, 0);
        assert_eq!(initial.click_to_move, Some(false));

        let legacy = deserialize_save_state(cat, Some(r#"{"saveVersion": 9, "honey": 42}"#));
        assert_eq!(legacy.save_version, SAVE_VERSION);
        assert_eq!(legacy.click_to_move, Some(false));

        let mut enabled_in = initial.clone();
        enabled_in.click_to_move = Some(true);
        let raw = serialize_save_state(cat, &enabled_in, 0).expect("serialize");
        let enabled = deserialize_save_state(cat, Some(&raw));
        assert_eq!(enabled.click_to_move, Some(true));
    }

    #[test]
    fn language_defaults_to_ru_and_roundtrips() {
        let cat = global_catalog().expect("load embedded catalog");
        let initial = create_initial_save_state(cat, 0);
        assert_eq!(initial.language, Some(AppLanguage::Ru));

        let legacy = deserialize_save_state(cat, Some(r#"{"saveVersion": 9, "honey": 42}"#));
        assert_eq!(legacy.language, Some(AppLanguage::Ru));

        let mut english = initial.clone();
        english.language = Some(AppLanguage::En);
        let raw = serialize_save_state(cat, &english, 0).expect("serialize");
        let restored = deserialize_save_state(cat, Some(&raw));
        assert_eq!(restored.language, Some(AppLanguage::En));
    }
}

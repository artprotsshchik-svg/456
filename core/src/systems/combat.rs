//! Боевые расчёты мобов, боссов, динамических уровней, упреждающего прицела и наград (`src/game/systems/combat.ts`).

use std::collections::BTreeMap;

use crate::catalog::GameCatalog;
use crate::i18n::{amulet_meta_name, item_name, pick, sticker_name};
use crate::math::js_round;
use crate::systems::economy::add_direct_honey;
use crate::systems::items::add_inventory_item;
use crate::types::{
    AmuletKind, AppLanguage, BossDef, BossKind, GameSaveState, ItemId, MobDef, WorldPoint,
};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ScaledMobStats {
    pub max_hp: f64,
    pub damage: f64,
    pub reward_honey: f64,
    pub reward_treats: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ComputedBossRewards {
    pub honey: f64,
    pub treats: f64,
    pub tickets: f64,
    pub item_id: Option<ItemId>,
    pub item_count: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ApplyBossDefeatResult {
    pub state: GameSaveState,
    pub rewards: ComputedBossRewards,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum InspectDropCategory {
    Currency,
    Item,
    Amulet,
    Sticker,
}

#[derive(Debug, Clone, PartialEq)]
pub struct InspectDropEntry {
    pub category: InspectDropCategory,
    pub item_id: Option<ItemId>,
    pub label: String,
    pub glyph: &'static str,
    pub count: u32,
    pub chance: f64,
    pub hex_color: String,
}

pub fn item_short_glyph(item_id: ItemId) -> &'static str {
    match item_id {
        ItemId::Strawberry => "STR",
        ItemId::Blueberry => "BLU",
        ItemId::Pineapple => "PIN",
        ItemId::SunflowerSeed => "SED",
        ItemId::Stinger => "STG",
        ItemId::Treat => "TRT",
        ItemId::StarTreat => "STR*",
        ItemId::BasicEgg
        | ItemId::SilverEgg
        | ItemId::GoldEgg
        | ItemId::DiamondEgg
        | ItemId::MythicEgg => "EGG",
        ItemId::RoyalJelly | ItemId::StarJelly => "JLY",
        ItemId::MoonCharm => "MON",
        ItemId::Gumdrops => "GUM",
        ItemId::MagicBean => "BEN",
        ItemId::CloudVial => "CLD",
        ItemId::TropicalDrink => "DRK",
        ItemId::MicroConverter => "CNV",
        ItemId::FieldDice | ItemId::SmoothDice | ItemId::LoadedDice => "DIC",
        ItemId::SuperSmoothie => "SMH",
        ItemId::Oil => "OIL",
        ItemId::Enzymes => "ENZ",
        ItemId::RedExtract | ItemId::BlueExtract => "EXT",
        ItemId::Glue => "GLU",
        ItemId::Glitter => "GLT",
        ItemId::RoboPass | ItemId::AntPass => "PAS",
        ItemId::RedDrive | ItemId::BlueDrive | ItemId::WhiteDrive | ItemId::GlitchedDrive => "DRV",
    }
}

fn sort_inspect_drops(rows: &mut [InspectDropEntry]) {
    rows.sort_by(|a, b| {
        b.chance
            .partial_cmp(&a.chance)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.category.cmp(&b.category))
            .then_with(|| b.count.cmp(&a.count))
            .then_with(|| a.label.cmp(&b.label))
    });
}

/// Строит отсортированный по убыванию шанса список дропа полевого моба для инспектора.
pub fn build_mob_inspect_drops_localized(
    catalog: &GameCatalog,
    def: &MobDef,
    level: u32,
    lang: AppLanguage,
) -> Vec<InspectDropEntry> {
    let scaled = get_scaled_mob_stats(def, level);
    let mut rows = vec![
        InspectDropEntry {
            category: InspectDropCategory::Currency,
            item_id: None,
            label: pick(lang, "Мёд", "Honey").to_string(),
            glyph: "HNY",
            count: scaled.reward_honey.round().max(1.0) as u32,
            chance: 1.0,
            hex_color: "#FBBF24".to_string(),
        },
        InspectDropEntry {
            category: InspectDropCategory::Item,
            item_id: Some(ItemId::Treat),
            label: pick(lang, "Угощение", "Treat").to_string(),
            glyph: "TRT",
            count: scaled.reward_treats.round().max(1.0) as u32,
            chance: 1.0,
            hex_color: "#F59E0B".to_string(),
        },
    ];

    if def.ticket_chance > 0.0 {
        rows.push(InspectDropEntry {
            category: InspectDropCategory::Currency,
            item_id: None,
            label: pick(lang, "Билет", "Ticket").to_string(),
            glyph: "TKT",
            count: 1,
            chance: def.ticket_chance.clamp(0.0, 1.0),
            hex_color: "#FDE047".to_string(),
        });
    }

    if let Some(ref loot_table) = def.loot_table {
        for entry in loot_table {
            let item_def = catalog.equipment.unified_item_defs.get(&entry.item_id);
            rows.push(InspectDropEntry {
                category: InspectDropCategory::Item,
                item_id: Some(entry.item_id),
                label: item_name(catalog, entry.item_id, lang).to_string(),
                glyph: item_short_glyph(entry.item_id),
                count: entry.count.max(1),
                chance: entry.chance.clamp(0.0, 1.0),
                hex_color: item_def
                    .map(|d| d.color.clone())
                    .unwrap_or_else(|| "#E5E7EB".to_string()),
            });
        }
    } else if let Some(berry) = def.berry_drop {
        let item_id = ItemId::from(berry);
        let item_def = catalog.equipment.unified_item_defs.get(&item_id);
        rows.push(InspectDropEntry {
            category: InspectDropCategory::Item,
            item_id: Some(item_id),
            label: item_name(catalog, item_id, lang).to_string(),
            glyph: item_short_glyph(item_id),
            count: 1,
            chance: 0.45,
            hex_color: item_def
                .map(|d| d.color.clone())
                .unwrap_or_else(|| "#FB7185".to_string()),
        });
    }

    let sticker_chance = def.sticker_chance.unwrap_or(0.0);
    if sticker_chance > 0.0 {
        if let Some(ref pool) = def.sticker_pool {
            if !pool.is_empty() {
                let pool_names: Vec<String> = pool
                    .iter()
                    .map(|sid| sticker_name(catalog, *sid, lang).to_string())
                    .collect();
                let label = if pool_names.is_empty() {
                    pick(lang, "Редкий стикер", "Rare Sticker").to_string()
                } else {
                    format!("{}: {}", pick(lang, "Стикер", "Sticker"), pool_names.join(" / "))
                };
                rows.push(InspectDropEntry {
                    category: InspectDropCategory::Sticker,
                    item_id: None,
                    label,
                    glyph: "STK",
                    count: 1,
                    chance: sticker_chance.clamp(0.0, 1.0),
                    hex_color: "#E879F9".to_string(),
                });
            }
        }
    }

    sort_inspect_drops(&mut rows);
    rows
}

/// Строит отсортированный по убыванию шанса список дропа полевого моба для инспектора (RU fallback).
pub fn build_mob_inspect_drops(
    catalog: &GameCatalog,
    def: &MobDef,
    level: u32,
) -> Vec<InspectDropEntry> {
    build_mob_inspect_drops_localized(catalog, def, level, AppLanguage::Ru)
}

/// Строит отсортированный по убыванию шанса список дропа босса для инспектора (RU / EN).
pub fn build_boss_inspect_drops_localized(
    catalog: &GameCatalog,
    def: &BossDef,
    level: u32,
    lang: AppLanguage,
) -> Vec<InspectDropEntry> {
    let rewards = compute_boss_rewards(def, level);
    let mut rows = vec![
        InspectDropEntry {
            category: InspectDropCategory::Currency,
            item_id: None,
            label: pick(lang, "Мёд", "Honey").to_string(),
            glyph: "HNY",
            count: rewards.honey.round().max(1.0) as u32,
            chance: 1.0,
            hex_color: "#FBBF24".to_string(),
        },
        InspectDropEntry {
            category: InspectDropCategory::Item,
            item_id: Some(ItemId::Treat),
            label: pick(lang, "Угощение", "Treat").to_string(),
            glyph: "TRT",
            count: rewards.treats.round().max(1.0) as u32,
            chance: 1.0,
            hex_color: "#F59E0B".to_string(),
        },
        InspectDropEntry {
            category: InspectDropCategory::Currency,
            item_id: None,
            label: pick(lang, "Билеты", "Tickets").to_string(),
            glyph: "TKT",
            count: rewards.tickets.round().max(1.0) as u32,
            chance: 1.0,
            hex_color: "#FDE047".to_string(),
        },
    ];

    if let Some(item_id) = rewards.item_id {
        if rewards.item_count > 0 {
            let item_def = catalog.equipment.unified_item_defs.get(&item_id);
            rows.push(InspectDropEntry {
                category: InspectDropCategory::Item,
                item_id: Some(item_id),
                label: item_name(catalog, item_id, lang).to_string(),
                glyph: item_short_glyph(item_id),
                count: rewards.item_count,
                chance: 1.0,
                hex_color: item_def
                    .map(|d| d.color.clone())
                    .unwrap_or_else(|| "#38BDF8".to_string()),
            });
        }
    }

    let amulet_label = match def.kind {
        BossKind::KingBeetle => Some((
            amulet_meta_name(catalog, AmuletKind::KingBeetle, lang),
            "#38BDF8",
        )),
        BossKind::StumpSnail => Some((amulet_meta_name(catalog, AmuletKind::Shell, lang), "#10B981")),
        BossKind::CoconutCrab => Some((amulet_meta_name(catalog, AmuletKind::Shell, lang), "#F59E0B")),
        _ => None,
    };
    if let Some((label, color)) = amulet_label {
        rows.push(InspectDropEntry {
            category: InspectDropCategory::Amulet,
            item_id: None,
            label: label.to_string(),
            glyph: "AML",
            count: 1,
            chance: 1.0,
            hex_color: color.to_string(),
        });
    }

    rows.push(InspectDropEntry {
        category: InspectDropCategory::Sticker,
        item_id: None,
        label: pick(lang, "Стикер босса", "Boss Sticker").to_string(),
        glyph: "STK",
        count: 1,
        chance: 0.24,
        hex_color: "#E879F9".to_string(),
    });

    sort_inspect_drops(&mut rows);
    rows
}

/// Строит отсортированный по убыванию шанса список дропа босса для инспектора (RU fallback).
pub fn build_boss_inspect_drops(
    catalog: &GameCatalog,
    def: &BossDef,
    level: u32,
) -> Vec<InspectDropEntry> {
    build_boss_inspect_drops_localized(catalog, def, level, AppLanguage::Ru)
}

/// Базовая сложность мобов по пчелиным воротам поля (`required_bees`).
pub fn get_field_mob_base_difficulty(required_bees: u32) -> f64 {
    match required_bees {
        35.. => 9.0,
        25..=34 => 7.0,
        15..=24 => 5.0,
        10..=14 => 3.0,
        5..=9 => 2.0,
        _ => 1.0,
    }
}

/// Индекс прогрессии игрока для масштабирования уровней мобов и боссов.
pub fn get_progress_power(catalog: &GameCatalog, state: &GameSaveState) -> f64 {
    let bee_count = state.bees.len() as f64;
    let bee_count_factor = 0.0_f64.max(bee_count - 1.0).powf(0.92) * 0.48;
    let total_levels: f64 = state.bees.iter().map(|b| b.level.max(1) as f64).sum();
    let avg_bee_level = if state.bees.is_empty() {
        1.0
    } else {
        total_levels / bee_count
    };
    let bee_level_factor = 0.0_f64.max(avg_bee_level - 1.0) * 1.1;
    let gifted_count = state
        .bees
        .iter()
        .filter(|b| b.gifted.unwrap_or(false))
        .count() as f64;
    let gifted_factor = gifted_count * 0.35;

    let tool_idx = catalog
        .equipment
        .tools
        .iter()
        .position(|t| t.id == state.tool_id)
        .unwrap_or(0) as f64;
    let pack_idx = catalog
        .equipment
        .backpacks
        .iter()
        .position(|b| b.id == state.backpack_id)
        .unwrap_or(0) as f64;
    let tool_factor = tool_idx * 0.42 + (tool_idx - 10.0).max(0.0) * 0.22;
    let pack_factor = pack_idx * 0.38 + (pack_idx - 6.0).max(0.0) * 0.20;

    let mask_tier = state
        .mask_id
        .and_then(|id| catalog.equipment.masks.iter().position(|m| m.id == id))
        .map(|i| (i + 1) as f64 * 0.34)
        .unwrap_or(0.0);
    let boots_tier = state
        .boots_id
        .and_then(|id| catalog.equipment.boots.iter().position(|b| b.id == id))
        .map(|i| (i + 1) as f64 * 0.32)
        .unwrap_or(0.0);
    let belt_tier = state
        .belt_id
        .and_then(|id| catalog.equipment.belts.iter().position(|b| b.id == id))
        .map(|i| (i + 1) as f64 * 0.32)
        .unwrap_or(0.0);
    let (left_g, right_g) = crate::systems::economy::resolve_equipped_guards(catalog, state);
    let left_tier = left_g
        .and_then(|g| catalog.equipment.guards.iter().position(|x| x.id == g))
        .map(|i| ((i / 2) + 1) as f64 * 0.28)
        .unwrap_or(0.0);
    let right_tier = right_g
        .and_then(|g| catalog.equipment.guards.iter().position(|x| x.id == g))
        .map(|i| ((i / 2) + 1) as f64 * 0.28)
        .unwrap_or(0.0);
    let active_sets = crate::systems::economy::get_active_equipment_sets(catalog, Some(state)).len() as f64;
    let gear_factor =
        tool_factor + pack_factor + mask_tier + boots_tier + belt_tier + left_tier + right_tier + active_sets * 0.6;

    let open_gate_tiers = catalog
        .constants
        .field_gates
        .iter()
        .filter(|&&gate| state.bees.len() >= gate as usize)
        .count() as f64;
    let gate_factor = open_gate_tiers * 0.6;
    let boss_kills_factor = 8.0_f64.min((state.stats.bosses_defeated.unwrap_or(0) as f64) * 0.3);

    js_round((bee_count_factor + bee_level_factor + gifted_factor + gear_factor + gate_factor + boss_kills_factor) * 100.0)
        / 100.0
}

/// Динамический уровень полевого моба `[1..=20]` с учётом зоны поля и прогрессии игрока.
pub fn get_mob_level(catalog: &GameCatalog, state: &GameSaveState, base_difficulty: f64) -> u32 {
    let power = get_progress_power(catalog, state);
    let base = 1.0_f64.max(base_difficulty.floor());
    let zone_scale = 0.16 + 0.032 * base.min(9.0);
    let scaled = base + (power * zone_scale).powf(0.95);
    let zone_cap = (8.0 + base * 1.4).min(20.0);
    1.0_f64.max(zone_cap.min(scaled.floor())) as u32
}

/// Динамический уровень босса `[1..=25]` по победам и общему прогрессу.
pub fn get_boss_dynamic_level(
    catalog: &GameCatalog,
    state: &GameSaveState,
    kind: BossKind,
    base_difficulty: f64,
) -> u32 {
    let kills = state
        .stats
        .bosses_by_kind
        .as_ref()
        .and_then(|m| m.get(&kind))
        .copied()
        .unwrap_or(0) as f64;
    let kill_based = 1.0 + kills;
    let progress_based =
        (1.0_f64.max(base_difficulty.floor()) + get_progress_power(catalog, state) * 0.28).floor();
    1.0_f64.max(25.0_f64.min(kill_based.max(progress_based))) as u32
}

/// Масштабированные статы и награды моба на уровне `level` (1:1 `getScaledMobStats`).
pub fn get_scaled_mob_stats(def: &MobDef, level: u32) -> ScaledMobStats {
    let safe_level = level.max(1);
    if safe_level == 1 {
        return ScaledMobStats {
            max_hp: def.max_hp,
            damage: def.damage,
            reward_honey: def.reward_honey,
            reward_treats: def.reward_treats,
        };
    }
    let extra = (safe_level - 1) as f64;
    ScaledMobStats {
        max_hp: js_round(def.max_hp * (1.0 + extra * 0.28)),
        damage: js_round(def.damage * (1.0 + extra * 0.14)),
        reward_honey: js_round(def.reward_honey * (1.0 + extra * 0.32)),
        reward_treats: def.reward_treats + (extra * 0.6).floor(),
    }
}

/// Масштабированный максимум HP босса на уровне `level` (1:1 `getScaledBossMaxHp`).
pub fn get_scaled_boss_max_hp(base_hp: f64, level: u32) -> f64 {
    let safe_level = level.max(1);
    js_round(base_hp * 1.45_f64.powi((safe_level - 1) as i32))
}

/// Текущая фаза босса: `1` (выше 50% HP) или `2` (<= 50% HP, 1:1 `getBossPhase`).
pub fn get_boss_phase(hp: f64, max_hp: f64) -> u8 {
    if max_hp <= 0.0 {
        return 1;
    }
    if hp <= max_hp * 0.5 {
        2
    } else {
        1
    }
}

/// Урон удара босса с учётом множителя 2-й фазы (1:1 `computeBossStrikeDamage`).
pub fn compute_boss_strike_damage(base_damage: f64, phase: u8, phase2_mult: f64) -> f64 {
    let mult = if phase == 2 {
        1.0_f64.max(phase2_mult)
    } else {
        1.0
    };
    1.0_f64.max(js_round(base_damage * mult))
}

/// Вычисляет точку упреждающего прицеливания по текущей скорости цели (1:1 `computeLeadAimTarget`).
#[allow(clippy::too_many_arguments)]
pub fn compute_lead_aim_target(
    caster_x: f64,
    caster_y: f64,
    target_x: f64,
    target_y: f64,
    target_vx: f64,
    target_vy: f64,
    lead_sec: f64,
    max_lead_dist: f64,
) -> WorldPoint {
    let safe_lead = if lead_sec.is_finite() {
        0.0_f64.max(lead_sec)
    } else {
        0.0
    };
    let raw_lead_x = if target_vx.is_finite() { target_vx } else { 0.0 } * safe_lead;
    let raw_lead_y = if target_vy.is_finite() { target_vy } else { 0.0 } * safe_lead;
    let lead_mag = raw_lead_x.hypot(raw_lead_y);
    let clamp_mult = if lead_mag > max_lead_dist && lead_mag > 0.001 {
        max_lead_dist / lead_mag
    } else {
        1.0
    };
    let x = target_x + raw_lead_x * clamp_mult;
    let y = target_y + raw_lead_y * clamp_mult;
    if !x.is_finite() || !y.is_finite() {
        return WorldPoint {
            x: caster_x,
            y: caster_y,
        };
    }
    WorldPoint { x, y }
}

/// Награда за победу над боссом заданного уровня (1:1 `computeBossRewards`).
pub fn compute_boss_rewards(def: &BossDef, level: u32) -> ComputedBossRewards {
    let safe_level = level.max(1);
    let extra = (safe_level - 1) as f64;
    let scale = 1.35_f64.powi((safe_level - 1) as i32);
    let ticket_scale = def.reward_ticket_scale.unwrap_or(1.5);
    ComputedBossRewards {
        honey: js_round(def.reward_honey * scale),
        treats: js_round(def.reward_treats * scale),
        tickets: def.reward_tickets + (extra * ticket_scale).floor(),
        item_id: def.reward_item,
        item_count: if def.reward_item.is_some() {
            1.0_f64.max(js_round((def.reward_item_count.unwrap_or(1) as f64) * (1.0 + extra * 0.2)))
                as u32
        } else {
            0
        },
    }
}

/// Начисляет награды и статистику за победу над боссом (1:1 `applyBossDefeatRewards`).
pub fn apply_boss_defeat_rewards(
    catalog: &GameCatalog,
    state: &GameSaveState,
    def: &BossDef,
    level: u32,
    _now_ms: Option<u64>,
) -> ApplyBossDefeatResult {
    let rewards = compute_boss_rewards(def, level);
    let mut next = add_direct_honey(state, rewards.honey);
    next = add_inventory_item(catalog, &next, ItemId::Treat, rewards.treats as i64);
    if let Some(item_id) = rewards.item_id {
        if rewards.item_count > 0 {
            next = add_inventory_item(catalog, &next, item_id, rewards.item_count as i64);
        }
    }

    let mut next_bosses_by_kind = next.stats.bosses_by_kind.clone().unwrap_or_else(BTreeMap::new);
    let prev_kind_kills = next_bosses_by_kind.get(&def.kind).copied().unwrap_or(0);
    next_bosses_by_kind.insert(def.kind, prev_kind_kills + 1);

    next.tickets = next.tickets + rewards.tickets;
    next.stats.bear_boss_defeats = next.stats.bear_boss_defeats + 1;
    next.stats.bosses_defeated = Some(next.stats.bosses_defeated.unwrap_or(0) + 1);
    next.stats.bosses_by_kind = Some(next_bosses_by_kind);

    ApplyBossDefeatResult {
        state: next,
        rewards,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::catalog::global_catalog;
    use crate::systems::items::{
        create_initial_consumable_items, create_initial_inventory, get_item_count,
    };
    use crate::types::{
        BackpackId, BeeSpeciesId, BeltId, BootsId, FieldId, GameStats, MaskId, MobKind, OwnedBee,
        PollenByColor, ToolId,
    };

    fn make_test_state() -> GameSaveState {
        GameSaveState {
            save_version: 10,
            last_saved_at_ms: Some(10_000),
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
            hive_slots: 10,
            treats: 5,
            star_treats: 0,
            egg_inventory: BTreeMap::new(),
            items: create_initial_consumable_items(),
            inventory: create_initial_inventory(),
            bees: vec![OwnedBee {
                uid: "b-0".to_string(),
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
            discovered_fields: vec![FieldId::Dandelion, FieldId::Sunflower],
            seen_fields: vec![FieldId::Dandelion, FieldId::Sunflower],
            field_booster_field_id: None,
            field_booster_extra_field_id: None,
            field_booster_mult: None,
            hotbar_slots: None,
            blender_queue: None,
            events: None,
            achievements: None,
            cogs: Some(0),
            robo_challenge: None,
            stickers: None,
            stats: GameStats {
                pollen_by_color: PollenByColor::default(),
                ..GameStats::default()
            },
            muted: false,
            screen_shake: Some(true),
            click_to_move: Some(false),
        }
    }

    #[test]
    fn phase_1_combat_helpers_scale_hp_phase_2_strikes_and_drops() {
        // Из `src/game/logic.test.ts` L1114-1143
        let cat = global_catalog().expect("catalog");
        assert_eq!(get_scaled_boss_max_hp(1000.0, 1), 1000.0);
        assert_eq!(get_scaled_boss_max_hp(1000.0, 2), 1450.0);

        assert_eq!(get_boss_phase(600.0, 1000.0), 1);
        assert_eq!(get_boss_phase(500.0, 1000.0), 2);
        assert_eq!(get_boss_phase(1.0, 1000.0), 2);

        assert_eq!(compute_boss_strike_damage(40.0, 1, 1.35), 40.0);
        assert_eq!(compute_boss_strike_damage(40.0, 2, 1.35), 54.0);

        let crab = &cat.boss_by_id[&BossKind::CoconutCrab];
        let lvl2_rewards = compute_boss_rewards(crab, 2);
        assert!(lvl2_rewards.honey > crab.reward_honey);
        assert_eq!(lvl2_rewards.item_id, Some(ItemId::TropicalDrink));
        assert!(lvl2_rewards.item_count >= 2);

        let starter = make_test_state();
        let crab_kill =
            apply_boss_defeat_rewards(cat, &starter, crab, 1, Some(1_700_000_555_000));
        assert!(crab_kill.state.honey > starter.honey);
        assert!(get_item_count(cat, &crab_kill.state, ItemId::TropicalDrink) >= 1);
        assert_eq!(
            crab_kill
                .state
                .stats
                .bosses_by_kind
                .as_ref()
                .and_then(|m| m.get(&BossKind::CoconutCrab))
                .copied(),
            Some(1)
        );
    }

    #[test]
    fn c3_mob_boss_attack_style_coverage_and_compute_lead_aim_target_velocity_prediction() {
        // Из `src/game/logic.test.ts` L2828-2844
        let cat = global_catalog().expect("catalog");
        for mob in cat.entities.mobs.values() {
            assert!(
                mob.attack_style.is_some(),
                "mob {:?} should declare attackStyle",
                mob.kind
            );
        }
        for boss in &cat.entities.bosses {
            assert!(
                boss.attack_style.is_some(),
                "boss {:?} should declare attackStyle",
                boss.kind
            );
        }

        let ahead = compute_lead_aim_target(0.0, 0.0, 100.0, 50.0, 200.0, -100.0, 0.5, 145.0);
        assert_eq!(js_round(ahead.x), 200.0);
        assert_eq!(js_round(ahead.y), 0.0);

        let clamped = compute_lead_aim_target(0.0, 0.0, 100.0, 100.0, 1000.0, 0.0, 1.0, 120.0);
        assert_eq!(js_round(clamped.x), 220.0);
        assert_eq!(js_round(clamped.y), 100.0);
    }

    #[test]
    fn c4_mob_and_boss_level_scales_monotonically_with_progress_power() {
        // Из `src/game/logic.test.ts` L2846-2894
        let cat = global_catalog().expect("catalog");
        let starter = make_test_state();
        let starter_power = get_progress_power(cat, &starter);
        assert_eq!(get_mob_level(cat, &starter, 1.0), 1);

        let mut late_game = starter.clone();
        late_game.tool_id = ToolId::PorcelainDipper;
        late_game.backpack_id = BackpackId::PortOHive;
        late_game.mask_id = Some(MaskId::GummyMask);
        late_game.boots_id = Some(BootsId::CoconutClogs);
        late_game.belt_id = Some(BeltId::PetalBelt);
        late_game.bees = (0..20)
            .map(|i| OwnedBee {
                uid: format!("b-{i}"),
                species_id: BeeSpeciesId::Basic,
                level: 8,
                xp: Some(0.0),
                hive_slot: Some(i as u32),
                gifted: Some(false),
            })
            .collect();
        late_game.stats.bosses_defeated = Some(12);
        let mut bosses_by_kind = BTreeMap::new();
        bosses_by_kind.insert(BossKind::KingBeetle, 4);
        late_game.stats.bosses_by_kind = Some(bosses_by_kind);

        assert!(get_progress_power(cat, &late_game) > starter_power + 10.0);
        assert!(get_mob_level(cat, &late_game, 1.0) > get_mob_level(cat, &starter, 1.0));
        assert!(get_boss_dynamic_level(cat, &late_game, BossKind::KingBeetle, 1.0) >= 5);

        let ladybug = MobDef {
            kind: MobKind::Ladybug,
            name: "Божья коровка".to_string(),
            attack_style: None,
            max_hp: 60.0,
            damage: 10.0,
            speed: 126.0,
            aggro_radius: 280.0,
            attack_cooldown: 1.25,
            respawn_sec: 28.0,
            body_color: "#EF4444".to_string(),
            accent_color: "#1C1917".to_string(),
            reward_honey: 45.0,
            reward_treats: 2.0,
            ticket_chance: 0.25,
            berry_drop: None,
            loot_table: None,
            sticker_pool: None,
            sticker_chance: None,
        };
        assert_eq!(get_scaled_mob_stats(&ladybug, 1).max_hp, 60.0);
        assert!(get_scaled_mob_stats(&ladybug, 5).max_hp > 120.0);
        assert!(get_scaled_mob_stats(&ladybug, 5).reward_honey > 90.0);

        // Higher field gates start higher and scale beyond starter field cap
        let starter_zone_late = get_mob_level(cat, &late_game, get_field_mob_base_difficulty(0));
        let mid_zone_late = get_mob_level(cat, &late_game, get_field_mob_base_difficulty(5));
        let top_zone_late = get_mob_level(cat, &late_game, get_field_mob_base_difficulty(35));
        assert!(mid_zone_late > starter_zone_late);
        assert!(top_zone_late > mid_zone_late);
    }

    #[test]
    fn mob_and_boss_inspect_drops_are_sorted_most_common_to_rarest_with_rare_stickers() {
        let cat = global_catalog().expect("catalog");
        for mob in cat.entities.mobs.values() {
            assert!(
                mob.sticker_chance.unwrap_or(0.0) <= 0.015,
                "Sticker chance on {:?} should stay rare (<= 1.5%), got {:?}",
                mob.kind,
                mob.sticker_chance
            );
            let rows = build_mob_inspect_drops(cat, mob, 3);
            assert!(rows.len() >= 8, "Mob {:?} should have rich drop table", mob.kind);
            for pair in rows.windows(2) {
                assert!(
                    pair[0].chance >= pair[1].chance,
                    "Mob {:?} drops not sorted desc: {} -> {}",
                    mob.kind,
                    pair[0].chance,
                    pair[1].chance
                );
            }
            assert_eq!(rows.last().map(|r| r.category), Some(InspectDropCategory::Sticker));
        }

        for boss in &cat.entities.bosses {
            let rows = build_boss_inspect_drops(cat, boss, 2);
            assert!(rows.len() >= 5);
            for pair in rows.windows(2) {
                assert!(pair[0].chance >= pair[1].chance);
            }
            assert_eq!(rows.last().map(|r| r.category), Some(InspectDropCategory::Sticker));
        }
    }
}

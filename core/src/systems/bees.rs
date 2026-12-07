//! Система пчёл, яиц, слотов улья 10x10, угощений, желе, мутаций и синергий (`src/game/systems/bees.ts`).

use std::collections::{BTreeMap, HashSet};

use rand::RngExt;

use crate::catalog::{GameCatalog, JellyKind};
use crate::error::{CoreError, CoreResult};
use crate::math::js_round;
use crate::systems::items::{add_inventory_item, consume_inventory_item, get_item_count};
use crate::types::{
    AutoJellyFailReason, AutoJellyPreset, AutoJellyResult, AutoJellyRollEntry, AutoJellyTarget,
    BeeColor, BeeSpecies, BeeSpeciesId, EggDef, EggHatchResult, EggId, EggRarityTier,
    GameSaveState, GiftedBonuses, ItemId, OwnedBee, PollenColor, RarityTier,
};

#[derive(Debug, Clone, PartialEq)]
pub struct MoveBeeSlotResult {
    pub ok: bool,
    pub swapped: bool,
    pub state: GameSaveState,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BeeStateMutationResult {
    pub ok: bool,
    pub state: GameSaveState,
}

#[derive(Debug, Clone, PartialEq)]
pub struct RolledEggBee {
    pub species: BeeSpecies,
    pub gifted: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventBeePayment {
    Tickets,
    Alt,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BuyOrPlaceEventBeeOptions<'a> {
    pub replace_uid: Option<&'a str>,
    pub payment: EventBeePayment,
    pub now_ms: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventBeeFailReason {
    NotEventBee,
    AlreadyInHive,
    HiveFull,
    NoTickets,
    NoAltItem,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BuyOrPlaceEventBeeResult {
    pub ok: bool,
    pub bought: bool,
    pub reason: Option<EventBeeFailReason>,
    pub bee: Option<OwnedBee>,
    pub species: Option<BeeSpecies>,
    pub state: GameSaveState,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HatchEggFailReason {
    NoHoney,
    NoEgg,
    HiveFull,
    NotPurchasable,
}

#[derive(Debug, Clone, PartialEq)]
pub struct HatchEggResult {
    pub ok: bool,
    pub reason: Option<HatchEggFailReason>,
    pub state: GameSaveState,
    pub hatch_result: Option<EggHatchResult>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FeedBeeTreatsResult {
    pub ok: bool,
    pub treats_used: u64,
    pub levels_gained: u32,
    pub state: GameSaveState,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UniformLevelPreview {
    pub highest_level: u32,
    pub target_level: u32,
    pub treats_needed: u64,
    pub bees_affected: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct UniformLevelBeesResult {
    pub ok: bool,
    pub highest_level: u32,
    pub target_level: u32,
    pub treats_used: u64,
    pub levels_gained: u32,
    pub state: GameSaveState,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JellyTransformFailReason {
    NoItem,
    NoBee,
    IsEventBee,
}

#[derive(Debug, Clone, PartialEq)]
pub struct JellyTransformResult {
    pub ok: bool,
    pub reason: Option<JellyTransformFailReason>,
    pub state: GameSaveState,
    pub new_species: Option<BeeSpecies>,
    pub became_gifted: Option<bool>,
}

pub fn bee_species_id_as_str(id: BeeSpeciesId) -> &'static str {
    match id {
        BeeSpeciesId::Basic => "basic",
        BeeSpeciesId::Bomber => "bomber",
        BeeSpeciesId::Brave => "brave",
        BeeSpeciesId::Bumble => "bumble",
        BeeSpeciesId::Cool => "cool",
        BeeSpeciesId::Hasty => "hasty",
        BeeSpeciesId::Looker => "looker",
        BeeSpeciesId::Rad => "rad",
        BeeSpeciesId::Rascal => "rascal",
        BeeSpeciesId::Stubborn => "stubborn",
        BeeSpeciesId::Bubble => "bubble",
        BeeSpeciesId::Honey => "honey",
        BeeSpeciesId::Shocked => "shocked",
        BeeSpeciesId::Music => "music",
        BeeSpeciesId::Royal => "royal",
        BeeSpeciesId::Fuzzy => "fuzzy",
        BeeSpeciesId::Spicy => "spicy",
        BeeSpeciesId::Tadpole => "tadpole",
        BeeSpeciesId::Tabby => "tabby",
        BeeSpeciesId::Photon => "photon",
        BeeSpeciesId::Gummy => "gummy",
        BeeSpeciesId::Crimson => "crimson",
        BeeSpeciesId::Cobalt => "cobalt",
        BeeSpeciesId::Festive => "festive",
        BeeSpeciesId::Digital => "digital",
    }
}

/// Уникальные одарённые бонусы улья без стакинга дубликатов (1:1 `getGiftedBonuses`).
pub fn get_gifted_bonuses(bees: &[OwnedBee]) -> GiftedBonuses {
    let mut seen: HashSet<BeeSpeciesId> = HashSet::new();
    let mut unlocked_species: Vec<BeeSpeciesId> = Vec::new();
    for b in bees {
        if b.gifted.unwrap_or(false) && seen.insert(b.species_id) {
            unlocked_species.push(b.species_id);
        }
    }

    let mut summary = GiftedBonuses {
        unique_gifted_species_count: unlocked_species.len() as u32,
        swarm_unique_gather_bonus: (unlocked_species.len() as f64) * 0.04,
        unlocked_species: unlocked_species.clone(),
        ..GiftedBonuses::default()
    };

    for species_id in unlocked_species {
        match species_id {
            BeeSpeciesId::Basic => summary.pollen_bonus += 0.2,
            BeeSpeciesId::Bomber => summary.bomb_pollen_bonus += 0.2,
            BeeSpeciesId::Brave => summary.bee_attack_bonus += 0.15,
            BeeSpeciesId::Bumble => {
                summary.capacity_bonus += 0.15;
                summary.blue_capacity_bonus += 0.15;
            }
            BeeSpeciesId::Cool => summary.blue_pollen_bonus += 0.15,
            BeeSpeciesId::Hasty => summary.player_speed_bonus += 0.15,
            BeeSpeciesId::Looker => summary.crit_power_bonus += 0.25,
            BeeSpeciesId::Rad => summary.red_pollen_bonus += 0.15,
            BeeSpeciesId::Rascal => summary.red_bomb_pollen_bonus += 0.25,
            BeeSpeciesId::Stubborn => summary.white_pollen_bonus += 0.15,
            BeeSpeciesId::Bubble => summary.blue_ability_pollen_bonus += 0.3,
            BeeSpeciesId::Honey => summary.convert_rate_bonus += 0.25,
            BeeSpeciesId::Shocked => {
                summary.white_pollen_bonus += 0.15;
                summary.shocked_chain_bonus += 0.25;
            }
            BeeSpeciesId::Music => {
                summary.crit_power_bonus += 0.25;
                summary.mark_power_bonus += 0.25;
            }
            BeeSpeciesId::Royal => summary.swarm_gather_speed_bonus += 0.2,
            BeeSpeciesId::Fuzzy => {
                summary.white_pollen_bonus += 0.35;
                summary.pollen_bonus += 0.15;
            }
            BeeSpeciesId::Spicy => {
                summary.red_pollen_bonus += 0.35;
                summary.bomb_pollen_bonus += 0.2;
            }
            BeeSpeciesId::Tadpole => {
                summary.blue_pollen_bonus += 0.35;
                summary.crit_chance_bonus += 0.04;
            }
            BeeSpeciesId::Tabby => summary.crit_power_bonus += 0.5,
            BeeSpeciesId::Photon => summary.instant_convert_bonus += 0.05,
            BeeSpeciesId::Gummy => {
                summary.honey_per_pollen_bonus += 0.05;
                summary.convert_rate_bonus += 0.1;
            }
            BeeSpeciesId::Crimson => {
                summary.red_pollen_bonus += 0.15;
                summary.red_instant_convert_bonus += 0.1;
            }
            BeeSpeciesId::Cobalt => {
                summary.blue_pollen_bonus += 0.15;
                summary.blue_instant_convert_bonus += 0.1;
            }
            BeeSpeciesId::Festive => {
                summary.convert_rate_bonus += 0.15;
                summary.loot_luck_bonus += 0.1;
            }
            BeeSpeciesId::Digital => {
                summary.pollen_bonus += 0.12;
                summary.crit_chance_bonus += 0.05;
                summary.instant_convert_bonus += 0.04;
            }
        }
    }

    summary
}

/// Множитель Tabby Love для Tabby Bee (1:1 `getTabbyLoveMultiplier`).
pub fn get_tabby_love_multiplier(
    catalog: &GameCatalog,
    species_id: BeeSpeciesId,
    state: Option<&GameSaveState>,
) -> f64 {
    if species_id != BeeSpeciesId::Tabby {
        return 1.0;
    }
    let stacks = state
        .and_then(|s| s.tabby_love_stacks)
        .unwrap_or(0)
        .min(catalog.bees.max_tabby_love_stacks);
    1.0 + (stacks as f64) * 0.01
}

/// Добавляет стеки Tabby Love с ограничением `max_tabby_love_stacks` (1:1 `addTabbyLoveStack`).
pub fn add_tabby_love_stack(
    catalog: &GameCatalog,
    state: &GameSaveState,
    delta: i64,
) -> GameSaveState {
    let prev = state.tabby_love_stacks.unwrap_or(0);
    let add = delta.max(1) as u32;
    let next = catalog
        .bees
        .max_tabby_love_stacks
        .min(prev.saturating_add(add));
    if next == prev {
        return state.clone();
    }
    let mut out = state.clone();
    out.tabby_love_stacks = Some(next);
    out
}

    /// Множитель силы сбора пчелы с учётом уровня, одарённости и Tabby Love (1:1 `getBeePowerMultiplier`).
pub fn get_bee_power_multiplier(
    catalog: &GameCatalog,
    bee: &OwnedBee,
    state: Option<&GameSaveState>,
) -> f64 {
    let clamped_level = bee.level.max(1).min(catalog.constants.max_bee_level);
    let lvl_mult = 1.0 + ((clamped_level - 1) as f64) * 0.24;
    let gifted_mult = if bee.gifted.unwrap_or(false) { 1.5 } else { 1.0 };
    let tabby_mult = get_tabby_love_multiplier(catalog, bee.species_id, state);
    lvl_mult * gifted_mult * tabby_mult
}

/// Бонус совпадения цвета пчелы и цветка x1.5 (1:1 `getBeeFlowerColorMultiplier`).
pub fn get_bee_flower_color_multiplier(bee_color: BeeColor, flower_color: PollenColor) -> f64 {
    if bee_color == BeeColor::Neutral {
        return 1.0;
    }
    let matched = matches!(
        (bee_color, flower_color),
        (BeeColor::White, PollenColor::White)
            | (BeeColor::Blue, PollenColor::Blue)
            | (BeeColor::Red, PollenColor::Red)
    );
    if matched { 1.5 } else { 1.0 }
}

/// Эффективный слот пчелы в пределах `[0, max_hive_slots)` (1:1 `getEffectiveBeeSlot`).
pub fn get_effective_bee_slot(
    catalog: &GameCatalog,
    bee: &OwnedBee,
    fallback_index: usize,
) -> u32 {
    let max_slots = catalog.constants.max_hive_slots.max(1);
    if let Some(slot) = bee.hive_slot {
        if slot < max_slots {
            return slot;
        }
    }
    (fallback_index as u32).min(max_slots - 1)
}

/// Карта слотов улья `0..total_slots` с доразмещением коллизий (1:1 `getHiveSlotMap`).
pub fn get_hive_slot_map<'a>(
    catalog: &GameCatalog,
    bees: &'a [OwnedBee],
    total_slots: u32,
) -> Vec<Option<&'a OwnedBee>> {
    let max_slots = catalog.constants.max_hive_slots.max(1);
    let limit = total_slots.max(1).min(max_slots) as usize;
    let mut grid: Vec<Option<&'a OwnedBee>> = vec![None; limit];
    let mut unassigned: Vec<&'a OwnedBee> = Vec::new();

    for b in bees {
        if let Some(slot) = b.hive_slot {
            let idx = slot as usize;
            if idx < limit && grid[idx].is_none() {
                grid[idx] = Some(b);
                continue;
            }
        }
        unassigned.push(b);
    }

    let mut cursor = 0usize;
    for b in unassigned {
        while cursor < limit && grid[cursor].is_some() {
            cursor += 1;
        }
        if cursor < limit {
            grid[cursor] = Some(b);
            cursor += 1;
        }
    }
    grid
}

/// Первый свободный слот улья (1:1 `getFirstEmptyHiveSlot`).
pub fn get_first_empty_hive_slot(
    catalog: &GameCatalog,
    bees: &[OwnedBee],
    hive_slots: u32,
) -> Option<u32> {
    let map = get_hive_slot_map(catalog, bees, hive_slots);
    map.iter().position(|c| c.is_none()).map(|idx| idx as u32)
}

/// Перемещает пчелу в указанный слот улья со свапом при занятости (1:1 `moveBeeToHiveSlot`).
pub fn move_bee_to_hive_slot(
    catalog: &GameCatalog,
    state: &GameSaveState,
    bee_uid: &str,
    target_slot: i64,
) -> MoveBeeSlotResult {
    if target_slot < 0 || (target_slot as u64) >= (state.hive_slots as u64) {
        return MoveBeeSlotResult {
            ok: false,
            swapped: false,
            state: state.clone(),
        };
    }
    let clean_slot = target_slot as usize;
    let slot_map = get_hive_slot_map(catalog, &state.bees, state.hive_slots);
    if clean_slot >= slot_map.len() {
        return MoveBeeSlotResult {
            ok: false,
            swapped: false,
            state: state.clone(),
        };
    }

    let Some(current_slot) = slot_map
        .iter()
        .position(|entry| entry.map(|b| b.uid.as_str()) == Some(bee_uid))
    else {
        return MoveBeeSlotResult {
            ok: false,
            swapped: false,
            state: state.clone(),
        };
    };
    if current_slot == clean_slot {
        return MoveBeeSlotResult {
            ok: false,
            swapped: false,
            state: state.clone(),
        };
    }

    let Some(moving_bee) = slot_map[current_slot] else {
        return MoveBeeSlotResult {
            ok: false,
            swapped: false,
            state: state.clone(),
        };
    };
    let moving_uid = moving_bee.uid.clone();
    let occupant_uid = slot_map[clean_slot].map(|b| b.uid.clone());

    let next_bees: Vec<OwnedBee> = state
        .bees
        .iter()
        .enumerate()
        .map(|(idx, b)| {
            let resolved_slot = slot_map
                .iter()
                .position(|entry| entry.map(|e| e.uid.as_str()) == Some(b.uid.as_str()));
            let base_slot = resolved_slot
                .map(|s| s as u32)
                .unwrap_or_else(|| get_effective_bee_slot(catalog, b, idx));

            let mut out = b.clone();
            if b.uid == moving_uid {
                out.hive_slot = Some(clean_slot as u32);
            } else if occupant_uid.as_deref() == Some(b.uid.as_str()) {
                out.hive_slot = Some(current_slot as u32);
            } else {
                out.hive_slot = Some(base_slot);
            }
            out
        })
        .collect();

    let mut next_state = state.clone();
    next_state.bees = next_bees;

    MoveBeeSlotResult {
        ok: true,
        swapped: occupant_uid.is_some(),
        state: next_state,
    }
}

/// Стоимость покупки следующего слота улья (1:1 `getHiveSlotCost`).
pub fn get_hive_slot_cost(catalog: &GameCatalog, current_slots: u32) -> f64 {
    if current_slots >= catalog.constants.max_hive_slots {
        return f64::INFINITY;
    }
    let bought = current_slots.saturating_sub(catalog.constants.initial_hive_slots) as f64;
    js_round(
        catalog.constants.hive_slot_base_cost
            * catalog.constants.hive_slot_cost_scale.powf(bought),
    )
}

/// Покупка +1 слота улья до `max_hive_slots` (1:1 `buyHiveSlot`).
pub fn buy_hive_slot(catalog: &GameCatalog, state: &GameSaveState) -> BeeStateMutationResult {
    if state.hive_slots >= catalog.constants.max_hive_slots {
        return BeeStateMutationResult {
            ok: false,
            state: state.clone(),
        };
    }
    let cost = get_hive_slot_cost(catalog, state.hive_slots);
    if state.honey < cost {
        return BeeStateMutationResult {
            ok: false,
            state: state.clone(),
        };
    }
    let mut next = state.clone();
    next.honey -= cost;
    next.hive_slots += 1;
    next.stats.upgrades_bought += 1;
    BeeStateMutationResult {
        ok: true,
        state: next,
    }
}

fn find_egg_def<'a>(catalog: &'a GameCatalog, egg_id: EggId) -> CoreResult<&'a EggDef> {
    catalog
        .egg_by_id
        .get(&egg_id)
        .or_else(|| catalog.bees.eggs.first())
        .ok_or_else(|| CoreError::InvalidState("catalog eggs list is empty".to_string()))
}

/// Текущая цена яйца с учётом числа пчёл в улье (Обычное яйцо масштабируется мягче и ограничено потолком 10M).
pub fn get_egg_price(catalog: &GameCatalog, state: &GameSaveState, egg_id: EggId) -> f64 {
    let Ok(egg) = find_egg_def(catalog, egg_id) else {
        return 0.0;
    };
    let extra_bees = state.bees.len().saturating_sub(1) as f64;
    let raw = js_round(egg.base_cost * egg.cost_scale.powf(extra_bees));
    if egg_id == EggId::BasicEgg {
        raw.min(10_000_000.0)
    } else {
        raw
    }
}

const EGG_RARITY_TIERS: [EggRarityTier; 5] = [
    EggRarityTier::Common,
    EggRarityTier::Rare,
    EggRarityTier::Epic,
    EggRarityTier::Legendary,
    EggRarityTier::Mythic,
];

/// Взвешенный ролл редкости пчелы из яйца (1:1 `rollRarityFromEgg`).
pub fn roll_rarity_from_egg(catalog: &GameCatalog, egg_id: EggId, rng_val: f64) -> EggRarityTier {
    let Ok(egg) = find_egg_def(catalog, egg_id) else {
        return EggRarityTier::Common;
    };
    let w = &egg.rarity_weights;
    let total: f64 = EGG_RARITY_TIERS
        .iter()
        .map(|t| w.get(t).copied().unwrap_or(0.0))
        .sum();
    if total <= 0.0 {
        return EggRarityTier::Common;
    }
    let mut cursor = rng_val * total;
    for &t in &EGG_RARITY_TIERS {
        let weight = w.get(&t).copied().unwrap_or(0.0);
        cursor -= weight;
        if cursor <= 0.0 && weight > 0.0 {
            return t;
        }
    }
    for &t in EGG_RARITY_TIERS.iter().rev() {
        if w.get(&t).copied().unwrap_or(0.0) > 0.0 {
            return t;
        }
    }
    EggRarityTier::Common
}

/// Детерминированный ролл вида пчелы и одарённости из яйца (1:1 `rollBeeFromEgg`).
pub fn roll_bee_from_egg(
    catalog: &GameCatalog,
    egg_id: EggId,
    rng_rarity: f64,
    rng_species: f64,
    rng_gifted: f64,
) -> CoreResult<RolledEggBee> {
    let egg = find_egg_def(catalog, egg_id)?;
    let rarity = RarityTier::from(roll_rarity_from_egg(catalog, egg_id, rng_rarity));
    let pool: Vec<&BeeSpecies> = catalog
        .regular_bee_species_list
        .iter()
        .filter(|s| s.rarity == rarity)
        .collect();
    let fallback: Vec<&BeeSpecies> = if pool.is_empty() {
        catalog.regular_bee_species_list.iter().collect()
    } else {
        pool
    };
    if fallback.is_empty() {
        return Err(CoreError::InvalidState(
            "regular_bee_species_list is empty".to_string(),
        ));
    }
    let clamped = rng_species.min(0.999999).max(0.0);
    let idx = (fallback.len() - 1).min((clamped * (fallback.len() as f64)).floor() as usize);
    let species = fallback[idx].clone();
    let gifted = rng_gifted < egg.gifted_chance;
    Ok(RolledEggBee { species, gifted })
}

/// Покупка или размещение ивентовой пчелы в улье (1:1 `buyOrPlaceEventBee`).
pub fn buy_or_place_event_bee(
    catalog: &GameCatalog,
    state: &GameSaveState,
    species_id: BeeSpeciesId,
    options: &BuyOrPlaceEventBeeOptions<'_>,
) -> BuyOrPlaceEventBeeResult {
    let Some(offer) = catalog.event_bee_offer_by_id.get(&species_id) else {
        return BuyOrPlaceEventBeeResult {
            ok: false,
            bought: false,
            reason: Some(EventBeeFailReason::NotEventBee),
            bee: None,
            species: None,
            state: state.clone(),
        };
    };
    let Some(species) = catalog.bee_species.get(&species_id) else {
        return BuyOrPlaceEventBeeResult {
            ok: false,
            bought: false,
            reason: Some(EventBeeFailReason::NotEventBee),
            bee: None,
            species: None,
            state: state.clone(),
        };
    };
    if species.rarity != RarityTier::Event {
        return BuyOrPlaceEventBeeResult {
            ok: false,
            bought: false,
            reason: Some(EventBeeFailReason::NotEventBee),
            bee: None,
            species: None,
            state: state.clone(),
        };
    }
    if state.bees.iter().any(|b| b.species_id == species_id) {
        return BuyOrPlaceEventBeeResult {
            ok: false,
            bought: false,
            reason: Some(EventBeeFailReason::AlreadyInHive),
            bee: None,
            species: None,
            state: state.clone(),
        };
    }

    let valid_replace = options
        .replace_uid
        .filter(|uid| !uid.is_empty())
        .is_some_and(|uid| state.bees.iter().any(|b| b.uid == uid));
    if !valid_replace && (state.bees.len() as u32) >= state.hive_slots {
        return BuyOrPlaceEventBeeResult {
            ok: false,
            bought: false,
            reason: Some(EventBeeFailReason::HiveFull),
            bee: None,
            species: None,
            state: state.clone(),
        };
    }

    let already_purchased = state
        .purchased_event_bees
        .as_deref()
        .unwrap_or(&[])
        .contains(&species_id);
    let mut next_state = state.clone();
    let mut bought_now = false;

    if !already_purchased {
        if options.payment == EventBeePayment::Alt {
            if let Some(alt_cost) = offer.alt_item_cost {
                if get_item_count(catalog, state, alt_cost.item_id) < (alt_cost.count as u64) {
                    return BuyOrPlaceEventBeeResult {
                        ok: false,
                        bought: false,
                        reason: Some(EventBeeFailReason::NoAltItem),
                        bee: None,
                        species: None,
                        state: state.clone(),
                    };
                }
                let consumed =
                    consume_inventory_item(catalog, state, alt_cost.item_id, alt_cost.count as i64);
                if !consumed.ok {
                    return BuyOrPlaceEventBeeResult {
                        ok: false,
                        bought: false,
                        reason: Some(EventBeeFailReason::NoAltItem),
                        bee: None,
                        species: None,
                        state: state.clone(),
                    };
                }
                next_state = consumed.state;
            } else {
                if state.tickets < offer.ticket_cost {
                    return BuyOrPlaceEventBeeResult {
                        ok: false,
                        bought: false,
                        reason: Some(EventBeeFailReason::NoTickets),
                        bee: None,
                        species: None,
                        state: state.clone(),
                    };
                }
                next_state.tickets -= offer.ticket_cost;
            }
        } else {
            if state.tickets < offer.ticket_cost {
                return BuyOrPlaceEventBeeResult {
                    ok: false,
                    bought: false,
                    reason: Some(EventBeeFailReason::NoTickets),
                    bee: None,
                    species: None,
                    state: state.clone(),
                };
            }
            next_state.tickets -= offer.ticket_cost;
        }
        bought_now = true;
    }

    let replaced_idx = if valid_replace {
        options
            .replace_uid
            .and_then(|uid| next_state.bees.iter().position(|b| b.uid == uid))
    } else {
        None
    };
    let target_slot = match replaced_idx {
        Some(idx) => get_effective_bee_slot(catalog, &next_state.bees[idx], idx),
        None => get_first_empty_hive_slot(catalog, &next_state.bees, next_state.hive_slots)
            .unwrap_or(next_state.bees.len() as u32),
    };

    let new_bee = OwnedBee {
        uid: format!(
            "bee-ev-{}-{}-{}",
            options.now_ms,
            next_state.bees.len() + 1,
            bee_species_id_as_str(species_id)
        ),
        species_id,
        level: 1,
        xp: Some(0.0),
        hive_slot: Some(target_slot),
        gifted: None,
    };

    if valid_replace {
        if let Some(replace_uid) = options.replace_uid {
            for b in &mut next_state.bees {
                if b.uid == replace_uid {
                    *b = new_bee.clone();
                }
            }
        }
    } else {
        next_state.bees.push(new_bee.clone());
    }

    let mut purchased = next_state.purchased_event_bees.take().unwrap_or_default();
    if !purchased.contains(&species_id) {
        purchased.push(species_id);
    }
    next_state.purchased_event_bees = Some(purchased);
    if bought_now {
        next_state.stats.upgrades_bought += 1;
    }

    BuyOrPlaceEventBeeResult {
        ok: true,
        bought: bought_now,
        reason: None,
        bee: Some(new_bee),
        species: Some(species.clone()),
        state: next_state,
    }
}

/// Покупка и вылупление яйца за мёд (в магазине доступно только Обычное яйцо).
#[allow(clippy::too_many_arguments)]
pub fn buy_and_hatch_egg(
    catalog: &GameCatalog,
    state: &GameSaveState,
    egg_id: EggId,
    replace_uid: Option<&str>,
    rng_rarity: Option<f64>,
    rng_species: Option<f64>,
    rng_gifted: Option<f64>,
    now_ms: u64,
    rng: &mut impl RngExt,
) -> CoreResult<HatchEggResult> {
    if egg_id != EggId::BasicEgg {
        return Ok(HatchEggResult {
            ok: false,
            reason: Some(HatchEggFailReason::NotPurchasable),
            state: state.clone(),
            hatch_result: None,
        });
    }
    let cost = get_egg_price(catalog, state, egg_id);
    if state.honey < cost {
        return Ok(HatchEggResult {
            ok: false,
            reason: Some(HatchEggFailReason::NoHoney),
            state: state.clone(),
            hatch_result: None,
        });
    }
    let clean_replace = replace_uid.filter(|s| !s.is_empty());
    if clean_replace.is_none() && (state.bees.len() as u32) >= state.hive_slots {
        return Ok(HatchEggResult {
            ok: false,
            reason: Some(HatchEggFailReason::HiveFull),
            state: state.clone(),
            hatch_result: None,
        });
    }

    let r_rarity = rng_rarity.unwrap_or_else(|| rng.random::<f64>());
    let r_species = rng_species.unwrap_or_else(|| rng.random::<f64>());
    let r_gifted = rng_gifted.unwrap_or_else(|| rng.random::<f64>());
    let rolled = roll_bee_from_egg(catalog, egg_id, r_rarity, r_species, r_gifted)?;

    let replaced_idx =
        clean_replace.and_then(|uid| state.bees.iter().position(|b| b.uid == uid));
    let target_slot = match replaced_idx {
        Some(idx) => get_effective_bee_slot(catalog, &state.bees[idx], idx),
        None => get_first_empty_hive_slot(catalog, &state.bees, state.hive_slots)
            .unwrap_or(state.bees.len() as u32),
    };

    let new_bee = OwnedBee {
        uid: format!(
            "bee-{now_ms}-{}-{}-{}",
            state.bees.len() + 1,
            bee_species_id_as_str(rolled.species.id),
            (r_species * 1000.0).floor() as i64
        ),
        species_id: rolled.species.id,
        level: 1,
        xp: Some(0.0),
        hive_slot: Some(target_slot),
        gifted: if rolled.gifted { Some(true) } else { None },
    };

    let mut next_state = state.clone();
    next_state.honey -= cost;
    if let Some(idx) = replaced_idx {
        next_state.bees[idx] = new_bee.clone();
    } else {
        next_state.bees.push(new_bee.clone());
    }
    next_state.stats.upgrades_bought += 1;
    next_state.stats.eggs_hatched = Some(next_state.stats.eggs_hatched.unwrap_or(0) + 1);

    Ok(HatchEggResult {
        ok: true,
        reason: None,
        state: next_state,
        hatch_result: Some(EggHatchResult {
            egg_id,
            bee: new_bee,
            species: rolled.species,
            replaced_uid: clean_replace.map(str::to_string),
        }),
    })
}

/// Вылупление яйца из инвентаря без траты мёда (1:1 `hatchInventoryEgg`).
#[allow(clippy::too_many_arguments)]
pub fn hatch_inventory_egg(
    catalog: &GameCatalog,
    state: &GameSaveState,
    egg_id: EggId,
    replace_uid: Option<&str>,
    rng_rarity: Option<f64>,
    rng_species: Option<f64>,
    rng_gifted: Option<f64>,
    now_ms: u64,
    rng: &mut impl RngExt,
) -> CoreResult<HatchEggResult> {
    if get_item_count(catalog, state, ItemId::from(egg_id)) == 0 {
        return Ok(HatchEggResult {
            ok: false,
            reason: Some(HatchEggFailReason::NoEgg),
            state: state.clone(),
            hatch_result: None,
        });
    }
    let clean_replace = replace_uid.filter(|s| !s.is_empty());
    if clean_replace.is_none() && (state.bees.len() as u32) >= state.hive_slots {
        return Ok(HatchEggResult {
            ok: false,
            reason: Some(HatchEggFailReason::HiveFull),
            state: state.clone(),
            hatch_result: None,
        });
    }

    let consumed = consume_inventory_item(catalog, state, ItemId::from(egg_id), 1);
    if !consumed.ok {
        return Ok(HatchEggResult {
            ok: false,
            reason: Some(HatchEggFailReason::NoEgg),
            state: state.clone(),
            hatch_result: None,
        });
    }

    let r_rarity = rng_rarity.unwrap_or_else(|| rng.random::<f64>());
    let r_species = rng_species.unwrap_or_else(|| rng.random::<f64>());
    let r_gifted = rng_gifted.unwrap_or_else(|| rng.random::<f64>());
    let rolled = roll_bee_from_egg(catalog, egg_id, r_rarity, r_species, r_gifted)?;

    let mut next_state = consumed.state;
    let replaced_idx =
        clean_replace.and_then(|uid| next_state.bees.iter().position(|b| b.uid == uid));
    let target_slot = match replaced_idx {
        Some(idx) => get_effective_bee_slot(catalog, &next_state.bees[idx], idx),
        None => get_first_empty_hive_slot(catalog, &next_state.bees, next_state.hive_slots)
            .unwrap_or(next_state.bees.len() as u32),
    };

    let new_bee = OwnedBee {
        uid: format!(
            "bee-{now_ms}-{}-{}-{}",
            next_state.bees.len() + 1,
            bee_species_id_as_str(rolled.species.id),
            (r_species * 1000.0).floor() as i64
        ),
        species_id: rolled.species.id,
        level: 1,
        xp: Some(0.0),
        hive_slot: Some(target_slot),
        gifted: if rolled.gifted { Some(true) } else { None },
    };

    if let Some(idx) = replaced_idx {
        next_state.bees[idx] = new_bee.clone();
    } else {
        next_state.bees.push(new_bee.clone());
    }
    next_state.stats.eggs_hatched = Some(next_state.stats.eggs_hatched.unwrap_or(0) + 1);

    Ok(HatchEggResult {
        ok: true,
        reason: None,
        state: next_state,
        hatch_result: Some(EggHatchResult {
            egg_id,
            bee: new_bee,
            species: rolled.species,
            replaced_uid: clean_replace.map(str::to_string),
        }),
    })
}

/// Множитель силы способностей пчелы от её уровня (+8% за каждый уровень сверх 1-го).
pub fn get_bee_ability_power_multiplier(catalog: &GameCatalog, level: u32) -> f64 {
    let clamped = level.max(1).min(catalog.constants.max_bee_level);
    1.0 + ((clamped - 1) as f64) * 0.08
}

/// Множитель длительности баффов от жетонов пчелы в зависимости от уровня (+2% за уровень сверх 1-го).
pub fn get_bee_ability_duration_multiplier(catalog: &GameCatalog, level: u32) -> f64 {
    let clamped = level.max(1).min(catalog.constants.max_bee_level);
    1.0 + ((clamped - 1) as f64) * 0.02
}

/// Эффективный кулдаун способности пчелы с учётом уровня (-2.5% скорости перезарядки за уровень) и одарённости (1.15x).
pub fn get_bee_ability_cooldown_sec(
    catalog: &GameCatalog,
    base_cooldown: f64,
    level: u32,
    gifted: bool,
) -> f64 {
    let clamped = level.max(1).min(catalog.constants.max_bee_level);
    let level_factor = 1.0 + ((clamped - 1) as f64) * 0.025;
    let gifted_factor = if gifted { 1.15 } else { 1.0 };
    (base_cooldown / (level_factor * gifted_factor)).max(1.5)
}

#[derive(Debug, Clone, PartialEq)]
pub struct BeeIndexSpeciesEntry {
    pub species: BeeSpecies,
    pub owned_count: u32,
    pub gifted_count: u32,
    pub gifted_bonus_active: bool,
    pub is_duplicate_gifted: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BeeIndexSummary {
    pub total_species: usize,
    pub discovered_count: usize,
    pub gifted_unique_count: usize,
    pub duplicate_gifted_bees_count: u32,
    pub entries: Vec<BeeIndexSpeciesEntry>,
}

fn rarity_sort_rank(r: RarityTier) -> u8 {
    match r {
        RarityTier::Common => 0,
        RarityTier::Rare => 1,
        RarityTier::Epic => 2,
        RarityTier::Legendary => 3,
        RarityTier::Mythic => 4,
        RarityTier::Event => 5,
    }
}

/// Строит сводку «Индекса пчёл» по всем 25 видам каталога, с учётом дубликатов одарённости.
pub fn build_bee_index_summary(catalog: &GameCatalog, bees: &[OwnedBee]) -> BeeIndexSummary {
    let mut owned_map: BTreeMap<BeeSpeciesId, u32> = BTreeMap::new();
    let mut gifted_map: BTreeMap<BeeSpeciesId, u32> = BTreeMap::new();
    for bee in bees {
        *owned_map.entry(bee.species_id).or_insert(0) += 1;
        if bee.gifted.unwrap_or(false) {
            *gifted_map.entry(bee.species_id).or_insert(0) += 1;
        }
    }

    let mut entries: Vec<BeeIndexSpeciesEntry> = catalog
        .bees
        .bee_species_list
        .iter()
        .cloned()
        .map(|species| {
            let owned_count = owned_map.get(&species.id).copied().unwrap_or(0);
            let gifted_count = gifted_map.get(&species.id).copied().unwrap_or(0);
            BeeIndexSpeciesEntry {
                species,
                owned_count,
                gifted_count,
                gifted_bonus_active: gifted_count >= 1,
                is_duplicate_gifted: gifted_count >= 2,
            }
        })
        .collect();

    entries.sort_by_key(|e| rarity_sort_rank(e.species.rarity));

    let discovered_count = entries.iter().filter(|e| e.owned_count > 0).count();
    let gifted_unique_count = entries.iter().filter(|e| e.gifted_bonus_active).count();
    let duplicate_gifted_bees_count = entries
        .iter()
        .map(|e| e.gifted_count.saturating_sub(1))
        .sum();

    BeeIndexSummary {
        total_species: entries.len(),
        discovered_count,
        gifted_unique_count,
        duplicate_gifted_bees_count,
        entries,
    }
}

/// Требуемый XP для перехода с `level` на `level + 1` (усложнённая кривая, строго кратная 10).
pub fn get_bee_xp_for_next_level(catalog: &GameCatalog, level: u32) -> f64 {
    if level >= catalog.constants.max_bee_level {
        return f64::INFINITY;
    }
    let raw = js_round(50.0 * 1.48_f64.powf(level.saturating_sub(1) as f64));
    10.0_f64.max(js_round(raw / 10.0) * 10.0)
}

/// Сколько Treat нужно до следующего уровня пчелы (1:1 `getTreatsNeededForNextLevel`).
pub fn get_treats_needed_for_next_level(catalog: &GameCatalog, bee: &OwnedBee) -> u64 {
    if bee.level >= catalog.constants.max_bee_level {
        return 0;
    }
    let need_xp = get_bee_xp_for_next_level(catalog, bee.level);
    let rem_xp = (need_xp - bee.xp.unwrap_or(0.0)).max(0.0);
    ((rem_xp / catalog.constants.treat_xp_value).ceil().max(1.0)) as u64
}

/// Покупка пачки угощений за мёд (1:1 `buyTreatsPack`).
pub fn buy_treats_pack(
    catalog: &GameCatalog,
    state: &GameSaveState,
    amount: i64,
    custom_cost: Option<f64>,
) -> BeeStateMutationResult {
    let cost = custom_cost.unwrap_or_else(|| (amount as f64) * catalog.constants.treat_cost_honey);
    if amount <= 0 || state.honey < cost {
        return BeeStateMutationResult {
            ok: false,
            state: state.clone(),
        };
    }
    let mut next = add_inventory_item(catalog, state, ItemId::Treat, amount);
    next.honey = state.honey - cost;
    next.stats.upgrades_bought += 1;
    BeeStateMutationResult {
        ok: true,
        state: next,
    }
}

/// Покупка Star Treat за билеты (`buyStarTreat`).
pub fn buy_star_treat(catalog: &GameCatalog, state: &GameSaveState) -> BeeStateMutationResult {
    let cost = catalog.constants.star_treat_cost_tickets;
    if state.tickets < cost {
        return BeeStateMutationResult {
            ok: false,
            state: state.clone(),
        };
    }
    let mut next = add_inventory_item(catalog, state, ItemId::StarTreat, 1);
    next.tickets = state.tickets - cost;
    next.stats.upgrades_bought += 1;
    BeeStateMutationResult {
        ok: true,
        state: next,
    }
}

/// Кормит пчелу обычными угощениями, не тратя лишних при достижении `max_bee_level` (1:1 `feedBeeTreats`).
pub fn feed_bee_treats(
    catalog: &GameCatalog,
    state: &GameSaveState,
    bee_uid: &str,
    requested_treats: u64,
) -> FeedBeeTreatsResult {
    let max_level = catalog.constants.max_bee_level;
    let Some(target) = state.bees.iter().find(|b| b.uid == bee_uid) else {
        return FeedBeeTreatsResult {
            ok: false,
            treats_used: 0,
            levels_gained: 0,
            state: state.clone(),
        };
    };
    let available_treats = get_item_count(catalog, state, ItemId::Treat);
    if target.level >= max_level || available_treats == 0 || requested_treats == 0 {
        return FeedBeeTreatsResult {
            ok: false,
            treats_used: 0,
            levels_gained: 0,
            state: state.clone(),
        };
    }

    let target_start_level = target.level;
    let max_spend = available_treats.min(requested_treats);
    let mut cur_level = target.level;
    let mut cur_xp = target.xp.unwrap_or(0.0);
    let mut spent = 0u64;

    while spent < max_spend && cur_level < max_level {
        spent += 1;
        cur_xp += catalog.constants.treat_xp_value;
        while cur_level < max_level {
            let req = get_bee_xp_for_next_level(catalog, cur_level);
            if cur_xp >= req {
                cur_xp -= req;
                cur_level += 1;
            } else {
                break;
            }
        }
        if cur_level >= max_level {
            cur_xp = 0.0;
            break;
        }
    }

    if spent == 0 {
        return FeedBeeTreatsResult {
            ok: false,
            treats_used: 0,
            levels_gained: 0,
            state: state.clone(),
        };
    }

    let consumed = consume_inventory_item(catalog, state, ItemId::Treat, spent as i64);
    if !consumed.ok {
        return FeedBeeTreatsResult {
            ok: false,
            treats_used: 0,
            levels_gained: 0,
            state: state.clone(),
        };
    }

    let mut next_state = consumed.state;
    for b in &mut next_state.bees {
        if b.uid == bee_uid {
            b.level = cur_level;
            b.xp = Some(cur_xp);
        }
    }
    next_state.stats.treats_fed = Some(next_state.stats.treats_fed.unwrap_or(0) + spent);

    FeedBeeTreatsResult {
        ok: true,
        treats_used: spent,
        levels_gained: cur_level.saturating_sub(target_start_level),
        state: next_state,
    }
}

/// Максимальное число угощений, доступное к покупке за текущий мёд игрока.
pub fn get_max_affordable_treats(catalog: &GameCatalog, state: &GameSaveState) -> u64 {
    let unit_cost = catalog.constants.treat_cost_honey.max(1.0);
    (state.honey / unit_cost).floor().max(0.0) as u64
}

fn simulate_uniform_leveling(
    catalog: &GameCatalog,
    bees: &[OwnedBee],
    plus_one: bool,
    budget: Option<u64>,
) -> (u32, u32, usize, u64, u32, Vec<OwnedBee>) {
    let max_level = catalog.constants.max_bee_level;
    let highest_level = bees
        .iter()
        .map(|b| b.level.min(max_level))
        .max()
        .unwrap_or(1);
    let target_level = if plus_one {
        highest_level.saturating_add(1).min(max_level)
    } else {
        highest_level
    };
    let bees_affected = bees.iter().filter(|b| b.level < target_level).count();
    if bees_affected == 0 {
        return (highest_level, target_level, 0, 0, 0, bees.to_vec());
    }

    let mut working = bees.to_vec();
    let mut remaining = budget.unwrap_or(u64::MAX);
    let mut spent: u64 = 0;

    while remaining > 0 {
        let mut best_idx: Option<usize> = None;
        let mut best_lvl = u32::MAX;
        let mut best_xp = f64::NEG_INFINITY;
        for (idx, bee) in working.iter().enumerate() {
            if bee.level >= target_level {
                continue;
            }
            let cur_xp = bee.xp.unwrap_or(0.0);
            if bee.level < best_lvl || (bee.level == best_lvl && cur_xp > best_xp) {
                best_lvl = bee.level;
                best_xp = cur_xp;
                best_idx = Some(idx);
            }
        }
        let Some(idx) = best_idx else {
            break;
        };

        let need_next = get_treats_needed_for_next_level(catalog, &working[idx]).max(1);
        let give = remaining.min(need_next);
        let prev_lvl = working[idx].level;
        let mut updated = add_xp_to_bee(
            catalog,
            &working[idx],
            (give as f64) * catalog.constants.treat_xp_value,
        );
        if updated.level == prev_lvl && give == need_next {
            updated.level = (prev_lvl + 1).min(max_level);
            updated.xp = Some(0.0);
        }
        working[idx] = updated;
        spent = spent.saturating_add(give);
        remaining = remaining.saturating_sub(give);
    }

    let levels_gained: u32 = working
        .iter()
        .zip(bees.iter())
        .map(|(after, before)| after.level.saturating_sub(before.level))
        .sum();

    (
        highest_level,
        target_level,
        bees_affected,
        spent,
        levels_gained,
        working,
    )
}

/// Подсчитывает, сколько угощений потребуется для равномерной прокачки всех пчёл
/// до уровня самой высокой пчелы (или +1 уровень при `plus_one = true`).
pub fn get_uniform_bee_level_preview(
    catalog: &GameCatalog,
    state: &GameSaveState,
    plus_one: bool,
) -> UniformLevelPreview {
    let (highest_level, target_level, bees_affected, treats_needed, _, _) =
        simulate_uniform_leveling(catalog, &state.bees, plus_one, None);
    UniformLevelPreview {
        highest_level,
        target_level,
        treats_needed,
        bees_affected,
    }
}

/// Равномерно прокачивает всех пчёл за имеющиеся триты: всегда сначала самых отстающих по уровню
/// (до `highest_level`, либо до `highest_level + 1` при `plus_one = true`).
pub fn level_all_bees_uniformly(
    catalog: &GameCatalog,
    state: &GameSaveState,
    plus_one: bool,
) -> UniformLevelBeesResult {
    let available = get_item_count(catalog, state, ItemId::Treat);
    let (highest_level, target_level, bees_affected, treats_used, levels_gained, updated_bees) =
        simulate_uniform_leveling(catalog, &state.bees, plus_one, Some(available));

    if available == 0 || bees_affected == 0 || treats_used == 0 {
        return UniformLevelBeesResult {
            ok: false,
            highest_level,
            target_level,
            treats_used: 0,
            levels_gained: 0,
            state: state.clone(),
        };
    }

    let consumed = consume_inventory_item(catalog, state, ItemId::Treat, treats_used as i64);
    if !consumed.ok {
        return UniformLevelBeesResult {
            ok: false,
            highest_level,
            target_level,
            treats_used: 0,
            levels_gained: 0,
            state: state.clone(),
        };
    }

    let mut next_state = consumed.state;
    next_state.bees = updated_bees;
    next_state.stats.treats_fed = Some(next_state.stats.treats_fed.unwrap_or(0) + treats_used);

    UniformLevelBeesResult {
        ok: true,
        highest_level,
        target_level,
        treats_used,
        levels_gained,
        state: next_state,
    }
}

/// Делает пчелу одарённой с помощью Star Treat (1:1 `giveBeeStarTreat`).
pub fn give_bee_star_treat(
    catalog: &GameCatalog,
    state: &GameSaveState,
    bee_uid: &str,
) -> BeeStateMutationResult {
    if get_item_count(catalog, state, ItemId::StarTreat) == 0 {
        return BeeStateMutationResult {
            ok: false,
            state: state.clone(),
        };
    }
    let Some(target) = state.bees.iter().find(|b| b.uid == bee_uid) else {
        return BeeStateMutationResult {
            ok: false,
            state: state.clone(),
        };
    };
    if target.gifted.unwrap_or(false) {
        return BeeStateMutationResult {
            ok: false,
            state: state.clone(),
        };
    }
    let consumed = consume_inventory_item(catalog, state, ItemId::StarTreat, 1);
    if !consumed.ok {
        return BeeStateMutationResult {
            ok: false,
            state: state.clone(),
        };
    }
    let mut next_state = consumed.state;
    for b in &mut next_state.bees {
        if b.uid == bee_uid {
            b.gifted = Some(true);
        }
    }
    BeeStateMutationResult {
        ok: true,
        state: next_state,
    }
}

fn add_xp_to_bee(catalog: &GameCatalog, bee: &OwnedBee, gained_xp: f64) -> OwnedBee {
    let max_level = catalog.constants.max_bee_level;
    if bee.level >= max_level || gained_xp <= 0.0 {
        return bee.clone();
    }
    let mut cur_level = bee.level;
    let mut cur_xp = bee.xp.unwrap_or(0.0) + gained_xp;
    while cur_level < max_level {
        let req = get_bee_xp_for_next_level(catalog, cur_level);
        if cur_xp >= req {
            cur_xp -= req;
            cur_level += 1;
        } else {
            break;
        }
    }
    if cur_level >= max_level {
        cur_xp = 0.0;
    }
    let mut out = bee.clone();
    out.level = cur_level;
    out.xp = Some(cur_xp);
    out
}

fn roll_weighted_rarity(
    weights: &std::collections::BTreeMap<EggRarityTier, f64>,
    rng_val: f64,
) -> EggRarityTier {
    let total: f64 = EGG_RARITY_TIERS
        .iter()
        .map(|t| weights.get(t).copied().unwrap_or(0.0))
        .sum();
    if total <= 0.0 {
        return EggRarityTier::Rare;
    }
    let mut cursor = rng_val.min(0.999999).max(0.0) * total;
    for &t in &EGG_RARITY_TIERS {
        let weight = weights.get(&t).copied().unwrap_or(0.0);
        cursor -= weight;
        if cursor <= 0.0 && weight > 0.0 {
            return t;
        }
    }
    for &t in EGG_RARITY_TIERS.iter().rev() {
        if weights.get(&t).copied().unwrap_or(0.0) > 0.0 {
            return t;
        }
    }
    EggRarityTier::Rare
}

fn jelly_kind_to_item_id(kind: JellyKind) -> ItemId {
    match kind {
        JellyKind::RoyalJelly => ItemId::RoyalJelly,
        JellyKind::StarJelly => ItemId::StarJelly,
    }
}

fn transform_bee_with_jelly_with_values(
    catalog: &GameCatalog,
    state: &GameSaveState,
    bee_uid: &str,
    jelly_id: JellyKind,
    r_rarity: f64,
    r_species: f64,
    r_gifted: f64,
) -> CoreResult<JellyTransformResult> {
    let Some(target) = state.bees.iter().find(|b| b.uid == bee_uid) else {
        return Ok(JellyTransformResult {
            ok: false,
            reason: Some(JellyTransformFailReason::NoBee),
            state: state.clone(),
            new_species: None,
            became_gifted: None,
        });
    };
    if catalog
        .bee_species
        .get(&target.species_id)
        .is_some_and(|sp| sp.rarity == RarityTier::Event)
    {
        return Ok(JellyTransformResult {
            ok: false,
            reason: Some(JellyTransformFailReason::IsEventBee),
            state: state.clone(),
            new_species: None,
            became_gifted: None,
        });
    }
    let item_id = jelly_kind_to_item_id(jelly_id);
    if get_item_count(catalog, state, item_id) == 0 {
        return Ok(JellyTransformResult {
            ok: false,
            reason: Some(JellyTransformFailReason::NoItem),
            state: state.clone(),
            new_species: None,
            became_gifted: None,
        });
    }

    let target_species_id = target.species_id;
    let consumed = consume_inventory_item(catalog, state, item_id, 1);
    if !consumed.ok {
        return Ok(JellyTransformResult {
            ok: false,
            reason: Some(JellyTransformFailReason::NoItem),
            state: state.clone(),
            new_species: None,
            became_gifted: None,
        });
    }

    let cfg = catalog
        .events
        .jelly_transform_config
        .get(&jelly_id)
        .ok_or_else(|| CoreError::InvalidState(format!("missing jelly config: {jelly_id:?}")))?;

    let rarity = RarityTier::from(roll_weighted_rarity(&cfg.rarity_weights, r_rarity));
    let raw_pool: Vec<&BeeSpecies> = catalog
        .regular_bee_species_list
        .iter()
        .filter(|s| s.rarity == rarity)
        .collect();
    let filtered_pool: Vec<&BeeSpecies> = raw_pool
        .iter()
        .copied()
        .filter(|s| s.id != target_species_id)
        .collect();
    let pool: Vec<&BeeSpecies> = if !filtered_pool.is_empty() {
        filtered_pool
    } else if !raw_pool.is_empty() {
        raw_pool
    } else {
        catalog
            .regular_bee_species_list
            .iter()
            .filter(|s| s.id != target_species_id)
            .collect()
    };

    let new_species = if pool.is_empty() {
        catalog
            .bees
            .bee_species_list
            .first()
            .cloned()
            .ok_or_else(|| CoreError::InvalidState("bee_species_list is empty".to_string()))?
    } else {
        let clamped = r_species.min(0.999999).max(0.0);
        let idx = (pool.len() - 1).min((clamped * (pool.len() as f64)).floor() as usize);
        pool[idx].clone()
    };
    let became_gifted = cfg.guaranteed_gifted || r_gifted < cfg.gifted_chance;

    let mut next_state = consumed.state;
    for (idx, b) in next_state.bees.iter_mut().enumerate() {
        if b.uid != bee_uid {
            continue;
        }
        // TS-QUIRK: трансформация через Royal Jelly сбрасывает прежний gifted, если не выпал заново.
        *b = OwnedBee {
            uid: b.uid.clone(),
            species_id: new_species.id,
            level: b.level,
            xp: Some(b.xp.unwrap_or(0.0)),
            hive_slot: Some(get_effective_bee_slot(catalog, b, idx)),
            gifted: if became_gifted { Some(true) } else { None },
        };
    }

    Ok(JellyTransformResult {
        ok: true,
        reason: None,
        state: next_state,
        new_species: Some(new_species),
        became_gifted: Some(became_gifted),
    })
}

/// Трансформация обычной пчелы желе (`royal_jelly` / `star_jelly`) с сохранением уровня и мутации (1:1 `transformBeeWithJelly`).
#[allow(clippy::too_many_arguments)]
pub fn transform_bee_with_jelly(
    catalog: &GameCatalog,
    state: &GameSaveState,
    bee_uid: &str,
    jelly_id: JellyKind,
    rng_rarity: Option<f64>,
    rng_species: Option<f64>,
    rng_gifted: Option<f64>,
    rng: &mut impl RngExt,
) -> CoreResult<JellyTransformResult> {
    let r_rarity = rng_rarity.unwrap_or_else(|| rng.random::<f64>());
    let r_species = rng_species.unwrap_or_else(|| rng.random::<f64>());
    let r_gifted = rng_gifted.unwrap_or_else(|| rng.random::<f64>());
    transform_bee_with_jelly_with_values(
        catalog, state, bee_uid, jelly_id, r_rarity, r_species, r_gifted,
    )
}

fn matches_auto_jelly_target(
    species: &BeeSpecies,
    became_gifted: bool,
    target: AutoJellyTarget,
    require_gifted: bool,
) -> bool {
    if require_gifted && !became_gifted {
        return false;
    }
    match target {
        AutoJellyTarget::Preset(AutoJellyPreset::Gifted) => became_gifted,
        AutoJellyTarget::Preset(AutoJellyPreset::EpicPlus) => matches!(
            species.rarity,
            RarityTier::Epic | RarityTier::Legendary | RarityTier::Mythic
        ),
        AutoJellyTarget::Preset(AutoJellyPreset::LegendaryPlus) => {
            species.rarity == RarityTier::Legendary || species.rarity == RarityTier::Mythic
        }
        AutoJellyTarget::Preset(AutoJellyPreset::GiftedLegendaryPlus) => {
            became_gifted
                && (species.rarity == RarityTier::Legendary
                    || species.rarity == RarityTier::Mythic)
        }
        AutoJellyTarget::Preset(AutoJellyPreset::Mythic) => species.rarity == RarityTier::Mythic,
        AutoJellyTarget::Preset(AutoJellyPreset::GiftedOrMythic) => {
            became_gifted || species.rarity == RarityTier::Mythic
        }
        AutoJellyTarget::Species(id) => species.id == id,
    }
}

/// Авто-подбор цели с явным сэмплером `[0, 1)` и дополнительным фильтром одарённости.
#[allow(clippy::too_many_arguments)]
pub fn auto_transform_bee_with_jelly_opts_with_sampler<F>(
    catalog: &GameCatalog,
    state: &GameSaveState,
    bee_uid: &str,
    jelly_id: JellyKind,
    target: AutoJellyTarget,
    require_gifted: bool,
    max_attempts: u64,
    mut rng_fn: F,
) -> CoreResult<AutoJellyResult>
where
    F: FnMut() -> f64,
{
    let Some(initial_bee) = state.bees.iter().find(|b| b.uid == bee_uid) else {
        return Ok(AutoJellyResult {
            ok: false,
            reason: Some(AutoJellyFailReason::NoBee),
            matched: false,
            attempts: 0,
            final_species: None,
            became_gifted: None,
            rarity_counts: BTreeMap::new(),
            gifted_rolls: 0,
            roll_history: Vec::new(),
            state: state.clone(),
        });
    };
    if catalog
        .bee_species
        .get(&initial_bee.species_id)
        .is_some_and(|sp| sp.rarity == RarityTier::Event)
    {
        return Ok(AutoJellyResult {
            ok: false,
            reason: Some(AutoJellyFailReason::IsEventBee),
            matched: false,
            attempts: 0,
            final_species: None,
            became_gifted: None,
            rarity_counts: BTreeMap::new(),
            gifted_rolls: 0,
            roll_history: Vec::new(),
            state: state.clone(),
        });
    }
    if let AutoJellyTarget::Species(species_id) = target {
        let valid = catalog
            .bee_species
            .get(&species_id)
            .is_some_and(|sp| sp.rarity != RarityTier::Event);
        if !valid {
            return Ok(AutoJellyResult {
                ok: false,
                reason: Some(AutoJellyFailReason::InvalidTarget),
                matched: false,
                attempts: 0,
                final_species: None,
                became_gifted: None,
                rarity_counts: BTreeMap::new(),
                gifted_rolls: 0,
                roll_history: Vec::new(),
                state: state.clone(),
            });
        }
    }

    let available = get_item_count(catalog, state, jelly_kind_to_item_id(jelly_id));
    if available == 0 {
        return Ok(AutoJellyResult {
            ok: false,
            reason: Some(AutoJellyFailReason::NoItem),
            matched: false,
            attempts: 0,
            final_species: None,
            became_gifted: None,
            rarity_counts: BTreeMap::new(),
            gifted_rolls: 0,
            roll_history: Vec::new(),
            state: state.clone(),
        });
    }

    let budget = available.min(max_attempts).max(1);
    let mut cur_state = state.clone();
    let mut attempts = 0u32;
    let mut matched = false;
    let mut final_species: Option<BeeSpecies> = None;
    let mut became_gifted = false;
    let mut rarity_counts: BTreeMap<RarityTier, u32> = BTreeMap::new();
    let mut gifted_rolls = 0u32;
    let mut roll_history: Vec<AutoJellyRollEntry> = Vec::new();

    for _ in 0..budget {
        let r1 = rng_fn();
        let r2 = rng_fn();
        let r3 = rng_fn();
        let step = transform_bee_with_jelly_with_values(
            catalog, &cur_state, bee_uid, jelly_id, r1, r2, r3,
        )?;
        let Some(sp) = step.new_species else {
            break;
        };
        if !step.ok {
            break;
        }
        cur_state = step.state;
        attempts += 1;
        became_gifted = step.became_gifted.unwrap_or(false);
        *rarity_counts.entry(sp.rarity).or_insert(0) += 1;
        if became_gifted {
            gifted_rolls += 1;
        }
        if roll_history.len() >= 10 {
            roll_history.remove(0);
        }
        roll_history.push(AutoJellyRollEntry {
            attempt: attempts,
            species_id: sp.id,
            species_name: sp.name.clone(),
            rarity: sp.rarity,
            gifted: became_gifted,
        });
        let hit = matches_auto_jelly_target(&sp, became_gifted, target, require_gifted);
        final_species = Some(sp);
        if hit {
            matched = true;
            break;
        }
    }

    Ok(AutoJellyResult {
        ok: attempts > 0,
        reason: None,
        matched,
        attempts,
        final_species,
        became_gifted: Some(became_gifted),
        rarity_counts,
        gifted_rolls,
        roll_history,
        state: cur_state,
    })
}

/// Авто-подбор цели с явным сэмплером `[0, 1)` (для детерминированных тестов 1:1 `autoTransformBeeWithJelly`).
pub fn auto_transform_bee_with_jelly_with_sampler<F>(
    catalog: &GameCatalog,
    state: &GameSaveState,
    bee_uid: &str,
    jelly_id: JellyKind,
    target: AutoJellyTarget,
    max_attempts: u64,
    rng_fn: F,
) -> CoreResult<AutoJellyResult>
where
    F: FnMut() -> f64,
{
    auto_transform_bee_with_jelly_opts_with_sampler(
        catalog,
        state,
        bee_uid,
        jelly_id,
        target,
        false,
        max_attempts,
        rng_fn,
    )
}

/// Авто-ролл желе до достижения цели `AutoJellyTarget` и опционального требования одарённости.
pub fn auto_transform_bee_with_jelly_opts(
    catalog: &GameCatalog,
    state: &GameSaveState,
    bee_uid: &str,
    jelly_id: JellyKind,
    target: AutoJellyTarget,
    require_gifted: bool,
    max_attempts: u64,
    rng: &mut impl RngExt,
) -> CoreResult<AutoJellyResult> {
    auto_transform_bee_with_jelly_opts_with_sampler(
        catalog,
        state,
        bee_uid,
        jelly_id,
        target,
        require_gifted,
        max_attempts,
        || rng.random::<f64>(),
    )
}

/// Авто-ролл желе до достижения цели `AutoJellyTarget` (1:1 `autoTransformBeeWithJelly`).
pub fn auto_transform_bee_with_jelly(
    catalog: &GameCatalog,
    state: &GameSaveState,
    bee_uid: &str,
    jelly_id: JellyKind,
    target: AutoJellyTarget,
    max_attempts: u64,
    rng: &mut impl RngExt,
) -> CoreResult<AutoJellyResult> {
    auto_transform_bee_with_jelly_opts(
        catalog,
        state,
        bee_uid,
        jelly_id,
        target,
        false,
        max_attempts,
        rng,
    )
}

/// Меняет двух пчёл местами в массиве `state.bees` (1:1 `swapHiveBees`).
pub fn swap_hive_bees(state: &GameSaveState, uid_a: &str, uid_b: &str) -> BeeStateMutationResult {
    if uid_a == uid_b {
        return BeeStateMutationResult {
            ok: false,
            state: state.clone(),
        };
    }
    let Some(idx_a) = state.bees.iter().position(|b| b.uid == uid_a) else {
        return BeeStateMutationResult {
            ok: false,
            state: state.clone(),
        };
    };
    let Some(idx_b) = state.bees.iter().position(|b| b.uid == uid_b) else {
        return BeeStateMutationResult {
            ok: false,
            state: state.clone(),
        };
    };
    let mut next_state = state.clone();
    next_state.bees.swap(idx_a, idx_b);
    BeeStateMutationResult {
        ok: true,
        state: next_state,
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use rand::SeedableRng;
    use rand_chacha::ChaCha8Rng;

    use super::*;
    use crate::catalog::global_catalog;
    use crate::systems::items::{create_initial_consumable_items, create_initial_inventory};
    use crate::types::{BackpackId, FieldId, GameStats, PollenByColor, ToolId};

    fn make_initial_test_state() -> GameSaveState {
        GameSaveState {
            save_version: 10,
            last_saved_at_ms: Some(100_000),
            honey: 0.0,
            pollen: 0.0,
            tickets: 0.0,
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
        }
    }

    #[test]
    fn bee_flower_color_multiplier_matches_ts() {
        let cat = global_catalog().expect("catalog");
        let rad = cat.bee_species_by_id(BeeSpeciesId::Rad).expect("rad");
        let cool = cat.bee_species_by_id(BeeSpeciesId::Cool).expect("cool");
        let stubborn = cat
            .bee_species_by_id(BeeSpeciesId::Stubborn)
            .expect("stubborn");
        let basic = cat.bee_species_by_id(BeeSpeciesId::Basic).expect("basic");

        assert_eq!(get_bee_flower_color_multiplier(rad.color, PollenColor::Red), 1.5);
        assert_eq!(get_bee_flower_color_multiplier(rad.color, PollenColor::Blue), 1.0);
        assert_eq!(
            get_bee_flower_color_multiplier(cool.color, PollenColor::Blue),
            1.5
        );
        assert_eq!(
            get_bee_flower_color_multiplier(stubborn.color, PollenColor::White),
            1.5
        );
        assert_eq!(
            get_bee_flower_color_multiplier(basic.color, PollenColor::Red),
            1.0
        );
    }

    #[test]
    fn five_egg_types_roll_rarities_scale_price_and_respect_10_to_100_hive_slots() {
        let cat = global_catalog().expect("catalog");
        let mut rng = ChaCha8Rng::seed_from_u64(7);

        assert_eq!(cat.bees.eggs.len(), 5);
        assert_eq!(
            roll_bee_from_egg(cat, EggId::MythicEgg, 0.5, 0.2, 0.99)
                .expect("mythic")
                .species
                .rarity,
            RarityTier::Mythic
        );
        assert_eq!(
            roll_bee_from_egg(cat, EggId::DiamondEgg, 0.5, 0.1, 0.99)
                .expect("diamond")
                .species
                .rarity,
            RarityTier::Legendary
        );
        assert_eq!(
            roll_bee_from_egg(cat, EggId::SilverEgg, 0.1, 0.1, 0.99)
                .expect("silver")
                .species
                .rarity,
            RarityTier::Rare
        );
        assert!(
            roll_bee_from_egg(cat, EggId::BasicEgg, 0.1, 0.1, 0.001)
                .expect("basic")
                .gifted
        );

        let mut s = make_initial_test_state();
        s.honey = 1_000_000.0;
        assert_eq!(s.hive_slots, cat.constants.initial_hive_slots);
        assert_eq!(cat.constants.initial_hive_slots, 10);
        let p1 = get_egg_price(cat, &s, EggId::BasicEgg);

        for _ in 0..(cat.constants.initial_hive_slots - 1) {
            let res = buy_and_hatch_egg(
                cat,
                &s,
                EggId::BasicEgg,
                None,
                Some(0.2),
                Some(0.0),
                Some(0.99),
                100_000,
                &mut rng,
            )
            .expect("hatch");
            assert!(res.ok);
            assert!(res.hatch_result.is_some());
            s = res.state;
        }
        assert_eq!(s.bees.len(), 10);
        assert!(get_egg_price(cat, &s, EggId::BasicEgg) > p1);

        let blocked = buy_and_hatch_egg(
            cat,
            &s,
            EggId::BasicEgg,
            None,
            None,
            None,
            None,
            100_000,
            &mut rng,
        )
        .expect("blocked");
        assert!(!blocked.ok);
        assert_eq!(blocked.reason, Some(HatchEggFailReason::HiveFull));

        let slot_cost = get_hive_slot_cost(cat, s.hive_slots);
        assert!(slot_cost > 0.0);
        let slot_res = buy_hive_slot(cat, &s);
        assert!(slot_res.ok);
        assert_eq!(slot_res.state.hive_slots, 11);
        s = slot_res.state;

        let shop_silver_blocked = buy_and_hatch_egg(
            cat,
            &s,
            EggId::SilverEgg,
            None,
            Some(0.1),
            Some(0.2),
            Some(0.99),
            100_000,
            &mut rng,
        )
        .expect("silver_blocked");
        assert!(!shop_silver_blocked.ok);
        assert_eq!(
            shop_silver_blocked.reason,
            Some(HatchEggFailReason::NotPurchasable)
        );

        let res11 = buy_and_hatch_egg(
            cat,
            &s,
            EggId::BasicEgg,
            None,
            Some(0.1),
            Some(0.2),
            Some(0.99),
            100_000,
            &mut rng,
        )
        .expect("res11");
        assert!(res11.ok);
        assert_eq!(res11.state.bees.len(), 11);

        let inv_silver_state = add_inventory_item(cat, &res11.state, ItemId::SilverEgg, 1);
        let slot12_state = buy_hive_slot(cat, &inv_silver_state).state;
        let hatched_silver = hatch_inventory_egg(
            cat,
            &slot12_state,
            EggId::SilverEgg,
            None,
            Some(0.1),
            Some(0.2),
            Some(0.99),
            100_000,
            &mut rng,
        )
        .expect("hatched_silver");
        assert!(hatched_silver.ok);
        assert_eq!(hatched_silver.state.bees.len(), 12);

        let mut cap_check_state = make_initial_test_state();
        cap_check_state.bees = (0..60)
            .map(|i| OwnedBee {
                uid: format!("cap-{i}"),
                species_id: BeeSpeciesId::Basic,
                level: 1,
                xp: Some(0.0),
                hive_slot: Some(i),
                gifted: None,
            })
            .collect();
        assert_eq!(
            get_egg_price(cat, &cap_check_state, EggId::BasicEgg),
            10_000_000.0
        );

        assert_eq!(cat.constants.max_hive_slots, 60);
        let mut max_state = s.clone();
        max_state.hive_slots = cat.constants.max_hive_slots;
        assert!(!buy_hive_slot(cat, &max_state).ok);
    }

    #[test]
    fn treats_level_bees_from_1_to_25_and_star_treats_grant_gifted_glow_and_bonus() {
        let cat = global_catalog().expect("catalog");
        for lvl in 1..cat.constants.max_bee_level {
            let xp = get_bee_xp_for_next_level(cat, lvl);
            assert_eq!((xp as u64) % 10, 0, "level {lvl} XP must be divisible by 10");
        }
        let mut s = make_initial_test_state();
        s.honey = 500_000.0;
        s.tickets = 500.0;
        let uid = s.bees[0].uid.clone();

        let pack_res = buy_treats_pack(cat, &s, 5000, None);
        assert!(pack_res.ok);
        s = pack_res.state;

        let feed1 = feed_bee_treats(cat, &s, &uid, 10);
        assert!(feed1.ok);
        assert!(feed1.state.bees[0].level >= 2);
        s = feed1.state;

        let big_pack = buy_treats_pack(cat, &s, 500_000, Some(100.0));
        s = big_pack.state;
        let feed_max = feed_bee_treats(cat, &s, &uid, 500_000);
        assert!(feed_max.ok);
        assert_eq!(feed_max.state.bees[0].level, cat.constants.max_bee_level);
        assert!(feed_max.treats_used < 500_000);

        let base_pow = get_bee_power_multiplier(cat, &feed_max.state.bees[0], None);
        let star_res = buy_star_treat(cat, &feed_max.state);
        assert!(star_res.ok);
        assert_eq!(
            star_res.state.tickets,
            feed_max.state.tickets - cat.constants.star_treat_cost_tickets
        );
        let gifted_res = give_bee_star_treat(cat, &star_res.state, &uid);
        assert!(gifted_res.ok);
        assert_eq!(gifted_res.state.bees[0].gifted, Some(true));
        let gifted_pow = get_bee_power_multiplier(cat, &gifted_res.state.bees[0], None);
        assert!((gifted_pow / base_pow - 1.5).abs() < 1e-9);
    }

    #[test]
    fn uniform_bee_leveling_brings_swarm_to_highest_and_plus_one_evenly() {
        let cat = global_catalog().expect("catalog");
        let mut s = make_initial_test_state();
        s.bees = vec![
            OwnedBee {
                uid: "u-1".to_string(),
                species_id: BeeSpeciesId::Basic,
                level: 1,
                xp: Some(0.0),
                hive_slot: Some(0),
                gifted: None,
            },
            OwnedBee {
                uid: "u-2".to_string(),
                species_id: BeeSpeciesId::Cool,
                level: 2,
                xp: Some(0.0),
                hive_slot: Some(1),
                gifted: None,
            },
            OwnedBee {
                uid: "u-3".to_string(),
                species_id: BeeSpeciesId::Rad,
                level: 3,
                xp: Some(0.0),
                hive_slot: Some(2),
                gifted: None,
            },
        ];

        // Level 1 -> 2 = 50 XP (5 treats), Level 2 -> 3 = 70 XP (7 treats).
        // u-1 needs 5+7 = 12 treats; u-2 needs 7 treats -> total 19 treats to reach highest=3.
        let prev_max = get_uniform_bee_level_preview(cat, &s, false);
        assert_eq!(prev_max.highest_level, 3);
        assert_eq!(prev_max.target_level, 3);
        assert_eq!(prev_max.bees_affected, 2);
        assert_eq!(prev_max.treats_needed, 19);

        // Partial treats (6): u-1 goes 1 -> 2 (5 treats), then both u-1 and u-2 are Lvl 2,
        // remaining 1 treat gives 10 XP to u-1 (still highest=3 unaffected).
        s = add_inventory_item(cat, &s, ItemId::Treat, 6);
        let partial = level_all_bees_uniformly(cat, &s, false);
        assert!(partial.ok);
        assert_eq!(partial.treats_used, 6);
        assert_eq!(partial.state.bees[0].level, 2);
        assert_eq!(get_item_count(cat, &partial.state, ItemId::Treat), 0);

        // Add remaining 13 treats -> all reach level 3.
        let s2 = add_inventory_item(cat, &partial.state, ItemId::Treat, 100);
        let leveled = level_all_bees_uniformly(cat, &s2, false);
        assert!(leveled.ok);
        assert_eq!(leveled.treats_used, 13);
        assert!(leveled.state.bees.iter().all(|b| b.level == 3));

        // Now all are level 3: to-highest preview is 0, while plus_one targets level 4.
        assert_eq!(
            get_uniform_bee_level_preview(cat, &leveled.state, false).treats_needed,
            0
        );
        let prev_plus = get_uniform_bee_level_preview(cat, &leveled.state, true);
        assert_eq!(prev_plus.target_level, 4);
        assert_eq!(prev_plus.bees_affected, 3);
        assert!(prev_plus.treats_needed > 0);

        let plus_res = level_all_bees_uniformly(cat, &leveled.state, true);
        assert!(plus_res.ok);
        assert_eq!(plus_res.treats_used, prev_plus.treats_needed);
        assert!(plus_res.state.bees.iter().all(|b| b.level == 4));
    }

    #[test]
    fn bee_index_tracks_gifted_duplicates_and_level_scales_abilities() {
        let cat = global_catalog().expect("catalog");
        let bees = vec![
            OwnedBee {
                uid: "b1".to_string(),
                species_id: BeeSpeciesId::Basic,
                level: 1,
                xp: Some(0.0),
                hive_slot: Some(0),
                gifted: Some(true),
            },
            OwnedBee {
                uid: "b2".to_string(),
                species_id: BeeSpeciesId::Basic,
                level: 10,
                xp: Some(0.0),
                hive_slot: Some(1),
                gifted: Some(true),
            },
            OwnedBee {
                uid: "b3".to_string(),
                species_id: BeeSpeciesId::Tabby,
                level: 12,
                xp: Some(0.0),
                hive_slot: Some(2),
                gifted: Some(false),
            },
        ];

        let summary = build_bee_index_summary(cat, &bees);
        assert_eq!(summary.total_species, 25);
        assert_eq!(summary.discovered_count, 2);
        assert_eq!(summary.gifted_unique_count, 1);
        assert_eq!(summary.duplicate_gifted_bees_count, 1);

        let basic_entry = summary
            .entries
            .iter()
            .find(|e| e.species.id == BeeSpeciesId::Basic)
            .expect("basic in index");
        assert_eq!(basic_entry.owned_count, 2);
        assert_eq!(basic_entry.gifted_count, 2);
        assert!(basic_entry.gifted_bonus_active);
        assert!(basic_entry.is_duplicate_gifted);

        let bonuses = get_gifted_bonuses(&bees);
        assert_eq!(bonuses.unique_gifted_species_count, 1);
        assert!((bonuses.pollen_bonus - 0.2).abs() < 1e-9);

        assert!(
            get_bee_ability_power_multiplier(cat, 10) > get_bee_ability_power_multiplier(cat, 1)
        );
        assert!(
            get_bee_ability_duration_multiplier(cat, 10)
                > get_bee_ability_duration_multiplier(cat, 1)
        );
        assert!(
            get_bee_ability_cooldown_sec(cat, 11.0, 10, false)
                < get_bee_ability_cooldown_sec(cat, 11.0, 1, false)
        );
    }

    #[test]
    fn phase_0_gifted_bonuses_cover_all_18_species_and_do_not_stack_duplicates() {
        let cat = global_catalog().expect("catalog");
        assert_eq!(cat.regular_bee_species_list.len(), 18);

        let non_gifted: Vec<OwnedBee> = cat
            .regular_bee_species_list
            .iter()
            .enumerate()
            .map(|(i, sp)| OwnedBee {
                uid: format!("ng-{i}"),
                species_id: sp.id,
                level: 3,
                xp: None,
                hive_slot: None,
                gifted: Some(false),
            })
            .collect();
        let none_summary = get_gifted_bonuses(&non_gifted);
        assert_eq!(none_summary.unique_gifted_species_count, 0);
        assert_eq!(none_summary.pollen_bonus, 0.0);
        assert_eq!(none_summary.capacity_bonus, 0.0);

        for sp in &cat.regular_bee_species_list {
            let single = vec![OwnedBee {
                uid: format!("g-{}", bee_species_id_as_str(sp.id)),
                species_id: sp.id,
                level: 1,
                xp: None,
                hive_slot: None,
                gifted: Some(true),
            }];
            let sb = get_gifted_bonuses(&single);
            assert_eq!(sb.unique_gifted_species_count, 1);

            let numeric_bonus_sum = sb.pollen_bonus
                + sb.white_pollen_bonus
                + sb.blue_pollen_bonus
                + sb.red_pollen_bonus
                + sb.capacity_bonus
                + sb.blue_capacity_bonus
                + sb.convert_rate_bonus
                + sb.player_speed_bonus
                + sb.swarm_gather_speed_bonus
                + sb.bee_attack_bonus
                + sb.crit_chance_bonus
                + sb.crit_power_bonus
                + sb.bomb_pollen_bonus
                + sb.red_bomb_pollen_bonus
                + sb.blue_ability_pollen_bonus
                + sb.mark_power_bonus
                + sb.shocked_chain_bonus;
            assert!(numeric_bonus_sum > 0.0);

            let duplicate = vec![
                OwnedBee {
                    uid: format!("g1-{}", bee_species_id_as_str(sp.id)),
                    species_id: sp.id,
                    level: 1,
                    xp: None,
                    hive_slot: None,
                    gifted: Some(true),
                },
                OwnedBee {
                    uid: format!("g2-{}", bee_species_id_as_str(sp.id)),
                    species_id: sp.id,
                    level: 2,
                    xp: None,
                    hive_slot: None,
                    gifted: Some(true),
                },
            ];
            let dup_bonuses = get_gifted_bonuses(&duplicate);
            assert_eq!(dup_bonuses.unique_gifted_species_count, 1);
            assert_eq!(dup_bonuses, sb);
        }

        let all18_gifted: Vec<OwnedBee> = cat
            .regular_bee_species_list
            .iter()
            .enumerate()
            .map(|(i, sp)| OwnedBee {
                uid: format!("all-{i}"),
                species_id: sp.id,
                level: 1,
                xp: None,
                hive_slot: None,
                gifted: Some(true),
            })
            .collect();
        let full_bonuses = get_gifted_bonuses(&all18_gifted);
        assert_eq!(full_bonuses.unique_gifted_species_count, 18);
        assert!((full_bonuses.swarm_unique_gather_bonus - 18.0 * 0.04).abs() < 1e-6);
    }

    #[test]
    fn phase_3_jellies_transform_species_preserving_level_and_xp() {
        let cat = global_catalog().expect("catalog");
        let mut rng = ChaCha8Rng::seed_from_u64(17);

        let mut s = make_initial_test_state();
        let bee_uid = s.bees[0].uid.clone();

        assert!(
            !transform_bee_with_jelly(
                cat,
                &s,
                &bee_uid,
                JellyKind::RoyalJelly,
                None,
                None,
                None,
                &mut rng,
            )
            .expect("no item")
            .ok
        );

        s.bees[0].level = 4;
        s.bees[0].xp = Some(15.0);
        s = add_inventory_item(cat, &s, ItemId::RoyalJelly, 1);
        s = add_inventory_item(cat, &s, ItemId::StarJelly, 1);

        let rj_res = transform_bee_with_jelly(
            cat,
            &s,
            &bee_uid,
            JellyKind::RoyalJelly,
            Some(0.2),
            Some(0.4),
            Some(0.99),
            &mut rng,
        )
        .expect("rj");
        assert!(rj_res.ok);
        assert_ne!(
            rj_res.new_species.as_ref().map(|sp| sp.rarity),
            Some(RarityTier::Common)
        );
        assert_eq!(rj_res.became_gifted, Some(false));
        assert_eq!(rj_res.state.bees[0].level, 4);
        assert_eq!(rj_res.state.bees[0].xp, Some(15.0));
        assert_eq!(get_item_count(cat, &rj_res.state, ItemId::RoyalJelly), 0);

        let sj_res = transform_bee_with_jelly(
            cat,
            &rj_res.state,
            &bee_uid,
            JellyKind::StarJelly,
            Some(0.7),
            Some(0.2),
            Some(0.99),
            &mut rng,
        )
        .expect("sj");
        assert!(sj_res.ok);
        assert_eq!(sj_res.became_gifted, Some(true));
        assert_eq!(sj_res.state.bees[0].gifted, Some(true));
        assert_eq!(sj_res.state.bees[0].level, 4);
        assert_eq!(get_item_count(cat, &sj_res.state, ItemId::StarJelly), 0);
    }

    #[test]
    fn step_1_hive_swap_hive_bees_and_auto_transform_bee_with_jelly() {
        let cat = global_catalog().expect("catalog");
        let mut s = make_initial_test_state();
        s.hive_slots = 5;
        s.bees = vec![
            OwnedBee {
                uid: "bee-a".to_string(),
                species_id: BeeSpeciesId::Basic,
                level: 7,
                xp: Some(42.0),
                hive_slot: Some(0),
                gifted: None,
            },
            OwnedBee {
                uid: "bee-b".to_string(),
                species_id: BeeSpeciesId::Cool,
                level: 4,
                xp: Some(5.0),
                hive_slot: Some(1),
                gifted: None,
            },
            OwnedBee {
                uid: "bee-ev".to_string(),
                species_id: BeeSpeciesId::Tabby,
                level: 8,
                xp: Some(10.0),
                hive_slot: Some(2),
                gifted: None,
            },
        ];
        s = add_inventory_item(cat, &s, ItemId::RoyalJelly, 10);
        s = add_inventory_item(cat, &s, ItemId::StarJelly, 2);

        assert!(!swap_hive_bees(&s, "bee-a", "bee-a").ok);
        assert!(!swap_hive_bees(&s, "bee-a", "missing").ok);
        let swapped = swap_hive_bees(&s, "bee-a", "bee-b");
        assert!(swapped.ok);
        let uids: Vec<&str> = swapped.state.bees.iter().map(|b| b.uid.as_str()).collect();
        assert_eq!(uids, vec!["bee-b", "bee-a", "bee-ev"]);
        s = swapped.state;

        let mut dummy_rng = ChaCha8Rng::seed_from_u64(1);
        assert_eq!(
            auto_transform_bee_with_jelly(
                cat,
                &s,
                "bee-ev",
                JellyKind::RoyalJelly,
                AutoJellyTarget::Preset(AutoJellyPreset::Mythic),
                250,
                &mut dummy_rng,
            )
            .expect("ev")
            .reason,
            Some(AutoJellyFailReason::IsEventBee)
        );
        assert_eq!(
            auto_transform_bee_with_jelly(
                cat,
                &s,
                "bee-a",
                JellyKind::RoyalJelly,
                AutoJellyTarget::Species(BeeSpeciesId::Tabby),
                250,
                &mut dummy_rng,
            )
            .expect("tabby")
            .reason,
            Some(AutoJellyFailReason::InvalidTarget)
        );
        assert_eq!(get_item_count(cat, &s, ItemId::RoyalJelly), 10);

        let seq = [0.1, 0.2, 0.9, 0.9995, 0.1, 0.9];
        let mut idx = 0usize;
        let auto_res = auto_transform_bee_with_jelly_with_sampler(
            cat,
            &s,
            "bee-a",
            JellyKind::RoyalJelly,
            AutoJellyTarget::Preset(AutoJellyPreset::Mythic),
            20,
            || {
                let v = seq[idx % seq.len()];
                idx += 1;
                v
            },
        )
        .expect("auto_res");
        assert!(auto_res.ok);
        assert!(auto_res.matched);
        assert_eq!(auto_res.attempts, 2);
        assert_eq!(auto_res.roll_history.len(), 2);
        assert_eq!(
            auto_res.rarity_counts.get(&RarityTier::Mythic).copied(),
            Some(1)
        );
        assert_eq!(
            auto_res.final_species.as_ref().map(|sp| sp.rarity),
            Some(RarityTier::Mythic)
        );
        assert_eq!(get_item_count(cat, &auto_res.state, ItemId::RoyalJelly), 8);
        let moved_bee = auto_res
            .state
            .bees
            .iter()
            .find(|b| b.uid == "bee-a")
            .expect("moved");
        assert_eq!(moved_bee.level, 7);
        assert_eq!(moved_bee.xp, Some(42.0));

        // Require gifted filter skips non-gifted mythic and keeps rolling until gifted
        let mut s_req = add_inventory_item(cat, &s, ItemId::RoyalJelly, 5);
        let seq_req = [0.9995, 0.1, 0.9, 0.9995, 0.1, 0.001];
        let mut idx_req = 0usize;
        let req_res = auto_transform_bee_with_jelly_opts_with_sampler(
            cat,
            &s_req,
            "bee-a",
            JellyKind::RoyalJelly,
            AutoJellyTarget::Preset(AutoJellyPreset::Mythic),
            true,
            10,
            || {
                let v = seq_req[idx_req % seq_req.len()];
                idx_req += 1;
                v
            },
        )
        .expect("req_res");
        assert!(req_res.matched);
        assert_eq!(req_res.attempts, 2);
        assert_eq!(req_res.gifted_rolls, 1);
        assert_eq!(req_res.became_gifted, Some(true));
        s_req = req_res.state;
        assert_eq!(s_req.bees.iter().find(|b| b.uid == "bee-a").and_then(|b| b.gifted), Some(true));

        let exhaust_res = auto_transform_bee_with_jelly_with_sampler(
            cat,
            &auto_res.state,
            "bee-b",
            JellyKind::StarJelly,
            AutoJellyTarget::Preset(AutoJellyPreset::Mythic),
            10,
            || 0.1,
        )
        .expect("exhaust");
        assert!(exhaust_res.ok);
        assert!(!exhaust_res.matched);
        assert_eq!(exhaust_res.attempts, 2);
        assert_eq!(exhaust_res.gifted_rolls, 2);
        assert_eq!(
            get_item_count(cat, &exhaust_res.state, ItemId::StarJelly),
            0
        );
        assert_eq!(exhaust_res.became_gifted, Some(true));
    }

    #[test]
    fn hive_10x10_move_bee_to_hive_slot() {
        let cat = global_catalog().expect("catalog");
        let mut s = make_initial_test_state();
        s.hive_slots = 10;
        s.bees = vec![
            OwnedBee {
                uid: "b-0".to_string(),
                species_id: BeeSpeciesId::Basic,
                level: 2,
                xp: Some(0.0),
                hive_slot: Some(0),
                gifted: None,
            },
            OwnedBee {
                uid: "b-1".to_string(),
                species_id: BeeSpeciesId::Cool,
                level: 3,
                xp: Some(0.0),
                hive_slot: Some(1),
                gifted: None,
            },
        ];

        let moved_empty = move_bee_to_hive_slot(cat, &s, "b-0", 8);
        assert!(moved_empty.ok);
        assert_eq!(
            moved_empty
                .state
                .bees
                .iter()
                .find(|b| b.uid == "b-0")
                .and_then(|b| b.hive_slot),
            Some(8)
        );
        assert_eq!(
            moved_empty
                .state
                .bees
                .iter()
                .find(|b| b.uid == "b-1")
                .and_then(|b| b.hive_slot),
            Some(1)
        );

        let swapped_occupied = move_bee_to_hive_slot(cat, &moved_empty.state, "b-0", 1);
        assert!(swapped_occupied.ok);
        assert_eq!(
            swapped_occupied
                .state
                .bees
                .iter()
                .find(|b| b.uid == "b-0")
                .and_then(|b| b.hive_slot),
            Some(1)
        );
        assert_eq!(
            swapped_occupied
                .state
                .bees
                .iter()
                .find(|b| b.uid == "b-1")
                .and_then(|b| b.hive_slot),
            Some(8)
        );

        assert!(!move_bee_to_hive_slot(cat, &s, "b-0", 10).ok);
        assert!(!move_bee_to_hive_slot(cat, &s, "b-0", -1).ok);
    }
}

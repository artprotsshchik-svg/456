//! Система стикеров и Sticker Stack (`src/game/systems/stickers.ts`).

use std::collections::BTreeMap;

use crate::catalog::{get_sticker_def_ticket_price, GameCatalog};
use crate::i18n::{pick, sticker_name};
use crate::types::{
    AppLanguage, GameSaveState, StickerDef, StickerId, StickerRarity, StickerSaveState,
};

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct StickerStackBonuses {
    pub stacked_count: usize,
    pub total_owned_count: u64,
    pub pollen_bonus: f64,
    pub white_pollen_bonus: f64,
    pub blue_pollen_bonus: f64,
    pub red_pollen_bonus: f64,
    pub capacity_bonus: f64,
    pub convert_bonus: f64,
    pub attack_bonus: f64,
    pub speed_bonus: f64,
    pub crit_chance_bonus: f64,
    pub instant_convert_ratio: f64,
}

pub const EMPTY_STICKER_BONUSES: StickerStackBonuses = StickerStackBonuses {
    stacked_count: 0,
    total_owned_count: 0,
    pollen_bonus: 0.0,
    white_pollen_bonus: 0.0,
    blue_pollen_bonus: 0.0,
    red_pollen_bonus: 0.0,
    capacity_bonus: 0.0,
    convert_bonus: 0.0,
    attack_bonus: 0.0,
    speed_bonus: 0.0,
    crit_chance_bonus: 0.0,
    instant_convert_ratio: 0.0,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StackStickerFailReason {
    UnknownSticker,
    AlreadyStacked,
    NoSticker,
}

#[derive(Debug, Clone, PartialEq)]
pub struct StackStickerResult<'a> {
    pub ok: bool,
    pub reason: Option<StackStickerFailReason>,
    pub sticker: Option<&'a StickerDef>,
    pub state: GameSaveState,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuyStickerFailReason {
    UnknownSticker,
    NotEnoughTickets,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BuyStickerResult<'a> {
    pub ok: bool,
    pub reason: Option<BuyStickerFailReason>,
    pub sticker: Option<&'a StickerDef>,
    pub ticket_cost: f64,
    pub state: GameSaveState,
    pub message: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StickerDropSource {
    Field,
    Sprout,
    Boss,
    Robo,
}

/// Начальное состояние коллекции стикеров (1:1 `createInitialStickerState`).
pub fn create_initial_sticker_state() -> StickerSaveState {
    StickerSaveState {
        owned: BTreeMap::new(),
        stacked: Vec::new(),
        total_discovered: 0,
    }
}

/// Количество неиспользованных стикеров указанного ID (1:1 `getStickerCount`).
pub fn get_sticker_count(state: Option<&GameSaveState>, sticker_id: StickerId) -> u64 {
    state
        .and_then(|s| s.stickers.as_ref())
        .and_then(|st| st.owned.get(&sticker_id))
        .copied()
        .unwrap_or(0)
}

/// Проверяет, добавлен ли стикер в Sticker Stack (1:1 `isStickerStacked`).
pub fn is_sticker_stacked(state: Option<&GameSaveState>, sticker_id: StickerId) -> bool {
    state
        .and_then(|s| s.stickers.as_ref())
        .is_some_and(|st| st.stacked.contains(&sticker_id))
}

/// Выдаёт `count` стикеров в коллекцию (1:1 `addSticker`).
pub fn add_sticker(
    catalog: &GameCatalog,
    state: &GameSaveState,
    sticker_id: StickerId,
    count: i64,
) -> GameSaveState {
    if !catalog.sticker_by_id.contains_key(&sticker_id) || count <= 0 {
        return state.clone();
    }
    let clean_count = count as u64;
    let prev = state
        .stickers
        .clone()
        .unwrap_or_else(create_initial_sticker_state);
    let prev_count = prev.owned.get(&sticker_id).copied().unwrap_or(0);
    let mut next_owned = prev.owned.clone();
    next_owned.insert(sticker_id, prev_count.saturating_add(clean_count));

    let mut next = state.clone();
    next.stickers = Some(StickerSaveState {
        owned: next_owned,
        stacked: prev.stacked,
        total_discovered: prev.total_discovered.saturating_add(clean_count),
    });
    next
}

/// Помещает стикер в Sticker Stack, выдавая награду мёдом и билетами (1:1 `stackSticker`).
pub fn stack_sticker<'a>(
    catalog: &'a GameCatalog,
    state: &GameSaveState,
    sticker_id: StickerId,
) -> StackStickerResult<'a> {
    let Some(def) = catalog.sticker_by_id.get(&sticker_id) else {
        return StackStickerResult {
            ok: false,
            reason: Some(StackStickerFailReason::UnknownSticker),
            sticker: None,
            state: state.clone(),
        };
    };
    let prev = state
        .stickers
        .clone()
        .unwrap_or_else(create_initial_sticker_state);
    if prev.stacked.contains(&sticker_id) {
        return StackStickerResult {
            ok: false,
            reason: Some(StackStickerFailReason::AlreadyStacked),
            sticker: Some(def),
            state: state.clone(),
        };
    }
    let owned_count = prev.owned.get(&sticker_id).copied().unwrap_or(0);
    if owned_count < 1 {
        return StackStickerResult {
            ok: false,
            reason: Some(StackStickerFailReason::NoSticker),
            sticker: Some(def),
            state: state.clone(),
        };
    }

    let mut next_owned = prev.owned;
    if owned_count - 1 == 0 {
        next_owned.remove(&sticker_id);
    } else {
        next_owned.insert(sticker_id, owned_count - 1);
    }
    let mut next_stacked = prev.stacked;
    next_stacked.push(sticker_id);

    let mut next = state.clone();
    next.honey += def.stack_reward_honey;
    next.tickets += def.stack_reward_tickets;
    next.stickers = Some(StickerSaveState {
        owned: next_owned,
        stacked: next_stacked,
        total_discovered: prev.total_discovered,
    });
    next.stats.total_honey += def.stack_reward_honey;
    next.stats.run_honey += def.stack_reward_honey;

    StackStickerResult {
        ok: true,
        reason: None,
        sticker: Some(def),
        state: next,
    }
}

/// Покупка стикера за билеты (1:1 `buyStickerWithTickets`).
pub fn buy_sticker_with_tickets<'a>(
    catalog: &'a GameCatalog,
    state: &GameSaveState,
    sticker_id: StickerId,
) -> BuyStickerResult<'a> {
    let lang = state.resolved_language();
    let Some(def) = catalog.sticker_by_id.get(&sticker_id) else {
        return BuyStickerResult {
            ok: false,
            reason: Some(BuyStickerFailReason::UnknownSticker),
            sticker: None,
            ticket_cost: 0.0,
            state: state.clone(),
            message: pick(lang, "Неизвестный стикер", "Unknown sticker").to_string(),
        };
    };
    let ticket_cost = get_sticker_def_ticket_price(catalog, def);
    if state.tickets < ticket_cost {
        return BuyStickerResult {
            ok: false,
            reason: Some(BuyStickerFailReason::NotEnoughTickets),
            sticker: Some(def),
            ticket_cost,
            state: state.clone(),
            message: match lang {
                AppLanguage::Ru => format!("Нужно {ticket_cost} билетов"),
                AppLanguage::En => format!("Need {ticket_cost} tickets"),
            },
        };
    }
    let mut next = state.clone();
    next.tickets -= ticket_cost;
    next = add_sticker(catalog, &next, sticker_id, 1);
    next.stats.upgrades_bought += 1;

    let name = sticker_name(catalog, sticker_id, lang);
    BuyStickerResult {
        ok: true,
        reason: None,
        sticker: Some(def),
        ticket_cost,
        state: next,
        message: match lang {
            AppLanguage::Ru => format!("Куплен стикер «{name}» (-{ticket_cost} бил.)"),
            AppLanguage::En => format!("Bought sticker \"{name}\" (-{ticket_cost} tkt.)"),
        },
    }
}

/// Суммарные бонусы активного Sticker Stack (+0.7% глобальной пыльцы за каждый стикер + индивидуальные бонусы, 1:1 `getStickerStackBonuses`).
pub fn get_sticker_stack_bonuses(
    catalog: &GameCatalog,
    state: Option<&GameSaveState>,
) -> StickerStackBonuses {
    let Some(sticker_state) = state.and_then(|s| s.stickers.as_ref()) else {
        return EMPTY_STICKER_BONUSES;
    };

    let stacked = &sticker_state.stacked;
    let total_owned_count: u64 = sticker_state.owned.values().copied().sum();

    let mut bonuses = StickerStackBonuses {
        stacked_count: stacked.len(),
        total_owned_count,
        // +0.7% всей пыльцы за каждый уникальный стикер в стопке
        pollen_bonus: (stacked.len() as f64) * 0.007,
        white_pollen_bonus: 0.0,
        blue_pollen_bonus: 0.0,
        red_pollen_bonus: 0.0,
        capacity_bonus: 0.0,
        convert_bonus: 0.0,
        attack_bonus: 0.0,
        speed_bonus: 0.0,
        crit_chance_bonus: 0.0,
        instant_convert_ratio: 0.0,
    };

    for &id in stacked {
        let Some(def) = catalog.sticker_by_id.get(&id) else {
            continue;
        };
        let b = &def.stack_bonus;
        bonuses.pollen_bonus += b.pollen_bonus.unwrap_or(0.0);
        bonuses.white_pollen_bonus += b.white_pollen_bonus.unwrap_or(0.0);
        bonuses.blue_pollen_bonus += b.blue_pollen_bonus.unwrap_or(0.0);
        bonuses.red_pollen_bonus += b.red_pollen_bonus.unwrap_or(0.0);
        bonuses.capacity_bonus += b.capacity_bonus.unwrap_or(0.0);
        bonuses.convert_bonus += b.convert_bonus.unwrap_or(0.0);
        bonuses.attack_bonus += b.attack_bonus.unwrap_or(0.0);
        bonuses.speed_bonus += b.speed_bonus.unwrap_or(0.0);
        bonuses.crit_chance_bonus += b.crit_chance_bonus.unwrap_or(0.0);
        bonuses.instant_convert_ratio += b.instant_convert_ratio.unwrap_or(0.0);
    }

    bonuses
}

/// Детерминированный дроп стикера по источнику и двум сэмплам `[0, 1)` (1:1 `rollStickerDrop`).
pub fn roll_sticker_drop<'a>(
    catalog: &'a GameCatalog,
    source: StickerDropSource,
    rng_chance: f64,
    rng_pick: f64,
) -> Option<&'a StickerDef> {
    let drop_chance = match source {
        StickerDropSource::Boss => 0.24,
        StickerDropSource::Robo => 0.20,
        StickerDropSource::Sprout => 0.14,
        StickerDropSource::Field => 0.004,
    };
    if rng_chance >= drop_chance {
        return None;
    }

    let pool: Vec<&StickerDef> = match source {
        StickerDropSource::Robo => catalog
            .stickers
            .stickers
            .iter()
            .filter(|s| {
                matches!(
                    s.id,
                    StickerId::CogGear
                        | StickerId::RobotBee
                        | StickerId::GlitchCube
                        | StickerId::TrafficLight
                        | StickerId::CobaltStar
                )
            })
            .collect(),
        StickerDropSource::Boss => catalog
            .stickers
            .stickers
            .iter()
            .filter(|s| s.rarity != StickerRarity::Common)
            .collect(),
        StickerDropSource::Sprout => catalog
            .stickers
            .stickers
            .iter()
            .filter(|s| {
                matches!(
                    s.rarity,
                    StickerRarity::Common | StickerRarity::Rare | StickerRarity::Epic
                )
            })
            .collect(),
        StickerDropSource::Field => catalog
            .stickers
            .stickers
            .iter()
            .filter(|s| matches!(s.rarity, StickerRarity::Common | StickerRarity::Rare))
            .collect(),
    };

    let all: Vec<&StickerDef>;
    let chosen_pool: &[&StickerDef] = if pool.is_empty() {
        all = catalog.stickers.stickers.iter().collect();
        &all
    } else {
        &pool
    };
    if chosen_pool.is_empty() {
        return None;
    }
    let clamped = rng_pick.min(0.999_999).max(0.0);
    let idx = (clamped * (chosen_pool.len() as f64)).floor() as usize;
    chosen_pool.get(idx).copied().or_else(|| chosen_pool.first().copied())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::{get_sticker_ticket_price, global_catalog};
    use crate::systems::items::{create_initial_consumable_items, create_initial_inventory};
    use crate::types::{
        BackpackId, BeeSpeciesId, FieldId, GameStats, OwnedBee, PollenByColor, ToolId,
    };

    fn make_test_state() -> GameSaveState {
        GameSaveState {
            save_version: 10,
            last_saved_at_ms: Some(1_000),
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
            unlocked_guards: None,
            hive_slots: 25,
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
            purchased_event_bees: None,
            tabby_love_stacks: None,
            amulets: None,
            field_id: FieldId::Dandelion,
            discovered_fields: vec![FieldId::Dandelion],
            seen_fields: vec![FieldId::Dandelion],
            field_booster_field_id: None,
            field_booster_extra_field_id: None,
            field_booster_mult: None,
            hotbar_slots: None,
            blender_queue: None,
            events: None,
            achievements: None,
            cogs: None,
            robo_challenge: None,
            stickers: None,
            stats: GameStats {
                total_pollen: 0.0,
                pollen_by_color: PollenByColor::default(),
                total_honey: 0.0,
                run_honey: 0.0,
                converted_honey: None,
                abilities_triggered: 0,
                upgrades_bought: 0,
                tool_swings: 0,
                distance_walked: 0.0,
                bear_boss_defeats: 0,
                mobs_defeated: None,
                bosses_defeated: None,
                mobs_by_kind: None,
                bosses_by_kind: None,
                eggs_hatched: None,
                treats_fed: None,
            },
            muted: false,
            screen_shake: None,
            click_to_move: None,
        }
    }

    #[test]
    fn phase_6_stickers_and_sticker_stack_bonuses_and_drops() {
        // Из `src/game/logic.test.ts` L2167-2205
        let cat = global_catalog().expect("load embedded catalog");
        let mut s = make_test_state();

        assert!(roll_sticker_drop(cat, StickerDropSource::Field, 0.9, 0.5).is_none());
        let dropped = roll_sticker_drop(cat, StickerDropSource::Boss, 0.1, 0.25);
        assert!(dropped.is_some());

        s = add_sticker(cat, &s, StickerId::SimpleSun, 2);
        s = add_sticker(cat, &s, StickerId::DiamondCrown, 1);
        assert_eq!(get_sticker_count(Some(&s), StickerId::SimpleSun), 2);
        assert!(!is_sticker_stacked(Some(&s), StickerId::SimpleSun));

        let stack1 = stack_sticker(cat, &s, StickerId::SimpleSun);
        assert!(stack1.ok);
        let st1_def = stack1.sticker.expect("sticker");
        assert_eq!(stack1.state.honey, s.honey + st1_def.stack_reward_honey);
        assert_eq!(stack1.state.tickets, s.tickets + st1_def.stack_reward_tickets);
        assert_eq!(get_sticker_count(Some(&stack1.state), StickerId::SimpleSun), 1);
        assert!(is_sticker_stacked(Some(&stack1.state), StickerId::SimpleSun));

        assert_eq!(
            stack_sticker(cat, &stack1.state, StickerId::SimpleSun).reason,
            Some(StackStickerFailReason::AlreadyStacked)
        );

        let stack2 = stack_sticker(cat, &stack1.state, StickerId::DiamondCrown);
        assert!(stack2.ok);
        s = stack2.state;

        let bonuses = get_sticker_stack_bonuses(cat, Some(&s));
        assert_eq!(bonuses.stacked_count, 2);
        assert_eq!(bonuses.total_owned_count, 1);
        // 1.4% from 2 stacked stickers (2 * 0.7%) + 5.5% from diamond_crown = 6.9% pollenBonus
        assert!((bonuses.pollen_bonus - 0.069).abs() < 1e-6);
        assert!(bonuses.white_pollen_bonus >= 0.028);
        assert!(bonuses.capacity_bonus >= 0.07);
    }

    #[test]
    fn d4_sticker_shop_buys_stickers_with_tickets_and_stacks() {
        // Из `src/game/logic.test.ts` L3015-3037
        let cat = global_catalog().expect("load embedded catalog");
        let mut s = make_test_state();
        let common_cost = get_sticker_ticket_price(cat, StickerId::SimpleSun);
        let leg_cost = get_sticker_ticket_price(cat, StickerId::DiamondCrown);
        assert!(common_cost > 0.0 && leg_cost > common_cost);

        let mut broke = s.clone();
        broke.tickets = 0.0;
        let fail = buy_sticker_with_tickets(cat, &broke, StickerId::SimpleSun);
        assert!(!fail.ok);
        assert_eq!(fail.reason, Some(BuyStickerFailReason::NotEnoughTickets));

        s.tickets = common_cost + leg_cost + 10.0;
        let bought = buy_sticker_with_tickets(cat, &s, StickerId::DiamondCrown);
        assert!(bought.ok);
        assert_eq!(bought.ticket_cost, leg_cost);
        assert_eq!(bought.state.tickets, common_cost + 10.0);
        assert_eq!(get_sticker_count(Some(&bought.state), StickerId::DiamondCrown), 1);

        let stacked = stack_sticker(cat, &bought.state, StickerId::DiamondCrown);
        assert!(stacked.ok);
        assert!(is_sticker_stacked(Some(&stacked.state), StickerId::DiamondCrown));
    }
}

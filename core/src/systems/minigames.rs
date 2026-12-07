//! Мини-игры и испытания: Memory Match (3 тира) и Ant Challenge (`src/game/systems/minigames.ts`).

use std::collections::BTreeMap;

use rand::RngExt;

use crate::catalog::GameCatalog;
use crate::error::{CoreError, CoreResult};
use crate::i18n::pick;
use crate::math::js_round;
use crate::systems::economy::add_direct_honey;
use crate::systems::items::{
    add_inventory_item, consume_inventory_item, get_item_count, item_id_as_str,
};
use crate::systems::realtime::{clamp_now_ms, get_remaining_seconds, is_cooldown_ready};
use crate::types::{
    AppLanguage, GameSaveState, ItemId, MemoryMatchCard, MemoryMatchCurrency,
    MemoryMatchRewardDef, MemoryMatchRewardItemId, MemoryMatchTierId,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AntChallengeItemDrop {
    pub item_id: ItemId,
    pub count: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct AntChallengeRewardSummary {
    pub score: u32,
    pub rank_label: String,
    pub honey: f64,
    pub treats: f64,
    pub tickets: f64,
    pub is_new_record: bool,
    pub items: Vec<AntChallengeItemDrop>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MemoryMatchPlayFailReason {
    NeedBees,
    Cooldown,
    NoHoney,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MemoryMatchCheckResult {
    pub ok: bool,
    pub reason: Option<MemoryMatchPlayFailReason>,
    pub remaining_sec: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct StartMemoryMatchResult {
    pub ok: bool,
    pub reason: Option<MemoryMatchPlayFailReason>,
    pub state: GameSaveState,
    pub cards: Vec<MemoryMatchCard>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ClaimFreeAntPassResult {
    pub ok: bool,
    pub remaining_sec: f64,
    pub state: GameSaveState,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AntPassPayment {
    Honey,
    Tickets,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuyAntPassFailReason {
    NoHoney,
    NoTickets,
    TicketsOnly,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BuyAntPassResult {
    pub ok: bool,
    pub reason: Option<BuyAntPassFailReason>,
    pub state: GameSaveState,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AntStartFailReason {
    NeedBees,
    NoPass,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CanStartAntResult {
    pub ok: bool,
    pub reason: Option<AntStartFailReason>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct StartAntChallengeResult {
    pub ok: bool,
    pub reason: Option<AntStartFailReason>,
    pub state: GameSaveState,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ApplyAntRewardsResult {
    pub state: GameSaveState,
    pub summary: AntChallengeRewardSummary,
}

fn memory_match_tier_id_as_str(tier_id: MemoryMatchTierId) -> &'static str {
    match tier_id {
        MemoryMatchTierId::Normal => "normal",
        MemoryMatchTierId::Night => "night",
        MemoryMatchTierId::Extreme => "extreme",
    }
}

fn memory_match_reward_item_id_as_str(item_id: MemoryMatchRewardItemId) -> &'static str {
    match item_id {
        MemoryMatchRewardItemId::Currency(MemoryMatchCurrency::Tickets) => "tickets",
        MemoryMatchRewardItemId::Currency(MemoryMatchCurrency::Honey) => "honey",
        MemoryMatchRewardItemId::Currency(MemoryMatchCurrency::Treats) => "treats",
        MemoryMatchRewardItemId::Item(id) => item_id_as_str(id),
    }
}

/// Остаток кулдауна Memory Match заданного тира в секундах (1:1 `getMemoryMatchCooldownRemainingSec`).
pub fn get_memory_match_cooldown_remaining_sec(
    catalog: &GameCatalog,
    state: &GameSaveState,
    tier_id: MemoryMatchTierId,
    now_ms: u64,
) -> CoreResult<f64> {
    let tier = catalog
        .memory_match_by_id
        .get(&tier_id)
        .ok_or_else(|| CoreError::UnknownId {
            kind: "MemoryMatchTierId",
            id: memory_match_tier_id_as_str(tier_id).to_string(),
        })?;
    let last_at = state
        .events
        .as_ref()
        .and_then(|e| e.last_memory_match_at_ms.as_ref())
        .and_then(|m| m.get(&tier_id).copied());
    Ok(get_remaining_seconds(last_at, tier.cooldown_sec, now_ms))
}

/// Проверяет доступность игры в Memory Match заданного тира (1:1 `canPlayMemoryMatch`).
pub fn can_play_memory_match(
    catalog: &GameCatalog,
    state: &GameSaveState,
    tier_id: MemoryMatchTierId,
    now_ms: u64,
) -> CoreResult<MemoryMatchCheckResult> {
    let tier = catalog
        .memory_match_by_id
        .get(&tier_id)
        .ok_or_else(|| CoreError::UnknownId {
            kind: "MemoryMatchTierId",
            id: memory_match_tier_id_as_str(tier_id).to_string(),
        })?;
    let remaining_sec = get_memory_match_cooldown_remaining_sec(catalog, state, tier_id, now_ms)?;
    if (state.bees.len() as u32) < tier.required_bees {
        return Ok(MemoryMatchCheckResult {
            ok: false,
            reason: Some(MemoryMatchPlayFailReason::NeedBees),
            remaining_sec,
        });
    }
    if remaining_sec > 0.0 {
        return Ok(MemoryMatchCheckResult {
            ok: false,
            reason: Some(MemoryMatchPlayFailReason::Cooldown),
            remaining_sec,
        });
    }
    if state.honey < tier.honey_cost {
        return Ok(MemoryMatchCheckResult {
            ok: false,
            reason: Some(MemoryMatchPlayFailReason::NoHoney),
            remaining_sec: 0.0,
        });
    }
    Ok(MemoryMatchCheckResult {
        ok: true,
        reason: None,
        remaining_sec: 0.0,
    })
}

fn pick_weighted_reward<'a>(
    pool: &'a [MemoryMatchRewardDef],
    rng_val: f64,
) -> CoreResult<&'a MemoryMatchRewardDef> {
    let first = pool
        .first()
        .ok_or_else(|| CoreError::InvalidState("memory match reward pool is empty".into()))?;
    let safe_rng = if rng_val.is_finite() { rng_val } else { 0.0 }.clamp(0.0, 0.999999);
    let total_weight: f64 = pool.iter().map(|item| 1.0_f64.max(item.weight)).sum();
    let mut cursor = safe_rng * total_weight;
    for item in pool {
        cursor -= 1.0_f64.max(item.weight);
        if cursor <= 0.0 {
            return Ok(item);
        }
    }
    Ok(first)
}

/// Генерирует поле карточек Memory Match с детерминированным сэмплером `[0, 1)` (1:1 `createMemoryMatchBoard`).
pub fn create_memory_match_board_with_sampler<F: FnMut() -> f64>(
    catalog: &GameCatalog,
    tier_id: MemoryMatchTierId,
    mut rng_fn: F,
) -> CoreResult<Vec<MemoryMatchCard>> {
    let tier = catalog
        .memory_match_by_id
        .get(&tier_id)
        .ok_or_else(|| CoreError::UnknownId {
            kind: "MemoryMatchTierId",
            id: memory_match_tier_id_as_str(tier_id).to_string(),
        })?;
    let mut chosen_pairs: Vec<MemoryMatchRewardDef> = Vec::with_capacity(tier.pairs_count);
    let mut available: Vec<MemoryMatchRewardDef> = tier.rewards.clone();

    for _ in 0..tier.pairs_count {
        let source_pool: &[MemoryMatchRewardDef] = if available.is_empty() {
            &tier.rewards
        } else {
            &available
        };
        let picked = pick_weighted_reward(source_pool, rng_fn())?.clone();
        if let Some(idx) = available.iter().position(|x| x == &picked) {
            available.remove(idx);
        }
        chosen_pairs.push(picked);
    }

    let tier_str = memory_match_tier_id_as_str(tier_id);
    let mut deck: Vec<(String, MemoryMatchRewardDef)> = Vec::with_capacity(chosen_pairs.len() * 2);
    for (pair_idx, reward) in chosen_pairs.into_iter().enumerate() {
        let pair_id = format!(
            "{tier_str}-{pair_idx}-{}",
            memory_match_reward_item_id_as_str(reward.item_id)
        );
        deck.push((pair_id.clone(), reward.clone()));
        deck.push((pair_id, reward));
    }

    // Fisher-Yates shuffle
    if deck.len() > 1 {
        for i in (1..deck.len()).rev() {
            let r = rng_fn();
            let safe_r = if r.is_finite() { r } else { 0.0 }.clamp(0.0, 0.999999);
            let j = (safe_r * ((i + 1) as f64)).floor() as usize;
            deck.swap(i, j);
        }
    }

    Ok(deck
        .into_iter()
        .enumerate()
        .map(|(index, (pair_id, reward))| MemoryMatchCard {
            index,
            pair_id,
            reward,
        })
        .collect())
}

/// Генерирует поле карточек Memory Match (1:1 `createMemoryMatchBoard`).
pub fn create_memory_match_board(
    catalog: &GameCatalog,
    tier_id: MemoryMatchTierId,
    rng: &mut impl RngExt,
) -> CoreResult<Vec<MemoryMatchCard>> {
    create_memory_match_board_with_sampler(catalog, tier_id, || rng.random::<f64>())
}

/// Запускает сессию Memory Match с пользовательским сэмплером (1:1 `startMemoryMatchSession`).
pub fn start_memory_match_session_with_sampler<F: FnMut() -> f64>(
    catalog: &GameCatalog,
    state: &GameSaveState,
    tier_id: MemoryMatchTierId,
    now_ms: u64,
    rng_fn: F,
) -> CoreResult<StartMemoryMatchResult> {
    let check = can_play_memory_match(catalog, state, tier_id, now_ms)?;
    if !check.ok {
        return Ok(StartMemoryMatchResult {
            ok: false,
            reason: check.reason,
            state: state.clone(),
            cards: Vec::new(),
        });
    }
    let tier = catalog
        .memory_match_by_id
        .get(&tier_id)
        .ok_or_else(|| CoreError::UnknownId {
            kind: "MemoryMatchTierId",
            id: memory_match_tier_id_as_str(tier_id).to_string(),
        })?;
    let stamp = clamp_now_ms(Some(now_ms as f64), state.last_saved_at_ms.unwrap_or(0));
    let cards = create_memory_match_board_with_sampler(catalog, tier_id, rng_fn)?;

    let mut next_state = state.clone();
    next_state.honey = state.honey - tier.honey_cost;
    let mut next_events = next_state.events.clone().unwrap_or_default();
    let mut mm_map = next_events
        .last_memory_match_at_ms
        .clone()
        .unwrap_or_else(BTreeMap::new);
    mm_map.insert(tier_id, stamp);
    next_events.last_memory_match_at_ms = Some(mm_map);
    next_state.events = Some(next_events);
    next_state.stats.upgrades_bought = state.stats.upgrades_bought + 1;

    Ok(StartMemoryMatchResult {
        ok: true,
        reason: None,
        state: next_state,
        cards,
    })
}

/// Запускает сессию Memory Match (1:1 `startMemoryMatchSession`).
pub fn start_memory_match_session(
    catalog: &GameCatalog,
    state: &GameSaveState,
    tier_id: MemoryMatchTierId,
    now_ms: u64,
    rng: &mut impl RngExt,
) -> CoreResult<StartMemoryMatchResult> {
    start_memory_match_session_with_sampler(catalog, state, tier_id, now_ms, || rng.random::<f64>())
}

/// Начисляет найденные в Memory Match награды игроку (1:1 `applyMemoryMatchCompletion`).
pub fn apply_memory_match_completion(
    catalog: &GameCatalog,
    state: &GameSaveState,
    matched_rewards: &[MemoryMatchRewardDef],
) -> GameSaveState {
    let mut next = state.clone();
    for reward in matched_rewards {
        match reward.item_id {
            MemoryMatchRewardItemId::Currency(MemoryMatchCurrency::Tickets) => {
                next.tickets = next.tickets + 1.0_f64.max(reward.amount.floor());
            }
            MemoryMatchRewardItemId::Currency(MemoryMatchCurrency::Honey) => {
                next = add_direct_honey(&next, reward.amount);
            }
            MemoryMatchRewardItemId::Currency(MemoryMatchCurrency::Treats) => {
                next = add_inventory_item(catalog, &next, ItemId::Treat, reward.amount as i64);
            }
            MemoryMatchRewardItemId::Item(item_id) => {
                next = add_inventory_item(catalog, &next, item_id, reward.amount as i64);
            }
        }
    }
    next
}

/// Остаток кулдауна бесплатного Ant Pass в секундах (1:1 `getAntPassFreeCooldownRemainingSec`).
pub fn get_ant_pass_free_cooldown_remaining_sec(
    catalog: &GameCatalog,
    state: &GameSaveState,
    now_ms: u64,
) -> f64 {
    get_remaining_seconds(
        state
            .events
            .as_ref()
            .and_then(|e| e.last_free_ant_pass_at_ms),
        catalog.events.ant_pass_free_cooldown_sec,
        now_ms,
    )
}

/// Забирает бесплатный Ant Pass раз в кулдаун (1:1 `claimFreeAntPass`).
pub fn claim_free_ant_pass(
    catalog: &GameCatalog,
    state: &GameSaveState,
    now_ms: u64,
) -> ClaimFreeAntPassResult {
    let remaining_sec = get_ant_pass_free_cooldown_remaining_sec(catalog, state, now_ms);
    if !is_cooldown_ready(
        state
            .events
            .as_ref()
            .and_then(|e| e.last_free_ant_pass_at_ms),
        catalog.events.ant_pass_free_cooldown_sec,
        now_ms,
    ) {
        return ClaimFreeAntPassResult {
            ok: false,
            remaining_sec,
            state: state.clone(),
        };
    }
    let stamp = clamp_now_ms(Some(now_ms as f64), state.last_saved_at_ms.unwrap_or(0));
    let mut with_pass = add_inventory_item(catalog, state, ItemId::AntPass, 1);
    let mut next_events = with_pass.events.clone().unwrap_or_default();
    next_events.last_free_ant_pass_at_ms = Some(stamp);
    with_pass.events = Some(next_events);
    ClaimFreeAntPassResult {
        ok: true,
        remaining_sec: 0.0,
        state: with_pass,
    }
}

/// Покупает Ant Pass за мёд или билеты (1:1 `buyAntPass`).
pub fn buy_ant_pass(
    catalog: &GameCatalog,
    state: &GameSaveState,
    payment: AntPassPayment,
) -> BuyAntPassResult {
    match payment {
        AntPassPayment::Tickets => {
            if state.tickets < catalog.events.ant_pass_ticket_cost {
                return BuyAntPassResult {
                    ok: false,
                    reason: Some(BuyAntPassFailReason::NoTickets),
                    state: state.clone(),
                };
            }
            let mut with_pass = add_inventory_item(catalog, state, ItemId::AntPass, 1);
            with_pass.tickets = with_pass.tickets - catalog.events.ant_pass_ticket_cost;
            BuyAntPassResult {
                ok: true,
                reason: None,
                state: with_pass,
            }
        }
        AntPassPayment::Honey => BuyAntPassResult {
            ok: false,
            reason: Some(BuyAntPassFailReason::TicketsOnly),
            state: state.clone(),
        },
    }
}

/// Проверяет возможность входа в Ant Challenge (1:1 `canStartAntChallenge`).
pub fn can_start_ant_challenge(catalog: &GameCatalog, state: &GameSaveState) -> CanStartAntResult {
    if (state.bees.len() as u32) < catalog.events.ant_challenge_required_bees {
        return CanStartAntResult {
            ok: false,
            reason: Some(AntStartFailReason::NeedBees),
        };
    }
    if get_item_count(catalog, state, ItemId::AntPass) < 1 {
        return CanStartAntResult {
            ok: false,
            reason: Some(AntStartFailReason::NoPass),
        };
    }
    CanStartAntResult {
        ok: true,
        reason: None,
    }
}

/// Списывает Ant Pass и фиксирует старт Ant Challenge (1:1 `startAntChallengeSave`).
pub fn start_ant_challenge_save(
    catalog: &GameCatalog,
    state: &GameSaveState,
    now_ms: u64,
) -> StartAntChallengeResult {
    let check = can_start_ant_challenge(catalog, state);
    if !check.ok {
        return StartAntChallengeResult {
            ok: false,
            reason: check.reason,
            state: state.clone(),
        };
    }
    let consumed = consume_inventory_item(catalog, state, ItemId::AntPass, 1);
    if !consumed.ok {
        return StartAntChallengeResult {
            ok: false,
            reason: Some(AntStartFailReason::NoPass),
            state: state.clone(),
        };
    }
    let stamp = clamp_now_ms(
        Some(now_ms as f64),
        consumed.state.last_saved_at_ms.unwrap_or(0),
    );
    let mut next_state = consumed.state;
    let mut next_events = next_state.events.clone().unwrap_or_default();
    next_events.last_ant_challenge_at_ms = Some(stamp);
    next_state.events = Some(next_events);
    StartAntChallengeResult {
        ok: true,
        reason: None,
        state: next_state,
    }
}

/// Локализованный текстовый ранг результата Ant Challenge по счёту (RU / EN).
pub fn get_ant_rank_label_localized(score: u32, lang: AppLanguage) -> &'static str {
    if score >= 1200 {
        pick(lang, "Высший ранг муравьёв", "Supreme Ant Rank")
    } else if score >= 700 {
        pick(lang, "Алмазный ранг", "Diamond Rank")
    } else if score >= 350 {
        pick(lang, "Золотой ранг", "Gold Rank")
    } else if score >= 150 {
        pick(lang, "Серебряный ранг", "Silver Rank")
    } else if score >= 50 {
        pick(lang, "Бронзовый ранг", "Bronze Rank")
    } else {
        pick(lang, "Новичок арены", "Arena Novice")
    }
}

/// Текстовый ранг результата Ant Challenge по счёту (1:1 `getAntRankLabel`).
pub fn get_ant_rank_label(score: u32) -> &'static str {
    get_ant_rank_label_localized(score, AppLanguage::Ru)
}

/// Вычисляет награды за прохождение Ant Challenge на заданном языке (RU / EN).
pub fn compute_ant_challenge_rewards_localized(
    raw_score: f64,
    best_prev: f64,
    bee_count: usize,
    rng_override: Option<f64>,
    rng: &mut impl RngExt,
    lang: AppLanguage,
) -> AntChallengeRewardSummary {
    let score = 0.0_f64.max(js_round(raw_score)) as u32;
    let is_new_record = (score as f64) > best_prev;
    let scale = 1.0 + 0.0_f64.max((bee_count as f64) - 5.0) * 0.06;
    let honey = 200.0_f64.max(js_round((350.0 + (score as f64) * 4.5) * scale));
    let treats = 4.0_f64.max(js_round(5.0 + (score as f64) / 45.0));
    let tickets = if score >= 700 {
        10.0
    } else if score >= 350 {
        6.0
    } else if score >= 150 {
        3.0
    } else if score >= 50 {
        2.0
    } else {
        1.0
    };

    let r = rng_override.unwrap_or_else(|| rng.random::<f64>());
    let mut items = vec![AntChallengeItemDrop {
        item_id: ItemId::Gumdrops,
        count: if score >= 150 { 4 } else { 2 },
    }];
    if score >= 60 {
        items.push(AntChallengeItemDrop {
            item_id: if r < 0.5 {
                ItemId::Oil
            } else {
                ItemId::Enzymes
            },
            count: if score >= 300 { 2 } else { 1 },
        });
    }
    if score >= 150 {
        items.push(AntChallengeItemDrop {
            item_id: ItemId::RoyalJelly,
            count: if score >= 500 { 2 } else { 1 },
        });
    }
    if score >= 350 {
        items.push(AntChallengeItemDrop {
            item_id: if r < 0.5 {
                ItemId::SmoothDice
            } else {
                ItemId::FieldDice
            },
            count: 1,
        });
    }
    if score >= 700 {
        items.push(AntChallengeItemDrop {
            item_id: if r < 0.35 {
                ItemId::StarJelly
            } else {
                ItemId::GoldEgg
            },
            count: 1,
        });
    }

    AntChallengeRewardSummary {
        score,
        rank_label: get_ant_rank_label_localized(score, lang).to_string(),
        honey,
        treats,
        tickets,
        is_new_record,
        items,
    }
}

/// Вычисляет награды за прохождение Ant Challenge (1:1 `computeAntChallengeRewards`).
pub fn compute_ant_challenge_rewards(
    raw_score: f64,
    best_prev: f64,
    bee_count: usize,
    rng_override: Option<f64>,
    rng: &mut impl RngExt,
) -> AntChallengeRewardSummary {
    compute_ant_challenge_rewards_localized(
        raw_score,
        best_prev,
        bee_count,
        rng_override,
        rng,
        AppLanguage::Ru,
    )
}

/// Применяет награды Ant Challenge и обновляет лучший счёт (1:1 `applyAntChallengeRewards`).
pub fn apply_ant_challenge_rewards(
    catalog: &GameCatalog,
    state: &GameSaveState,
    score: f64,
    now_ms: u64,
    rng_override: Option<f64>,
    rng: &mut impl RngExt,
) -> ApplyAntRewardsResult {
    let prev_best = state
        .events
        .as_ref()
        .and_then(|e| e.best_ant_score)
        .unwrap_or(0.0);
    let summary = compute_ant_challenge_rewards_localized(
        score,
        prev_best,
        state.bees.len(),
        rng_override,
        rng,
        state.resolved_language(),
    );
    let mut next = add_direct_honey(state, summary.honey);
    next = add_inventory_item(catalog, &next, ItemId::Treat, summary.treats as i64);
    for drop in &summary.items {
        next = add_inventory_item(catalog, &next, drop.item_id, drop.count as i64);
    }
    let stamp = clamp_now_ms(Some(now_ms as f64), next.last_saved_at_ms.unwrap_or(0));
    let mut next_events = next.events.clone().unwrap_or_default();
    next_events.last_ant_challenge_at_ms = Some(stamp);
    next_events.best_ant_score = Some(prev_best.max(summary.score as f64));
    next.tickets = next.tickets + summary.tickets;
    next.events = Some(next_events);

    ApplyAntRewardsResult {
        state: next,
        summary,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use rand::SeedableRng;
    use rand_chacha::ChaCha8Rng;

    use crate::catalog::global_catalog;
    use crate::systems::amulets::{
        forge_or_reroll_ant_amulet, get_amulet_bonuses, get_ant_amulet_eligible_tier,
    };
    use crate::systems::economy::get_crit_stats;
    use crate::systems::items::{create_initial_consumable_items, create_initial_inventory};
    use crate::types::{
        AmuletKind, BackpackId, BeeSpeciesId, FieldId, GameStats, OwnedBee, PollenByColor, ToolId,
    };

    fn make_test_state(now_ms: u64) -> GameSaveState {
        GameSaveState {
            save_version: 10,
            last_saved_at_ms: Some(now_ms),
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
            language: None,
        }
    }

    #[test]
    fn phase_7_memory_match_minigame_ant_challenge_and_ant_amulet() {
        // Из `src/game/logic.test.ts` L2286-2378
        let cat = global_catalog().expect("catalog");
        let mut rng = ChaCha8Rng::seed_from_u64(123);
        assert_eq!(cat.events.memory_match_tiers.len(), 3);
        assert_eq!(cat.events.ant_mob_variants.len(), 5);
        assert_eq!(cat.amulets.ant_amulet_tiers.len(), 5);
        assert!(cat.amulets.amulet_kinds.contains(&AmuletKind::Ant));

        let mut s = make_test_state(10_000);
        s.honey = 200_000.0;
        s.tickets = 50.0;
        s.hive_slots = 25;
        s.bees = (0..25)
            .map(|i| OwnedBee {
                uid: format!("mm-{i}"),
                species_id: BeeSpeciesId::Basic,
                level: 4,
                xp: Some(0.0),
                hive_slot: Some(i),
                gifted: None,
            })
            .collect();

        for tier in &cat.events.memory_match_tiers {
            let mut seed = 0.13_f64;
            let board = create_memory_match_board_with_sampler(cat, tier.id, || {
                seed = (seed * 9301.0 + 49297.0) % 233280.0;
                seed / 233280.0
            })
            .expect("board");
            assert_eq!(board.len(), tier.pairs_count * 2);
            let mut pair_counts: BTreeMap<String, usize> = BTreeMap::new();
            for card in &board {
                *pair_counts.entry(card.pair_id.clone()).or_insert(0) += 1;
            }
            for cnt in pair_counts.values() {
                assert_eq!(*cnt, 2);
            }
        }

        let honey_before = s.honey;
        let mm_start =
            start_memory_match_session_with_sampler(cat, &s, MemoryMatchTierId::Extreme, 50_000, || {
                0.25
            })
            .expect("mm start");
        assert!(mm_start.ok);
        assert_eq!(mm_start.cards.len(), 20);
        s = mm_start.state;
        assert_eq!(
            s.honey,
            honey_before - cat.events.memory_match_tiers[2].honey_cost
        );
        assert_eq!(
            can_play_memory_match(cat, &s, MemoryMatchTierId::Extreme, 60_000)
                .expect("can play")
                .reason,
            Some(MemoryMatchPlayFailReason::Cooldown)
        );

        let tickets_before = s.tickets;
        s = apply_memory_match_completion(
            cat,
            &s,
            &[
                MemoryMatchRewardDef {
                    item_id: MemoryMatchRewardItemId::Currency(MemoryMatchCurrency::Tickets),
                    amount: 18.0,
                    label: "18 билетов".to_string(),
                    weight: 1.0,
                    color: "#FBBF24".to_string(),
                },
                MemoryMatchRewardDef {
                    item_id: MemoryMatchRewardItemId::Item(ItemId::DiamondEgg),
                    amount: 1.0,
                    label: "Алмазное яйцо".to_string(),
                    weight: 1.0,
                    color: "#38BDF8".to_string(),
                },
            ],
        );
        assert_eq!(s.tickets, tickets_before + 18.0);
        assert_eq!(get_item_count(cat, &s, ItemId::DiamondEgg), 1);

        assert_eq!(get_item_count(cat, &s, ItemId::AntPass), 1);
        let free_ant = claim_free_ant_pass(cat, &s, 100_000);
        assert!(free_ant.ok);
        assert_eq!(get_item_count(cat, &free_ant.state, ItemId::AntPass), 2);
        assert_eq!(
            get_ant_pass_free_cooldown_remaining_sec(cat, &free_ant.state, 100_000),
            cat.events.ant_pass_free_cooldown_sec
        );
        assert!(!claim_free_ant_pass(cat, &free_ant.state, 120_000).ok);

        let bought_honey = buy_ant_pass(cat, &free_ant.state, AntPassPayment::Honey);
        assert!(!bought_honey.ok);
        assert_eq!(bought_honey.reason, Some(BuyAntPassFailReason::TicketsOnly));
        let bought_tickets = buy_ant_pass(cat, &free_ant.state, AntPassPayment::Tickets);
        assert!(bought_tickets.ok);
        assert_eq!(
            bought_tickets.state.tickets,
            free_ant.state.tickets - cat.events.ant_pass_ticket_cost
        );
        s = bought_tickets.state;

        assert!(can_start_ant_challenge(cat, &s).ok);
        let started_ant = start_ant_challenge_save(cat, &s, 200_000);
        assert!(started_ant.ok);
        assert_eq!(
            get_item_count(cat, &started_ant.state, ItemId::AntPass),
            get_item_count(cat, &s, ItemId::AntPass) - 1
        );
        s = started_ant.state;

        let ant_finish = apply_ant_challenge_rewards(cat, &s, 420.0, 265_000, Some(0.4), &mut rng);
        assert_eq!(ant_finish.summary.rank_label, get_ant_rank_label(420));
        assert!(ant_finish.summary.is_new_record);
        s = ant_finish.state;
        assert_eq!(s.events.as_ref().and_then(|e| e.best_ant_score), Some(420.0));

        let ant_tier = get_ant_amulet_eligible_tier(cat, &s).expect("ant tier");
        assert_eq!(ant_tier.tier, 3);
        let base_crit_stats = get_crit_stats(cat, None, &s.bees, 0.0, Some(&s));
        let forged_ant = forge_or_reroll_ant_amulet(cat, &s, Some(0.5), Some(0.5), &mut rng);
        assert!(forged_ant.ok);
        s = forged_ant.state;
        assert_eq!(
            s.amulets
                .as_ref()
                .and_then(|m| m.get(&AmuletKind::Ant))
                .map(|a| a.tier),
            Some(3)
        );
        assert!(get_amulet_bonuses(cat, Some(&s)).crit_power_bonus > 0.0);
        assert!(
            get_crit_stats(cat, None, &s.bees, 0.0, Some(&s)).crit_multiplier
                > base_crit_stats.crit_multiplier
        );
        assert_eq!(cat.events.ant_challenge_required_bees, 10);
    }
}

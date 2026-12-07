//! Мировые события и расписание: Sprouts, Honey Storm, Stick Bug, Meteor Shower, Gumdrop Rain (`src/game/systems/events.ts`, части 1–2/2).

use rand::RngExt;

use crate::catalog::GameCatalog;
use crate::error::{CoreError, CoreResult};
use crate::i18n::pick;
use crate::math::js_round;
use crate::systems::economy::add_direct_honey;
use crate::systems::items::add_inventory_item;
use crate::systems::realtime::{clamp_now_ms, get_remaining_seconds, is_cooldown_ready};
use crate::types::{
    AppLanguage, DominantColor, FieldDef, GameSaveState, ItemId, RarityTier, ScheduledEventStatus,
    ScheduledWorldEventId, SproutTierDef, SproutTierId,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SproutItemDrop {
    pub item_id: ItemId,
    pub count: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SproutRewardSummary {
    pub tier_id: SproutTierId,
    pub honey: f64,
    pub treats: f64,
    pub tickets: f64,
    pub items: Vec<SproutItemDrop>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct StickBugRewardSummary {
    pub honey: f64,
    pub treats: f64,
    pub tickets: f64,
    pub rank_label: String,
    pub is_new_record: bool,
    pub items: Vec<SproutItemDrop>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ApplyStickBugResult {
    pub state: GameSaveState,
    pub summary: StickBugRewardSummary,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventStartFailReason {
    NeedBees,
    Cooldown,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EventCheckResult {
    pub ok: bool,
    pub reason: Option<EventStartFailReason>,
    pub remaining_sec: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct EventStartResult {
    pub ok: bool,
    pub reason: Option<EventStartFailReason>,
    pub state: GameSaveState,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MeteorDropReward {
    pub honey: f64,
    pub treats: f64,
    pub tickets: f64,
    pub item_id: Option<ItemId>,
    pub item_count: Option<u32>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GumdropDropReward {
    pub honey: f64,
    pub gumdrops: u32,
    pub glue: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ActiveWorldEventFlags {
    pub sprout_active: bool,
    pub sprout_remaining_sec: f64,
    pub honeystorm_remaining_sec: f64,
    pub meteor_shower_remaining_sec: f64,
    pub gumdrop_rain_remaining_sec: f64,
    pub stick_bug_remaining_sec: f64,
    pub mondo_chick_active: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WorldEventCardMeta {
    pub glyph: &'static str,
    pub reward_summary: &'static str,
}

/// Выбирает тир ростка (Sprout) по весам каталога (1:1 `rollSproutTier`).
pub fn roll_sprout_tier<'a>(
    catalog: &'a GameCatalog,
    rng_override: Option<f64>,
    special_weight_mult: f64,
    rng: &mut impl RngExt,
) -> CoreResult<&'a SproutTierDef> {
    let first = catalog
        .events
        .sprout_tiers
        .first()
        .ok_or_else(|| CoreError::InvalidState("catalog.events.sprout_tiers is empty".into()))?;
    let raw_rng = rng_override.unwrap_or_else(|| rng.random::<f64>());
    let safe_rng = if raw_rng.is_finite() { raw_rng } else { 0.0 }.clamp(0.0, 0.999999);
    let mult = 1.0_f64.max(special_weight_mult);

    let weighted: Vec<(&'a SproutTierDef, f64)> = catalog
        .events
        .sprout_tiers
        .iter()
        .map(|tier| {
            let weight = if tier.id == SproutTierId::Normal {
                tier.weight
            } else {
                tier.weight * mult
            };
            (tier, weight)
        })
        .collect();
    let total: f64 = weighted.iter().map(|(_, w)| *w).sum();
    if total <= 0.0 {
        return Ok(first);
    }

    let mut cursor = safe_rng * total;
    for (tier, weight) in weighted {
        cursor -= weight;
        if cursor <= 0.0 {
            return Ok(tier);
        }
    }
    Ok(first)
}

/// Целевой объём пыльцы для раскрытия ростка на заданном поле (1:1 `computeSproutPollenTarget`).
pub fn compute_sprout_pollen_target(
    catalog: &GameCatalog,
    field: &FieldDef,
    tier_id: SproutTierId,
) -> CoreResult<f64> {
    let first = catalog
        .events
        .sprout_tiers
        .first()
        .ok_or_else(|| CoreError::InvalidState("catalog.events.sprout_tiers is empty".into()))?;
    let tier = catalog.sprout_tier_by_id.get(&tier_id).unwrap_or(first);
    let field_factor = 1.0_f64.max(field.pollen_mult).powf(1.35);
    Ok(300.0_f64.max(js_round(900.0 * field_factor * tier.pollen_mult)))
}

/// Вычисляет награды за собранный росток (1:1 `computeSproutRewards`).
pub fn compute_sprout_rewards(
    catalog: &GameCatalog,
    tier_id: SproutTierId,
    field: &FieldDef,
    rng_override: Option<f64>,
    rng: &mut impl RngExt,
) -> CoreResult<SproutRewardSummary> {
    let first = catalog
        .events
        .sprout_tiers
        .first()
        .ok_or_else(|| CoreError::InvalidState("catalog.events.sprout_tiers is empty".into()))?;
    let tier = catalog.sprout_tier_by_id.get(&tier_id).unwrap_or(first);
    let r = rng_override.unwrap_or_else(|| rng.random::<f64>());
    let field_factor = 1.0_f64.max(field.pollen_mult).powf(1.3);
    let honey = 150.0_f64.max(js_round(280.0 * field_factor * tier.reward_mult));
    let treats = 3.0_f64.max(js_round(4.0 * tier.reward_mult));
    let tickets = match tier_id {
        SproutTierId::Supreme => 12.0,
        SproutTierId::Legendary => 6.0,
        SproutTierId::Epic => 3.0,
        SproutTierId::Rare => 2.0,
        _ => 1.0,
    };

    let field_berry = match field.dominant_color {
        DominantColor::Red => ItemId::Strawberry,
        DominantColor::Blue => ItemId::Blueberry,
        _ => ItemId::Pineapple,
    };

    let mut items = Vec::new();
    match tier_id {
        SproutTierId::Normal => {
            items.push(SproutItemDrop {
                item_id: ItemId::RoyalJelly,
                count: 1,
            });
            items.push(SproutItemDrop {
                item_id: field_berry,
                count: 2,
            });
            items.push(SproutItemDrop {
                item_id: ItemId::SunflowerSeed,
                count: 2,
            });
        }
        SproutTierId::Rare => {
            items.push(SproutItemDrop {
                item_id: ItemId::RoyalJelly,
                count: 2,
            });
            items.push(SproutItemDrop {
                item_id: ItemId::Oil,
                count: 1,
            });
            items.push(SproutItemDrop {
                item_id: field_berry,
                count: 3,
            });
        }
        SproutTierId::Epic => {
            items.push(SproutItemDrop {
                item_id: ItemId::RoyalJelly,
                count: 3,
            });
            items.push(SproutItemDrop {
                item_id: ItemId::MagicBean,
                count: 1,
            });
            items.push(SproutItemDrop {
                item_id: if r < 0.5 {
                    ItemId::Oil
                } else {
                    ItemId::Enzymes
                },
                count: 1,
            });
        }
        SproutTierId::Legendary => {
            items.push(SproutItemDrop {
                item_id: ItemId::RoyalJelly,
                count: 5,
            });
            items.push(SproutItemDrop {
                item_id: ItemId::MagicBean,
                count: 1,
            });
            items.push(SproutItemDrop {
                item_id: if r < 0.25 {
                    ItemId::DiamondEgg
                } else {
                    ItemId::GoldEgg
                },
                count: 1,
            });
        }
        SproutTierId::Supreme => {
            items.push(SproutItemDrop {
                item_id: ItemId::StarJelly,
                count: 1,
            });
            items.push(SproutItemDrop {
                item_id: ItemId::RoyalJelly,
                count: 6,
            });
            items.push(SproutItemDrop {
                item_id: ItemId::MagicBean,
                count: 2,
            });
            items.push(SproutItemDrop {
                item_id: ItemId::DiamondEgg,
                count: 1,
            });
        }
        SproutTierId::Gummy => {
            items.push(SproutItemDrop {
                item_id: ItemId::Gumdrops,
                count: 6,
            });
            items.push(SproutItemDrop {
                item_id: ItemId::Glue,
                count: 1,
            });
            items.push(SproutItemDrop {
                item_id: ItemId::RoyalJelly,
                count: 2,
            });
        }
        SproutTierId::Moon => {
            items.push(SproutItemDrop {
                item_id: ItemId::MoonCharm,
                count: 5,
            });
            items.push(SproutItemDrop {
                item_id: ItemId::Glitter,
                count: 1,
            });
            items.push(SproutItemDrop {
                item_id: ItemId::RoyalJelly,
                count: 2,
            });
        }
    }

    Ok(SproutRewardSummary {
        tier_id,
        honey,
        treats,
        tickets,
        items,
    })
}

/// Применяет награды ростка и обновляет таймстамп `lastSproutAtMs` (1:1 `applySproutRewards`).
pub fn apply_sprout_rewards(
    catalog: &GameCatalog,
    state: &GameSaveState,
    rewards: &SproutRewardSummary,
    now_ms: u64,
) -> GameSaveState {
    let mut next = add_direct_honey(state, rewards.honey);
    next = add_inventory_item(catalog, &next, ItemId::Treat, rewards.treats as i64);
    let mut next_events = next.events.clone().unwrap_or_default();
    next_events.last_sprout_at_ms = Some(clamp_now_ms(
        Some(now_ms as f64),
        next.last_saved_at_ms.unwrap_or(0),
    ));
    next.tickets = next.tickets + rewards.tickets;
    next.events = Some(next_events);
    for drop in &rewards.items {
        next = add_inventory_item(catalog, &next, drop.item_id, drop.count as i64);
    }
    next
}

/// Случайно выбирает открытое по воротам поле для спавна ростка (1:1 `pickSproutField`).
pub fn pick_sprout_field<'a>(
    catalog: &'a GameCatalog,
    state: &GameSaveState,
    rng_override: Option<f64>,
    rng: &mut impl RngExt,
) -> CoreResult<&'a FieldDef> {
    let first = catalog
        .world
        .fields
        .first()
        .ok_or_else(|| CoreError::InvalidState("catalog.world.fields is empty".into()))?;
    let bee_count = state.bees.len() as u32;
    let unlocked: Vec<&'a FieldDef> = catalog
        .world
        .fields
        .iter()
        .filter(|f| bee_count >= f.required_bees)
        .collect();
    let pool = if unlocked.is_empty() {
        vec![first]
    } else {
        unlocked
    };
    let raw_rng = rng_override.unwrap_or_else(|| rng.random::<f64>());
    let safe_rng = if raw_rng.is_finite() { raw_rng } else { 0.0 }.clamp(0.0, 0.999999);
    let idx = ((safe_rng * (pool.len() as f64)).floor() as usize).min(pool.len() - 1);
    Ok(pool.get(idx).copied().unwrap_or(first))
}

/// Остаток кулдауна Медового шторма в секундах (1:1 `getHoneystormCooldownRemainingSec`).
pub fn get_honeystorm_cooldown_remaining_sec(
    catalog: &GameCatalog,
    state: &GameSaveState,
    now_ms: u64,
) -> f64 {
    get_remaining_seconds(
        state.events.as_ref().and_then(|e| e.last_honeystorm_at_ms),
        catalog.events.honeystorm_cooldown_sec,
        now_ms,
    )
}

/// Проверяет возможность запуска Медового шторма (1:1 `canStartHoneystorm`).
pub fn can_start_honeystorm(
    catalog: &GameCatalog,
    state: &GameSaveState,
    now_ms: u64,
) -> EventCheckResult {
    let remaining_sec = get_honeystorm_cooldown_remaining_sec(catalog, state, now_ms);
    if (state.bees.len() as u32) < catalog.events.honeystorm_required_bees {
        return EventCheckResult {
            ok: false,
            reason: Some(EventStartFailReason::NeedBees),
            remaining_sec,
        };
    }
    if !is_cooldown_ready(
        state.events.as_ref().and_then(|e| e.last_honeystorm_at_ms),
        catalog.events.honeystorm_cooldown_sec,
        now_ms,
    ) {
        return EventCheckResult {
            ok: false,
            reason: Some(EventStartFailReason::Cooldown),
            remaining_sec,
        };
    }
    EventCheckResult {
        ok: true,
        reason: None,
        remaining_sec: 0.0,
    }
}

/// Фиксирует запуск Медового шторма в сохранении (1:1 `startHoneystormSave`).
pub fn start_honeystorm_save(
    catalog: &GameCatalog,
    state: &GameSaveState,
    now_ms: u64,
) -> EventStartResult {
    let check = can_start_honeystorm(catalog, state, now_ms);
    if !check.ok {
        return EventStartResult {
            ok: false,
            reason: check.reason,
            state: state.clone(),
        };
    }
    let stamp = clamp_now_ms(Some(now_ms as f64), state.last_saved_at_ms.unwrap_or(0));
    let mut next_state = state.clone();
    let mut next_events = next_state.events.clone().unwrap_or_default();
    next_events.last_honeystorm_at_ms = Some(stamp);
    next_state.events = Some(next_events);
    EventStartResult {
        ok: true,
        reason: None,
        state: next_state,
    }
}

/// Остаток кулдауна Жука-палочника в секундах (1:1 `getStickBugCooldownRemainingSec`).
pub fn get_stick_bug_cooldown_remaining_sec(
    catalog: &GameCatalog,
    state: &GameSaveState,
    now_ms: u64,
) -> f64 {
    get_remaining_seconds(
        state.events.as_ref().and_then(|e| e.last_stick_bug_at_ms),
        catalog.events.stick_bug_cooldown_sec,
        now_ms,
    )
}

/// Проверяет возможность запуска испытания Жука-палочника (1:1 `canStartStickBug`).
pub fn can_start_stick_bug(
    catalog: &GameCatalog,
    state: &GameSaveState,
    now_ms: u64,
) -> EventCheckResult {
    let remaining_sec = get_stick_bug_cooldown_remaining_sec(catalog, state, now_ms);
    if (state.bees.len() as u32) < catalog.events.stick_bug_required_bees {
        return EventCheckResult {
            ok: false,
            reason: Some(EventStartFailReason::NeedBees),
            remaining_sec,
        };
    }
    if !is_cooldown_ready(
        state.events.as_ref().and_then(|e| e.last_stick_bug_at_ms),
        catalog.events.stick_bug_cooldown_sec,
        now_ms,
    ) {
        return EventCheckResult {
            ok: false,
            reason: Some(EventStartFailReason::Cooldown),
            remaining_sec,
        };
    }
    EventCheckResult {
        ok: true,
        reason: None,
        remaining_sec: 0.0,
    }
}

/// Фиксирует запуск испытания Жука-палочника в сохранении (1:1 `startStickBugSave`).
pub fn start_stick_bug_save(
    catalog: &GameCatalog,
    state: &GameSaveState,
    now_ms: u64,
) -> EventStartResult {
    let check = can_start_stick_bug(catalog, state, now_ms);
    if !check.ok {
        return EventStartResult {
            ok: false,
            reason: check.reason,
            state: state.clone(),
        };
    }
    let stamp = clamp_now_ms(Some(now_ms as f64), state.last_saved_at_ms.unwrap_or(0));
    let mut next_state = state.clone();
    let mut next_events = next_state.events.clone().unwrap_or_default();
    next_events.last_stick_bug_at_ms = Some(stamp);
    next_state.events = Some(next_events);
    EventStartResult {
        ok: true,
        reason: None,
        state: next_state,
    }
}

/// Масштабированный максимум HP Жука-палочника по размеру роя (1:1 `computeStickBugMaxHp`).
pub fn compute_stick_bug_max_hp(catalog: &GameCatalog, bee_count: usize) -> f64 {
    let extra_bees = 0.0_f64.max((bee_count as f64) - 5.0);
    js_round(catalog.events.stick_bug_base_hp * (1.0 + extra_bees * 0.24))
}

/// Вычисляет награды и ранг трофея за нанесённый Жуку-палочнику урон (1:1 `computeStickBugRewards`).
pub fn compute_stick_bug_rewards_localized(
    total_damage: f64,
    best_prev: f64,
    bee_count: usize,
    lang: AppLanguage,
) -> StickBugRewardSummary {
    let dmg = 0.0_f64.max(js_round(total_damage));
    let is_new_record = dmg > best_prev;
    let scale = 1.0 + 0.0_f64.max((bee_count as f64) - 5.0) * 0.08;
    let honey = 250.0_f64.max(js_round((450.0 + dmg * 0.85) * scale));
    let treats = 5.0_f64.max(js_round(8.0 + dmg / 260.0));
    let tickets = if dmg >= 5000.0 {
        10.0
    } else if dmg >= 2500.0 {
        6.0
    } else if dmg >= 1000.0 {
        3.0
    } else {
        2.0
    };
    let rank_label = if dmg >= 5000.0 {
        crate::i18n::pick(lang, "Золотой трофей", "Gold Trophy")
    } else if dmg >= 2500.0 {
        crate::i18n::pick(lang, "Серебряный трофей", "Silver Trophy")
    } else if dmg >= 1000.0 {
        crate::i18n::pick(lang, "Бронзовый трофей", "Bronze Trophy")
    } else {
        crate::i18n::pick(lang, "Участник испытания", "Challenge Participant")
    }
    .to_string();

    let mut items = vec![
        SproutItemDrop {
            item_id: ItemId::Gumdrops,
            count: if dmg >= 2500.0 { 4 } else { 2 },
        },
        SproutItemDrop {
            item_id: ItemId::MoonCharm,
            count: if dmg >= 1500.0 { 2 } else { 1 },
        },
    ];
    if dmg >= 1200.0 {
        items.push(SproutItemDrop {
            item_id: ItemId::Oil,
            count: if dmg >= 4000.0 { 2 } else { 1 },
        });
    }
    if dmg >= 3200.0 {
        items.push(SproutItemDrop {
            item_id: ItemId::StarJelly,
            count: 1,
        });
    } else if dmg >= 1000.0 {
        items.push(SproutItemDrop {
            item_id: ItemId::RoyalJelly,
            count: 2,
        });
    }

    StickBugRewardSummary {
        honey,
        treats,
        tickets,
        rank_label,
        is_new_record,
        items,
    }
}

pub fn compute_stick_bug_rewards(
    total_damage: f64,
    best_prev: f64,
    bee_count: usize,
) -> StickBugRewardSummary {
    compute_stick_bug_rewards_localized(total_damage, best_prev, bee_count, AppLanguage::Ru)
}

/// Применяет награды Жука-палочника и обновляет рекорд урона (1:1 `applyStickBugRewards`).
pub fn apply_stick_bug_rewards(
    catalog: &GameCatalog,
    state: &GameSaveState,
    total_damage: f64,
    now_ms: u64,
) -> ApplyStickBugResult {
    let prev_best = state
        .events
        .as_ref()
        .and_then(|e| e.best_stick_bug_damage)
        .unwrap_or(0.0);
    let summary = compute_stick_bug_rewards_localized(
        total_damage,
        prev_best,
        state.bees.len(),
        state.resolved_language(),
    );

    let mut next = add_direct_honey(state, summary.honey);
    next = add_inventory_item(catalog, &next, ItemId::Treat, summary.treats as i64);
    for drop in &summary.items {
        next = add_inventory_item(catalog, &next, drop.item_id, drop.count as i64);
    }

    let stamp = clamp_now_ms(Some(now_ms as f64), next.last_saved_at_ms.unwrap_or(0));
    let mut next_events = next.events.clone().unwrap_or_default();
    next_events.last_stick_bug_at_ms = Some(stamp);
    next_events.best_stick_bug_damage = Some(prev_best.max(js_round(total_damage)));
    next.tickets = next.tickets + summary.tickets;
    next.events = Some(next_events);

    ApplyStickBugResult {
        state: next,
        summary,
    }
}

/// Проверяет доступ к Метеоритному дождю: достаточно пчёл или есть мифическая пчела (1:1 `hasMythicOrGreaterEventAccess`).
pub fn has_mythic_or_greater_event_access(catalog: &GameCatalog, state: &GameSaveState) -> bool {
    (state.bees.len() as u32) >= catalog.events.meteor_shower_required_bees
        || state.bees.iter().any(|b| {
            catalog
                .bee_species
                .get(&b.species_id)
                .is_some_and(|s| s.rarity == RarityTier::Mythic)
        })
}

/// Остаток кулдауна Метеоритного дождя в секундах (1:1 `getMeteorShowerCooldownRemainingSec`).
pub fn get_meteor_shower_cooldown_remaining_sec(
    catalog: &GameCatalog,
    state: &GameSaveState,
    now_ms: u64,
) -> f64 {
    get_remaining_seconds(
        state.events.as_ref().and_then(|e| e.last_meteor_shower_at_ms),
        catalog.events.meteor_shower_cooldown_sec,
        now_ms,
    )
}

/// Проверяет возможность запуска Метеоритного дождя (1:1 `canStartMeteorShower`).
pub fn can_start_meteor_shower(
    catalog: &GameCatalog,
    state: &GameSaveState,
    now_ms: u64,
) -> EventCheckResult {
    let remaining_sec = get_meteor_shower_cooldown_remaining_sec(catalog, state, now_ms);
    if !has_mythic_or_greater_event_access(catalog, state) {
        return EventCheckResult {
            ok: false,
            reason: Some(EventStartFailReason::NeedBees),
            remaining_sec,
        };
    }
    if !is_cooldown_ready(
        state.events.as_ref().and_then(|e| e.last_meteor_shower_at_ms),
        catalog.events.meteor_shower_cooldown_sec,
        now_ms,
    ) {
        return EventCheckResult {
            ok: false,
            reason: Some(EventStartFailReason::Cooldown),
            remaining_sec,
        };
    }
    EventCheckResult {
        ok: true,
        reason: None,
        remaining_sec: 0.0,
    }
}

/// Фиксирует запуск Метеоритного дождя в сохранении (1:1 `startMeteorShowerSave`).
pub fn start_meteor_shower_save(
    catalog: &GameCatalog,
    state: &GameSaveState,
    now_ms: u64,
) -> EventStartResult {
    let check = can_start_meteor_shower(catalog, state, now_ms);
    if !check.ok {
        return EventStartResult {
            ok: false,
            reason: check.reason,
            state: state.clone(),
        };
    }
    let stamp = clamp_now_ms(Some(now_ms as f64), state.last_saved_at_ms.unwrap_or(0));
    let mut next_state = state.clone();
    let mut next_events = next_state.events.clone().unwrap_or_default();
    next_events.last_meteor_shower_at_ms = Some(stamp);
    next_state.events = Some(next_events);
    EventStartResult {
        ok: true,
        reason: None,
        state: next_state,
    }
}

/// Награда за подбор одного метеоритного дропа (1:1 `computeMeteorDropReward`).
pub fn compute_meteor_drop_reward(
    bee_count: usize,
    rng_override: Option<f64>,
    rng: &mut impl RngExt,
) -> MeteorDropReward {
    let raw_rng = rng_override.unwrap_or_else(|| rng.random::<f64>());
    let safe_rng = if raw_rng.is_finite() { raw_rng } else { 0.0 }.clamp(0.0, 0.999999);
    let scale = 1.0 + 0.0_f64.max((bee_count as f64) - 5.0) * 0.14;
    let honey = js_round((85.0 + safe_rng * 95.0) * scale);
    let treats = if safe_rng > 0.4 { 2.0 } else { 1.0 };
    let tickets = if safe_rng > 0.84 { 1.0 } else { 0.0 };

    let (item_id, item_count) = if safe_rng > 0.96 {
        (Some(ItemId::StarJelly), Some(1))
    } else if safe_rng > 0.88 {
        (Some(ItemId::GoldEgg), Some(1))
    } else if safe_rng > 0.7 {
        (Some(ItemId::MoonCharm), Some(2))
    } else if safe_rng > 0.45 {
        (Some(ItemId::RoyalJelly), Some(1))
    } else {
        (None, None)
    };

    MeteorDropReward {
        honey,
        treats,
        tickets,
        item_id,
        item_count,
    }
}

/// Остаток кулдауна Ливня гамдропов в секундах (1:1 `getGumdropRainCooldownRemainingSec`).
pub fn get_gumdrop_rain_cooldown_remaining_sec(
    catalog: &GameCatalog,
    state: &GameSaveState,
    now_ms: u64,
) -> f64 {
    get_remaining_seconds(
        state.events.as_ref().and_then(|e| e.last_gumdrop_rain_at_ms),
        catalog.events.gumdrop_rain_cooldown_sec,
        now_ms,
    )
}

/// Проверяет возможность запуска Ливня гамдропов (1:1 `canStartGumdropRain`).
pub fn can_start_gumdrop_rain(
    catalog: &GameCatalog,
    state: &GameSaveState,
    now_ms: u64,
) -> EventCheckResult {
    let remaining_sec = get_gumdrop_rain_cooldown_remaining_sec(catalog, state, now_ms);
    if (state.bees.len() as u32) < catalog.events.gumdrop_rain_required_bees {
        return EventCheckResult {
            ok: false,
            reason: Some(EventStartFailReason::NeedBees),
            remaining_sec,
        };
    }
    if !is_cooldown_ready(
        state.events.as_ref().and_then(|e| e.last_gumdrop_rain_at_ms),
        catalog.events.gumdrop_rain_cooldown_sec,
        now_ms,
    ) {
        return EventCheckResult {
            ok: false,
            reason: Some(EventStartFailReason::Cooldown),
            remaining_sec,
        };
    }
    EventCheckResult {
        ok: true,
        reason: None,
        remaining_sec: 0.0,
    }
}

/// Фиксирует запуск Ливня гамдропов в сохранении (1:1 `startGumdropRainSave`).
pub fn start_gumdrop_rain_save(
    catalog: &GameCatalog,
    state: &GameSaveState,
    now_ms: u64,
) -> EventStartResult {
    let check = can_start_gumdrop_rain(catalog, state, now_ms);
    if !check.ok {
        return EventStartResult {
            ok: false,
            reason: check.reason,
            state: state.clone(),
        };
    }
    let stamp = clamp_now_ms(Some(now_ms as f64), state.last_saved_at_ms.unwrap_or(0));
    let mut next_state = state.clone();
    let mut next_events = next_state.events.clone().unwrap_or_default();
    next_events.last_gumdrop_rain_at_ms = Some(stamp);
    next_state.events = Some(next_events);
    EventStartResult {
        ok: true,
        reason: None,
        state: next_state,
    }
}

/// Награда за подбор одного падающего гамдропа (1:1 `computeGumdropDropReward`).
pub fn compute_gumdrop_drop_reward(
    bee_count: usize,
    rng_override: Option<f64>,
    rng: &mut impl RngExt,
) -> GumdropDropReward {
    let raw_rng = rng_override.unwrap_or_else(|| rng.random::<f64>());
    let safe_rng = if raw_rng.is_finite() { raw_rng } else { 0.0 }.clamp(0.0, 0.999999);
    let scale = 1.0 + 0.0_f64.max((bee_count as f64) - 5.0) * 0.08;
    GumdropDropReward {
        honey: js_round((25.0 + safe_rng * 40.0) * scale),
        gumdrops: if safe_rng > 0.72 { 2 } else { 1 },
        glue: if safe_rng > 0.93 { 1 } else { 0 },
    }
}

/// Агрегированное расписание всех 6 мировых событий для HUD и панели событий (1:1 `getScheduledEventsStatus`).
pub fn get_scheduled_events_status(
    catalog: &GameCatalog,
    state: &GameSaveState,
    active_flags: &ActiveWorldEventFlags,
    now_ms: u64,
) -> Vec<ScheduledEventStatus> {
    let lang = state.resolved_language();
    let bees_count = state.bees.len() as u32;
    let sprout_rem = get_remaining_seconds(
        state.events.as_ref().and_then(|e| e.last_sprout_at_ms),
        catalog.events.sprout_spawn_interval_sec,
        now_ms,
    );
    let honey_rem = get_honeystorm_cooldown_remaining_sec(catalog, state, now_ms);
    let meteor_rem = get_meteor_shower_cooldown_remaining_sec(catalog, state, now_ms);
    let gumdrop_rem = get_gumdrop_rain_cooldown_remaining_sec(catalog, state, now_ms);
    let stick_rem = get_stick_bug_cooldown_remaining_sec(catalog, state, now_ms);
    let mondo_rem = get_remaining_seconds(
        state.events.as_ref().and_then(|e| e.last_mondo_at_ms),
        catalog.events.mondo_chick_scheduler_sec,
        now_ms,
    );

    let meteor_unlocked = has_mythic_or_greater_event_access(catalog, state);
    let bees_unlock_hint = |req: u32| -> String {
        match lang {
            AppLanguage::Ru => format!("От {req} пчёл"),
            AppLanguage::En => format!("From {req} bees"),
        }
    };

    vec![
        ScheduledEventStatus {
            id: ScheduledWorldEventId::Sprout,
            name: pick(lang, "Дикий росток (Sprout)", "Wild Sprout").to_string(),
            unlocked: true,
            unlock_hint: pick(lang, "Доступен сразу", "Available immediately").to_string(),
            active: active_flags.sprout_active,
            ready: !active_flags.sprout_active && sprout_rem <= 0.0,
            remaining_cooldown_sec: sprout_rem,
            active_remaining_sec: active_flags.sprout_remaining_sec,
            interval_sec: catalog.events.sprout_spawn_interval_sec,
            color: "#4ADE80".to_string(),
        },
        ScheduledEventStatus {
            id: ScheduledWorldEventId::GumdropRain,
            name: pick(lang, "Ливень гамдропов", "Gumdrop Rain").to_string(),
            unlocked: bees_count >= catalog.events.gumdrop_rain_required_bees,
            unlock_hint: bees_unlock_hint(catalog.events.gumdrop_rain_required_bees),
            active: active_flags.gumdrop_rain_remaining_sec > 0.0,
            ready: bees_count >= catalog.events.gumdrop_rain_required_bees
                && active_flags.gumdrop_rain_remaining_sec <= 0.0
                && gumdrop_rem <= 0.0,
            remaining_cooldown_sec: gumdrop_rem,
            active_remaining_sec: active_flags.gumdrop_rain_remaining_sec,
            interval_sec: catalog.events.gumdrop_rain_cooldown_sec,
            color: "#F472B6".to_string(),
        },
        ScheduledEventStatus {
            id: ScheduledWorldEventId::Honeystorm,
            name: pick(lang, "Медовый шторм (Honeystorm)", "Honeystorm").to_string(),
            unlocked: bees_count >= catalog.events.honeystorm_required_bees,
            unlock_hint: bees_unlock_hint(catalog.events.honeystorm_required_bees),
            active: active_flags.honeystorm_remaining_sec > 0.0,
            ready: bees_count >= catalog.events.honeystorm_required_bees
                && active_flags.honeystorm_remaining_sec <= 0.0
                && honey_rem <= 0.0,
            remaining_cooldown_sec: honey_rem,
            active_remaining_sec: active_flags.honeystorm_remaining_sec,
            interval_sec: catalog.events.honeystorm_cooldown_sec,
            color: "#FACC15".to_string(),
        },
        ScheduledEventStatus {
            id: ScheduledWorldEventId::MeteorShower,
            name: pick(lang, "Метеоритный дождь", "Meteor Shower").to_string(),
            unlocked: meteor_unlocked,
            unlock_hint: match lang {
                AppLanguage::Ru => format!(
                    "От {} пчёл или Мифик",
                    catalog.events.meteor_shower_required_bees
                ),
                AppLanguage::En => format!(
                    "From {} bees or Mythic",
                    catalog.events.meteor_shower_required_bees
                ),
            },
            active: active_flags.meteor_shower_remaining_sec > 0.0,
            ready: meteor_unlocked
                && active_flags.meteor_shower_remaining_sec <= 0.0
                && meteor_rem <= 0.0,
            remaining_cooldown_sec: meteor_rem,
            active_remaining_sec: active_flags.meteor_shower_remaining_sec,
            interval_sec: catalog.events.meteor_shower_cooldown_sec,
            color: "#C084FC".to_string(),
        },
        ScheduledEventStatus {
            id: ScheduledWorldEventId::StickBug,
            name: pick(lang, "Жук-палочник", "Stick Bug").to_string(),
            unlocked: bees_count >= catalog.events.stick_bug_required_bees,
            unlock_hint: bees_unlock_hint(catalog.events.stick_bug_required_bees),
            active: active_flags.stick_bug_remaining_sec > 0.0,
            ready: bees_count >= catalog.events.stick_bug_required_bees
                && active_flags.stick_bug_remaining_sec <= 0.0
                && stick_rem <= 0.0,
            remaining_cooldown_sec: stick_rem,
            active_remaining_sec: active_flags.stick_bug_remaining_sec,
            interval_sec: catalog.events.stick_bug_cooldown_sec,
            color: "#84CC16".to_string(),
        },
        ScheduledEventStatus {
            id: ScheduledWorldEventId::MondoChick,
            name: pick(lang, "Мондо-цыплёнок (Mondo)", "Mondo Chick").to_string(),
            unlocked: bees_count >= 25,
            unlock_hint: pick(lang, "Вершина горы (25 пчёл)", "Mountain Top (25 bees)").to_string(),
            active: active_flags.mondo_chick_active,
            ready: bees_count >= 25 && !active_flags.mondo_chick_active && mondo_rem <= 0.0,
            remaining_cooldown_sec: mondo_rem,
            active_remaining_sec: 0.0,
            interval_sec: catalog.events.mondo_chick_scheduler_sec,
            color: "#F59E0B".to_string(),
        },
    ]
}

/// Возвращает короткий значок и описание наград мирового события для карточки карты на заданном языке.
pub fn get_world_event_card_meta_localized(
    id: ScheduledWorldEventId,
    lang: AppLanguage,
) -> WorldEventCardMeta {
    match id {
        ScheduledWorldEventId::Sprout => WorldEventCardMeta {
            glyph: "SPR",
            reward_summary: pick(
                lang,
                "Мед, угощения, билеты, яйца и бобы с ростка на поле",
                "Honey, treats, tickets, eggs and Magic Beans from field Sprouts",
            ),
        },
        ScheduledWorldEventId::GumdropRain => WorldEventCardMeta {
            glyph: "GUM",
            reward_summary: pick(
                lang,
                "Дождь гамдропов (+клей и липкая пыльца на поле)",
                "Gumdrop shower (+Glue and gummy pollen boost on the field)",
            ),
        },
        ScheduledWorldEventId::Honeystorm => WorldEventCardMeta {
            glyph: "HNY",
            reward_summary: pick(
                lang,
                "Падающие токены меда, билетов и угощений по карте",
                "Falling honey droplets, tickets and treats across the map",
            ),
        },
        ScheduledWorldEventId::MeteorShower => WorldEventCardMeta {
            glyph: "MTR",
            reward_summary: pick(
                lang,
                "Метеориты: мед, билеты, звездное желе и лунные амулеты",
                "Meteors: honey, tickets, Star Jelly and Moon Charms",
            ),
        },
        ScheduledWorldEventId::StickBug => WorldEventCardMeta {
            glyph: "STK",
            reward_summary: pick(
                lang,
                "Босс-челлендж: очки за урон, амулет Палочника и ресурсы",
                "Boss challenge: damage score, Stick Bug Amulet and resources",
            ),
        },
        ScheduledWorldEventId::MondoChick => WorldEventCardMeta {
            glyph: "MND",
            reward_summary: pick(
                lang,
                "Таймер босса на Вершине горы (35 пчёл): звездные награды",
                "Boss timer on Mountain Top (35 bees): star-tier rewards",
            ),
        },
    }
}

/// Возвращает короткий значок и описание наград мирового события для карточки карты.
pub fn get_world_event_card_meta(id: ScheduledWorldEventId) -> WorldEventCardMeta {
    get_world_event_card_meta_localized(id, AppLanguage::Ru)
}

/// Вычисляет прогресс таймера события в `[0.0, 1.0]` для полосы готовности/активности.
pub fn get_scheduled_event_progress_ratio(
    catalog: &GameCatalog,
    ev: &ScheduledEventStatus,
) -> f64 {
    if ev.active {
        let total = match ev.id {
            ScheduledWorldEventId::Sprout => catalog.events.sprout_lifetime_sec,
            ScheduledWorldEventId::GumdropRain => catalog.events.gumdrop_rain_duration_sec,
            ScheduledWorldEventId::Honeystorm => catalog.events.honeystorm_duration_sec,
            ScheduledWorldEventId::MeteorShower => catalog.events.meteor_shower_duration_sec,
            ScheduledWorldEventId::StickBug => catalog.events.stick_bug_duration_sec,
            ScheduledWorldEventId::MondoChick => 120.0,
        }
        .max(1.0);
        return (ev.active_remaining_sec / total).clamp(0.0, 1.0);
    }
    if !ev.unlocked {
        return 0.0;
    }
    if ev.ready || ev.interval_sec <= 0.0 {
        return 1.0;
    }
    (1.0 - ev.remaining_cooldown_sec / ev.interval_sec).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    use rand::SeedableRng;
    use rand_chacha::ChaCha8Rng;

    use crate::catalog::global_catalog;
    use crate::systems::items::{
        buy_special_shop_item, create_initial_consumable_items, create_initial_inventory,
        get_item_count,
    };
    use crate::systems::world::{get_field, is_field_gate_open};
    use crate::types::{
        BackpackId, BeeSpeciesId, FieldId, GameStats, OwnedBee,
        PollenByColor, ToolId,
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
    fn phase_3_special_shop_sprouts_honey_storm_and_stick_bug() {
        // Из `src/game/logic.test.ts` L1447-1523
        let cat = global_catalog().expect("catalog");
        let mut rng = ChaCha8Rng::seed_from_u64(42);
        assert_eq!(cat.events.special_shop_items.len(), 3);
        assert_eq!(cat.events.sprout_tiers.len(), 7);

        let mut s = make_test_state(10_000);
        s.honey = 5_000.0;
        s.tickets = 40.0;

        let buy_jelly = buy_special_shop_item(cat, &s, ItemId::RoyalJelly, 2);
        assert!(buy_jelly.ok);
        assert_eq!(get_item_count(cat, &buy_jelly.state, ItemId::RoyalJelly), 2);
        assert_eq!(buy_jelly.state.honey, 5_000.0 - 1700.0);

        let buy_bean = buy_special_shop_item(cat, &buy_jelly.state, ItemId::MagicBean, 1);
        assert!(buy_bean.ok);
        assert_eq!(get_item_count(cat, &buy_bean.state, ItemId::MagicBean), 1);
        assert_eq!(buy_bean.state.tickets, 35.0);
        s = buy_bean.state;

        assert_eq!(
            roll_sprout_tier(cat, Some(0.01), 1.0, &mut rng)
                .expect("tier")
                .id,
            SproutTierId::Normal
        );
        assert_eq!(
            roll_sprout_tier(cat, Some(0.995), 2.5, &mut rng)
                .expect("tier")
                .id,
            SproutTierId::Moon
        );
        let picked_field = pick_sprout_field(cat, &s, Some(0.5), &mut rng).expect("field");
        assert!(is_field_gate_open(&s, picked_field.required_bees));
        let target_pollen =
            compute_sprout_pollen_target(cat, picked_field, SproutTierId::Epic).expect("target");
        assert!(
            target_pollen
                > compute_sprout_pollen_target(cat, picked_field, SproutTierId::Normal)
                    .expect("normal target")
        );
        let clover = get_field(cat, FieldId::Clover).expect("clover");
        let sprout_rewards =
            compute_sprout_rewards(cat, SproutTierId::Legendary, clover, Some(0.2), &mut rng)
                .expect("rewards");
        assert!(sprout_rewards.honey > 0.0 && sprout_rewards.tickets >= 6.0);
        let after_sprout = apply_sprout_rewards(cat, &s, &sprout_rewards, 50_000);
        assert_eq!(
            after_sprout.events.as_ref().and_then(|e| e.last_sprout_at_ms),
            Some(50_000)
        );
        assert!(get_item_count(cat, &after_sprout, ItemId::MagicBean) >= 2);

        assert_eq!(
            can_start_honeystorm(cat, &after_sprout, 50_000).reason,
            Some(EventStartFailReason::NeedBees)
        );
        let mut hive5 = after_sprout.clone();
        hive5.hive_slots = 10;
        hive5.bees = (0..cat.events.honeystorm_required_bees)
            .map(|i| OwnedBee {
                uid: format!("hs-{i}"),
                species_id: BeeSpeciesId::Basic,
                level: 2,
                xp: Some(0.0),
                hive_slot: Some(i),
                gifted: None,
            })
            .collect();
        assert!(can_start_honeystorm(cat, &hive5, 50_000).ok);
        let hs_start = start_honeystorm_save(cat, &hive5, 50_000);
        assert!(hs_start.ok);
        assert_eq!(
            get_honeystorm_cooldown_remaining_sec(cat, &hs_start.state, 60_000),
            cat.events.honeystorm_cooldown_sec - 10.0
        );
        assert_eq!(
            can_start_honeystorm(cat, &hs_start.state, 60_000).reason,
            Some(EventStartFailReason::Cooldown)
        );
        assert!(
            can_start_honeystorm(
                cat,
                &hs_start.state,
                50_000 + (cat.events.honeystorm_cooldown_sec as u64) * 1000
            )
            .ok
        );

        assert_eq!(
            can_start_stick_bug(cat, &hs_start.state, 60_000).reason,
            Some(EventStartFailReason::NeedBees)
        );
        let mut hive10 = hs_start.state.clone();
        hive10.hive_slots = 10;
        hive10.bees = (0..cat.events.stick_bug_required_bees)
            .map(|i| OwnedBee {
                uid: format!("sb-{i}"),
                species_id: BeeSpeciesId::Brave,
                level: 3,
                xp: Some(0.0),
                hive_slot: Some(i),
                gifted: None,
            })
            .collect();
        assert!(compute_stick_bug_max_hp(cat, 10) > compute_stick_bug_max_hp(cat, 5));
        let sb_start = start_stick_bug_save(cat, &hive10, 70_000);
        assert!(sb_start.ok);
        assert_eq!(
            get_stick_bug_cooldown_remaining_sec(cat, &sb_start.state, 80_000),
            cat.events.stick_bug_cooldown_sec - 10.0
        );
        let sb_done = apply_stick_bug_rewards(cat, &sb_start.state, 3500.0, 130_000);
        assert_eq!(sb_done.summary.rank_label, "Серебряный трофей");
        assert!(sb_done.summary.is_new_record);
        assert_eq!(
            sb_done.state.events.as_ref().and_then(|e| e.best_stick_bug_damage),
            Some(3500.0)
        );
        assert!(get_item_count(cat, &sb_done.state, ItemId::StarJelly) >= 1);
    }

    #[test]
    fn phase_7_world_event_scheduler_meteor_shower_and_gumdrop_rain() {
        // Из `src/game/logic.test.ts` L2208-2284
        let cat = global_catalog().expect("catalog");
        let mut rng = ChaCha8Rng::seed_from_u64(77);
        let base_now: u64 = 1_797_422_400_000;
        let mut s = make_test_state(base_now);

        assert_eq!(
            can_start_gumdrop_rain(cat, &s, base_now).reason,
            Some(EventStartFailReason::NeedBees)
        );
        assert_eq!(
            can_start_meteor_shower(cat, &s, base_now).reason,
            Some(EventStartFailReason::NeedBees)
        );
        assert!(!has_mythic_or_greater_event_access(cat, &s));

        let mut with_mythic = s.clone();
        with_mythic.bees.push(OwnedBee {
            uid: "m-1".to_string(),
            species_id: BeeSpeciesId::Fuzzy,
            level: 1,
            xp: Some(0.0),
            hive_slot: Some(1),
            gifted: None,
        });
        assert!(has_mythic_or_greater_event_access(cat, &with_mythic));
        assert!(can_start_meteor_shower(cat, &with_mythic, base_now).ok);

        s.hive_slots = 12;
        s.bees = (0..cat.events.meteor_shower_required_bees)
            .map(|i| OwnedBee {
                uid: format!("ev-{i}"),
                species_id: BeeSpeciesId::Basic,
                level: 3,
                xp: Some(0.0),
                hive_slot: Some(i),
                gifted: None,
            })
            .collect();
        assert_eq!(cat.events.gumdrop_rain_required_bees, 5);
        assert!(can_start_gumdrop_rain(cat, &s, base_now).ok);
        assert!(can_start_meteor_shower(cat, &s, base_now).ok);

        let ms_start = start_meteor_shower_save(cat, &s, base_now);
        assert!(ms_start.ok);
        s = ms_start.state;
        let ms_blocked = can_start_meteor_shower(cat, &s, base_now + 30_000);
        assert!(!ms_blocked.ok);
        assert_eq!(ms_blocked.reason, Some(EventStartFailReason::Cooldown));
        assert_eq!(
            ms_blocked.remaining_sec,
            cat.events.meteor_shower_cooldown_sec - 30.0
        );

        let meteor_drop = compute_meteor_drop_reward(s.bees.len(), Some(0.97), &mut rng);
        assert!(meteor_drop.honey > 0.0);
        assert_eq!(meteor_drop.item_id, Some(ItemId::StarJelly));

        let gr_start = start_gumdrop_rain_save(cat, &s, base_now);
        assert!(gr_start.ok);
        s = gr_start.state;
        assert_eq!(
            can_start_gumdrop_rain(cat, &s, base_now + 10_000).remaining_sec,
            cat.events.gumdrop_rain_cooldown_sec - 10.0
        );
        let g_drop = compute_gumdrop_drop_reward(s.bees.len(), Some(0.95), &mut rng);
        assert!(g_drop.gumdrops >= 1);
        assert_eq!(g_drop.glue, 1);

        let schedule = get_scheduled_events_status(
            cat,
            &s,
            &ActiveWorldEventFlags {
                sprout_active: false,
                honeystorm_remaining_sec: 0.0,
                meteor_shower_remaining_sec: 25.0,
                gumdrop_rain_remaining_sec: 0.0,
                stick_bug_remaining_sec: 0.0,
                mondo_chick_active: false,
                sprout_remaining_sec: 0.0,
            },
            base_now + 30_000,
        );
        assert_eq!(schedule.len(), 6);
        let meteor_status = schedule
            .iter()
            .find(|e| e.id == ScheduledWorldEventId::MeteorShower)
            .expect("meteor");
        assert!(meteor_status.active);
        assert_eq!(meteor_status.active_remaining_sec, 25.0);
        let mondo_status = schedule
            .iter()
            .find(|e| e.id == ScheduledWorldEventId::MondoChick)
            .expect("mondo");
        assert!(!mondo_status.unlocked);

        for ev in &schedule {
            let meta = get_world_event_card_meta(ev.id);
            assert_eq!(meta.glyph.len(), 3);
            assert!(!meta.reward_summary.is_empty());
            let ratio = get_scheduled_event_progress_ratio(cat, ev);
            assert!((0.0..=1.0).contains(&ratio));
        }
    }
}

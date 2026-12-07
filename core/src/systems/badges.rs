//! Система значков, рангов «Кадет -> Грандмастер» и постоянных бонусов (`src/game/systems/badges.ts`).

use std::collections::HashSet;

use crate::catalog::GameCatalog;
use crate::systems::items::add_inventory_item;
use crate::types::{
    AchievementSaveState, BadgeDef, BadgeId, BadgeTierDef, GameSaveState,
};

#[derive(Debug, Clone, PartialEq)]
pub struct BadgeView<'a> {
    pub badge: &'a BadgeDef,
    pub value: f64,
    pub unlocked_tier: u8,
    pub claimed_tier: u8,
    pub active_tier_def: Option<&'a BadgeTierDef>,
    pub next_claimable_tier: Option<&'a BadgeTierDef>,
    pub next_target_tier: Option<&'a BadgeTierDef>,
    pub claimable_count: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClaimBadgeFailReason {
    Invalid,
    NotReady,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ClaimBadgeResult<'a> {
    pub ok: bool,
    pub state: GameSaveState,
    pub claimed_tier: Option<&'a BadgeTierDef>,
    pub reason: Option<ClaimBadgeFailReason>,
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct BadgeBonuses {
    pub pollen_bonus: f64,
    pub white_pollen_bonus: f64,
    pub blue_pollen_bonus: f64,
    pub red_pollen_bonus: f64,
    pub convert_bonus: f64,
    pub capacity_bonus: f64,
    pub attack_bonus: f64,
    pub speed_bonus: f64,
    pub crit_chance_bonus: f64,
    pub claimed_tiers_count: u32,
}

fn badge_id_as_str(badge_id: BadgeId) -> &'static str {
    match badge_id {
        BadgeId::Pollen => "pollen",
        BadgeId::White => "white",
        BadgeId::Blue => "blue",
        BadgeId::Red => "red",
        BadgeId::Honey => "honey",
        BadgeId::Battle => "battle",
        BadgeId::Hive => "hive",
    }
}

/// Ключ тира значка `"<badgeId>:<tier>"` (1:1 `makeBadgeTierKey`).
pub fn make_badge_tier_key(badge_id: BadgeId, tier: u8) -> String {
    format!("{}:{tier}", badge_id_as_str(badge_id))
}

/// Текущее значение метрики для указанного значка (1:1 `getBadgeMetricValue`).
pub fn get_badge_metric_value(state: Option<&GameSaveState>, badge_id: BadgeId) -> f64 {
    let Some(state) = state else {
        return 0.0;
    };
    match badge_id {
        BadgeId::Pollen => state.stats.total_pollen.floor(),
        BadgeId::White => state.stats.pollen_by_color.white.floor(),
        BadgeId::Blue => state.stats.pollen_by_color.blue.floor(),
        BadgeId::Red => state.stats.pollen_by_color.red.floor(),
        BadgeId::Honey => state.stats.total_honey.floor(),
        BadgeId::Battle => {
            (state.stats.mobs_defeated.unwrap_or(0) + state.stats.bosses_defeated.unwrap_or(0) * 5)
                as f64
        }
        BadgeId::Hive => {
            (state.bees.len() + state.bees.iter().filter(|b| b.gifted.unwrap_or(false)).count())
                as f64
        }
    }
}

/// Строит представления всех значков для UI/логики (1:1 `getBadgeViews`).
pub fn get_badge_views<'a>(
    catalog: &'a GameCatalog,
    state: Option<&GameSaveState>,
) -> Vec<BadgeView<'a>> {
    let claimed_set: HashSet<&str> = state
        .and_then(|s| s.achievements.as_ref())
        .map(|a| a.claimed_ids.iter().map(String::as_str).collect())
        .unwrap_or_default();

    catalog
        .badges
        .badges
        .iter()
        .map(|badge| {
            let value = get_badge_metric_value(state, badge.id);
            let mut unlocked_tier = 0u8;
            let mut claimed_tier = 0u8;
            let mut active_tier_def = None;
            let mut next_claimable_tier = None;
            let mut next_target_tier = None;
            let mut claimable_count = 0u32;

            for tier_def in &badge.tiers {
                let reached = value >= tier_def.target;
                let key = make_badge_tier_key(badge.id, tier_def.tier);
                let is_claimed = claimed_set.contains(key.as_str());
                if reached {
                    unlocked_tier = tier_def.tier;
                }
                if is_claimed {
                    claimed_tier = tier_def.tier;
                    active_tier_def = Some(tier_def);
                } else if reached {
                    claimable_count += 1;
                    if next_claimable_tier.is_none() {
                        next_claimable_tier = Some(tier_def);
                    }
                } else if next_target_tier.is_none() {
                    next_target_tier = Some(tier_def);
                }
            }

            if next_target_tier.is_none() {
                next_target_tier = badge.tiers.last();
            }

            BadgeView {
                badge,
                value,
                unlocked_tier,
                claimed_tier,
                active_tier_def,
                next_claimable_tier,
                next_target_tier,
                claimable_count,
            }
        })
        .collect()
}

/// Суммарное количество доступных к получению тиров значков (1:1 `getClaimableBadgesCount`).
pub fn get_claimable_badges_count(catalog: &GameCatalog, state: Option<&GameSaveState>) -> u32 {
    get_badge_views(catalog, state)
        .into_iter()
        .map(|v| v.claimable_count)
        .sum()
}

/// Синхронизирует `achievements.unlocked_ids` в соответствии с текущими метриками (1:1 `syncUnlockedBadges`).
pub fn sync_unlocked_badges(catalog: &GameCatalog, state: &GameSaveState) -> GameSaveState {
    let mut unlocked: Vec<String> = state
        .achievements
        .as_ref()
        .map(|a| {
            let mut dedup = Vec::with_capacity(a.unlocked_ids.len());
            for id in &a.unlocked_ids {
                if !dedup.contains(id) {
                    dedup.push(id.clone());
                }
            }
            dedup
        })
        .unwrap_or_default();
    let prev_claimed: Vec<String> = state
        .achievements
        .as_ref()
        .map(|a| a.claimed_ids.clone())
        .unwrap_or_default();
    let mut changed = false;

    for badge in &catalog.badges.badges {
        let val = get_badge_metric_value(Some(state), badge.id);
        for t in &badge.tiers {
            if val >= t.target {
                let key = make_badge_tier_key(badge.id, t.tier);
                if !unlocked.contains(&key) {
                    unlocked.push(key);
                    changed = true;
                }
            }
        }
    }

    if !changed && state.achievements.is_some() {
        return state.clone();
    }
    let mut next = state.clone();
    next.achievements = Some(AchievementSaveState {
        unlocked_ids: unlocked,
        claimed_ids: prev_claimed,
    });
    next
}

/// Забирает награду следующего готового тира значка (1:1 `claimBadgeReward`).
pub fn claim_badge_reward<'a>(
    catalog: &'a GameCatalog,
    state: &GameSaveState,
    badge_id: BadgeId,
) -> ClaimBadgeResult<'a> {
    let Some(_badge) = catalog.badge_by_id.get(&badge_id) else {
        return ClaimBadgeResult {
            ok: false,
            state: state.clone(),
            claimed_tier: None,
            reason: Some(ClaimBadgeFailReason::Invalid),
        };
    };

    let views = get_badge_views(catalog, Some(state));
    let tier_def = views
        .into_iter()
        .find(|v| v.badge.id == badge_id)
        .and_then(|v| v.next_claimable_tier);
    let Some(tier_def) = tier_def else {
        return ClaimBadgeResult {
            ok: false,
            state: state.clone(),
            claimed_tier: None,
            reason: Some(ClaimBadgeFailReason::NotReady),
        };
    };

    let key = make_badge_tier_key(badge_id, tier_def.tier);
    let mut unlocked_ids: Vec<String> = state
        .achievements
        .as_ref()
        .map(|a| {
            let mut dedup = Vec::with_capacity(a.unlocked_ids.len() + 1);
            for id in &a.unlocked_ids {
                if !dedup.contains(id) {
                    dedup.push(id.clone());
                }
            }
            dedup
        })
        .unwrap_or_default();
    if !unlocked_ids.contains(&key) {
        unlocked_ids.push(key.clone());
    }

    let mut claimed_ids: Vec<String> = state
        .achievements
        .as_ref()
        .map(|a| {
            let mut dedup = Vec::with_capacity(a.claimed_ids.len() + 1);
            for id in &a.claimed_ids {
                if !dedup.contains(id) {
                    dedup.push(id.clone());
                }
            }
            dedup
        })
        .unwrap_or_default();
    if !claimed_ids.contains(&key) {
        claimed_ids.push(key);
    }

    let mut next = state.clone();
    next.tickets += tier_def.reward_tickets;
    next.achievements = Some(AchievementSaveState {
        unlocked_ids,
        claimed_ids,
    });

    if let Some(reward_item) = &tier_def.reward_item {
        next = add_inventory_item(
            catalog,
            &next,
            reward_item.item_id,
            reward_item.count as i64,
        );
    }

    next = sync_unlocked_badges(catalog, &next);

    ClaimBadgeResult {
        ok: true,
        state: next,
        claimed_tier: Some(tier_def),
        reason: None,
    }
}

/// Вычисляет постоянные бонусы по самым высоким полученным тирам каждого значка (1:1 `getBadgeBonuses`).
pub fn get_badge_bonuses(catalog: &GameCatalog, state: Option<&GameSaveState>) -> BadgeBonuses {
    let mut out = BadgeBonuses::default();
    let Some(claimed_ids) = state
        .and_then(|s| s.achievements.as_ref())
        .map(|a| &a.claimed_ids)
    else {
        return out;
    };
    if claimed_ids.is_empty() {
        return out;
    }

    let claimed_set: HashSet<&str> = claimed_ids.iter().map(String::as_str).collect();
    for badge in &catalog.badges.badges {
        let mut highest: Option<&BadgeTierDef> = None;
        for t in &badge.tiers {
            let key = make_badge_tier_key(badge.id, t.tier);
            if claimed_set.contains(key.as_str()) {
                highest = Some(t);
                out.claimed_tiers_count += 1;
            }
        }
        if let Some(h) = highest {
            out.pollen_bonus += h.bonus.pollen_bonus.unwrap_or(0.0);
            out.white_pollen_bonus += h.bonus.white_pollen_bonus.unwrap_or(0.0);
            out.blue_pollen_bonus += h.bonus.blue_pollen_bonus.unwrap_or(0.0);
            out.red_pollen_bonus += h.bonus.red_pollen_bonus.unwrap_or(0.0);
            out.convert_bonus += h.bonus.convert_bonus.unwrap_or(0.0);
            out.capacity_bonus += h.bonus.capacity_bonus.unwrap_or(0.0);
            out.attack_bonus += h.bonus.attack_bonus.unwrap_or(0.0);
            out.speed_bonus += h.bonus.speed_bonus.unwrap_or(0.0);
            out.crit_chance_bonus += h.bonus.crit_chance_bonus.unwrap_or(0.0);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::global_catalog;
    use crate::systems::items::{create_initial_consumable_items, create_initial_inventory};
    use crate::types::{
        BackpackId, BeeSpeciesId, FieldId, GameStats, OwnedBee, PollenByColor, ToolId,
    };
    use std::collections::BTreeMap;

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
    fn phase_4_badges_progression_claim_rewards_and_permanent_bonuses() {
        // Из `src/game/logic.test.ts` L1666-1713
        let cat = global_catalog().expect("load embedded catalog");
        assert_eq!(cat.badges.badges.len(), 7);
        assert_eq!(
            cat.badges.badge_tier_names,
            [
                "Кадет".to_string(),
                "Горячий".to_string(),
                "Ас".to_string(),
                "Мастер".to_string(),
                "Грандмастер".to_string()
            ]
        );

        let mut s = make_test_state();
        assert_eq!(get_claimable_badges_count(cat, Some(&s)), 0);

        s.bees = vec![
            OwnedBee {
                uid: "b1".to_string(),
                species_id: BeeSpeciesId::Basic,
                level: 2,
                xp: None,
                hive_slot: Some(0),
                gifted: None,
            },
            OwnedBee {
                uid: "b2".to_string(),
                species_id: BeeSpeciesId::Cool,
                level: 2,
                xp: None,
                hive_slot: Some(1),
                gifted: None,
            },
            OwnedBee {
                uid: "b3".to_string(),
                species_id: BeeSpeciesId::Rad,
                level: 2,
                xp: None,
                hive_slot: Some(2),
                gifted: None,
            },
        ];
        s.stats.total_pollen = 6000.0;

        s = sync_unlocked_badges(cat, &s);
        let unlocked = &s.achievements.as_ref().expect("achievements").unlocked_ids;
        assert!(unlocked.contains(&"pollen:1".to_string()));
        assert!(unlocked.contains(&"pollen:2".to_string()));
        assert!(unlocked.contains(&"hive:1".to_string()));
        assert_eq!(get_claimable_badges_count(cat, Some(&s)), 3);

        let c1 = claim_badge_reward(cat, &s, BadgeId::Pollen);
        assert!(c1.ok);
        assert_eq!(
            c1.claimed_tier.map(|t| t.rank_name.as_str()),
            Some("Кадет")
        );
        assert_eq!(c1.state.tickets, s.tickets + 2.0);

        let c2 = claim_badge_reward(cat, &c1.state, BadgeId::Pollen);
        assert!(c2.ok);
        assert_eq!(
            c2.claimed_tier.map(|t| t.rank_name.as_str()),
            Some("Горячий")
        );
        assert_eq!(get_badge_bonuses(cat, Some(&c2.state)).pollen_bonus, 0.1);
        assert_eq!(
            claim_badge_reward(cat, &c2.state, BadgeId::Pollen).reason,
            Some(ClaimBadgeFailReason::NotReady)
        );

        let views = get_badge_views(cat, Some(&c2.state));
        let pollen_view = views
            .into_iter()
            .find(|v| v.badge.id == BadgeId::Pollen)
            .expect("pollen view");
        assert_eq!(pollen_view.claimed_tier, 2);
        assert_eq!(pollen_view.unlocked_tier, 2);
        assert!(pollen_view.next_claimable_tier.is_none());
    }
}

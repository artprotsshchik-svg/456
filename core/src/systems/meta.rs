//! Мета-прогрессия: ранги мастерства, 14 вех, индекс коллекции (`src/game/systems/meta.ts`).

use std::collections::HashSet;

use crate::catalog::GameCatalog;
use crate::error::{CoreError, CoreResult};
use crate::math::js_round;
use crate::systems::items::add_inventory_item;
use crate::types::{
    AchievementSaveState, CollectionProgressSummary, GameSaveState, MasteryRankSummary,
    MetaMilestoneDef, MetaMilestoneId, MetaMilestoneView,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClaimMetaMilestoneFailReason {
    Invalid,
    NotReached,
    AlreadyClaimed,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ClaimMetaMilestoneResult<'a> {
    pub ok: bool,
    pub reason: Option<ClaimMetaMilestoneFailReason>,
    pub state: GameSaveState,
    pub milestone: Option<&'a MetaMilestoneDef>,
}

fn meta_milestone_id_as_str(id: MetaMilestoneId) -> &'static str {
    match id {
        MetaMilestoneId::FirstHoney => "first_honey",
        MetaMilestoneId::HoneyBaron => "honey_baron",
        MetaMilestoneId::BeeCollector10 => "bee_collector_10",
        MetaMilestoneId::Hive25 => "hive_25",
        MetaMilestoneId::Hive50 => "hive_50",
        MetaMilestoneId::GiftedSwarm8 => "gifted_swarm_8",
        MetaMilestoneId::FieldExplorer10 => "field_explorer_10",
        MetaMilestoneId::FieldMaster17 => "field_master_17",
        MetaMilestoneId::BossHunter5 => "boss_hunter_5",
        MetaMilestoneId::AmuletForger4 => "amulet_forger_4",
        MetaMilestoneId::BadgeMaster15 => "badge_master_15",
        MetaMilestoneId::StickerCurator5 => "sticker_curator_5",
        MetaMilestoneId::ChallengerTriad => "challenger_triad",
        MetaMilestoneId::GrandBeekeeper => "grand_beekeeper",
    }
}

/// Строковый ключ мета-вехи `"meta:<id>"` (1:1 `makeMetaMilestoneKey`).
pub fn make_meta_milestone_key(id: MetaMilestoneId) -> String {
    format!("meta:{}", meta_milestone_id_as_str(id))
}

fn is_badge_tier_claim_key(key: &str) -> bool {
    key.contains(':') && !key.starts_with("meta:")
}

fn get_core_milestone_metric(
    catalog: &GameCatalog,
    state: Option<&GameSaveState>,
    id: MetaMilestoneId,
) -> f64 {
    let Some(state) = state else {
        return 0.0;
    };
    match id {
        MetaMilestoneId::FirstHoney | MetaMilestoneId::HoneyBaron => state.stats.total_honey.floor(),
        MetaMilestoneId::BeeCollector10 => state
            .bees
            .iter()
            .map(|b| b.species_id)
            .collect::<HashSet<_>>()
            .len() as f64,
        MetaMilestoneId::Hive25 | MetaMilestoneId::Hive50 => state.bees.len() as f64,
        MetaMilestoneId::GiftedSwarm8 => state
            .bees
            .iter()
            .filter(|b| b.gifted.unwrap_or(false))
            .map(|b| b.species_id)
            .collect::<HashSet<_>>()
            .len() as f64,
        MetaMilestoneId::FieldExplorer10 | MetaMilestoneId::FieldMaster17 => {
            state.discovered_fields.len() as f64
        }
        MetaMilestoneId::BossHunter5 => state.stats.bosses_defeated.unwrap_or(0) as f64,
        MetaMilestoneId::AmuletForger4 => state
            .amulets
            .as_ref()
            .map(|amulets| {
                catalog
                    .amulets
                    .amulet_kinds
                    .iter()
                    .filter(|k| amulets.contains_key(k))
                    .count()
            })
            .unwrap_or(0) as f64,
        MetaMilestoneId::BadgeMaster15 => state
            .achievements
            .as_ref()
            .map(|a| {
                a.claimed_ids
                    .iter()
                    .filter(|k| is_badge_tier_claim_key(k))
                    .count()
            })
            .unwrap_or(0) as f64,
        MetaMilestoneId::StickerCurator5 => state
            .stickers
            .as_ref()
            .map(|st| st.stacked.len())
            .unwrap_or(0) as f64,
        MetaMilestoneId::ChallengerTriad => {
            let mut done = 0.0;
            if state
                .robo_challenge
                .as_ref()
                .map(|r| r.best_round)
                .unwrap_or(0)
                >= 3
            {
                done += 1.0;
            }
            if state
                .events
                .as_ref()
                .and_then(|e| e.best_stick_bug_damage)
                .unwrap_or(0.0)
                >= 1500.0
            {
                done += 1.0;
            }
            if state
                .events
                .as_ref()
                .and_then(|e| e.best_ant_score)
                .unwrap_or(0.0)
                >= 150.0
            {
                done += 1.0;
            }
            done
        }
        MetaMilestoneId::GrandBeekeeper => 0.0,
    }
}

/// Строит представления всех 15 мета-вех прогрессии (1:1 `getMetaMilestoneViews`).
pub fn get_meta_milestone_views(
    catalog: &GameCatalog,
    state: Option<&GameSaveState>,
) -> CoreResult<Vec<MetaMilestoneView>> {
    let claimed_set: HashSet<&str> = state
        .and_then(|s| s.achievements.as_ref())
        .map(|a| a.claimed_ids.iter().map(String::as_str).collect())
        .unwrap_or_default();

    let mut core_views: Vec<MetaMilestoneView> = catalog
        .meta
        .meta_milestones
        .iter()
        .filter(|m| m.id != MetaMilestoneId::GrandBeekeeper)
        .map(|def| {
            let value = get_core_milestone_metric(catalog, state, def.id);
            let reached = value >= def.target;
            let key = make_meta_milestone_key(def.id);
            let claimed = claimed_set.contains(key.as_str());
            let ratio = (value / def.target.max(1.0)).clamp(0.0, 1.0);
            MetaMilestoneView {
                def: def.clone(),
                value,
                reached,
                claimed,
                ratio,
            }
        })
        .collect();

    let reached_core_count = core_views.iter().filter(|v| v.reached).count() as f64;
    let grand_def = catalog
        .meta_milestone_by_id
        .get(&MetaMilestoneId::GrandBeekeeper)
        .ok_or_else(|| CoreError::InvalidState("missing grand_beekeeper meta milestone".into()))?;
    let grand_key = make_meta_milestone_key(MetaMilestoneId::GrandBeekeeper);
    let grand_view = MetaMilestoneView {
        def: grand_def.clone(),
        value: reached_core_count,
        reached: reached_core_count >= grand_def.target,
        claimed: claimed_set.contains(grand_key.as_str()),
        ratio: (reached_core_count / grand_def.target.max(1.0)).clamp(0.0, 1.0),
    };

    core_views.push(grand_view);
    Ok(core_views)
}

/// Число достигнутых, но ещё не забранных мета-вех (1:1 `getClaimableMetaMilestonesCount`).
pub fn get_claimable_meta_milestones_count(
    catalog: &GameCatalog,
    state: Option<&GameSaveState>,
) -> CoreResult<usize> {
    Ok(get_meta_milestone_views(catalog, state)?
        .into_iter()
        .filter(|v| v.reached && !v.claimed)
        .count())
}

/// Получение награды за достигнутую мета-веху (1:1 `claimMetaMilestone`).
pub fn claim_meta_milestone<'a>(
    catalog: &'a GameCatalog,
    state: &GameSaveState,
    id: MetaMilestoneId,
) -> CoreResult<ClaimMetaMilestoneResult<'a>> {
    let Some(def) = catalog.meta_milestone_by_id.get(&id) else {
        return Ok(ClaimMetaMilestoneResult {
            ok: false,
            reason: Some(ClaimMetaMilestoneFailReason::Invalid),
            state: state.clone(),
            milestone: None,
        });
    };

    let views = get_meta_milestone_views(catalog, Some(state))?;
    let view = views.into_iter().find(|v| v.def.id == id);
    let Some(view) = view.filter(|v| v.reached) else {
        return Ok(ClaimMetaMilestoneResult {
            ok: false,
            reason: Some(ClaimMetaMilestoneFailReason::NotReached),
            state: state.clone(),
            milestone: Some(def),
        });
    };
    if view.claimed {
        return Ok(ClaimMetaMilestoneResult {
            ok: false,
            reason: Some(ClaimMetaMilestoneFailReason::AlreadyClaimed),
            state: state.clone(),
            milestone: Some(def),
        });
    }

    let key = make_meta_milestone_key(id);
    let mut unlocked_ids: Vec<String> = state
        .achievements
        .as_ref()
        .map(|a| {
            let mut dedup = Vec::with_capacity(a.unlocked_ids.len() + 1);
            for item in &a.unlocked_ids {
                if !dedup.contains(item) {
                    dedup.push(item.clone());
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
            for item in &a.claimed_ids {
                if !dedup.contains(item) {
                    dedup.push(item.clone());
                }
            }
            dedup
        })
        .unwrap_or_default();
    if !claimed_ids.contains(&key) {
        claimed_ids.push(key);
    }

    let bonus_honey = js_round(def.reward_honey.unwrap_or(0.0)).max(0.0);
    let mut next = state.clone();
    next.honey += bonus_honey;
    next.tickets += def.reward_tickets;
    next.achievements = Some(AchievementSaveState {
        unlocked_ids,
        claimed_ids,
    });
    if bonus_honey > 0.0 {
        next.stats.total_honey += bonus_honey;
        next.stats.run_honey += bonus_honey;
    }

    if let Some(reward_item) = &def.reward_item {
        next = add_inventory_item(
            catalog,
            &next,
            reward_item.item_id,
            reward_item.count as i64,
        );
    }

    Ok(ClaimMetaMilestoneResult {
        ok: true,
        reason: None,
        state: next,
        milestone: Some(def),
    })
}

/// Вычисляет текущий ранг мастерства и пассивные бонусы (1:1 `getMasteryRankSummary`).
pub fn get_mastery_rank_summary(
    catalog: &GameCatalog,
    state: Option<&GameSaveState>,
) -> CoreResult<MasteryRankSummary> {
    let first_rank = catalog
        .meta
        .mastery_ranks
        .first()
        .ok_or_else(|| CoreError::InvalidState("catalog.meta.mastery_ranks is empty".into()))?;
    let views = get_meta_milestone_views(catalog, state)?;
    let claimed_set: HashSet<&str> = state
        .and_then(|s| s.achievements.as_ref())
        .map(|a| a.claimed_ids.iter().map(String::as_str).collect())
        .unwrap_or_default();

    let mut points = 0.0;
    let mut claimed_milestones = 0usize;
    let mut claimable_milestones = 0usize;

    for v in &views {
        if v.claimed {
            points += v.def.mastery_points;
            claimed_milestones += 1;
        } else if v.reached {
            claimable_milestones += 1;
        }
    }

    let claimed_badge_tiers = claimed_set
        .iter()
        .filter(|k| is_badge_tier_claim_key(k))
        .count();
    let stacked_stickers = state
        .and_then(|s| s.stickers.as_ref())
        .map(|st| st.stacked.len())
        .unwrap_or(0);
    let bees = state.map(|s| s.bees.as_slice()).unwrap_or(&[]);
    let unique_species = bees
        .iter()
        .map(|b| b.species_id)
        .collect::<HashSet<_>>()
        .len();
    let unique_gifted = bees
        .iter()
        .filter(|b| b.gifted.unwrap_or(false))
        .map(|b| b.species_id)
        .collect::<HashSet<_>>()
        .len();
    let discovered_fields = state.map(|s| s.discovered_fields.len()).unwrap_or(0);

    points += (claimed_badge_tiers * 3) as f64;
    points += (stacked_stickers * 4) as f64;
    points += (unique_species * 2) as f64;
    points += (unique_gifted * 2) as f64;
    points += (discovered_fields * 2) as f64;

    let mut current_rank = first_rank.clone();
    let mut next_rank = catalog.meta.mastery_ranks.get(1).cloned();

    for (i, r) in catalog.meta.mastery_ranks.iter().enumerate() {
        if points >= r.required_points {
            current_rank = r.clone();
            next_rank = catalog.meta.mastery_ranks.get(i + 1).cloned();
        }
    }

    let progress_ratio = match &next_rank {
        Some(nr) => {
            ((points - current_rank.required_points)
                / (nr.required_points - current_rank.required_points).max(1.0))
            .clamp(0.0, 1.0)
        }
        None => 1.0,
    };

    let bonuses = current_rank.bonuses;
    Ok(MasteryRankSummary {
        points,
        rank: current_rank,
        next_rank,
        progress_ratio,
        bonuses,
        claimed_milestones,
        total_milestones: catalog.meta.meta_milestones.len(),
        claimable_milestones,
    })
}

/// Вычисляет сводный прогресс коллекции по 6 категориям (1:1 `getCollectionProgress`).
pub fn get_collection_progress(
    catalog: &GameCatalog,
    state: Option<&GameSaveState>,
) -> CollectionProgressSummary {
    let bees = state.map(|s| s.bees.as_slice()).unwrap_or(&[]);
    let unique_bees_owned = bees
        .iter()
        .map(|b| b.species_id)
        .collect::<HashSet<_>>()
        .len();
    let total_bees_species = catalog.bees.bee_species_list.len();
    let unique_gifted_owned = bees
        .iter()
        .filter(|b| b.gifted.unwrap_or(false))
        .map(|b| b.species_id)
        .collect::<HashSet<_>>()
        .len();

    let unlocked_fields_count = state.map(|s| s.discovered_fields.len()).unwrap_or(0);
    let total_fields_count = catalog.world.fields.len();

    let unlocked_gear_count = state
        .map(|s| {
            s.unlocked_tools.len()
                + s.unlocked_backpacks.len()
                + s.unlocked_masks.len()
                + s.unlocked_boots.len()
                + s.unlocked_belts.len()
                + s.unlocked_guards.as_ref().map(|g| g.len()).unwrap_or(0)
        })
        .unwrap_or(0);
    let total_gear_count = catalog.equipment.tools.len()
        + catalog.equipment.backpacks.len()
        + catalog.equipment.masks.len()
        + catalog.equipment.boots.len()
        + catalog.equipment.belts.len()
        + catalog.equipment.guards.len();

    let amulets_owned = state
        .and_then(|s| s.amulets.as_ref())
        .map(|amulets| {
            catalog
                .amulets
                .amulet_kinds
                .iter()
                .filter(|k| amulets.contains_key(k))
                .count()
        })
        .unwrap_or(0);
    let total_amulets = catalog.amulets.amulet_kinds.len();

    let claimed_badge_tiers = state
        .and_then(|s| s.achievements.as_ref())
        .map(|a| {
            let set: HashSet<&str> = a.claimed_ids.iter().map(String::as_str).collect();
            set.into_iter().filter(|k| is_badge_tier_claim_key(k)).count()
        })
        .unwrap_or(0);
    let total_badge_tiers: usize = catalog.badges.badges.iter().map(|b| b.tiers.len()).sum();

    let stacked_stickers = state
        .and_then(|s| s.stickers.as_ref())
        .map(|st| st.stacked.len())
        .unwrap_or(0);
    let total_stickers = catalog.stickers.stickers.len();

    let ratios = [
        (unique_bees_owned as f64) / (total_bees_species.max(1) as f64),
        (unlocked_fields_count as f64) / (total_fields_count.max(1) as f64),
        (unlocked_gear_count as f64) / (total_gear_count.max(1) as f64),
        (amulets_owned as f64) / (total_amulets.max(1) as f64),
        (claimed_badge_tiers as f64) / (total_badge_tiers.max(1) as f64),
        (stacked_stickers as f64) / (total_stickers.max(1) as f64),
    ];
    let avg_ratio = ratios.iter().map(|&r| r.min(1.0)).sum::<f64>() / (ratios.len() as f64);

    CollectionProgressSummary {
        unique_bees_owned,
        total_bees_species,
        unique_gifted_owned,
        unlocked_fields_count,
        total_fields_count,
        unlocked_gear_count,
        total_gear_count,
        amulets_owned,
        total_amulets,
        claimed_badge_tiers,
        total_badge_tiers,
        stacked_stickers,
        total_stickers,
        overall_percent: js_round(avg_ratio * 100.0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::global_catalog;
    use crate::systems::items::{create_initial_consumable_items, create_initial_inventory};
    use crate::types::{
        BackpackId, BeeSpeciesId, FieldId, GameStats, MasteryBonuses, OwnedBee, PollenByColor,
        ToolId,
    };
    use std::collections::BTreeMap;

    fn make_starter_state() -> GameSaveState {
        GameSaveState {
            save_version: 10,
            last_saved_at_ms: Some(100_000),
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
            language: None,
        }
    }

    #[test]
    fn phase_8_mastery_ranks_14_meta_milestones_and_collection_index() {
        // Из `src/game/logic.test.ts` L2402-2499 (meta-часть)
        let cat = global_catalog().expect("load embedded catalog");
        assert_eq!(cat.meta.mastery_ranks.len(), 10);
        assert_eq!(cat.meta.meta_milestones.len(), 14);

        let starter = make_starter_state();
        let starter_mastery =
            get_mastery_rank_summary(cat, Some(&starter)).expect("starter mastery");
        assert_eq!(starter_mastery.rank.rank, 1);
        assert_eq!(
            starter_mastery.bonuses,
            MasteryBonuses {
                pollen_bonus: 0.0,
                capacity_bonus: 0.0,
                convert_bonus: 0.0,
                attack_bonus: 0.0,
            }
        );
        assert_eq!(
            claim_meta_milestone(cat, &starter, MetaMilestoneId::FirstHoney)
                .expect("claim")
                .reason,
            Some(ClaimMetaMilestoneFailReason::NotReached)
        );

        let mut s = starter;
        s.honey = 500_000.0;
        s.hive_slots = 25;
        s.discovered_fields = vec![
            FieldId::Dandelion,
            FieldId::Sunflower,
            FieldId::Mushroom,
            FieldId::BlueFlower,
            FieldId::Clover,
            FieldId::Strawberry,
            FieldId::Spider,
            FieldId::Bamboo,
            FieldId::Pineapple,
            FieldId::Stump,
        ];
        let species_10 = [
            (BeeSpeciesId::Basic, true),
            (BeeSpeciesId::Bomber, true),
            (BeeSpeciesId::Brave, true),
            (BeeSpeciesId::Bumble, true),
            (BeeSpeciesId::Cool, true),
            (BeeSpeciesId::Hasty, true),
            (BeeSpeciesId::Looker, true),
            (BeeSpeciesId::Rad, true),
            (BeeSpeciesId::Rascal, false),
            (BeeSpeciesId::Stubborn, false),
        ];
        s.bees = species_10
            .iter()
            .enumerate()
            .map(|(i, &(sp, gifted))| OwnedBee {
                uid: format!("p8-{}", i + 1),
                species_id: sp,
                level: 5,
                xp: Some(0.0),
                hive_slot: Some(i as u32),
                gifted: if gifted { Some(true) } else { None },
            })
            .chain((0..15).map(|i| OwnedBee {
                uid: format!("p8-extra-{i}"),
                species_id: BeeSpeciesId::Basic,
                level: 4,
                xp: Some(0.0),
                hive_slot: Some((10 + i) as u32),
                gifted: None,
            }))
            .collect();
        s.stats.total_honey = 2_000_000.0;
        s.stats.bosses_defeated = Some(6);

        let claimable_before =
            get_claimable_meta_milestones_count(cat, Some(&s)).expect("claimable count");
        assert!(claimable_before >= 5);

        let views_before = get_meta_milestone_views(cat, Some(&s)).expect("views");
        for v in views_before {
            if v.reached && !v.claimed {
                let res = claim_meta_milestone(cat, &s, v.def.id).expect("claim");
                assert!(res.ok);
                s = res.state;
                assert_eq!(
                    claim_meta_milestone(cat, &s, v.def.id)
                        .expect("repeat claim")
                        .reason,
                    Some(ClaimMetaMilestoneFailReason::AlreadyClaimed)
                );
            }
        }

        let after_mastery = get_mastery_rank_summary(cat, Some(&s)).expect("after mastery");
        assert!(after_mastery.rank.rank >= 4);
        assert!(after_mastery.bonuses.pollen_bonus > 0.0);
        assert!(after_mastery.bonuses.capacity_bonus > 0.0);
        assert!(after_mastery.bonuses.convert_bonus > 0.0);
        assert!(after_mastery.bonuses.attack_bonus > 0.0);
        assert_eq!(
            get_claimable_meta_milestones_count(cat, Some(&s)).expect("after claimable"),
            0
        );

        let collection = get_collection_progress(cat, Some(&s));
        assert_eq!(collection.unique_bees_owned, 10);
        assert_eq!(collection.unique_gifted_owned, 8);
        assert_eq!(collection.unlocked_fields_count, 10);
        assert!(collection.overall_percent > 10.0 && collection.overall_percent <= 100.0);
    }
}

//! Блендер: крафт рецептов, очередь, ускорение и получение предметов (`src/game/systems/crafting.ts`).

use crate::catalog::GameCatalog;
use crate::i18n::{item_name, pick};
use crate::math::js_round;
use crate::systems::bees::get_gifted_bonuses;
use crate::systems::items::{add_inventory_item, consume_inventory_item, get_item_count};
use crate::systems::realtime::{compute_offline_elapsed_seconds, DEFAULT_MAX_OFFLINE_SEC};
use crate::types::{BlenderJob, BlenderRecipeId, GameSaveState, ItemId, OfflineSummary};

#[derive(Debug, Clone, PartialEq)]
pub struct CraftBlenderResult {
    pub ok: bool,
    pub state: GameSaveState,
    pub message: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StartBlenderFailReason {
    Busy,
    Invalid,
    MissingResources,
}

#[derive(Debug, Clone, PartialEq)]
pub struct StartBlenderCraftResult {
    pub ok: bool,
    pub state: GameSaveState,
    pub message: String,
    pub reason: Option<StartBlenderFailReason>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CollectBlenderResult {
    pub ok: bool,
    pub state: GameSaveState,
    pub output_item_id: Option<ItemId>,
    pub output_count: Option<u32>,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SpeedUpBlenderResult {
    pub ok: bool,
    pub state: GameSaveState,
    pub tickets_spent: f64,
    pub message: String,
}

/// Множитель скорости блендера от уникальных одарённых видов пчёл (1:1 `getBlenderSpeedMultiplier`).
pub fn get_blender_speed_multiplier(state: &GameSaveState) -> f64 {
    let unique_gifted = get_gifted_bonuses(&state.bees).unique_gifted_species_count;
    1.0 + (unique_gifted as f64) * 0.04
}

/// Проверяет завершение текущей задачи в блендере (1:1 `isBlenderReady`).
pub fn is_blender_ready(job: Option<&BlenderJob>) -> bool {
    job.is_some_and(|j| j.duration_sec > 0.0 && j.progress_sec >= j.duration_sec)
}

/// Стоимость ускорения очереди блендера в билетах (1:1 `getBlenderSpeedupTicketCost`).
pub fn get_blender_speedup_ticket_cost(job: Option<&BlenderJob>, speed_mult: f64) -> f64 {
    let Some(j) = job else {
        return 0.0;
    };
    if is_blender_ready(Some(j)) {
        return 0.0;
    }
    let rem_craft_sec = (j.duration_sec - j.progress_sec).max(0.0);
    let rem_real_sec = rem_craft_sec / speed_mult.max(1.0);
    (rem_real_sec / 25.0).ceil().max(1.0)
}

/// Проверка достаточности мёда и ингредиентов для крафта рецепта (1:1 `canCraftRecipe`).
pub fn can_craft_recipe(
    catalog: &GameCatalog,
    state: &GameSaveState,
    recipe_id: BlenderRecipeId,
    count: i64,
) -> bool {
    let Some(recipe) = catalog.blender_recipe_by_id.get(&recipe_id) else {
        return false;
    };
    if count <= 0 {
        return false;
    }
    let clean_count = count as u64;
    if state.honey < recipe.honey_cost * (clean_count as f64) {
        return false;
    }
    for (&ing_id, &req) in &recipe.ingredients {
        if req > 0 && get_item_count(catalog, state, ing_id) < (req as u64).saturating_mul(clean_count)
        {
            return false;
        }
    }
    true
}

/// Мгновенный крафт рецепта в блендере (1:1 `craftBlenderRecipe`).
pub fn craft_blender_recipe(
    catalog: &GameCatalog,
    state: &GameSaveState,
    recipe_id: BlenderRecipeId,
    count: i64,
) -> CraftBlenderResult {
    let lang = state.resolved_language();
    let Some(recipe) = catalog.blender_recipe_by_id.get(&recipe_id) else {
        return CraftBlenderResult {
            ok: false,
            state: state.clone(),
            message: pick(lang, "Неверный рецепт", "Invalid recipe").to_string(),
        };
    };
    if count <= 0 {
        return CraftBlenderResult {
            ok: false,
            state: state.clone(),
            message: pick(lang, "Неверный рецепт", "Invalid recipe").to_string(),
        };
    }
    if !can_craft_recipe(catalog, state, recipe_id, count) {
        return CraftBlenderResult {
            ok: false,
            state: state.clone(),
            message: pick(
                lang,
                "Недостаточно мёда или ингредиентов",
                "Not enough honey or ingredients",
            )
            .to_string(),
        };
    }

    let clean_count = count as u64;
    let mut next = state.clone();
    next.honey -= recipe.honey_cost * (clean_count as f64);

    for (&ing_id, &req) in &recipe.ingredients {
        if req > 0 {
            let need = (req as i64).saturating_mul(count);
            let res = consume_inventory_item(catalog, &next, ing_id, need);
            if !res.ok {
                return CraftBlenderResult {
                    ok: false,
                    state: state.clone(),
                    message: pick(lang, "Недостаточно ингредиентов", "Not enough ingredients")
                        .to_string(),
                };
            }
            next = res.state;
        }
    }

    let total_out = (recipe.output_count as i64).saturating_mul(count);
    next = add_inventory_item(catalog, &next, recipe.output_item_id, total_out);
    next.stats.upgrades_bought += clean_count;

    let out_name = item_name(catalog, recipe.output_item_id, lang);

    CraftBlenderResult {
        ok: true,
        state: next,
        message: format!(
            "{}: {out_name} ×{total_out}",
            pick(lang, "Скрафчено", "Crafted")
        ),
    }
}

/// Запускает задачу крафта в очереди блендера (1:1 `startBlenderCraft`).
pub fn start_blender_craft(
    catalog: &GameCatalog,
    state: &GameSaveState,
    recipe_id: BlenderRecipeId,
    count: i64,
    now_ms: u64,
) -> StartBlenderCraftResult {
    let lang = state.resolved_language();
    let Some(recipe) = catalog.blender_recipe_by_id.get(&recipe_id) else {
        return StartBlenderCraftResult {
            ok: false,
            state: state.clone(),
            message: pick(lang, "Неверный рецепт", "Invalid recipe").to_string(),
            reason: Some(StartBlenderFailReason::Invalid),
        };
    };
    if count <= 0 {
        return StartBlenderCraftResult {
            ok: false,
            state: state.clone(),
            message: pick(lang, "Неверный рецепт", "Invalid recipe").to_string(),
            reason: Some(StartBlenderFailReason::Invalid),
        };
    }
    if state.blender_queue.is_some() {
        return StartBlenderCraftResult {
            ok: false,
            state: state.clone(),
            message: pick(
                lang,
                "Блендер уже занят — дождитесь окончания или ускорьте за билеты.",
                "Blender is busy — wait for completion or speed up with tickets.",
            )
            .to_string(),
            reason: Some(StartBlenderFailReason::Busy),
        };
    }
    if !can_craft_recipe(catalog, state, recipe_id, count) {
        return StartBlenderCraftResult {
            ok: false,
            state: state.clone(),
            message: pick(
                lang,
                "Недостаточно мёда или ингредиентов",
                "Not enough honey or ingredients",
            )
            .to_string(),
            reason: Some(StartBlenderFailReason::MissingResources),
        };
    }

    let clean_count_u32 = u32::try_from(count).unwrap_or(u32::MAX);
    let clean_count_f = count as f64;
    let mut next = state.clone();
    next.honey -= recipe.honey_cost * clean_count_f;

    for (&ing_id, &req) in &recipe.ingredients {
        if req > 0 {
            let need = (req as i64).saturating_mul(count);
            let res = consume_inventory_item(catalog, &next, ing_id, need);
            if !res.ok {
                return StartBlenderCraftResult {
                    ok: false,
                    state: state.clone(),
                    message: pick(lang, "Недостаточно ингредиентов", "Not enough ingredients")
                        .to_string(),
                    reason: Some(StartBlenderFailReason::MissingResources),
                };
            }
            next = res.state;
        }
    }

    let job = BlenderJob {
        recipe_id,
        count: clean_count_u32,
        duration_sec: recipe.duration_sec * clean_count_f,
        progress_sec: 0.0,
        started_at_ms: now_ms,
    };

    let out_name = item_name(catalog, recipe.output_item_id, lang);
    let total_out = recipe.output_count.saturating_mul(clean_count_u32);
    next.blender_queue = Some(job);

    StartBlenderCraftResult {
        ok: true,
        state: next,
        message: format!(
            "{}: {out_name} ×{total_out}",
            pick(lang, "Запущен крафт", "Crafting started")
        ),
        reason: None,
    }
}

/// Алиас `start_blender_craft` (1:1 `craftRecipe`).
pub fn craft_recipe(
    catalog: &GameCatalog,
    state: &GameSaveState,
    recipe_id: BlenderRecipeId,
    count: i64,
    now_ms: u64,
) -> StartBlenderCraftResult {
    start_blender_craft(catalog, state, recipe_id, count, now_ms)
}

/// Продвигает прогресс активной задачи блендера на `dt_sec` с учётом скорости (1:1 `advanceBlenderQueue`).
pub fn advance_blender_queue(state: &GameSaveState, dt_sec: f64) -> GameSaveState {
    let Some(job) = state.blender_queue.as_ref() else {
        return state.clone();
    };
    if dt_sec <= 0.0 || is_blender_ready(Some(job)) {
        return state.clone();
    }
    let speed = get_blender_speed_multiplier(state);
    let next_progress = job.duration_sec.min(job.progress_sec + dt_sec * speed);
    if next_progress == job.progress_sec {
        return state.clone();
    }
    let mut next_state = state.clone();
    if let Some(ref mut j) = next_state.blender_queue {
        j.progress_sec = next_progress;
    }
    next_state
}

/// Забирает готовый результат из блендера (1:1 `collectBlenderCraft`).
pub fn collect_blender_craft(
    catalog: &GameCatalog,
    state: &GameSaveState,
) -> CollectBlenderResult {
    let lang = state.resolved_language();
    let Some(job) = state.blender_queue.as_ref() else {
        return CollectBlenderResult {
            ok: false,
            state: state.clone(),
            output_item_id: None,
            output_count: None,
            message: pick(lang, "В блендере пусто", "Blender is empty").to_string(),
        };
    };
    if !is_blender_ready(Some(job)) {
        return CollectBlenderResult {
            ok: false,
            state: state.clone(),
            output_item_id: None,
            output_count: None,
            message: pick(lang, "Крафт ещё не завершён", "Crafting not finished yet").to_string(),
        };
    }
    let Some(recipe) = catalog.blender_recipe_by_id.get(&job.recipe_id) else {
        let mut cleared = state.clone();
        cleared.blender_queue = None;
        return CollectBlenderResult {
            ok: false,
            state: cleared,
            output_item_id: None,
            output_count: None,
            message: pick(lang, "Рецепт устарел", "Recipe outdated").to_string(),
        };
    };

    let job_count = job.count;
    let total_out = recipe.output_count.saturating_mul(job_count);
    let mut next = add_inventory_item(catalog, state, recipe.output_item_id, total_out as i64);
    next.blender_queue = None;
    next.stats.upgrades_bought += job_count as u64;

    let out_name = item_name(catalog, recipe.output_item_id, lang);

    CollectBlenderResult {
        ok: true,
        state: next,
        output_item_id: Some(recipe.output_item_id),
        output_count: Some(total_out),
        message: format!(
            "{}: {out_name} ×{total_out}!",
            pick(lang, "Готово из блендера", "Collected from Blender")
        ),
    }
}

/// Мгновенно завершает текущий крафт в блендере за билеты и выдаёт предмет (1:1 `speedUpBlenderWithTickets`).
pub fn speed_up_blender_with_tickets(
    catalog: &GameCatalog,
    state: &GameSaveState,
) -> SpeedUpBlenderResult {
    let lang = state.resolved_language();
    let Some(job) = state.blender_queue.as_ref() else {
        return SpeedUpBlenderResult {
            ok: false,
            state: state.clone(),
            tickets_spent: 0.0,
            message: pick(lang, "В блендере пусто", "Blender is empty").to_string(),
        };
    };
    if is_blender_ready(Some(job)) {
        let col = collect_blender_craft(catalog, state);
        return SpeedUpBlenderResult {
            ok: col.ok,
            state: col.state,
            tickets_spent: 0.0,
            message: col.message,
        };
    }

    let ticket_cost =
        get_blender_speedup_ticket_cost(Some(job), get_blender_speed_multiplier(state));
    if state.tickets < ticket_cost {
        return SpeedUpBlenderResult {
            ok: false,
            state: state.clone(),
            tickets_spent: 0.0,
            message: match lang {
                crate::types::AppLanguage::Ru => {
                    format!("Нужно {ticket_cost} билет(ов) для ускорения")
                }
                crate::types::AppLanguage::En => {
                    format!("Need {ticket_cost} ticket(s) to speed up")
                }
            },
        };
    }

    let mut completed = state.clone();
    completed.tickets -= ticket_cost;
    if let Some(ref mut j) = completed.blender_queue {
        j.progress_sec = j.duration_sec;
    }
    let col = collect_blender_craft(catalog, &completed);
    let unit = pick(lang, "бил.", "tkt.");
    SpeedUpBlenderResult {
        ok: col.ok,
        state: col.state,
        tickets_spent: ticket_cost,
        message: format!("{} (-{ticket_cost} {unit})", col.message),
    }
}

/// Применяет оффлайн-прогресс для очереди блендера.
pub fn apply_offline_progress(
    _catalog: &GameCatalog,
    state: &GameSaveState,
    now_ms: u64,
) -> GameSaveState {
    let elapsed = compute_offline_elapsed_seconds(
        state.last_saved_at_ms,
        now_ms,
        DEFAULT_MAX_OFFLINE_SEC,
    );
    if elapsed <= 0.0 {
        return state.clone();
    }
    let mut next = advance_blender_queue(state, elapsed);
    next.last_saved_at_ms = Some(now_ms);
    next
}

/// Сводка оффлайн-прогресса при возвращении через >= 60 сек.
pub fn compute_offline_summary(
    _catalog: &GameCatalog,
    prev_state: &GameSaveState,
    next_state: &GameSaveState,
    now_ms: u64,
) -> Option<OfflineSummary> {
    let elapsed_sec = compute_offline_elapsed_seconds(
        prev_state.last_saved_at_ms,
        now_ms,
        DEFAULT_MAX_OFFLINE_SEC,
    );
    if elapsed_sec < 60.0 {
        return None;
    }

    let prev_blender_ready = prev_state
        .blender_queue
        .as_ref()
        .is_some_and(|j| j.progress_sec >= j.duration_sec);
    let next_blender_ready = next_state
        .blender_queue
        .as_ref()
        .is_some_and(|j| j.progress_sec >= j.duration_sec);

    Some(OfflineSummary {
        elapsed_sec: js_round(elapsed_sec),
        blender_completed: !prev_blender_ready && next_blender_ready,
    })
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;
    use crate::catalog::global_catalog;
    use crate::systems::items::{create_initial_consumable_items, create_initial_inventory};
    use crate::types::{
        BackpackId, BeeSpeciesId, FieldId, GameStats, OwnedBee, PollenByColor, ToolId,
    };

    fn make_test_state(now_ms: u64) -> GameSaveState {
        GameSaveState {
            save_version: 10,
            last_saved_at_ms: Some(now_ms),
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
    fn phase_2_blender_crafting_immediate() {
        let cat = global_catalog().expect("catalog");
        let mut s = make_test_state(10_000);
        assert!(!can_craft_recipe(cat, &s, BlenderRecipeId::CraftOil, 1));
        assert!(!craft_blender_recipe(cat, &s, BlenderRecipeId::CraftOil, 1).ok);

        s.honey = 1000.0;
        s = add_inventory_item(cat, &s, ItemId::SunflowerSeed, 10);
        s = add_inventory_item(cat, &s, ItemId::RoyalJelly, 2);
        assert!(can_craft_recipe(cat, &s, BlenderRecipeId::CraftOil, 2));

        let crafted_oil = craft_blender_recipe(cat, &s, BlenderRecipeId::CraftOil, 2);
        assert!(crafted_oil.ok);
        assert_eq!(get_item_count(cat, &crafted_oil.state, ItemId::Oil), 2);
        assert_eq!(
            get_item_count(cat, &crafted_oil.state, ItemId::RoyalJelly),
            0
        );
        assert_eq!(crafted_oil.state.honey, s.honey - 800.0);
    }

    #[test]
    fn phase_4_timed_blender_queue_gifted_speed_and_ticket_speedup() {
        let cat = global_catalog().expect("catalog");
        let mut s = make_test_state(1_000_000);
        s.honey = 100_000.0;
        s.tickets = 50.0;
        s.hive_slots = 15;
        s.bees = vec![
            OwnedBee {
                uid: "g1".to_string(),
                species_id: BeeSpeciesId::Basic,
                level: 3,
                xp: None,
                hive_slot: Some(0),
                gifted: Some(true),
            },
            OwnedBee {
                uid: "g2".to_string(),
                species_id: BeeSpeciesId::Cool,
                level: 3,
                xp: None,
                hive_slot: Some(1),
                gifted: Some(true),
            },
            OwnedBee {
                uid: "g3".to_string(),
                species_id: BeeSpeciesId::Rad,
                level: 3,
                xp: None,
                hive_slot: Some(2),
                gifted: Some(true),
            },
            OwnedBee {
                uid: "b4".to_string(),
                species_id: BeeSpeciesId::Hasty,
                level: 2,
                xp: None,
                hive_slot: Some(3),
                gifted: None,
            },
            OwnedBee {
                uid: "b5".to_string(),
                species_id: BeeSpeciesId::Brave,
                level: 2,
                xp: None,
                hive_slot: Some(4),
                gifted: None,
            },
        ];

        let speed_mult = get_blender_speed_multiplier(&s);
        assert!((speed_mult - (1.0 + 3.0 * 0.04)).abs() < 1e-6);

        s = add_inventory_item(cat, &s, ItemId::SunflowerSeed, 10);
        s = add_inventory_item(cat, &s, ItemId::RoyalJelly, 2);
        let start_craft = start_blender_craft(cat, &s, BlenderRecipeId::CraftOil, 2, 1_000_000);
        assert!(start_craft.ok);
        assert!(start_craft.state.blender_queue.is_some());
        assert!(!is_blender_ready(start_craft.state.blender_queue.as_ref()));
        assert_eq!(
            start_blender_craft(
                cat,
                &start_craft.state,
                BlenderRecipeId::CraftOil,
                1,
                1_000_000
            )
            .reason,
            Some(StartBlenderFailReason::Busy)
        );

        let mid_state = advance_blender_queue(&start_craft.state, 10.0);
        let mid_job = mid_state.blender_queue.as_ref().expect("mid job");
        assert!((mid_job.progress_sec - 10.0 * speed_mult).abs() < 1e-6);
        let ticket_cost = get_blender_speedup_ticket_cost(Some(mid_job), speed_mult);
        assert!(ticket_cost >= 1.0);

        let finished_state = advance_blender_queue(&mid_state, 120.0);
        assert!(is_blender_ready(finished_state.blender_queue.as_ref()));
        let collected = collect_blender_craft(cat, &finished_state);
        assert!(collected.ok);
        assert_eq!(collected.output_item_id, Some(ItemId::Oil));
        assert_eq!(collected.output_count, Some(2));
        assert_eq!(collected.state.blender_queue, None);
        assert_eq!(get_item_count(cat, &collected.state, ItemId::Oil), 2);
        s = collected.state;

        s = add_inventory_item(cat, &s, ItemId::Pineapple, 5);
        s = add_inventory_item(cat, &s, ItemId::RoyalJelly, 1);
        let enz_start =
            start_blender_craft(cat, &s, BlenderRecipeId::CraftEnzymes, 1, 2_000_000);
        assert!(enz_start.ok);
        let before_tickets = enz_start.state.tickets;
        let sped_up = speed_up_blender_with_tickets(cat, &enz_start.state);
        assert!(sped_up.ok);
        assert!(sped_up.tickets_spent >= 1.0);
        assert_eq!(sped_up.state.tickets, before_tickets - sped_up.tickets_spent);
        assert_eq!(get_item_count(cat, &sped_up.state, ItemId::Enzymes), 1);
    }

    #[test]
    fn d3_craft_recipe_queues_and_completes() {
        let cat = global_catalog().expect("catalog");
        let mut s = make_test_state(5_000);
        s.honey = 25_000.0;
        s = add_inventory_item(cat, &s, ItemId::RoyalJelly, 10);
        s = add_inventory_item(cat, &s, ItemId::Strawberry, 60);

        let started = craft_recipe(cat, &s, BlenderRecipeId::CraftRedExtract, 1, 5_000);
        assert!(started.ok);
        let job = started.state.blender_queue.as_ref().expect("job");
        assert_eq!(job.recipe_id, BlenderRecipeId::CraftRedExtract);

        let progressed = advance_blender_queue(&started.state, job.duration_sec + 1.0);
        assert!(is_blender_ready(progressed.blender_queue.as_ref()));

        let collected = collect_blender_craft(cat, &progressed);
        assert!(collected.ok);
        assert_eq!(collected.output_item_id, Some(ItemId::RedExtract));
        assert!(get_item_count(cat, &collected.state, ItemId::RedExtract) >= 1);
    }

    #[test]
    fn phase_8_offline_summary_captures_blender() {
        let catalog = global_catalog().expect("catalog");
        let mut with_work = make_test_state(10_000);
        with_work.last_saved_at_ms = Some(1_000_000);
        with_work.blender_queue = Some(BlenderJob {
            recipe_id: catalog.crafting.blender_recipes[0].id,
            count: 1,
            duration_sec: 60.0,
            progress_sec: 5.0,
            started_at_ms: 1_000_000,
        });

        let short_offline = apply_offline_progress(catalog, &with_work, 1_030_000);
        assert_eq!(
            compute_offline_summary(catalog, &with_work, &short_offline, 1_030_000),
            None
        );

        let long_now = 1_000_000 + 180_000;
        let long_offline = apply_offline_progress(catalog, &with_work, long_now);
        let summary =
            compute_offline_summary(catalog, &with_work, &long_offline, long_now).expect("summary");
        assert_eq!(summary.elapsed_sec, 180.0);
        assert!(summary.blender_completed);
    }
}

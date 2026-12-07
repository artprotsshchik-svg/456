//! Детерминированный симулятор экономики и прогрессии (1:1 порт `scripts/sim.ts`).
//! Использует реальные каталоги `GameCatalog` и чистые формулы `crate::logic::*`.

use std::collections::{BTreeMap, BTreeSet};
use std::f64::consts::PI;

use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;

use crate::catalog::GameCatalog;
use crate::error::CoreResult;
use crate::logic::{
    apply_buff_stack, buy_and_hatch_egg, buy_hive_slot, buy_or_equip_backpack,
    buy_or_equip_belt, buy_or_equip_boots, buy_or_equip_guard, buy_or_equip_mask,
    buy_or_equip_sprinkler, buy_or_equip_tool, buy_treats_pack, claim_badge_reward,
    claim_meta_milestone, compute_tool_swing_power, create_initial_active_buffs,
    create_initial_save_state, feed_bee_treats, get_active_buff_stacks,
    get_backpack_capacity, get_badge_views, get_bee_flower_color_multiplier,
    get_bee_power_multiplier, get_conversion_multiplier, get_convert_rate_per_sec,
    get_crit_stats, get_egg_price, get_field_base_flower_layers, get_field_flower_richness_mult,
    get_gather_coefficient, get_gifted_bonuses, get_hive_slot_cost, get_instant_conversion_ratio,
    get_meta_milestone_views, get_player_stat_summary, is_field_unlocked, sync_unlocked_badges,
};
use crate::math::js_round;
use crate::types::{
    AbilityKind, ActiveBuffs, BackpackId, BeltId, BootsId, BuffId, EggId, FieldDef,
    GameSaveState, GuardId, MaskId, PollenByColor, PollenColor, SprinklerId, ToolDef, ToolId,
    ToolZoneShape,
};

/// Базовые размеры сетки поля из `src/game/theme.ts` (`CHUNK_SIZE`, `FLOWERS_GRID`).
pub const CHUNK_SIZE: f64 = 360.0;
pub const FLOWERS_GRID: u32 = 10;

/// Оценка экономики конкретного поля при стационарных баффах (`FieldEconomyEstimate`).
#[derive(Debug, Clone, PartialEq)]
pub struct FieldEconomyEstimate {
    pub field: FieldDef,
    pub effective_hps: f64,
    pub raw_pollen_per_sec: f64,
    pub tool_pollen_per_sec: f64,
    pub bee_pollen_per_sec: f64,
    pub sprinkler_pollen_per_sec: f64,
    pub backpack_cap: f64,
    pub fill_time_sec: f64,
    pub travel_time_sec: f64,
    pub convert_time_sec: f64,
    pub cycle_time_sec: f64,
    pub cycle_honey: f64,
    pub avg_color_buff: f64,
}

/// Запись достигнутой вехи прогрессии (`MilestoneRecord`).
#[derive(Debug, Clone, PartialEq)]
pub struct MilestoneRecord {
    pub id: String,
    pub label: String,
    pub time_sec: f64,
    pub bees: usize,
    pub total_honey: f64,
    pub hps: f64,
    pub field: String,
    pub tool: String,
    pub backpack: String,
}

/// Метрики одного шага покупки в симуляции (`SimStepMetrics`).
#[derive(Debug, Clone, PartialEq)]
pub struct SimStepMetrics {
    pub t_sec: f64,
    pub action: String,
    pub cost: f64,
    pub bees: usize,
    pub hps: f64,
    pub field: String,
    pub convert_share: f64,
    pub travel_share: f64,
    pub tool_share: f64,
}

/// Итоговый результат прогона симуляции экономики (`SimulationResult`).
#[derive(Debug, Clone, PartialEq)]
pub struct SimulationResult {
    pub seed: u32,
    pub total_sim_sec: f64,
    pub final_state: GameSaveState,
    pub final_estimate: FieldEconomyEstimate,
    pub milestones: Vec<MilestoneRecord>,
    pub steps: Vec<SimStepMetrics>,
    pub max_wait_sec: f64,
    pub max_wait_action: String,
}

/// Детерминированный 32-битный PRNG Mulberry32 (1:1 `createMulberry32` из `scripts/sim.ts`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Mulberry32 {
    state: u32,
}

impl Mulberry32 {
    pub fn new(seed: u32) -> Self {
        Self { state: seed }
    }

    pub fn next_f64(&mut self) -> f64 {
        self.state = self.state.wrapping_add(0x6d2b_79f5);
        let a = self.state;
        let mut t = (a ^ (a >> 15)).wrapping_mul(1 | a);
        t = (t.wrapping_add((t ^ (t >> 7)).wrapping_mul(61 | t))) ^ t;
        ((t ^ (t >> 14)) as f64) / 4_294_967_296.0
    }
}

fn ability_kind_to_buff_id(kind: AbilityKind) -> Option<BuffId> {
    match kind {
        AbilityKind::Haste => Some(BuffId::Haste),
        AbilityKind::Focus => Some(BuffId::Focus),
        AbilityKind::Melody => Some(BuffId::Melody),
        AbilityKind::HoneyMark => Some(BuffId::HoneyMark),
        AbilityKind::PollenMark => Some(BuffId::PollenMark),
        AbilityKind::Inspire => Some(BuffId::Inspire),
        AbilityKind::BlueBoost => Some(BuffId::BlueBoost),
        AbilityKind::RedBoost => Some(BuffId::RedBoost),
        AbilityKind::WhiteBoost => Some(BuffId::WhiteBoost),
        AbilityKind::Bomb
        | AbilityKind::TabbyLove
        | AbilityKind::Beamstorm
        | AbilityKind::GumdropBarrage
        | AbilityKind::RedPulse
        | AbilityKind::BluePulse
        | AbilityKind::FestiveGift
        | AbilityKind::MindHack => None,
    }
}

pub fn estimate_tool_area_px2(tool: &ToolDef) -> f64 {
    let r = tool.range;
    let arc_rad = (tool.arc_deg * PI) / 180.0;
    if tool.id == ToolId::Rake {
        return 4.0 * 26.0 * (r * 0.88) + 0.5 * PI * 26.0 * 26.0;
    }
    if tool.id == ToolId::Clippers {
        return (60.0 + r * 0.22) * r * 0.9;
    }
    if tool.id == ToolId::HoneyDipper {
        return PI * (r * 0.56).powi(2);
    }
    if tool.shape == ToolZoneShape::MagnetCircle
        || tool.shape == ToolZoneShape::PulseRing
        || tool.arc_deg >= 360.0
    {
        return PI * r * r * 0.84;
    }
    if tool.id == ToolId::Gummyballer {
        return 0.5 * r * r * arc_rad + PI * (r * 0.45).powi(2) * 0.4;
    }
    if tool.shape == ToolZoneShape::ScytheArc {
        return 0.5 * (r * r - (r * 0.34).powi(2)) * arc_rad;
    }
    if tool.shape == ToolZoneShape::PetalWave {
        return 0.5 * r * r * arc_rad * 0.86;
    }
    0.5 * r * r * arc_rad
}

fn build_steady_state_buffs(catalog: &GameCatalog, state: &GameSaveState) -> ActiveBuffs {
    let mut buffs = create_initial_active_buffs(catalog);
    let now_sec = 1000.0;
    let gifted = get_gifted_bonuses(&state.bees);
    let token_pickup_efficiency = 0.78;

    let mut rate_by_buff: BTreeMap<BuffId, f64> = BTreeMap::new();
    for b in &state.bees {
        let Some(sp) = catalog.bee_species.get(&b.species_id) else {
            continue;
        };
        let cd = crate::logic::get_bee_ability_cooldown_sec(
            catalog,
            sp.ability_cooldown,
            b.level,
            b.gifted.unwrap_or(false),
        );
        let pool = &sp.token_pool;
        if pool.is_empty() {
            continue;
        }
        let pool_len = pool.len() as f64;
        for &tok in pool {
            if let Some(meta) = catalog.bees.token_meta.get(&tok) {
                if meta.duration_sec > 0.0 {
                    if let Some(buff_id) = ability_kind_to_buff_id(tok) {
                        let entry = rate_by_buff.entry(buff_id).or_insert(0.0);
                        *entry += (1.0 / cd) / pool_len;
                    }
                }
            }
        }
    }

    for (buff_id, rate) in rate_by_buff {
        let Some(meta) = catalog.bees.buff_meta.get(&buff_id) else {
            continue;
        };
        if meta.duration_sec <= 0.0 {
            continue;
        }
        let expected_stacks = meta.max_stacks.min(
            (rate * meta.duration_sec * token_pickup_efficiency + 0.35)
                .floor()
                .max(0.0) as u32,
        );
        let stacks_to_apply = if buff_id == BuffId::Inspire {
            if expected_stacks > 0 { 1 } else { 0 }
        } else {
            expected_stacks
        };
        for i in 0..stacks_to_apply {
            buffs = apply_buff_stack(
                catalog,
                &buffs,
                buff_id,
                now_sec + (i as f64) * 0.01,
                None,
            );
        }
    }

    // Keep slight royal/gifted haste stability at 0 if no haste producers
    if gifted.unique_gifted_species_count >= 12
        && get_active_buff_stacks(Some(&buffs), BuffId::Inspire, now_sec) == 0
    {
        buffs = apply_buff_stack(catalog, &buffs, BuffId::Inspire, now_sec, None);
    }
    buffs
}

/// Оценка доходности конкретного поля при стационарном наборе баффов (1:1 `estimateFieldEconomy`).
pub fn estimate_field_economy(
    catalog: &GameCatalog,
    state: &GameSaveState,
    field: &FieldDef,
    steady_buffs: Option<&ActiveBuffs>,
) -> CoreResult<FieldEconomyEstimate> {
    let now_sec = 1000.0;
    let owned_buffs;
    let buffs = match steady_buffs {
        Some(b) => b,
        None => {
            owned_buffs = build_steady_state_buffs(catalog, state);
            &owned_buffs
        }
    };
    let coeff = get_gather_coefficient(catalog, state);
    let tool = catalog
        .tool_by_id
        .get(&state.tool_id)
        .or_else(|| catalog.equipment.tools.first())
        .ok_or_else(|| crate::error::CoreError::InvalidState("catalog.equipment.tools empty".into()))?;
    let sprinkler = state
        .sprinkler_id
        .and_then(|id| catalog.sprinkler_by_id.get(&id));
    let gifted = get_gifted_bonuses(&state.bees);
    // TS-QUIRK: sim.ts вызывает getPlayerStatSummary(state, buffs, nowSec, field.id) без nowMs.
    let summary = get_player_stat_summary(catalog, state, Some(buffs), now_sec, Some(field.id), 0);
    let crit = get_crit_stats(catalog, Some(buffs), &state.bees, now_sec, Some(state));
    let avg_crit_mult = 1.0 + crit.crit_chance * (crit.crit_multiplier - 1.0);

    let haste_stacks = get_active_buff_stacks(Some(buffs), BuffId::Haste, now_sec) as f64;
    let haste_swing_mult = 1.0 + haste_stacks * catalog.constants.haste_player_swing_per_stack;
    let haste_bee_mult = 1.0 + haste_stacks * catalog.constants.haste_bee_bonus_per_stack;
    let royal_swarm_mult = 1.0 + gifted.swarm_gather_speed_bonus;

    let avg_color_buff = field.color_weights.white * summary.white_mult
        + field.color_weights.blue * summary.blue_mult
        + field.color_weights.red * summary.red_mult;

    let base_layers = get_field_base_flower_layers(field);
    let avg_layers = base_layers as f64;
    let layer_richness = get_field_flower_richness_mult(field);
    let avg_tier_scale = 1.49 + 0.08 * ((base_layers.saturating_sub(1)) as f64);
    let avg_flower_max_pollen =
        4.0_f64.max(js_round(13.5 * coeff * field.pollen_mult * layer_richness * avg_tier_scale));
    let cell_area = (CHUNK_SIZE / (FLOWERS_GRID as f64)).powi(2);
    let availability_factor = match sprinkler {
        Some(sp) => 0.95_f64.min(0.78 + sp.regrow_boost * 0.06),
        None => 0.78,
    };
    let covered_flowers =
        1.0_f64.max((estimate_tool_area_px2(tool) / cell_area) * availability_factor);

    let swing_power = compute_tool_swing_power(catalog, tool.power, coeff, 1.0);
    let mut tool_passive_mult = 1.0;
    let mut tool_direct_honey_ratio = 0.0;
    match tool.id {
        ToolId::Pulsar => tool_passive_mult = 1.12,
        ToolId::ElectroMagnet => tool_passive_mult = 1.16,
        ToolId::HoneyDipper => tool_direct_honey_ratio = 0.12,
        ToolId::BubbleWand => tool_passive_mult = 1.0 + 0.16 * field.color_weights.blue,
        ToolId::Scythe => tool_passive_mult = 1.0 + 0.16 * field.color_weights.red,
        ToolId::PorcelainDipper => tool_passive_mult = 1.2,
        ToolId::PetalWand => {
            tool_passive_mult = 1.14;
            tool_direct_honey_ratio = 0.08;
        }
        ToolId::TidePopper => tool_passive_mult = 1.0 + 0.3 * field.color_weights.blue,
        ToolId::DarkScythe => tool_passive_mult = 1.0 + 0.4 * field.color_weights.red,
        ToolId::Gummyballer => {
            tool_passive_mult = 1.0 + 0.22 * field.color_weights.white;
            tool_direct_honey_ratio = 0.1;
        }
        ToolId::Scoop
        | ToolId::Rake
        | ToolId::Clippers
        | ToolId::Magnet
        | ToolId::Vacuum
        | ToolId::SuperScooper => {}
    }

    let broken = avg_layers.min(1.0_f64.max(tool.layer_break.unwrap_or(1) as f64));
    let tool_layer_cap = avg_flower_max_pollen * (broken / avg_layers);
    let max_swing_fraction = (0.28 + 0.08 * (tool.layer_break.unwrap_or(1).min(4) as f64)).min(0.60);
    let swing_flower_cap = tool_layer_cap.min(avg_flower_max_pollen * max_swing_fraction);
    let per_flower_yield =
        swing_flower_cap.min(swing_power * avg_color_buff * tool_passive_mult * avg_crit_mult);
    let swing_period = 0.12_f64.max(tool.cooldown / haste_swing_mult);
    let tool_raw_per_sec = (covered_flowers * per_flower_yield) / swing_period;

    let mut bee_raw_per_sec = 0.0;
    let mut bee_direct_honey_per_sec = 0.0;
    let bee_single_layer_cap = avg_flower_max_pollen / avg_layers;
    let bee_two_layer_cap = avg_flower_max_pollen * 1.0_f64.min(2.0 / avg_layers);

    for owned in &state.bees {
        let Some(sp) = catalog.bee_species.get(&owned.species_id) else {
            continue;
        };
        let bee_power = get_bee_power_multiplier(catalog, owned, Some(state));
        let bee_speed =
            catalog.constants.bee_base_speed * sp.gather_speed * haste_bee_mult * royal_swarm_mult;
        let harvest_dur = 2.65 / (sp.gather_speed * haste_bee_mult * royal_swarm_mult);
        let cycle_sec = 115.0 / 80.0_f64.max(bee_speed) + harvest_dur;

        let color_match = field.color_weights.white
            * get_bee_flower_color_multiplier(sp.color, PollenColor::White)
            + field.color_weights.blue
                * get_bee_flower_color_multiplier(sp.color, PollenColor::Blue)
            + field.color_weights.red
                * get_bee_flower_color_multiplier(sp.color, PollenColor::Red);

        if matches!(
            sp.id,
            crate::types::BeeSpeciesId::Bomber | crate::types::BeeSpeciesId::Rascal
        ) {
            let dive_sec = 115.0 / 80.0_f64.max(bee_speed) + 0.72;
            let splash_want = sp.gather_amount
                * 0.50
                * bee_power
                * coeff
                * field.bomber_mult
                * (1.0 + gifted.bomb_pollen_bonus)
                * color_match
                * avg_color_buff;
            let splash_taken = 3.2 * bee_two_layer_cap.min(splash_want);
            bee_raw_per_sec += splash_taken / dive_sec;
        } else {
            let want = 0.56
                * sp.gather_amount
                * bee_power
                * coeff
                * color_match
                * avg_color_buff
                * avg_crit_mult;
            let mut taken = bee_single_layer_cap.min(want);
            if sp.id == crate::types::BeeSpeciesId::Shocked {
                taken += (bee_two_layer_cap
                    .min(want * (0.75 + gifted.shocked_chain_bonus))
                    * 3.0)
                    / 3.0;
            }
            bee_raw_per_sec += taken / cycle_sec;
            if sp.id == crate::types::BeeSpeciesId::Honey {
                bee_direct_honey_per_sec += (taken * 0.2 * field.honey_mult) / cycle_sec;
            }
        }

        if sp.token_pool.contains(&AbilityKind::Bomb) {
            let token_cd = crate::logic::get_bee_ability_cooldown_sec(
                catalog,
                sp.ability_cooldown,
                owned.level,
                owned.gifted.unwrap_or(false),
            );
            let ability_lvl_mult =
                crate::logic::get_bee_ability_power_multiplier(catalog, owned.level);
            let bomb_burst = 3.5
                * bee_two_layer_cap.min(
                    16.0 * bee_power
                        * coeff
                        * field.bomber_mult
                        * (1.0 + gifted.bomb_pollen_bonus)
                        * ability_lvl_mult
                        * avg_color_buff,
                );
            bee_raw_per_sec += (bomb_burst * 0.8) / (token_cd * (sp.token_pool.len() as f64));
        }
    }

    let sprinkler_pollen_per_sec = match sprinkler {
        Some(sp) => sp.power_per_sec * (sp.max_placed as f64) * avg_color_buff * 0.35,
        None => 0.0,
    };

    let raw_pollen_per_sec = tool_raw_per_sec + bee_raw_per_sec + sprinkler_pollen_per_sec;
    let instant_ratio = field.color_weights.white
        * get_instant_conversion_ratio(
            catalog,
            state,
            PollenColor::White,
            Some(buffs),
            now_sec,
            Some(field.id),
            0,
        )
        + field.color_weights.blue
            * get_instant_conversion_ratio(
                catalog,
                state,
                PollenColor::Blue,
                Some(buffs),
                now_sec,
                Some(field.id),
                0,
            )
        + field.color_weights.red
            * get_instant_conversion_ratio(
                catalog,
                state,
                PollenColor::Red,
                Some(buffs),
                now_sec,
                Some(field.id),
                0,
            );

    let conv_mult = get_conversion_multiplier(catalog, state, Some(buffs), now_sec);
    let backpack_fill_rate = 0.5_f64.max(raw_pollen_per_sec * (1.0 - instant_ratio));
    let backpack_cap = get_backpack_capacity(catalog, state, Some(buffs), now_sec);
    let fill_time_sec = backpack_cap / backpack_fill_rate;

    let field_dist = (field.cx - catalog.constants.hive_plaza.pad_x)
        .hypot(field.cy - catalog.constants.hive_plaza.pad_y);
    let player_speed = catalog.constants.player_base_speed * summary.speed_mult;
    let travel_time_sec = (2.0 * field_dist) / 60.0_f64.max(player_speed);

    let convert_rate = get_convert_rate_per_sec(catalog, state, Some(buffs), now_sec);
    let convert_time_sec = backpack_cap / 1.0_f64.max(convert_rate);

    let cycle_time_sec = fill_time_sec + travel_time_sec + convert_time_sec;
    let direct_honey_per_sec = tool_raw_per_sec * tool_direct_honey_ratio * field.honey_mult
        + bee_direct_honey_per_sec
        + raw_pollen_per_sec * instant_ratio * conv_mult;
    let cycle_honey = backpack_cap * conv_mult + direct_honey_per_sec * fill_time_sec;
    let effective_hps = cycle_honey / cycle_time_sec;

    Ok(FieldEconomyEstimate {
        field: field.clone(),
        effective_hps,
        raw_pollen_per_sec,
        tool_pollen_per_sec: tool_raw_per_sec,
        bee_pollen_per_sec: bee_raw_per_sec,
        sprinkler_pollen_per_sec,
        backpack_cap,
        fill_time_sec,
        travel_time_sec,
        convert_time_sec,
        cycle_time_sec,
        cycle_honey,
        avg_color_buff,
    })
}

fn get_best_field_economy(
    catalog: &GameCatalog,
    state: &GameSaveState,
) -> CoreResult<FieldEconomyEstimate> {
    let unlocked: Vec<&FieldDef> = catalog
        .world
        .fields
        .iter()
        .filter(|f| is_field_unlocked(state, f))
        .collect();
    if unlocked.is_empty() {
        return Err(crate::error::CoreError::InvalidState(
            "no unlocked fields available".into(),
        ));
    }
    let buffs = build_steady_state_buffs(catalog, state);
    let mut best = estimate_field_economy(catalog, state, unlocked[0], Some(&buffs))?;
    for f in unlocked.iter().skip(1) {
        let est = estimate_field_economy(catalog, state, f, Some(&buffs))?;
        if est.effective_hps > best.effective_hps {
            best = est;
        }
    }
    Ok(best)
}

#[derive(Debug, Clone)]
enum CandidateKind {
    Backpack(BackpackId),
    Tool(ToolId),
    Sprinkler(SprinklerId),
    Mask(MaskId),
    Boots(BootsId),
    Belt(BeltId),
    Guard(GuardId),
    Bee {
        egg_id: EggId,
        r1: f64,
        r2: f64,
        r3: f64,
    },
    Treat {
        bee_uid: String,
        amount: u64,
        cost: f64,
    },
}

#[derive(Debug, Clone)]
struct CandidateAction {
    label: String,
    cost: f64,
    gate_priority: bool,
    kind: CandidateKind,
}

impl CandidateAction {
    fn apply(&self, catalog: &GameCatalog, state: &GameSaveState) -> CoreResult<GameSaveState> {
        match &self.kind {
            CandidateKind::Backpack(id) => Ok(buy_or_equip_backpack(catalog, state, *id).state),
            CandidateKind::Tool(id) => Ok(buy_or_equip_tool(catalog, state, *id).state),
            CandidateKind::Sprinkler(id) => Ok(buy_or_equip_sprinkler(catalog, state, *id).state),
            CandidateKind::Mask(id) => Ok(buy_or_equip_mask(catalog, state, *id).state),
            CandidateKind::Boots(id) => Ok(buy_or_equip_boots(catalog, state, *id).state),
            CandidateKind::Belt(id) => Ok(buy_or_equip_belt(catalog, state, *id).state),
            CandidateKind::Guard(id) => Ok(buy_or_equip_guard(catalog, state, *id).state),
            CandidateKind::Bee { egg_id, r1, r2, r3 } => {
                let mut cur = state.clone();
                if (cur.bees.len() as u32) >= cur.hive_slots {
                    cur = buy_hive_slot(catalog, &cur).state;
                }
                let mut dummy_rng = ChaCha8Rng::seed_from_u64(0);
                Ok(buy_and_hatch_egg(
                    catalog,
                    &cur,
                    *egg_id,
                    None,
                    Some(*r1),
                    Some(*r2),
                    Some(*r3),
                    1000,
                    &mut dummy_rng,
                )?
                .state)
            }
            CandidateKind::Treat {
                bee_uid,
                amount,
                cost,
            } => {
                let bought = buy_treats_pack(catalog, state, *amount as i64, Some(*cost));
                if !bought.ok {
                    return Ok(state.clone());
                }
                Ok(feed_bee_treats(catalog, &bought.state, bee_uid, *amount).state)
            }
        }
    }
}

fn build_candidates(
    catalog: &GameCatalog,
    state: &GameSaveState,
    rng: &mut Mulberry32,
) -> Vec<CandidateAction> {
    let mut list = Vec::new();

    // 1. Next Backpack
    let cur_bp_cap = catalog
        .equipment
        .backpacks
        .iter()
        .find(|b| b.id == state.backpack_id)
        .map(|b| b.capacity)
        .unwrap_or(0.0);
    for bp in &catalog.equipment.backpacks {
        if !state.unlocked_backpacks.contains(&bp.id) && bp.capacity > cur_bp_cap {
            list.push(CandidateAction {
                label: format!("Рюкзак: {}", bp.name),
                cost: bp.cost,
                gate_priority: false,
                kind: CandidateKind::Backpack(bp.id),
            });
            break;
        }
    }

    // 2. Next Tools (up to 3 cheapest unowned higher-power tools)
    let cur_tool_power = catalog
        .equipment
        .tools
        .iter()
        .find(|t| t.id == state.tool_id)
        .map(|t| t.power)
        .unwrap_or(0.0);
    for tool in catalog
        .equipment
        .tools
        .iter()
        .filter(|t| !state.unlocked_tools.contains(&t.id) && t.power > cur_tool_power)
        .take(3)
    {
        list.push(CandidateAction {
            label: format!("Инструмент: {}", tool.name),
            cost: tool.cost,
            gate_priority: false,
            kind: CandidateKind::Tool(tool.id),
        });
    }

    // 3. Next Sprinkler
    let cur_sp_idx: isize = state
        .sprinkler_id
        .and_then(|id| {
            catalog
                .equipment
                .sprinklers
                .iter()
                .position(|sp| sp.id == id)
        })
        .map(|i| i as isize)
        .unwrap_or(-1);
    if let Some(next_sp) = catalog
        .equipment
        .sprinklers
        .get((cur_sp_idx + 1) as usize)
    {
        if !state.unlocked_sprinklers.contains(&next_sp.id) {
            list.push(CandidateAction {
                label: format!("Спринклер: {}", next_sp.name),
                cost: next_sp.cost,
                gate_priority: false,
                kind: CandidateKind::Sprinkler(next_sp.id),
            });
        }
    }

    // 4. Equipment: Masks, Boots, Belts, Guards
    for mask in &catalog.equipment.masks {
        if !state.unlocked_masks.contains(&mask.id) {
            list.push(CandidateAction {
                label: format!("Маска: {}", mask.name),
                cost: mask.cost,
                gate_priority: false,
                kind: CandidateKind::Mask(mask.id),
            });
        }
    }
    for boots in &catalog.equipment.boots {
        if !state.unlocked_boots.contains(&boots.id) {
            list.push(CandidateAction {
                label: format!("Ботинки: {}", boots.name),
                cost: boots.cost,
                gate_priority: false,
                kind: CandidateKind::Boots(boots.id),
            });
            break;
        }
    }
    for belt in &catalog.equipment.belts {
        if !state.unlocked_belts.contains(&belt.id) {
            list.push(CandidateAction {
                label: format!("Пояс: {}", belt.name),
                cost: belt.cost,
                gate_priority: false,
                kind: CandidateKind::Belt(belt.id),
            });
            break;
        }
    }
    let unlocked_guards = state.unlocked_guards.as_deref().unwrap_or(&[]);
    for guard in &catalog.equipment.guards {
        if !unlocked_guards.contains(&guard.id) {
            list.push(CandidateAction {
                label: format!("Наплечник: {}", guard.name),
                cost: guard.cost,
                gate_priority: false,
                kind: CandidateKind::Guard(guard.id),
            });
        }
    }

    // 5. Hive Slot + Egg
    if (state.bees.len() as u32) < catalog.constants.max_hive_slots {
        let need_slot = (state.bees.len() as u32) >= state.hive_slots;
        let slot_cost = if need_slot {
            get_hive_slot_cost(catalog, state.hive_slots)
        } else {
            0.0
        };
        let egg_choices = [EggId::BasicEgg];
        for egg_id in egg_choices {
            let egg_cost = get_egg_price(catalog, state, egg_id);
            let total_cost = slot_cost + egg_cost;
            let next_gate = catalog
                .constants
                .field_gates
                .iter()
                .copied()
                .find(|&g| (g as usize) > state.bees.len());
            let is_near_gate = next_gate.is_some_and(|g| (g as usize) - state.bees.len() <= 5);
            let r1 = rng.next_f64();
            let r2 = rng.next_f64();
            let r3 = rng.next_f64();
            list.push(CandidateAction {
                label: format!("Пчела #{} (обычн.)", state.bees.len() + 1),
                cost: total_cost,
                gate_priority: is_near_gate,
                kind: CandidateKind::Bee { egg_id, r1, r2, r3 },
            });
        }
    }

    // 6. Upgrade lowest-level bee with treats
    if let Some(lowest_bee) = state.bees.iter().min_by_key(|b| b.level) {
        // Keep TS reduce tie-breaking on strictly less (`b.level < min.level`): `Iterator::min_by_key` picks first equal.
        if lowest_bee.level < catalog.constants.max_bee_level {
            let treat_amount: u64 = if state.bees.len() >= 30 {
                1000
            } else if state.bees.len() >= 12 {
                250
            } else {
                50
            };
            let treat_cost = (treat_amount as f64) * 10.0;
            list.push(CandidateAction {
                label: format!("Угостить пчелу (ур. {})", lowest_bee.level),
                cost: treat_cost,
                gate_priority: false,
                kind: CandidateKind::Treat {
                    bee_uid: lowest_bee.uid.clone(),
                    amount: treat_amount,
                    cost: treat_cost,
                },
            });
        }
    }

    list
}

/// Прогон детерминированной симуляции прогрессии и экономики (1:1 `runEconomySimulation`).
pub fn run_economy_simulation(
    catalog: &GameCatalog,
    seed: Option<u32>,
    max_sim_sec: Option<f64>,
) -> CoreResult<SimulationResult> {
    let seed = seed.unwrap_or(20_260_401);
    let max_sim_sec = max_sim_sec.unwrap_or(180.0 * 60.0);
    let mut rng = Mulberry32::new(seed);

    let mut state = create_initial_save_state(catalog, 1_000_000);
    let mut t_sec = 0.0;

    let mut milestones: Vec<MilestoneRecord> = Vec::new();
    let mut seen_milestones: BTreeSet<String> = BTreeSet::new();
    let mut steps: Vec<SimStepMetrics> = Vec::new();
    let mut max_wait_sec = 0.0;
    let mut max_wait_action = String::new();

    let record_milestone = |id: String,
                            label: String,
                            est: &FieldEconomyEstimate,
                            state: &GameSaveState,
                            t_sec: f64,
                            milestones: &mut Vec<MilestoneRecord>,
                            seen_milestones: &mut BTreeSet<String>| {
        if seen_milestones.contains(&id) {
            return;
        }
        seen_milestones.insert(id.clone());
        let tool_name = catalog
            .equipment
            .tools
            .iter()
            .find(|t| t.id == state.tool_id)
            .map(|t| t.name.clone())
            .unwrap_or_else(|| format!("{:?}", state.tool_id));
        let backpack_name = catalog
            .equipment
            .backpacks
            .iter()
            .find(|b| b.id == state.backpack_id)
            .map(|b| b.name.clone())
            .unwrap_or_else(|| format!("{:?}", state.backpack_id));
        milestones.push(MilestoneRecord {
            id,
            label,
            time_sec: t_sec,
            bees: state.bees.len(),
            total_honey: js_round(state.stats.total_honey),
            hps: js_round(est.effective_hps * 10.0) / 10.0,
            field: est.field.short_name.clone(),
            tool: tool_name,
            backpack: backpack_name,
        });
    };

    let check_milestones = |est: &FieldEconomyEstimate,
                            state: &GameSaveState,
                            t_sec: f64,
                            milestones: &mut Vec<MilestoneRecord>,
                            seen_milestones: &mut BTreeSet<String>| {
        for &gate in &catalog.constants.field_gates {
            if state.bees.len() >= (gate as usize) {
                record_milestone(
                    format!("bees_{gate}"),
                    format!("{gate} пчёл (ворота)"),
                    est,
                    state,
                    t_sec,
                    milestones,
                    seen_milestones,
                );
            }
        }
        if state.bees.len() >= 50 {
            record_milestone(
                "bees_50".to_string(),
                "50 пчёл".to_string(),
                est,
                state,
                t_sec,
                milestones,
                seen_milestones,
            );
        }

        let bp_checks = [
            (BackpackId::Jar, "jar"),
            (BackpackId::Backpack, "backpack"),
            (BackpackId::Canister, "canister"),
            (BackpackId::MegaJug, "mega_jug"),
            (BackpackId::Compressor, "compressor"),
            (BackpackId::EliteBarrel, "elite_barrel"),
            (BackpackId::PortOHive, "port_o_hive"),
            (BackpackId::PorcelainPortOHive, "porcelain_port_o_hive"),
            (BackpackId::CoconutCanister, "coconut_canister"),
        ];
        for (bp_id, slug) in bp_checks {
            if state.unlocked_backpacks.contains(&bp_id) {
                let name = catalog
                    .backpack_by_id
                    .get(&bp_id)
                    .map(|b| b.name.as_str())
                    .unwrap_or(slug);
                record_milestone(
                    format!("bp_{slug}"),
                    format!("Рюкзак: {name}"),
                    est,
                    state,
                    t_sec,
                    milestones,
                    seen_milestones,
                );
            }
        }

        let tool_checks = [
            (ToolId::Rake, "rake"),
            (ToolId::Clippers, "clippers"),
            (ToolId::Pulsar, "pulsar"),
            (ToolId::HoneyDipper, "honey_dipper"),
            (ToolId::PorcelainDipper, "porcelain_dipper"),
            (ToolId::PetalWand, "petal_wand"),
            (ToolId::TidePopper, "tide_popper"),
            (ToolId::DarkScythe, "dark_scythe"),
            (ToolId::Gummyballer, "gummyballer"),
        ];
        for (tool_id, slug) in tool_checks {
            if state.unlocked_tools.contains(&tool_id) {
                let name = catalog
                    .tool_by_id
                    .get(&tool_id)
                    .map(|t| t.name.as_str())
                    .unwrap_or(slug);
                record_milestone(
                    format!("tool_{slug}"),
                    format!("Инстр.: {name}"),
                    est,
                    state,
                    t_sec,
                    milestones,
                    seen_milestones,
                );
            }
        }

        let mask_checks = [
            (MaskId::HoneyMask, "honey_mask"),
            (MaskId::GummyMask, "gummy_mask"),
            (MaskId::DemonMask, "demon_mask"),
            (MaskId::DiamondMask, "diamond_mask"),
        ];
        for (mask_id, slug) in mask_checks {
            if state.unlocked_masks.contains(&mask_id) {
                let name = catalog
                    .mask_by_id
                    .get(&mask_id)
                    .map(|m| m.name.as_str())
                    .unwrap_or(slug);
                record_milestone(
                    format!("mask_{slug}"),
                    format!("Маска: {name}"),
                    est,
                    state,
                    t_sec,
                    milestones,
                    seen_milestones,
                );
            }
        }
    };

    let auto_claim_progress = |state: &mut GameSaveState| -> CoreResult<()> {
        *state = sync_unlocked_badges(catalog, state);
        let views = get_badge_views(catalog, Some(state));
        let badge_ids: Vec<(crate::types::BadgeId, u32)> = views
            .into_iter()
            .map(|v| (v.badge.id, v.claimable_count))
            .collect();
        for (badge_id, claimable_count) in badge_ids {
            let mut guard = 0u32;
            while claimable_count > guard && guard < 10 {
                let res = claim_badge_reward(catalog, state, badge_id);
                if !res.ok {
                    break;
                }
                *state = res.state;
                guard += 1;
            }
        }
        let milestone_views = get_meta_milestone_views(catalog, Some(state))?;
        for ms in milestone_views {
            if ms.reached && !ms.claimed {
                *state = claim_meta_milestone(catalog, state, ms.def.id)?.state;
            }
        }
        Ok(())
    };

    let mut cur_est = get_best_field_economy(catalog, &state)?;
    check_milestones(
        &cur_est,
        &state,
        t_sec,
        &mut milestones,
        &mut seen_milestones,
    );

    for _iter in 0..1000 {
        if t_sec >= max_sim_sec {
            break;
        }
        cur_est = get_best_field_economy(catalog, &state)?;
        let cur_hps = 1.0_f64.max(cur_est.effective_hps);

        let mut candidates = build_candidates(catalog, &state, &mut rng);
        if candidates.is_empty() {
            break;
        }

        let mut best_candidate: Option<CandidateAction> = None;
        let mut best_score = f64::INFINITY;

        for cand in &candidates {
            let wait_sec = 0.0_f64.max(cand.cost - state.honey) / cur_hps;
            if wait_sec > 2700.0 && candidates.len() > 1 {
                continue;
            }

            let mut pre_state = state.clone();
            pre_state.honey = state.honey.max(cand.cost);
            let sim_state = cand.apply(catalog, &pre_state)?;
            let next_est = get_best_field_economy(catalog, &sim_state)?;
            let delta_hps = 0.05_f64.max(next_est.effective_hps - cur_est.effective_hps);

            let gate_weight = if cand.gate_priority { 0.65 } else { 1.0 };
            let payback_sec = cand.cost / delta_hps;
            let score = (wait_sec * 1.15 + payback_sec * 0.55) * gate_weight;

            if score < best_score {
                best_score = score;
                best_candidate = Some(cand.clone());
            }
        }

        let best_candidate = match best_candidate {
            Some(c) => c,
            None => {
                candidates.sort_by(|a, b| a.cost.total_cmp(&b.cost));
                candidates.into_iter().next().expect("non-empty candidates")
            }
        };

        let add_stats_pollen = |st: &GameSaveState, amount: f64, field: &FieldDef| PollenByColor {
            white: st.stats.pollen_by_color.white + amount * field.color_weights.white,
            blue: st.stats.pollen_by_color.blue + amount * field.color_weights.blue,
            red: st.stats.pollen_by_color.red + amount * field.color_weights.red,
        };

        let wait_sec = 0.0_f64.max(best_candidate.cost - state.honey) / cur_hps;
        if t_sec + wait_sec > max_sim_sec {
            let rem = max_sim_sec - t_sec;
            let gained = js_round(rem * cur_hps);
            let pollen_earned = js_round(rem * cur_est.raw_pollen_per_sec);
            state.honey += gained;
            state.stats.total_honey += gained;
            state.stats.converted_honey = Some(state.stats.converted_honey.unwrap_or(0.0) + gained);
            state.stats.total_pollen += pollen_earned;
            state.stats.pollen_by_color = add_stats_pollen(&state, pollen_earned, &cur_est.field);
            t_sec = max_sim_sec;
            break;
        }

        if wait_sec > max_wait_sec {
            max_wait_sec = wait_sec;
            max_wait_action = best_candidate.label.clone();
        }

        if wait_sec > 0.0 {
            let honey_earned = best_candidate.cost - state.honey;
            let pollen_earned = js_round(wait_sec * cur_est.raw_pollen_per_sec);
            state.honey += honey_earned;
            state.stats.total_honey += honey_earned;
            state.stats.converted_honey =
                Some(state.stats.converted_honey.unwrap_or(0.0) + honey_earned);
            state.stats.total_pollen += pollen_earned;
            state.stats.pollen_by_color = add_stats_pollen(&state, pollen_earned, &cur_est.field);

            t_sec += wait_sec;
        }

        state = best_candidate.apply(catalog, &state)?;
        auto_claim_progress(&mut state)?;
        let after_est = get_best_field_economy(catalog, &state)?;
        check_milestones(
            &after_est,
            &state,
            t_sec,
            &mut milestones,
            &mut seen_milestones,
        );

        steps.push(SimStepMetrics {
            t_sec,
            action: best_candidate.label,
            cost: best_candidate.cost,
            bees: state.bees.len(),
            hps: after_est.effective_hps,
            field: after_est.field.short_name.clone(),
            convert_share: after_est.convert_time_sec / after_est.cycle_time_sec,
            travel_share: after_est.travel_time_sec / after_est.cycle_time_sec,
            tool_share: after_est.tool_pollen_per_sec / 1.0_f64.max(after_est.raw_pollen_per_sec),
        });

        if state.bees.len() >= 35
            && state.unlocked_backpacks.contains(&BackpackId::CoconutCanister)
            && state.unlocked_tools.contains(&ToolId::Gummyballer)
        {
            break;
        }
    }

    let final_estimate = get_best_field_economy(catalog, &state)?;
    Ok(SimulationResult {
        seed,
        total_sim_sec: t_sec,
        final_state: state,
        final_estimate,
        milestones,
        steps,
        max_wait_sec,
        max_wait_action,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::global_catalog;
    use crate::types::{BeeSpeciesId, OwnedBee};

    #[test]
    fn l2_l3_economy_and_progression_invariants_monotonic_tools_gear_gates_slots_and_calibrated_simulation_targets(
    ) {
        // Из `src/game/logic.test.ts` L3229-3353
        let cat = global_catalog().expect("catalog");

        // 1. Named L2 calibration constants are positive and cleanly wired
        assert_eq!(cat.constants.base_gather_coeff, 0.32);
        assert_eq!(cat.constants.tool_coeff_per_power, 0.0025);
        assert_eq!(cat.constants.base_convert_rate, 48.0);
        assert!(
            cat.constants.bee_convert_base > 0.0
                && cat.constants.bee_convert_per_level > 0.0
                && cat.constants.bee_convert_swarm_bonus_per_bee > 0.0
        );
        assert!(cat.constants.hive_slot_base_cost > 0.0 && cat.constants.hive_slot_cost_scale > 1.0);

        // 2. Tools scale monotonically in power, cost, layerBreak and DPS without 360-degree regressions
        for i in 1..cat.equipment.tools.len() {
            let prev = &cat.equipment.tools[i - 1];
            let curr = &cat.equipment.tools[i];
            assert!(
                curr.power > prev.power,
                "Tool power must strictly rise: {:?} -> {:?}",
                prev.id,
                curr.id
            );
            assert!(
                curr.cost >= prev.cost,
                "Tool cost must be monotonic: {:?} -> {:?}",
                prev.id,
                curr.id
            );
            assert!(
                curr.layer_break.unwrap_or(1) >= prev.layer_break.unwrap_or(1),
                "Tool layerBreak must not drop: {:?} -> {:?}",
                prev.id,
                curr.id
            );
            if curr.cost > prev.cost {
                let prev_dps = (estimate_tool_area_px2(prev) * prev.power) / prev.cooldown;
                let curr_dps = (estimate_tool_area_px2(curr) * curr.power) / curr.cooldown;
                assert!(
                    curr_dps > prev_dps,
                    "Tool raw DPS regressed at {:?} ({prev_dps:.0}) -> {:?} ({curr_dps:.0})",
                    prev.id,
                    curr.id
                );
            }
        }
        assert_eq!(cat.equipment.tools[0].layer_break, Some(1));
        assert_eq!(
            cat.equipment
                .tools
                .last()
                .expect("last tool")
                .layer_break,
            Some(4)
        );

        // 3. Backpacks, sprinklers, boots, belts, masks, guards scale monotonically in cost and capacity/power
        for i in 1..cat.equipment.backpacks.len() {
            assert!(cat.equipment.backpacks[i].capacity > cat.equipment.backpacks[i - 1].capacity);
            assert!(cat.equipment.backpacks[i].cost > cat.equipment.backpacks[i - 1].cost);
        }
        for i in 1..cat.equipment.sprinklers.len() {
            assert!(cat.equipment.sprinklers[i].cost > cat.equipment.sprinklers[i - 1].cost);
            assert!(
                cat.equipment.sprinklers[i].power_per_sec
                    * (cat.equipment.sprinklers[i].max_placed as f64)
                    > cat.equipment.sprinklers[i - 1].power_per_sec
                        * (cat.equipment.sprinklers[i - 1].max_placed as f64)
            );
        }
        for i in 1..cat.equipment.boots.len() {
            assert!(cat.equipment.boots[i].cost >= cat.equipment.boots[i - 1].cost);
            assert!(
                cat.equipment.boots[i].bonuses.speed_bonus
                    >= cat.equipment.boots[i - 1].bonuses.speed_bonus
            );
        }
        for i in 1..cat.equipment.belts.len() {
            assert!(cat.equipment.belts[i].cost >= cat.equipment.belts[i - 1].cost);
            assert!(
                cat.equipment.belts[i].bonuses.capacity_bonus
                    >= cat.equipment.belts[i - 1].bonuses.capacity_bonus
            );
            assert!(
                cat.equipment.belts[i].bonuses.convert_bonus
                    >= cat.equipment.belts[i - 1].bonuses.convert_bonus
            );
        }
        for i in 1..cat.equipment.masks.len() {
            assert!(cat.equipment.masks[i].cost >= cat.equipment.masks[i - 1].cost);
        }
        for i in 1..cat.equipment.guards.len() {
            assert!(cat.equipment.guards[i].cost >= cat.equipment.guards[i - 1].cost);
        }

        // 4. Hive slots & egg prices scale monotonically
        let mut prev_slot_cost = 0.0;
        for slots in cat.constants.initial_hive_slots..60 {
            let cost = get_hive_slot_cost(cat, slots);
            assert!(
                cost > prev_slot_cost,
                "Hive slot cost must strictly rise at slots={slots}"
            );
            prev_slot_cost = cost;
        }
        let base_state = create_initial_save_state(cat, 1_000_000);
        let mut larger_swarm_state = base_state.clone();
        larger_swarm_state.bees = (0..12)
            .map(|idx| OwnedBee {
                uid: format!("b-{idx}"),
                species_id: BeeSpeciesId::Basic,
                level: 1,
                xp: Some(0.0),
                hive_slot: Some(idx),
                gifted: None,
            })
            .collect();
        for egg in &cat.bees.eggs {
            assert!(egg.base_cost > 0.0 && egg.cost_scale > 1.0);
            let p0 = get_egg_price(cat, &base_state, egg.id);
            let p12 = get_egg_price(cat, &larger_swarm_state, egg.id);
            assert!(p12 > p0);
        }

        // 5. Field pollenMult & honeyMult strictly advance across bee gates
        let mut gate_tiers = vec![0u32];
        gate_tiers.extend(cat.constants.field_gates.iter().copied());
        let mut prev_max_pollen_mult = 0.0_f64;
        let mut prev_max_honey_mult = 0.0_f64;
        for gate in gate_tiers {
            let fields_in_gate: Vec<&FieldDef> = cat
                .world
                .fields
                .iter()
                .filter(|f| f.required_bees == gate)
                .collect();
            assert!(
                !fields_in_gate.is_empty(),
                "Expected fields for gate {gate}"
            );
            let min_pollen = fields_in_gate
                .iter()
                .map(|f| f.pollen_mult)
                .fold(f64::INFINITY, f64::min);
            let max_pollen = fields_in_gate
                .iter()
                .map(|f| f.pollen_mult)
                .fold(f64::NEG_INFINITY, f64::max);
            let min_honey = fields_in_gate
                .iter()
                .map(|f| f.honey_mult)
                .fold(f64::INFINITY, f64::min);
            let max_honey = fields_in_gate
                .iter()
                .map(|f| f.honey_mult)
                .fold(f64::NEG_INFINITY, f64::max);
            if gate > 0 {
                assert!(
                    min_pollen > prev_max_pollen_mult,
                    "Gate {gate} min pollenMult ({min_pollen}) must exceed prev gate max ({prev_max_pollen_mult})"
                );
                assert!(
                    min_honey > prev_max_honey_mult,
                    "Gate {gate} min honeyMult ({min_honey}) must exceed prev gate max ({prev_max_honey_mult})"
                );
            }
            prev_max_pollen_mult = max_pollen;
            prev_max_honey_mult = max_honey;
        }

        // 6. Deterministic simulation reaches endgame targets within calibrated pacing & cycle bounds
        let sim = run_economy_simulation(cat, Some(20_260_401), Some(90.0 * 60.0))
            .expect("run economy simulation");
        assert!(
            sim.final_state.bees.len() >= 35,
            "Expected >= 35 bees, got {}",
            sim.final_state.bees.len()
        );
        assert!(sim
            .final_state
            .unlocked_backpacks
            .contains(&BackpackId::CoconutCanister));
        assert!(sim
            .final_state
            .unlocked_tools
            .contains(&ToolId::Gummyballer));
        assert!(
            sim.total_sim_sec >= 35.0 * 60.0 && sim.total_sim_sec <= 75.0 * 60.0,
            "Endgame time {}s out of 35..75m target",
            sim.total_sim_sec
        );
        assert!(
            sim.max_wait_sec <= 12.0 * 60.0,
            "Max purchase wait {}s exceeded 12m",
            sim.max_wait_sec
        );
        let avg_conv =
            sim.steps.iter().map(|st| st.convert_share).sum::<f64>() / (sim.steps.len() as f64);
        let avg_travel =
            sim.steps.iter().map(|st| st.travel_share).sum::<f64>() / (sim.steps.len() as f64);
        assert!(
            (0.15..=0.30).contains(&avg_conv),
            "Convert share {:.1}% outside 15..30%",
            avg_conv * 100.0
        );
        assert!(
            (0.10..=0.24).contains(&avg_travel),
            "Travel share {:.1}% outside 10..24%",
            avg_travel * 100.0
        );
    }
}

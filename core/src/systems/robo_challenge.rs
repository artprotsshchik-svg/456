//! Robo Challenge, драйвы, апгрейды рана и Digital Bee (`src/game/systems/roboChallenge.ts`).

use std::collections::BTreeMap;

use rand::RngExt;

use crate::catalog::GameCatalog;
use crate::math::js_round;
use crate::systems::bees::{get_effective_bee_slot, get_first_empty_hive_slot};
use crate::systems::items::{add_inventory_item, consume_inventory_item, get_item_count};
use crate::types::{
    BeeSpeciesId, DigitalBeeEnhancements, DriveItemId, FieldId, GameSaveState, ItemId, OwnedBee,
    RoboChallengeSaveState, RoboRunPhase, RoboRunState, RoboUpgradeId,
};

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct RoboRunBonuses {
    pub pollen_bonus: f64,
    pub white_pollen_bonus: f64,
    pub blue_pollen_bonus: f64,
    pub red_pollen_bonus: f64,
    pub capacity_bonus: f64,
    pub convert_bonus: f64,
    pub attack_bonus: f64,
    pub speed_bonus: f64,
    pub crit_chance_bonus: f64,
    pub cog_gain_bonus: f64,
    pub extra_time_sec: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct DigitalDriveBonuses {
    pub has_digital_bee: bool,
    pub pollen_bonus: f64,
    pub white_pollen_bonus: f64,
    pub blue_pollen_bonus: f64,
    pub red_pollen_bonus: f64,
    pub capacity_bonus: f64,
    pub convert_bonus: f64,
    pub attack_bonus: f64,
    pub crit_chance_bonus: f64,
    pub instant_convert_ratio: f64,
}

pub const EMPTY_ROBO_BONUSES: RoboRunBonuses = RoboRunBonuses {
    pollen_bonus: 0.0,
    white_pollen_bonus: 0.0,
    blue_pollen_bonus: 0.0,
    red_pollen_bonus: 0.0,
    capacity_bonus: 0.0,
    convert_bonus: 0.0,
    attack_bonus: 0.0,
    speed_bonus: 0.0,
    crit_chance_bonus: 0.0,
    cog_gain_bonus: 0.0,
    extra_time_sec: 0.0,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClaimFreeRoboPassFailReason {
    NotEnoughBees,
    Cooldown,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ClaimFreeRoboPassResult {
    pub ok: bool,
    pub reason: Option<ClaimFreeRoboPassFailReason>,
    pub remaining_sec: Option<f64>,
    pub state: GameSaveState,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RoboPassPayment {
    Honey,
    Tickets,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuyRoboPassFailReason {
    NoHoney,
    NoTickets,
    TicketsOnly,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BuyRoboPassResult {
    pub ok: bool,
    pub reason: Option<BuyRoboPassFailReason>,
    pub state: GameSaveState,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RoboRoundTargets {
    pub target_pollen: f64,
    pub target_mobs: u32,
    pub max_round_sec: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StartRoboRunFailReason {
    NotEnoughBees,
    AlreadyActive,
    NoPass,
}

#[derive(Debug, Clone, PartialEq)]
pub struct StartRoboRunResult {
    pub ok: bool,
    pub reason: Option<StartRoboRunFailReason>,
    pub state: GameSaveState,
}

#[derive(Debug, Clone, PartialEq)]
pub struct RecordRoboMobKillResult {
    pub state: GameSaveState,
    pub cogs_awarded: u64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CompleteRoboRoundResult {
    pub ok: bool,
    pub completed_challenge: bool,
    pub round_cleared: Option<u32>,
    pub cogs_awarded: Option<u64>,
    pub honey_awarded: Option<f64>,
    pub tickets_awarded: Option<f64>,
    pub drive_reward: Option<DriveItemId>,
    pub state: GameSaveState,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuyRoboUpgradeFailReason {
    NoActiveChoice,
    NotOffered,
    NoCogs,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BuyRoboUpgradeResult {
    pub ok: bool,
    pub reason: Option<BuyRoboUpgradeFailReason>,
    pub state: GameSaveState,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SkipRoboUpgradeResult {
    pub ok: bool,
    pub state: GameSaveState,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RerollRoboFailReason {
    NoActiveChoice,
    NoCogs,
}

#[derive(Debug, Clone, PartialEq)]
pub struct RerollRoboUpgradesResult {
    pub ok: bool,
    pub reason: Option<RerollRoboFailReason>,
    pub state: GameSaveState,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FinishRoboRunResult {
    pub ok: bool,
    pub round_reached: u32,
    pub cogs_in_run: u64,
    pub state: GameSaveState,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuyRoboDriveFailReason {
    UnknownOffer,
    RoundLocked,
    NoCogs,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BuyRoboDriveResult {
    pub ok: bool,
    pub reason: Option<BuyRoboDriveFailReason>,
    pub state: GameSaveState,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnlockDigitalBeeFailReason {
    AlreadyInHive,
    RoundLocked,
    NoCogs,
    NoGlitchedDrive,
    HiveFull,
}

#[derive(Debug, Clone, PartialEq)]
pub struct UnlockDigitalBeeResult {
    pub ok: bool,
    pub bought: bool,
    pub reason: Option<UnlockDigitalBeeFailReason>,
    pub bee: Option<OwnedBee>,
    pub state: GameSaveState,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnhanceDigitalBeeFailReason {
    NoDigitalBee,
    NoDrive,
    Maxed,
}

#[derive(Debug, Clone, PartialEq)]
pub struct EnhanceDigitalBeeResult {
    pub ok: bool,
    pub reason: Option<EnhanceDigitalBeeFailReason>,
    pub state: GameSaveState,
}

fn sample_or_override(override_val: Option<f64>, rng: &mut impl RngExt) -> f64 {
    match override_val {
        Some(v) => v,
        None => rng.random::<f64>(),
    }
}

fn clamp_unit_rng(rng: f64) -> f64 {
    if !rng.is_finite() {
        return 0.0;
    }
    rng.max(0.0).min(0.999999)
}

/// Начальное состояние Robo Challenge (1:1 `createInitialRoboChallengeState`).
pub fn create_initial_robo_challenge_state() -> RoboChallengeSaveState {
    RoboChallengeSaveState {
        best_round: 0,
        total_cogs_earned: 0,
        runs_completed: 0,
        last_free_pass_at_ms: Some(0),
        active_run: None,
        digital_enhancements: Some(DigitalBeeEnhancements::default()),
    }
}

/// Бонусы выбранных модулей активного рана Robo Challenge (1:1 `getRoboActiveRunBonuses`).
pub fn get_robo_active_run_bonuses(
    catalog: &GameCatalog,
    state: Option<&GameSaveState>,
) -> RoboRunBonuses {
    let Some(run) = state
        .and_then(|s| s.robo_challenge.as_ref())
        .and_then(|r| r.active_run.as_ref())
    else {
        return EMPTY_ROBO_BONUSES;
    };
    if !run.active || run.selected_upgrades.is_empty() {
        return EMPTY_ROBO_BONUSES;
    }

    let mut sum = EMPTY_ROBO_BONUSES;
    for id in &run.selected_upgrades {
        let Some(def) = catalog.robo_upgrade_by_id.get(id) else {
            continue;
        };
        let b = &def.bonuses;
        sum.pollen_bonus += b.pollen_bonus.unwrap_or(0.0);
        sum.white_pollen_bonus += b.white_pollen_bonus.unwrap_or(0.0);
        sum.blue_pollen_bonus += b.blue_pollen_bonus.unwrap_or(0.0);
        sum.red_pollen_bonus += b.red_pollen_bonus.unwrap_or(0.0);
        sum.capacity_bonus += b.capacity_bonus.unwrap_or(0.0);
        sum.convert_bonus += b.convert_bonus.unwrap_or(0.0);
        sum.attack_bonus += b.attack_bonus.unwrap_or(0.0);
        sum.speed_bonus += b.speed_bonus.unwrap_or(0.0);
        sum.crit_chance_bonus += b.crit_chance_bonus.unwrap_or(0.0);
        sum.cog_gain_bonus += b.cog_gain_bonus.unwrap_or(0.0);
        sum.extra_time_sec += b.extra_time_sec.unwrap_or(0.0);
    }
    sum
}

/// Постоянные бонусы улучшений Digital Bee с помощью Drive (1:1 `getDigitalDriveBonuses`).
pub fn get_digital_drive_bonuses(
    catalog: &GameCatalog,
    state: Option<&GameSaveState>,
) -> DigitalDriveBonuses {
    let has_digital_bee = state.is_some_and(|s| {
        s.bees
            .iter()
            .any(|b| b.species_id == BeeSpeciesId::Digital)
    });
    let enh = state
        .and_then(|s| s.robo_challenge.as_ref())
        .and_then(|r| r.digital_enhancements);
    let Some(enh) = enh else {
        return DigitalDriveBonuses {
            has_digital_bee,
            ..DigitalDriveBonuses::default()
        };
    };
    if !has_digital_bee {
        return DigitalDriveBonuses {
            has_digital_bee: false,
            ..DigitalDriveBonuses::default()
        };
    }

    let cap = catalog.robo.digital_bee_max_drives_per_color;
    let red = enh.red_drives.min(cap) as f64;
    let blue = enh.blue_drives.min(cap) as f64;
    let white = enh.white_drives.min(cap) as f64;
    let glitched = enh.glitched_drives.min(cap) as f64;

    DigitalDriveBonuses {
        has_digital_bee: true,
        pollen_bonus: glitched * 0.015,
        white_pollen_bonus: white * 0.015,
        blue_pollen_bonus: blue * 0.015,
        red_pollen_bonus: red * 0.015,
        capacity_bonus: blue * 0.015,
        convert_bonus: white * 0.02,
        attack_bonus: red * 0.02,
        crit_chance_bonus: glitched * 0.004,
        instant_convert_ratio: glitched * 0.003,
    }
}

/// Оставшийся кулдаун бесплатного Robo Pass в секундах (1:1 `getRoboPassFreeCooldownRemainingSec`).
pub fn get_robo_pass_free_cooldown_remaining_sec(
    catalog: &GameCatalog,
    state: &GameSaveState,
    now_ms: u64,
) -> f64 {
    let last = state
        .robo_challenge
        .as_ref()
        .and_then(|r| r.last_free_pass_at_ms)
        .unwrap_or(0);
    if last == 0 {
        return 0.0;
    }
    let elapsed_sec = if now_ms > last {
        ((now_ms - last) as f64) / 1000.0
    } else {
        0.0
    };
    0.0_f64.max((catalog.robo.robo_pass_cooldown_sec - elapsed_sec).ceil())
}

/// Получение бесплатного Robo Pass по кулдауну (1:1 `claimFreeRoboPass`).
pub fn claim_free_robo_pass(
    catalog: &GameCatalog,
    state: &GameSaveState,
    now_ms: u64,
) -> ClaimFreeRoboPassResult {
    if (state.bees.len() as u32) < catalog.robo.robo_required_bees {
        return ClaimFreeRoboPassResult {
            ok: false,
            reason: Some(ClaimFreeRoboPassFailReason::NotEnoughBees),
            remaining_sec: None,
            state: state.clone(),
        };
    }
    let rem = get_robo_pass_free_cooldown_remaining_sec(catalog, state, now_ms);
    if rem > 0.0 {
        return ClaimFreeRoboPassResult {
            ok: false,
            reason: Some(ClaimFreeRoboPassFailReason::Cooldown),
            remaining_sec: Some(rem),
            state: state.clone(),
        };
    }
    let mut with_pass = add_inventory_item(catalog, state, ItemId::RoboPass, 1);
    let mut prev_robo = with_pass
        .robo_challenge
        .take()
        .unwrap_or_else(create_initial_robo_challenge_state);
    prev_robo.last_free_pass_at_ms = Some(now_ms);
    with_pass.robo_challenge = Some(prev_robo);
    ClaimFreeRoboPassResult {
        ok: true,
        reason: None,
        remaining_sec: None,
        state: with_pass,
    }
}

/// Покупка Robo Pass за мёд или билеты (1:1 `buyRoboPass`).
pub fn buy_robo_pass(
    catalog: &GameCatalog,
    state: &GameSaveState,
    payment: RoboPassPayment,
) -> BuyRoboPassResult {
    match payment {
        RoboPassPayment::Tickets => {
            if state.tickets < catalog.robo.robo_pass_ticket_cost {
                return BuyRoboPassResult {
                    ok: false,
                    reason: Some(BuyRoboPassFailReason::NoTickets),
                    state: state.clone(),
                };
            }
            let mut with_pass = add_inventory_item(catalog, state, ItemId::RoboPass, 1);
            with_pass.tickets -= catalog.robo.robo_pass_ticket_cost;
            BuyRoboPassResult {
                ok: true,
                reason: None,
                state: with_pass,
            }
        }
        RoboPassPayment::Honey => BuyRoboPassResult {
            ok: false,
            reason: Some(BuyRoboPassFailReason::TicketsOnly),
            state: state.clone(),
        },
    }
}

/// Расчёт целей пыльцы, мобов и времени раунда Robo Challenge (1:1 `computeRoboRoundTargets`).
pub fn compute_robo_round_targets(
    catalog: &GameCatalog,
    round: u32,
    state: &GameSaveState,
    extra_time_sec: f64,
) -> RoboRoundTargets {
    let clean_round = 1_u32.max(catalog.robo.robo_max_rounds.min(round));
    let extra_bees = (state.bees.len() as i64 - catalog.robo.robo_required_bees as i64).max(0) as f64;
    let bee_scale = 1.0 + extra_bees * 0.04;
    let r_f = clean_round as f64;
    let target_pollen = js_round((420.0 + r_f * 300.0 + r_f.powf(1.85) * 90.0) * bee_scale);
    let target_mobs = 8_u32.min(2 + (clean_round + 1) / 2);
    let max_round_sec = 65.0 + 35.0_f64.min(r_f * 2.0) + 0.0_f64.max(js_round(extra_time_sec));
    RoboRoundTargets {
        target_pollen,
        target_mobs,
        max_round_sec,
    }
}

/// Выбор целевого поля для раунда Robo Challenge с исключением предыдущего (1:1 `pickRoboTargetField`).
pub fn pick_robo_target_field(
    catalog: &GameCatalog,
    state: &GameSaveState,
    rng_override: Option<f64>,
    avoid_field_id: Option<FieldId>,
    rng: &mut impl RngExt,
) -> FieldId {
    let unlocked: Vec<FieldId> = catalog
        .robo
        .robo_arena_fields
        .iter()
        .copied()
        .filter(|fid| {
            catalog
                .field_by_id
                .get(fid)
                .is_some_and(|def| (state.bees.len() as u32) >= def.required_bees)
        })
        .collect();

    let fallback_field = catalog
        .world
        .fields
        .first()
        .map(|f| f.id)
        .unwrap_or(FieldId::Dandelion);
    let pool = if unlocked.is_empty() {
        vec![fallback_field]
    } else {
        unlocked
    };

    let non_repeat: Vec<FieldId> = pool
        .iter()
        .copied()
        .filter(|&fid| Some(fid) != avoid_field_id)
        .collect();
    let final_pool = if non_repeat.is_empty() {
        pool
    } else {
        non_repeat
    };

    let clamped = clamp_unit_rng(sample_or_override(rng_override, rng));
    let idx = (clamped * (final_pool.len() as f64)).floor() as usize;
    final_pool.get(idx).copied().unwrap_or(FieldId::Dandelion)
}

/// Выбор 3 доступных модулей улучшения для предложения между раундами (1:1 `pickThreeRoboUpgrades`).
pub fn pick_three_robo_upgrades(
    catalog: &GameCatalog,
    selected_upgrades: &[RoboUpgradeId],
    rng1: Option<f64>,
    rng2: Option<f64>,
    rng3: Option<f64>,
    rng: &mut impl RngExt,
) -> Vec<RoboUpgradeId> {
    let mut counts: BTreeMap<RoboUpgradeId, u32> = BTreeMap::new();
    for &id in selected_upgrades {
        *counts.entry(id).or_insert(0) += 1;
    }

    let mut pool: Vec<RoboUpgradeId> = catalog
        .robo
        .robo_upgrades
        .iter()
        .filter(|u| counts.get(&u.id).copied().unwrap_or(0) < u.max_stacks)
        .map(|u| u.id)
        .collect();

    let mut picked = Vec::with_capacity(3);
    let rngs = [rng1, rng2, rng3];
    for r_opt in rngs {
        if pool.is_empty() {
            break;
        }
        let clamped = clamp_unit_rng(sample_or_override(r_opt, rng));
        let idx = (clamped * (pool.len() as f64)).floor() as usize;
        if idx < pool.len() {
            picked.push(pool.remove(idx));
        }
    }
    picked
}

/// Запуск нового забега Robo Challenge за 1 Robo Pass (1:1 `startRoboChallengeRun`).
pub fn start_robo_challenge_run(
    catalog: &GameCatalog,
    state: &GameSaveState,
    rng_field: Option<f64>,
    rng: &mut impl RngExt,
) -> StartRoboRunResult {
    if (state.bees.len() as u32) < catalog.robo.robo_required_bees {
        return StartRoboRunResult {
            ok: false,
            reason: Some(StartRoboRunFailReason::NotEnoughBees),
            state: state.clone(),
        };
    }
    if state
        .robo_challenge
        .as_ref()
        .and_then(|r| r.active_run.as_ref())
        .is_some_and(|run| run.active)
    {
        return StartRoboRunResult {
            ok: false,
            reason: Some(StartRoboRunFailReason::AlreadyActive),
            state: state.clone(),
        };
    }
    if get_item_count(catalog, state, ItemId::RoboPass) < 1 {
        return StartRoboRunResult {
            ok: false,
            reason: Some(StartRoboRunFailReason::NoPass),
            state: state.clone(),
        };
    }

    let consumed = consume_inventory_item(catalog, state, ItemId::RoboPass, 1);
    if !consumed.ok {
        return StartRoboRunResult {
            ok: false,
            reason: Some(StartRoboRunFailReason::NoPass),
            state: state.clone(),
        };
    }

    let field_id = pick_robo_target_field(catalog, &consumed.state, rng_field, None, rng);
    let targets = compute_robo_round_targets(catalog, 1, &consumed.state, 0.0);

    let run = RoboRunState {
        active: true,
        phase: RoboRunPhase::Round,
        round: 1,
        remaining_sec: targets.max_round_sec,
        max_round_sec: targets.max_round_sec,
        target_field_id: field_id,
        target_pollen: targets.target_pollen,
        pollen_collected: 0.0,
        target_mobs: targets.target_mobs,
        mobs_defeated: 0,
        cogs_in_run: 0,
        selected_upgrades: Vec::new(),
        offered_upgrades: Vec::new(),
        rerolls_used: 0,
        total_pollen_in_run: 0.0,
        total_mobs_in_run: 0,
    };

    let mut next = consumed.state;
    let mut prev_robo = next
        .robo_challenge
        .take()
        .unwrap_or_else(create_initial_robo_challenge_state);
    prev_robo.active_run = Some(run);
    next.robo_challenge = Some(prev_robo);

    StartRoboRunResult {
        ok: true,
        reason: None,
        state: next,
    }
}

/// Учёт собранной пыльцы в активном раунде на целевом поле (1:1 `recordRoboRunPollen`).
pub fn record_robo_run_pollen(
    state: &GameSaveState,
    field_id: Option<FieldId>,
    pollen_added: f64,
) -> GameSaveState {
    let Some(run) = state
        .robo_challenge
        .as_ref()
        .and_then(|r| r.active_run.as_ref())
    else {
        return state.clone();
    };
    if !run.active
        || run.phase != RoboRunPhase::Round
        || field_id != Some(run.target_field_id)
        || pollen_added <= 0.0
    {
        return state.clone();
    }

    let mut next = state.clone();
    if let Some(ref mut robo) = next.robo_challenge {
        if let Some(ref mut active_run) = robo.active_run {
            active_run.pollen_collected =
                (active_run.target_pollen * 2.0).min(active_run.pollen_collected + pollen_added);
            active_run.total_pollen_in_run += pollen_added;
        }
    }
    next
}

/// Учёт убийства Robo-моба в активном раунде (1:1 `recordRoboRunMobKill`).
pub fn record_robo_run_mob_kill(
    catalog: &GameCatalog,
    state: &GameSaveState,
    base_cog_reward: f64,
) -> RecordRoboMobKillResult {
    let Some(run) = state
        .robo_challenge
        .as_ref()
        .and_then(|r| r.active_run.as_ref())
    else {
        return RecordRoboMobKillResult {
            state: state.clone(),
            cogs_awarded: 0,
        };
    };
    if !run.active || run.phase != RoboRunPhase::Round {
        return RecordRoboMobKillResult {
            state: state.clone(),
            cogs_awarded: 0,
        };
    }

    let bonuses = get_robo_active_run_bonuses(catalog, Some(state));
    let cogs_awarded = js_round(base_cog_reward * (1.0 + bonuses.cog_gain_bonus)).max(1.0) as u64;

    let mut next = state.clone();
    next.cogs = Some(next.cogs.unwrap_or(0) + cogs_awarded);
    if let Some(ref mut robo) = next.robo_challenge {
        robo.total_cogs_earned += cogs_awarded;
        if let Some(ref mut active_run) = robo.active_run {
            active_run.mobs_defeated += 1;
            active_run.total_mobs_in_run += 1;
            active_run.cogs_in_run += cogs_awarded;
        }
    }

    RecordRoboMobKillResult {
        state: next,
        cogs_awarded,
    }
}

/// Проверяет выполнение целей текущего раунда Robo Challenge (1:1 `isRoboRoundObjectiveMet`).
pub fn is_robo_round_objective_met(run: Option<&RoboRunState>) -> bool {
    run.is_some_and(|r| {
        r.active
            && r.phase == RoboRunPhase::Round
            && r.pollen_collected >= r.target_pollen
            && r.mobs_defeated >= r.target_mobs
    })
}

/// Завершение текущего раунда с выдачей наград, драйвов и переходом к выбору модуля (1:1 `completeCurrentRoboRound`).
pub fn complete_current_robo_round(
    catalog: &GameCatalog,
    state: &GameSaveState,
    rng1: Option<f64>,
    rng2: Option<f64>,
    rng3: Option<f64>,
    rng: &mut impl RngExt,
) -> CompleteRoboRoundResult {
    let Some(run) = state
        .robo_challenge
        .as_ref()
        .and_then(|r| r.active_run.as_ref())
    else {
        return CompleteRoboRoundResult {
            ok: false,
            completed_challenge: false,
            round_cleared: None,
            cogs_awarded: None,
            honey_awarded: None,
            tickets_awarded: None,
            drive_reward: None,
            state: state.clone(),
        };
    };
    if !run.active || run.phase != RoboRunPhase::Round || !is_robo_round_objective_met(Some(run)) {
        return CompleteRoboRoundResult {
            ok: false,
            completed_challenge: false,
            round_cleared: None,
            cogs_awarded: None,
            honey_awarded: None,
            tickets_awarded: None,
            drive_reward: None,
            state: state.clone(),
        };
    }

    let bonuses = get_robo_active_run_bonuses(catalog, Some(state));
    let round = run.round;
    let r_f = round as f64;
    let cogs_awarded = js_round((5.0 + r_f * 3.0) * (1.0 + bonuses.cog_gain_bonus)).max(4.0) as u64;
    let honey_awarded = js_round(800.0 * r_f * (1.0 + r_f * 0.2));
    let tickets_awarded = if round % 3 == 0 {
        3.0 + (round / 3) as f64
    } else {
        1.0
    };

    let drive_reward = if round == 3 {
        Some(DriveItemId::WhiteDrive)
    } else if round == 5 {
        Some(DriveItemId::GlitchedDrive)
    } else if round == 8 {
        Some(DriveItemId::RedDrive)
    } else if round == 10 {
        Some(DriveItemId::BlueDrive)
    } else if round >= 12 && round % 3 == 0 {
        Some(DriveItemId::GlitchedDrive)
    } else {
        None
    };

    let mut next_state = state.clone();
    if let Some(drive) = drive_reward {
        next_state = add_inventory_item(catalog, &next_state, ItemId::from(drive), 1);
    }

    next_state.honey += honey_awarded;
    next_state.tickets += tickets_awarded;
    next_state.cogs = Some(next_state.cogs.unwrap_or(0) + cogs_awarded);
    next_state.stats.total_honey += honey_awarded;
    next_state.stats.run_honey += honey_awarded;

    let mut prev_robo = next_state
        .robo_challenge
        .take()
        .unwrap_or_else(create_initial_robo_challenge_state);
    prev_robo.best_round = prev_robo.best_round.max(round);
    prev_robo.total_cogs_earned += cogs_awarded;

    if round >= catalog.robo.robo_max_rounds {
        prev_robo.runs_completed += 1;
        prev_robo.active_run = None;
        next_state.robo_challenge = Some(prev_robo);
        return CompleteRoboRoundResult {
            ok: true,
            completed_challenge: true,
            round_cleared: Some(round),
            cogs_awarded: Some(cogs_awarded),
            honey_awarded: Some(honey_awarded),
            tickets_awarded: Some(tickets_awarded),
            drive_reward,
            state: next_state,
        };
    }

    let offered = pick_three_robo_upgrades(
        catalog,
        &run.selected_upgrades,
        rng1,
        rng2,
        rng3,
        rng,
    );
    let mut updated_run = run.clone();
    updated_run.phase = RoboRunPhase::UpgradeChoice;
    updated_run.cogs_in_run += cogs_awarded;
    updated_run.offered_upgrades = offered;
    prev_robo.active_run = Some(updated_run);
    next_state.robo_challenge = Some(prev_robo);

    CompleteRoboRoundResult {
        ok: true,
        completed_challenge: false,
        round_cleared: Some(round),
        cogs_awarded: Some(cogs_awarded),
        honey_awarded: Some(honey_awarded),
        tickets_awarded: Some(tickets_awarded),
        drive_reward,
        state: next_state,
    }
}

/// Переход к следующему раунду Robo Challenge (1:1 `advanceToNextRoboRound`).
pub fn advance_to_next_robo_round(
    catalog: &GameCatalog,
    state: &GameSaveState,
    rng_field: Option<f64>,
    rng: &mut impl RngExt,
) -> GameSaveState {
    let Some(run) = state
        .robo_challenge
        .as_ref()
        .and_then(|r| r.active_run.as_ref())
    else {
        return state.clone();
    };
    if !run.active {
        return state.clone();
    }

    let next_round = catalog.robo.robo_max_rounds.min(run.round + 1);
    let bonuses = get_robo_active_run_bonuses(catalog, Some(state));
    let target_field_id =
        pick_robo_target_field(catalog, state, rng_field, Some(run.target_field_id), rng);
    let targets = compute_robo_round_targets(catalog, next_round, state, bonuses.extra_time_sec);

    let mut next = state.clone();
    if let Some(ref mut robo) = next.robo_challenge {
        if let Some(ref mut active_run) = robo.active_run {
            active_run.phase = RoboRunPhase::Round;
            active_run.round = next_round;
            active_run.remaining_sec = targets.max_round_sec;
            active_run.max_round_sec = targets.max_round_sec;
            active_run.target_field_id = target_field_id;
            active_run.target_pollen = targets.target_pollen;
            active_run.pollen_collected = 0.0;
            active_run.target_mobs = targets.target_mobs;
            active_run.mobs_defeated = 0;
            active_run.offered_upgrades.clear();
        }
    }
    next
}

/// Покупка предложенного модуля улучшения в перерыве между раундами (1:1 `buyRoboRunUpgrade`).
/// После покупки остаётся в фазе `UpgradeChoice` с пустым `offered_upgrades`, чтобы игрок явно запустил следующий раунд.
pub fn buy_robo_run_upgrade(
    catalog: &GameCatalog,
    state: &GameSaveState,
    upgrade_id: RoboUpgradeId,
    _rng_field: Option<f64>,
    _rng: &mut impl RngExt,
) -> BuyRoboUpgradeResult {
    let Some(run) = state
        .robo_challenge
        .as_ref()
        .and_then(|r| r.active_run.as_ref())
    else {
        return BuyRoboUpgradeResult {
            ok: false,
            reason: Some(BuyRoboUpgradeFailReason::NoActiveChoice),
            state: state.clone(),
        };
    };
    if !run.active || run.phase != RoboRunPhase::UpgradeChoice {
        return BuyRoboUpgradeResult {
            ok: false,
            reason: Some(BuyRoboUpgradeFailReason::NoActiveChoice),
            state: state.clone(),
        };
    }
    if !run.offered_upgrades.contains(&upgrade_id) {
        return BuyRoboUpgradeResult {
            ok: false,
            reason: Some(BuyRoboUpgradeFailReason::NotOffered),
            state: state.clone(),
        };
    }
    let Some(def) = catalog.robo_upgrade_by_id.get(&upgrade_id) else {
        return BuyRoboUpgradeResult {
            ok: false,
            reason: Some(BuyRoboUpgradeFailReason::NotOffered),
            state: state.clone(),
        };
    };
    let current_cogs = state.cogs.unwrap_or(0);
    if current_cogs < def.cog_cost {
        return BuyRoboUpgradeResult {
            ok: false,
            reason: Some(BuyRoboUpgradeFailReason::NoCogs),
            state: state.clone(),
        };
    }

    let mut updated = state.clone();
    updated.cogs = Some(current_cogs - def.cog_cost);
    if let Some(ref mut robo) = updated.robo_challenge {
        if let Some(ref mut active_run) = robo.active_run {
            active_run.selected_upgrades.push(upgrade_id);
            active_run.offered_upgrades.clear();
        }
    }

    BuyRoboUpgradeResult {
        ok: true,
        reason: None,
        state: updated,
    }
}

/// Явный запуск следующего раунда из перерыва между раундами (`UpgradeChoice`).
pub fn start_next_robo_round(
    catalog: &GameCatalog,
    state: &GameSaveState,
    rng_field: Option<f64>,
    rng: &mut impl RngExt,
) -> SkipRoboUpgradeResult {
    let Some(run) = state
        .robo_challenge
        .as_ref()
        .and_then(|r| r.active_run.as_ref())
    else {
        return SkipRoboUpgradeResult {
            ok: false,
            state: state.clone(),
        };
    };
    if !run.active || run.phase != RoboRunPhase::UpgradeChoice {
        return SkipRoboUpgradeResult {
            ok: false,
            state: state.clone(),
        };
    }
    SkipRoboUpgradeResult {
        ok: true,
        state: advance_to_next_robo_round(catalog, state, rng_field, rng),
    }
}

/// Пропуск выбора модуля и переход к следующему раунду (1:1 `skipRoboRunUpgradeAndContinue`).
pub fn skip_robo_run_upgrade_and_continue(
    catalog: &GameCatalog,
    state: &GameSaveState,
    rng_field: Option<f64>,
    rng: &mut impl RngExt,
) -> SkipRoboUpgradeResult {
    start_next_robo_round(catalog, state, rng_field, rng)
}

/// Текущая стоимость реролла модулей в шестерёнках (1:1 `getRoboRerollCost`).
pub fn get_robo_reroll_cost(catalog: &GameCatalog, run: Option<&RoboRunState>) -> u64 {
    catalog.robo.robo_reroll_base_cogs + (run.map(|r| r.rerolls_used).unwrap_or(0) as u64) * 2
}

/// Реролл 3 предложенных модулей Robo Challenge (1:1 `rerollRoboRunUpgrades`).
pub fn reroll_robo_run_upgrades(
    catalog: &GameCatalog,
    state: &GameSaveState,
    rng1: Option<f64>,
    rng2: Option<f64>,
    rng3: Option<f64>,
    rng: &mut impl RngExt,
) -> RerollRoboUpgradesResult {
    let Some(run) = state
        .robo_challenge
        .as_ref()
        .and_then(|r| r.active_run.as_ref())
    else {
        return RerollRoboUpgradesResult {
            ok: false,
            reason: Some(RerollRoboFailReason::NoActiveChoice),
            state: state.clone(),
        };
    };
    if !run.active || run.phase != RoboRunPhase::UpgradeChoice || run.offered_upgrades.is_empty() {
        return RerollRoboUpgradesResult {
            ok: false,
            reason: Some(RerollRoboFailReason::NoActiveChoice),
            state: state.clone(),
        };
    }
    let cost = get_robo_reroll_cost(catalog, Some(run));
    let current_cogs = state.cogs.unwrap_or(0);
    if current_cogs < cost {
        return RerollRoboUpgradesResult {
            ok: false,
            reason: Some(RerollRoboFailReason::NoCogs),
            state: state.clone(),
        };
    }

    let next_offered =
        pick_three_robo_upgrades(catalog, &run.selected_upgrades, rng1, rng2, rng3, rng);
    let mut next = state.clone();
    next.cogs = Some(current_cogs - cost);
    if let Some(ref mut robo) = next.robo_challenge {
        if let Some(ref mut active_run) = robo.active_run {
            active_run.rerolls_used += 1;
            active_run.offered_upgrades = next_offered;
        }
    }

    RerollRoboUpgradesResult {
        ok: true,
        reason: None,
        state: next,
    }
}

/// Завершает активный ран Robo Challenge и фиксирует рекорд раунда (1:1 `finishRoboChallengeRun`).
pub fn finish_robo_challenge_run(state: &GameSaveState) -> FinishRoboRunResult {
    let Some(run) = state
        .robo_challenge
        .as_ref()
        .and_then(|r| r.active_run.as_ref())
    else {
        return FinishRoboRunResult {
            ok: false,
            round_reached: 0,
            cogs_in_run: 0,
            state: state.clone(),
        };
    };
    if !run.active {
        return FinishRoboRunResult {
            ok: false,
            round_reached: 0,
            cogs_in_run: 0,
            state: state.clone(),
        };
    }

    let round_reached = if run.phase == RoboRunPhase::UpgradeChoice {
        run.round
    } else {
        run.round.saturating_sub(1)
    };
    let cogs_in_run = run.cogs_in_run;

    let mut next = state.clone();
    if let Some(ref mut robo) = next.robo_challenge {
        robo.best_round = robo.best_round.max(round_reached);
        robo.runs_completed += 1;
        robo.active_run = None;
    }

    FinishRoboRunResult {
        ok: true,
        round_reached,
        cogs_in_run,
        state: next,
    }
}

/// Покупка Drive в магазине Robo Challenge за шестерёнки (1:1 `buyRoboDriveOffer`).
pub fn buy_robo_drive_offer(
    catalog: &GameCatalog,
    state: &GameSaveState,
    item_id: DriveItemId,
) -> BuyRoboDriveResult {
    let Some(offer) = catalog
        .robo
        .robo_drive_offers
        .iter()
        .find(|o| o.item_id == item_id)
    else {
        return BuyRoboDriveResult {
            ok: false,
            reason: Some(BuyRoboDriveFailReason::UnknownOffer),
            state: state.clone(),
        };
    };
    let best_round = state
        .robo_challenge
        .as_ref()
        .map(|r| r.best_round)
        .unwrap_or(0);
    if best_round < offer.min_best_round {
        return BuyRoboDriveResult {
            ok: false,
            reason: Some(BuyRoboDriveFailReason::RoundLocked),
            state: state.clone(),
        };
    }
    let current_cogs = state.cogs.unwrap_or(0);
    if current_cogs < offer.cog_cost {
        return BuyRoboDriveResult {
            ok: false,
            reason: Some(BuyRoboDriveFailReason::NoCogs),
            state: state.clone(),
        };
    }

    let mut with_drive = add_inventory_item(catalog, state, ItemId::from(item_id), 1);
    with_drive.cogs = Some(current_cogs - offer.cog_cost);
    with_drive.stats.upgrades_bought += 1;
    BuyRoboDriveResult {
        ok: true,
        reason: None,
        state: with_drive,
    }
}

/// Разблокировка или размещение купленной Digital Bee в улей (1:1 `unlockOrPlaceDigitalBee`).
pub fn unlock_or_place_digital_bee(
    catalog: &GameCatalog,
    state: &GameSaveState,
    replace_uid: Option<&str>,
    now_ms: u64,
) -> UnlockDigitalBeeResult {
    if state
        .bees
        .iter()
        .any(|b| b.species_id == BeeSpeciesId::Digital)
    {
        return UnlockDigitalBeeResult {
            ok: false,
            bought: false,
            reason: Some(UnlockDigitalBeeFailReason::AlreadyInHive),
            bee: None,
            state: state.clone(),
        };
    }

    let valid_replace =
        replace_uid.is_some_and(|uid| !uid.is_empty() && state.bees.iter().any(|b| b.uid == uid));
    if !valid_replace && (state.bees.len() as u32) >= state.hive_slots {
        return UnlockDigitalBeeResult {
            ok: false,
            bought: false,
            reason: Some(UnlockDigitalBeeFailReason::HiveFull),
            bee: None,
            state: state.clone(),
        };
    }

    let already_purchased = state
        .purchased_event_bees
        .as_deref()
        .unwrap_or(&[])
        .contains(&BeeSpeciesId::Digital);
    let mut next_state = state.clone();
    let mut bought_now = false;

    if !already_purchased {
        let req = catalog.robo.digital_bee_unlock_requirement;
        let best_round = state
            .robo_challenge
            .as_ref()
            .map(|r| r.best_round)
            .unwrap_or(0);
        if best_round < req.min_best_round {
            return UnlockDigitalBeeResult {
                ok: false,
                bought: false,
                reason: Some(UnlockDigitalBeeFailReason::RoundLocked),
                bee: None,
                state: state.clone(),
            };
        }
        let current_cogs = state.cogs.unwrap_or(0);
        if current_cogs < req.cog_cost {
            return UnlockDigitalBeeResult {
                ok: false,
                bought: false,
                reason: Some(UnlockDigitalBeeFailReason::NoCogs),
                bee: None,
                state: state.clone(),
            };
        }
        if get_item_count(catalog, state, ItemId::GlitchedDrive) < req.glitched_drive_cost {
            return UnlockDigitalBeeResult {
                ok: false,
                bought: false,
                reason: Some(UnlockDigitalBeeFailReason::NoGlitchedDrive),
                bee: None,
                state: state.clone(),
            };
        }
        let consumed = consume_inventory_item(
            catalog,
            state,
            ItemId::GlitchedDrive,
            req.glitched_drive_cost as i64,
        );
        if !consumed.ok {
            return UnlockDigitalBeeResult {
                ok: false,
                bought: false,
                reason: Some(UnlockDigitalBeeFailReason::NoGlitchedDrive),
                bee: None,
                state: state.clone(),
            };
        }
        next_state = consumed.state;
        next_state.cogs = Some(current_cogs - req.cog_cost);
        bought_now = true;
    }

    let replaced_idx = if valid_replace {
        replace_uid.and_then(|uid| next_state.bees.iter().position(|b| b.uid == uid))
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
            "bee-ev-{}-{}-digital",
            now_ms,
            next_state.bees.len() + 1
        ),
        species_id: BeeSpeciesId::Digital,
        level: 1,
        xp: Some(0.0),
        hive_slot: Some(target_slot),
        gifted: None,
    };

    if let Some(idx) = replaced_idx {
        next_state.bees[idx] = new_bee.clone();
    } else {
        next_state.bees.push(new_bee.clone());
    }

    let mut next_purchased = next_state.purchased_event_bees.clone().unwrap_or_default();
    if !next_purchased.contains(&BeeSpeciesId::Digital) {
        next_purchased.push(BeeSpeciesId::Digital);
    }
    next_state.purchased_event_bees = Some(next_purchased);
    if bought_now {
        next_state.stats.upgrades_bought += 1;
    }

    UnlockDigitalBeeResult {
        ok: true,
        bought: bought_now,
        reason: None,
        bee: Some(new_bee),
        state: next_state,
    }
}

/// Усиление Digital Bee цветным/глитчевым Drive (1:1 `enhanceDigitalBeeWithDrive`).
pub fn enhance_digital_bee_with_drive(
    catalog: &GameCatalog,
    state: &GameSaveState,
    drive_id: DriveItemId,
) -> EnhanceDigitalBeeResult {
    if !state
        .bees
        .iter()
        .any(|b| b.species_id == BeeSpeciesId::Digital)
    {
        return EnhanceDigitalBeeResult {
            ok: false,
            reason: Some(EnhanceDigitalBeeFailReason::NoDigitalBee),
            state: state.clone(),
        };
    }

    let prev_enh = state
        .robo_challenge
        .as_ref()
        .and_then(|r| r.digital_enhancements)
        .unwrap_or_default();
    let current_val = match drive_id {
        DriveItemId::RedDrive => prev_enh.red_drives,
        DriveItemId::BlueDrive => prev_enh.blue_drives,
        DriveItemId::WhiteDrive => prev_enh.white_drives,
        DriveItemId::GlitchedDrive => prev_enh.glitched_drives,
    };
    if current_val >= catalog.robo.digital_bee_max_drives_per_color {
        return EnhanceDigitalBeeResult {
            ok: false,
            reason: Some(EnhanceDigitalBeeFailReason::Maxed),
            state: state.clone(),
        };
    }

    let item_id = ItemId::from(drive_id);
    if get_item_count(catalog, state, item_id) < 1 {
        return EnhanceDigitalBeeResult {
            ok: false,
            reason: Some(EnhanceDigitalBeeFailReason::NoDrive),
            state: state.clone(),
        };
    }
    let consumed = consume_inventory_item(catalog, state, item_id, 1);
    if !consumed.ok {
        return EnhanceDigitalBeeResult {
            ok: false,
            reason: Some(EnhanceDigitalBeeFailReason::NoDrive),
            state: state.clone(),
        };
    }

    let mut next = consumed.state;
    let mut next_enh = prev_enh;
    match drive_id {
        DriveItemId::RedDrive => next_enh.red_drives = current_val + 1,
        DriveItemId::BlueDrive => next_enh.blue_drives = current_val + 1,
        DriveItemId::WhiteDrive => next_enh.white_drives = current_val + 1,
        DriveItemId::GlitchedDrive => next_enh.glitched_drives = current_val + 1,
    }
    let mut next_robo = next
        .robo_challenge
        .take()
        .unwrap_or_else(create_initial_robo_challenge_state);
    next_robo.digital_enhancements = Some(next_enh);
    next.robo_challenge = Some(next_robo);
    next.stats.upgrades_bought += 1;

    EnhanceDigitalBeeResult {
        ok: true,
        reason: None,
        state: next,
    }
}

/// Локализованное название Digital Bee (1:1 `getDigitalBeeLabel`).
pub fn get_digital_bee_label(catalog: &GameCatalog) -> &str {
    catalog
        .bee_species
        .get(&BeeSpeciesId::Digital)
        .map(|s| s.name.as_str())
        .unwrap_or("Digital Bee")
}

#[cfg(test)]
mod tests {
    use rand::SeedableRng;
    use rand_chacha::ChaCha8Rng;

    use super::*;
    use crate::catalog::global_catalog;
    use crate::systems::amulets::{
        forge_or_reroll_cog_amulet, get_amulet_bonuses, get_cog_amulet_eligible_tier,
    };
    use crate::systems::items::{create_initial_consumable_items, create_initial_inventory};
    use crate::types::{
        AmuletKind, BackpackId, GameStats, PollenByColor, ToolId,
    };

    fn make_test_state(now_ms: u64) -> GameSaveState {
        let mut inventory = create_initial_inventory();
        inventory.insert("robo_pass".to_string(), 1);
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
            inventory,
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
            robo_challenge: Some(create_initial_robo_challenge_state()),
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
    fn phase_6_robo_challenge_loop_upgrades_cog_amulet_and_digital_bee_progression() {
        // Из `src/game/logic.test.ts` L2017-2165
        let catalog = global_catalog().expect("catalog");
        let mut rng = ChaCha8Rng::seed_from_u64(1337);

        // Starter player (<15 bees) cannot claim pass or start Robo Challenge
        let starter = make_test_state(1_000);
        assert_eq!(
            claim_free_robo_pass(catalog, &starter, 1_000).reason,
            Some(ClaimFreeRoboPassFailReason::NotEnoughBees)
        );
        assert_eq!(
            start_robo_challenge_run(catalog, &starter, Some(0.2), &mut rng).reason,
            Some(StartRoboRunFailReason::NotEnoughBees)
        );

        // Build 15-bee hive
        let mut s = starter;
        s.honey = 5_000_000.0;
        s.tickets = 100.0;
        s.hive_slots = 20;
        s.bees = (0..catalog.robo.robo_required_bees)
            .map(|i| OwnedBee {
                uid: format!("rb-{i}"),
                species_id: BeeSpeciesId::Basic,
                level: 5,
                xp: Some(0.0),
                hive_slot: Some(i),
                gifted: None,
            })
            .collect();

        // Free pass claim + cooldown check + ticket/honey pass purchase
        let free1 = claim_free_robo_pass(catalog, &s, 100_000);
        assert!(free1.ok);
        assert_eq!(get_item_count(catalog, &free1.state, ItemId::RoboPass), 2);
        assert_eq!(
            claim_free_robo_pass(catalog, &free1.state, 100_000 + 60_000).reason,
            Some(ClaimFreeRoboPassFailReason::Cooldown)
        );
        assert_eq!(
            get_robo_pass_free_cooldown_remaining_sec(catalog, &free1.state, 100_000),
            catalog.robo.robo_pass_cooldown_sec
        );

        let buy_tix = buy_robo_pass(catalog, &free1.state, RoboPassPayment::Tickets);
        assert!(buy_tix.ok);
        assert_eq!(
            buy_tix.state.tickets,
            100.0 - catalog.robo.robo_pass_ticket_cost
        );
        let buy_honey = buy_robo_pass(catalog, &buy_tix.state, RoboPassPayment::Honey);
        assert!(!buy_honey.ok);
        assert_eq!(buy_honey.reason, Some(BuyRoboPassFailReason::TicketsOnly));
        s = buy_tix.state;

        // Start Run -> consumes 1 pass -> Round 1 active
        let started = start_robo_challenge_run(catalog, &s, Some(0.1), &mut rng);
        assert!(started.ok);
        s = started.state;
        let run1 = s
            .robo_challenge
            .as_ref()
            .and_then(|r| r.active_run.as_ref())
            .expect("run1")
            .clone();
        assert!(run1.active);
        assert_eq!(run1.round, 1);
        assert_eq!(run1.phase, RoboRunPhase::Round);

        // Pollen on non-target field does not count
        let wrong_field = if run1.target_field_id == FieldId::Dandelion {
            FieldId::Sunflower
        } else {
            FieldId::Dandelion
        };
        let ignored_pollen = record_robo_run_pollen(&s, Some(wrong_field), 9999.0);
        assert_eq!(
            ignored_pollen
                .robo_challenge
                .as_ref()
                .and_then(|r| r.active_run.as_ref())
                .expect("run")
                .pollen_collected,
            0.0
        );

        // Gather target pollen and defeat target mobs
        s = record_robo_run_pollen(&s, Some(run1.target_field_id), run1.target_pollen + 50.0);
        for _ in 0..run1.target_mobs {
            s = record_robo_run_mob_kill(catalog, &s, 3.0).state;
        }
        assert!(is_robo_round_objective_met(
            s.robo_challenge
                .as_ref()
                .and_then(|r| r.active_run.as_ref())
        ));

        // Complete Round 1 -> enters upgrade_choice with 3 offered modules & cogs awarded
        let clear_r1 = complete_current_robo_round(
            catalog,
            &s,
            Some(0.1),
            Some(0.5),
            Some(0.9),
            &mut rng,
        );
        assert!(clear_r1.ok);
        assert_eq!(clear_r1.round_cleared, Some(1));
        assert!(clear_r1.cogs_awarded.unwrap_or(0) >= 4);
        s = clear_r1.state;
        {
            let rc = s.robo_challenge.as_ref().expect("rc");
            let active = rc.active_run.as_ref().expect("active");
            assert_eq!(active.phase, RoboRunPhase::UpgradeChoice);
            assert_eq!(active.offered_upgrades.len(), 3);
            assert_eq!(rc.best_round, 1);
        }

        // Reroll upgrades costs cogs & offers fresh choices
        let cogs_before_reroll = s.cogs.unwrap_or(0);
        let rerolled =
            reroll_robo_run_upgrades(catalog, &s, Some(0.2), Some(0.6), Some(0.8), &mut rng);
        assert!(rerolled.ok);
        assert!(rerolled.state.cogs.unwrap_or(0) < cogs_before_reroll);
        s = rerolled.state;

        // Buy first offered upgrade -> stays in UpgradeChoice with empty offers until explicit start_next_robo_round
        let pick_id = s
            .robo_challenge
            .as_ref()
            .and_then(|r| r.active_run.as_ref())
            .expect("active")
            .offered_upgrades[0];
        let bought_up = buy_robo_run_upgrade(catalog, &s, pick_id, Some(0.4), &mut rng);
        assert!(bought_up.ok);
        s = bought_up.state;
        {
            let active = s
                .robo_challenge
                .as_ref()
                .and_then(|r| r.active_run.as_ref())
                .expect("active");
            assert_eq!(active.round, 1);
            assert_eq!(active.phase, RoboRunPhase::UpgradeChoice);
            assert!(active.offered_upgrades.is_empty());
            assert!(active.selected_upgrades.contains(&pick_id));
        }
        assert_eq!(
            reroll_robo_run_upgrades(catalog, &s, Some(0.1), Some(0.2), Some(0.3), &mut rng).reason,
            Some(RerollRoboFailReason::NoActiveChoice)
        );
        let next_round_res = start_next_robo_round(catalog, &s, Some(0.4), &mut rng);
        assert!(next_round_res.ok);
        s = next_round_res.state;
        {
            let active = s
                .robo_challenge
                .as_ref()
                .and_then(|r| r.active_run.as_ref())
                .expect("active");
            assert_eq!(active.round, 2);
            assert_eq!(active.phase, RoboRunPhase::Round);
            assert!(active.selected_upgrades.contains(&pick_id));
        }
        let run_bonuses = get_robo_active_run_bonuses(catalog, Some(&s));
        assert!(
            run_bonuses.pollen_bonus > 0.0
                || run_bonuses.white_pollen_bonus > 0.0
                || run_bonuses.blue_pollen_bonus > 0.0
                || run_bonuses.red_pollen_bonus > 0.0
                || run_bonuses.capacity_bonus > 0.0
                || run_bonuses.convert_bonus > 0.0
                || run_bonuses.attack_bonus > 0.0
                || run_bonuses.speed_bonus > 0.0
                || run_bonuses.crit_chance_bonus > 0.0
                || run_bonuses.cog_gain_bonus > 0.0
                || run_bonuses.extra_time_sec > 0.0
        );

        // Finish Round 2 & Skip upgrade -> advances to Round 3
        let run2 = s
            .robo_challenge
            .as_ref()
            .and_then(|r| r.active_run.as_ref())
            .expect("run2")
            .clone();
        s = record_robo_run_pollen(&s, Some(run2.target_field_id), run2.target_pollen);
        for _ in 0..run2.target_mobs {
            s = record_robo_run_mob_kill(catalog, &s, 3.0).state;
        }
        s = complete_current_robo_round(catalog, &s, Some(0.1), Some(0.4), Some(0.7), &mut rng)
            .state;
        s = skip_robo_run_upgrade_and_continue(catalog, &s, Some(0.6), &mut rng).state;
        assert_eq!(
            s.robo_challenge
                .as_ref()
                .and_then(|r| r.active_run.as_ref())
                .expect("run3")
                .round,
            3
        );

        // Round 3 clear awards white_drive milestone!
        let run3 = s
            .robo_challenge
            .as_ref()
            .and_then(|r| r.active_run.as_ref())
            .expect("run3")
            .clone();
        s = record_robo_run_pollen(&s, Some(run3.target_field_id), run3.target_pollen);
        for _ in 0..run3.target_mobs {
            s = record_robo_run_mob_kill(catalog, &s, 3.0).state;
        }
        let clear_r3 =
            complete_current_robo_round(catalog, &s, Some(0.2), Some(0.5), Some(0.8), &mut rng);
        assert_eq!(clear_r3.drive_reward, Some(DriveItemId::WhiteDrive));
        s = clear_r3.state;
        assert!(get_item_count(catalog, &s, ItemId::WhiteDrive) >= 1);

        // Finish run -> clears activeRun & persists bestRound = 3
        let finished = finish_robo_challenge_run(&s);
        assert!(finished.ok);
        assert_eq!(finished.round_reached, 3);
        s = finished.state;
        assert!(
            s.robo_challenge
                .as_ref()
                .expect("rc")
                .active_run
                .is_none()
        );
        assert_eq!(s.robo_challenge.as_ref().expect("rc").best_round, 3);

        // Cog Amulet now eligible for Tier 1 -> forge updates getAmuletBonuses
        let cog_tier = get_cog_amulet_eligible_tier(catalog, &s).expect("cog tier");
        assert_eq!(cog_tier.tier, 1);
        s.cogs = Some(200);
        let forged_cog = forge_or_reroll_cog_amulet(catalog, &s, Some(0.5), Some(0.5), &mut rng);
        assert!(forged_cog.ok);
        s = forged_cog.state;
        assert_eq!(
            s.amulets.as_ref().expect("amulets")[&AmuletKind::Cog].tier,
            1
        );
        assert!(get_amulet_bonuses(catalog, Some(&s)).pollen_bonus > 0.0);

        // Digital Bee locked at bestRound 3, unlocked at bestRound >= 5 with 60 cogs + 1 glitched_drive
        assert_eq!(
            unlock_or_place_digital_bee(catalog, &s, None, 200_000).reason,
            Some(UnlockDigitalBeeFailReason::RoundLocked)
        );
        if let Some(ref mut rc) = s.robo_challenge {
            rc.best_round = catalog.robo.digital_bee_unlock_requirement.min_best_round;
        }
        let buy_glitched = buy_robo_drive_offer(catalog, &s, DriveItemId::GlitchedDrive);
        assert!(buy_glitched.ok);
        s = buy_glitched.state;

        let digital_unlock = unlock_or_place_digital_bee(catalog, &s, None, 200_000);
        assert!(digital_unlock.ok);
        assert!(digital_unlock.bought);
        assert_eq!(
            digital_unlock.bee.as_ref().expect("bee").species_id,
            BeeSpeciesId::Digital
        );
        s = digital_unlock.state;

        // Enhancing Digital Bee with Red & White Drives permanently scales DigitalDriveBonuses
        s = buy_robo_drive_offer(catalog, &s, DriveItemId::RedDrive).state;
        s = enhance_digital_bee_with_drive(catalog, &s, DriveItemId::RedDrive).state;
        s = enhance_digital_bee_with_drive(catalog, &s, DriveItemId::WhiteDrive).state;
        let d_bonuses = get_digital_drive_bonuses(catalog, Some(&s));
        assert!(d_bonuses.has_digital_bee);
        assert!(d_bonuses.red_pollen_bonus > 0.0);
        assert!(d_bonuses.attack_bonus > 0.0);
        assert!(d_bonuses.white_pollen_bonus > 0.0);
        assert!(d_bonuses.convert_bonus > 0.0);
        assert!(!get_digital_bee_label(catalog).is_empty());
    }
}

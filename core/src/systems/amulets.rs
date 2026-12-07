//! Амулеты (Star, Moon, King Beetle, Stick Bug, Cog, Ant, Shell) и дроп с боссов (`src/game/systems/amulets.ts`).

use rand::RngExt;

use crate::catalog::{get_moon_amulet_honey_cost, GameCatalog};
use crate::i18n::pick;
use crate::math::js_round;
use crate::systems::bees::get_gifted_bonuses;
use crate::systems::items::{consume_inventory_item, get_item_count};
use crate::types::{
    AmuletBonuses, AmuletKind, AntAmuletTierDef, AppLanguage, BossAmuletDropOffer, BossDef,
    BossKind, CogAmuletTierDef, EquippedAmuletEntry, GameSaveState, ItemId, KingBeetleAmuletTierDef,
    PartialAmuletBonuses, StarAmuletTierDef, StickBugAmuletTierDef,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AmuletForgeFailReason {
    NotEligible,
    NoHoney,
    NoCharms,
    NoCogs,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ForgeAmuletResult {
    pub ok: bool,
    pub reason: Option<AmuletForgeFailReason>,
    pub amulet: Option<EquippedAmuletEntry>,
    pub state: GameSaveState,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BossAmuletDecision {
    Equip,
    KeepOld,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ResolveBossAmuletResult {
    pub equipped: bool,
    pub salvage_honey: f64,
    pub state: GameSaveState,
}

fn clamp_unit_rng(rng: f64) -> f64 {
    if !rng.is_finite() {
        return 0.0;
    }
    rng.max(0.0).min(0.999999)
}

fn sample_or_override(override_val: Option<f64>, rng: &mut impl RngExt) -> f64 {
    match override_val {
        Some(v) => v,
        None => rng.random::<f64>(),
    }
}

fn round_stat(v: f64) -> f64 {
    js_round(v * 100.0) / 100.0
}

/// Максимальный доступный тир Star Amulet по числу уникальных одарённых пчёл (1:1 `getStarAmuletEligibleTier`).
pub fn get_star_amulet_eligible_tier<'a>(
    catalog: &'a GameCatalog,
    state: &GameSaveState,
) -> Option<&'a StarAmuletTierDef> {
    let unique_gifted = get_gifted_bonuses(&state.bees).unique_gifted_species_count;
    let mut best = None;
    for tier in &catalog.amulets.star_amulet_tiers {
        if unique_gifted >= tier.required_gifted_species {
            best = Some(tier);
        }
    }
    best
}

/// Максимальный доступный тир King Beetle Amulet по числу побед над Королём-Жуком (1:1 `getKingBeetleAmuletEligibleTier`).
pub fn get_king_beetle_amulet_eligible_tier<'a>(
    catalog: &'a GameCatalog,
    state: &GameSaveState,
) -> Option<&'a KingBeetleAmuletTierDef> {
    let kills = state
        .stats
        .bosses_by_kind
        .as_ref()
        .and_then(|m| m.get(&BossKind::KingBeetle).copied())
        .unwrap_or(0);
    let mut best = None;
    for tier in &catalog.amulets.king_beetle_amulet_tiers {
        if kills >= tier.required_kills {
            best = Some(tier);
        }
    }
    best
}

/// Максимальный доступный тир Stick Bug Amulet по рекорду урона по Stick Bug (1:1 `getStickBugAmuletEligibleTier`).
pub fn get_stick_bug_amulet_eligible_tier<'a>(
    catalog: &'a GameCatalog,
    state: &GameSaveState,
) -> Option<&'a StickBugAmuletTierDef> {
    let best_dmg = state
        .events
        .as_ref()
        .and_then(|e| e.best_stick_bug_damage)
        .unwrap_or(0.0);
    let mut best = None;
    for tier in &catalog.amulets.stick_bug_amulet_tiers {
        if best_dmg >= tier.required_best_damage {
            best = Some(tier);
        }
    }
    best
}

/// Максимальный доступный тир Cog Amulet по рекорду раунда Robo Challenge (1:1 `getCogAmuletEligibleTier`).
pub fn get_cog_amulet_eligible_tier<'a>(
    catalog: &'a GameCatalog,
    state: &GameSaveState,
) -> Option<&'a CogAmuletTierDef> {
    let best_round = state
        .robo_challenge
        .as_ref()
        .map(|r| r.best_round)
        .unwrap_or(0);
    let mut best = None;
    for tier in &catalog.amulets.cog_amulet_tiers {
        if best_round >= tier.required_best_round {
            best = Some(tier);
        }
    }
    best
}

/// Ковка/реролл Star Amulet (1:1 `forgeOrRerollStarAmulet`).
pub fn forge_or_reroll_star_amulet(
    catalog: &GameCatalog,
    state: &GameSaveState,
    rng_bonus: Option<f64>,
    rng: &mut impl RngExt,
) -> ForgeAmuletResult {
    let Some(tier) = get_star_amulet_eligible_tier(catalog, state) else {
        return ForgeAmuletResult {
            ok: false,
            reason: Some(AmuletForgeFailReason::NotEligible),
            amulet: None,
            state: state.clone(),
        };
    };
    if state.honey < tier.honey_cost {
        return ForgeAmuletResult {
            ok: false,
            reason: Some(AmuletForgeFailReason::NoHoney),
            amulet: None,
            state: state.clone(),
        };
    }

    let prev = state
        .amulets
        .as_ref()
        .and_then(|a| a.get(&AmuletKind::Star));
    let r = clamp_unit_rng(sample_or_override(rng_bonus, rng));
    let extra_roll = if tier.tier >= 2 {
        round_stat(0.02 + r * 0.05)
    } else {
        0.0
    };

    let mut bonuses = tier.base_bonuses;
    if extra_roll > 0.0 {
        if r < 0.33 {
            bonuses.white_pollen_bonus =
                Some(round_stat(bonuses.white_pollen_bonus.unwrap_or(0.0) + extra_roll));
        } else if r < 0.66 {
            bonuses.blue_pollen_bonus =
                Some(round_stat(bonuses.blue_pollen_bonus.unwrap_or(0.0) + extra_roll));
        } else {
            bonuses.red_pollen_bonus =
                Some(round_stat(bonuses.red_pollen_bonus.unwrap_or(0.0) + extra_roll));
        }
    }

    let entry = EquippedAmuletEntry {
        kind: AmuletKind::Star,
        tier: tier.tier,
        tier_name: tier.name.clone(),
        rolls: prev.map(|p| p.rolls).unwrap_or(0) + 1,
        bonuses,
    };

    let mut next = state.clone();
    next.honey -= tier.honey_cost;
    let mut amulets = next.amulets.unwrap_or_default();
    amulets.insert(AmuletKind::Star, entry.clone());
    next.amulets = Some(amulets);
    next.stats.upgrades_bought += 1;

    ForgeAmuletResult {
        ok: true,
        reason: None,
        amulet: Some(entry),
        state: next,
    }
}

/// Ковка/реролл Moon Amulet за Moon Charm и мёд (1:1 `forgeOrRerollMoonAmulet`).
pub fn forge_or_reroll_moon_amulet(
    catalog: &GameCatalog,
    state: &GameSaveState,
    rng_color: Option<f64>,
    rng_perk: Option<f64>,
    rng: &mut impl RngExt,
) -> ForgeAmuletResult {
    let prev = state
        .amulets
        .as_ref()
        .and_then(|a| a.get(&AmuletKind::Moon));
    let prev_rolls = prev.map(|p| p.rolls).unwrap_or(0);
    let honey_cost = get_moon_amulet_honey_cost(prev_rolls as f64);

    let charm_cost = catalog.amulets.moon_amulet_charm_cost;
    if get_item_count(catalog, state, ItemId::MoonCharm) < charm_cost {
        return ForgeAmuletResult {
            ok: false,
            reason: Some(AmuletForgeFailReason::NoCharms),
            amulet: None,
            state: state.clone(),
        };
    }
    if state.honey < honey_cost {
        return ForgeAmuletResult {
            ok: false,
            reason: Some(AmuletForgeFailReason::NoHoney),
            amulet: None,
            state: state.clone(),
        };
    }

    let consumed = consume_inventory_item(catalog, state, ItemId::MoonCharm, charm_cost as i64);
    if !consumed.ok {
        return ForgeAmuletResult {
            ok: false,
            reason: Some(AmuletForgeFailReason::NoCharms),
            amulet: None,
            state: state.clone(),
        };
    }

    let new_rolls = prev_rolls + 1;
    let capped_scale = catalog.amulets.moon_amulet_max_scale_rolls.min(new_rolls);
    let tier = (1 + (capped_scale - 1) / 2).min(5) as u8;
    const TIER_NAMES: [&str; 5] = [
        "Лунный амулет I",
        "Лунный амулет II",
        "Лунный амулет III",
        "Лунный амулет IV",
        "Сияющий лунный амулет V",
    ];

    let capacity_bonus = round_stat(0.1 + (capped_scale as f64) * 0.03);
    let r_col = clamp_unit_rng(sample_or_override(rng_color, rng));
    let r_perk = clamp_unit_rng(sample_or_override(rng_perk, rng));
    let color_val = round_stat(0.08 + (tier as f64) * 0.04);

    let mut bonuses = PartialAmuletBonuses {
        capacity_bonus: Some(capacity_bonus),
        ..PartialAmuletBonuses::default()
    };
    if r_col < 0.5 {
        bonuses.white_pollen_bonus = Some(color_val);
    } else if r_col < 0.75 {
        bonuses.blue_pollen_bonus = Some(color_val);
    } else {
        bonuses.red_pollen_bonus = Some(color_val);
    }

    if r_perk < 0.35 {
        bonuses.convert_bonus = Some(round_stat(0.1 + (tier as f64) * 0.05));
    } else if r_perk < 0.7 {
        bonuses.speed_bonus = Some(round_stat(0.03 + (tier as f64) * 0.02));
    } else {
        bonuses.instant_convert_ratio = Some(round_stat(0.02 + (tier as f64) * 0.01));
    }

    let fallback_tier_name = TIER_NAMES
        .get((tier as usize).saturating_sub(1))
        .copied()
        .unwrap_or(TIER_NAMES[0]);
    let tier_name = crate::i18n::amulet_tier_name(
        AmuletKind::Moon,
        tier,
        fallback_tier_name,
        state.resolved_language(),
    );

    let entry = EquippedAmuletEntry {
        kind: AmuletKind::Moon,
        tier,
        tier_name,
        rolls: new_rolls,
        bonuses,
    };

    let mut next = consumed.state;
    next.honey -= honey_cost;
    let mut amulets = next.amulets.unwrap_or_default();
    amulets.insert(AmuletKind::Moon, entry.clone());
    next.amulets = Some(amulets);
    next.stats.upgrades_bought += 1;

    ForgeAmuletResult {
        ok: true,
        reason: None,
        amulet: Some(entry),
        state: next,
    }
}

/// Ковка/реролл King Beetle Amulet (1:1 `forgeOrRerollKingBeetleAmulet`).
pub fn forge_or_reroll_king_beetle_amulet(
    catalog: &GameCatalog,
    state: &GameSaveState,
    rng_color: Option<f64>,
    rng: &mut impl RngExt,
) -> ForgeAmuletResult {
    let Some(tier) = get_king_beetle_amulet_eligible_tier(catalog, state) else {
        return ForgeAmuletResult {
            ok: false,
            reason: Some(AmuletForgeFailReason::NotEligible),
            amulet: None,
            state: state.clone(),
        };
    };
    if state.honey < tier.honey_cost {
        return ForgeAmuletResult {
            ok: false,
            reason: Some(AmuletForgeFailReason::NoHoney),
            amulet: None,
            state: state.clone(),
        };
    }

    let prev = state
        .amulets
        .as_ref()
        .and_then(|a| a.get(&AmuletKind::KingBeetle));
    let r = clamp_unit_rng(sample_or_override(rng_color, rng));
    let color_val = round_stat(0.08 + (tier.tier as f64) * 0.04);

    let mut bonuses = tier.base_bonuses;
    if r < 0.34 {
        bonuses.white_pollen_bonus = Some(color_val);
    } else if r < 0.67 {
        bonuses.blue_pollen_bonus = Some(color_val);
    } else {
        bonuses.red_pollen_bonus = Some(color_val);
    }

    let entry = EquippedAmuletEntry {
        kind: AmuletKind::KingBeetle,
        tier: tier.tier,
        tier_name: tier.name.clone(),
        rolls: prev.map(|p| p.rolls).unwrap_or(0) + 1,
        bonuses,
    };

    let mut next = state.clone();
    next.honey -= tier.honey_cost;
    let mut amulets = next.amulets.unwrap_or_default();
    amulets.insert(AmuletKind::KingBeetle, entry.clone());
    next.amulets = Some(amulets);
    next.stats.upgrades_bought += 1;

    ForgeAmuletResult {
        ok: true,
        reason: None,
        amulet: Some(entry),
        state: next,
    }
}

/// Ковка/реролл Stick Bug Amulet (1:1 `forgeOrRerollStickBugAmulet`).
pub fn forge_or_reroll_stick_bug_amulet(
    catalog: &GameCatalog,
    state: &GameSaveState,
    rng_perk: Option<f64>,
    rng: &mut impl RngExt,
) -> ForgeAmuletResult {
    let Some(tier) = get_stick_bug_amulet_eligible_tier(catalog, state) else {
        return ForgeAmuletResult {
            ok: false,
            reason: Some(AmuletForgeFailReason::NotEligible),
            amulet: None,
            state: state.clone(),
        };
    };
    if state.honey < tier.honey_cost {
        return ForgeAmuletResult {
            ok: false,
            reason: Some(AmuletForgeFailReason::NoHoney),
            amulet: None,
            state: state.clone(),
        };
    }

    let prev = state
        .amulets
        .as_ref()
        .and_then(|a| a.get(&AmuletKind::StickBug));
    let r = clamp_unit_rng(sample_or_override(rng_perk, rng));
    let mut bonuses = tier.base_bonuses;
    if r < 0.5 {
        bonuses.pollen_bonus = Some(round_stat(0.04 + (tier.tier as f64) * 0.03));
    } else {
        bonuses.crit_power_bonus = Some(round_stat(0.1 + (tier.tier as f64) * 0.06));
    }

    let entry = EquippedAmuletEntry {
        kind: AmuletKind::StickBug,
        tier: tier.tier,
        tier_name: tier.name.clone(),
        rolls: prev.map(|p| p.rolls).unwrap_or(0) + 1,
        bonuses,
    };

    let mut next = state.clone();
    next.honey -= tier.honey_cost;
    let mut amulets = next.amulets.unwrap_or_default();
    amulets.insert(AmuletKind::StickBug, entry.clone());
    next.amulets = Some(amulets);
    next.stats.upgrades_bought += 1;

    ForgeAmuletResult {
        ok: true,
        reason: None,
        amulet: Some(entry),
        state: next,
    }
}

/// Ковка/реролл Cog Amulet за мёд и шестерёнки (1:1 `forgeOrRerollCogAmulet`).
pub fn forge_or_reroll_cog_amulet(
    catalog: &GameCatalog,
    state: &GameSaveState,
    rng_color: Option<f64>,
    rng_perk: Option<f64>,
    rng: &mut impl RngExt,
) -> ForgeAmuletResult {
    let Some(tier) = get_cog_amulet_eligible_tier(catalog, state) else {
        return ForgeAmuletResult {
            ok: false,
            reason: Some(AmuletForgeFailReason::NotEligible),
            amulet: None,
            state: state.clone(),
        };
    };
    if state.honey < tier.honey_cost {
        return ForgeAmuletResult {
            ok: false,
            reason: Some(AmuletForgeFailReason::NoHoney),
            amulet: None,
            state: state.clone(),
        };
    }
    let current_cogs = state.cogs.unwrap_or(0);
    if current_cogs < tier.cog_cost {
        return ForgeAmuletResult {
            ok: false,
            reason: Some(AmuletForgeFailReason::NoCogs),
            amulet: None,
            state: state.clone(),
        };
    }

    let prev = state
        .amulets
        .as_ref()
        .and_then(|a| a.get(&AmuletKind::Cog));
    let r_col = clamp_unit_rng(sample_or_override(rng_color, rng));
    let r_perk = clamp_unit_rng(sample_or_override(rng_perk, rng));
    let mut bonuses = tier.base_bonuses;

    let extra_color_val = round_stat(0.03 + (tier.tier as f64) * 0.02);
    if r_col < 0.34 {
        bonuses.white_pollen_bonus =
            Some(round_stat(bonuses.white_pollen_bonus.unwrap_or(0.0) + extra_color_val));
    } else if r_col < 0.67 {
        bonuses.blue_pollen_bonus =
            Some(round_stat(bonuses.blue_pollen_bonus.unwrap_or(0.0) + extra_color_val));
    } else {
        bonuses.red_pollen_bonus =
            Some(round_stat(bonuses.red_pollen_bonus.unwrap_or(0.0) + extra_color_val));
    }

    if r_perk < 0.5 {
        bonuses.convert_bonus = Some(round_stat(
            bonuses.convert_bonus.unwrap_or(0.0) + 0.08 + (tier.tier as f64) * 0.04,
        ));
    } else {
        bonuses.speed_bonus = Some(round_stat(
            bonuses.speed_bonus.unwrap_or(0.0) + 0.02 + (tier.tier as f64) * 0.015,
        ));
    }

    let entry = EquippedAmuletEntry {
        kind: AmuletKind::Cog,
        tier: tier.tier,
        tier_name: tier.name.clone(),
        rolls: prev.map(|p| p.rolls).unwrap_or(0) + 1,
        bonuses,
    };

    let mut next = state.clone();
    next.honey -= tier.honey_cost;
    next.cogs = Some(current_cogs - tier.cog_cost);
    let mut amulets = next.amulets.unwrap_or_default();
    amulets.insert(AmuletKind::Cog, entry.clone());
    next.amulets = Some(amulets);
    next.stats.upgrades_bought += 1;

    ForgeAmuletResult {
        ok: true,
        reason: None,
        amulet: Some(entry),
        state: next,
    }
}

/// Максимальный доступный тир Ant Amulet по лучшему счёту Ant Challenge (1:1 `getAntAmuletEligibleTier`).
pub fn get_ant_amulet_eligible_tier<'a>(
    catalog: &'a GameCatalog,
    state: &GameSaveState,
) -> Option<&'a AntAmuletTierDef> {
    let best_score = state
        .events
        .as_ref()
        .and_then(|e| e.best_ant_score)
        .unwrap_or(0.0);
    let mut best = None;
    for tier in &catalog.amulets.ant_amulet_tiers {
        if best_score >= tier.required_best_score {
            best = Some(tier);
        }
    }
    best
}

/// Ковка/реролл Ant Amulet (1:1 `forgeOrRerollAntAmulet`).
pub fn forge_or_reroll_ant_amulet(
    catalog: &GameCatalog,
    state: &GameSaveState,
    rng_color: Option<f64>,
    rng_perk: Option<f64>,
    rng: &mut impl RngExt,
) -> ForgeAmuletResult {
    let Some(tier) = get_ant_amulet_eligible_tier(catalog, state) else {
        return ForgeAmuletResult {
            ok: false,
            reason: Some(AmuletForgeFailReason::NotEligible),
            amulet: None,
            state: state.clone(),
        };
    };
    if state.honey < tier.honey_cost {
        return ForgeAmuletResult {
            ok: false,
            reason: Some(AmuletForgeFailReason::NoHoney),
            amulet: None,
            state: state.clone(),
        };
    }

    let prev = state
        .amulets
        .as_ref()
        .and_then(|a| a.get(&AmuletKind::Ant));
    let r_col = clamp_unit_rng(sample_or_override(rng_color, rng));
    let r_perk = clamp_unit_rng(sample_or_override(rng_perk, rng));
    let mut bonuses = tier.base_bonuses;

    let extra_color_val = round_stat(0.03 + (tier.tier as f64) * 0.02);
    // TS-QUIRK: у Ant Amulet второй диапазон (0.34..0.67) даёт redPollenBonus, а >= 0.67 — bluePollenBonus.
    if r_col < 0.34 {
        bonuses.white_pollen_bonus =
            Some(round_stat(bonuses.white_pollen_bonus.unwrap_or(0.0) + extra_color_val));
    } else if r_col < 0.67 {
        bonuses.red_pollen_bonus =
            Some(round_stat(bonuses.red_pollen_bonus.unwrap_or(0.0) + extra_color_val));
    } else {
        bonuses.blue_pollen_bonus =
            Some(round_stat(bonuses.blue_pollen_bonus.unwrap_or(0.0) + extra_color_val));
    }

    if r_perk < 0.5 {
        bonuses.crit_power_bonus = Some(round_stat(
            bonuses.crit_power_bonus.unwrap_or(0.0) + 0.05 + (tier.tier as f64) * 0.03,
        ));
    } else {
        bonuses.instant_convert_ratio = Some(round_stat(
            bonuses.instant_convert_ratio.unwrap_or(0.0) + 0.02 + (tier.tier as f64) * 0.01,
        ));
    }

    let entry = EquippedAmuletEntry {
        kind: AmuletKind::Ant,
        tier: tier.tier,
        tier_name: tier.name.clone(),
        rolls: prev.map(|p| p.rolls).unwrap_or(0) + 1,
        bonuses,
    };

    let mut next = state.clone();
    next.honey -= tier.honey_cost;
    let mut amulets = next.amulets.unwrap_or_default();
    amulets.insert(AmuletKind::Ant, entry.clone());
    next.amulets = Some(amulets);
    next.stats.upgrades_bought += 1;

    ForgeAmuletResult {
        ok: true,
        reason: None,
        amulet: Some(entry),
        state: next,
    }
}

/// Суммирует бонусы всех экипированных амулетов игрока (1:1 `getAmuletBonuses`).
pub fn get_amulet_bonuses(catalog: &GameCatalog, state: Option<&GameSaveState>) -> AmuletBonuses {
    let Some(amulets) = state.and_then(|s| s.amulets.as_ref()) else {
        return AmuletBonuses::default();
    };
    let mut sum = AmuletBonuses::default();
    for kind in &catalog.amulets.amulet_kinds {
        let Some(entry) = amulets.get(kind) else {
            continue;
        };
        let b = &entry.bonuses;
        sum.capacity_bonus += b.capacity_bonus.unwrap_or(0.0);
        sum.pollen_bonus += b.pollen_bonus.unwrap_or(0.0);
        sum.white_pollen_bonus += b.white_pollen_bonus.unwrap_or(0.0);
        sum.blue_pollen_bonus += b.blue_pollen_bonus.unwrap_or(0.0);
        sum.red_pollen_bonus += b.red_pollen_bonus.unwrap_or(0.0);
        sum.convert_bonus += b.convert_bonus.unwrap_or(0.0);
        sum.speed_bonus += b.speed_bonus.unwrap_or(0.0);
        sum.attack_bonus += b.attack_bonus.unwrap_or(0.0);
        sum.defense_bonus += b.defense_bonus.unwrap_or(0.0);
        sum.crit_chance_bonus += b.crit_chance_bonus.unwrap_or(0.0);
        sum.crit_power_bonus += b.crit_power_bonus.unwrap_or(0.0);
        sum.instant_convert_ratio += b.instant_convert_ratio.unwrap_or(0.0);
    }
    sum
}

/// Локализованная человекочитаемая строка бонусов амулета (RU / EN).
pub fn format_amulet_bonuses_summary_localized(
    bonuses: &PartialAmuletBonuses,
    lang: AppLanguage,
) -> String {
    let mut parts = Vec::new();
    let mut push_pct = |val: Option<f64>, ru: &str, en: &str| {
        if let Some(v) = val {
            if v != 0.0 && !v.is_nan() {
                parts.push(format!("+{}% {}", js_round(v * 100.0), pick(lang, ru, en)));
            }
        }
    };

    push_pct(bonuses.capacity_bonus, "вмест.", "capacity");
    push_pct(bonuses.pollen_bonus, "всей пыльцы", "pollen");
    push_pct(bonuses.white_pollen_bonus, "белой", "white");
    push_pct(bonuses.blue_pollen_bonus, "синей", "blue");
    push_pct(bonuses.red_pollen_bonus, "красной", "red");
    push_pct(bonuses.convert_bonus, "конверт.", "convert");
    push_pct(bonuses.attack_bonus, "атаки", "attack");
    push_pct(bonuses.defense_bonus, "брони", "defense");
    push_pct(bonuses.speed_bonus, "скорости", "speed");
    push_pct(bonuses.crit_chance_bonus, "крит", "crit");
    push_pct(bonuses.crit_power_bonus, "крит-силы", "crit power");
    push_pct(bonuses.instant_convert_ratio, "мгн. мёд", "instant conv.");

    if parts.is_empty() {
        pick(lang, "Нет активных бонусов", "No active bonuses").to_string()
    } else {
        parts.join(" · ")
    }
}

/// Человекочитаемая строка бонусов амулета (1:1 `formatAmuletBonusesSummary`).
pub fn format_amulet_bonuses_summary(bonuses: &PartialAmuletBonuses) -> String {
    format_amulet_bonuses_summary_localized(bonuses, AppLanguage::Ru)
}

fn boss_shell_base_tier(kind: BossKind) -> Option<u32> {
    match kind {
        BossKind::TunnelGolem => Some(2),
        BossKind::StumpSnail => Some(3),
        BossKind::CoconutCrab => Some(4),
        BossKind::MondoChick => Some(5),
        BossKind::KingBeetle => None,
    }
}

/// Генерация предложения дропа амулета с побеждённого босса (1:1 `rollBossAmuletDrop`).
#[allow(clippy::too_many_arguments)]
pub fn roll_boss_amulet_drop(
    catalog: &GameCatalog,
    state: &GameSaveState,
    boss: &BossDef,
    boss_level: u32,
    rng_color: Option<f64>,
    rng_perk: Option<f64>,
    _rng_drop: Option<f64>,
    rng: &mut impl RngExt,
) -> Option<BossAmuletDropOffer> {
    let safe_level = boss_level.max(1);
    let r_col = clamp_unit_rng(sample_or_override(rng_color, rng));
    let r_perk = clamp_unit_rng(sample_or_override(rng_perk, rng));

    if boss.kind == BossKind::KingBeetle {
        // TS-QUIRK: при отсутствии записи убийств используется значение по умолчанию 1 (не 0).
        let kills = state
            .stats
            .bosses_by_kind
            .as_ref()
            .and_then(|m| m.get(&BossKind::KingBeetle).copied())
            .unwrap_or(1);
        let first_tier = catalog.amulets.king_beetle_amulet_tiers.first()?;
        let mut tier_def = first_tier;
        let kill_tier: u8 = if kills >= 10 {
            4
        } else if kills >= 6 {
            3
        } else if kills >= 3 {
            2
        } else {
            1
        };
        let level_tier = (((safe_level as f64) / 3.0).ceil() as u8).min(4);
        let target_tier = kill_tier.max(level_tier);
        for def in &catalog.amulets.king_beetle_amulet_tiers {
            if def.tier <= target_tier {
                tier_def = def;
            }
        }

        let color_val = round_stat(0.08 + (tier_def.tier as f64) * 0.04 + r_perk * 0.04);
        let level_def_bonus = 0.05_f64.min(((safe_level - 1) as f64) * 0.01);
        let mut bonuses = tier_def.base_bonuses;
        bonuses.defense_bonus =
            Some(round_stat(tier_def.base_bonuses.defense_bonus.unwrap_or(0.05) + level_def_bonus));
        if r_col < 0.34 {
            bonuses.white_pollen_bonus = Some(color_val);
        } else if r_col < 0.67 {
            bonuses.blue_pollen_bonus = Some(color_val);
        } else {
            bonuses.red_pollen_bonus = Some(color_val);
        }
        if r_perk >= 0.5 {
            bonuses.attack_bonus = Some(round_stat(
                bonuses.attack_bonus.unwrap_or(0.0) + 0.04 + (safe_level as f64) * 0.01,
            ));
        } else {
            bonuses.convert_bonus = Some(round_stat(
                bonuses.convert_bonus.unwrap_or(0.0) + 0.05 + (safe_level as f64) * 0.01,
            ));
        }

        let previous = state
            .amulets
            .as_ref()
            .and_then(|a| a.get(&AmuletKind::KingBeetle))
            .cloned();
        let candidate = EquippedAmuletEntry {
            kind: AmuletKind::KingBeetle,
            tier: tier_def.tier,
            tier_name: tier_def.name.clone(),
            rolls: previous.as_ref().map(|p| p.rolls).unwrap_or(0) + 1,
            bonuses,
        };

        return Some(BossAmuletDropOffer {
            boss_kind: boss.kind,
            boss_name: boss.name.clone(),
            boss_level: safe_level,
            kind: AmuletKind::KingBeetle,
            candidate,
            previous,
            salvage_honey: 250.0_f64.max(js_round(
                boss.reward_honey * 0.65 * (1.0 + ((safe_level - 1) as f64) * 0.12),
            )),
            color: tier_def.color.clone(),
        });
    }

    let base_rank = boss_shell_base_tier(boss.kind)?;

    let tier_idx = 1_usize.max(5_usize.min((base_rank as usize) + ((safe_level - 1) / 4) as usize));
    let tier_def = catalog
        .amulets
        .shell_amulet_tiers
        .get(tier_idx - 1)
        .or_else(|| catalog.amulets.shell_amulet_tiers.first())?;
    let color_val = round_stat(0.06 + (tier_def.tier as f64) * 0.04);
    let armor_roll = round_stat(
        tier_def.base_bonuses.defense_bonus.unwrap_or(0.05)
            + 0.04_f64.min(((safe_level - 1) as f64) * 0.008)
            + if r_perk > 0.65 { 0.02 } else { 0.0 },
    );

    let mut bonuses = tier_def.base_bonuses;
    bonuses.defense_bonus = Some(armor_roll);
    if r_col < 0.34 {
        bonuses.white_pollen_bonus = Some(color_val);
    } else if r_col < 0.67 {
        bonuses.blue_pollen_bonus = Some(color_val);
    } else {
        bonuses.red_pollen_bonus = Some(color_val);
    }

    if r_perk < 0.34 {
        bonuses.speed_bonus = Some(round_stat(0.03 + (tier_def.tier as f64) * 0.015));
    } else if r_perk < 0.68 {
        bonuses.crit_chance_bonus = Some(round_stat(0.02 + (tier_def.tier as f64) * 0.01));
    } else {
        bonuses.pollen_bonus = Some(round_stat(
            bonuses.pollen_bonus.unwrap_or(0.0) + 0.04 + (tier_def.tier as f64) * 0.01,
        ));
    }

    let previous = state
        .amulets
        .as_ref()
        .and_then(|a| a.get(&AmuletKind::Shell))
        .cloned();
    let candidate = EquippedAmuletEntry {
        kind: AmuletKind::Shell,
        tier: tier_def.tier,
        tier_name: tier_def.name.clone(),
        rolls: previous.as_ref().map(|p| p.rolls).unwrap_or(0) + 1,
        bonuses,
    };

    Some(BossAmuletDropOffer {
        boss_kind: boss.kind,
        boss_name: boss.name.clone(),
        boss_level: safe_level,
        kind: AmuletKind::Shell,
        candidate,
        previous,
        salvage_honey: 300.0_f64.max(js_round(
            boss.reward_honey * 0.6 * (1.0 + ((safe_level - 1) as f64) * 0.12),
        )),
        color: tier_def.color.clone(),
    })
}

/// Принятие или отклонение выпавшего с босса амулета (1:1 `resolveBossAmuletDrop`).
pub fn resolve_boss_amulet_drop(
    state: &GameSaveState,
    offer: &BossAmuletDropOffer,
    decision: BossAmuletDecision,
) -> ResolveBossAmuletResult {
    if decision == BossAmuletDecision::Equip {
        let mut next = state.clone();
        let mut amulets = next.amulets.unwrap_or_default();
        amulets.insert(offer.kind, offer.candidate.clone());
        next.amulets = Some(amulets);
        next.stats.upgrades_bought += 1;
        return ResolveBossAmuletResult {
            equipped: true,
            salvage_honey: 0.0,
            state: next,
        };
    }

    let honey_gain = 0.0_f64.max(js_round(offer.salvage_honey));
    let mut next = state.clone();
    next.honey += honey_gain;
    next.stats.total_honey += honey_gain;
    next.stats.run_honey += honey_gain;
    ResolveBossAmuletResult {
        equipped: false,
        salvage_honey: honey_gain,
        state: next,
    }
}

/// Число слотов амулетов, занятых у игрока (1:1 `getEquippedAmuletsCount`).
pub fn get_equipped_amulets_count(
    catalog: &GameCatalog,
    state: Option<&GameSaveState>,
) -> usize {
    let Some(amulets) = state.and_then(|s| s.amulets.as_ref()) else {
        return 0;
    };
    catalog
        .amulets
        .amulet_kinds
        .iter()
        .filter(|k| amulets.contains_key(k))
        .count()
}

/// Название категории амулета (1:1 `getAmuletTitle`).
pub fn get_amulet_title<'a>(catalog: &'a GameCatalog, kind: AmuletKind) -> &'a str {
    catalog
        .amulets
        .amulet_meta
        .get(&kind)
        .map(|m| m.name.as_str())
        .unwrap_or("")
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use rand::SeedableRng;
    use rand_chacha::ChaCha8Rng;

    use super::*;
    use crate::catalog::global_catalog;
    use crate::systems::items::{
        add_inventory_item, create_initial_consumable_items, create_initial_inventory,
    };
    use crate::types::{
        BackpackId, BeeSpeciesId, FieldId, GameStats, OwnedBee, PollenByColor,
        RoboChallengeSaveState, ToolId, WorldEventsSaveState,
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
    fn phase_6_cog_amulet_eligibility_forge_and_bonuses() {
        // Из `src/game/logic.test.ts` L2127-2136
        let catalog = global_catalog().expect("catalog");
        let mut s = make_test_state(1_000);
        s.honey = 5_000_000.0;
        s.robo_challenge = Some(RoboChallengeSaveState {
            best_round: 3,
            total_cogs_earned: 20,
            runs_completed: 1,
            last_free_pass_at_ms: None,
            active_run: None,
            digital_enhancements: None,
        });
        let mut rng = ChaCha8Rng::seed_from_u64(42);

        let cog_tier = get_cog_amulet_eligible_tier(catalog, &s).expect("cog tier 1");
        assert_eq!(cog_tier.tier, 1);

        s.cogs = Some(200);
        let forged_cog = forge_or_reroll_cog_amulet(catalog, &s, Some(0.5), Some(0.5), &mut rng);
        assert!(forged_cog.ok);
        s = forged_cog.state;
        assert_eq!(s.amulets.as_ref().expect("amulets")[&AmuletKind::Cog].tier, 1);
        assert!(get_amulet_bonuses(catalog, Some(&s)).pollen_bonus > 0.0);
    }

    #[test]
    fn phase_7_ant_amulet_tier_forge_and_bonuses() {
        // Из `src/game/logic.test.ts` L2367-2377
        let catalog = global_catalog().expect("catalog");
        let mut s = make_test_state(1_000);
        s.honey = 200_000.0;
        s.events = Some(WorldEventsSaveState {
            best_ant_score: Some(420.0),
            ..WorldEventsSaveState::default()
        });
        let mut rng = ChaCha8Rng::seed_from_u64(77);

        let ant_tier = get_ant_amulet_eligible_tier(catalog, &s).expect("ant tier 3");
        assert_eq!(ant_tier.tier, 3);

        let forged_ant = forge_or_reroll_ant_amulet(catalog, &s, Some(0.5), Some(0.5), &mut rng);
        assert!(forged_ant.ok);
        s = forged_ant.state;
        assert_eq!(s.amulets.as_ref().expect("amulets")[&AmuletKind::Ant].tier, 3);
        assert!(get_amulet_bonuses(catalog, Some(&s)).crit_power_bonus > 0.0);
    }

    #[test]
    fn d1_boss_amulet_drop_king_beetle_and_shell_equip_keep() {
        // Из `src/game/logic.test.ts` L2896-2937
        let catalog = global_catalog().expect("catalog");
        let mut s = make_test_state(1_000);
        let mut rng = ChaCha8Rng::seed_from_u64(123);

        let snail_boss = &catalog.boss_by_id[&BossKind::StumpSnail];
        let snail_offer = roll_boss_amulet_drop(
            catalog,
            &s,
            snail_boss,
            3,
            Some(0.4),
            Some(0.75),
            Some(0.1),
            &mut rng,
        )
        .expect("snail offer");
        assert_eq!(snail_offer.kind, AmuletKind::Shell);
        assert!(snail_offer.candidate.bonuses.defense_bonus.unwrap_or(0.0) >= 0.11);
        assert_eq!(snail_offer.previous, None);

        let equipped_res = resolve_boss_amulet_drop(&s, &snail_offer, BossAmuletDecision::Equip);
        assert!(equipped_res.equipped);
        s = equipped_res.state;
        assert_eq!(
            s.amulets.as_ref().expect("amulets")[&AmuletKind::Shell].kind,
            AmuletKind::Shell
        );

        let amulet_bonuses = get_amulet_bonuses(catalog, Some(&s));
        assert!(amulet_bonuses.defense_bonus > 0.0);

        // JSON roundtrip preserves amulet tier and defenseBonus
        let json = serde_json::to_string(&s).expect("serialize");
        let roundtrip: GameSaveState = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(
            roundtrip.amulets.as_ref().expect("amulets")[&AmuletKind::Shell].tier,
            snail_offer.candidate.tier
        );
        assert_eq!(
            roundtrip.amulets.as_ref().expect("amulets")[&AmuletKind::Shell]
                .bonuses
                .defense_bonus,
            snail_offer.candidate.bonuses.defense_bonus
        );

        let kb_boss = &catalog.boss_by_id[&BossKind::KingBeetle];
        let kb_first = roll_boss_amulet_drop(
            catalog,
            &s,
            kb_boss,
            2,
            Some(0.2),
            Some(0.6),
            Some(0.1),
            &mut rng,
        )
        .expect("kb first");
        assert_eq!(kb_first.kind, AmuletKind::KingBeetle);
        s = resolve_boss_amulet_drop(&s, &kb_first, BossAmuletDecision::Equip).state;
        let old_rolls = s.amulets.as_ref().expect("amulets")[&AmuletKind::KingBeetle].rolls;

        let kb_second = roll_boss_amulet_drop(
            catalog,
            &s,
            kb_boss,
            2,
            Some(0.8),
            Some(0.3),
            Some(0.1),
            &mut rng,
        )
        .expect("kb second");
        let honey_before = s.honey;
        let kept = resolve_boss_amulet_drop(&s, &kb_second, BossAmuletDecision::KeepOld);
        assert!(!kept.equipped);
        assert_eq!(
            kept.state.amulets.as_ref().expect("amulets")[&AmuletKind::KingBeetle].rolls,
            old_rolls
        );
        assert_eq!(kept.state.honey, honey_before + kept.salvage_honey);
    }

    #[test]
    fn moon_star_stick_bug_format() {
        let catalog = global_catalog().expect("catalog");
        let mut s = make_test_state(1_000);
        s.honey = 50_000.0;
        s = add_inventory_item(catalog, &s, ItemId::MoonCharm, 20);
        let mut rng = ChaCha8Rng::seed_from_u64(9);

        let m1 = forge_or_reroll_moon_amulet(catalog, &s, Some(0.2), Some(0.8), &mut rng);
        assert!(m1.ok);
        let entry = m1.amulet.expect("moon");
        assert_eq!(entry.tier, 1);
        assert!(entry.bonuses.instant_convert_ratio.unwrap_or(0.0) > 0.0);
        let summary = format_amulet_bonuses_summary(&entry.bonuses);
        assert!(summary.contains("вмест."));
        assert!(summary.contains("мгн. мёд"));
        assert_eq!(get_equipped_amulets_count(catalog, Some(&m1.state)), 1);
        assert!(!get_amulet_title(catalog, AmuletKind::Moon).is_empty());
    }
}

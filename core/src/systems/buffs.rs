//! Система стакающихся баффов с индивидуальными таймерами стеков (`src/game/systems/buffs.ts`).

use crate::catalog::GameCatalog;
use crate::types::{ActiveBuffs, BuffHudEntry, BuffId, BuffStackState};

/// Полный упорядоченный список всех 29 баффов (1:1 `BUFF_IDS`).
pub const BUFF_IDS: [BuffId; 29] = [
    BuffId::Haste,
    BuffId::Focus,
    BuffId::Melody,
    BuffId::HoneyMark,
    BuffId::PollenMark,
    BuffId::Inspire,
    BuffId::BlueBoost,
    BuffId::RedBoost,
    BuffId::WhiteBoost,
    BuffId::BerryRed,
    BuffId::BerryBlue,
    BuffId::BerryWhite,
    BuffId::SeedBoost,
    BuffId::StingerAttack,
    BuffId::FieldBoost,
    BuffId::OilBoost,
    BuffId::EnzymesBoost,
    BuffId::RedExtractBoost,
    BuffId::BlueExtractBoost,
    BuffId::GlueBoost,
    BuffId::TropicalBoost,
    BuffId::GumdropsBoost,
    BuffId::CloudBoost,
    BuffId::FestiveBlessing,
    BuffId::SuperSmoothieBoost,
    BuffId::RedDriveBoost,
    BuffId::BlueDriveBoost,
    BuffId::WhiteDriveBoost,
    BuffId::GlitchedDriveBoost,
];

fn resolve_active_expiries(cur: Option<&BuffStackState>, now_sec: f64) -> Vec<f64> {
    let Some(cur) = cur else {
        return Vec::new();
    };
    if let Some(expiries) = &cur.expiries {
        let mut active: Vec<f64> = expiries
            .iter()
            .copied()
            .filter(|&t| t.is_finite() && t > now_sec)
            .collect();
        active.sort_by(|a, b| a.total_cmp(b));
        return active;
    }
    if cur.until > now_sec && cur.stacks > 0 {
        return vec![cur.until; cur.stacks as usize];
    }
    Vec::new()
}

/// Создаёт начальное состояние всех баффов (1:1 `createInitialActiveBuffs`).
pub fn create_initial_active_buffs(catalog: &GameCatalog) -> ActiveBuffs {
    let mut result = ActiveBuffs::new();
    for id in BUFF_IDS {
        if let Some(meta) = catalog.bees.buff_meta.get(&id) {
            result.insert(
                id,
                BuffStackState {
                    stacks: 0,
                    max_stacks: meta.max_stacks,
                    until: 0.0,
                    max_duration: meta.duration_sec,
                    expiries: Some(Vec::new()),
                },
            );
        }
    }
    result
}

/// Применяет стек баффа (1:1 `applyBuffStack`). Если `duration_sec` равен `None`, берётся `BUFF_META[id].durationSec`.
pub fn apply_buff_stack(
    catalog: &GameCatalog,
    buffs: &ActiveBuffs,
    id: BuffId,
    now_sec: f64,
    duration_sec: Option<f64>,
) -> ActiveBuffs {
    let meta = catalog.bees.buff_meta.get(&id);
    let default_duration = meta.map(|m| m.duration_sec).unwrap_or(0.0);
    let default_max_stacks = meta.map(|m| m.max_stacks).unwrap_or(0);
    let resolved_duration = duration_sec.unwrap_or(default_duration);
    let cur = buffs.get(&id).cloned().unwrap_or(BuffStackState {
        stacks: 0,
        max_stacks: default_max_stacks,
        until: 0.0,
        max_duration: default_duration,
        expiries: Some(Vec::new()),
    });

    let active = resolve_active_expiries(Some(&cur), now_sec);
    let add_sec = if resolved_duration.is_nan() {
        0.0
    } else {
        resolved_duration.max(0.0)
    };
    if cur.max_stacks == 0 {
        return buffs.clone();
    }

    // Вдохновение фиксировано ×2; повторный подбор продлевает активную длительность до потолка.
    if id == BuffId::Inspire {
        let base_until = active.last().copied().unwrap_or(now_sec);
        let max_allowed_until = now_sec + add_sec.max(catalog.constants.inspire_max_duration_sec);
        let extended_until = max_allowed_until.min(base_until + add_sec);
        let mut next = buffs.clone();
        next.insert(
            id,
            BuffStackState {
                stacks: 1,
                max_stacks: cur.max_stacks,
                until: extended_until,
                max_duration: cur.max_duration.max(extended_until - now_sec),
                expiries: Some(vec![extended_until]),
            },
        );
        return next;
    }

    let new_expiry = now_sec + add_sec;
    let max_stacks = cur.max_stacks as usize;
    let mut next_expiries = if active.len() >= max_stacks {
        let drop_count = active.len() - max_stacks + 1;
        let mut next_vec = active[drop_count..].to_vec();
        next_vec.push(new_expiry);
        next_vec
    } else {
        let mut next_vec = active;
        next_vec.push(new_expiry);
        next_vec
    };
    next_expiries.sort_by(|a, b| a.total_cmp(b));

    let next_until = next_expiries.last().copied().unwrap_or(0.0);
    let mut next = buffs.clone();
    next.insert(
        id,
        BuffStackState {
            stacks: next_expiries.len() as u32,
            max_stacks: cur.max_stacks,
            until: next_until,
            max_duration: cur.max_duration.max(resolved_duration),
            expiries: Some(next_expiries),
        },
    );
    next
}

/// Возвращает число активных стеков баффа на момент `now_sec` (1:1 `getActiveBuffStacks`).
pub fn get_active_buff_stacks(buffs: Option<&ActiveBuffs>, id: BuffId, now_sec: f64) -> u32 {
    let Some(buffs) = buffs else {
        return 0;
    };
    resolve_active_expiries(buffs.get(&id), now_sec).len() as u32
}

/// Возвращает активные баффы для отображения в HUD (1:1 `getBuffHudEntries`).
pub fn get_buff_hud_entries(
    catalog: &GameCatalog,
    buffs: &ActiveBuffs,
    now_sec: f64,
) -> Vec<BuffHudEntry> {
    let mut list = Vec::new();
    for id in BUFF_IDS {
        let Some(meta) = catalog.bees.buff_meta.get(&id) else {
            continue;
        };
        let state = buffs.get(&id);
        let active_expiries = resolve_active_expiries(state, now_sec);
        if !active_expiries.is_empty() {
            let latest_until = active_expiries[active_expiries.len() - 1];
            let sec = (latest_until - now_sec).max(0.0);
            let state_max_duration = state.map(|s| s.max_duration).unwrap_or(meta.duration_sec);
            let max_sec = meta.duration_sec.max(state_max_duration).max(sec);
            list.push(BuffHudEntry {
                id,
                label: meta.label.clone(),
                short_desc: Some(meta.short_desc.clone()),
                stacks: active_expiries.len() as u32,
                sec,
                max_sec,
                color: meta.color.clone(),
            });
        }
    }
    list
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::global_catalog;
    use crate::math::js_round;
    use crate::types::AbilityKind;

    #[test]
    fn all_9_stacking_buff_tokens_compute_hud_entries_cleanly() {
        // Часть баффов из `src/game/logic.test.ts` L523-534 (`getCritStats`/`getColorPollenBuffMultiplier` проверяются в `SYS-ECONOMY-2`)
        let cat = global_catalog().expect("load embedded catalog");
        let mut buffs = create_initial_active_buffs(cat);
        buffs = apply_buff_stack(cat, &buffs, BuffId::Focus, 10.0, None);
        buffs = apply_buff_stack(cat, &buffs, BuffId::Focus, 11.0, None);
        buffs = apply_buff_stack(cat, &buffs, BuffId::Melody, 11.0, None);
        buffs = apply_buff_stack(cat, &buffs, BuffId::BlueBoost, 11.0, None);
        buffs = apply_buff_stack(cat, &buffs, BuffId::PollenMark, 11.0, None);
        buffs = apply_buff_stack(cat, &buffs, BuffId::Inspire, 11.0, None);

        let entries = get_buff_hud_entries(cat, &buffs, 12.0);
        assert_eq!(entries.len(), 5);
    }

    #[test]
    fn k2_k3_per_stack_buff_timers_expire_individually_and_inspire_extends_duration() {
        // Из `src/game/logic.test.ts` L3172-3197 и L3222-3227
        let cat = global_catalog().expect("load embedded catalog");
        let mut buffs = create_initial_active_buffs(cat);

        // Staggered focus stacks (duration 22s): t=10 -> exp 32, t=20 -> exp 42
        buffs = apply_buff_stack(cat, &buffs, BuffId::Focus, 10.0, Some(22.0));
        buffs = apply_buff_stack(cat, &buffs, BuffId::Focus, 20.0, Some(22.0));
        assert_eq!(get_active_buff_stacks(Some(&buffs), BuffId::Focus, 25.0), 2);
        assert_eq!(get_active_buff_stacks(Some(&buffs), BuffId::Focus, 33.0), 1);
        assert_eq!(get_active_buff_stacks(Some(&buffs), BuffId::Focus, 43.0), 0);

        // Exceeding maxStacks replaces the oldest stack expiry
        for i in 0..12 {
            buffs = apply_buff_stack(cat, &buffs, BuffId::Haste, 100.0 + (i as f64), Some(18.0));
        }
        assert_eq!(get_active_buff_stacks(Some(&buffs), BuffId::Haste, 112.0), 10);
        assert_eq!(
            buffs
                .get(&BuffId::Haste)
                .and_then(|s| s.expiries.as_ref())
                .map(|v| v.len()),
            Some(10)
        );
        assert_eq!(get_active_buff_stacks(Some(&buffs), BuffId::Haste, 121.0), 8);

        // Inspire remains x2 (1 stack) and repeated pickups extend duration up to 30s
        buffs = apply_buff_stack(cat, &buffs, BuffId::Inspire, 200.0, None);
        assert_eq!(get_active_buff_stacks(Some(&buffs), BuffId::Inspire, 201.0), 1);
        assert_eq!(
            buffs.get(&BuffId::Inspire).map(|s| s.until),
            Some(200.0 + cat.constants.inspire_duration_sec)
        );
        for _ in 0..6 {
            buffs = apply_buff_stack(cat, &buffs, BuffId::Inspire, 201.0, None);
        }
        assert_eq!(get_active_buff_stacks(Some(&buffs), BuffId::Inspire, 201.0), 1);
        assert_eq!(
            buffs.get(&BuffId::Inspire).map(|s| s.until),
            Some(201.0 + cat.constants.inspire_max_duration_sec)
        );

        // Haste & Inspire descriptions reflect constants
        let haste_token_desc = &cat
            .bees
            .token_meta
            .get(&AbilityKind::Haste)
            .expect("haste token meta")
            .short_desc;
        assert!(haste_token_desc.contains(&format!(
            "+{}%",
            js_round(cat.constants.haste_player_speed_per_stack * 100.0) as i64
        )));
        assert!(haste_token_desc.contains(&format!(
            "+{}%",
            js_round(cat.constants.haste_player_swing_per_stack * 100.0) as i64
        )));
        assert!(haste_token_desc.contains(&format!(
            "+{}%",
            js_round(cat.constants.haste_bee_bonus_per_stack * 100.0) as i64
        )));

        let inspire_meta = cat
            .bees
            .buff_meta
            .get(&BuffId::Inspire)
            .expect("inspire buff meta");
        assert!(inspire_meta
            .short_desc
            .contains(&format!("×{}", cat.constants.inspire_pollen_mult)));
    }
}

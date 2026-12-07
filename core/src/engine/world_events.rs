//! Контроллер мировых событий и испытаний симуляции
//! (1:1 порт `src/game/engine/WorldEventController.ts` L1–1652):
//! Ростки (Sprouts), Медовый шторм, Жук-палочник, Робо-Челлендж,
//! Метеоритный дождь, Ливень гамдропов и Испытание муравьёв.

use std::f64::consts::PI;

use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};

use crate::catalog::GameCatalog;
use crate::logic::{
    add_direct_honey, add_inventory_item, add_sticker, apply_ant_challenge_rewards,
    apply_sprout_rewards, apply_stick_bug_rewards, buy_robo_run_upgrade, can_start_gumdrop_rain,
    can_start_honeystorm, can_start_meteor_shower, can_start_stick_bug, complete_current_robo_round,
    compute_gumdrop_drop_reward, compute_meteor_drop_reward, compute_sprout_pollen_target,
    compute_sprout_rewards, compute_stick_bug_max_hp, consume_inventory_item,
    finish_robo_challenge_run, get_field, get_field_at, is_field_gate_open,
    is_robo_round_objective_met, pick_sprout_field, record_robo_run_mob_kill,
    record_robo_run_pollen, reroll_robo_run_upgrades, roll_sprout_tier, roll_sticker_drop,
    start_ant_challenge_save, start_gumdrop_rain_save,
    start_honeystorm_save, start_meteor_shower_save, start_next_robo_round,
    start_robo_challenge_run, start_stick_bug_save, BuyRoboUpgradeFailReason, EventStartFailReason,
    StartRoboRunFailReason, StickerDropSource,
};
use crate::math::js_round;
use crate::types::{
    AntMobVariantKind, BuffId, FieldDef, FieldId, GameSaveState, ItemId, RoboMobKind,
    RoboRunPhase, RoboUpgradeId,
};

use super::ctx::{EngineRuntimeContext, SimAbilitySound, SimSound};
use super::entities::{
    ActiveSproutEntity, AntChallengeMobEntity, FloatGroupKey, GumdropDropEntity, HoneyDropEntity,
    MeteorDropEntity, RoboMobEntity, StickBugEntity, StickTotemEntity,
};

const GUMDROP_PALETTE: [&str; 5] = ["#F472B6", "#4ADE80", "#38BDF8", "#FACC15", "#C084FC"];

const STICK_BUG_PREFERRED_FIELDS: [FieldId; 4] = [
    FieldId::Clover,
    FieldId::Pineapple,
    FieldId::Pumpkin,
    FieldId::Sunflower,
];

fn dummy_rng() -> ChaCha8Rng {
    ChaCha8Rng::seed_from_u64(0)
}

fn clamp_unit_rng(raw: f64) -> f64 {
    if raw.is_finite() {
        raw.clamp(0.0, 0.999_999)
    } else {
        0.0
    }
}

fn format_item_drop_summary(
    catalog: &GameCatalog,
    items: &[(ItemId, u32)],
    lang: crate::types::AppLanguage,
) -> String {
    items
        .iter()
        .take(3)
        .map(|(item_id, count)| {
            let short = crate::i18n::item_short_name(catalog, *item_id, lang);
            format!("{short} ×{count}")
        })
        .collect::<Vec<_>>()
        .join(", ")
}

/// Состояние активного испытания муравьёв (`WorldEventController.antChallenge` из TS).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AntChallengeWorldState {
    pub active: bool,
    pub field_id: FieldId,
    pub wave: u32,
    pub score: u32,
    pub remaining_sec: f64,
}

/// Управляет мировыми событиями и испытаниями симуляции.
#[derive(Debug, Clone)]
pub struct WorldEventController {
    pub active_sprout: Option<ActiveSproutEntity>,
    pub honeystorm_remaining_sec: f64,
    pub honey_drops: Vec<HoneyDropEntity>,
    pub meteor_shower_remaining_sec: f64,
    pub meteors: Vec<MeteorDropEntity>,
    pub gumdrop_rain_remaining_sec: f64,
    pub gumdrops: Vec<GumdropDropEntity>,
    pub stick_bug: Option<StickBugEntity>,
    pub stick_totems: Vec<StickTotemEntity>,
    pub robo_mobs: Vec<RoboMobEntity>,
    pub ant_mobs: Vec<AntChallengeMobEntity>,
    pub ant_challenge: Option<AntChallengeWorldState>,

    wild_sprout_timer: f64, // First wild sprout arrives relatively early
    honeystorm_drop_timer: f64,
    meteor_drop_timer: f64,
    gumdrop_drop_timer: f64,
    robo_spawn_timer: f64,
    robo_timer_float: f64,
    robo_round_sync_key: String,
    robo_objective_announced: bool,
}

impl Default for WorldEventController {
    fn default() -> Self {
        Self {
            active_sprout: None,
            honeystorm_remaining_sec: 0.0,
            honey_drops: Vec::new(),
            meteor_shower_remaining_sec: 0.0,
            meteors: Vec::new(),
            gumdrop_rain_remaining_sec: 0.0,
            gumdrops: Vec::new(),
            stick_bug: None,
            stick_totems: Vec::new(),
            robo_mobs: Vec::new(),
            ant_mobs: Vec::new(),
            ant_challenge: None,
            wild_sprout_timer: 36.0,
            honeystorm_drop_timer: 0.0,
            meteor_drop_timer: 0.0,
            gumdrop_drop_timer: 0.0,
            robo_spawn_timer: 0.8,
            robo_timer_float: 0.0,
            robo_round_sync_key: String::new(),
            robo_objective_announced: false,
        }
    }
}

impl WorldEventController {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn clear(&mut self) {
        self.active_sprout = None;
        self.honeystorm_remaining_sec = 0.0;
        self.honey_drops.clear();
        self.meteor_shower_remaining_sec = 0.0;
        self.meteors.clear();
        self.gumdrop_rain_remaining_sec = 0.0;
        self.gumdrops.clear();
        self.stick_bug = None;
        self.stick_totems.clear();
        self.robo_mobs.clear();
        self.ant_mobs.clear();
        self.ant_challenge = None;
        self.wild_sprout_timer = 36.0;
        self.honeystorm_drop_timer = 0.0;
        self.meteor_drop_timer = 0.0;
        self.gumdrop_drop_timer = 0.0;
        self.robo_spawn_timer = 0.8;
        self.robo_timer_float = 0.0;
        self.robo_round_sync_key.clear();
        self.robo_objective_announced = false;
    }

    pub fn plant_magic_bean(
        &mut self,
        target_field: &FieldDef,
        ctx: &mut dyn EngineRuntimeContext,
    ) -> bool {
        let save = ctx.get_save_state().clone();
        let lang = save.resolved_language();
        if !is_field_gate_open(&save, target_field.required_bees) {
            let sub = match lang {
                crate::types::AppLanguage::Ru => format!("Нужно {} пчёл", target_field.required_bees),
                crate::types::AppLanguage::En => format!("{} bees required", target_field.required_bees),
            };
            ctx.show_banner(
                crate::i18n::pick(lang, "Поле закрыто", "Field Locked"),
                Some(&sub),
                "#FBBF24",
                Some(2.0),
            );
            return false;
        }
        if let Some(ref existing) = self.active_sprout {
            let (tier_name, field_short) = {
                let cat = ctx.catalog();
                (
                    crate::i18n::sprout_tier_name(cat, existing.tier_id, lang).to_string(),
                    crate::i18n::field_short_name(cat, existing.field_id, lang).to_string(),
                )
            };
            let sub = match lang {
                crate::types::AppLanguage::Ru => format!("{tier_name} на поле «{field_short}»"),
                crate::types::AppLanguage::En => format!("{tier_name} on {field_short}"),
            };
            ctx.show_banner(
                crate::i18n::pick(lang, "Росток уже растёт!", "Sprout Already Growing!"),
                Some(&sub),
                "#4ADE80",
                Some(2.2),
            );
            return false;
        }

        let mut ok = false;
        ctx.mutate_save_with_env(&mut |cat, _, _, prev| {
            let res = consume_inventory_item(cat, prev, ItemId::MagicBean, 1);
            ok = res.ok;
            res.state
        });
        if !ok {
            ctx.show_banner(
                crate::i18n::pick(lang, "Нет Волшебных бобов!", "No Magic Beans!"),
                Some(crate::i18n::pick(
                    lang,
                    "Купите бобы в Магазине за билеты",
                    "Buy Magic Beans in the Shop with tickets",
                )),
                "#FBBF24",
                Some(2.0),
            );
            return false;
        }

        let pos = ctx.get_player_pos();
        let is_on_field =
            get_field_at(ctx.catalog(), pos.x, pos.y).is_some_and(|f| f.id == target_field.id);
        let sx = if is_on_field {
            pos.x.clamp(
                target_field.cx - target_field.half_w + 46.0,
                target_field.cx + target_field.half_w - 46.0,
            )
        } else {
            target_field.cx
        };
        let sy = if is_on_field {
            pos.y.clamp(
                target_field.cy - target_field.half_h + 46.0,
                target_field.cy + target_field.half_h - 46.0,
            )
        } else {
            target_field.cy
        };

        self.spawn_sprout_on_field(target_field, sx, sy, true, ctx);
        true
    }

    fn spawn_sprout_on_field(
        &mut self,
        field: &FieldDef,
        x: f64,
        y: f64,
        from_magic_bean: bool,
        ctx: &mut dyn EngineRuntimeContext,
    ) {
        let r_tier = ctx.random_f64();
        let mut rng = dummy_rng();
        let lang = ctx.get_save_state().resolved_language();
        let parsed = {
            let cat = ctx.catalog();
            let mult = if from_magic_bean { 1.85 } else { 1.0 };
            let Ok(tier) = roll_sprout_tier(cat, Some(r_tier), mult, &mut rng) else {
                return;
            };
            let Ok(pollen_max) = compute_sprout_pollen_target(cat, field, tier.id) else {
                return;
            };
            (
                tier.id,
                crate::i18n::sprout_tier_name(cat, tier.id, lang).to_string(),
                tier.color.clone(),
                pollen_max,
                cat.events.sprout_lifetime_sec,
            )
        };
        let (tier_id, tier_name, tier_color, pollen_max, lifetime_sec) = parsed;
        let field_short = crate::i18n::field_short_name(ctx.catalog(), field.id, lang).to_string();

        self.active_sprout = Some(ActiveSproutEntity {
            id: ctx.next_id(),
            tier_id,
            field_id: field.id,
            x,
            y,
            pollen_remaining: pollen_max,
            pollen_max,
            remaining_sec: lifetime_sec,
            pulse: 0.0,
            pop_hit: 0.0,
        });
        ctx.play_sound(SimSound::SprinklerPlace);
        ctx.spawn_shockwave(x, y, 130.0, &tier_color);
        ctx.spawn_particles(x, y - 10.0, &tier_color, 12, 140.0);
        let title = match lang {
            crate::types::AppLanguage::Ru => format!("{tier_name} появился!"),
            crate::types::AppLanguage::En => format!("{tier_name} Appeared!"),
        };
        let sub = match lang {
            crate::types::AppLanguage::Ru => format!("{field_short} · Соберите {pollen_max} пыльцы на этом поле"),
            crate::types::AppLanguage::En => format!("{field_short} · Gather {pollen_max} pollen on this field"),
        };
        ctx.show_banner(&title, Some(&sub), &tier_color, Some(2.8));
        ctx.emit_hud_snapshot();
    }

    pub fn on_field_pollen_gathered(
        &mut self,
        field_id: FieldId,
        pollen_amount: f64,
        ctx: &mut dyn EngineRuntimeContext,
    ) {
        if pollen_amount <= 0.0 {
            return;
        }

        if let Some(sprout) = self.active_sprout.as_mut() {
            if sprout.field_id == field_id {
                sprout.pollen_remaining = (sprout.pollen_remaining - pollen_amount).max(0.0);
                sprout.pop_hit = 0.25;
                if sprout.pollen_remaining <= 0.0 {
                    self.pop_active_sprout(ctx);
                }
            }
        }

        let is_robo_round_target = ctx
            .get_save_state()
            .robo_challenge
            .as_ref()
            .and_then(|r| r.active_run.as_ref())
            .is_some_and(|run| {
                run.active && run.phase == RoboRunPhase::Round && run.target_field_id == field_id
            });
        if is_robo_round_target {
            let mut round_ready = false;
            ctx.set_save_state(&mut |prev| {
                let next = record_robo_run_pollen(prev, Some(field_id), pollen_amount);
                round_ready = is_robo_round_objective_met(
                    next.robo_challenge
                        .as_ref()
                        .and_then(|r| r.active_run.as_ref()),
                );
                next
            });
            if round_ready && !self.robo_objective_announced {
                self.robo_objective_announced = true;
                let lang = ctx.get_save_state().resolved_language();
                ctx.play_sound(SimSound::Success);
                ctx.show_banner(
                    crate::i18n::pick(lang, "Цели раунда выполнены!", "Round Objectives Complete!"),
                    Some(crate::i18n::pick(
                        lang,
                        "Нажмите «Завершить раунд» в панели справа",
                        "Click \"Complete Round\" in the right panel",
                    )),
                    "#4ADE80",
                    Some(3.0),
                );
                ctx.emit_hud_snapshot();
            }
        }
    }

    fn pop_active_sprout(&mut self, ctx: &mut dyn EngineRuntimeContext) {
        let Some(sprout) = self.active_sprout.take() else {
            return;
        };

        let r_rewards = ctx.random_f64();
        let r_stk1 = ctx.random_f64();
        let r_stk2 = ctx.random_f64();
        let mut rng = dummy_rng();

        let lang = ctx.get_save_state().resolved_language();
        let (interval_sec, tier_name, tier_color, rewards, dropped_sticker, drops_text) = {
            let cat = ctx.catalog();
            let Ok(field) = get_field(cat, sprout.field_id) else {
                return;
            };
            let Some(tier) = cat
                .sprout_tier_by_id
                .get(&sprout.tier_id)
                .or_else(|| cat.events.sprout_tiers.first())
            else {
                return;
            };
            let Ok(rewards) =
                compute_sprout_rewards(cat, sprout.tier_id, field, Some(r_rewards), &mut rng)
            else {
                return;
            };
            let dropped_sticker =
                roll_sticker_drop(cat, StickerDropSource::Sprout, r_stk1, r_stk2).cloned();
            let item_pairs: Vec<(ItemId, u32)> =
                rewards.items.iter().map(|d| (d.item_id, d.count)).collect();
            let drops_text = format_item_drop_summary(cat, &item_pairs, lang);
            (
                cat.events.sprout_spawn_interval_sec,
                crate::i18n::sprout_tier_name(cat, tier.id, lang).to_string(),
                tier.color.clone(),
                rewards,
                dropped_sticker,
                drops_text,
            )
        };
        self.wild_sprout_timer = interval_sec;

        let now_ms = ctx.now_ms();
        ctx.mutate_save_with_env(&mut |cat, _, _, prev| {
            let mut next = apply_sprout_rewards(cat, prev, &rewards, now_ms);
            if let Some(ref stk) = dropped_sticker {
                next = add_sticker(cat, &next, stk.id, 1);
            }
            next
        });

        ctx.play_sound(SimSound::QuestComplete);
        ctx.add_trauma(0.32);
        ctx.spawn_shockwave(sprout.x, sprout.y, 200.0, &tier_color);
        ctx.spawn_particles(sprout.x, sprout.y - 12.0, &tier_color, 20, 190.0);
        ctx.spawn_honey_orb_to_counter(sprout.x, sprout.y - 14.0);
        let crit_sprout = match lang {
            crate::types::AppLanguage::Ru => format!("{tier_name}! +{} мёда", rewards.honey),
            crate::types::AppLanguage::En => format!("{tier_name}! +{} honey", rewards.honey),
        };
        ctx.spawn_crit_text(sprout.x, sprout.y - 42.0, &crit_sprout, &tier_color);
        if let Some(ref stk) = dropped_sticker {
            let st_name = crate::i18n::sticker_name(ctx.catalog(), stk.id, lang);
            let crit_st = match lang {
                crate::types::AppLanguage::Ru => format!("Стикер: {st_name}!"),
                crate::types::AppLanguage::En => format!("Sticker: {st_name}!"),
            };
            ctx.spawn_crit_text(sprout.x, sprout.y - 68.0, &crit_st, &stk.color);
        }

        // Scatter a few bonus golden honey droplets right around the popped sprout
        for i in 0..4 {
            let ang = ((i as f64) / 4.0) * PI * 2.0 + ctx.random_f64() * 0.6;
            let dist = 36.0 + ctx.random_f64() * 44.0;
            let pulse = ctx.random_f64() * PI * 2.0;
            let id = ctx.next_id();
            self.honey_drops.push(HoneyDropEntity {
                id,
                x: sprout.x + ang.cos() * dist,
                y: sprout.y + ang.sin() * dist,
                fall_progress: 0.25,
                life: 12.0,
                max_life: 12.0,
                pulse,
            });
        }

        let sticker_note = dropped_sticker
            .as_ref()
            .map(|s| {
                let st_name = crate::i18n::sticker_name(ctx.catalog(), s.id, lang);
                match lang {
                    crate::types::AppLanguage::Ru => format!(" · Стикер «{st_name}»"),
                    crate::types::AppLanguage::En => format!(" · Sticker \"{st_name}\""),
                }
            })
            .unwrap_or_default();
        let banner_title = match lang {
            crate::types::AppLanguage::Ru => format!("{tier_name} созрел!"),
            crate::types::AppLanguage::En => format!("{tier_name} Popped!"),
        };
        let banner_sub = match lang {
            crate::types::AppLanguage::Ru => format!(
                "+{} мёда · +{} угощ. · +{} бил. · {drops_text}{sticker_note}",
                rewards.honey, rewards.treats, rewards.tickets
            ),
            crate::types::AppLanguage::En => format!(
                "+{} honey · +{} treats · +{} tkt · {drops_text}{sticker_note}",
                rewards.honey, rewards.treats, rewards.tickets
            ),
        };
        ctx.show_banner(&banner_title, Some(&banner_sub), &tier_color, Some(3.4));
        ctx.emit_hud_snapshot();
    }

    pub fn start_honeystorm(&mut self, ctx: &mut dyn EngineRuntimeContext) -> bool {
        let now_ms = ctx.now_ms();
        let lang = ctx.get_save_state().resolved_language();
        let check = can_start_honeystorm(ctx.catalog(), ctx.get_save_state(), now_ms);
        if !check.ok {
            if check.reason == Some(EventStartFailReason::NeedBees) {
                ctx.show_banner(
                    crate::i18n::pick(lang, "Мало пчёл для шторма!", "Not Enough Bees for Storm!"),
                    Some(crate::i18n::pick(
                        lang,
                        "Откройте 5 пчёл для вызова Медового шторма",
                        "Unlock 5 bees to summon Honeystorm",
                    )),
                    "#FBBF24",
                    Some(2.2),
                );
            } else {
                let sub = match lang {
                    crate::types::AppLanguage::Ru => format!("Подождите ещё {} сек.", check.remaining_sec),
                    crate::types::AppLanguage::En => format!("Wait {}s more", check.remaining_sec),
                };
                ctx.show_banner(
                    crate::i18n::pick(lang, "Шторм заряжается", "Storm Recharging"),
                    Some(&sub),
                    "#FBBF24",
                    Some(2.0),
                );
            }
            return false;
        }

        let mut started = false;
        ctx.mutate_save_with_env(&mut |cat, _, _, prev| {
            let res = start_honeystorm_save(cat, prev, now_ms);
            started = res.ok;
            res.state
        });
        if !started {
            return false;
        }

        self.honeystorm_remaining_sec = ctx.catalog().events.honeystorm_duration_sec;
        self.honeystorm_drop_timer = 0.1;
        ctx.play_sound(SimSound::QuestComplete);
        let pos = ctx.get_player_pos();
        ctx.spawn_shockwave(pos.x, pos.y, 240.0, "#FACC15");
        ctx.show_banner(
            crate::i18n::pick(lang, "Медовый шторм начался!", "Honeystorm Started!"),
            Some(crate::i18n::pick(
                lang,
                "Собирайте золотые капли мёда и бонусные предметы",
                "Collect golden honey drops and bonus items",
            )),
            "#FACC15",
            Some(3.0),
        );
        ctx.emit_hud_snapshot();
        true
    }

    pub fn start_stick_bug(&mut self, ctx: &mut dyn EngineRuntimeContext) -> bool {
        let now_ms = ctx.now_ms();
        let lang = ctx.get_save_state().resolved_language();
        let check = can_start_stick_bug(ctx.catalog(), ctx.get_save_state(), now_ms);
        if !check.ok {
            if check.reason == Some(EventStartFailReason::NeedBees) {
                ctx.show_banner(
                    crate::i18n::pick(lang, "Нужно 10 пчёл!", "10 Bees Required!"),
                    Some(crate::i18n::pick(
                        lang,
                        "Испытание Палочника открывается при 10 пчёлах",
                        "Stick Bug Challenge unlocks at 10 bees",
                    )),
                    "#84CC16",
                    Some(2.2),
                );
            } else {
                let sub = match lang {
                    crate::types::AppLanguage::Ru => format!("Вызов будет готов через {} сек.", check.remaining_sec),
                    crate::types::AppLanguage::En => format!("Ready in {}s", check.remaining_sec),
                };
                ctx.show_banner(
                    crate::i18n::pick(lang, "Палочник отдыхает", "Stick Bug Resting"),
                    Some(&sub),
                    "#FBBF24",
                    Some(2.0),
                );
            }
            return false;
        }

        if let Some(ref active_bug) = self.stick_bug {
            if active_bug.active {
                let field_short = crate::i18n::field_short_name(ctx.catalog(), active_bug.field_id, lang);
                let sub = match lang {
                    crate::types::AppLanguage::Ru => format!("Палочник на поле «{field_short}»"),
                    crate::types::AppLanguage::En => format!("Stick Bug on {field_short}"),
                };
                ctx.show_banner(
                    crate::i18n::pick(lang, "Испытание уже идёт!", "Challenge Already Active!"),
                    Some(&sub),
                    "#84CC16",
                    Some(2.0),
                );
                return false;
            }
        }

        let mut started = false;
        ctx.mutate_save_with_env(&mut |cat, _, _, prev| {
            let res = start_stick_bug_save(cat, prev, now_ms);
            started = res.ok;
            res.state
        });
        if !started {
            return false;
        }

        let save = ctx.get_save_state().clone();
        let Some(field) = self.pick_stick_bug_field(&save, None, ctx) else {
            return false;
        };
        let (max_hp, duration_sec, relocate_sec) = {
            let cat = ctx.catalog();
            (
                compute_stick_bug_max_hp(cat, save.bees.len()),
                cat.events.stick_bug_duration_sec,
                cat.events.stick_bug_relocate_interval_sec,
            )
        };
        self.stick_bug = Some(StickBugEntity {
            active: true,
            field_id: field.id,
            x: field.cx,
            y: field.cy,
            target_x: field.cx,
            target_y: field.cy,
            hp: max_hp,
            max_hp,
            total_damage: 0.0,
            remaining_sec: duration_sec,
            relocate_timer: relocate_sec,
            move_timer: 1.5,
            attack_timer: 3.4,
            hit_flash: 0.0,
            wave: 1,
        });
        self.spawn_totems_on_field(&field, max_hp, ctx);

        ctx.play_sound(SimSound::GateOpen);
        ctx.spawn_shockwave(field.cx, field.cy, 180.0, "#84CC16");
        let field_short = crate::i18n::field_short_name(ctx.catalog(), field.id, lang);
        let sub = match lang {
            crate::types::AppLanguage::Ru => format!("Найдите Жука-палочника на поле «{field_short}»!"),
            crate::types::AppLanguage::En => format!("Find Stick Bug on {field_short}!"),
        };
        ctx.show_banner(
            crate::i18n::pick(lang, "Испытание Палочника!", "Stick Bug Challenge!"),
            Some(&sub),
            "#84CC16",
            Some(3.2),
        );
        ctx.emit_hud_snapshot();
        true
    }

    fn pick_stick_bug_field(
        &self,
        save: &GameSaveState,
        exclude_id: Option<FieldId>,
        ctx: &mut dyn EngineRuntimeContext,
    ) -> Option<FieldDef> {
        let r = clamp_unit_rng(ctx.random_f64());
        let cat = ctx.catalog();
        let unlocked: Vec<&FieldDef> = cat
            .world
            .fields
            .iter()
            .filter(|f| is_field_gate_open(save, f.required_bees))
            .collect();
        let filtered: Vec<&FieldDef> = unlocked
            .iter()
            .copied()
            .filter(|f| Some(f.id) != exclude_id)
            .collect();
        let pool = if filtered.is_empty() {
            unlocked
        } else {
            filtered
        };
        let preferred: Vec<&FieldDef> = pool
            .iter()
            .copied()
            .filter(|f| STICK_BUG_PREFERRED_FIELDS.contains(&f.id))
            .collect();
        let final_pool = if preferred.is_empty() { pool } else { preferred };
        if final_pool.is_empty() {
            return cat.world.fields.first().cloned();
        }
        let idx = ((r * (final_pool.len() as f64)).floor() as usize).min(final_pool.len() - 1);
        final_pool.get(idx).copied().cloned()
    }

    fn spawn_totems_on_field(
        &mut self,
        field: &FieldDef,
        bug_max_hp: f64,
        ctx: &mut dyn EngineRuntimeContext,
    ) {
        self.stick_totems.clear();
        let totem_hp = 180.0_f64.max(js_round(bug_max_hp * 0.2));
        let offsets = [(-155.0_f64, -85.0_f64), (155.0_f64, 85.0_f64)];
        for (dx, dy) in offsets {
            let id = ctx.next_id();
            let pulse = ctx.random_f64() * PI * 2.0;
            self.stick_totems.push(StickTotemEntity {
                id,
                field_id: field.id,
                x: (field.cx + dx).clamp(field.cx - field.half_w + 34.0, field.cx + field.half_w - 34.0),
                y: (field.cy + dy).clamp(field.cy - field.half_h + 34.0, field.cy + field.half_h - 34.0),
                hp: totem_hp,
                max_hp: totem_hp,
                hit_flash: 0.0,
                pulse,
            });
        }
    }

    pub fn damage_stick_totem_by_id(
        &mut self,
        totem_id: u64,
        dmg: f64,
        ctx: &mut dyn EngineRuntimeContext,
    ) -> bool {
        if !self.stick_bug.as_ref().is_some_and(|b| b.active) {
            return false;
        }
        let Some(idx) = self
            .stick_totems
            .iter()
            .position(|t| t.id == totem_id && t.hp > 0.0)
        else {
            return false;
        };

        let (tx, ty, broken) = {
            let totem = &mut self.stick_totems[idx];
            totem.hp = (totem.hp - dmg).max(0.0);
            totem.hit_flash = 0.16;
            (totem.x, totem.y, totem.hp <= 0.0)
        };
        if let Some(bug) = self.stick_bug.as_mut() {
            bug.total_damage += js_round(dmg);
        }
        ctx.spawn_particles(tx, ty - 12.0, "#84CC16", 3, 95.0);
        if broken {
            let lang = ctx.get_save_state().resolved_language();
            self.stick_totems.retain(|t| t.id != totem_id);
            if let Some(bug) = self.stick_bug.as_mut() {
                bug.total_damage += 140.0;
            }
            ctx.play_sound(SimSound::Success);
            ctx.spawn_shockwave(tx, ty, 90.0, "#A3E635");
            ctx.spawn_crit_text(
                tx,
                ty - 34.0,
                crate::i18n::pick(lang, "Тотем сломан! +140", "Totem Broken! +140"),
                "#BEF264",
            );
            ctx.set_save_state(&mut |prev| add_direct_honey(prev, 75.0));
        }
        true
    }

    pub fn damage_stick_bug(&mut self, dmg: f64, ctx: &mut dyn EngineRuntimeContext) -> bool {
        let has_shield = self.stick_totems.iter().any(|t| t.hp > 0.0);
        let (bx, by, field_id, defeated, wave) = {
            let Some(bug) = self.stick_bug.as_mut() else {
                return false;
            };
            if !bug.active {
                return false;
            }
            let effective_dmg = 1.0_f64.max(dmg * if has_shield { 0.5 } else { 1.0 });
            bug.hp -= effective_dmg;
            bug.total_damage += js_round(effective_dmg);
            bug.hit_flash = 0.16;
            (bug.x, bug.y, bug.field_id, bug.hp <= 0.0, bug.wave)
        };
        ctx.spawn_particles(bx, by - 18.0, "#BEF264", 3, 110.0);

        if defeated {
            let lang = ctx.get_save_state().resolved_language();
            let next_wave = wave + 1;
            let bee_count = ctx.get_save_state().bees.len();
            let base_max_hp = compute_stick_bug_max_hp(ctx.catalog(), bee_count);
            let new_max_hp = js_round(base_max_hp * (1.0 + ((next_wave - 1) as f64) * 0.45));
            let cur_field = get_field(ctx.catalog(), field_id).ok().cloned();
            if let Some(bug) = self.stick_bug.as_mut() {
                bug.wave = next_wave;
                bug.total_damage += 300.0;
                bug.max_hp = new_max_hp;
                bug.hp = new_max_hp;
            }
            ctx.play_sound(SimSound::QuestComplete);
            ctx.spawn_shockwave(bx, by, 150.0, "#BEF264");
            let wave_label = match lang {
                crate::types::AppLanguage::Ru => format!("ВОЛНА {next_wave}! +300 очков"),
                crate::types::AppLanguage::En => format!("WAVE {next_wave}! +300 pts"),
            };
            ctx.spawn_crit_text(bx, by - 46.0, &wave_label, "#FACC15");
            if let Some(field) = cur_field {
                self.spawn_totems_on_field(&field, new_max_hp, ctx);
            }
        }
        true
    }

    pub fn damage_stick_target(
        &mut self,
        x: f64,
        y: f64,
        range: f64,
        dmg: f64,
        ctx: &mut dyn EngineRuntimeContext,
    ) -> bool {
        let Some(ref bug) = self.stick_bug else {
            return false;
        };
        if !bug.active {
            return false;
        }
        let bug_x = bug.x;
        let bug_y = bug.y;

        for i in (0..self.stick_totems.len()).rev() {
            let totem = &self.stick_totems[i];
            if totem.hp <= 0.0 {
                continue;
            }
            if (totem.x - x).hypot(totem.y - y) <= range + 16.0 {
                let totem_id = totem.id;
                return self.damage_stick_totem_by_id(totem_id, dmg, ctx);
            }
        }

        if (bug_x - x).hypot(bug_y - y) <= range + 28.0 {
            return self.damage_stick_bug(dmg, ctx);
        }
        false
    }

    pub fn update(&mut self, dt: f64, save: &GameSaveState, ctx: &mut dyn EngineRuntimeContext) {
        let pos = ctx.get_player_pos();
        let active_field = ctx.get_active_field(save).ok();

        // 1. Wild Sprout spawning & countdown
        if let Some(sprout) = self.active_sprout.as_mut() {
            sprout.pulse += dt * 4.2;
            sprout.pop_hit = (sprout.pop_hit - dt).max(0.0);
            sprout.remaining_sec -= dt;
            if sprout.remaining_sec <= 0.0 {
                let lang = save.resolved_language();
                let field_id = sprout.field_id;
                self.active_sprout = None;
                let (interval_sec, expired_short_name) = {
                    let cat = ctx.catalog();
                    (
                        cat.events.sprout_spawn_interval_sec,
                        cat.field_by_id
                            .get(&field_id)
                            .map(|_| crate::i18n::field_short_name(cat, field_id, lang).to_string()),
                    )
                };
                self.wild_sprout_timer = interval_sec;
                if let Some(short_name) = expired_short_name {
                    let sub = match lang {
                        crate::types::AppLanguage::Ru => format!("Поле «{short_name}» ждёт следующий росток"),
                        crate::types::AppLanguage::En => format!("{short_name} awaits the next sprout"),
                    };
                    ctx.show_banner(
                        crate::i18n::pick(lang, "Росток завял", "Sprout Withered"),
                        Some(&sub),
                        "#94A3B8",
                        Some(2.0),
                    );
                }
            }
        } else {
            self.wild_sprout_timer -= dt;
            if self.wild_sprout_timer <= 0.0 {
                let r_field = ctx.random_f64();
                let r_x = ctx.random_f64();
                let r_y = ctx.random_f64();
                let mut rng = dummy_rng();
                if let Ok(field) =
                    pick_sprout_field(ctx.catalog(), save, Some(r_field), &mut rng).cloned()
                {
                    let fx = field.cx + (r_x - 0.5) * 40.0_f64.max(field.half_w * 0.9);
                    let fy = field.cy + (r_y - 0.5) * 40.0_f64.max(field.half_h * 0.9);
                    self.spawn_sprout_on_field(&field, fx, fy, false, ctx);
                }
            }
        }

        // 2. Honey Storm rain
        if self.honeystorm_remaining_sec > 0.0 {
            self.honeystorm_remaining_sec = (self.honeystorm_remaining_sec - dt).max(0.0);
            self.honeystorm_drop_timer -= dt;
            if self.honeystorm_drop_timer <= 0.0 {
                self.honeystorm_drop_timer = ctx.catalog().events.honeystorm_drop_interval_sec;
                for _ in 0..2 {
                    let ang = ctx.random_f64() * PI * 2.0;
                    let dist = 70.0 + ctx.random_f64() * 275.0;
                    let pulse = ctx.random_f64() * PI * 2.0;
                    let id = ctx.next_id();
                    self.honey_drops.push(HoneyDropEntity {
                        id,
                        x: pos.x + ang.cos() * dist,
                        y: pos.y + ang.sin() * dist,
                        fall_progress: 0.0,
                        life: 11.0,
                        max_life: 11.0,
                        pulse,
                    });
                }
            }
            if self.honeystorm_remaining_sec <= 0.0 {
                let lang = save.resolved_language();
                ctx.show_banner(
                    crate::i18n::pick(lang, "Медовый шторм стих", "Honeystorm Subsided"),
                    Some(crate::i18n::pick(
                        lang,
                        "Соберите оставшиеся золотые капли!",
                        "Collect the remaining golden honey drops!",
                    )),
                    "#FDE047",
                    Some(2.0),
                );
            }
        }

        // 3. Honey Drops update & pickup
        for i in (0..self.honey_drops.len()).rev() {
            let (drop_dead, should_collect) = {
                let drop = &mut self.honey_drops[i];
                drop.pulse += dt * 5.0;
                if drop.fall_progress < 1.0 {
                    drop.fall_progress = (drop.fall_progress + dt * 2.2).min(1.0);
                } else {
                    drop.life -= dt;
                }
                if drop.life <= 0.0 {
                    (true, false)
                } else {
                    let near = drop.fall_progress >= 0.75
                        && (drop.x - pos.x).hypot(drop.y - pos.y) <= 52.0;
                    (false, near)
                }
            };
            if drop_dead {
                self.honey_drops.remove(i);
                continue;
            }
            if should_collect {
                let drop = self.honey_drops.remove(i);
                if let Some(ref af) = active_field {
                    self.collect_honey_drop(&drop, save, af, ctx);
                }
            }
        }

        // 4. Stick Bug Challenge update
        if self.stick_bug.as_ref().is_some_and(|b| b.active) {
            let (timed_out, should_relocate, prev_field_id, bug_max_hp) = {
                let bug = self.stick_bug.as_mut().unwrap();
                bug.remaining_sec -= dt;
                bug.hit_flash = (bug.hit_flash - dt).max(0.0);
                bug.relocate_timer -= dt;
                bug.move_timer -= dt;
                (
                    bug.remaining_sec <= 0.0,
                    bug.relocate_timer <= 0.0,
                    bug.field_id,
                    bug.max_hp,
                )
            };

            for totem in &mut self.stick_totems {
                totem.pulse += dt * 4.0;
                totem.hit_flash = (totem.hit_flash - dt).max(0.0);
            }

            if timed_out {
                self.finish_stick_bug_challenge(ctx);
                return;
            }

            if should_relocate {
                let relocate_interval = ctx.catalog().events.stick_bug_relocate_interval_sec;
                if let Some(next_field) =
                    self.pick_stick_bug_field(save, Some(prev_field_id), ctx)
                {
                    if let Some(bug) = self.stick_bug.as_mut() {
                        bug.relocate_timer = relocate_interval;
                        bug.field_id = next_field.id;
                        bug.x = next_field.cx;
                        bug.y = next_field.cy;
                        bug.target_x = next_field.cx;
                        bug.target_y = next_field.cy;
                    }
                    if self.stick_totems.is_empty() {
                        self.spawn_totems_on_field(&next_field, bug_max_hp, ctx);
                    } else {
                        for i in 0..self.stick_totems.len() {
                            let rx = ctx.random_f64();
                            let ry = ctx.random_f64();
                            let t = &mut self.stick_totems[i];
                            t.field_id = next_field.id;
                            t.x = next_field.cx + (rx - 0.5) * 140.0;
                            t.y = next_field.cy + (ry - 0.5) * 90.0;
                        }
                    }
                    ctx.spawn_shockwave(next_field.cx, next_field.cy, 130.0, "#84CC16");
                    let lang = save.resolved_language();
                    let next_short = crate::i18n::field_short_name(ctx.catalog(), next_field.id, lang);
                    let sub = match lang {
                        crate::types::AppLanguage::Ru => format!("Ищите его на поле «{next_short}»"),
                        crate::types::AppLanguage::En => format!("Find it on {next_short}"),
                    };
                    ctx.show_banner(
                        crate::i18n::pick(lang, "Палочник перепрыгнул!", "Stick Bug Relocated!"),
                        Some(&sub),
                        "#BEF264",
                        Some(2.4),
                    );
                }
            }

            let (cur_field_id, need_new_move_target) = {
                let bug = self.stick_bug.as_ref().unwrap();
                (bug.field_id, bug.move_timer <= 0.0)
            };
            let cur_field = get_field(ctx.catalog(), cur_field_id).ok().cloned();
            if need_new_move_target {
                let r_timer = ctx.random_f64();
                let r_x = ctx.random_f64();
                let r_y = ctx.random_f64();
                if let (Some(bug), Some(cf)) = (self.stick_bug.as_mut(), cur_field.as_ref()) {
                    bug.move_timer = 1.6 + r_timer * 1.1;
                    bug.target_x = cf.cx + (r_x - 0.5) * 40.0_f64.max(cf.half_w * 1.1);
                    bug.target_y = cf.cy + (r_y - 0.5) * 40.0_f64.max(cf.half_h * 1.1);
                }
            }
            if let Some(bug) = self.stick_bug.as_mut() {
                let dx = bug.target_x - bug.x;
                let dy = bug.target_y - bug.y;
                let dist = dx.hypot(dy);
                if dist > 4.0 {
                    let step = dist.min(125.0 * dt);
                    bug.x += (dx / dist) * step;
                    bug.y += (dy / dist) * step;
                }
            }
        }

        // 5. Robo Bear Challenge update
        self.update_robo_challenge(dt, save, ctx);

        // 6. Mythic Meteor Shower update
        self.update_meteor_shower(dt, save, ctx);

        // 7. Gumdrop Rain update
        self.update_gumdrop_rain(dt, save, ctx);

        // 8. Ant Challenge waves update
        self.update_ant_challenge(dt, save, ctx);
    }

    fn pick_robo_mob_kind(round: u32, r: f64) -> RoboMobKind {
        if round >= 5 && r < 0.22 {
            return RoboMobKind::MegaMechsquito;
        }
        if round >= 4 && r < 0.34 {
            return RoboMobKind::GoldenCogmower;
        }
        if round >= 2 && r < 0.62 {
            return RoboMobKind::Cogmower;
        }
        RoboMobKind::Mechsquito
    }

    fn update_robo_challenge(
        &mut self,
        dt: f64,
        save: &GameSaveState,
        ctx: &mut dyn EngineRuntimeContext,
    ) {
        let Some(run) = save
            .robo_challenge
            .as_ref()
            .and_then(|r| r.active_run.as_ref())
        else {
            if !self.robo_mobs.is_empty() {
                self.robo_mobs.clear();
            }
            return;
        };
        if !run.active || run.phase != RoboRunPhase::Round {
            if !self.robo_mobs.is_empty() {
                self.robo_mobs.clear();
            }
            return;
        }

        let key = format!("{}:{}", run.round, run.max_round_sec);
        if self.robo_round_sync_key != key {
            self.robo_round_sync_key = key;
            self.robo_timer_float = run.remaining_sec;
            self.robo_spawn_timer = 0.5;
            self.robo_objective_announced = false;
        }

        self.robo_timer_float -= dt;
        let ceil_sec = 0.0_f64.max(self.robo_timer_float.ceil());
        if self.robo_timer_float <= 0.0 {
            if is_robo_round_objective_met(Some(run)) {
                self.complete_robo_round(ctx);
                return;
            }
            let mut round_reached = 0_u32;
            let mut cogs_in_run = 0_u64;
            ctx.set_save_state(&mut |prev| {
                let res = finish_robo_challenge_run(prev);
                round_reached = res.round_reached;
                cogs_in_run = res.cogs_in_run;
                res.state
            });
            self.robo_mobs.clear();
            self.robo_round_sync_key.clear();
            self.robo_objective_announced = false;
            let lang = save.resolved_language();
            ctx.play_sound(SimSound::Hurt);
            let sub = match lang {
                crate::types::AppLanguage::Ru => format!(
                    "Пройдено раундов: {round_reached} · Набрано {cogs_in_run} шестерёнок"
                ),
                crate::types::AppLanguage::En => format!(
                    "Rounds cleared: {round_reached} · {cogs_in_run} Cogs earned"
                ),
            };
            ctx.show_banner(
                crate::i18n::pick(
                    lang,
                    "Время Робо-Челленджа вышло!",
                    "Robo Challenge Time's Up!",
                ),
                Some(&sub),
                "#F87171",
                Some(3.4),
            );
            ctx.emit_hud_snapshot();
            return;
        }

        if (ceil_sec - run.remaining_sec).abs() > f64::EPSILON {
            ctx.set_save_state(&mut |prev| {
                let mut next = prev.clone();
                if let Some(ref mut robo) = next.robo_challenge {
                    if let Some(ref mut active_run) = robo.active_run {
                        if active_run.active && active_run.phase == RoboRunPhase::Round {
                            active_run.remaining_sec = ceil_sec;
                        }
                    }
                }
                next
            });
        }

        let Ok(target_field) = get_field(ctx.catalog(), run.target_field_id).cloned() else {
            return;
        };
        let mobs_needed = run.target_mobs.saturating_sub(run.mobs_defeated);
        let desired_alive = mobs_needed.min(3) as usize;
        self.robo_spawn_timer -= dt;
        if self.robo_mobs.len() < desired_alive && self.robo_spawn_timer <= 0.0 {
            self.robo_spawn_timer = 1.6;
            let r_kind = ctx.random_f64();
            let r_x = ctx.random_f64();
            let r_y = ctx.random_f64();
            let r_bob = ctx.random_f64();
            let kind = Self::pick_robo_mob_kind(run.round, r_kind);
            if let Some(def) = ctx.catalog().robo.robo_mobs.get(&kind).cloned() {
                let max_hp = js_round(def.base_hp * (1.0 + ((run.round - 1) as f64) * 0.28));
                let sx = target_field.cx + (r_x - 0.5) * 60.0_f64.max(target_field.half_w * 1.15);
                let sy = target_field.cy + (r_y - 0.5) * 60.0_f64.max(target_field.half_h * 1.15);
                let id = ctx.next_id();
                self.robo_mobs.push(RoboMobEntity {
                    id,
                    kind,
                    field_id: target_field.id,
                    x: sx,
                    y: sy,
                    hp: max_hp,
                    max_hp,
                    attack_timer: 0.7,
                    hit_flash: 0.0,
                    bob_phase: r_bob * PI * 2.0,
                });
                ctx.spawn_shockwave(sx, sy, 68.0, &def.accent_color);
            }
        }

        let pos = ctx.get_player_pos();
        for i in 0..self.robo_mobs.len() {
            if self.robo_mobs[i].hp <= 0.0 {
                continue;
            }
            let kind = self.robo_mobs[i].kind;
            let Some(def) = ctx.catalog().robo.robo_mobs.get(&kind).cloned() else {
                continue;
            };
            let mut attack_damage: Option<(f64, String)> = None;
            {
                let mob = &mut self.robo_mobs[i];
                mob.bob_phase += dt * 5.2;
                mob.hit_flash = (mob.hit_flash - dt).max(0.0);
                mob.attack_timer = (mob.attack_timer - dt).max(0.0);

                let dx = pos.x - mob.x;
                let dy = pos.y - mob.y;
                let dist = dx.hypot(dy);
                if dist <= def.aggro_radius {
                    if dist > 28.0 {
                        let step = dist.min(def.speed * dt);
                        mob.x += (dx / dist) * step;
                        mob.y += (dy / dist) * step;
                    }
                    let is_ground_saw = matches!(
                        kind,
                        RoboMobKind::Cogmower | RoboMobKind::GoldenCogmower
                    );
                    if dist <= 38.0
                        && mob.attack_timer <= 0.0
                        && (!is_ground_saw || ctx.get_player_altitude() < 36.0)
                    {
                        mob.attack_timer = def.attack_cooldown;
                        attack_damage = Some((
                            def.damage,
                            crate::i18n::robo_mob_name(
                                ctx.catalog(),
                                kind,
                                save.resolved_language(),
                            )
                            .to_string(),
                        ));
                    }
                } else {
                    let hdx = target_field.cx - mob.x;
                    let hdy = target_field.cy - mob.y;
                    let h_dist = hdx.hypot(hdy);
                    if h_dist > 24.0 {
                        let step = h_dist.min(def.speed * 0.65 * dt);
                        mob.x += (hdx / h_dist) * step;
                        mob.y += (hdy / h_dist) * step;
                    }
                }
            }
            if let Some((dmg, name)) = attack_damage {
                ctx.damage_player(dmg, &name);
            }
        }
    }

    pub fn damage_robo_mob_by_id(
        &mut self,
        mob_id: u64,
        dmg: f64,
        ctx: &mut dyn EngineRuntimeContext,
    ) {
        let Some(idx) = self
            .robo_mobs
            .iter()
            .position(|m| m.id == mob_id && m.hp > 0.0)
        else {
            return;
        };
        let kind = self.robo_mobs[idx].kind;
        let Some(def) = ctx.catalog().robo.robo_mobs.get(&kind).cloned() else {
            return;
        };
        let (mx, my, alive) = {
            let mob = &mut self.robo_mobs[idx];
            mob.hp = (mob.hp - dmg).max(0.0);
            mob.hit_flash = 0.16;
            (mob.x, mob.y, mob.hp > 0.0)
        };
        if alive {
            ctx.play_sound(SimSound::Hit);
        }
        ctx.spawn_particles(mx, my - 10.0, &def.accent_color, 3, 120.0);

        if !alive {
            self.robo_mobs.retain(|m| m.id != mob_id);
            let r_stk_chance = ctx.random_f64();
            let r_stk_pick = ctx.random_f64();
            let dropped_sticker = roll_sticker_drop(
                ctx.catalog(),
                StickerDropSource::Robo,
                if r_stk_chance < def.sticker_chance {
                    0.0
                } else {
                    1.0
                },
                r_stk_pick,
            )
            .cloned();

            let mut cogs_awarded = 0_u64;
            let mut round_ready = false;
            ctx.mutate_save_with_env(&mut |cat, _, _, prev| {
                let res = record_robo_run_mob_kill(cat, prev, def.cog_reward as f64);
                cogs_awarded = res.cogs_awarded;
                let mut next = res.state;
                if let Some(ref stk) = dropped_sticker {
                    next = add_sticker(cat, &next, stk.id, 1);
                }
                round_ready = is_robo_round_objective_met(
                    next.robo_challenge
                        .as_ref()
                        .and_then(|r| r.active_run.as_ref()),
                );
                next
            });

            let lang = ctx.get_save_state().resolved_language();
            let loc_mob_name = crate::i18n::robo_mob_name(ctx.catalog(), kind, lang).to_string();
            ctx.play_sound(SimSound::Success);
            ctx.spawn_shockwave(mx, my, 78.0, &def.accent_color);
            ctx.spawn_particles(mx, my - 10.0, "#22D3EE", 9, 150.0);
            let kill_crit = match lang {
                crate::types::AppLanguage::Ru => format!("{loc_mob_name}: +{cogs_awarded} шест."),
                crate::types::AppLanguage::En => format!("{loc_mob_name}: +{cogs_awarded} cogs"),
            };
            ctx.spawn_crit_text(mx, my - 34.0, &kill_crit, &def.accent_color);
            if let Some(ref stk) = dropped_sticker {
                let st_name = crate::i18n::sticker_name(ctx.catalog(), stk.id, lang);
                let crit_st = match lang {
                    crate::types::AppLanguage::Ru => format!("Стикер: {st_name}!"),
                    crate::types::AppLanguage::En => format!("Sticker: {st_name}!"),
                };
                ctx.spawn_crit_text(mx, my - 58.0, &crit_st, &stk.color);
            }
            if round_ready && !self.robo_objective_announced {
                self.robo_objective_announced = true;
                ctx.show_banner(
                    crate::i18n::pick(
                        lang,
                        "Цели раунда выполнены!",
                        "Round Objectives Complete!",
                    ),
                    Some(crate::i18n::pick(
                        lang,
                        "Нажмите «Завершить раунд» в панели справа",
                        "Click \"Complete Round\" in the right panel",
                    )),
                    "#4ADE80",
                    Some(3.0),
                );
            }
            ctx.emit_hud_snapshot();
        }
    }

    pub fn complete_robo_round_now(&mut self, ctx: &mut dyn EngineRuntimeContext) -> bool {
        let ready = is_robo_round_objective_met(
            ctx.get_save_state()
                .robo_challenge
                .as_ref()
                .and_then(|r| r.active_run.as_ref()),
        );
        if !ready {
            return false;
        }
        self.complete_robo_round(ctx);
        true
    }

    fn complete_robo_round(&mut self, ctx: &mut dyn EngineRuntimeContext) {
        self.robo_mobs.clear();
        self.robo_round_sync_key.clear();
        self.robo_objective_announced = false;
        let r_stk1 = ctx.random_f64();
        let r_stk2 = ctx.random_f64();
        let r1 = ctx.random_f64();
        let r2 = ctx.random_f64();
        let r3 = ctx.random_f64();
        let mut rng = dummy_rng();

        let bonus_sticker =
            roll_sticker_drop(ctx.catalog(), StickerDropSource::Robo, r_stk1, r_stk2).cloned();
        let mut outcome = None;
        ctx.mutate_save_with_env(&mut |cat, _, _, prev| {
            let res = complete_current_robo_round(
                cat,
                prev,
                Some(r1),
                Some(r2),
                Some(r3),
                &mut rng,
            );
            let next = if res.ok {
                if let Some(ref stk) = bonus_sticker {
                    add_sticker(cat, &res.state, stk.id, 1)
                } else {
                    res.state.clone()
                }
            } else {
                res.state.clone()
            };
            outcome = Some(res);
            next
        });

        let Some(res) = outcome else {
            return;
        };
        if !res.ok {
            return;
        }

        ctx.play_sound(SimSound::QuestComplete);
        let pos = ctx.get_player_pos();
        ctx.spawn_shockwave(pos.x, pos.y, 210.0, "#22D3EE");
        ctx.spawn_honey_orb_to_counter(pos.x, pos.y - 18.0);

        let lang = ctx.get_save_state().resolved_language();
        let drive_note = res
            .drive_reward
            .map(|drive| {
                let item_id = ItemId::from(drive);
                let short = crate::i18n::item_short_name(ctx.catalog(), item_id, lang);
                format!(" · +1 {short}")
            })
            .unwrap_or_default();
        let sticker_note = bonus_sticker
            .as_ref()
            .map(|s| {
                let st_name = crate::i18n::sticker_name(ctx.catalog(), s.id, lang);
                match lang {
                    crate::types::AppLanguage::Ru => format!(" · Стикер «{st_name}»"),
                    crate::types::AppLanguage::En => format!(" · Sticker \"{st_name}\""),
                }
            })
            .unwrap_or_default();

        let cogs = res.cogs_awarded.unwrap_or(0);
        let honey = res.honey_awarded.unwrap_or(0.0);
        let tickets = res.tickets_awarded.unwrap_or(0.0);
        if res.completed_challenge {
            let sub = match lang {
                crate::types::AppLanguage::Ru => format!(
                    "+{cogs} шест. · +{honey} мёда · +{tickets} бил.{drive_note}{sticker_note}"
                ),
                crate::types::AppLanguage::En => format!(
                    "+{cogs} cogs · +{honey} honey · +{tickets} tkt{drive_note}{sticker_note}"
                ),
            };
            ctx.show_banner(
                crate::i18n::pick(
                    lang,
                    "Робо-Челлендж 25/25 пройден!",
                    "Robo Challenge 25/25 Cleared!",
                ),
                Some(&sub),
                "#FACC15",
                Some(4.2),
            );
        } else {
            let cleared = res.round_cleared.unwrap_or(0);
            let title = match lang {
                crate::types::AppLanguage::Ru => format!("Раунд {cleared} пройден!"),
                crate::types::AppLanguage::En => format!("Round {cleared} Cleared!"),
            };
            let sub = match lang {
                crate::types::AppLanguage::Ru => format!(
                    "+{cogs} шест. · +{honey} мёда{drive_note}{sticker_note} — выберите модуль!"
                ),
                crate::types::AppLanguage::En => format!(
                    "+{cogs} cogs · +{honey} honey{drive_note}{sticker_note} — pick an upgrade!"
                ),
            };
            ctx.show_banner(&title, Some(&sub), "#22D3EE", Some(3.4));
        }
        ctx.emit_hud_snapshot();
    }

    pub fn start_robo_challenge(&mut self, ctx: &mut dyn EngineRuntimeContext) -> bool {
        let lang = ctx.get_save_state().resolved_language();
        let r_field = ctx.random_f64();
        let mut rng = dummy_rng();
        let mut outcome = None;
        ctx.mutate_save_with_env(&mut |cat, _, _, prev| {
            let res = start_robo_challenge_run(cat, prev, Some(r_field), &mut rng);
            let next = res.state.clone();
            outcome = Some(res);
            next
        });
        let Some(res) = outcome else {
            return false;
        };
        if !res.ok {
            match res.reason {
                Some(StartRoboRunFailReason::NotEnoughBees) => {
                    ctx.show_banner(
                        crate::i18n::pick(lang, "Нужно 15 пчёл!", "15 Bees Required!"),
                        Some(crate::i18n::pick(
                            lang,
                            "Робо-Челлендж открывается при 15 пчёлах в улье",
                            "Robo Challenge unlocks at 15 bees in hive",
                        )),
                        "#22D3EE",
                        Some(2.4),
                    );
                }
                Some(StartRoboRunFailReason::NoPass) => {
                    ctx.show_banner(
                        crate::i18n::pick(lang, "Нет Робо-пропуска!", "No Robo Pass!"),
                        Some(crate::i18n::pick(
                            lang,
                            "Заберите бесплатный пропуск или купите у Робо-Терминала",
                            "Claim a free pass or buy one at the Robo Terminal",
                        )),
                        "#FBBF24",
                        Some(2.4),
                    );
                }
                _ => {
                    ctx.show_banner(
                        crate::i18n::pick(
                            lang,
                            "Челлендж уже активен!",
                            "Challenge Already Active!",
                        ),
                        Some(crate::i18n::pick(
                            lang,
                            "Завершите текущий забег",
                            "Finish the current run",
                        )),
                        "#22D3EE",
                        Some(2.0),
                    );
                }
            }
            return false;
        }

        self.robo_mobs.clear();
        self.robo_round_sync_key.clear();
        self.robo_objective_announced = false;
        let run = res
            .state
            .robo_challenge
            .as_ref()
            .and_then(|r| r.active_run.as_ref());
        let field_name = run
            .map(|r| crate::i18n::field_short_name(ctx.catalog(), r.target_field_id, lang).to_string())
            .unwrap_or_default();
        ctx.play_sound(SimSound::GateOpen);
        let sub = match lang {
            crate::types::AppLanguage::Ru => format!(
                "Поле «{field_name}» · Пыльца: {} · Роботы: {}",
                run.map(|r| r.target_pollen).unwrap_or(0.0),
                run.map(|r| r.target_mobs).unwrap_or(0)
            ),
            crate::types::AppLanguage::En => format!(
                "{field_name} · Pollen: {} · Bots: {}",
                run.map(|r| r.target_pollen).unwrap_or(0.0),
                run.map(|r| r.target_mobs).unwrap_or(0)
            ),
        };
        ctx.show_banner(
            crate::i18n::pick(
                lang,
                "Робо-Челлендж начался! (Раунд 1)",
                "Robo Challenge Started! (Round 1)",
            ),
            Some(&sub),
            "#22D3EE",
            Some(3.5),
        );
        ctx.emit_hud_snapshot();
        true
    }

    pub fn buy_robo_upgrade(
        &mut self,
        upgrade_id: RoboUpgradeId,
        ctx: &mut dyn EngineRuntimeContext,
    ) -> bool {
        let lang = ctx.get_save_state().resolved_language();
        let r_field = ctx.random_f64();
        let mut rng = dummy_rng();
        let mut outcome = None;
        ctx.mutate_save_with_env(&mut |cat, _, _, prev| {
            let res = buy_robo_run_upgrade(cat, prev, upgrade_id, Some(r_field), &mut rng);
            let next = res.state.clone();
            outcome = Some(res);
            next
        });
        let Some(res) = outcome else {
            return false;
        };
        if !res.ok {
            if res.reason == Some(BuyRoboUpgradeFailReason::NoCogs) {
                ctx.show_banner(
                    crate::i18n::pick(lang, "Не хватает шестерёнок!", "Not Enough Cogs!"),
                    Some(crate::i18n::pick(
                        lang,
                        "Выберите другой модуль или пропустите",
                        "Pick another module or skip",
                    )),
                    "#FBBF24",
                    Some(2.0),
                );
            }
            return false;
        }

        let (upg_name, upg_color) = {
            let cat = ctx.catalog();
            let upg = cat.robo_upgrade_by_id.get(&upgrade_id);
            let u_name = crate::i18n::robo_upgrade_name(cat, upgrade_id, lang).to_string();
            let u_color = upg
                .map(|u| u.color.clone())
                .unwrap_or_else(|| "#22D3EE".to_string());
            (u_name, u_color)
        };
        ctx.play_sound(SimSound::Success);
        let title = match lang {
            crate::types::AppLanguage::Ru => format!("Модуль установлен: {upg_name}"),
            crate::types::AppLanguage::En => format!("Module Installed: {upg_name}"),
        };
        ctx.show_banner(
            &title,
            Some(crate::i18n::pick(
                lang,
                "Нажмите «Начать следующий раунд» в панели справа",
                "Click \"Start Next Round\" in the right panel",
            )),
            &upg_color,
            Some(3.0),
        );
        ctx.emit_hud_snapshot();
        true
    }

    pub fn start_next_robo_round_now(&mut self, ctx: &mut dyn EngineRuntimeContext) -> bool {
        let lang = ctx.get_save_state().resolved_language();
        let r_field = ctx.random_f64();
        let mut rng = dummy_rng();
        let mut outcome = None;
        ctx.mutate_save_with_env(&mut |cat, _, _, prev| {
            let res = start_next_robo_round(cat, prev, Some(r_field), &mut rng);
            let next = res.state.clone();
            outcome = Some(res);
            next
        });
        let Some(res) = outcome else {
            return false;
        };
        if !res.ok {
            return false;
        }

        self.robo_mobs.clear();
        self.robo_round_sync_key.clear();
        self.robo_objective_announced = false;
        let run = res
            .state
            .robo_challenge
            .as_ref()
            .and_then(|r| r.active_run.as_ref());
        let field_name = run
            .map(|r| crate::i18n::field_short_name(ctx.catalog(), r.target_field_id, lang).to_string())
            .unwrap_or_default();
        let round_str = run.map(|r| r.round.to_string()).unwrap_or_default();
        ctx.play_sound(SimSound::GateOpen);
        let title = match lang {
            crate::types::AppLanguage::Ru => format!("Раунд {round_str} начался!"),
            crate::types::AppLanguage::En => format!("Round {round_str} Started!"),
        };
        let sub = match lang {
            crate::types::AppLanguage::Ru => format!(
                "Поле «{field_name}» · Пыльца: {} · Роботы: {}",
                run.map(|r| r.target_pollen).unwrap_or(0.0),
                run.map(|r| r.target_mobs).unwrap_or(0)
            ),
            crate::types::AppLanguage::En => format!(
                "{field_name} · Pollen: {} · Bots: {}",
                run.map(|r| r.target_pollen).unwrap_or(0.0),
                run.map(|r| r.target_mobs).unwrap_or(0)
            ),
        };
        ctx.show_banner(&title, Some(&sub), "#22D3EE", Some(3.2));
        ctx.emit_hud_snapshot();
        true
    }

    pub fn skip_robo_upgrade(&mut self, ctx: &mut dyn EngineRuntimeContext) -> bool {
        self.start_next_robo_round_now(ctx)
    }

    pub fn reroll_robo_upgrades(&mut self, ctx: &mut dyn EngineRuntimeContext) -> bool {
        let lang = ctx.get_save_state().resolved_language();
        let r1 = ctx.random_f64();
        let r2 = ctx.random_f64();
        let r3 = ctx.random_f64();
        let mut rng = dummy_rng();
        let mut ok = false;
        ctx.mutate_save_with_env(&mut |cat, _, _, prev| {
            let res = reroll_robo_run_upgrades(cat, prev, Some(r1), Some(r2), Some(r3), &mut rng);
            ok = res.ok;
            res.state
        });
        if !ok {
            ctx.show_banner(
                crate::i18n::pick(
                    lang,
                    "Мало шестерёнок для реролла!",
                    "Not Enough Cogs to Reroll!",
                ),
                None,
                "#FBBF24",
                Some(1.8),
            );
            return false;
        }
        ctx.play_sound(SimSound::TokenPickup);
        ctx.emit_hud_snapshot();
        true
    }

    pub fn abandon_robo_challenge(&mut self, ctx: &mut dyn EngineRuntimeContext) -> bool {
        let lang = ctx.get_save_state().resolved_language();
        let mut outcome = None;
        ctx.set_save_state(&mut |prev| {
            let res = finish_robo_challenge_run(prev);
            let next = res.state.clone();
            outcome = Some(res);
            next
        });
        let Some(res) = outcome else {
            return false;
        };
        if !res.ok {
            return false;
        }
        self.robo_mobs.clear();
        self.robo_round_sync_key.clear();
        self.robo_objective_announced = false;
        let sub = match lang {
            crate::types::AppLanguage::Ru => format!(
                "Пройдено раундов: {} · Шестерёнок за забег: {}",
                res.round_reached, res.cogs_in_run
            ),
            crate::types::AppLanguage::En => format!(
                "Rounds cleared: {} · Run Cogs: {}",
                res.round_reached, res.cogs_in_run
            ),
        };
        ctx.show_banner(
            crate::i18n::pick(
                lang,
                "Забег Робо-Челленджа завершён",
                "Robo Challenge Run Ended",
            ),
            Some(&sub),
            "#94A3B8",
            Some(2.8),
        );
        ctx.emit_hud_snapshot();
        true
    }

    fn collect_honey_drop(
        &self,
        drop: &HoneyDropEntity,
        save: &GameSaveState,
        active_field: &FieldDef,
        ctx: &mut dyn EngineRuntimeContext,
    ) {
        let honey_amt =
            js_round(24.0 + (save.bees.len() as f64) * 10.0 + active_field.honey_mult * 14.0);
        let lang = save.resolved_language();
        let roll = ctx.random_f64();
        let mut bonus_label = "";
        let mut bonus_item: Option<ItemId> = None;
        let mut bonus_tickets = 0.0_f64;

        if roll < 0.08 {
            bonus_tickets = 1.0;
            bonus_label = crate::i18n::pick(lang, "+1 бил.", "+1 tkt");
        } else if roll < 0.22 {
            bonus_item = Some(ItemId::Gumdrops);
            bonus_label = crate::i18n::pick(lang, "+1 конф.", "+1 gum");
        } else if roll < 0.3 {
            bonus_item = Some(ItemId::RoyalJelly);
            bonus_label = crate::i18n::pick(lang, "+1 желе", "+1 jelly");
        } else if roll < 0.65 {
            bonus_item = Some(ItemId::Treat);
            bonus_label = crate::i18n::pick(lang, "+1 угощ.", "+1 treat");
        }

        ctx.mutate_save_with_env(&mut |cat, _, _, prev| {
            let mut next = add_direct_honey(prev, honey_amt);
            if bonus_tickets > 0.0 {
                next.tickets += bonus_tickets;
            }
            if let Some(item_id) = bonus_item {
                next = add_inventory_item(cat, &next, item_id, 1);
            }
            next
        });

        ctx.play_sound(SimSound::TokenPickup);
        ctx.spawn_particles(drop.x, drop.y - 6.0, "#FACC15", 5, 110.0);
        ctx.spawn_honey_orb_to_counter(drop.x, drop.y - 6.0);
        ctx.spawn_routine_grouped_text(
            drop.x,
            drop.y - 22.0,
            honey_amt,
            FloatGroupKey::Honey,
            "#FACC15",
        );
        if !bonus_label.is_empty() {
            ctx.spawn_crit_text(drop.x, drop.y - 42.0, bonus_label, "#FEF08A");
        }
    }

    fn finish_stick_bug_challenge(&mut self, ctx: &mut dyn EngineRuntimeContext) {
        let Some(bug) = self.stick_bug.take() else {
            return;
        };
        self.stick_totems.clear();

        let lang = ctx.get_save_state().resolved_language();
        let now_ms = ctx.now_ms();
        let mut summary = None;
        ctx.mutate_save_with_env(&mut |cat, _, _, prev| {
            let res = apply_stick_bug_rewards(cat, prev, bug.total_damage, now_ms);
            summary = Some(res.summary);
            res.state
        });

        let Some(final_summary) = summary else {
            return;
        };
        ctx.play_sound(SimSound::QuestComplete);
        let pos = ctx.get_player_pos();
        ctx.spawn_honey_orb_to_counter(pos.x, pos.y - 20.0);
        let item_pairs: Vec<(ItemId, u32)> = final_summary
            .items
            .iter()
            .map(|d| (d.item_id, d.count))
            .collect();
        let item_desc = format_item_drop_summary(ctx.catalog(), &item_pairs, lang);
        let title = match lang {
            crate::types::AppLanguage::Ru => {
                format!("{}: {} урона", final_summary.rank_label, bug.total_damage)
            }
            crate::types::AppLanguage::En => {
                format!("{}: {} damage", final_summary.rank_label, bug.total_damage)
            }
        };
        let sub = match lang {
            crate::types::AppLanguage::Ru => format!(
                "+{} мёда · +{} бил. · {item_desc}",
                final_summary.honey, final_summary.tickets
            ),
            crate::types::AppLanguage::En => format!(
                "+{} honey · +{} tkt · {item_desc}",
                final_summary.honey, final_summary.tickets
            ),
        };
        ctx.show_banner(&title, Some(&sub), "#84CC16", Some(4.0));
        ctx.emit_hud_snapshot();
    }

    pub fn start_meteor_shower(&mut self, ctx: &mut dyn EngineRuntimeContext) -> bool {
        let now_ms = ctx.now_ms();
        let lang = ctx.get_save_state().resolved_language();
        let check = can_start_meteor_shower(ctx.catalog(), ctx.get_save_state(), now_ms);
        if !check.ok {
            if check.reason == Some(EventStartFailReason::NeedBees) {
                ctx.show_banner(
                    crate::i18n::pick(
                        lang,
                        "Нужно 10 пчёл или Мифик!",
                        "10 Bees or Mythic Required!",
                    ),
                    Some(crate::i18n::pick(
                        lang,
                        "Метеоритный дождь открывается при 10 пчёлах или мифической пчеле",
                        "Meteor Shower unlocks with 10 bees or a Mythic bee",
                    )),
                    "#C084FC",
                    Some(2.4),
                );
            } else {
                let sub = match lang {
                    crate::types::AppLanguage::Ru => format!("Доступно через {} сек.", check.remaining_sec),
                    crate::types::AppLanguage::En => format!("Available in {}s", check.remaining_sec),
                };
                ctx.show_banner(
                    crate::i18n::pick(lang, "Метеориты заряжаются", "Meteors Recharging"),
                    Some(&sub),
                    "#C084FC",
                    Some(2.0),
                );
            }
            return false;
        }

        let mut started = false;
        ctx.mutate_save_with_env(&mut |cat, _, _, prev| {
            let res = start_meteor_shower_save(cat, prev, now_ms);
            started = res.ok;
            res.state
        });
        if !started {
            return false;
        }

        self.meteor_shower_remaining_sec = ctx.catalog().events.meteor_shower_duration_sec;
        self.meteor_drop_timer = 0.25;
        ctx.play_sound(SimSound::QuestComplete);
        let pos = ctx.get_player_pos();
        ctx.spawn_shockwave(pos.x, pos.y, 240.0, "#C084FC");
        ctx.show_banner(
            crate::i18n::pick(
                lang,
                "Мифический метеоритный дождь!",
                "Mythic Meteor Shower!",
            ),
            Some(crate::i18n::pick(
                lang,
                "Подбирайте упавшие звёздные кристаллы ради редкого лута",
                "Collect fallen star crystals for rare loot",
            )),
            "#C084FC",
            Some(3.4),
        );
        ctx.emit_hud_snapshot();
        true
    }

    fn update_meteor_shower(
        &mut self,
        dt: f64,
        save: &GameSaveState,
        ctx: &mut dyn EngineRuntimeContext,
    ) {
        let pos = ctx.get_player_pos();
        let lang = save.resolved_language();
        if self.meteor_shower_remaining_sec > 0.0 {
            self.meteor_shower_remaining_sec = (self.meteor_shower_remaining_sec - dt).max(0.0);
            self.meteor_drop_timer -= dt;
            if self.meteor_drop_timer <= 0.0 {
                self.meteor_drop_timer = ctx.catalog().events.meteor_drop_interval_sec;
                let ang = ctx.random_f64() * PI * 2.0;
                let dist = 75.0 + ctx.random_f64() * 270.0;
                let pulse = ctx.random_f64() * PI * 2.0;
                let id = ctx.next_id();
                self.meteors.push(MeteorDropEntity {
                    id,
                    x: pos.x + ang.cos() * dist,
                    y: pos.y + ang.sin() * dist,
                    fall_progress: 0.0,
                    radius: 42.0,
                    pulse,
                    landed: false,
                    collect_life: 13.0,
                });
            }
            if self.meteor_shower_remaining_sec <= 0.0 {
                ctx.show_banner(
                    crate::i18n::pick(lang, "Метеоритный дождь утих", "Meteor Shower Ended"),
                    Some(crate::i18n::pick(
                        lang,
                        "Успейте собрать упавшие звёздные осколки!",
                        "Hurry to collect the fallen star shards!",
                    )),
                    "#E879F9",
                    Some(2.2),
                );
            }
        }

        for i in (0..self.meteors.len()).rev() {
            let (just_landed, expired, collected, mx, my) = {
                let m = &mut self.meteors[i];
                if !m.landed {
                    m.fall_progress = (m.fall_progress + dt * 1.15).min(1.0);
                    let landed_now = m.fall_progress >= 1.0;
                    if landed_now {
                        m.landed = true;
                    }
                    (landed_now, false, false, m.x, m.y)
                } else {
                    m.collect_life -= dt;
                    if m.collect_life <= 0.0 {
                        (false, true, false, m.x, m.y)
                    } else if (m.x - pos.x).hypot(m.y - pos.y) <= 54.0 {
                        (false, false, true, m.x, m.y)
                    } else {
                        (false, false, false, m.x, m.y)
                    }
                }
            };

            if just_landed {
                ctx.play_sound(SimSound::MeteorImpact);
                ctx.add_trauma(0.14);
                ctx.spawn_shockwave(mx, my, 92.0, "#C084FC");
                ctx.spawn_particles(mx, my, "#E879F9", 9, 160.0);
            } else if expired {
                self.meteors.remove(i);
            } else if collected {
                let r = ctx.random_f64();
                let mut rng = dummy_rng();
                let reward = compute_meteor_drop_reward(save.bees.len(), Some(r), &mut rng);
                ctx.mutate_save_with_env(&mut |cat, _, _, prev| {
                    let mut next = add_direct_honey(prev, reward.honey);
                    next = add_inventory_item(cat, &next, ItemId::Treat, reward.treats as i64);
                    if reward.tickets > 0.0 {
                        next.tickets += reward.tickets;
                    }
                    if let (Some(item_id), Some(item_count)) = (reward.item_id, reward.item_count) {
                        next = add_inventory_item(cat, &next, item_id, item_count as i64);
                    }
                    next
                });
                ctx.play_sound(SimSound::TokenPickup);
                ctx.spawn_honey_orb_to_counter(mx, my - 10.0);
                ctx.spawn_routine_grouped_text(
                    mx,
                    my - 22.0,
                    reward.honey,
                    FloatGroupKey::Honey,
                    "#E879F9",
                );
                if let Some(item_id) = reward.item_id {
                    let short = crate::i18n::item_short_name(ctx.catalog(), item_id, lang);
                    let count = reward.item_count.unwrap_or(1);
                    ctx.spawn_crit_text(mx, my - 44.0, &format!("+{count} {short}"), "#F5D0FE");
                } else if reward.tickets > 0.0 {
                    ctx.spawn_crit_text(
                        mx,
                        my - 44.0,
                        crate::i18n::pick(lang, "+1 билет!", "+1 ticket!"),
                        "#FACC15",
                    );
                }
                self.meteors.remove(i);
            }
        }
    }

    pub fn start_gumdrop_rain(&mut self, ctx: &mut dyn EngineRuntimeContext) -> bool {
        let now_ms = ctx.now_ms();
        let lang = ctx.get_save_state().resolved_language();
        let check = can_start_gumdrop_rain(ctx.catalog(), ctx.get_save_state(), now_ms);
        if !check.ok {
            if check.reason == Some(EventStartFailReason::NeedBees) {
                ctx.show_banner(
                    crate::i18n::pick(lang, "Нужно 5 пчёл!", "5 Bees Required!"),
                    Some(crate::i18n::pick(
                        lang,
                        "Ливень гамдропов открывается при 5 пчёлах",
                        "Gumdrop Rain unlocks at 5 bees",
                    )),
                    "#F472B6",
                    Some(2.2),
                );
            } else {
                let sub = match lang {
                    crate::types::AppLanguage::Ru => format!("Доступно через {} сек.", check.remaining_sec),
                    crate::types::AppLanguage::En => format!("Available in {}s", check.remaining_sec),
                };
                ctx.show_banner(
                    crate::i18n::pick(lang, "Туча гамдропов копится", "Gumdrop Cloud Charging"),
                    Some(&sub),
                    "#F472B6",
                    Some(2.0),
                );
            }
            return false;
        }

        let mut started = false;
        ctx.mutate_save_with_env(&mut |cat, _, _, prev| {
            let res = start_gumdrop_rain_save(cat, prev, now_ms);
            started = res.ok;
            res.state
        });
        if !started {
            return false;
        }

        self.gumdrop_rain_remaining_sec = ctx.catalog().events.gumdrop_rain_duration_sec;
        self.gumdrop_drop_timer = 0.15;
        ctx.play_sound(SimSound::Ability(SimAbilitySound::Buff));
        let pos = ctx.get_player_pos();
        ctx.spawn_shockwave(pos.x, pos.y, 210.0, "#F472B6");
        ctx.show_banner(
            crate::i18n::pick(lang, "Ливень гамдропов начался!", "Gumdrop Rain Started!"),
            Some(crate::i18n::pick(
                lang,
                "Собирайте конфеты для гамдропов, клея и баффа Липкого мёда",
                "Collect candies for Gumdrops, Glue, and Sticky Honey buff",
            )),
            "#F472B6",
            Some(3.0),
        );
        ctx.emit_hud_snapshot();
        true
    }

    fn update_gumdrop_rain(
        &mut self,
        dt: f64,
        save: &GameSaveState,
        ctx: &mut dyn EngineRuntimeContext,
    ) {
        let pos = ctx.get_player_pos();
        if self.gumdrop_rain_remaining_sec > 0.0 {
            self.gumdrop_rain_remaining_sec = (self.gumdrop_rain_remaining_sec - dt).max(0.0);
            self.gumdrop_drop_timer -= dt;
            if self.gumdrop_drop_timer <= 0.0 {
                self.gumdrop_drop_timer = ctx.catalog().events.gumdrop_drop_interval_sec;
                for _ in 0..2 {
                    let ang = ctx.random_f64() * PI * 2.0;
                    let dist = 62.0 + ctx.random_f64() * 250.0;
                    let color_rng = clamp_unit_rng(ctx.random_f64());
                    let color_idx = ((color_rng * (GUMDROP_PALETTE.len() as f64)).floor() as usize)
                        .min(GUMDROP_PALETTE.len() - 1);
                    let pulse = ctx.random_f64() * PI * 2.0;
                    let id = ctx.next_id();
                    self.gumdrops.push(GumdropDropEntity {
                        id,
                        x: pos.x + ang.cos() * dist,
                        y: pos.y + ang.sin() * dist,
                        fall_progress: 0.0,
                        life: 10.0,
                        max_life: 10.0,
                        color: GUMDROP_PALETTE[color_idx].to_string(),
                        pulse,
                    });
                }
            }
        }

        for i in (0..self.gumdrops.len()).rev() {
            let (expired, collected, gx, gy) = {
                let drop = &mut self.gumdrops[i];
                if drop.fall_progress < 1.0 {
                    drop.fall_progress = (drop.fall_progress + dt * 2.4).min(1.0);
                } else {
                    drop.life -= dt;
                }
                if drop.life <= 0.0 {
                    (true, false, drop.x, drop.y)
                } else if drop.fall_progress >= 0.75
                    && (drop.x - pos.x).hypot(drop.y - pos.y) <= 52.0
                {
                    (false, true, drop.x, drop.y)
                } else {
                    (false, false, drop.x, drop.y)
                }
            };
            if expired {
                self.gumdrops.remove(i);
            } else if collected {
                let drop_color = self.gumdrops.remove(i).color;
                let r = ctx.random_f64();
                let mut rng = dummy_rng();
                let reward = compute_gumdrop_drop_reward(save.bees.len(), Some(r), &mut rng);
                ctx.mutate_save_with_env(&mut |cat, _, _, prev| {
                    let mut next = add_direct_honey(prev, reward.honey);
                    next =
                        add_inventory_item(cat, &next, ItemId::Gumdrops, reward.gumdrops as i64);
                    if reward.glue > 0 {
                        next = add_inventory_item(cat, &next, ItemId::Glue, reward.glue as i64);
                    }
                    next
                });
                ctx.apply_buff(BuffId::GumdropsBoost);
                ctx.play_sound(SimSound::TokenPickup);
                let lang = save.resolved_language();
                ctx.spawn_particles(gx, gy - 6.0, &drop_color, 5, 110.0);
                let label = match (reward.glue > 0, lang) {
                    (true, crate::types::AppLanguage::Ru) => {
                        format!("+{} конф. +1 клей!", reward.gumdrops)
                    }
                    (true, crate::types::AppLanguage::En) => {
                        format!("+{} gum +1 glue!", reward.gumdrops)
                    }
                    (false, crate::types::AppLanguage::Ru) => format!("+{} конф.", reward.gumdrops),
                    (false, crate::types::AppLanguage::En) => format!("+{} gum", reward.gumdrops),
                };
                ctx.spawn_crit_text(gx, gy - 28.0, &label, &drop_color);
            }
        }
    }

    pub fn start_ant_challenge(&mut self, ctx: &mut dyn EngineRuntimeContext) -> bool {
        let lang = ctx.get_save_state().resolved_language();
        if let Some(ref ch) = self.ant_challenge {
            if ch.active {
                let sub = match lang {
                    crate::types::AppLanguage::Ru => format!("Волна {} · Счёт: {}", ch.wave, ch.score),
                    crate::types::AppLanguage::En => format!("Wave {} · Score: {}", ch.wave, ch.score),
                };
                ctx.show_banner(
                    crate::i18n::pick(
                        lang,
                        "Испытание муравьёв уже идёт!",
                        "Ant Challenge Already Active!",
                    ),
                    Some(&sub),
                    "#EF4444",
                    Some(2.0),
                );
                return false;
            }
        }

        let now_ms = ctx.now_ms();
        let mut outcome = None;
        ctx.mutate_save_with_env(&mut |cat, _, _, prev| {
            let res = start_ant_challenge_save(cat, prev, now_ms);
            let next = res.state.clone();
            outcome = Some(res);
            next
        });

        let Some(res) = outcome else {
            return false;
        };
        if !res.ok {
            if res.reason == Some(crate::logic::AntStartFailReason::NeedBees) {
                ctx.show_banner(
                    crate::i18n::pick(lang, "Нужно 10 пчёл!", "10 Bees Required!"),
                    Some(crate::i18n::pick(
                        lang,
                        "Испытание муравьёв открывается при 10 пчёлах",
                        "Ant Challenge unlocks at 10 bees",
                    )),
                    "#EF4444",
                    Some(2.4),
                );
            } else {
                ctx.show_banner(
                    crate::i18n::pick(lang, "Нет Муравьиного пропуска!", "No Ant Pass!"),
                    Some(crate::i18n::pick(
                        lang,
                        "Заберите бесплатный пропуск или купите во вкладке «События»",
                        "Claim a free pass or buy one in Events tab",
                    )),
                    "#FBBF24",
                    Some(2.4),
                );
            }
            return false;
        }

        let pos = ctx.get_player_pos();
        let (cur_field_id, arena_field, duration_sec) = {
            let cat = ctx.catalog();
            let cur_field = get_field_at(cat, pos.x, pos.y);
            let cur_id = cur_field.map(|f| f.id);
            let arena = match cur_field {
                Some(f) if is_field_gate_open(&res.state, f.required_bees) => f.clone(),
                _ => match get_field(cat, FieldId::Clover) {
                    Ok(f) => f.clone(),
                    Err(_) => return false,
                },
            };
            (cur_id, arena, cat.events.ant_challenge_duration_sec)
        };

        if cur_field_id != Some(arena_field.id) {
            ctx.set_player_pos(arena_field.cx, arena_field.cy + 20.0);
        }

        self.ant_challenge = Some(AntChallengeWorldState {
            active: true,
            field_id: arena_field.id,
            wave: 1,
            score: 0,
            remaining_sec: duration_sec,
        });
        self.ant_mobs.clear();
        self.spawn_ant_wave(1, &arena_field, ctx);
        ctx.play_sound(SimSound::AntWave);
        ctx.spawn_shockwave(arena_field.cx, arena_field.cy, 200.0, "#EF4444");
        let arena_short = crate::i18n::field_short_name(ctx.catalog(), arena_field.id, lang);
        let sub = match lang {
            crate::types::AppLanguage::Ru => format!("Арена «{arena_short}» · Бейте волны муравьёв за 65с!"),
            crate::types::AppLanguage::En => format!("Arena {arena_short} · Fight ant waves for 65s!"),
        };
        ctx.show_banner(
            crate::i18n::pick(
                lang,
                "Испытание муравьёв началось!",
                "Ant Challenge Started!",
            ),
            Some(&sub),
            "#EF4444",
            Some(3.4),
        );
        ctx.emit_hud_snapshot();
        true
    }

    fn pick_ant_kind_for_wave(catalog: &GameCatalog, wave: u32, r: f64) -> AntMobVariantKind {
        let pool: Vec<AntMobVariantKind> = catalog
            .events
            .ant_mob_variants
            .iter()
            .filter(|v| v.min_wave <= wave)
            .map(|v| v.kind)
            .collect();
        if pool.is_empty() {
            return catalog
                .events
                .ant_mob_variants
                .first()
                .map(|v| v.kind)
                .unwrap_or(AntMobVariantKind::WorkerAnt);
        }
        let idx = ((clamp_unit_rng(r) * (pool.len() as f64)).floor() as usize).min(pool.len() - 1);
        pool[idx]
    }

    fn spawn_ant_wave(
        &mut self,
        wave: u32,
        field: &FieldDef,
        ctx: &mut dyn EngineRuntimeContext,
    ) {
        let count = (2 + wave).min(7);
        for i in 0..count {
            let r_giant = if wave >= 3 && i == 0 {
                Some(ctx.random_f64())
            } else {
                None
            };
            let r_kind = if r_giant.is_some_and(|rg| rg < 0.55) {
                None
            } else {
                Some(ctx.random_f64())
            };
            let r_ang = ctx.random_f64();
            let r_bob = ctx.random_f64();

            let (kind, base_hp) = {
                let cat = ctx.catalog();
                let k = match r_kind {
                    None => AntMobVariantKind::GiantAnt,
                    Some(rk) => Self::pick_ant_kind_for_wave(cat, wave, rk),
                };
                let b_hp = cat
                    .ant_mob_by_kind
                    .get(&k)
                    .map(|v| v.base_hp)
                    .unwrap_or(50.0);
                (k, b_hp)
            };
            let max_hp = js_round(base_hp * (1.0 + ((wave - 1) as f64) * 0.25));
            let ang = ((i as f64) / ((count.max(1)) as f64)) * PI * 2.0 + r_ang * 0.5;
            let rx = 55.0_f64.max(field.half_w * 0.85);
            let ry = 55.0_f64.max(field.half_h * 0.85);
            let sx = field.cx + ang.cos() * rx * 0.7;
            let sy = field.cy + ang.sin() * ry * 0.7;
            let id = ctx.next_id();
            self.ant_mobs.push(AntChallengeMobEntity {
                id,
                kind,
                field_id: field.id,
                x: sx,
                y: sy,
                hp: max_hp,
                max_hp,
                attack_timer: 0.7 + (i as f64) * 0.15,
                hit_flash: 0.0,
                bob_phase: r_bob * PI * 2.0,
            });
        }
    }

    pub fn damage_ant_mob_by_id(
        &mut self,
        mob_id: u64,
        dmg: f64,
        ctx: &mut dyn EngineRuntimeContext,
    ) -> bool {
        if !self.ant_challenge.as_ref().is_some_and(|c| c.active) {
            return false;
        }
        let Some(idx) = self
            .ant_mobs
            .iter()
            .position(|m| m.id == mob_id && m.hp > 0.0)
        else {
            return false;
        };

        let kind = self.ant_mobs[idx].kind;
        let Some(def) = ctx.catalog().ant_mob_by_kind.get(&kind).cloned() else {
            return false;
        };
        let (tx, ty, alive) = {
            let mob = &mut self.ant_mobs[idx];
            mob.hp = (mob.hp - dmg).max(0.0);
            mob.hit_flash = 0.15;
            (mob.x, mob.y, mob.hp > 0.0)
        };
        if alive {
            ctx.play_sound(SimSound::Hit);
        }
        ctx.spawn_particles(tx, ty - 8.0, &def.accent_color, 4, 125.0);

        if !alive {
            self.ant_mobs.retain(|m| m.id != mob_id);
            let (next_wave, field_id) = {
                let ch = self.ant_challenge.as_mut().unwrap();
                ch.score += def.score_value;
                ch.wave += if self.ant_mobs.is_empty() { 1 } else { 0 };
                (ch.wave, ch.field_id)
            };
            let lang = ctx.get_save_state().resolved_language();
            let loc_ant_name = crate::i18n::ant_mob_variant_name(ctx.catalog(), kind, lang).to_string();
            ctx.play_sound(SimSound::Success);
            ctx.spawn_shockwave(tx, ty, 70.0, &def.accent_color);
            let pts_label = match lang {
                crate::types::AppLanguage::Ru => format!("+{} очк. ({loc_ant_name})", def.score_value),
                crate::types::AppLanguage::En => format!("+{} pts ({loc_ant_name})", def.score_value),
            };
            ctx.spawn_crit_text(tx, ty - 34.0, &pts_label, &def.accent_color);
            if self.ant_mobs.is_empty() {
                if let Ok(field) = get_field(ctx.catalog(), field_id).cloned() {
                    self.spawn_ant_wave(next_wave, &field, ctx);
                }
                ctx.play_sound(SimSound::AntWave);
                let pos = ctx.get_player_pos();
                let wave_label = match lang {
                    crate::types::AppLanguage::Ru => format!("ВОЛНА {next_wave}!"),
                    crate::types::AppLanguage::En => format!("WAVE {next_wave}!"),
                };
                ctx.spawn_crit_text(pos.x, pos.y - 86.0, &wave_label, "#FACC15");
            }
            ctx.emit_hud_snapshot();
        }
        true
    }

    pub fn damage_ant_target(
        &mut self,
        x: f64,
        y: f64,
        range: f64,
        dmg: f64,
        ctx: &mut dyn EngineRuntimeContext,
    ) -> bool {
        if !self.ant_challenge.as_ref().is_some_and(|c| c.active) || self.ant_mobs.is_empty() {
            return false;
        }
        let mut best_id: Option<u64> = None;
        let mut best_dist = f64::INFINITY;
        for mob in &self.ant_mobs {
            if mob.hp <= 0.0 {
                continue;
            }
            let d = (mob.x - x).hypot(mob.y - y);
            if d <= range + 22.0 && d < best_dist {
                best_dist = d;
                best_id = Some(mob.id);
            }
        }
        let Some(target_id) = best_id else {
            return false;
        };
        self.damage_ant_mob_by_id(target_id, dmg, ctx)
    }

    pub fn handle_player_defeat_in_challenge(
        &mut self,
        ctx: &mut dyn EngineRuntimeContext,
    ) -> bool {
        if !self.ant_challenge.as_ref().is_some_and(|c| c.active) {
            return false;
        }
        self.finish_ant_challenge(ctx, true);
        true
    }

    fn update_ant_challenge(
        &mut self,
        dt: f64,
        _save: &GameSaveState,
        ctx: &mut dyn EngineRuntimeContext,
    ) {
        let (field_id, wave, expired) = {
            let Some(ch) = self.ant_challenge.as_mut() else {
                return;
            };
            if !ch.active {
                return;
            }
            ch.remaining_sec -= dt;
            (ch.field_id, ch.wave, ch.remaining_sec <= 0.0)
        };
        if expired {
            self.finish_ant_challenge(ctx, false);
            return;
        }

        let pos = ctx.get_player_pos();
        let Ok(field) = get_field(ctx.catalog(), field_id).cloned() else {
            return;
        };
        for i in 0..self.ant_mobs.len() {
            if self.ant_mobs[i].hp <= 0.0 {
                continue;
            }
            let kind = self.ant_mobs[i].kind;
            let Some(def) = ctx.catalog().ant_mob_by_kind.get(&kind).cloned() else {
                continue;
            };
            let mut hit_player_dmg: Option<(f64, String)> = None;
            {
                let mob = &mut self.ant_mobs[i];
                mob.bob_phase += dt * 7.0;
                mob.hit_flash = (mob.hit_flash - dt).max(0.0);
                mob.attack_timer = (mob.attack_timer - dt).max(0.0);

                let dx = pos.x - mob.x;
                let dy = pos.y - mob.y;
                let dist = dx.hypot(dy);
                if dist > 30.0 && dist < 820.0 {
                    let step = dist.min(def.speed * dt);
                    mob.x += (dx / dist) * step;
                    mob.y += (dy / dist) * step;
                } else if dist >= 820.0 {
                    let hdx = field.cx - mob.x;
                    let hdy = field.cy - mob.y;
                    let hd = hdx.hypot(hdy);
                    if hd > 18.0 {
                        mob.x += (hdx / hd) * def.speed * 0.75 * dt;
                        mob.y += (hdy / hd) * def.speed * 0.75 * dt;
                    }
                }
                if dist <= 36.0
                    && mob.attack_timer <= 0.0
                    && (mob.kind == AntMobVariantKind::FlyingAnt
                        || ctx.get_player_altitude() < 38.0)
                {
                    mob.attack_timer = 1.15;
                    let dmg = js_round(def.damage * (1.0 + ((wave - 1) as f64) * 0.12));
                    let ant_name = crate::i18n::ant_mob_variant_name(
                        ctx.catalog(),
                        kind,
                        ctx.get_save_state().resolved_language(),
                    )
                    .to_string();
                    hit_player_dmg = Some((dmg, ant_name));
                }
            }
            if let Some((dmg, name)) = hit_player_dmg {
                ctx.damage_player(dmg, &name);
                if !self.ant_challenge.as_ref().is_some_and(|c| c.active) {
                    return;
                }
            }
        }
    }

    fn finish_ant_challenge(&mut self, ctx: &mut dyn EngineRuntimeContext, defeated: bool) {
        let Some(ch) = self.ant_challenge.take() else {
            return;
        };
        self.ant_mobs.clear();

        let r = ctx.random_f64();
        let now_ms = ctx.now_ms();
        let mut rng = dummy_rng();
        let mut outcome = None;
        ctx.mutate_save_with_env(&mut |cat, _, _, prev| {
            let res = apply_ant_challenge_rewards(
                cat,
                prev,
                ch.score as f64,
                now_ms,
                Some(r),
                &mut rng,
            );
            let next = res.state.clone();
            outcome = Some(res);
            next
        });
        let Some(res) = outcome else {
            return;
        };
        let s = res.summary;

        if defeated {
            ctx.set_player_pos(0.0, -20.0);
        }
        let lang = ctx.get_save_state().resolved_language();
        ctx.play_sound(SimSound::QuestComplete);
        let pos = ctx.get_player_pos();
        ctx.spawn_honey_orb_to_counter(pos.x, pos.y - 18.0);
        let item_pairs: Vec<(ItemId, u32)> = s.items.iter().map(|d| (d.item_id, d.count)).collect();
        let items_text = format_item_drop_summary(ctx.catalog(), &item_pairs, lang);
        let title = match lang {
            crate::types::AppLanguage::Ru => format!("{}: {} очк. (Волна {})", s.rank_label, s.score, ch.wave),
            crate::types::AppLanguage::En => format!("{}: {} pts (Wave {})", s.rank_label, s.score, ch.wave),
        };
        let sub = match lang {
            crate::types::AppLanguage::Ru => format!(
                "+{} мёда · +{} угощ. · +{} бил. · {items_text}",
                s.honey, s.treats, s.tickets
            ),
            crate::types::AppLanguage::En => format!(
                "+{} honey · +{} treats · +{} tkt · {items_text}",
                s.honey, s.treats, s.tickets
            ),
        };
        ctx.show_banner(&title, Some(&sub), "#EF4444", Some(4.2));
        ctx.emit_hud_snapshot();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::catalog::global_catalog;
    use crate::logic::{
        apply_buff_stack, create_initial_active_buffs, create_initial_save_state, get_item_count,
        get_total_defense_and_hp_bonuses,
    };
    use crate::systems::items::add_inventory_item;
    use crate::types::{
        ActiveBuffs, BeeSpeciesId, BossAmuletDropOffer, BossKind, BuffId, FieldId, GamePhase,
        GameSaveState, OwnedBee, PollenByColor, WorldPoint,
    };

    use super::super::ctx::{SimEvent, WorldCombatTarget, WorldCombatTargetKind};
    use super::super::entities::{
        AbilityTokenEntity, BeeActor, BossEntity, FlowerEntity, MobEntity,
    };

    struct TestCtx {
        catalog: &'static GameCatalog,
        save: GameSaveState,
        buffs: ActiveBuffs,
        phase: GamePhase,
        elapsed_sec: f64,
        now_ms: u64,
        player_pos: WorldPoint,
        next_id_val: u64,
        rng_values: Vec<f64>,
        rng_cursor: usize,
        events: Vec<SimEvent>,
        player_damage_log: Vec<(f64, String)>,
        player_defeated_in_challenge_flag: bool,
    }

    impl TestCtx {
        fn new(save: GameSaveState) -> Self {
            let catalog = global_catalog().expect("catalog");
            let buffs = create_initial_active_buffs(catalog);
            Self {
                catalog,
                save,
                buffs,
                phase: GamePhase::Playing,
                elapsed_sec: 10.0,
                now_ms: 1_700_000_000_000,
                player_pos: WorldPoint { x: 0.0, y: 0.0 },
                next_id_val: 1,
                rng_values: vec![0.15, 0.35, 0.55, 0.75, 0.25, 0.45, 0.65, 0.85],
                rng_cursor: 0,
                events: Vec::new(),
                player_damage_log: Vec::new(),
                player_defeated_in_challenge_flag: false,
            }
        }
    }

    impl EngineRuntimeContext for TestCtx {
        fn catalog(&self) -> &GameCatalog {
            self.catalog
        }
        fn random_f64(&mut self) -> f64 {
            let v = self.rng_values[self.rng_cursor % self.rng_values.len()];
            self.rng_cursor += 1;
            v
        }
        fn now_ms(&self) -> u64 {
            self.now_ms
        }
        fn get_phase(&self) -> GamePhase {
            self.phase
        }
        fn get_elapsed_sec(&self) -> f64 {
            self.elapsed_sec
        }
        fn get_player_pos(&self) -> WorldPoint {
            self.player_pos
        }
        fn set_player_pos(&mut self, x: f64, y: f64) {
            self.player_pos = WorldPoint { x, y };
        }
        fn get_last_move_dir(&self) -> WorldPoint {
            WorldPoint { x: 1.0, y: 0.0 }
        }
        fn is_player_walking(&self) -> bool {
            false
        }
        fn get_save_state(&self) -> &GameSaveState {
            &self.save
        }
        fn set_save_state(&mut self, updater: &mut dyn FnMut(&GameSaveState) -> GameSaveState) {
            self.save = updater(&self.save);
        }
        fn mutate_save_with_env(
            &mut self,
            updater: &mut dyn FnMut(&GameCatalog, &ActiveBuffs, f64, &GameSaveState) -> GameSaveState,
        ) {
            self.save = updater(self.catalog, &self.buffs, self.elapsed_sec, &self.save);
        }
        fn get_buffs(&self) -> &ActiveBuffs {
            &self.buffs
        }
        fn apply_buff(&mut self, id: BuffId) {
            self.buffs = apply_buff_stack(self.catalog, &self.buffs, id, self.elapsed_sec, None);
        }
        fn get_max_player_hp(&self, save: &GameSaveState) -> f64 {
            get_total_defense_and_hp_bonuses(self.catalog, Some(save)).max_hp_bonus
        }
        fn for_each_flower_in_box(
            &self,
            _min_x: f64,
            _max_x: f64,
            _min_y: f64,
            _max_y: f64,
            _cb: &mut dyn FnMut(&FlowerEntity) -> bool,
        ) {
        }
        fn get_active_flower_by_key(&self, _key: &str) -> Option<&FlowerEntity> {
            None
        }
        fn is_flower_accessible(&self, _f: &FlowerEntity, _save: &GameSaveState) -> bool {
            true
        }
        fn harvest_flower_by_key(
            &mut self,
            _key: &str,
            _raw_wanted_pollen: f64,
            _layer_break: u32,
        ) -> f64 {
            0.0
        }
        fn mark_flower_harvested_by_key(&mut self, _key: &str, _regrow_dur: f64) {}
        fn add_backpack_colors(&mut self, _added_by_color: PollenByColor) {}
        fn pulse_backpack(&mut self, _amount: f64) {}
        fn notify_backpack_full(&mut self) {}
        fn emit_colored_pollen_numbers(&mut self, _added_by_color: PollenByColor, _x: f64, _y: f64) {}
        fn push_event(&mut self, event: SimEvent) {
            self.events.push(event);
        }
        fn next_id(&mut self) -> u64 {
            let id = self.next_id_val;
            self.next_id_val += 1;
            id
        }
        fn on_player_defeated(&mut self) {
            self.events.push(SimEvent::PlayerDefeated);
        }
        fn handle_player_defeated_in_challenge(&mut self) -> bool {
            self.player_defeated_in_challenge_flag
        }
        fn on_boss_amulet_drop(&mut self, offer: BossAmuletDropOffer) {
            self.events.push(SimEvent::BossAmuletDrop(offer));
        }
        fn get_mobs(&self) -> &[MobEntity] {
            &[]
        }
        fn get_bosses(&self) -> &[BossEntity] {
            &[]
        }
        fn get_robo_mobs(&self) -> &[RoboMobEntity] {
            &[]
        }
        fn damage_mob_by_id(&mut self, _mob_id: &str, _dmg: f64) {}
        fn damage_boss_by_kind(&mut self, _boss_kind: BossKind, _dmg: f64) {}
        fn damage_robo_mob_by_id(&mut self, _mob_id: u64, _dmg: f64) {}
        fn damage_player(&mut self, dmg: f64, attacker_name: &str) {
            self.player_damage_log.push((dmg, attacker_name.to_string()));
        }
        fn spawn_ability_token_near_player(&mut self, _bee: &BeeActor) {}
        fn get_tokens(&self) -> &[AbilityTokenEntity] {
            &[]
        }
        fn activate_token_by_id(&mut self, _token_id: u64) {}
        fn get_active_field(&self, save: &GameSaveState) -> crate::error::CoreResult<FieldDef> {
            get_field(self.catalog, save.field_id).cloned()
        }
        fn is_player_on_field(&self) -> bool {
            true
        }
        fn is_converting(&self) -> bool {
            false
        }
        fn on_bee_converted_at_hive(
            &mut self,
            _bee: &BeeActor,
            _pollen_amount: f64,
            _cell_pos: WorldPoint,
        ) {
        }
        fn on_field_pollen_gathered(&mut self, _field_id: FieldId, _amount: f64) {}
        fn get_world_combat_targets(&self) -> Vec<WorldCombatTarget> {
            Vec::new()
        }
        fn apply_world_combat_target_damage(&mut self, _kind: WorldCombatTargetKind, _dmg: f64) {}
        fn try_attack_world_event_target(
            &mut self,
            _player_x: f64,
            _player_y: f64,
            _bee_x: f64,
            _bee_y: f64,
            _dmg: f64,
        ) -> bool {
            false
        }
    }

    fn make_save_with_bees(count: u32) -> GameSaveState {
        let cat = global_catalog().expect("catalog");
        let mut save = create_initial_save_state(cat, 1_700_000_000_000);
        save.hive_slots = count.max(10);
        save.bees = (0..count)
            .map(|i| OwnedBee {
                uid: format!("bee-{i}"),
                species_id: if i == 0 {
                    BeeSpeciesId::Fuzzy
                } else {
                    BeeSpeciesId::Basic
                },
                level: 4,
                xp: Some(0.0),
                hive_slot: Some(i),
                gifted: None,
            })
            .collect();
        save
    }

    #[test]
    fn plant_magic_bean_pop_sprout_and_collect_honey_drops() {
        let cat = global_catalog().expect("catalog");
        let mut save = make_save_with_bees(5);
        save = add_inventory_item(cat, &save, ItemId::MagicBean, 1);
        let mut ctx = TestCtx::new(save);
        let mut ctrl = WorldEventController::new();

        let dandelion = get_field(cat, FieldId::Dandelion).expect("dandelion").clone();
        ctx.player_pos = WorldPoint {
            x: dandelion.cx,
            y: dandelion.cy,
        };

        assert!(ctrl.plant_magic_bean(&dandelion, &mut ctx));
        assert_eq!(get_item_count(cat, ctx.get_save_state(), ItemId::MagicBean), 0);
        let sprout = ctrl.active_sprout.as_ref().expect("active sprout");
        let needed = sprout.pollen_max;

        // Pop the sprout via pollen gathered
        ctrl.on_field_pollen_gathered(FieldId::Dandelion, needed, &mut ctx);
        assert!(ctrl.active_sprout.is_none());
        assert_eq!(ctrl.honey_drops.len(), 4);
        assert!(ctx.get_save_state().honey > 0.0);

        // Move player onto first honey drop and collect it
        let drop_pos = WorldPoint {
            x: ctrl.honey_drops[0].x,
            y: ctrl.honey_drops[0].y,
        };
        ctx.player_pos = drop_pos;
        let honey_before = ctx.get_save_state().honey;
        let save_snap = ctx.get_save_state().clone();
        ctrl.update(0.5, &save_snap, &mut ctx);
        assert_eq!(ctrl.honey_drops.len(), 3);
        assert!(ctx.get_save_state().honey > honey_before);
    }

    #[test]
    fn honeystorm_meteor_shower_and_gumdrop_rain_flow() {
        let mut save = make_save_with_bees(10);
        let mut ctx = TestCtx::new(save.clone());
        let mut ctrl = WorldEventController::new();

        assert!(ctrl.start_honeystorm(&mut ctx));
        assert!(ctrl.honeystorm_remaining_sec > 0.0);
        save = ctx.get_save_state().clone();
        ctrl.update(0.2, &save, &mut ctx);
        assert_eq!(ctrl.honey_drops.len(), 2);

        assert!(ctrl.start_meteor_shower(&mut ctx));
        assert!(ctrl.meteor_shower_remaining_sec > 0.0);
        save = ctx.get_save_state().clone();
        ctrl.update(0.3, &save, &mut ctx);
        assert_eq!(ctrl.meteors.len(), 1);
        // Land and collect meteor
        let mx = ctrl.meteors[0].x;
        let my = ctrl.meteors[0].y;
        ctx.player_pos = WorldPoint { x: mx, y: my };
        save = ctx.get_save_state().clone();
        ctrl.update(1.0, &save, &mut ctx);
        assert!(ctrl.meteors[0].landed);
        save = ctx.get_save_state().clone();
        let honey_before = save.honey;
        ctrl.update(0.1, &save, &mut ctx);
        assert!(ctrl.meteors.is_empty());
        assert!(ctx.get_save_state().honey > honey_before);

        assert!(ctrl.start_gumdrop_rain(&mut ctx));
        assert!(ctrl.gumdrop_rain_remaining_sec > 0.0);
        save = ctx.get_save_state().clone();
        ctrl.update(0.2, &save, &mut ctx);
        assert_eq!(ctrl.gumdrops.len(), 2);
        ctx.player_pos = WorldPoint {
            x: ctrl.gumdrops[0].x,
            y: ctrl.gumdrops[0].y,
        };
        save = ctx.get_save_state().clone();
        ctrl.update(0.4, &save, &mut ctx);
        assert_eq!(ctrl.gumdrops.len(), 1);
        assert!(ctx
            .get_buffs()
            .get(&BuffId::GumdropsBoost)
            .is_some_and(|b| b.stacks >= 1));
    }

    #[test]
    fn stick_bug_totems_shield_wave_scaling_and_finish_rewards() {
        let save = make_save_with_bees(10);
        let mut ctx = TestCtx::new(save);
        let mut ctrl = WorldEventController::new();

        assert!(ctrl.start_stick_bug(&mut ctx));
        assert!(ctrl.stick_bug.as_ref().is_some_and(|b| b.active));
        assert_eq!(ctrl.stick_totems.len(), 2);

        // Shielded bug takes halved damage
        let bx = ctrl.stick_bug.as_ref().unwrap().x;
        let by = ctrl.stick_bug.as_ref().unwrap().y;
        let bug_hp_before = ctrl.stick_bug.as_ref().unwrap().hp;
        assert!(ctrl.damage_stick_target(bx, by, 60.0, 100.0, &mut ctx));
        assert_eq!(ctrl.stick_bug.as_ref().unwrap().hp, bug_hp_before - 50.0);

        // Break both totems
        let totem_ids: Vec<u64> = ctrl.stick_totems.iter().map(|t| t.id).collect();
        for tid in totem_ids {
            let hp = ctrl.stick_totems.iter().find(|t| t.id == tid).unwrap().hp;
            assert!(ctrl.damage_stick_totem_by_id(tid, hp + 10.0, &mut ctx));
        }
        assert!(ctrl.stick_totems.is_empty());

        // Defeat wave 1 -> wave 2 spawns totems
        let rem_hp = ctrl.stick_bug.as_ref().unwrap().hp;
        assert!(ctrl.damage_stick_bug(rem_hp + 10.0, &mut ctx));
        let bug = ctrl.stick_bug.as_ref().unwrap();
        assert_eq!(bug.wave, 2);
        assert_eq!(ctrl.stick_totems.len(), 2);

        // Expire Stick Bug timer -> finishes challenge and awards rewards
        let save_snap = ctx.get_save_state().clone();
        let remaining = ctrl.stick_bug.as_ref().unwrap().remaining_sec;
        ctrl.update(remaining + 0.1, &save_snap, &mut ctx);
        assert!(ctrl.stick_bug.is_none());
        assert!(ctrl.stick_totems.is_empty());
        assert!(ctx.get_save_state().honey > 0.0);
    }

    #[test]
    fn robo_challenge_round_and_upgrades_progression() {
        let cat = global_catalog().expect("catalog");
        let mut save = make_save_with_bees(15);
        save = add_inventory_item(cat, &save, ItemId::RoboPass, 1);
        save.cogs = Some(100);
        let mut ctx = TestCtx::new(save);
        let mut ctrl = WorldEventController::new();

        assert!(ctrl.start_robo_challenge(&mut ctx));
        let run1 = ctx
            .get_save_state()
            .robo_challenge
            .as_ref()
            .and_then(|r| r.active_run.as_ref())
            .expect("active robo run")
            .clone();
        assert_eq!(run1.round, 1);
        assert_eq!(run1.phase, RoboRunPhase::Round);

        // Spawn robo mob via update
        let save_snap = ctx.get_save_state().clone();
        ctrl.update(1.0, &save_snap, &mut ctx);
        assert_eq!(ctrl.robo_mobs.len(), 1);

        // Kill enough mobs + gather enough pollen -> stays in Round until explicit completion
        for _ in 0..run1.target_mobs {
            if ctrl.robo_mobs.is_empty() {
                let s = ctx.get_save_state().clone();
                ctrl.update(2.0, &s, &mut ctx);
            }
            if let Some(mob) = ctrl.robo_mobs.first().cloned() {
                ctrl.damage_robo_mob_by_id(mob.id, mob.max_hp + 50.0, &mut ctx);
            }
        }
        ctrl.on_field_pollen_gathered(run1.target_field_id, run1.target_pollen + 10.0, &mut ctx);
        {
            let run_ready = ctx
                .get_save_state()
                .robo_challenge
                .as_ref()
                .and_then(|r| r.active_run.as_ref())
                .expect("ready round");
            assert_eq!(run_ready.phase, RoboRunPhase::Round);
            assert!(is_robo_round_objective_met(Some(run_ready)));
        }

        // Explicit round completion moves to UpgradeChoice
        assert!(ctrl.complete_robo_round_now(&mut ctx));
        let run_after = ctx
            .get_save_state()
            .robo_challenge
            .as_ref()
            .and_then(|r| r.active_run.as_ref())
            .expect("upgrade choice")
            .clone();
        assert_eq!(run_after.phase, RoboRunPhase::UpgradeChoice);
        assert!(!run_after.offered_upgrades.is_empty());

        assert!(ctrl.reroll_robo_upgrades(&mut ctx));
        let offered_upgrade = ctx
            .get_save_state()
            .robo_challenge
            .as_ref()
            .and_then(|r| r.active_run.as_ref())
            .unwrap()
            .offered_upgrades[0];
        assert!(ctrl.buy_robo_upgrade(offered_upgrade, &mut ctx));
        {
            let after_buy = ctx
                .get_save_state()
                .robo_challenge
                .as_ref()
                .and_then(|r| r.active_run.as_ref())
                .unwrap();
            assert_eq!(after_buy.phase, RoboRunPhase::UpgradeChoice);
            assert!(after_buy.offered_upgrades.is_empty());
        }

        // Explicit start of Round 2
        assert!(ctrl.start_next_robo_round_now(&mut ctx));
        let run2 = ctx
            .get_save_state()
            .robo_challenge
            .as_ref()
            .and_then(|r| r.active_run.as_ref())
            .unwrap()
            .clone();
        assert_eq!(run2.round, 2);
        assert_eq!(run2.phase, RoboRunPhase::Round);

        assert!(ctrl.abandon_robo_challenge(&mut ctx));
        assert!(ctx
            .get_save_state()
            .robo_challenge
            .as_ref()
            .and_then(|r| r.active_run.as_ref())
            .is_none());
    }

    #[test]
    fn ant_challenge_waves_and_defeat_handling() {
        let cat = global_catalog().expect("catalog");
        let mut save = make_save_with_bees(10);
        save = add_inventory_item(cat, &save, ItemId::AntPass, 1);
        let mut ctx = TestCtx::new(save);
        let mut ctrl = WorldEventController::new();

        assert!(ctrl.start_ant_challenge(&mut ctx));
        assert_eq!(ctrl.ant_challenge.as_ref().unwrap().wave, 1);
        assert_eq!(ctrl.ant_mobs.len(), 3);

        // Clear wave 1 -> spawns wave 2
        let wave1_ids: Vec<u64> = ctrl.ant_mobs.iter().map(|m| m.id).collect();
        for id in wave1_ids {
            let hp = ctrl.ant_mobs.iter().find(|m| m.id == id).unwrap().hp;
            assert!(ctrl.damage_ant_mob_by_id(id, hp + 50.0, &mut ctx));
        }
        let ch = ctrl.ant_challenge.as_ref().expect("ant challenge");
        assert_eq!(ch.wave, 2);
        assert!(ch.score > 0);
        assert_eq!(ctrl.ant_mobs.len(), 4);

        // Player defeat in challenge ends run and resets position
        assert!(ctrl.handle_player_defeat_in_challenge(&mut ctx));
        assert!(ctrl.ant_challenge.is_none());
        assert!(ctrl.ant_mobs.is_empty());
        assert_eq!(ctx.get_player_pos(), WorldPoint { x: 0.0, y: -20.0 });
        assert!(ctx.get_save_state().honey > 0.0);
    }
}

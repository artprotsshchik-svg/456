//! Контроллер жетонов способностей пчёл (1:1 порт `src/game/engine/TokenController.ts` L1–597).

use std::f64::consts::PI;

use crate::logic::{
    add_colored_pollen_batch, add_direct_honey, add_inventory_item, add_tabby_love_stack,
    get_bee_ability_duration_multiplier, get_bee_ability_power_multiplier,
    get_color_pollen_buff_multiplier, get_digital_drive_bonuses, get_field_at,
    get_gather_coefficient, get_gifted_bonuses, get_nearest_field,
    get_swarm_attack_multiplier, is_backpack_full,
};
use crate::math::js_round;
use crate::types::{
    AbilityKind, BossKind, BuffId, FieldId, ItemId, PollenByColor, PollenColor, WorldPoint,
};

use super::ctx::{EngineRuntimeContext, SimAbilitySound, SimSound};
use super::entities::{AbilityTokenEntity, BeeActor, FloatGroupKey, FlowerEntity};

#[derive(Default)]
struct CollectFlowersOptions<'a> {
    instant_convert_ratio: f64,
    direct_honey_ratio: f64,
    target_color_bonus: Option<(PollenColor, f64, f64)>,
    fx_color: Option<&'a str>,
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

/// Управляет спавном, притяжением, подбором и эффектами жетонов способностей пчёл.
#[derive(Debug, Clone, Default)]
pub struct TokenController {
    pub tokens: Vec<AbilityTokenEntity>,
}

impl TokenController {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn clear(&mut self) {
        self.tokens.clear();
    }

    pub fn spawn_near_player(&mut self, bee: &BeeActor, ctx: &mut dyn EngineRuntimeContext) {
        if self.tokens.len() >= 10 {
            return;
        }
        let Some(species) = ctx.catalog().bee_species.get(&bee.species_id).cloned() else {
            return;
        };
        let pool = &species.token_pool;
        let pool_sample = ctx.random_f64();
        let kind = if pool.is_empty() {
            AbilityKind::PollenMark
        } else {
            let idx = (pool_sample * (pool.len() as f64)).floor() as usize;
            pool.get(idx).copied().unwrap_or(AbilityKind::PollenMark)
        };
        let Some(meta) = ctx.catalog().bees.token_meta.get(&kind).cloned() else {
            return;
        };

        let pos = ctx.get_player_pos();
        let angle = ctx.random_f64() * PI * 2.0;
        let dist = 95.0 + ctx.random_f64() * 165.0;
        let x = pos.x + angle.cos() * dist;
        let y = pos.y + angle.sin() * dist;
        let id = ctx.next_id();

        self.tokens.push(AbilityTokenEntity {
            id,
            kind,
            species_id: species.id,
            bee_level: bee.level.max(1),
            x,
            y,
            label: meta.label,
            color: meta.color.clone(),
            life: 10.5,
            pulse: 0.0,
        });

        ctx.spawn_particles(x, y, &meta.color, 4, 80.0);
    }

    pub fn update(&mut self, dt: f64, ctx: &mut dyn EngineRuntimeContext) {
        let pos = ctx.get_player_pos();
        let token_magnet_range = 110.0;
        let token_magnet_speed = 245.0;

        let mut i = self.tokens.len();
        while i > 0 {
            i -= 1;
            let dx;
            let dy;
            let dist;
            let expired;
            {
                let token = &mut self.tokens[i];
                token.life -= dt;
                token.pulse += dt * 5.0;
                dx = pos.x - token.x;
                dy = pos.y - token.y;
                dist = dx.hypot(dy);
                if dist > 48.0 && dist <= token_magnet_range {
                    let pull = dist.min(token_magnet_speed * dt);
                    token.x += (dx / dist) * pull;
                    token.y += (dy / dist) * pull;
                }
                expired = token.life <= 0.0;
            }
            if dist <= 52.0 {
                let token = self.tokens.remove(i);
                self.activate_token(&token, ctx);
                i = i.min(self.tokens.len());
                continue;
            }
            if expired {
                self.tokens.remove(i);
            }
        }
    }

    pub fn collect_tokens_in_radius(
        &mut self,
        origin_x: f64,
        origin_y: f64,
        radius: f64,
        ctx: &mut dyn EngineRuntimeContext,
    ) -> bool {
        let mut grabbed = false;
        let mut i = self.tokens.len();
        while i > 0 {
            i -= 1;
            let within = {
                let t = &self.tokens[i];
                (t.x - origin_x).hypot(t.y - origin_y) <= radius
            };
            if within {
                let t = self.tokens.remove(i);
                self.activate_token(&t, ctx);
                i = i.min(self.tokens.len());
                grabbed = true;
            }
        }
        grabbed
    }

    fn collect_flowers_list(
        &self,
        flowers: &[FlowerEntity],
        base_power: f64,
        field_pollen_mult: f64,
        ctx: &mut dyn EngineRuntimeContext,
        options: &CollectFlowersOptions<'_>,
    ) {
        let save = ctx.get_save_state().clone();
        let buffs = ctx.get_buffs().clone();
        let elapsed_sec = ctx.get_elapsed_sec();
        let now_ms = ctx.now_ms();
        let player_pos = ctx.get_player_pos();
        let field = match get_field_at(ctx.catalog(), player_pos.x, player_pos.y) {
            Some(f) => f.clone(),
            None => match get_nearest_field(ctx.catalog(), player_pos.x, player_pos.y) {
                Ok(f) => f.clone(),
                Err(_) => return,
            },
        };

        let mut batch = PollenByColor::default();
        let mut direct_honey = 0.0_f64;

        for f in flowers {
            if f.pollen <= 0.5 || !ctx.is_flower_accessible(f, &save) {
                continue;
            }
            let color_buff = get_color_pollen_buff_multiplier(
                ctx.catalog(),
                Some(&buffs),
                f.pollen_color,
                elapsed_sec,
                Some(&save),
                Some(f.field_id),
                now_ms,
            );
            let mult = match options.target_color_bonus {
                Some((target, match_mult, other_mult)) => {
                    if f.pollen_color == target {
                        match_mult
                    } else {
                        other_mult
                    }
                }
                None => 1.0,
            };
            let raw_wanted = base_power * color_buff * mult;
            let max_p = f.max_pollen.max(1.0);
            let wanted = if f.pollen <= max_p * 0.18 || f.pollen <= 2.5 {
                raw_wanted
            } else {
                raw_wanted.min((max_p * 0.24).max(2.0))
            };
            let raw_take = ctx.harvest_flower_by_key(&f.key, wanted, 1);
            let _ = field_pollen_mult;
            let ic_ratio = options.instant_convert_ratio.clamp(0.0, 0.95);
            let instant_honey = raw_take * ic_ratio;
            let backpack_pollen = raw_take - instant_honey;
            match f.pollen_color {
                PollenColor::White => batch.white += backpack_pollen,
                PollenColor::Blue => batch.blue += backpack_pollen,
                PollenColor::Red => batch.red += backpack_pollen,
            }
            direct_honey += instant_honey + raw_take * options.direct_honey_ratio;
            if let Some(fx_color) = options.fx_color {
                ctx.spawn_particles(f.x, f.y - 6.0, fx_color, 2, 110.0);
            }
        }

        let total_batch = batch.white + batch.blue + batch.red;
        if total_batch > 0.0 || direct_honey > 0.0 {
            let mut added = 0.0_f64;
            let mut added_by_color = PollenByColor::default();
            let rounded_honey = js_round(direct_honey);
            ctx.mutate_save_with_env(&mut |catalog, cur_buffs, cur_elapsed, prev| {
                let mut next = prev.clone();
                if total_batch > 0.0 {
                    let res =
                        add_colored_pollen_batch(catalog, &next, &batch, Some(cur_buffs), cur_elapsed);
                    added = res.added;
                    added_by_color = res.added_by_color;
                    next = res.state;
                }
                if rounded_honey > 0.0 {
                    next = add_direct_honey(&next, rounded_honey);
                }
                next
            });
            if added > 0.0 {
                ctx.add_backpack_colors(added_by_color);
                ctx.pulse_backpack(0.9);
                ctx.on_field_pollen_gathered(field.id, added);
                let p = ctx.get_player_pos();
                ctx.emit_colored_pollen_numbers(added_by_color, p.x, p.y - 32.0);
            }
            if rounded_honey > 0.0 {
                let p = ctx.get_player_pos();
                ctx.spawn_routine_grouped_text(
                    p.x + 12.0,
                    p.y - 64.0,
                    rounded_honey,
                    FloatGroupKey::Honey,
                    "#FACC15",
                );
            }
        }
    }

    pub fn activate_token(&mut self, token: &AbilityTokenEntity, ctx: &mut dyn EngineRuntimeContext) {
        let save = ctx.get_save_state().clone();
        let field = match get_field_at(ctx.catalog(), token.x, token.y) {
            Some(f) => f.clone(),
            None => match get_nearest_field(ctx.catalog(), token.x, token.y) {
                Ok(f) => f.clone(),
                Err(_) => return,
            },
        };

        ctx.set_save_state(&mut |prev| {
            let mut next = prev.clone();
            next.stats.abilities_triggered += 1;
            next
        });

        let coeff = get_gather_coefficient(ctx.catalog(), &save);
        let gifted = get_gifted_bonuses(&save.bees);
        let buffs = ctx.get_buffs().clone();
        let elapsed_sec = ctx.get_elapsed_sec();
        let now_ms = ctx.now_ms();
        let attack_mult =
            get_swarm_attack_multiplier(ctx.catalog(), Some(&buffs), &save.bees, elapsed_sec, Some(&save));
        let bee_level = token.bee_level.max(1);
        let ability_level_mult = get_bee_ability_power_multiplier(ctx.catalog(), bee_level);
        let buff_dur_mult = get_bee_ability_duration_multiplier(ctx.catalog(), bee_level);
        let apply_scaled_buff = |ctx: &mut dyn EngineRuntimeContext, buff_id: BuffId| {
            let scaled_dur = ctx
                .catalog()
                .bees
                .buff_meta
                .get(&buff_id)
                .map(|m| m.duration_sec * buff_dur_mult);
            ctx.apply_buff_with_duration(buff_id, scaled_dur);
        };

        if token.kind == AbilityKind::Bomb {
            ctx.play_sound(SimSound::Ability(SimAbilitySound::Bomb));
            ctx.add_trauma(0.3);
            let bomb_radius = 165.0_f64;
            ctx.spawn_shockwave(token.x, token.y, bomb_radius, "#FB923C");
            ctx.spawn_particles(token.x, token.y, "#FB923C", 10, 175.0);

            let mut batch = PollenByColor::default();
            let bomb_bonus = 1.0 + gifted.bomb_pollen_bonus;
            let r_sq = bomb_radius * bomb_radius;
            let burst_amount = 22.0 * coeff * field.bomber_mult * bomb_bonus * ability_level_mult;

            if !is_backpack_full(ctx.catalog(), &save, Some(&buffs), elapsed_sec) {
                let mut candidates: Vec<(String, PollenColor, FieldId, f64, f64)> = Vec::new();
                {
                    let ro_ctx: &dyn EngineRuntimeContext = ctx;
                    ro_ctx.for_each_flower_in_box(
                        token.x - bomb_radius,
                        token.x + bomb_radius,
                        token.y - bomb_radius,
                        token.y + bomb_radius,
                        &mut |f| {
                            if f.pollen <= 0.5 || !ro_ctx.is_flower_accessible(f, &save) {
                                return true;
                            }
                            let dx = f.x - token.x;
                            let dy = f.y - token.y;
                            if dx * dx + dy * dy <= r_sq {
                                candidates.push((
                                    f.key.clone(),
                                    f.pollen_color,
                                    f.field_id,
                                    f.pollen,
                                    f.max_pollen.max(1.0),
                                ));
                            }
                            true
                        },
                    );
                }
                for (fkey, fcolor, ffield_id, fpollen, fmax_pollen) in candidates {
                    let color_buff = get_color_pollen_buff_multiplier(
                        ctx.catalog(),
                        Some(&buffs),
                        fcolor,
                        elapsed_sec,
                        Some(&save),
                        Some(ffield_id),
                        now_ms,
                    );
                    let red_bomb_bonus = if fcolor == PollenColor::Red {
                        1.0 + gifted.red_bomb_pollen_bonus
                    } else {
                        1.0
                    };
                    let blue_ability_bonus = if fcolor == PollenColor::Blue {
                        1.0 + gifted.blue_ability_pollen_bonus
                    } else {
                        1.0
                    };
                    let raw_bomb = burst_amount * color_buff * red_bomb_bonus * blue_ability_bonus;
                    let wanted = if fpollen <= fmax_pollen * 0.18 || fpollen <= 2.5 {
                        raw_bomb
                    } else {
                        raw_bomb.min((fmax_pollen * 0.25).max(2.0))
                    };
                    let take = ctx.harvest_flower_by_key(&fkey, wanted, 1);
                    match fcolor {
                        PollenColor::White => batch.white += take,
                        PollenColor::Blue => batch.blue += take,
                        PollenColor::Red => batch.red += take,
                    }
                }
            }

            let mob_ids: Vec<String> = ctx
                .get_mobs()
                .iter()
                .filter(|m| m.hp > 0.0 && (m.x - token.x).hypot(m.y - token.y) <= 215.0)
                .map(|m| m.id.clone())
                .collect();
            for mob_id in mob_ids {
                ctx.damage_mob_by_id(&mob_id, burst_amount * 1.45 * attack_mult);
            }
            // TS-QUIRK: Bomb проверяет `boss.hp > 0` без `boss.active`.
            let boss_kinds: Vec<BossKind> = ctx
                .get_bosses()
                .iter()
                .filter(|b| b.hp > 0.0 && (b.x - token.x).hypot(b.y - token.y) <= 240.0)
                .map(|b| b.kind)
                .collect();
            for boss_kind in boss_kinds {
                ctx.damage_boss_by_kind(boss_kind, burst_amount * 1.6 * attack_mult);
            }
            let robo_ids: Vec<u64> = ctx
                .get_robo_mobs()
                .iter()
                .filter(|rm| rm.hp > 0.0 && (rm.x - token.x).hypot(rm.y - token.y) <= 225.0)
                .map(|rm| rm.id)
                .collect();
            for rm_id in robo_ids {
                ctx.damage_robo_mob_by_id(rm_id, burst_amount * 1.55 * attack_mult);
            }

            let total_burst = batch.white + batch.blue + batch.red;
            if total_burst > 0.0 {
                let mut added = 0.0_f64;
                let mut added_by_color = PollenByColor::default();
                ctx.mutate_save_with_env(&mut |catalog, _cur_buffs, _cur_elapsed, prev| {
                    let res =
                        add_colored_pollen_batch(catalog, prev, &batch, Some(&buffs), elapsed_sec);
                    added = res.added;
                    added_by_color = res.added_by_color;
                    res.state
                });
                if added > 0.0 {
                    ctx.add_backpack_colors(added_by_color);
                    ctx.pulse_backpack(1.0);
                    ctx.on_field_pollen_gathered(field.id, added);
                    ctx.emit_colored_pollen_numbers(added_by_color, token.x, token.y - 24.0);
                }
            }
            return;
        }

        if token.kind == AbilityKind::TabbyLove {
            ctx.play_sound(SimSound::Ability(SimAbilitySound::Bolt));
            let mut next_stacks = save.tabby_love_stacks.unwrap_or(0);
            ctx.mutate_save_with_env(&mut |catalog, _buffs, _elapsed, prev| {
                let updated = add_tabby_love_stack(catalog, prev, 1);
                next_stacks = updated.tabby_love_stacks.unwrap_or(next_stacks);
                updated
            });
            let mut scratch_flowers = Vec::new();
            {
                let ro_ctx: &dyn EngineRuntimeContext = ctx;
                ro_ctx.for_each_flower_in_box(
                    token.x - 175.0,
                    token.x + 175.0,
                    token.y - 175.0,
                    token.y + 175.0,
                    &mut |f| {
                        if f.pollen > 0.5 && ro_ctx.is_flower_accessible(f, &save) {
                            scratch_flowers.push(f.clone());
                        }
                        true
                    },
                );
            }
            scratch_flowers.truncate(8);
            let love_mult = 1.0 + (next_stacks as f64) * 0.01;
            self.collect_flowers_list(
                &scratch_flowers,
                18.0 * coeff * love_mult * ability_level_mult,
                1.0,
                ctx,
                &CollectFlowersOptions {
                    fx_color: Some("#FB923C"),
                    ..CollectFlowersOptions::default()
                },
            );
            ctx.spawn_shockwave(token.x, token.y, 170.0, "#FB923C");
            ctx.spawn_particles(token.x, token.y, "#FB923C", 10, 175.0);
            let lang = save.resolved_language();
            let love_label = match lang {
                crate::types::AppLanguage::Ru => format!("КОШАЧЬЯ ЛЮБОВЬ ×{next_stacks}!"),
                crate::types::AppLanguage::En => format!("TABBY LOVE ×{next_stacks}!"),
            };
            ctx.spawn_crit_text(
                token.x,
                token.y - 30.0,
                &love_label,
                "#FB923C",
            );
            ctx.emit_hud_snapshot();
            return;
        }

        if token.kind == AbilityKind::Beamstorm {
            let lang = save.resolved_language();
            ctx.play_sound(SimSound::Ability(SimAbilitySound::Bolt));
            ctx.trigger_electric_flash(0.22);
            let mut candidates = Vec::new();
            {
                let ro_ctx: &dyn EngineRuntimeContext = ctx;
                ro_ctx.for_each_flower_in_box(
                    token.x - 320.0,
                    token.x + 320.0,
                    token.y - 320.0,
                    token.y + 320.0,
                    &mut |f| {
                        if f.pollen > 0.5 && ro_ctx.is_flower_accessible(f, &save) {
                            candidates.push(f.clone());
                        }
                        true
                    },
                );
            }
            candidates.truncate(12);
            for f in candidates.iter().take(6) {
                ctx.spawn_lightning(
                    vec![
                        WorldPoint {
                            x: token.x,
                            y: token.y - 80.0,
                        },
                        WorldPoint { x: f.x, y: f.y },
                    ],
                    "#FEF08A",
                );
            }
            self.collect_flowers_list(
                &candidates,
                26.0 * coeff * ability_level_mult,
                1.0,
                ctx,
                &CollectFlowersOptions {
                    instant_convert_ratio: 0.15,
                    fx_color: Some("#FEF08A"),
                    ..CollectFlowersOptions::default()
                },
            );
            ctx.spawn_shockwave(token.x, token.y, 265.0, "#FEF08A");
            ctx.spawn_crit_text(
                token.x,
                token.y - 34.0,
                crate::i18n::pick(lang, "СВЕТОВОЙ ЛИВЕНЬ!", "BEAMSTORM!"),
                "#FEF08A",
            );
            ctx.emit_hud_snapshot();
            return;
        }

        if token.kind == AbilityKind::GumdropBarrage {
            let lang = save.resolved_language();
            ctx.play_sound(SimSound::Ability(SimAbilitySound::Bolt));
            apply_scaled_buff(ctx, BuffId::GumdropsBoost);
            let mut candidates = Vec::new();
            {
                let ro_ctx: &dyn EngineRuntimeContext = ctx;
                ro_ctx.for_each_flower_in_box(
                    token.x - 270.0,
                    token.x + 270.0,
                    token.y - 270.0,
                    token.y + 270.0,
                    &mut |f| {
                        if f.pollen > 0.5 && ro_ctx.is_flower_accessible(f, &save) {
                            candidates.push(f.clone());
                        }
                        true
                    },
                );
            }
            candidates.truncate(10);
            self.collect_flowers_list(
                &candidates,
                24.0 * coeff * ability_level_mult,
                1.0,
                ctx,
                &CollectFlowersOptions {
                    direct_honey_ratio: 0.25,
                    fx_color: Some("#F472B6"),
                    ..CollectFlowersOptions::default()
                },
            );
            ctx.spawn_shockwave(token.x, token.y, 225.0, "#F472B6");
            ctx.spawn_particles(token.x, token.y, "#F472B6", 12, 165.0);
            ctx.spawn_crit_text(
                token.x,
                token.y - 30.0,
                crate::i18n::pick(lang, "ЖВАЧНЫЙ ЗАЛП!", "GUMDROP BARRAGE!"),
                "#F472B6",
            );
            ctx.emit_hud_snapshot();
            return;
        }

        if token.kind == AbilityKind::RedPulse || token.kind == AbilityKind::BluePulse {
            let lang = save.resolved_language();
            let is_red = token.kind == AbilityKind::RedPulse;
            let fx_color = if is_red { "#EF4444" } else { "#3B82F6" };
            let target_color = if is_red {
                PollenColor::Red
            } else {
                PollenColor::Blue
            };
            ctx.play_sound(SimSound::Ability(SimAbilitySound::Bolt));
            apply_scaled_buff(
                ctx,
                if is_red {
                    BuffId::RedBoost
                } else {
                    BuffId::BlueBoost
                },
            );
            let mut candidates = Vec::new();
            {
                let ro_ctx: &dyn EngineRuntimeContext = ctx;
                ro_ctx.for_each_flower_in_box(
                    token.x - 295.0,
                    token.x + 295.0,
                    token.y - 295.0,
                    token.y + 295.0,
                    &mut |f| {
                        if f.pollen > 0.5 && ro_ctx.is_flower_accessible(f, &save) {
                            candidates.push(f.clone());
                        }
                        true
                    },
                );
            }
            candidates.sort_by_key(|f| if f.pollen_color == target_color { 0u8 } else { 1u8 });
            candidates.truncate(14);
            self.collect_flowers_list(
                &candidates,
                22.0 * coeff * ability_level_mult,
                1.0,
                ctx,
                &CollectFlowersOptions {
                    target_color_bonus: Some((target_color, 1.6, 0.9)),
                    fx_color: Some(fx_color),
                    ..CollectFlowersOptions::default()
                },
            );
            ctx.spawn_shockwave(token.x, token.y, 265.0, fx_color);
            ctx.spawn_crit_text(
                token.x,
                token.y - 30.0,
                if is_red {
                    crate::i18n::pick(lang, "КРАСНЫЙ ИМПУЛЬС!", "RED PULSE!")
                } else {
                    crate::i18n::pick(lang, "СИНИЙ ИМПУЛЬС!", "BLUE PULSE!")
                },
                fx_color,
            );
            ctx.emit_hud_snapshot();
            return;
        }

        if token.kind == AbilityKind::FestiveGift {
            let lang = save.resolved_language();
            ctx.play_sound(SimSound::Success);
            apply_scaled_buff(ctx, BuffId::FestiveBlessing);
            let honey_gift = 40.0_f64.max(js_round(
                (save.bees.len() as f64) * 22.0 * field.honey_mult * ability_level_mult,
            ));
            let got_ticket = if ctx.random_f64() < 0.25 { 1.0 } else { 0.0 };
            ctx.mutate_save_with_env(&mut |catalog, _buffs, _elapsed, prev| {
                let mut next = add_direct_honey(prev, honey_gift);
                next = add_inventory_item(catalog, &next, ItemId::Treat, 2);
                if got_ticket > 0.0 {
                    next.tickets += got_ticket;
                }
                next
            });
            ctx.spawn_shockwave(token.x, token.y, 215.0, "#22C55E");
            ctx.spawn_particles(token.x, token.y, "#EF4444", 10, 175.0);
            ctx.spawn_particles(token.x, token.y, "#22C55E", 10, 175.0);
            let ticket_suffix = if got_ticket > 0.0 {
                crate::i18n::pick(lang, " +1 билет", " +1 ticket")
            } else {
                ""
            };
            let gift_label = match lang {
                crate::types::AppLanguage::Ru => {
                    format!("ПОДАРОК! +{} мёда{ticket_suffix}", honey_gift as u64)
                }
                crate::types::AppLanguage::En => {
                    format!("FESTIVE GIFT! +{} honey{ticket_suffix}", honey_gift as u64)
                }
            };
            ctx.spawn_crit_text(
                token.x,
                token.y - 34.0,
                &gift_label,
                "#4ADE80",
            );
            ctx.emit_hud_snapshot();
            return;
        }

        if token.kind == AbilityKind::MindHack {
            let lang = save.resolved_language();
            ctx.play_sound(SimSound::Ability(SimAbilitySound::Bolt));
            ctx.trigger_electric_flash(0.24);
            apply_scaled_buff(ctx, BuffId::Focus);
            let digital = get_digital_drive_bonuses(ctx.catalog(), Some(&save));
            let glitched_drives = save
                .robo_challenge
                .as_ref()
                .and_then(|rc| rc.digital_enhancements.as_ref())
                .map(|de| de.glitched_drives)
                .unwrap_or(0);
            let max_targets = 12usize + (glitched_drives / 2) as usize;
            let mut candidates = Vec::new();
            {
                let ro_ctx: &dyn EngineRuntimeContext = ctx;
                ro_ctx.for_each_flower_in_box(
                    token.x - 305.0,
                    token.x + 305.0,
                    token.y - 305.0,
                    token.y + 305.0,
                    &mut |f| {
                        if f.pollen > 0.5 && ro_ctx.is_flower_accessible(f, &save) {
                            candidates.push(f.clone());
                        }
                        true
                    },
                );
            }
            candidates.truncate(max_targets);
            for f in candidates.iter().take(5) {
                ctx.spawn_lightning(
                    vec![
                        WorldPoint {
                            x: token.x,
                            y: token.y - 24.0,
                        },
                        WorldPoint { x: f.x, y: f.y },
                    ],
                    "#22D3EE",
                );
            }
            let power_mult = 1.0 + digital.pollen_bonus;
            self.collect_flowers_list(
                &candidates,
                26.0 * coeff * power_mult * ability_level_mult,
                1.0,
                ctx,
                &CollectFlowersOptions {
                    instant_convert_ratio: 0.65_f64.min(0.22 + digital.instant_convert_ratio * 2.0),
                    fx_color: Some("#22D3EE"),
                    ..CollectFlowersOptions::default()
                },
            );
            let hack_dmg = 38.0_f64.max(
                (35.0 + (save.bees.len() as f64) * 10.0 + (glitched_drives as f64) * 6.0)
                    * attack_mult
                    * ability_level_mult,
            );
            let robo_ids: Vec<u64> = ctx
                .get_robo_mobs()
                .iter()
                .filter(|rm| rm.hp > 0.0 && (rm.x - token.x).hypot(rm.y - token.y) <= 360.0)
                .map(|rm| rm.id)
                .collect();
            for rm_id in robo_ids {
                ctx.damage_robo_mob_by_id(rm_id, hack_dmg);
            }
            ctx.spawn_shockwave(token.x, token.y, 265.0, "#22D3EE");
            ctx.spawn_particles(token.x, token.y, "#E879F9", 12, 185.0);
            ctx.spawn_crit_text(
                token.x,
                token.y - 34.0,
                crate::i18n::pick(lang, "ВЗЛОМ ПОЛЯ!", "MIND HACK!"),
                "#22D3EE",
            );
            ctx.emit_hud_snapshot();
            return;
        }

        let meta_color = ctx
            .catalog()
            .bees
            .token_meta
            .get(&token.kind)
            .map(|m| m.color.clone())
            .unwrap_or_else(|| token.color.clone());
        if let Some(buff_id) = ability_kind_to_buff_id(token.kind) {
            apply_scaled_buff(ctx, buff_id);
        }
        ctx.play_sound(SimSound::TokenPickup);
        ctx.spawn_shockwave(token.x, token.y, 64.0, &meta_color);
        ctx.spawn_particles(token.x, token.y, &meta_color, 9, 145.0);
        if token.kind == AbilityKind::Inspire {
            ctx.spawn_shockwave(token.x, token.y, 175.0, &meta_color);
        }
        ctx.emit_hud_snapshot();
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use rand::RngExt;
    use rand::SeedableRng;
    use rand_chacha::ChaCha8Rng;

    use super::*;
    use crate::catalog::{global_catalog, GameCatalog};
    use crate::engine::ctx::{
        harvest_flower_entity, mark_flower_harvested_entity, SimEvent, WorldCombatTarget,
        WorldCombatTargetKind,
    };
    use crate::engine::entities::{
        BeeState, BossEntity, FlowerEntity, MobEntity, RoboMobEntity,
    };
    use crate::error::CoreResult;
    use crate::logic::{
        apply_buff_stack, create_initial_active_buffs, create_initial_save_state,
        get_active_buff_stacks,
    };
    use crate::types::{
        ActiveBuffs, BeeSpeciesId, BossAmuletDropOffer, FieldDef, FlowerSpecialType, FlowerStyle,
        GamePhase, GameSaveState, MobKind,
    };

    struct TestTokenCtx<'a> {
        catalog: &'a GameCatalog,
        rng: ChaCha8Rng,
        now_ms: u64,
        elapsed_sec: f64,
        player_x: f64,
        player_y: f64,
        save: GameSaveState,
        buffs: ActiveBuffs,
        flowers: Vec<FlowerEntity>,
        cooldowns: BTreeMap<String, f64>,
        mobs: Vec<MobEntity>,
        damaged_mobs: Vec<(String, f64)>,
        backpack_colors: PollenByColor,
        events: Vec<SimEvent>,
        next_id: u64,
    }

    impl<'a> TestTokenCtx<'a> {
        fn new(catalog: &'a GameCatalog) -> Self {
            let dandelion = catalog.field_by_id.get(&FieldId::Dandelion).expect("dandelion");
            Self {
                catalog,
                rng: ChaCha8Rng::seed_from_u64(777),
                now_ms: 50_000,
                elapsed_sec: 100.0,
                player_x: dandelion.cx,
                player_y: dandelion.cy,
                save: create_initial_save_state(catalog, 50_000),
                buffs: create_initial_active_buffs(catalog),
                flowers: Vec::new(),
                cooldowns: BTreeMap::new(),
                mobs: Vec::new(),
                damaged_mobs: Vec::new(),
                backpack_colors: PollenByColor::default(),
                events: Vec::new(),
                next_id: 1,
            }
        }
    }

    impl EngineRuntimeContext for TestTokenCtx<'_> {
        fn catalog(&self) -> &GameCatalog {
            self.catalog
        }
        fn random_f64(&mut self) -> f64 {
            self.rng.random()
        }
        fn now_ms(&self) -> u64 {
            self.now_ms
        }
        fn get_phase(&self) -> GamePhase {
            GamePhase::Playing
        }
        fn get_elapsed_sec(&self) -> f64 {
            self.elapsed_sec
        }
        fn get_player_pos(&self) -> WorldPoint {
            WorldPoint {
                x: self.player_x,
                y: self.player_y,
            }
        }
        fn set_player_pos(&mut self, x: f64, y: f64) {
            self.player_x = x;
            self.player_y = y;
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
        fn apply_buff_with_duration(&mut self, id: BuffId, duration_sec: Option<f64>) {
            self.buffs =
                apply_buff_stack(self.catalog, &self.buffs, id, self.elapsed_sec, duration_sec);
        }
        fn get_max_player_hp(&self, _save: &GameSaveState) -> f64 {
            100.0
        }
        fn for_each_flower_in_box(
            &self,
            min_x: f64,
            max_x: f64,
            min_y: f64,
            max_y: f64,
            cb: &mut dyn FnMut(&FlowerEntity) -> bool,
        ) {
            for f in &self.flowers {
                if f.x >= min_x && f.x <= max_x && f.y >= min_y && f.y <= max_y {
                    if !cb(f) {
                        break;
                    }
                }
            }
        }
        fn get_active_flower_by_key(&self, key: &str) -> Option<&FlowerEntity> {
            self.flowers.iter().find(|f| f.key == key)
        }
        fn is_flower_accessible(&self, f: &FlowerEntity, save: &GameSaveState) -> bool {
            self.catalog
                .field_by_id
                .get(&f.field_id)
                .is_some_and(|fld| (save.bees.len() as u32) >= fld.required_bees)
        }
        fn harvest_flower_by_key(
            &mut self,
            key: &str,
            raw_wanted_pollen: f64,
            layer_break: u32,
        ) -> f64 {
            let Some(f) = self.flowers.iter_mut().find(|f| f.key == key) else {
                return 0.0;
            };
            harvest_flower_entity(
                f,
                &mut self.cooldowns,
                self.elapsed_sec,
                raw_wanted_pollen,
                layer_break,
            )
        }
        fn mark_flower_harvested_by_key(&mut self, key: &str, regrow_dur: f64) {
            if let Some(f) = self.flowers.iter_mut().find(|f| f.key == key) {
                mark_flower_harvested_entity(f, &mut self.cooldowns, self.elapsed_sec, regrow_dur);
            }
        }
        fn add_backpack_colors(&mut self, added_by_color: PollenByColor) {
            self.backpack_colors.white += added_by_color.white;
            self.backpack_colors.blue += added_by_color.blue;
            self.backpack_colors.red += added_by_color.red;
        }
        fn pulse_backpack(&mut self, _amount: f64) {}
        fn notify_backpack_full(&mut self) {}
        fn emit_colored_pollen_numbers(&mut self, _added: PollenByColor, _x: f64, _y: f64) {}
        fn push_event(&mut self, event: SimEvent) {
            self.events.push(event);
        }
        fn next_id(&mut self) -> u64 {
            let id = self.next_id;
            self.next_id += 1;
            id
        }
        fn on_player_defeated(&mut self) {}
        fn handle_player_defeated_in_challenge(&mut self) -> bool {
            false
        }
        fn on_boss_amulet_drop(&mut self, _offer: BossAmuletDropOffer) {}
        fn get_mobs(&self) -> &[MobEntity] {
            &self.mobs
        }
        fn get_bosses(&self) -> &[BossEntity] {
            &[]
        }
        fn get_robo_mobs(&self) -> &[RoboMobEntity] {
            &[]
        }
        fn damage_mob_by_id(&mut self, mob_id: &str, dmg: f64) {
            self.damaged_mobs.push((mob_id.to_string(), dmg));
            if let Some(m) = self.mobs.iter_mut().find(|m| m.id == mob_id) {
                m.hp = (m.hp - dmg).max(0.0);
            }
        }
        fn damage_boss_by_kind(&mut self, _boss_kind: BossKind, _dmg: f64) {}
        fn damage_robo_mob_by_id(&mut self, _mob_id: u64, _dmg: f64) {}
        fn damage_player(&mut self, _dmg: f64, _attacker_name: &str) {}
        fn spawn_ability_token_near_player(&mut self, _bee: &BeeActor) {}
        fn get_tokens(&self) -> &[AbilityTokenEntity] {
            &[]
        }
        fn activate_token_by_id(&mut self, _token_id: u64) {}
        fn get_active_field(&self, save: &GameSaveState) -> CoreResult<FieldDef> {
            crate::logic::get_current_field(self.catalog, save).cloned()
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
            _px: f64,
            _py: f64,
            _bx: f64,
            _by: f64,
            _dmg: f64,
        ) -> bool {
            false
        }
    }

    fn make_bee(species_id: BeeSpeciesId) -> BeeActor {
        BeeActor {
            uid: "b-test".to_string(),
            species_id,
            level: 1,
            gifted: false,
            x: 0.0,
            y: 0.0,
            vx: 0.0,
            vy: 0.0,
            altitude: 22.0,
            state: BeeState::Patrol,
            target_flower_key: None,
            harvest_timer: 0.0,
            ability_timer: 0.0,
            wing_phase: 0.0,
            orbit_angle: 0.0,
            zig_phase: 0.0,
            dash_cooldown: 0.0,
            chain_remaining: 0,
            static_charge: 0.0,
            dive_phase: 0.0,
            attack_timer: 0.0,
            slot_index: 0,
            convert_phase: None,
            convert_pollen_carry: 0.0,
            convert_wait_timer: 0.0,
            combat_target_key: None,
            combat_overshoot_x: 0.0,
            combat_overshoot_y: 0.0,
            combat_overshoot_timer: 0.0,
            combat_dash_phase: 0.0,
        }
    }

    #[test]
    fn token_spawns_caps_at_10_and_collects_haste_and_bomb() {
        let cat = global_catalog().expect("catalog");
        let mut ctx = TestTokenCtx::new(cat);
        let mut ctrl = TokenController::new();
        let bee = make_bee(BeeSpeciesId::Hasty);

        for _ in 0..14 {
            ctrl.spawn_near_player(&bee, &mut ctx);
        }
        assert_eq!(ctrl.tokens.len(), 10);

        ctrl.clear();
        let px = ctx.player_x;
        let py = ctx.player_y;
        ctx.flowers.push(FlowerEntity {
            key: "f-1".to_string(),
            id: 1,
            field_id: FieldId::Dandelion,
            style: FlowerStyle::Dandelion,
            tier: 1,
            pollen_color: PollenColor::White,
            x: px + 30.0,
            y: py + 10.0,
            pollen: 40.0,
            max_pollen: 40.0,
            layers: 3,
            max_layers: 3,
            pollen_scale: 1.0,
            special_type: FlowerSpecialType::Normal,
            regrow_timer: 0.0,
            regrow_duration: 6.0,
            bounce: 0.0,
            bloom_pop: 0.0,
        });
        ctx.mobs.push(MobEntity {
            id: "mob-1".to_string(),
            kind: MobKind::Ladybug,
            field_id: FieldId::Dandelion,
            level: Some(1),
            home_x: px + 40.0,
            home_y: py,
            x: px + 40.0,
            y: py,
            hp: 100.0,
            max_hp: 100.0,
            attack_timer: 1.0,
            respawn_timer: 0.0,
            hit_flash: 0.0,
            bob_phase: 0.0,
            ai_state: None,
            pattern_timer: None,
            windup_timer: None,
            windup_duration: None,
            recover_timer: None,
            dash_timer: None,
            dash_duration: None,
            dash_dir_x: None,
            dash_dir_y: None,
            dash_speed: None,
            dash_hit_player: None,
            pattern_kind: None,
            target_x: None,
            target_y: None,
        });

        ctrl.tokens.push(AbilityTokenEntity {
            id: 101,
            kind: AbilityKind::Haste,
            species_id: BeeSpeciesId::Hasty,
            bee_level: 1,
            x: px + 10.0,
            y: py,
            label: "Ускорение".to_string(),
            color: "#FACC15".to_string(),
            life: 10.0,
            pulse: 0.0,
        });
        ctrl.tokens.push(AbilityTokenEntity {
            id: 102,
            kind: AbilityKind::Bomb,
            species_id: BeeSpeciesId::Bomber,
            bee_level: 1,
            x: px + 12.0,
            y: py,
            label: "Бомба".to_string(),
            color: "#FB923C".to_string(),
            life: 10.0,
            pulse: 0.0,
        });

        ctrl.update(0.1, &mut ctx);
        assert!(ctrl.tokens.is_empty());
        assert_eq!(get_active_buff_stacks(Some(&ctx.buffs), BuffId::Haste, ctx.elapsed_sec), 1);
        assert_eq!(ctx.save.stats.abilities_triggered, 2);
        assert!(ctx.save.pollen > 0.0);
        assert_eq!(ctx.damaged_mobs.len(), 1);

        // Higher bee_level scales both instant Bomb damage and Haste buff duration.
        let lv1_dmg = ctx.damaged_mobs[0].1;
        let mut high_ctx = TestTokenCtx::new(cat);
        high_ctx.mobs.push(MobEntity {
            id: "mob-hi".to_string(),
            kind: MobKind::Ladybug,
            field_id: FieldId::Dandelion,
            level: Some(1),
            home_x: px + 40.0,
            home_y: py,
            x: px + 40.0,
            y: py,
            hp: 500.0,
            max_hp: 500.0,
            attack_timer: 1.0,
            respawn_timer: 0.0,
            hit_flash: 0.0,
            bob_phase: 0.0,
            ai_state: None,
            pattern_timer: None,
            windup_timer: None,
            windup_duration: None,
            recover_timer: None,
            dash_timer: None,
            dash_duration: None,
            dash_dir_x: None,
            dash_dir_y: None,
            dash_speed: None,
            dash_hit_player: None,
            pattern_kind: None,
            target_x: None,
            target_y: None,
        });
        ctrl.tokens.push(AbilityTokenEntity {
            id: 201,
            kind: AbilityKind::Haste,
            species_id: BeeSpeciesId::Hasty,
            bee_level: 15,
            x: px + 10.0,
            y: py,
            label: "Ускорение".to_string(),
            color: "#FACC15".to_string(),
            life: 10.0,
            pulse: 0.0,
        });
        ctrl.tokens.push(AbilityTokenEntity {
            id: 202,
            kind: AbilityKind::Bomb,
            species_id: BeeSpeciesId::Bomber,
            bee_level: 15,
            x: px + 10.0,
            y: py,
            label: "Бомба".to_string(),
            color: "#FB923C".to_string(),
            life: 10.0,
            pulse: 0.0,
        });
        ctrl.update(0.1, &mut high_ctx);
        assert!(high_ctx.damaged_mobs[0].1 > lv1_dmg * 1.5);
        assert!(
            high_ctx.buffs.get(&BuffId::Haste).map(|b| b.until).unwrap_or(0.0)
                > ctx.buffs.get(&BuffId::Haste).map(|b| b.until).unwrap_or(0.0)
        );
    }
}

//! Контроллер полевых мобов, боссов, бродячих шипов и телеграфируемых атак
//! (1:1 порт `src/game/engine/MobBossController.ts` L1–1204).

use std::collections::BTreeMap;
use std::f64::consts::PI;

use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;

use crate::catalog::GameCatalog;
use crate::logic::{
    add_direct_honey, add_inventory_item, add_sticker, apply_boss_defeat_rewards,
    compute_boss_strike_damage, compute_lead_aim_target, get_boss_dynamic_level, get_boss_phase,
    get_field_mob_base_difficulty, get_gifted_bonuses, get_mob_level, get_scaled_boss_max_hp,
    get_scaled_mob_stats,
    get_total_defense_and_hp_bonuses, is_field_gate_open,
    roll_boss_amulet_drop, roll_sticker_drop, StickerDropSource,
};
use crate::math::js_round;
use crate::types::{
    BossAmuletDropOffer, BossDef, BossKind, BossSpawnMode, EntityAttackStyle, GamePhase,
    GameSaveState, ItemId, MobKind,
};

use super::ctx::{EngineRuntimeContext, SimSound};
use super::entities::{
    BossEntity, CombatAiState, MobEntity, MobPatternKind, TelegraphShape,
    TelegraphStrike,
};

const TELEGRAPH_POOL_SIZE: usize = 12;

#[inline]
pub fn is_large_mob_kind(kind: MobKind) -> bool {
    matches!(
        kind,
        MobKind::Spider
            | MobKind::Mantis
            | MobKind::Scorpion
            | MobKind::Werewolf
            | MobKind::CaveMonster
            | MobKind::MiniCrab
    )
}

/// Множитель хитбокса, радиуса атаки и агрессии крупных мобов (синхронизирован с 3D-масштабом ×1.5).
#[inline]
pub fn mob_hitbox_scale(kind: MobKind) -> f64 {
    if is_large_mob_kind(kind) {
        1.5
    } else {
        1.0
    }
}

#[derive(Debug, Clone, Copy, Default)]
struct TelegraphOpts {
    shape: Option<TelegraphShape>,
    end_x: Option<f64>,
    end_y: Option<f64>,
    width: Option<f64>,
}

/// Управляет полевыми мобами, боссами, телеграфами атак и уроном по игроку.
#[derive(Debug, Clone)]
pub struct MobBossController {
    pub mobs: Vec<MobEntity>,
    pub bosses: Vec<BossEntity>,
    pub telegraphs: Vec<TelegraphStrike>,
    pub player_hp: f64,
    pub player_invuln: f64,

    telegraph_cursor: usize,
    prev_player_x: f64,
    prev_player_y: f64,
    player_vel_x: f64,
    player_vel_y: f64,
    has_prev_player_pos: bool,
}

impl Default for MobBossController {
    fn default() -> Self {
        Self {
            mobs: Vec::new(),
            bosses: Vec::new(),
            telegraphs: Vec::new(),
            player_hp: 100.0,
            player_invuln: 0.0,
            telegraph_cursor: 0,
            prev_player_x: 0.0,
            prev_player_y: 0.0,
            player_vel_x: 0.0,
            player_vel_y: 0.0,
            has_prev_player_pos: false,
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn spawn_telegraph_in(
    telegraphs: &mut [TelegraphStrike],
    telegraph_cursor: &mut usize,
    x: f64,
    y: f64,
    radius: f64,
    duration: f64,
    damage: f64,
    color: &str,
    is_wind: bool,
    knockback: f64,
    source_name: &str,
    opts: Option<TelegraphOpts>,
) {
    if telegraphs.is_empty() {
        return;
    }
    let idx = if let Some(free_idx) = telegraphs.iter().position(|t| !t.active) {
        free_idx
    } else {
        let cur = *telegraph_cursor % telegraphs.len();
        *telegraph_cursor = (*telegraph_cursor + 1) % TELEGRAPH_POOL_SIZE.min(telegraphs.len());
        cur
    };

    let opts = opts.unwrap_or_default();
    let slot = &mut telegraphs[idx];
    slot.active = true;
    slot.x = x;
    slot.y = y;
    slot.radius = radius;
    slot.progress = 0.0;
    slot.duration = duration;
    slot.damage = damage;
    slot.color = color.to_string();
    slot.is_wind = is_wind;
    slot.knockback = knockback;
    slot.source_name = source_name.to_string();
    slot.shape = Some(opts.shape.unwrap_or(TelegraphShape::Circle));
    slot.end_x = opts.end_x;
    slot.end_y = opts.end_y;
    slot.width = opts.width;
}

fn trigger_boss_special_in(
    telegraphs: &mut [TelegraphStrike],
    telegraph_cursor: &mut usize,
    def: &BossDef,
    boss: &BossEntity,
    aim_x: f64,
    aim_y: f64,
) {
    let phase = boss.phase;
    let strike_dmg =
        compute_boss_strike_damage(def.damage, phase, def.phase2_mult.unwrap_or(1.3));
    let dur_base = if phase == 2 { 0.85 } else { 1.05 };
    let style = def.attack_style.unwrap_or(EntityAttackStyle::ShockRing);

    if style == EntityAttackStyle::MeteorSlam {
        let drops = if boss.kind == BossKind::CoconutCrab {
            if phase == 2 {
                3
            } else {
                2
            }
        } else if phase == 2 {
            2
        } else {
            1
        };
        for i in 0..drops {
            let spread = if i == 0 { 14.0 } else { 92.0 };
            let ang = (i as f64) * 2.1 + boss.bob_phase * 0.4;
            spawn_telegraph_in(
                telegraphs,
                telegraph_cursor,
                aim_x + ang.cos() * spread,
                aim_y + ang.sin() * spread,
                104.0,
                dur_base + (i as f64) * 0.16,
                strike_dmg,
                &def.accent_color,
                false,
                120.0,
                &def.name,
                None,
            );
        }
        return;
    }

    if style == EntityAttackStyle::Crystal {
        let ang = (aim_y - boss.y).atan2(aim_x - boss.x);
        let count = if phase == 2 { 3 } else { 2 };
        for k in 1..=count {
            spawn_telegraph_in(
                telegraphs,
                telegraph_cursor,
                boss.x + ang.cos() * (88.0 * (k as f64)),
                boss.y + ang.sin() * (88.0 * (k as f64)),
                78.0,
                dur_base * 0.72 + ((k - 1) as f64) * 0.18,
                strike_dmg,
                &def.accent_color,
                false,
                95.0,
                &def.name,
                Some(TelegraphOpts {
                    shape: Some(TelegraphShape::Circle),
                    ..TelegraphOpts::default()
                }),
            );
        }
        return;
    }

    if style == EntityAttackStyle::Charge {
        let dx = aim_x - boss.x;
        let dy = aim_y - boss.y;
        let d = dx.hypot(dy);
        let dash_len = 240.0_f64.min(110.0_f64.max(d + 30.0));
        let (ux, uy) = if d > 1.0 {
            (dx / d, dy / d)
        } else {
            (1.0, 0.0)
        };
        spawn_telegraph_in(
            telegraphs,
            telegraph_cursor,
            boss.x,
            boss.y,
            74.0,
            0.55,
            strike_dmg,
            &def.accent_color,
            false,
            105.0,
            &def.name,
            Some(TelegraphOpts {
                shape: Some(TelegraphShape::Line),
                end_x: Some(boss.x + ux * dash_len),
                end_y: Some(boss.y + uy * dash_len),
                width: Some(74.0),
            }),
        );
        return;
    }

    // shock_ring (stump_snail, default)
    let tx = if boss.kind == BossKind::StumpSnail {
        boss.x
    } else {
        aim_x
    };
    let ty = if boss.kind == BossKind::StumpSnail {
        boss.y
    } else {
        aim_y
    };
    let radius = if boss.kind == BossKind::StumpSnail {
        if phase == 2 {
            180.0
        } else {
            146.0
        }
    } else if phase == 2 {
        128.0
    } else {
        104.0
    };
    let knockback = if boss.kind == BossKind::StumpSnail {
        0.0
    } else {
        96.0
    };
    spawn_telegraph_in(
        telegraphs,
        telegraph_cursor,
        tx,
        ty,
        radius,
        dur_base,
        strike_dmg,
        &def.accent_color,
        false,
        knockback,
        &def.name,
        Some(TelegraphOpts {
            shape: Some(TelegraphShape::Ring),
            ..TelegraphOpts::default()
        }),
    );
}

fn damage_player_internal(
    player_hp: &mut f64,
    player_invuln: &mut f64,
    dmg: f64,
    attacker_name: &str,
    ctx: &mut dyn EngineRuntimeContext,
) {
    if *player_invuln > 0.0 || ctx.get_phase() != GamePhase::Playing {
        return;
    }
    let save = ctx.get_save_state().clone();
    let pos = ctx.get_player_pos();
    let bonuses = get_total_defense_and_hp_bonuses(ctx.catalog(), Some(&save));
    let mitigated = 1.0_f64.max(js_round(dmg * (1.0 - bonuses.defense_bonus)));
    *player_hp = (*player_hp - mitigated).max(0.0);
    *player_invuln = 0.75;
    ctx.add_trauma(0.22);
    ctx.play_sound(SimSound::Hurt);
    ctx.spawn_crit_text(
        pos.x,
        pos.y - 76.0,
        &format!("-{mitigated} HP"),
        "#F87171",
    );
    ctx.spawn_particles(pos.x, pos.y - 12.0, "#EF4444", 5, 130.0);

    if *player_hp <= 0.0 {
        *player_hp = ctx.get_max_player_hp(&save);
        if ctx.handle_player_defeated_in_challenge() {
            return;
        }
        ctx.on_player_defeated();
        let lang = save.resolved_language();
        let title = match lang {
            crate::types::AppLanguage::Ru => format!("Вас одолел: {attacker_name}!"),
            crate::types::AppLanguage::En => format!("Defeated by: {attacker_name}!"),
        };
        ctx.show_banner(
            &title,
            Some(crate::i18n::pick(
                lang,
                "Пыльца из рюкзака потеряна, вы возвращены к улью",
                "Backpack pollen lost; returned to hive",
            )),
            "#EF4444",
            Some(3.0),
        );
    }
}

impl MobBossController {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn init(&mut self, save: &GameSaveState, ctx: &mut dyn EngineRuntimeContext) {
        self.has_prev_player_pos = false;
        self.player_vel_x = 0.0;
        self.player_vel_y = 0.0;

        if self.telegraphs.is_empty() {
            for _ in 0..TELEGRAPH_POOL_SIZE {
                self.telegraphs.push(TelegraphStrike {
                    active: false,
                    x: 0.0,
                    y: 0.0,
                    radius: 70.0,
                    progress: 0.0,
                    duration: 1.0,
                    damage: 20.0,
                    color: "#F43F5E".to_string(),
                    is_wind: false,
                    knockback: 0.0,
                    source_name: String::new(),
                    shape: Some(TelegraphShape::Circle),
                    end_x: Some(0.0),
                    end_y: Some(0.0),
                    width: Some(52.0),
                });
            }
        } else {
            for t in &mut self.telegraphs {
                t.active = false;
            }
        }

        let mob_spawn_count = ctx.catalog().entities.field_mob_spawns.len();
        self.mobs = Vec::with_capacity(mob_spawn_count);
        for i in 0..mob_spawn_count {
            let bob_phase = ctx.random_f64() * PI * 2.0;
            let pattern_timer = 1.8 + ctx.random_f64() * 1.4;
            let cat = ctx.catalog();
            let sp = &cat.entities.field_mob_spawns[i];
            let (Some(f), Some(def)) = (
                cat.field_by_id.get(&sp.field_id),
                cat.entities.mobs.get(&sp.kind),
            ) else {
                continue;
            };
            let base_difficulty = get_field_mob_base_difficulty(f.required_bees);
            let level = get_mob_level(cat, save, base_difficulty);
            let scaled = get_scaled_mob_stats(def, level);
            let x = f.cx + sp.offset_x;
            let y = f.cy + sp.offset_y;
            self.mobs.push(MobEntity {
                id: sp.id.clone(),
                kind: sp.kind,
                field_id: sp.field_id,
                level: Some(level),
                home_x: x,
                home_y: y,
                x,
                y,
                hp: scaled.max_hp,
                max_hp: scaled.max_hp,
                attack_timer: 0.0,
                respawn_timer: 0.0,
                hit_flash: 0.0,
                bob_phase,
                ai_state: Some(CombatAiState::Patrol),
                pattern_timer: Some(pattern_timer),
                windup_timer: Some(0.0),
                windup_duration: Some(0.0),
                recover_timer: Some(0.0),
                dash_timer: Some(0.0),
                dash_duration: None,
                dash_dir_x: None,
                dash_dir_y: None,
                dash_speed: None,
                dash_hit_player: None,
                pattern_kind: None,
                target_x: None,
                target_y: None,
            });
        }

        let boss_count = ctx.catalog().entities.bosses.len();
        self.bosses = Vec::with_capacity(boss_count);
        for i in 0..boss_count {
            let bob_phase = ctx.random_f64() * PI * 2.0;
            let cat = ctx.catalog();
            let b = &cat.entities.bosses[i];
            let level = get_boss_dynamic_level(
                cat,
                save,
                b.kind,
                get_field_mob_base_difficulty(b.required_bees.unwrap_or(0)),
            );
            let max_hp = get_scaled_boss_max_hp(b.base_hp, level);
            let is_fixed = b.spawn_mode.unwrap_or(BossSpawnMode::Fixed) == BossSpawnMode::Fixed;
            self.bosses.push(BossEntity {
                kind: b.kind,
                active: is_fixed,
                field_id: b.field_id,
                home_x: b.x,
                home_y: b.y,
                x: b.x,
                y: b.y,
                hp: if is_fixed { max_hp } else { 0.0 },
                max_hp,
                level,
                phase: 1,
                attack_timer: 0.0,
                special_timer: 2.2,
                respawn_timer: 0.0,
                despawn_timer: 0.0,
                hit_flash: 0.0,
                bob_phase,
                ai_state: Some(CombatAiState::Patrol),
                windup_timer: Some(0.0),
                windup_duration: Some(0.0),
                recover_timer: Some(0.0),
                dash_timer: Some(0.0),
                dash_dir_x: None,
                dash_dir_y: None,
                dash_speed: None,
                dash_hit_player: None,
                target_x: None,
                target_y: None,
            });
        }
    }

    pub fn reset_player_hp(&mut self, max_hp: f64) {
        self.player_hp = max_hp;
        self.player_invuln = 0.0;
    }

    pub fn get_nearest_alive_boss(
        &self,
        catalog: &GameCatalog,
        px: f64,
        py: f64,
        save: &GameSaveState,
        max_dist: Option<f64>,
    ) -> Option<&BossEntity> {
        let mut nearest_alive_boss: Option<&BossEntity> = None;
        let mut nearest_boss_dist = max_dist.unwrap_or(660.0);
        for b in &self.bosses {
            if !b.active || b.hp <= 0.0 {
                continue;
            }
            let Some(def) = catalog.boss_by_id.get(&b.kind) else {
                continue;
            };
            if def.spawn_mode.unwrap_or(BossSpawnMode::Fixed) == BossSpawnMode::Fixed
                && !is_field_gate_open(save, def.required_bees.unwrap_or(0))
            {
                continue;
            }
            let d = (px - b.x).hypot(py - b.y);
            if d < nearest_boss_dist {
                nearest_boss_dist = d;
                nearest_alive_boss = Some(b);
            }
        }
        nearest_alive_boss
    }

    pub fn update(&mut self, dt: f64, save: &GameSaveState, ctx: &mut dyn EngineRuntimeContext) {
        let max_hp = ctx.get_max_player_hp(save);
        self.player_invuln = (self.player_invuln - dt).max(0.0);
        if self.player_invuln <= 0.0 && self.player_hp < max_hp {
            self.player_hp = max_hp.min(self.player_hp + 4.5 * dt);
        }

        let pos = ctx.get_player_pos();
        let elapsed_sec = ctx.get_elapsed_sec();
        if self.has_prev_player_pos && dt > 0.0005 {
            let inv_dt = 1.0 / dt;
            self.player_vel_x = (pos.x - self.prev_player_x) * inv_dt;
            self.player_vel_y = (pos.y - self.prev_player_y) * inv_dt;
        } else {
            self.player_vel_x = 0.0;
            self.player_vel_y = 0.0;
            self.has_prev_player_pos = true;
        }
        self.prev_player_x = pos.x;
        self.prev_player_y = pos.y;

        // Update telegraphed area strikes
        let world_half_size = ctx.catalog().constants.world_half_size;
        let limit = world_half_size - 56.0;
        for i in 0..self.telegraphs.len() {
            if !self.telegraphs[i].active {
                continue;
            }
            self.telegraphs[i].progress += dt;
            if self.telegraphs[i].progress >= self.telegraphs[i].duration {
                self.telegraphs[i].active = false;
                let t_x = self.telegraphs[i].x;
                let t_y = self.telegraphs[i].y;
                let t_radius = self.telegraphs[i].radius;
                let t_damage = self.telegraphs[i].damage;
                let t_color = self.telegraphs[i].color.clone();
                let t_knockback = self.telegraphs[i].knockback;
                let t_source_name = self.telegraphs[i].source_name.clone();
                let t_shape = self.telegraphs[i].shape;
                let t_end_x = self.telegraphs[i].end_x;
                let t_end_y = self.telegraphs[i].end_y;
                let t_width = self.telegraphs[i].width;
                let t_is_wind = self.telegraphs[i].is_wind;
                let dodged_jump = !t_is_wind && ctx.get_player_altitude() >= 38.0;

                let cur_pos = ctx.get_player_pos();
                if t_shape == Some(TelegraphShape::Line) {
                    if let (Some(end_x), Some(end_y)) = (t_end_x, t_end_y) {
                        let mid_x = (t_x + end_x) * 0.5;
                        let mid_y = (t_y + end_y) * 0.5;
                        let half_w = t_width.unwrap_or(52.0) * 0.5;
                        ctx.spawn_shockwave(mid_x, mid_y, half_w + 18.0, &t_color);
                        ctx.spawn_shockwave(end_x, end_y, half_w + 12.0, &t_color);
                        ctx.spawn_particles(mid_x, mid_y, &t_color, 6, 150.0);
                        ctx.spawn_particles(end_x, end_y, &t_color, 5, 140.0);

                        let vx = end_x - t_x;
                        let vy = end_y - t_y;
                        let len_sq = vx * vx + vy * vy;
                        let proj = if len_sq > 1.0 {
                            (((cur_pos.x - t_x) * vx + (cur_pos.y - t_y) * vy) / len_sq)
                                .clamp(0.0, 1.0)
                        } else {
                            0.0
                        };
                        let closest_x = t_x + vx * proj;
                        let closest_y = t_y + vy * proj;
                        let seg_dist = (cur_pos.x - closest_x).hypot(cur_pos.y - closest_y);
                        if seg_dist <= half_w + 14.0 && !dodged_jump {
                            damage_player_internal(
                                &mut self.player_hp,
                                &mut self.player_invuln,
                                t_damage,
                                &t_source_name,
                                ctx,
                            );
                            if t_knockback > 0.0 {
                                let ang = if seg_dist > 1.0 {
                                    (cur_pos.y - closest_y).atan2(cur_pos.x - closest_x)
                                } else {
                                    vy.atan2(vx) + PI * 0.5
                                };
                                let nx = (cur_pos.x + ang.cos() * t_knockback).clamp(-limit, limit);
                                let ny = (cur_pos.y + ang.sin() * t_knockback).clamp(-limit, limit);
                                ctx.set_player_pos(nx, ny);
                            }
                        }
                        continue;
                    }
                }

                ctx.spawn_shockwave(t_x, t_y, t_radius, &t_color);
                ctx.spawn_particles(t_x, t_y, &t_color, 6, 150.0);
                let dist = (cur_pos.x - t_x).hypot(cur_pos.y - t_y);
                if dist <= t_radius + 14.0 && !dodged_jump {
                    damage_player_internal(
                        &mut self.player_hp,
                        &mut self.player_invuln,
                        t_damage,
                        &t_source_name,
                        ctx,
                    );
                    if t_knockback > 0.0 {
                        let ang = if dist > 1.0 {
                            (cur_pos.y - t_y).atan2(cur_pos.x - t_x)
                        } else {
                            ctx.random_f64() * PI * 2.0
                        };
                        let nx = (cur_pos.x + ang.cos() * t_knockback).clamp(-limit, limit);
                        let ny = (cur_pos.y + ang.sin() * t_knockback).clamp(-limit, limit);
                        ctx.set_player_pos(nx, ny);
                    }
                }
            }
        }

        let gifted = get_gifted_bonuses(&save.bees);
        let respawn_speed = 1.0 / (1.0 - gifted.mob_respawn_bonus).max(0.5);

        // Update mobs: patrol -> chase -> telegraph -> dash -> recover
        for i in 0..self.mobs.len() {
            self.mobs[i].bob_phase += dt * 4.5;
            self.mobs[i].hit_flash = (self.mobs[i].hit_flash - dt).max(0.0);
            self.mobs[i].attack_timer = (self.mobs[i].attack_timer - dt).max(0.0);

            let (
                mob_kind,
                mob_def_damage,
                mob_def_speed,
                mob_aggro_radius,
                mob_attack_cooldown,
                mob_accent_color,
                mob_name,
                mob_style,
                mob_scaled,
                field_required_bees,
                field_cx,
                field_cy,
                field_half_w,
                field_half_h,
            ) = {
                let mob = &self.mobs[i];
                let cat = ctx.catalog();
                let (Some(def), Some(field)) = (
                    cat.entities.mobs.get(&mob.kind),
                    cat.field_by_id.get(&mob.field_id),
                ) else {
                    continue;
                };
                let mob_level = mob.level.unwrap_or_else(|| {
                    get_mob_level(
                        cat,
                        save,
                        get_field_mob_base_difficulty(field.required_bees),
                    )
                });
                let mob_scaled = get_scaled_mob_stats(def, mob_level);
                (
                    mob.kind,
                    def.damage,
                    def.speed,
                    def.aggro_radius,
                    def.attack_cooldown,
                    def.accent_color.clone(),
                    crate::i18n::mob_name(cat, mob.kind, save.resolved_language()).to_string(),
                    def.attack_style.unwrap_or(EntityAttackStyle::ShockRing),
                    mob_scaled,
                    field.required_bees,
                    field.cx,
                    field.cy,
                    field.half_w,
                    field.half_h,
                )
            };

            if self.mobs[i].hp <= 0.0 {
                self.mobs[i].ai_state = Some(CombatAiState::Patrol);
                self.mobs[i].windup_timer = Some(0.0);
                self.mobs[i].recover_timer = Some(0.0);
                self.mobs[i].dash_timer = Some(0.0);
                self.mobs[i].respawn_timer -= dt * respawn_speed;
                if self.mobs[i].respawn_timer <= 0.0 {
                    let r_pat = ctx.random_f64();
                    let (next_lvl, next_max_hp) = {
                        let cat = ctx.catalog();
                        let Some(def) = cat.entities.mobs.get(&mob_kind) else {
                            continue;
                        };
                        let next_lvl = get_mob_level(
                            cat,
                            save,
                            get_field_mob_base_difficulty(field_required_bees),
                        );
                        let next_scaled = get_scaled_mob_stats(def, next_lvl);
                        (next_lvl, next_scaled.max_hp)
                    };
                    let mob = &mut self.mobs[i];
                    mob.level = Some(next_lvl);
                    mob.hp = next_max_hp;
                    mob.max_hp = next_max_hp;
                    mob.x = mob.home_x;
                    mob.y = mob.home_y;
                    mob.pattern_timer = Some(1.8 + r_pat * 1.2);
                }
                continue;
            }

            if !is_field_gate_open(save, field_required_bees) {
                continue;
            }

            let hitbox_scale = mob_hitbox_scale(mob_kind);
            let dash_hit_r = 48.0 * hitbox_scale;
            let contact_radius = 40.0 * hitbox_scale;
            let chase_stop_dist = 26.0 * hitbox_scale;
            let dodge_alt = 42.0 + (hitbox_scale - 1.0) * 14.0;
            let effective_aggro = mob_aggro_radius * hitbox_scale;
            let pat_scale = if hitbox_scale > 1.0 { 1.28 } else { 1.0 };

            let f_min_x = field_cx - field_half_w - 48.0 * hitbox_scale;
            let f_max_x = field_cx + field_half_w + 48.0 * hitbox_scale;
            let f_min_y = field_cy - field_half_h - 48.0 * hitbox_scale;
            let f_max_y = field_cy + field_half_h + 48.0 * hitbox_scale;

            let is_telegraph = self.mobs[i].ai_state == Some(CombatAiState::Telegraph)
                || self.mobs[i].windup_timer.is_some_and(|w| w > 0.0);
            if is_telegraph {
                self.mobs[i].ai_state = Some(CombatAiState::Telegraph);
                let next_w = (self.mobs[i].windup_timer.unwrap_or(0.0) - dt).max(0.0);
                self.mobs[i].windup_timer = Some(next_w);
                if next_w <= 0.0 {
                    let tx = self.mobs[i].target_x.unwrap_or(pos.x);
                    let ty = self.mobs[i].target_y.unwrap_or(pos.y);
                    let mx = self.mobs[i].x;
                    let my = self.mobs[i].y;
                    let ldx = tx - mx;
                    let ldy = ty - my;
                    let l_dist = ldx.hypot(ldy);
                    let (ux, uy) = if l_dist > 1.0 {
                        (ldx / l_dist, ldy / l_dist)
                    } else {
                        (1.0, 0.0)
                    };

                    let pat_kind = self.mobs[i].pattern_kind;
                    let do_dash = matches!(
                        pat_kind,
                        Some(
                            MobPatternKind::Charge
                                | MobPatternKind::Lunge
                                | MobPatternKind::Pinch
                        )
                    );
                    if do_dash {
                        let dash_dur = if hitbox_scale > 1.0 { 0.24 } else { 0.2 };
                        let max_dash = 185.0 * hitbox_scale;
                        let dash_dist = max_dash.min((76.0 * hitbox_scale).max(l_dist + 22.0));
                        let mob = &mut self.mobs[i];
                        mob.ai_state = Some(CombatAiState::Dash);
                        mob.dash_duration = Some(dash_dur);
                        mob.dash_timer = Some(dash_dur);
                        mob.dash_dir_x = Some(ux);
                        mob.dash_dir_y = Some(uy);
                        mob.dash_speed = Some(dash_dist / dash_dur);
                        mob.dash_hit_player = Some(false);
                    } else {
                        ctx.spawn_shockwave(mx, my, 44.0 * hitbox_scale, &mob_accent_color);
                        let mob = &mut self.mobs[i];
                        mob.ai_state = Some(CombatAiState::Recover);
                        mob.recover_timer = Some(0.56);
                    }
                }
                continue;
            }

            if self.mobs[i].ai_state == Some(CombatAiState::Dash) {
                let next_dash = (self.mobs[i].dash_timer.unwrap_or(0.0) - dt).max(0.0);
                let step = self.mobs[i].dash_speed.unwrap_or(mob_def_speed * 2.8) * dt;
                let dir_x = self.mobs[i].dash_dir_x.unwrap_or(1.0);
                let dir_y = self.mobs[i].dash_dir_y.unwrap_or(0.0);
                self.mobs[i].dash_timer = Some(next_dash);
                self.mobs[i].x = (self.mobs[i].x + dir_x * step).clamp(f_min_x, f_max_x);
                self.mobs[i].y = (self.mobs[i].y + dir_y * step).clamp(f_min_y, f_max_y);
                let mx = self.mobs[i].x;
                let my = self.mobs[i].y;

                if !self.mobs[i].dash_hit_player.unwrap_or(false)
                    && (pos.x - mx).hypot(pos.y - my) <= dash_hit_r
                    && ctx.get_player_altitude() < dodge_alt
                {
                    self.mobs[i].dash_hit_player = Some(true);
                    self.mobs[i].attack_timer = mob_attack_cooldown;
                    damage_player_internal(
                        &mut self.player_hp,
                        &mut self.player_invuln,
                        js_round(mob_scaled.damage * 1.18),
                        &mob_name,
                        ctx,
                    );
                    ctx.spawn_particles(mx, my - 8.0, &mob_accent_color, 5, 135.0);
                }
                if next_dash <= 0.0 {
                    ctx.spawn_shockwave(mx, my, 52.0 * hitbox_scale, &mob_accent_color);
                    self.mobs[i].ai_state = Some(CombatAiState::Recover);
                    self.mobs[i].recover_timer = Some(0.64);
                }
                continue;
            }

            if self.mobs[i].ai_state == Some(CombatAiState::Recover) {
                let next_rec = (self.mobs[i].recover_timer.unwrap_or(0.0) - dt).max(0.0);
                self.mobs[i].recover_timer = Some(next_rec);
                if next_rec <= 0.0 {
                    self.mobs[i].ai_state = Some(CombatAiState::Chase);
                    self.mobs[i].pattern_timer = Some(if hitbox_scale > 1.0 { 2.25 } else { 2.6 });
                }
                continue;
            }

            let mx = self.mobs[i].x;
            let my = self.mobs[i].y;
            let dx = pos.x - mx;
            let dy = pos.y - my;
            let dist = dx.hypot(dy);
            let player_near_field = (pos.x - field_cx).abs() <= field_half_w + 120.0 * hitbox_scale
                && (pos.y - field_cy).abs() <= field_half_h + 120.0 * hitbox_scale;

            if player_near_field && dist <= effective_aggro {
                self.mobs[i].ai_state = Some(CombatAiState::Chase);
                let next_pat = self.mobs[i].pattern_timer.unwrap_or(2.4) - dt;
                self.mobs[i].pattern_timer = Some(next_pat);

                if next_pat <= 0.0 && dist <= (200.0 * hitbox_scale).max(effective_aggro * 0.92) {
                    let lead = compute_lead_aim_target(
                        mx,
                        my,
                        pos.x,
                        pos.y,
                        self.player_vel_x,
                        self.player_vel_y,
                        0.42,
                        135.0 * hitbox_scale,
                    );
                    let aim_dx = lead.x - mx;
                    let aim_dy = lead.y - my;
                    let aim_ang = aim_dy.atan2(aim_dx);
                    let aim_dist = aim_dx.hypot(aim_dy);
                    let alt_pattern = is_large_mob_kind(mob_kind) && (self.telegraph_cursor & 1) == 1;

                    if mob_style == EntityAttackStyle::Web {
                        if alt_pattern {
                            let end_x = (mx + aim_ang.cos() * 210.0_f64.min(aim_dist + 40.0)).clamp(f_min_x, f_max_x);
                            let end_y = (my + aim_ang.sin() * 210.0_f64.min(aim_dist + 40.0)).clamp(f_min_y, f_max_y);
                            let mob = &mut self.mobs[i];
                            mob.pattern_timer = Some(2.9);
                            mob.pattern_kind = Some(MobPatternKind::Lunge);
                            mob.ai_state = Some(CombatAiState::Telegraph);
                            mob.windup_duration = Some(0.5);
                            mob.windup_timer = Some(0.5);
                            mob.target_x = Some(end_x);
                            mob.target_y = Some(end_y);
                            spawn_telegraph_in(
                                &mut self.telegraphs,
                                &mut self.telegraph_cursor,
                                mx,
                                my,
                                78.0,
                                0.5,
                                js_round(mob_def_damage * 1.22),
                                "#A855F7",
                                false,
                                85.0,
                                &mob_name,
                                Some(TelegraphOpts {
                                    shape: Some(TelegraphShape::Line),
                                    end_x: Some(end_x),
                                    end_y: Some(end_y),
                                    width: Some(78.0),
                                }),
                            );
                            spawn_telegraph_in(
                                &mut self.telegraphs,
                                &mut self.telegraph_cursor,
                                end_x,
                                end_y,
                                92.0,
                                0.92,
                                js_round(mob_def_damage * 1.15),
                                "#C084FC",
                                false,
                                70.0,
                                &mob_name,
                                Some(TelegraphOpts {
                                    shape: Some(TelegraphShape::Ring),
                                    ..TelegraphOpts::default()
                                }),
                            );
                        } else {
                            let mob = &mut self.mobs[i];
                            mob.pattern_timer = Some(3.0);
                            mob.pattern_kind = Some(MobPatternKind::Web);
                            mob.ai_state = Some(CombatAiState::Telegraph);
                            mob.windup_duration = Some(0.44);
                            mob.windup_timer = Some(0.44);
                            mob.target_x = Some(lead.x);
                            mob.target_y = Some(lead.y);
                            spawn_telegraph_in(
                                &mut self.telegraphs,
                                &mut self.telegraph_cursor,
                                lead.x,
                                lead.y,
                                68.0 * pat_scale,
                                0.92,
                                js_round(mob_def_damage * 1.15),
                                "#A855F7",
                                false,
                                0.0,
                                &mob_name,
                                Some(TelegraphOpts {
                                    shape: Some(TelegraphShape::Circle),
                                    ..TelegraphOpts::default()
                                }),
                            );
                            for side in [-0.72_f64, 0.72] {
                                spawn_telegraph_in(
                                    &mut self.telegraphs,
                                    &mut self.telegraph_cursor,
                                    lead.x + (aim_ang + side).cos() * 94.0,
                                    lead.y + (aim_ang + side).sin() * 94.0,
                                    56.0 * pat_scale,
                                    1.02,
                                    mob_def_damage,
                                    "#C084FC",
                                    false,
                                    0.0,
                                    &mob_name,
                                    Some(TelegraphOpts {
                                        shape: Some(TelegraphShape::Circle),
                                        ..TelegraphOpts::default()
                                    }),
                                );
                            }
                        }
                    } else if mob_style == EntityAttackStyle::Venom {
                        if alt_pattern {
                            let end_x = (mx + aim_ang.cos() * 190.0_f64.min(aim_dist + 28.0)).clamp(f_min_x, f_max_x);
                            let end_y = (my + aim_ang.sin() * 190.0_f64.min(aim_dist + 28.0)).clamp(f_min_y, f_max_y);
                            let mob = &mut self.mobs[i];
                            mob.pattern_timer = Some(2.85);
                            mob.pattern_kind = Some(MobPatternKind::Charge);
                            mob.ai_state = Some(CombatAiState::Telegraph);
                            mob.windup_duration = Some(0.48);
                            mob.windup_timer = Some(0.48);
                            mob.target_x = Some(end_x);
                            mob.target_y = Some(end_y);
                            spawn_telegraph_in(
                                &mut self.telegraphs,
                                &mut self.telegraph_cursor,
                                lead.x,
                                lead.y,
                                102.0,
                                0.88,
                                js_round(mob_def_damage * 1.2),
                                "#22C55E",
                                false,
                                75.0,
                                &mob_name,
                                Some(TelegraphOpts {
                                    shape: Some(TelegraphShape::Ring),
                                    ..TelegraphOpts::default()
                                }),
                            );
                            for spread in [-0.82_f64, 0.82] {
                                spawn_telegraph_in(
                                    &mut self.telegraphs,
                                    &mut self.telegraph_cursor,
                                    mx + (aim_ang + spread).cos() * 145.0,
                                    my + (aim_ang + spread).sin() * 145.0,
                                    64.0,
                                    0.94,
                                    mob_def_damage,
                                    "#4ADE80",
                                    false,
                                    45.0,
                                    &mob_name,
                                    Some(TelegraphOpts {
                                        shape: Some(TelegraphShape::Circle),
                                        ..TelegraphOpts::default()
                                    }),
                                );
                            }
                        } else {
                            let mob = &mut self.mobs[i];
                            mob.pattern_timer = Some(2.9);
                            mob.pattern_kind = Some(MobPatternKind::Venom);
                            mob.ai_state = Some(CombatAiState::Telegraph);
                            mob.windup_duration = Some(0.4);
                            mob.windup_timer = Some(0.4);
                            mob.target_x = Some(lead.x);
                            mob.target_y = Some(lead.y);
                            for spread in [-0.55_f64, 0.0, 0.55] {
                                let reach = (135.0 * pat_scale).min((75.0 * pat_scale).max(aim_dist + 18.0));
                                spawn_telegraph_in(
                                    &mut self.telegraphs,
                                    &mut self.telegraph_cursor,
                                    mx + (aim_ang + spread).cos() * reach,
                                    my + (aim_ang + spread).sin() * reach,
                                    54.0 * pat_scale,
                                    0.84,
                                    mob_def_damage,
                                    "#22C55E",
                                    false,
                                    40.0,
                                    &mob_name,
                                    Some(TelegraphOpts {
                                        shape: Some(TelegraphShape::Circle),
                                        ..TelegraphOpts::default()
                                    }),
                                );
                            }
                        }
                    } else if mob_style == EntityAttackStyle::Slash {
                        if alt_pattern {
                            let dash_dist = 230.0_f64.min(110.0_f64.max(aim_dist + 30.0));
                            let end_x = (mx + aim_ang.cos() * dash_dist).clamp(f_min_x, f_max_x);
                            let end_y = (my + aim_ang.sin() * dash_dist).clamp(f_min_y, f_max_y);
                            let mob = &mut self.mobs[i];
                            mob.pattern_timer = Some(2.75);
                            mob.pattern_kind = Some(MobPatternKind::Lunge);
                            mob.ai_state = Some(CombatAiState::Telegraph);
                            mob.windup_duration = Some(0.46);
                            mob.windup_timer = Some(0.46);
                            mob.target_x = Some(end_x);
                            mob.target_y = Some(end_y);
                            spawn_telegraph_in(
                                &mut self.telegraphs,
                                &mut self.telegraph_cursor,
                                mx,
                                my,
                                84.0,
                                0.46,
                                js_round(mob_def_damage * 1.25),
                                "#84CC16",
                                false,
                                95.0,
                                &mob_name,
                                Some(TelegraphOpts {
                                    shape: Some(TelegraphShape::Line),
                                    end_x: Some(end_x),
                                    end_y: Some(end_y),
                                    width: Some(84.0),
                                }),
                            );
                            spawn_telegraph_in(
                                &mut self.telegraphs,
                                &mut self.telegraph_cursor,
                                end_x,
                                end_y,
                                98.0,
                                0.88,
                                js_round(mob_def_damage * 1.2),
                                "#BEF264",
                                false,
                                95.0,
                                &mob_name,
                                Some(TelegraphOpts {
                                    shape: Some(TelegraphShape::Cross),
                                    ..TelegraphOpts::default()
                                }),
                            );
                        } else {
                            let mob = &mut self.mobs[i];
                            mob.pattern_timer = Some(2.75);
                            mob.pattern_kind = Some(MobPatternKind::Slash);
                            mob.ai_state = Some(CombatAiState::Telegraph);
                            mob.windup_duration = Some(0.42);
                            mob.windup_timer = Some(0.42);
                            mob.target_x = Some(lead.x);
                            mob.target_y = Some(lead.y);
                            spawn_telegraph_in(
                                &mut self.telegraphs,
                                &mut self.telegraph_cursor,
                                lead.x + aim_ang.cos() * 18.0,
                                lead.y + aim_ang.sin() * 18.0,
                                86.0 * pat_scale,
                                0.78,
                                js_round(mob_def_damage * 1.2),
                                "#84CC16",
                                false,
                                95.0,
                                &mob_name,
                                Some(TelegraphOpts {
                                    shape: Some(TelegraphShape::Cross),
                                    ..TelegraphOpts::default()
                                }),
                            );
                        }
                    } else if mob_style == EntityAttackStyle::Crystal {
                        if alt_pattern {
                            let mob = &mut self.mobs[i];
                            mob.pattern_timer = Some(3.0);
                            mob.pattern_kind = Some(MobPatternKind::Crystal);
                            mob.ai_state = Some(CombatAiState::Telegraph);
                            mob.windup_duration = Some(0.48);
                            mob.windup_timer = Some(0.48);
                            mob.target_x = Some(lead.x);
                            mob.target_y = Some(lead.y);
                            spawn_telegraph_in(
                                &mut self.telegraphs,
                                &mut self.telegraph_cursor,
                                mx,
                                my,
                                126.0,
                                0.85,
                                js_round(mob_def_damage * 1.25),
                                "#38BDF8",
                                false,
                                105.0,
                                &mob_name,
                                Some(TelegraphOpts {
                                    shape: Some(TelegraphShape::Ring),
                                    ..TelegraphOpts::default()
                                }),
                            );
                            for side in [-0.65_f64, 0.65] {
                                spawn_telegraph_in(
                                    &mut self.telegraphs,
                                    &mut self.telegraph_cursor,
                                    lead.x + (aim_ang + side).cos() * 72.0,
                                    lead.y + (aim_ang + side).sin() * 72.0,
                                    66.0,
                                    0.96,
                                    mob_def_damage,
                                    "#7DD3FC",
                                    false,
                                    80.0,
                                    &mob_name,
                                    Some(TelegraphOpts {
                                        shape: Some(TelegraphShape::Circle),
                                        ..TelegraphOpts::default()
                                    }),
                                );
                            }
                        } else {
                            let mob = &mut self.mobs[i];
                            mob.pattern_timer = Some(3.0);
                            mob.pattern_kind = Some(MobPatternKind::Crystal);
                            mob.ai_state = Some(CombatAiState::Telegraph);
                            mob.windup_duration = Some(0.46);
                            mob.windup_timer = Some(0.46);
                            mob.target_x = Some(lead.x);
                            mob.target_y = Some(lead.y);
                            let step_len = 68.0_f64.max(115.0_f64.min(aim_dist / 2.2));
                            for k in 1..=3 {
                                spawn_telegraph_in(
                                    &mut self.telegraphs,
                                    &mut self.telegraph_cursor,
                                    mx + aim_ang.cos() * step_len * (k as f64),
                                    my + aim_ang.sin() * step_len * (k as f64),
                                    62.0 * pat_scale,
                                    0.68 + ((k - 1) as f64) * 0.2,
                                    js_round(mob_def_damage * 1.25),
                                    "#38BDF8",
                                    false,
                                    95.0,
                                    &mob_name,
                                    Some(TelegraphOpts {
                                        shape: Some(TelegraphShape::Circle),
                                        ..TelegraphOpts::default()
                                    }),
                                );
                            }
                        }
                    } else if mob_style == EntityAttackStyle::ShockRing {
                        let is_self_ring = mob_kind == MobKind::Ladybug;
                        let rx = if is_self_ring { mx } else { lead.x };
                        let ry = if is_self_ring { my } else { lead.y };
                        let mob = &mut self.mobs[i];
                        mob.pattern_timer = Some(2.8);
                        mob.pattern_kind = Some(MobPatternKind::Charge);
                        mob.ai_state = Some(CombatAiState::Telegraph);
                        mob.windup_duration = Some(0.42);
                        mob.windup_timer = Some(0.42);
                        mob.target_x = Some(rx);
                        mob.target_y = Some(ry);
                        spawn_telegraph_in(
                            &mut self.telegraphs,
                            &mut self.telegraph_cursor,
                            rx,
                            ry,
                            if is_self_ring { 92.0 } else { 78.0 } * pat_scale,
                            0.78,
                            js_round(mob_def_damage * 1.15),
                            if mob_kind == MobKind::Ant {
                                "#F97316"
                            } else {
                                "#FB7185"
                            },
                            false,
                            72.0,
                            &mob_name,
                            Some(TelegraphOpts {
                                shape: Some(TelegraphShape::Ring),
                                ..TelegraphOpts::default()
                            }),
                        );
                    } else if mob_style == EntityAttackStyle::Pincer {
                        if alt_pattern {
                            let end_x = (mx + aim_ang.cos() * 215.0_f64.min(aim_dist + 35.0)).clamp(f_min_x, f_max_x);
                            let end_y = (my + aim_ang.sin() * 215.0_f64.min(aim_dist + 35.0)).clamp(f_min_y, f_max_y);
                            let mob = &mut self.mobs[i];
                            mob.pattern_timer = Some(2.7);
                            mob.pattern_kind = Some(MobPatternKind::Lunge);
                            mob.ai_state = Some(CombatAiState::Telegraph);
                            mob.windup_duration = Some(0.48);
                            mob.windup_timer = Some(0.48);
                            mob.target_x = Some(end_x);
                            mob.target_y = Some(end_y);
                            spawn_telegraph_in(
                                &mut self.telegraphs,
                                &mut self.telegraph_cursor,
                                mx,
                                my,
                                82.0,
                                0.48,
                                js_round(mob_def_damage * 1.18),
                                "#FB7185",
                                false,
                                75.0,
                                &mob_name,
                                Some(TelegraphOpts {
                                    shape: Some(TelegraphShape::Line),
                                    end_x: Some(end_x),
                                    end_y: Some(end_y),
                                    width: Some(82.0),
                                }),
                            );
                            spawn_telegraph_in(
                                &mut self.telegraphs,
                                &mut self.telegraph_cursor,
                                end_x,
                                end_y,
                                114.0,
                                0.86,
                                js_round(mob_def_damage * 1.15),
                                "#FDA4AF",
                                false,
                                80.0,
                                &mob_name,
                                Some(TelegraphOpts {
                                    shape: Some(TelegraphShape::Ring),
                                    ..TelegraphOpts::default()
                                }),
                            );
                        } else {
                            let mob = &mut self.mobs[i];
                            mob.pattern_timer = Some(2.75);
                            mob.pattern_kind = Some(MobPatternKind::Pinch);
                            mob.ai_state = Some(CombatAiState::Telegraph);
                            mob.windup_duration = Some(0.44);
                            mob.windup_timer = Some(0.44);
                            mob.target_x = Some(lead.x);
                            mob.target_y = Some(lead.y);
                            for side in [-1.0_f64, 1.0] {
                                let p_ang = aim_ang + side * (PI * 0.5);
                                spawn_telegraph_in(
                                    &mut self.telegraphs,
                                    &mut self.telegraph_cursor,
                                    lead.x + p_ang.cos() * 58.0,
                                    lead.y + p_ang.sin() * 58.0,
                                    66.0 * pat_scale,
                                    0.76,
                                    js_round(mob_def_damage * 1.1),
                                    "#FB7185",
                                    false,
                                    65.0,
                                    &mob_name,
                                    Some(TelegraphOpts {
                                        shape: Some(TelegraphShape::Circle),
                                        ..TelegraphOpts::default()
                                    }),
                                );
                            }
                        }
                    } else {
                        // charge & lunge: telegraphed line rush corridor + dash (и усиленный рывок+удар по площади у оборотня)
                        let is_werewolf = mob_style == EntityAttackStyle::Lunge;
                        let windup_dur = if is_werewolf { 0.50 } else { 0.64 };
                        let dash_dist = (185.0 * hitbox_scale).min((85.0 * hitbox_scale).max(aim_dist + 26.0));
                        let end_x = (mx + aim_ang.cos() * dash_dist).clamp(f_min_x, f_max_x);
                        let end_y = (my + aim_ang.sin() * dash_dist).clamp(f_min_y, f_max_y);
                        let mob = &mut self.mobs[i];
                        mob.pattern_timer = Some(2.75);
                        mob.pattern_kind = Some(if is_werewolf {
                            MobPatternKind::Lunge
                        } else {
                            MobPatternKind::Charge
                        });
                        mob.ai_state = Some(CombatAiState::Telegraph);
                        mob.windup_duration = Some(windup_dur);
                        mob.windup_timer = Some(windup_dur);
                        mob.target_x = Some(end_x);
                        mob.target_y = Some(end_y);
                        let line_w = if is_werewolf { 84.0 } else { 56.0 };
                        spawn_telegraph_in(
                            &mut self.telegraphs,
                            &mut self.telegraph_cursor,
                            mx,
                            my,
                            line_w,
                            windup_dur,
                            js_round(mob_def_damage * 1.15),
                            if is_werewolf { "#EF4444" } else { "#F59E0B" },
                            false,
                            if is_werewolf { 95.0 } else { 85.0 },
                            &mob_name,
                            Some(TelegraphOpts {
                                shape: Some(TelegraphShape::Line),
                                end_x: Some(end_x),
                                end_y: Some(end_y),
                                width: Some(line_w),
                            }),
                        );
                        if alt_pattern && is_werewolf {
                            spawn_telegraph_in(
                                &mut self.telegraphs,
                                &mut self.telegraph_cursor,
                                end_x,
                                end_y,
                                114.0,
                                windup_dur + 0.34,
                                js_round(mob_def_damage * 1.25),
                                "#F87171",
                                false,
                                105.0,
                                &mob_name,
                                Some(TelegraphOpts {
                                    shape: Some(TelegraphShape::Ring),
                                    ..TelegraphOpts::default()
                                }),
                            );
                        }
                    }
                    continue;
                }

                if dist > chase_stop_dist {
                    let step = dist.min(mob_def_speed * dt);
                    self.mobs[i].x = (mx + (dx / dist) * step).clamp(f_min_x, f_max_x);
                    self.mobs[i].y = (my + (dy / dist) * step).clamp(f_min_y, f_max_y);
                }
                if dist <= contact_radius
                    && self.mobs[i].attack_timer <= 0.0
                    && ctx.get_player_altitude() < dodge_alt
                {
                    self.mobs[i].attack_timer = mob_attack_cooldown;
                    damage_player_internal(
                        &mut self.player_hp,
                        &mut self.player_invuln,
                        mob_scaled.damage,
                        &mob_name,
                        ctx,
                    );
                }
            } else {
                self.mobs[i].ai_state = Some(CombatAiState::Patrol);
                let prev_pat = self.mobs[i].pattern_timer.unwrap_or(1.8);
                self.mobs[i].pattern_timer = Some(prev_pat.max(1.2));
                let bob_phase = self.mobs[i].bob_phase;
                let home_x = self.mobs[i].home_x;
                let home_y = self.mobs[i].home_y;
                let patrol_x = home_x + (elapsed_sec * 0.9 + bob_phase * 0.2).cos() * 34.0;
                let patrol_y = home_y + (elapsed_sec * 0.8 + bob_phase * 0.2).sin() * 26.0;
                let pdx = patrol_x - mx;
                let pdy = patrol_y - my;
                let p_dist = pdx.hypot(pdy);
                if p_dist > 2.0 {
                    let step = p_dist.min(mob_def_speed * 0.45 * dt);
                    self.mobs[i].x += (pdx / p_dist) * step;
                    self.mobs[i].y += (pdy / p_dist) * step;
                }
            }
        }

        // Update bosses: patrol -> chase -> telegraph -> dash/strike -> recover
        for i in 0..self.bosses.len() {
            self.bosses[i].bob_phase += dt * 2.6;
            self.bosses[i].hit_flash = (self.bosses[i].hit_flash - dt).max(0.0);
            self.bosses[i].attack_timer = (self.bosses[i].attack_timer - dt).max(0.0);

            let Some(def) = ctx.catalog().boss_by_id.get(&self.bosses[i].kind).cloned() else {
                continue;
            };
            let spawn_mode = def.spawn_mode.unwrap_or(BossSpawnMode::Fixed);
            let style = def.attack_style.unwrap_or(EntityAttackStyle::ShockRing);

            if !self.bosses[i].active || self.bosses[i].hp <= 0.0 {
                self.bosses[i].ai_state = Some(CombatAiState::Patrol);
                self.bosses[i].windup_timer = Some(0.0);
                self.bosses[i].recover_timer = Some(0.0);
                self.bosses[i].dash_timer = Some(0.0);
                if spawn_mode == BossSpawnMode::Fixed {
                    self.bosses[i].respawn_timer -= dt * respawn_speed;
                    if self.bosses[i].respawn_timer <= 0.0 {
                        let lvl = get_boss_dynamic_level(
                            ctx.catalog(),
                            save,
                            def.kind,
                            get_field_mob_base_difficulty(def.required_bees.unwrap_or(0)),
                        );
                        let max_hp = get_scaled_boss_max_hp(def.base_hp, lvl);
                        let boss = &mut self.bosses[i];
                        boss.level = lvl;
                        boss.max_hp = max_hp;
                        boss.hp = max_hp;
                        boss.phase = 1;
                        boss.special_timer = 2.2;
                        boss.active = true;
                        boss.x = boss.home_x;
                        boss.y = boss.home_y;
                    }
                }
                continue;
            }

            if spawn_mode == BossSpawnMode::Fixed
                && !is_field_gate_open(save, def.required_bees.unwrap_or(0))
            {
                continue;
            }

            if spawn_mode != BossSpawnMode::Fixed {
                self.bosses[i].despawn_timer -= dt;
                if self.bosses[i].despawn_timer <= 0.0 {
                    self.bosses[i].active = false;
                    self.bosses[i].hp = 0.0;
                    continue;
                }
            }

            self.bosses[i].phase = get_boss_phase(self.bosses[i].hp, self.bosses[i].max_hp);

            if self.bosses[i].ai_state == Some(CombatAiState::Telegraph)
                && self.bosses[i].windup_timer.unwrap_or(0.0) > 0.0
            {
                let next_w = (self.bosses[i].windup_timer.unwrap_or(0.0) - dt).max(0.0);
                self.bosses[i].windup_timer = Some(next_w);
                if next_w <= 0.0 {
                    let tx = self.bosses[i].target_x.unwrap_or(pos.x);
                    let ty = self.bosses[i].target_y.unwrap_or(pos.y);
                    trigger_boss_special_in(
                        &mut self.telegraphs,
                        &mut self.telegraph_cursor,
                        &def,
                        &self.bosses[i],
                        tx,
                        ty,
                    );
                    let boss = &mut self.bosses[i];
                    if style == EntityAttackStyle::Charge {
                        let dx = tx - boss.x;
                        let dy = ty - boss.y;
                        let d = dx.hypot(dy);
                        boss.ai_state = Some(CombatAiState::Dash);
                        boss.dash_timer = Some(0.22);
                        boss.dash_dir_x = Some(if d > 1.0 { dx / d } else { 1.0 });
                        boss.dash_dir_y = Some(if d > 1.0 { dy / d } else { 0.0 });
                        boss.dash_speed =
                            Some(def.speed * if boss.phase == 2 { 3.2 } else { 2.7 });
                        boss.dash_hit_player = Some(false);
                    } else {
                        boss.ai_state = Some(CombatAiState::Recover);
                        boss.recover_timer = Some(if boss.phase == 2 { 0.48 } else { 0.64 });
                    }
                }
                continue;
            }

            if self.bosses[i].ai_state == Some(CombatAiState::Dash) {
                let next_dash = (self.bosses[i].dash_timer.unwrap_or(0.0) - dt).max(0.0);
                let step = self.bosses[i].dash_speed.unwrap_or(def.speed * 2.7) * dt;
                let dir_x = self.bosses[i].dash_dir_x.unwrap_or(1.0);
                let dir_y = self.bosses[i].dash_dir_y.unwrap_or(0.0);
                self.bosses[i].dash_timer = Some(next_dash);
                self.bosses[i].x += dir_x * step;
                self.bosses[i].y += dir_y * step;
                let bx = self.bosses[i].x;
                let by = self.bosses[i].y;
                let b_phase = self.bosses[i].phase;

                if !self.bosses[i].dash_hit_player.unwrap_or(false)
                    && (pos.x - bx).hypot(pos.y - by) <= 58.0
                    && (def.kind == BossKind::MondoChick || ctx.get_player_altitude() < 46.0)
                {
                    self.bosses[i].dash_hit_player = Some(true);
                    self.bosses[i].attack_timer = def.attack_cooldown;
                    let dmg = compute_boss_strike_damage(
                        def.damage,
                        b_phase,
                        def.phase2_mult.unwrap_or(1.3),
                    );
                    let boss_label = crate::i18n::boss_name(
                        ctx.catalog(),
                        def.kind,
                        save.resolved_language(),
                    )
                    .to_string();
                    damage_player_internal(
                        &mut self.player_hp,
                        &mut self.player_invuln,
                        dmg,
                        &boss_label,
                        ctx,
                    );
                }
                if next_dash <= 0.0 {
                    ctx.spawn_shockwave(bx, by, 76.0, &def.accent_color);
                    let boss = &mut self.bosses[i];
                    boss.ai_state = Some(CombatAiState::Recover);
                    boss.recover_timer = Some(if boss.phase == 2 { 0.52 } else { 0.68 });
                }
                continue;
            }

            if self.bosses[i].ai_state == Some(CombatAiState::Recover) {
                let next_rec = (self.bosses[i].recover_timer.unwrap_or(0.0) - dt).max(0.0);
                self.bosses[i].recover_timer = Some(next_rec);
                if next_rec <= 0.0 {
                    let boss = &mut self.bosses[i];
                    boss.ai_state = Some(CombatAiState::Chase);
                    boss.special_timer = if boss.phase == 2 { 2.4 } else { 3.5 };
                }
                continue;
            }

            let b_phase = self.bosses[i].phase;
            self.bosses[i].special_timer -= dt * if b_phase == 2 { 1.4 } else { 1.0 };

            let bx = self.bosses[i].x;
            let by = self.bosses[i].y;
            let b_home_x = self.bosses[i].home_x;
            let b_home_y = self.bosses[i].home_y;
            let dx = pos.x - bx;
            let dy = pos.y - by;
            let dist = dx.hypot(dy);
            let from_home = (pos.x - b_home_x).hypot(pos.y - b_home_y);

            if dist <= def.aggro_radius && from_home <= 760.0 {
                self.bosses[i].ai_state = Some(CombatAiState::Chase);
                if dist > 42.0 {
                    let speed_boost = if b_phase == 2 { 1.15 } else { 1.0 };
                    let step = dist.min(def.speed * speed_boost * dt);
                    self.bosses[i].x += (dx / dist) * step;
                    self.bosses[i].y += (dy / dist) * step;
                }
                if dist <= 56.0
                    && self.bosses[i].attack_timer <= 0.0
                    && (def.kind == BossKind::MondoChick || ctx.get_player_altitude() < 46.0)
                {
                    self.bosses[i].attack_timer =
                        def.attack_cooldown / if b_phase == 2 { 1.25 } else { 1.0 };
                    let dmg = compute_boss_strike_damage(
                        def.damage,
                        b_phase,
                        def.phase2_mult.unwrap_or(1.3),
                    );
                    let boss_label = crate::i18n::boss_name(
                        ctx.catalog(),
                        def.kind,
                        save.resolved_language(),
                    )
                    .to_string();
                    damage_player_internal(
                        &mut self.player_hp,
                        &mut self.player_invuln,
                        dmg,
                        &boss_label,
                        ctx,
                    );
                }
                if self.bosses[i].special_timer <= 0.0 {
                    let lead = compute_lead_aim_target(
                        self.bosses[i].x,
                        self.bosses[i].y,
                        pos.x,
                        pos.y,
                        self.player_vel_x,
                        self.player_vel_y,
                        if b_phase == 2 { 0.5 } else { 0.42 },
                        165.0,
                    );
                    let windup_dur = if b_phase == 2 { 0.42 } else { 0.54 };
                    let boss = &mut self.bosses[i];
                    boss.ai_state = Some(CombatAiState::Telegraph);
                    boss.windup_duration = Some(windup_dur);
                    boss.windup_timer = Some(windup_dur);
                    boss.target_x = Some(lead.x);
                    boss.target_y = Some(lead.y);
                    boss.special_timer = if b_phase == 2 { 2.6 } else { 3.8 };
                }
            } else {
                self.bosses[i].ai_state = Some(CombatAiState::Patrol);
                let hdx = b_home_x - bx;
                let hdy = b_home_y - by;
                let h_dist = hdx.hypot(hdy);
                if h_dist > 4.0 {
                    let step = h_dist.min(def.speed * 0.7 * dt);
                    self.bosses[i].x += (hdx / h_dist) * step;
                    self.bosses[i].y += (hdy / h_dist) * step;
                }
            }
        }
    }

    pub fn damage_player(
        &mut self,
        dmg: f64,
        attacker_name: &str,
        ctx: &mut dyn EngineRuntimeContext,
    ) {
        damage_player_internal(
            &mut self.player_hp,
            &mut self.player_invuln,
            dmg,
            attacker_name,
            ctx,
        );
    }

    pub fn damage_mob_by_id(
        &mut self,
        mob_id: &str,
        dmg: f64,
        ctx: &mut dyn EngineRuntimeContext,
    ) {
        let Some(idx) = self.mobs.iter().position(|m| m.id == mob_id) else {
            return;
        };
        self.damage_mob_at(idx, dmg, ctx);
    }

    pub fn damage_mob_at(&mut self, idx: usize, dmg: f64, ctx: &mut dyn EngineRuntimeContext) {
        if idx >= self.mobs.len() || self.mobs[idx].hp <= 0.0 {
            return;
        }
        let mob_kind = self.mobs[idx].kind;
        let Some(def) = ctx.catalog().entities.mobs.get(&mob_kind).cloned() else {
            return;
        };
        self.mobs[idx].hp = (self.mobs[idx].hp - dmg).max(0.0);
        self.mobs[idx].hit_flash = 0.16;
        let mob_x = self.mobs[idx].x;
        let mob_y = self.mobs[idx].y;
        let mob_hp = self.mobs[idx].hp;
        let mob_level = self.mobs[idx].level.unwrap_or(1);

        if mob_hp > 0.0 {
            ctx.play_sound(SimSound::Hit);
        }
        ctx.spawn_particles(mob_x, mob_y - 10.0, &def.accent_color, 3, 110.0);

        if mob_hp <= 0.0 {
            self.mobs[idx].respawn_timer = def.respawn_sec;
            let luck = 1.0 + get_gifted_bonuses(&ctx.get_save_state().bees).loot_luck_bonus;
            let got_ticket: f64 = if ctx.random_f64() < def.ticket_chance * luck {
                1.0
            } else {
                0.0
            };
            let mut rolled_loot: Vec<(ItemId, u32)> = Vec::new();
            if let Some(ref loot_table) = def.loot_table {
                if !loot_table.is_empty() {
                    for entry in loot_table {
                        if ctx.random_f64() < (entry.chance * luck).min(0.95) {
                            rolled_loot.push((entry.item_id, entry.count));
                        }
                    }
                } else if let Some(berry) = def.berry_drop {
                    if ctx.random_f64() < 0.45 * luck {
                        rolled_loot.push((ItemId::from(berry), 1));
                    }
                }
            } else if let Some(berry) = def.berry_drop {
                if ctx.random_f64() < 0.45 * luck {
                    rolled_loot.push((ItemId::from(berry), 1));
                }
            }

            let sticker_chance = def.sticker_chance.unwrap_or(0.0) * luck;
            let picked_sticker = if let Some(ref pool) = def.sticker_pool {
                if !pool.is_empty() && sticker_chance > 0.0 && ctx.random_f64() < sticker_chance {
                    let s_idx = (ctx.random_f64() * (pool.len() as f64)).floor() as usize;
                    pool.get(s_idx)
                        .and_then(|sid| ctx.catalog().sticker_by_id.get(sid))
                        .cloned()
                } else {
                    None
                }
            } else {
                None
            };

            ctx.spawn_shockwave(mob_x, mob_y, 70.0, &def.body_color);
            ctx.spawn_particles(mob_x, mob_y - 10.0, "#FBBF24", 8, 150.0);
            ctx.spawn_honey_orb_to_counter(mob_x, mob_y - 12.0);

            let mob_rewards = get_scaled_mob_stats(&def, mob_level);
            let picked_sticker_id = picked_sticker.as_ref().map(|s| s.id);
            ctx.mutate_save_with_env(&mut |cat, _buffs, _elapsed, prev| {
                let mut next = add_direct_honey(prev, mob_rewards.reward_honey);
                next = add_inventory_item(cat, &next, ItemId::Treat, mob_rewards.reward_treats as i64);
                for &(item_id, count) in &rolled_loot {
                    next = add_inventory_item(cat, &next, item_id, count as i64);
                }
                if let Some(sid) = picked_sticker_id {
                    next = add_sticker(cat, &next, sid, 1);
                }
                next.tickets += got_ticket;
                let mut mobs_by_kind = next
                    .stats
                    .mobs_by_kind
                    .clone()
                    .unwrap_or_else(BTreeMap::new);
                let prev_kills = mobs_by_kind.get(&mob_kind).copied().unwrap_or(0);
                mobs_by_kind.insert(mob_kind, prev_kills + 1);
                next.stats.mobs_defeated = Some(next.stats.mobs_defeated.unwrap_or(0) + 1);
                next.stats.mobs_by_kind = Some(mobs_by_kind);
                next
            });

            let lang = ctx.get_save_state().resolved_language();
            let loc_mob_name = crate::i18n::mob_name(ctx.catalog(), mob_kind, lang).to_string();
            ctx.play_sound(SimSound::Success);
            let mut extra_parts = vec![
                match lang {
                    crate::types::AppLanguage::Ru => format!("+{} мёда", mob_rewards.reward_honey),
                    crate::types::AppLanguage::En => format!("+{} honey", mob_rewards.reward_honey),
                },
                match lang {
                    crate::types::AppLanguage::Ru => format!("+{} угощ.", mob_rewards.reward_treats),
                    crate::types::AppLanguage::En => format!("+{} treats", mob_rewards.reward_treats),
                },
            ];
            if got_ticket > 0.0 {
                extra_parts.push(
                    crate::i18n::pick(lang, "+1 билет", "+1 ticket").to_string(),
                );
            }
            for &(item_id, count) in &rolled_loot {
                let short_name = crate::i18n::item_short_name(ctx.catalog(), item_id, lang);
                extra_parts.push(format!("+{count} {short_name}"));
            }
            if let Some(ref st) = picked_sticker {
                let st_name = crate::i18n::sticker_name(ctx.catalog(), st.id, lang);
                extra_parts.push(match lang {
                    crate::types::AppLanguage::Ru => format!("Стикер «{st_name}»"),
                    crate::types::AppLanguage::En => format!("Sticker \"{st_name}\""),
                });
                let crit_st = match lang {
                    crate::types::AppLanguage::Ru => format!("Стикер: {st_name}!"),
                    crate::types::AppLanguage::En => format!("Sticker: {st_name}!"),
                };
                ctx.spawn_crit_text(mob_x, mob_y - 54.0, &crit_st, &st.color);
            }
            let summary = extra_parts.join(" · ");
            let win_crit = match lang {
                crate::types::AppLanguage::Ru => format!("{loc_mob_name}: победа!"),
                crate::types::AppLanguage::En => format!("{loc_mob_name}: defeated!"),
            };
            ctx.spawn_crit_text(mob_x, mob_y - 36.0, &win_crit, "#FDE047");
            let win_banner = match lang {
                crate::types::AppLanguage::Ru => format!("{loc_mob_name} побеждён!"),
                crate::types::AppLanguage::En => format!("{loc_mob_name} defeated!"),
            };
            ctx.show_banner(&win_banner, Some(&summary), "#86EFAC", Some(2.2));
        }
    }

    pub fn damage_boss_by_kind(
        &mut self,
        boss_kind: BossKind,
        dmg: f64,
        ctx: &mut dyn EngineRuntimeContext,
    ) {
        let Some(idx) = self.bosses.iter().position(|b| b.kind == boss_kind) else {
            return;
        };
        self.damage_boss_at(idx, dmg, ctx);
    }

    pub fn damage_boss_at(&mut self, idx: usize, dmg: f64, ctx: &mut dyn EngineRuntimeContext) {
        if idx >= self.bosses.len() || !self.bosses[idx].active || self.bosses[idx].hp <= 0.0 {
            return;
        }
        let boss_kind = self.bosses[idx].kind;
        let Some(def) = ctx.catalog().boss_by_id.get(&boss_kind).cloned() else {
            return;
        };

        let prev_phase = self.bosses[idx].phase;
        self.bosses[idx].hp = (self.bosses[idx].hp - dmg).max(0.0);
        self.bosses[idx].hit_flash = 0.18;

        let bx = self.bosses[idx].x;
        let by = self.bosses[idx].y;
        let bhp = self.bosses[idx].hp;
        let bmax_hp = self.bosses[idx].max_hp;
        let blevel = self.bosses[idx].level;

        let lang = ctx.get_save_state().resolved_language();
        let new_phase = get_boss_phase(bhp, bmax_hp);
        if bhp > 0.0 {
            ctx.play_sound(SimSound::Hit);
            if new_phase == 2 && prev_phase == 1 {
                self.bosses[idx].phase = 2;
                ctx.spawn_shockwave(bx, by - 12.0, 160.0, "#F43F5E");
                ctx.spawn_crit_text(
                    bx,
                    by - 46.0,
                    crate::i18n::pick(lang, "ФАЗА 2!", "PHASE 2!"),
                    "#F43F5E",
                );
                ctx.play_sound(SimSound::GateOpen);
            }
        }
        ctx.spawn_particles(bx, by - 18.0, &def.accent_color, 4, 130.0);

        if bhp <= 0.0 {
            self.bosses[idx].active = false;
            self.bosses[idx].respawn_timer = def.respawn_sec;
            self.bosses[idx].despawn_timer = 0.0;

            ctx.add_trauma(0.32);
            ctx.spawn_shockwave(bx, by - 16.0, 210.0, &def.accent_color);
            ctx.spawn_particles(bx, by - 20.0, "#FBBF24", 14, 210.0);
            for _ in 0..6 {
                let r = ctx.random_f64();
                ctx.spawn_honey_orb_to_counter(bx + (r - 0.5) * 44.0, by - 24.0);
            }

            let r_st_chance = ctx.random_f64();
            let r_st_pick = ctx.random_f64();
            let dropped_sticker =
                roll_sticker_drop(ctx.catalog(), StickerDropSource::Boss, r_st_chance, r_st_pick)
                    .cloned();

            let r_am_col = ctx.random_f64();
            let r_am_perk = ctx.random_f64();
            let r_am_drop = ctx.random_f64();
            let now_ms = ctx.now_ms();
            let dropped_sticker_id = dropped_sticker.as_ref().map(|s| s.id);

            let mut reward_summary = String::new();
            let mut amulet_offer: Option<BossAmuletDropOffer> = None;
            let mut dummy_rng = ChaCha8Rng::seed_from_u64(0);
            ctx.mutate_save_with_env(&mut |cat, _buffs, _elapsed, prev| {
                let res = apply_boss_defeat_rewards(cat, prev, &def, blevel, Some(now_ms));
                let r = res.rewards;
                let cur_lang = prev.resolved_language();
                let drop_part = match r.item_id {
                    Some(item_id) if r.item_count > 0 => {
                        let short_name = crate::i18n::item_short_name(cat, item_id, cur_lang);
                        format!(" · +{} {short_name}", r.item_count)
                    }
                    _ => String::new(),
                };
                let sticker_part = match dropped_sticker {
                    Some(ref st) => {
                        let st_name = crate::i18n::sticker_name(cat, st.id, cur_lang);
                        match cur_lang {
                            crate::types::AppLanguage::Ru => format!(" · Стикер «{st_name}»"),
                            crate::types::AppLanguage::En => format!(" · Sticker \"{st_name}\""),
                        }
                    }
                    None => String::new(),
                };
                reward_summary = match cur_lang {
                    crate::types::AppLanguage::Ru => format!(
                        "+{} мёда · +{} угощ. · +{} билетов{drop_part}{sticker_part}",
                        r.honey, r.treats, r.tickets
                    ),
                    crate::types::AppLanguage::En => format!(
                        "+{} honey · +{} treats · +{} tickets{drop_part}{sticker_part}",
                        r.honey, r.treats, r.tickets
                    ),
                };
                let next_state = match dropped_sticker_id {
                    Some(sid) => add_sticker(cat, &res.state, sid, 1),
                    None => res.state,
                };
                amulet_offer = roll_boss_amulet_drop(
                    cat,
                    &next_state,
                    &def,
                    blevel,
                    Some(r_am_col),
                    Some(r_am_perk),
                    Some(r_am_drop),
                    &mut dummy_rng,
                );
                next_state
            });

            if let Some(ref st) = dropped_sticker {
                let st_name = crate::i18n::sticker_name(ctx.catalog(), st.id, lang);
                let crit_st = match lang {
                    crate::types::AppLanguage::Ru => format!("Стикер: {st_name}!"),
                    crate::types::AppLanguage::En => format!("Sticker: {st_name}!"),
                };
                ctx.spawn_crit_text(bx, by - 54.0, &crit_st, &st.color);
            }
            if let Some(offer) = amulet_offer {
                ctx.on_boss_amulet_drop(offer);
            }
            ctx.play_sound(SimSound::QuestComplete);
            let loc_boss_name = crate::i18n::boss_name(ctx.catalog(), boss_kind, lang);
            let win_title = match lang {
                crate::types::AppLanguage::Ru => format!("{loc_boss_name} (Ур. {blevel}) побеждён!"),
                crate::types::AppLanguage::En => format!("{loc_boss_name} (Lv. {blevel}) defeated!"),
            };
            ctx.show_banner(
                &win_title,
                Some(&reward_summary),
                &def.accent_color,
                Some(3.2),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::RngExt;

    use crate::catalog::global_catalog;
    use crate::engine::ctx::{SimEvent, WorldCombatTarget, WorldCombatTargetKind};
    use crate::engine::entities::{
        AbilityTokenEntity, BeeActor, FlowerEntity, RoboMobEntity,
    };
    use crate::logic::{create_initial_active_buffs, create_initial_save_state, get_item_count};
    use crate::types::{
        ActiveBuffs, BuffId, FieldDef, FieldId, OwnedBee, PollenByColor, WorldPoint,
    };

    struct TestMobCtx {
        cat: &'static GameCatalog,
        save: GameSaveState,
        buffs: ActiveBuffs,
        player_pos: WorldPoint,
        elapsed_sec: f64,
        phase: GamePhase,
        rng: ChaCha8Rng,
        events: Vec<SimEvent>,
        defeated_count: u32,
        amulet_offers: Vec<BossAmuletDropOffer>,
        next_uid: u64,
    }

    impl TestMobCtx {
        fn new(seed: u64) -> Self {
            let cat = global_catalog().expect("catalog");
            let save = create_initial_save_state(cat, 1_000_000);
            let buffs = create_initial_active_buffs(cat);
            Self {
                cat,
                save,
                buffs,
                player_pos: WorldPoint { x: 0.0, y: 0.0 },
                elapsed_sec: 10.0,
                phase: GamePhase::Playing,
                rng: ChaCha8Rng::seed_from_u64(seed),
                events: Vec::new(),
                defeated_count: 0,
                amulet_offers: Vec::new(),
                next_uid: 1,
            }
        }
    }

    impl EngineRuntimeContext for TestMobCtx {
        fn catalog(&self) -> &GameCatalog {
            self.cat
        }
        fn random_f64(&mut self) -> f64 {
            self.rng.random()
        }
        fn now_ms(&self) -> u64 {
            1_700_000_000_000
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
            self.save = updater(self.cat, &self.buffs, self.elapsed_sec, &self.save);
        }
        fn get_buffs(&self) -> &ActiveBuffs {
            &self.buffs
        }
        fn apply_buff(&mut self, _id: BuffId) {}
        fn get_max_player_hp(&self, save: &GameSaveState) -> f64 {
            100.0 + get_total_defense_and_hp_bonuses(self.cat, Some(save)).max_hp_bonus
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
            let id = self.next_uid;
            self.next_uid += 1;
            id
        }
        fn on_player_defeated(&mut self) {
            self.defeated_count += 1;
            self.events.push(SimEvent::PlayerDefeated);
        }
        fn handle_player_defeated_in_challenge(&mut self) -> bool {
            false
        }
        fn on_boss_amulet_drop(&mut self, offer: BossAmuletDropOffer) {
            self.amulet_offers.push(offer);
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
        fn damage_player(&mut self, _dmg: f64, _attacker_name: &str) {}
        fn spawn_ability_token_near_player(&mut self, _bee: &BeeActor) {}
        fn get_tokens(&self) -> &[AbilityTokenEntity] {
            &[]
        }
        fn activate_token_by_id(&mut self, _token_id: u64) {}
        fn get_active_field(&self, save: &GameSaveState) -> crate::error::CoreResult<FieldDef> {
            Ok(self.cat.field_by_id[&save.field_id].clone())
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

    #[test]
    fn mobs_init_spawns_mobs_and_bosses() {
        let mut ctx = TestMobCtx::new(42);
        let save = ctx.save.clone();
        let mut ctrl = MobBossController::new();
        ctrl.init(&save, &mut ctx);

        assert_eq!(ctrl.mobs.len(), ctx.cat.entities.field_mob_spawns.len());
        assert_eq!(ctrl.bosses.len(), ctx.cat.entities.bosses.len());
        assert_eq!(ctrl.telegraphs.len(), TELEGRAPH_POOL_SIZE);
        assert!(ctrl.bosses.iter().all(|b| b.active && b.hp > 0.0));
    }

    #[test]
    fn mobs_telegraph_strike_damages_knocks_back_and_triggers_defeat() {
        let mut ctx = TestMobCtx::new(7);
        let save = ctx.save.clone();
        let mut ctrl = MobBossController::new();
        ctrl.init(&save, &mut ctx);
        ctrl.reset_player_hp(25.0);
        ctx.player_pos = WorldPoint { x: 100.0, y: 0.0 };

        ctrl.telegraphs[0].active = true;
        ctrl.telegraphs[0].x = 90.0;
        ctrl.telegraphs[0].y = 0.0;
        ctrl.telegraphs[0].radius = 60.0;
        ctrl.telegraphs[0].progress = 0.0;
        ctrl.telegraphs[0].duration = 0.5;
        ctrl.telegraphs[0].damage = 10.0;
        ctrl.telegraphs[0].knockback = 40.0;
        ctrl.telegraphs[0].source_name = "Тест Босс".to_string();
        ctrl.telegraphs[0].shape = Some(TelegraphShape::Circle);

        ctrl.update(0.6, &save, &mut ctx);
        assert!(!ctrl.telegraphs[0].active);
        assert!(ctrl.player_hp < 25.0);
        assert!(ctx.player_pos.x > 100.0);

        ctrl.player_invuln = 0.0;
        ctrl.damage_player(50.0, "Жук", &mut ctx);
        assert_eq!(ctx.defeated_count, 1);
        assert_eq!(ctrl.player_hp, 100.0);
    }

    #[test]
    fn mobs_damage_mob_and_boss_grants_rewards_phase2_and_amulet_offer() {
        let mut ctx = TestMobCtx::new(99);
        // Unlock bees for boss scaling & verify defeat drops
        for i in 1..6 {
            ctx.save.bees.push(OwnedBee {
                uid: format!("b-{i}"),
                species_id: crate::types::BeeSpeciesId::Basic,
                level: 2,
                xp: Some(0.0),
                hive_slot: Some(i),
                gifted: None,
            });
        }
        let save = ctx.save.clone();
        let mut ctrl = MobBossController::new();
        ctrl.init(&save, &mut ctx);

        let first_mob_id = ctrl.mobs[0].id.clone();
        let initial_honey = ctx.save.honey;
        let initial_treats = get_item_count(ctx.cat, &ctx.save, ItemId::Treat);
        ctrl.damage_mob_by_id(&first_mob_id, 999_999.0, &mut ctx);
        assert_eq!(ctrl.mobs[0].hp, 0.0);
        assert!(ctrl.mobs[0].respawn_timer > 0.0);
        assert!(ctx.save.honey > initial_honey);
        assert!(get_item_count(ctx.cat, &ctx.save, ItemId::Treat) > initial_treats);
        assert_eq!(ctx.save.stats.mobs_defeated, Some(1));

        // King Beetle is fixed-spawn and always drops an amulet offer on defeat
        let kb_idx = ctrl
            .bosses
            .iter()
            .position(|b| b.kind == BossKind::KingBeetle)
            .expect("king beetle");
        let half_hp = ctrl.bosses[kb_idx].max_hp * 0.6;
        ctrl.damage_boss_by_kind(BossKind::KingBeetle, half_hp, &mut ctx);
        assert_eq!(ctrl.bosses[kb_idx].phase, 2);

        ctrl.damage_boss_by_kind(BossKind::KingBeetle, 999_999.0, &mut ctx);
        assert!(!ctrl.bosses[kb_idx].active);
        assert_eq!(ctrl.bosses[kb_idx].hp, 0.0);
        assert_eq!(ctx.save.stats.bosses_defeated, Some(1));
        assert_eq!(ctx.amulet_offers.len(), 1);
        assert_eq!(ctx.amulet_offers[0].boss_kind, BossKind::KingBeetle);
    }

    #[test]
    fn large_mobs_use_scaled_hitboxes_and_multi_pattern_telegraphs() {
        assert_eq!(mob_hitbox_scale(MobKind::Ladybug), 1.0);
        assert_eq!(mob_hitbox_scale(MobKind::Spider), 1.5);
        assert_eq!(mob_hitbox_scale(MobKind::Mantis), 1.5);
        assert_eq!(mob_hitbox_scale(MobKind::Scorpion), 1.5);
        assert_eq!(mob_hitbox_scale(MobKind::Werewolf), 1.5);
        assert_eq!(mob_hitbox_scale(MobKind::CaveMonster), 1.5);
        assert_eq!(mob_hitbox_scale(MobKind::MiniCrab), 1.5);

        let mut ctx = TestMobCtx::new(33);
        for i in 0..10 {
            ctx.save.bees.push(OwnedBee {
                uid: format!("bee-{i}"),
                species_id: crate::types::BeeSpeciesId::Basic,
                level: 3,
                xp: Some(0.0),
                hive_slot: Some(i),
                gifted: None,
            });
        }
        ctx.save.hive_slots = 15;
        let save = ctx.save.clone();
        let mut ctrl = MobBossController::new();
        ctrl.init(&save, &mut ctx);

        let spider_idx = ctrl
            .mobs
            .iter()
            .position(|m| m.kind == MobKind::Spider)
            .expect("spider mob");
        ctrl.mobs[spider_idx].pattern_timer = Some(0.0);
        let sx = ctrl.mobs[spider_idx].x;
        let sy = ctrl.mobs[spider_idx].y;
        // 55 единиц укладывается в увеличенный контактный хитбокс 60.0 (40 * 1.5)
        ctx.player_pos = WorldPoint { x: sx + 55.0, y: sy };
        ctrl.reset_player_hp(100.0);
        ctrl.update(0.05, &save, &mut ctx);
        assert!(ctrl.mobs[spider_idx].ai_state == Some(CombatAiState::Telegraph));
        assert!(ctrl.telegraphs.iter().any(|t| t.active && t.radius > 70.0));
    }
}

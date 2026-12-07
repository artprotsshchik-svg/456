//! Контроллер спринклеров симуляции (1:1 порт `src/game/engine/SprinklerController.ts` L1–168).

use crate::catalog::GameCatalog;
use crate::logic::{
    add_colored_pollen_batch, get_color_pollen_buff_multiplier, get_current_sprinkler,
    get_field_at, get_gather_coefficient, is_field_gate_open,
};
use crate::types::{FieldId, GamePhase, GameSaveState, PlacedSprinkler, PollenByColor, PollenColor};

use super::ctx::{EngineRuntimeContext, SimSound};

/// Управляет установленными спринклерами: размещением, бонусом к регенерации цветов и тиком сбора пыльцы.
#[derive(Debug, Clone, Default)]
pub struct SprinklerController {
    pub placed_sprinklers: Vec<PlacedSprinkler>,
    pub anim_phase: f64,
    harvest_accum: f64,
}

impl SprinklerController {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn clear(&mut self) {
        self.placed_sprinklers.clear();
        self.harvest_accum = 0.0;
    }

    pub fn get_regrow_boost_at(
        &self,
        catalog: &GameCatalog,
        field_id: FieldId,
        fx: f64,
        fy: f64,
    ) -> f64 {
        let mut regrow_boost = 1.0_f64;
        for sp in &self.placed_sprinklers {
            if sp.field_id != field_id {
                continue;
            }
            if let Some(s_def) = catalog.sprinkler_by_id.get(&sp.sprinkler_id) {
                if (fx - sp.x).hypot(fy - sp.y) <= s_def.radius {
                    regrow_boost = regrow_boost.max(s_def.regrow_boost);
                }
            }
        }
        regrow_boost
    }

    pub fn get_layer_preserve_chance_at(
        &self,
        catalog: &GameCatalog,
        field_id: FieldId,
        fx: f64,
        fy: f64,
    ) -> f64 {
        let mut preserve = 0.0_f64;
        for sp in &self.placed_sprinklers {
            if sp.field_id != field_id {
                continue;
            }
            if let Some(s_def) = catalog.sprinkler_by_id.get(&sp.sprinkler_id) {
                if (fx - sp.x).hypot(fy - sp.y) <= s_def.radius {
                    preserve = preserve.max(s_def.layer_preserve_chance.unwrap_or(0.0));
                }
            }
        }
        preserve
    }

    pub fn collect_active_zones(&self, catalog: &GameCatalog) -> Vec<(FieldId, f64, f64, f64, f64)> {
        self.placed_sprinklers
            .iter()
            .filter_map(|sp| {
                catalog.sprinkler_by_id.get(&sp.sprinkler_id).map(|def| {
                    (
                        sp.field_id,
                        sp.x,
                        sp.y,
                        def.radius,
                        def.layer_preserve_chance.unwrap_or(0.0),
                    )
                })
            })
            .collect()
    }

    pub fn place_sprinkler(&mut self, ctx: &mut dyn EngineRuntimeContext) {
        if ctx.get_phase() != GamePhase::Playing {
            return;
        }
        let save = ctx.get_save_state().clone();
        let lang = save.resolved_language();
        let Some(def) = get_current_sprinkler(ctx.catalog(), &save).cloned() else {
            ctx.show_banner(
                crate::i18n::pick(lang, "Нет спринклера!", "No Sprinkler!"),
                Some(crate::i18n::pick(
                    lang,
                    "Купите Спринклер в Магазине",
                    "Buy a Sprinkler in the Shop",
                )),
                "#38BDF8",
                Some(2.1),
            );
            return;
        };

        let pos = ctx.get_player_pos();
        let Some(field) = get_field_at(ctx.catalog(), pos.x, pos.y).cloned() else {
            ctx.show_banner(
                crate::i18n::pick(lang, "Встаньте на поле!", "Stand on a field!"),
                Some(crate::i18n::pick(
                    lang,
                    "Спринклер устанавливается только на цветочном поле",
                    "Sprinklers can only be placed on a flower field",
                )),
                "#FBBF24",
                Some(2.0),
            );
            return;
        };
        if !is_field_gate_open(&save, field.required_bees) {
            return;
        }

        if let Some(existing_near_idx) = self
            .placed_sprinklers
            .iter()
            .position(|s| (s.x - pos.x).hypot(s.y - pos.y) <= 44.0)
        {
            self.placed_sprinklers.remove(existing_near_idx);
        } else if (self.placed_sprinklers.len() as u32) >= def.max_placed
            && !self.placed_sprinklers.is_empty()
        {
            self.placed_sprinklers.remove(0);
        }

        let rng_sample = ctx.random_f64();
        let now_ms = ctx.now_ms();
        self.placed_sprinklers.push(PlacedSprinkler {
            id: format!("sp-{now_ms}-{rng_sample}"),
            sprinkler_id: def.id,
            field_id: field.id,
            x: pos.x,
            y: pos.y,
        });
        ctx.spawn_shockwave(pos.x, pos.y, def.radius * 0.65, &def.accent_color);
        ctx.spawn_particles(pos.x, pos.y, &def.accent_color, 8, 120.0);
        ctx.play_sound(SimSound::SprinklerPlace);
        let sp_name = crate::i18n::sprinkler_name(ctx.catalog(), def.id, lang);
        let title = match lang {
            crate::types::AppLanguage::Ru => format!("{sp_name} установлен!"),
            crate::types::AppLanguage::En => format!("{sp_name} placed!"),
        };
        let subtitle = match lang {
            crate::types::AppLanguage::Ru => format!("{}/{} на полях", self.placed_sprinklers.len(), def.max_placed),
            crate::types::AppLanguage::En => format!("{}/{} on fields", self.placed_sprinklers.len(), def.max_placed),
        };
        ctx.show_banner(&title, Some(&subtitle), &def.accent_color, Some(1.8));
        ctx.emit_hud_snapshot();
    }

    pub fn update(
        &mut self,
        dt: f64,
        save: &GameSaveState,
        backpack_full: bool,
        ctx: &mut dyn EngineRuntimeContext,
    ) {
        if self.placed_sprinklers.is_empty() {
            return;
        }
        self.anim_phase += dt * 4.2;
        self.harvest_accum += dt;
        if self.harvest_accum < 0.5 {
            return;
        }
        let step_sec = self.harvest_accum;
        self.harvest_accum = 0.0;

        if backpack_full {
            return;
        }

        let coeff = get_gather_coefficient(ctx.catalog(), save);
        let buffs = ctx.get_buffs().clone();
        let elapsed_sec = ctx.get_elapsed_sec();
        let now_ms = ctx.now_ms();

        for sp in &self.placed_sprinklers {
            let (Some(def), Some(field)) = (
                ctx.catalog().sprinkler_by_id.get(&sp.sprinkler_id).cloned(),
                ctx.catalog().field_by_id.get(&sp.field_id).cloned(),
            ) else {
                continue;
            };

            let mut batch = PollenByColor::default();
            let r = def.radius;
            let r_sq = r * r;
            let mut hits: Vec<(String, PollenColor, FieldId)> = Vec::with_capacity(6);

            {
                let ro_ctx: &dyn EngineRuntimeContext = ctx;
                ro_ctx.for_each_flower_in_box(
                    sp.x - r,
                    sp.x + r,
                    sp.y - r,
                    sp.y + r,
                    &mut |f| {
                        if f.pollen <= 0.5
                            || hits.len() >= 6
                            || !ro_ctx.is_flower_accessible(f, save)
                        {
                            return true;
                        }
                        let dx = f.x - sp.x;
                        let dy = f.y - sp.y;
                        if dx * dx + dy * dy <= r_sq {
                            hits.push((f.key.clone(), f.pollen_color, f.field_id));
                        }
                        true
                    },
                );
            }

            for (flower_key, pollen_color, flower_field_id) in hits {
                let color_buff = get_color_pollen_buff_multiplier(
                    ctx.catalog(),
                    Some(&buffs),
                    pollen_color,
                    elapsed_sec,
                    Some(save),
                    Some(flower_field_id),
                    now_ms,
                );
                let want = def.power_per_sec * step_sec * 0.35 * coeff * color_buff;
                let preserve_chance = def.layer_preserve_chance.unwrap_or(0.0);
                let take = ctx.harvest_flower_by_key_with_preserve(
                    &flower_key,
                    want,
                    1,
                    preserve_chance,
                );
                match pollen_color {
                    PollenColor::White => batch.white += take,
                    PollenColor::Blue => batch.blue += take,
                    PollenColor::Red => batch.red += take,
                }
            }

            let total = batch.white + batch.blue + batch.red;
            if total > 0.0 {
                let mut added_by_color = PollenByColor::default();
                let mut added = 0.0_f64;
                ctx.mutate_save_with_env(&mut |catalog, cur_buffs, cur_elapsed, prev| {
                    let res =
                        add_colored_pollen_batch(catalog, prev, &batch, Some(cur_buffs), cur_elapsed);
                    added = res.added;
                    added_by_color = res.added_by_color;
                    res.state
                });
                if added > 0.0 {
                    ctx.add_backpack_colors(added_by_color);
                    ctx.on_field_pollen_gathered(field.id, added);
                    ctx.spawn_particles(sp.x, sp.y - 6.0, &def.accent_color, 2, 70.0);
                    ctx.emit_colored_pollen_numbers(added_by_color, sp.x, sp.y - 26.0);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use rand::RngExt;
    use rand::SeedableRng;
    use rand_chacha::ChaCha8Rng;

    use super::*;
    use crate::catalog::global_catalog;
    use crate::engine::ctx::{
        harvest_flower_entity, harvest_flower_entity_with_preserve, mark_flower_harvested_entity,
        SimEvent, WorldCombatTarget, WorldCombatTargetKind,
    };
    use crate::engine::entities::{
        AbilityTokenEntity, BeeActor, BossEntity, FlowerEntity, MobEntity, RoboMobEntity,
    };
    use crate::error::CoreResult;
    use crate::logic::{create_initial_active_buffs, create_initial_save_state};
    use crate::types::{
        ActiveBuffs, BossAmuletDropOffer, BossKind, BuffId, FieldDef, FlowerSpecialType,
        FlowerStyle, SprinklerId, WorldPoint,
    };

    struct TestSprinklerCtx<'a> {
        catalog: &'a GameCatalog,
        rng: ChaCha8Rng,
        now_ms: u64,
        phase: GamePhase,
        elapsed_sec: f64,
        player_x: f64,
        player_y: f64,
        save: GameSaveState,
        buffs: ActiveBuffs,
        flowers: Vec<FlowerEntity>,
        cooldowns: BTreeMap<String, f64>,
        backpack_colors: PollenByColor,
        gathered_by_field: Vec<(FieldId, f64)>,
        events: Vec<SimEvent>,
        next_id: u64,
    }

    impl<'a> TestSprinklerCtx<'a> {
        fn new(catalog: &'a GameCatalog) -> Self {
            Self {
                catalog,
                rng: ChaCha8Rng::seed_from_u64(42),
                now_ms: 10_000,
                phase: GamePhase::Playing,
                elapsed_sec: 100.0,
                player_x: 0.0,
                player_y: 0.0,
                save: create_initial_save_state(catalog, 10_000),
                buffs: create_initial_active_buffs(catalog),
                flowers: Vec::new(),
                cooldowns: BTreeMap::new(),
                backpack_colors: PollenByColor::default(),
                gathered_by_field: Vec::new(),
                events: Vec::new(),
                next_id: 1,
            }
        }
    }

    impl EngineRuntimeContext for TestSprinklerCtx<'_> {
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
            self.phase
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
        fn apply_buff(&mut self, _id: BuffId) {}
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
            harvest_flower_entity(f, &mut self.cooldowns, self.elapsed_sec, raw_wanted_pollen, layer_break)
        }
        fn harvest_flower_by_key_with_preserve(
            &mut self,
            key: &str,
            raw_wanted_pollen: f64,
            layer_break: u32,
            preserve_chance: f64,
        ) -> f64 {
            let preserve = preserve_chance > 0.0 && self.rng.random::<f64>() < preserve_chance;
            let Some(f) = self.flowers.iter_mut().find(|f| f.key == key) else {
                return 0.0;
            };
            harvest_flower_entity_with_preserve(
                f,
                &mut self.cooldowns,
                self.elapsed_sec,
                raw_wanted_pollen,
                layer_break,
                preserve,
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
        fn emit_colored_pollen_numbers(&mut self, added_by_color: PollenByColor, x: f64, y: f64) {
            self.events.push(SimEvent::EmitColoredPollenNumbers {
                added_by_color,
                x,
                y,
            });
        }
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
        fn on_field_pollen_gathered(&mut self, field_id: FieldId, amount: f64) {
            self.gathered_by_field.push((field_id, amount));
        }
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
    fn sprinkler_places_replaces_and_harvests_up_to_6_flowers() {
        let cat = global_catalog().expect("catalog");
        let mut ctx = TestSprinklerCtx::new(cat);
        let mut ctrl = SprinklerController::new();

        // Without sprinkler owned -> banner
        ctrl.place_sprinkler(&mut ctx);
        assert!(ctrl.placed_sprinklers.is_empty());
        assert!(matches!(ctx.events.last(), Some(SimEvent::ShowBanner { .. })));

        // Give Silver Sprinkler (max_placed = 2) and move onto Dandelion field
        let dandelion = cat.field_by_id.get(&FieldId::Dandelion).expect("dandelion");
        ctx.save.sprinkler_id = Some(SprinklerId::SilverSprinkler);
        ctx.save.unlocked_sprinklers = vec![SprinklerId::SilverSprinkler];
        ctx.player_x = dandelion.cx;
        ctx.player_y = dandelion.cy;

        ctrl.place_sprinkler(&mut ctx);
        assert_eq!(ctrl.placed_sprinklers.len(), 1);
        assert_eq!(ctrl.placed_sprinklers[0].field_id, FieldId::Dandelion);
        assert!(ctrl.get_regrow_boost_at(cat, FieldId::Dandelion, dandelion.cx, dandelion.cy) > 1.0);

        // Place 8 flowers around sprinkler
        for i in 0..8 {
            ctx.flowers.push(FlowerEntity {
                key: format!("fl-{i}"),
                id: i + 1,
                field_id: FieldId::Dandelion,
                style: FlowerStyle::Dandelion,
                tier: 1,
                pollen_color: PollenColor::White,
                x: dandelion.cx + (i as f64) * 5.0,
                y: dandelion.cy,
                pollen: 20.0,
                max_pollen: 20.0,
                layers: 2,
                max_layers: 2,
                pollen_scale: 1.0,
                special_type: FlowerSpecialType::Normal,
                regrow_timer: 0.0,
                regrow_duration: 5.0,
                bounce: 0.0,
                bloom_pop: 0.0,
            });
        }

        // First dt = 0.2 (< 0.5) should not harvest yet
        let save_snap = ctx.save.clone();
        ctrl.update(0.2, &save_snap, false, &mut ctx);
        assert_eq!(ctx.save.pollen, 0.0);

        // Second dt = 0.35 (>= 0.5 total) harvests at most 6 flowers
        ctrl.update(0.35, &save_snap, false, &mut ctx);
        assert!(ctx.save.pollen > 0.0);
        let touched = ctx
            .flowers
            .iter()
            .filter(|f| f.pollen < 20.0 || f.bounce > 0.0)
            .count();
        assert_eq!(touched, 6);
        assert_eq!(ctx.gathered_by_field.len(), 1);
    }

    #[test]
    fn sprinkler_layer_preserve_chance_keeps_layers_while_farming_pollen() {
        let cat = global_catalog().expect("catalog");
        let mut ctx = TestSprinklerCtx::new(cat);
        let mut ctrl = SprinklerController::new();
        let dandelion = cat.field_by_id.get(&FieldId::Dandelion).expect("dandelion");

        ctx.save.sprinkler_id = Some(SprinklerId::DiamondSprinkler);
        ctx.save.unlocked_sprinklers = vec![SprinklerId::DiamondSprinkler];
        ctx.player_x = dandelion.cx;
        ctx.player_y = dandelion.cy;
        ctrl.place_sprinkler(&mut ctx);

        let inside_chance =
            ctrl.get_layer_preserve_chance_at(cat, FieldId::Dandelion, dandelion.cx, dandelion.cy);
        let outside_chance = ctrl.get_layer_preserve_chance_at(
            cat,
            FieldId::Dandelion,
            dandelion.cx + 500.0,
            dandelion.cy,
        );
        assert!((inside_chance - 0.5).abs() < 1e-6);
        assert_eq!(outside_chance, 0.0);

        ctx.flowers.push(FlowerEntity {
            key: "fl-keep".to_string(),
            id: 1,
            field_id: FieldId::Dandelion,
            style: FlowerStyle::Dandelion,
            tier: 1,
            pollen_color: PollenColor::White,
            x: dandelion.cx + 10.0,
            y: dandelion.cy,
            pollen: 20.0,
            max_pollen: 20.0,
            layers: 1,
            max_layers: 1,
            pollen_scale: 1.0,
            special_type: FlowerSpecialType::Normal,
            regrow_timer: 0.0,
            regrow_duration: 5.0,
            bounce: 0.0,
            bloom_pop: 0.0,
        });

        let taken = ctx.harvest_flower_by_key_with_preserve("fl-keep", 12.0, 1, 1.0);
        assert_eq!(taken, 12.0);
        assert_eq!(ctx.flowers[0].layers, 1);
        assert_eq!(ctx.flowers[0].pollen, 20.0);
        assert!(ctx.cooldowns.is_empty());
    }
}

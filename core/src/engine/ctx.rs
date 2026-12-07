//! Контекст выполнения симуляции и очередь визуальных/аудио-событий без Canvas2D/AudioContext
//! (1:1 порт `src/game/engine/EngineContext.ts` L1–123).

use std::collections::BTreeMap;


use crate::catalog::GameCatalog;
use crate::error::CoreResult;
use crate::math::js_round;
use crate::types::{
    ActiveBuffs, BossAmuletDropOffer, BossKind, BuffId, FieldDef, FieldId, GamePhase,
    GameSaveState, HudSnapshot, PollenByColor, ToolZoneShape, WorldPoint,
};

use super::entities::{
    AbilityTokenEntity, BeeActor, BossEntity, FloatGroupKey, FlowerEntity, MobEntity,
    RoboMobEntity,
};

/// Категория звука способности из `SoundEngine.playAbility`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SimAbilitySound {
    Bomb,
    Bolt,
    Buff,
}

/// Абстрактные звуковые триггеры симуляции для презентационного слоя (`game`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SimSound {
    Gather(f64),
    Swing,
    TokenPickup,
    SellHoney,
    GateOpen,
    Ability(SimAbilitySound),
    ConvertTick,
    Success,
    Hit,
    Hurt,
    SprinklerPlace,
    QuestComplete,
    MeteorImpact,
    AntWave,
}

/// Чистая очередь визуальных, звуковых и UI-событий, порождаемых контроллерами симуляции.
#[derive(Debug, Clone, PartialEq)]
pub enum SimEvent {
    SpawnParticles {
        x: f64,
        y: f64,
        color: String,
        count: u32,
        speed: f64,
    },
    SpawnShockwave {
        x: f64,
        y: f64,
        max_radius: f64,
        color: String,
    },
    SpawnLightning {
        points: Vec<WorldPoint>,
        color: String,
    },
    SpawnSwingArc {
        x: f64,
        y: f64,
        look_angle: f64,
        arc_deg: f64,
        shape: ToolZoneShape,
        radius: f64,
        color: String,
        duration: f64,
    },
    SpawnHoneyOrbToCounter {
        world_x: f64,
        world_y: f64,
    },
    SpawnCritText {
        x: f64,
        y: f64,
        text: String,
        color: String,
    },
    SpawnRoutineGroupedText {
        x: f64,
        y: f64,
        amount: f64,
        group_key: FloatGroupKey,
        color: String,
    },
    EmitColoredPollenNumbers {
        added_by_color: PollenByColor,
        x: f64,
        y: f64,
    },
    ShowBanner {
        text: String,
        subtext: Option<String>,
        color: String,
        duration: Option<f64>,
    },
    AddTrauma {
        amount: f64,
    },
    TriggerElectricFlash {
        alpha: f64,
    },
    PulseBackpack {
        amount: f64,
    },
    NotifyBackpackFull,
    EmitHudSnapshot,
    HudUpdated(Box<HudSnapshot>),
    OpenBlender,
    OpenRoboTerminal,
    SelectHiveBee {
        bee_uid: String,
    },
    PlayerDefeated,
    BossAmuletDrop(BossAmuletDropOffer),
    BeeConvertedAtHive {
        bee_uid: String,
        pollen_amount: f64,
        cell_pos: WorldPoint,
    },
    Sound(SimSound),
}

/// Идентификатор цели мирового события для безопасной диспетчеризации урона без замыканий.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum WorldCombatTargetKind {
    AntMob(u64),
    StickTotem(u64),
    StickBug,
}

/// Мировая боевая цель контроллеров ивентов (`WorldCombatTarget` из `EngineContext.ts`).
#[derive(Debug, Clone, PartialEq)]
pub struct WorldCombatTarget {
    pub key: String,
    pub kind: WorldCombatTargetKind,
    pub x: f64,
    pub y: f64,
    pub speed: f64,
    pub hit_radius: f64,
    pub is_boss: bool,
}

/// Каноническая 1:1 логика сбора цветка (`harvestFlower` из `src/game/engine.ts` L878–917).
pub fn harvest_flower_entity(
    f: &mut FlowerEntity,
    harvested_cooldowns: &mut BTreeMap<String, f64>,
    elapsed_sec: f64,
    raw_wanted_pollen: f64,
    layer_break: u32,
) -> f64 {
    harvest_flower_entity_with_preserve(
        f,
        harvested_cooldowns,
        elapsed_sec,
        raw_wanted_pollen,
        layer_break,
        false,
    )
}

/// Вариант сбора цветка с флагом сохранения слоя (от спринклеров): пыльца добывается, но слой и запас не тратятся.
pub fn harvest_flower_entity_with_preserve(
    f: &mut FlowerEntity,
    harvested_cooldowns: &mut BTreeMap<String, f64>,
    elapsed_sec: f64,
    raw_wanted_pollen: f64,
    layer_break: u32,
    preserve_layer: bool,
) -> f64 {
    if f.pollen <= 0.5 || f.layers == 0 {
        return 0.0;
    }
    let max_l = f.max_layers.max(1);
    let cur_layers = f.layers.max(1);
    let broken = cur_layers.min(layer_break.max(1));
    let layer_cap = 1.0_f64.max((f.max_pollen / (max_l as f64)) * (broken as f64));
    let mut take = f.pollen.min(raw_wanted_pollen).min(layer_cap);
    if preserve_layer {
        f.layers = cur_layers;
        f.bounce = 1.0;
        return take;
    }
    f.pollen -= take;

    let remaining_layers_by_pollen =
        ((f.pollen / 1.0_f64.max(f.max_pollen)) * (max_l as f64)).ceil() as u32;
    let stepped_down = cur_layers.saturating_sub(broken);
    f.layers = if f.pollen <= 0.5 {
        0
    } else {
        1.max(stepped_down.min(remaining_layers_by_pollen))
    };
    let remainder_threshold = if max_l == 1 {
        layer_cap * 0.15
    } else {
        layer_cap * 0.55
    };
    if stepped_down == 0 && f.pollen > 0.5 && f.pollen <= remainder_threshold {
        take += f.pollen;
        f.pollen = 0.0;
        f.layers = 0;
    }

    f.bounce = 1.0;
    if f.pollen <= 0.5 || f.layers == 0 {
        f.pollen = 0.0;
        f.layers = 0;
        mark_flower_harvested_entity(f, harvested_cooldowns, elapsed_sec, f.regrow_duration);
    }
    take
}

/// Каноническая пометка цветка как полностью собранного (`markFlowerHarvested`).
pub fn mark_flower_harvested_entity(
    f: &mut FlowerEntity,
    harvested_cooldowns: &mut BTreeMap<String, f64>,
    elapsed_sec: f64,
    regrow_dur: f64,
) {
    f.pollen = 0.0;
    f.layers = 0;
    f.regrow_timer = regrow_dur;
    harvested_cooldowns.insert(f.key.clone(), elapsed_sec + regrow_dur);
}

/// Контракт взаимодействия контроллеров симуляции с общим состоянием мира (`EngineRuntimeContext`).
pub trait EngineRuntimeContext {
    fn catalog(&self) -> &GameCatalog;
    fn random_f64(&mut self) -> f64;
    fn now_ms(&self) -> u64;

    fn get_phase(&self) -> GamePhase;
    fn get_elapsed_sec(&self) -> f64;
    fn get_player_pos(&self) -> WorldPoint;
    fn get_player_altitude(&self) -> f64 {
        0.0
    }
    fn set_player_pos(&mut self, x: f64, y: f64);
    fn get_last_move_dir(&self) -> WorldPoint;
    fn is_player_walking(&self) -> bool;

    fn get_save_state(&self) -> &GameSaveState;
    fn set_save_state(&mut self, updater: &mut dyn FnMut(&GameSaveState) -> GameSaveState);
    fn mutate_save_with_env(
        &mut self,
        updater: &mut dyn FnMut(&GameCatalog, &ActiveBuffs, f64, &GameSaveState) -> GameSaveState,
    );
    fn get_buffs(&self) -> &ActiveBuffs;
    fn apply_buff(&mut self, id: BuffId);
    fn apply_buff_with_duration(&mut self, id: BuffId, _duration_sec: Option<f64>) {
        self.apply_buff(id);
    }
    fn get_max_player_hp(&self, save: &GameSaveState) -> f64;

    fn for_each_flower_in_box(
        &self,
        min_x: f64,
        max_x: f64,
        min_y: f64,
        max_y: f64,
        cb: &mut dyn FnMut(&FlowerEntity) -> bool,
    );
    fn get_active_flower_by_key(&self, key: &str) -> Option<&FlowerEntity>;
    fn is_flower_accessible(&self, f: &FlowerEntity, save: &GameSaveState) -> bool;
    fn harvest_flower_by_key(
        &mut self,
        key: &str,
        raw_wanted_pollen: f64,
        layer_break: u32,
    ) -> f64;
    fn harvest_flower_by_key_with_preserve(
        &mut self,
        key: &str,
        raw_wanted_pollen: f64,
        layer_break: u32,
        _preserve_chance: f64,
    ) -> f64 {
        self.harvest_flower_by_key(key, raw_wanted_pollen, layer_break)
    }
    fn mark_flower_harvested_by_key(&mut self, key: &str, regrow_dur: f64);

    fn add_backpack_colors(&mut self, added_by_color: PollenByColor);
    fn pulse_backpack(&mut self, amount: f64);
    fn notify_backpack_full(&mut self);
    fn emit_colored_pollen_numbers(&mut self, added_by_color: PollenByColor, x: f64, y: f64);

    fn push_event(&mut self, event: SimEvent);
    fn next_id(&mut self) -> u64;
    fn on_player_defeated(&mut self);
    fn handle_player_defeated_in_challenge(&mut self) -> bool;
    fn on_boss_amulet_drop(&mut self, offer: BossAmuletDropOffer);

    // Cross-subsystem queries/actions
    fn get_mobs(&self) -> &[MobEntity];
    fn get_bosses(&self) -> &[BossEntity];
    fn get_robo_mobs(&self) -> &[RoboMobEntity];
    fn damage_mob_by_id(&mut self, mob_id: &str, dmg: f64);
    fn damage_boss_by_kind(&mut self, boss_kind: BossKind, dmg: f64);
    fn damage_robo_mob_by_id(&mut self, mob_id: u64, dmg: f64);
    fn damage_player(&mut self, dmg: f64, attacker_name: &str);
    fn spawn_ability_token_near_player(&mut self, bee: &BeeActor);
    fn get_tokens(&self) -> &[AbilityTokenEntity];
    fn activate_token_by_id(&mut self, token_id: u64);
    fn get_active_field(&self, save: &GameSaveState) -> CoreResult<FieldDef>;
    fn is_player_on_field(&self) -> bool;
    fn is_converting(&self) -> bool;
    fn on_bee_converted_at_hive(
        &mut self,
        bee: &BeeActor,
        pollen_amount: f64,
        cell_pos: WorldPoint,
    );
    fn on_field_pollen_gathered(&mut self, field_id: FieldId, amount: f64);
    fn get_world_combat_targets(&self) -> Vec<WorldCombatTarget>;
    fn apply_world_combat_target_damage(&mut self, kind: WorldCombatTargetKind, dmg: f64);
    fn try_attack_world_event_target(
        &mut self,
        player_x: f64,
        player_y: f64,
        bee_x: f64,
        bee_y: f64,
        dmg: f64,
    ) -> bool;

    // Удобные дефолтные методы для эмиттера событий (1:1 `EngineRuntimeContext`)
    fn spawn_particles(&mut self, x: f64, y: f64, color: &str, count: u32, speed: f64) {
        self.push_event(SimEvent::SpawnParticles {
            x,
            y,
            color: color.to_string(),
            count,
            speed,
        });
    }

    fn spawn_shockwave(&mut self, x: f64, y: f64, max_radius: f64, color: &str) {
        self.push_event(SimEvent::SpawnShockwave {
            x,
            y,
            max_radius,
            color: color.to_string(),
        });
    }

    fn spawn_lightning(&mut self, points: Vec<WorldPoint>, color: &str) {
        self.push_event(SimEvent::SpawnLightning {
            points,
            color: color.to_string(),
        });
    }

    fn spawn_honey_orb_to_counter(&mut self, world_x: f64, world_y: f64) {
        self.push_event(SimEvent::SpawnHoneyOrbToCounter { world_x, world_y });
    }

    fn spawn_crit_text(&mut self, x: f64, y: f64, text: &str, color: &str) {
        self.push_event(SimEvent::SpawnCritText {
            x,
            y,
            text: text.to_string(),
            color: color.to_string(),
        });
    }

    fn spawn_routine_grouped_text(
        &mut self,
        x: f64,
        y: f64,
        amount: f64,
        group_key: FloatGroupKey,
        color: &str,
    ) {
        self.push_event(SimEvent::SpawnRoutineGroupedText {
            x,
            y,
            amount,
            group_key,
            color: color.to_string(),
        });
    }

    fn show_banner(
        &mut self,
        text: &str,
        subtext: Option<&str>,
        color: &str,
        duration: Option<f64>,
    ) {
        self.push_event(SimEvent::ShowBanner {
            text: text.to_string(),
            subtext: subtext.map(str::to_string),
            color: color.to_string(),
            duration,
        });
    }

    fn add_trauma(&mut self, amount: f64) {
        self.push_event(SimEvent::AddTrauma { amount });
    }

    fn trigger_electric_flash(&mut self, alpha: f64) {
        self.push_event(SimEvent::TriggerElectricFlash { alpha });
    }

    fn emit_hud_snapshot(&mut self) {
        self.push_event(SimEvent::EmitHudSnapshot);
    }

    fn play_sound(&mut self, sound: SimSound) {
        self.push_event(SimEvent::Sound(sound));
    }
}

/// Утилита округления `layer_break` при передаче из опционального `f64` поля `ToolDef`.
pub fn resolve_layer_break(layer_break: Option<u32>) -> u32 {
    js_round(layer_break.unwrap_or(1) as f64).max(1.0) as u32
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{FlowerSpecialType, FlowerStyle, PollenColor};

    fn make_flower(key: &str, pollen: f64, max_pollen: f64, layers: u32, max_layers: u32) -> FlowerEntity {
        FlowerEntity {
            key: key.to_string(),
            id: 1,
            field_id: FieldId::Dandelion,
            style: FlowerStyle::Dandelion,
            tier: 1,
            pollen_color: PollenColor::White,
            x: 100.0,
            y: 100.0,
            pollen,
            max_pollen,
            layers,
            max_layers,
            pollen_scale: 1.0,
            special_type: FlowerSpecialType::Normal,
            regrow_timer: 0.0,
            regrow_duration: 6.0,
            bounce: 0.0,
            bloom_pop: 0.0,
        }
    }

    #[test]
    fn harvest_flower_entity_steps_layers_and_marks_cooldown_when_depleted() {
        let mut f = make_flower("0,0:1", 20.0, 20.0, 2, 2);
        let mut cooldowns = BTreeMap::new();

        let take1 = harvest_flower_entity(&mut f, &mut cooldowns, 10.0, 12.0, 1);
        assert_eq!(take1, 10.0);
        assert_eq!(f.pollen, 10.0);
        assert_eq!(f.layers, 1);
        assert_eq!(f.bounce, 1.0);
        assert!(cooldowns.is_empty());

        let take2 = harvest_flower_entity(&mut f, &mut cooldowns, 11.0, 20.0, 1);
        assert_eq!(take2, 10.0);
        assert_eq!(f.pollen, 0.0);
        assert_eq!(f.layers, 0);
        assert_eq!(f.regrow_timer, 6.0);
        assert_eq!(cooldowns.get("0,0:1"), Some(&17.0));
    }

    #[test]
    fn harvest_flower_entity_clears_tiny_remainder_on_final_layer() {
        let mut f = make_flower("0,0:2", 14.0, 20.0, 1, 2);
        let mut cooldowns = BTreeMap::new();
        // layerCap = 10; take = 10 -> remaining 4 <= layerCap * 0.6 (6.0), steppedDown = 0 => consumes tail 4 too.
        let take = harvest_flower_entity(&mut f, &mut cooldowns, 5.0, 25.0, 1);
        assert_eq!(take, 14.0);
        assert_eq!(f.pollen, 0.0);
        assert_eq!(f.layers, 0);
        assert_eq!(cooldowns.get("0,0:2"), Some(&11.0));
    }

    #[test]
    fn harvest_flower_entity_with_preserve_yields_pollen_without_reducing_layers() {
        let mut f = make_flower("0,0:3", 20.0, 20.0, 1, 1);
        let mut cooldowns = BTreeMap::new();
        let take = harvest_flower_entity_with_preserve(&mut f, &mut cooldowns, 8.0, 15.0, 1, true);
        assert_eq!(take, 15.0);
        assert_eq!(f.layers, 1);
        assert_eq!(f.pollen, 20.0);
        assert_eq!(f.bounce, 1.0);
        assert!(cooldowns.is_empty());
    }
}

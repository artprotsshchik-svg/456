//! Чистые структуры сущностей симуляции, портируемые из `src/game/render/types.ts`
//! (без Canvas2D / DOM-полей).

use serde::{Deserialize, Serialize};

use crate::types::{
    AbilityKind, AntMobVariantKind, BeeSpeciesId, BossKind, FieldId,
    FlowerSpecialType, FlowerStyle, MobKind, PollenColor, RoboMobKind, SproutTierId,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FloatGroupKey {
    None,
    PollenWhite,
    PollenBlue,
    PollenRed,
    Honey,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FlowerEntity {
    pub key: String,
    pub id: u64,
    pub field_id: FieldId,
    pub style: FlowerStyle,
    pub tier: u8,
    pub pollen_color: PollenColor,
    pub x: f64,
    pub y: f64,
    pub pollen: f64,
    pub max_pollen: f64,
    pub layers: u32,
    pub max_layers: u32,
    pub pollen_scale: f64,
    pub special_type: FlowerSpecialType,
    pub regrow_timer: f64,
    pub regrow_duration: f64,
    pub bounce: f64,
    pub bloom_pop: f64,
}

fn default_token_bee_level() -> u32 {
    1
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AbilityTokenEntity {
    pub id: u64,
    pub kind: AbilityKind,
    pub species_id: BeeSpeciesId,
    #[serde(default = "default_token_bee_level")]
    pub bee_level: u32,
    pub x: f64,
    pub y: f64,
    pub label: String,
    pub color: String,
    pub life: f64,
    pub pulse: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BeeState {
    Patrol,
    Seeking,
    Dive,
    Harvesting,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BeeConvertPhase {
    ToPlayer,
    ToHive,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BeeActor {
    pub uid: String,
    pub species_id: BeeSpeciesId,
    pub level: u32,
    pub gifted: bool,
    pub x: f64,
    pub y: f64,
    pub vx: f64,
    pub vy: f64,
    pub altitude: f64,
    pub state: BeeState,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_flower_key: Option<String>,
    pub harvest_timer: f64,
    pub ability_timer: f64,
    pub wing_phase: f64,
    pub orbit_angle: f64,
    pub zig_phase: f64,
    pub dash_cooldown: f64,
    pub chain_remaining: u32,
    pub static_charge: f64,
    pub dive_phase: f64,
    pub attack_timer: f64,
    pub slot_index: usize,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub convert_phase: Option<BeeConvertPhase>,
    pub convert_pollen_carry: f64,
    pub convert_wait_timer: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub combat_target_key: Option<String>,
    pub combat_overshoot_x: f64,
    pub combat_overshoot_y: f64,
    pub combat_overshoot_timer: f64,
    pub combat_dash_phase: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CombatAiState {
    Patrol,
    Chase,
    Telegraph,
    Dash,
    Recover,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MobPatternKind {
    Charge,
    Web,
    Venom,
    Slash,
    Lunge,
    Crystal,
    Pinch,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MobEntity {
    pub id: String,
    pub kind: MobKind,
    pub field_id: FieldId,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub level: Option<u32>,
    pub home_x: f64,
    pub home_y: f64,
    pub x: f64,
    pub y: f64,
    pub hp: f64,
    pub max_hp: f64,
    pub attack_timer: f64,
    pub respawn_timer: f64,
    pub hit_flash: f64,
    pub bob_phase: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ai_state: Option<CombatAiState>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pattern_timer: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub windup_timer: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub windup_duration: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recover_timer: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dash_timer: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dash_duration: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dash_dir_x: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dash_dir_y: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dash_speed: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dash_hit_player: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pattern_kind: Option<MobPatternKind>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_x: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_y: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoboMobEntity {
    pub id: u64,
    pub kind: RoboMobKind,
    pub field_id: FieldId,
    pub x: f64,
    pub y: f64,
    pub hp: f64,
    pub max_hp: f64,
    pub attack_timer: f64,
    pub hit_flash: f64,
    pub bob_phase: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BossEntity {
    pub kind: BossKind,
    pub active: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub field_id: Option<FieldId>,
    pub home_x: f64,
    pub home_y: f64,
    pub x: f64,
    pub y: f64,
    pub hp: f64,
    pub max_hp: f64,
    pub level: u32,
    pub phase: u8,
    pub attack_timer: f64,
    pub special_timer: f64,
    pub respawn_timer: f64,
    pub despawn_timer: f64,
    pub hit_flash: f64,
    pub bob_phase: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ai_state: Option<CombatAiState>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub windup_timer: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub windup_duration: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recover_timer: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dash_timer: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dash_dir_x: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dash_dir_y: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dash_speed: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dash_hit_player: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_x: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_y: Option<f64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TelegraphShape {
    Circle,
    Ring,
    Line,
    Cross,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TelegraphStrike {
    pub active: bool,
    pub x: f64,
    pub y: f64,
    pub radius: f64,
    pub progress: f64,
    pub duration: f64,
    pub damage: f64,
    pub color: String,
    pub is_wind: bool,
    pub knockback: f64,
    pub source_name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shape: Option<TelegraphShape>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end_x: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end_y: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub width: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActiveSproutEntity {
    pub id: u64,
    pub tier_id: SproutTierId,
    pub field_id: FieldId,
    pub x: f64,
    pub y: f64,
    pub pollen_remaining: f64,
    pub pollen_max: f64,
    pub remaining_sec: f64,
    pub pulse: f64,
    pub pop_hit: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HoneyDropEntity {
    pub id: u64,
    pub x: f64,
    pub y: f64,
    pub fall_progress: f64,
    pub life: f64,
    pub max_life: f64,
    pub pulse: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StickTotemEntity {
    pub id: u64,
    pub field_id: FieldId,
    pub x: f64,
    pub y: f64,
    pub hp: f64,
    pub max_hp: f64,
    pub hit_flash: f64,
    pub pulse: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StickBugEntity {
    pub active: bool,
    pub field_id: FieldId,
    pub x: f64,
    pub y: f64,
    pub target_x: f64,
    pub target_y: f64,
    pub hp: f64,
    pub max_hp: f64,
    pub total_damage: f64,
    pub remaining_sec: f64,
    pub relocate_timer: f64,
    pub move_timer: f64,
    pub attack_timer: f64,
    pub hit_flash: f64,
    pub wave: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MeteorDropEntity {
    pub id: u64,
    pub x: f64,
    pub y: f64,
    pub fall_progress: f64,
    pub radius: f64,
    pub pulse: f64,
    pub landed: bool,
    pub collect_life: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GumdropDropEntity {
    pub id: u64,
    pub x: f64,
    pub y: f64,
    pub fall_progress: f64,
    pub life: f64,
    pub max_life: f64,
    pub color: String,
    pub pulse: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AntChallengeMobEntity {
    pub id: u64,
    pub kind: AntMobVariantKind,
    pub field_id: FieldId,
    pub x: f64,
    pub y: f64,
    pub hp: f64,
    pub max_hp: f64,
    pub attack_timer: f64,
    pub hit_flash: f64,
    pub bob_phase: f64,
}

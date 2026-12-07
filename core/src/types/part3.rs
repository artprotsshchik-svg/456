//! Типы данных (часть 3/3): порт `src/game/types.ts` (L1126–1696).
//! Амулеты боссов, Robo Challenge, стикеры, Wind Shrine, `GameSaveState`, `HudSnapshot`, мета-прогрессия.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::{
    AmuletKind, AmuletSaveState, AppLanguage, BackpackId, BeeSpecies, BeeSpeciesId, BeltId,
    BlenderJob, BootsId, BossKind, BuffHudEntry, ConsumableItemId, EggId, EquippedAmuletEntry,
    FieldId, GameStats, GuardId, HotbarAssignableId, ItemCountCost, MaskId, MobKind, OwnedBee,
    PartialAmuletBonuses, PlayerStatSummary, PollenByColor, PollenColor, PollenMultiplierBreakdown,
    RarityTier, SprinklerId, ToolId, WorldEventsSaveState,
};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KingBeetleAmuletTierDef {
    pub tier: u8,
    pub name: String,
    pub required_kills: u64,
    pub honey_cost: f64,
    pub color: String,
    pub base_bonuses: PartialAmuletBonuses,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CogAmuletTierDef {
    pub tier: u8,
    pub name: String,
    pub required_best_round: u32,
    pub honey_cost: f64,
    pub cog_cost: u64,
    pub color: String,
    pub base_bonuses: PartialAmuletBonuses,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AntAmuletTierDef {
    pub tier: u8,
    pub name: String,
    pub required_best_score: f64,
    pub honey_cost: f64,
    pub color: String,
    pub base_bonuses: PartialAmuletBonuses,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShellAmuletTierDef {
    pub tier: u8,
    pub name: String,
    pub color: String,
    pub base_bonuses: PartialAmuletBonuses,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BossAmuletDropOffer {
    pub boss_kind: BossKind,
    pub boss_name: String,
    pub boss_level: u32,
    pub kind: AmuletKind,
    pub candidate: EquippedAmuletEntry,
    pub previous: Option<EquippedAmuletEntry>,
    pub salvage_honey: f64,
    pub color: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DriveItemId {
    RedDrive,
    BlueDrive,
    WhiteDrive,
    GlitchedDrive,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RoboUpgradeId {
    RoboWhiteBoost,
    RoboBlueBoost,
    RoboRedBoost,
    RoboAllPollen,
    RoboCapacity,
    RoboConvert,
    RoboAttack,
    RoboSpeed,
    RoboCrit,
    RoboAbilityPower,
    RoboCogBonus,
    RoboTimeExtend,
}

#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoboUpgradeBonuses {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pollen_bonus: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub white_pollen_bonus: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub blue_pollen_bonus: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub red_pollen_bonus: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub capacity_bonus: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub convert_bonus: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attack_bonus: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub speed_bonus: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crit_chance_bonus: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cog_gain_bonus: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub extra_time_sec: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoboUpgradeDef {
    pub id: RoboUpgradeId,
    pub name: String,
    pub description: String,
    pub cog_cost: u64,
    pub max_stacks: u32,
    pub color: String,
    pub bonuses: RoboUpgradeBonuses,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RoboMobKind {
    Mechsquito,
    Cogmower,
    MegaMechsquito,
    GoldenCogmower,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoboMobDef {
    pub kind: RoboMobKind,
    pub name: String,
    pub base_hp: f64,
    pub damage: f64,
    pub speed: f64,
    pub aggro_radius: f64,
    pub attack_cooldown: f64,
    pub min_round: u32,
    pub cog_reward: u64,
    pub sticker_chance: f64,
    pub body_color: String,
    pub accent_color: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RoboRunPhase {
    Round,
    UpgradeChoice,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoboRunState {
    pub active: bool,
    pub phase: RoboRunPhase,
    pub round: u32,
    pub remaining_sec: f64,
    pub max_round_sec: f64,
    pub target_field_id: FieldId,
    pub target_pollen: f64,
    pub pollen_collected: f64,
    pub target_mobs: u32,
    pub mobs_defeated: u32,
    pub cogs_in_run: u64,
    pub selected_upgrades: Vec<RoboUpgradeId>,
    pub offered_upgrades: Vec<RoboUpgradeId>,
    pub rerolls_used: u32,
    pub total_pollen_in_run: f64,
    pub total_mobs_in_run: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DigitalBeeEnhancements {
    pub red_drives: u32,
    pub blue_drives: u32,
    pub white_drives: u32,
    pub glitched_drives: u32,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoboChallengeSaveState {
    pub best_round: u32,
    pub total_cogs_earned: u64,
    pub runs_completed: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_free_pass_at_ms: Option<u64>,
    pub active_run: Option<RoboRunState>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub digital_enhancements: Option<DigitalBeeEnhancements>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StickerId {
    SimpleSun,
    GoldenFlower,
    HoneyDrop,
    BlueHive,
    CrimsonFlame,
    CobaltStar,
    RubberDuck,
    RobotBee,
    CogGear,
    GlitchCube,
    DiamondCrown,
    TrafficLight,
    TinyHouse,
    RainbowCloud,
    MythicEggSticker,
    LadybugSpot,
    RhinoHorn,
    SpiderFang,
    MantisBlade,
    ScorpionTail,
    StumpShroom,
    CrystalShard,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StickerRarity {
    Common,
    Rare,
    Epic,
    Legendary,
}

#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StickerStackBonus {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pollen_bonus: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub white_pollen_bonus: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub blue_pollen_bonus: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub red_pollen_bonus: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub capacity_bonus: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub convert_bonus: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attack_bonus: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub speed_bonus: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crit_chance_bonus: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub instant_convert_ratio: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StickerDef {
    pub id: StickerId,
    pub name: String,
    pub rarity: StickerRarity,
    pub rarity_label: String,
    pub description: String,
    pub source_hint: String,
    pub color: String,
    pub accent_color: String,
    pub stack_reward_honey: f64,
    pub stack_reward_tickets: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ticket_cost: Option<f64>,
    pub stack_bonus_label: String,
    pub stack_bonus: StickerStackBonus,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StickerSaveState {
    pub owned: BTreeMap<StickerId, u64>,
    pub stacked: Vec<StickerId>,
    pub total_discovered: u64,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AchievementSaveState {
    pub unlocked_ids: Vec<String>,
    pub claimed_ids: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GameSaveState {
    pub save_version: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_saved_at_ms: Option<u64>,
    pub honey: f64,
    pub pollen: f64,
    pub tickets: f64,
    pub backpack_id: BackpackId,
    pub unlocked_backpacks: Vec<BackpackId>,
    pub tool_id: ToolId,
    pub unlocked_tools: Vec<ToolId>,
    pub sprinkler_id: Option<SprinklerId>,
    pub unlocked_sprinklers: Vec<SprinklerId>,
    pub mask_id: Option<MaskId>,
    pub unlocked_masks: Vec<MaskId>,
    pub boots_id: Option<BootsId>,
    pub unlocked_boots: Vec<BootsId>,
    pub belt_id: Option<BeltId>,
    pub unlocked_belts: Vec<BeltId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub guard_id: Option<GuardId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub left_guard_id: Option<GuardId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub right_guard_id: Option<GuardId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unlocked_guards: Option<Vec<GuardId>>,
    pub hive_slots: u32,
    pub treats: u64,
    pub star_treats: u64,
    pub egg_inventory: BTreeMap<EggId, u64>,
    pub items: BTreeMap<ConsumableItemId, u64>,
    pub inventory: BTreeMap<String, u64>,
    pub bees: Vec<OwnedBee>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub purchased_event_bees: Option<Vec<BeeSpeciesId>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tabby_love_stacks: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub amulets: Option<AmuletSaveState>,
    pub field_id: FieldId,
    pub discovered_fields: Vec<FieldId>,
    pub seen_fields: Vec<FieldId>,
    pub field_booster_field_id: Option<FieldId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub field_booster_extra_field_id: Option<FieldId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub field_booster_mult: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hotbar_slots: Option<Vec<HotbarAssignableId>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub blender_queue: Option<BlenderJob>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub events: Option<WorldEventsSaveState>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub achievements: Option<AchievementSaveState>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cogs: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub robo_challenge: Option<RoboChallengeSaveState>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stickers: Option<StickerSaveState>,
    pub stats: GameStats,
    pub muted: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub screen_shake: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub click_to_move: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<AppLanguage>,
}

impl GameSaveState {
    #[inline]
    pub fn resolved_language(&self) -> AppLanguage {
        self.language.unwrap_or(AppLanguage::Ru)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TabBadgeCounts {
    pub swarm: u32,
    pub shop: u32,
    pub inventory: u32,
    pub map: u32,
    pub ranks: u32,
    pub new_locations: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BannerMessage {
    pub id: u64,
    pub text: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subtext: Option<String>,
    pub color: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorldPoint {
    pub x: f64,
    pub y: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HudBossBar {
    pub kind: BossKind,
    pub name: String,
    pub hp: f64,
    pub max_hp: f64,
    pub level: u32,
    pub color: String,
    pub phase: u8,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_rogue: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HudActiveSprout {
    pub tier_id: super::SproutTierId,
    pub tier_name: String,
    pub field_id: FieldId,
    pub field_name: String,
    pub pollen_remaining: f64,
    pub pollen_max: f64,
    pub remaining_sec: f64,
    pub color: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HudStickBugChallenge {
    pub active: bool,
    pub field_id: FieldId,
    pub field_name: String,
    pub hp: f64,
    pub max_hp: f64,
    pub total_damage: f64,
    pub remaining_sec: f64,
    pub totems_alive: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HudRoboChallenge {
    pub active: bool,
    pub phase: RoboRunPhase,
    pub round: u32,
    pub remaining_sec: f64,
    pub max_round_sec: f64,
    pub target_field_id: FieldId,
    pub target_field_name: String,
    pub pollen_collected: f64,
    pub target_pollen: f64,
    pub mobs_defeated: u32,
    pub target_mobs: u32,
    pub cogs_in_run: u64,
    #[serde(default)]
    pub offered_upgrades: Vec<RoboUpgradeId>,
    #[serde(default)]
    pub reroll_cost: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HudAntChallenge {
    pub active: bool,
    pub wave: u32,
    pub score: f64,
    pub remaining_sec: f64,
    pub mobs_alive: u32,
    pub field_name: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HudDebugStats {
    pub fps: f64,
    pub frame_ms: f64,
    pub sprite_count: u32,
    pub chunk_count: u32,
    pub bee_count: u32,
    pub mob_count: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HudSnapshot {
    pub honey: f64,
    pub pollen: f64,
    pub tickets: f64,
    pub capacity: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub backpack_id: Option<BackpackId>,
    pub backpack_name: String,
    pub is_backpack_full: bool,
    pub in_hive_zone: bool,
    pub convert_rate: f64,
    pub tool_id: ToolId,
    pub tool_name: String,
    pub guard_id: Option<GuardId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub left_guard_id: Option<GuardId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub right_guard_id: Option<GuardId>,
    pub sprinkler_id: Option<SprinklerId>,
    pub placed_sprinklers_count: u32,
    pub max_sprinklers: u32,
    pub bee_count: u32,
    pub hive_slots: u32,
    pub treats: u64,
    pub player_hp: f64,
    pub player_max_hp: f64,
    pub field_id: Option<FieldId>,
    pub location_name: String,
    pub field_color_label: String,
    pub field_mult_label: String,
    pub world_meters: WorldPoint,
    pub player_world_pos: WorldPoint,
    pub pollen_multiplier: f64,
    pub pollen_by_color: PollenByColor,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub live_stats: Option<PlayerStatSummary>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pollen_breakdowns: Option<BTreeMap<PollenColor, PollenMultiplierBreakdown>>,
    pub buffs: Vec<BuffHudEntry>,
    pub hotbar_slots: Vec<HotbarAssignableId>,
    pub hotbar_counts: BTreeMap<HotbarAssignableId, u64>,
    pub blender_queue: Option<BlenderJob>,
    pub converting: bool,
    pub banner: Option<BannerMessage>,
    pub zoom_scale: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub selected_bee_uid: Option<String>,
    pub boss_bar: Option<HudBossBar>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub active_sprout: Option<HudActiveSprout>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub honeystorm_remaining_sec: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub honeystorm_cooldown_sec: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stick_bug_challenge: Option<HudStickBugChallenge>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stick_bug_cooldown_sec: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub magic_bean_count: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cogs: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub robo_pass_count: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stacked_stickers_count: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub total_owned_stickers_count: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub robo_challenge: Option<HudRoboChallenge>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub near_blender: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub near_robo_station: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub meteor_shower_remaining_sec: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub meteor_shower_cooldown_sec: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gumdrop_rain_remaining_sec: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gumdrop_rain_cooldown_sec: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ant_challenge: Option<HudAntChallenge>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ant_pass_count: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ready_events_count: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub debug_stats: Option<HudDebugStats>,
}

#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MasteryBonuses {
    pub pollen_bonus: f64,
    pub capacity_bonus: f64,
    pub convert_bonus: f64,
    pub attack_bonus: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MasteryRankDef {
    pub rank: u32,
    pub title: String,
    pub required_points: f64,
    pub color: String,
    pub bonuses: MasteryBonuses,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum MetaMilestoneId {
    #[serde(rename = "first_honey")]
    FirstHoney,
    #[serde(rename = "honey_baron")]
    HoneyBaron,
    #[serde(rename = "bee_collector_10")]
    BeeCollector10,
    #[serde(rename = "hive_25")]
    Hive25,
    #[serde(rename = "hive_50")]
    Hive50,
    #[serde(rename = "gifted_swarm_8")]
    GiftedSwarm8,
    #[serde(rename = "field_explorer_10")]
    FieldExplorer10,
    #[serde(rename = "field_master_17")]
    FieldMaster17,
    #[serde(rename = "boss_hunter_5")]
    BossHunter5,
    #[serde(rename = "amulet_forger_4")]
    AmuletForger4,
    #[serde(rename = "badge_master_15")]
    BadgeMaster15,
    #[serde(rename = "sticker_curator_5")]
    StickerCurator5,
    #[serde(rename = "challenger_triad")]
    ChallengerTriad,
    #[serde(rename = "grand_beekeeper")]
    GrandBeekeeper,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MetaMilestoneDef {
    pub id: MetaMilestoneId,
    pub title: String,
    pub description: String,
    pub metric_label: String,
    pub target: f64,
    pub mastery_points: f64,
    pub reward_tickets: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reward_honey: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reward_item: Option<ItemCountCost>,
    pub color: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MetaMilestoneView {
    pub def: MetaMilestoneDef,
    pub value: f64,
    pub reached: bool,
    pub claimed: bool,
    pub ratio: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MasteryRankSummary {
    pub points: f64,
    pub rank: MasteryRankDef,
    pub next_rank: Option<MasteryRankDef>,
    pub progress_ratio: f64,
    pub bonuses: MasteryBonuses,
    pub claimed_milestones: usize,
    pub total_milestones: usize,
    pub claimable_milestones: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CollectionProgressSummary {
    pub unique_bees_owned: usize,
    pub total_bees_species: usize,
    pub unique_gifted_owned: usize,
    pub unlocked_fields_count: usize,
    pub total_fields_count: usize,
    pub unlocked_gear_count: usize,
    pub total_gear_count: usize,
    pub amulets_owned: usize,
    pub total_amulets: usize,
    pub claimed_badge_tiers: usize,
    pub total_badge_tiers: usize,
    pub stacked_stickers: usize,
    pub total_stickers: usize,
    pub overall_percent: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OfflineSummary {
    pub elapsed_sec: f64,
    pub blender_completed: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AutoJellyPreset {
    Gifted,
    EpicPlus,
    LegendaryPlus,
    GiftedLegendaryPlus,
    Mythic,
    GiftedOrMythic,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(untagged)]
pub enum AutoJellyTarget {
    Preset(AutoJellyPreset),
    Species(BeeSpeciesId),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AutoJellyFailReason {
    NoItem,
    NoBee,
    IsEventBee,
    InvalidTarget,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AutoJellyRollEntry {
    pub attempt: u32,
    pub species_id: BeeSpeciesId,
    pub species_name: String,
    pub rarity: RarityTier,
    pub gifted: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AutoJellyResult {
    pub ok: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<AutoJellyFailReason>,
    pub matched: bool,
    pub attempts: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub final_species: Option<BeeSpecies>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub became_gifted: Option<bool>,
    #[serde(default)]
    pub rarity_counts: BTreeMap<RarityTier, u32>,
    #[serde(default)]
    pub gifted_rolls: u32,
    #[serde(default)]
    pub roll_history: Vec<AutoJellyRollEntry>,
    pub state: GameSaveState,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(untagged)]
pub enum EntityInspectKind {
    Mob(MobKind),
    Boss(BossKind),
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EntityInfoInspect {
    pub kind: EntityInspectKind,
    pub is_boss: bool,
    pub level: u32,
    pub screen_x: f64,
    pub screen_y: f64,
}

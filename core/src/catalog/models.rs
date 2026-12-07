//! Типы JSON-каталогов и вспомогательные структуры метаданных (`core/data/catalog/*.json`).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::types::{
    AbilityKind, AmuletKind, AntAmuletTierDef, AntMobVariantDef, BackpackDef, BadgeDef,
    BeeSpecies, BeltDef, BlenderRecipeDef, BootsDef,
    BossDef, BuffId, CogAmuletTierDef, ConsumableItemId, DriveItemId, EggDef, EggRarityTier, EquipmentSetDef, EventBeeOfferDef, FieldDef, FieldId, GuardDef,
    HotbarAssignableId, HotbarItemDef, ItemDef, ItemId, KingBeetleAmuletTierDef, MaskDef,
    MasteryRankDef, MemoryMatchTierDef, MetaMilestoneDef, MobDef, MobKind, MountainZoneTierDef,
    PollenColor, RoboMobDef, RoboMobKind, RoboUpgradeDef, ShellAmuletTierDef,
    SpecialShopItemDef, SprinklerDef, SproutTierDef, StarAmuletTierDef,
    StickBugAmuletTierDef, StickerDef, StickerRarity, ToolDef,
};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TreatPackDef {
    pub id: String,
    pub amount: u64,
    pub cost: f64,
    pub label: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HivePlazaDef {
    pub cx: f64,
    pub cy: f64,
    pub half_w: f64,
    pub half_h: f64,
    pub hive_x: f64,
    pub hive_y: f64,
    pub pad_x: f64,
    pub pad_y: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BlenderStationPosDef {
    pub x: f64,
    pub y: f64,
    pub interact_radius: f64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PollenColorMeta {
    pub label: String,
    pub hex: String,
    pub soft_hex: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BuffMeta {
    pub label: String,
    pub short_desc: String,
    pub color: String,
    pub max_stacks: u32,
    pub duration_sec: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FieldMobSpawnDef {
    pub id: String,
    pub field_id: FieldId,
    pub kind: MobKind,
    pub offset_x: f64,
    pub offset_y: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum JellyKind {
    RoyalJelly,
    StarJelly,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JellyTransformConfig {
    pub id: JellyKind,
    pub name: String,
    pub guaranteed_gifted: bool,
    pub gifted_chance: f64,
    pub rarity_weights: BTreeMap<EggRarityTier, f64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AmuletCatalogMeta {
    pub kind: AmuletKind,
    pub name: String,
    pub short_name: String,
    pub description: String,
    pub color: String,
    pub accent_color: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DigitalBeeUnlockRequirement {
    pub min_best_round: u32,
    pub cog_cost: u64,
    pub glitched_drive_cost: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoboDriveOfferDef {
    pub item_id: DriveItemId,
    pub cog_cost: u64,
    pub min_best_round: u32,
    pub description: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoadSegment {
    pub x1: f64,
    pub y1: f64,
    pub x2: f64,
    pub y2: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub struct ConstantsCatalog {
    pub initial_hive_slots: u32,
    pub max_hive_slots: u32,
    pub max_bee_level: u32,
    pub treat_cost_honey: f64,
    pub treat_xp_value: f64,
    pub star_treat_cost_honey: f64,
    pub star_treat_cost_tickets: f64,
    pub player_base_speed: f64,
    pub player_click_speed_mult: f64,
    pub player_swing_yield_mult: f64,
    pub bee_base_speed: f64,
    pub bee_convert_speed_mult: f64,
    pub bee_base_attack_cooldown: f64,
    pub treat_packs: Vec<TreatPackDef>,
    pub world_half_size: f64,
    pub hive_plaza: HivePlazaDef,
    pub blender_station_pos: BlenderStationPosDef,
    pub robo_station_pos: BlenderStationPosDef,
    pub pollen_color_meta: BTreeMap<PollenColor, PollenColorMeta>,
    pub field_gates: Vec<u32>,
    pub pollen_color_boost_per_stack: f64,
    pub pollen_berry_bonus: f64,
    pub pollen_extract_bonus: f64,
    pub pollen_tropical_white_bonus: f64,
    pub pollen_glue_white_bonus: f64,
    pub pollen_color_drive_bonus: f64,
    pub pollen_mark_per_stack: f64,
    pub pollen_seed_boost_bonus: f64,
    pub inspire_pollen_mult: f64,
    pub inspire_pollen_bonus: f64,
    pub pollen_oil_bonus: f64,
    pub pollen_enzymes_bonus: f64,
    pub pollen_glue_global_bonus: f64,
    pub pollen_cloud_bonus: f64,
    pub pollen_super_smoothie_bonus: f64,
    pub pollen_glitched_drive_bonus: f64,
    pub field_boost_default_mult: f64,
    pub pollen_color_category_cap: f64,
    pub pollen_marks_category_cap: f64,
    pub pollen_field_category_cap: f64,
    pub pollen_buff_soft_cap: f64,
    pub pollen_buff_overall_cap: f64,
    pub haste_player_speed_per_stack: f64,
    pub haste_player_swing_per_stack: f64,
    pub haste_bee_bonus_per_stack: f64,
    pub haste_max_stacks: u32,
    pub haste_duration_sec: f64,
    pub focus_crit_chance_per_stack: f64,
    pub crit_chance_cap: f64,
    pub melody_crit_power_bonus: f64,
    pub honey_mark_convert_speed_per_stack: f64,
    pub honey_mark_honey_bonus_per_stack: f64,
    pub inspire_duration_sec: f64,
    pub inspire_max_stacks: u32,
    pub inspire_max_duration_sec: f64,
    pub base_gather_coeff: f64,
    pub tool_coeff_per_power: f64,
    pub base_convert_rate: f64,
    pub bee_convert_base: f64,
    pub bee_convert_per_level: f64,
    pub bee_convert_swarm_bonus_per_bee: f64,
    pub hive_slot_base_cost: f64,
    pub hive_slot_cost_scale: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub struct BeesCatalog {
    pub token_meta: BTreeMap<AbilityKind, BuffMeta>,
    pub eggs: Vec<EggDef>,
    pub bee_species_list: Vec<BeeSpecies>,
    pub max_tabby_love_stacks: u32,
    pub event_bee_offers: Vec<EventBeeOfferDef>,
    pub buff_meta: BTreeMap<BuffId, BuffMeta>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub struct EquipmentCatalog {
    pub backpacks: Vec<BackpackDef>,
    pub tools: Vec<ToolDef>,
    pub sprinklers: Vec<SprinklerDef>,
    pub hotbar_items: Vec<HotbarItemDef>,
    pub consumable_items: Vec<ConsumableItemId>,
    pub default_hotbar_slots: Vec<HotbarAssignableId>,
    pub hotbar_assignable_items: Vec<HotbarAssignableId>,
    pub unified_item_defs: BTreeMap<ItemId, ItemDef>,
    pub masks: Vec<MaskDef>,
    pub boots: Vec<BootsDef>,
    pub belts: Vec<BeltDef>,
    pub guards: Vec<GuardDef>,
    pub equipment_sets: Vec<EquipmentSetDef>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub struct WorldCatalog {
    pub fields: Vec<FieldDef>,
    pub mountain_zone_tiers: Vec<MountainZoneTierDef>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub struct EntitiesCatalog {
    pub mobs: BTreeMap<MobKind, MobDef>,
    pub field_mob_spawns: Vec<FieldMobSpawnDef>,
    pub bosses: Vec<BossDef>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub struct CraftingCatalog {
    pub blender_recipes: Vec<BlenderRecipeDef>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub struct EventsCatalog {
    pub jelly_transform_config: BTreeMap<JellyKind, JellyTransformConfig>,
    pub special_shop_items: Vec<SpecialShopItemDef>,
    pub sprout_spawn_interval_sec: f64,
    pub sprout_lifetime_sec: f64,
    pub sprout_tiers: Vec<SproutTierDef>,
    pub honeystorm_required_bees: u32,
    pub honeystorm_cooldown_sec: f64,
    pub honeystorm_duration_sec: f64,
    pub honeystorm_drop_interval_sec: f64,
    pub stick_bug_required_bees: u32,
    pub stick_bug_cooldown_sec: f64,
    pub stick_bug_duration_sec: f64,
    pub stick_bug_base_hp: f64,
    pub stick_bug_relocate_interval_sec: f64,
    pub meteor_shower_required_bees: u32,
    pub meteor_shower_cooldown_sec: f64,
    pub meteor_shower_duration_sec: f64,
    pub meteor_drop_interval_sec: f64,
    pub gumdrop_rain_required_bees: u32,
    pub gumdrop_rain_cooldown_sec: f64,
    pub gumdrop_rain_duration_sec: f64,
    pub gumdrop_drop_interval_sec: f64,
    pub mondo_chick_scheduler_sec: f64,
    pub memory_match_tiers: Vec<MemoryMatchTierDef>,
    pub ant_challenge_required_bees: u32,
    pub ant_challenge_duration_sec: f64,
    pub ant_pass_free_cooldown_sec: f64,
    pub ant_pass_ticket_cost: f64,
    pub ant_pass_honey_cost: f64,
    pub ant_mob_variants: Vec<AntMobVariantDef>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub struct BadgesCatalog {
    pub badge_tier_names: [String; 5],
    pub badges: Vec<BadgeDef>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub struct AmuletsCatalog {
    pub amulet_meta: BTreeMap<AmuletKind, AmuletCatalogMeta>,
    pub amulet_kinds: Vec<AmuletKind>,
    pub star_amulet_tiers: Vec<StarAmuletTierDef>,
    pub moon_amulet_charm_cost: u64,
    pub moon_amulet_max_scale_rolls: u32,
    pub king_beetle_amulet_tiers: Vec<KingBeetleAmuletTierDef>,
    pub stick_bug_amulet_tiers: Vec<StickBugAmuletTierDef>,
    pub cog_amulet_tiers: Vec<CogAmuletTierDef>,
    pub ant_amulet_tiers: Vec<AntAmuletTierDef>,
    pub shell_amulet_tiers: Vec<ShellAmuletTierDef>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub struct RoboCatalog {
    pub robo_required_bees: u32,
    pub robo_max_rounds: u32,
    pub robo_pass_cooldown_sec: f64,
    pub robo_pass_ticket_cost: f64,
    pub robo_pass_honey_cost: f64,
    pub robo_reroll_base_cogs: u64,
    pub digital_bee_unlock_requirement: DigitalBeeUnlockRequirement,
    pub digital_bee_max_drives_per_color: u32,
    pub robo_drive_offers: Vec<RoboDriveOfferDef>,
    pub robo_arena_fields: Vec<FieldId>,
    pub robo_mobs: BTreeMap<RoboMobKind, RoboMobDef>,
    pub robo_upgrades: Vec<RoboUpgradeDef>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub struct StickersCatalog {
    pub stickers: Vec<StickerDef>,
    pub sticker_ticket_cost_by_rarity: BTreeMap<StickerRarity, f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub struct RoadSegmentsCatalog {
    pub road_segments: Vec<RoadSegment>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub struct MetaCatalog {
    pub mastery_ranks: Vec<MasteryRankDef>,
    pub meta_milestones: Vec<MetaMilestoneDef>,
}

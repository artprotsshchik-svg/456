//! Типы данных (часть 2/3): порт `src/game/types.ts` (L561–1125).
//! Броня/сеты, `ItemId`, одарённые бонусы, плантаторы, нектары, блендер, события, миниигры, биквипы, значки, амулеты.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::{BeeSpeciesId, ConsumableItemId, DriveItemId, EggId, ItemCountCost};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum GuardSlotSide {
    Left,
    #[default]
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum EquipmentColorBranch {
    #[default]
    Mixed,
    White,
    Blue,
    Red,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MaskId {
    HoneyMask,
    FireMask,
    BubbleMask,
    GummyMask,
    DemonMask,
    DiamondMask,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BootsId {
    BeekeepersBoots,
    HikingBoots,
    FlameTreads,
    BubbleTreads,
    CoconutClogs,
    GummyBoots,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BeltId {
    MondoBelt,
    HoneycombBelt,
    FlameBelt,
    TideBelt,
    PetalBelt,
    CoconutBelt,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GuardId {
    BraveLeftGuard,
    BraveGuard,
    BuckoGuard,
    RubyLeftGuard,
    SilkLeftGuard,
    RileyGuard,
    AquaRightGuard,
    HoneyRightGuard,
    CobaltGuard,
    CrimsonGuard,
    PetalLeftGuard,
    GummyRightGuard,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EquipmentSetId {
    HoneySet,
    FireSet,
    AzureSet,
    GummyWhiteSet,
    TwinGuardSet,
}

#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EquipmentBonuses {
    pub capacity_bonus: f64,
    pub pollen_bonus: f64,
    pub white_pollen_bonus: f64,
    pub blue_pollen_bonus: f64,
    pub red_pollen_bonus: f64,
    pub convert_bonus: f64,
    pub speed_bonus: f64,
    pub attack_bonus: f64,
    pub defense_bonus: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PartialEquipmentBonuses {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub capacity_bonus: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pollen_bonus: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub white_pollen_bonus: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub blue_pollen_bonus: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub red_pollen_bonus: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub convert_bonus: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub speed_bonus: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attack_bonus: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub defense_bonus: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MaskDef {
    pub id: MaskId,
    pub name: String,
    pub description: String,
    pub cost: f64,
    #[serde(default)]
    pub branch: EquipmentColorBranch,
    pub color: String,
    pub accent_color: String,
    #[serde(flatten)]
    pub bonuses: EquipmentBonuses,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BootsDef {
    pub id: BootsId,
    pub name: String,
    pub description: String,
    pub cost: f64,
    #[serde(default)]
    pub branch: EquipmentColorBranch,
    pub color: String,
    pub accent_color: String,
    #[serde(flatten)]
    pub bonuses: EquipmentBonuses,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BeltDef {
    pub id: BeltId,
    pub name: String,
    pub description: String,
    pub cost: f64,
    #[serde(default)]
    pub branch: EquipmentColorBranch,
    pub color: String,
    pub accent_color: String,
    #[serde(flatten)]
    pub bonuses: EquipmentBonuses,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GuardDef {
    pub id: GuardId,
    pub name: String,
    pub description: String,
    pub cost: f64,
    #[serde(default)]
    pub slot: GuardSlotSide,
    #[serde(default)]
    pub branch: EquipmentColorBranch,
    pub color: String,
    pub accent_color: String,
    #[serde(flatten)]
    pub bonuses: EquipmentBonuses,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EquipmentSetDef {
    pub id: EquipmentSetId,
    pub name: String,
    pub description: String,
    pub color: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub required_masks: Option<Vec<MaskId>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub required_boots: Option<Vec<BootsId>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub required_belts: Option<Vec<BeltId>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub required_guards: Option<Vec<GuardId>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub require_both_guards: Option<bool>,
    pub bonuses: PartialEquipmentBonuses,
}

#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerStatSummary {
    pub capacity: f64,
    pub convert_rate_per_sec: f64,
    pub gather_coeff: f64,
    pub white_mult: f64,
    pub blue_mult: f64,
    pub red_mult: f64,
    pub speed_mult: f64,
    pub attack_mult: f64,
    pub defense_ratio: f64,
    pub max_hp: f64,
    pub crit_chance: f64,
    pub crit_multiplier: f64,
    #[serde(default)]
    pub instant_convert_white: f64,
    #[serde(default)]
    pub instant_convert_blue: f64,
    #[serde(default)]
    pub instant_convert_red: f64,
    #[serde(default)]
    pub honey_per_pollen_mult: f64,
    #[serde(default)]
    pub loot_luck_bonus: f64,
    #[serde(default)]
    pub swing_rate_hz: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ItemId {
    Strawberry,
    Blueberry,
    Pineapple,
    SunflowerSeed,
    Stinger,
    Treat,
    StarTreat,
    BasicEgg,
    SilverEgg,
    GoldEgg,
    DiamondEgg,
    MythicEgg,
    RoyalJelly,
    StarJelly,
    MoonCharm,
    Gumdrops,
    MagicBean,
    CloudVial,
    TropicalDrink,
    MicroConverter,
    FieldDice,
    SmoothDice,
    LoadedDice,
    SuperSmoothie,
    Oil,
    Enzymes,
    RedExtract,
    BlueExtract,
    Glue,
    Glitter,
    RoboPass,
    AntPass,
    RedDrive,
    BlueDrive,
    WhiteDrive,
    GlitchedDrive,
}

impl From<ConsumableItemId> for ItemId {
    fn from(value: ConsumableItemId) -> Self {
        match value {
            ConsumableItemId::Strawberry => Self::Strawberry,
            ConsumableItemId::Blueberry => Self::Blueberry,
            ConsumableItemId::Pineapple => Self::Pineapple,
            ConsumableItemId::SunflowerSeed => Self::SunflowerSeed,
            ConsumableItemId::Stinger => Self::Stinger,
        }
    }
}

impl From<EggId> for ItemId {
    fn from(value: EggId) -> Self {
        match value {
            EggId::BasicEgg => Self::BasicEgg,
            EggId::SilverEgg => Self::SilverEgg,
            EggId::GoldEgg => Self::GoldEgg,
            EggId::DiamondEgg => Self::DiamondEgg,
            EggId::MythicEgg => Self::MythicEgg,
        }
    }
}

impl From<DriveItemId> for ItemId {
    fn from(value: DriveItemId) -> Self {
        match value {
            DriveItemId::RedDrive => Self::RedDrive,
            DriveItemId::BlueDrive => Self::BlueDrive,
            DriveItemId::WhiteDrive => Self::WhiteDrive,
            DriveItemId::GlitchedDrive => Self::GlitchedDrive,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ItemCategory {
    Consumable,
    Treat,
    Egg,
    Material,
    Boost,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ItemDef {
    pub id: ItemId,
    pub name: String,
    pub short_name: String,
    pub category: ItemCategory,
    pub color: String,
    pub description: String,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GiftedBonuses {
    pub unique_gifted_species_count: u32,
    pub swarm_unique_gather_bonus: f64,
    pub pollen_bonus: f64,
    pub white_pollen_bonus: f64,
    pub blue_pollen_bonus: f64,
    pub red_pollen_bonus: f64,
    pub capacity_bonus: f64,
    pub blue_capacity_bonus: f64,
    pub convert_rate_bonus: f64,
    pub player_speed_bonus: f64,
    pub swarm_gather_speed_bonus: f64,
    pub bee_attack_bonus: f64,
    pub crit_chance_bonus: f64,
    pub crit_power_bonus: f64,
    pub bomb_pollen_bonus: f64,
    pub red_bomb_pollen_bonus: f64,
    pub blue_ability_pollen_bonus: f64,
    pub mark_power_bonus: f64,
    pub shocked_chain_bonus: f64,
    pub instant_convert_bonus: f64,
    pub white_instant_convert_bonus: f64,
    pub blue_instant_convert_bonus: f64,
    pub red_instant_convert_bonus: f64,
    pub honey_per_pollen_bonus: f64,
    pub mob_respawn_bonus: f64,
    pub loot_luck_bonus: f64,
    pub unlocked_species: Vec<BeeSpeciesId>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BlenderRecipeId {
    CraftOil,
    CraftEnzymes,
    CraftRedExtract,
    CraftBlueExtract,
    CraftGlue,
    CraftGlitter,
    CraftTropicalDrink,
    CraftMicroConverter,
    CraftMoonCharm,
    CraftSmoothDice,
    CraftLoadedDice,
    CraftSuperSmoothie,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BlenderRecipeDef {
    pub id: BlenderRecipeId,
    pub output_item_id: ItemId,
    pub output_count: u32,
    pub honey_cost: f64,
    pub duration_sec: f64,
    pub ingredients: BTreeMap<ItemId, u32>,
    pub description: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BlenderJob {
    pub recipe_id: BlenderRecipeId,
    pub count: u32,
    pub duration_sec: f64,
    pub progress_sec: f64,
    pub started_at_ms: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SproutTierId {
    Normal,
    Rare,
    Epic,
    Legendary,
    Supreme,
    Gummy,
    Moon,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SproutTierDef {
    pub id: SproutTierId,
    pub name: String,
    pub weight: f64,
    pub pollen_mult: f64,
    pub reward_mult: f64,
    pub color: String,
    pub glow_color: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SpecialShopItemDef {
    pub id: ItemId,
    pub name: String,
    pub description: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub honey_cost: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ticket_cost: Option<f64>,
    pub color: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MemoryMatchTierId {
    Normal,
    Night,
    Extreme,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MemoryMatchCurrency {
    Tickets,
    Honey,
    Treats,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(untagged)]
pub enum MemoryMatchRewardItemId {
    Currency(MemoryMatchCurrency),
    Item(ItemId),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MemoryMatchRewardDef {
    pub item_id: MemoryMatchRewardItemId,
    pub amount: f64,
    pub label: String,
    pub weight: f64,
    pub color: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MemoryMatchTierDef {
    pub id: MemoryMatchTierId,
    pub name: String,
    pub subtitle: String,
    pub required_bees: u32,
    pub honey_cost: f64,
    pub cooldown_sec: f64,
    pub pairs_count: usize,
    pub max_tries: usize,
    pub accent_color: String,
    pub rewards: Vec<MemoryMatchRewardDef>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MemoryMatchCard {
    pub index: usize,
    pub pair_id: String,
    pub reward: MemoryMatchRewardDef,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AntMobVariantKind {
    WorkerAnt,
    ArmyAnt,
    FireAnt,
    FlyingAnt,
    GiantAnt,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AntMobVariantDef {
    pub kind: AntMobVariantKind,
    pub name: String,
    pub base_hp: f64,
    pub damage: f64,
    pub speed: f64,
    pub score_value: u32,
    pub min_wave: u32,
    pub body_color: String,
    pub accent_color: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ScheduledWorldEventId {
    Sprout,
    Honeystorm,
    MeteorShower,
    GumdropRain,
    StickBug,
    MondoChick,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScheduledEventStatus {
    pub id: ScheduledWorldEventId,
    pub name: String,
    pub unlocked: bool,
    pub unlock_hint: String,
    pub active: bool,
    pub ready: bool,
    pub remaining_cooldown_sec: f64,
    pub active_remaining_sec: f64,
    pub interval_sec: f64,
    pub color: String,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorldEventsSaveState {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_sprout_at_ms: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_honeystorm_at_ms: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_stick_bug_at_ms: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub best_stick_bug_damage: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_meteor_shower_at_ms: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_gumdrop_rain_at_ms: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_mondo_at_ms: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_ant_challenge_at_ms: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_free_ant_pass_at_ms: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub best_ant_score: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_memory_match_at_ms: Option<BTreeMap<MemoryMatchTierId, u64>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BadgeId {
    Pollen,
    White,
    Blue,
    Red,
    Honey,
    Battle,
    Hive,
}

#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BadgeTierBonus {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pollen_bonus: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub white_pollen_bonus: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub blue_pollen_bonus: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub red_pollen_bonus: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub convert_bonus: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub capacity_bonus: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attack_bonus: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub speed_bonus: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crit_chance_bonus: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BadgeTierDef {
    pub tier: u8,
    pub rank_name: String,
    pub target: f64,
    pub reward_tickets: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reward_item: Option<ItemCountCost>,
    pub bonus_label: String,
    pub bonus: BadgeTierBonus,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BadgeDef {
    pub id: BadgeId,
    pub name: String,
    pub metric_label: String,
    pub description: String,
    pub color: String,
    pub tiers: [BadgeTierDef; 5],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AmuletKind {
    Star,
    Moon,
    KingBeetle,
    StickBug,
    Cog,
    Ant,
    Shell,
}

#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AmuletBonuses {
    pub capacity_bonus: f64,
    pub pollen_bonus: f64,
    pub white_pollen_bonus: f64,
    pub blue_pollen_bonus: f64,
    pub red_pollen_bonus: f64,
    pub convert_bonus: f64,
    pub speed_bonus: f64,
    pub attack_bonus: f64,
    pub defense_bonus: f64,
    pub crit_chance_bonus: f64,
    pub crit_power_bonus: f64,
    pub instant_convert_ratio: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PartialAmuletBonuses {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub capacity_bonus: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pollen_bonus: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub white_pollen_bonus: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub blue_pollen_bonus: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub red_pollen_bonus: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub convert_bonus: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub speed_bonus: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attack_bonus: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub defense_bonus: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crit_chance_bonus: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crit_power_bonus: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub instant_convert_ratio: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EquippedAmuletEntry {
    pub kind: AmuletKind,
    pub tier: u8,
    pub tier_name: String,
    pub rolls: u32,
    pub bonuses: PartialAmuletBonuses,
}

pub type AmuletSaveState = BTreeMap<AmuletKind, EquippedAmuletEntry>;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StarAmuletTierDef {
    pub tier: u8,
    pub name: String,
    pub required_gifted_species: u32,
    pub honey_cost: f64,
    pub color: String,
    pub base_bonuses: PartialAmuletBonuses,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StickBugAmuletTierDef {
    pub tier: u8,
    pub name: String,
    pub required_best_damage: f64,
    pub honey_cost: f64,
    pub color: String,
    pub base_bonuses: PartialAmuletBonuses,
}

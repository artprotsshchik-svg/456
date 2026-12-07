//! Типы данных (часть 1/3): порт `src/game/types.ts` (L1–560).
//! Пчёлы, яйца, экипировка (рюкзаки/инструменты/спринклеры), пыльца, поля, баффы, мобы, боссы, статистика.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::{ItemId, PartialEquipmentBonuses, StickerId};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GamePhase {
    Title,
    Playing,
    Paused,
}

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum AppLanguage {
    #[default]
    Ru,
    En,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BeeSpeciesId {
    Basic,
    Bomber,
    Brave,
    Bumble,
    Cool,
    Hasty,
    Looker,
    Rad,
    Rascal,
    Stubborn,
    Bubble,
    Honey,
    Shocked,
    Music,
    Royal,
    Fuzzy,
    Spicy,
    Tadpole,
    Tabby,
    Photon,
    Gummy,
    Crimson,
    Cobalt,
    Festive,
    Digital,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BeeColor {
    White,
    Blue,
    Red,
    Neutral,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EggRarityTier {
    Common,
    Rare,
    Epic,
    Legendary,
    Mythic,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RarityTier {
    Common,
    Rare,
    Epic,
    Legendary,
    Mythic,
    Event,
}

impl From<EggRarityTier> for RarityTier {
    fn from(value: EggRarityTier) -> Self {
        match value {
            EggRarityTier::Common => Self::Common,
            EggRarityTier::Rare => Self::Rare,
            EggRarityTier::Epic => Self::Epic,
            EggRarityTier::Legendary => Self::Legendary,
            EggRarityTier::Mythic => Self::Mythic,
        }
    }
}

impl TryFrom<RarityTier> for EggRarityTier {
    type Error = ();

    fn try_from(value: RarityTier) -> Result<Self, Self::Error> {
        match value {
            RarityTier::Common => Ok(Self::Common),
            RarityTier::Rare => Ok(Self::Rare),
            RarityTier::Epic => Ok(Self::Epic),
            RarityTier::Legendary => Ok(Self::Legendary),
            RarityTier::Mythic => Ok(Self::Mythic),
            RarityTier::Event => Err(()),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AbilityKind {
    Haste,
    Focus,
    Melody,
    Bomb,
    HoneyMark,
    PollenMark,
    Inspire,
    BlueBoost,
    RedBoost,
    WhiteBoost,
    TabbyLove,
    Beamstorm,
    GumdropBarrage,
    RedPulse,
    BluePulse,
    FestiveGift,
    MindHack,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BeeSpecies {
    pub id: BeeSpeciesId,
    pub rarity: RarityTier,
    pub rarity_label: String,
    pub color: BeeColor,
    pub color_label: String,
    pub name: String,
    pub description: String,
    pub flight_style_label: String,
    pub token_pool: Vec<AbilityKind>,
    pub ability_name: String,
    pub ability_desc: String,
    pub gifted_bonus_desc: String,
    pub gather_amount: f64,
    pub gather_speed: f64,
    pub ability_cooldown: f64,
    pub body_color: String,
    pub stripe_color: String,
    pub wing_tint: String,
    pub accent_color: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OwnedBee {
    pub uid: String,
    pub species_id: BeeSpeciesId,
    pub level: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub xp: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hive_slot: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gifted: Option<bool>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EggId {
    BasicEgg,
    SilverEgg,
    GoldEgg,
    DiamondEgg,
    MythicEgg,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EggDef {
    pub id: EggId,
    pub name: String,
    pub description: String,
    pub base_cost: f64,
    pub cost_scale: f64,
    pub gifted_chance: f64,
    pub rarity_weights: BTreeMap<EggRarityTier, f64>,
    pub shell_color: String,
    pub spot_color: String,
    pub accent_color: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ItemCountCost {
    pub item_id: ItemId,
    pub count: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EventBeeOfferDef {
    pub species_id: BeeSpeciesId,
    pub ticket_cost: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alt_item_cost: Option<ItemCountCost>,
    pub recommended_field_hint: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EggHatchResult {
    pub egg_id: EggId,
    pub bee: OwnedBee,
    pub species: BeeSpecies,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub replaced_uid: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BackpackId {
    Pouch,
    Jar,
    Backpack,
    Canister,
    MegaJug,
    Compressor,
    EliteBarrel,
    #[serde(rename = "port_o_hive")]
    PortOHive,
    #[serde(rename = "porcelain_port_o_hive")]
    PorcelainPortOHive,
    CoconutCanister,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackpackDef {
    pub id: BackpackId,
    pub name: String,
    pub description: String,
    pub capacity: f64,
    pub cost: f64,
    pub color: String,
    pub accent_color: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub passive_desc: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bonuses: Option<PartialEquipmentBonuses>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub instant_convert_bonus: Option<f64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ToolId {
    Scoop,
    Rake,
    Clippers,
    Magnet,
    Vacuum,
    SuperScooper,
    Pulsar,
    ElectroMagnet,
    HoneyDipper,
    BubbleWand,
    Scythe,
    PorcelainDipper,
    PetalWand,
    TidePopper,
    DarkScythe,
    Gummyballer,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ToolZoneShape {
    SmallSector,
    WideSector,
    NarrowFast,
    MagnetCircle,
    LongCone,
    SuperSector,
    PulseRing,
    ScytheArc,
    PetalWave,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolDef {
    pub id: ToolId,
    pub name: String,
    pub description: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub passive_desc: Option<String>,
    pub shape_label: String,
    pub shape: ToolZoneShape,
    pub cost: f64,
    pub power: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub layer_break: Option<u32>,
    pub cooldown: f64,
    pub range: f64,
    pub arc_deg: f64,
    pub color: String,
    pub handle_color: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PollenColor {
    White,
    Blue,
    Red,
}

#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PollenByColor {
    pub white: f64,
    pub blue: f64,
    pub red: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PollenMultiplierCategoryId {
    Color,
    Marks,
    Field,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PollenMultiplierPart {
    pub id: String,
    pub category: PollenMultiplierCategoryId,
    pub label: String,
    pub bonus: f64,
    pub source: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PollenMultiplierCategorySummary {
    pub id: PollenMultiplierCategoryId,
    pub label: String,
    pub raw_mult: f64,
    pub mult: f64,
    pub cap: f64,
    pub capped: bool,
    pub parts: Vec<PollenMultiplierPart>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PollenMultiplierBreakdown {
    pub color: PollenColor,
    pub field_id: Option<FieldId>,
    pub categories: Vec<PollenMultiplierCategorySummary>,
    pub parts: Vec<PollenMultiplierPart>,
    pub raw_total: f64,
    pub total: f64,
    pub soft_cap: f64,
    pub overall_cap: f64,
    pub diminishing_applied: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FieldId {
    Dandelion,
    Sunflower,
    Mushroom,
    BlueFlower,
    Clover,
    Spider,
    Strawberry,
    Bamboo,
    Pineapple,
    Stump,
    Pumpkin,
    PineTree,
    Cactus,
    Rose,
    Coconut,
    MountainTop,
    Pepper,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FlowerStyle {
    Dandelion,
    Sunflower,
    Mushroom,
    BlueFlower,
    Clover,
    Spider,
    Strawberry,
    Bamboo,
    Pineapple,
    Stump,
    Pumpkin,
    PineTree,
    Cactus,
    Rose,
    Coconut,
    MountainTop,
    Pepper,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FlowerSpecialType {
    Normal,
    Rich,
    Golden,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DominantColor {
    White,
    Blue,
    Red,
    Mixed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GateSide {
    North,
    South,
    East,
    West,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FieldLandmark {
    Stump,
    Pine,
    Mountain,
    Webs,
    Cactus,
    Coconut,
    Pepper,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FieldDef {
    pub id: FieldId,
    pub name: String,
    pub short_name: String,
    pub required_bees: u32,
    pub dominant_color: DominantColor,
    pub color_label: String,
    pub color_weights: PollenByColor,
    pub pollen_mult: f64,
    pub honey_mult: f64,
    pub bomber_mult: f64,
    pub golden_chance_mult: f64,
    pub description: String,
    pub cx: f64,
    pub cy: f64,
    pub half_w: f64,
    pub half_h: f64,
    pub gate_side: GateSide,
    pub lawn_color: String,
    pub lawn_patch: String,
    pub bed_color: String,
    pub path_color: String,
    pub accent_color: String,
    pub flower_style: FlowerStyle,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub landmark: Option<FieldLandmark>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BuffId {
    Haste,
    Focus,
    Melody,
    HoneyMark,
    PollenMark,
    Inspire,
    BlueBoost,
    RedBoost,
    WhiteBoost,
    BerryRed,
    BerryBlue,
    BerryWhite,
    SeedBoost,
    StingerAttack,
    FieldBoost,
    OilBoost,
    EnzymesBoost,
    RedExtractBoost,
    BlueExtractBoost,
    GlueBoost,
    TropicalBoost,
    GumdropsBoost,
    CloudBoost,
    FestiveBlessing,
    SuperSmoothieBoost,
    RedDriveBoost,
    BlueDriveBoost,
    WhiteDriveBoost,
    GlitchedDriveBoost,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BuffStackState {
    pub stacks: u32,
    pub max_stacks: u32,
    pub until: f64,
    pub max_duration: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expiries: Option<Vec<f64>>,
}

pub type ActiveBuffs = BTreeMap<BuffId, BuffStackState>;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BuffHudEntry {
    pub id: BuffId,
    pub label: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub short_desc: Option<String>,
    pub stacks: u32,
    pub sec: f64,
    pub max_sec: f64,
    pub color: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MobKind {
    Ladybug,
    RhinoBeetle,
    Spider,
    Scorpion,
    Werewolf,
    Mantis,
    Ant,
    CaveMonster,
    MiniCrab,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BossKind {
    KingBeetle,
    TunnelGolem,
    StumpSnail,
    CoconutCrab,
    MondoChick,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SprinklerId {
    BasicSprinkler,
    SilverSprinkler,
    GoldenSprinkler,
    DiamondSprinkler,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SprinklerDef {
    pub id: SprinklerId,
    pub name: String,
    pub description: String,
    pub cost: f64,
    pub max_placed: u32,
    pub radius: f64,
    pub power_per_sec: f64,
    pub regrow_boost: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub layer_preserve_chance: Option<f64>,
    pub color: String,
    pub accent_color: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlacedSprinkler {
    pub id: String,
    pub sprinkler_id: SprinklerId,
    pub field_id: FieldId,
    pub x: f64,
    pub y: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConsumableItemId {
    Strawberry,
    Blueberry,
    Pineapple,
    SunflowerSeed,
    Stinger,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HotbarItemId {
    Sprinkler,
    Treat,
    Strawberry,
    Blueberry,
    Pineapple,
    SunflowerSeed,
    Stinger,
}

impl From<ConsumableItemId> for HotbarItemId {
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HotbarAssignableId {
    Sprinkler,
    Treat,
    Strawberry,
    Blueberry,
    Pineapple,
    SunflowerSeed,
    Stinger,
    MicroConverter,
    Gumdrops,
    FieldDice,
    SmoothDice,
    LoadedDice,
    MagicBean,
    CloudVial,
    TropicalDrink,
    Oil,
    Enzymes,
    RedExtract,
    BlueExtract,
    Glue,
    Glitter,
    SuperSmoothie,
    RedDrive,
    BlueDrive,
    WhiteDrive,
    GlitchedDrive,
}

impl From<HotbarItemId> for HotbarAssignableId {
    fn from(value: HotbarItemId) -> Self {
        match value {
            HotbarItemId::Sprinkler => Self::Sprinkler,
            HotbarItemId::Treat => Self::Treat,
            HotbarItemId::Strawberry => Self::Strawberry,
            HotbarItemId::Blueberry => Self::Blueberry,
            HotbarItemId::Pineapple => Self::Pineapple,
            HotbarItemId::SunflowerSeed => Self::SunflowerSeed,
            HotbarItemId::Stinger => Self::Stinger,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HotbarItemDef {
    pub id: HotbarItemId,
    pub slot: u32,
    pub name: String,
    pub short_name: String,
    pub description: String,
    pub color: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ticket_cost: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MountainZoneTierDef {
    pub tier_bees: u32,
    pub label: String,
    pub subtitle: String,
    pub elevation_pct: f64,
    pub color: String,
    pub accent_color: String,
    pub field_ids: Vec<FieldId>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MobLootEntry {
    pub item_id: ItemId,
    pub count: u32,
    pub chance: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EntityAttackStyle {
    Lunge,
    Web,
    Venom,
    Slash,
    Charge,
    ShockRing,
    Crystal,
    Pincer,
    MeteorSlam,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MobDef {
    pub kind: MobKind,
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attack_style: Option<EntityAttackStyle>,
    pub max_hp: f64,
    pub damage: f64,
    pub speed: f64,
    pub aggro_radius: f64,
    pub attack_cooldown: f64,
    pub respawn_sec: f64,
    pub body_color: String,
    pub accent_color: String,
    pub reward_honey: f64,
    pub reward_treats: f64,
    pub ticket_chance: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub berry_drop: Option<ConsumableItemId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub loot_table: Option<Vec<MobLootEntry>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sticker_pool: Option<Vec<StickerId>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sticker_chance: Option<f64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BossSpawnMode {
    Fixed,
    Periodic,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BossDef {
    pub kind: BossKind,
    pub name: String,
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attack_style: Option<EntityAttackStyle>,
    pub base_hp: f64,
    pub damage: f64,
    pub speed: f64,
    pub aggro_radius: f64,
    pub attack_cooldown: f64,
    pub respawn_sec: f64,
    pub x: f64,
    pub y: f64,
    pub body_color: String,
    pub accent_color: String,
    pub reward_honey: f64,
    pub reward_treats: f64,
    pub reward_tickets: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub field_id: Option<FieldId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub required_bees: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spawn_mode: Option<BossSpawnMode>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reward_item: Option<ItemId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reward_item_count: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reward_ticket_scale: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub phase2_mult: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GameStats {
    pub total_pollen: f64,
    pub pollen_by_color: PollenByColor,
    pub total_honey: f64,
    pub run_honey: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub converted_honey: Option<f64>,
    pub abilities_triggered: u64,
    pub upgrades_bought: u64,
    pub tool_swings: u64,
    pub distance_walked: f64,
    pub bear_boss_defeats: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mobs_defeated: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bosses_defeated: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mobs_by_kind: Option<BTreeMap<MobKind, u64>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bosses_by_kind: Option<BTreeMap<BossKind, u64>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub eggs_hatched: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub treats_fed: Option<u64>,
}

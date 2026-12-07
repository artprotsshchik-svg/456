//! Словарь локализации каталогов и игровых сущностей (RU / EN) для `roymed_core`.
//! Для `AppLanguage::Ru` возвращает канонические русские строки из `GameCatalog`;
//! для `AppLanguage::En` возвращает полные английские переводы без кириллицы.

use crate::catalog::{GameCatalog, JellyKind};
use crate::types::{
    AbilityKind, AmuletKind, AntMobVariantKind, AppLanguage, BackpackId, BadgeId, BeeColor,
    BeeSpeciesId, BeltId, BlenderRecipeId, BootsId, BossKind, BuffId, EggId, EquipmentSetId,
    FieldId, GuardId, HotbarItemId, ItemId, MaskId, MemoryMatchCurrency, MemoryMatchRewardDef,
    MemoryMatchRewardItemId, MemoryMatchTierId, MetaMilestoneId, MobKind, PollenColor, RarityTier,
    RoboMobKind, RoboUpgradeId, SprinklerId, SproutTierId, StickerId, StickerRarity, ToolId,
};

/// Выбирает русскую или английскую строку в зависимости от активного языка.
#[inline]
pub fn pick<'a>(lang: AppLanguage, ru: &'a str, en: &'a str) -> &'a str {
    match lang {
        AppLanguage::Ru => ru,
        AppLanguage::En => en,
    }
}

/// Локализованное название цвета пыльцы.
pub fn pollen_color_label(catalog: &GameCatalog, color: PollenColor, lang: AppLanguage) -> String {
    if lang == AppLanguage::Ru {
        if let Some(meta) = catalog.constants.pollen_color_meta.get(&color) {
            return meta.label.clone();
        }
    }
    match color {
        PollenColor::White => pick(lang, "Белая", "White"),
        PollenColor::Blue => pick(lang, "Синяя", "Blue"),
        PollenColor::Red => pick(lang, "Красная", "Red"),
    }
    .to_string()
}

/// Локализованный лейбл пакета угощений.
pub fn treat_pack_label(catalog: &GameCatalog, id: &str, amount: u64, lang: AppLanguage) -> String {
    if lang == AppLanguage::Ru {
        if let Some(p) = catalog.constants.treat_packs.iter().find(|p| p.id == id) {
            return p.label.clone();
        }
    }
    format!("{amount} Treats")
}

/// Локализованные названия и описания полей.
pub fn field_name<'a>(catalog: &'a GameCatalog, id: FieldId, lang: AppLanguage) -> &'a str {
    if lang == AppLanguage::Ru {
        if let Some(f) = catalog.field_by_id.get(&id) {
            return &f.name;
        }
    }
    match id {
        FieldId::Dandelion => "Dandelion Field",
        FieldId::Sunflower => "Sunflower Field",
        FieldId::Mushroom => "Mushroom Field",
        FieldId::BlueFlower => "Blue Flower Field",
        FieldId::Clover => "Clover Field",
        FieldId::Spider => "Spider Field",
        FieldId::Strawberry => "Strawberry Field",
        FieldId::Bamboo => "Bamboo Field",
        FieldId::Pineapple => "Pineapple Patch",
        FieldId::Stump => "Stump Field",
        FieldId::Pumpkin => "Pumpkin Patch",
        FieldId::PineTree => "Pine Tree Forest",
        FieldId::Cactus => "Cactus Field",
        FieldId::Rose => "Rose Field",
        FieldId::Coconut => "Coconut Field",
        FieldId::MountainTop => "Mountain Top Field",
        FieldId::Pepper => "Pepper Patch",
    }
}

pub fn field_short_name<'a>(catalog: &'a GameCatalog, id: FieldId, lang: AppLanguage) -> &'a str {
    if lang == AppLanguage::Ru {
        if let Some(f) = catalog.field_by_id.get(&id) {
            return &f.short_name;
        }
    }
    match id {
        FieldId::Dandelion => "Dandelion",
        FieldId::Sunflower => "Sunflower",
        FieldId::Mushroom => "Mushroom",
        FieldId::BlueFlower => "Blue Flower",
        FieldId::Clover => "Clover",
        FieldId::Spider => "Spider",
        FieldId::Strawberry => "Strawberry",
        FieldId::Bamboo => "Bamboo",
        FieldId::Pineapple => "Pineapple",
        FieldId::Stump => "Stump",
        FieldId::Pumpkin => "Pumpkin",
        FieldId::PineTree => "Pine Tree",
        FieldId::Cactus => "Cactus",
        FieldId::Rose => "Rose",
        FieldId::Coconut => "Coconut",
        FieldId::MountainTop => "Mountain Top",
        FieldId::Pepper => "Pepper",
    }
}

pub fn field_color_label<'a>(catalog: &'a GameCatalog, id: FieldId, lang: AppLanguage) -> &'a str {
    if lang == AppLanguage::Ru {
        if let Some(f) = catalog.field_by_id.get(&id) {
            return &f.color_label;
        }
    }
    match id {
        FieldId::Dandelion | FieldId::Sunflower | FieldId::Pineapple | FieldId::Pumpkin | FieldId::Coconut => "White Pollen",
        FieldId::Mushroom | FieldId::Strawberry | FieldId::Rose | FieldId::Pepper => "Red Pollen",
        FieldId::BlueFlower | FieldId::Bamboo | FieldId::Stump | FieldId::PineTree => "Blue Pollen",
        FieldId::Clover => "Mixed (W/B/R)",
        FieldId::Spider => "Pure White",
        FieldId::Cactus | FieldId::MountainTop => "Blue + Red",
    }
}

pub fn field_description<'a>(catalog: &'a GameCatalog, id: FieldId, lang: AppLanguage) -> &'a str {
    if lang == AppLanguage::Ru {
        if let Some(f) = catalog.field_by_id.get(&id) {
            return &f.description;
        }
    }
    match id {
        FieldId::Dandelion => "A soft meadow right below the hive with fluffy white flowers.",
        FieldId::Sunflower => "Sunny sunflowers west of the hive, rich in white pollen.",
        FieldId::Mushroom => "Spotted scarlet blooms and mushroom caps — the first source of red pollen.",
        FieldId::BlueFlower => "A cool meadow with bellflowers — the main start for blue pollen.",
        FieldId::Clover => "Lucky clovers of all three colors with an elevated chance of golden buds.",
        FieldId::Spider => "A shaded white garden beyond the 5-bee gate — grants 100% white pollen.",
        FieldId::Strawberry => "Scarlet berry bushes and juicy red flowers beyond the 5-bee gate.",
        FieldId::Bamboo => "A green bamboo grove to the east packed with dense blue pollen.",
        FieldId::Pineapple => "A sunny southern slope with large pineapple rosettes of white pollen.",
        FieldId::Stump => "A dense blue clearing around an ancient mossy stump in the southeast woods.",
        FieldId::Pumpkin => "A high autumn plateau with pumpkins and large white flowers.",
        FieldId::PineTree => "A northern conifer forest: deep pine shade and a generous flow of blue pollen.",
        FieldId::Cactus => "A prickly sunny plateau beyond the 15-bee gate rich in blue and red pollen.",
        FieldId::Rose => "The royal scarlet rose garden beyond the 25-bee gate — elite for red swarms.",
        FieldId::Coconut => "A tropical shore beyond the 25-bee gate where white flowers are guarded by the Coconut Crab.",
        FieldId::MountainTop => "High alpine peak beyond the 35-bee gate: top pollen yield and frequent golden blooms.",
        FieldId::Pepper => "A scorching high meadow with fiery peppers beyond the 35-bee gate — elite red harvest.",
    }
}

pub fn mountain_zone_label<'a>(catalog: &'a GameCatalog, tier_bees: u32, lang: AppLanguage) -> &'a str {
    if lang == AppLanguage::Ru {
        if let Some(z) = catalog.world.mountain_zone_tiers.iter().find(|z| z.tier_bees == tier_bees) {
            return &z.label;
        }
    }
    match tier_bees {
        0 => "Hive Foothills",
        5 => "Forest Ledge",
        10 => "Berry & Stump Slope",
        15 => "Challenge Plateau",
        25 => "Royal Ridge",
        35 => "BSS Mountain Peak",
        _ => "Mountain Zone",
    }
}

pub fn mountain_zone_subtitle<'a>(catalog: &'a GameCatalog, tier_bees: u32, lang: AppLanguage) -> &'a str {
    if lang == AppLanguage::Ru {
        if let Some(z) = catalog.world.mountain_zone_tiers.iter().find(|z| z.tier_bees == tier_bees) {
            return &z.subtitle;
        }
    }
    match tier_bees {
        0 => "Starter Meadow · 0 Bees",
        5 => "5-Bee Gate",
        10 => "10-Bee Gate",
        15 => "15-Bee Gate",
        25 => "25-Bee Gate",
        35 => "35-Bee Gate",
        _ => "Zone Gate",
    }
}

/// Перевод видов пчёл.
pub fn bee_name<'a>(catalog: &'a GameCatalog, id: BeeSpeciesId, lang: AppLanguage) -> &'a str {
    if lang == AppLanguage::Ru {
        if let Some(sp) = catalog.bee_species.get(&id) {
            return &sp.name;
        }
    }
    match id {
        BeeSpeciesId::Basic => "Basic Bee",
        BeeSpeciesId::Bomber => "Bomber Bee",
        BeeSpeciesId::Brave => "Brave Bee",
        BeeSpeciesId::Bumble => "Bumble Bee",
        BeeSpeciesId::Cool => "Cool Bee",
        BeeSpeciesId::Hasty => "Hasty Bee",
        BeeSpeciesId::Looker => "Looker Bee",
        BeeSpeciesId::Rad => "Rad Bee",
        BeeSpeciesId::Rascal => "Rascal Bee",
        BeeSpeciesId::Stubborn => "Stubborn Bee",
        BeeSpeciesId::Bubble => "Bubble Bee",
        BeeSpeciesId::Honey => "Honey Bee",
        BeeSpeciesId::Shocked => "Shocked Bee",
        BeeSpeciesId::Music => "Music Bee",
        BeeSpeciesId::Royal => "Commander Bee",
        BeeSpeciesId::Fuzzy => "Fuzzy Bee",
        BeeSpeciesId::Spicy => "Spicy Bee",
        BeeSpeciesId::Tadpole => "Tadpole Bee",
        BeeSpeciesId::Tabby => "Tabby Bee",
        BeeSpeciesId::Photon => "Photon Bee",
        BeeSpeciesId::Gummy => "Gummy Bee",
        BeeSpeciesId::Crimson => "Crimson Bee",
        BeeSpeciesId::Cobalt => "Cobalt Bee",
        BeeSpeciesId::Festive => "Festive Bee",
        BeeSpeciesId::Digital => "Digital Bee",
    }
}

pub fn rarity_label(rarity: RarityTier, lang: AppLanguage) -> &'static str {
    match (rarity, lang) {
        (RarityTier::Common, AppLanguage::Ru) => "Обычная",
        (RarityTier::Common, AppLanguage::En) => "Common",
        (RarityTier::Rare, AppLanguage::Ru) => "Редкая",
        (RarityTier::Rare, AppLanguage::En) => "Rare",
        (RarityTier::Epic, AppLanguage::Ru) => "Эпическая",
        (RarityTier::Epic, AppLanguage::En) => "Epic",
        (RarityTier::Legendary, AppLanguage::Ru) => "Легендарная",
        (RarityTier::Legendary, AppLanguage::En) => "Legendary",
        (RarityTier::Mythic, AppLanguage::Ru) => "Мифическая",
        (RarityTier::Mythic, AppLanguage::En) => "Mythic",
        (RarityTier::Event, AppLanguage::Ru) => "Ивентовая",
        (RarityTier::Event, AppLanguage::En) => "Event",
    }
}

pub fn bee_color_label(color: BeeColor, lang: AppLanguage) -> &'static str {
    match (color, lang) {
        (BeeColor::White, AppLanguage::Ru) => "Белая",
        (BeeColor::White, AppLanguage::En) => "White",
        (BeeColor::Blue, AppLanguage::Ru) => "Синяя",
        (BeeColor::Blue, AppLanguage::En) => "Blue",
        (BeeColor::Red, AppLanguage::Ru) => "Красная",
        (BeeColor::Red, AppLanguage::En) => "Red",
        (BeeColor::Neutral, AppLanguage::Ru) => "Нейтральная",
        (BeeColor::Neutral, AppLanguage::En) => "Colorless",
    }
}

pub fn bee_description<'a>(catalog: &'a GameCatalog, id: BeeSpeciesId, lang: AppLanguage) -> &'a str {
    if lang == AppLanguage::Ru {
        if let Some(sp) = catalog.bee_species.get(&id) {
            return &sp.description;
        }
    }
    match id {
        BeeSpeciesId::Basic => "A dependable worker bee: every great swarm begins with her.",
        BeeSpeciesId::Bomber => "Soars high and dives onto dense flower clusters, blasting neighbors.",
        BeeSpeciesId::Brave => "A fearless fighter and worker: strikes bosses hard and boosts pollen marks.",
        BeeSpeciesId::Bumble => "A fluffy blue heavyweight: +50% on blue flowers and drops blue bombs.",
        BeeSpeciesId::Cool => "Stylish blue bee in shades: rapidly stacks Blue Boost and loves blue fields.",
        BeeSpeciesId::Hasty => "Fastest of the rares: accelerates player move speed and tool swing tempo.",
        BeeSpeciesId::Looker => "Keenly spots the richest buds and raises critical gather chance.",
        BeeSpeciesId::Rad => "Fiery red bee: +50% on red flowers with steady Red Boost drops.",
        BeeSpeciesId::Rascal => "Scrappy red bee: sets off pollen blasts on Strawberry and Rose fields.",
        BeeSpeciesId::Stubborn => "Methodically gathers white pollen and maintains Marks and White Boost.",
        BeeSpeciesId::Bubble => "Loves Bamboo and Pine Tree: triggers blue splashes and refreshes flowers.",
        BeeSpeciesId::Honey => "Conversion specialist: extracts golden nectar and speeds up hive processing.",
        BeeSpeciesId::Shocked => "Builds static charge and zaps neighboring flowers every 3 gathers.",
        BeeSpeciesId::Music => "Sets the swarm's rhythm: pairs Melody and Focus for devastating crits.",
        BeeSpeciesId::Royal => "Commands the swarm from above: hastens nearby bees and grants Inspire x2.",
        BeeSpeciesId::Fuzzy => "Legend of white meadows: hauls huge pollen bursts and buffs flowers.",
        BeeSpeciesId::Spicy => "Blazing mythic bee for Rose and Strawberry: scorching bombs and Red Boost.",
        BeeSpeciesId::Tadpole => "Mistress of blue fields: unleashes cascades of Blue Boost and Focus.",
        BeeSpeciesId::Tabby => "Fan favorite: builds permanent Tabby Love stacks (up to x1000) to become the strongest bee.",
        BeeSpeciesId::Photon => "Hyper-fast bee of light: drops Beamstorm and instantly converts part of the haul.",
        BeeSpeciesId::Gummy => "Master of gummy alchemy: coats fields in sweet candy for huge bonus honey.",
        BeeSpeciesId::Crimson => "Guardian of red fields: launches Red Pulse and pairs with Cobalt Bee.",
        BeeSpeciesId::Cobalt => "Warden of blue meadows: launches Blue Pulse and empowers Crimson Bee in duo.",
        BeeSpeciesId::Festive => "Generous holiday bee: showers gifts — honey, treats, tickets, and conversion buff.",
        BeeSpeciesId::Digital => "Elite AI bee from Robo Challenge: hacks flowers and scales with Drives.",
    }
}

pub fn bee_flight_style<'a>(catalog: &'a GameCatalog, id: BeeSpeciesId, lang: AppLanguage) -> &'a str {
    if lang == AppLanguage::Ru {
        if let Some(sp) = catalog.bee_species.get(&id) {
            return &sp.flight_style_label;
        }
    }
    match id {
        BeeSpeciesId::Basic => "Chain Patrol",
        BeeSpeciesId::Bomber => "Dive Bomber",
        BeeSpeciesId::Brave => "Power Strike",
        BeeSpeciesId::Bumble => "Heavy Sweep",
        BeeSpeciesId::Cool => "Glide Stream",
        BeeSpeciesId::Hasty => "Turbo Dash",
        BeeSpeciesId::Looker => "Precision Sweep",
        BeeSpeciesId::Rad => "Hot Pirouette",
        BeeSpeciesId::Rascal => "Daring Lunge",
        BeeSpeciesId::Stubborn => "Steady Watch",
        BeeSpeciesId::Bubble => "Bubble Arc",
        BeeSpeciesId::Honey => "Nectar Alchemist",
        BeeSpeciesId::Shocked => "Charged Surge",
        BeeSpeciesId::Music => "Harmonic Waltz",
        BeeSpeciesId::Royal => "Commander Aura",
        BeeSpeciesId::Fuzzy => "Pollen Vortex",
        BeeSpeciesId::Spicy => "Flame Swoop",
        BeeSpeciesId::Tadpole => "Tidal Wave",
        BeeSpeciesId::Tabby => "Cat Pounce",
        BeeSpeciesId::Photon => "Photon Beam",
        BeeSpeciesId::Gummy => "Gummy Hop",
        BeeSpeciesId::Crimson => "Crimson Banking",
        BeeSpeciesId::Cobalt => "Azure Banking",
        BeeSpeciesId::Festive => "Festive Flight",
        BeeSpeciesId::Digital => "Cyber Warp",
    }
}

pub fn bee_ability_name<'a>(catalog: &'a GameCatalog, id: BeeSpeciesId, lang: AppLanguage) -> &'a str {
    if lang == AppLanguage::Ru {
        if let Some(sp) = catalog.bee_species.get(&id) {
            return &sp.ability_name;
        }
    }
    match id {
        BeeSpeciesId::Basic => "Inspire",
        BeeSpeciesId::Bomber => "Pollen Bomb",
        BeeSpeciesId::Brave => "Pollen Mark",
        BeeSpeciesId::Bumble => "Blue Boost / Bomb",
        BeeSpeciesId::Cool => "Blue Boost",
        BeeSpeciesId::Hasty => "Haste",
        BeeSpeciesId::Looker => "Focus",
        BeeSpeciesId::Rad => "Red Boost",
        BeeSpeciesId::Rascal => "Red Bomb",
        BeeSpeciesId::Stubborn => "White Boost / Mark",
        BeeSpeciesId::Bubble => "Water Bomb",
        BeeSpeciesId::Honey => "Honey Mark",
        BeeSpeciesId::Shocked => "Discharge / White Boost",
        BeeSpeciesId::Music => "Melody & Focus",
        BeeSpeciesId::Royal => "Inspire",
        BeeSpeciesId::Fuzzy => "Pollen Storm",
        BeeSpeciesId::Spicy => "Nectar Flame",
        BeeSpeciesId::Tadpole => "Blue Tide",
        BeeSpeciesId::Tabby => "Tabby Love",
        BeeSpeciesId::Photon => "Beamstorm",
        BeeSpeciesId::Gummy => "Gumdrop Barrage",
        BeeSpeciesId::Crimson => "Red Pulse",
        BeeSpeciesId::Cobalt => "Blue Pulse",
        BeeSpeciesId::Festive => "Festive Gift",
        BeeSpeciesId::Digital => "Mind Hack",
    }
}

pub fn bee_ability_desc<'a>(catalog: &'a GameCatalog, id: BeeSpeciesId, lang: AppLanguage) -> &'a str {
    if lang == AppLanguage::Ru {
        if let Some(sp) = catalog.bee_species.get(&id) {
            return &sp.ability_desc;
        }
    }
    match id {
        BeeSpeciesId::Basic => "Rarely drops an Inspire token (x2 pollen) or a Pollen Mark.",
        BeeSpeciesId::Bomber => "Drops a bomb that instantly gathers pollen from all flowers in range.",
        BeeSpeciesId::Brave => "Drops a Pollen Mark (+30% pollen) and deals double combat damage.",
        BeeSpeciesId::Bumble => "Grants Blue Boost stacks (+25% blue pollen) and a shockwave blast.",
        BeeSpeciesId::Cool => "Regularly spawns a Blue Boost token (+25% blue pollen, up to x10).",
        BeeSpeciesId::Hasty => "Spawns Haste tokens (+10% move speed & swing rate, up to x10).",
        BeeSpeciesId::Looker => "Spawns a Focus token (+5% crit gather chance per stack, up to x10).",
        BeeSpeciesId::Rad => "Spawns Red Boost tokens (+25% red pollen, up to x10).",
        BeeSpeciesId::Rascal => "Drops Bombs and Red Boost right into dense flower patches.",
        BeeSpeciesId::Stubborn => "Drops White Boost (+25% white pollen) and a Pollen Mark.",
        BeeSpeciesId::Bubble => "Abundantly drops Blue Boost and strong water pollen bombs.",
        BeeSpeciesId::Honey => "Spawns a Honey Mark (+35% convert rate and +25% hive honey yield).",
        BeeSpeciesId::Shocked => "Warps to flowers, zaps with lightning, and drops Haste & White Boost.",
        BeeSpeciesId::Music => "Drops rare Melody (+100% crit pollen power) and Focus tokens.",
        BeeSpeciesId::Royal => "Doubles all pollen (Inspire) and empowers white meadows.",
        BeeSpeciesId::Fuzzy => "Drops White Boost, Bombs, and Inspire with massive pollen bursts.",
        BeeSpeciesId::Spicy => "Seeds Red Boost, Haste, and high-yield fiery pollen bombs.",
        BeeSpeciesId::Tadpole => "Provides Blue Boost, Focus, and aqua bombs on Stump and Pine Tree.",
        BeeSpeciesId::Tabby => "Grants +1 permanent stack (+1% Tabby gather & convert, max 1000) and scratches nearby flowers.",
        BeeSpeciesId::Photon => "Fires up to 12 light beams across flowers and converts 15% directly to honey.",
        BeeSpeciesId::Gummy => "Coats up to 10 flowers in gumdrops, granting bonus honey and Sticky Honey buff.",
        BeeSpeciesId::Crimson => "Sweeps a fiery wave across 14 red & mixed flowers + Red Boost.",
        BeeSpeciesId::Cobalt => "Sweeps an azure wave across 14 blue & mixed flowers + Blue Boost.",
        BeeSpeciesId::Festive => "Grants honey, +2 treats, chance for +1 ticket, and Festive buff (x2 convert for 12s).",
        BeeSpeciesId::Digital => "Digitizes up to 14 nearby flowers, duplicates bonus drops, and converts 20% instantly.",
    }
}

pub fn bee_gifted_bonus_desc<'a>(catalog: &'a GameCatalog, id: BeeSpeciesId, lang: AppLanguage) -> &'a str {
    if lang == AppLanguage::Ru {
        if let Some(sp) = catalog.bee_species.get(&id) {
            return &sp.gifted_bonus_desc;
        }
    }
    match id {
        BeeSpeciesId::Basic => "+20% all pollen for the hive",
        BeeSpeciesId::Bomber => "+20% all bomb pollen power",
        BeeSpeciesId::Brave => "+15% swarm attack damage",
        BeeSpeciesId::Bumble => "+15% capacity from blue flowers",
        BeeSpeciesId::Cool => "+15% blue pollen for the hive",
        BeeSpeciesId::Hasty => "+15% player move speed",
        BeeSpeciesId::Looker => "+25% critical pollen power",
        BeeSpeciesId::Rad => "+15% red pollen for the hive",
        BeeSpeciesId::Rascal => "+25% red bomb pollen power",
        BeeSpeciesId::Stubborn => "+15% white pollen for the hive",
        BeeSpeciesId::Bubble => "+30% blue ability pollen",
        BeeSpeciesId::Honey => "+25% hive conversion speed",
        BeeSpeciesId::Shocked => "+15% white pollen and chain lightning",
        BeeSpeciesId::Music => "+25% crit power and mark power",
        BeeSpeciesId::Royal => "+20% overall swarm gather speed",
        BeeSpeciesId::Fuzzy => "+35% white pollen and swarm power",
        BeeSpeciesId::Spicy => "+35% red pollen and blast power",
        BeeSpeciesId::Tadpole => "+35% blue pollen and crit chance",
        BeeSpeciesId::Tabby => "+50% critical pollen power",
        BeeSpeciesId::Photon => "+5% instant pollen conversion",
        BeeSpeciesId::Gummy => "+5% honey per gather and +10% conversion",
        BeeSpeciesId::Crimson => "+15% red pollen and +10% red instant convert",
        BeeSpeciesId::Cobalt => "+15% blue pollen and +10% blue instant convert",
        BeeSpeciesId::Festive => "+15% conversion speed and +10% reward loot",
        BeeSpeciesId::Digital => "+12% all pollen, +5% crit chance, and +4% instant convert",
    }
}

pub fn egg_name<'a>(catalog: &'a GameCatalog, id: EggId, lang: AppLanguage) -> &'a str {
    if lang == AppLanguage::Ru {
        if let Some(e) = catalog.egg_by_id.get(&id) {
            return &e.name;
        }
    }
    match id {
        EggId::BasicEgg => "Basic Egg",
        EggId::SilverEgg => "Silver Egg",
        EggId::GoldEgg => "Gold Egg",
        EggId::DiamondEgg => "Diamond Egg",
        EggId::MythicEgg => "Mythic Egg",
    }
}

pub fn egg_description<'a>(catalog: &'a GameCatalog, id: EggId, lang: AppLanguage) -> &'a str {
    if lang == AppLanguage::Ru {
        if let Some(e) = catalog.egg_by_id.get(&id) {
            return &e.description;
        }
    }
    match id {
        EggId::BasicEgg => "Starter apiary egg: mostly Common bees, with a chance for Rare or higher.",
        EggId::SilverEgg => "Guarantees at least a Rare bee with a solid chance for Epic.",
        EggId::GoldEgg => "High chance of an Epic or Legendary bee to strengthen your swarm.",
        EggId::DiamondEgg => "Precious egg: mostly Legendary bees with a rare chance at Mythic.",
        EggId::MythicEgg => "100% Mythic bee with top-tier field abilities.",
    }
}

pub fn event_bee_offer_hint<'a>(catalog: &'a GameCatalog, species_id: BeeSpeciesId, lang: AppLanguage) -> &'a str {
    if lang == AppLanguage::Ru {
        if let Some(o) = catalog.bees.event_bee_offers.iter().find(|o| o.species_id == species_id) {
            return &o.recommended_field_hint;
        }
    }
    match species_id {
        BeeSpeciesId::Crimson => "Top pick for Strawberry, Rose, and Pepper",
        BeeSpeciesId::Cobalt => "Top pick for Bamboo, Pine Tree, and Stump",
        BeeSpeciesId::Tabby => "Stacks Tabby Love up to +1000% gather & conversion",
        BeeSpeciesId::Photon => "Beamstorm + 5% instant conversion",
        BeeSpeciesId::Festive => "Grants gifts, tickets, and x2 conversion speed",
        BeeSpeciesId::Gummy => "Gumdrop Barrage + bonus honey from flowers",
        _ => "Special Event Bee",
    }
}

pub fn token_label<'a>(catalog: &'a GameCatalog, kind: AbilityKind, lang: AppLanguage) -> &'a str {
    if lang == AppLanguage::Ru {
        if let Some(t) = catalog.bees.token_meta.get(&kind) {
            return &t.label;
        }
    }
    match kind {
        AbilityKind::Haste => "Haste",
        AbilityKind::Focus => "Focus",
        AbilityKind::Melody => "Melody",
        AbilityKind::Bomb => "Bomb",
        AbilityKind::HoneyMark => "Honey Mark",
        AbilityKind::PollenMark => "Pollen Mark",
        AbilityKind::Inspire => "Inspire",
        AbilityKind::BlueBoost => "Blue Boost",
        AbilityKind::RedBoost => "Red Boost",
        AbilityKind::WhiteBoost => "White Boost",
        AbilityKind::TabbyLove => "Tabby Love",
        AbilityKind::Beamstorm => "Beamstorm",
        AbilityKind::GumdropBarrage => "Gumdrop Barrage",
        AbilityKind::RedPulse => "Red Pulse",
        AbilityKind::BluePulse => "Blue Pulse",
        AbilityKind::FestiveGift => "Festive Gift",
        AbilityKind::MindHack => "Mind Hack",
    }
}

pub fn token_short_desc<'a>(catalog: &'a GameCatalog, kind: AbilityKind, lang: AppLanguage) -> &'a str {
    if lang == AppLanguage::Ru {
        if let Some(t) = catalog.bees.token_meta.get(&kind) {
            return &t.short_desc;
        }
    }
    match kind {
        AbilityKind::Haste => "+10% move speed, +8% swings & +15% bee speed per stack",
        AbilityKind::Focus => "+5% crit gather chance per stack",
        AbilityKind::Melody => "+100% crit pollen power",
        AbilityKind::Bomb => "Instantly blasts nearby flowers for pollen",
        AbilityKind::HoneyMark => "+35% speed & +25% honey output at hive",
        AbilityKind::PollenMark => "+30% flower pollen per stack",
        AbilityKind::Inspire => "x2 all pollen (extends up to 30s)",
        AbilityKind::BlueBoost => "+25% blue pollen per stack",
        AbilityKind::RedBoost => "+25% red pollen per stack",
        AbilityKind::WhiteBoost => "+25% white pollen per stack",
        AbilityKind::TabbyLove => "+1% gather & convert for Tabby Bee (max 1000)",
        AbilityKind::Beamstorm => "Light beams gather 12 flowers with instant convert",
        AbilityKind::GumdropBarrage => "Coats flowers in gumdrops for bonus honey",
        AbilityKind::RedPulse => "Wave across red flowers + Red Boost",
        AbilityKind::BluePulse => "Wave across blue flowers + Blue Boost",
        AbilityKind::FestiveGift => "Honey, treats, ticket chance, and conversion boost",
        AbilityKind::MindHack => "Digitizes 14 nearby flowers, converts 20% & boosts crit",
    }
}

pub fn buff_label<'a>(catalog: &'a GameCatalog, id: BuffId, lang: AppLanguage) -> &'a str {
    if lang == AppLanguage::Ru {
        if let Some(b) = catalog.bees.buff_meta.get(&id) {
            return &b.label;
        }
    }
    match id {
        BuffId::Haste => "Haste",
        BuffId::Focus => "Focus",
        BuffId::Melody => "Melody",
        BuffId::HoneyMark => "Honey Mark",
        BuffId::PollenMark => "Pollen Mark",
        BuffId::Inspire => "Inspire",
        BuffId::BlueBoost => "Blue Boost",
        BuffId::RedBoost => "Red Boost",
        BuffId::WhiteBoost => "White Boost",
        BuffId::BerryRed => "Strawberry Juice",
        BuffId::BerryBlue => "Blueberry Juice",
        BuffId::BerryWhite => "Pineapple Juice",
        BuffId::SeedBoost => "Seed Oil",
        BuffId::StingerAttack => "Stinger Fury",
        BuffId::FieldBoost => "Field Booster",
        BuffId::OilBoost => "Oil",
        BuffId::EnzymesBoost => "Enzymes",
        BuffId::RedExtractBoost => "Red Extract",
        BuffId::BlueExtractBoost => "Blue Extract",
        BuffId::GlueBoost => "Glue",
        BuffId::TropicalBoost => "Tropical Drink",
        BuffId::GumdropsBoost => "Sticky Honey",
        BuffId::CloudBoost => "Cloud Rain",
        BuffId::FestiveBlessing => "Festive Blessing",
        BuffId::SuperSmoothieBoost => "Super Smoothie",
        BuffId::RedDriveBoost => "Red Drive",
        BuffId::BlueDriveBoost => "Blue Drive",
        BuffId::WhiteDriveBoost => "White Drive",
        BuffId::GlitchedDriveBoost => "Glitched Drive",
    }
}

pub fn buff_short_desc<'a>(catalog: &'a GameCatalog, id: BuffId, lang: AppLanguage) -> &'a str {
    if lang == AppLanguage::Ru {
        if let Some(b) = catalog.bees.buff_meta.get(&id) {
            return &b.short_desc;
        }
    }
    match id {
        BuffId::Haste => "+10% move speed, +8% swings & +15% bee speed per stack",
        BuffId::Focus => "+5% crit gather chance per stack",
        BuffId::Melody => "+100% crit pollen power",
        BuffId::HoneyMark => "+35% speed & +25% honey at hive",
        BuffId::PollenMark => "+30% flower pollen per stack",
        BuffId::Inspire => "x2 all pollen (extends up to 30s)",
        BuffId::BlueBoost => "+25% blue pollen per stack",
        BuffId::RedBoost => "+25% red pollen per stack",
        BuffId::WhiteBoost => "+25% white pollen per stack",
        BuffId::BerryRed => "+30% red pollen",
        BuffId::BerryBlue => "+30% blue pollen",
        BuffId::BerryWhite => "+30% white pollen",
        BuffId::SeedBoost => "+25% conversion and +15% gather",
        BuffId::StingerAttack => "x1.5 swarm damage to mobs",
        BuffId::FieldBoost => "x2–x3 pollen on boosted field",
        BuffId::OilBoost => "+20% speed and +15% gather",
        BuffId::EnzymesBoost => "+25% conversion and +15% gather",
        BuffId::RedExtractBoost => "+35% red pollen",
        BuffId::BlueExtractBoost => "+35% blue pollen",
        BuffId::GlueBoost => "+30% white pollen and +15% gather",
        BuffId::TropicalBoost => "+40% white pollen and +8% crit",
        BuffId::GumdropsBoost => "+20% bonus honey on gather",
        BuffId::CloudBoost => "+20% flower regrow and +20% gather",
        BuffId::FestiveBlessing => "x2 conversion speed and +15% instant convert",
        BuffId::SuperSmoothieBoost => "+35% pollen, +40% convert, +10% crit, +15% speed",
        BuffId::RedDriveBoost => "+40% red pollen and +25% swarm attack",
        BuffId::BlueDriveBoost => "+40% blue pollen and +25% backpack capacity",
        BuffId::WhiteDriveBoost => "+40% white pollen and +25% convert speed",
        BuffId::GlitchedDriveBoost => "+35% all pollen, +8% crit, +25% attack & +20% speed",
    }
}

/// Перевод рюкзаков, инструментов, спринклеров, масок, ботинок, поясов, гвардов и сетов.
pub fn backpack_name<'a>(catalog: &'a GameCatalog, id: BackpackId, lang: AppLanguage) -> &'a str {
    if lang == AppLanguage::Ru {
        if let Some(b) = catalog.backpack_by_id.get(&id) {
            return &b.name;
        }
    }
    match id {
        BackpackId::Pouch => "Pouch",
        BackpackId::Jar => "Jar",
        BackpackId::Backpack => "Backpack",
        BackpackId::Canister => "Canister",
        BackpackId::MegaJug => "Mega Jug",
        BackpackId::Compressor => "Compressor",
        BackpackId::EliteBarrel => "Elite Barrel",
        BackpackId::PortOHive => "Port-O-Hive",
        BackpackId::PorcelainPortOHive => "Porcelain Port-O-Hive",
        BackpackId::CoconutCanister => "Coconut Canister",
    }
}

pub fn backpack_description<'a>(catalog: &'a GameCatalog, id: BackpackId, lang: AppLanguage) -> &'a str {
    if lang == AppLanguage::Ru {
        if let Some(b) = catalog.backpack_by_id.get(&id) {
            return &b.description;
        }
    }
    match id {
        BackpackId::Pouch => "Simple starter beekeeper pouch for early gathers.",
        BackpackId::Jar => "Spacious glass jar for holding nectar and pollen.",
        BackpackId::Backpack => "Field pack with dual pockets for distant meadows.",
        BackpackId::Canister => "Hermetic steel canister with a reinforced valve.",
        BackpackId::MegaJug => "Massive gilded jug of a master beekeeper.",
        BackpackId::Compressor => "Turbo pollen compressor with colossal storage capacity.",
        BackpackId::EliteBarrel => "Reinforced barrel built for long field expeditions.",
        BackpackId::PortOHive => "Portable mini-hive on your back with huge capacity.",
        BackpackId::PorcelainPortOHive => "Snow-white royal pack trimmed with gold.",
        BackpackId::CoconutCanister => "Pinnacle of backpacks: tropical shell of immense capacity.",
    }
}

pub fn backpack_passive_desc<'a>(catalog: &'a GameCatalog, id: BackpackId, lang: AppLanguage) -> Option<&'a str> {
    if lang == AppLanguage::Ru {
        return catalog.backpack_by_id.get(&id).and_then(|b| b.passive_desc.as_deref());
    }
    match id {
        BackpackId::Pouch => None,
        BackpackId::Jar => Some("+8% conversion speed"),
        BackpackId::Backpack => Some("+5% move speed, +10% conversion"),
        BackpackId::Canister => Some("+8% pollen, +15% conversion, +4% defense"),
        BackpackId::MegaJug => Some("+14% pollen, +20% convert, +6% instant convert"),
        BackpackId::Compressor => Some("+20% pollen, +28% convert, +8% instant convert, +8% speed"),
        BackpackId::EliteBarrel => Some("+26% pollen, +35% convert, +10% instant convert, +8% defense"),
        BackpackId::PortOHive => Some("+34% pollen, +45% convert, +12% instant convert, +10% attack"),
        BackpackId::PorcelainPortOHive => Some("+45% white & +38% total pollen, +60% convert, +15% instant convert, +10% defense"),
        BackpackId::CoconutCanister => Some("+55% pollen, +80% convert, +18% instant convert, +18% defense, +12% speed, +15% attack"),
    }
}

pub fn tool_name<'a>(catalog: &'a GameCatalog, id: ToolId, lang: AppLanguage) -> &'a str {
    if lang == AppLanguage::Ru {
        if let Some(t) = catalog.tool_by_id.get(&id) {
            return &t.name;
        }
    }
    match id {
        ToolId::Scoop => "Scoop",
        ToolId::Rake => "Rake",
        ToolId::Clippers => "Clippers",
        ToolId::Pulsar => "Pulsar",
        ToolId::Magnet => "Magnet",
        ToolId::ElectroMagnet => "Electro-Magnet",
        ToolId::Vacuum => "Vacuum",
        ToolId::HoneyDipper => "Honey Dipper",
        ToolId::BubbleWand => "Bubble Wand",
        ToolId::Scythe => "Scythe",
        ToolId::SuperScooper => "Super-Scooper",
        ToolId::PorcelainDipper => "Porcelain Dipper",
        ToolId::PetalWand => "Petal Wand",
        ToolId::TidePopper => "Tide Popper",
        ToolId::DarkScythe => "Dark Scythe",
        ToolId::Gummyballer => "Gummyballer",
    }
}

pub fn tool_description<'a>(catalog: &'a GameCatalog, id: ToolId, lang: AppLanguage) -> &'a str {
    if lang == AppLanguage::Ru {
        if let Some(t) = catalog.tool_by_id.get(&id) {
            return &t.description;
        }
    }
    match id {
        ToolId::Scoop => "Compact garden scoop. Gathers in a small sector in front.",
        ToolId::Rake => "Wide tines sweep across a broad arc ahead of the beekeeper.",
        ToolId::Clippers => "Nimble garden clippers with a narrow but rapid precision cut.",
        ToolId::Pulsar => "Generates a circular sound wave around the beekeeper.",
        ToolId::Magnet => "Creates a pollen field pulling nectar from all sides.",
        ToolId::ElectroMagnet => "Upgraded magnet firing arc lightning across adjacent flowers.",
        ToolId::Vacuum => "Powerful suction nozzle with a long gathering cone.",
        ToolId::HoneyDipper => "Carved wooden dipper that instantly converts part of gathered pollen.",
        ToolId::BubbleWand => "Blue wand for water builds: blows shimmering bubbles on flowers.",
        ToolId::Scythe => "Red beekeeper scythe with a fierce crimson flame slash.",
        ToolId::SuperScooper => "Legendary golden scooper of immense power and reach.",
        ToolId::PorcelainDipper => "Radiant porcelain staff from the mountain shop.",
        ToolId::PetalWand => "Enchanted wand launching razor-sharp petals.",
        ToolId::TidePopper => "Mythic blue-field tool — unleashes crushing ocean tides.",
        ToolId::DarkScythe => "Elite weapon of red swarms with cursed flame.",
        ToolId::Gummyballer => "Ultimate pinnacle of tools — launches a giant gummy ball.",
    }
}

pub fn tool_passive_desc<'a>(catalog: &'a GameCatalog, id: ToolId, lang: AppLanguage) -> Option<&'a str> {
    if lang == AppLanguage::Ru {
        return catalog.tool_by_id.get(&id).and_then(|t| t.passive_desc.as_deref());
    }
    match id {
        ToolId::Pulsar => Some("Every 4th swing emits a radial pollen pulse."),
        ToolId::ElectroMagnet => Some("Every 3rd swing strikes flowers with chain lightning."),
        ToolId::HoneyDipper => Some("Passively converts +12% of gathered pollen directly to honey."),
        ToolId::BubbleWand => Some("Every 3rd swing pops a blue bubble (+50% on blue flowers)."),
        ToolId::Scythe => Some("Every 3rd swing triggers a flame slash (+50% on red flowers)."),
        ToolId::PorcelainDipper => Some("Every 8th swing summons a white light pillar harvesting the meadow!"),
        ToolId::PetalWand => Some("Every 3rd swing fires a petal shuriken (+25% instant honey)."),
        ToolId::TidePopper => Some("Every 4th swing triggers a tidal wave: up to 2.2x on blue pollen!"),
        ToolId::DarkScythe => Some("Every 3rd swing sears with scarlet flame: up to 2.2x on red pollen!"),
        ToolId::Gummyballer => Some("Every 4th swing detonates a gummy ball (+30% instant honey & white pollen)."),
        _ => None,
    }
}

pub fn tool_shape_label<'a>(catalog: &'a GameCatalog, id: ToolId, lang: AppLanguage) -> &'a str {
    if lang == AppLanguage::Ru {
        if let Some(t) = catalog.tool_by_id.get(&id) {
            return &t.shape_label;
        }
    }
    match id {
        ToolId::Scoop => "Small Sector (84° · 96px)",
        ToolId::Rake => "Wide Sector (156° · 145px)",
        ToolId::Clippers => "Fast Narrow (54° · 152px · 0.56s)",
        ToolId::Pulsar => "Pulse Ring (360° · 120px)",
        ToolId::Magnet => "Magnet Circle (360° · 128px)",
        ToolId::ElectroMagnet => "Electro Ring (360° · 140px)",
        ToolId::Vacuum => "Long Cone (84° · 236px)",
        ToolId::HoneyDipper => "Wide Bowl (162° · 204px)",
        ToolId::BubbleWand => "Long Cone (96° · 244px)",
        ToolId::Scythe => "Scythe Arc (144° · 214px)",
        ToolId::SuperScooper => "Super Sector (170° · 212px)",
        ToolId::PorcelainDipper => "Porcelain Pulse (360° · 166px)",
        ToolId::PetalWand => "Petal Wave (176° · 240px)",
        ToolId::TidePopper => "Tidal Cone (112° · 285px)",
        ToolId::DarkScythe => "Dark Arc (164° · 258px)",
        ToolId::Gummyballer => "Gummy Sector (190° · 248px)",
    }
}

pub fn sprinkler_name<'a>(catalog: &'a GameCatalog, id: SprinklerId, lang: AppLanguage) -> &'a str {
    if lang == AppLanguage::Ru {
        if let Some(s) = catalog.sprinkler_by_id.get(&id) {
            return &s.name;
        }
    }
    match id {
        SprinklerId::BasicSprinkler => "Basic Sprinkler",
        SprinklerId::SilverSprinkler => "Silver Soaker",
        SprinklerId::GoldenSprinkler => "Golden Gushers",
        SprinklerId::DiamondSprinkler => "Diamond Drencher",
    }
}

pub fn sprinkler_description<'a>(catalog: &'a GameCatalog, id: SprinklerId, lang: AppLanguage) -> &'a str {
    if lang == AppLanguage::Ru {
        if let Some(s) = catalog.sprinkler_by_id.get(&id) {
            return &s.description;
        }
    }
    match id {
        SprinklerId::BasicSprinkler => "Places 1 sprinkler on the field to passively water nearby flowers, with a 20% chance to preserve flower layers.",
        SprinklerId::SilverSprinkler => "Allows up to 2 sprinklers, harvests pollen faster, and preserves layers 30% of the time.",
        SprinklerId::GoldenSprinkler => "Up to 3 golden sprinklers for rapid flower regrow and a 40% chance to preserve layers.",
        SprinklerId::DiamondSprinkler => "Up to 4 elite sprinklers: maximum radius, pollen stream, and 50% layer protection.",
    }
}

pub fn hotbar_item_name<'a>(catalog: &'a GameCatalog, id: HotbarItemId, lang: AppLanguage) -> &'a str {
    if lang == AppLanguage::Ru {
        if let Some(h) = catalog.equipment.hotbar_items.iter().find(|h| h.id == id) {
            return &h.name;
        }
    }
    match id {
        HotbarItemId::Sprinkler => "Sprinkler",
        HotbarItemId::Treat => "Treat",
        HotbarItemId::Strawberry => "Strawberry",
        HotbarItemId::Blueberry => "Blueberry",
        HotbarItemId::Pineapple => "Pineapple",
        HotbarItemId::SunflowerSeed => "Sunflower Seed",
        HotbarItemId::Stinger => "Stinger",
    }
}

pub fn hotbar_item_short_name<'a>(catalog: &'a GameCatalog, id: HotbarItemId, lang: AppLanguage) -> &'a str {
    if lang == AppLanguage::Ru {
        if let Some(h) = catalog.equipment.hotbar_items.iter().find(|h| h.id == id) {
            return &h.short_name;
        }
    }
    match id {
        HotbarItemId::Sprinkler => "Sprk",
        HotbarItemId::Treat => "Treat",
        HotbarItemId::Strawberry => "Straw",
        HotbarItemId::Blueberry => "Blue",
        HotbarItemId::Pineapple => "Pine",
        HotbarItemId::SunflowerSeed => "Seed",
        HotbarItemId::Stinger => "Sting",
    }
}

pub fn hotbar_item_description<'a>(catalog: &'a GameCatalog, id: HotbarItemId, lang: AppLanguage) -> &'a str {
    if lang == AppLanguage::Ru {
        if let Some(h) = catalog.equipment.hotbar_items.iter().find(|h| h.id == id) {
            return &h.description;
        }
    }
    match id {
        HotbarItemId::Sprinkler => "Places a sprinkler on the current field for passive harvesting.",
        HotbarItemId::Treat => "Feeds a bee in the swarm (+10 XP) right in the field.",
        HotbarItemId::Strawberry => "+30% red pollen for 45s and +20 Hero HP.",
        HotbarItemId::Blueberry => "+30% blue pollen for 45s and +20 Hero HP.",
        HotbarItemId::Pineapple => "+30% white pollen for 45s and +20 Hero HP.",
        HotbarItemId::SunflowerSeed => "+25% honey conversion and +15% gather for 45s.",
        HotbarItemId::Stinger => "x1.5 swarm damage to mobs and bosses for 30s.",
    }
}

pub fn item_name<'a>(catalog: &'a GameCatalog, id: ItemId, lang: AppLanguage) -> &'a str {
    if lang == AppLanguage::Ru {
        if let Some(d) = catalog.equipment.unified_item_defs.get(&id) {
            return &d.name;
        }
    }
    match id {
        ItemId::Strawberry => "Strawberry",
        ItemId::Blueberry => "Blueberry",
        ItemId::Pineapple => "Pineapple",
        ItemId::SunflowerSeed => "Sunflower Seed",
        ItemId::Stinger => "Stinger",
        ItemId::Treat => "Treat",
        ItemId::StarTreat => "Star Treat",
        ItemId::BasicEgg => "Basic Egg",
        ItemId::SilverEgg => "Silver Egg",
        ItemId::GoldEgg => "Gold Egg",
        ItemId::DiamondEgg => "Diamond Egg",
        ItemId::MythicEgg => "Mythic Egg",
        ItemId::RoyalJelly => "Royal Jelly",
        ItemId::StarJelly => "Star Jelly",
        ItemId::MoonCharm => "Moon Charm",
        ItemId::Gumdrops => "Gumdrops",
        ItemId::MagicBean => "Magic Bean",
        ItemId::CloudVial => "Cloud Vial",
        ItemId::TropicalDrink => "Tropical Drink",
        ItemId::MicroConverter => "Micro-Converter",
        ItemId::FieldDice => "Field Dice",
        ItemId::SmoothDice => "Smooth Dice",
        ItemId::LoadedDice => "Loaded Dice",
        ItemId::SuperSmoothie => "Super Smoothie",
        ItemId::Oil => "Oil",
        ItemId::Enzymes => "Enzymes",
        ItemId::RedExtract => "Red Extract",
        ItemId::BlueExtract => "Blue Extract",
        ItemId::Glue => "Glue",
        ItemId::Glitter => "Glitter",
        ItemId::RoboPass => "Robo Pass",
        ItemId::AntPass => "Ant Pass",
        ItemId::RedDrive => "Red Drive",
        ItemId::BlueDrive => "Blue Drive",
        ItemId::WhiteDrive => "White Drive",
        ItemId::GlitchedDrive => "Glitched Drive",
    }
}

pub fn item_short_name<'a>(catalog: &'a GameCatalog, id: ItemId, lang: AppLanguage) -> &'a str {
    if lang == AppLanguage::Ru {
        if let Some(d) = catalog.equipment.unified_item_defs.get(&id) {
            return &d.short_name;
        }
    }
    match id {
        ItemId::Strawberry => "Straw",
        ItemId::Blueberry => "Blue",
        ItemId::Pineapple => "Pine",
        ItemId::SunflowerSeed => "Seed",
        ItemId::Stinger => "Sting",
        ItemId::Treat => "Treat",
        ItemId::StarTreat => "StarTrt",
        ItemId::BasicEgg => "Basic",
        ItemId::SilverEgg => "Silver",
        ItemId::GoldEgg => "Gold",
        ItemId::DiamondEgg => "Diam",
        ItemId::MythicEgg => "Mythic",
        ItemId::RoyalJelly => "Jelly",
        ItemId::StarJelly => "StarJly",
        ItemId::MoonCharm => "Moon",
        ItemId::Gumdrops => "Gums",
        ItemId::MagicBean => "Bean",
        ItemId::CloudVial => "Cloud",
        ItemId::TropicalDrink => "Trop",
        ItemId::MicroConverter => "Micro",
        ItemId::FieldDice => "Dice",
        ItemId::SmoothDice => "SmDice",
        ItemId::LoadedDice => "LdDice",
        ItemId::SuperSmoothie => "Smoothie",
        ItemId::Oil => "Oil",
        ItemId::Enzymes => "Enzymes",
        ItemId::RedExtract => "RedExt",
        ItemId::BlueExtract => "BluExt",
        ItemId::Glue => "Glue",
        ItemId::Glitter => "Glitter",
        ItemId::RoboPass => "RoboPass",
        ItemId::AntPass => "AntPass",
        ItemId::RedDrive => "RedDrv",
        ItemId::BlueDrive => "BluDrv",
        ItemId::WhiteDrive => "WhtDrv",
        ItemId::GlitchedDrive => "GltDrv",
    }
}

pub fn item_description<'a>(catalog: &'a GameCatalog, id: ItemId, lang: AppLanguage) -> &'a str {
    if lang == AppLanguage::Ru {
        if let Some(d) = catalog.equipment.unified_item_defs.get(&id) {
            return &d.description;
        }
    }
    match id {
        ItemId::Strawberry => "+30% red pollen for 45s and +20 Hero HP.",
        ItemId::Blueberry => "+30% blue pollen for 45s and +20 Hero HP.",
        ItemId::Pineapple => "+30% white pollen for 45s and +20 Hero HP.",
        ItemId::SunflowerSeed => "+25% honey conversion and +15% gather for 45s.",
        ItemId::Stinger => "x1.5 swarm damage to mobs and bosses for 30s.",
        ItemId::Treat => "Increases selected bee's experience (+10 XP).",
        ItemId::StarTreat => "Transforms a bee into its Gifted form.",
        ItemId::BasicEgg => "Starter apiary egg: mostly Common bees, with a chance for Rare or higher.",
        ItemId::SilverEgg => "Guarantees at least a Rare bee with a solid chance for Epic.",
        ItemId::GoldEgg => "High chance of an Epic or Legendary bee for a strong swarm.",
        ItemId::DiamondEgg => "Precious egg: mostly Legendary bees and a rare chance at Mythic.",
        ItemId::MythicEgg => "100% Mythic bee with powerful field abilities.",
        ItemId::RoyalJelly => "Transforms a bee into a random different species.",
        ItemId::StarJelly => "Transforms a bee into a random Gifted species.",
        ItemId::MoonCharm => "Night sky resource used for Moon Amulets and crafting.",
        ItemId::Gumdrops => "Coats flowers in sticky goo for bonus honey.",
        ItemId::MagicBean => "Plants a Sprout loaded with rewards on the current field.",
        ItemId::CloudVial => "Summons a rain cloud that refreshes nearby flowers.",
        ItemId::TropicalDrink => "Boosts white pollen gathering and critical chance.",
        ItemId::MicroConverter => "Instantly converts your entire pollen backpack into honey.",
        ItemId::FieldDice => "Grants a random x2 boost to one of your unlocked fields.",
        ItemId::SmoothDice => "Picks 2 unlocked fields and boosts both by x2.5 pollen!",
        ItemId::LoadedDice => "Precision roll: boosts your current or highest unlocked field by x3.0 pollen!",
        ItemId::SuperSmoothie => "Supreme elixir: +35% pollen, +40% convert, +10% crit & +15% speed for 2m.",
        ItemId::Oil => "Accelerates player and bees or used as a blender ingredient.",
        ItemId::Enzymes => "Increases instant conversion and gather power.",
        ItemId::RedExtract => "+25% red pollen or blender crafting material.",
        ItemId::BlueExtract => "+25% blue pollen or blender crafting material.",
        ItemId::Glue => "+25% flower pollen or blender crafting material.",
        ItemId::Glitter => "Boosts the current field by +100% pollen.",
        ItemId::RoboPass => "Entry pass for the Robo Challenge arena (1 run). Free claim every 10 min.",
        ItemId::AntPass => "Entry pass for the Ant Challenge arena. Free claim every 6 min.",
        ItemId::RedDrive => "+40% red pollen & +25% swarm attack for 90s, or upgrades Digital Bee.",
        ItemId::BlueDrive => "+40% blue pollen & +25% capacity for 90s, or upgrades Digital Bee.",
        ItemId::WhiteDrive => "+40% white pollen & +25% convert rate for 90s, or upgrades Digital Bee.",
        ItemId::GlitchedDrive => "+35% pollen, +8% crit, +25% attack & +20% speed for 75s, or upgrades Digital Bee.",
    }
}

pub fn mask_name<'a>(catalog: &'a GameCatalog, id: MaskId, lang: AppLanguage) -> &'a str {
    if lang == AppLanguage::Ru {
        if let Some(m) = catalog.mask_by_id.get(&id) {
            return &m.name;
        }
    }
    match id {
        MaskId::HoneyMask => "Honey Mask",
        MaskId::FireMask => "Fire Mask",
        MaskId::BubbleMask => "Bubble Mask",
        MaskId::GummyMask => "Gummy Mask",
        MaskId::DemonMask => "Demon Mask",
        MaskId::DiamondMask => "Diamond Mask",
    }
}

pub fn mask_description<'a>(catalog: &'a GameCatalog, id: MaskId, lang: AppLanguage) -> &'a str {
    if lang == AppLanguage::Ru {
        if let Some(m) = catalog.mask_by_id.get(&id) {
            return &m.description;
        }
    }
    match id {
        MaskId::HoneyMask => "Starter white/mixed mask: +25% capacity, +30% convert & +25% white pollen.",
        MaskId::FireMask => "Red branch: +55% red pollen, +28% swarm damage & +14% defense.",
        MaskId::BubbleMask => "Blue branch: +55% blue pollen, +40% capacity & +22% convert.",
        MaskId::GummyMask => "Endgame white branch: +70% white pollen, +26% all gather & +40% convert.",
        MaskId::DemonMask => "Endgame red mask: +95% red pollen, +52% swarm attack & +22% defense.",
        MaskId::DiamondMask => "Endgame blue mask: +95% blue pollen, +90% capacity & +60% convert.",
    }
}

pub fn boots_name<'a>(catalog: &'a GameCatalog, id: BootsId, lang: AppLanguage) -> &'a str {
    if lang == AppLanguage::Ru {
        if let Some(b) = catalog.boots_by_id.get(&id) {
            return &b.name;
        }
    }
    match id {
        BootsId::BeekeepersBoots => "Beekeeper's Boots",
        BootsId::HikingBoots => "Hiking Boots",
        BootsId::FlameTreads => "Crimson Treads",
        BootsId::BubbleTreads => "Azure Treads",
        BootsId::CoconutClogs => "Coconut Clogs",
        BootsId::GummyBoots => "Gummy Boots",
    }
}

pub fn boots_description<'a>(catalog: &'a GameCatalog, id: BootsId, lang: AppLanguage) -> &'a str {
    if lang == AppLanguage::Ru {
        if let Some(b) = catalog.boots_by_id.get(&id) {
            return &b.description;
        }
    }
    match id {
        BootsId::BeekeepersBoots => "All-around pair: +14% move speed and +8% pollen gather.",
        BootsId::HikingBoots => "Reinforced soles for mountain trails: +25% speed and +16% pollen.",
        BootsId::FlameTreads => "Red branch: +35% red pollen, +14% swarm attack & +32% speed.",
        BootsId::BubbleTreads => "Blue branch: +35% blue pollen, +22% capacity & +32% speed.",
        BootsId::CoconutClogs => "White branch: +35% white pollen, +40% speed & +24% all gather.",
        BootsId::GummyBoots => "Endgame white footwear: +50% white pollen, +54% speed & +36% all gather.",
    }
}

pub fn belt_name<'a>(catalog: &'a GameCatalog, id: BeltId, lang: AppLanguage) -> &'a str {
    if lang == AppLanguage::Ru {
        if let Some(b) = catalog.belt_by_id.get(&id) {
            return &b.name;
        }
    }
    match id {
        BeltId::MondoBelt => "Mondo Belt Bag",
        BeltId::HoneycombBelt => "Honeycomb Belt",
        BeltId::FlameBelt => "Flame Belt",
        BeltId::TideBelt => "Tide Belt",
        BeltId::PetalBelt => "Petal Belt",
        BeltId::CoconutBelt => "Coconut Belt",
    }
}

pub fn belt_description<'a>(catalog: &'a GameCatalog, id: BeltId, lang: AppLanguage) -> &'a str {
    if lang == AppLanguage::Ru {
        if let Some(b) = catalog.belt_by_id.get(&id) {
            return &b.description;
        }
    }
    match id {
        BeltId::MondoBelt => "Universal belt: +25% backpack capacity, +25% convert & +8% defense.",
        BeltId::HoneycombBelt => "Mixed belt: +50% capacity, +45% convert & +14% defense.",
        BeltId::FlameBelt => "Red branch: +38% red pollen, +65% capacity & +16% swarm attack.",
        BeltId::TideBelt => "Blue branch: +38% blue pollen, +90% capacity & +60% convert.",
        BeltId::PetalBelt => "White branch: +32% white pollen, +90% capacity, +75% convert & +24% gather.",
        BeltId::CoconutBelt => "Mythic universal belt: +135% capacity, +105% convert & +38% all gather.",
    }
}

pub fn guard_name<'a>(catalog: &'a GameCatalog, id: GuardId, lang: AppLanguage) -> &'a str {
    if lang == AppLanguage::Ru {
        if let Some(g) = catalog.guard_by_id.get(&id) {
            return &g.name;
        }
    }
    match id {
        GuardId::BraveLeftGuard => "Brave Guard (Left)",
        GuardId::BraveGuard => "Brave Guard (Right)",
        GuardId::BuckoGuard => "Bucko Guard (Left)",
        GuardId::RubyLeftGuard => "Ruby Guard (Left)",
        GuardId::SilkLeftGuard => "Silk Guard (Left)",
        GuardId::RileyGuard => "Riley Guard (Right)",
        GuardId::AquaRightGuard => "Aqua Guard (Right)",
        GuardId::HoneyRightGuard => "Honey Guard (Right)",
        GuardId::CobaltGuard => "Cobalt Guard (Left)",
        GuardId::CrimsonGuard => "Crimson Guard (Right)",
        GuardId::PetalLeftGuard => "Petal Guard (Left)",
        GuardId::GummyRightGuard => "Gummy Guard (Right)",
    }
}

pub fn guard_description<'a>(catalog: &'a GameCatalog, id: GuardId, lang: AppLanguage) -> &'a str {
    if lang == AppLanguage::Ru {
        if let Some(g) = catalog.guard_by_id.get(&id) {
            return &g.description;
        }
    }
    match id {
        GuardId::BraveLeftGuard => "Left Shoulder (Starter): +12% gather & convert, +10% attack, +8% defense.",
        GuardId::BraveGuard => "Right Shoulder (Starter): +12% swarm attack, +8% defense & +8% capacity.",
        GuardId::BuckoGuard => "Left Shoulder • Blue branch: +32% blue pollen, +24% capacity & +10% defense.",
        GuardId::RubyLeftGuard => "Left Shoulder • Red branch: +32% red pollen, +18% swarm attack & +10% defense.",
        GuardId::SilkLeftGuard => "Left Shoulder • White branch: +34% white pollen, +22% convert & +4% speed.",
        GuardId::RileyGuard => "Right Shoulder • Red branch: +32% red pollen, +20% attack & +10% defense.",
        GuardId::AquaRightGuard => "Right Shoulder • Blue branch: +32% blue pollen, +22% capacity & +18% convert.",
        GuardId::HoneyRightGuard => "Right Shoulder • White branch: +34% white pollen, +20% capacity & +12% gather.",
        GuardId::CobaltGuard => "Legendary blue left guard: +62% blue pollen, +46% capacity & +34% convert.",
        GuardId::CrimsonGuard => "Legendary red right guard: +62% red pollen, +36% attack & +15% defense.",
        GuardId::PetalLeftGuard => "Legendary white left guard: +64% white pollen, +42% convert & +6% speed.",
        GuardId::GummyRightGuard => "Legendary white right guard: +64% white pollen, +34% capacity & +24% attack.",
    }
}

pub fn equipment_set_name<'a>(catalog: &'a GameCatalog, id: EquipmentSetId, lang: AppLanguage) -> &'a str {
    if lang == AppLanguage::Ru {
        if let Some(s) = catalog.equipment.equipment_sets.iter().find(|s| s.id == id) {
            return &s.name;
        }
    }
    match id {
        EquipmentSetId::HoneySet => "Honey Set",
        EquipmentSetId::FireSet => "Fire Set",
        EquipmentSetId::AzureSet => "Azure Set",
        EquipmentSetId::GummyWhiteSet => "Supreme White Set",
        EquipmentSetId::TwinGuardSet => "Twin Shoulder Synergy",
    }
}

pub fn equipment_set_description<'a>(catalog: &'a GameCatalog, id: EquipmentSetId, lang: AppLanguage) -> &'a str {
    if lang == AppLanguage::Ru {
        if let Some(s) = catalog.equipment.equipment_sets.iter().find(|s| s.id == id) {
            return &s.description;
        }
    }
    match id {
        EquipmentSetId::HoneySet => "Honey Mask + Beekeeper/Hiking Boots + Mondo/Honeycomb Belt: +15% convert, +12% capacity.",
        EquipmentSetId::FireSet => "Fire/Demon Mask + Red Guard (Riley, Ruby, or Crimson): +25% red pollen, +15% attack.",
        EquipmentSetId::AzureSet => "Bubble/Diamond Mask + Blue Guard (Bucko, Aqua, or Cobalt): +25% blue pollen, +18% capacity.",
        EquipmentSetId::GummyWhiteSet => "Gummy Mask + Coconut/Gummy Boots + Petal/Coconut Belt: +28% white pollen, +10% speed, +15% convert.",
        EquipmentSetId::TwinGuardSet => "Any equipped Left + Right shoulder guards: +12% all pollen, +10% attack, +8% convert.",
    }
}

pub fn mob_name<'a>(catalog: &'a GameCatalog, kind: MobKind, lang: AppLanguage) -> &'a str {
    if lang == AppLanguage::Ru {
        if let Some(m) = catalog.entities.mobs.get(&kind) {
            return &m.name;
        }
    }
    match kind {
        MobKind::Ladybug => "Ladybug",
        MobKind::RhinoBeetle => "Rhino Beetle",
        MobKind::Spider => "Spider",
        MobKind::Mantis => "Mantis",
        MobKind::Scorpion => "Scorpion",
        MobKind::Werewolf => "Werewolf",
        MobKind::Ant => "Fire Ant",
        MobKind::CaveMonster => "Cave Monster",
        MobKind::MiniCrab => "Sand Crab",
    }
}

pub fn boss_name<'a>(catalog: &'a GameCatalog, kind: BossKind, lang: AppLanguage) -> &'a str {
    if lang == AppLanguage::Ru {
        if let Some(b) = catalog.boss_by_id.get(&kind) {
            return &b.name;
        }
    }
    match kind {
        BossKind::KingBeetle => "King Beetle",
        BossKind::TunnelGolem => "Tunnel Golem",
        BossKind::StumpSnail => "Stump Snail",
        BossKind::CoconutCrab => "Coconut Crab",
        BossKind::MondoChick => "Mondo Chick",
    }
}

pub fn boss_title<'a>(catalog: &'a GameCatalog, kind: BossKind, lang: AppLanguage) -> &'a str {
    if lang == AppLanguage::Ru {
        if let Some(b) = catalog.boss_by_id.get(&kind) {
            return &b.title;
        }
    }
    match kind {
        BossKind::KingBeetle => "Lord of the South Lair",
        BossKind::TunnelGolem => "Crystal Guardian of the Tunnel",
        BossKind::StumpSnail => "Ancient Warden of Stump Field",
        BossKind::CoconutCrab => "Keeper of Coconut Field",
        BossKind::MondoChick => "Titan of Mountain Top",
    }
}

pub fn blender_recipe_description<'a>(catalog: &'a GameCatalog, id: BlenderRecipeId, lang: AppLanguage) -> &'a str {
    if lang == AppLanguage::Ru {
        if let Some(r) = catalog.blender_recipe_by_id.get(&id) {
            return &r.description;
        }
    }
    match id {
        BlenderRecipeId::CraftOil => "+20% speed & +15% gather for 2m, or used as gear material.",
        BlenderRecipeId::CraftEnzymes => "+25% conversion & +15% gather for 2m.",
        BlenderRecipeId::CraftRedExtract => "+35% red pollen for 2m.",
        BlenderRecipeId::CraftBlueExtract => "+35% blue pollen for 2m.",
        BlenderRecipeId::CraftGlue => "+30% white pollen & +15% gather for 2m.",
        BlenderRecipeId::CraftGlitter => "Boosts the current field by x2 pollen (Field Booster).",
        BlenderRecipeId::CraftTropicalDrink => "+40% white pollen & +8% crit gather chance for 2m.",
        BlenderRecipeId::CraftMicroConverter => "Instantly converts your entire pollen backpack to honey in the field.",
        BlenderRecipeId::CraftMoonCharm => "Moon charms for glitter and micro-converters.",
        BlenderRecipeId::CraftSmoothDice => "Boosts 2 random unlocked fields at once by x2.5 pollen!",
        BlenderRecipeId::CraftLoadedDice => "Boosts your current or highest unlocked field by x3.0 pollen!",
        BlenderRecipeId::CraftSuperSmoothie => "Super Smoothie: ultimate elixir (+35% pollen, +40% convert, +10% crit, +15% speed).",
    }
}

pub fn jelly_name<'a>(catalog: &'a GameCatalog, kind: JellyKind, lang: AppLanguage) -> &'a str {
    if lang == AppLanguage::Ru {
        if let Some(j) = catalog.events.jelly_transform_config.get(&kind) {
            return &j.name;
        }
    }
    match kind {
        JellyKind::RoyalJelly => "Royal Jelly",
        JellyKind::StarJelly => "Star Jelly",
    }
}

pub fn special_shop_item_description<'a>(catalog: &'a GameCatalog, id: ItemId, lang: AppLanguage) -> &'a str {
    if lang == AppLanguage::Ru {
        if let Some(s) = catalog.events.special_shop_items.iter().find(|s| s.id == id) {
            return &s.description;
        }
    }
    match id {
        ItemId::RoyalJelly => "Transforms a bee into a Rare, Epic, Legendary, or Mythic species.",
        ItemId::MagicBean => "Plants a Sprout with a rich shower of rewards on the current field.",
        ItemId::StarJelly => "Transforms a bee into a random Gifted species.",
        _ => item_description(catalog, id, lang),
    }
}

pub fn sprout_tier_name<'a>(catalog: &'a GameCatalog, id: SproutTierId, lang: AppLanguage) -> &'a str {
    if lang == AppLanguage::Ru {
        if let Some(s) = catalog.events.sprout_tiers.iter().find(|s| s.id == id) {
            return &s.name;
        }
    }
    match id {
        SproutTierId::Normal => "Green Sprout",
        SproutTierId::Rare => "Rare Sprout",
        SproutTierId::Epic => "Epic Sprout",
        SproutTierId::Legendary => "Legendary Sprout",
        SproutTierId::Supreme => "Supreme Sprout",
        SproutTierId::Gummy => "Gummy Sprout",
        SproutTierId::Moon => "Moon Sprout",
    }
}

pub fn memory_match_tier_name<'a>(catalog: &'a GameCatalog, id: MemoryMatchTierId, lang: AppLanguage) -> &'a str {
    if lang == AppLanguage::Ru {
        if let Some(m) = catalog.events.memory_match_tiers.iter().find(|m| m.id == id) {
            return &m.name;
        }
    }
    match id {
        MemoryMatchTierId::Normal => "Memory Match (Normal)",
        MemoryMatchTierId::Night => "Night Memory Match",
        MemoryMatchTierId::Extreme => "Extreme Memory Match",
    }
}

pub fn memory_match_tier_subtitle<'a>(catalog: &'a GameCatalog, id: MemoryMatchTierId, lang: AppLanguage) -> &'a str {
    if lang == AppLanguage::Ru {
        if let Some(m) = catalog.events.memory_match_tiers.iter().find(|m| m.id == id) {
            return &m.subtitle;
        }
    }
    match id {
        MemoryMatchTierId::Normal => "4x3 Grid · 6 Pairs · 6 Tries",
        MemoryMatchTierId::Night => "4x4 Grid · 8 Pairs · 7 Tries",
        MemoryMatchTierId::Extreme => "5x4 Grid · 10 Pairs · 8 Tries",
    }
}

pub fn memory_match_reward_label(
    catalog: &GameCatalog,
    reward: &MemoryMatchRewardDef,
    lang: AppLanguage,
) -> String {
    if lang == AppLanguage::Ru {
        return reward.label.clone();
    }
    let amt = reward.amount.max(1.0);
    let whole = amt.round() as u64;
    match reward.item_id {
        MemoryMatchRewardItemId::Currency(MemoryMatchCurrency::Tickets) => format!("{whole} Tickets"),
        MemoryMatchRewardItemId::Currency(MemoryMatchCurrency::Honey) => format!("{whole} Honey"),
        MemoryMatchRewardItemId::Currency(MemoryMatchCurrency::Treats) => format!("{whole} Treats"),
        MemoryMatchRewardItemId::Item(item_id) => {
            let nm = item_name(catalog, item_id, AppLanguage::En);
            if whole > 1 {
                format!("{whole}x {nm}")
            } else {
                nm.to_string()
            }
        }
    }
}

pub fn ant_mob_variant_name<'a>(catalog: &'a GameCatalog, kind: AntMobVariantKind, lang: AppLanguage) -> &'a str {
    if lang == AppLanguage::Ru {
        if let Some(a) = catalog.events.ant_mob_variants.iter().find(|a| a.kind == kind) {
            return &a.name;
        }
    }
    match kind {
        AntMobVariantKind::WorkerAnt => "Worker Ant",
        AntMobVariantKind::ArmyAnt => "Army Ant",
        AntMobVariantKind::FireAnt => "Fire Ant",
        AntMobVariantKind::FlyingAnt => "Flying Ant",
        AntMobVariantKind::GiantAnt => "Giant Ant",
    }
}

pub fn badge_tier_rank_name(tier: u8, lang: AppLanguage) -> &'static str {
    match (tier, lang) {
        (1, AppLanguage::Ru) => "Кадет",
        (2, AppLanguage::Ru) => "Горячий",
        (3, AppLanguage::Ru) => "Ас",
        (4, AppLanguage::Ru) => "Мастер",
        (5, AppLanguage::Ru) => "Грандмастер",
        (1, AppLanguage::En) => "Cadet",
        (2, AppLanguage::En) => "Hotshot",
        (3, AppLanguage::En) => "Ace",
        (4, AppLanguage::En) => "Master",
        (5, AppLanguage::En) => "Grandmaster",
        (_, AppLanguage::Ru) => "Ранг",
        (_, AppLanguage::En) => "Rank",
    }
}

pub fn badge_name<'a>(catalog: &'a GameCatalog, id: BadgeId, lang: AppLanguage) -> &'a str {
    if lang == AppLanguage::Ru {
        if let Some(b) = catalog.badge_by_id.get(&id) {
            return &b.name;
        }
    }
    match id {
        BadgeId::Pollen => "Pollen Badge",
        BadgeId::White => "White Field Badge",
        BadgeId::Blue => "Blue Field Badge",
        BadgeId::Red => "Red Field Badge",
        BadgeId::Honey => "Honey Badge",
        BadgeId::Battle => "Battle Badge",
        BadgeId::Hive => "Hive Master Badge",
    }
}

pub fn badge_metric_label<'a>(catalog: &'a GameCatalog, id: BadgeId, lang: AppLanguage) -> &'a str {
    if lang == AppLanguage::Ru {
        if let Some(b) = catalog.badge_by_id.get(&id) {
            return &b.metric_label;
        }
    }
    match id {
        BadgeId::Pollen => "Total Pollen Collected",
        BadgeId::White => "White Pollen Collected",
        BadgeId::Blue => "Blue Pollen Collected",
        BadgeId::Red => "Red Pollen Collected",
        BadgeId::Honey => "Total Honey Earned",
        BadgeId::Battle => "Victory Points (mobs + bosses x5)",
        BadgeId::Hive => "Bees + Gifted (x1)",
    }
}

pub fn badge_description<'a>(catalog: &'a GameCatalog, id: BadgeId, lang: AppLanguage) -> &'a str {
    if lang == AppLanguage::Ru {
        if let Some(b) = catalog.badge_by_id.get(&id) {
            return &b.description;
        }
    }
    match id {
        BadgeId::Pollen => "Increases overall pollen collection across all fields.",
        BadgeId::White => "Boosts white pollen collection on Dandelion, Pineapple, and Spider.",
        BadgeId::Blue => "Boosts blue pollen collection on Blue Flower, Bamboo, and Pine.",
        BadgeId::Red => "Boosts red pollen collection on Mushroom, Strawberry, Rose, and Pepper.",
        BadgeId::Honey => "Speeds up pollen-to-honey conversion at the hive.",
        BadgeId::Battle => "Increases swarm attack damage against bugs and bosses.",
        BadgeId::Hive => "Increases maximum backpack capacity.",
    }
}

pub fn badge_tier_bonus_label(
    catalog: &GameCatalog,
    id: BadgeId,
    tier: u8,
    lang: AppLanguage,
) -> String {
    if lang == AppLanguage::Ru {
        if let Some(b) = catalog.badge_by_id.get(&id) {
            if let Some(t) = b.tiers.iter().find(|t| t.tier == tier) {
                return t.bonus_label.clone();
            }
        }
    }
    let idx = (tier as usize).saturating_sub(1);
    match (id, idx) {
        (BadgeId::Pollen, 0) => "+5% Pollen".into(),
        (BadgeId::Pollen, 1) => "+10% Pollen".into(),
        (BadgeId::Pollen, 2) => "+18% Pollen".into(),
        (BadgeId::Pollen, 3) => "+28% Pollen".into(),
        (BadgeId::Pollen, _) => "+42% Pollen".into(),

        (BadgeId::White, 0) => "+8% White Pollen".into(),
        (BadgeId::White, 1) => "+16% White Pollen".into(),
        (BadgeId::White, 2) => "+26% White Pollen".into(),
        (BadgeId::White, 3) => "+40% White Pollen".into(),
        (BadgeId::White, _) => "+60% White Pollen".into(),

        (BadgeId::Blue, 0) => "+8% Blue Pollen".into(),
        (BadgeId::Blue, 1) => "+16% Blue Pollen".into(),
        (BadgeId::Blue, 2) => "+26% Blue Pollen".into(),
        (BadgeId::Blue, 3) => "+40% Blue Pollen".into(),
        (BadgeId::Blue, _) => "+60% Blue Pollen".into(),

        (BadgeId::Red, 0) => "+8% Red Pollen".into(),
        (BadgeId::Red, 1) => "+16% Red Pollen".into(),
        (BadgeId::Red, 2) => "+26% Red Pollen".into(),
        (BadgeId::Red, 3) => "+40% Red Pollen".into(),
        (BadgeId::Red, _) => "+60% Red Pollen".into(),

        (BadgeId::Honey, 0) => "+8% Convert Rate".into(),
        (BadgeId::Honey, 1) => "+16% Convert Rate".into(),
        (BadgeId::Honey, 2) => "+26% Convert Rate".into(),
        (BadgeId::Honey, 3) => "+40% Convert Rate".into(),
        (BadgeId::Honey, _) => "+60% Convert Rate".into(),

        (BadgeId::Battle, 0) => "+8% Bee Attack".into(),
        (BadgeId::Battle, 1) => "+16% Bee Attack".into(),
        (BadgeId::Battle, 2) => "+26% Bee Attack".into(),
        (BadgeId::Battle, 3) => "+38% Bee Attack".into(),
        (BadgeId::Battle, _) => "+55% Bee Attack".into(),

        (BadgeId::Hive, 0) => "+6% Capacity".into(),
        (BadgeId::Hive, 1) => "+14% Capacity".into(),
        (BadgeId::Hive, 2) => "+24% Capacity".into(),
        (BadgeId::Hive, 3) => "+36% Capacity".into(),
        (BadgeId::Hive, _) => "+52% Capacity".into(),
    }
}

pub fn amulet_meta_name<'a>(catalog: &'a GameCatalog, kind: AmuletKind, lang: AppLanguage) -> &'a str {
    if lang == AppLanguage::Ru {
        if let Some(m) = catalog.amulets.amulet_meta.get(&kind) {
            return &m.name;
        }
    }
    match kind {
        AmuletKind::Star => "Star Amulet",
        AmuletKind::Moon => "Moon Amulet",
        AmuletKind::KingBeetle => "King Beetle Amulet",
        AmuletKind::StickBug => "Stick Bug Amulet",
        AmuletKind::Cog => "Cog Amulet",
        AmuletKind::Ant => "Ant Amulet",
        AmuletKind::Shell => "Shell Amulet",
    }
}

pub fn amulet_meta_short_name<'a>(catalog: &'a GameCatalog, kind: AmuletKind, lang: AppLanguage) -> &'a str {
    if lang == AppLanguage::Ru {
        if let Some(m) = catalog.amulets.amulet_meta.get(&kind) {
            return &m.short_name;
        }
    }
    match kind {
        AmuletKind::Star => "Star",
        AmuletKind::Moon => "Moon",
        AmuletKind::KingBeetle => "King Beetle",
        AmuletKind::StickBug => "Stick Bug",
        AmuletKind::Cog => "Cog",
        AmuletKind::Ant => "Ant",
        AmuletKind::Shell => "Shell",
    }
}

pub fn amulet_meta_description<'a>(catalog: &'a GameCatalog, kind: AmuletKind, lang: AppLanguage) -> &'a str {
    if lang == AppLanguage::Ru {
        if let Some(m) = catalog.amulets.amulet_meta.get(&kind) {
            return &m.description;
        }
    }
    match kind {
        AmuletKind::Star => "Scales with unique Gifted bee species (3 -> 6 -> 10 -> 14 -> 20). Grants potent swarm-wide bonuses.",
        AmuletKind::Moon => "Forged and upgraded using Moon Charms. Each reforge raises capacity cap and rolls new stats.",
        AmuletKind::KingBeetle => "Trophy for defeating King Beetle: boosts swarm attack, defense, and conversion rate.",
        AmuletKind::StickBug => "Tier scales with your best Stick Bug Challenge damage: boosts attack, red & blue pollen.",
        AmuletKind::Cog => "Forged with Honey & Cogs from Robo Challenge progress (rounds 3 -> 5 -> 8 -> 12 -> 15). Boosts crit, attack, and pollen.",
        AmuletKind::Ant => "Forged based on your best Ant Challenge score (50 -> 150 -> 350 -> 700 -> 1200). Grants crit power, speed, and pollen.",
        AmuletKind::Shell => "Drops from defeating field bosses (Snail, Crab, Golem, Mondo). Grants armor, capacity, and conversion.",
    }
}

pub fn amulet_tier_name(kind: AmuletKind, tier: u8, fallback: &str, lang: AppLanguage) -> String {
    if lang == AppLanguage::Ru {
        return fallback.to_string();
    }
    match (kind, tier) {
        (AmuletKind::Star, 1) => "Bronze Star Amulet".into(),
        (AmuletKind::Star, 2) => "Silver Star Amulet".into(),
        (AmuletKind::Star, 3) => "Gold Star Amulet".into(),
        (AmuletKind::Star, 4) => "Diamond Star Amulet".into(),
        (AmuletKind::Star, _) => "Supreme Star Amulet".into(),

        (AmuletKind::Moon, 1) => "Moon Amulet I".into(),
        (AmuletKind::Moon, 2) => "Moon Amulet II".into(),
        (AmuletKind::Moon, 3) => "Moon Amulet III".into(),
        (AmuletKind::Moon, 4) => "Moon Amulet IV".into(),
        (AmuletKind::Moon, _) => "Radiant Moon Amulet V".into(),

        (AmuletKind::KingBeetle, 1) => "King Beetle Amulet (Bronze)".into(),
        (AmuletKind::KingBeetle, 2) => "King Beetle Amulet (Silver)".into(),
        (AmuletKind::KingBeetle, 3) => "King Beetle Amulet (Gold)".into(),
        (AmuletKind::KingBeetle, _) => "Royal King Beetle Amulet".into(),

        (AmuletKind::StickBug, 1) => "Bronze Stick Bug Amulet".into(),
        (AmuletKind::StickBug, 2) => "Silver Stick Bug Amulet".into(),
        (AmuletKind::StickBug, 3) => "Gold Stick Bug Amulet".into(),
        (AmuletKind::StickBug, _) => "Diamond Stick Bug Amulet".into(),

        (AmuletKind::Cog, 1) => "Bronze Cog Amulet".into(),
        (AmuletKind::Cog, 2) => "Silver Cog Amulet".into(),
        (AmuletKind::Cog, 3) => "Gold Cog Amulet".into(),
        (AmuletKind::Cog, 4) => "Diamond Cog Amulet".into(),
        (AmuletKind::Cog, _) => "Supreme Cog Amulet".into(),

        (AmuletKind::Ant, 1) => "Bronze Ant Amulet".into(),
        (AmuletKind::Ant, 2) => "Silver Ant Amulet".into(),
        (AmuletKind::Ant, 3) => "Gold Ant Amulet".into(),
        (AmuletKind::Ant, 4) => "Diamond Ant Amulet".into(),
        (AmuletKind::Ant, _) => "Supreme Ant Amulet".into(),

        (AmuletKind::Shell, 1) => "Bronze Shell Amulet".into(),
        (AmuletKind::Shell, 2) => "Silver Shell Amulet".into(),
        (AmuletKind::Shell, 3) => "Gold Shell Amulet".into(),
        (AmuletKind::Shell, 4) => "Diamond Shell Amulet".into(),
        (AmuletKind::Shell, _) => "Supreme Shell Amulet".into(),
    }
}

pub fn robo_drive_offer_description<'a>(catalog: &'a GameCatalog, id: crate::types::DriveItemId, lang: AppLanguage) -> &'a str {
    if lang == AppLanguage::Ru {
        if let Some(o) = catalog.robo.robo_drive_offers.iter().find(|o| o.item_id == id) {
            return &o.description;
        }
    }
    match id {
        crate::types::DriveItemId::RedDrive => "Red Drive: powerful red buff or upgrades Digital Bee's attack/red branch.",
        crate::types::DriveItemId::BlueDrive => "Blue Drive: blue pollen/capacity buff or upgrades Digital Bee's blue branch.",
        crate::types::DriveItemId::WhiteDrive => "White Drive: white pollen/convert buff or upgrades Digital Bee's white branch.",
        crate::types::DriveItemId::GlitchedDrive => "Rare Glitched Drive: required to summon Digital Bee and empower its Mind Hack.",
    }
}

pub fn robo_mob_name<'a>(catalog: &'a GameCatalog, kind: RoboMobKind, lang: AppLanguage) -> &'a str {
    if lang == AppLanguage::Ru {
        if let Some(m) = catalog.robo.robo_mobs.get(&kind) {
            return &m.name;
        }
    }
    match kind {
        RoboMobKind::Mechsquito => "Mechsquito",
        RoboMobKind::Cogmower => "Cogmower",
        RoboMobKind::MegaMechsquito => "Mega Mechsquito",
        RoboMobKind::GoldenCogmower => "Golden Cogmower",
    }
}

pub fn robo_upgrade_name<'a>(catalog: &'a GameCatalog, id: RoboUpgradeId, lang: AppLanguage) -> &'a str {
    if lang == AppLanguage::Ru {
        if let Some(u) = catalog.robo.robo_upgrades.iter().find(|u| u.id == id) {
            return &u.name;
        }
    }
    match id {
        RoboUpgradeId::RoboWhiteBoost => "White Module",
        RoboUpgradeId::RoboBlueBoost => "Blue Module",
        RoboUpgradeId::RoboRedBoost => "Red Module",
        RoboUpgradeId::RoboAllPollen => "Gather Overclock",
        RoboUpgradeId::RoboCapacity => "Compressed Hopper",
        RoboUpgradeId::RoboConvert => "Turbo Converter",
        RoboUpgradeId::RoboAttack => "Combat Firmware",
        RoboUpgradeId::RoboSpeed => "Servo Actuators",
        RoboUpgradeId::RoboCrit => "Laser Sight",
        RoboUpgradeId::RoboAbilityPower => "Glitch Cascade",
        RoboUpgradeId::RoboCogBonus => "Cog Harvester",
        RoboUpgradeId::RoboTimeExtend => "Timer Patch",
    }
}

pub fn robo_upgrade_description<'a>(catalog: &'a GameCatalog, id: RoboUpgradeId, lang: AppLanguage) -> &'a str {
    if lang == AppLanguage::Ru {
        if let Some(u) = catalog.robo.robo_upgrades.iter().find(|u| u.id == id) {
            return &u.description;
        }
    }
    match id {
        RoboUpgradeId::RoboWhiteBoost => "+45% white pollen for the duration of this run.",
        RoboUpgradeId::RoboBlueBoost => "+45% blue pollen for the duration of this run.",
        RoboUpgradeId::RoboRedBoost => "+45% red pollen for the duration of this run.",
        RoboUpgradeId::RoboAllPollen => "+25% all pollen for the duration of this run.",
        RoboUpgradeId::RoboCapacity => "+35% backpack capacity during this run.",
        RoboUpgradeId::RoboConvert => "+40% honey conversion rate.",
        RoboUpgradeId::RoboAttack => "+35% swarm damage against robots and enemies.",
        RoboUpgradeId::RoboSpeed => "+18% movement speed and swing rate.",
        RoboUpgradeId::RoboCrit => "+8% critical gather chance and crit power.",
        RoboUpgradeId::RoboAbilityPower => "+20% pollen and +20% swarm damage.",
        RoboUpgradeId::RoboCogBonus => "+25% Cogs earned from rounds and robots.",
        RoboUpgradeId::RoboTimeExtend => "+12s added to upcoming round timers.",
    }
}

pub fn sticker_name<'a>(catalog: &'a GameCatalog, id: StickerId, lang: AppLanguage) -> &'a str {
    if lang == AppLanguage::Ru {
        if let Some(s) = catalog.sticker_by_id.get(&id) {
            return &s.name;
        }
    }
    match id {
        StickerId::SimpleSun => "Simple Sun",
        StickerId::GoldenFlower => "Golden Bloom",
        StickerId::HoneyDrop => "Honey Drop",
        StickerId::BlueHive => "Blue Honeycomb",
        StickerId::CrimsonFlame => "Crimson Flame",
        StickerId::LadybugSpot => "Ladybug Spot",
        StickerId::RhinoHorn => "Rhino Horn",
        StickerId::CobaltStar => "Cobalt Star",
        StickerId::RubberDuck => "Rubber Duck",
        StickerId::TrafficLight => "Traffic Light",
        StickerId::TinyHouse => "Tiny House",
        StickerId::SpiderFang => "Spider Fang",
        StickerId::MantisBlade => "Mantis Blade",
        StickerId::CogGear => "Golden Cog Gear",
        StickerId::RobotBee => "Cyber Bee",
        StickerId::RainbowCloud => "Rainbow Cloud",
        StickerId::ScorpionTail => "Scorpion Tail",
        StickerId::StumpShroom => "Stump Shroom",
        StickerId::GlitchCube => "Glitch Cube",
        StickerId::DiamondCrown => "Diamond Crown",
        StickerId::MythicEggSticker => "Mythic Egg",
        StickerId::CrystalShard => "Crystal Shard",
    }
}

pub fn sticker_rarity_label(rarity: StickerRarity, lang: AppLanguage) -> &'static str {
    match (rarity, lang) {
        (StickerRarity::Common, AppLanguage::Ru) => "Обычный",
        (StickerRarity::Common, AppLanguage::En) => "Common",
        (StickerRarity::Rare, AppLanguage::Ru) => "Редкий",
        (StickerRarity::Rare, AppLanguage::En) => "Rare",
        (StickerRarity::Epic, AppLanguage::Ru) => "Эпический",
        (StickerRarity::Epic, AppLanguage::En) => "Epic",
        (StickerRarity::Legendary, AppLanguage::Ru) => "Легендарный",
        (StickerRarity::Legendary, AppLanguage::En) => "Legendary",
    }
}

pub fn sticker_description<'a>(catalog: &'a GameCatalog, id: StickerId, lang: AppLanguage) -> &'a str {
    if lang == AppLanguage::Ru {
        if let Some(s) = catalog.sticker_by_id.get(&id) {
            return &s.description;
        }
    }
    match id {
        StickerId::SimpleSun => "A warm sticker from the Sunflower Field.",
        StickerId::GoldenFlower => "Emblem of a rare golden flower on the meadow.",
        StickerId::HoneyDrop => "Glossy sticker carrying the scent of fresh nectar.",
        StickerId::BlueHive => "Cool hexagonal honeycomb from Pine Tree Forest.",
        StickerId::CrimsonFlame => "Fiery emblem of the red Pepper and Rose fields.",
        StickerId::LadybugSpot => "Lucky black spot from a Ladybug shell.",
        StickerId::RhinoHorn => "Shiny blue chitin horn from a meadow beetle.",
        StickerId::CobaltStar => "Shines brightest across the night meadows.",
        StickerId::RubberDuck => "Iconic beekeeper meme sticker.",
        StickerId::TrafficLight => "Balance of red, yellow, and green meadow energy.",
        StickerId::TinyHouse => "A cozy reminder of the warm hive after long harvests.",
        StickerId::SpiderFang => "Sharp fang from the shadowy Spider Field.",
        StickerId::MantisBlade => "Sleek emerald scythe of a meadow predator.",
        StickerId::CogGear => "Stamped crest of Robo Bear for precision runs.",
        StickerId::RobotBee => "Collector's blueprint of Digital Bee.",
        StickerId::RainbowCloud => "Refreshes the entire field with a gentle nectar shower.",
        StickerId::ScorpionTail => "Amber tail of a desert scorpion with golden venom.",
        StickerId::StumpShroom => "Spotted forest trophy from the werewolf woods.",
        StickerId::GlitchCube => "Anomalous pixel from the depths of Robo Challenge.",
        StickerId::DiamondCrown => "Mark of an absolute champion among beekeepers.",
        StickerId::MythicEggSticker => "Radiant emblem of fortune empowering the whole hive.",
        StickerId::CrystalShard => "Glowing prism from underground caverns and coastal grottos.",
    }
}

pub fn sticker_source_hint<'a>(catalog: &'a GameCatalog, id: StickerId, lang: AppLanguage) -> &'a str {
    if lang == AppLanguage::Ru {
        if let Some(s) = catalog.sticker_by_id.get(&id) {
            return &s.source_hint;
        }
    }
    match id {
        StickerId::SimpleSun => "Field gathering and Sprouts",
        StickerId::GoldenFlower => "Golden blooms and Sprouts",
        StickerId::HoneyDrop => "Any fields and dispensers",
        StickerId::BlueHive => "Blue fields, Rhino Beetles, and bosses",
        StickerId::CrimsonFlame => "Red fields and mobs",
        StickerId::LadybugSpot => "Rare drop from Ladybugs and Fire Ants",
        StickerId::RhinoHorn => "Rare drop from Rhino Beetles",
        StickerId::CobaltStar => "Bosses, Werewolves, and rare Sprouts",
        StickerId::RubberDuck => "Field gathering, Sand Crabs, and Sprouts",
        StickerId::TrafficLight => "Sprouts and Robo Challenge",
        StickerId::TinyHouse => "Bosses and Sprouts",
        StickerId::SpiderFang => "Rare drop from Spiders",
        StickerId::MantisBlade => "Rare drop from Mantises",
        StickerId::CogGear => "Robo Challenge (rounds & bots)",
        StickerId::RobotBee => "Robo Challenge & Mega Mechsquitos",
        StickerId::RainbowCloud => "Bosses, clouds, and Sprouts",
        StickerId::ScorpionTail => "Rare drop from Scorpions",
        StickerId::StumpShroom => "Rare drop from Werewolves & Mushroom Field",
        StickerId::GlitchCube => "High Robo Challenge rounds & Golden Cogmowers",
        StickerId::DiamondCrown => "Tough bosses and Legendary Sprouts",
        StickerId::MythicEggSticker => "Ultra-lucky drop from bosses, Sprouts, and arenas",
        StickerId::CrystalShard => "Rare drop from Cave Monsters & Sand Crabs",
    }
}

pub fn sticker_stack_bonus_label<'a>(catalog: &'a GameCatalog, id: StickerId, lang: AppLanguage) -> &'a str {
    if lang == AppLanguage::Ru {
        if let Some(s) = catalog.sticker_by_id.get(&id) {
            return &s.stack_bonus_label;
        }
    }
    match id {
        StickerId::SimpleSun => "+2.8% White Pollen",
        StickerId::GoldenFlower => "+2.1% All Pollen",
        StickerId::HoneyDrop => "+4% Convert Rate",
        StickerId::BlueHive => "+3.5% Blue Pollen",
        StickerId::CrimsonFlame => "+3.5% Red Pollen",
        StickerId::LadybugSpot => "+3.5% Red Pollen",
        StickerId::RhinoHorn => "+3.5% Blue Pollen",
        StickerId::CobaltStar => "+4.2% Capacity",
        StickerId::RubberDuck => "+2.8% Move Speed",
        StickerId::TrafficLight => "+2.8% Red & Blue Pollen",
        StickerId::TinyHouse => "+5.5% Convert & +2.8% Capacity",
        StickerId::SpiderFang => "+4.5% White Pollen",
        StickerId::MantisBlade => "+4.5% Swarm Attack & +1.5% Crit",
        StickerId::CogGear => "+5.5% Swarm Attack",
        StickerId::RobotBee => "+3.5% All Pollen & +1.5% Crit",
        StickerId::RainbowCloud => "+5.5% White Pollen & +2.8% Speed",
        StickerId::ScorpionTail => "+5% Red Pollen & +5% Attack",
        StickerId::StumpShroom => "+5% Blue Pollen & +4.5% Capacity",
        StickerId::GlitchCube => "+2% Instant Convert & +2% Crit",
        StickerId::DiamondCrown => "+7% Capacity & +5.5% All Pollen",
        StickerId::MythicEggSticker => "+7% Attack, +5.5% Convert & +1.5% Instant",
        StickerId::CrystalShard => "+5% All Pollen & +1.8% Instant Convert",
    }
}

pub fn mastery_rank_title<'a>(catalog: &'a GameCatalog, rank: u32, lang: AppLanguage) -> &'a str {
    if lang == AppLanguage::Ru {
        if let Some(r) = catalog.meta.mastery_ranks.iter().find(|r| r.rank == rank) {
            return &r.title;
        }
    }
    match rank {
        1 => "Apiary Novice",
        2 => "Swarm Apprentice",
        3 => "Nectar Gatherer",
        4 => "Hive Mentor",
        5 => "Meadow Master",
        6 => "Star Beekeeper",
        7 => "Apiary Commander",
        8 => "Amulet Keeper",
        9 => "Grand Apiarist",
        10 => "Swarm & Honey Legend",
        _ => "Mastery Rank",
    }
}

pub fn meta_milestone_title<'a>(catalog: &'a GameCatalog, id: MetaMilestoneId, lang: AppLanguage) -> &'a str {
    if lang == AppLanguage::Ru {
        if let Some(m) = catalog.meta.meta_milestones.iter().find(|m| m.id == id) {
            return &m.title;
        }
    }
    match id {
        MetaMilestoneId::FirstHoney => "Sweet Start",
        MetaMilestoneId::HoneyBaron => "Honey Tycoon",
        MetaMilestoneId::BeeCollector10 => "Swarm Variety",
        MetaMilestoneId::Hive25 => "Silver Apiary",
        MetaMilestoneId::Hive50 => "Full Hive",
        MetaMilestoneId::GiftedSwarm8 => "Star Constellation",
        MetaMilestoneId::FieldExplorer10 => "Valley Pathfinder",
        MetaMilestoneId::FieldMaster17 => "Conqueror of All Meadows",
        MetaMilestoneId::BossHunter5 => "Boss Hunter",
        MetaMilestoneId::AmuletForger4 => "Apiary Jeweler",
        MetaMilestoneId::BadgeMaster15 => "Hive Standard-Bearer",
        MetaMilestoneId::StickerCurator5 => "Sticker Collector",
        MetaMilestoneId::ChallengerTriad => "Challenge Victor",
        MetaMilestoneId::GrandBeekeeper => "Heart of the Apiary",
    }
}

pub fn meta_milestone_description<'a>(catalog: &'a GameCatalog, id: MetaMilestoneId, lang: AppLanguage) -> &'a str {
    if lang == AppLanguage::Ru {
        if let Some(m) = catalog.meta.meta_milestones.iter().find(|m| m.id == id) {
            return &m.description;
        }
    }
    match id {
        MetaMilestoneId::FirstHoney => "Collect and convert your first 1,000 lifetime honey.",
        MetaMilestoneId::HoneyBaron => "Accumulate 500,000 lifetime honey in apiary stats.",
        MetaMilestoneId::BeeCollector10 => "Discover 10 different bee species in your hive.",
        MetaMilestoneId::Hive25 => "Expand your hive and house 25 bees.",
        MetaMilestoneId::Hive50 => "Reach a massive hive of 50 bees in formation!",
        MetaMilestoneId::GiftedSwarm8 => "Collect 8 unique Gifted bee species.",
        MetaMilestoneId::FieldExplorer10 => "Visit and unlock 10 different flower fields on the map.",
        MetaMilestoneId::FieldMaster17 => "Visit all 17 map fields (all the way up to the 35-bee peak).",
        MetaMilestoneId::BossHunter5 => "Defeat 5 field bosses and meadow guardians.",
        MetaMilestoneId::AmuletForger4 => "Forge at least 4 different types of apiary amulets.",
        MetaMilestoneId::BadgeMaster15 => "Claim 15 apiary badge ranks (Cadet -> Grandmaster).",
        MetaMilestoneId::StickerCurator5 => "Add 5 different stickers to the Sticker Stack.",
        MetaMilestoneId::ChallengerTriad => "Score strong runs in challenges: Robo (Round 3+), Stick Bug (1500+), and Ants (150+).",
        MetaMilestoneId::GrandBeekeeper => "Complete at least 11 milestones and reach an elite rank.",
    }
}

pub fn meta_milestone_metric_label<'a>(catalog: &'a GameCatalog, id: MetaMilestoneId, lang: AppLanguage) -> &'a str {
    if lang == AppLanguage::Ru {
        if let Some(m) = catalog.meta.meta_milestones.iter().find(|m| m.id == id) {
            return &m.metric_label;
        }
    }
    match id {
        MetaMilestoneId::FirstHoney | MetaMilestoneId::HoneyBaron => "Total Honey",
        MetaMilestoneId::BeeCollector10 => "Unique Species",
        MetaMilestoneId::Hive25 | MetaMilestoneId::Hive50 => "Hive Bees",
        MetaMilestoneId::GiftedSwarm8 => "Gifted Species",
        MetaMilestoneId::FieldExplorer10 | MetaMilestoneId::FieldMaster17 => "Fields Discovered",
        MetaMilestoneId::BossHunter5 => "Bosses Defeated",
        MetaMilestoneId::AmuletForger4 => "Amulets Forged",
        MetaMilestoneId::BadgeMaster15 => "Badge Ranks",
        MetaMilestoneId::StickerCurator5 => "Stacked Stickers",
        MetaMilestoneId::ChallengerTriad => "Challenges Cleared",
        MetaMilestoneId::GrandBeekeeper => "Milestones Done",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::global_catalog;

    fn has_cyrillic(s: &str) -> bool {
        s.chars()
            .any(|c| ('\u{0400}'..='\u{04FF}').contains(&c))
    }

    #[test]
    fn en_translations_cover_100_percent_of_catalog_without_cyrillic() {
        let cat = global_catalog().expect("catalog");
        let en = AppLanguage::En;
        let ru = AppLanguage::Ru;

        let check_en = |ctx: &str, s: &str| {
            assert!(!s.is_empty(), "empty EN translation for {ctx}");
            assert!(
                !has_cyrillic(s),
                "Cyrillic leaked into EN translation for {ctx}: {s}"
            );
        };

        for color in [PollenColor::White, PollenColor::Blue, PollenColor::Red] {
            check_en("pollen_color", &pollen_color_label(cat, color, en));
        }
        for pack in &cat.constants.treat_packs {
            check_en(&pack.id, &treat_pack_label(cat, &pack.id, pack.amount, en));
        }
        for f in &cat.world.fields {
            check_en("field.name", field_name(cat, f.id, en));
            check_en("field.short", field_short_name(cat, f.id, en));
            check_en("field.color", field_color_label(cat, f.id, en));
            check_en("field.desc", field_description(cat, f.id, en));
            assert_eq!(field_name(cat, f.id, ru), f.name);
        }
        for z in &cat.world.mountain_zone_tiers {
            check_en("zone.label", mountain_zone_label(cat, z.tier_bees, en));
            check_en("zone.sub", mountain_zone_subtitle(cat, z.tier_bees, en));
        }
        for sp in &cat.bees.bee_species_list {
            check_en("bee.name", bee_name(cat, sp.id, en));
            check_en("bee.rarity", rarity_label(sp.rarity, en));
            check_en("bee.color", bee_color_label(sp.color, en));
            check_en("bee.desc", bee_description(cat, sp.id, en));
            check_en("bee.flight", bee_flight_style(cat, sp.id, en));
            check_en("bee.abil", bee_ability_name(cat, sp.id, en));
            check_en("bee.abil_desc", bee_ability_desc(cat, sp.id, en));
            check_en("bee.gifted", bee_gifted_bonus_desc(cat, sp.id, en));
        }
        for egg in &cat.bees.eggs {
            check_en("egg.name", egg_name(cat, egg.id, en));
            check_en("egg.desc", egg_description(cat, egg.id, en));
        }
        for offer in &cat.bees.event_bee_offers {
            check_en("offer.hint", event_bee_offer_hint(cat, offer.species_id, en));
        }
        for (&kind, _) in &cat.bees.token_meta {
            check_en("token.label", token_label(cat, kind, en));
            check_en("token.desc", token_short_desc(cat, kind, en));
        }
        for (&id, _) in &cat.bees.buff_meta {
            check_en("buff.label", buff_label(cat, id, en));
            check_en("buff.desc", buff_short_desc(cat, id, en));
        }
        for bp in &cat.equipment.backpacks {
            check_en("bp.name", backpack_name(cat, bp.id, en));
            check_en("bp.desc", backpack_description(cat, bp.id, en));
            if let Some(p) = backpack_passive_desc(cat, bp.id, en) {
                check_en("bp.passive", p);
            }
        }
        for tool in &cat.equipment.tools {
            check_en("tool.name", tool_name(cat, tool.id, en));
            check_en("tool.desc", tool_description(cat, tool.id, en));
            check_en("tool.shape", tool_shape_label(cat, tool.id, en));
            if let Some(p) = tool_passive_desc(cat, tool.id, en) {
                check_en("tool.passive", p);
            }
        }
        for sp in &cat.equipment.sprinklers {
            check_en("sprinkler.name", sprinkler_name(cat, sp.id, en));
            check_en("sprinkler.desc", sprinkler_description(cat, sp.id, en));
        }
        for h in &cat.equipment.hotbar_items {
            check_en("hotbar.name", hotbar_item_name(cat, h.id, en));
            check_en("hotbar.short", hotbar_item_short_name(cat, h.id, en));
            check_en("hotbar.desc", hotbar_item_description(cat, h.id, en));
        }
        for (&id, _) in &cat.equipment.unified_item_defs {
            check_en("item.name", item_name(cat, id, en));
            check_en("item.short", item_short_name(cat, id, en));
            check_en("item.desc", item_description(cat, id, en));
        }
        for m in &cat.equipment.masks {
            check_en("mask.name", mask_name(cat, m.id, en));
            check_en("mask.desc", mask_description(cat, m.id, en));
        }
        for b in &cat.equipment.boots {
            check_en("boots.name", boots_name(cat, b.id, en));
            check_en("boots.desc", boots_description(cat, b.id, en));
        }
        for b in &cat.equipment.belts {
            check_en("belt.name", belt_name(cat, b.id, en));
            check_en("belt.desc", belt_description(cat, b.id, en));
        }
        for g in &cat.equipment.guards {
            check_en("guard.name", guard_name(cat, g.id, en));
            check_en("guard.desc", guard_description(cat, g.id, en));
        }
        for s in &cat.equipment.equipment_sets {
            check_en("set.name", equipment_set_name(cat, s.id, en));
            check_en("set.desc", equipment_set_description(cat, s.id, en));
        }
        for (&kind, _) in &cat.entities.mobs {
            check_en("mob.name", mob_name(cat, kind, en));
        }
        for b in &cat.entities.bosses {
            check_en("boss.name", boss_name(cat, b.kind, en));
            check_en("boss.title", boss_title(cat, b.kind, en));
        }
        for r in &cat.crafting.blender_recipes {
            check_en("recipe.desc", blender_recipe_description(cat, r.id, en));
        }
        for &jk in cat.events.jelly_transform_config.keys() {
            check_en("jelly.name", jelly_name(cat, jk, en));
        }
        for s in &cat.events.special_shop_items {
            check_en("special.desc", special_shop_item_description(cat, s.id, en));
        }
        for sp in &cat.events.sprout_tiers {
            check_en("sprout.name", sprout_tier_name(cat, sp.id, en));
        }
        for mm in &cat.events.memory_match_tiers {
            check_en("mm.name", memory_match_tier_name(cat, mm.id, en));
            check_en("mm.sub", memory_match_tier_subtitle(cat, mm.id, en));
            for rw in &mm.rewards {
                check_en("mm.rw", &memory_match_reward_label(cat, rw, en));
            }
        }
        for a in &cat.events.ant_mob_variants {
            check_en("ant.name", ant_mob_variant_name(cat, a.kind, en));
        }
        for b in &cat.badges.badges {
            check_en("badge.name", badge_name(cat, b.id, en));
            check_en("badge.metric", badge_metric_label(cat, b.id, en));
            check_en("badge.desc", badge_description(cat, b.id, en));
            for t in &b.tiers {
                check_en("badge.rank", badge_tier_rank_name(t.tier, en));
                check_en("badge.bonus", &badge_tier_bonus_label(cat, b.id, t.tier, en));
            }
        }
        for (&kind, _) in &cat.amulets.amulet_meta {
            check_en("amulet.name", amulet_meta_name(cat, kind, en));
            check_en("amulet.short", amulet_meta_short_name(cat, kind, en));
            check_en("amulet.desc", amulet_meta_description(cat, kind, en));
            for tier in 1..=5 {
                check_en("amulet.tier", &amulet_tier_name(kind, tier, "X", en));
            }
        }
        for o in &cat.robo.robo_drive_offers {
            check_en("robo_offer.desc", robo_drive_offer_description(cat, o.item_id, en));
        }
        for &kind in cat.robo.robo_mobs.keys() {
            check_en("robo_mob.name", robo_mob_name(cat, kind, en));
        }
        for u in &cat.robo.robo_upgrades {
            check_en("robo_upg.name", robo_upgrade_name(cat, u.id, en));
            check_en("robo_upg.desc", robo_upgrade_description(cat, u.id, en));
        }
        for s in &cat.stickers.stickers {
            check_en("sticker.name", sticker_name(cat, s.id, en));
            check_en("sticker.rarity", sticker_rarity_label(s.rarity, en));
            check_en("sticker.desc", sticker_description(cat, s.id, en));
            check_en("sticker.hint", sticker_source_hint(cat, s.id, en));
            check_en("sticker.bonus", sticker_stack_bonus_label(cat, s.id, en));
        }
        for r in &cat.meta.mastery_ranks {
            check_en("mastery.title", mastery_rank_title(cat, r.rank, en));
        }
        for m in &cat.meta.meta_milestones {
            check_en("milestone.title", meta_milestone_title(cat, m.id, en));
            check_en("milestone.desc", meta_milestone_description(cat, m.id, en));
            check_en("milestone.metric", meta_milestone_metric_label(cat, m.id, en));
        }
    }
}

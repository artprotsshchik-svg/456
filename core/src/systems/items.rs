//! Единый инвентарь `ItemId`, синхронизация legacy-контейнеров, магазины и использование буст-предметов (`src/game/systems/items.ts`).

use std::collections::BTreeMap;

use rand::RngExt;

use crate::catalog::GameCatalog;
use crate::i18n::{field_short_name, item_name, pick};
use crate::math::js_round;
use crate::types::{
    AppLanguage, BuffId, ConsumableItemId, EggId, FieldId, GameSaveState, HotbarAssignableId,
    HotbarItemId, ItemId,
};

/// 18 используемых буст-предметов (1:1 `USABLE_BOOST_ITEMS`).
pub const USABLE_BOOST_ITEMS: [ItemId; 18] = [
    ItemId::MicroConverter,
    ItemId::Oil,
    ItemId::Enzymes,
    ItemId::RedExtract,
    ItemId::BlueExtract,
    ItemId::Glue,
    ItemId::TropicalDrink,
    ItemId::Gumdrops,
    ItemId::Glitter,
    ItemId::FieldDice,
    ItemId::SmoothDice,
    ItemId::LoadedDice,
    ItemId::CloudVial,
    ItemId::SuperSmoothie,
    ItemId::RedDrive,
    ItemId::BlueDrive,
    ItemId::WhiteDrive,
    ItemId::GlitchedDrive,
];

/// Все 20 активных применяемых предметов (доступны для перетаскивания на экран и на хотбар `1–0`).
pub const ACTIVE_USABLE_ITEMS: [ItemId; 20] = [
    ItemId::MicroConverter,
    ItemId::Stinger,
    ItemId::Oil,
    ItemId::Enzymes,
    ItemId::RedExtract,
    ItemId::BlueExtract,
    ItemId::Glue,
    ItemId::TropicalDrink,
    ItemId::Gumdrops,
    ItemId::Glitter,
    ItemId::FieldDice,
    ItemId::SmoothDice,
    ItemId::LoadedDice,
    ItemId::MagicBean,
    ItemId::CloudVial,
    ItemId::SuperSmoothie,
    ItemId::RedDrive,
    ItemId::BlueDrive,
    ItemId::WhiteDrive,
    ItemId::GlitchedDrive,
];

/// Все 16 ресурсных предметов (еда, триты, ягоды, яйца, желе, материалы, пропуска) — не назначаются в хотбар.
pub const RESOURCE_ITEMS: [ItemId; 16] = [
    ItemId::Treat,
    ItemId::StarTreat,
    ItemId::Strawberry,
    ItemId::Blueberry,
    ItemId::Pineapple,
    ItemId::SunflowerSeed,
    ItemId::BasicEgg,
    ItemId::SilverEgg,
    ItemId::GoldEgg,
    ItemId::DiamondEgg,
    ItemId::MythicEgg,
    ItemId::RoyalJelly,
    ItemId::StarJelly,
    ItemId::MoonCharm,
    ItemId::RoboPass,
    ItemId::AntPass,
];

/// Возвращает `true`, если предмет является активным применяемым расходником (можно активировать с экрана и ставить на хотбар).
pub fn is_item_active_usable(id: ItemId) -> bool {
    ACTIVE_USABLE_ITEMS.contains(&id)
}

/// Возвращает `true`, если предмет является ресурсом (еда, трит, ягода, яйцо, материал, пропуск).
pub fn is_item_resource(id: ItemId) -> bool {
    RESOURCE_ITEMS.contains(&id)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SyncedInventoryContainers {
    pub inventory: BTreeMap<String, u64>,
    pub items: BTreeMap<ConsumableItemId, u64>,
    pub treats: u64,
    pub star_treats: u64,
    pub egg_inventory: BTreeMap<EggId, u64>,
}

#[derive(Debug, Clone, Default)]
pub struct RawInventoryInput<'a> {
    pub inventory: Option<&'a serde_json::Map<String, serde_json::Value>>,
    pub items: Option<&'a serde_json::Map<String, serde_json::Value>>,
    pub treats: Option<f64>,
    pub star_treats: Option<f64>,
    pub egg_inventory: Option<&'a serde_json::Map<String, serde_json::Value>>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct InventoryMutationResult {
    pub ok: bool,
    pub state: GameSaveState,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ConsumeHotbarResult {
    pub ok: bool,
    pub buff_id: BuffId,
    pub heal_hp: f64,
    pub state: GameSaveState,
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct UseBoostOptions {
    pub active_field_id: Option<FieldId>,
    pub conversion_mult: Option<f64>,
    pub rng: Option<f64>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BoostUseResult {
    pub ok: bool,
    pub state: GameSaveState,
    pub buff_id: Option<BuffId>,
    pub boosted_field_id: Option<FieldId>,
    pub extra_boosted_field_id: Option<FieldId>,
    pub booster_mult: Option<f64>,
    pub converted_honey: Option<f64>,
    pub refresh_flowers: Option<bool>,
    pub message: String,
}

/// Строковый ключ `ItemId` в JSON и `state.inventory` (snake_case).
pub fn item_id_as_str(id: ItemId) -> &'static str {
    match id {
        ItemId::Strawberry => "strawberry",
        ItemId::Blueberry => "blueberry",
        ItemId::Pineapple => "pineapple",
        ItemId::SunflowerSeed => "sunflower_seed",
        ItemId::Stinger => "stinger",
        ItemId::Treat => "treat",
        ItemId::StarTreat => "star_treat",
        ItemId::BasicEgg => "basic_egg",
        ItemId::SilverEgg => "silver_egg",
        ItemId::GoldEgg => "gold_egg",
        ItemId::DiamondEgg => "diamond_egg",
        ItemId::MythicEgg => "mythic_egg",
        ItemId::RoyalJelly => "royal_jelly",
        ItemId::StarJelly => "star_jelly",
        ItemId::MoonCharm => "moon_charm",
        ItemId::Gumdrops => "gumdrops",
        ItemId::MagicBean => "magic_bean",
        ItemId::CloudVial => "cloud_vial",
        ItemId::TropicalDrink => "tropical_drink",
        ItemId::MicroConverter => "micro_converter",
        ItemId::FieldDice => "field_dice",
        ItemId::SmoothDice => "smooth_dice",
        ItemId::LoadedDice => "loaded_dice",
        ItemId::SuperSmoothie => "super_smoothie",
        ItemId::Oil => "oil",
        ItemId::Enzymes => "enzymes",
        ItemId::RedExtract => "red_extract",
        ItemId::BlueExtract => "blue_extract",
        ItemId::Glue => "glue",
        ItemId::Glitter => "glitter",
        ItemId::RoboPass => "robo_pass",
        ItemId::AntPass => "ant_pass",
        ItemId::RedDrive => "red_drive",
        ItemId::BlueDrive => "blue_drive",
        ItemId::WhiteDrive => "white_drive",
        ItemId::GlitchedDrive => "glitched_drive",
    }
}

/// Разбор строкового ключа в `ItemId`.
pub fn parse_item_id(key: &str) -> Option<ItemId> {
    match key {
        "strawberry" => Some(ItemId::Strawberry),
        "blueberry" => Some(ItemId::Blueberry),
        "pineapple" => Some(ItemId::Pineapple),
        "sunflower_seed" => Some(ItemId::SunflowerSeed),
        "stinger" => Some(ItemId::Stinger),
        "treat" => Some(ItemId::Treat),
        "star_treat" => Some(ItemId::StarTreat),
        "basic_egg" => Some(ItemId::BasicEgg),
        "silver_egg" => Some(ItemId::SilverEgg),
        "gold_egg" => Some(ItemId::GoldEgg),
        "diamond_egg" => Some(ItemId::DiamondEgg),
        "mythic_egg" => Some(ItemId::MythicEgg),
        "royal_jelly" => Some(ItemId::RoyalJelly),
        "star_jelly" => Some(ItemId::StarJelly),
        "moon_charm" => Some(ItemId::MoonCharm),
        "gumdrops" => Some(ItemId::Gumdrops),
        "magic_bean" => Some(ItemId::MagicBean),
        "cloud_vial" => Some(ItemId::CloudVial),
        "tropical_drink" => Some(ItemId::TropicalDrink),
        "micro_converter" => Some(ItemId::MicroConverter),
        "field_dice" => Some(ItemId::FieldDice),
        "smooth_dice" => Some(ItemId::SmoothDice),
        "loaded_dice" => Some(ItemId::LoadedDice),
        "super_smoothie" => Some(ItemId::SuperSmoothie),
        "oil" => Some(ItemId::Oil),
        "enzymes" => Some(ItemId::Enzymes),
        "red_extract" => Some(ItemId::RedExtract),
        "blue_extract" => Some(ItemId::BlueExtract),
        "glue" => Some(ItemId::Glue),
        "glitter" => Some(ItemId::Glitter),
        "robo_pass" => Some(ItemId::RoboPass),
        "ant_pass" => Some(ItemId::AntPass),
        "red_drive" => Some(ItemId::RedDrive),
        "blue_drive" => Some(ItemId::BlueDrive),
        "white_drive" => Some(ItemId::WhiteDrive),
        "glitched_drive" => Some(ItemId::GlitchedDrive),
        _ => None,
    }
}

/// Преобразует слот хотбара в `ItemId` (для `Sprinkler` возвращает `None`).
pub fn hotbar_assignable_to_item_id(id: HotbarAssignableId) -> Option<ItemId> {
    match id {
        HotbarAssignableId::Sprinkler => None,
        HotbarAssignableId::Treat => Some(ItemId::Treat),
        HotbarAssignableId::Strawberry => Some(ItemId::Strawberry),
        HotbarAssignableId::Blueberry => Some(ItemId::Blueberry),
        HotbarAssignableId::Pineapple => Some(ItemId::Pineapple),
        HotbarAssignableId::SunflowerSeed => Some(ItemId::SunflowerSeed),
        HotbarAssignableId::Stinger => Some(ItemId::Stinger),
        HotbarAssignableId::MicroConverter => Some(ItemId::MicroConverter),
        HotbarAssignableId::Gumdrops => Some(ItemId::Gumdrops),
        HotbarAssignableId::FieldDice => Some(ItemId::FieldDice),
        HotbarAssignableId::SmoothDice => Some(ItemId::SmoothDice),
        HotbarAssignableId::LoadedDice => Some(ItemId::LoadedDice),
        HotbarAssignableId::MagicBean => Some(ItemId::MagicBean),
        HotbarAssignableId::CloudVial => Some(ItemId::CloudVial),
        HotbarAssignableId::TropicalDrink => Some(ItemId::TropicalDrink),
        HotbarAssignableId::Oil => Some(ItemId::Oil),
        HotbarAssignableId::Enzymes => Some(ItemId::Enzymes),
        HotbarAssignableId::RedExtract => Some(ItemId::RedExtract),
        HotbarAssignableId::BlueExtract => Some(ItemId::BlueExtract),
        HotbarAssignableId::Glue => Some(ItemId::Glue),
        HotbarAssignableId::Glitter => Some(ItemId::Glitter),
        HotbarAssignableId::SuperSmoothie => Some(ItemId::SuperSmoothie),
        HotbarAssignableId::RedDrive => Some(ItemId::RedDrive),
        HotbarAssignableId::BlueDrive => Some(ItemId::BlueDrive),
        HotbarAssignableId::WhiteDrive => Some(ItemId::WhiteDrive),
        HotbarAssignableId::GlitchedDrive => Some(ItemId::GlitchedDrive),
    }
}

/// Преобразует активный `ItemId` в идентификатор слота хотбара (ресурсы и еда возвращают `None`).
pub fn item_id_to_hotbar_assignable(id: ItemId) -> Option<HotbarAssignableId> {
    match id {
        ItemId::Stinger => Some(HotbarAssignableId::Stinger),
        ItemId::MicroConverter => Some(HotbarAssignableId::MicroConverter),
        ItemId::Gumdrops => Some(HotbarAssignableId::Gumdrops),
        ItemId::FieldDice => Some(HotbarAssignableId::FieldDice),
        ItemId::SmoothDice => Some(HotbarAssignableId::SmoothDice),
        ItemId::LoadedDice => Some(HotbarAssignableId::LoadedDice),
        ItemId::MagicBean => Some(HotbarAssignableId::MagicBean),
        ItemId::CloudVial => Some(HotbarAssignableId::CloudVial),
        ItemId::TropicalDrink => Some(HotbarAssignableId::TropicalDrink),
        ItemId::Oil => Some(HotbarAssignableId::Oil),
        ItemId::Enzymes => Some(HotbarAssignableId::Enzymes),
        ItemId::RedExtract => Some(HotbarAssignableId::RedExtract),
        ItemId::BlueExtract => Some(HotbarAssignableId::BlueExtract),
        ItemId::Glue => Some(HotbarAssignableId::Glue),
        ItemId::Glitter => Some(HotbarAssignableId::Glitter),
        ItemId::SuperSmoothie => Some(HotbarAssignableId::SuperSmoothie),
        ItemId::RedDrive => Some(HotbarAssignableId::RedDrive),
        ItemId::BlueDrive => Some(HotbarAssignableId::BlueDrive),
        ItemId::WhiteDrive => Some(HotbarAssignableId::WhiteDrive),
        ItemId::GlitchedDrive => Some(HotbarAssignableId::GlitchedDrive),
        _ => None,
    }
}

fn consumable_to_hotbar_id(id: ConsumableItemId) -> HotbarItemId {
    match id {
        ConsumableItemId::Strawberry => HotbarItemId::Strawberry,
        ConsumableItemId::Blueberry => HotbarItemId::Blueberry,
        ConsumableItemId::Pineapple => HotbarItemId::Pineapple,
        ConsumableItemId::SunflowerSeed => HotbarItemId::SunflowerSeed,
        ConsumableItemId::Stinger => HotbarItemId::Stinger,
    }
}

/// Начальные расходники (1:1 `createInitialConsumableItems`).
pub fn create_initial_consumable_items() -> BTreeMap<ConsumableItemId, u64> {
    BTreeMap::from([
        (ConsumableItemId::Strawberry, 2),
        (ConsumableItemId::Blueberry, 2),
        (ConsumableItemId::Pineapple, 2),
        (ConsumableItemId::SunflowerSeed, 1),
        (ConsumableItemId::Stinger, 1),
    ])
}

/// Начальный единый инвентарь (1:1 `createInitialInventory`).
pub fn create_initial_inventory() -> BTreeMap<String, u64> {
    let mut inv = BTreeMap::new();
    for (k, v) in create_initial_consumable_items() {
        inv.insert(item_id_as_str(ItemId::from(k)).to_string(), v);
    }
    inv.insert("treat".to_string(), 5);
    // TS-QUIRK: createInitialInventory явно включает star_treat: 0.
    inv.insert("star_treat".to_string(), 0);
    inv.insert("robo_pass".to_string(), 1);
    inv.insert("ant_pass".to_string(), 1);
    inv
}

/// Собирает единый инвентарь из типизированного `GameSaveState` (1:1 `buildInventoryFromState`).
pub fn build_inventory_from_state(
    catalog: &GameCatalog,
    state: &GameSaveState,
) -> BTreeMap<String, u64> {
    let mut result = BTreeMap::new();

    for (key, &val) in &state.inventory {
        if val > 0
            && parse_item_id(key)
                .is_some_and(|id| catalog.equipment.unified_item_defs.contains_key(&id))
        {
            result.insert(key.clone(), val);
        }
    }

    for &k in &catalog.equipment.consumable_items {
        if let Some(&val) = state.items.get(&k) {
            result.insert(item_id_as_str(ItemId::from(k)).to_string(), val);
        }
    }

    result.insert("treat".to_string(), state.treats);
    result.insert("star_treat".to_string(), state.star_treats);

    for egg in &catalog.bees.eggs {
        if let Some(&val) = state.egg_inventory.get(&egg.id) {
            if val > 0 {
                result.insert(item_id_as_str(ItemId::from(egg.id)).to_string(), val);
            }
        }
    }

    result
}

/// Санитизирующий вариант `buildInventoryFromState` для необработанного JSON при загрузке сохранений.
pub fn build_inventory_from_raw(
    catalog: &GameCatalog,
    input: &RawInventoryInput<'_>,
) -> BTreeMap<String, u64> {
    let mut result = BTreeMap::new();

    if let Some(inv_map) = input.inventory {
        for (key, val) in inv_map {
            let is_known = parse_item_id(key)
                .is_some_and(|id| catalog.equipment.unified_item_defs.contains_key(&id));
            if !is_known {
                continue;
            }
            if let Some(num) = val.as_f64() {
                if num.is_finite() && num > 0.0 {
                    result.insert(key.clone(), num.floor() as u64);
                }
            }
        }
    }

    if let Some(items_map) = input.items {
        for &k in &catalog.equipment.consumable_items {
            let key = item_id_as_str(ItemId::from(k));
            if let Some(num) = items_map.get(key).and_then(|v| v.as_f64()) {
                if num.is_finite() && num >= 0.0 {
                    result.insert(key.to_string(), num.floor() as u64);
                }
            }
        }
    }

    if let Some(treats) = input.treats {
        if treats.is_finite() && treats >= 0.0 {
            result.insert("treat".to_string(), treats.floor() as u64);
        }
    }
    if let Some(star_treats) = input.star_treats {
        if star_treats.is_finite() && star_treats >= 0.0 {
            result.insert("star_treat".to_string(), star_treats.floor() as u64);
        }
    }

    if let Some(egg_map) = input.egg_inventory {
        for egg in &catalog.bees.eggs {
            let key = item_id_as_str(ItemId::from(egg.id));
            if let Some(num) = egg_map.get(key).and_then(|v| v.as_f64()) {
                if num.is_finite() && num > 0.0 {
                    result.insert(key.to_string(), num.floor() as u64);
                }
            }
        }
    }

    result
}

/// Синхронизирует legacy-поля инвентаря из канонического словаря `next_inventory` (1:1 `syncLegacyContainersFromInventory`).
pub fn sync_legacy_containers_from_inventory(
    catalog: &GameCatalog,
    next_inventory: &BTreeMap<String, u64>,
) -> SyncedInventoryContainers {
    let mut clean_inv = BTreeMap::new();
    for (key, &val) in next_inventory {
        if val > 0 {
            clean_inv.insert(key.clone(), val);
        }
    }

    let next_items = BTreeMap::from([
        (
            ConsumableItemId::Strawberry,
            clean_inv.get("strawberry").copied().unwrap_or(0),
        ),
        (
            ConsumableItemId::Blueberry,
            clean_inv.get("blueberry").copied().unwrap_or(0),
        ),
        (
            ConsumableItemId::Pineapple,
            clean_inv.get("pineapple").copied().unwrap_or(0),
        ),
        (
            ConsumableItemId::SunflowerSeed,
            clean_inv.get("sunflower_seed").copied().unwrap_or(0),
        ),
        (
            ConsumableItemId::Stinger,
            clean_inv.get("stinger").copied().unwrap_or(0),
        ),
    ]);

    let mut next_egg_inventory = BTreeMap::new();
    for egg in &catalog.bees.eggs {
        let key = item_id_as_str(ItemId::from(egg.id));
        let count = clean_inv.get(key).copied().unwrap_or(0);
        if count > 0 {
            next_egg_inventory.insert(egg.id, count);
        }
    }

    let treats = clean_inv.get("treat").copied().unwrap_or(0);
    let star_treats = clean_inv.get("star_treat").copied().unwrap_or(0);

    SyncedInventoryContainers {
        inventory: clean_inv,
        items: next_items,
        treats,
        star_treats,
        egg_inventory: next_egg_inventory,
    }
}

fn apply_synced_containers(state: &GameSaveState, synced: SyncedInventoryContainers) -> GameSaveState {
    let mut next = state.clone();
    next.inventory = synced.inventory;
    next.items = synced.items;
    next.treats = synced.treats;
    next.star_treats = synced.star_treats;
    next.egg_inventory = synced.egg_inventory;
    next
}

/// Возвращает количество предмета `item_id` с учётом legacy-полей (1:1 `getItemCount`).
pub fn get_item_count(catalog: &GameCatalog, state: &GameSaveState, item_id: ItemId) -> u64 {
    get_item_count_by_key(catalog, state, item_id_as_str(item_id))
}

/// Возвращает количество предмета по строковому ключу (1:1 `getItemCount`).
pub fn get_item_count_by_key(catalog: &GameCatalog, state: &GameSaveState, item_key: &str) -> u64 {
    if item_key == "treat" {
        return state.treats;
    }
    if item_key == "star_treat" {
        return state.star_treats;
    }
    for &c in &catalog.equipment.consumable_items {
        if item_id_as_str(ItemId::from(c)) == item_key {
            return state
                .items
                .get(&c)
                .copied()
                .or_else(|| state.inventory.get(item_key).copied())
                .unwrap_or(0);
        }
    }
    for egg in &catalog.bees.eggs {
        if item_id_as_str(ItemId::from(egg.id)) == item_key {
            return state
                .egg_inventory
                .get(&egg.id)
                .copied()
                .or_else(|| state.inventory.get(item_key).copied())
                .unwrap_or(0);
        }
    }
    state.inventory.get(item_key).copied().unwrap_or(0)
}

/// Добавляет `amount` единиц предмета в инвентарь и синхронизирует legacy-контейнеры (1:1 `addInventoryItem`).
pub fn add_inventory_item(
    catalog: &GameCatalog,
    state: &GameSaveState,
    item_id: ItemId,
    amount: i64,
) -> GameSaveState {
    if amount <= 0 {
        return state.clone();
    }
    let key = item_id_as_str(item_id);
    let mut next_inv = build_inventory_from_state(catalog, state);
    let next_count = get_item_count(catalog, state, item_id).saturating_add(amount as u64);
    next_inv.insert(key.to_string(), next_count);
    let synced = sync_legacy_containers_from_inventory(catalog, &next_inv);
    apply_synced_containers(state, synced)
}

/// Списывает `amount` единиц предмета из инвентаря (1:1 `consumeInventoryItem`).
pub fn consume_inventory_item(
    catalog: &GameCatalog,
    state: &GameSaveState,
    item_id: ItemId,
    amount: i64,
) -> InventoryMutationResult {
    if amount <= 0 {
        return InventoryMutationResult {
            ok: false,
            state: state.clone(),
        };
    }
    let req = amount as u64;
    let current = get_item_count(catalog, state, item_id);
    if current < req {
        return InventoryMutationResult {
            ok: false,
            state: state.clone(),
        };
    }

    let key = item_id_as_str(item_id);
    let mut next_inv = build_inventory_from_state(catalog, state);
    let remaining = current - req;
    if remaining == 0 {
        next_inv.remove(key);
    } else {
        next_inv.insert(key.to_string(), remaining);
    }

    let synced = sync_legacy_containers_from_inventory(catalog, &next_inv);
    InventoryMutationResult {
        ok: true,
        state: apply_synced_containers(state, synced),
    }
}

/// Покупка расходника за билеты (1:1 `buyConsumableWithTickets`).
pub fn buy_consumable_with_tickets(
    catalog: &GameCatalog,
    state: &GameSaveState,
    item_id: ConsumableItemId,
    amount: i64,
) -> InventoryMutationResult {
    let hotbar_id = consumable_to_hotbar_id(item_id);
    let unit_cost = catalog
        .equipment
        .hotbar_items
        .iter()
        .find(|h| h.id == hotbar_id)
        .and_then(|h| h.ticket_cost)
        .unwrap_or(2.0);
    let clean_amt = amount.max(1);
    let total_cost = unit_cost * (clean_amt as f64);
    // TS-QUIRK: cleanAmt = Math.max(1, amount) вычисляется до проверки amount <= 0.
    if state.tickets < total_cost || amount <= 0 {
        return InventoryMutationResult {
            ok: false,
            state: state.clone(),
        };
    }
    let mut next_state = add_inventory_item(catalog, state, ItemId::from(item_id), clean_amt);
    next_state.tickets -= total_cost;
    InventoryMutationResult {
        ok: true,
        state: next_state,
    }
}

/// Покупка предмета в Спецмагазине за мёд/билеты (1:1 `buySpecialShopItem`).
pub fn buy_special_shop_item(
    catalog: &GameCatalog,
    state: &GameSaveState,
    item_id: ItemId,
    amount: i64,
) -> InventoryMutationResult {
    let Some(def) = catalog.special_shop_by_id.get(&item_id) else {
        return InventoryMutationResult {
            ok: false,
            state: state.clone(),
        };
    };
    if amount <= 0 {
        return InventoryMutationResult {
            ok: false,
            state: state.clone(),
        };
    }
    let honey_cost = def.honey_cost.unwrap_or(0.0) * (amount as f64);
    let ticket_cost = def.ticket_cost.unwrap_or(0.0) * (amount as f64);
    if state.honey < honey_cost || state.tickets < ticket_cost {
        return InventoryMutationResult {
            ok: false,
            state: state.clone(),
        };
    }
    let mut next = add_inventory_item(catalog, state, item_id, amount);
    next.honey -= honey_cost;
    next.tickets -= ticket_cost;
    // TS-QUIRK: upgrades_bought увеличивается на 1 независимо от количества `amount`.
    next.stats.upgrades_bought += 1;
    InventoryMutationResult {
        ok: true,
        state: next,
    }
}

/// Использование расходника с хотбара (1:1 `consumeHotbarItem`).
pub fn consume_hotbar_item(
    catalog: &GameCatalog,
    state: &GameSaveState,
    item_id: ConsumableItemId,
) -> ConsumeHotbarResult {
    let buff_id = match item_id {
        ConsumableItemId::Strawberry => BuffId::BerryRed,
        ConsumableItemId::Blueberry => BuffId::BerryBlue,
        ConsumableItemId::Pineapple => BuffId::BerryWhite,
        ConsumableItemId::SunflowerSeed => BuffId::SeedBoost,
        ConsumableItemId::Stinger => BuffId::StingerAttack,
    };
    let consumed = consume_inventory_item(catalog, state, ItemId::from(item_id), 1);
    if !consumed.ok {
        return ConsumeHotbarResult {
            ok: false,
            buff_id,
            heal_hp: 0.0,
            state: state.clone(),
        };
    }
    let heal_hp = match item_id {
        ConsumableItemId::Strawberry
        | ConsumableItemId::Blueberry
        | ConsumableItemId::Pineapple => 20.0,
        ConsumableItemId::SunflowerSeed | ConsumableItemId::Stinger => 0.0,
    };
    ConsumeHotbarResult {
        ok: true,
        buff_id,
        heal_hp,
        state: consumed.state,
    }
}

/// Активация буст-предмета с поддержкой детерминированного `Rng` (1:1 `useBoostItem`).
pub fn use_boost_item(
    catalog: &GameCatalog,
    state: &GameSaveState,
    item_id: ItemId,
    options: &UseBoostOptions,
    rng: &mut impl RngExt,
) -> BoostUseResult {
    let lang = state.resolved_language();
    let Some(_def) = catalog.equipment.unified_item_defs.get(&item_id) else {
        return BoostUseResult {
            ok: false,
            state: state.clone(),
            buff_id: None,
            boosted_field_id: None,
            extra_boosted_field_id: None,
            booster_mult: None,
            converted_honey: None,
            refresh_flowers: None,
            message: pick(lang, "Неизвестный предмет", "Unknown item").to_string(),
        };
    };
    let disp_name = item_name(catalog, item_id, lang);

    if get_item_count(catalog, state, item_id) < 1 {
        return BoostUseResult {
            ok: false,
            state: state.clone(),
            buff_id: None,
            boosted_field_id: None,
            extra_boosted_field_id: None,
            booster_mult: None,
            converted_honey: None,
            refresh_flowers: None,
            message: format!(
                "{}: {disp_name}",
                pick(lang, "Нет предмета", "Missing item")
            ),
        };
    }

    if item_id == ItemId::MicroConverter {
        if state.pollen <= 0.0 {
            return BoostUseResult {
                ok: false,
                state: state.clone(),
                buff_id: None,
                boosted_field_id: None,
                extra_boosted_field_id: None,
                booster_mult: None,
                converted_honey: None,
                refresh_flowers: None,
                message: pick(
                    lang,
                    "Рюкзак пуст — конвертировать нечего",
                    "Backpack is empty — nothing to convert",
                )
                .to_string(),
            };
        }
        let consumed = consume_inventory_item(catalog, state, item_id, 1);
        if !consumed.ok {
            return BoostUseResult {
                ok: false,
                state: state.clone(),
                buff_id: None,
                boosted_field_id: None,
                extra_boosted_field_id: None,
                booster_mult: None,
                converted_honey: None,
                refresh_flowers: None,
                message: pick(lang, "Нет микро-конвертера", "No Micro-Converter").to_string(),
            };
        }
        let mult = options.conversion_mult.unwrap_or(1.0).max(1.0);
        let honey_gained = js_round(consumed.state.pollen * mult).max(1.0);
        let mut next_state = consumed.state;
        next_state.pollen = 0.0;
        next_state.honey += honey_gained;
        next_state.stats.total_honey += honey_gained;
        next_state.stats.run_honey += honey_gained;
        next_state.stats.converted_honey =
            Some(next_state.stats.converted_honey.unwrap_or(0.0) + honey_gained);

        return BoostUseResult {
            ok: true,
            state: next_state,
            buff_id: None,
            boosted_field_id: None,
            extra_boosted_field_id: None,
            booster_mult: None,
            converted_honey: Some(honey_gained),
            refresh_flowers: None,
            message: match lang {
                AppLanguage::Ru => format!("Микро-конвертер: +{honey_gained} мёда!"),
                AppLanguage::En => format!("Micro-Converter: +{honey_gained} honey!"),
            },
        };
    }

    let direct_buff = match item_id {
        ItemId::Stinger => Some(BuffId::StingerAttack),
        ItemId::Oil => Some(BuffId::OilBoost),
        ItemId::Enzymes => Some(BuffId::EnzymesBoost),
        ItemId::RedExtract => Some(BuffId::RedExtractBoost),
        ItemId::BlueExtract => Some(BuffId::BlueExtractBoost),
        ItemId::Glue => Some(BuffId::GlueBoost),
        ItemId::TropicalDrink => Some(BuffId::TropicalBoost),
        ItemId::Gumdrops => Some(BuffId::GumdropsBoost),
        ItemId::CloudVial => Some(BuffId::CloudBoost),
        ItemId::SuperSmoothie => Some(BuffId::SuperSmoothieBoost),
        ItemId::RedDrive => Some(BuffId::RedDriveBoost),
        ItemId::BlueDrive => Some(BuffId::BlueDriveBoost),
        ItemId::WhiteDrive => Some(BuffId::WhiteDriveBoost),
        ItemId::GlitchedDrive => Some(BuffId::GlitchedDriveBoost),
        _ => None,
    };

    if let Some(buff_id) = direct_buff {
        let consumed = consume_inventory_item(catalog, state, item_id, 1);
        if !consumed.ok {
            return BoostUseResult {
                ok: false,
                state: state.clone(),
                buff_id: None,
                boosted_field_id: None,
                extra_boosted_field_id: None,
                booster_mult: None,
                converted_honey: None,
                refresh_flowers: None,
                message: format!(
                    "{}: {disp_name}",
                    pick(lang, "Нет предмета", "Missing item")
                ),
            };
        }
        return BoostUseResult {
            ok: true,
            state: consumed.state,
            buff_id: Some(buff_id),
            boosted_field_id: None,
            extra_boosted_field_id: None,
            booster_mult: None,
            converted_honey: None,
            refresh_flowers: Some(item_id == ItemId::CloudVial),
            message: if item_id == ItemId::CloudVial {
                pick(
                    lang,
                    "Дождевое облако обновило цветы вокруг!",
                    "Rain cloud refreshed nearby flowers!",
                )
                .to_string()
            } else {
                format!("{}: {disp_name}!", pick(lang, "Активировано", "Activated"))
            },
        };
    }

    if item_id == ItemId::Glitter {
        let field_id = options.active_field_id.unwrap_or(state.field_id);
        let Some(field) = catalog
            .world
            .fields
            .iter()
            .find(|f| f.id == field_id)
            .or_else(|| catalog.world.fields.first())
        else {
            return BoostUseResult {
                ok: false,
                state: state.clone(),
                buff_id: None,
                boosted_field_id: None,
                extra_boosted_field_id: None,
                booster_mult: None,
                converted_honey: None,
                refresh_flowers: None,
                message: pick(lang, "Поля не загружены", "Fields not loaded").to_string(),
            };
        };
        if (state.bees.len() as u32) < field.required_bees {
            return BoostUseResult {
                ok: false,
                state: state.clone(),
                buff_id: None,
                boosted_field_id: None,
                extra_boosted_field_id: None,
                booster_mult: None,
                converted_honey: None,
                refresh_flowers: None,
                message: pick(lang, "Текущее поле закрыто", "Current field is locked").to_string(),
            };
        }
        let consumed = consume_inventory_item(catalog, state, item_id, 1);
        if !consumed.ok {
            return BoostUseResult {
                ok: false,
                state: state.clone(),
                buff_id: None,
                boosted_field_id: None,
                extra_boosted_field_id: None,
                booster_mult: None,
                converted_honey: None,
                refresh_flowers: None,
                message: pick(lang, "Нет блёсток", "No Glitter").to_string(),
            };
        }
        let mut next_state = consumed.state;
        next_state.field_booster_field_id = Some(field.id);
        next_state.field_booster_extra_field_id = None;
        next_state.field_booster_mult = Some(2.0);
        let f_short = field_short_name(catalog, field.id, lang);
        return BoostUseResult {
            ok: true,
            state: next_state,
            buff_id: Some(BuffId::FieldBoost),
            boosted_field_id: Some(field.id),
            extra_boosted_field_id: None,
            booster_mult: Some(2.0),
            converted_honey: None,
            refresh_flowers: None,
            message: match lang {
                AppLanguage::Ru => format!("Блёстки: ×2 пыльцы на «{f_short}»!"),
                AppLanguage::En => format!("Glitter: ×2 pollen on {f_short}!"),
            },
        };
    }

    if matches!(
        item_id,
        ItemId::FieldDice | ItemId::SmoothDice | ItemId::LoadedDice
    ) {
        let Some(first_catalog_field) = catalog.world.fields.first() else {
            return BoostUseResult {
                ok: false,
                state: state.clone(),
                buff_id: None,
                boosted_field_id: None,
                extra_boosted_field_id: None,
                booster_mult: None,
                converted_honey: None,
                refresh_flowers: None,
                message: pick(lang, "Поля не загружены", "Fields not loaded").to_string(),
            };
        };
        let unlocked: Vec<_> = catalog
            .world
            .fields
            .iter()
            .filter(|f| (state.bees.len() as u32) >= f.required_bees)
            .collect();
        let pool = if unlocked.is_empty() {
            vec![first_catalog_field]
        } else {
            unlocked
        };
        let raw_rng = options.rng.unwrap_or_else(|| rng.random::<f64>());
        let rng_val = raw_rng.min(0.999_999).max(0.0);

        if item_id == ItemId::FieldDice {
            let idx = (rng_val * (pool.len() as f64)).floor() as usize;
            let picked = pool.get(idx).copied().unwrap_or(first_catalog_field);
            let consumed = consume_inventory_item(catalog, state, item_id, 1);
            if !consumed.ok {
                return BoostUseResult {
                    ok: false,
                    state: state.clone(),
                    buff_id: None,
                    boosted_field_id: None,
                    extra_boosted_field_id: None,
                    booster_mult: None,
                    converted_honey: None,
                    refresh_flowers: None,
                    message: pick(lang, "Нет полевого кубика", "No Field Dice").to_string(),
                };
            }
            let mut next_state = consumed.state;
            next_state.field_booster_field_id = Some(picked.id);
            next_state.field_booster_extra_field_id = None;
            next_state.field_booster_mult = Some(2.0);
            let p_short = field_short_name(catalog, picked.id, lang);
            return BoostUseResult {
                ok: true,
                state: next_state,
                buff_id: Some(BuffId::FieldBoost),
                boosted_field_id: Some(picked.id),
                extra_boosted_field_id: None,
                booster_mult: Some(2.0),
                converted_honey: None,
                refresh_flowers: None,
                message: match lang {
                    AppLanguage::Ru => format!("Полевой кубик: ×2 пыльцы на «{p_short}»!"),
                    AppLanguage::En => format!("Field Dice: ×2 pollen on {p_short}!"),
                },
            };
        }

        if item_id == ItemId::SmoothDice {
            let first_idx = (rng_val * (pool.len() as f64)).floor() as usize;
            let first = pool.get(first_idx).copied().unwrap_or(first_catalog_field);
            let rest: Vec<_> = pool.iter().copied().filter(|f| f.id != first.id).collect();
            let second_rng = (rng_val * 1.618_033_9 + 0.37) % 1.0;
            let second = if rest.is_empty() {
                None
            } else {
                let s_idx = (second_rng * (rest.len() as f64)).floor() as usize;
                Some(rest.get(s_idx).copied().unwrap_or(rest[0]))
            };
            let consumed = consume_inventory_item(catalog, state, item_id, 1);
            if !consumed.ok {
                return BoostUseResult {
                    ok: false,
                    state: state.clone(),
                    buff_id: None,
                    boosted_field_id: None,
                    extra_boosted_field_id: None,
                    booster_mult: None,
                    converted_honey: None,
                    refresh_flowers: None,
                    message: pick(lang, "Нет гладкого кубика", "No Smooth Dice").to_string(),
                };
            }
            let mut next_state = consumed.state;
            next_state.field_booster_field_id = Some(first.id);
            next_state.field_booster_extra_field_id = second.map(|f| f.id);
            next_state.field_booster_mult = Some(2.5);
            let f1 = field_short_name(catalog, first.id, lang);
            let message = match second {
                Some(sec) => {
                    let f2 = field_short_name(catalog, sec.id, lang);
                    match lang {
                        AppLanguage::Ru => format!("Гладкий кубик: ×2.5 на «{f1}» и «{f2}»!"),
                        AppLanguage::En => format!("Smooth Dice: ×2.5 on {f1} & {f2}!"),
                    }
                }
                None => match lang {
                    AppLanguage::Ru => format!("Гладкий кубик: ×2.5 на «{f1}»!"),
                    AppLanguage::En => format!("Smooth Dice: ×2.5 on {f1}!"),
                },
            };
            return BoostUseResult {
                ok: true,
                state: next_state,
                buff_id: Some(BuffId::FieldBoost),
                boosted_field_id: Some(first.id),
                extra_boosted_field_id: second.map(|f| f.id),
                booster_mult: Some(2.5),
                converted_honey: None,
                refresh_flowers: None,
                message,
            };
        }

        // ItemId::LoadedDice
        let active_field = options
            .active_field_id
            .and_then(|aid| pool.iter().copied().find(|f| f.id == aid));
        let top_unlocked = pool.last().copied().unwrap_or(first_catalog_field);
        let picked = match active_field {
            Some(af) if rng_val < 0.75 => af,
            _ => top_unlocked,
        };
        let consumed = consume_inventory_item(catalog, state, item_id, 1);
        if !consumed.ok {
            return BoostUseResult {
                ok: false,
                state: state.clone(),
                buff_id: None,
                boosted_field_id: None,
                extra_boosted_field_id: None,
                booster_mult: None,
                converted_honey: None,
                refresh_flowers: None,
                message: pick(lang, "Нет заряженного кубика", "No Loaded Dice").to_string(),
            };
        }
        let mut next_state = consumed.state;
        next_state.field_booster_field_id = Some(picked.id);
        next_state.field_booster_extra_field_id = None;
        next_state.field_booster_mult = Some(3.0);
        let p_short = field_short_name(catalog, picked.id, lang);
        return BoostUseResult {
            ok: true,
            state: next_state,
            buff_id: Some(BuffId::FieldBoost),
            boosted_field_id: Some(picked.id),
            extra_boosted_field_id: None,
            booster_mult: Some(3.0),
            converted_honey: None,
            refresh_flowers: None,
            message: match lang {
                AppLanguage::Ru => format!("Заряженный кубик: ×3.0 пыльцы на «{p_short}»!"),
                AppLanguage::En => format!("Loaded Dice: ×3.0 pollen on {p_short}!"),
            },
        };
    }

    BoostUseResult {
        ok: false,
        state: state.clone(),
        buff_id: None,
        boosted_field_id: None,
        extra_boosted_field_id: None,
        booster_mult: None,
        converted_honey: None,
        refresh_flowers: None,
        message: pick(
            lang,
            "Этот предмет нельзя активировать напрямую",
            "This item cannot be activated directly",
        )
        .to_string(),
    }
}

/// Возвращает 10 слотов хотбара с fallback на `DEFAULT_HOTBAR_SLOTS` (1:1 `getHotbarSlots`).
pub fn get_hotbar_slots(catalog: &GameCatalog, state: &GameSaveState) -> Vec<HotbarAssignableId> {
    let Some(raw) = &state.hotbar_slots else {
        return catalog.equipment.default_hotbar_slots.clone();
    };
    if raw.is_empty() {
        return catalog.equipment.default_hotbar_slots.clone();
    }
    let mut result = catalog.equipment.default_hotbar_slots.clone();
    for (i, slot) in result.iter_mut().enumerate().take(10) {
        if let Some(&candidate) = raw.get(i) {
            if catalog.equipment.hotbar_assignable_items.contains(&candidate) {
                *slot = candidate;
            }
        }
    }
    result
}

/// Назначает предмет в указанный слот хотбара `0..10` с перестановкой дубликатов (1:1 `assignHotbarSlot`).
pub fn assign_hotbar_slot(
    catalog: &GameCatalog,
    state: &GameSaveState,
    slot_index: usize,
    item_id: HotbarAssignableId,
) -> InventoryMutationResult {
    if slot_index >= 10 || !catalog.equipment.hotbar_assignable_items.contains(&item_id) {
        return InventoryMutationResult {
            ok: false,
            state: state.clone(),
        };
    }
    let mut slots = get_hotbar_slots(catalog, state);
    if slot_index >= slots.len() {
        return InventoryMutationResult {
            ok: false,
            state: state.clone(),
        };
    }
    let existing_idx = slots.iter().position(|&id| id == item_id);
    if existing_idx == Some(slot_index) {
        return InventoryMutationResult {
            ok: false,
            state: state.clone(),
        };
    }
    if let Some(idx) = existing_idx {
        slots[idx] = slots[slot_index];
    }
    slots[slot_index] = item_id;
    let mut next = state.clone();
    next.hotbar_slots = Some(slots);
    InventoryMutationResult {
        ok: true,
        state: next,
    }
}

/// Меняет местами два слота хотбара `0..10` (1:1 `swapHotbarSlots`).
pub fn swap_hotbar_slots(
    catalog: &GameCatalog,
    state: &GameSaveState,
    slot_a: usize,
    slot_b: usize,
) -> InventoryMutationResult {
    if slot_a >= 10 || slot_b >= 10 || slot_a == slot_b {
        return InventoryMutationResult {
            ok: false,
            state: state.clone(),
        };
    }
    let mut slots = get_hotbar_slots(catalog, state);
    if slot_a >= slots.len() || slot_b >= slots.len() {
        return InventoryMutationResult {
            ok: false,
            state: state.clone(),
        };
    }
    slots.swap(slot_a, slot_b);
    let mut next = state.clone();
    next.hotbar_slots = Some(slots);
    InventoryMutationResult {
        ok: true,
        state: next,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::global_catalog;
    use crate::types::{BackpackId, BeeSpeciesId, GameStats, OwnedBee, PollenByColor, ToolId};
    use rand::SeedableRng;
    use rand_chacha::ChaCha8Rng;

    fn make_initial_test_state() -> GameSaveState {
        GameSaveState {
            save_version: 10,
            last_saved_at_ms: Some(10_000),
            honey: 0.0,
            pollen: 0.0,
            tickets: 0.0,
            backpack_id: BackpackId::Pouch,
            unlocked_backpacks: vec![BackpackId::Pouch],
            tool_id: ToolId::Scoop,
            unlocked_tools: vec![ToolId::Scoop],
            sprinkler_id: None,
            unlocked_sprinklers: Vec::new(),
            mask_id: None,
            unlocked_masks: Vec::new(),
            boots_id: None,
            unlocked_boots: Vec::new(),
            belt_id: None,
            unlocked_belts: Vec::new(),
            guard_id: None,
            left_guard_id: None,
            right_guard_id: None,
            unlocked_guards: None,
            hive_slots: 25,
            treats: 5,
            star_treats: 0,
            egg_inventory: BTreeMap::new(),
            items: create_initial_consumable_items(),
            inventory: create_initial_inventory(),
            bees: vec![OwnedBee {
                uid: "b-0".to_string(),
                species_id: BeeSpeciesId::Basic,
                level: 1,
                xp: Some(0.0),
                hive_slot: Some(0),
                gifted: None,
            }],
            purchased_event_bees: None,
            tabby_love_stacks: None,
            amulets: None,
            field_id: FieldId::Dandelion,
            discovered_fields: vec![FieldId::Dandelion],
            seen_fields: vec![FieldId::Dandelion],
            field_booster_field_id: None,
            field_booster_extra_field_id: None,
            field_booster_mult: None,
            hotbar_slots: None,
            blender_queue: None,
            events: None,
            achievements: None,
            cogs: None,
            robo_challenge: None,
            stickers: None,
            stats: GameStats {
                total_pollen: 0.0,
                pollen_by_color: PollenByColor::default(),
                total_honey: 0.0,
                run_honey: 0.0,
                converted_honey: None,
                abilities_triggered: 0,
                upgrades_bought: 0,
                tool_swings: 0,
                distance_walked: 0.0,
                bear_boss_defeats: 0,
                mobs_defeated: None,
                bosses_defeated: None,
                mobs_by_kind: None,
                bosses_by_kind: None,
                eggs_hatched: None,
                treats_fed: None,
            },
            muted: false,
            screen_shake: None,
            click_to_move: None,
            language: None,
        }
    }

    #[test]
    fn phase_0_unified_item_id_inventory_syncs_legacy_containers() {
        // Из `src/game/logic.test.ts` L982-1007
        let cat = global_catalog().expect("load embedded catalog");
        let mut s = make_initial_test_state();
        assert_eq!(get_item_count(cat, &s, ItemId::Treat), 5);
        assert_eq!(get_item_count(cat, &s, ItemId::Strawberry), 2);
        assert_eq!(get_item_count(cat, &s, ItemId::SilverEgg), 0);

        s = add_inventory_item(cat, &s, ItemId::SilverEgg, 2);
        s = add_inventory_item(cat, &s, ItemId::Treat, 10);
        s = add_inventory_item(cat, &s, ItemId::Strawberry, 3);
        assert_eq!(s.egg_inventory.get(&EggId::SilverEgg).copied(), Some(2));
        assert_eq!(s.treats, 15);
        assert_eq!(s.items.get(&ConsumableItemId::Strawberry).copied(), Some(5));
        assert_eq!(s.inventory.get("silver_egg").copied(), Some(2));
        assert_eq!(s.inventory.get("treat").copied(), Some(15));
        assert_eq!(s.inventory.get("strawberry").copied(), Some(5));

        let fail_consume = consume_inventory_item(cat, &s, ItemId::SilverEgg, 5);
        assert!(!fail_consume.ok);
        assert_eq!(
            fail_consume.state.egg_inventory.get(&EggId::SilverEgg).copied(),
            Some(2)
        );

        let ok_consume = consume_inventory_item(cat, &s, ItemId::SilverEgg, 2);
        assert!(ok_consume.ok);
        assert_eq!(get_item_count(cat, &ok_consume.state, ItemId::SilverEgg), 0);
        assert_eq!(ok_consume.state.egg_inventory.get(&EggId::SilverEgg), None);
        assert_eq!(ok_consume.state.inventory.get("silver_egg"), None);
    }

    #[test]
    fn ticket_consumables_buy_and_consume_hotbar_items() {
        // Из `src/game/logic.test.ts` L699-738
        let cat = global_catalog().expect("load embedded catalog");
        let mut s = make_initial_test_state();
        s.tickets = 20.0;

        let buy_berry = buy_consumable_with_tickets(cat, &s, ConsumableItemId::Strawberry, 2);
        assert!(buy_berry.ok);
        assert_eq!(buy_berry.state.tickets, 16.0);
        s = buy_berry.state;

        let buy_seed = buy_consumable_with_tickets(cat, &s, ConsumableItemId::SunflowerSeed, 1);
        assert!(buy_seed.ok);
        s = buy_seed.state;

        let buy_stinger = buy_consumable_with_tickets(cat, &s, ConsumableItemId::Stinger, 1);
        assert!(buy_stinger.ok);
        s = buy_stinger.state;

        let use_berry = consume_hotbar_item(cat, &s, ConsumableItemId::Strawberry);
        assert!(use_berry.ok);
        assert_eq!(use_berry.buff_id, BuffId::BerryRed);
        assert_eq!(use_berry.heal_hp, 20.0);
        s = use_berry.state;

        let use_seed = consume_hotbar_item(cat, &s, ConsumableItemId::SunflowerSeed);
        assert!(use_seed.ok);
        assert_eq!(use_seed.buff_id, BuffId::SeedBoost);
        s = use_seed.state;

        let use_stinger = consume_hotbar_item(cat, &s, ConsumableItemId::Stinger);
        assert!(use_stinger.ok);
        assert_eq!(use_stinger.buff_id, BuffId::StingerAttack);
    }

    #[test]
    fn phase_2_and_3_usable_boost_items_and_special_shop() {
        // Из `src/game/logic.test.ts` L1162, L1327-1375, L1454-1463
        let cat = global_catalog().expect("load embedded catalog");
        assert_eq!(USABLE_BOOST_ITEMS.len(), 18);

        let mut rng = ChaCha8Rng::seed_from_u64(42);
        let mut s = make_initial_test_state();
        s.honey = 5_000.0;
        s.tickets = 40.0;

        let buy_jelly = buy_special_shop_item(cat, &s, ItemId::RoyalJelly, 2);
        assert!(buy_jelly.ok);
        assert_eq!(get_item_count(cat, &buy_jelly.state, ItemId::RoyalJelly), 2);
        assert_eq!(buy_jelly.state.honey, 5_000.0 - 1_700.0);

        let buy_bean = buy_special_shop_item(cat, &buy_jelly.state, ItemId::MagicBean, 1);
        assert!(buy_bean.ok);
        assert_eq!(get_item_count(cat, &buy_bean.state, ItemId::MagicBean), 1);
        assert_eq!(buy_bean.state.tickets, 35.0);
        s = buy_bean.state;

        s = add_inventory_item(cat, &s, ItemId::Oil, 2);
        let oil_use = use_boost_item(cat, &s, ItemId::Oil, &UseBoostOptions::default(), &mut rng);
        assert!(oil_use.ok);
        assert_eq!(oil_use.buff_id, Some(BuffId::OilBoost));
        assert_eq!(get_item_count(cat, &oil_use.state, ItemId::Oil), 1);

        let mut with_micro = add_inventory_item(cat, &oil_use.state, ItemId::MicroConverter, 1);
        assert!(
            !use_boost_item(
                cat,
                &with_micro,
                ItemId::MicroConverter,
                &UseBoostOptions::default(),
                &mut rng
            )
            .ok
        );
        with_micro.pollen = 150.0;
        let conv_res = use_boost_item(
            cat,
            &with_micro,
            ItemId::MicroConverter,
            &UseBoostOptions {
                conversion_mult: Some(1.5),
                ..Default::default()
            },
            &mut rng,
        );
        assert!(conv_res.ok);
        assert_eq!(conv_res.converted_honey, Some(225.0));
        assert_eq!(conv_res.state.pollen, 0.0);
        assert_eq!(conv_res.state.honey, with_micro.honey + 225.0);

        let mut with_field_boosts = add_inventory_item(cat, &conv_res.state, ItemId::Glitter, 1);
        with_field_boosts = add_inventory_item(cat, &with_field_boosts, ItemId::FieldDice, 1);
        let glitter_use = use_boost_item(
            cat,
            &with_field_boosts,
            ItemId::Glitter,
            &UseBoostOptions {
                active_field_id: Some(FieldId::Clover),
                ..Default::default()
            },
            &mut rng,
        );
        assert!(glitter_use.ok);
        assert_eq!(glitter_use.buff_id, Some(BuffId::FieldBoost));
        assert_eq!(glitter_use.state.field_booster_field_id, Some(FieldId::Clover));

        let dice_use = use_boost_item(
            cat,
            &glitter_use.state,
            ItemId::FieldDice,
            &UseBoostOptions {
                rng: Some(0.4),
                ..Default::default()
            },
            &mut rng,
        );
        assert!(dice_use.ok);
        assert_eq!(dice_use.buff_id, Some(BuffId::FieldBoost));
        assert!(dice_use.boosted_field_id.is_some());

        let with_cloud = add_inventory_item(cat, &dice_use.state, ItemId::CloudVial, 1);
        let cloud_use = use_boost_item(
            cat,
            &with_cloud,
            ItemId::CloudVial,
            &UseBoostOptions::default(),
            &mut rng,
        );
        assert!(cloud_use.ok);
        assert_eq!(cloud_use.buff_id, Some(BuffId::CloudBoost));
        assert_eq!(cloud_use.refresh_flowers, Some(true));
    }

    #[test]
    fn phase_4_smooth_dice_loaded_dice_super_smoothie_and_hotbar_slots() {
        // Из `src/game/logic.test.ts` L1743, L1760-1786, L1842-1850
        let cat = global_catalog().expect("load embedded catalog");
        assert_eq!(cat.equipment.default_hotbar_slots.len(), 10);

        let mut rng = ChaCha8Rng::seed_from_u64(77);
        let mut s = make_initial_test_state();
        s.bees = vec![
            OwnedBee {
                uid: "g1".to_string(),
                species_id: BeeSpeciesId::Basic,
                level: 3,
                xp: None,
                hive_slot: Some(0),
                gifted: Some(true),
            },
            OwnedBee {
                uid: "g2".to_string(),
                species_id: BeeSpeciesId::Cool,
                level: 3,
                xp: None,
                hive_slot: Some(1),
                gifted: Some(true),
            },
            OwnedBee {
                uid: "g3".to_string(),
                species_id: BeeSpeciesId::Rad,
                level: 3,
                xp: None,
                hive_slot: Some(2),
                gifted: Some(true),
            },
            OwnedBee {
                uid: "b4".to_string(),
                species_id: BeeSpeciesId::Hasty,
                level: 2,
                xp: None,
                hive_slot: Some(3),
                gifted: None,
            },
            OwnedBee {
                uid: "b5".to_string(),
                species_id: BeeSpeciesId::Brave,
                level: 2,
                xp: None,
                hive_slot: Some(4),
                gifted: None,
            },
        ];

        s = add_inventory_item(cat, &s, ItemId::SmoothDice, 1);
        let smooth_res = use_boost_item(
            cat,
            &s,
            ItemId::SmoothDice,
            &UseBoostOptions {
                rng: Some(0.2),
                ..Default::default()
            },
            &mut rng,
        );
        assert!(smooth_res.ok);
        assert_eq!(smooth_res.booster_mult, Some(2.5));
        assert!(smooth_res.boosted_field_id.is_some());
        assert!(smooth_res.extra_boosted_field_id.is_some());
        assert_ne!(
            smooth_res.boosted_field_id,
            smooth_res.extra_boosted_field_id
        );
        assert_eq!(smooth_res.state.field_booster_mult, Some(2.5));
        s = smooth_res.state;

        s = add_inventory_item(cat, &s, ItemId::LoadedDice, 1);
        let loaded_res = use_boost_item(
            cat,
            &s,
            ItemId::LoadedDice,
            &UseBoostOptions {
                active_field_id: Some(FieldId::Clover),
                rng: Some(0.1),
                ..Default::default()
            },
            &mut rng,
        );
        assert!(loaded_res.ok);
        assert_eq!(loaded_res.booster_mult, Some(3.0));
        assert_eq!(loaded_res.boosted_field_id, Some(FieldId::Clover));
        assert_eq!(loaded_res.extra_boosted_field_id, None);
        assert_eq!(loaded_res.state.field_booster_mult, Some(3.0));
        s = loaded_res.state;

        s = add_inventory_item(cat, &s, ItemId::SuperSmoothie, 1);
        let smoothie_res = use_boost_item(
            cat,
            &s,
            ItemId::SuperSmoothie,
            &UseBoostOptions::default(),
            &mut rng,
        );
        assert!(smoothie_res.ok);
        assert_eq!(smoothie_res.buff_id, Some(BuffId::SuperSmoothieBoost));
        s = smoothie_res.state;

        assert_eq!(get_hotbar_slots(cat, &s).len(), 10);
        let assigned = assign_hotbar_slot(cat, &s, 9, HotbarAssignableId::SuperSmoothie);
        assert!(assigned.ok);
        assert_eq!(
            get_hotbar_slots(cat, &assigned.state)[9],
            HotbarAssignableId::SuperSmoothie
        );
        let swapped = swap_hotbar_slots(cat, &assigned.state, 0, 9);
        assert!(swapped.ok);
        assert_eq!(
            get_hotbar_slots(cat, &swapped.state)[0],
            HotbarAssignableId::SuperSmoothie
        );
        assert_eq!(
            get_hotbar_slots(cat, &swapped.state)[9],
            HotbarAssignableId::Sprinkler
        );
    }

    #[test]
    fn active_items_vs_resources_split_and_hotbar_filtering() {
        let cat = global_catalog().expect("load catalog");
        let mut rng = ChaCha8Rng::seed_from_u64(11);
        let mut s = make_initial_test_state();

        let forbidden = [
            HotbarAssignableId::Treat,
            HotbarAssignableId::Strawberry,
            HotbarAssignableId::Blueberry,
            HotbarAssignableId::Pineapple,
            HotbarAssignableId::SunflowerSeed,
        ];
        for f in forbidden {
            assert!(!cat.equipment.hotbar_assignable_items.contains(&f));
            assert!(!cat.equipment.default_hotbar_slots.contains(&f));
            assert!(!assign_hotbar_slot(cat, &s, 1, f).ok);
        }

        // Legacy saves with food/treats on hotbar are sanitized back to active items
        s.hotbar_slots = Some(vec![
            HotbarAssignableId::Sprinkler,
            HotbarAssignableId::Treat,
            HotbarAssignableId::Strawberry,
        ]);
        let sanitized = get_hotbar_slots(cat, &s);
        assert_eq!(sanitized.len(), 10);
        for slot in &sanitized {
            assert!(!forbidden.contains(slot));
        }

        for &id in &ACTIVE_USABLE_ITEMS {
            assert!(is_item_active_usable(id));
            assert!(!is_item_resource(id));
            assert!(item_id_to_hotbar_assignable(id).is_some());
        }
        for &id in &RESOURCE_ITEMS {
            assert!(is_item_resource(id));
            assert!(!is_item_active_usable(id));
            assert!(item_id_to_hotbar_assignable(id).is_none());
        }

        // Stinger can be activated directly via use_boost_item (drag-and-drop activation)
        let stinger_res = use_boost_item(cat, &s, ItemId::Stinger, &UseBoostOptions::default(), &mut rng);
        assert!(stinger_res.ok);
        assert_eq!(stinger_res.buff_id, Some(BuffId::StingerAttack));
    }
}

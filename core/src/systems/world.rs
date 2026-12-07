//! Система полей мира, ворот по количеству пчёл, телепорта и горных зон (`src/game/systems/world.ts`).

use crate::catalog::GameCatalog;
use crate::error::{CoreError, CoreResult};
use crate::types::{
    FieldDef, FieldId, FlowerSpecialType, GameSaveState, MountainZoneTierDef, PollenColor,
};

#[derive(Debug, Clone, PartialEq)]
pub struct DiscoverFieldResult {
    pub state: GameSaveState,
    pub first_time: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TeleportFailReason {
    Unknown,
    NeedBees,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CanTeleportToFieldResult<'a> {
    pub ok: bool,
    pub reason: Option<TeleportFailReason>,
    pub required_bees: u32,
    pub field: Option<&'a FieldDef>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MountainZoneFieldEntry<'a> {
    pub field: &'a FieldDef,
    pub unlocked: bool,
    pub discovered: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MountainZoneTierSummary<'a> {
    pub tier: &'a MountainZoneTierDef,
    pub unlocked: bool,
    pub fields: Vec<MountainZoneFieldEntry<'a>>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MapRectPct {
    pub left_pct: f32,
    pub top_pct: f32,
    pub width_pct: f32,
    pub height_pct: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MapFieldPin<'a> {
    pub field: &'a FieldDef,
    pub rect: MapRectPct,
    pub unlocked: bool,
    pub discovered: bool,
    pub is_current: bool,
    pub boost_mult: Option<f64>,
    pub base_layers: u32,
    pub richness_mult: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MountainMapLayout<'a> {
    pub hive_plaza: MapRectPct,
    pub roads: Vec<MapRectPct>,
    pub fields: Vec<MapFieldPin<'a>>,
}

/// Возвращает описание поля по ID (или первое поле каталога как fallback, 1:1 `getField`).
pub fn get_field<'a>(catalog: &'a GameCatalog, field_id: FieldId) -> CoreResult<&'a FieldDef> {
    catalog
        .world
        .fields
        .iter()
        .find(|f| f.id == field_id)
        .or_else(|| catalog.world.fields.first())
        .ok_or_else(|| CoreError::InvalidState("catalog.world.fields is empty".into()))
}

/// Возвращает текущее активное поле игрока (1:1 `getCurrentField`).
pub fn get_current_field<'a>(
    catalog: &'a GameCatalog,
    state: &GameSaveState,
) -> CoreResult<&'a FieldDef> {
    get_field(catalog, state.field_id)
}

/// Возвращает поле, внутри прямоугольных границ которого находится точка `(wx, wy)` (1:1 `getFieldAt`).
pub fn get_field_at<'a>(catalog: &'a GameCatalog, wx: f64, wy: f64) -> Option<&'a FieldDef> {
    catalog
        .world
        .fields
        .iter()
        .find(|f| (wx - f.cx).abs() <= f.half_w && (wy - f.cy).abs() <= f.half_h)
}

/// Возвращает ближайшее к точке `(wx, wy)` поле по евклидову расстоянию до центра (1:1 `getNearestField`).
pub fn get_nearest_field<'a>(
    catalog: &'a GameCatalog,
    wx: f64,
    wy: f64,
) -> CoreResult<&'a FieldDef> {
    let mut iter = catalog.world.fields.iter();
    let mut best = iter
        .next()
        .ok_or_else(|| CoreError::InvalidState("catalog.world.fields is empty".into()))?;
    let mut best_dist_sq = f64::INFINITY;
    for f in std::iter::once(best).chain(iter) {
        let dx = wx - f.cx;
        let dy = wy - f.cy;
        let d2 = dx * dx + dy * dy;
        if d2 < best_dist_sq {
            best_dist_sq = d2;
            best = f;
        }
    }
    Ok(best)
}

/// Проверяет, открыты ли ворота по количеству пчёл в улье (1:1 `isFieldGateOpen`).
pub fn is_field_gate_open(state: &GameSaveState, required_bees: u32) -> bool {
    state.bees.len() >= required_bees as usize
}

/// Проверяет, открыто ли указанное поле (1:1 `isFieldUnlocked`).
pub fn is_field_unlocked(state: &GameSaveState, field: &FieldDef) -> bool {
    is_field_gate_open(state, field.required_bees)
}

/// Возвращает список всех открытых полей в порядке каталога (1:1 `getUnlockedFields`).
pub fn get_unlocked_fields<'a>(catalog: &'a GameCatalog, state: &GameSaveState) -> Vec<&'a FieldDef> {
    catalog
        .world
        .fields
        .iter()
        .filter(|f| is_field_gate_open(state, f.required_bees))
        .collect()
}

/// Помечает все открытые поля как просмотренные в `seen_fields` (1:1 `markAllUnlockedFieldsSeen`).
pub fn mark_all_unlocked_fields_seen(
    catalog: &GameCatalog,
    state: &GameSaveState,
) -> GameSaveState {
    let missing: Vec<FieldId> = get_unlocked_fields(catalog, state)
        .into_iter()
        .map(|f| f.id)
        .filter(|id| !state.seen_fields.contains(id))
        .collect();
    if missing.is_empty() {
        return state.clone();
    }
    let mut next = state.clone();
    next.seen_fields.extend(missing);
    next
}

/// Обновляет текущее поле, `discovered_fields` и `seen_fields` при входе на поле (1:1 `discoverField`).
pub fn discover_field(state: &GameSaveState, field_id: FieldId) -> DiscoverFieldResult {
    let first_time = !state.discovered_fields.contains(&field_id);
    let already_seen = state.seen_fields.contains(&field_id);
    if state.field_id == field_id && !first_time && already_seen {
        return DiscoverFieldResult {
            state: state.clone(),
            first_time: false,
        };
    }
    let mut next = state.clone();
    next.field_id = field_id;
    if first_time {
        next.discovered_fields.push(field_id);
    }
    if !already_seen {
        next.seen_fields.push(field_id);
    }
    DiscoverFieldResult {
        state: next,
        first_time,
    }
}

/// Выбирает цвет пыльцы цветка по весам поля и случайному числу `rng_sample` in `[0, 1)` (1:1 `pickFlowerPollenColor`).
pub fn pick_flower_pollen_color(field: &FieldDef, rng_sample: f64) -> PollenColor {
    let white = field.color_weights.white;
    let blue = field.color_weights.blue;
    let red = field.color_weights.red;
    let total = white + blue + red;
    if total <= 0.0 {
        return PollenColor::White;
    }
    let r = rng_sample * total;
    if r < white {
        return PollenColor::White;
    }
    if r < white + blue {
        return PollenColor::Blue;
    }
    PollenColor::Red
}

/// Выбирает особый тип цветка по случайному числу `rng_sample` in `[0, 1)` и множителю золотых цветов поля (1:1 `sampleFlowerSpecialType`).
pub fn sample_flower_special_type(rng_sample: f64, field_golden_mult: f64) -> FlowerSpecialType {
    let golden_chance = (0.018 * field_golden_mult).min(0.14);
    let rich_chance = 0.07;

    if rng_sample < golden_chance {
        return FlowerSpecialType::Golden;
    }
    if rng_sample < golden_chance + rich_chance {
        return FlowerSpecialType::Rich;
    }
    FlowerSpecialType::Normal
}

/// Возвращает базовое количество слоёв цветков на поле по порогу пчёл (`0 -> 1`, `5 -> 2`, `10/15 -> 3`, `25 -> 4`, `35 -> 5`).
pub fn get_field_base_flower_layers(field: &FieldDef) -> u32 {
    if field.required_bees >= 35 {
        5
    } else if field.required_bees >= 25 {
        4
    } else if field.required_bees >= 10 {
        3
    } else if field.required_bees >= 5 {
        2
    } else {
        1
    }
}

/// Возвращает множитель богатства/ёмкости цветка на поле за счёт его базовой многослойности.
pub fn get_field_flower_richness_mult(field: &FieldDef) -> f64 {
    let base_layers = get_field_base_flower_layers(field);
    1.0 + 0.35 * ((base_layers.saturating_sub(1)) as f64)
}

/// Проверяет возможность телепорта на поле (1:1 `canTeleportToField`).
pub fn can_teleport_to_field<'a>(
    catalog: &'a GameCatalog,
    state: &GameSaveState,
    field_id: FieldId,
) -> CanTeleportToFieldResult<'a> {
    let Some(field) = catalog.field_by_id.get(&field_id) else {
        return CanTeleportToFieldResult {
            ok: false,
            reason: Some(TeleportFailReason::Unknown),
            required_bees: 0,
            field: None,
        };
    };
    if !is_field_gate_open(state, field.required_bees) {
        return CanTeleportToFieldResult {
            ok: false,
            reason: Some(TeleportFailReason::NeedBees),
            required_bees: field.required_bees,
            field: Some(field),
        };
    }
    CanTeleportToFieldResult {
        ok: true,
        reason: None,
        required_bees: field.required_bees,
        field: Some(field),
    }
}

/// Строит сводку по всем ярусам горной карты (1:1 `getMountainZoneSummary`).
pub fn get_mountain_zone_summary<'a>(
    catalog: &'a GameCatalog,
    state: &GameSaveState,
) -> Vec<MountainZoneTierSummary<'a>> {
    catalog
        .world
        .mountain_zone_tiers
        .iter()
        .map(|tier| {
            let tier_unlocked = is_field_gate_open(state, tier.tier_bees);
            let fields = tier
                .field_ids
                .iter()
                .filter_map(|fid| catalog.field_by_id.get(fid))
                .map(|field| MountainZoneFieldEntry {
                    field,
                    unlocked: is_field_gate_open(state, field.required_bees),
                    discovered: state.discovered_fields.contains(&field.id),
                })
                .collect();
            MountainZoneTierSummary {
                tier,
                unlocked: tier_unlocked,
                fields,
            }
        })
        .collect()
}

/// Строит нормализованную 2D-схему горной карты (0..100%) для всех 17 полей, дорог и площади улья.
pub fn compute_mountain_map_layout<'a>(
    catalog: &'a GameCatalog,
    state: &GameSaveState,
    current_field_id: Option<FieldId>,
) -> MountainMapLayout<'a> {
    let plaza = &catalog.constants.hive_plaza;
    let mut min_x = plaza.cx - plaza.half_w;
    let mut max_x = plaza.cx + plaza.half_w;
    let mut min_y = plaza.cy - plaza.half_h;
    let mut max_y = plaza.cy + plaza.half_h;

    for f in &catalog.world.fields {
        min_x = min_x.min(f.cx - f.half_w);
        max_x = max_x.max(f.cx + f.half_w);
        min_y = min_y.min(f.cy - f.half_h);
        max_y = max_y.max(f.cy + f.half_h);
    }

    let pad = 260.0;
    min_x -= pad;
    max_x += pad;
    min_y -= pad;
    max_y += pad;
    let span_x = (max_x - min_x).max(1.0);
    let span_y = (max_y - min_y).max(1.0);

    let to_pct = |x1: f64, y1: f64, x2: f64, y2: f64, min_w: f32, min_h: f32| -> MapRectPct {
        let lx = x1.min(x2);
        let rx = x1.max(x2);
        let ty = y1.min(y2);
        let by = y1.max(y2);
        let w = (((rx - lx) / span_x) * 100.0) as f32;
        let h = (((by - ty) / span_y) * 100.0) as f32;
        MapRectPct {
            left_pct: ((((lx - min_x) / span_x) * 100.0) as f32).clamp(0.0, 100.0 - min_w),
            top_pct: ((((ty - min_y) / span_y) * 100.0) as f32).clamp(0.0, 100.0 - min_h),
            width_pct: w.max(min_w),
            height_pct: h.max(min_h),
        }
    };

    let hive_plaza = to_pct(
        plaza.cx - plaza.half_w,
        plaza.cy - plaza.half_h,
        plaza.cx + plaza.half_w,
        plaza.cy + plaza.half_h,
        6.5,
        5.5,
    );

    let roads = catalog
        .road_segments
        .iter()
        .map(|seg| to_pct(seg.x1, seg.y1, seg.x2, seg.y2, 0.7, 0.7))
        .collect();

    let boost_mult_val = state
        .field_booster_mult
        .unwrap_or(catalog.constants.field_boost_default_mult)
        .max(1.0);

    let fields = catalog
        .world
        .fields
        .iter()
        .map(|field| {
            let is_boosted = state.field_booster_field_id == Some(field.id)
                || state.field_booster_extra_field_id == Some(field.id);
            MapFieldPin {
                field,
                rect: to_pct(
                    field.cx - field.half_w,
                    field.cy - field.half_h,
                    field.cx + field.half_w,
                    field.cy + field.half_h,
                    7.5,
                    6.5,
                ),
                unlocked: is_field_unlocked(state, field),
                discovered: state.discovered_fields.contains(&field.id),
                is_current: current_field_id == Some(field.id),
                boost_mult: is_boosted.then_some(boost_mult_val),
                base_layers: get_field_base_flower_layers(field),
                richness_mult: get_field_flower_richness_mult(field),
            }
        })
        .collect();

    MountainMapLayout {
        hive_plaza,
        roads,
        fields,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::global_catalog;
    use crate::types::{
        BackpackId, BeeSpeciesId, DominantColor, GameStats, OwnedBee, PollenByColor, ToolId,
    };
    use std::collections::BTreeMap;

    fn make_test_save_state(bee_count: usize) -> GameSaveState {
        let bees = (0..bee_count)
            .map(|idx| OwnedBee {
                uid: format!("b-{idx}"),
                species_id: BeeSpeciesId::Basic,
                level: 1,
                xp: Some(0.0),
                hive_slot: Some(idx as u32),
                gifted: None,
            })
            .collect();

        GameSaveState {
            save_version: 10,
            last_saved_at_ms: Some(0),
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
            hive_slots: bee_count.max(1) as u32,
            treats: 5,
            star_treats: 0,
            egg_inventory: BTreeMap::new(),
            items: BTreeMap::new(),
            inventory: BTreeMap::new(),
            bees,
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
    fn world_fields_colors_and_lookup_by_coordinates() {
        // Из `src/game/logic.test.ts` L593-614
        let cat = global_catalog().expect("load embedded catalog");

        assert_eq!(
            get_field(cat, FieldId::Mushroom).expect("mushroom").dominant_color,
            DominantColor::Red
        );
        assert_eq!(
            get_field(cat, FieldId::Strawberry).expect("strawberry").dominant_color,
            DominantColor::Red
        );
        assert_eq!(
            get_field(cat, FieldId::Rose).expect("rose").dominant_color,
            DominantColor::Red
        );
        let pepper = get_field(cat, FieldId::Pepper).expect("pepper");
        assert_eq!(pepper.dominant_color, DominantColor::Red);
        assert_eq!(pepper.required_bees, 35);

        assert_eq!(
            get_field(cat, FieldId::BlueFlower).expect("blue_flower").dominant_color,
            DominantColor::Blue
        );
        assert_eq!(
            get_field(cat, FieldId::Bamboo).expect("bamboo").dominant_color,
            DominantColor::Blue
        );
        assert_eq!(
            get_field(cat, FieldId::Dandelion).expect("dandelion").dominant_color,
            DominantColor::White
        );
        assert_eq!(
            get_field(cat, FieldId::Sunflower).expect("sunflower").dominant_color,
            DominantColor::White
        );
        let spider = get_field(cat, FieldId::Spider).expect("spider");
        assert_eq!(spider.dominant_color, DominantColor::White);
        assert_eq!(pick_flower_pollen_color(spider, 0.7), PollenColor::White);
        assert_eq!(
            get_field(cat, FieldId::Pineapple).expect("pineapple").dominant_color,
            DominantColor::White
        );
        let coconut = get_field(cat, FieldId::Coconut).expect("coconut");
        assert_eq!(coconut.dominant_color, DominantColor::White);
        assert_eq!(coconut.required_bees, 25);

        assert_eq!(
            get_field(cat, FieldId::Clover).expect("clover").dominant_color,
            DominantColor::Mixed
        );
        let cactus = get_field(cat, FieldId::Cactus).expect("cactus");
        assert_eq!(cactus.dominant_color, DominantColor::Mixed);
        assert_eq!(cactus.required_bees, 15);

        assert_eq!(get_field_at(cat, 0.0, 950.0).map(|f| f.id), Some(FieldId::Dandelion));
        assert_eq!(get_field_at(cat, -2025.0, -3300.0).map(|f| f.id), Some(FieldId::Cactus));
        assert_eq!(get_field_at(cat, -3150.0, 3450.0).map(|f| f.id), Some(FieldId::Coconut));
        assert_eq!(get_field_at(cat, 1900.0, -3875.0).map(|f| f.id), Some(FieldId::Pepper));
    }

    #[test]
    fn field_gates_check_hive_bee_count_against_bss_thresholds() {
        // Из `src/game/logic.test.ts` L630-661
        let cat = global_catalog().expect("load embedded catalog");
        assert_eq!(cat.constants.field_gates, vec![5, 10, 15, 25, 35]);

        let s1 = make_test_save_state(1);
        assert!(is_field_unlocked(&s1, get_field(cat, FieldId::Dandelion).expect("dandelion")));
        assert!(!is_field_unlocked(&s1, get_field(cat, FieldId::Spider).expect("spider")));
        assert!(!is_field_gate_open(&s1, 5));

        let mut s5 = make_test_save_state(5);
        s5.hive_slots = 5;
        assert!(is_field_unlocked(&s5, get_field(cat, FieldId::Spider).expect("spider")));
        assert!(!is_field_unlocked(&s5, get_field(cat, FieldId::Pineapple).expect("pineapple")));
        let seen = mark_all_unlocked_fields_seen(cat, &s5);
        assert!(seen.seen_fields.contains(&FieldId::Spider));

        let mut s35 = make_test_save_state(35);
        s35.hive_slots = 35;
        assert!(is_field_unlocked(
            &s35,
            get_field(cat, FieldId::MountainTop).expect("mountain_top")
        ));
    }

    #[test]
    fn field_discovery_and_special_flowers_behave_consistently() {
        // Из `src/game/logic.test.ts` L663-679 (часть discovery/flowers; синергии — в SYS-BEES-2)
        let s = make_test_save_state(1);
        let disc = discover_field(&s, FieldId::Clover);
        assert!(disc.first_time);
        assert_eq!(disc.state.field_id, FieldId::Clover);
        assert!(disc.state.discovered_fields.contains(&FieldId::Clover));
        assert!(disc.state.seen_fields.contains(&FieldId::Clover));

        assert_eq!(sample_flower_special_type(0.005, 1.0), FlowerSpecialType::Golden);
        assert_eq!(sample_flower_special_type(0.05, 1.0), FlowerSpecialType::Rich);
        assert_eq!(sample_flower_special_type(0.95, 1.0), FlowerSpecialType::Normal);
    }

    #[test]
    fn step_2_mountain_map_gates_field_teleport_and_zone_tiers() {
        // Из `src/game/logic.test.ts` L2628-2670
        let cat = global_catalog().expect("load embedded catalog");
        let mut tier_field_ids = Vec::new();
        for tier in &cat.world.mountain_zone_tiers {
            for &fid in &tier.field_ids {
                tier_field_ids.push(fid);
                assert_eq!(cat.field(fid).expect("field").required_bees, tier.tier_bees);
            }
        }
        assert_eq!(tier_field_ids.len(), cat.world.fields.len());
        let unique: std::collections::BTreeSet<_> = tier_field_ids.iter().copied().collect();
        assert_eq!(unique.len(), cat.world.fields.len());

        let base = make_test_save_state(1);
        assert!(can_teleport_to_field(cat, &base, FieldId::Dandelion).ok);
        let top_res = can_teleport_to_field(cat, &base, FieldId::MountainTop);
        assert!(!top_res.ok);
        assert_eq!(top_res.reason, Some(TeleportFailReason::NeedBees));
        assert_eq!(top_res.required_bees, 35);

        let five_bees = make_test_save_state(5);
        assert!(can_teleport_to_field(cat, &five_bees, FieldId::Spider).ok);
        assert!(!can_teleport_to_field(cat, &five_bees, FieldId::Stump).ok);

        let thirty_five_bees = make_test_save_state(35);
        assert!(can_teleport_to_field(cat, &thirty_five_bees, FieldId::MountainTop).ok);

        let summary5 = get_mountain_zone_summary(cat, &five_bees);
        assert_eq!(summary5.len(), 6);
        assert!(summary5[0].unlocked);
        assert!(summary5[1].unlocked);
        assert!(!summary5[2].unlocked);
        assert_eq!(summary5[5].tier.tier_bees, 35);
    }

    #[test]
    fn higher_gate_fields_provide_more_base_flower_layers_and_richness() {
        let cat = global_catalog().expect("load embedded catalog");
        let dandelion = get_field(cat, FieldId::Dandelion).expect("dandelion");
        let bamboo = get_field(cat, FieldId::Bamboo).expect("bamboo");
        let pineapple = get_field(cat, FieldId::Pineapple).expect("pineapple");
        let rose = get_field(cat, FieldId::Rose).expect("rose");
        let pepper = get_field(cat, FieldId::Pepper).expect("pepper");

        assert_eq!(get_field_base_flower_layers(dandelion), 1);
        assert_eq!(get_field_base_flower_layers(bamboo), 2);
        assert_eq!(get_field_base_flower_layers(pineapple), 3);
        assert_eq!(get_field_base_flower_layers(rose), 4);
        assert_eq!(get_field_base_flower_layers(pepper), 5);
        assert!(get_field_flower_richness_mult(pepper) > get_field_flower_richness_mult(bamboo));
        assert_eq!(get_field_flower_richness_mult(dandelion), 1.0);
    }

    #[test]
    fn mountain_map_layout_normalizes_all_fields_hive_and_roads() {
        let cat = global_catalog().expect("load embedded catalog");
        let mut s = make_test_save_state(5);
        s.field_booster_field_id = Some(FieldId::Spider);
        s.field_booster_mult = Some(2.0);
        let layout = compute_mountain_map_layout(cat, &s, Some(FieldId::Dandelion));
        assert_eq!(layout.fields.len(), cat.world.fields.len());
        assert_eq!(layout.roads.len(), cat.roads.road_segments.len());
        assert!(layout.hive_plaza.left_pct > 20.0 && layout.hive_plaza.left_pct < 80.0);
        assert!(layout.hive_plaza.top_pct > 20.0 && layout.hive_plaza.top_pct < 80.0);

        let top = layout
            .fields
            .iter()
            .find(|p| p.field.id == FieldId::MountainTop)
            .expect("mountain_top");
        let coconut = layout
            .fields
            .iter()
            .find(|p| p.field.id == FieldId::Coconut)
            .expect("coconut");
        let spider = layout
            .fields
            .iter()
            .find(|p| p.field.id == FieldId::Spider)
            .expect("spider");
        let dandelion = layout
            .fields
            .iter()
            .find(|p| p.field.id == FieldId::Dandelion)
            .expect("dandelion");

        assert!(top.rect.top_pct < coconut.rect.top_pct);
        assert!(dandelion.is_current);
        assert!(!top.unlocked);
        assert!(spider.unlocked);
        assert_eq!(spider.boost_mult, Some(2.0));
        for pin in &layout.fields {
            assert!(pin.rect.left_pct >= 0.0 && pin.rect.left_pct + pin.rect.width_pct <= 100.5);
            assert!(pin.rect.top_pct >= 0.0 && pin.rect.top_pct + pin.rect.height_pct <= 100.5);
        }
    }
}

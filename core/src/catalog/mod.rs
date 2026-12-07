//! Каталоги данных «Рой и Мёд» (`core/data/catalog/*.json`) + чистые функции каталогов.

pub mod loader;
pub mod models;

pub use loader::{
    get_moon_amulet_honey_cost, get_sticker_def_ticket_price, get_sticker_ticket_price,
    global_catalog, GameCatalog,
};
pub use models::*;

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
    use std::f64::consts::PI;

    use super::*;
    use crate::types::{
        AbilityKind, AmuletKind, BeeSpeciesId, DominantColor, MobKind, RarityTier, StickerId,
        ToolId, ToolZoneShape,
    };

    #[test]
    fn catalog_includes_18_regular_bee_species_across_5_rarities_plus_event_bees() {
        let cat = global_catalog().expect("load catalog");
        assert_eq!(cat.regular_bee_species_list.len(), 18);

        let mut rarities: Vec<RarityTier> = cat
            .regular_bee_species_list
            .iter()
            .map(|b| b.rarity)
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        rarities.sort();
        assert_eq!(
            rarities,
            vec![
                RarityTier::Common,
                RarityTier::Rare,
                RarityTier::Epic,
                RarityTier::Legendary,
                RarityTier::Mythic,
            ]
        );
        assert!(cat
            .bees
            .bee_species_list
            .iter()
            .any(|b| b.rarity == RarityTier::Event));

        for required_id in [
            BeeSpeciesId::Basic,
            BeeSpeciesId::Bomber,
            BeeSpeciesId::Brave,
            BeeSpeciesId::Bumble,
            BeeSpeciesId::Cool,
            BeeSpeciesId::Hasty,
            BeeSpeciesId::Looker,
            BeeSpeciesId::Rad,
            BeeSpeciesId::Rascal,
            BeeSpeciesId::Stubborn,
            BeeSpeciesId::Bubble,
        ] {
            assert!(
                cat.bee_species.contains_key(&required_id),
                "missing species {required_id:?}"
            );
        }
    }

    #[test]
    fn world_contains_all_17_bss_fields_inside_map_without_overlaps() {
        let cat = global_catalog().expect("load catalog");
        let fields = &cat.world.fields;
        let world_half = cat.constants.world_half_size;
        assert_eq!(fields.len(), 17);

        let expected_names = [
            "Подсолнух",
            "Одуванчик",
            "Гриб",
            "Синий цветок",
            "Клевер",
            "Паук",
            "Клубника",
            "Бамбук",
            "Ананас",
            "Пень",
            "Тыква",
            "Кактус",
            "Сосновый лес",
            "Роза",
            "Кокос",
            "Вершина горы",
            "Перцовое",
        ];
        for name in expected_names {
            assert!(
                fields.iter().any(|f| f.short_name == name),
                "missing field {name}"
            );
        }

        for f in fields {
            assert!(f.cx - f.half_w >= -world_half);
            assert!(f.cx + f.half_w <= world_half);
            assert!(f.cy - f.half_h >= -world_half);
            assert!(f.cy + f.half_h <= world_half);
            assert!(f.cx.abs() + f.half_w <= world_half - 100.0);
            assert!(f.cy.abs() + f.half_h <= world_half - 100.0);
        }

        for i in 0..fields.len() {
            for j in (i + 1)..fields.len() {
                let a = &fields[i];
                let b = &fields[j];
                let overlap_x = (a.cx - b.cx).abs() < a.half_w + b.half_w;
                let overlap_y = (a.cy - b.cy).abs() < a.half_h + b.half_h;
                assert!(
                    !(overlap_x && overlap_y),
                    "fields {:?} and {:?} overlap",
                    a.id,
                    b.id
                );
            }
        }

        use crate::types::FieldId::*;
        assert_eq!(cat.field_by_id[&Mushroom].dominant_color, DominantColor::Red);
        assert_eq!(
            cat.field_by_id[&Strawberry].dominant_color,
            DominantColor::Red
        );
        assert_eq!(cat.field_by_id[&Rose].dominant_color, DominantColor::Red);
        assert_eq!(cat.field_by_id[&Pepper].dominant_color, DominantColor::Red);
        assert_eq!(cat.field_by_id[&Pepper].required_bees, 35);
        assert_eq!(
            cat.field_by_id[&BlueFlower].dominant_color,
            DominantColor::Blue
        );
        assert_eq!(cat.field_by_id[&Bamboo].dominant_color, DominantColor::Blue);
        assert_eq!(
            cat.field_by_id[&Dandelion].dominant_color,
            DominantColor::White
        );
        assert_eq!(
            cat.field_by_id[&Sunflower].dominant_color,
            DominantColor::White
        );
        assert_eq!(cat.field_by_id[&Spider].dominant_color, DominantColor::White);
        assert_eq!(
            cat.field_by_id[&Pineapple].dominant_color,
            DominantColor::White
        );
        assert_eq!(
            cat.field_by_id[&Coconut].dominant_color,
            DominantColor::White
        );
        assert_eq!(cat.field_by_id[&Coconut].required_bees, 25);
        assert_eq!(cat.field_by_id[&Clover].dominant_color, DominantColor::Mixed);
        assert_eq!(cat.field_by_id[&Cactus].dominant_color, DominantColor::Mixed);
        assert_eq!(cat.field_by_id[&Cactus].required_bees, 15);
    }

    #[test]
    fn phase_1_catalog_covers_9_mobs_7_bosses_and_valid_field_mob_spawns() {
        let cat = global_catalog().expect("load catalog");
        assert_eq!(cat.entities.mobs.len(), 9);
        for kind in [MobKind::Ant, MobKind::CaveMonster, MobKind::MiniCrab] {
            assert!(cat.entities.mobs.contains_key(&kind));
        }
        for sp in &cat.entities.field_mob_spawns {
            assert!(cat.field_by_id.contains_key(&sp.field_id));
            assert!(cat.entities.mobs.contains_key(&sp.kind));
        }

        assert_eq!(cat.entities.bosses.len(), 5);
        use crate::types::BossKind::*;
        for kind in [
            KingBeetle,
            TunnelGolem,
            StumpSnail,
            CoconutCrab,
            MondoChick,
        ] {
            assert!(cat.boss_by_id.contains_key(&kind));
        }
        assert_eq!(cat.boss_by_id[&CoconutCrab].required_bees, Some(25));
        assert_eq!(cat.boss_by_id[&MondoChick].required_bees, Some(35));
    }

    #[test]
    fn phase_2_catalog_covers_12_blender_recipes() {
        let cat = global_catalog().expect("load catalog");
        assert_eq!(cat.crafting.blender_recipes.len(), 12);
    }

    #[test]
    fn phase_5_and_6_catalogs_counts_and_digital_bee() {
        let cat = global_catalog().expect("load catalog");
        assert_eq!(cat.equipment.tools.len(), 16);
        assert_eq!(cat.equipment.backpacks.len(), 10);
        assert_eq!(cat.equipment.guards.len(), 12);
        assert_eq!(cat.equipment.equipment_sets.len(), 5);
        assert_eq!(
            cat.tool_by_id[&ToolId::Pulsar].shape,
            ToolZoneShape::PulseRing
        );

        assert_eq!(cat.robo.robo_upgrades.len(), 12);
        assert_eq!(cat.robo.robo_mobs.len(), 4);
        assert_eq!(cat.robo.robo_drive_offers.len(), 4);
        assert_eq!(cat.amulets.cog_amulet_tiers.len(), 5);
        assert!(cat.amulets.amulet_kinds.contains(&AmuletKind::Cog));
        assert_eq!(cat.stickers.stickers.len(), 22);
        assert_eq!(
            cat.bee_species[&BeeSpeciesId::Digital].rarity,
            RarityTier::Event
        );
        assert!(cat.bee_species[&BeeSpeciesId::Digital]
            .token_pool
            .contains(&AbilityKind::MindHack));
    }

    #[test]
    fn mob_loot_sticker_pools_attack_style_and_tool_layer_break() {
        let cat = global_catalog().expect("load catalog");
        for mob in cat.entities.mobs.values() {
            assert!(mob.attack_style.is_some());
            assert!(mob.loot_table.as_ref().is_some_and(|l| !l.is_empty()));
            assert!(mob.sticker_chance.unwrap_or(0.0) > 0.0);
            let pool = mob.sticker_pool.as_ref().expect("sticker pool");
            assert!(!pool.is_empty());
            for sid in pool {
                assert!(cat.sticker_by_id.contains_key(sid));
            }
        }
        for boss in &cat.entities.bosses {
            assert!(boss.attack_style.is_some());
        }
        for tool in &cat.equipment.tools {
            assert!(tool.layer_break.is_some_and(|lb| lb >= 1));
        }
        assert!(
            cat.equipment
                .tools
                .last()
                .and_then(|t| t.layer_break)
                .unwrap_or(0)
                >= 2
        );
    }

    #[test]
    fn c1_c2_balance_and_d3_e1_j1_j2_world_and_blender_bounds() {
        let cat = global_catalog().expect("load catalog");
        let c = &cat.constants;

        assert!((255.0..=285.0).contains(&c.player_base_speed));
        assert_eq!(c.player_swing_yield_mult, 0.7);
        assert!((250.0..=340.0).contains(&c.bee_base_speed));
        assert_eq!(c.bee_convert_speed_mult, 0.5);
        assert!(c.bee_base_attack_cooldown >= 1.5);

        assert!((c.blender_station_pos.x - c.hive_plaza.cx).abs() <= c.hive_plaza.half_w - 40.0);
        assert!((c.blender_station_pos.y - c.hive_plaza.cy).abs() <= c.hive_plaza.half_h - 40.0);
        let dist_from_pad = (c.blender_station_pos.x - c.hive_plaza.pad_x)
            .hypot(c.blender_station_pos.y - c.hive_plaza.pad_y);
        assert!(dist_from_pad >= 140.0);

        assert!((c.robo_station_pos.x - c.hive_plaza.cx).abs() <= c.hive_plaza.half_w - 40.0);
        assert!((c.robo_station_pos.y - c.hive_plaza.cy).abs() <= c.hive_plaza.half_h - 40.0);
        let robo_dist_from_pad = (c.robo_station_pos.x - c.hive_plaza.pad_x)
            .hypot(c.robo_station_pos.y - c.hive_plaza.pad_y);
        assert!(robo_dist_from_pad >= 140.0);

        assert_eq!(c.world_half_size, 5400.0);
        assert_eq!(c.hive_plaza.cx, 0.0);
        assert_eq!(c.hive_plaza.cy, -120.0);

        for boss in &cat.entities.bosses {
            assert!(boss.x.abs() <= c.world_half_size - 100.0);
            assert!(boss.y.abs() <= c.world_half_size - 100.0);
        }

        for r in &cat.road_segments {
            let w = r.x2 - r.x1;
            let h = r.y2 - r.y1;
            assert!(w > 0.0 && h > 0.0);
            assert!(w.min(h) <= 112.0);
            assert!(r.x1 >= -c.world_half_size + 80.0 && r.x2 <= c.world_half_size - 80.0);
            assert!(r.y1 >= -c.world_half_size + 80.0 && r.y2 <= c.world_half_size - 80.0);
            for f in &cat.world.fields {
                let ix = r.x2.min(f.cx + f.half_w) - r.x1.max(f.cx - f.half_w);
                let iy = r.y2.min(f.cy + f.half_h) - r.y1.max(f.cy - f.half_h);
                if ix > 0.0 && iy > 0.0 {
                    assert!(ix.min(iy) <= 20.0);
                }
            }
        }

        let mtn = &cat.field_by_id[&crate::types::FieldId::MountainTop];
        assert_eq!(mtn.half_w, 1080.0);
        assert_eq!(mtn.half_h, 740.0);
        assert_eq!(mtn.cy + mtn.half_h, -3585.0);
        assert!(mtn.cy - mtn.half_h >= -c.world_half_size + 100.0);
        let mondo = &cat.boss_by_id[&crate::types::BossKind::MondoChick];
        assert!((mondo.x - mtn.cx).abs() <= mtn.half_w);
        assert!((mondo.y - mtn.cy).abs() <= mtn.half_h);

        let mtn_mobs: Vec<_> = cat
            .entities
            .field_mob_spawns
            .iter()
            .filter(|m| m.field_id == crate::types::FieldId::MountainTop)
            .collect();
        assert!((4..=5).contains(&mtn_mobs.len()));
        let kinds: BTreeSet<_> = mtn_mobs.iter().map(|m| m.kind).collect();
        assert!(kinds.contains(&MobKind::Mantis));
        assert!(kinds.contains(&MobKind::Scorpion));
        assert!(kinds.contains(&MobKind::Werewolf));
        let y_buckets: BTreeSet<i32> = mtn_mobs
            .iter()
            .map(|m| {
                if m.offset_y > 0.0 {
                    1
                } else if m.offset_y < 0.0 {
                    -1
                } else {
                    0
                }
            })
            .collect();
        assert!(y_buckets.len() >= 2);
        for mob in mtn_mobs {
            assert!(mob.offset_x.abs() < mtn.half_w);
            assert!(mob.offset_y.abs() < mtn.half_h);
        }
    }

    #[test]
    fn l2_l3_catalog_monotonicity_and_catalog_functions() {
        let cat = global_catalog().expect("load catalog");
        let c = &cat.constants;
        assert_eq!(c.base_gather_coeff, 0.32);
        assert_eq!(c.tool_coeff_per_power, 0.0025);
        assert_eq!(c.base_convert_rate, 48.0);
        assert!(
            c.bee_convert_base > 0.0
                && c.bee_convert_per_level > 0.0
                && c.bee_convert_swarm_bonus_per_bee > 0.0
        );
        assert!(c.hive_slot_base_cost > 0.0 && c.hive_slot_cost_scale > 1.0);

        let est_area = |t: &crate::types::ToolDef| -> f64 {
            if t.id == ToolId::Rake {
                return 4.0 * 26.0 * (t.range * 0.88) + 0.5 * PI * 26.0 * 26.0;
            }
            if t.id == ToolId::Clippers {
                return (60.0 + t.range * 0.22) * t.range * 0.9;
            }
            if t.id == ToolId::HoneyDipper {
                return PI * (t.range * 0.56).powi(2);
            }
            if matches!(
                t.shape,
                ToolZoneShape::MagnetCircle | ToolZoneShape::PulseRing
            ) || t.arc_deg >= 360.0
            {
                return PI * t.range * t.range * 0.84;
            }
            let arc_rad = (t.arc_deg * PI) / 180.0;
            if t.id == ToolId::Gummyballer {
                return 0.5 * t.range * t.range * arc_rad
                    + PI * (t.range * 0.45).powi(2) * 0.4;
            }
            if t.shape == ToolZoneShape::ScytheArc {
                return 0.5 * (t.range.powi(2) - (t.range * 0.34).powi(2)) * arc_rad;
            }
            if t.shape == ToolZoneShape::PetalWave {
                return 0.5 * t.range * t.range * arc_rad * 0.86;
            }
            0.5 * t.range * t.range * arc_rad
        };

        let tools = &cat.equipment.tools;
        for i in 1..tools.len() {
            let prev = &tools[i - 1];
            let curr = &tools[i];
            assert!(curr.power > prev.power);
            assert!(curr.cost >= prev.cost);
            assert!(curr.layer_break.unwrap_or(1) >= prev.layer_break.unwrap_or(1));
            if curr.cost > prev.cost {
                let prev_dps = (est_area(prev) * prev.power) / prev.cooldown;
                let curr_dps = (est_area(curr) * curr.power) / curr.cooldown;
                assert!(curr_dps > prev_dps);
            }
        }
        assert_eq!(tools[0].layer_break, Some(1));
        assert_eq!(tools[tools.len() - 1].layer_break, Some(4));

        for i in 1..cat.equipment.backpacks.len() {
            assert!(cat.equipment.backpacks[i].capacity > cat.equipment.backpacks[i - 1].capacity);
            assert!(cat.equipment.backpacks[i].cost > cat.equipment.backpacks[i - 1].cost);
        }
        for i in 1..cat.equipment.sprinklers.len() {
            assert!(cat.equipment.sprinklers[i].cost > cat.equipment.sprinklers[i - 1].cost);
            let curr_p = cat.equipment.sprinklers[i].power_per_sec
                * cat.equipment.sprinklers[i].max_placed as f64;
            let prev_p = cat.equipment.sprinklers[i - 1].power_per_sec
                * cat.equipment.sprinklers[i - 1].max_placed as f64;
            assert!(curr_p > prev_p);
        }
        for i in 1..cat.equipment.boots.len() {
            assert!(cat.equipment.boots[i].cost >= cat.equipment.boots[i - 1].cost);
            assert!(
                cat.equipment.boots[i].bonuses.speed_bonus
                    >= cat.equipment.boots[i - 1].bonuses.speed_bonus
            );
        }
        for i in 1..cat.equipment.belts.len() {
            assert!(cat.equipment.belts[i].cost >= cat.equipment.belts[i - 1].cost);
            assert!(
                cat.equipment.belts[i].bonuses.capacity_bonus
                    >= cat.equipment.belts[i - 1].bonuses.capacity_bonus
            );
            assert!(
                cat.equipment.belts[i].bonuses.convert_bonus
                    >= cat.equipment.belts[i - 1].bonuses.convert_bonus
            );
        }
        for i in 1..cat.equipment.masks.len() {
            assert!(cat.equipment.masks[i].cost >= cat.equipment.masks[i - 1].cost);
        }
        for i in 1..cat.equipment.guards.len() {
            assert!(cat.equipment.guards[i].cost >= cat.equipment.guards[i - 1].cost);
        }
        assert!(cat.equipment.guards.iter().any(|g| g.slot == GuardSlotSide::Left));
        assert!(cat.equipment.guards.iter().any(|g| g.slot == GuardSlotSide::Right));
        assert!(cat.equipment.guards.iter().any(|g| g.branch == EquipmentColorBranch::Red));
        assert!(cat.equipment.guards.iter().any(|g| g.branch == EquipmentColorBranch::Blue));
        assert!(cat.equipment.guards.iter().any(|g| g.branch == EquipmentColorBranch::White));
        for egg in &cat.bees.eggs {
            assert!(egg.base_cost > 0.0 && egg.cost_scale > 1.0);
        }

        let mut gate_tiers = vec![0_u32];
        gate_tiers.extend(c.field_gates.iter().copied());
        let mut prev_max_pollen = 0.0_f64;
        let mut prev_max_honey = 0.0_f64;
        for gate in gate_tiers {
            let in_gate: Vec<_> = cat
                .world
                .fields
                .iter()
                .filter(|f| f.required_bees == gate)
                .collect();
            assert!(!in_gate.is_empty());
            let min_p = in_gate
                .iter()
                .map(|f| f.pollen_mult)
                .fold(f64::INFINITY, f64::min);
            let max_p = in_gate
                .iter()
                .map(|f| f.pollen_mult)
                .fold(f64::NEG_INFINITY, f64::max);
            let min_h = in_gate
                .iter()
                .map(|f| f.honey_mult)
                .fold(f64::INFINITY, f64::min);
            let max_h = in_gate
                .iter()
                .map(|f| f.honey_mult)
                .fold(f64::NEG_INFINITY, f64::max);
            if gate > 0 {
                assert!(min_p > prev_max_pollen);
                assert!(min_h > prev_max_honey);
            }
            prev_max_pollen = max_p;
            prev_max_honey = max_h;
        }

        // Catalog functions
        let common_cost = get_sticker_ticket_price(cat, StickerId::SimpleSun);
        let leg_cost = get_sticker_ticket_price(cat, StickerId::DiamondCrown);
        assert_eq!(common_cost, 8.0);
        assert_eq!(leg_cost, 70.0);
        assert_eq!(get_moon_amulet_honey_cost(-2.0), 500.0);
        assert_eq!(get_moon_amulet_honey_cost(0.0), 500.0);
        assert_eq!(get_moon_amulet_honey_cost(3.0), 1400.0);
        assert_eq!(get_moon_amulet_honey_cost(15.0), 3500.0);
    }
}

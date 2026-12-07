//! Доменные типы данных «Рой и Мёд» (порт `src/game/types.ts` 1:1).

pub mod part1;
pub mod part2;
pub mod part3;

pub use part1::*;
pub use part2::*;
pub use part3::*;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn meta_milestone_id_serializes_numbers_with_underscores() {
        let cases = [
            (MetaMilestoneId::BeeCollector10, "\"bee_collector_10\""),
            (MetaMilestoneId::Hive25, "\"hive_25\""),
            (MetaMilestoneId::Hive50, "\"hive_50\""),
            (MetaMilestoneId::GiftedSwarm8, "\"gifted_swarm_8\""),
            (MetaMilestoneId::FieldExplorer10, "\"field_explorer_10\""),
            (MetaMilestoneId::FieldMaster17, "\"field_master_17\""),
            (MetaMilestoneId::BossHunter5, "\"boss_hunter_5\""),
            (MetaMilestoneId::AmuletForger4, "\"amulet_forger_4\""),
            (MetaMilestoneId::BadgeMaster15, "\"badge_master_15\""),
            (MetaMilestoneId::StickerCurator5, "\"sticker_curator_5\""),
        ];
        for (id, expected) in cases {
            let json = serde_json::to_string(&id).expect("serialize MetaMilestoneId");
            assert_eq!(json, expected);
            let back: MetaMilestoneId =
                serde_json::from_str(&json).expect("deserialize MetaMilestoneId");
            assert_eq!(back, id);
        }
    }

    #[test]
    fn untagged_union_types_roundtrip_with_ts_strings() {
        let target: AutoJellyTarget =
            serde_json::from_str("\"legendary_plus\"").expect("preset target");
        assert_eq!(target, AutoJellyTarget::Preset(AutoJellyPreset::LegendaryPlus));

        let species_target: AutoJellyTarget =
            serde_json::from_str("\"fuzzy\"").expect("species target");
        assert_eq!(species_target, AutoJellyTarget::Species(BeeSpeciesId::Fuzzy));

        let reward_curr: MemoryMatchRewardItemId =
            serde_json::from_str("\"tickets\"").expect("currency reward");
        assert_eq!(
            reward_curr,
            MemoryMatchRewardItemId::Currency(MemoryMatchCurrency::Tickets)
        );

        let reward_item: MemoryMatchRewardItemId =
            serde_json::from_str("\"super_smoothie\"").expect("item reward");
        assert_eq!(
            reward_item,
            MemoryMatchRewardItemId::Item(ItemId::SuperSmoothie)
        );

        let mob_kind: EntityInspectKind =
            serde_json::from_str("\"ladybug\"").expect("mob inspect kind");
        assert_eq!(mob_kind, EntityInspectKind::Mob(MobKind::Ladybug));

        let boss_kind: EntityInspectKind =
            serde_json::from_str("\"tunnel_golem\"").expect("boss inspect kind");
        assert_eq!(boss_kind, EntityInspectKind::Boss(BossKind::TunnelGolem));
    }

    #[test]
    fn backpack_port_o_hive_serde_matches_ts_keys() {
        let a: BackpackId = serde_json::from_str("\"port_o_hive\"").expect("port_o_hive");
        assert_eq!(a, BackpackId::PortOHive);
        let b: BackpackId =
            serde_json::from_str("\"porcelain_port_o_hive\"").expect("porcelain_port_o_hive");
        assert_eq!(b, BackpackId::PorcelainPortOHive);
    }

    #[test]
    fn app_language_defaults_and_serializes() {
        assert_eq!(AppLanguage::default(), AppLanguage::Ru);
        assert_eq!(serde_json::to_string(&AppLanguage::Ru).unwrap(), "\"ru\"");
        assert_eq!(serde_json::to_string(&AppLanguage::En).unwrap(), "\"en\"");
        assert_eq!(
            serde_json::from_str::<AppLanguage>("\"en\"").unwrap(),
            AppLanguage::En
        );
    }
}

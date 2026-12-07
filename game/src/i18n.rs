//! Вспомогательные функции двуязычной локализации (RU / EN) презентационного слоя `roymed_game`.

use roymed_core::catalog::GameCatalog;
pub use roymed_core::i18n::pick;
use roymed_core::logic::{format_num_localized, hotbar_assignable_to_item_id};
use roymed_core::types::{
    AppLanguage, AutoJellyPreset, AutoJellyTarget, BeeSpeciesId, EquipmentColorBranch,
    HotbarAssignableId, RarityTier,
};

/// Заголовок окна Bevy для активного языка.
pub fn window_title(lang: AppLanguage) -> &'static str {
    pick(lang, "Рой и Мёд — Bevy 3D", "Swarm & Honey — Bevy 3D")
}

/// Подпись кнопки переключения языка в меню паузы.
pub fn language_button_label(lang: AppLanguage) -> &'static str {
    match lang {
        AppLanguage::Ru => "Язык: Русский (RU)",
        AppLanguage::En => "Language: English (EN)",
    }
}

/// Локализованное компактное форматирование чисел для UI (без неразрывного пробела).
pub fn format_num_ui(n: f64, lang: AppLanguage) -> String {
    if n.is_nan() {
        return "NaN".to_string();
    }
    if n.is_infinite() {
        return if n.is_sign_negative() { "-Inf" } else { "Inf" }.to_string();
    }
    format_num_localized(n, lang).replace('\u{00a0}', " ")
}

/// Короткий локализованный формат таймеров и кулдаунов (с/м/ч или s/m/h).
pub fn format_cooldown_ui(sec: f64, lang: AppLanguage) -> String {
    let s = sec.max(0.0).ceil() as u64;
    if s < 60 {
        match lang {
            AppLanguage::Ru => format!("{s}с"),
            AppLanguage::En => format!("{s}s"),
        }
    } else if s < 3600 {
        let m = s / 60;
        let rem = s % 60;
        match lang {
            AppLanguage::Ru => format!("{m}м {rem}с"),
            AppLanguage::En => format!("{m}m {rem}s"),
        }
    } else {
        let h = s / 3600;
        let m = (s % 3600) / 60;
        match lang {
            AppLanguage::Ru => format!("{h}ч {m}м"),
            AppLanguage::En => format!("{h}h {m}m"),
        }
    }
}

/// Короткое имя пчелы для ячейки 5x10 (убирает суффикс « пчела» / « Bee»).
pub fn bee_cell_short_name(catalog: &GameCatalog, id: BeeSpeciesId, lang: AppLanguage) -> String {
    let full = roymed_core::i18n::bee_name(catalog, id, lang);
    match lang {
        AppLanguage::Ru => full
            .strip_suffix(" пчела")
            .unwrap_or(full)
            .to_string(),
        AppLanguage::En => full
            .strip_suffix(" Bee")
            .unwrap_or(full)
            .to_string(),
    }
}

/// Короткая метка редкости пчелы (для фильтра и плашек).
pub fn rarity_short_label(rarity: RarityTier, lang: AppLanguage) -> &'static str {
    match (rarity, lang) {
        (RarityTier::Common, AppLanguage::Ru) => "Обыч.",
        (RarityTier::Common, AppLanguage::En) => "Common",
        (RarityTier::Rare, AppLanguage::Ru) => "Редк.",
        (RarityTier::Rare, AppLanguage::En) => "Rare",
        (RarityTier::Epic, AppLanguage::Ru) => "Эпик.",
        (RarityTier::Epic, AppLanguage::En) => "Epic",
        (RarityTier::Legendary, AppLanguage::Ru) => "Лег.",
        (RarityTier::Legendary, AppLanguage::En) => "Leg",
        (RarityTier::Mythic, AppLanguage::Ru) => "Миф.",
        (RarityTier::Mythic, AppLanguage::En) => "Mythic",
        (RarityTier::Event, AppLanguage::Ru) => "Ивент",
        (RarityTier::Event, AppLanguage::En) => "Event",
    }
}

/// Название цветовой ветки экипировки.
pub fn branch_tag_label(branch: EquipmentColorBranch, lang: AppLanguage) -> &'static str {
    match (branch, lang) {
        (EquipmentColorBranch::White, AppLanguage::Ru) => "Белая",
        (EquipmentColorBranch::White, AppLanguage::En) => "White",
        (EquipmentColorBranch::Blue, AppLanguage::Ru) => "Синяя",
        (EquipmentColorBranch::Blue, AppLanguage::En) => "Blue",
        (EquipmentColorBranch::Red, AppLanguage::Ru) => "Красная",
        (EquipmentColorBranch::Red, AppLanguage::En) => "Red",
        (EquipmentColorBranch::Mixed, AppLanguage::Ru) => "Смешанная",
        (EquipmentColorBranch::Mixed, AppLanguage::En) => "Mixed",
    }
}

/// Однобуквенный тег цветовой ветки на иконках наплечников.
pub fn branch_badge_code(branch: EquipmentColorBranch, lang: AppLanguage) -> &'static str {
    match (branch, lang) {
        (EquipmentColorBranch::White, AppLanguage::Ru) => "Б",
        (EquipmentColorBranch::White, AppLanguage::En) => "W",
        (EquipmentColorBranch::Blue, AppLanguage::Ru) => "С",
        (EquipmentColorBranch::Blue, AppLanguage::En) => "B",
        (EquipmentColorBranch::Red, AppLanguage::Ru) => "К",
        (EquipmentColorBranch::Red, AppLanguage::En) => "R",
        (EquipmentColorBranch::Mixed, AppLanguage::Ru) => "М",
        (EquipmentColorBranch::Mixed, AppLanguage::En) => "M",
    }
}

/// Короткая подпись слота хотбара 1–0.
pub fn hotbar_short_label(
    catalog: &GameCatalog,
    id: HotbarAssignableId,
    lang: AppLanguage,
) -> String {
    if id == HotbarAssignableId::Sprinkler {
        return pick(lang, "Спринк", "Sprk").to_string();
    }
    if let Some(item_id) = hotbar_assignable_to_item_id(id) {
        return roymed_core::i18n::item_short_name(catalog, item_id, lang).to_string();
    }
    format!("{id:?}")
}

/// Название пресета авто-желе.
pub fn auto_jelly_preset_label(preset: AutoJellyPreset, lang: AppLanguage) -> &'static str {
    match (preset, lang) {
        (AutoJellyPreset::Gifted, AppLanguage::Ru) => "Одарённая (любая)",
        (AutoJellyPreset::Gifted, AppLanguage::En) => "Any Gifted",
        (AutoJellyPreset::EpicPlus, AppLanguage::Ru) => "Эпик+",
        (AutoJellyPreset::EpicPlus, AppLanguage::En) => "Epic+",
        (AutoJellyPreset::LegendaryPlus, AppLanguage::Ru) => "Легендарная+",
        (AutoJellyPreset::LegendaryPlus, AppLanguage::En) => "Legendary+",
        (AutoJellyPreset::GiftedLegendaryPlus, AppLanguage::Ru) => "Одар. Лег+",
        (AutoJellyPreset::GiftedLegendaryPlus, AppLanguage::En) => "Gifted Leg+",
        (AutoJellyPreset::Mythic, AppLanguage::Ru) => "Мифическая",
        (AutoJellyPreset::Mythic, AppLanguage::En) => "Mythic",
        (AutoJellyPreset::GiftedOrMythic, AppLanguage::Ru) => "Одар. или Миф.",
        (AutoJellyPreset::GiftedOrMythic, AppLanguage::En) => "Gifted or Mythic",
    }
}

/// Читаемая подпись текущей цели авто-желе.
pub fn auto_jelly_target_label(
    catalog: &GameCatalog,
    target: AutoJellyTarget,
    require_gifted: bool,
    lang: AppLanguage,
) -> String {
    match target {
        AutoJellyTarget::Preset(p) => auto_jelly_preset_label(p, lang).to_string(),
        AutoJellyTarget::Species(sid) => {
            let nm = roymed_core::i18n::bee_name(catalog, sid, lang);
            if require_gifted {
                match lang {
                    AppLanguage::Ru => format!("{nm} (Одар.)"),
                    AppLanguage::En => format!("{nm} (Gifted)"),
                }
            } else {
                nm.to_string()
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use roymed_core::global_catalog;

    fn has_cyrillic(s: &str) -> bool {
        s.chars().any(|c| ('\u{0400}'..='\u{04FF}').contains(&c))
    }

    #[test]
    fn english_ui_helpers_contain_no_cyrillic_and_cover_variants() {
        let cat = global_catalog().expect("catalog");
        assert!(!has_cyrillic(window_title(AppLanguage::En)));
        assert!(!has_cyrillic(language_button_label(AppLanguage::En)));
        assert!(!has_cyrillic(&format_cooldown_ui(125.0, AppLanguage::En)));
        assert!(!has_cyrillic(&format_num_ui(1_250_000.0, AppLanguage::En)));

        for sp_id in cat.bee_species.keys() {
            let short_en = bee_cell_short_name(cat, *sp_id, AppLanguage::En);
            assert!(!short_en.is_empty());
            assert!(!has_cyrillic(&short_en), "cyrillic in EN bee cell {sp_id:?}");
        }

        for preset in [
            AutoJellyPreset::Gifted,
            AutoJellyPreset::EpicPlus,
            AutoJellyPreset::LegendaryPlus,
            AutoJellyPreset::GiftedLegendaryPlus,
            AutoJellyPreset::Mythic,
            AutoJellyPreset::GiftedOrMythic,
        ] {
            let en = auto_jelly_preset_label(preset, AppLanguage::En);
            assert!(!has_cyrillic(en));
            assert!(!auto_jelly_preset_label(preset, AppLanguage::Ru).is_empty());
        }

        for branch in [
            EquipmentColorBranch::White,
            EquipmentColorBranch::Blue,
            EquipmentColorBranch::Red,
            EquipmentColorBranch::Mixed,
        ] {
            assert!(!has_cyrillic(branch_tag_label(branch, AppLanguage::En)));
            assert!(!has_cyrillic(branch_badge_code(branch, AppLanguage::En)));
        }

        assert_eq!(
            hotbar_short_label(cat, HotbarAssignableId::Sprinkler, AppLanguage::En),
            "Sprk"
        );
        assert_eq!(
            hotbar_short_label(cat, HotbarAssignableId::Sprinkler, AppLanguage::Ru),
            "Спринк"
        );
    }
}

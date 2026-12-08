//! Вкладка «Улей и Рой»: сетка сотов 5x10, инкубатор яиц, ивент-пчёлы, лакомства,
//! живая статистика + разбивка множителей пыльцы и полный инспектор выбранной пчелы.

use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui::UiTransform;
use bevy::ui_widgets::Button as UiButton;
use roymed_core::catalog::{GameCatalog, JellyKind};
use roymed_core::i18n::{
    bee_ability_desc, bee_ability_name, bee_color_label, bee_description, bee_gifted_bonus_desc,
    bee_name, egg_description, egg_name, event_bee_offer_hint, item_name, jelly_name, pick,
};
use roymed_core::logic::{
    build_bee_index_summary, get_bee_detailed_stats, get_bee_power_multiplier,
    get_bee_xp_for_next_level, get_egg_price, get_gifted_bonuses, get_hive_slot_cost,
    get_hive_slot_map, get_item_count, get_player_stat_summary, get_treats_needed_for_next_level,
    get_uniform_bee_level_preview,
};
use roymed_core::types::{
    AppLanguage, AutoJellyPreset, AutoJellyTarget, EggId, GameSaveState, HudSnapshot, ItemId,
    PollenColor, RarityTier,
};

use crate::i18n::{
    auto_jelly_preset_label, auto_jelly_target_label, bee_cell_short_name, format_num_ui,
    rarity_short_label,
};
use crate::render::portraits::{PortraitKey, StudioPortraitCache};
use crate::theme::{parse_theme_color_or, THEME};

use super::artwork::UiArtworkCache;
use super::common::{
    bee_color_ui, bss_readable_accent, now_epoch_ms, pollen_color_ui, rarity_color,
    spawn_3d_portrait_or_fallback, spawn_ability_token_chips, spawn_action_button,
    spawn_bee_portrait_3d, spawn_bss_pill, spawn_bss_progress_bar, spawn_colored_stat_lines,
    spawn_key_stat_tile, spawn_label, spawn_label_wrap, spawn_resource_pip_icon, BtnVariant,
    ButtonBaseBg, UiPalette,
};
use super::hud::HudHoverTooltip;
use super::{BeeIndexFilter, UiAction, UiState, WorkshopTab};

fn pollen_color_title(c: PollenColor, lang: AppLanguage) -> (&'static str, Color) {
    match c {
        PollenColor::White => (pick(lang, "Белая пыльца", "White Pollen"), pollen_color_ui(c)),
        PollenColor::Blue => (pick(lang, "Синяя пыльца", "Blue Pollen"), pollen_color_ui(c)),
        PollenColor::Red => (pick(lang, "Красная пыльца", "Red Pollen"), pollen_color_ui(c)),
    }
}

pub fn spawn_swarm_tab(
    parent: &mut ChildSpawnerCommands,
    catalog: &GameCatalog,
    save: &GameSaveState,
    snap: Option<&HudSnapshot>,
    ui: &UiState,
    portraits: Option<&StudioPortraitCache>,
    artwork: Option<&UiArtworkCache>,
) {
    let lang = save.resolved_language();
    let gifted = get_gifted_bonuses(&save.bees);
    let slot_cost = get_hive_slot_cost(catalog, save.hive_slots);
    let can_expand =
        save.hive_slots < catalog.constants.max_hive_slots && save.honey >= slot_cost;

    // 1. Сводка улья + расширение сотов
    parent
        .spawn((
            Node {
                width: Val::Percent(100.0),
                padding: UiRect::all(Val::Px(10.0)),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(8.0),
                border: UiRect::all(Val::Px(1.5)),
                border_radius: BorderRadius::all(Val::Px(THEME.ui_design.radius_md)),
                ..default()
            },
            BackgroundColor(UiPalette::BSS_CARD_BG),
            BorderColor::all(UiPalette::BSS_CARD_BORDER),
        ))
        .with_children(|card| {
            card.spawn(Node {
                width: Val::Percent(100.0),
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                flex_wrap: FlexWrap::Wrap,
                row_gap: Val::Px(6.0),
                ..default()
            })
            .with_children(|row| {
                spawn_label(
                    row,
                    match lang {
                        AppLanguage::Ru => format!(
                            "Улей: {}/{} пчёл | Уник. одарённых: {} (+{:.0}% сбор)",
                            save.bees.len(),
                            save.hive_slots,
                            gifted.unique_gifted_species_count,
                            gifted.swarm_unique_gather_bonus * 100.0,
                        ),
                        AppLanguage::En => format!(
                            "Hive: {}/{} bees | Unique Gifted: {} (+{:.0}% gather)",
                            save.bees.len(),
                            save.hive_slots,
                            gifted.unique_gifted_species_count,
                            gifted.swarm_unique_gather_bonus * 100.0,
                        ),
                    },
                    13.0,
                    UiPalette::BSS_TEXT_DARK,
                );
                if save.hive_slots < catalog.constants.max_hive_slots {
                    spawn_action_button(
                        row,
                        UiAction::BuyHiveSlot,
                        match lang {
                            AppLanguage::Ru => {
                                format!("+1 Слот ({} мёда)", format_num_ui(slot_cost, lang))
                            }
                            AppLanguage::En => {
                                format!("+1 Slot ({} Honey)", format_num_ui(slot_cost, lang))
                            }
                        },
                        if can_expand {
                            BtnVariant::BssBuyGold
                        } else {
                            BtnVariant::Disabled
                        },
                        11.5,
                        10.0,
                        5.0,
                    );
                } else {
                    spawn_bss_pill(
                        row,
                        pick(lang, "МАКС. СЛОТОВ", "MAX SLOTS"),
                        UiPalette::BSS_CARD_ACTIVE,
                        UiPalette::BSS_TEXT_DARK,
                        11.5,
                    );
                }
            });

            // Режим замены выбранного слота + режим перестановки
            card.spawn(Node {
                flex_wrap: FlexWrap::Wrap,
                column_gap: Val::Px(8.0),
                row_gap: Val::Px(6.0),
                align_items: AlignItems::Center,
                ..default()
            })
            .with_children(|opts| {
                spawn_action_button(
                    opts,
                    UiAction::ToggleReplaceSelectedSlot,
                    if ui.replace_selected_slot {
                        pick(
                            lang,
                            "Вылупление: Заменить выбранную пчелу",
                            "Hatch Mode: Replace Selected Bee",
                        )
                    } else {
                        pick(
                            lang,
                            "Вылупление: Только пустой слот",
                            "Hatch Mode: Empty Slot Only",
                        )
                    },
                    if ui.replace_selected_slot {
                        BtnVariant::Info
                    } else {
                        BtnVariant::BssLight
                    },
                    11.5,
                    9.0,
                    5.0,
                );
                let unique_owned = save
                    .bees
                    .iter()
                    .map(|b| b.species_id)
                    .collect::<std::collections::HashSet<_>>()
                    .len();
                spawn_action_button(
                    opts,
                    UiAction::ToggleTab(WorkshopTab::BeeIndex),
                    match lang {
                        AppLanguage::Ru => format!(
                            "Индекс пчёл ({}/{} | Одар. {})",
                            unique_owned,
                            catalog.bees.bee_species_list.len(),
                            gifted.unique_gifted_species_count
                        ),
                        AppLanguage::En => format!(
                            "Bee Index ({}/{} | Gifted {})",
                            unique_owned,
                            catalog.bees.bee_species_list.len(),
                            gifted.unique_gifted_species_count
                        ),
                    },
                    BtnVariant::BssMint,
                    11.5,
                    9.0,
                    5.0,
                );
                if ui.swap_source_uid.is_some() {
                    spawn_action_button(
                        opts,
                        UiAction::CancelSwap,
                        pick(
                            lang,
                            "Отменить перестановку (кликните слот ниже)",
                            "Cancel Swap (Click target slot below)",
                        ),
                        BtnVariant::Danger,
                        11.5,
                        9.0,
                        5.0,
                    );
                }
            });
        });

    // 2. Инспектор выбранной пчелы (если выбрана)
    if let Some(sel_uid) = ui.selected_bee_uid.as_deref() {
        if let Some(bee) = save.bees.iter().find(|b| b.uid == sel_uid) {
            spawn_bee_inspector_card(parent, catalog, save, ui, bee, portraits, artwork);
        }
    }

    // 3. Сетка сотов улья (4 колонки под ширину 560px дроуэра)
    let slot_map = get_hive_slot_map(catalog, &save.bees, save.hive_slots);
    parent
        .spawn((
            Node {
                width: Val::Percent(100.0),
                padding: UiRect::all(Val::Px(10.0)),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(8.0),
                border: UiRect::all(Val::Px(1.5)),
                border_radius: BorderRadius::all(Val::Px(THEME.ui_design.radius_md)),
                ..default()
            },
            BackgroundColor(UiPalette::BSS_CARD_BG),
            BorderColor::all(UiPalette::BSS_CARD_BORDER),
        ))
        .with_children(|grid_card| {
            spawn_label(
                grid_card,
                if ui.swap_source_uid.is_some() {
                    pick(
                        lang,
                        "Соты улья (кликните ЛЮБОЙ слот для перестановки)",
                        "Hive Cells (Click ANY slot to swap / move)",
                    )
                } else {
                    pick(
                        lang,
                        "Соты улья (кликните пчелу для осмотра и прокачки)",
                        "Hive Cells (Click a bee to inspect or upgrade)",
                    )
                },
                12.5,
                UiPalette::BSS_TEXT_DARK,
            );
            grid_card
                .spawn(Node {
                    width: Val::Percent(100.0),
                    display: Display::Grid,
                    grid_template_columns: RepeatedGridTrack::flex(4, 1.0),
                    column_gap: Val::Px(6.0),
                    row_gap: Val::Px(6.0),
                    ..default()
                })
                .with_children(|grid| {
                    for slot_idx in 0..(save.hive_slots as usize) {
                        let bee_opt = slot_map.get(slot_idx).and_then(|o| o.as_ref());
                        if let Some(bee) = bee_opt {
                            let short = bee_cell_short_name(catalog, bee.species_id, lang);
                            let is_sel = ui.selected_bee_uid.as_deref() == Some(bee.uid.as_str());
                            let is_swap_src = ui.swap_source_uid.as_deref() == Some(bee.uid.as_str());
                            let is_gifted = bee.gifted.unwrap_or(false);
                            let star = if is_gifted { "*" } else { "" };
                            let label = match lang {
                                AppLanguage::Ru => {
                                    format!("#{} {short}{} У{}", slot_idx + 1, star, bee.level)
                                }
                                AppLanguage::En => {
                                    format!("#{} {short}{} L{}", slot_idx + 1, star, bee.level)
                                }
                            };
                            let action = if ui.swap_source_uid.is_some() {
                                UiAction::MoveBeeToSlot(slot_idx as u32)
                            } else {
                                UiAction::SelectBee(Some(bee.uid.clone()))
                            };
                            let variant = if is_swap_src {
                                BtnVariant::Danger
                            } else if is_sel {
                                BtnVariant::BssBuyGold
                            } else if is_gifted {
                                BtnVariant::BssMint
                            } else {
                                BtnVariant::BssLight
                            };
                            let (bg, border, fg) = variant.colors();
                            if let Some(sp) = catalog.bee_species.get(&bee.species_id) {
                                let rarity_col = rarity_color(sp.rarity);
                                let tooltip = HudHoverTooltip {
                                    key: format!("hive_cell_{}", bee.uid),
                                    title: format!(
                                        "{} ({})",
                                        bee_name(catalog, sp.id, lang),
                                        match lang {
                                            AppLanguage::Ru => format!("Ур. {}", bee.level),
                                            AppLanguage::En => format!("Lv. {}", bee.level),
                                        }
                                    ),
                                    title_color: parse_theme_color_or(&sp.accent_color, rarity_col),
                                    lines: vec![
                                        (
                                            format!(
                                                "{} | {}",
                                                rarity_short_label(sp.rarity, lang),
                                                bee_ability_name(catalog, sp.id, lang)
                                            ),
                                            rarity_col,
                                        ),
                                        (
                                            if is_gifted {
                                                format!(
                                                    "{}: {}",
                                                    pick(lang, "ОДАР.", "GIFTED"),
                                                    bee_gifted_bonus_desc(catalog, sp.id, lang)
                                                )
                                            } else {
                                                bee_ability_desc(catalog, sp.id, lang).to_string()
                                            },
                                            if is_gifted {
                                                UiPalette::ACCENT_GOLD
                                            } else {
                                                UiPalette::TEXT_MUTED
                                            },
                                        ),
                                    ],
                                };
                                grid.spawn((
                                    UiButton,
                                    Hovered::default(),
                                    ButtonBaseBg(bg),
                                    UiTransform::default(),
                                    action,
                                    tooltip,
                                    Node {
                                        width: Val::Percent(100.0),
                                        padding: UiRect::axes(Val::Px(5.0), Val::Px(4.0)),
                                        column_gap: Val::Px(4.0),
                                        border: UiRect::new(
                                            Val::Px(1.5),
                                            Val::Px(1.5),
                                            Val::Px(1.5),
                                            Val::Px(3.0),
                                        ),
                                        border_radius: BorderRadius::all(Val::Px(
                                            THEME.ui_design.radius_md,
                                        )),
                                        align_items: AlignItems::Center,
                                        justify_content: JustifyContent::FlexStart,
                                        overflow: Overflow::clip(),
                                        ..default()
                                    },
                                    BackgroundColor(bg),
                                    BorderColor::all(border),
                                ))
                                .with_children(|cell| {
                                    spawn_bee_portrait_3d(
                                        cell,
                                        portraits,
                                        sp,
                                        is_gifted,
                                        28.0,
                                        artwork,
                                    );
                                    spawn_label(cell, label, 10.5, fg);
                                });
                            } else {
                                spawn_action_button(grid, action, label, variant, 10.5, 6.0, 5.0);
                            }
                        } else if ui.swap_source_uid.is_some() {
                            spawn_action_button(
                                grid,
                                UiAction::MoveBeeToSlot(slot_idx as u32),
                                match lang {
                                    AppLanguage::Ru => format!("#{} [Сюда]", slot_idx + 1),
                                    AppLanguage::En => format!("#{} [Here]", slot_idx + 1),
                                },
                                BtnVariant::Info,
                                10.5,
                                6.0,
                                5.0,
                            );
                        } else {
                            grid.spawn((
                                Node {
                                    width: Val::Percent(100.0),
                                    padding: UiRect::axes(Val::Px(6.0), Val::Px(6.0)),
                                    border: UiRect::all(Val::Px(1.5)),
                                    border_radius: BorderRadius::all(Val::Px(
                                        THEME.ui_design.radius_sm,
                                    )),
                                    align_items: AlignItems::Center,
                                    justify_content: JustifyContent::Center,
                                    ..default()
                                },
                                BackgroundColor(UiPalette::BSS_CARD_SUBTLE),
                                BorderColor::all(UiPalette::BSS_CARD_BORDER),
                            ))
                            .with_children(|empty| {
                                spawn_label(
                                    empty,
                                    match lang {
                                        AppLanguage::Ru => format!("#{} Пусто", slot_idx + 1),
                                        AppLanguage::En => format!("#{} Empty", slot_idx + 1),
                                    },
                                    10.5,
                                    UiPalette::BSS_TEXT_MUTED,
                                );
                            });
                        }
                    }
                });
        });

    // 4. Живая статистика роя + кликабельная разбивка множителя пыльцы
    let stats = snap.and_then(|s| s.live_stats).unwrap_or_else(|| {
        get_player_stat_summary(
            catalog,
            save,
            None,
            0.0,
            snap.and_then(|s| s.field_id),
            now_epoch_ms(),
        )
    });
    parent
        .spawn((
            Node {
                width: Val::Percent(100.0),
                padding: UiRect::all(Val::Px(10.0)),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(6.0),
                border: UiRect::all(Val::Px(1.5)),
                border_radius: BorderRadius::all(Val::Px(THEME.ui_design.radius_md)),
                ..default()
            },
            BackgroundColor(UiPalette::BSS_CARD_BG),
            BorderColor::all(UiPalette::BSS_CARD_BORDER),
        ))
        .with_children(|st_card| {
            spawn_label(
                st_card,
                pick(lang, "Живая статистика игрока и роя", "Live Player & Swarm Stats"),
                THEME.ui_design.font_body,
                UiPalette::BSS_TEXT_DARK,
            );

            // Row 1: Economy stats (readable semantic colors on light card)
            st_card
                .spawn(Node {
                    flex_wrap: FlexWrap::Wrap,
                    column_gap: Val::Px(10.0),
                    row_gap: Val::Px(4.0),
                    ..default()
                })
                .with_children(|row| {
                    spawn_label(
                        row,
                        match lang {
                            AppLanguage::Ru => {
                                format!("Вместимость: {}", format_num_ui(stats.capacity, lang))
                            }
                            AppLanguage::En => {
                                format!("Capacity: {}", format_num_ui(stats.capacity, lang))
                            }
                        },
                        12.0,
                        UiPalette::BSS_TEXT_DARK,
                    );
                    spawn_label(
                        row,
                        match lang {
                            AppLanguage::Ru => format!(
                                "Переработка: {}/с",
                                format_num_ui(stats.convert_rate_per_sec, lang)
                            ),
                            AppLanguage::En => format!(
                                "Convert: {}/s",
                                format_num_ui(stats.convert_rate_per_sec, lang)
                            ),
                        },
                        12.0,
                        bss_readable_accent(UiPalette::ACCENT_GOLD),
                    );
                    spawn_label(
                        row,
                        match lang {
                            AppLanguage::Ru => {
                                format!("Мёд/Пыльца: x{:.2}", stats.honey_per_pollen_mult)
                            }
                            AppLanguage::En => {
                                format!("Honey/Pollen: x{:.2}", stats.honey_per_pollen_mult)
                            }
                        },
                        12.0,
                        bss_readable_accent(UiPalette::ACCENT_GOLD),
                    );
                    spawn_label(
                        row,
                        match lang {
                            AppLanguage::Ru => format!("Сбор: x{:.2}", stats.gather_coeff),
                            AppLanguage::En => format!("Gather: x{:.2}", stats.gather_coeff),
                        },
                        12.0,
                        bss_readable_accent(UiPalette::ACCENT_GREEN),
                    );
                    spawn_label(
                        row,
                        match lang {
                            AppLanguage::Ru => format!("Взмахи: {:.2}/с", stats.swing_rate_hz),
                            AppLanguage::En => format!("Swing Rate: {:.2}/s", stats.swing_rate_hz),
                        },
                        12.0,
                        UiPalette::BSS_TEXT_MUTED,
                    );
                });

            // Row 2: Combat & Luck
            st_card
                .spawn(Node {
                    flex_wrap: FlexWrap::Wrap,
                    column_gap: Val::Px(10.0),
                    row_gap: Val::Px(4.0),
                    ..default()
                })
                .with_children(|row| {
                    spawn_label(
                        row,
                        match lang {
                            AppLanguage::Ru => format!("Макс. ОЗ: {:.0}", stats.max_hp),
                            AppLanguage::En => format!("Max HP: {:.0}", stats.max_hp),
                        },
                        12.0,
                        bss_readable_accent(UiPalette::ACCENT_GREEN),
                    );
                    spawn_label(
                        row,
                        match lang {
                            AppLanguage::Ru => format!("Защита: {:.0}%", stats.defense_ratio * 100.0),
                            AppLanguage::En => format!("Defense: {:.0}%", stats.defense_ratio * 100.0),
                        },
                        12.0,
                        bss_readable_accent(UiPalette::ACCENT_BLUE),
                    );
                    spawn_label(
                        row,
                        match lang {
                            AppLanguage::Ru => format!("Скорость: {:.0}%", stats.speed_mult * 100.0),
                            AppLanguage::En => format!("Speed: {:.0}%", stats.speed_mult * 100.0),
                        },
                        12.0,
                        bss_readable_accent(UiPalette::ACCENT_BLUE),
                    );
                    spawn_label(
                        row,
                        match lang {
                            AppLanguage::Ru => format!("Атака: x{:.2}", stats.attack_mult),
                            AppLanguage::En => format!("Attack: x{:.2}", stats.attack_mult),
                        },
                        12.0,
                        bss_readable_accent(UiPalette::POLLEN_RED),
                    );
                    spawn_label(
                        row,
                        match lang {
                            AppLanguage::Ru => format!(
                                "Крит: {:.1}% (x{:.2})",
                                stats.crit_chance * 100.0,
                                stats.crit_multiplier
                            ),
                            AppLanguage::En => format!(
                                "Crit: {:.1}% (x{:.2})",
                                stats.crit_chance * 100.0,
                                stats.crit_multiplier
                            ),
                        },
                        12.0,
                        bss_readable_accent(UiPalette::CRIT_GREEN),
                    );
                    spawn_label(
                        row,
                        match lang {
                            AppLanguage::Ru => {
                                format!("Удача: +{:.0}%", stats.loot_luck_bonus * 100.0)
                            }
                            AppLanguage::En => {
                                format!("Luck: +{:.0}%", stats.loot_luck_bonus * 100.0)
                            }
                        },
                        12.0,
                        bss_readable_accent(UiPalette::ACCENT_MYTHIC),
                    );
                });

            // Row 3: Instant conversion by color & Lifetime career totals
            st_card
                .spawn(Node {
                    flex_wrap: FlexWrap::Wrap,
                    column_gap: Val::Px(10.0),
                    row_gap: Val::Px(4.0),
                    ..default()
                })
                .with_children(|row| {
                    let d = THEME.ui_design;
                    spawn_label(
                        row,
                        pick(lang, "Мгнов. конв.:", "Instant Conv:"),
                        d.font_xs,
                        UiPalette::BSS_TEXT_MUTED,
                    );
                    spawn_label(
                        row,
                        match lang {
                            AppLanguage::Ru => {
                                format!("Б {:.0}%", stats.instant_convert_white * 100.0)
                            }
                            AppLanguage::En => {
                                format!("W {:.0}%", stats.instant_convert_white * 100.0)
                            }
                        },
                        d.font_xs,
                        UiPalette::BSS_TEXT_DARK,
                    );
                    spawn_label(
                        row,
                        match lang {
                            AppLanguage::Ru => {
                                format!("С {:.0}%", stats.instant_convert_blue * 100.0)
                            }
                            AppLanguage::En => {
                                format!("B {:.0}%", stats.instant_convert_blue * 100.0)
                            }
                        },
                        d.font_xs,
                        bss_readable_accent(UiPalette::POLLEN_BLUE),
                    );
                    spawn_label(
                        row,
                        match lang {
                            AppLanguage::Ru => {
                                format!("К {:.0}%", stats.instant_convert_red * 100.0)
                            }
                            AppLanguage::En => {
                                format!("R {:.0}%", stats.instant_convert_red * 100.0)
                            }
                        },
                        d.font_xs,
                        bss_readable_accent(UiPalette::POLLEN_RED),
                    );
                    spawn_label(
                        row,
                        match lang {
                            AppLanguage::Ru => format!(
                                "Всего мёда: {} | Всего пыльцы: {}",
                                format_num_ui(save.stats.total_honey, lang),
                                format_num_ui(save.stats.total_pollen, lang),
                            ),
                            AppLanguage::En => format!(
                                "Total Honey: {} | Total Pollen: {}",
                                format_num_ui(save.stats.total_honey, lang),
                                format_num_ui(save.stats.total_pollen, lang),
                            ),
                        },
                        d.font_xs,
                        bss_readable_accent(UiPalette::ACCENT_GOLD),
                    );
                    spawn_label(
                        row,
                        match lang {
                            AppLanguage::Ru => format!(
                                "Мобы: {} | Боссы: {} | Любовь Полосатой: {}",
                                save.stats.mobs_defeated.unwrap_or(0),
                                save.stats.bosses_defeated.unwrap_or(0),
                                save.tabby_love_stacks.unwrap_or(0)
                            ),
                            AppLanguage::En => format!(
                                "Mobs: {} | Bosses: {} | Tabby Love: {}",
                                save.stats.mobs_defeated.unwrap_or(0),
                                save.stats.bosses_defeated.unwrap_or(0),
                                save.tabby_love_stacks.unwrap_or(0)
                            ),
                        },
                        d.font_xs,
                        UiPalette::BSS_TEXT_MUTED,
                    );
                });

            st_card
                .spawn(Node {
                    flex_wrap: FlexWrap::Wrap,
                    column_gap: Val::Px(6.0),
                    row_gap: Val::Px(6.0),
                    align_items: AlignItems::Center,
                    ..default()
                })
                .with_children(|mults| {
                    for (col, val, lbl) in [
                        (PollenColor::White, stats.white_mult, pick(lang, "Белая", "White")),
                        (PollenColor::Blue, stats.blue_mult, pick(lang, "Синяя", "Blue")),
                        (PollenColor::Red, stats.red_mult, pick(lang, "Красная", "Red")),
                    ] {
                        let expanded = ui.expanded_pollen_color == Some(col);
                        let fg = if col == PollenColor::White {
                            UiPalette::BSS_TEXT_DARK
                        } else {
                            bss_readable_accent(pollen_color_ui(col))
                        };
                        spawn_bss_pill(
                            mults,
                            format!("{lbl}: x{:.2}", val),
                            UiPalette::BSS_CARD_SUBTLE,
                            fg,
                            11.5,
                        );
                        spawn_action_button(
                            mults,
                            UiAction::TogglePollenBreakdownColor(col),
                            if expanded {
                                pick(lang, "Скрыть [-]", "Hide [-]")
                            } else {
                                pick(lang, "Детали [+]", "Details [+]")
                            },
                            if expanded {
                                BtnVariant::BssBuyGold
                            } else {
                                BtnVariant::BssLight
                            },
                            11.0,
                            7.0,
                            4.0,
                        );
                    }
                });

            if let Some(exp_col) = ui.expanded_pollen_color {
                if let Some(bd) = snap
                    .and_then(|s| s.pollen_breakdowns.as_ref())
                    .and_then(|m| m.get(&exp_col))
                {
                    let (title, title_col) = pollen_color_title(exp_col, lang);
                    let readable_title = if exp_col == PollenColor::White {
                        UiPalette::BSS_TEXT_DARK
                    } else {
                        bss_readable_accent(title_col)
                    };
                    st_card
                        .spawn((
                            Node {
                                width: Val::Percent(100.0),
                                padding: UiRect::all(Val::Px(8.0)),
                                flex_direction: FlexDirection::Column,
                                row_gap: Val::Px(4.0),
                                border: UiRect::all(Val::Px(1.5)),
                                border_radius: BorderRadius::all(Val::Px(8.0)),
                                ..default()
                            },
                            BackgroundColor(UiPalette::BSS_CARD_SUBTLE),
                            BorderColor::all(UiPalette::BSS_CARD_BORDER),
                        ))
                        .with_children(|box_node| {
                            spawn_label(
                                box_node,
                                match lang {
                                    AppLanguage::Ru => format!(
                                        "{title}: разбивка -> x{:.2} (Без капа x{:.2}{})",
                                        bd.total,
                                        bd.raw_total,
                                        if bd.diminishing_applied {
                                            ", Мягкий кап"
                                        } else {
                                            ""
                                        }
                                    ),
                                    AppLanguage::En => format!(
                                        "{title} Breakdown -> x{:.2} (Raw x{:.2}{})",
                                        bd.total,
                                        bd.raw_total,
                                        if bd.diminishing_applied {
                                            ", Soft-Capped"
                                        } else {
                                            ""
                                        }
                                    ),
                                },
                                THEME.ui_design.font_xs,
                                readable_title,
                            );
                            for cat in &bd.categories {
                                spawn_label(
                                    box_node,
                                    match lang {
                                        AppLanguage::Ru => format!(
                                            "  {} -> x{:.2} (кап x{:.1})",
                                            cat.label, cat.mult, cat.cap
                                        ),
                                        AppLanguage::En => format!(
                                            "  {} -> x{:.2} (cap x{:.1})",
                                            cat.label, cat.mult, cat.cap
                                        ),
                                    },
                                    THEME.ui_design.font_xs,
                                    UiPalette::BSS_TEXT_DARK,
                                );
                                for part in &cat.parts {
                                    spawn_label(
                                        box_node,
                                        format!(
                                            "    +{}% ({})",
                                            format_num_ui(part.bonus * 100.0, lang),
                                            part.label
                                        ),
                                        THEME.ui_design.font_xs,
                                        UiPalette::BSS_TEXT_MUTED,
                                    );
                                }
                            }
                        });
                }
            }
        });

    // 5. Яйца пчёл (магазин + инкубатор)
    parent
        .spawn((
            Node {
                width: Val::Percent(100.0),
                padding: UiRect::all(Val::Px(10.0)),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(8.0),
                border: UiRect::all(Val::Px(1.5)),
                border_radius: BorderRadius::all(Val::Px(THEME.ui_design.radius_md)),
                ..default()
            },
            BackgroundColor(UiPalette::BSS_CARD_BG),
            BorderColor::all(UiPalette::BSS_CARD_BORDER),
        ))
        .with_children(|eggs_card| {
            spawn_label(
                eggs_card,
                pick(lang, "Яйца пчёл и инкубатор", "Bee Eggs & Incubator"),
                THEME.ui_design.font_body,
                UiPalette::BSS_TEXT_DARK,
            );
            spawn_label(
                eggs_card,
                pick(
                    lang,
                    "В магазине продаётся только Базовое яйцо. Редкие яйца вылупляются бесплатно из наград и вех.",
                    "Shop sells Basic Egg only. Higher eggs hatch for free when earned from drops or milestones.",
                ),
                THEME.ui_design.font_xs,
                UiPalette::BSS_TEXT_MUTED,
            );
            let can_place_egg = (save.bees.len() as u32) < save.hive_slots
                || (ui.replace_selected_slot && ui.selected_bee_uid.is_some());
            for egg in &catalog.bees.eggs {
                let is_basic = egg.id == EggId::BasicEgg;
                let inv_count = get_item_count(catalog, save, ItemId::from(egg.id));
                if !is_basic && inv_count == 0 {
                    continue;
                }
                let price = get_egg_price(catalog, save, egg.id);
                let egg_accent = parse_theme_color_or(&egg.accent_color, UiPalette::ACCENT_GOLD);
                let _egg_primary = if is_basic {
                    THEME.ui.cream_text
                } else {
                    egg_accent
                };
                let _egg_stripe = if is_basic {
                    egg_accent
                } else {
                    UiPalette::ACCENT_GOLD
                };
                eggs_card
                    .spawn((
                        Node {
                            width: Val::Percent(100.0),
                            padding: UiRect::all(Val::Px(8.0)),
                            justify_content: JustifyContent::SpaceBetween,
                            align_items: AlignItems::Center,
                            flex_wrap: FlexWrap::Wrap,
                            column_gap: Val::Px(8.0),
                            row_gap: Val::Px(6.0),
                            border: UiRect::all(Val::Px(1.5)),
                            border_radius: BorderRadius::all(Val::Px(8.0)),
                            ..default()
                        },
                        BackgroundColor(UiPalette::BSS_CARD_SUBTLE),
                        BorderColor::all(UiPalette::BSS_CARD_BORDER),
                    ))
                    .with_children(|row| {
                        row.spawn(Node {
                            column_gap: Val::Px(8.0),
                            align_items: AlignItems::Center,
                            flex_grow: 1.0,
                            flex_shrink: 1.0,
                            min_width: Val::Px(0.0),
                            ..default()
                        })
                        .with_children(|left| {
                            left.spawn((
                                Node {
                                    width: Val::Px(34.0),
                                    height: Val::Px(34.0),
                                    flex_shrink: 0.0,
                                    align_items: AlignItems::Center,
                                    justify_content: JustifyContent::Center,
                                    border: UiRect::all(Val::Px(1.5)),
                                    border_radius: BorderRadius::all(Val::Px(
                                        THEME.ui_design.radius_sm,
                                    )),
                                    ..default()
                                },
                                BackgroundColor(UiPalette::PANEL_HEADER),
                                BorderColor::all(egg_accent),
                            ))
                            .with_children(|ef| {
                                spawn_resource_pip_icon(ef, 24.0, ItemId::from(egg.id), egg_accent, artwork);
                            });
                            left.spawn(Node {
                                flex_direction: FlexDirection::Column,
                                row_gap: Val::Px(2.0),
                                flex_shrink: 1.0,
                                min_width: Val::Px(0.0),
                                ..default()
                            })
                            .with_children(|info| {
                                spawn_label(
                                    info,
                                    match lang {
                                        AppLanguage::Ru => format!(
                                            "{} (В наличии: {})",
                                            egg_name(catalog, egg.id, lang),
                                            inv_count
                                        ),
                                        AppLanguage::En => format!(
                                            "{} (Owned: {})",
                                            egg_name(catalog, egg.id, lang),
                                            inv_count
                                        ),
                                    },
                                    THEME.ui_design.font_sm,
                                    bss_readable_accent(egg_accent),
                                );
                                spawn_label(
                                    info,
                                    egg_description(catalog, egg.id, lang),
                                    THEME.ui_design.font_xs,
                                    UiPalette::BSS_TEXT_MUTED,
                                );
                            });
                        });
                        row.spawn(Node {
                            column_gap: Val::Px(6.0),
                            flex_shrink: 0.0,
                            ..default()
                        })
                        .with_children(|btns| {
                            if inv_count > 0 {
                                spawn_action_button(
                                    btns,
                                    UiAction::HatchInventoryEgg(egg.id),
                                    match lang {
                                        AppLanguage::Ru => format!("Вылупить ({inv_count})"),
                                        AppLanguage::En => format!("Hatch Free ({inv_count})"),
                                    },
                                    if can_place_egg {
                                        BtnVariant::Primary
                                    } else {
                                        BtnVariant::Disabled
                                    },
                                    11.5,
                                    9.0,
                                    5.0,
                                );
                            }
                            if is_basic {
                                spawn_action_button(
                                    btns,
                                    UiAction::BuyAndHatchEgg(egg.id),
                                    match lang {
                                        AppLanguage::Ru => {
                                            format!("Купить ({})", format_num_ui(price, lang))
                                        }
                                        AppLanguage::En => {
                                            format!("Buy ({})", format_num_ui(price, lang))
                                        }
                                    },
                                    if can_place_egg && save.honey >= price {
                                        BtnVariant::BssBuyGold
                                    } else {
                                        BtnVariant::Disabled
                                    },
                                    11.5,
                                    9.0,
                                    5.0,
                                );
                            }
                        });
                    });
            }
        });

    // 6. Ивентовые пчёлы
    parent
        .spawn((
            Node {
                width: Val::Percent(100.0),
                padding: UiRect::all(Val::Px(10.0)),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(8.0),
                border: UiRect::all(Val::Px(1.5)),
                border_radius: BorderRadius::all(Val::Px(THEME.ui_design.radius_md)),
                ..default()
            },
            BackgroundColor(UiPalette::BSS_CARD_BG),
            BorderColor::all(UiPalette::BSS_CARD_BORDER),
        ))
        .with_children(|ev_card| {
            spawn_label(
                ev_card,
                pick(lang, "Ивентовые пчёлы (Палатка за билеты)", "Event Bees (Ticket Tent)"),
                13.5,
                bss_readable_accent(UiPalette::ACCENT_MYTHIC),
            );
            let purchased = save.purchased_event_bees.as_deref().unwrap_or(&[]);
            let can_place = (save.bees.len() as u32) < save.hive_slots
                || (ui.replace_selected_slot && ui.selected_bee_uid.is_some());
            for offer in &catalog.bees.event_bee_offers {
                let Some(sp) = catalog.bee_species.get(&offer.species_id) else {
                    continue;
                };
                let in_hive = save.bees.iter().any(|b| b.species_id == offer.species_id);
                let unlocked = purchased.contains(&offer.species_id);
                ev_card
                    .spawn((
                        Node {
                            width: Val::Percent(100.0),
                            padding: UiRect::all(Val::Px(8.0)),
                            justify_content: JustifyContent::SpaceBetween,
                            align_items: AlignItems::Center,
                            flex_wrap: FlexWrap::Wrap,
                            column_gap: Val::Px(8.0),
                            row_gap: Val::Px(6.0),
                            border: UiRect::all(Val::Px(1.5)),
                            border_radius: BorderRadius::all(Val::Px(8.0)),
                            ..default()
                        },
                        BackgroundColor(if in_hive {
                            UiPalette::BSS_CARD_ACTIVE
                        } else {
                            UiPalette::BSS_CARD_SUBTLE
                        }),
                        BorderColor::all(UiPalette::BSS_CARD_BORDER),
                    ))
                    .with_children(|row| {
                        row.spawn(Node {
                            column_gap: Val::Px(8.0),
                            align_items: AlignItems::Center,
                            flex_grow: 1.0,
                            flex_shrink: 1.0,
                            min_width: Val::Px(0.0),
                            ..default()
                        })
                        .with_children(|left| {
                            spawn_bee_portrait_3d(left, portraits, sp, false, 64.0, artwork);
                            left.spawn(Node {
                                flex_direction: FlexDirection::Column,
                                row_gap: Val::Px(3.0),
                                flex_shrink: 1.0,
                                min_width: Val::Px(0.0),
                                ..default()
                            })
                            .with_children(|info| {
                                spawn_label(
                                    info,
                                    format!(
                                        "{} ({})",
                                        bee_name(catalog, sp.id, lang),
                                        bee_ability_name(catalog, sp.id, lang)
                                    ),
                                    12.5,
                                    bss_readable_accent(parse_theme_color_or(
                                        &sp.accent_color,
                                        UiPalette::ACCENT_MYTHIC,
                                    )),
                                );
                                spawn_ability_token_chips(
                                    info,
                                    catalog,
                                    &sp.token_pool,
                                    false,
                                    lang,
                                    artwork,
                                );
                                spawn_label(
                                    info,
                                    match lang {
                                        AppLanguage::Ru => format!(
                                            "{} | Совет: {}",
                                            bee_gifted_bonus_desc(catalog, sp.id, lang),
                                            event_bee_offer_hint(catalog, sp.id, lang)
                                        ),
                                        AppLanguage::En => format!(
                                            "{} | Hint: {}",
                                            bee_gifted_bonus_desc(catalog, sp.id, lang),
                                            event_bee_offer_hint(catalog, sp.id, lang)
                                        ),
                                    },
                                    11.0,
                                    UiPalette::BSS_TEXT_MUTED,
                                );
                            });
                        });
                        if in_hive {
                            spawn_bss_pill(
                                row,
                                pick(lang, "В УЛЬЕ", "IN HIVE"),
                                UiPalette::BSS_CARD_ACTIVE,
                                UiPalette::BSS_TEXT_DARK,
                                11.0,
                            );
                        } else if unlocked {
                            spawn_action_button(
                                row,
                                UiAction::BuyEventBee(offer.species_id, false),
                                pick(lang, "Посадить бесплатно", "Place Free"),
                                if can_place {
                                    BtnVariant::Primary
                                } else {
                                    BtnVariant::Disabled
                                },
                                11.5,
                                9.0,
                                5.0,
                            );
                        } else {
                            row.spawn(Node {
                                column_gap: Val::Px(6.0),
                                flex_shrink: 0.0,
                                ..default()
                            })
                            .with_children(|btns| {
                                spawn_action_button(
                                    btns,
                                    UiAction::BuyEventBee(offer.species_id, false),
                                    match lang {
                                        AppLanguage::Ru => format!(
                                            "{} билетов",
                                            format_num_ui(offer.ticket_cost, lang)
                                        ),
                                        AppLanguage::En => format!(
                                            "{} Tickets",
                                            format_num_ui(offer.ticket_cost, lang)
                                        ),
                                    },
                                    if can_place && save.tickets >= offer.ticket_cost {
                                        BtnVariant::BssBuyGold
                                    } else {
                                        BtnVariant::Disabled
                                    },
                                    11.5,
                                    9.0,
                                    5.0,
                                );
                                if let Some(alt) = offer.alt_item_cost {
                                    let have = get_item_count(catalog, save, alt.item_id);
                                    spawn_action_button(
                                        btns,
                                        UiAction::BuyEventBee(offer.species_id, true),
                                        format!(
                                            "{} x{}",
                                            item_name(catalog, alt.item_id, lang),
                                            alt.count
                                        ),
                                        if can_place && have >= alt.count as u64 {
                                            BtnVariant::Info
                                        } else {
                                            BtnVariant::Disabled
                                        },
                                        11.0,
                                        8.0,
                                        5.0,
                                    );
                                }
                            });
                        }
                    });
            }
        });

    // 7. Лакомства и прокачка пчёл
    parent
        .spawn((
            Node {
                width: Val::Percent(100.0),
                padding: UiRect::all(Val::Px(10.0)),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(8.0),
                border: UiRect::all(Val::Px(1.5)),
                border_radius: BorderRadius::all(Val::Px(THEME.ui_design.radius_md)),
                ..default()
            },
            BackgroundColor(UiPalette::BSS_CARD_BG),
            BorderColor::all(UiPalette::BSS_CARD_BORDER),
        ))
        .with_children(|treats_card| {
            let treats_cnt = get_item_count(catalog, save, ItemId::Treat);
            let star_cnt = get_item_count(catalog, save, ItemId::StarTreat);
            let qty = ui.custom_treat_amount;
            let custom_cost = (qty as f64) * catalog.constants.treat_cost_honey;
            let prev_same = get_uniform_bee_level_preview(catalog, save, false);
            let prev_plus = get_uniform_bee_level_preview(catalog, save, true);
            let min_lvl = save.bees.iter().map(|b| b.level).min().unwrap_or(1);

            treats_card
                .spawn(Node {
                    column_gap: Val::Px(7.0),
                    align_items: AlignItems::Center,
                    ..default()
                })
                .with_children(|hdr| {
                    spawn_3d_portrait_or_fallback(
                        hdr,
                        portraits,
                        PortraitKey::Item(ItemId::Treat),
                        30.0,
                        UiPalette::BORDER_GOLD,
                        false,
                        |w| {
                            spawn_resource_pip_icon(w, 22.0, ItemId::Treat, UiPalette::ACCENT_GOLD, artwork);
                        },
                    );
                    spawn_3d_portrait_or_fallback(
                        hdr,
                        portraits,
                        PortraitKey::Item(ItemId::StarTreat),
                        30.0,
                        UiPalette::BORDER_GOLD,
                        false,
                        |w| {
                            spawn_resource_pip_icon(
                                w,
                                22.0,
                                ItemId::StarTreat,
                                UiPalette::ACCENT_GOLD,
                                artwork,
                            );
                        },
                    );
                    spawn_label(
                        hdr,
                        match lang {
                            AppLanguage::Ru => format!(
                                "Лакомства и прокачка (Лак.: {treats_cnt} | Зв.: {star_cnt} | {} мёда / шт.)",
                                format_num_ui(catalog.constants.treat_cost_honey, lang)
                            ),
                            AppLanguage::En => format!(
                                "Treats & Swarm Leveling (Treats: {treats_cnt} | Star: {star_cnt} | {} Honey / Treat)",
                                format_num_ui(catalog.constants.treat_cost_honey, lang)
                            ),
                        },
                        13.0,
                        UiPalette::BSS_TEXT_DARK,
                    );
                });
            spawn_label(
                treats_card,
                match lang {
                    AppLanguage::Ru => format!(
                        "Уровни роя: Ур. {min_lvl}..{} (Макс {})",
                        prev_same.highest_level, catalog.constants.max_bee_level
                    ),
                    AppLanguage::En => format!(
                        "Hive Levels: Lv {min_lvl}..{} (Max {})",
                        prev_same.highest_level, catalog.constants.max_bee_level
                    ),
                },
                11.5,
                UiPalette::BSS_TEXT_MUTED,
            );
            treats_card
                .spawn(Node {
                    flex_wrap: FlexWrap::Wrap,
                    column_gap: Val::Px(5.0),
                    row_gap: Val::Px(5.0),
                    align_items: AlignItems::Center,
                    ..default()
                })
                .with_children(|row| {
                    spawn_action_button(
                        row,
                        UiAction::ToggleTreatInputActive,
                        if ui.treat_input_active {
                            match lang {
                                AppLanguage::Ru => format!("Кол-во: [{qty}_] (ввод 0-9)"),
                                AppLanguage::En => format!("Qty: [{qty}_] (Type 0-9)"),
                            }
                        } else {
                            match lang {
                                AppLanguage::Ru => format!("Кол-во: {qty} (нажмите для ввода)"),
                                AppLanguage::En => format!("Qty: {qty} (Click to type)"),
                            }
                        },
                        if ui.treat_input_active {
                            BtnVariant::Info
                        } else {
                            BtnVariant::BssLight
                        },
                        11.5,
                        8.0,
                        5.0,
                    );
                    for &(delta, label) in &[
                        (-100, "-100"),
                        (-10, "-10"),
                        (-1, "-1"),
                        (1, "+1"),
                        (10, "+10"),
                        (100, "+100"),
                        (1000, pick(lang, "+1т", "+1k")),
                    ] {
                        spawn_action_button(
                            row,
                            UiAction::AdjustCustomTreatAmount(delta),
                            label,
                            BtnVariant::BssLight,
                            11.0,
                            6.0,
                            4.0,
                        );
                    }
                    spawn_action_button(
                        row,
                        UiAction::SetMaxAffordableTreatAmount,
                        pick(lang, "Макс", "Max"),
                        BtnVariant::BssLight,
                        11.0,
                        7.0,
                        4.0,
                    );
                });
            treats_card
                .spawn(Node {
                    flex_wrap: FlexWrap::Wrap,
                    column_gap: Val::Px(6.0),
                    row_gap: Val::Px(6.0),
                    ..default()
                })
                .with_children(|row| {
                    spawn_action_button(
                        row,
                        UiAction::BuyTreatsAmount(qty),
                        match lang {
                            AppLanguage::Ru => format!(
                                "Купить {} лакомств ({} мёда)",
                                format_num_ui(qty as f64, lang),
                                format_num_ui(custom_cost, lang)
                            ),
                            AppLanguage::En => format!(
                                "Buy {} Treats ({} Honey)",
                                format_num_ui(qty as f64, lang),
                                format_num_ui(custom_cost, lang)
                            ),
                        },
                        if qty > 0 && save.honey >= custom_cost {
                            BtnVariant::BssBuyGold
                        } else {
                            BtnVariant::Disabled
                        },
                        11.5,
                        9.0,
                        5.0,
                    );
                    spawn_action_button(
                        row,
                        UiAction::BuyStarTreat,
                        match lang {
                            AppLanguage::Ru => format!(
                                "Звёздное лакомство ({} бил.)",
                                format_num_ui(catalog.constants.star_treat_cost_tickets, lang)
                            ),
                            AppLanguage::En => format!(
                                "Star Treat ({} Tickets)",
                                format_num_ui(catalog.constants.star_treat_cost_tickets, lang)
                            ),
                        },
                        if save.tickets >= catalog.constants.star_treat_cost_tickets {
                            BtnVariant::BssMint
                        } else {
                            BtnVariant::Disabled
                        },
                        11.5,
                        9.0,
                        5.0,
                    );
                });
            treats_card
                .spawn(Node {
                    width: Val::Percent(100.0),
                    flex_wrap: FlexWrap::Wrap,
                    column_gap: Val::Px(6.0),
                    row_gap: Val::Px(6.0),
                    align_items: AlignItems::Center,
                    ..default()
                })
                .with_children(|row| {
                    let same_label = if prev_same.treats_needed == 0 {
                        match lang {
                            AppLanguage::Ru => format!("Все Ур. {}", prev_same.highest_level),
                            AppLanguage::En => format!("All Lv {}", prev_same.highest_level),
                        }
                    } else {
                        match lang {
                            AppLanguage::Ru => format!(
                                "Подтянуть до Ур. {} ({} пч. | {} лак.)",
                                prev_same.target_level,
                                prev_same.bees_affected,
                                format_num_ui(prev_same.treats_needed as f64, lang)
                            ),
                            AppLanguage::En => format!(
                                "Level All to {} ({} bees | {} Treats)",
                                prev_same.target_level,
                                prev_same.bees_affected,
                                format_num_ui(prev_same.treats_needed as f64, lang)
                            ),
                        }
                    };
                    let same_variant = if prev_same.treats_needed == 0 || treats_cnt == 0 {
                        BtnVariant::Disabled
                    } else if treats_cnt >= prev_same.treats_needed {
                        BtnVariant::Primary
                    } else {
                        BtnVariant::Info
                    };
                    spawn_action_button(
                        row,
                        UiAction::LevelBeesUniformly(false),
                        same_label,
                        same_variant,
                        11.0,
                        8.0,
                        5.0,
                    );

                    let plus_label = if prev_plus.treats_needed == 0 {
                        match lang {
                            AppLanguage::Ru => format!("Макс. ур. {}", prev_plus.target_level),
                            AppLanguage::En => format!("Max Lv {}", prev_plus.target_level),
                        }
                    } else {
                        match lang {
                            AppLanguage::Ru => format!(
                                "Все до Ур. {} +1 ({} пч. | {} лак.)",
                                prev_plus.target_level,
                                prev_plus.bees_affected,
                                format_num_ui(prev_plus.treats_needed as f64, lang)
                            ),
                            AppLanguage::En => format!(
                                "Level All {} +1 ({} bees | {} Treats)",
                                prev_plus.target_level,
                                prev_plus.bees_affected,
                                format_num_ui(prev_plus.treats_needed as f64, lang)
                            ),
                        }
                    };
                    let plus_variant = if prev_plus.treats_needed == 0 || treats_cnt == 0 {
                        BtnVariant::Disabled
                    } else if treats_cnt >= prev_plus.treats_needed {
                        BtnVariant::BssBuyGold
                    } else {
                        BtnVariant::Info
                    };
                    spawn_action_button(
                        row,
                        UiAction::LevelBeesUniformly(true),
                        plus_label,
                        plus_variant,
                        11.0,
                        8.0,
                        5.0,
                    );
                });
        });
}

fn spawn_bee_inspector_card(
    parent: &mut ChildSpawnerCommands,
    catalog: &GameCatalog,
    save: &GameSaveState,
    ui: &UiState,
    bee: &roymed_core::types::OwnedBee,
    portraits: Option<&StudioPortraitCache>,
    artwork: Option<&UiArtworkCache>,
) {
    let lang = save.resolved_language();
    let Some(sp) = catalog.bee_species.get(&bee.species_id) else {
        return;
    };
    let next_xp = get_bee_xp_for_next_level(catalog, bee.level);
    let cur_xp = bee.xp.unwrap_or(0.0);
    let need_treats = get_treats_needed_for_next_level(catalog, bee);
    let treats_owned = get_item_count(catalog, save, ItemId::Treat);
    let star_owned = get_item_count(catalog, save, ItemId::StarTreat);
    let rj_owned = get_item_count(catalog, save, ItemId::RoyalJelly);
    let sj_owned = get_item_count(catalog, save, ItemId::StarJelly);
    let power_mult = get_bee_power_multiplier(catalog, bee, Some(save));

    let is_gifted = bee.gifted.unwrap_or(false);
    let rarity_col = rarity_color(sp.rarity);
    let card_bg = if is_gifted {
        UiPalette::BSS_CARD_GOLD
    } else {
        UiPalette::BSS_CARD_BG
    };
    let card_border = if is_gifted {
        UiPalette::BORDER_GOLD
    } else {
        bss_readable_accent(rarity_col)
    };

    parent
        .spawn((
            Node {
                width: Val::Percent(100.0),
                padding: UiRect::all(Val::Px(THEME.ui_design.space_3)),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(THEME.ui_design.space_2),
                border: UiRect::all(Val::Px(2.0)),
                border_radius: BorderRadius::all(Val::Px(THEME.ui_design.radius_md)),
                ..default()
            },
            BackgroundColor(card_bg),
            BorderColor::all(card_border),
        ))
        .with_children(|insp| {
            // Шапка с портретом пчелы и кнопками
            insp.spawn(Node {
                width: Val::Percent(100.0),
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                flex_wrap: FlexWrap::Wrap,
                row_gap: Val::Px(6.0),
                column_gap: Val::Px(THEME.ui_design.space_2),
                ..default()
            })
            .with_children(|hdr| {
                hdr.spawn(Node {
                    column_gap: Val::Px(THEME.ui_design.space_3),
                    align_items: AlignItems::Center,
                    flex_grow: 1.0,
                    flex_shrink: 1.0,
                    min_width: Val::Px(0.0),
                    ..default()
                })
                .with_children(|left| {
                    spawn_bee_portrait_3d(left, portraits, sp, is_gifted, 76.0, artwork);
                    left.spawn(Node {
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(4.0),
                        flex_shrink: 1.0,
                        min_width: Val::Px(0.0),
                        ..default()
                    })
                    .with_children(|title_col| {
                        spawn_label(
                            title_col,
                            match lang {
                                AppLanguage::Ru => {
                                    format!("{} (Ур.{})", bee_name(catalog, sp.id, lang), bee.level)
                                }
                                AppLanguage::En => {
                                    format!("{} (Lv.{})", bee_name(catalog, sp.id, lang), bee.level)
                                }
                            },
                            THEME.ui_design.font_subtitle,
                            bss_readable_accent(parse_theme_color_or(&sp.accent_color, rarity_col)),
                        );
                        title_col
                            .spawn(Node {
                                flex_wrap: FlexWrap::Wrap,
                                column_gap: Val::Px(6.0),
                                row_gap: Val::Px(4.0),
                                ..default()
                            })
                            .with_children(|badges| {
                                spawn_bss_pill(
                                    badges,
                                    rarity_short_label(sp.rarity, lang),
                                    UiPalette::BSS_CARD_SUBTLE,
                                    bss_readable_accent(rarity_col),
                                    THEME.ui_design.font_xs,
                                );
                                let bee_col = bee_color_ui(sp.color);
                                spawn_bss_pill(
                                    badges,
                                    bee_color_label(sp.color, lang),
                                    UiPalette::BSS_CARD_SUBTLE,
                                    bss_readable_accent(bee_col),
                                    THEME.ui_design.font_xs,
                                );
                                spawn_bss_pill(
                                    badges,
                                    match lang {
                                        AppLanguage::Ru => format!("Сила x{power_mult:.2}"),
                                        AppLanguage::En => format!("Power x{power_mult:.2}"),
                                    },
                                    UiPalette::BSS_CARD_GOLD,
                                    UiPalette::BSS_TEXT_DARK,
                                    THEME.ui_design.font_xs,
                                );
                            });
                    });
                });

                hdr.spawn(Node {
                    column_gap: Val::Px(6.0),
                    flex_shrink: 0.0,
                    ..default()
                })
                .with_children(|btns| {
                    spawn_action_button(
                        btns,
                        UiAction::StartSwapBee(bee.uid.clone()),
                        pick(lang, "Переставить", "Swap Cell"),
                        BtnVariant::Info,
                        THEME.ui_design.font_xs,
                        10.0,
                        5.0,
                    );
                    spawn_action_button(
                        btns,
                        UiAction::SelectBee(None),
                        pick(lang, "Закрыть", "Close"),
                        BtnVariant::BssLight,
                        THEME.ui_design.font_xs,
                        10.0,
                        5.0,
                    );
                });
            });

            // 3 ключевые характеристики крупно (тёмные тайлы на светлой карточке)
            let detailed = get_bee_detailed_stats(catalog, save, bee, None, 0.0);
            if let Some(ref d_stats) = detailed {
                insp.spawn(Node {
                    width: Val::Percent(100.0),
                    column_gap: Val::Px(THEME.ui_design.space_2),
                    row_gap: Val::Px(6.0),
                    flex_wrap: FlexWrap::Wrap,
                    ..default()
                })
                .with_children(|kpis| {
                    spawn_key_stat_tile(
                        kpis,
                        pick(lang, "Сбор / рейс", "Gather / trip"),
                        format_num_ui(d_stats.gather_per_trip, lang),
                        UiPalette::ACCENT_GREEN,
                    );
                    spawn_key_stat_tile(
                        kpis,
                        pick(lang, "Атака", "Attack"),
                        format!("{:.1}", d_stats.attack_damage),
                        UiPalette::POLLEN_RED,
                    );
                    spawn_key_stat_tile(
                        kpis,
                        pick(lang, "Переработка", "Convert / s"),
                        format!("{}/с", format_num_ui(d_stats.convert_rate_per_sec, lang)),
                        UiPalette::ACCENT_GOLD,
                    );
                });
            }

            // Токены способностей + сворачиваемый блок деталей
            spawn_ability_token_chips(insp, catalog, &sp.token_pool, false, lang, artwork);

            insp.spawn(Node {
                width: Val::Percent(100.0),
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                ..default()
            })
            .with_children(|det_row| {
                spawn_label(
                    det_row,
                    format!(
                        "{}: {}",
                        pick(lang, "Способность", "Ability"),
                        bee_ability_name(catalog, sp.id, lang)
                    ),
                    THEME.ui_design.font_sm,
                    UiPalette::BSS_TEXT_DARK,
                );
                spawn_action_button(
                    det_row,
                    UiAction::ToggleBeeDetails,
                    if ui.bee_details_expanded {
                        pick(lang, "Скрыть детали", "Hide Details")
                    } else {
                        pick(lang, "Подробнее...", "More Details...")
                    },
                    BtnVariant::BssLight,
                    THEME.ui_design.font_xs,
                    10.0,
                    4.0,
                );
            });

            if ui.bee_details_expanded {
                insp.spawn((
                    Node {
                        width: Val::Percent(100.0),
                        padding: UiRect::all(Val::Px(THEME.ui_design.space_2)),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(4.0),
                        border: UiRect::all(Val::Px(1.5)),
                        border_radius: BorderRadius::all(Val::Px(THEME.ui_design.radius_sm)),
                        ..default()
                    },
                    BackgroundColor(UiPalette::BSS_CARD_SUBTLE),
                    BorderColor::all(UiPalette::BSS_CARD_BORDER),
                ))
                .with_children(|det| {
                    if let Some(ref d_stats) = detailed {
                        spawn_label(
                            det,
                            match lang {
                                AppLanguage::Ru => format!(
                                    "Цикл: {:.2}с | Скорость: {:.0} px/с | Атака КД: {:.2}с | Способн.: x{:.2} ({:.1}с)",
                                    d_stats.gather_cycle_sec,
                                    d_stats.move_speed_px_sec,
                                    d_stats.attack_cooldown_sec,
                                    d_stats.ability_power_mult,
                                    d_stats.ability_cooldown_sec
                                ),
                                AppLanguage::En => format!(
                                    "Cycle: {:.2}s | Speed: {:.0} px/s | Atk CD: {:.2}s | Ability: x{:.2} ({:.1}s)",
                                    d_stats.gather_cycle_sec,
                                    d_stats.move_speed_px_sec,
                                    d_stats.attack_cooldown_sec,
                                    d_stats.ability_power_mult,
                                    d_stats.ability_cooldown_sec
                                ),
                            },
                            THEME.ui_design.font_xs,
                            UiPalette::BSS_TEXT_DARK,
                        );
                    }
                    spawn_label(
                        det,
                        bee_description(catalog, sp.id, lang),
                        THEME.ui_design.font_sm,
                        UiPalette::BSS_TEXT_MUTED,
                    );
                    spawn_colored_stat_lines(
                        det,
                        bee_ability_desc(catalog, sp.id, lang),
                        THEME.ui_design.font_sm,
                        false,
                    );
                    spawn_colored_stat_lines(
                        det,
                        &match lang {
                            AppLanguage::Ru => format!(
                                "Одарённость ({}): {}",
                                if is_gifted {
                                    "АКТИВЕН x1.5"
                                } else {
                                    "Неактивен"
                                },
                                bee_gifted_bonus_desc(catalog, sp.id, lang)
                            ),
                            AppLanguage::En => format!(
                                "Gifted ({}): {}",
                                if is_gifted {
                                    "ACTIVE x1.5"
                                } else {
                                    "Inactive"
                                },
                                bee_gifted_bonus_desc(catalog, sp.id, lang)
                            ),
                        },
                        THEME.ui_design.font_xs,
                        false,
                    );
                });
            }

            // XP и кормление (кораллово-лаймовая полоса BSS)
            if bee.level < catalog.constants.max_bee_level && next_xp.is_finite() {
                let xp_label = match lang {
                    AppLanguage::Ru => format!(
                        "Опыт: {} / {} (Нужно {} лак.)",
                        format_num_ui(cur_xp, lang),
                        format_num_ui(next_xp, lang),
                        need_treats
                    ),
                    AppLanguage::En => format!(
                        "XP: {} / {} (Next Lv: {} Treats)",
                        format_num_ui(cur_xp, lang),
                        format_num_ui(next_xp, lang),
                        need_treats
                    ),
                };
                spawn_bss_progress_bar(
                    insp,
                    (cur_xp / next_xp.max(1.0)) as f32,
                    22.0,
                    xp_label,
                    11.5,
                );
            } else {
                spawn_bss_pill(
                    insp,
                    pick(lang, "ДОСТИГНУТ МАКС. УРОВЕНЬ", "MAX LEVEL REACHED"),
                    UiPalette::BSS_CARD_GOLD,
                    UiPalette::BSS_TEXT_DARK,
                    12.0,
                );
            }

            insp.spawn(Node {
                flex_wrap: FlexWrap::Wrap,
                column_gap: Val::Px(6.0),
                row_gap: Val::Px(6.0),
                ..default()
            })
            .with_children(|feed_row| {
                let can_lvl = bee.level < catalog.constants.max_bee_level;
                spawn_action_button(
                    feed_row,
                    UiAction::FeedBeeTreats(bee.uid.clone(), 1),
                    pick(lang, "Дать 1 лакомство", "Feed 1 Treat"),
                    if can_lvl && treats_owned >= 1 {
                        BtnVariant::Primary
                    } else {
                        BtnVariant::Disabled
                    },
                    11.5,
                    8.0,
                    5.0,
                );
                spawn_action_button(
                    feed_row,
                    UiAction::FeedBeeTreats(bee.uid.clone(), 10),
                    pick(lang, "Дать 10", "Feed 10"),
                    if can_lvl && treats_owned >= 1 {
                        BtnVariant::Primary
                    } else {
                        BtnVariant::Disabled
                    },
                    11.5,
                    8.0,
                    5.0,
                );
                spawn_action_button(
                    feed_row,
                    UiAction::FeedBeeToNextLevel(bee.uid.clone()),
                    match lang {
                        AppLanguage::Ru => format!("След. ур. ({need_treats})"),
                        AppLanguage::En => format!("Next Lv ({need_treats})"),
                    },
                    if can_lvl && need_treats > 0 && treats_owned >= need_treats {
                        BtnVariant::BssBuyGold
                    } else {
                        BtnVariant::Disabled
                    },
                    11.5,
                    8.0,
                    5.0,
                );
                if !bee.gifted.unwrap_or(false) {
                    spawn_action_button(
                        feed_row,
                        UiAction::GiveBeeStarTreat(bee.uid.clone()),
                        match lang {
                            AppLanguage::Ru => format!("Звёздное лак. ({star_owned})"),
                            AppLanguage::En => format!("Star Treat ({star_owned})"),
                        },
                        if star_owned >= 1 {
                            BtnVariant::BssBuyGold
                        } else {
                            BtnVariant::Disabled
                        },
                        11.5,
                        8.0,
                        5.0,
                    );
                }
            });

            // Желе и Auto-Jelly Lab (для не-ивентовых пчёл)
            if sp.rarity != RarityTier::Event {
                insp.spawn(Node {
                    flex_wrap: FlexWrap::Wrap,
                    column_gap: Val::Px(6.0),
                    row_gap: Val::Px(6.0),
                    align_items: AlignItems::Center,
                    ..default()
                })
                .with_children(|jelly_row| {
                    spawn_3d_portrait_or_fallback(
                        jelly_row,
                        portraits,
                        PortraitKey::Item(ItemId::RoyalJelly),
                        28.0,
                        UiPalette::BORDER_BLUE,
                        false,
                        |w| {
                            spawn_resource_pip_icon(
                                w,
                                20.0,
                                ItemId::RoyalJelly,
                                UiPalette::ACCENT_BLUE,
                                artwork,
                            );
                        },
                    );
                    spawn_action_button(
                        jelly_row,
                        UiAction::TransformBeeJelly(bee.uid.clone(), JellyKind::RoyalJelly),
                        format!("{} ({rj_owned})", jelly_name(catalog, JellyKind::RoyalJelly, lang)),
                        if rj_owned >= 1 {
                            BtnVariant::Info
                        } else {
                            BtnVariant::Disabled
                        },
                        11.0,
                        8.0,
                        5.0,
                    );
                    spawn_3d_portrait_or_fallback(
                        jelly_row,
                        portraits,
                        PortraitKey::Item(ItemId::StarJelly),
                        28.0,
                        UiPalette::BORDER_GOLD,
                        false,
                        |w| {
                            spawn_resource_pip_icon(
                                w,
                                20.0,
                                ItemId::StarJelly,
                                UiPalette::ACCENT_GOLD,
                                artwork,
                            );
                        },
                    );
                    spawn_action_button(
                        jelly_row,
                        UiAction::TransformBeeJelly(bee.uid.clone(), JellyKind::StarJelly),
                        format!("{} ({sj_owned})", jelly_name(catalog, JellyKind::StarJelly, lang)),
                        if sj_owned >= 1 {
                            BtnVariant::BssBuyGold
                        } else {
                            BtnVariant::Disabled
                        },
                        11.0,
                        8.0,
                        5.0,
                    );
                });

                insp.spawn((
                    Node {
                        width: Val::Percent(100.0),
                        padding: UiRect::all(Val::Px(9.0)),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(6.0),
                        border: UiRect::all(Val::Px(1.5)),
                        border_radius: BorderRadius::all(Val::Px(8.0)),
                        ..default()
                    },
                    BackgroundColor(UiPalette::BSS_CARD_SUBTLE),
                    BorderColor::all(UiPalette::BSS_CARD_BORDER),
                ))
                .with_children(|auto_box| {
                    let auto_cnt = match ui.auto_jelly_kind {
                        JellyKind::RoyalJelly => rj_owned,
                        JellyKind::StarJelly => sj_owned,
                    };
                    let req_gifted = ui.auto_jelly_require_gifted
                        && !matches!(
                            ui.auto_jelly_target,
                            AutoJellyTarget::Preset(
                                AutoJellyPreset::Gifted
                                    | AutoJellyPreset::GiftedLegendaryPlus
                                    | AutoJellyPreset::GiftedOrMythic
                            )
                        );
                    let target_display =
                        auto_jelly_target_label(catalog, ui.auto_jelly_target, req_gifted, lang);
                    let budget_cap = ui.auto_jelly_max_attempts.min(auto_cnt);

                    auto_box
                        .spawn(Node {
                            width: Val::Percent(100.0),
                            justify_content: JustifyContent::SpaceBetween,
                            align_items: AlignItems::Center,
                            flex_wrap: FlexWrap::Wrap,
                            row_gap: Val::Px(4.0),
                            ..default()
                        })
                        .with_children(|hdr| {
                            spawn_label(
                                hdr,
                                match lang {
                                    AppLanguage::Ru => {
                                        format!("Авто-желе -> Цель: {target_display}")
                                    }
                                    AppLanguage::En => {
                                        format!("Auto-Jelly Lab -> Target: {target_display}")
                                    }
                                },
                                12.0,
                                UiPalette::BSS_TEXT_DARK,
                            );
                            spawn_bss_pill(
                                hdr,
                                match lang {
                                    AppLanguage::Ru => format!("Доступно: {auto_cnt}"),
                                    AppLanguage::En => format!("Avail: {auto_cnt}"),
                                },
                                UiPalette::BSS_CARD_BG,
                                UiPalette::BSS_TEXT_MUTED,
                                10.5,
                            );
                        });

                    // Row 1: Jelly kind + Max attempts budget + Gifted filter
                    auto_box
                        .spawn(Node {
                            flex_wrap: FlexWrap::Wrap,
                            column_gap: Val::Px(5.0),
                            row_gap: Val::Px(5.0),
                            align_items: AlignItems::Center,
                            ..default()
                        })
                        .with_children(|cfg_row| {
                            spawn_action_button(
                                cfg_row,
                                UiAction::SetAutoJellyKind(JellyKind::RoyalJelly),
                                match lang {
                                    AppLanguage::Ru => format!("Королев. ({rj_owned})"),
                                    AppLanguage::En => format!("Royal ({rj_owned})"),
                                },
                                if ui.auto_jelly_kind == JellyKind::RoyalJelly {
                                    BtnVariant::Info
                                } else {
                                    BtnVariant::BssLight
                                },
                                10.5,
                                7.0,
                                4.0,
                            );
                            spawn_action_button(
                                cfg_row,
                                UiAction::SetAutoJellyKind(JellyKind::StarJelly),
                                match lang {
                                    AppLanguage::Ru => format!("Звёздное ({sj_owned})"),
                                    AppLanguage::En => format!("Star ({sj_owned})"),
                                },
                                if ui.auto_jelly_kind == JellyKind::StarJelly {
                                    BtnVariant::BssBuyGold
                                } else {
                                    BtnVariant::BssLight
                                },
                                10.5,
                                7.0,
                                4.0,
                            );
                            spawn_label(
                                cfg_row,
                                pick(lang, "Макс:", "Max:"),
                                10.5,
                                UiPalette::BSS_TEXT_MUTED,
                            );
                            for (limit, label) in [
                                (10u64, "10"),
                                (50, "50"),
                                (100, "100"),
                                (250, "250"),
                                (10_000, pick(lang, "Все", "All")),
                            ] {
                                spawn_action_button(
                                    cfg_row,
                                    UiAction::SetAutoJellyMaxAttempts(limit),
                                    label,
                                    if ui.auto_jelly_max_attempts == limit {
                                        BtnVariant::BssBuyGold
                                    } else {
                                        BtnVariant::BssLight
                                    },
                                    10.5,
                                    6.0,
                                    4.0,
                                );
                            }
                            spawn_action_button(
                                cfg_row,
                                UiAction::ToggleAutoJellyRequireGifted,
                                if ui.auto_jelly_require_gifted {
                                    pick(lang, "Только одар.: ВКЛ", "Require Gifted: ON")
                                } else {
                                    pick(lang, "Только одар.: ВЫКЛ", "Require Gifted: OFF")
                                },
                                if ui.auto_jelly_require_gifted {
                                    BtnVariant::Primary
                                } else {
                                    BtnVariant::BssLight
                                },
                                10.5,
                                7.0,
                                4.0,
                            );
                        });

                    // Row 2: Target presets + Species selector toggle
                    auto_box
                        .spawn(Node {
                            flex_wrap: FlexWrap::Wrap,
                            column_gap: Val::Px(5.0),
                            row_gap: Val::Px(5.0),
                            align_items: AlignItems::Center,
                            ..default()
                        })
                        .with_children(|presets_row| {
                            for preset in [
                                AutoJellyPreset::Gifted,
                                AutoJellyPreset::EpicPlus,
                                AutoJellyPreset::LegendaryPlus,
                                AutoJellyPreset::GiftedLegendaryPlus,
                                AutoJellyPreset::Mythic,
                                AutoJellyPreset::GiftedOrMythic,
                            ] {
                                let tgt = AutoJellyTarget::Preset(preset);
                                spawn_action_button(
                                    presets_row,
                                    UiAction::SetAutoJellyTarget(tgt),
                                    auto_jelly_preset_label(preset, lang),
                                    if ui.auto_jelly_target == tgt {
                                        BtnVariant::BssBuyGold
                                    } else {
                                        BtnVariant::BssLight
                                    },
                                    10.5,
                                    6.0,
                                    4.0,
                                );
                            }
                            let is_species_tgt =
                                matches!(ui.auto_jelly_target, AutoJellyTarget::Species(_));
                            spawn_action_button(
                                presets_row,
                                UiAction::ToggleAutoJellySpeciesPicker,
                                if ui.auto_jelly_species_picker_open {
                                    pick(lang, "Выбрать вид [-]", "Pick Species [-]")
                                } else {
                                    pick(lang, "Выбрать вид [+]", "Pick Species [+]")
                                },
                                if is_species_tgt || ui.auto_jelly_species_picker_open {
                                    BtnVariant::Info
                                } else {
                                    BtnVariant::BssLight
                                },
                                THEME.ui_design.font_xs,
                                7.0,
                                4.0,
                            );
                        });

                    // Optional expandable specific species picker
                    if ui.auto_jelly_species_picker_open {
                        auto_box
                            .spawn((
                                Node {
                                    width: Val::Percent(100.0),
                                    padding: UiRect::all(Val::Px(6.0)),
                                    flex_wrap: FlexWrap::Wrap,
                                    column_gap: Val::Px(4.0),
                                    row_gap: Val::Px(4.0),
                                    border: UiRect::all(Val::Px(1.0)),
                                    border_radius: BorderRadius::all(Val::Px(THEME.ui_design.radius_sm)),
                                    ..default()
                                },
                                BackgroundColor(UiPalette::BSS_CARD_BG),
                                BorderColor::all(UiPalette::BSS_CARD_BORDER),
                            ))
                            .with_children(|grid| {
                                for candidate in &catalog.regular_bee_species_list {
                                    let short_lbl =
                                        bee_cell_short_name(catalog, candidate.id, lang);
                                    let has_gifted = save
                                        .bees
                                        .iter()
                                        .any(|b| b.species_id == candidate.id && b.gifted.unwrap_or(false));
                                    let tgt = AutoJellyTarget::Species(candidate.id);
                                    let is_selected = ui.auto_jelly_target == tgt;
                                    let mark = if has_gifted { "*" } else { "" };
                                    spawn_action_button(
                                        grid,
                                        UiAction::SetAutoJellyTarget(tgt),
                                        format!(
                                            "{short_lbl}{mark} ({})",
                                            rarity_short_label(candidate.rarity, lang)
                                        ),
                                        if is_selected {
                                            BtnVariant::BssBuyGold
                                        } else if has_gifted {
                                            BtnVariant::BssLight
                                        } else {
                                            BtnVariant::BssMint
                                        },
                                        THEME.ui_design.font_xs,
                                        6.0,
                                        3.0,
                                    );
                                }
                            });
                    }

                    // Run CTA
                    auto_box
                        .spawn(Node {
                            width: Val::Percent(100.0),
                            justify_content: JustifyContent::SpaceBetween,
                            align_items: AlignItems::Center,
                            flex_wrap: FlexWrap::Wrap,
                            row_gap: Val::Px(4.0),
                            ..default()
                        })
                        .with_children(|run_row| {
                            spawn_action_button(
                                run_row,
                                UiAction::RunAutoJelly(bee.uid.clone()),
                                if auto_cnt >= 1 {
                                    match lang {
                                        AppLanguage::Ru => format!(
                                            "Запустить авто-желе -> {target_display} (до {budget_cap})"
                                        ),
                                        AppLanguage::En => format!(
                                            "Run Auto-Jelly -> {target_display} (up to {budget_cap})"
                                        ),
                                    }
                                } else {
                                    pick(lang, "Нужно желе для авто-ролла", "Need Jelly to Auto-Roll")
                                        .to_string()
                                },
                                if auto_cnt >= 1 {
                                    BtnVariant::Primary
                                } else {
                                    BtnVariant::Disabled
                                },
                                11.5,
                                10.0,
                                5.0,
                            );
                        });

                    // Visual report of last Auto-Jelly run on this bee
                    if let Some(ref rep) = ui.auto_jelly_report {
                        if rep.bee_uid == bee.uid {
                            let res = &rep.result;
                            let (status_lbl, rep_bg, rep_border, title_col) = if res.matched {
                                (
                                    pick(lang, "ЦЕЛЬ ПОЙМАНА!", "MATCHED TARGET!"),
                                    UiPalette::BSS_CARD_ACTIVE,
                                    UiPalette::BORDER_GREEN,
                                    bss_readable_accent(UiPalette::ACCENT_GREEN),
                                )
                            } else {
                                (
                                    pick(lang, "ЛИМИТ / ЗАПАС ИСЧЕРПАН", "BUDGET / STOCK ENDED"),
                                    UiPalette::CARD_DANGER,
                                    UiPalette::BORDER_RED,
                                    bss_readable_accent(UiPalette::ACCENT_RED),
                                )
                            };
                            let after_name = res
                                .final_species
                                .as_ref()
                                .map(|s| bee_name(catalog, s.id, lang).to_string())
                                .unwrap_or_else(|| pick(lang, "Неизвестно", "Unknown").to_string());
                            let after_rarity = res
                                .final_species
                                .as_ref()
                                .map(|s| rarity_short_label(s.rarity, lang))
                                .unwrap_or("?");
                            let after_gifted = if res.became_gifted == Some(true) {
                                pick(lang, " [ОДАР.]", " [GIFTED]")
                            } else {
                                ""
                            };
                            let before_gifted = if rep.before_gifted {
                                pick(lang, " [ОДАР.]", " [GIFTED]")
                            } else {
                                ""
                            };

                            auto_box
                                .spawn((
                                    Node {
                                        width: Val::Percent(100.0),
                                        padding: UiRect::all(Val::Px(8.0)),
                                        flex_direction: FlexDirection::Column,
                                        row_gap: Val::Px(4.0),
                                        border: UiRect::all(Val::Px(1.5)),
                                        border_radius: BorderRadius::all(Val::Px(THEME.ui_design.radius_sm)),
                                        ..default()
                                    },
                                    BackgroundColor(rep_bg),
                                    BorderColor::all(rep_border),
                                ))
                                .with_children(|rep_card| {
                                    rep_card
                                        .spawn(Node {
                                            width: Val::Percent(100.0),
                                            justify_content: JustifyContent::SpaceBetween,
                                            align_items: AlignItems::Center,
                                            flex_wrap: FlexWrap::Wrap,
                                            ..default()
                                        })
                                        .with_children(|rh| {
                                            spawn_label(
                                                rh,
                                                match lang {
                                                    AppLanguage::Ru => format!(
                                                        "{status_lbl} ({} / {} попыток)",
                                                        res.attempts,
                                                        rep.budget_used.max(res.attempts as u64)
                                                    ),
                                                    AppLanguage::En => format!(
                                                        "{status_lbl} ({} / {} tries)",
                                                        res.attempts,
                                                        rep.budget_used.max(res.attempts as u64)
                                                    ),
                                                },
                                                11.5,
                                                title_col,
                                            );
                                            spawn_label(
                                                rh,
                                                match lang {
                                                    AppLanguage::Ru => format!(
                                                        "Цель: {} ({})",
                                                        rep.target_label,
                                                        jelly_name(catalog, rep.jelly_kind, lang)
                                                    ),
                                                    AppLanguage::En => format!(
                                                        "Target: {} ({})",
                                                        rep.target_label,
                                                        jelly_name(catalog, rep.jelly_kind, lang)
                                                    ),
                                                },
                                                10.5,
                                                UiPalette::BSS_TEXT_MUTED,
                                            );
                                        });

                                    spawn_label(
                                        rep_card,
                                        format!(
                                            "{}{}  ->  {}{} ({after_rarity})",
                                            rep.before_species_name,
                                            before_gifted,
                                            after_name,
                                            after_gifted
                                        ),
                                        11.5,
                                        UiPalette::BSS_TEXT_DARK,
                                    );

                                    // Rarity distribution summary
                                    rep_card
                                        .spawn(Node {
                                            flex_wrap: FlexWrap::Wrap,
                                            column_gap: Val::Px(6.0),
                                            row_gap: Val::Px(3.0),
                                            ..default()
                                        })
                                        .with_children(|dist| {
                                            for tier in [
                                                RarityTier::Rare,
                                                RarityTier::Epic,
                                                RarityTier::Legendary,
                                                RarityTier::Mythic,
                                            ] {
                                                let col = bss_readable_accent(rarity_color(tier));
                                                let cnt = res.rarity_counts.get(&tier).copied().unwrap_or(0);
                                                if cnt > 0 {
                                                    spawn_bss_pill(
                                                        dist,
                                                        format!(
                                                            "{}: {cnt}",
                                                            rarity_short_label(tier, lang)
                                                        ),
                                                        UiPalette::BSS_CARD_BG,
                                                        col,
                                                        THEME.ui_design.font_xs,
                                                    );
                                                }
                                            }
                                            if res.gifted_rolls > 0 {
                                                spawn_bss_pill(
                                                    dist,
                                                    match lang {
                                                        AppLanguage::Ru => {
                                                            format!("Одар.: {}", res.gifted_rolls)
                                                        }
                                                        AppLanguage::En => {
                                                            format!("Gifted: {}", res.gifted_rolls)
                                                        }
                                                    },
                                                    UiPalette::BSS_CARD_GOLD,
                                                    UiPalette::BSS_TEXT_DARK,
                                                    THEME.ui_design.font_xs,
                                                );
                                            }
                                        });

                                    // Last few rolls tape
                                    if !res.roll_history.is_empty() {
                                        let tape: Vec<String> = res
                                            .roll_history
                                            .iter()
                                            .map(|entry| {
                                                let short = bee_cell_short_name(
                                                    catalog,
                                                    entry.species_id,
                                                    lang,
                                                );
                                                let g = if entry.gifted { "*" } else { "" };
                                                format!("#{} {short}{g}", entry.attempt)
                                            })
                                            .collect();
                                        spawn_label(
                                            rep_card,
                                            match lang {
                                                AppLanguage::Ru => {
                                                    format!("Последние роллы: {}", tape.join(" -> "))
                                                }
                                                AppLanguage::En => {
                                                    format!("Recent rolls: {}", tape.join(" -> "))
                                                }
                                            },
                                            THEME.ui_design.font_xs,
                                            UiPalette::BSS_TEXT_MUTED,
                                        );
                                    }
                                });
                        }
                    }
                });
            }

            if let Some(ref fb) = ui.inspector_feedback {
                spawn_label(
                    insp,
                    fb,
                    THEME.ui_design.font_sm,
                    bss_readable_accent(UiPalette::ACCENT_GREEN),
                );
            }
        });
}

pub fn spawn_bee_index_tab(
    parent: &mut ChildSpawnerCommands,
    catalog: &GameCatalog,
    save: &GameSaveState,
    ui: &UiState,
    portraits: Option<&StudioPortraitCache>,
    artwork: Option<&UiArtworkCache>,
) {
    let lang = save.resolved_language();
    let summary = build_bee_index_summary(catalog, &save.bees);
    let gifted = get_gifted_bonuses(&save.bees);

    // 1. Заголовок индекса и сводка одарённых бонусов
    parent
        .spawn((
            Node {
                width: Val::Percent(100.0),
                padding: UiRect::all(Val::Px(12.0)),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(8.0),
                border: UiRect::all(Val::Px(1.5)),
                border_radius: BorderRadius::all(Val::Px(THEME.ui_design.radius_md)),
                ..default()
            },
            BackgroundColor(UiPalette::BSS_CARD_BG),
            BorderColor::all(UiPalette::BSS_CARD_BORDER),
        ))
        .with_children(|hdr_card| {
            hdr_card
                .spawn(Node {
                    width: Val::Percent(100.0),
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    flex_wrap: FlexWrap::Wrap,
                    row_gap: Val::Px(6.0),
                    ..default()
                })
                .with_children(|top| {
                    spawn_label(
                        top,
                        match lang {
                            AppLanguage::Ru => format!(
                                "Индекс пчёл | Виды: {}/{} | Одар. бонусы: {}/{}",
                                summary.discovered_count,
                                summary.total_species,
                                summary.gifted_unique_count,
                                summary.total_species
                            ),
                            AppLanguage::En => format!(
                                "Bee Index | Species: {}/{} | Gifted Bonuses: {}/{}",
                                summary.discovered_count,
                                summary.total_species,
                                summary.gifted_unique_count,
                                summary.total_species
                            ),
                        },
                        13.5,
                        UiPalette::BSS_TEXT_DARK,
                    );
                    spawn_bss_pill(
                        top,
                        match lang {
                            AppLanguage::Ru => format!(
                                "Сбор от одар. улья: +{:.0}%",
                                gifted.swarm_unique_gather_bonus * 100.0
                            ),
                            AppLanguage::En => format!(
                                "Swarm Gifted Gather: +{:.0}%",
                                gifted.swarm_unique_gather_bonus * 100.0
                            ),
                        },
                        UiPalette::BSS_CARD_ACTIVE,
                        UiPalette::BSS_TEXT_DARK,
                        11.0,
                    );
                });

            spawn_label_wrap(
                hdr_card,
                if summary.duplicate_gifted_bees_count > 0 {
                    match lang {
                        AppLanguage::Ru => format!(
                            "Примечание: одарённый бонус каждого вида действует для улья ОДИН раз (дубликаты не суммируются). Сейчас одарённых дублей: {} — личные статы x1.5 сохраняются.",
                            summary.duplicate_gifted_bees_count
                        ),
                        AppLanguage::En => format!(
                            "Note: Each species' Gifted Hive Bonus applies ONCE (not stacked by duplicates). You currently have {} duplicate gifted bee(s) — they keep x1.5 personal stats, while the hive bonus stays single.",
                            summary.duplicate_gifted_bees_count
                        ),
                    }
                } else {
                    pick(
                        lang,
                        "Примечание: одарённый бонус вида действует на улей ОДИН раз (дубликаты сохраняют x1.5 личных статов, но бонус улья не суммируется).",
                        "Note: Each species' Gifted Hive Bonus applies ONCE per hive (duplicates keep x1.5 personal stats, but the hive bonus never stacks).",
                    )
                    .to_string()
                },
                11.0,
                if summary.duplicate_gifted_bees_count > 0 {
                    bss_readable_accent(UiPalette::ACCENT_GOLD)
                } else {
                    UiPalette::BSS_TEXT_MUTED
                },
            );

            // Фильтры состояния
            hdr_card
                .spawn(Node {
                    flex_wrap: FlexWrap::Wrap,
                    column_gap: Val::Px(6.0),
                    row_gap: Val::Px(6.0),
                    ..default()
                })
                .with_children(|filters| {
                    for (flt, lbl) in [
                        (BeeIndexFilter::All, pick(lang, "Все виды", "All Species")),
                        (BeeIndexFilter::Owned, pick(lang, "Есть в улье", "Owned")),
                        (BeeIndexFilter::Missing, pick(lang, "Отсутствуют", "Not Owned")),
                        (
                            BeeIndexFilter::Gifted,
                            pick(lang, "Одар. бонус активен", "Gifted Bonus Active"),
                        ),
                        (
                            BeeIndexFilter::DuplicateGifted,
                            pick(lang, "Одар. дубликаты", "Duplicated Gifted"),
                        ),
                    ] {
                        spawn_action_button(
                            filters,
                            UiAction::SetBeeIndexFilter(flt),
                            lbl,
                            if ui.bee_index_filter == flt {
                                BtnVariant::BssBuyGold
                            } else {
                                BtnVariant::BssLight
                            },
                            11.0,
                            8.0,
                            4.0,
                        );
                    }
                });

            // Фильтры по редкости
            hdr_card
                .spawn(Node {
                    flex_wrap: FlexWrap::Wrap,
                    column_gap: Val::Px(5.0),
                    row_gap: Val::Px(5.0),
                    ..default()
                })
                .with_children(|r_row| {
                    spawn_action_button(
                        r_row,
                        UiAction::SetBeeIndexRarityFilter(None),
                        pick(lang, "Все редкости", "All Rarities"),
                        if ui.bee_index_rarity_filter.is_none() {
                            BtnVariant::Info
                        } else {
                            BtnVariant::BssLight
                        },
                        THEME.ui_design.font_xs,
                        8.0,
                        4.0,
                    );
                    for rar in [
                        RarityTier::Common,
                        RarityTier::Rare,
                        RarityTier::Epic,
                        RarityTier::Legendary,
                        RarityTier::Mythic,
                        RarityTier::Event,
                    ] {
                        spawn_action_button(
                            r_row,
                            UiAction::SetBeeIndexRarityFilter(Some(rar)),
                            roymed_core::i18n::rarity_label(rar, lang),
                            if ui.bee_index_rarity_filter == Some(rar) {
                                BtnVariant::Info
                            } else {
                                BtnVariant::BssLight
                            },
                            THEME.ui_design.font_xs,
                            8.0,
                            4.0,
                        );
                    }
                });
        });

    // 2. Карточки всех видов пчёл
    let filtered: Vec<_> = summary
        .entries
        .iter()
        .filter(|entry| {
            let match_filter = match ui.bee_index_filter {
                BeeIndexFilter::All => true,
                BeeIndexFilter::Owned => entry.owned_count > 0,
                BeeIndexFilter::Missing => entry.owned_count == 0,
                BeeIndexFilter::Gifted => entry.gifted_bonus_active,
                BeeIndexFilter::DuplicateGifted => entry.is_duplicate_gifted,
            };
            let match_rarity = ui
                .bee_index_rarity_filter
                .is_none_or(|r| entry.species.rarity == r);
            match_filter && match_rarity
        })
        .collect();

    if filtered.is_empty() {
        parent
            .spawn((
                Node {
                    width: Val::Percent(100.0),
                    padding: UiRect::all(Val::Px(14.0)),
                    border: UiRect::all(Val::Px(1.5)),
                    border_radius: BorderRadius::all(Val::Px(8.0)),
                    ..default()
                },
                BackgroundColor(UiPalette::BSS_CARD_BG),
                BorderColor::all(UiPalette::BSS_CARD_BORDER),
            ))
            .with_children(|empty| {
                spawn_label(
                    empty,
                    pick(
                        lang,
                        "Нет видов пчёл, подходящих под выбранные фильтры.",
                        "No bee species match the selected filters.",
                    ),
                    12.5,
                    UiPalette::BSS_TEXT_MUTED,
                );
            });
        return;
    }

    for entry in filtered {
        let sp = &entry.species;
        let rarity_col = rarity_color(sp.rarity);
        let color_col = bee_color_ui(sp.color);
        let border_col = if entry.gifted_bonus_active {
            UiPalette::BORDER_GOLD
        } else {
            bss_readable_accent(rarity_col)
        };
        let card_bg = if entry.gifted_bonus_active {
            UiPalette::BSS_CARD_GOLD
        } else {
            UiPalette::BSS_CARD_BG
        };

        parent
            .spawn((
                Node {
                    width: Val::Percent(100.0),
                    padding: UiRect::all(Val::Px(THEME.ui_design.space_3)),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(THEME.ui_design.space_2),
                    border: UiRect::all(Val::Px(2.0)),
                    border_radius: BorderRadius::all(Val::Px(THEME.ui_design.radius_md)),
                    ..default()
                },
                BackgroundColor(card_bg),
                BorderColor::all(border_col),
            ))
            .with_children(|card| {
                // Шапка карточки вида с портретом и редкостью
                card.spawn(Node {
                    width: Val::Percent(100.0),
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    flex_wrap: FlexWrap::Wrap,
                    row_gap: Val::Px(6.0),
                    column_gap: Val::Px(THEME.ui_design.space_2),
                    ..default()
                })
                .with_children(|top| {
                    top.spawn(Node {
                        column_gap: Val::Px(THEME.ui_design.space_2),
                        align_items: AlignItems::Center,
                        flex_grow: 1.0,
                        flex_shrink: 1.0,
                        min_width: Val::Px(0.0),
                        ..default()
                    })
                    .with_children(|left| {
                        spawn_bee_portrait_3d(
                            left,
                            portraits,
                            sp,
                            entry.gifted_bonus_active,
                            74.0,
                            artwork,
                        );
                        left.spawn(Node {
                            flex_direction: FlexDirection::Column,
                            row_gap: Val::Px(4.0),
                            flex_grow: 1.0,
                            flex_shrink: 1.0,
                            min_width: Val::Px(120.0),
                            ..default()
                        })
                        .with_children(|title_col| {
                            spawn_label(
                                title_col,
                                bee_name(catalog, sp.id, lang),
                                THEME.ui_design.font_subtitle,
                                bss_readable_accent(parse_theme_color_or(
                                    &sp.accent_color,
                                    rarity_col,
                                )),
                            );
                            title_col
                                .spawn(Node {
                                    flex_wrap: FlexWrap::Wrap,
                                    column_gap: Val::Px(6.0),
                                    row_gap: Val::Px(4.0),
                                    ..default()
                                })
                                .with_children(|b_row| {
                                    spawn_bss_pill(
                                        b_row,
                                        rarity_short_label(sp.rarity, lang),
                                        UiPalette::BSS_CARD_SUBTLE,
                                        bss_readable_accent(rarity_col),
                                        THEME.ui_design.font_xs,
                                    );
                                    spawn_bss_pill(
                                        b_row,
                                        bee_color_label(sp.color, lang),
                                        UiPalette::BSS_CARD_SUBTLE,
                                        bss_readable_accent(color_col),
                                        THEME.ui_design.font_xs,
                                    );
                                });
                        });
                    });

                    top.spawn(Node {
                        flex_wrap: FlexWrap::Wrap,
                        column_gap: Val::Px(5.0),
                        row_gap: Val::Px(4.0),
                        ..default()
                    })
                    .with_children(|status_row| {
                        if entry.owned_count > 0 {
                            spawn_bss_pill(
                                status_row,
                                match lang {
                                    AppLanguage::Ru => format!("В улье: x{}", entry.owned_count),
                                    AppLanguage::En => format!("In Hive: x{}", entry.owned_count),
                                },
                                UiPalette::BSS_CARD_ACTIVE,
                                UiPalette::BSS_TEXT_DARK,
                                THEME.ui_design.font_xs,
                            );
                        } else {
                            spawn_bss_pill(
                                status_row,
                                pick(lang, "Нет в улье", "Not in Hive"),
                                UiPalette::BSS_CARD_SUBTLE,
                                UiPalette::BSS_TEXT_MUTED,
                                THEME.ui_design.font_xs,
                            );
                        }

                        if entry.is_duplicate_gifted {
                            spawn_bss_pill(
                                status_row,
                                match lang {
                                    AppLanguage::Ru => format!(
                                        "Одар. бонус: активен (одар. х{})",
                                        entry.gifted_count
                                    ),
                                    AppLanguage::En => format!(
                                        "Gifted Bonus: Active (Gifted x{})",
                                        entry.gifted_count
                                    ),
                                },
                                UiPalette::BSS_CARD_GOLD,
                                UiPalette::BSS_TEXT_DARK,
                                THEME.ui_design.font_xs,
                            );
                        } else if entry.gifted_bonus_active {
                            spawn_bss_pill(
                                status_row,
                                pick(lang, "Одар. бонус: активен", "Gifted Bonus: Active"),
                                UiPalette::BSS_CARD_ACTIVE,
                                UiPalette::BSS_TEXT_DARK,
                                THEME.ui_design.font_xs,
                            );
                        } else {
                            spawn_bss_pill(
                                status_row,
                                pick(lang, "Одар. бонус: неактивен", "Gifted Bonus: Inactive"),
                                UiPalette::BSS_CARD_SUBTLE,
                                UiPalette::BSS_TEXT_MUTED,
                                THEME.ui_design.font_xs,
                            );
                        }
                    });
                });

                // 3 ключевых базовых стата крупно
                card.spawn(Node {
                    width: Val::Percent(100.0),
                    column_gap: Val::Px(THEME.ui_design.space_2),
                    row_gap: Val::Px(6.0),
                    flex_wrap: FlexWrap::Wrap,
                    ..default()
                })
                .with_children(|kpis| {
                    spawn_key_stat_tile(
                        kpis,
                        pick(lang, "Баз. сбор", "Base Gather"),
                        format!("{:.0}", sp.gather_amount),
                        UiPalette::ACCENT_GOLD,
                    );
                    spawn_key_stat_tile(
                        kpis,
                        pick(lang, "Скорость", "Speed"),
                        format!("x{:.2}", sp.gather_speed),
                        UiPalette::ACCENT_BLUE,
                    );
                    spawn_key_stat_tile(
                        kpis,
                        pick(lang, "КД способн.", "Ability CD"),
                        format!("{:.1}с", sp.ability_cooldown),
                        UiPalette::ACCENT_MYTHIC,
                    );
                });

                // Способности (описание показывается только при наведении на чип способности)
                spawn_ability_token_chips(card, catalog, &sp.token_pool, false, lang, artwork);

                let gifted_desc = bee_gifted_bonus_desc(catalog, sp.id, lang);
                let gifted_note = if entry.is_duplicate_gifted {
                    match lang {
                        AppLanguage::Ru => format!(
                            "Одар. бонус (активен, одар. x{}): {gifted_desc}",
                            entry.gifted_count
                        ),
                        AppLanguage::En => format!(
                            "Gifted Bonus (Active, Gifted x{}): {gifted_desc}",
                            entry.gifted_count
                        ),
                    }
                } else if entry.gifted_bonus_active {
                    match lang {
                        AppLanguage::Ru => format!("Одар. бонус (активен): {gifted_desc}"),
                        AppLanguage::En => format!("Gifted Bonus (Active): {gifted_desc}"),
                    }
                } else {
                    match lang {
                        AppLanguage::Ru => format!("Одар. бонус (неактивен): {gifted_desc}"),
                        AppLanguage::En => format!("Gifted Bonus (Inactive): {gifted_desc}"),
                    }
                };
                spawn_colored_stat_lines(card, &gifted_note, THEME.ui_design.font_xs, false);
            });
    }
}

//! Всплывающие системные экраны: Pause Modal и Entity Inspect Popover.

use bevy::prelude::*;
use roymed_core::catalog::GameCatalog;
use roymed_core::i18n::{boss_name, boss_title, mastery_rank_title, mob_name, pick};
use roymed_core::logic::{
    build_boss_inspect_drops_localized, build_mob_inspect_drops_localized,
    get_collection_progress, get_mastery_rank_summary, get_scaled_boss_max_hp,
    get_scaled_mob_stats, InspectDropCategory, InspectDropEntry,
};
use roymed_core::types::{AppLanguage, EntityInspectKind, GameSaveState};

use crate::audio::SoundEngineState;
use crate::i18n::{format_num_ui, language_button_label};
use crate::render::{EntityInfoHotspot, PortraitKey, StudioPortraitCache};
use crate::theme::{parse_theme_color_or, GraphicsSettings, THEME};

use super::artwork::UiArtworkCache;
use super::common::{
    spawn_3d_portrait_or_fallback, spawn_action_button, spawn_badge, spawn_entity_portrait,
    spawn_label, spawn_label_shadowed, spawn_rank_crest_icon, BtnVariant, UiPalette,
};
use super::{animated_panel_components, UiAction, UiState};

pub fn spawn_pause_modal(
    root: &mut ChildSpawnerCommands,
    catalog: &GameCatalog,
    save: &GameSaveState,
    ui: &UiState,
    sound_state: &SoundEngineState,
    graphics: &GraphicsSettings,
    artwork: Option<&UiArtworkCache>,
) {
    let lang = save.resolved_language();
    let mastery = get_mastery_rank_summary(catalog, Some(save)).ok();
    let progress = get_collection_progress(catalog, Some(save));
    let d = THEME.ui_design;

    root.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(0.0),
            top: Val::Px(0.0),
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            padding: UiRect::all(Val::Px(d.space_4)),
            ..default()
        },
        BackgroundColor(UiPalette::BACKDROP),
    ))
    .with_children(|backdrop| {
        backdrop
            .spawn((
                animated_panel_components(ui.animate_modal_open),
                Node {
                    width: Val::Px(640.0),
                    max_width: Val::Percent(d.modal_max_width_pct),
                    flex_direction: FlexDirection::Column,
                    padding: UiRect::all(Val::Px(d.space_4)),
                    row_gap: Val::Px(d.space_3),
                    border: UiRect::new(Val::Px(3.0), Val::Px(3.0), Val::Px(3.0), Val::Px(6.0)),
                    border_radius: BorderRadius::all(Val::Px(d.radius_lg)),
                    ..default()
                },
                BackgroundColor(UiPalette::PANEL_BG),
                BorderColor::all(UiPalette::BORDER_GOLD),
            ))
            .with_children(|modal| {
                modal
                    .spawn(Node {
                        width: Val::Percent(100.0),
                        justify_content: JustifyContent::SpaceBetween,
                        align_items: AlignItems::Center,
                        flex_wrap: FlexWrap::Wrap,
                        row_gap: Val::Px(d.space_2),
                        ..default()
                    })
                    .with_children(|hdr| {
                        spawn_label(
                            hdr,
                            pick(lang, "ПАУЗА И НАСТРОЙКИ", "PAUSE & SETTINGS"),
                            d.font_title,
                            UiPalette::ACCENT_GOLD,
                        );
                        if let Some(ref m) = mastery {
                            let col = parse_theme_color_or(&m.rank.color, UiPalette::ACCENT_GOLD);
                            hdr.spawn(Node {
                                align_items: AlignItems::Center,
                                column_gap: Val::Px(8.0),
                                ..default()
                            })
                            .with_children(|rank_row| {
                                spawn_rank_crest_icon(rank_row, 24.0, col, artwork);
                                spawn_badge(
                                    rank_row,
                                    format!(
                                        "{} {}: {}",
                                        pick(lang, "Ранг", "Rank"),
                                        m.rank.rank,
                                        mastery_rank_title(catalog, m.rank.rank, lang)
                                    ),
                                    UiPalette::CARD_GOLD,
                                    col,
                                    col,
                                    d.font_xs,
                                );
                            });
                        }
                    });

                // Статистика забега и коллекции
                modal
                    .spawn((
                        Node {
                            width: Val::Percent(100.0),
                            padding: UiRect::all(Val::Px(d.space_3)),
                            flex_direction: FlexDirection::Column,
                            row_gap: Val::Px(d.space_2),
                            border: UiRect::all(Val::Px(2.0)),
                            border_radius: BorderRadius::all(Val::Px(d.radius_md)),
                            ..default()
                        },
                        BackgroundColor(UiPalette::CARD_BG),
                        BorderColor::all(UiPalette::BORDER_WOOD),
                    ))
                    .with_children(|stats| {
                        let summary_line = match lang {
                            AppLanguage::Ru => format!(
                                "Всего мёда: {} | Всего пыльцы: {} | Пчёлы: {}/{}",
                                format_num_ui(save.stats.total_honey, lang),
                                format_num_ui(save.stats.total_pollen, lang),
                                save.bees.len(),
                                save.hive_slots
                            ),
                            AppLanguage::En => format!(
                                "Total Honey: {} | Total Pollen: {} | Bees: {}/{}",
                                format_num_ui(save.stats.total_honey, lang),
                                format_num_ui(save.stats.total_pollen, lang),
                                save.bees.len(),
                                save.hive_slots
                            ),
                        };
                        spawn_label(stats, summary_line, d.font_body, UiPalette::TEXT);

                        let details_line = match lang {
                            AppLanguage::Ru => format!(
                                "Взмахи: {} | Способности: {} | Боссы: {} | Коллекция: {:.0}%",
                                save.stats.tool_swings,
                                save.stats.abilities_triggered,
                                save.stats.bosses_defeated.unwrap_or(0),
                                progress.overall_percent
                            ),
                            AppLanguage::En => format!(
                                "Swings: {} | Abilities: {} | Bosses: {} | Collection: {:.0}%",
                                save.stats.tool_swings,
                                save.stats.abilities_triggered,
                                save.stats.bosses_defeated.unwrap_or(0),
                                progress.overall_percent
                            ),
                        };
                        spawn_label(stats, details_line, d.font_sm, UiPalette::TEXT_MUTED);
                    });

                // Настройки (включая облегчённый пресет графики)
                modal
                    .spawn(Node {
                        flex_wrap: FlexWrap::Wrap,
                        column_gap: Val::Px(d.space_2),
                        row_gap: Val::Px(d.space_2),
                        ..default()
                    })
                    .with_children(|toggles| {
                        let shake_on = save.screen_shake.unwrap_or(true);
                        let ctm_on = save.click_to_move.unwrap_or(false);
                        spawn_action_button(
                            toggles,
                            UiAction::ToggleMute,
                            if sound_state.is_muted() {
                                pick(lang, "Звук: ВЫКЛ", "Audio: MUTED")
                            } else {
                                pick(lang, "Звук: ВКЛ", "Audio: ON")
                            },
                            if sound_state.is_muted() {
                                BtnVariant::Danger
                            } else {
                                BtnVariant::Primary
                            },
                            d.font_sm,
                            12.0,
                            8.0,
                        );
                        spawn_action_button(
                            toggles,
                            UiAction::ToggleScreenShake,
                            if shake_on {
                                pick(lang, "Тряска экрана: ВКЛ", "Screen Shake: ON")
                            } else {
                                pick(lang, "Тряска экрана: ВЫКЛ", "Screen Shake: OFF")
                            },
                            if shake_on {
                                BtnVariant::Primary
                            } else {
                                BtnVariant::Ghost
                            },
                            d.font_sm,
                            12.0,
                            8.0,
                        );
                        spawn_action_button(
                            toggles,
                            UiAction::ToggleClickToMove,
                            if ctm_on {
                                pick(lang, "Клик-движение: ВКЛ", "Click-to-Move: ON")
                            } else {
                                pick(lang, "Клик-движение: ВЫКЛ", "Click-to-Move: OFF")
                            },
                            if ctm_on {
                                BtnVariant::Primary
                            } else {
                                BtnVariant::Ghost
                            },
                            d.font_sm,
                            12.0,
                            8.0,
                        );
                        spawn_action_button(
                            toggles,
                            UiAction::ToggleGraphicsPreset,
                            if graphics.low_preset {
                                pick(lang, "Графика: Низкая (FPS+)", "Graphics: Low (FPS+)")
                            } else {
                                pick(lang, "Графика: Стандарт", "Graphics: Standard")
                            },
                            if graphics.low_preset {
                                BtnVariant::Info
                            } else {
                                BtnVariant::Primary
                            },
                            d.font_sm,
                            12.0,
                            8.0,
                        );
                        spawn_action_button(
                            toggles,
                            UiAction::ToggleLanguage,
                            language_button_label(lang),
                            BtnVariant::Info,
                            d.font_sm,
                            12.0,
                            8.0,
                        );
                        spawn_action_button(
                            toggles,
                            UiAction::ManualSave,
                            pick(lang, "Сохранить сейчас", "Save Now"),
                            BtnVariant::Info,
                            d.font_sm,
                            12.0,
                            8.0,
                        );
                    });

                if let Some(ref notice) = ui.save_notice {
                    spawn_label(modal, notice, d.font_sm, UiPalette::ACCENT_GREEN);
                }

                // Управление
                modal
                    .spawn((
                        Node {
                            width: Val::Percent(100.0),
                            padding: UiRect::all(Val::Px(d.space_3)),
                            flex_direction: FlexDirection::Column,
                            row_gap: Val::Px(d.space_1),
                            border: UiRect::all(Val::Px(1.5)),
                            border_radius: BorderRadius::all(Val::Px(d.radius_md)),
                            ..default()
                        },
                        BackgroundColor(UiPalette::PANEL_SUBTLE),
                        BorderColor::all(UiPalette::BORDER_WOOD),
                    ))
                    .with_children(|help| {
                        spawn_label(
                            help,
                            pick(
                                lang,
                                "Движение: WASD/Стрелки | Прыжок: удерж. Пробел | Взмах: ЛКМ / удерж. Q | [T] Авто-взмах",
                                "Move: WASD/Arrows | Hold Space: Jump | Swing: LMB / Hold Q | [T] Auto-Swing",
                            ),
                            d.font_xs,
                            UiPalette::TEXT,
                        );
                        spawn_label(
                            help,
                            pick(
                                lang,
                                "Камера: [Shift] Shift Lock | ПКМ/СКМ — Обзор | Колесо / (-/=) — Зум | , / . — Поворот 45° | PgUp/PgDn — Наклон | [V] За спину",
                                "Camera: [Shift] Shift Lock | RMB/MMB Orbit | Wheel / (-/=) Zoom | ,/. Turn 45° | PgUp/PgDn Pitch | [V] Behind Hero",
                            ),
                            d.font_xs,
                            UiPalette::TEXT_MUTED,
                        );
                        spawn_label(
                            help,
                            pick(
                                lang,
                                "Действия: [E]/[F] Взаимодействие | [R] Спринклер | [C] Мёд | Меню: [H] Улей [G] Карта [J] Пчёлы [K] Значки [B] Магазин [I] Сумка | [1-0] | [Esc/P]",
                                "Actions: [E]/[F] Interact | [R] Sprinkler | [C] Convert | Menus: [H] Hive [G] Map [J] Bees [K] Badges [B] Shop [I] Bag | [1-0] | [Esc/P]",
                            ),
                            d.font_xs,
                            UiPalette::TEXT_MUTED,
                        );
                    });

                // Сброс прогресса с подтверждением + Главные кнопки
                modal
                    .spawn(Node {
                        width: Val::Percent(100.0),
                        justify_content: JustifyContent::SpaceBetween,
                        align_items: AlignItems::Center,
                        flex_wrap: FlexWrap::Wrap,
                        row_gap: Val::Px(d.space_2),
                        ..default()
                    })
                    .with_children(|footer| {
                        footer
                            .spawn(Node {
                                column_gap: Val::Px(d.space_2),
                                ..default()
                            })
                            .with_children(|left| {
                                spawn_action_button(
                                    left,
                                    UiAction::ResumeGame,
                                    pick(lang, "Продолжить", "Resume"),
                                    BtnVariant::Buy,
                                    d.font_body,
                                    16.0,
                                    8.0,
                                );
                            });

                        if ui.confirm_reset {
                            footer
                                .spawn(Node {
                                    column_gap: Val::Px(d.space_2),
                                    ..default()
                                })
                                .with_children(|conf| {
                                    spawn_action_button(
                                        conf,
                                        UiAction::ConfirmResetProgress,
                                        pick(lang, "ПОДТВЕРДИТЬ СБРОС", "CONFIRM WIPE"),
                                        BtnVariant::Danger,
                                        d.font_xs,
                                        10.0,
                                        7.0,
                                    );
                                    spawn_action_button(
                                        conf,
                                        UiAction::AskResetConfirm(false),
                                        pick(lang, "Отмена", "Cancel"),
                                        BtnVariant::Ghost,
                                        d.font_xs,
                                        10.0,
                                        7.0,
                                    );
                                });
                        } else {
                            spawn_action_button(
                                footer,
                                UiAction::AskResetConfirm(true),
                                pick(lang, "Сбросить прогресс", "Reset Progress"),
                                BtnVariant::Danger,
                                d.font_xs,
                                12.0,
                                8.0,
                            );
                        }
                    });
            });
    });
}

pub fn spawn_entity_inspect_popover(
    root: &mut ChildSpawnerCommands,
    catalog: &GameCatalog,
    hotspot: &EntityInfoHotspot,
    kind: EntityInspectKind,
    lang: AppLanguage,
    portraits: Option<&StudioPortraitCache>,
) {
    let d = THEME.ui_design;
    root.spawn((
        Node {
            position_type: PositionType::Absolute,
            right: Val::Px(18.0),
            top: Val::Px(96.0),
            width: Val::Px(350.0),
            max_width: Val::Percent(d.modal_max_width_pct),
            padding: UiRect::all(Val::Px(d.space_3)),
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(d.space_2),
            border: UiRect::new(Val::Px(2.0), Val::Px(2.0), Val::Px(2.0), Val::Px(4.0)),
            border_radius: BorderRadius::all(Val::Px(d.radius_md)),
            ..default()
        },
        BackgroundColor(UiPalette::PANEL_BG),
        BorderColor::all(UiPalette::BORDER_GOLD),
    ))
    .with_children(|card| {
        card.spawn(Node {
            width: Val::Percent(100.0),
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Center,
            ..default()
        })
        .with_children(|hdr| {
            let tag = if hotspot.is_boss {
                pick(lang, "БОСС", "BOSS")
            } else {
                pick(lang, "МОБ", "MOB")
            };
            let tag_col = if hotspot.is_boss {
                UiPalette::ACCENT_RED
            } else {
                UiPalette::ACCENT_GOLD
            };
            hdr.spawn(Node {
                align_items: AlignItems::Center,
                column_gap: Val::Px(7.0),
                ..default()
            })
            .with_children(|title_row| {
                let pkey = match kind {
                    EntityInspectKind::Mob(m) => PortraitKey::Mob(m),
                    EntityInspectKind::Boss(b) => PortraitKey::Boss(b),
                };
                spawn_3d_portrait_or_fallback(
                    title_row,
                    portraits,
                    pkey,
                    48.0,
                    tag_col,
                    hotspot.is_boss,
                    |fb| {
                        spawn_entity_portrait(fb, 34.0, kind, tag_col);
                    },
                );
                spawn_label_shadowed(
                    title_row,
                    format!("[{tag}] {}{}", pick(lang, "Ур.", "Lv."), hotspot.level),
                    d.font_sm,
                    tag_col,
                );
            });
            spawn_action_button(
                hdr,
                UiAction::CloseInspectEntity,
                "X",
                BtnVariant::Danger,
                d.font_xs,
                8.0,
                4.0,
            );
        });

        match kind {
            EntityInspectKind::Mob(mob_kind) => {
                if let Some(def) = catalog.entities.mobs.get(&mob_kind) {
                    let scaled = get_scaled_mob_stats(def, hotspot.level);
                    let drops = build_mob_inspect_drops_localized(catalog, def, hotspot.level, lang);
                    spawn_label(card, mob_name(catalog, mob_kind, lang), d.font_subtitle, UiPalette::TEXT);
                    let stats_str = match lang {
                        AppLanguage::Ru => format!(
                            "ХП: {} | Урон: {} | Респавн: {:.0}с",
                            format_num_ui(scaled.max_hp, lang),
                            format_num_ui(scaled.damage, lang),
                            def.respawn_sec
                        ),
                        AppLanguage::En => format!(
                            "HP: {} | DMG: {} | Respawn: {:.0}s",
                            format_num_ui(scaled.max_hp, lang),
                            format_num_ui(scaled.damage, lang),
                            def.respawn_sec
                        ),
                    };
                    spawn_label(card, stats_str, d.font_xs, UiPalette::TEXT_MUTED);
                    spawn_inspect_drop_list(card, &drops, lang);
                }
            }
            EntityInspectKind::Boss(boss_kind) => {
                if let Some(def) = catalog.boss_by_id.get(&boss_kind) {
                    let scaled_hp = get_scaled_boss_max_hp(def.base_hp, hotspot.level);
                    let drops =
                        build_boss_inspect_drops_localized(catalog, def, hotspot.level, lang);
                    spawn_label(
                        card,
                        format!(
                            "{} — {}",
                            boss_name(catalog, boss_kind, lang),
                            boss_title(catalog, boss_kind, lang)
                        ),
                        d.font_subtitle,
                        UiPalette::TEXT,
                    );
                    let stats_str = match lang {
                        AppLanguage::Ru => format!(
                            "ХП: {} | Урон: {} | Респавн: {:.0}с",
                            format_num_ui(scaled_hp, lang),
                            format_num_ui(def.damage, lang),
                            def.respawn_sec
                        ),
                        AppLanguage::En => format!(
                            "HP: {} | DMG: {} | Respawn: {:.0}s",
                            format_num_ui(scaled_hp, lang),
                            format_num_ui(def.damage, lang),
                            def.respawn_sec
                        ),
                    };
                    spawn_label(card, stats_str, d.font_xs, UiPalette::TEXT_MUTED);
                    spawn_inspect_drop_list(card, &drops, lang);
                }
            }
        }
    });
}

fn format_drop_chance_pct(chance: f64) -> String {
    let pct = (chance * 100.0).clamp(0.0, 100.0);
    if pct >= 99.95 {
        "100%".to_string()
    } else if pct >= 10.0 {
        format!("{:.0}%", pct)
    } else if pct >= 1.0 {
        format!("{:.1}%", pct)
    } else {
        format!("{:.2}%", pct)
    }
}

fn spawn_inspect_drop_list(
    card: &mut ChildSpawnerCommands,
    drops: &[InspectDropEntry],
    lang: AppLanguage,
) {
    let d = THEME.ui_design;
    spawn_label(
        card,
        pick(
            lang,
            "Таблица лута (Частый -> Редкий):",
            "Loot Table (Common -> Rare):",
        ),
        d.font_xs,
        UiPalette::ACCENT_GOLD,
    );
    card.spawn((
        Node {
            width: Val::Percent(100.0),
            max_height: Val::Px(260.0),
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(d.space_1),
            overflow: Overflow::scroll_y(),
            padding: UiRect::all(Val::Px(d.space_2)),
            border: UiRect::all(Val::Px(1.5)),
            border_radius: BorderRadius::all(Val::Px(d.radius_sm)),
            ..default()
        },
        BackgroundColor(UiPalette::PANEL_SUBTLE),
        BorderColor::all(UiPalette::BORDER_WOOD),
    ))
    .with_children(|list| {
        for entry in drops {
            let icon_color = parse_theme_color_or(&entry.hex_color, UiPalette::ACCENT_GOLD);
            let chance_color = if entry.chance >= 0.99 {
                UiPalette::ACCENT_GREEN
            } else if entry.chance >= 0.25 {
                UiPalette::ACCENT_GOLD
            } else if entry.category == InspectDropCategory::Sticker || entry.chance < 0.02 {
                UiPalette::ACCENT_MYTHIC
            } else {
                UiPalette::ACCENT_BLUE
            };
            list.spawn((
                Node {
                    width: Val::Percent(100.0),
                    padding: UiRect::axes(Val::Px(d.space_2), Val::Px(d.space_1)),
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(d.space_2),
                    border: UiRect::all(Val::Px(1.0)),
                    border_radius: BorderRadius::all(Val::Px(d.radius_sm)),
                    ..default()
                },
                BackgroundColor(UiPalette::CARD_BG),
                BorderColor::all(UiPalette::BORDER_WOOD),
            ))
            .with_children(|row| {
                row.spawn(Node {
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(d.space_2),
                    flex_shrink: 1.0,
                    ..default()
                })
                .with_children(|left| {
                    left.spawn((
                        Node {
                            width: Val::Px(30.0),
                            height: Val::Px(24.0),
                            position_type: PositionType::Relative,
                            overflow: Overflow::clip(),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            border: UiRect::all(Val::Px(1.5)),
                            border_radius: BorderRadius::all(Val::Px(d.radius_sm)),
                            flex_shrink: 0.0,
                            ..default()
                        },
                        BackgroundColor(UiPalette::PANEL_HEADER),
                        BorderColor::all(icon_color),
                    ))
                    .with_children(|icon_box| {
                        icon_box.spawn((
                            Node {
                                position_type: PositionType::Absolute,
                                left: Val::Px(0.0),
                                right: Val::Px(0.0),
                                top: Val::Px(0.0),
                                height: Val::Percent(38.0),
                                ..default()
                            },
                            BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.12)),
                        ));
                        spawn_label_shadowed(icon_box, entry.glyph, d.font_xs, icon_color);
                    });

                    let count_str = if entry.count > 1
                        || entry.category == InspectDropCategory::Currency
                    {
                        format!("{} x{}", entry.label, format_num_ui(entry.count as f64, lang))
                    } else {
                        entry.label.clone()
                    };
                    spawn_label(left, count_str, d.font_xs, UiPalette::TEXT);
                });

                spawn_label(
                    row,
                    format_drop_chance_pct(entry.chance),
                    d.font_xs,
                    chance_color,
                );
            });
        }
    });
}

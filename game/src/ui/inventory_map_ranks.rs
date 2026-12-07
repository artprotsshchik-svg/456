//! Вкладки «Сумка и Хотбар», «Карта и Ивенты» и «Ранги и Значки» в стиле BSS.

use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui::UiTransform;
use bevy::ui_widgets::Button as UiButton;
use roymed_core::catalog::{get_sticker_def_ticket_price, GameCatalog};
use roymed_core::i18n::{
    badge_name, badge_tier_bonus_label, field_color_label, field_short_name, item_description,
    item_name, mastery_rank_title, memory_match_tier_name, memory_match_tier_subtitle,
    meta_milestone_description, meta_milestone_title, mountain_zone_label, pick,
    sprinkler_description, sprinkler_name, sticker_name, sticker_rarity_label,
    sticker_source_hint, sticker_stack_bonus_label,
};
use roymed_core::logic::{
    can_play_memory_match, can_start_ant_challenge, can_teleport_to_field,
    compute_mountain_map_layout, get_ant_pass_free_cooldown_remaining_sec, get_badge_bonuses,
    get_badge_views, get_collection_progress, get_field_base_flower_layers,
    get_field_flower_richness_mult, get_hotbar_slots, get_item_count, get_mastery_rank_summary,
    get_meta_milestone_views, get_mountain_zone_summary, get_scheduled_event_progress_ratio,
    get_scheduled_events_status, get_sticker_count, get_sticker_stack_bonuses,
    get_uniform_bee_level_preview, get_world_event_card_meta_localized,
    hotbar_assignable_to_item_id, is_sticker_stacked, item_id_to_hotbar_assignable,
    ActiveWorldEventFlags, ACTIVE_USABLE_ITEMS, RESOURCE_ITEMS,
};
use roymed_core::types::{
    AppLanguage, GameSaveState, HotbarAssignableId, HudSnapshot, ItemId, ScheduledWorldEventId,
};

use crate::i18n::{format_cooldown_ui, format_num_ui, hotbar_short_label};
use crate::render::{PortraitKey, StudioPortraitCache};
use crate::theme::{parse_theme_color_or, THEME};

use super::artwork::UiArtworkCache;
use super::common::{
    bss_badge_rank_meta, bss_readable_accent, dominant_color_ui, now_epoch_ms,
    spawn_3d_portrait_or_fallback, spawn_action_button, spawn_bss_badge_progress_bar,
    spawn_bss_checkbox, spawn_bss_circle_badge, spawn_bss_pill, spawn_bss_progress_bar,
    spawn_gear_icon, spawn_honey_drop_icon, spawn_icon_action_button, spawn_label,
    spawn_label_shadowed, spawn_pollen_flower_icon, spawn_rank_crest_icon, spawn_resource_pip_icon,
    spawn_sticker_icon, spawn_ticket_icon, BtnVariant, BssBadgeVisual, ButtonBaseBg, GearIconKind,
    UiPalette,
};
use super::hud::HudHoverTooltip;
use super::{DraggableBagItem, HotbarSlotDropTarget, UiAction, UiState, WorkshopTab};

fn section_box(
    parent: &mut ChildSpawnerCommands,
    title: &str,
    build: impl FnOnce(&mut ChildSpawnerCommands),
) {
    let d = THEME.ui_design;
    parent
        .spawn((
            Node {
                width: Val::Percent(100.0),
                padding: UiRect::all(Val::Px(d.space_2)),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(d.space_2),
                border: UiRect::all(Val::Px(1.5)),
                border_radius: BorderRadius::all(Val::Px(8.0)),
                ..default()
            },
            BackgroundColor(UiPalette::BSS_CARD_BG),
            BorderColor::all(UiPalette::BSS_CARD_BORDER),
        ))
        .with_children(|card| {
            spawn_label(card, title, d.font_subtitle, UiPalette::BSS_TEXT_DARK);
            build(card);
        });
}

fn spawn_bss_strip_header(
    parent: &mut ChildSpawnerCommands,
    title: impl Into<String>,
    right_text: impl Into<String>,
) {
    parent
        .spawn((
            Node {
                width: Val::Percent(100.0),
                padding: UiRect::axes(Val::Px(10.0), Val::Px(4.0)),
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                border_radius: BorderRadius::all(Val::Px(4.0)),
                ..default()
            },
            BackgroundColor(UiPalette::BSS_HEADER_STRIP),
        ))
        .with_children(|strip| {
            spawn_label(strip, title, 14.0, UiPalette::BSS_TEXT_DARK);
            spawn_label(strip, right_text, 13.5, UiPalette::BSS_TEXT_DARK);
        });
}

// ---------------------------------------------------------------------------
// 1. Вкладка «Сумка и Хотбар»
// ---------------------------------------------------------------------------

pub fn spawn_inventory_tab(
    parent: &mut ChildSpawnerCommands,
    catalog: &GameCatalog,
    save: &GameSaveState,
    ui: &UiState,
    portraits: Option<&StudioPortraitCache>,
    artwork: Option<&UiArtworkCache>,
) {
    let lang = save.resolved_language();
    let d = THEME.ui_design;
    let slots = get_hotbar_slots(catalog, save);

    // Верхние кнопки быстрого перехода (как в BSS: Sticker Book / Hive & Bees) + чекбокс Grid View
    parent
        .spawn(Node {
            width: Val::Percent(100.0),
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(6.0),
            ..default()
        })
        .with_children(|top| {
            top.spawn(Node {
                width: Val::Percent(100.0),
                column_gap: Val::Px(8.0),
                row_gap: Val::Px(6.0),
                flex_wrap: FlexWrap::Wrap,
                align_items: AlignItems::Center,
                ..default()
            })
            .with_children(|pills| {
                spawn_icon_action_button(
                    pills,
                    UiAction::ToggleTab(WorkshopTab::Ranks),
                    pick(lang, "Значки и Стикеры", "Sticker Book"),
                    BtnVariant::BssBuyGold,
                    12.5,
                    12.0,
                    6.0,
                    |btn, fg| {
                        spawn_rank_crest_icon(btn, 18.0, fg, artwork);
                    },
                );
                spawn_icon_action_button(
                    pills,
                    UiAction::ToggleTab(WorkshopTab::Swarm),
                    pick(lang, "Улей и Пчёлы", "Hive & Bees"),
                    BtnVariant::BssMint,
                    12.5,
                    12.0,
                    6.0,
                    |btn, fg| {
                        spawn_gear_icon(btn, 18.0, GearIconKind::Backpack, fg, UiPalette::BSS_PILL_GOLD);
                    },
                );
            });

            top.spawn(Node {
                width: Val::Percent(100.0),
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                flex_wrap: FlexWrap::Wrap,
                row_gap: Val::Px(4.0),
                ..default()
            })
            .with_children(|ctrl| {
                spawn_bss_checkbox(
                    ctrl,
                    UiAction::ToggleInventoryGridView,
                    ui.inventory_grid_view,
                    pick(lang, "Сетка", "Grid View"),
                    Color::WHITE,
                    artwork,
                );
                spawn_label_shadowed(
                    ctrl,
                    pick(lang, "Тяните предмет за панель", "Drag item outside to use"),
                    12.0,
                    UiPalette::TEXT_MUTED,
                );
            });
        });

    #[derive(Clone, Copy)]
    enum InventoryEntry {
        Ticket,
        SprinklerBuilder,
        Item { id: ItemId, is_active: bool },
    }

    // Собираем полный список предметов для BSS-сетки и списка (Ticket и Sprinkler Builder первыми, как в эталоне)
    let mut entries: Vec<InventoryEntry> = vec![InventoryEntry::Ticket, InventoryEntry::SprinklerBuilder];
    let mut seen_items: Vec<ItemId> = Vec::new();
    for &iid in &ACTIVE_USABLE_ITEMS {
        if !seen_items.contains(&iid) {
            seen_items.push(iid);
            entries.push(InventoryEntry::Item {
                id: iid,
                is_active: true,
            });
        }
    }
    for &iid in &RESOURCE_ITEMS {
        if !seen_items.contains(&iid) && get_item_count(catalog, save, iid) > 0 {
            seen_items.push(iid);
            entries.push(InventoryEntry::Item {
                id: iid,
                is_active: false,
            });
        }
    }

    let equipped_sprinkler_def = save
        .sprinkler_id
        .and_then(|sid| catalog.sprinkler_by_id.get(&sid));
    let sprinkler_max_count = equipped_sprinkler_def.map(|s| s.max_placed).unwrap_or(0);

    if ui.inventory_grid_view {
        parent
            .spawn(Node {
                width: Val::Percent(100.0),
                display: Display::Grid,
                grid_template_columns: vec![RepeatedGridTrack::flex(4, 1.0)],
                column_gap: Val::Px(7.0),
                row_gap: Val::Px(7.0),
                ..default()
            })
            .with_children(|grid| {
                for &entry in &entries {
                    match entry {
                        InventoryEntry::Ticket => {
                            let title = pick(lang, "Билеты", "Tickets");
                            let desc = pick(
                                lang,
                                "Ивентовые пчёлы, ускорения и особые награды",
                                "Event bees, boosts & special rewards",
                            );
                            grid.spawn((
                                Hovered::default(),
                                HudHoverTooltip {
                                    key: format!("bag_ticket_{}", save.tickets),
                                    title: title.to_string(),
                                    title_color: UiPalette::ACCENT_GOLD,
                                    lines: vec![
                                        (desc.to_string(), UiPalette::TEXT),
                                        (
                                            match lang {
                                                AppLanguage::Ru => {
                                                    format!("В наличии: {}", format_num_ui(save.tickets, lang))
                                                }
                                                AppLanguage::En => {
                                                    format!("Owned: {}", format_num_ui(save.tickets, lang))
                                                }
                                            },
                                            UiPalette::ACCENT_GOLD,
                                        ),
                                    ],
                                },
                                Node {
                                    width: Val::Percent(100.0),
                                    min_height: Val::Px(88.0),
                                    position_type: PositionType::Relative,
                                    padding: UiRect::all(Val::Px(6.0)),
                                    align_items: AlignItems::Center,
                                    justify_content: JustifyContent::Center,
                                    border: UiRect::all(Val::Px(1.5)),
                                    border_radius: BorderRadius::all(Val::Px(8.0)),
                                    ..default()
                                },
                                BackgroundColor(UiPalette::BSS_CARD_BG),
                                BorderColor::all(UiPalette::BSS_CARD_BORDER),
                            ))
                            .with_children(|tile| {
                                spawn_3d_portrait_or_fallback(
                                    tile,
                                    portraits,
                                    PortraitKey::Ticket,
                                    62.0,
                                    UiPalette::BORDER_GOLD,
                                    false,
                                    |fb| {
                                        spawn_ticket_icon(fb, 42.0);
                                    },
                                );
                                tile.spawn((
                                    Node {
                                        position_type: PositionType::Absolute,
                                        right: Val::Px(4.0),
                                        bottom: Val::Px(3.0),
                                        padding: UiRect::axes(Val::Px(5.0), Val::Px(1.0)),
                                        border_radius: BorderRadius::all(Val::Px(4.0)),
                                        ..default()
                                    },
                                    BackgroundColor(UiPalette::PANEL_HEADER.with_alpha(0.88)),
                                    ZIndex(2),
                                ))
                                .with_children(|cnt| {
                                    spawn_label_shadowed(
                                        cnt,
                                        format!("x{}", format_num_ui(save.tickets, lang)),
                                        12.5,
                                        Color::WHITE,
                                    );
                                });
                            });
                        }
                        InventoryEntry::SprinklerBuilder => {
                            let is_dragging = ui.bag_drag.is_some_and(|dr| {
                                dr.item_id.is_none()
                                    && dr.assignable_id == Some(HotbarAssignableId::Sprinkler)
                            });
                            let is_picked =
                                ui.hotbar_assign_item == Some(HotbarAssignableId::Sprinkler);
                            let name = save
                                .sprinkler_id
                                .map(|sid| sprinkler_name(catalog, sid, lang))
                                .unwrap_or_else(|| {
                                    pick(lang, "Постановщик спринклеров", "Sprinkler Builder")
                                });
                            let desc = save
                                .sprinkler_id
                                .map(|sid| sprinkler_description(catalog, sid, lang))
                                .unwrap_or_else(|| {
                                    pick(
                                        lang,
                                        "Купите спринклер в магазине снаряжения",
                                        "Buy a sprinkler in the gear shop to place on fields",
                                    )
                                });
                            let mut tip_lines = vec![(desc.to_string(), UiPalette::TEXT)];
                            if save.sprinkler_id.is_some() {
                                tip_lines.push((
                                    pick(
                                        lang,
                                        "Перетащите за панель для установки или на слот [1-0]",
                                        "Drag outside panel to place or onto hotbar [1-0]",
                                    )
                                    .to_string(),
                                    UiPalette::ACCENT_GREEN,
                                ));
                            }
                            grid.spawn((
                                Hovered::default(),
                                DraggableBagItem {
                                    item_id: None,
                                    assignable_id: Some(HotbarAssignableId::Sprinkler),
                                    can_use: save.sprinkler_id.is_some(),
                                },
                                HudHoverTooltip {
                                    key: format!("bag_sprinkler_{:?}", save.sprinkler_id),
                                    title: name.to_string(),
                                    title_color: UiPalette::ACCENT_BLUE,
                                    lines: tip_lines,
                                },
                                Node {
                                    width: Val::Percent(100.0),
                                    min_height: Val::Px(88.0),
                                    position_type: PositionType::Relative,
                                    padding: UiRect::all(Val::Px(6.0)),
                                    align_items: AlignItems::Center,
                                    justify_content: JustifyContent::Center,
                                    border: UiRect::all(Val::Px(if is_dragging || is_picked {
                                        2.5
                                    } else {
                                        1.5
                                    })),
                                    border_radius: BorderRadius::all(Val::Px(8.0)),
                                    ..default()
                                },
                                BackgroundColor(if is_dragging || is_picked {
                                    UiPalette::BSS_CARD_GOLD
                                } else {
                                    UiPalette::BSS_CARD_BG
                                }),
                                BorderColor::all(if is_dragging || is_picked {
                                    UiPalette::BSS_PILL_GOLD
                                } else {
                                    UiPalette::BSS_CARD_BORDER
                                }),
                            ))
                            .with_children(|tile| {
                                if let Some(sid) = save.sprinkler_id {
                                    let active_hi = is_dragging || is_picked;
                                    spawn_3d_portrait_or_fallback(
                                        tile,
                                        portraits,
                                        PortraitKey::Sprinkler(sid),
                                        62.0,
                                        if active_hi {
                                            UiPalette::BORDER_GOLD
                                        } else {
                                            UiPalette::ACCENT_BLUE
                                        },
                                        active_hi,
                                        |fb| {
                                            spawn_gear_icon(
                                                fb,
                                                42.0,
                                                GearIconKind::Sprinkler,
                                                UiPalette::ACCENT_BLUE,
                                                UiPalette::BSS_PILL_GOLD,
                                            );
                                        },
                                    );
                                } else {
                                    spawn_gear_icon(
                                        tile,
                                        48.0,
                                        GearIconKind::Sprinkler,
                                        UiPalette::ACCENT_BLUE,
                                        UiPalette::BSS_PILL_GOLD,
                                    );
                                }
                                if save.sprinkler_id.is_none() {
                                    tile.spawn((
                                        Node {
                                            position_type: PositionType::Absolute,
                                            right: Val::Px(4.0),
                                            top: Val::Px(4.0),
                                            padding: UiRect::axes(Val::Px(4.0), Val::Px(1.0)),
                                            border_radius: BorderRadius::all(Val::Px(3.0)),
                                            ..default()
                                        },
                                        BackgroundColor(UiPalette::BSS_OFF_BADGE),
                                        ZIndex(2),
                                    ))
                                    .with_children(|off| {
                                        spawn_label_shadowed(off, "OFF", 9.5, Color::WHITE);
                                    });
                                } else {
                                    tile.spawn((
                                        Node {
                                            position_type: PositionType::Absolute,
                                            right: Val::Px(4.0),
                                            bottom: Val::Px(3.0),
                                            padding: UiRect::axes(Val::Px(5.0), Val::Px(1.0)),
                                            border_radius: BorderRadius::all(Val::Px(4.0)),
                                            ..default()
                                        },
                                        BackgroundColor(UiPalette::PANEL_HEADER.with_alpha(0.88)),
                                        ZIndex(2),
                                    ))
                                    .with_children(|cnt| {
                                        spawn_label_shadowed(
                                            cnt,
                                            format!("x{sprinkler_max_count}"),
                                            12.5,
                                            Color::WHITE,
                                        );
                                    });
                                }
                            });
                        }
                        InventoryEntry::Item { id: item_id, is_active } => {
                            let count = get_item_count(catalog, save, item_id);
                            let name = item_name(catalog, item_id, lang);
                            let desc = item_description(catalog, item_id, lang);
                            let item_col = catalog
                                .equipment
                                .unified_item_defs
                                .get(&item_id)
                                .map(|def| parse_theme_color_or(&def.color, UiPalette::ACCENT_GOLD))
                                .unwrap_or(UiPalette::ACCENT_GOLD);
                            let assignable_id = if is_active {
                                item_id_to_hotbar_assignable(item_id)
                            } else {
                                None
                            };
                            let is_dragging =
                                ui.bag_drag.is_some_and(|dr| dr.item_id == Some(item_id));
                            let is_picked =
                                assignable_id.is_some_and(|aid| ui.hotbar_assign_item == Some(aid));

                            let mut tip_lines = vec![(desc.to_string(), UiPalette::TEXT)];
                            tip_lines.push((
                                match lang {
                                    AppLanguage::Ru => format!("В наличии: {count}"),
                                    AppLanguage::En => format!("Owned: {count}"),
                                },
                                UiPalette::ACCENT_GOLD,
                            ));
                            if is_active {
                                tip_lines.push((
                                    pick(
                                        lang,
                                        "Перетащите за панель для применения или на слот [1-0]",
                                        "Drag outside panel to use or onto hotbar [1-0]",
                                    )
                                    .to_string(),
                                    UiPalette::ACCENT_GREEN,
                                ));
                            }

                            let mut ent = grid.spawn((
                                Hovered::default(),
                                HudHoverTooltip {
                                    key: format!("bag_{item_id:?}_{count}"),
                                    title: name.to_string(),
                                    title_color: item_col,
                                    lines: tip_lines,
                                },
                                Node {
                                    width: Val::Percent(100.0),
                                    min_height: Val::Px(88.0),
                                    position_type: PositionType::Relative,
                                    padding: UiRect::all(Val::Px(6.0)),
                                    align_items: AlignItems::Center,
                                    justify_content: JustifyContent::Center,
                                    border: UiRect::all(Val::Px(if is_dragging || is_picked {
                                        2.5
                                    } else {
                                        1.5
                                    })),
                                    border_radius: BorderRadius::all(Val::Px(8.0)),
                                    ..default()
                                },
                                BackgroundColor(if is_dragging || is_picked {
                                    UiPalette::BSS_CARD_GOLD
                                } else {
                                    UiPalette::BSS_CARD_BG
                                }),
                                BorderColor::all(if is_dragging || is_picked {
                                    UiPalette::BSS_PILL_GOLD
                                } else {
                                    UiPalette::BSS_CARD_BORDER
                                }),
                            ));
                            if is_active {
                                ent.insert(DraggableBagItem {
                                    item_id: Some(item_id),
                                    assignable_id,
                                    can_use: count > 0,
                                });
                            }
                            ent.with_children(|tile| {
                                let active_hi = is_dragging || is_picked;
                                spawn_3d_portrait_or_fallback(
                                    tile,
                                    portraits,
                                    PortraitKey::Item(item_id),
                                    62.0,
                                    if active_hi {
                                        UiPalette::BORDER_GOLD
                                    } else {
                                        bss_readable_accent(item_col)
                                    },
                                    active_hi,
                                    |fb| {
                                        spawn_resource_pip_icon(fb, 42.0, item_id, item_col);
                                    },
                                );

                                if is_active && count == 0 {
                                    tile.spawn((
                                        Node {
                                            position_type: PositionType::Absolute,
                                            right: Val::Px(4.0),
                                            top: Val::Px(4.0),
                                            padding: UiRect::axes(Val::Px(4.0), Val::Px(1.0)),
                                            border_radius: BorderRadius::all(Val::Px(3.0)),
                                            ..default()
                                        },
                                        BackgroundColor(UiPalette::BSS_OFF_BADGE),
                                        ZIndex(2),
                                    ))
                                    .with_children(|off| {
                                        spawn_label_shadowed(off, "OFF", 9.5, Color::WHITE);
                                    });
                                }

                                if count > 0 || !is_active {
                                    tile.spawn((
                                        Node {
                                            position_type: PositionType::Absolute,
                                            right: Val::Px(4.0),
                                            bottom: Val::Px(3.0),
                                            padding: UiRect::axes(Val::Px(5.0), Val::Px(1.0)),
                                            border_radius: BorderRadius::all(Val::Px(4.0)),
                                            ..default()
                                        },
                                        BackgroundColor(UiPalette::PANEL_HEADER.with_alpha(0.88)),
                                        ZIndex(2),
                                    ))
                                    .with_children(|cnt| {
                                        spawn_label_shadowed(
                                            cnt,
                                            format!("x{count}"),
                                            12.5,
                                            Color::WHITE,
                                        );
                                    });
                                }
                            });
                        }
                    }
                }
            });
    } else {
        let total_entries = entries.len();
        parent
            .spawn(Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(4.0),
                ..default()
            })
            .with_children(|list| {
                for (entry_idx, &entry) in entries.iter().enumerate() {
                    match entry {
                        InventoryEntry::Ticket => {
                            let name = pick(lang, "Билеты", "Tickets");
                            let desc = pick(
                                lang,
                                "Валюта магазина билетов: ивентовые пчёлы, ускорения и стикеры",
                                "Ticket Shop currency: event bees, boosts & stickers",
                            );
                            list.spawn((
                                Hovered::default(),
                                HudHoverTooltip {
                                    key: format!("bag_list_ticket_{}", save.tickets),
                                    title: name.to_string(),
                                    title_color: UiPalette::ACCENT_GOLD,
                                    lines: vec![(desc.to_string(), UiPalette::TEXT)],
                                },
                                Node {
                                    width: Val::Percent(100.0),
                                    column_gap: Val::Px(6.0),
                                    align_items: AlignItems::Stretch,
                                    ..default()
                                },
                            ))
                            .with_children(|row| {
                                row.spawn((
                                    Node {
                                        width: Val::Px(74.0),
                                        min_height: Val::Px(74.0),
                                        flex_shrink: 0.0,
                                        position_type: PositionType::Relative,
                                        align_items: AlignItems::Center,
                                        justify_content: JustifyContent::Center,
                                        border: UiRect::all(Val::Px(1.5)),
                                        border_radius: BorderRadius::all(Val::Px(6.0)),
                                        ..default()
                                    },
                                    BackgroundColor(UiPalette::BSS_CARD_SUBTLE),
                                    BorderColor::all(UiPalette::BSS_CARD_BORDER),
                                ))
                                .with_children(|icon_tile| {
                                    spawn_3d_portrait_or_fallback(
                                        icon_tile,
                                        portraits,
                                        PortraitKey::Ticket,
                                        58.0,
                                        UiPalette::BORDER_GOLD,
                                        false,
                                        |fb| {
                                            spawn_ticket_icon(fb, 40.0);
                                        },
                                    );
                                    icon_tile
                                        .spawn((
                                            Node {
                                                position_type: PositionType::Absolute,
                                                right: Val::Px(3.0),
                                                bottom: Val::Px(2.0),
                                                padding: UiRect::axes(Val::Px(4.0), Val::Px(1.0)),
                                                border_radius: BorderRadius::all(Val::Px(4.0)),
                                                ..default()
                                            },
                                            BackgroundColor(UiPalette::PANEL_HEADER.with_alpha(0.88)),
                                            ZIndex(2),
                                        ))
                                        .with_children(|cnt| {
                                            spawn_label_shadowed(
                                                cnt,
                                                format!("x{}", format_num_ui(save.tickets, lang)),
                                                12.0,
                                                Color::WHITE,
                                            );
                                        });
                                });

                                row.spawn((
                                    Node {
                                        flex_grow: 1.0,
                                        min_width: Val::Px(0.0),
                                        min_height: Val::Px(74.0),
                                        padding: UiRect::axes(Val::Px(10.0), Val::Px(6.0)),
                                        flex_direction: FlexDirection::Column,
                                        justify_content: JustifyContent::Center,
                                        align_items: AlignItems::Center,
                                        row_gap: Val::Px(3.0),
                                        border: UiRect::all(Val::Px(1.5)),
                                        border_radius: BorderRadius::all(Val::Px(6.0)),
                                        ..default()
                                    },
                                    BackgroundColor(UiPalette::BSS_CARD_BG),
                                    BorderColor::all(UiPalette::BSS_CARD_BORDER),
                                ))
                                .with_children(|info| {
                                    info.spawn((
                                        Text::new(name),
                                        TextFont {
                                            font_size: FontSize::Px(14.0),
                                            ..default()
                                        },
                                        TextColor(UiPalette::BSS_TEXT_DARK),
                                        TextLayout::justify(Justify::Center),
                                    ));
                                    info.spawn((
                                        Text::new(desc),
                                        TextFont {
                                            font_size: FontSize::Px(d.font_xs),
                                            ..default()
                                        },
                                        TextColor(UiPalette::BSS_TEXT_MUTED),
                                        TextLayout::justify(Justify::Center),
                                    ));
                                });
                            });
                        }
                        InventoryEntry::SprinklerBuilder => {
                            let is_dragging = ui.bag_drag.is_some_and(|dr| {
                                dr.item_id.is_none()
                                    && dr.assignable_id == Some(HotbarAssignableId::Sprinkler)
                            });
                            let is_picked =
                                ui.hotbar_assign_item == Some(HotbarAssignableId::Sprinkler);
                            let name = save
                                .sprinkler_id
                                .map(|sid| sprinkler_name(catalog, sid, lang))
                                .unwrap_or_else(|| {
                                    pick(lang, "Постановщик спринклеров", "Sprinkler Builder")
                                });
                            let desc = save
                                .sprinkler_id
                                .map(|sid| sprinkler_description(catalog, sid, lang))
                                .unwrap_or_else(|| {
                                    pick(
                                        lang,
                                        "Купите спринклер в магазине для полива полей",
                                        "Buy a sprinkler in the shop to hydrate fields",
                                    )
                                });
                            list.spawn((
                                Hovered::default(),
                                DraggableBagItem {
                                    item_id: None,
                                    assignable_id: Some(HotbarAssignableId::Sprinkler),
                                    can_use: save.sprinkler_id.is_some(),
                                },
                                HudHoverTooltip {
                                    key: format!("bag_list_sprinkler_{:?}", save.sprinkler_id),
                                    title: name.to_string(),
                                    title_color: UiPalette::ACCENT_BLUE,
                                    lines: vec![(desc.to_string(), UiPalette::TEXT)],
                                },
                                Node {
                                    width: Val::Percent(100.0),
                                    column_gap: Val::Px(6.0),
                                    align_items: AlignItems::Stretch,
                                    ..default()
                                },
                            ))
                            .with_children(|row| {
                                row.spawn((
                                    Node {
                                        width: Val::Px(74.0),
                                        min_height: Val::Px(74.0),
                                        flex_shrink: 0.0,
                                        position_type: PositionType::Relative,
                                        align_items: AlignItems::Center,
                                        justify_content: JustifyContent::Center,
                                        border: UiRect::all(Val::Px(1.5)),
                                        border_radius: BorderRadius::all(Val::Px(6.0)),
                                        ..default()
                                    },
                                    BackgroundColor(if is_dragging || is_picked {
                                        UiPalette::BSS_CARD_GOLD
                                    } else {
                                        UiPalette::BSS_CARD_SUBTLE
                                    }),
                                    BorderColor::all(UiPalette::BSS_CARD_BORDER),
                                ))
                                .with_children(|icon_tile| {
                                    if let Some(sid) = save.sprinkler_id {
                                        let active_hi = is_dragging || is_picked;
                                        spawn_3d_portrait_or_fallback(
                                            icon_tile,
                                            portraits,
                                            PortraitKey::Sprinkler(sid),
                                            58.0,
                                            if active_hi {
                                                UiPalette::BORDER_GOLD
                                            } else {
                                                UiPalette::ACCENT_BLUE
                                            },
                                            active_hi,
                                            |fb| {
                                                spawn_gear_icon(
                                                    fb,
                                                    40.0,
                                                    GearIconKind::Sprinkler,
                                                    UiPalette::ACCENT_BLUE,
                                                    UiPalette::BSS_PILL_GOLD,
                                                );
                                            },
                                        );
                                    } else {
                                        spawn_gear_icon(
                                            icon_tile,
                                            42.0,
                                            GearIconKind::Sprinkler,
                                            UiPalette::ACCENT_BLUE,
                                            UiPalette::BSS_PILL_GOLD,
                                        );
                                    }
                                    if save.sprinkler_id.is_none() {
                                        icon_tile
                                            .spawn((
                                                Node {
                                                    position_type: PositionType::Absolute,
                                                    right: Val::Px(3.0),
                                                    top: Val::Px(3.0),
                                                    padding: UiRect::axes(Val::Px(4.0), Val::Px(1.0)),
                                                    border_radius: BorderRadius::all(Val::Px(3.0)),
                                                    ..default()
                                                },
                                                BackgroundColor(UiPalette::BSS_OFF_BADGE),
                                                ZIndex(2),
                                            ))
                                            .with_children(|off| {
                                                spawn_label_shadowed(off, "OFF", 9.0, Color::WHITE);
                                            });
                                    } else {
                                        icon_tile
                                            .spawn((
                                                Node {
                                                    position_type: PositionType::Absolute,
                                                    right: Val::Px(3.0),
                                                    bottom: Val::Px(2.0),
                                                    padding: UiRect::axes(Val::Px(4.0), Val::Px(1.0)),
                                                    border_radius: BorderRadius::all(Val::Px(4.0)),
                                                    ..default()
                                                },
                                                BackgroundColor(UiPalette::PANEL_HEADER.with_alpha(0.88)),
                                                ZIndex(2),
                                            ))
                                            .with_children(|cnt| {
                                                spawn_label_shadowed(
                                                    cnt,
                                                    format!("x{sprinkler_max_count}"),
                                                    12.0,
                                                    Color::WHITE,
                                                );
                                            });
                                    }
                                });

                                row.spawn((
                                    Node {
                                        flex_grow: 1.0,
                                        min_width: Val::Px(0.0),
                                        min_height: Val::Px(74.0),
                                        padding: UiRect::axes(Val::Px(10.0), Val::Px(6.0)),
                                        flex_direction: FlexDirection::Column,
                                        justify_content: JustifyContent::Center,
                                        align_items: AlignItems::Center,
                                        row_gap: Val::Px(3.0),
                                        border: UiRect::all(Val::Px(1.5)),
                                        border_radius: BorderRadius::all(Val::Px(6.0)),
                                        ..default()
                                    },
                                    BackgroundColor(UiPalette::BSS_CARD_BG),
                                    BorderColor::all(UiPalette::BSS_CARD_BORDER),
                                ))
                                .with_children(|info| {
                                    info.spawn((
                                        Text::new(name),
                                        TextFont {
                                            font_size: FontSize::Px(14.0),
                                            ..default()
                                        },
                                        TextColor(UiPalette::BSS_TEXT_DARK),
                                        TextLayout::justify(Justify::Center),
                                    ));
                                    info.spawn((
                                        Text::new(desc),
                                        TextFont {
                                            font_size: FontSize::Px(d.font_xs),
                                            ..default()
                                        },
                                        TextColor(UiPalette::BSS_TEXT_MUTED),
                                        TextLayout::justify(Justify::Center),
                                    ));
                                });
                            });
                        }
                        InventoryEntry::Item { id: item_id, is_active } => {
                            let count = get_item_count(catalog, save, item_id);
                            let name = item_name(catalog, item_id, lang);
                            let desc = item_description(catalog, item_id, lang);
                            let item_col = catalog
                                .equipment
                                .unified_item_defs
                                .get(&item_id)
                                .map(|def| parse_theme_color_or(&def.color, UiPalette::ACCENT_GOLD))
                                .unwrap_or(UiPalette::ACCENT_GOLD);
                            let assignable_id = if is_active {
                                item_id_to_hotbar_assignable(item_id)
                            } else {
                                None
                            };
                            let is_dragging =
                                ui.bag_drag.is_some_and(|dr| dr.item_id == Some(item_id));
                            let is_picked =
                                assignable_id.is_some_and(|aid| ui.hotbar_assign_item == Some(aid));

                            let mut row_ent = list.spawn((
                                Hovered::default(),
                                HudHoverTooltip {
                                    key: format!("bag_list_{item_id:?}_{count}"),
                                    title: name.to_string(),
                                    title_color: item_col,
                                    lines: vec![
                                        (desc.to_string(), UiPalette::TEXT),
                                        (
                                            match lang {
                                                AppLanguage::Ru => format!("В наличии: {count}"),
                                                AppLanguage::En => format!("Owned: {count}"),
                                            },
                                            UiPalette::ACCENT_GOLD,
                                        ),
                                    ],
                                },
                                Node {
                                    width: Val::Percent(100.0),
                                    column_gap: Val::Px(6.0),
                                    align_items: AlignItems::Stretch,
                                    ..default()
                                },
                            ));
                            if is_active {
                                row_ent.insert(DraggableBagItem {
                                    item_id: Some(item_id),
                                    assignable_id,
                                    can_use: count > 0,
                                });
                            }
                            row_ent.with_children(|row| {
                                row.spawn((
                                    Node {
                                        width: Val::Px(74.0),
                                        min_height: Val::Px(74.0),
                                        flex_shrink: 0.0,
                                        position_type: PositionType::Relative,
                                        align_items: AlignItems::Center,
                                        justify_content: JustifyContent::Center,
                                        border: UiRect::all(Val::Px(1.5)),
                                        border_radius: BorderRadius::all(Val::Px(6.0)),
                                        ..default()
                                    },
                                    BackgroundColor(if is_dragging || is_picked {
                                        UiPalette::BSS_CARD_GOLD
                                    } else {
                                        UiPalette::BSS_CARD_SUBTLE
                                    }),
                                    BorderColor::all(UiPalette::BSS_CARD_BORDER),
                                ))
                                .with_children(|icon_tile| {
                                    let active_hi = is_dragging || is_picked;
                                    spawn_3d_portrait_or_fallback(
                                        icon_tile,
                                        portraits,
                                        PortraitKey::Item(item_id),
                                        58.0,
                                        if active_hi {
                                            UiPalette::BORDER_GOLD
                                        } else {
                                            bss_readable_accent(item_col)
                                        },
                                        active_hi,
                                        |fb| {
                                            spawn_resource_pip_icon(fb, 40.0, item_id, item_col);
                                        },
                                    );
                                    if is_active && count == 0 {
                                        icon_tile
                                            .spawn((
                                                Node {
                                                    position_type: PositionType::Absolute,
                                                    right: Val::Px(3.0),
                                                    top: Val::Px(3.0),
                                                    padding: UiRect::axes(Val::Px(4.0), Val::Px(1.0)),
                                                    border_radius: BorderRadius::all(Val::Px(3.0)),
                                                    ..default()
                                                },
                                                BackgroundColor(UiPalette::BSS_OFF_BADGE),
                                                ZIndex(2),
                                            ))
                                            .with_children(|off| {
                                                spawn_label_shadowed(off, "OFF", 9.0, Color::WHITE);
                                            });
                                    }
                                    if count > 0 || !is_active {
                                        icon_tile
                                            .spawn((
                                                Node {
                                                    position_type: PositionType::Absolute,
                                                    right: Val::Px(3.0),
                                                    bottom: Val::Px(2.0),
                                                    padding: UiRect::axes(Val::Px(4.0), Val::Px(1.0)),
                                                    border_radius: BorderRadius::all(Val::Px(4.0)),
                                                    ..default()
                                                },
                                                BackgroundColor(UiPalette::PANEL_HEADER.with_alpha(0.88)),
                                                ZIndex(2),
                                            ))
                                            .with_children(|cnt| {
                                                spawn_label_shadowed(
                                                    cnt,
                                                    format!("x{count}"),
                                                    12.0,
                                                    Color::WHITE,
                                                );
                                            });
                                    }
                                });

                                row.spawn((
                                    Node {
                                        flex_grow: 1.0,
                                        min_width: Val::Px(0.0),
                                        min_height: Val::Px(74.0),
                                        padding: UiRect::axes(Val::Px(10.0), Val::Px(6.0)),
                                        flex_direction: FlexDirection::Column,
                                        justify_content: JustifyContent::Center,
                                        align_items: AlignItems::Center,
                                        row_gap: Val::Px(3.0),
                                        border: UiRect::all(Val::Px(1.5)),
                                        border_radius: BorderRadius::all(Val::Px(6.0)),
                                        ..default()
                                    },
                                    BackgroundColor(UiPalette::BSS_CARD_BG),
                                    BorderColor::all(UiPalette::BSS_CARD_BORDER),
                                ))
                                .with_children(|info| {
                                    info.spawn((
                                        Text::new(name),
                                        TextFont {
                                            font_size: FontSize::Px(14.0),
                                            ..default()
                                        },
                                        TextColor(UiPalette::BSS_TEXT_DARK),
                                        TextLayout::justify(Justify::Center),
                                    ));
                                    info.spawn((
                                        Text::new(desc),
                                        TextFont {
                                            font_size: FontSize::Px(d.font_xs),
                                            ..default()
                                        },
                                        TextColor(UiPalette::BSS_TEXT_MUTED),
                                        TextLayout::justify(Justify::Center),
                                    ));
                                });
                            });
                        }
                    }

                    if entry_idx + 1 < total_entries {
                        list.spawn((
                            Node {
                                width: Val::Percent(100.0),
                                height: Val::Px(THEME.ui_design.bss_inv_divider_px),
                                margin: UiRect::vertical(Val::Px(1.0)),
                                ..default()
                            },
                            BackgroundColor(UiPalette::BSS_CARD_BORDER),
                        ));
                    }
                }
            });
    }

    // Настройка слотов хотбара [1-0]
    section_box(parent, pick(lang, "Настройка хотбара [1–0]", "Hotbar Slots [1-0]"), |sec| {
        if let Some(picked) = ui.hotbar_assign_item {
            spawn_label(
                sec,
                match lang {
                    AppLanguage::Ru => {
                        format!("Выбрано [{}]", hotbar_short_label(catalog, picked, lang))
                    }
                    AppLanguage::En => {
                        format!("Picked [{}]", hotbar_short_label(catalog, picked, lang))
                    }
                },
                d.font_xs,
                bss_readable_accent(UiPalette::ACCENT_BLUE),
            );
        }
        sec.spawn(Node {
            width: Val::Percent(100.0),
            flex_wrap: FlexWrap::Wrap,
            column_gap: Val::Px(5.0),
            row_gap: Val::Px(5.0),
            ..default()
        })
        .with_children(|row| {
            for (idx, &slot_id) in slots.iter().enumerate().take(10) {
                let key = if idx == 9 { 0 } else { idx + 1 };
                let cnt = hotbar_assignable_to_item_id(slot_id)
                    .map(|iid| get_item_count(catalog, save, iid))
                    .unwrap_or(0);
                let variant = if ui.hotbar_assign_item.is_some()
                    || ui.bag_drag.is_some_and(|dg| dg.active && dg.assignable_id.is_some())
                {
                    BtnVariant::Info
                } else {
                    BtnVariant::BssLight
                };
                let (bg, border, fg) = variant.colors();
                let slot_title = if let Some(iid) = hotbar_assignable_to_item_id(slot_id) {
                    item_name(catalog, iid, lang).to_string()
                } else if let Some(sid) = save.sprinkler_id {
                    sprinkler_name(catalog, sid, lang).to_string()
                } else {
                    hotbar_short_label(catalog, slot_id, lang).to_string()
                };
                row.spawn((
                    UiButton,
                    Hovered::default(),
                    UiTransform::default(),
                    ButtonBaseBg(bg),
                    UiAction::AssignOrSwapHotbarSlot(idx),
                    HotbarSlotDropTarget(idx),
                    HudHoverTooltip {
                        key: format!("inv_hotbar_cfg_{idx}_{slot_id:?}_{cnt}"),
                        title: format!("[{key}] {slot_title}"),
                        title_color: UiPalette::ACCENT_GOLD,
                        lines: vec![(
                            pick(
                                lang,
                                "Нажмите с выбранным предметом или перетащите предмет на слот",
                                "Click with picked item or drag an item onto this slot",
                            )
                            .to_string(),
                            UiPalette::TEXT_MUTED,
                        )],
                    },
                    Node {
                        padding: UiRect::axes(Val::Px(8.0), Val::Px(5.0)),
                        column_gap: Val::Px(6.0),
                        border: UiRect::new(Val::Px(1.5), Val::Px(1.5), Val::Px(1.5), Val::Px(3.0)),
                        border_radius: BorderRadius::all(Val::Px(d.radius_sm)),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                    BackgroundColor(bg),
                    BorderColor::all(border),
                ))
                .with_children(|btn| {
                    if let Some(iid) = hotbar_assignable_to_item_id(slot_id) {
                        let item_col = catalog
                            .equipment
                            .unified_item_defs
                            .get(&iid)
                            .map(|def| parse_theme_color_or(&def.color, UiPalette::ACCENT_GOLD))
                            .unwrap_or(UiPalette::ACCENT_GOLD);
                        spawn_3d_portrait_or_fallback(
                            btn,
                            portraits,
                            PortraitKey::Item(iid),
                            22.0,
                            bss_readable_accent(item_col),
                            false,
                            |fb| {
                                spawn_resource_pip_icon(fb, 15.0, iid, item_col);
                            },
                        );
                    } else if let Some(sid) = save.sprinkler_id {
                        spawn_3d_portrait_or_fallback(
                            btn,
                            portraits,
                            PortraitKey::Sprinkler(sid),
                            22.0,
                            UiPalette::ACCENT_BLUE,
                            false,
                            |fb| {
                                spawn_gear_icon(
                                    fb,
                                    15.0,
                                    GearIconKind::Sprinkler,
                                    UiPalette::ACCENT_BLUE,
                                    fg,
                                );
                            },
                        );
                    } else {
                        spawn_gear_icon(
                            btn,
                            16.0,
                            GearIconKind::Sprinkler,
                            UiPalette::ACCENT_BLUE,
                            fg,
                        );
                    }
                    btn.spawn((
                        Text::new(format!(
                            "[{key}] {} ({cnt})",
                            hotbar_short_label(catalog, slot_id, lang)
                        )),
                        TextFont {
                            font_size: FontSize::Px(11.5),
                            ..default()
                        },
                        TextColor(fg),
                    ));
                });
            }
        });

        sec.spawn(Node {
            width: Val::Percent(100.0),
            flex_wrap: FlexWrap::Wrap,
            column_gap: Val::Px(5.0),
            row_gap: Val::Px(5.0),
            ..default()
        })
        .with_children(|choices| {
            for &cand in &catalog.equipment.hotbar_assignable_items {
                let active = ui.hotbar_assign_item == Some(cand);
                spawn_action_button(
                    choices,
                    UiAction::PickHotbarAssignItem(if active { None } else { Some(cand) }),
                    hotbar_short_label(catalog, cand, lang),
                    if active {
                        BtnVariant::BssBuyGold
                    } else {
                        BtnVariant::BssLight
                    },
                    10.5,
                    7.0,
                    4.0,
                );
            }
        });
    });

    // Лакомства и ровная прокачка роя
    let treats_owned = get_item_count(catalog, save, ItemId::Treat);
    let star_treats_owned = get_item_count(catalog, save, ItemId::StarTreat);
    let qty = ui.custom_treat_amount;
    let custom_cost = (qty as f64) * catalog.constants.treat_cost_honey;
    let prev_same = get_uniform_bee_level_preview(catalog, save, false);
    let prev_plus = get_uniform_bee_level_preview(catalog, save, true);
    let min_lvl = save.bees.iter().map(|b| b.level).min().unwrap_or(1);

    section_box(
        parent,
        &match lang {
            AppLanguage::Ru => format!(
                "Лакомства и прокачка (Лак.: {} | Зв.: {})",
                format_num_ui(treats_owned as f64, lang),
                format_num_ui(star_treats_owned as f64, lang)
            ),
            AppLanguage::En => format!(
                "Treats & Swarm Leveling (Treats: {} | Star: {})",
                format_num_ui(treats_owned as f64, lang),
                format_num_ui(star_treats_owned as f64, lang)
            ),
        },
        |sec| {
            spawn_label(
                sec,
                match lang {
                    AppLanguage::Ru => format!(
                        "Уровни: Ур. {min_lvl}..{} (Макс {}) | {} М/шт.",
                        prev_same.highest_level,
                        catalog.constants.max_bee_level,
                        format_num_ui(catalog.constants.treat_cost_honey, lang)
                    ),
                    AppLanguage::En => format!(
                        "Hive Levels: Lv {min_lvl}..{} (Max {}) | {} H/Treat",
                        prev_same.highest_level,
                        catalog.constants.max_bee_level,
                        format_num_ui(catalog.constants.treat_cost_honey, lang)
                    ),
                },
                d.font_xs,
                UiPalette::BSS_TEXT_MUTED,
            );
            sec.spawn(Node {
                width: Val::Percent(100.0),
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
                            AppLanguage::Ru => format!("Кол-во: [{qty}_] (0-9)"),
                            AppLanguage::En => format!("Qty: [{qty}_] (0-9)"),
                        }
                    } else {
                        match lang {
                            AppLanguage::Ru => format!("Кол-во: {qty} (ввод)"),
                            AppLanguage::En => format!("Qty: {qty} (type)"),
                        }
                    },
                    if ui.treat_input_active {
                        BtnVariant::Info
                    } else {
                        BtnVariant::BssLight
                    },
                    11.0,
                    8.0,
                    4.0,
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
                        10.5,
                        6.0,
                        4.0,
                    );
                }
                spawn_action_button(
                    row,
                    UiAction::SetMaxAffordableTreatAmount,
                    pick(lang, "Макс", "Max"),
                    BtnVariant::BssLight,
                    10.5,
                    7.0,
                    4.0,
                );
                spawn_action_button(
                    row,
                    UiAction::BuyTreatsAmount(qty),
                    match lang {
                        AppLanguage::Ru => format!(
                            "Купить {} ({} М)",
                            format_num_ui(qty as f64, lang),
                            format_num_ui(custom_cost, lang)
                        ),
                        AppLanguage::En => format!(
                            "Buy {} ({} H)",
                            format_num_ui(qty as f64, lang),
                            format_num_ui(custom_cost, lang)
                        ),
                    },
                    if qty > 0 && save.honey >= custom_cost {
                        BtnVariant::BssBuyGold
                    } else {
                        BtnVariant::Disabled
                    },
                    11.0,
                    9.0,
                    5.0,
                );
            });

            sec.spawn(Node {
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
                let same_variant = if prev_same.treats_needed == 0 || treats_owned == 0 {
                    BtnVariant::Disabled
                } else if treats_owned >= prev_same.treats_needed {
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
                let plus_variant = if prev_plus.treats_needed == 0 || treats_owned == 0 {
                    BtnVariant::Disabled
                } else if treats_owned >= prev_plus.treats_needed {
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
        },
    );
}

// ---------------------------------------------------------------------------
// 2. Вкладка «Карта, Поля и События»
// ---------------------------------------------------------------------------

pub fn spawn_map_tab(
    parent: &mut ChildSpawnerCommands,
    catalog: &GameCatalog,
    save: &GameSaveState,
    snap: Option<&HudSnapshot>,
) {
    let lang = save.resolved_language();
    let now_ms = now_epoch_ms();
    let cur_field = snap.and_then(|s| s.field_id);
    let map_layout = compute_mountain_map_layout(catalog, save, cur_field);

    // 1. Мировые события и призывы (в стиле квестов/прогресс-баров BSS на первом плане)
    let active_flags = ActiveWorldEventFlags {
        sprout_active: snap.and_then(|s| s.active_sprout.as_ref()).is_some(),
        sprout_remaining_sec: snap
            .and_then(|s| s.active_sprout.as_ref())
            .map(|sp| sp.remaining_sec)
            .unwrap_or(0.0),
        honeystorm_remaining_sec: snap.and_then(|s| s.honeystorm_remaining_sec).unwrap_or(0.0),
        meteor_shower_remaining_sec: snap.and_then(|s| s.meteor_shower_remaining_sec).unwrap_or(0.0),
        gumdrop_rain_remaining_sec: snap.and_then(|s| s.gumdrop_rain_remaining_sec).unwrap_or(0.0),
        stick_bug_remaining_sec: snap
            .and_then(|s| s.stick_bug_challenge.as_ref())
            .map(|sb| sb.remaining_sec)
            .unwrap_or(0.0),
        mondo_chick_active: false,
    };
    let events = get_scheduled_events_status(catalog, save, &active_flags, now_ms);
    let magic_beans = get_item_count(catalog, save, ItemId::MagicBean);

    parent
        .spawn(Node {
            width: Val::Percent(100.0),
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(8.0),
            ..default()
        })
        .with_children(|ev_list| {
            for ev in events {
                let meta = get_world_event_card_meta_localized(ev.id, lang);
                let ev_col = parse_theme_color_or(&ev.color, UiPalette::ACCENT_GOLD);
                let progress = get_scheduled_event_progress_ratio(catalog, &ev) as f32;
                let (status_txt, status_bg, status_fg) = if ev.active {
                    (
                        match lang {
                            AppLanguage::Ru => format!(
                                "АКТИВНО {}",
                                format_cooldown_ui(ev.active_remaining_sec, lang)
                            ),
                            AppLanguage::En => format!(
                                "ACTIVE {}",
                                format_cooldown_ui(ev.active_remaining_sec, lang)
                            ),
                        },
                        UiPalette::BSS_TIER_GRANDMASTER,
                        UiPalette::BSS_BAR_TEXT,
                    )
                } else if !ev.unlocked {
                    (
                        format!("{} ({})", pick(lang, "ЗАКР.", "LOCKED"), ev.unlock_hint),
                        UiPalette::BSS_CARD_SUBTLE,
                        UiPalette::BSS_TEXT_MUTED,
                    )
                } else if ev.ready {
                    (
                        pick(lang, "ГОТОВО!", "READY!").to_string(),
                        UiPalette::BSS_PILL_GOLD,
                        UiPalette::BSS_BAR_TEXT,
                    )
                } else {
                    (
                        format!(
                            "{} {}",
                            pick(lang, "КД", "CD"),
                            format_cooldown_ui(ev.remaining_cooldown_sec, lang)
                        ),
                        UiPalette::BSS_CARD_SUBTLE,
                        UiPalette::BSS_TEXT_DARK,
                    )
                };

                ev_list
                    .spawn(Node {
                        width: Val::Percent(100.0),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(5.0),
                        ..default()
                    })
                    .with_children(|block| {
                        // Светлая шапка как на референсе BSS Quests
                        block
                            .spawn((
                                Node {
                                    width: Val::Percent(100.0),
                                    padding: UiRect::axes(Val::Px(8.0), Val::Px(5.0)),
                                    justify_content: JustifyContent::SpaceBetween,
                                    align_items: AlignItems::Center,
                                    flex_wrap: FlexWrap::Wrap,
                                    row_gap: Val::Px(4.0),
                                    column_gap: Val::Px(6.0),
                                    border_radius: BorderRadius::all(Val::Px(5.0)),
                                    ..default()
                                },
                                BackgroundColor(UiPalette::BSS_HEADER_STRIP),
                            ))
                            .with_children(|hdr| {
                                hdr.spawn(Node {
                                    align_items: AlignItems::Center,
                                    column_gap: Val::Px(8.0),
                                    flex_shrink: 1.0,
                                    min_width: Val::Px(0.0),
                                    ..default()
                                })
                                .with_children(|left| {
                                    left.spawn((
                                        Node {
                                            width: Val::Px(36.0),
                                            height: Val::Px(36.0),
                                            flex_shrink: 0.0,
                                            border: UiRect::all(Val::Px(2.0)),
                                            border_radius: BorderRadius::all(Val::Px(18.0)),
                                            align_items: AlignItems::Center,
                                            justify_content: JustifyContent::Center,
                                            ..default()
                                        },
                                        BackgroundColor(UiPalette::BSS_CARD_SUBTLE),
                                        BorderColor::all(bss_readable_accent(ev_col)),
                                    ))
                                    .with_children(|ic| {
                                        ic.spawn((
                                            Node {
                                                width: Val::Px(24.0),
                                                height: Val::Px(24.0),
                                                border_radius: BorderRadius::all(Val::Px(12.0)),
                                                align_items: AlignItems::Center,
                                                justify_content: JustifyContent::Center,
                                                ..default()
                                            },
                                            BackgroundColor(bss_readable_accent(ev_col)),
                                        ))
                                        .with_children(|badge| {
                                            spawn_label(badge, meta.glyph, 11.5, Color::WHITE);
                                        });
                                    });
                                    spawn_label(left, &ev.name, 14.0, UiPalette::BSS_TEXT_DARK);
                                });

                                hdr.spawn(Node {
                                    align_items: AlignItems::Center,
                                    column_gap: Val::Px(6.0),
                                    ..default()
                                })
                                .with_children(|right| {
                                    spawn_bss_pill(right, &status_txt, status_bg, status_fg, 10.5);
                                    match ev.id {
                                        ScheduledWorldEventId::Sprout => {
                                            spawn_action_button(
                                                right,
                                                UiAction::PlantMagicBean,
                                                match lang {
                                                    AppLanguage::Ru => format!("Боб ({magic_beans})"),
                                                    AppLanguage::En => format!("Bean ({magic_beans})"),
                                                },
                                                if magic_beans > 0 && cur_field.is_some() {
                                                    BtnVariant::Primary
                                                } else {
                                                    BtnVariant::Disabled
                                                },
                                                10.5,
                                                8.0,
                                                3.0,
                                            );
                                        }
                                        ScheduledWorldEventId::Honeystorm => {
                                            spawn_action_button(
                                                right,
                                                UiAction::StartHoneystorm,
                                                pick(lang, "Вызвать", "Summon"),
                                                if ev.ready {
                                                    BtnVariant::BssBuyGold
                                                } else {
                                                    BtnVariant::Disabled
                                                },
                                                10.5,
                                                8.0,
                                                3.0,
                                            );
                                        }
                                        ScheduledWorldEventId::StickBug => {
                                            spawn_action_button(
                                                right,
                                                UiAction::StartStickBug,
                                                pick(lang, "Начать", "Start"),
                                                if ev.ready {
                                                    BtnVariant::Primary
                                                } else {
                                                    BtnVariant::Disabled
                                                },
                                                10.5,
                                                8.0,
                                                3.0,
                                            );
                                        }
                                        ScheduledWorldEventId::MeteorShower => {
                                            spawn_action_button(
                                                right,
                                                UiAction::StartMeteorShower,
                                                pick(lang, "Вызвать", "Call"),
                                                if ev.ready {
                                                    BtnVariant::Info
                                                } else {
                                                    BtnVariant::Disabled
                                                },
                                                10.5,
                                                8.0,
                                                3.0,
                                            );
                                        }
                                        ScheduledWorldEventId::GumdropRain => {
                                            spawn_action_button(
                                                right,
                                                UiAction::StartGumdropRain,
                                                pick(lang, "Вызвать", "Call"),
                                                if ev.ready {
                                                    BtnVariant::Info
                                                } else {
                                                    BtnVariant::Disabled
                                                },
                                                10.5,
                                                8.0,
                                                3.0,
                                            );
                                        }
                                        ScheduledWorldEventId::MondoChick => {
                                            spawn_bss_pill(
                                                right,
                                                pick(lang, "35 пчёл", "35 Bees"),
                                                UiPalette::BSS_CARD_GOLD,
                                                UiPalette::BSS_TEXT_DARK,
                                                10.0,
                                            );
                                        }
                                    }
                                });
                            });

                        // Полоса награды / прогресса BSS (коралл -> лайм, высота 34px по эталону)
                        let bar_ratio = if ev.active || ev.ready { 1.0 } else { progress };
                        spawn_bss_progress_bar(
                            block,
                            bar_ratio,
                            THEME.ui_design.bss_quest_bar_h,
                            format!("{}\n{}", meta.reward_summary, status_txt),
                            12.0,
                        );
                    });
            }
        });

    // 2. Интерактивный 2D Атлас Горы
    section_box(
        parent,
        &match lang {
            AppLanguage::Ru => format!(
                "Горный атлас и телепорт ({}/{})",
                save.discovered_fields.len(),
                catalog.world.fields.len()
            ),
            AppLanguage::En => format!(
                "Mountain Atlas & Fast Teleport ({}/{})",
                save.discovered_fields.len(),
                catalog.world.fields.len()
            ),
        },
        |sec| {
            sec.spawn(Node {
                width: Val::Percent(100.0),
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                flex_wrap: FlexWrap::Wrap,
                row_gap: Val::Px(6.0),
                column_gap: Val::Px(6.0),
                ..default()
            })
            .with_children(|row| {
                spawn_action_button(
                    row,
                    UiAction::TeleportToHive,
                    pick(lang, "Телепорт: Улей", "Teleport: Hive"),
                    BtnVariant::BssBuyGold,
                    11.5,
                    10.0,
                    5.0,
                );
                row.spawn(Node {
                    flex_wrap: FlexWrap::Wrap,
                    column_gap: Val::Px(5.0),
                    row_gap: Val::Px(4.0),
                    align_items: AlignItems::Center,
                    ..default()
                })
                .with_children(|pol| {
                    for (txt, bg, col) in [
                        (
                            format!(
                                "{}: {}",
                                pick(lang, "Б", "W"),
                                format_num_ui(save.stats.pollen_by_color.white, lang)
                            ),
                            UiPalette::BSS_CARD_SUBTLE,
                            UiPalette::BSS_TEXT_DARK,
                        ),
                        (
                            format!(
                                "{}: {}",
                                pick(lang, "С", "B"),
                                format_num_ui(save.stats.pollen_by_color.blue, lang)
                            ),
                            UiPalette::CARD_INFO,
                            UiPalette::POLLEN_BLUE,
                        ),
                        (
                            format!(
                                "{}: {}",
                                pick(lang, "К", "R"),
                                format_num_ui(save.stats.pollen_by_color.red, lang)
                            ),
                            UiPalette::CARD_DANGER,
                            UiPalette::POLLEN_RED,
                        ),
                    ] {
                        pol.spawn((
                            Node {
                                padding: UiRect::axes(Val::Px(6.0), Val::Px(2.0)),
                                column_gap: Val::Px(4.0),
                                border: UiRect::all(Val::Px(1.0)),
                                border_radius: BorderRadius::all(Val::Px(4.0)),
                                align_items: AlignItems::Center,
                                ..default()
                            },
                            BackgroundColor(bg),
                            BorderColor::all(col),
                        ))
                        .with_children(|chip| {
                            spawn_pollen_flower_icon(chip, 13.0, col);
                            spawn_label(chip, txt, 10.5, col);
                        });
                    }
                });
            });

            // Полотно горной мини-карты
            sec.spawn((
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Px(340.0),
                    position_type: PositionType::Relative,
                    border: UiRect::all(Val::Px(2.0)),
                    border_radius: BorderRadius::all(Val::Px(THEME.ui_design.radius_md)),
                    overflow: Overflow::clip(),
                    ..default()
                },
                BackgroundColor(Color::srgb_u8(0x13, 0x22, 0x17)),
                BorderColor::all(UiPalette::BORDER_GOLD),
            ))
            .with_children(|canvas| {
                for (lbl, top, left) in [
                    (
                        pick(lang, "С — Вершина (35 пч.)", "N - Peak (35 Bees)"),
                        Some(Val::Px(6.0)),
                        Some(Val::Px(10.0)),
                    ),
                    (
                        pick(lang, "Ю — Нижние луга", "S - Lower Meadows"),
                        Some(Val::Px(316.0)),
                        Some(Val::Px(10.0)),
                    ),
                ] {
                    canvas
                        .spawn(Node {
                            position_type: PositionType::Absolute,
                            top: top.unwrap_or(Val::Auto),
                            left: left.unwrap_or(Val::Auto),
                            ..default()
                        })
                        .with_children(|n| {
                            spawn_label_shadowed(n, lbl, 12.0, UiPalette::TEXT);
                        });
                }

                for road in &map_layout.roads {
                    canvas.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Percent(road.left_pct),
                            top: Val::Percent(road.top_pct),
                            width: Val::Percent(road.width_pct),
                            height: Val::Percent(road.height_pct),
                            border_radius: BorderRadius::all(Val::Px(2.0)),
                            ..default()
                        },
                        BackgroundColor(Color::srgba(0.68, 0.58, 0.43, 0.42)),
                    ));
                }

                let hp = map_layout.hive_plaza;
                let hive_bg = Color::srgb_u8(0x70, 0x4E, 0x18);
                canvas
                    .spawn((
                        UiButton,
                        Hovered::default(),
                        UiTransform::default(),
                        ButtonBaseBg(hive_bg),
                        UiAction::TeleportToHive,
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Percent(hp.left_pct),
                            top: Val::Percent(hp.top_pct),
                            width: Val::Percent(hp.width_pct),
                            height: Val::Percent(hp.height_pct),
                            border: UiRect::all(Val::Px(2.0)),
                            border_radius: BorderRadius::all(Val::Px(THEME.ui_design.radius_sm)),
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            flex_direction: FlexDirection::Column,
                            ..default()
                        },
                        BackgroundColor(hive_bg),
                        BorderColor::all(UiPalette::ACCENT_GOLD),
                    ))
                    .with_children(|h| {
                        spawn_honey_drop_icon(h, 15.0);
                        spawn_label_shadowed(
                            h,
                            pick(lang, "УЛЕЙ", "HIVE"),
                            11.5,
                            UiPalette::ACCENT_GOLD,
                        );
                    });

                for pin in &map_layout.fields {
                    let f = pin.field;
                    let lawn = parse_theme_color_or(&f.lawn_color, UiPalette::PANEL_SUBTLE);
                    let accent = parse_theme_color_or(&f.accent_color, UiPalette::BORDER_GOLD);
                    let bg = if pin.unlocked {
                        lawn
                    } else {
                        Color::srgba(0.16, 0.16, 0.16, 0.90)
                    };
                    let border_col = if pin.is_current {
                        UiPalette::ACCENT_GOLD
                    } else if pin.boost_mult.is_some() {
                        UiPalette::ACCENT_GREEN
                    } else if pin.unlocked {
                        accent
                    } else {
                        UiPalette::BORDER_WOOD
                    };
                    let border_w = if pin.is_current { 3.0 } else { 1.8 };
                    let dom_col = dominant_color_ui(f.dominant_color);

                    canvas
                        .spawn((
                            UiButton,
                            Hovered::default(),
                            UiTransform::default(),
                            ButtonBaseBg(bg),
                            UiAction::TeleportToField(f.id),
                            Node {
                                position_type: PositionType::Absolute,
                                left: Val::Percent(pin.rect.left_pct),
                                top: Val::Percent(pin.rect.top_pct),
                                width: Val::Percent(pin.rect.width_pct),
                                height: Val::Percent(pin.rect.height_pct),
                                padding: UiRect::axes(Val::Px(2.0), Val::Px(2.0)),
                                border: UiRect::all(Val::Px(border_w)),
                                border_radius: BorderRadius::all(Val::Px(THEME.ui_design.radius_sm)),
                                flex_direction: FlexDirection::Column,
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                row_gap: Val::Px(1.0),
                                overflow: Overflow::clip(),
                                ..default()
                            },
                            BackgroundColor(bg),
                            BorderColor::all(border_col),
                        ))
                        .with_children(|tile| {
                            tile.spawn(Node {
                                column_gap: Val::Px(2.0),
                                align_items: AlignItems::Center,
                                ..default()
                            })
                            .with_children(|top| {
                                top.spawn((
                                    Node {
                                        width: Val::Px(7.0),
                                        height: Val::Px(7.0),
                                        border_radius: BorderRadius::all(Val::Px(4.0)),
                                        ..default()
                                    },
                                    BackgroundColor(dom_col),
                                ));
                                if pin.is_current {
                                    spawn_label_shadowed(
                                        top,
                                        pick(lang, "ВЫ", "YOU"),
                                        10.0,
                                        UiPalette::ACCENT_GOLD,
                                    );
                                } else if let Some(mult) = pin.boost_mult {
                                    spawn_label_shadowed(
                                        top,
                                        format!("x{mult:.0}"),
                                        10.0,
                                        UiPalette::ACCENT_GREEN,
                                    );
                                } else if !pin.unlocked {
                                    spawn_label_shadowed(
                                        top,
                                        match lang {
                                            AppLanguage::Ru => format!("{}П", f.required_bees),
                                            AppLanguage::En => format!("{}B", f.required_bees),
                                        },
                                        10.0,
                                        UiPalette::ACCENT_RED,
                                    );
                                }
                            });
                            spawn_label_shadowed(
                                tile,
                                field_short_name(catalog, f.id, lang),
                                11.0,
                                if pin.unlocked {
                                    UiPalette::TEXT
                                } else {
                                    UiPalette::TEXT_MUTED
                                },
                            );
                        });
                }
            });
        },
    );

    // 3. Ярусы горы и справочник полей (2-колоночная сетка внутри 560px панели)
    let zones = get_mountain_zone_summary(catalog, save);
    section_box(
        parent,
        pick(lang, "Ярусы горы и справочник полей", "Mountain Tiers & Fields"),
        |sec| {
            for zone in zones {
                let zcol = bss_readable_accent(parse_theme_color_or(
                    &zone.tier.accent_color,
                    UiPalette::ACCENT_GOLD,
                ));
                sec.spawn(Node {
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
                            AppLanguage::Ru => format!(
                                "{} ({} пч. | {}%)",
                                mountain_zone_label(catalog, zone.tier.tier_bees, lang),
                                zone.tier.tier_bees,
                                zone.tier.elevation_pct as u32
                            ),
                            AppLanguage::En => format!(
                                "{} ({} Bees | {}%)",
                                mountain_zone_label(catalog, zone.tier.tier_bees, lang),
                                zone.tier.tier_bees,
                                zone.tier.elevation_pct as u32
                            ),
                        },
                        14.0,
                        zcol,
                    );
                    spawn_bss_pill(
                        hdr,
                        if zone.unlocked {
                            pick(lang, "ОТКРЫТО", "OPEN")
                        } else {
                            pick(lang, "ЗАКРЫТО", "LOCKED")
                        },
                        if zone.unlocked {
                            UiPalette::BSS_CARD_ACTIVE
                        } else {
                            UiPalette::BSS_CARD_SUBTLE
                        },
                        UiPalette::BSS_TEXT_DARK,
                        11.0,
                    );
                });

                sec.spawn(Node {
                    width: Val::Percent(100.0),
                    display: Display::Grid,
                    grid_template_columns: vec![RepeatedGridTrack::flex(2, 1.0)],
                    column_gap: Val::Px(6.0),
                    row_gap: Val::Px(6.0),
                    ..default()
                })
                .with_children(|grid| {
                    for entry in zone.fields {
                        let f = entry.field;
                        let can_tp = can_teleport_to_field(catalog, save, f.id).ok;
                        let is_here = cur_field == Some(f.id);
                        let is_boosted = save.field_booster_field_id == Some(f.id)
                            || save.field_booster_extra_field_id == Some(f.id);
                        let boost_mult = save
                            .field_booster_mult
                            .unwrap_or(catalog.constants.field_boost_default_mult);
                        let layers = get_field_base_flower_layers(f);
                        let richness = get_field_flower_richness_mult(f);
                        let dom_col = dominant_color_ui(f.dominant_color);
                        let dom_text_col = bss_readable_accent(dom_col);

                        let total_w =
                            (f.color_weights.white + f.color_weights.blue + f.color_weights.red)
                                .max(0.01);
                        let w_pct = ((f.color_weights.white / total_w) * 100.0) as f32;
                        let b_pct = ((f.color_weights.blue / total_w) * 100.0) as f32;
                        let r_pct = ((f.color_weights.red / total_w) * 100.0) as f32;

                        grid.spawn((
                            Node {
                                width: Val::Percent(100.0),
                                padding: UiRect::all(Val::Px(7.0)),
                                flex_direction: FlexDirection::Column,
                                row_gap: Val::Px(4.0),
                                border: UiRect::all(Val::Px(1.5)),
                                border_radius: BorderRadius::all(Val::Px(7.0)),
                                ..default()
                            },
                            BackgroundColor(if is_here {
                                UiPalette::BSS_CARD_GOLD
                            } else if is_boosted {
                                UiPalette::BSS_CARD_ACTIVE
                            } else {
                                UiPalette::BSS_CARD_SUBTLE
                            }),
                            BorderColor::all(if is_here {
                                UiPalette::BSS_PILL_GOLD
                            } else if is_boosted {
                                UiPalette::BSS_TIER_GRANDMASTER
                            } else {
                                UiPalette::BSS_CARD_BORDER
                            }),
                        ))
                        .with_children(|card| {
                            card.spawn(Node {
                                width: Val::Percent(100.0),
                                justify_content: JustifyContent::SpaceBetween,
                                align_items: AlignItems::Center,
                                column_gap: Val::Px(4.0),
                                ..default()
                            })
                            .with_children(|top| {
                                top.spawn(Node {
                                    column_gap: Val::Px(4.0),
                                    align_items: AlignItems::Center,
                                    flex_shrink: 1.0,
                                    min_width: Val::Px(0.0),
                                    ..default()
                                })
                                .with_children(|fname| {
                                    spawn_pollen_flower_icon(fname, 14.0, dom_col);
                                    spawn_label(
                                        fname,
                                        field_short_name(catalog, f.id, lang),
                                        13.0,
                                        dom_text_col,
                                    );
                                });
                                if is_boosted {
                                    spawn_bss_pill(
                                        top,
                                        format!("x{boost_mult:.0}"),
                                        UiPalette::BSS_TIER_GRANDMASTER,
                                        UiPalette::BSS_BAR_TEXT,
                                        11.0,
                                    );
                                } else {
                                    spawn_label(
                                        top,
                                        match lang {
                                            AppLanguage::Ru => format!("С{layers} x{richness:.1}"),
                                            AppLanguage::En => format!("L{layers} x{richness:.1}"),
                                        },
                                        11.0,
                                        UiPalette::BSS_TEXT_MUTED,
                                    );
                                }
                            });

                            card.spawn((
                                Node {
                                    width: Val::Percent(100.0),
                                    height: Val::Px(5.0),
                                    border_radius: BorderRadius::all(Val::Px(3.0)),
                                    overflow: Overflow::clip(),
                                    ..default()
                                },
                                BackgroundColor(Color::srgb_u8(0x94, 0xA3, 0xB8)),
                            ))
                            .with_children(|bar| {
                                if w_pct > 0.5 {
                                    bar.spawn((
                                        Node {
                                            width: Val::Percent(w_pct),
                                            height: Val::Percent(100.0),
                                            ..default()
                                        },
                                        BackgroundColor(Color::WHITE),
                                    ));
                                }
                                if b_pct > 0.5 {
                                    bar.spawn((
                                        Node {
                                            width: Val::Percent(b_pct),
                                            height: Val::Percent(100.0),
                                            ..default()
                                        },
                                        BackgroundColor(UiPalette::POLLEN_BLUE),
                                    ));
                                }
                                if r_pct > 0.5 {
                                    bar.spawn((
                                        Node {
                                            width: Val::Percent(r_pct),
                                            height: Val::Percent(100.0),
                                            ..default()
                                        },
                                        BackgroundColor(UiPalette::POLLEN_RED),
                                    ));
                                }
                            });

                            card.spawn(Node {
                                width: Val::Percent(100.0),
                                justify_content: JustifyContent::SpaceBetween,
                                align_items: AlignItems::Center,
                                ..default()
                            })
                            .with_children(|bot| {
                                spawn_label(
                                    bot,
                                    field_color_label(catalog, f.id, lang),
                                    11.5,
                                    UiPalette::BSS_TEXT_MUTED,
                                );
                                spawn_action_button(
                                    bot,
                                    UiAction::TeleportToField(f.id),
                                    if is_here {
                                        pick(lang, "ТУТ", "HERE").to_string()
                                    } else if can_tp {
                                        pick(lang, "ТП", "Go").to_string()
                                    } else {
                                        match lang {
                                            AppLanguage::Ru => format!("{}П", f.required_bees),
                                            AppLanguage::En => format!("{}B", f.required_bees),
                                        }
                                    },
                                    if is_here {
                                        BtnVariant::Primary
                                    } else if can_tp {
                                        BtnVariant::BssBuyGold
                                    } else {
                                        BtnVariant::Disabled
                                    },
                                    11.5,
                                    9.0,
                                    4.0,
                                );
                            });
                        });
                    }
                });
            }
        },
    );

    // 4. Mini-Games: Memory Match & Ant Challenge
    let ant_passes = get_item_count(catalog, save, ItemId::AntPass);
    let free_ant_cd = get_ant_pass_free_cooldown_remaining_sec(catalog, save, now_ms);
    let can_ant = can_start_ant_challenge(catalog, save).ok;

    section_box(
        parent,
        pick(
            lang,
            "Мини-игры: Карточки и Муравьи",
            "Mini-Games: Memory Match & Ants",
        ),
        |sec| {
            sec.spawn(Node {
                width: Val::Percent(100.0),
                display: Display::Grid,
                grid_template_columns: vec![RepeatedGridTrack::flex(2, 1.0)],
                column_gap: Val::Px(6.0),
                row_gap: Val::Px(6.0),
                ..default()
            })
            .with_children(|mm_grid| {
                for tier in &catalog.events.memory_match_tiers {
                    let Ok(check) = can_play_memory_match(catalog, save, tier.id, now_ms) else {
                        continue;
                    };
                    let tcol = bss_readable_accent(parse_theme_color_or(
                        &tier.accent_color,
                        UiPalette::ACCENT_BLUE,
                    ));
                    let btn_lbl = if check.ok {
                        match lang {
                            AppLanguage::Ru => {
                                format!("Играть ({} М)", format_num_ui(tier.honey_cost, lang))
                            }
                            AppLanguage::En => {
                                format!("Play ({} H)", format_num_ui(tier.honey_cost, lang))
                            }
                        }
                    } else if check.remaining_sec > 0.0 {
                        match lang {
                            AppLanguage::Ru => {
                                format!("КД {}", format_cooldown_ui(check.remaining_sec, lang))
                            }
                            AppLanguage::En => {
                                format!("CD {}", format_cooldown_ui(check.remaining_sec, lang))
                            }
                        }
                    } else {
                        match lang {
                            AppLanguage::Ru => format!("{} пчёл", tier.required_bees),
                            AppLanguage::En => format!("{} Bees", tier.required_bees),
                        }
                    };

                    mm_grid
                        .spawn((
                            Node {
                                width: Val::Percent(100.0),
                                padding: UiRect::all(Val::Px(8.0)),
                                flex_direction: FlexDirection::Column,
                                row_gap: Val::Px(4.0),
                                border: UiRect::all(Val::Px(1.5)),
                                border_radius: BorderRadius::all(Val::Px(7.0)),
                                ..default()
                            },
                            BackgroundColor(UiPalette::BSS_CARD_SUBTLE),
                            BorderColor::all(if check.ok { tcol } else { UiPalette::BSS_CARD_BORDER }),
                        ))
                        .with_children(|card| {
                            spawn_label(
                                card,
                                memory_match_tier_name(catalog, tier.id, lang),
                                12.0,
                                tcol,
                            );
                            spawn_label(
                                card,
                                memory_match_tier_subtitle(catalog, tier.id, lang),
                                10.5,
                                UiPalette::BSS_TEXT_MUTED,
                            );
                            spawn_action_button(
                                card,
                                UiAction::StartMemoryMatch(tier.id),
                                btn_lbl,
                                if check.ok {
                                    BtnVariant::BssBuyGold
                                } else {
                                    BtnVariant::Disabled
                                },
                                11.0,
                                8.0,
                                4.0,
                            );
                        });
                }
            });

            sec.spawn((
                Node {
                    width: Val::Percent(100.0),
                    padding: UiRect::all(Val::Px(8.0)),
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    flex_wrap: FlexWrap::Wrap,
                    row_gap: Val::Px(6.0),
                    column_gap: Val::Px(6.0),
                    border: UiRect::all(Val::Px(1.5)),
                    border_radius: BorderRadius::all(Val::Px(7.0)),
                    ..default()
                },
                BackgroundColor(UiPalette::CARD_DANGER),
                BorderColor::all(UiPalette::BORDER_RED),
            ))
            .with_children(|ant_card| {
                ant_card
                    .spawn(Node {
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(2.0),
                        ..default()
                    })
                    .with_children(|info| {
                        spawn_label(
                            info,
                            match lang {
                                AppLanguage::Ru => {
                                    format!("Испытание муравьёв (Пропуска: {ant_passes})")
                                }
                                AppLanguage::En => {
                                    format!("Ant Challenge (Passes: {ant_passes})")
                                }
                            },
                            13.5,
                            UiPalette::ACCENT_RED,
                        );
                        spawn_label(
                            info,
                            match lang {
                                AppLanguage::Ru => format!(
                                    "Арена 65с | Треб.: {} пчёл | Награда: Амулет муравья",
                                    catalog.events.ant_challenge_required_bees
                                ),
                                AppLanguage::En => format!(
                                    "65s Arena | Req: {} Bees | Reward: Ant Amulet",
                                    catalog.events.ant_challenge_required_bees
                                ),
                            },
                            11.5,
                            UiPalette::TEXT_MUTED,
                        );
                    });
                ant_card
                    .spawn(Node {
                        flex_wrap: FlexWrap::Wrap,
                        column_gap: Val::Px(6.0),
                        row_gap: Val::Px(6.0),
                        ..default()
                    })
                    .with_children(|btns| {
                        spawn_action_button(
                            btns,
                            UiAction::ClaimFreeAntPass,
                            if free_ant_cd > 0.0 {
                                match lang {
                                    AppLanguage::Ru => format!(
                                        "Беспл. ({})",
                                        format_cooldown_ui(free_ant_cd, lang)
                                    ),
                                    AppLanguage::En => format!(
                                        "Free ({})",
                                        format_cooldown_ui(free_ant_cd, lang)
                                    ),
                                }
                            } else {
                                pick(lang, "Беспл. пропуск", "Free Pass").to_string()
                            },
                            if free_ant_cd <= 0.0 {
                                BtnVariant::Primary
                            } else {
                                BtnVariant::Disabled
                            },
                            11.5,
                            9.0,
                            4.0,
                        );
                        spawn_action_button(
                            btns,
                            UiAction::BuyAntPass(true),
                            match lang {
                                AppLanguage::Ru => format!(
                                    "Купить ({} Б)",
                                    format_num_ui(catalog.events.ant_pass_ticket_cost, lang)
                                ),
                                AppLanguage::En => format!(
                                    "Buy ({} T)",
                                    format_num_ui(catalog.events.ant_pass_ticket_cost, lang)
                                ),
                            },
                            if save.tickets >= catalog.events.ant_pass_ticket_cost {
                                BtnVariant::Info
                            } else {
                                BtnVariant::Disabled
                            },
                            11.5,
                            9.0,
                            4.0,
                        );
                        spawn_action_button(
                            btns,
                            UiAction::StartAntChallenge,
                            pick(lang, "Начать", "Start"),
                            if can_ant {
                                BtnVariant::Danger
                            } else {
                                BtnVariant::Disabled
                            },
                            11.5,
                            10.0,
                            4.0,
                        );
                    });
            });
        },
    );
}

// ---------------------------------------------------------------------------
// 3. Вкладка «Ранги, Вехи и Значки»
// ---------------------------------------------------------------------------

pub fn spawn_ranks_tab(
    parent: &mut ChildSpawnerCommands,
    catalog: &GameCatalog,
    save: &GameSaveState,
    ui: &UiState,
    artwork: Option<&UiArtworkCache>,
) {
    let lang = save.resolved_language();
    let d = THEME.ui_design;

    let badge_bonuses = get_badge_bonuses(catalog, Some(save));
    let badge_views = get_badge_views(catalog, Some(save));

    let total_tiers_possible = badge_views.len() * 5;
    let total_tiers_claimed: usize = badge_views.iter().map(|bv| bv.claimed_tier as usize).sum();

    // Верхняя панель управления BSS Badges: [x] Grid View + 107 / 125 Badges
    parent
        .spawn(Node {
            width: Val::Percent(100.0),
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Center,
            flex_wrap: FlexWrap::Wrap,
            row_gap: Val::Px(4.0),
            ..default()
        })
        .with_children(|hdr| {
            spawn_bss_checkbox(
                hdr,
                UiAction::ToggleBadgesGridView,
                ui.badges_grid_view,
                pick(lang, "Сетка", "Grid View"),
                Color::WHITE,
                artwork,
            );
            spawn_label_shadowed(
                hdr,
                format!(
                    "{total_tiers_claimed} / {total_tiers_possible} {}",
                    pick(lang, "Значков", "Badges")
                ),
                13.5,
                Color::WHITE,
            );
        });

    let mut general_badges = Vec::new();
    let mut field_badges = Vec::new();
    for bv in badge_views {
        let en_bname = badge_name(catalog, bv.badge.id, AppLanguage::En).to_ascii_lowercase();
        let is_field_badge = catalog.world.fields.iter().any(|f| {
            let fname = field_short_name(catalog, f.id, AppLanguage::En).to_ascii_lowercase();
            !fname.is_empty() && en_bname.contains(&fname)
        });
        if is_field_badge {
            field_badges.push(bv);
        } else {
            general_badges.push(bv);
        }
    }

    for (sec_title, is_fields_group, group_list) in [
        (pick(lang, "Основные", "General"), false, general_badges),
        (pick(lang, "Поля", "Fields"), true, field_badges),
    ] {
        if group_list.is_empty() {
            continue;
        }
        let g_claimed: usize = group_list.iter().map(|bv| bv.claimed_tier as usize).sum();
        let g_total = group_list.len() * 5;
        spawn_bss_strip_header(parent, sec_title, format!("{g_claimed} / {g_total}"));

        if ui.badges_grid_view {
            parent
                .spawn(Node {
                    width: Val::Percent(100.0),
                    display: Display::Grid,
                    grid_template_columns: vec![RepeatedGridTrack::flex(4, 1.0)],
                    column_gap: Val::Px(8.0),
                    row_gap: Val::Px(10.0),
                    ..default()
                })
                .with_children(|grid| {
                    for bv in group_list {
                        let bcol = parse_theme_color_or(&bv.badge.color, UiPalette::ACCENT_GOLD);
                        let bname = badge_name(catalog, bv.badge.id, lang);
                        let (rank_label, rank_col) = bss_badge_rank_meta(u32::from(bv.claimed_tier), lang);
                        let target_val = bv
                            .next_claimable_tier
                            .or(bv.next_target_tier)
                            .map(|t| t.target)
                            .unwrap_or(bv.value.max(1.0));
                        let visual = if is_fields_group {
                            BssBadgeVisual::Field(bcol)
                        } else {
                            BssBadgeVisual::General(bv.badge.id, bcol)
                        };

                        let mut lines = Vec::new();
                        if let Some(act) = bv.active_tier_def {
                            lines.push((
                                badge_tier_bonus_label(catalog, bv.badge.id, act.tier, lang),
                                UiPalette::ACCENT_GREEN,
                            ));
                        }
                        if bv.next_claimable_tier.is_none() && bv.next_target_tier.is_none() {
                            lines.push((
                                match lang {
                                    AppLanguage::Ru => {
                                        format!("Выполнено! (Всего: {})", format_num_ui(bv.value, lang))
                                    }
                                    AppLanguage::En => {
                                        format!("Complete! (Total: {})", format_num_ui(bv.value, lang))
                                    }
                                },
                                UiPalette::TEXT,
                            ));
                        } else {
                            lines.push((
                                format!(
                                    "{} / {}",
                                    format_num_ui(bv.value, lang),
                                    format_num_ui(target_val, lang)
                                ),
                                UiPalette::TEXT,
                            ));
                        }
                        if let Some(next_cl) = bv.next_claimable_tier {
                            lines.push((
                                match lang {
                                    AppLanguage::Ru => format!(
                                        "Нажмите, чтобы забрать Ур.{} (+{} Б)!",
                                        next_cl.tier,
                                        format_num_ui(next_cl.reward_tickets, lang)
                                    ),
                                    AppLanguage::En => format!(
                                        "Click to Claim Tier {} (+{} T)!",
                                        next_cl.tier,
                                        format_num_ui(next_cl.reward_tickets, lang)
                                    ),
                                },
                                UiPalette::ACCENT_GOLD,
                            ));
                        }

                        grid.spawn((
                            UiButton,
                            Hovered::default(),
                            ButtonBaseBg(Color::NONE),
                            UiTransform::default(),
                            UiAction::ClaimBadge(bv.badge.id),
                            HudHoverTooltip {
                                key: format!("badge_grid_{:?}_{}", bv.badge.id, bv.claimed_tier),
                                title: format!("{bname} - {rank_label}"),
                                title_color: rank_col,
                                lines,
                            },
                            Node {
                                width: Val::Percent(100.0),
                                position_type: PositionType::Relative,
                                align_items: AlignItems::Center,
                                justify_content: JustifyContent::Center,
                                padding: UiRect::all(Val::Px(2.0)),
                                ..default()
                            },
                            BackgroundColor(Color::NONE),
                        ))
                        .with_children(|cell| {
                            spawn_bss_circle_badge(
                                cell,
                                74.0,
                                u32::from(bv.claimed_tier),
                                bcol,
                                visual,
                                artwork,
                            );
                            if bv.next_claimable_tier.is_some() {
                                cell.spawn((
                                    Node {
                                        position_type: PositionType::Absolute,
                                        right: Val::Px(4.0),
                                        top: Val::Px(2.0),
                                        padding: UiRect::axes(Val::Px(5.0), Val::Px(1.0)),
                                        border: UiRect::all(Val::Px(1.5)),
                                        border_radius: BorderRadius::all(Val::Px(6.0)),
                                        ..default()
                                    },
                                    BackgroundColor(UiPalette::BSS_PILL_GOLD),
                                    BorderColor::all(Color::WHITE),
                                ))
                                .with_children(|dot| {
                                    spawn_label(dot, "!", 10.0, UiPalette::BSS_BAR_TEXT);
                                });
                            }
                        });
                    }
                });
        } else {
            parent
                .spawn(Node {
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(6.0),
                    ..default()
                })
                .with_children(|list| {
                    for bv in group_list {
                        let bcol = parse_theme_color_or(&bv.badge.color, UiPalette::ACCENT_GOLD);
                        let bname = badge_name(catalog, bv.badge.id, lang);
                        let (rank_label, rank_col) = bss_badge_rank_meta(u32::from(bv.claimed_tier), lang);
                        let target_val = bv
                            .next_claimable_tier
                            .or(bv.next_target_tier)
                            .map(|t| t.target)
                            .unwrap_or(bv.value.max(1.0));
                        let ratio = if bv.next_claimable_tier.is_none() && bv.next_target_tier.is_none() {
                            1.0
                        } else {
                            (bv.value / target_val.max(1.0)).clamp(0.0, 1.0) as f32
                        };
                        let visual = if is_fields_group {
                            BssBadgeVisual::Field(bcol)
                        } else {
                            BssBadgeVisual::General(bv.badge.id, bcol)
                        };
                        let card_bg = if bv.claimed_tier >= 5 {
                            UiPalette::BSS_CARD_GRANDMASTER
                        } else if bv.claimed_tier == 4 {
                            UiPalette::BSS_CARD_MASTER
                        } else {
                            UiPalette::BSS_CARD_BG
                        };
                        let sub_text_col = if bv.claimed_tier >= 4 {
                            UiPalette::BSS_TEXT_DARK
                        } else {
                            UiPalette::BSS_TEXT_MUTED
                        };

                        list.spawn((
                            Hovered::default(),
                            HudHoverTooltip {
                                key: format!("badge_list_{:?}_{}", bv.badge.id, bv.claimed_tier),
                                title: format!("{bname} - {rank_label}"),
                                title_color: rank_col,
                                lines: vec![
                                    (
                                        bv.active_tier_def
                                            .map(|act| badge_tier_bonus_label(catalog, bv.badge.id, act.tier, lang))
                                            .unwrap_or_else(|| pick(lang, "Бонус пока не открыт", "Bonus locked").to_string()),
                                        UiPalette::ACCENT_GREEN,
                                    ),
                                    (
                                        match lang {
                                            AppLanguage::Ru => format!("Прогресс: {}", format_num_ui(bv.value, lang)),
                                            AppLanguage::En => format!("Total: {}", format_num_ui(bv.value, lang)),
                                        },
                                        UiPalette::TEXT,
                                    ),
                                ],
                            },
                            Node {
                                width: Val::Percent(100.0),
                                padding: UiRect::all(Val::Px(8.0)),
                                column_gap: Val::Px(10.0),
                                align_items: AlignItems::Center,
                                border: UiRect::all(Val::Px(1.5)),
                                border_radius: BorderRadius::all(Val::Px(6.0)),
                                ..default()
                            },
                            BackgroundColor(card_bg),
                            BorderColor::all(UiPalette::BSS_CARD_BORDER),
                        ))
                        .with_children(|card| {
                            spawn_bss_circle_badge(
                                card,
                                62.0,
                                u32::from(bv.claimed_tier),
                                bcol,
                                visual,
                                artwork,
                            );

                            card.spawn(Node {
                                flex_grow: 1.0,
                                min_width: Val::Px(0.0),
                                flex_direction: FlexDirection::Column,
                                row_gap: Val::Px(4.0),
                                ..default()
                            })
                            .with_children(|col| {
                                col.spawn(Node {
                                    width: Val::Percent(100.0),
                                    justify_content: JustifyContent::SpaceBetween,
                                    align_items: AlignItems::Center,
                                    flex_wrap: FlexWrap::Wrap,
                                    row_gap: Val::Px(4.0),
                                    column_gap: Val::Px(6.0),
                                    ..default()
                                })
                                .with_children(|top| {
                                    top.spawn(Node {
                                        align_items: AlignItems::Center,
                                        column_gap: Val::Px(6.0),
                                        flex_wrap: FlexWrap::Wrap,
                                        ..default()
                                    })
                                    .with_children(|left| {
                                        spawn_label(left, bname, 14.5, UiPalette::BSS_TEXT_DARK);
                                        spawn_bss_pill(left, rank_label, rank_col, UiPalette::BSS_BAR_TEXT, 11.0);
                                    });
                                    if let Some(next_cl) = bv.next_claimable_tier {
                                        spawn_action_button(
                                            top,
                                            UiAction::ClaimBadge(bv.badge.id),
                                            match lang {
                                                AppLanguage::Ru => format!(
                                                    "Забрать (+{} Б)",
                                                    format_num_ui(next_cl.reward_tickets, lang)
                                                ),
                                                AppLanguage::En => format!(
                                                    "Claim (+{} T)",
                                                    format_num_ui(next_cl.reward_tickets, lang)
                                                ),
                                            },
                                            BtnVariant::BssBuyGold,
                                            10.5,
                                            8.0,
                                            3.0,
                                        );
                                    }
                                });

                                if let Some(act) = bv.active_tier_def {
                                    spawn_label(
                                        col,
                                        format!(
                                            "{}: {}",
                                            pick(lang, "Бонус значка", "Badge Bonus"),
                                            badge_tier_bonus_label(catalog, bv.badge.id, act.tier, lang)
                                        ),
                                        11.0,
                                        sub_text_col,
                                    );
                                } else {
                                    spawn_label(
                                        col,
                                        pick(
                                            lang,
                                            "Бонус значка: достигните порога уровня 1",
                                            "Badge Bonus: Reach Tier 1 target to unlock",
                                        ),
                                        11.0,
                                        sub_text_col,
                                    );
                                }

                                // 5-шаговая шкала уровней значка (как на скриншоте BSS List View)
                                col.spawn(Node {
                                    width: Val::Percent(100.0),
                                    column_gap: Val::Px(4.0),
                                    flex_wrap: FlexWrap::Wrap,
                                    ..default()
                                })
                                .with_children(|steps| {
                                    for step_idx in 1u32..=5 {
                                        let (bg, fg) = if u32::from(bv.claimed_tier) == step_idx {
                                            (UiPalette::BSS_TIER_GRANDMASTER, UiPalette::BSS_BAR_TEXT)
                                        } else if u32::from(bv.claimed_tier) > step_idx {
                                            (Color::srgb_u8(0xCB, 0xD5, 0xE1), UiPalette::BSS_TEXT_DARK)
                                        } else {
                                            (Color::srgb_u8(0xE2, 0xE8, 0xF0), UiPalette::BSS_TEXT_MUTED)
                                        };
                                        spawn_bss_pill(steps, format!("T{step_idx}"), bg, fg, 10.0);
                                    }
                                });

                                let next_tier = bv.next_claimable_tier.or(bv.next_target_tier);
                                let prog_label = if let Some(nxt) = next_tier {
                                    format!(
                                        "{} / {}",
                                        format_num_ui(bv.value, lang),
                                        format_num_ui(nxt.target, lang)
                                    )
                                } else {
                                    match lang {
                                        AppLanguage::Ru => format!(
                                            "Выполнено! (Всего: {})",
                                            format_num_ui(bv.value, lang)
                                        ),
                                        AppLanguage::En => format!(
                                            "Complete! (Total: {})",
                                            format_num_ui(bv.value, lang)
                                        ),
                                    }
                                };
                                let reward_ticket_badge = next_tier
                                    .map(|nxt| format!("x{}", format_num_ui(nxt.reward_tickets, lang)));
                                spawn_bss_badge_progress_bar(
                                    col,
                                    ratio,
                                    24.0,
                                    prog_label,
                                    reward_ticket_badge,
                                    11.0,
                                );
                            });
                        });
                    }
                });
        }
    }

    // Сводный бонус всех значков
    section_box(
        parent,
        &match lang {
            AppLanguage::Ru => format!(
                "Суммарный бонус значков ({} ур. | +{:.0}% Пыльца | +{:.0}% Вмест.)",
                badge_bonuses.claimed_tiers_count,
                badge_bonuses.pollen_bonus * 100.0,
                badge_bonuses.capacity_bonus * 100.0
            ),
            AppLanguage::En => format!(
                "Total Badge Bonuses ({} tiers | +{:.0}% Pollen | +{:.0}% Cap)",
                badge_bonuses.claimed_tiers_count,
                badge_bonuses.pollen_bonus * 100.0,
                badge_bonuses.capacity_bonus * 100.0
            ),
        },
        |_| {},
    );

    // Ранг мастерства и индекс коллекции
    if let Ok(mastery) = get_mastery_rank_summary(catalog, Some(save)) {
        let progress = get_collection_progress(catalog, Some(save));
        section_box(
            parent,
            pick(lang, "Ранг мастерства и коллекция", "Mastery Rank & Collection"),
            |sec| {
                let col = bss_readable_accent(parse_theme_color_or(
                    &mastery.rank.color,
                    UiPalette::ACCENT_GOLD,
                ));
                sec.spawn(Node {
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(8.0),
                    ..default()
                })
                .with_children(|hdr| {
                    spawn_rank_crest_icon(hdr, 24.0, col, artwork);
                    spawn_label(
                        hdr,
                        match lang {
                            AppLanguage::Ru => format!(
                                "Ранг {}: {} ({} очк.{})",
                                mastery.rank.rank,
                                mastery_rank_title(catalog, mastery.rank.rank, lang),
                                format_num_ui(mastery.points, lang),
                                mastery
                                    .next_rank
                                    .as_ref()
                                    .map(|n| format!(" / {}", format_num_ui(n.required_points, lang)))
                                    .unwrap_or_default()
                            ),
                            AppLanguage::En => format!(
                                "Rank {}: {} ({} pts{})",
                                mastery.rank.rank,
                                mastery_rank_title(catalog, mastery.rank.rank, lang),
                                format_num_ui(mastery.points, lang),
                                mastery
                                    .next_rank
                                    .as_ref()
                                    .map(|n| format!(" / {}", format_num_ui(n.required_points, lang)))
                                    .unwrap_or_default()
                            ),
                        },
                        13.0,
                        col,
                    );
                });
                spawn_bss_progress_bar(
                    sec,
                    mastery.progress_ratio as f32,
                    20.0,
                    format!("{:.0}%", mastery.progress_ratio * 100.0),
                    11.0,
                );
                spawn_label(
                    sec,
                    match lang {
                        AppLanguage::Ru => format!(
                            "Бонусы: +{:.0}% Пыльца | +{:.0}% Вмест. | +{:.0}% Перераб. | +{:.0}% Атака",
                            mastery.bonuses.pollen_bonus * 100.0,
                            mastery.bonuses.capacity_bonus * 100.0,
                            mastery.bonuses.convert_bonus * 100.0,
                            mastery.bonuses.attack_bonus * 100.0
                        ),
                        AppLanguage::En => format!(
                            "Bonuses: +{:.0}% Pollen | +{:.0}% Cap | +{:.0}% Conv | +{:.0}% Atk",
                            mastery.bonuses.pollen_bonus * 100.0,
                            mastery.bonuses.capacity_bonus * 100.0,
                            mastery.bonuses.convert_bonus * 100.0,
                            mastery.bonuses.attack_bonus * 100.0
                        ),
                    },
                    11.0,
                    bss_readable_accent(UiPalette::ACCENT_GREEN),
                );
                spawn_label(
                    sec,
                    match lang {
                        AppLanguage::Ru => format!(
                            "Коллекция ({:.0}%): Пчёлы {}/{} (Одар. {}) | Поля {}/{} | Снаряж. {}/{} | Амулеты {}/{} | Стикеры {}/{}",
                            progress.overall_percent,
                            progress.unique_bees_owned,
                            progress.total_bees_species,
                            progress.unique_gifted_owned,
                            progress.unlocked_fields_count,
                            progress.total_fields_count,
                            progress.unlocked_gear_count,
                            progress.total_gear_count,
                            progress.amulets_owned,
                            progress.total_amulets,
                            progress.stacked_stickers,
                            progress.total_stickers
                        ),
                        AppLanguage::En => format!(
                            "Collection ({:.0}%): Bees {}/{} (Gifted {}) | Fields {}/{} | Gear {}/{} | Amulets {}/{} | Stickers {}/{}",
                            progress.overall_percent,
                            progress.unique_bees_owned,
                            progress.total_bees_species,
                            progress.unique_gifted_owned,
                            progress.unlocked_fields_count,
                            progress.total_fields_count,
                            progress.unlocked_gear_count,
                            progress.total_gear_count,
                            progress.amulets_owned,
                            progress.total_amulets,
                            progress.stacked_stickers,
                            progress.total_stickers
                        ),
                    },
                    10.5,
                    UiPalette::BSS_TEXT_MUTED,
                );
            },
        );
    }

    // Стек стикеров
    let stack = get_sticker_stack_bonuses(catalog, Some(save));
    section_box(
        parent,
        &match lang {
            AppLanguage::Ru => format!(
                "Стек стикеров ({}/{}) | В сумке: {}",
                stack.stacked_count,
                catalog.stickers.stickers.len(),
                stack.total_owned_count
            ),
            AppLanguage::En => format!(
                "Sticker Stack ({}/{}) | Loose: {}",
                stack.stacked_count,
                catalog.stickers.stickers.len(),
                stack.total_owned_count
            ),
        },
        |sec| {
            spawn_label(
                sec,
                match lang {
                    AppLanguage::Ru => format!(
                        "Бонусы: +{:.0}% Пыльца | +{:.0}% Вмест. | +{:.0}% Перераб. | +{:.0}% Атака",
                        stack.pollen_bonus * 100.0,
                        stack.capacity_bonus * 100.0,
                        stack.convert_bonus * 100.0,
                        stack.attack_bonus * 100.0
                    ),
                    AppLanguage::En => format!(
                        "Stack: +{:.0}% Pollen | +{:.0}% Cap | +{:.0}% Conv | +{:.0}% Atk",
                        stack.pollen_bonus * 100.0,
                        stack.capacity_bonus * 100.0,
                        stack.convert_bonus * 100.0,
                        stack.attack_bonus * 100.0
                    ),
                },
                11.0,
                bss_readable_accent(UiPalette::ACCENT_GREEN),
            );
            for st in &catalog.stickers.stickers {
                let owned = get_sticker_count(Some(save), st.id);
                let stacked = is_sticker_stacked(Some(save), st.id);
                let cost = get_sticker_def_ticket_price(catalog, st);
                let st_accent = parse_theme_color_or(&st.accent_color, UiPalette::ACCENT_GOLD);
                let st_text_col = bss_readable_accent(st_accent);

                sec.spawn((
                    Node {
                        width: Val::Percent(100.0),
                        padding: UiRect::all(Val::Px(7.0)),
                        justify_content: JustifyContent::SpaceBetween,
                        align_items: AlignItems::Center,
                        flex_wrap: FlexWrap::Wrap,
                        row_gap: Val::Px(5.0),
                        border: UiRect::all(Val::Px(1.5)),
                        border_radius: BorderRadius::all(Val::Px(6.0)),
                        ..default()
                    },
                    BackgroundColor(if stacked {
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
                        spawn_sticker_icon(left, 32.0, st.id, st_accent, artwork);
                        left.spawn(Node {
                            flex_direction: FlexDirection::Column,
                            flex_shrink: 1.0,
                            min_width: Val::Px(0.0),
                            row_gap: Val::Px(2.0),
                            ..default()
                        })
                        .with_children(|info| {
                            spawn_label(
                                info,
                                format!(
                                    "{} [{}] ({owned})",
                                    sticker_name(catalog, st.id, lang),
                                    sticker_rarity_label(st.rarity, lang)
                                ),
                                12.0,
                                st_text_col,
                            );
                            spawn_label(
                                info,
                                format!(
                                    "{} | {}",
                                    sticker_stack_bonus_label(catalog, st.id, lang),
                                    sticker_source_hint(catalog, st.id, lang)
                                ),
                                d.font_xs,
                                UiPalette::BSS_TEXT_MUTED,
                            );
                        });
                    });
                    row.spawn(Node {
                        column_gap: Val::Px(5.0),
                        ..default()
                    })
                    .with_children(|btns| {
                        if stacked {
                            spawn_bss_pill(
                                btns,
                                pick(lang, "В СТЕКЕ", "STACKED"),
                                UiPalette::BSS_TIER_GRANDMASTER,
                                UiPalette::BSS_BAR_TEXT,
                                10.5,
                            );
                        } else if owned > 0 {
                            spawn_action_button(
                                btns,
                                UiAction::StackSticker(st.id),
                                pick(lang, "В стек", "Stack"),
                                BtnVariant::Primary,
                                10.5,
                                8.0,
                                4.0,
                            );
                        }
                        spawn_action_button(
                            btns,
                            UiAction::BuySticker(st.id),
                            match lang {
                                AppLanguage::Ru => format!("{} Б", format_num_ui(cost, lang)),
                                AppLanguage::En => format!("{} T", format_num_ui(cost, lang)),
                            },
                            if save.tickets >= cost {
                                BtnVariant::BssBuyGold
                            } else {
                                BtnVariant::Disabled
                            },
                            10.5,
                            8.0,
                            4.0,
                        );
                    });
                });
            }
        },
    );

    // Мета-вехи
    if let Ok(milestones) = get_meta_milestone_views(catalog, Some(save)) {
        section_box(
            parent,
            pick(lang, "Вехи мета-прогресса (15)", "Meta Milestones (15)"),
            |sec| {
                for v in milestones {
                    let mcol = bss_readable_accent(parse_theme_color_or(
                        &v.def.color,
                        UiPalette::ACCENT_GOLD,
                    ));
                    sec.spawn((
                        Node {
                            width: Val::Percent(100.0),
                            padding: UiRect::all(Val::Px(7.0)),
                            flex_direction: FlexDirection::Column,
                            row_gap: Val::Px(4.0),
                            border: UiRect::all(Val::Px(1.5)),
                            border_radius: BorderRadius::all(Val::Px(6.0)),
                            ..default()
                        },
                        BackgroundColor(if v.claimed {
                            UiPalette::BSS_CARD_ACTIVE
                        } else {
                            UiPalette::BSS_CARD_SUBTLE
                        }),
                        BorderColor::all(UiPalette::BSS_CARD_BORDER),
                    ))
                    .with_children(|card| {
                        card.spawn(Node {
                            width: Val::Percent(100.0),
                            justify_content: JustifyContent::SpaceBetween,
                            align_items: AlignItems::Center,
                            flex_wrap: FlexWrap::Wrap,
                            row_gap: Val::Px(4.0),
                            ..default()
                        })
                        .with_children(|top| {
                            spawn_label(
                                top,
                                match lang {
                                    AppLanguage::Ru => format!(
                                        "{} (+{} очк., +{} Б)",
                                        meta_milestone_title(catalog, v.def.id, lang),
                                        format_num_ui(v.def.mastery_points, lang),
                                        format_num_ui(v.def.reward_tickets, lang)
                                    ),
                                    AppLanguage::En => format!(
                                        "{} (+{} pts, +{} T)",
                                        meta_milestone_title(catalog, v.def.id, lang),
                                        format_num_ui(v.def.mastery_points, lang),
                                        format_num_ui(v.def.reward_tickets, lang)
                                    ),
                                },
                                12.0,
                                mcol,
                            );
                            if v.claimed {
                                spawn_bss_pill(
                                    top,
                                    pick(lang, "ПОЛУЧЕНО", "CLAIMED"),
                                    UiPalette::BSS_TIER_GRANDMASTER,
                                    UiPalette::BSS_BAR_TEXT,
                                    10.0,
                                );
                            } else if v.reached {
                                spawn_action_button(
                                    top,
                                    UiAction::ClaimMetaMilestone(v.def.id),
                                    pick(lang, "Забрать", "Claim"),
                                    BtnVariant::BssBuyGold,
                                    10.5,
                                    8.0,
                                    4.0,
                                );
                            }
                        });
                        spawn_label(
                            card,
                            meta_milestone_description(catalog, v.def.id, lang),
                            d.font_xs,
                            UiPalette::BSS_TEXT_MUTED,
                        );
                        spawn_bss_progress_bar(
                            card,
                            v.ratio as f32,
                            19.0,
                            format!(
                                "{} / {}",
                                format_num_ui(v.value, lang),
                                format_num_ui(v.def.target, lang)
                            ),
                            10.5,
                        );
                    });
                }
            },
        );
    }
}

//! Вкладка «Магазин»: витрина Showcase в 2 колонки с 3D-портретами (Gear, Equipment, Boosts).

use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use roymed_core::catalog::GameCatalog;
use roymed_core::i18n::{
    backpack_description, backpack_name, backpack_passive_desc, belt_description, belt_name,
    boots_description, boots_name, equipment_set_description, equipment_set_name,
    guard_description, guard_name, hotbar_item_description, hotbar_item_name, item_name,
    mask_description, mask_name, pick, pollen_color_label, special_shop_item_description,
    sprinkler_description, sprinkler_name, tool_name, tool_passive_desc, tool_shape_label,
};
use roymed_core::logic::{
    get_active_equipment_sets, get_gather_coefficient, get_item_count, get_player_stat_summary,
    resolve_equipped_guards,
};
use roymed_core::types::{
    AppLanguage, ConsumableItemId, EquipmentBonuses, GameSaveState, GuardSlotSide, HudSnapshot,
    ItemId, PollenColor, ToolId,
};

use crate::i18n::{branch_tag_label, format_num_ui};
use crate::render::{PortraitKey, StudioPortraitCache};
use crate::theme::{parse_theme_color_or, THEME};

use super::artwork::UiArtworkCache;
use super::common::{
    bss_readable_accent, now_epoch_ms, parse_colored_stat_lines, pollen_color_ui,
    spawn_3d_portrait_or_fallback, spawn_action_button, spawn_bss_pill,
    spawn_colored_stat_lines, spawn_honey_drop_icon, spawn_label, spawn_portrait_gear_icon,
    spawn_resource_pip_icon, spawn_ticket_icon, BtnVariant, GearIconKind, UiPalette,
};
use super::hud::HudHoverTooltip;
use super::{ShopSubtab, UiAction, UiState};

pub fn spawn_shop_tab(
    parent: &mut ChildSpawnerCommands,
    catalog: &GameCatalog,
    save: &GameSaveState,
    _snap: Option<&HudSnapshot>,
    ui: &UiState,
    portraits: Option<&StudioPortraitCache>,
    artwork: Option<&UiArtworkCache>,
) {
    let lang = save.resolved_language();

    parent
        .spawn(Node {
            width: Val::Percent(100.0),
            flex_wrap: FlexWrap::Wrap,
            column_gap: Val::Px(6.0),
            row_gap: Val::Px(6.0),
            ..default()
        })
        .with_children(|tabs| {
            let defs: &[(ShopSubtab, &str)] = &[
                (
                    ShopSubtab::Gear,
                    pick(lang, "Инструменты и Рюкзаки", "Tools & Packs"),
                ),
                (
                    ShopSubtab::Equipment,
                    pick(lang, "Броня и Сеты", "Armor & Sets"),
                ),
                (
                    ShopSubtab::Boosts,
                    pick(lang, "Билеты и Бусты", "Tickets & Boosts"),
                ),
            ];
            for &(sub, title) in defs {
                spawn_action_button(
                    tabs,
                    UiAction::SetShopSubtab(sub),
                    title,
                    if ui.shop_subtab == sub {
                        BtnVariant::BssBuyGold
                    } else {
                        BtnVariant::BssLight
                    },
                    11.5,
                    10.0,
                    6.0,
                );
            }
        });

    match ui.shop_subtab {
        ShopSubtab::Gear => spawn_gear_subtab(parent, catalog, save, lang, portraits, artwork),
        ShopSubtab::Equipment => spawn_equipment_subtab(parent, catalog, save, lang, portraits, artwork),
        ShopSubtab::Boosts => spawn_boosts_subtab(parent, catalog, save, lang, portraits, artwork),
    }
}

fn shop_section(
    parent: &mut ChildSpawnerCommands,
    title: &str,
    build: impl FnOnce(&mut ChildSpawnerCommands),
) {
    let d = THEME.ui_design;
    parent
        .spawn((
            Node {
                width: Val::Percent(100.0),
                padding: UiRect::all(Val::Px(10.0)),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(8.0),
                border: UiRect::all(Val::Px(1.5)),
                border_radius: BorderRadius::all(Val::Px(10.0)),
                ..default()
            },
            BackgroundColor(UiPalette::BSS_CARD_BG),
            BorderColor::all(UiPalette::BSS_CARD_BORDER),
        ))
        .with_children(|card| {
            card.spawn((
                Node {
                    width: Val::Percent(100.0),
                    padding: UiRect::axes(Val::Px(8.0), Val::Px(5.0)),
                    border_radius: BorderRadius::all(Val::Px(6.0)),
                    ..default()
                },
                BackgroundColor(UiPalette::PANEL_HEADER),
            ))
            .with_children(|hdr| {
                spawn_label(hdr, title, d.font_subtitle, UiPalette::ACCENT_GOLD);
            });
            build(card);
        });
}

fn shop_showcase_grid(
    parent: &mut ChildSpawnerCommands,
    build: impl FnOnce(&mut ChildSpawnerCommands),
) {
    parent
        .spawn(Node {
            width: Val::Percent(100.0),
            display: Display::Grid,
            grid_template_columns: vec![RepeatedGridTrack::flex(2, 1.0)],
            column_gap: Val::Px(10.0),
            row_gap: Val::Px(10.0),
            ..default()
        })
        .with_children(build);
}

fn spawn_shop_stat_chip(parent: &mut ChildSpawnerCommands, text: impl Into<String>, fg: Color) {
    parent
        .spawn((
            Node {
                flex_shrink: 0.0,
                padding: UiRect::axes(Val::Px(7.0), Val::Px(3.0)),
                border: UiRect::all(Val::Px(1.0)),
                border_radius: BorderRadius::all(Val::Px(5.0)),
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(UiPalette::PANEL_HEADER),
            BorderColor::all(UiPalette::BORDER_WOOD),
        ))
        .with_children(|chip| {
            spawn_label(chip, text, 10.5, fg);
        });
}

fn format_buy_honey(amount: f64, lang: AppLanguage) -> String {
    match lang {
        AppLanguage::Ru => format!("Купить {}", format_num_ui(amount, lang)),
        AppLanguage::En => format!("Buy {}", format_num_ui(amount, lang)),
    }
}

fn format_buy_tickets(amount: f64, lang: AppLanguage) -> String {
    match lang {
        AppLanguage::Ru => format!("Купить {} бил.", format_num_ui(amount, lang)),
        AppLanguage::En => format!("Buy {} tkt", format_num_ui(amount, lang)),
    }
}

fn equipment_bonuses_to_chips(b: &EquipmentBonuses, lang: AppLanguage) -> Vec<(String, Color)> {
    let mut chips = Vec::new();
    let mut push = |val: f64, ru: &str, en: &str, col: Color| {
        if val.abs() > 1e-6 && val.is_finite() {
            let pct = (val * 100.0).round();
            chips.push((format!("+{pct:.0}% {}", pick(lang, ru, en)), col));
        }
    };
    push(b.red_pollen_bonus, "Красн.", "Red", UiPalette::POLLEN_RED);
    push(b.blue_pollen_bonus, "Син.", "Blue", UiPalette::POLLEN_BLUE);
    push(b.white_pollen_bonus, "Бел.", "White", UiPalette::POLLEN_WHITE);
    push(b.pollen_bonus, "Пыльца", "Pollen", UiPalette::ACCENT_GOLD);
    push(b.capacity_bonus, "Вмест.", "Cap.", UiPalette::ACCENT_GOLD);
    push(b.convert_bonus, "Конв.", "Conv.", UiPalette::ACCENT_GOLD);
    push(b.speed_bonus, "Скор.", "Spd", UiPalette::ACCENT_BLUE);
    push(b.attack_bonus, "Атк.", "Atk", UiPalette::ACCENT_RED);
    push(b.defense_bonus, "Защ.", "Def", UiPalette::ACCENT_GREEN);
    chips
}

#[allow(clippy::too_many_arguments)]
fn shop_showcase_equipment_card(
    grid: &mut ChildSpawnerCommands,
    portraits: Option<&StudioPortraitCache>,
    artwork: Option<&UiArtworkCache>,
    portrait_key: PortraitKey,
    fallback_kind: GearIconKind,
    tooltip_key: String,
    name: &str,
    tag_label: Option<&str>,
    stat_chips: &[(String, Color)],
    desc: &str,
    accent_color: Color,
    owned: bool,
    equipped: bool,
    cost_label: String,
    can_buy: bool,
    action: UiAction,
    lang: AppLanguage,
) {
    let title_col = bss_readable_accent(accent_color);
    let mut tip_lines: Vec<(String, Color)> = stat_chips
        .iter()
        .map(|(s, c)| (s.clone(), *c))
        .collect();
    if !desc.is_empty() {
        tip_lines.extend(parse_colored_stat_lines(desc));
    }

    grid.spawn((
        Hovered::default(),
        HudHoverTooltip {
            key: tooltip_key,
            title: name.to_string(),
            title_color: title_col,
            lines: tip_lines,
        },
        Node {
            width: Val::Percent(100.0),
            padding: UiRect::all(Val::Px(10.0)),
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::SpaceBetween,
            row_gap: Val::Px(8.0),
            border: UiRect::all(Val::Px(if equipped { 2.0 } else { 1.5 })),
            border_radius: BorderRadius::all(Val::Px(9.0)),
            ..default()
        },
        BackgroundColor(if equipped {
            UiPalette::BSS_CARD_ACTIVE
        } else {
            UiPalette::BSS_CARD_SUBTLE
        }),
        BorderColor::all(if equipped {
            UiPalette::BSS_TIER_GRANDMASTER
        } else {
            UiPalette::BSS_CARD_BORDER
        }),
    ))
    .with_children(|card| {
        card.spawn(Node {
            width: Val::Percent(100.0),
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(7.0),
            ..default()
        })
        .with_children(|top| {
            // Витринный заголовок с 3D-превью 58px и аккуратным названием
            top.spawn(Node {
                width: Val::Percent(100.0),
                column_gap: Val::Px(9.0),
                align_items: AlignItems::Center,
                ..default()
            })
            .with_children(|hdr| {
                spawn_3d_portrait_or_fallback(
                    hdr,
                    portraits,
                    portrait_key,
                    58.0,
                    accent_color,
                    equipped,
                    |icon| {
                        spawn_portrait_gear_icon(
                            icon,
                            40.0,
                            portrait_key,
                            fallback_kind,
                            accent_color,
                            UiPalette::ACCENT_GOLD,
                            artwork,
                        );
                    },
                );
                hdr.spawn(Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(3.0),
                    flex_grow: 1.0,
                    flex_shrink: 1.0,
                    min_width: Val::Px(0.0),
                    ..default()
                })
                .with_children(|title_col_node| {
                    title_col_node.spawn((
                        Node {
                            width: Val::Percent(100.0),
                            min_width: Val::Px(0.0),
                            flex_shrink: 1.0,
                            ..default()
                        },
                        Text::new(name.to_string()),
                        TextFont {
                            font_size: FontSize::Px(13.5),
                            ..default()
                        },
                        TextColor(title_col),
                        TextLayout::new(Justify::Left, LineBreak::WordBoundary),
                    ));
                });
            });

            if let Some(tag) = tag_label {
                top.spawn((
                    Node {
                        width: Val::Percent(100.0),
                        padding: UiRect::axes(Val::Px(8.0), Val::Px(4.0)),
                        border: UiRect::all(Val::Px(1.0)),
                        border_radius: BorderRadius::all(Val::Px(5.0)),
                        ..default()
                    },
                    BackgroundColor(UiPalette::PANEL_HEADER),
                    BorderColor::all(UiPalette::BORDER_WOOD.with_alpha(0.65)),
                ))
                .with_children(|tag_box| {
                    tag_box.spawn((
                        Node {
                            width: Val::Percent(100.0),
                            min_width: Val::Px(0.0),
                            flex_shrink: 1.0,
                            ..default()
                        },
                        Text::new(tag.to_string()),
                        TextFont {
                            font_size: FontSize::Px(10.5),
                            ..default()
                        },
                        TextColor(UiPalette::TEXT_MUTED),
                        TextLayout::new(Justify::Left, LineBreak::WordBoundary),
                    ));
                });
            }

            if !stat_chips.is_empty() {
                top.spawn(Node {
                    width: Val::Percent(100.0),
                    flex_wrap: FlexWrap::Wrap,
                    column_gap: Val::Px(5.0),
                    row_gap: Val::Px(5.0),
                    ..default()
                })
                .with_children(|chips| {
                    for (txt, col) in stat_chips {
                        spawn_shop_stat_chip(chips, txt, *col);
                    }
                });
            }

            if !desc.is_empty() {
                spawn_colored_stat_lines(top, desc, 11.5, false);
            }
        });

        card.spawn(Node {
            width: Val::Percent(100.0),
            justify_content: JustifyContent::FlexEnd,
            align_items: AlignItems::Center,
            column_gap: Val::Px(6.0),
            ..default()
        })
        .with_children(|foot| {
            if equipped {
                spawn_bss_pill(
                    foot,
                    pick(lang, "НАДЕТО", "EQUIPPED"),
                    UiPalette::BSS_TIER_GRANDMASTER,
                    UiPalette::BSS_BAR_TEXT,
                    11.0,
                );
            } else if owned {
                spawn_action_button(
                    foot,
                    action,
                    pick(lang, "Надеть", "Equip"),
                    BtnVariant::Info,
                    11.5,
                    12.0,
                    5.0,
                );
            } else {
                spawn_honey_drop_icon(foot, 18.0, artwork);
                spawn_action_button(
                    foot,
                    action,
                    cost_label,
                    if can_buy {
                        BtnVariant::BssBuyGold
                    } else {
                        BtnVariant::Disabled
                    },
                    11.5,
                    12.0,
                    5.0,
                );
            }
        });
    });
}

fn spawn_gear_subtab(
    parent: &mut ChildSpawnerCommands,
    catalog: &GameCatalog,
    save: &GameSaveState,
    lang: AppLanguage,
    portraits: Option<&StudioPortraitCache>,
    artwork: Option<&UiArtworkCache>,
) {
    let p_stats = get_player_stat_summary(catalog, save, None, 0.0, None, now_epoch_ms());
    let cur_gather_coeff = get_gather_coefficient(catalog, save);

    shop_section(
        parent,
        pick(lang, "Инструменты сбора", "Harvesting Tools"),
        |sec| {
            shop_showcase_grid(sec, |grid| {
                for tool in &catalog.equipment.tools {
                    let owned = save.unlocked_tools.contains(&tool.id);
                    let equipped = save.tool_id == tool.id;
                    let layers = tool.layer_break.unwrap_or(1);
                    let swing_hz = 1.0 / tool.cooldown.max(0.05);
                    let per_layer_pollen =
                        tool.power * cur_gather_coeff * catalog.constants.player_swing_yield_mult;
                    let (w_bonus, b_bonus, r_bonus) = match tool.id {
                        ToolId::BubbleWand => (1.0, 1.5, 1.0),
                        ToolId::Scythe => (1.0, 1.0, 1.5),
                        ToolId::PorcelainDipper => (1.35, 1.35, 1.35),
                        ToolId::TidePopper => (1.0, 2.2, 1.0),
                        ToolId::DarkScythe => (1.0, 1.0, 2.2),
                        ToolId::Gummyballer => (1.8, 1.0, 1.0),
                        _ => (1.0, 1.0, 1.0),
                    };
                    let w_mult = p_stats.white_mult * w_bonus;
                    let b_mult = p_stats.blue_mult * b_bonus;
                    let r_mult = p_stats.red_mult * r_bonus;
                    let tool_col = parse_theme_color_or(&tool.color, UiPalette::ACCENT_GOLD);

                    let mut chips = vec![
                        (
                            match lang {
                                AppLanguage::Ru => {
                                    format!("~{}/сл (С:{})", format_num_ui(per_layer_pollen, lang), format_num_ui(tool.power, lang))
                                }
                                AppLanguage::En => {
                                    format!("~{}/L (P:{})", format_num_ui(per_layer_pollen, lang), format_num_ui(tool.power, lang))
                                }
                            },
                            UiPalette::TEXT,
                        ),
                        (
                            match lang {
                                AppLanguage::Ru => format!("{layers} сл | {swing_hz:.1}/с"),
                                AppLanguage::En => format!("{layers} L | {swing_hz:.1}/s"),
                            },
                            UiPalette::ACCENT_GOLD,
                        ),
                    ];
                    if (b_mult - 1.0).abs() > 0.01 {
                        chips.push((
                            format!("{} x{b_mult:.1}", pollen_color_label(catalog, PollenColor::Blue, lang)),
                            bss_readable_accent(pollen_color_ui(PollenColor::Blue)),
                        ));
                    }
                    if (r_mult - 1.0).abs() > 0.01 {
                        chips.push((
                            format!("{} x{r_mult:.1}", pollen_color_label(catalog, PollenColor::Red, lang)),
                            bss_readable_accent(pollen_color_ui(PollenColor::Red)),
                        ));
                    }
                    if (w_mult - 1.0).abs() > 0.01 {
                        chips.push((
                            format!("{} x{w_mult:.1}", pollen_color_label(catalog, PollenColor::White, lang)),
                            UiPalette::POLLEN_WHITE,
                        ));
                    }

                    let desc = if let Some(p) = tool_passive_desc(catalog, tool.id, lang) {
                        format!("{}: {p}", pick(lang, "Пассивно", "Passive"))
                    } else {
                        tool_shape_label(catalog, tool.id, lang).to_string()
                    };

                    shop_showcase_equipment_card(
                        grid,
                        portraits,
                        artwork,
                        PortraitKey::Tool(tool.id),
                        GearIconKind::Tool,
                        format!("shop_tool_{:?}_{equipped}_{owned}", tool.id),
                        tool_name(catalog, tool.id, lang),
                        Some(tool_shape_label(catalog, tool.id, lang)),
                        &chips,
                        &desc,
                        tool_col,
                        owned,
                        equipped,
                        format_buy_honey(tool.cost, lang),
                        save.honey >= tool.cost,
                        UiAction::BuyOrEquipTool(tool.id),
                        lang,
                    );
                }
            });
        },
    );

    shop_section(parent, pick(lang, "Рюкзаки", "Backpacks"), |sec| {
        shop_showcase_grid(sec, |grid| {
            for pack in &catalog.equipment.backpacks {
                let owned = save.unlocked_backpacks.contains(&pack.id);
                let equipped = save.backpack_id == pack.id;
                let chips = vec![(
                    format!(
                        "{}: {}",
                        pick(lang, "Вмест.", "Cap."),
                        format_num_ui(pack.capacity, lang)
                    ),
                    UiPalette::ACCENT_GOLD,
                )];
                let passive_line = backpack_passive_desc(catalog, pack.id, lang)
                    .map(|p| format!(" | {}: {p}", pick(lang, "Пассивно", "Passive")))
                    .unwrap_or_default();
                let desc = format!("{}{}", backpack_description(catalog, pack.id, lang), passive_line);
                shop_showcase_equipment_card(
                    grid,
                    portraits,
                    artwork,
                    PortraitKey::Backpack(pack.id),
                    GearIconKind::Backpack,
                    format!("shop_pack_{:?}_{equipped}_{owned}", pack.id),
                    backpack_name(catalog, pack.id, lang),
                    None,
                    &chips,
                    &desc,
                    parse_theme_color_or(&pack.accent_color, UiPalette::ACCENT_GOLD),
                    owned,
                    equipped,
                    format_buy_honey(pack.cost, lang),
                    save.honey >= pack.cost,
                    UiAction::BuyOrEquipBackpack(pack.id),
                    lang,
                );
            }
        });
    });

    shop_section(
        parent,
        pick(
            lang,
            "Спринклеры (клавиша [R] на поле)",
            "Sprinklers (Press [R] on a field)",
        ),
        |sec| {
            shop_showcase_grid(sec, |grid| {
                for sp in &catalog.equipment.sprinklers {
                    let owned = save.unlocked_sprinklers.contains(&sp.id);
                    let equipped = save.sprinkler_id == Some(sp.id);
                    let preserve_pct = (sp.layer_preserve_chance.unwrap_or(0.0) * 100.0).round();
                    let mut chips = vec![
                        (
                            format!("x{}", sp.max_placed),
                            UiPalette::ACCENT_BLUE,
                        ),
                        (
                            match lang {
                                AppLanguage::Ru => format!("{}/с", format_num_ui(sp.power_per_sec, lang)),
                                AppLanguage::En => format!("{}/s", format_num_ui(sp.power_per_sec, lang)),
                            },
                            UiPalette::ACCENT_GREEN,
                        ),
                        (
                            format!("R={:.0}", sp.radius),
                            UiPalette::TEXT_MUTED,
                        ),
                    ];
                    if preserve_pct > 0.0 {
                        chips.push((
                            match lang {
                                AppLanguage::Ru => format!("Сохр. {preserve_pct:.0}%"),
                                AppLanguage::En => format!("Keep {preserve_pct:.0}%"),
                            },
                            UiPalette::ACCENT_GOLD,
                        ));
                    }
                    shop_showcase_equipment_card(
                        grid,
                        portraits,
                        artwork,
                        PortraitKey::Sprinkler(sp.id),
                        GearIconKind::Sprinkler,
                        format!("shop_sprinkler_{:?}_{equipped}_{owned}", sp.id),
                        sprinkler_name(catalog, sp.id, lang),
                        None,
                        &chips,
                        sprinkler_description(catalog, sp.id, lang),
                        parse_theme_color_or(&sp.accent_color, UiPalette::ACCENT_BLUE),
                        owned,
                        equipped,
                        format_buy_honey(sp.cost, lang),
                        save.honey >= sp.cost,
                        UiAction::BuyOrEquipSprinkler(sp.id),
                        lang,
                    );
                }
            });
        },
    );
}

fn spawn_equipment_subtab(
    parent: &mut ChildSpawnerCommands,
    catalog: &GameCatalog,
    save: &GameSaveState,
    lang: AppLanguage,
    portraits: Option<&StudioPortraitCache>,
    artwork: Option<&UiArtworkCache>,
) {
    let active_sets = get_active_equipment_sets(catalog, Some(save));
    if !active_sets.is_empty() {
        shop_section(
            parent,
            pick(lang, "Активные бонусы сетов экипировки", "Active Equipment Set Bonuses"),
            |sec| {
                for set in active_sets {
                    spawn_label(
                        sec,
                        format!("* {}", equipment_set_name(catalog, set.id, lang)),
                        12.0,
                        bss_readable_accent(parse_theme_color_or(
                            &set.color,
                            UiPalette::ACCENT_GREEN,
                        )),
                    );
                    spawn_colored_stat_lines(
                        sec,
                        equipment_set_description(catalog, set.id, lang),
                        11.5,
                        false,
                    );
                }
            },
        );
    }

    shop_section(
        parent,
        pick(lang, "Маски (Цветовые ветки)", "Masks (Color Branches)"),
        |sec| {
            shop_showcase_grid(sec, |grid| {
                for item in &catalog.equipment.masks {
                    let branch = branch_tag_label(item.branch, lang);
                    let chips = equipment_bonuses_to_chips(&item.bonuses, lang);
                    shop_showcase_equipment_card(
                        grid,
                        portraits,
                        artwork,
                        PortraitKey::Mask(item.id),
                        GearIconKind::Mask,
                        format!("shop_mask_{:?}", item.id),
                        mask_name(catalog, item.id, lang),
                        Some(branch),
                        &chips,
                        mask_description(catalog, item.id, lang),
                        parse_theme_color_or(&item.accent_color, UiPalette::ACCENT_GOLD),
                        save.unlocked_masks.contains(&item.id),
                        save.mask_id == Some(item.id),
                        format_buy_honey(item.cost, lang),
                        save.honey >= item.cost,
                        UiAction::BuyOrEquipMask(item.id),
                        lang,
                    );
                }
            });
        },
    );

    shop_section(
        parent,
        pick(lang, "Ботинки (Цветовые ветки)", "Boots (Color Branches)"),
        |sec| {
            shop_showcase_grid(sec, |grid| {
                for item in &catalog.equipment.boots {
                    let branch = branch_tag_label(item.branch, lang);
                    let chips = equipment_bonuses_to_chips(&item.bonuses, lang);
                    shop_showcase_equipment_card(
                        grid,
                        portraits,
                        artwork,
                        PortraitKey::Boots(item.id),
                        GearIconKind::Boots,
                        format!("shop_boots_{:?}", item.id),
                        boots_name(catalog, item.id, lang),
                        Some(branch),
                        &chips,
                        boots_description(catalog, item.id, lang),
                        parse_theme_color_or(&item.accent_color, UiPalette::ACCENT_GOLD),
                        save.unlocked_boots.contains(&item.id),
                        save.boots_id == Some(item.id),
                        format_buy_honey(item.cost, lang),
                        save.honey >= item.cost,
                        UiAction::BuyOrEquipBoots(item.id),
                        lang,
                    );
                }
            });
        },
    );

    shop_section(
        parent,
        pick(lang, "Пояса (Цветовые ветки)", "Belts (Color Branches)"),
        |sec| {
            shop_showcase_grid(sec, |grid| {
                for item in &catalog.equipment.belts {
                    let branch = branch_tag_label(item.branch, lang);
                    let chips = equipment_bonuses_to_chips(&item.bonuses, lang);
                    shop_showcase_equipment_card(
                        grid,
                        portraits,
                        artwork,
                        PortraitKey::Belt(item.id),
                        GearIconKind::Belt,
                        format!("shop_belt_{:?}", item.id),
                        belt_name(catalog, item.id, lang),
                        Some(branch),
                        &chips,
                        belt_description(catalog, item.id, lang),
                        parse_theme_color_or(&item.accent_color, UiPalette::ACCENT_GOLD),
                        save.unlocked_belts.contains(&item.id),
                        save.belt_id == Some(item.id),
                        format_buy_honey(item.cost, lang),
                        save.honey >= item.cost,
                        UiAction::BuyOrEquipBelt(item.id),
                        lang,
                    );
                }
            });
        },
    );

    let unlocked_guards = save.unlocked_guards.as_deref().unwrap_or(&[]);
    let (left_guard_id, right_guard_id) = resolve_equipped_guards(catalog, save);

    shop_section(
        parent,
        pick(lang, "Левые наплечники (Левый слот)", "Left Shoulder Guards"),
        |sec| {
            shop_showcase_grid(sec, |grid| {
                for item in catalog
                    .equipment
                    .guards
                    .iter()
                    .filter(|g| g.slot == GuardSlotSide::Left)
                {
                    let branch = branch_tag_label(item.branch, lang);
                    let chips = equipment_bonuses_to_chips(&item.bonuses, lang);
                    shop_showcase_equipment_card(
                        grid,
                        portraits,
                        artwork,
                        PortraitKey::Guard(item.id),
                        GearIconKind::Guard,
                        format!("shop_guard_l_{:?}", item.id),
                        guard_name(catalog, item.id, lang),
                        Some(branch),
                        &chips,
                        guard_description(catalog, item.id, lang),
                        parse_theme_color_or(&item.accent_color, UiPalette::ACCENT_BLUE),
                        unlocked_guards.contains(&item.id),
                        left_guard_id == Some(item.id),
                        format_buy_honey(item.cost, lang),
                        save.honey >= item.cost,
                        UiAction::BuyOrEquipGuard(item.id),
                        lang,
                    );
                }
            });
        },
    );

    shop_section(
        parent,
        pick(lang, "Правые наплечники (Правый слот)", "Right Shoulder Guards"),
        |sec| {
            shop_showcase_grid(sec, |grid| {
                for item in catalog
                    .equipment
                    .guards
                    .iter()
                    .filter(|g| g.slot == GuardSlotSide::Right)
                {
                    let branch = branch_tag_label(item.branch, lang);
                    let chips = equipment_bonuses_to_chips(&item.bonuses, lang);
                    shop_showcase_equipment_card(
                        grid,
                        portraits,
                        artwork,
                        PortraitKey::Guard(item.id),
                        GearIconKind::Guard,
                        format!("shop_guard_r_{:?}", item.id),
                        guard_name(catalog, item.id, lang),
                        Some(branch),
                        &chips,
                        guard_description(catalog, item.id, lang),
                        parse_theme_color_or(&item.accent_color, UiPalette::ACCENT_RED),
                        unlocked_guards.contains(&item.id),
                        right_guard_id == Some(item.id),
                        format_buy_honey(item.cost, lang),
                        save.honey >= item.cost,
                        UiAction::BuyOrEquipGuard(item.id),
                        lang,
                    );
                }
            });
        },
    );
}

fn spawn_boosts_subtab(
    parent: &mut ChildSpawnerCommands,
    catalog: &GameCatalog,
    save: &GameSaveState,
    lang: AppLanguage,
    portraits: Option<&StudioPortraitCache>,
    artwork: Option<&UiArtworkCache>,
) {
    shop_section(
        parent,
        pick(
            lang,
            "Расходники за билеты (Фрукты и Жала)",
            "Ticket Consumables (Fruits & Stingers)",
        ),
        |sec| {
            shop_showcase_grid(sec, |grid| {
                for def in &catalog.equipment.hotbar_items {
                    let Some(cost) = def.ticket_cost else {
                        continue;
                    };
                    let cid = match def.id {
                        roymed_core::types::HotbarItemId::Strawberry => Some(ConsumableItemId::Strawberry),
                        roymed_core::types::HotbarItemId::Blueberry => Some(ConsumableItemId::Blueberry),
                        roymed_core::types::HotbarItemId::Pineapple => Some(ConsumableItemId::Pineapple),
                        roymed_core::types::HotbarItemId::SunflowerSeed => {
                            Some(ConsumableItemId::SunflowerSeed)
                        }
                        roymed_core::types::HotbarItemId::Stinger => Some(ConsumableItemId::Stinger),
                        _ => None,
                    };
                    let Some(cid) = cid else {
                        continue;
                    };
                    let iid = ItemId::from(cid);
                    let owned = get_item_count(catalog, save, iid);
                    let item_col = catalog
                        .equipment
                        .unified_item_defs
                        .get(&iid)
                        .map(|u| parse_theme_color_or(&u.color, UiPalette::ACCENT_GOLD))
                        .unwrap_or(UiPalette::ACCENT_GOLD);
                    let name = hotbar_item_name(catalog, def.id, lang);
                    let desc = hotbar_item_description(catalog, def.id, lang);

                    let mut ticket_tip = parse_colored_stat_lines(desc);
                    ticket_tip.push((
                        format!("{}: {owned}", pick(lang, "В наличии", "Owned")),
                        UiPalette::ACCENT_GOLD,
                    ));
                    grid.spawn((
                        Hovered::default(),
                        HudHoverTooltip {
                            key: format!("shop_ticket_item_{cid:?}_{owned}"),
                            title: name.to_string(),
                            title_color: bss_readable_accent(item_col),
                            lines: ticket_tip,
                        },
                        Node {
                            width: Val::Percent(100.0),
                            padding: UiRect::all(Val::Px(8.0)),
                            flex_direction: FlexDirection::Column,
                            justify_content: JustifyContent::SpaceBetween,
                            row_gap: Val::Px(6.0),
                            border: UiRect::all(Val::Px(1.5)),
                            border_radius: BorderRadius::all(Val::Px(8.0)),
                            ..default()
                        },
                        BackgroundColor(UiPalette::BSS_CARD_SUBTLE),
                        BorderColor::all(UiPalette::BSS_CARD_BORDER),
                    ))
                    .with_children(|card| {
                        card.spawn(Node {
                            width: Val::Percent(100.0),
                            flex_direction: FlexDirection::Column,
                            row_gap: Val::Px(5.0),
                            ..default()
                        })
                        .with_children(|top| {
                            top.spawn(Node {
                                width: Val::Percent(100.0),
                                column_gap: Val::Px(8.0),
                                align_items: AlignItems::Center,
                                ..default()
                            })
                            .with_children(|hdr| {
                                spawn_3d_portrait_or_fallback(
                                    hdr,
                                    portraits,
                                    PortraitKey::Item(iid),
                                    58.0,
                                    item_col,
                                    false,
                                    |icon| {
                                        spawn_resource_pip_icon(icon, 32.0, iid, item_col, artwork);
                                    },
                                );
                                hdr.spawn(Node {
                                    flex_direction: FlexDirection::Column,
                                    row_gap: Val::Px(3.0),
                                    flex_grow: 1.0,
                                    flex_shrink: 1.0,
                                    min_width: Val::Px(0.0),
                                    ..default()
                                })
                                .with_children(|info| {
                                    spawn_label(
                                        info,
                                        name,
                                        13.0,
                                        bss_readable_accent(item_col),
                                    );
                                    spawn_bss_pill(
                                        info,
                                        format!("{}: {owned}", pick(lang, "Есть", "Owned")),
                                        UiPalette::PANEL_HEADER,
                                        UiPalette::ACCENT_GOLD,
                                        10.0,
                                    );
                                });
                            });
                            spawn_colored_stat_lines(top, desc, 11.5, false);
                        });

                        card.spawn(Node {
                            width: Val::Percent(100.0),
                            justify_content: JustifyContent::FlexEnd,
                            flex_wrap: FlexWrap::Wrap,
                            column_gap: Val::Px(5.0),
                            row_gap: Val::Px(4.0),
                            ..default()
                        })
                        .with_children(|btns| {
                            let t_unit = pick(lang, "Б", "T");
                            spawn_action_button(
                                btns,
                                UiAction::BuyTicketConsumable(cid, 1),
                                format!("x1 ({} {t_unit})", format_num_ui(cost, lang)),
                                if save.tickets >= cost {
                                    BtnVariant::BssBuyGold
                                } else {
                                    BtnVariant::Disabled
                                },
                                11.0,
                                9.0,
                                5.0,
                            );
                            spawn_action_button(
                                btns,
                                UiAction::BuyTicketConsumable(cid, 5),
                                format!("x5 ({} {t_unit})", format_num_ui(cost * 5.0, lang)),
                                if save.tickets >= cost * 5.0 {
                                    BtnVariant::Info
                                } else {
                                    BtnVariant::Disabled
                                },
                                11.0,
                                9.0,
                                5.0,
                            );
                        });
                    });
                }
            });
        },
    );

    shop_section(
        parent,
        pick(
            lang,
            "Особая лавка (Желе, Ягоды, Бустеры)",
            "Special Shop (Jelly, Berries, Boosters)",
        ),
        |sec| {
            shop_showcase_grid(sec, |grid| {
                for item in &catalog.events.special_shop_items {
                    let owned = get_item_count(catalog, save, item.id);
                    let honey_cost = item.honey_cost.unwrap_or(0.0);
                    let ticket_cost = item.ticket_cost.unwrap_or(0.0);
                    let can_buy = save.honey >= honey_cost && save.tickets >= ticket_cost;
                    let price_txt = if ticket_cost > 0.0 {
                        format_buy_tickets(ticket_cost, lang)
                    } else {
                        format_buy_honey(honey_cost, lang)
                    };
                    let item_col = parse_theme_color_or(&item.color, UiPalette::ACCENT_GOLD);
                    let name = item_name(catalog, item.id, lang);
                    let desc = special_shop_item_description(catalog, item.id, lang);
                    let chips = vec![(
                        format!("{}: {owned}", pick(lang, "Есть", "Owned")),
                        UiPalette::ACCENT_GOLD,
                    )];

                    let mut sp_tip = parse_colored_stat_lines(desc);
                    sp_tip.push((chips[0].0.clone(), UiPalette::ACCENT_GOLD));
                    grid.spawn((
                        Hovered::default(),
                        HudHoverTooltip {
                            key: format!("shop_special_{:?}_{owned}", item.id),
                            title: name.to_string(),
                            title_color: bss_readable_accent(item_col),
                            lines: sp_tip,
                        },
                        Node {
                            width: Val::Percent(100.0),
                            padding: UiRect::all(Val::Px(8.0)),
                            flex_direction: FlexDirection::Column,
                            justify_content: JustifyContent::SpaceBetween,
                            row_gap: Val::Px(6.0),
                            border: UiRect::all(Val::Px(1.5)),
                            border_radius: BorderRadius::all(Val::Px(8.0)),
                            ..default()
                        },
                        BackgroundColor(UiPalette::BSS_CARD_SUBTLE),
                        BorderColor::all(UiPalette::BSS_CARD_BORDER),
                    ))
                    .with_children(|card| {
                        card.spawn(Node {
                            width: Val::Percent(100.0),
                            flex_direction: FlexDirection::Column,
                            row_gap: Val::Px(5.0),
                            ..default()
                        })
                        .with_children(|top| {
                            top.spawn(Node {
                                width: Val::Percent(100.0),
                                column_gap: Val::Px(8.0),
                                align_items: AlignItems::Center,
                                ..default()
                            })
                            .with_children(|hdr| {
                                spawn_3d_portrait_or_fallback(
                                    hdr,
                                    portraits,
                                    PortraitKey::Item(item.id),
                                    58.0,
                                    item_col,
                                    false,
                                    |icon| {
                                        spawn_resource_pip_icon(icon, 32.0, item.id, item_col, artwork);
                                    },
                                );
                                hdr.spawn(Node {
                                    flex_direction: FlexDirection::Column,
                                    row_gap: Val::Px(3.0),
                                    flex_grow: 1.0,
                                    flex_shrink: 1.0,
                                    min_width: Val::Px(0.0),
                                    ..default()
                                })
                                .with_children(|info| {
                                    spawn_label(
                                        info,
                                        name,
                                        13.0,
                                        bss_readable_accent(item_col),
                                    );
                                    spawn_shop_stat_chip(
                                        info,
                                        &chips[0].0,
                                        UiPalette::ACCENT_GOLD,
                                    );
                                });
                            });
                            spawn_colored_stat_lines(top, desc, 11.5, false);
                        });

                        card.spawn(Node {
                            width: Val::Percent(100.0),
                            justify_content: JustifyContent::FlexEnd,
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(6.0),
                            ..default()
                        })
                        .with_children(|foot| {
                            if ticket_cost > 0.0 {
                                spawn_ticket_icon(foot, 18.0, artwork);
                            } else {
                                spawn_honey_drop_icon(foot, 18.0, artwork);
                            }
                            spawn_action_button(
                                foot,
                                UiAction::BuySpecialShopItem(item.id),
                                price_txt,
                                if can_buy {
                                    BtnVariant::BssBuyGold
                                } else {
                                    BtnVariant::Disabled
                                },
                                11.5,
                                12.0,
                                5.0,
                            );
                        });
                    });
                }
            });
        },
    );
}

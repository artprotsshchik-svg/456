//! Модальные окна Bevy UI: вылупление яйца, блендер, дроп амулета босса и Memory Match.

use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui::UiTransform;
use bevy::ui_widgets::Button as UiButton;
use roymed_core::catalog::GameCatalog;
use roymed_core::i18n::{
    amulet_meta_name, amulet_tier_name, bee_ability_desc, bee_ability_name, bee_color_label,
    bee_description, bee_gifted_bonus_desc, bee_name, blender_recipe_description, boss_name,
    egg_name, field_short_name, item_name, memory_match_reward_label, memory_match_tier_name,
    pick, rarity_label, robo_drive_offer_description,
};
use roymed_core::logic::{
    can_craft_recipe, get_blender_speed_multiplier, get_blender_speedup_ticket_cost,
    get_digital_bee_label, get_digital_drive_bonuses, get_item_count,
    get_robo_pass_free_cooldown_remaining_sec, is_blender_ready,
};
use roymed_core::types::{
    AppLanguage, BossAmuletDropOffer, DriveItemId, EggHatchResult, GameSaveState,
    HudSnapshot, ItemId, MemoryMatchCurrency, MemoryMatchRewardItemId,
};

use crate::i18n::{format_cooldown_ui, format_num_ui};
use crate::render::{PortraitKey, StudioPortraitCache};
use crate::theme::{parse_theme_color_or, THEME};

use super::artwork::UiArtworkCache;
use super::common::{
    bss_readable_accent, format_amulet_bonus_lines, now_epoch_ms, rarity_card_bg, rarity_color,
    spawn_3d_portrait_or_fallback, spawn_ability_token_chips, spawn_action_button, spawn_badge,
    spawn_bee_portrait_3d, spawn_colored_stat_lines, spawn_gear_icon, spawn_honey_drop_icon,
    spawn_icon_action_button, spawn_key_stat_tile, spawn_label, spawn_label_shadowed,
    spawn_resource_pip_icon, spawn_ticket_icon, BtnVariant, ButtonBaseBg, GearIconKind, UiPalette,
};
use super::hud::{HudLiveFill, HudLiveText};
use super::{animated_panel_components, MemoryMatchSession, UiAction, UiScrollContainer};

fn spawn_modal_shell<F>(
    root: &mut ChildSpawnerCommands,
    max_width: f32,
    max_height_pct: f32,
    border_color: Color,
    animate: bool,
    build: F,
) where
    F: FnOnce(&mut ChildSpawnerCommands),
{
    root.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(0.0),
            top: Val::Px(0.0),
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            padding: UiRect::all(Val::Px(THEME.ui_design.space_4)),
            ..default()
        },
        BackgroundColor(UiPalette::BACKDROP),
        ZIndex(80),
    ))
    .with_children(|overlay| {
        overlay
            .spawn((
                animated_panel_components(animate),
                Node {
                    width: Val::Px(max_width),
                    max_width: Val::Percent(THEME.ui_design.modal_max_width_pct),
                    max_height: Val::Percent(max_height_pct),
                    flex_direction: FlexDirection::Column,
                    padding: UiRect::all(Val::Px(THEME.ui_design.space_4)),
                    row_gap: Val::Px(THEME.ui_design.space_3),
                    border: UiRect::new(Val::Px(2.0), Val::Px(2.0), Val::Px(2.0), Val::Px(4.0)),
                    border_radius: BorderRadius::all(Val::Px(THEME.ui_design.radius_lg)),
                    overflow: Overflow::clip(),
                    ..default()
                },
                BackgroundColor(UiPalette::PANEL_BG),
                BorderColor::all(border_color),
            ))
            .with_children(build);
    });
}

/// Модальное окно вылупления яйца пчелы (`EggHatchModal`).
pub fn spawn_egg_hatch_modal(
    root: &mut ChildSpawnerCommands,
    catalog: &GameCatalog,
    hatch: &EggHatchResult,
    lang: AppLanguage,
    animate: bool,
    portraits: Option<&StudioPortraitCache>,
    artwork: Option<&UiArtworkCache>,
) {
    let accent = rarity_color(hatch.species.rarity);
    let card_bg = rarity_card_bg(hatch.species.rarity);
    let egg_lbl = egg_name(catalog, hatch.egg_id, lang);
    let sp_id = hatch.species.id;
    let gifted = hatch.bee.gifted == Some(true);

    spawn_modal_shell(root, 520.0, 90.0, accent, animate, |card| {
        card.spawn(Node {
            width: Val::Percent(100.0),
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Center,
            ..default()
        })
        .with_children(|hdr| {
            spawn_label(
                hdr,
                format!("{}: {egg_lbl}", pick(lang, "Вылупление яйца", "Egg Hatched")),
                THEME.ui_design.font_body,
                UiPalette::TEXT_MUTED,
            );
            spawn_action_button(
                hdr,
                UiAction::CloseEggHatchModal,
                "X",
                BtnVariant::Ghost,
                THEME.ui_design.font_sm,
                10.0,
                5.0,
            );
        });

        card.spawn((
            Node {
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(Val::Px(THEME.ui_design.space_3)),
                row_gap: Val::Px(THEME.ui_design.space_2),
                border: UiRect::all(Val::Px(2.0)),
                border_radius: BorderRadius::all(Val::Px(THEME.ui_design.radius_md)),
                ..default()
            },
            BackgroundColor(card_bg),
            BorderColor::all(accent),
        ))
        .with_children(|hero| {
            hero.spawn(Node {
                width: Val::Percent(100.0),
                column_gap: Val::Px(THEME.ui_design.space_3),
                align_items: AlignItems::Center,
                ..default()
            })
            .with_children(|head| {
                spawn_bee_portrait_3d(head, portraits, &hatch.species, gifted, 76.0, artwork);
                head.spawn(Node {
                    flex_direction: FlexDirection::Column,
                    flex_grow: 1.0,
                    row_gap: Val::Px(6.0),
                    ..default()
                })
                .with_children(|title_col| {
                    spawn_label_shadowed(
                        title_col,
                        bee_name(catalog, sp_id, lang),
                        THEME.ui_design.font_hero,
                        accent,
                    );
                    title_col
                        .spawn(Node {
                            flex_wrap: FlexWrap::Wrap,
                            column_gap: Val::Px(6.0),
                            row_gap: Val::Px(4.0),
                            ..default()
                        })
                        .with_children(|badges_row| {
                            spawn_badge(
                                badges_row,
                                rarity_label(hatch.species.rarity, lang),
                                UiPalette::CARD_SUBTLE,
                                accent,
                                accent,
                                THEME.ui_design.font_xs,
                            );
                            spawn_badge(
                                badges_row,
                                bee_color_label(hatch.species.color, lang),
                                UiPalette::CARD_SUBTLE,
                                UiPalette::BORDER_WOOD,
                                UiPalette::TEXT,
                                THEME.ui_design.font_xs,
                            );
                            if gifted {
                                spawn_badge(
                                    badges_row,
                                    pick(lang, "ОДАРЁННАЯ", "GIFTED"),
                                    UiPalette::CARD_GOLD,
                                    UiPalette::BORDER_GOLD,
                                    UiPalette::ACCENT_GOLD,
                                    THEME.ui_design.font_xs,
                                );
                            }
                        });
                });
            });

            spawn_label(
                hero,
                bee_description(catalog, sp_id, lang),
                THEME.ui_design.font_body,
                UiPalette::TEXT_MUTED,
            );

            hero.spawn(Node {
                width: Val::Percent(100.0),
                column_gap: Val::Px(THEME.ui_design.space_2),
                flex_wrap: FlexWrap::Wrap,
                row_gap: Val::Px(6.0),
                ..default()
            })
            .with_children(|kpis| {
                spawn_key_stat_tile(
                    kpis,
                    pick(lang, "Сбор", "Gather"),
                    format!("{:.0}", hatch.species.gather_amount),
                    UiPalette::ACCENT_GOLD,
                );
                spawn_key_stat_tile(
                    kpis,
                    pick(lang, "Скорость", "Speed"),
                    format!("{:.0}", hatch.species.gather_speed),
                    UiPalette::ACCENT_BLUE,
                );
                spawn_key_stat_tile(
                    kpis,
                    pick(lang, "Слот улья", "Hive Slot"),
                    format!("#{}", hatch.bee.hive_slot.map(|s| s + 1).unwrap_or(1)),
                    UiPalette::ACCENT_GREEN,
                );
            });
        });

        card.spawn((
            Node {
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(Val::Px(THEME.ui_design.space_3)),
                row_gap: Val::Px(6.0),
                border: UiRect::all(Val::Px(1.5)),
                border_radius: BorderRadius::all(Val::Px(THEME.ui_design.radius_md)),
                ..default()
            },
            BackgroundColor(UiPalette::BSS_CARD_SUBTLE),
            BorderColor::all(UiPalette::BSS_CARD_BORDER),
        ))
        .with_children(|box_node| {
            spawn_label(
                box_node,
                format!(
                    "{}: {}",
                    pick(lang, "Способность", "Ability"),
                    bee_ability_name(catalog, sp_id, lang)
                ),
                THEME.ui_design.font_body,
                UiPalette::ACCENT_GOLD,
            );
            spawn_ability_token_chips(
                box_node,
                catalog,
                &hatch.species.token_pool,
                true,
                lang,
                artwork,
            );
            spawn_colored_stat_lines(
                box_node,
                bee_ability_desc(catalog, sp_id, lang),
                THEME.ui_design.font_sm,
                false,
            );
            spawn_colored_stat_lines(
                box_node,
                &format!(
                    "{}{}: {}",
                    pick(lang, "Бонус одарённой", "Gifted Bonus"),
                    if gifted {
                        pick(lang, " (АКТИВЕН)", " (ACTIVE)")
                    } else {
                        ""
                    },
                    bee_gifted_bonus_desc(catalog, sp_id, lang)
                ),
                THEME.ui_design.font_sm,
                false,
            );
            if let Some(ref rep) = hatch.replaced_uid {
                let rep_msg = match lang {
                    AppLanguage::Ru => format!("Заменила прежнюю пчелу в слоте ({rep})."),
                    AppLanguage::En => format!("Replaced previous bee in slot ({rep})."),
                };
                spawn_label(box_node, rep_msg, THEME.ui_design.font_xs, UiPalette::ACCENT_BLUE);
            }
        });

        card.spawn(Node {
            width: Val::Percent(100.0),
            justify_content: JustifyContent::Center,
            ..default()
        })
        .with_children(|foot| {
            spawn_action_button(
                foot,
                UiAction::CloseEggHatchModal,
                pick(lang, "Отлично!", "Awesome!"),
                BtnVariant::Primary,
                THEME.ui_design.font_body,
                28.0,
                8.0,
            );
        });
    });
}

/// Модальное окно блендера (`BlenderModal`).
pub fn spawn_blender_modal(
    root: &mut ChildSpawnerCommands,
    catalog: &GameCatalog,
    save: &GameSaveState,
    snap: Option<&HudSnapshot>,
    animate: bool,
    portraits: Option<&StudioPortraitCache>,
    artwork: Option<&UiArtworkCache>,
) {
    let lang = save.resolved_language();
    let honey = snap.map(|s| s.honey).unwrap_or(save.honey);
    let tickets = snap.map(|s| s.tickets).unwrap_or(save.tickets);
    let speed_mult = get_blender_speed_multiplier(save);

    spawn_modal_shell(root, 720.0, 90.0, UiPalette::BORDER_GOLD, animate, |modal| {
        // Заголовок
        modal
            .spawn(Node {
                width: Val::Percent(100.0),
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                ..default()
            })
            .with_children(|hdr| {
                hdr.spawn(Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(2.0),
                    ..default()
                })
                .with_children(|title| {
                    spawn_label_shadowed(
                        title,
                        pick(lang, "МАСТЕРСКАЯ БЛЕНДЕРА", "BLENDER WORKSHOP"),
                        THEME.ui_design.font_title,
                        UiPalette::ACCENT_GOLD,
                    );
                    let sub_line = match lang {
                        AppLanguage::Ru => format!(
                            "Мёд: {} | Билеты: {} | Скорость: {:.2}x (от уникальных одарённых пчёл)",
                            format_num_ui(honey, lang),
                            format_num_ui(tickets, lang),
                            speed_mult
                        ),
                        AppLanguage::En => format!(
                            "Honey: {} | Tickets: {} | Speed: {:.2}x (from unique gifted bees)",
                            format_num_ui(honey, lang),
                            format_num_ui(tickets, lang),
                            speed_mult
                        ),
                    };
                    spawn_label(title, sub_line, THEME.ui_design.font_sm, UiPalette::TEXT_MUTED);
                });
                spawn_action_button(
                    hdr,
                    UiAction::CloseBlenderModal,
                    pick(lang, "Закрыть [Esc]", "Close [Esc]"),
                    BtnVariant::Ghost,
                    THEME.ui_design.font_sm,
                    12.0,
                    6.0,
                );
            });

        // Текущая очередь крафта
        modal
            .spawn((
                Node {
                    flex_direction: FlexDirection::Column,
                    padding: UiRect::all(Val::Px(12.0)),
                    row_gap: Val::Px(8.0),
                    border: UiRect::all(Val::Px(2.0)),
                    border_radius: BorderRadius::all(Val::Px(THEME.ui_design.radius_md)),
                    ..default()
                },
                BackgroundColor(if save.blender_queue.is_some() {
                    UiPalette::CARD_GOLD
                } else {
                    UiPalette::CARD_SUBTLE
                }),
                BorderColor::all(if is_blender_ready(save.blender_queue.as_ref()) {
                    UiPalette::BORDER_GREEN
                } else {
                    UiPalette::BORDER_WOOD
                }),
            ))
            .with_children(|qbox| {
                if let Some(job) = save.blender_queue.as_ref() {
                    let ready = is_blender_ready(Some(job));
                    let ratio = if job.duration_sec > 0.0 {
                        (job.progress_sec / job.duration_sec).clamp(0.0, 1.0) as f32
                    } else {
                        1.0
                    };
                    let (out_item_id, out_name, total_out) = catalog
                        .blender_recipe_by_id
                        .get(&job.recipe_id)
                        .map(|r| {
                            (
                                Some(r.output_item_id),
                                item_name(catalog, r.output_item_id, lang).to_string(),
                                r.output_count.saturating_mul(job.count),
                            )
                        })
                        .unwrap_or_else(|| (None, format!("{:?}", job.recipe_id), job.count));
                    let rem_real_sec =
                        ((job.duration_sec - job.progress_sec).max(0.0)) / speed_mult.max(1.0);
                    let speedup_cost = get_blender_speedup_ticket_cost(Some(job), speed_mult);

                    qbox.spawn(Node {
                        width: Val::Percent(100.0),
                        justify_content: JustifyContent::SpaceBetween,
                        align_items: AlignItems::Center,
                        flex_wrap: FlexWrap::Wrap,
                        row_gap: Val::Px(6.0),
                        ..default()
                    })
                    .with_children(|row| {
                        let status_str = if ready {
                            pick(lang, "ГОТОВО!", "READY!").to_string()
                        } else {
                            match lang {
                                AppLanguage::Ru => {
                                    format!("осталось {}", format_cooldown_ui(rem_real_sec, lang))
                                }
                                AppLanguage::En => {
                                    format!("{} left", format_cooldown_ui(rem_real_sec, lang))
                                }
                            }
                        };
                        row.spawn(Node {
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(8.0),
                            ..default()
                        })
                        .with_children(|lbl_row| {
                            if let Some(oid) = out_item_id {
                                let out_col = catalog
                                    .equipment
                                    .unified_item_defs
                                    .get(&oid)
                                    .map(|def| parse_theme_color_or(&def.color, UiPalette::ACCENT_GOLD))
                                    .unwrap_or(UiPalette::ACCENT_GOLD);
                                spawn_3d_portrait_or_fallback(
                                    lbl_row,
                                    portraits,
                                    PortraitKey::Item(oid),
                                    36.0,
                                    out_col,
                                    ready,
                                    |fb| spawn_resource_pip_icon(fb, 22.0, oid, out_col, artwork),
                                );
                            }
                            lbl_row.spawn((
                                HudLiveText::BlenderStatus,
                                Text::new(format!(
                                    "{}: {out_name} x{total_out} ({status_str})",
                                    pick(lang, "Крафт", "Crafting")
                                )),
                                TextFont {
                                    font_size: FontSize::Px(13.5),
                                    ..default()
                                },
                                TextColor(if ready {
                                    UiPalette::ACCENT_GREEN
                                } else {
                                    UiPalette::ACCENT_GOLD
                                }),
                            ));
                        });
                        if ready {
                            spawn_action_button(
                                row,
                                UiAction::CollectBlenderCraft,
                                pick(lang, "Забрать крафт", "Collect Craft"),
                                BtnVariant::Primary,
                                12.5,
                                14.0,
                                6.0,
                            );
                        } else {
                            let can_speed = tickets >= speedup_cost;
                            let finish_lbl = match lang {
                                AppLanguage::Ru => {
                                    format!("Завершить ({} Б)", format_num_ui(speedup_cost, lang))
                                }
                                AppLanguage::En => {
                                    format!("Finish Now ({} T)", format_num_ui(speedup_cost, lang))
                                }
                            };
                            spawn_action_button(
                                row,
                                UiAction::SpeedUpBlender,
                                finish_lbl,
                                if can_speed {
                                    BtnVariant::Buy
                                } else {
                                    BtnVariant::Disabled
                                },
                                12.0,
                                12.0,
                                6.0,
                            );
                        }
                    });

                    let pct = ratio.clamp(0.0, 1.0) * 100.0;
                    qbox.spawn((
                        Node {
                            width: Val::Percent(100.0),
                            min_height: Val::Px(22.0),
                            position_type: PositionType::Relative,
                            padding: UiRect::axes(Val::Px(8.0), Val::Px(3.0)),
                            column_gap: Val::Px(6.0),
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            border: UiRect::all(Val::Px(1.0)),
                            border_radius: BorderRadius::all(Val::Px(6.0)),
                            overflow: Overflow::clip(),
                            ..default()
                        },
                        BackgroundColor(UiPalette::BSS_BAR_TRACK),
                        BorderColor::all(Color::srgba(0.06, 0.09, 0.12, 0.35)),
                    ))
                    .with_children(|bar| {
                        bar.spawn((
                            HudLiveFill::BlenderProgress,
                            Node {
                                position_type: PositionType::Absolute,
                                left: Val::Px(0.0),
                                top: Val::Px(0.0),
                                bottom: Val::Px(0.0),
                                width: Val::Percent(pct),
                                ..default()
                            },
                            BackgroundColor(UiPalette::BSS_BAR_FILL),
                        ));
                        bar.spawn((
                            HudLiveText::BlenderBar,
                            Text::new(if ready {
                                pick(lang, "ГОТОВО!", "READY!").to_string()
                            } else {
                                format!(
                                    "{:.0}% | {}",
                                    ratio * 100.0,
                                    format_cooldown_ui(rem_real_sec, lang)
                                )
                            }),
                            TextFont {
                                font_size: FontSize::Px(11.5),
                                ..default()
                            },
                            TextColor(UiPalette::TEXT),
                            TextShadow {
                                offset: Vec2::new(1.0, 1.0),
                                color: Color::srgba(0.03, 0.05, 0.10, 0.90),
                            },
                            TextLayout::justify(Justify::Center),
                        ));
                    });
                } else {
                    spawn_label(
                        qbox,
                        pick(
                            lang,
                            "Очередь блендера пуста — выберите рецепт ниже для начала крафта.",
                            "Blender Queue: Idle - select a recipe below to start crafting.",
                        ),
                        12.5,
                        UiPalette::TEXT_MUTED,
                    );
                }
            });

        // Полоса ключевых материалов
        const KEY_MATS: &[ItemId] = &[
            ItemId::RoyalJelly,
            ItemId::Strawberry,
            ItemId::Blueberry,
            ItemId::Pineapple,
            ItemId::SunflowerSeed,
            ItemId::Gumdrops,
            ItemId::MoonCharm,
            ItemId::Oil,
            ItemId::Enzymes,
            ItemId::RedExtract,
            ItemId::BlueExtract,
            ItemId::Glue,
            ItemId::Glitter,
        ];
        modal
            .spawn(Node {
                flex_wrap: FlexWrap::Wrap,
                column_gap: Val::Px(6.0),
                row_gap: Val::Px(6.0),
                ..default()
            })
            .with_children(|mats| {
                for &mat_id in KEY_MATS {
                    let count = get_item_count(catalog, save, mat_id);
                    let mat_col = catalog
                        .equipment
                        .unified_item_defs
                        .get(&mat_id)
                        .map(|def| parse_theme_color_or(&def.color, UiPalette::ACCENT_GOLD))
                        .unwrap_or(UiPalette::ACCENT_GOLD);
                    mats.spawn((
                        Node {
                            padding: UiRect::axes(Val::Px(THEME.ui_design.space_2), Val::Px(3.0)),
                            column_gap: Val::Px(5.0),
                            border: UiRect::all(Val::Px(1.5)),
                            border_radius: BorderRadius::all(Val::Px(THEME.ui_design.radius_sm)),
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        BackgroundColor(UiPalette::CARD_SUBTLE),
                        BorderColor::all(if count > 0 {
                            mat_col
                        } else {
                            UiPalette::BORDER_WOOD
                        }),
                    ))
                    .with_children(|chip| {
                        spawn_resource_pip_icon(chip, 14.0, mat_id, mat_col, artwork);
                        spawn_label(
                            chip,
                            format!("{}: {}", item_name(catalog, mat_id, lang), count),
                            THEME.ui_design.font_xs,
                            if count > 0 {
                                UiPalette::TEXT
                            } else {
                                UiPalette::TEXT_MUTED
                            },
                        );
                    });
                }
            });

        // Прокручиваемый список рецептов
        modal
            .spawn((
                UiScrollContainer,
                ScrollPosition::default(),
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Px(370.0),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(THEME.ui_design.space_2),
                    overflow: Overflow::scroll_y(),
                    padding: UiRect::right(Val::Px(6.0)),
                    ..default()
                },
            ))
            .with_children(|list| {
                for recipe in &catalog.crafting.blender_recipes {
                    let out_name = item_name(catalog, recipe.output_item_id, lang);
                    let owned_out = get_item_count(catalog, save, recipe.output_item_id);
                    let idle = save.blender_queue.is_none();
                    let can1 = idle && can_craft_recipe(catalog, save, recipe.id, 1);
                    let can3 = idle && can_craft_recipe(catalog, save, recipe.id, 3);
                    let can5 = idle && can_craft_recipe(catalog, save, recipe.id, 5);

                    let ing_str = recipe
                        .ingredients
                        .iter()
                        .map(|(&ing_id, &req)| {
                            let have = get_item_count(catalog, save, ing_id);
                            format!("{} {}/{}", item_name(catalog, ing_id, lang), have, req)
                        })
                        .collect::<Vec<_>>()
                        .join(" | ");

                    list.spawn((
                        Node {
                            flex_direction: FlexDirection::Column,
                            padding: UiRect::all(Val::Px(THEME.ui_design.space_3)),
                            row_gap: Val::Px(6.0),
                            border: UiRect::all(Val::Px(1.5)),
                            border_radius: BorderRadius::all(Val::Px(THEME.ui_design.radius_md)),
                            ..default()
                        },
                        BackgroundColor(UiPalette::BSS_CARD_BG),
                        BorderColor::all(if can1 {
                            UiPalette::BORDER_GOLD
                        } else {
                            UiPalette::BSS_CARD_BORDER
                        }),
                    ))
                    .with_children(|row| {
                        row.spawn(Node {
                            width: Val::Percent(100.0),
                            justify_content: JustifyContent::SpaceBetween,
                            align_items: AlignItems::Center,
                            flex_wrap: FlexWrap::Wrap,
                            row_gap: Val::Px(4.0),
                            ..default()
                        })
                        .with_children(|top| {
                            let out_col = catalog
                                .equipment
                                .unified_item_defs
                                .get(&recipe.output_item_id)
                                .map(|def| parse_theme_color_or(&def.color, UiPalette::ACCENT_GOLD))
                                .unwrap_or(UiPalette::ACCENT_GOLD);
                            top.spawn(Node {
                                align_items: AlignItems::Center,
                                column_gap: Val::Px(8.0),
                                ..default()
                            })
                            .with_children(|title_row| {
                                spawn_3d_portrait_or_fallback(
                                    title_row,
                                    portraits,
                                    PortraitKey::Item(recipe.output_item_id),
                                    38.0,
                                    out_col,
                                    false,
                                    |icon_frame| {
                                        spawn_resource_pip_icon(
                                            icon_frame,
                                            22.0,
                                            recipe.output_item_id,
                                            out_col,
                                            artwork,
                                        );
                                    },
                                );
                                spawn_label(
                                    title_row,
                                    format!(
                                        "{out_name} x{} ({}: {owned_out})",
                                        recipe.output_count,
                                        pick(lang, "Есть", "Owned")
                                    ),
                                    THEME.ui_design.font_body,
                                    UiPalette::TEXT,
                                );
                            });
                            spawn_label(
                                top,
                                format!(
                                    "{} {} | {}",
                                    format_num_ui(recipe.honey_cost, lang),
                                    pick(lang, "мёда", "Honey"),
                                    format_cooldown_ui(
                                        recipe.duration_sec / speed_mult.max(1.0),
                                        lang
                                    )
                                ),
                                THEME.ui_design.font_sm,
                                UiPalette::ACCENT_GOLD,
                            );
                        });

                        spawn_colored_stat_lines(
                            row,
                            blender_recipe_description(catalog, recipe.id, lang),
                            THEME.ui_design.font_sm,
                            false,
                        );
                        spawn_label(
                            row,
                            format!("{}: {ing_str}", pick(lang, "Ингредиенты", "Ingredients")),
                            THEME.ui_design.font_xs,
                            UiPalette::ACCENT_BLUE,
                        );

                        row.spawn(Node {
                            column_gap: Val::Px(6.0),
                            flex_wrap: FlexWrap::Wrap,
                            ..default()
                        })
                        .with_children(|btns| {
                            spawn_action_button(
                                btns,
                                UiAction::StartBlenderCraft(recipe.id, 1),
                                pick(lang, "Крафт x1", "Craft x1"),
                                if can1 {
                                    BtnVariant::Buy
                                } else {
                                    BtnVariant::Disabled
                                },
                                11.5,
                                10.0,
                                5.0,
                            );
                            spawn_action_button(
                                btns,
                                UiAction::StartBlenderCraft(recipe.id, 3),
                                "x3",
                                if can3 {
                                    BtnVariant::Primary
                                } else {
                                    BtnVariant::Disabled
                                },
                                11.5,
                                10.0,
                                5.0,
                            );
                            spawn_action_button(
                                btns,
                                UiAction::StartBlenderCraft(recipe.id, 5),
                                "x5",
                                if can5 {
                                    BtnVariant::Info
                                } else {
                                    BtnVariant::Disabled
                                },
                                11.5,
                                10.0,
                                5.0,
                            );
                        });
                    });
                }
            });
    });
}

/// Модальное окно сравнения выбитого амулета босса (`AmuletDropModal`).
pub fn spawn_amulet_drop_modal(
    root: &mut ChildSpawnerCommands,
    catalog: &GameCatalog,
    offer: &BossAmuletDropOffer,
    lang: AppLanguage,
    animate: bool,
    artwork: Option<&UiArtworkCache>,
) {
    let accent = parse_theme_color_or(&offer.color, UiPalette::BORDER_GOLD);
    let kind_name = amulet_meta_name(catalog, offer.kind, lang);
    let boss_lbl = boss_name(catalog, offer.boss_kind, lang);
    let cand_tier_lbl = amulet_tier_name(
        offer.kind,
        offer.candidate.tier,
        &offer.candidate.tier_name,
        lang,
    );

    spawn_modal_shell(root, 640.0, 90.0, accent, animate, |modal| {
        modal
            .spawn(Node {
                align_items: AlignItems::Center,
                column_gap: Val::Px(10.0),
                ..default()
            })
            .with_children(|hdr| {
                spawn_gear_icon(
                    hdr,
                    30.0,
                    GearIconKind::Amulet,
                    accent,
                    UiPalette::ACCENT_GOLD,
                    artwork,
                );
                hdr.spawn(Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(2.0),
                    ..default()
                })
                .with_children(|title| {
                    spawn_label_shadowed(
                        title,
                        match lang {
                            AppLanguage::Ru => {
                                format!("ДРОП АМУЛЕТА — {boss_lbl} (Ур.{})", offer.boss_level)
                            }
                            AppLanguage::En => {
                                format!("AMULET DROP — {boss_lbl} (Lv.{})", offer.boss_level)
                            }
                        },
                        THEME.ui_design.font_title,
                        accent,
                    );
                    spawn_label(title, kind_name, THEME.ui_design.font_body, UiPalette::TEXT_MUTED);
                });
            });

        // Две карточки сравнения: New vs Previous
        modal
            .spawn(Node {
                width: Val::Percent(100.0),
                column_gap: Val::Px(12.0),
                flex_wrap: FlexWrap::Wrap,
                row_gap: Val::Px(10.0),
                ..default()
            })
            .with_children(|cols| {
                // Новая находка
                cols.spawn((
                    Node {
                        flex_grow: 1.0,
                        flex_basis: Val::Px(260.0),
                        flex_direction: FlexDirection::Column,
                        padding: UiRect::all(Val::Px(12.0)),
                        row_gap: Val::Px(6.0),
                        border: UiRect::all(Val::Px(2.0)),
                        border_radius: BorderRadius::all(Val::Px(THEME.ui_design.radius_md)),
                        ..default()
                    },
                    BackgroundColor(UiPalette::BSS_CARD_ACTIVE),
                    BorderColor::all(UiPalette::BORDER_GREEN),
                ))
                .with_children(|card| {
                    card.spawn(Node {
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(7.0),
                        ..default()
                    })
                    .with_children(|top| {
                        spawn_gear_icon(
                            top,
                            18.0,
                            GearIconKind::Amulet,
                            accent,
                            UiPalette::ACCENT_GREEN,
                            artwork,
                        );
                        spawn_label(
                            top,
                            match lang {
                                AppLanguage::Ru => {
                                    format!("НОВЫЙ: {cand_tier_lbl} (Ранг {})", offer.candidate.tier)
                                }
                                AppLanguage::En => {
                                    format!("NEW: {cand_tier_lbl} (Tier {})", offer.candidate.tier)
                                }
                            },
                            14.0,
                            UiPalette::ACCENT_GREEN,
                        );
                    });
                    for (line, col) in format_amulet_bonus_lines(&offer.candidate.bonuses, lang) {
                        spawn_label(card, line, 12.5, col);
                    }
                });

                // Предыдущий амулет
                cols.spawn((
                    Node {
                        flex_grow: 1.0,
                        flex_basis: Val::Px(260.0),
                        flex_direction: FlexDirection::Column,
                        padding: UiRect::all(Val::Px(12.0)),
                        row_gap: Val::Px(6.0),
                        border: UiRect::all(Val::Px(2.0)),
                        border_radius: BorderRadius::all(Val::Px(THEME.ui_design.radius_md)),
                        ..default()
                    },
                    BackgroundColor(UiPalette::BSS_CARD_SUBTLE),
                    BorderColor::all(UiPalette::BSS_CARD_BORDER),
                ))
                .with_children(|card| {
                    if let Some(ref prev) = offer.previous {
                        let prev_tier_lbl =
                            amulet_tier_name(offer.kind, prev.tier, &prev.tier_name, lang);
                        card.spawn(Node {
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(7.0),
                            ..default()
                        })
                        .with_children(|top| {
                            spawn_gear_icon(
                                top,
                                18.0,
                                GearIconKind::Amulet,
                                accent,
                                UiPalette::ACCENT_GOLD,
                                artwork,
                            );
                            spawn_label(
                                top,
                                match lang {
                                    AppLanguage::Ru => {
                                        format!("НАДЕТО: {prev_tier_lbl} (Ранг {})", prev.tier)
                                    }
                                    AppLanguage::En => {
                                        format!("EQUIPPED: {prev_tier_lbl} (Tier {})", prev.tier)
                                    }
                                },
                                14.0,
                                UiPalette::ACCENT_GOLD,
                            );
                        });
                        for (line, col) in format_amulet_bonus_lines(&prev.bonuses, lang) {
                            spawn_label(card, line, 12.5, col);
                        }
                    } else {
                        spawn_label(
                            card,
                            pick(lang, "НАДЕТО: Пусто", "EQUIPPED: None"),
                            14.0,
                            UiPalette::TEXT_MUTED,
                        );
                        spawn_label(
                            card,
                            pick(
                                lang,
                                "В этом слоте пока нет амулета.",
                                "No amulet in this slot yet.",
                            ),
                            12.0,
                            UiPalette::TEXT_MUTED,
                        );
                    }
                });
            });

        // Кнопки выбора
        modal
            .spawn(Node {
                width: Val::Percent(100.0),
                justify_content: JustifyContent::SpaceBetween,
                column_gap: Val::Px(10.0),
                flex_wrap: FlexWrap::Wrap,
                row_gap: Val::Px(8.0),
                ..default()
            })
            .with_children(|foot| {
                spawn_action_button(
                    foot,
                    UiAction::ResolveBossAmulet(true),
                    pick(lang, "Надеть новый амулет", "Equip New Amulet"),
                    BtnVariant::Primary,
                    13.5,
                    16.0,
                    8.0,
                );
                spawn_action_button(
                    foot,
                    UiAction::ResolveBossAmulet(false),
                    match lang {
                        AppLanguage::Ru => format!(
                            "Оставить старый (+{} мёда)",
                            format_num_ui(offer.salvage_honey, lang)
                        ),
                        AppLanguage::En => format!(
                            "Keep Old (+{} Honey)",
                            format_num_ui(offer.salvage_honey, lang)
                        ),
                    },
                    BtnVariant::Buy,
                    13.5,
                    16.0,
                    8.0,
                );
            });
    });
}


/// Модальное окно физической станции Робо-Терминала на карте.
pub fn spawn_robo_terminal_modal(
    root: &mut ChildSpawnerCommands,
    catalog: &GameCatalog,
    save: &GameSaveState,
    _snap: Option<&HudSnapshot>,
    animate: bool,
    portraits: Option<&StudioPortraitCache>,
    artwork: Option<&UiArtworkCache>,
) {
    let lang = save.resolved_language();
    let now_ms = now_epoch_ms();
    let robo_state = save.robo_challenge.as_ref();
    let best_round = robo_state.map(|r| r.best_round).unwrap_or(0);
    let cogs = save.cogs.unwrap_or(0);
    let passes = get_item_count(catalog, save, ItemId::RoboPass);
    let free_cd = get_robo_pass_free_cooldown_remaining_sec(catalog, save, now_ms);
    let enough_bees = (save.bees.len() as u32) >= catalog.robo.robo_required_bees;

    spawn_modal_shell(root, 720.0, 90.0, UiPalette::BORDER_BLUE, animate, |modal| {
        modal
            .spawn(Node {
                width: Val::Percent(100.0),
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                ..default()
            })
            .with_children(|hdr| {
                hdr.spawn(Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(2.0),
                    ..default()
                })
                .with_children(|title| {
                    spawn_label_shadowed(
                        title,
                        pick(lang, "РОБО-ТЕРМИНАЛ", "ROBO TERMINAL"),
                        THEME.ui_design.font_title,
                        UiPalette::ACCENT_BLUE,
                    );
                    spawn_label(
                        title,
                        match lang {
                            AppLanguage::Ru => format!(
                                "Лучший раунд: {best_round}/{} | Шестерни: {cogs} | Пропуска: {passes} | Билеты: {}",
                                catalog.robo.robo_max_rounds,
                                format_num_ui(save.tickets, lang)
                            ),
                            AppLanguage::En => format!(
                                "Best Round: {best_round}/{} | Cogs: {cogs} | Passes: {passes} | Tickets: {}",
                                catalog.robo.robo_max_rounds,
                                format_num_ui(save.tickets, lang)
                            ),
                        },
                        THEME.ui_design.font_sm,
                        UiPalette::TEXT_MUTED,
                    );
                });
                spawn_action_button(
                    hdr,
                    UiAction::CloseRoboTerminalModal,
                    pick(lang, "Закрыть [Esc]", "Close [Esc]"),
                    BtnVariant::Ghost,
                    12.0,
                    12.0,
                    6.0,
                );
            });

        modal
            .spawn((
                UiScrollContainer,
                Node {
                    width: Val::Percent(100.0),
                    flex_grow: 1.0,
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(10.0),
                    overflow: Overflow::scroll_y(),
                    ..default()
                },
            ))
            .with_children(|scroll| {
                // Секция 1: Пропуска и запуск Робо-Челленджа
                scroll
                    .spawn((
                        Node {
                            width: Val::Percent(100.0),
                            padding: UiRect::all(Val::Px(12.0)),
                            flex_direction: FlexDirection::Column,
                            row_gap: Val::Px(8.0),
                            border: UiRect::all(Val::Px(2.0)),
                            border_radius: BorderRadius::all(Val::Px(THEME.ui_design.radius_md)),
                            ..default()
                        },
                        BackgroundColor(UiPalette::CARD_BG),
                        BorderColor::all(UiPalette::BORDER_BLUE),
                    ))
                    .with_children(|sec| {
                        spawn_label(
                            sec,
                            match lang {
                                AppLanguage::Ru => format!(
                                    "Робо-Челлендж (нужно {} пчёл)",
                                    catalog.robo.robo_required_bees
                                ),
                                AppLanguage::En => format!(
                                    "Robo Challenge (Requires {} Bees)",
                                    catalog.robo.robo_required_bees
                                ),
                            },
                            14.0,
                            UiPalette::ACCENT_GOLD,
                        );
                        sec.spawn(Node {
                            flex_wrap: FlexWrap::Wrap,
                            column_gap: Val::Px(6.0),
                            row_gap: Val::Px(6.0),
                            ..default()
                        })
                        .with_children(|pass_row| {
                            let free_variant = if enough_bees && free_cd <= 0.0 {
                                BtnVariant::Primary
                            } else {
                                BtnVariant::Disabled
                            };
                            let (free_bg, free_border, free_fg) = free_variant.colors();
                            let free_label = if !enough_bees {
                                match lang {
                                    AppLanguage::Ru => format!(
                                        "Беспл. пропуск (нужно {} пчёл)",
                                        catalog.robo.robo_required_bees
                                    ),
                                    AppLanguage::En => format!(
                                        "Free Pass (Need {} Bees)",
                                        catalog.robo.robo_required_bees
                                    ),
                                }
                            } else if free_cd > 0.0 {
                                match lang {
                                    AppLanguage::Ru => format!(
                                        "Беспл. пропуск ({})",
                                        format_cooldown_ui(free_cd, lang)
                                    ),
                                    AppLanguage::En => format!(
                                        "Free Pass ({})",
                                        format_cooldown_ui(free_cd, lang)
                                    ),
                                }
                            } else {
                                pick(
                                    lang,
                                    "Забрать беспл. Робо-пропуск",
                                    "Claim Free Robo Pass",
                                )
                                .to_string()
                            };
                            pass_row
                                .spawn((
                                    UiButton,
                                    Hovered::default(),
                                    ButtonBaseBg(free_bg),
                                    UiTransform::default(),
                                    UiAction::ClaimFreeRoboPass,
                                    Node {
                                        padding: UiRect::axes(Val::Px(9.0), Val::Px(5.0)),
                                        border: UiRect::new(
                                            Val::Px(2.0),
                                            Val::Px(2.0),
                                            Val::Px(2.0),
                                            Val::Px(4.0),
                                        ),
                                        border_radius: BorderRadius::all(Val::Px(
                                            THEME.ui_design.radius_md,
                                        )),
                                        align_items: AlignItems::Center,
                                        justify_content: JustifyContent::Center,
                                        ..default()
                                    },
                                    BackgroundColor(free_bg),
                                    BorderColor::all(free_border),
                                ))
                                .with_children(|btn| {
                                    btn.spawn((
                                        HudLiveText::RoboFreePass,
                                        Text::new(free_label),
                                        TextFont {
                                            font_size: FontSize::Px(11.5),
                                            ..default()
                                        },
                                        TextColor(free_fg),
                                    ));
                                });
                            spawn_action_button(
                                pass_row,
                                UiAction::BuyRoboPass(true),
                                match lang {
                                    AppLanguage::Ru => format!(
                                        "Купить пропуск ({} Б)",
                                        format_num_ui(catalog.robo.robo_pass_ticket_cost, lang)
                                    ),
                                    AppLanguage::En => format!(
                                        "Buy Pass ({} T)",
                                        format_num_ui(catalog.robo.robo_pass_ticket_cost, lang)
                                    ),
                                },
                                if save.tickets >= catalog.robo.robo_pass_ticket_cost {
                                    BtnVariant::Info
                                } else {
                                    BtnVariant::Disabled
                                },
                                11.5,
                                9.0,
                                5.0,
                            );
                        });

                        if let Some(run) =
                            robo_state.and_then(|r| r.active_run.as_ref()).filter(|r| r.active)
                        {
                            spawn_label(
                                sec,
                                match lang {
                                    AppLanguage::Ru => format!(
                                        "Активный забег: Раунд {} @ {} | Используйте правую панель HUD для раундов и модулей!",
                                        run.round,
                                        field_short_name(catalog, run.target_field_id, lang),
                                    ),
                                    AppLanguage::En => format!(
                                        "Active Run: Round {} @ {} | Use the right HUD panel to complete rounds & pick modules!",
                                        run.round,
                                        field_short_name(catalog, run.target_field_id, lang),
                                    ),
                                },
                                12.0,
                                UiPalette::ACCENT_BLUE,
                            );
                        } else {
                            spawn_action_button(
                                sec,
                                UiAction::StartRoboChallenge,
                                pick(
                                    lang,
                                    "Начать Робо-Челлендж (1 пропуск)",
                                    "Start Robo Challenge (1 Pass)",
                                ),
                                if enough_bees && passes >= 1 {
                                    BtnVariant::Primary
                                } else {
                                    BtnVariant::Disabled
                                },
                                12.5,
                                14.0,
                                7.0,
                            );
                        }
                    });

                // Секция 2: Драйвы и Digital Bee
                scroll
                    .spawn((
                        Node {
                            width: Val::Percent(100.0),
                            padding: UiRect::all(Val::Px(12.0)),
                            flex_direction: FlexDirection::Column,
                            row_gap: Val::Px(8.0),
                            border: UiRect::all(Val::Px(2.0)),
                            border_radius: BorderRadius::all(Val::Px(THEME.ui_design.radius_md)),
                            ..default()
                        },
                        BackgroundColor(UiPalette::CARD_BG),
                        BorderColor::all(UiPalette::BORDER_WOOD),
                    ))
                    .with_children(|sec| {
                        spawn_label(
                            sec,
                            pick(lang, "Драйвы и Digital-пчела", "Drives & Digital Bee"),
                            THEME.ui_design.font_body,
                            UiPalette::ACCENT_GOLD,
                        );

                        for offer in &catalog.robo.robo_drive_offers {
                            let owned = get_item_count(catalog, save, ItemId::from(offer.item_id));
                            let unlocked = best_round >= offer.min_best_round;
                            sec.spawn((
                                Node {
                                    width: Val::Percent(100.0),
                                    padding: UiRect::all(Val::Px(8.0)),
                                    justify_content: JustifyContent::SpaceBetween,
                                    align_items: AlignItems::Center,
                                    flex_wrap: FlexWrap::Wrap,
                                    row_gap: Val::Px(6.0),
                                    border: UiRect::all(Val::Px(1.5)),
                                    border_radius: BorderRadius::all(Val::Px(THEME.ui_design.radius_sm)),
                                    ..default()
                                },
                                BackgroundColor(UiPalette::BSS_CARD_SUBTLE),
                                BorderColor::all(UiPalette::BSS_CARD_BORDER),
                            ))
                            .with_children(|row| {
                                let drv_iid = ItemId::from(offer.item_id);
                                let drv_col = catalog
                                    .equipment
                                    .unified_item_defs
                                    .get(&drv_iid)
                                    .map(|def| {
                                        parse_theme_color_or(&def.color, UiPalette::ACCENT_BLUE)
                                    })
                                    .unwrap_or(UiPalette::ACCENT_BLUE);
                                row.spawn(Node {
                                    align_items: AlignItems::Center,
                                    column_gap: Val::Px(10.0),
                                    max_width: Val::Px(480.0),
                                    ..default()
                                })
                                .with_children(|left| {
                                    spawn_3d_portrait_or_fallback(
                                        left,
                                        portraits,
                                        PortraitKey::Item(drv_iid),
                                        44.0,
                                        drv_col,
                                        false,
                                        |icon_frame| {
                                            spawn_resource_pip_icon(icon_frame, 26.0, drv_iid, drv_col, artwork);
                                        },
                                    );
                                    left.spawn(Node {
                                        flex_direction: FlexDirection::Column,
                                        row_gap: Val::Px(2.0),
                                        ..default()
                                    })
                                    .with_children(|info| {
                                        spawn_label(
                                            info,
                                            match lang {
                                                AppLanguage::Ru => format!(
                                                    "{} (Есть: {owned})",
                                                    item_name(catalog, drv_iid, lang)
                                                ),
                                                AppLanguage::En => format!(
                                                    "{} (Owned: {owned})",
                                                    item_name(catalog, drv_iid, lang)
                                                ),
                                            },
                                            THEME.ui_design.font_sm,
                                            bss_readable_accent(drv_col),
                                        );
                                        spawn_colored_stat_lines(
                                            info,
                                            &match lang {
                                                AppLanguage::Ru => format!(
                                                    "Нужен раунд {} | {}",
                                                    offer.min_best_round,
                                                    robo_drive_offer_description(
                                                        catalog,
                                                        offer.item_id,
                                                        lang
                                                    )
                                                ),
                                                AppLanguage::En => format!(
                                                    "Req Best Round {} | {}",
                                                    offer.min_best_round,
                                                    robo_drive_offer_description(
                                                        catalog,
                                                        offer.item_id,
                                                        lang
                                                    )
                                                ),
                                            },
                                            THEME.ui_design.font_xs,
                                            false,
                                        );
                                    });
                                });
                                spawn_action_button(
                                    row,
                                    UiAction::BuyRoboDrive(offer.item_id),
                                    match lang {
                                        AppLanguage::Ru => {
                                            format!("Купить: {} шест.", offer.cog_cost)
                                        }
                                        AppLanguage::En => {
                                            format!("Buy {} Cogs", offer.cog_cost)
                                        }
                                    },
                                    if unlocked && cogs >= offer.cog_cost {
                                        BtnVariant::Buy
                                    } else {
                                        BtnVariant::Disabled
                                    },
                                    11.5,
                                    10.0,
                                    5.0,
                                );
                            });
                        }

                        let digital_bonuses = get_digital_drive_bonuses(catalog, Some(save));
                        let req = catalog.robo.digital_bee_unlock_requirement;
                        let digital_label = if lang == AppLanguage::Ru {
                            get_digital_bee_label(catalog).to_string()
                        } else {
                            "Digital Bee".to_string()
                        };
                        if !digital_bonuses.has_digital_bee {
                            let glitched = get_item_count(catalog, save, ItemId::GlitchedDrive);
                            let can_unlock = best_round >= req.min_best_round
                                && cogs >= req.cog_cost
                                && glitched >= req.glitched_drive_cost;
                            spawn_action_button(
                                sec,
                                UiAction::UnlockDigitalBee,
                                match lang {
                                    AppLanguage::Ru => format!(
                                        "Открыть/поставить {digital_label} (Раунд {}+, {} шест., {} сбой. др.)",
                                        req.min_best_round, req.cog_cost, req.glitched_drive_cost
                                    ),
                                    AppLanguage::En => format!(
                                        "Unlock/Place {digital_label} (Round {}+, {} Cogs, {} Glitched Drive)",
                                        req.min_best_round, req.cog_cost, req.glitched_drive_cost
                                    ),
                                },
                                if can_unlock {
                                    BtnVariant::Buy
                                } else {
                                    BtnVariant::Disabled
                                },
                                12.0,
                                12.0,
                                6.0,
                            );
                        } else {
                            spawn_colored_stat_lines(
                                sec,
                                &match lang {
                                    AppLanguage::Ru => format!(
                                        "{digital_label} активна! | +{:.0}% вся пыльца | +{:.0}% атака | +{:.1}% крит | +{:.1}% мгнов.",
                                        digital_bonuses.pollen_bonus * 100.0,
                                        digital_bonuses.attack_bonus * 100.0,
                                        digital_bonuses.crit_chance_bonus * 100.0,
                                        digital_bonuses.instant_convert_ratio * 100.0
                                    ),
                                    AppLanguage::En => format!(
                                        "{digital_label} Active! | +{:.0}% All Pollen | +{:.0}% Atk | +{:.1}% Crit | +{:.1}% Instant",
                                        digital_bonuses.pollen_bonus * 100.0,
                                        digital_bonuses.attack_bonus * 100.0,
                                        digital_bonuses.crit_chance_bonus * 100.0,
                                        digital_bonuses.instant_convert_ratio * 100.0
                                    ),
                                },
                                12.0,
                                false,
                            );
                            sec.spawn(Node {
                                flex_wrap: FlexWrap::Wrap,
                                column_gap: Val::Px(6.0),
                                row_gap: Val::Px(6.0),
                                ..default()
                            })
                            .with_children(|d_row| {
                                for drive_id in [
                                    DriveItemId::RedDrive,
                                    DriveItemId::BlueDrive,
                                    DriveItemId::WhiteDrive,
                                    DriveItemId::GlitchedDrive,
                                ] {
                                    let owned =
                                        get_item_count(catalog, save, ItemId::from(drive_id));
                                    let drive_col = match drive_id {
                                        DriveItemId::RedDrive => UiPalette::POLLEN_RED,
                                        DriveItemId::BlueDrive => UiPalette::POLLEN_BLUE,
                                        DriveItemId::WhiteDrive => UiPalette::POLLEN_WHITE,
                                        DriveItemId::GlitchedDrive => THEME.characters.crystal_cyan,
                                    };
                                    spawn_icon_action_button(
                                        d_row,
                                        UiAction::EnhanceDigitalBee(drive_id),
                                        match lang {
                                            AppLanguage::Ru => format!(
                                                "Усилить: {} ({owned})",
                                                item_name(catalog, ItemId::from(drive_id), lang)
                                            ),
                                            AppLanguage::En => format!(
                                                "Feed {} ({owned})",
                                                item_name(catalog, ItemId::from(drive_id), lang)
                                            ),
                                        },
                                        if owned >= 1 {
                                            BtnVariant::Info
                                        } else {
                                            BtnVariant::Disabled
                                        },
                                        11.0,
                                        8.0,
                                        5.0,
                                        |btn, _fg| {
                                            spawn_resource_pip_icon(
                                                btn,
                                                14.0,
                                                ItemId::from(drive_id),
                                                drive_col,
                                                artwork,
                                            );
                                        },
                                    );
                                }
                            });
                        }
                    });
            });
    });
}

fn memory_reward_short_label(
    catalog: &GameCatalog,
    reward: &roymed_core::types::MemoryMatchRewardDef,
    lang: AppLanguage,
) -> String {
    let amt = reward.amount.max(1.0);
    match reward.item_id {
        MemoryMatchRewardItemId::Currency(MemoryMatchCurrency::Tickets) => match lang {
            AppLanguage::Ru => format!("+{} Билетов", format_num_ui(amt, lang)),
            AppLanguage::En => format!("+{} Tickets", format_num_ui(amt, lang)),
        },
        MemoryMatchRewardItemId::Currency(MemoryMatchCurrency::Honey) => match lang {
            AppLanguage::Ru => format!("+{} Мёда", format_num_ui(amt, lang)),
            AppLanguage::En => format!("+{} Honey", format_num_ui(amt, lang)),
        },
        MemoryMatchRewardItemId::Currency(MemoryMatchCurrency::Treats) => match lang {
            AppLanguage::Ru => format!("+{} Лакомств", format_num_ui(amt, lang)),
            AppLanguage::En => format!("+{} Treats", format_num_ui(amt, lang)),
        },
        MemoryMatchRewardItemId::Item(item_id) => {
            format!("{} x{}", item_name(catalog, item_id, lang), format_num_ui(amt, lang))
        }
    }
}

/// Модальное окно мини-игры Memory Match (`MemoryMatchModal`).
pub fn spawn_memory_match_modal(
    root: &mut ChildSpawnerCommands,
    catalog: &GameCatalog,
    mm: &MemoryMatchSession,
    lang: AppLanguage,
    animate: bool,
    portraits: Option<&StudioPortraitCache>,
    artwork: Option<&UiArtworkCache>,
) {
    let tier = catalog.memory_match_by_id.get(&mm.tier_id);
    let tier_name = memory_match_tier_name(catalog, mm.tier_id, lang);
    let accent = tier
        .map(|t| parse_theme_color_or(&t.accent_color, UiPalette::BORDER_GOLD))
        .unwrap_or(UiPalette::BORDER_GOLD);
    let total_pairs = mm.cards.len() / 2;
    let found_pairs = mm.matched.len() / 2;
    let finished = mm.tries_left == 0 || (total_pairs > 0 && found_pairs >= total_pairs);

    spawn_modal_shell(root, 680.0, 92.0, accent, animate, |modal| {
        modal
            .spawn(Node {
                width: Val::Percent(100.0),
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                flex_wrap: FlexWrap::Wrap,
                row_gap: Val::Px(6.0),
                ..default()
            })
            .with_children(|hdr| {
                hdr.spawn(Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(2.0),
                    ..default()
                })
                .with_children(|title| {
                    spawn_label_shadowed(
                        title,
                        match lang {
                            AppLanguage::Ru => format!("ПОИСК ПАР: {tier_name}"),
                            AppLanguage::En => format!("MEMORY MATCH: {tier_name}"),
                        },
                        THEME.ui_design.font_title,
                        accent,
                    );
                    spawn_label(
                        title,
                        match lang {
                            AppLanguage::Ru => format!(
                                "Попыток осталось: {} | Найдено пар: {}/{}",
                                mm.tries_left, found_pairs, total_pairs
                            ),
                            AppLanguage::En => format!(
                                "Tries Left: {} | Pairs Found: {}/{}",
                                mm.tries_left, found_pairs, total_pairs
                            ),
                        },
                        THEME.ui_design.font_sm,
                        UiPalette::TEXT_MUTED,
                    );
                });
                spawn_action_button(
                    hdr,
                    UiAction::FinishMemoryMatch,
                    if finished {
                        pick(lang, "Забрать и закрыть", "Claim & Close")
                    } else {
                        pick(lang, "Завершить досрочно", "Finish Early")
                    },
                    if finished {
                        BtnVariant::Primary
                    } else {
                        BtnVariant::Ghost
                    },
                    12.5,
                    14.0,
                    7.0,
                );
            });

        // Сетка карточек
        let cols: u16 = if mm.cards.len() >= 16 { 5 } else { 4 };
        modal
            .spawn(Node {
                display: Display::Grid,
                width: Val::Percent(100.0),
                grid_template_columns: vec![RepeatedGridTrack::flex(cols, 1.0)],
                column_gap: Val::Px(8.0),
                row_gap: Val::Px(8.0),
                ..default()
            })
            .with_children(|grid| {
                for (idx, card) in mm.cards.iter().enumerate() {
                    let is_matched = mm.matched.contains(&idx);
                    let is_flipped = mm.flipped.contains(&idx);
                    let revealed = is_matched || is_flipped || finished;

                    let card_label = if revealed {
                        let lbl = memory_match_reward_label(catalog, &card.reward, lang);
                        if lbl.trim().is_empty() {
                            memory_reward_short_label(catalog, &card.reward, lang)
                        } else {
                            lbl
                        }
                    } else {
                        format!("#{}", idx + 1)
                    };

                    let card_accent = parse_theme_color_or(&card.reward.color, accent);
                    let (bg, border, fg) = if is_matched {
                        (UiPalette::CARD_SUCCESS, UiPalette::BORDER_GREEN, UiPalette::ACCENT_GREEN)
                    } else if is_flipped {
                        (UiPalette::CARD_GOLD, card_accent, UiPalette::TEXT)
                    } else if finished {
                        (UiPalette::CARD_SUBTLE, UiPalette::BORDER_WOOD, UiPalette::TEXT_MUTED)
                    } else {
                        (UiPalette::CARD_BG, UiPalette::BORDER_GOLD, UiPalette::ACCENT_GOLD)
                    };

                    grid.spawn((
                        UiButton,
                        Hovered::default(),
                        ButtonBaseBg(bg),
                        UiTransform::default(),
                        UiAction::FlipMemoryCard(idx),
                        Node {
                            min_height: Val::Px(74.0),
                            padding: UiRect::all(Val::Px(THEME.ui_design.space_2)),
                            flex_direction: FlexDirection::Column,
                            row_gap: Val::Px(4.0),
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            border: UiRect::new(
                                Val::Px(2.0),
                                Val::Px(2.0),
                                Val::Px(2.0),
                                Val::Px(4.0),
                            ),
                            border_radius: BorderRadius::all(Val::Px(THEME.ui_design.radius_md)),
                            ..default()
                        },
                        BackgroundColor(bg),
                        BorderColor::all(border),
                    ))
                    .with_children(|cell| {
                        if revealed {
                            match card.reward.item_id {
                                MemoryMatchRewardItemId::Currency(MemoryMatchCurrency::Honey) => {
                                    spawn_3d_portrait_or_fallback(
                                        cell,
                                        portraits,
                                        PortraitKey::HoneyPot,
                                        36.0,
                                        UiPalette::ACCENT_GOLD,
                                        is_matched,
                                        |fb| spawn_honey_drop_icon(fb, 22.0, artwork),
                                    );
                                }
                                MemoryMatchRewardItemId::Currency(MemoryMatchCurrency::Tickets) => {
                                    spawn_3d_portrait_or_fallback(
                                        cell,
                                        portraits,
                                        PortraitKey::Ticket,
                                        36.0,
                                        UiPalette::ACCENT_BLUE,
                                        is_matched,
                                        |fb| spawn_ticket_icon(fb, 22.0, artwork),
                                    );
                                }
                                MemoryMatchRewardItemId::Currency(MemoryMatchCurrency::Treats) => {
                                    spawn_3d_portrait_or_fallback(
                                        cell,
                                        portraits,
                                        PortraitKey::Item(ItemId::Treat),
                                        36.0,
                                        UiPalette::ACCENT_GOLD,
                                        is_matched,
                                        |fb| {
                                            spawn_resource_pip_icon(
                                                fb,
                                                20.0,
                                                ItemId::Treat,
                                                UiPalette::ACCENT_GOLD,
                                                artwork,
                                            )
                                        },
                                    );
                                }
                                MemoryMatchRewardItemId::Item(item_id) => {
                                    spawn_3d_portrait_or_fallback(
                                        cell,
                                        portraits,
                                        PortraitKey::Item(item_id),
                                        36.0,
                                        card_accent,
                                        is_matched,
                                        |fb| spawn_resource_pip_icon(fb, 20.0, item_id, card_accent, artwork),
                                    );
                                }
                            }
                            spawn_label(cell, card_label, THEME.ui_design.font_xs, fg);
                        } else {
                            // Золотой восковой узор рубашки карточки Memory Match
                            cell.spawn((
                                Node {
                                    width: Val::Px(20.0),
                                    height: Val::Px(20.0),
                                    border: UiRect::all(Val::Px(1.5)),
                                    border_radius: BorderRadius::all(Val::Px(10.0)),
                                    align_items: AlignItems::Center,
                                    justify_content: JustifyContent::Center,
                                    ..default()
                                },
                                BackgroundColor(UiPalette::CARD_GOLD),
                                BorderColor::all(accent),
                            ))
                            .with_children(|seal| {
                                seal.spawn((
                                    Node {
                                        width: Val::Px(8.0),
                                        height: Val::Px(8.0),
                                        border_radius: BorderRadius::all(Val::Px(4.0)),
                                        ..default()
                                    },
                                    BackgroundColor(accent),
                                ));
                            });
                            spawn_label(cell, card_label, THEME.ui_design.font_sm, fg);
                        }
                    });
                }
            });

        // Список уже выигранных наград
        modal
            .spawn((
                Node {
                    flex_direction: FlexDirection::Column,
                    padding: UiRect::all(Val::Px(10.0)),
                    row_gap: Val::Px(4.0),
                    border: UiRect::all(Val::Px(1.5)),
                    border_radius: BorderRadius::all(Val::Px(8.0)),
                    ..default()
                },
                BackgroundColor(UiPalette::CARD_SUBTLE),
                BorderColor::all(UiPalette::BORDER_WOOD),
            ))
            .with_children(|rew| {
                spawn_label(
                    rew,
                    if mm.rewards.is_empty() {
                        pick(
                            lang,
                            "Собранные награды: открывайте одинаковые пары, чтобы выиграть призы!",
                            "Matched Rewards: Match identical pairs to win prizes!",
                        )
                        .to_string()
                    } else {
                        let list = mm
                            .rewards
                            .iter()
                            .map(|r| memory_reward_short_label(catalog, r, lang))
                            .collect::<Vec<_>>()
                            .join(" | ");
                        match lang {
                            AppLanguage::Ru => {
                                format!("Собранные награды ({}): {list}", mm.rewards.len())
                            }
                            AppLanguage::En => {
                                format!("Matched Rewards ({}): {list}", mm.rewards.len())
                            }
                        }
                    },
                    12.0,
                    if mm.rewards.is_empty() {
                        UiPalette::TEXT_MUTED
                    } else {
                        UiPalette::ACCENT_GREEN
                    },
                );
            });
    });
}

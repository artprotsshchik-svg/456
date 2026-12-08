//! Постоянный игровой HUD (верхняя панель ресурсов, баффы, боссы/ивенты, контекстные кнопки и хотбар 1–0).

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui::UiTransform;
use bevy::ui_widgets::Button as UiButton;
use roymed_core::catalog::GameCatalog;
use roymed_core::i18n::{
    amulet_meta_name, amulet_tier_name, backpack_name, backpack_passive_desc, belt_name,
    boots_name, guard_name, item_description, item_name, mask_name, pick,
    robo_upgrade_description, robo_upgrade_name, sprinkler_description, sprinkler_name, tool_name,
    tool_passive_desc, tool_shape_label,
};
use roymed_core::logic::{
    get_blender_speed_multiplier, get_robo_pass_free_cooldown_remaining_sec, get_tab_badge_counts,
    hotbar_assignable_to_item_id, is_blender_ready, resolve_equipped_guards,
};
use roymed_core::types::{
    AbilityKind, AppLanguage, BuffId, EquipmentBonuses, GamePhase, GameSaveState,
    HotbarAssignableId, HudSnapshot, ItemId, RoboRunPhase,
};

use crate::app::{RobloxControlsState, SimEngineResource};
use crate::audio::SoundEngineState;
use crate::i18n::{
    branch_badge_code, branch_tag_label, format_cooldown_ui, format_num_ui, hotbar_short_label,
};
use crate::render::{PortraitKey, StudioPortraitCache};
use crate::theme::{parse_theme_color_or, THEME};

use super::artwork::{UiArtIcon, UiArtworkCache};
use super::common::{
    dominant_color_ui, format_amulet_bonus_lines, now_epoch_ms, spawn_3d_portrait_or_fallback,
    spawn_action_button, spawn_gear_icon, spawn_honey_drop_icon, spawn_label,
    spawn_pollen_flower_icon, spawn_portrait_gear_icon, spawn_rank_crest_icon,
    spawn_resource_pip_icon, tinted_image_node, BtnVariant, ButtonBaseBg, GearIconKind, UiPalette,
};
use super::{ShopSubtab, UiAction, UiState, WorkshopTab};

#[derive(Component, Clone)]
pub struct HudHoverTooltip {
    pub key: String,
    pub title: String,
    pub title_color: Color,
    pub lines: Vec<(String, Color)>,
}

#[derive(Component)]
pub struct HudTooltipOverlay;

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub enum HudLiveText {
    Honey,
    Pollen,
    FieldLabel,
    PlayerHp,
    BossHp,
    Zoom,
    BuffChip(usize),
    HotbarCount(usize),
    NavBadge(WorkshopTab),
    DrawerHoney,
    DrawerTickets,
    DrawerBees,
    BlenderStatus,
    BlenderBar,
    RoboFreePass,
    RightRoboTime,
    RightRoboCogs,
    RightRoboPollen,
    RightRoboMobs,
    RightAntHdr,
    RightAntStats,
    RightStickBugHdr,
    RightStickBugStats,
    RightSproutHdr,
    RightSproutStats,
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub enum HudLiveFill {
    Pollen,
    PlayerHp,
    BossHp,
    BlenderProgress,
    RightRoboPollen,
    RightRoboMobs,
    RightStickBugHp,
    RightSproutProgress,
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct HudPollenBarBorder;

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct HudHotbarSlotNode(pub usize);

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub enum HudLiveTooltipKind {
    Honey,
    Pollen,
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct HudFieldChip;

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct HudCtxRow;

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub enum HudCtxBtn {
    Hive,
    Convert,
    Blender,
    Robo,
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct HudNavBadgeContainer(pub WorkshopTab);

/// Структурная подпись видимого UI/HUD: при неизменной подписи HUD обновляется на месте
/// без переспавна дерева UI (сохраняются hover, клики, scroll и плавность шкал).
/// Поле `field_id`, контекстные кнопки (`in_hive_zone`/`near_*`) и счётчики бейджей
/// намеренно исключены и переключаются точечно через `Visibility`/`Node.display`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HudStructuralSignature {
    pub phase: GamePhase,
    pub lang: AppLanguage,
    pub active_tab: Option<WorkshopTab>,
    pub shop_subtab: ShopSubtab,
    pub modal_sig: u8,
    pub blender_ready: bool,
    pub robo_free_pass_ready: bool,
    pub inspect_open: bool,
    pub toast_hash: u64,
    pub buffs_hash: u64,
    pub boss_hash: u64,
    pub robo_hash: u64,
    pub ant_active: bool,
    pub stick_bug_active: bool,
    pub sprout_active: bool,
    pub gear_and_hotbar_hash: u64,
    pub toggles_mask: u8,
}

pub fn compute_hud_structural_signature(
    catalog: &GameCatalog,
    save: &GameSaveState,
    snap: Option<&HudSnapshot>,
    ui: &UiState,
    phase: GamePhase,
    sound_state: &SoundEngineState,
    roblox_ctrl: &RobloxControlsState,
) -> HudStructuralSignature {
    let lang = save.resolved_language();
    let modal_sig: u8 = if ui.egg_hatch_result.is_some() {
        2
    } else if ui.boss_amulet_offer.is_some() {
        3
    } else if ui.memory_match.is_some() {
        4
    } else if ui.blender_open {
        5
    } else if ui.robo_terminal_open {
        6
    } else if phase == GamePhase::Paused {
        1
    } else {
        0
    };

    let blender_ready = ui.blender_open && is_blender_ready(save.blender_queue.as_ref());
    let robo_free_pass_ready = ui.robo_terminal_open
        && get_robo_pass_free_cooldown_remaining_sec(catalog, save, now_epoch_ms()) <= 0.0;

    let mut h_toast = DefaultHasher::new();
    if let Some(ref toast) = ui.banner_toast {
        true.hash(&mut h_toast);
        toast.text.hash(&mut h_toast);
        toast.subtext.hash(&mut h_toast);
    } else {
        false.hash(&mut h_toast);
    }

    let mut h_buffs = DefaultHasher::new();
    let mut h_boss = DefaultHasher::new();
    let mut h_robo = DefaultHasher::new();
    let mut ant_active = false;
    let mut stick_bug_active = false;
    let mut sprout_active = false;

    if let Some(s) = snap {
        s.buffs.len().hash(&mut h_buffs);
        for b in s.buffs.iter().take(12) {
            b.id.hash(&mut h_buffs);
            b.label.hash(&mut h_buffs);
            b.color.hash(&mut h_buffs);
        }

        if let Some(ref boss) = s.boss_bar {
            true.hash(&mut h_boss);
            boss.name.hash(&mut h_boss);
            boss.level.hash(&mut h_boss);
            boss.phase.hash(&mut h_boss);
            boss.is_rogue.hash(&mut h_boss);
        } else {
            false.hash(&mut h_boss);
        }

        if let Some(ref robo) = s.robo_challenge {
            robo.active.hash(&mut h_robo);
            robo.phase.hash(&mut h_robo);
            robo.round.hash(&mut h_robo);
            robo.offered_upgrades.len().hash(&mut h_robo);
            let obj_met =
                robo.pollen_collected >= robo.target_pollen && robo.mobs_defeated >= robo.target_mobs;
            obj_met.hash(&mut h_robo);
        } else {
            false.hash(&mut h_robo);
        }

        ant_active = s.ant_challenge.as_ref().is_some_and(|a| a.active);
        stick_bug_active = s.stick_bug_challenge.as_ref().is_some_and(|b| b.active);
        sprout_active = s.active_sprout.is_some();
    }

    let mut h_gear = DefaultHasher::new();
    save.tool_id.hash(&mut h_gear);
    save.backpack_id.hash(&mut h_gear);
    save.mask_id.hash(&mut h_gear);
    save.boots_id.hash(&mut h_gear);
    save.belt_id.hash(&mut h_gear);
    save.sprinkler_id.hash(&mut h_gear);
    resolve_equipped_guards(catalog, save).hash(&mut h_gear);
    save.amulets.as_ref().map(|m| m.len()).hash(&mut h_gear);
    if let Some(s) = snap {
        s.hotbar_slots.hash(&mut h_gear);
    }

    let mut toggles_mask = 0u8;
    if sound_state.is_muted() {
        toggles_mask |= 1;
    }
    if roblox_ctrl.shift_lock {
        toggles_mask |= 2;
    }
    if roblox_ctrl.auto_swing {
        toggles_mask |= 4;
    }

    HudStructuralSignature {
        phase,
        lang,
        active_tab: ui.active_tab,
        shop_subtab: ui.shop_subtab,
        modal_sig,
        blender_ready,
        robo_free_pass_ready,
        inspect_open: ui.inspect_entity.is_some(),
        toast_hash: h_toast.finish(),
        buffs_hash: h_buffs.finish(),
        boss_hash: h_boss.finish(),
        robo_hash: h_robo.finish(),
        ant_active,
        stick_bug_active,
        sprout_active,
        gear_and_hotbar_hash: h_gear.finish(),
        toggles_mask,
    }
}

fn spawn_hud_tooltip_button<A: Component>(
    parent: &mut ChildSpawnerCommands,
    action: A,
    label: impl Into<String>,
    variant: BtnVariant,
    font_size: f32,
    pad_x: f32,
    pad_y: f32,
    tooltip: HudHoverTooltip,
) {
    let (bg, border, fg) = variant.colors();
    parent
        .spawn((
            UiButton,
            Hovered::default(),
            ButtonBaseBg(bg),
            UiTransform::default(),
            action,
            tooltip,
            Node {
                padding: UiRect::axes(Val::Px(pad_x), Val::Px(pad_y)),
                border: UiRect::new(Val::Px(2.0), Val::Px(2.0), Val::Px(2.0), Val::Px(4.0)),
                border_radius: BorderRadius::all(Val::Px(THEME.ui_design.radius_md)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(bg),
            BorderColor::all(border),
        ))
        .with_children(|btn| {
            btn.spawn((
                Text::new(label.into()),
                TextFont {
                    font_size: FontSize::Px(font_size),
                    ..default()
                },
                TextColor(fg),
            ));
        });
}

fn append_gear_bonus_lines(
    lines: &mut Vec<(String, Color)>,
    b: &EquipmentBonuses,
    lang: AppLanguage,
) {
    let mut push = |v: f64, label: &str, color: Color| {
        if v.abs() > 1e-6 {
            lines.push((format!("+{:.0}% {label}", v * 100.0), color));
        }
    };
    push(b.capacity_bonus, pick(lang, "Вместимость", "Capacity"), UiPalette::ACCENT_GOLD);
    push(b.pollen_bonus, pick(lang, "Вся пыльца", "Total Pollen"), UiPalette::ACCENT_GOLD);
    push(
        b.white_pollen_bonus,
        pick(lang, "Белая пыльца", "White Pollen"),
        UiPalette::POLLEN_WHITE,
    );
    push(
        b.blue_pollen_bonus,
        pick(lang, "Синяя пыльца", "Blue Pollen"),
        UiPalette::POLLEN_BLUE,
    );
    push(
        b.red_pollen_bonus,
        pick(lang, "Красная пыльца", "Red Pollen"),
        UiPalette::POLLEN_RED,
    );
    push(b.convert_bonus, pick(lang, "Конвертация", "Convert Rate"), UiPalette::ACCENT_GOLD);
    push(b.speed_bonus, pick(lang, "Скорость", "Move Speed"), UiPalette::ACCENT_BLUE);
    push(b.attack_bonus, pick(lang, "Атака пчёл", "Bee Attack"), UiPalette::ACCENT_RED);
    push(b.defense_bonus, pick(lang, "Защита", "Defense"), UiPalette::ACCENT_GREEN);
}

fn spawn_bottom_right_icon_tile(
    parent: &mut ChildSpawnerCommands,
    portraits: Option<&StudioPortraitCache>,
    artwork: Option<&UiArtworkCache>,
    portrait_key: Option<PortraitKey>,
    kind: GearIconKind,
    primary: Color,
    accent: Color,
    sub_tag: Option<&str>,
    bg: Color,
    border: Color,
    tooltip: HudHoverTooltip,
) {
    parent
        .spawn((
            Hovered::default(),
            tooltip,
            Node {
                min_width: Val::Px(44.0),
                height: Val::Px(46.0),
                padding: UiRect::axes(Val::Px(5.0), Val::Px(3.0)),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                row_gap: Val::Px(1.0),
                border: UiRect::all(Val::Px(1.5)),
                border_radius: BorderRadius::all(Val::Px(THEME.ui_design.radius_md)),
                ..default()
            },
            BackgroundColor(bg),
            BorderColor::all(border),
        ))
        .with_children(|tile| {
            let icon_sz = if sub_tag.is_some() { 22.0 } else { 28.0 };
            if let Some(pk) = portrait_key {
                spawn_3d_portrait_or_fallback(tile, portraits, pk, icon_sz, border, false, |fb| {
                    spawn_portrait_gear_icon(fb, icon_sz * 0.85, pk, kind, primary, accent, artwork);
                });
            } else {
                spawn_gear_icon(tile, icon_sz * 0.85, kind, primary, accent, artwork);
            }
            if let Some(sub) = sub_tag {
                spawn_label(tile, sub, THEME.ui_design.font_xs, UiPalette::TEXT_MUTED);
            }
        });
}

fn spawn_bss_nav_icon_btn<A: Component>(
    parent: &mut ChildSpawnerCommands,
    action: A,
    badge_tab: Option<WorkshopTab>,
    active: bool,
    badge_count: u32,
    tooltip: HudHoverTooltip,
    icon_builder: impl FnOnce(&mut ChildSpawnerCommands),
) {
    let bg = if active {
        UiPalette::BSS_NAV_ACTIVE_BG
    } else {
        UiPalette::BSS_NAV_BG
    };
    let border = if active {
        UiPalette::BSS_PILL_GOLD
    } else {
        UiPalette::BSS_NAV_BORDER
    };
    parent
        .spawn((
            UiButton,
            Hovered::default(),
            ButtonBaseBg(bg),
            UiTransform::default(),
            action,
            tooltip,
            Node {
                width: Val::Px(THEME.ui_design.bss_nav_btn_px),
                height: Val::Px(THEME.ui_design.bss_nav_btn_px),
                position_type: PositionType::Relative,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::new(Val::Px(2.0), Val::Px(2.0), Val::Px(2.0), Val::Px(4.0)),
                border_radius: BorderRadius::all(Val::Px(11.0)),
                ..default()
            },
            BackgroundColor(bg),
            BorderColor::all(border),
        ))
        .with_children(|btn| {
            icon_builder(btn);
            if let Some(tab) = badge_tab {
                let show = badge_count > 0;
                btn.spawn((
                    HudNavBadgeContainer(tab),
                    if show { Visibility::Visible } else { Visibility::Hidden },
                    Node {
                        display: if show { Display::Flex } else { Display::None },
                        position_type: PositionType::Absolute,
                        right: Val::Px(-4.0),
                        top: Val::Px(-4.0),
                        min_width: Val::Px(18.0),
                        height: Val::Px(18.0),
                        padding: UiRect::axes(Val::Px(4.0), Val::Px(0.0)),
                        border: UiRect::all(Val::Px(1.5)),
                        border_radius: BorderRadius::all(Val::Px(9.0)),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                    BackgroundColor(UiPalette::BSS_OFF_BADGE),
                    BorderColor::all(Color::WHITE),
                ))
                .with_children(|dot| {
                    dot.spawn((
                        HudLiveText::NavBadge(tab),
                        Text::new(format!("{badge_count}")),
                        TextFont {
                            font_size: FontSize::Px(10.0),
                            ..default()
                        },
                        TextColor(Color::WHITE),
                    ));
                });
            }
        });
}

fn buff_to_ability_kind(id: BuffId) -> Option<AbilityKind> {
    match id {
        BuffId::Haste => Some(AbilityKind::Haste),
        BuffId::Focus => Some(AbilityKind::Focus),
        BuffId::Melody => Some(AbilityKind::Melody),
        BuffId::HoneyMark => Some(AbilityKind::HoneyMark),
        BuffId::PollenMark => Some(AbilityKind::PollenMark),
        BuffId::Inspire => Some(AbilityKind::Inspire),
        BuffId::BlueBoost => Some(AbilityKind::BlueBoost),
        BuffId::RedBoost => Some(AbilityKind::RedBoost),
        BuffId::WhiteBoost => Some(AbilityKind::WhiteBoost),
        _ => None,
    }
}

fn spawn_nav_artwork_or_fallback(
    btn: &mut ChildSpawnerCommands,
    artwork: Option<&UiArtworkCache>,
    icon: UiArtIcon,
    size_px: f32,
    fallback: impl FnOnce(&mut ChildSpawnerCommands),
) {
    if let Some(handle) = artwork.and_then(|a| a.icon(icon)) {
        btn.spawn((
            ImageNode::new(handle),
            Node {
                width: Val::Px(size_px),
                height: Val::Px(size_px),
                ..default()
            },
        ));
    } else {
        fallback(btn);
    }
}

pub fn spawn_hud_overlay(
    root: &mut ChildSpawnerCommands,
    catalog: &GameCatalog,
    save: &GameSaveState,
    snap: Option<&HudSnapshot>,
    ui: &UiState,
    sound_state: &SoundEngineState,
    roblox_ctrl: &RobloxControlsState,
    portraits: Option<&StudioPortraitCache>,
    artwork: Option<&UiArtworkCache>,
) {
    let lang = save.resolved_language();
    let badges = get_tab_badge_counts(catalog, save);
    let honey = snap.map(|s| s.honey).unwrap_or(save.honey);
    let pollen = snap.map(|s| s.pollen).unwrap_or(save.pollen);
    let capacity = snap.map(|s| s.capacity).unwrap_or(200.0).max(1.0);

    // Верхняя область в стиле BSS:
    // Слева: строка баффов (самая верхняя) и чуть ниже ряд белых кнопок вкладок | Центр: крупные плашки Мёд и Пыльца | Справа: зум, звук, пауза + [SHIFT LOCK] [AUTO SWING]
    root.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(10.0),
            right: Val::Px(10.0),
            top: Val::Px(8.0),
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::FlexStart,
            column_gap: Val::Px(10.0),
            ..default()
        },
        ZIndex(65),
    ))
    .with_children(|top_bar| {
        // Левая колонка: самая верхняя строка — активные эффекты/баффы, чуть ниже — ряд белых кнопок меню BSS
        top_bar
            .spawn(Node {
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(6.0),
                ..default()
            })
            .with_children(|left_col| {
                if let Some(s) = snap {
                    if !s.buffs.is_empty() {
                        left_col
                            .spawn(Node {
                                flex_wrap: FlexWrap::Wrap,
                                column_gap: Val::Px(5.0),
                                row_gap: Val::Px(4.0),
                                max_width: Val::Px(430.0),
                                ..default()
                            })
                            .with_children(|buffs_row| {
                                for (b_idx, buff) in s.buffs.iter().take(12).enumerate() {
                                    let col =
                                        parse_theme_color_or(&buff.color, UiPalette::ACCENT_GOLD);
                                    let stack_part = if buff.stacks > 1 {
                                        format!(" x{}", buff.stacks)
                                    } else {
                                        String::new()
                                    };
                                    let chip_txt = match lang {
                                        AppLanguage::Ru => format!(
                                            "{}{} ({:.0}с)",
                                            buff.label,
                                            stack_part,
                                            buff.sec.ceil()
                                        ),
                                        AppLanguage::En => format!(
                                            "{}{} ({:.0}s)",
                                            buff.label,
                                            stack_part,
                                            buff.sec.ceil()
                                        ),
                                    };
                                    let mut tt_lines = Vec::new();
                                    if let Some(ref desc) = buff.short_desc {
                                        tt_lines.push((desc.clone(), UiPalette::TEXT));
                                    }
                                    tt_lines.push((
                                        match lang {
                                            AppLanguage::Ru => format!(
                                                "Стаков: {} | Осталось: {:.0}с",
                                                buff.stacks,
                                                buff.sec.ceil()
                                            ),
                                            AppLanguage::En => format!(
                                                "Stacks: {} | Remaining: {:.0}s",
                                                buff.stacks,
                                                buff.sec.ceil()
                                            ),
                                        },
                                        col,
                                    ));
                                    buffs_row
                                        .spawn((
                                            Hovered::default(),
                                            HudHoverTooltip {
                                                key: format!("buff-{:?}-{b_idx}", buff.id),
                                                title: format!("{}{}", buff.label, stack_part),
                                                title_color: col,
                                                lines: tt_lines,
                                            },
                                            Node {
                                                padding: UiRect::axes(
                                                    Val::Px(THEME.ui_design.space_2),
                                                    Val::Px(3.0),
                                                ),
                                                column_gap: Val::Px(5.0),
                                                border: UiRect::all(Val::Px(1.5)),
                                                border_radius: BorderRadius::all(Val::Px(
                                                    THEME.ui_design.radius_sm,
                                                )),
                                                align_items: AlignItems::Center,
                                                justify_content: JustifyContent::Center,
                                                ..default()
                                            },
                                            BackgroundColor(UiPalette::BSS_HUD_CHIP_BG),
                                            BorderColor::all(col),
                                        ))
                                        .with_children(|chip| {
                                            if let Some(icon_h) = buff_to_ability_kind(buff.id)
                                                .and_then(|ak| artwork.and_then(|a| a.ability(ak)))
                                            {
                                                chip.spawn((
                                                    ImageNode::new(icon_h),
                                                    Node {
                                                        width: Val::Px(16.0),
                                                        height: Val::Px(16.0),
                                                        flex_shrink: 0.0,
                                                        ..default()
                                                    },
                                                ));
                                            } else {
                                                chip.spawn((
                                                    Node {
                                                        width: Val::Px(10.0),
                                                        height: Val::Px(10.0),
                                                        flex_shrink: 0.0,
                                                        border: UiRect::all(Val::Px(1.0)),
                                                        border_radius: BorderRadius::all(Val::Px(3.0)),
                                                        ..default()
                                                    },
                                                    BackgroundColor(col),
                                                    BorderColor::all(Color::srgba(1.0, 1.0, 1.0, 0.72)),
                                                ));
                                            }
                                            chip.spawn((
                                                HudLiveText::BuffChip(b_idx),
                                                Text::new(chip_txt),
                                                TextFont {
                                                    font_size: FontSize::Px(11.0),
                                                    ..default()
                                                },
                                                TextColor(col),
                                            ));
                                        });
                                }
                            });
                    }
                }

                left_col
                    .spawn(Node {
                        column_gap: Val::Px(6.0),
                        row_gap: Val::Px(6.0),
                        flex_wrap: FlexWrap::Wrap,
                        align_items: AlignItems::Center,
                        ..default()
                    })
                    .with_children(|nav| {
                        let nav_icon_sz = (THEME.ui_design.bss_nav_btn_px * 0.74).clamp(24.0, 34.0);
                        // 1. Map / Quests [G]
                        spawn_bss_nav_icon_btn(
                            nav,
                            UiAction::ToggleTab(WorkshopTab::Map),
                            Some(WorkshopTab::Map),
                            ui.active_tab == Some(WorkshopTab::Map),
                            badges.map + badges.new_locations,
                            HudHoverTooltip {
                                key: format!("nav-map-{lang:?}"),
                                title: pick(lang, "Квесты и Карта [G]", "Quests & Map [G]").to_string(),
                                title_color: UiPalette::ACCENT_BLUE,
                                lines: vec![(
                                    pick(lang, "Поля, события и мини-игры", "Fields, events & mini-games")
                                        .to_string(),
                                    UiPalette::TEXT,
                                )],
                            },
                            |btn| {
                                spawn_nav_artwork_or_fallback(
                                    btn,
                                    artwork,
                                    UiArtIcon::NavMap,
                                    nav_icon_sz,
                                    |fb| {
                                        fb.spawn((
                                            Node {
                                                width: Val::Px(26.0),
                                                height: Val::Px(22.0),
                                                border: UiRect::all(Val::Px(2.0)),
                                                border_radius: BorderRadius::all(Val::Px(4.0)),
                                                align_items: AlignItems::Center,
                                                justify_content: JustifyContent::Center,
                                                ..default()
                                            },
                                            BackgroundColor(Color::NONE),
                                            BorderColor::all(UiPalette::BSS_NAV_ICON),
                                        ))
                                        .with_children(|q| {
                                            spawn_label(q, "?", 15.0, UiPalette::BSS_NAV_ICON);
                                        });
                                    },
                                );
                            },
                        );

                        // 3. Bee Index [J]
                        spawn_bss_nav_icon_btn(
                            nav,
                            UiAction::ToggleTab(WorkshopTab::BeeIndex),
                            None,
                            ui.active_tab == Some(WorkshopTab::BeeIndex),
                            0,
                            HudHoverTooltip {
                                key: format!("nav-index-{lang:?}"),
                                title: pick(lang, "Индекс Пчёл [J]", "Bee Index [J]").to_string(),
                                title_color: UiPalette::ACCENT_GOLD,
                                lines: vec![(
                                    pick(lang, "Каталог видов и одарённых бонусов", "All bee species & gifted bonuses")
                                        .to_string(),
                                    UiPalette::TEXT,
                                )],
                            },
                            |btn| {
                                spawn_nav_artwork_or_fallback(
                                    btn,
                                    artwork,
                                    UiArtIcon::NavIndex,
                                    nav_icon_sz,
                                    |fb| {
                                        fb.spawn((
                                            Node {
                                                width: Val::Px(24.0),
                                                height: Val::Px(22.0),
                                                border: UiRect::all(Val::Px(2.0)),
                                                border_radius: BorderRadius::all(Val::Px(5.0)),
                                                flex_direction: FlexDirection::Column,
                                                align_items: AlignItems::Center,
                                                justify_content: JustifyContent::Center,
                                                row_gap: Val::Px(2.0),
                                                ..default()
                                            },
                                            BackgroundColor(Color::NONE),
                                            BorderColor::all(UiPalette::BSS_NAV_ICON),
                                        ))
                                        .with_children(|face| {
                                            face.spawn(Node {
                                                column_gap: Val::Px(5.0),
                                                ..default()
                                            })
                                            .with_children(|eyes| {
                                                for _ in 0..2 {
                                                    eyes.spawn((
                                                        Node {
                                                            width: Val::Px(4.0),
                                                            height: Val::Px(5.0),
                                                            border_radius: BorderRadius::all(Val::Px(2.0)),
                                                            ..default()
                                                        },
                                                        BackgroundColor(UiPalette::BSS_NAV_ICON),
                                                    ));
                                                }
                                            });
                                            face.spawn((
                                                Node {
                                                    width: Val::Px(10.0),
                                                    height: Val::Px(3.0),
                                                    border_radius: BorderRadius::all(Val::Px(2.0)),
                                                    ..default()
                                                },
                                                BackgroundColor(UiPalette::BSS_NAV_ICON),
                                            ));
                                        });
                                    },
                                );
                            },
                        );

                        // 4. Badges / Ranks [K]
                        spawn_bss_nav_icon_btn(
                            nav,
                            UiAction::ToggleTab(WorkshopTab::Ranks),
                            Some(WorkshopTab::Ranks),
                            ui.active_tab == Some(WorkshopTab::Ranks),
                            badges.ranks,
                            HudHoverTooltip {
                                key: format!("nav-ranks-{lang:?}"),
                                title: pick(lang, "Значки и Ранги [K]", "Badges & Ranks [K]").to_string(),
                                title_color: UiPalette::BSS_TIER_GRANDMASTER,
                                lines: vec![(
                                    pick(lang, "Значки полей, мастерство и стикеры", "Field badges, mastery & stickers")
                                        .to_string(),
                                    UiPalette::TEXT,
                                )],
                            },
                            |btn| {
                                spawn_nav_artwork_or_fallback(
                                    btn,
                                    artwork,
                                    UiArtIcon::NavRanks,
                                    nav_icon_sz,
                                    |fb| {
                                        spawn_rank_crest_icon(fb, 24.0, UiPalette::BSS_NAV_ICON, artwork);
                                    },
                                );
                            },
                        );

                        // 4. Shop [B]
                        spawn_bss_nav_icon_btn(
                            nav,
                            UiAction::ToggleTab(WorkshopTab::Shop),
                            Some(WorkshopTab::Shop),
                            ui.active_tab == Some(WorkshopTab::Shop),
                            badges.shop,
                            HudHoverTooltip {
                                key: format!("nav-shop-{lang:?}"),
                                title: pick(lang, "Магазин [B]", "Shop [B]").to_string(),
                                title_color: UiPalette::BSS_TIER_GRANDMASTER,
                                lines: vec![(
                                    pick(lang, "Инструменты, рюкзаки, броня и билеты", "Tools, backpacks, gear & boosts")
                                        .to_string(),
                                    UiPalette::TEXT,
                                )],
                            },
                            |btn| {
                                spawn_nav_artwork_or_fallback(
                                    btn,
                                    artwork,
                                    UiArtIcon::NavShop,
                                    nav_icon_sz,
                                    |fb| {
                                        fb.spawn((
                                            Node {
                                                width: Val::Px(24.0),
                                                height: Val::Px(22.0),
                                                border_radius: BorderRadius::px(6.0, 6.0, 4.0, 4.0),
                                                align_items: AlignItems::Center,
                                                justify_content: JustifyContent::Center,
                                                ..default()
                                            },
                                            BackgroundColor(UiPalette::BSS_NAV_ICON),
                                        ))
                                        .with_children(|bag| {
                                            spawn_label(bag, "$", 14.0, UiPalette::BTN_BUY_TEXT);
                                        });
                                    },
                                );
                            },
                        );

                        // 7. Bag / Inventory [I]
                        spawn_bss_nav_icon_btn(
                            nav,
                            UiAction::ToggleTab(WorkshopTab::Inventory),
                            Some(WorkshopTab::Inventory),
                            ui.active_tab == Some(WorkshopTab::Inventory),
                            badges.inventory,
                            HudHoverTooltip {
                                key: format!("nav-inv-{lang:?}"),
                                title: pick(lang, "Сумка и Предметы [I]", "Inventory & Bag [I]").to_string(),
                                title_color: UiPalette::ACCENT_GOLD,
                                lines: vec![(
                                    pick(lang, "Предметы, ресурсы и ускорения", "Items, resources & boosts")
                                        .to_string(),
                                    UiPalette::TEXT,
                                )],
                            },
                            |btn| {
                                spawn_nav_artwork_or_fallback(
                                    btn,
                                    artwork,
                                    UiArtIcon::NavBag,
                                    nav_icon_sz,
                                    |fb| {
                                        spawn_gear_icon(
                                            fb,
                                            22.0,
                                            GearIconKind::Backpack,
                                            UiPalette::BSS_NAV_ICON,
                                            UiPalette::BSS_PILL_GOLD,
                                            artwork,
                                        );
                                    },
                                );
                            },
                        );
                    });
            });

        // Центральная колонка: две крупные эталонные плашки BSS (Мёд и Пыльца) + поле/ХП без тикетов
        top_bar
            .spawn(Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: Val::Px(6.0),
                min_width: Val::Px(THEME.ui_design.bss_hud_bar_w * 2.0 + 12.0),
                max_width: Val::Px(640.0),
                ..default()
            })
            .with_children(|center| {
                let ratio = (pollen / capacity).clamp(0.0, 1.0) as f32;
                let is_full = snap.is_some_and(|s| s.is_backpack_full);
                let is_converting = snap.is_some_and(|s| s.converting);
                let pollen_col = snap
                    .and_then(|s| s.field_id)
                    .and_then(|fid| catalog.field_by_id.get(&fid))
                    .map(|f| dominant_color_ui(f.dominant_color))
                    .unwrap_or(UiPalette::ACCENT_GOLD);
                let pollen_fill_col = if is_full {
                    THEME.ui.danger_soft
                } else {
                    THEME.ui.hud_pollen_fill
                };

                // Две крупные заполняющиеся прямоугольные плашки: Мёд и Пыльца (без тикетов сверху)
                center
                    .spawn(Node {
                        column_gap: Val::Px(10.0),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        flex_wrap: FlexWrap::Wrap,
                        row_gap: Val::Px(6.0),
                        ..default()
                    })
                    .with_children(|bars_row| {
                        // 1. Плашка Мёд (Honey)
                        let honey_tt = HudHoverTooltip {
                            key: format!("hud-honey-{lang:?}"),
                            title: pick(lang, "Мёд", "Honey").to_string(),
                            title_color: UiPalette::ACCENT_GOLD,
                            lines: vec![
                                (
                                    match lang {
                                        AppLanguage::Ru => {
                                            format!("На счету: {}", format_num_ui(honey, lang))
                                        }
                                        AppLanguage::En => {
                                            format!("Balance: {}", format_num_ui(honey, lang))
                                        }
                                    },
                                    UiPalette::TEXT,
                                ),
                                (
                                    pick(
                                        lang,
                                        "Несите пыльцу к улью [C], чтобы переработать её в мёд.",
                                        "Bring pollen to your hive [C] to convert it into honey.",
                                    )
                                    .to_string(),
                                    UiPalette::TEXT_MUTED,
                                ),
                            ],
                        };
                        bars_row
                            .spawn((
                                Hovered::default(),
                                HudLiveTooltipKind::Honey,
                                honey_tt,
                                Node {
                                    width: Val::Px(THEME.ui_design.bss_hud_bar_w),
                                    height: Val::Px(THEME.ui_design.bss_hud_bar_h),
                                    position_type: PositionType::Relative,
                                    padding: UiRect::axes(Val::Px(10.0), Val::Px(4.0)),
                                    column_gap: Val::Px(8.0),
                                    align_items: AlignItems::Center,
                                    justify_content: JustifyContent::SpaceBetween,
                                    border: UiRect::all(Val::Px(2.0)),
                                    border_radius: BorderRadius::all(Val::Px(6.0)),
                                    overflow: Overflow::clip(),
                                    ..default()
                                },
                                BackgroundColor(THEME.ui.hud_bar_bg),
                                BorderColor::all(THEME.ui.hud_bar_border),
                            ))
                            .with_children(|honey_bar| {
                                honey_bar.spawn((
                                    Node {
                                        position_type: PositionType::Absolute,
                                        left: Val::Px(0.0),
                                        right: Val::Px(0.0),
                                        top: Val::Px(0.0),
                                        bottom: Val::Px(0.0),
                                        ..default()
                                    },
                                    BackgroundColor(THEME.ui.hud_honey_fill),
                                ));
                                honey_bar.spawn((
                                    Node {
                                        position_type: PositionType::Absolute,
                                        left: Val::Px(0.0),
                                        right: Val::Px(0.0),
                                        top: Val::Px(0.0),
                                        height: Val::Px(6.0),
                                        ..default()
                                    },
                                    BackgroundColor(THEME.ui_design.bss_hud_honey_fill_hi),
                                ));
                                if let Some(overlay_h) =
                                    artwork.and_then(|a| a.icon(UiArtIcon::HoneyBarOverlay))
                                {
                                    honey_bar.spawn((
                                        tinted_image_node(
                                            overlay_h,
                                            Color::srgba(1.0, 1.0, 1.0, 0.50),
                                        ),
                                        Node {
                                            position_type: PositionType::Absolute,
                                            left: Val::Px(0.0),
                                            right: Val::Px(0.0),
                                            top: Val::Px(0.0),
                                            bottom: Val::Px(0.0),
                                            ..default()
                                        },
                                    ));
                                }
                                spawn_3d_portrait_or_fallback(
                                    honey_bar,
                                    portraits,
                                    PortraitKey::HoneyPot,
                                    26.0,
                                    UiPalette::BORDER_GOLD,
                                    false,
                                    |fb| spawn_honey_drop_icon(fb, 18.0, artwork),
                                );
                                honey_bar.spawn((
                                    HudLiveText::Honey,
                                    Text::new(format_num_ui(honey, lang)),
                                    TextFont {
                                        font_size: FontSize::Px(THEME.ui_design.font_title),
                                        ..default()
                                    },
                                    TextColor(Color::WHITE),
                                    TextShadow {
                                        offset: Vec2::new(1.5, 1.5),
                                        color: Color::srgba(0.05, 0.03, 0.02, 0.92),
                                    },
                                ));
                            });

                        // 2. Плашка Рюкзак / Пыльца (Pollen / Backpack)
                        let status = if is_converting {
                            let rate = snap.map(|s| s.convert_rate).unwrap_or(0.0);
                            match lang {
                                AppLanguage::Ru => format!(" +{}/с", format_num_ui(rate, lang)),
                                AppLanguage::En => format!(" +{}/s", format_num_ui(rate, lang)),
                            }
                        } else if is_full {
                            pick(lang, " ПОЛН.", " FULL").to_string()
                        } else {
                            String::new()
                        };
                        let pollen_bar_txt = format!(
                            "{} / {}{}",
                            format_num_ui(pollen, lang),
                            format_num_ui(capacity, lang),
                            status
                        );
                        let pollen_pct = (ratio * 100.0).round();
                        let pollen_tt = HudHoverTooltip {
                            key: format!("hud-pollen-{lang:?}"),
                            title: backpack_name(catalog, save.backpack_id, lang).to_string(),
                            title_color: pollen_col,
                            lines: vec![
                                (
                                    match lang {
                                        AppLanguage::Ru => format!(
                                            "Пыльца: {} / {} ({pollen_pct:.0}%)",
                                            format_num_ui(pollen, lang),
                                            format_num_ui(capacity, lang),
                                        ),
                                        AppLanguage::En => format!(
                                            "Pollen: {} / {} ({pollen_pct:.0}%)",
                                            format_num_ui(pollen, lang),
                                            format_num_ui(capacity, lang),
                                        ),
                                    },
                                    UiPalette::TEXT,
                                ),
                                (
                                    pick(
                                        lang,
                                        "Штрихи показывают 25% / 50% / 75% заполнения рюкзака.",
                                        "Ticks mark 25% / 50% / 75% backpack fill.",
                                    )
                                    .to_string(),
                                    UiPalette::TEXT_MUTED,
                                ),
                            ],
                        };

                        bars_row
                            .spawn((
                                Hovered::default(),
                                HudLiveTooltipKind::Pollen,
                                pollen_tt,
                                HudPollenBarBorder,
                                Node {
                                    width: Val::Px(THEME.ui_design.bss_hud_bar_w),
                                    height: Val::Px(THEME.ui_design.bss_hud_bar_h),
                                    position_type: PositionType::Relative,
                                    padding: UiRect::axes(Val::Px(10.0), Val::Px(4.0)),
                                    column_gap: Val::Px(8.0),
                                    align_items: AlignItems::Center,
                                    justify_content: JustifyContent::SpaceBetween,
                                    border: UiRect::all(Val::Px(2.0)),
                                    border_radius: BorderRadius::all(Val::Px(6.0)),
                                    overflow: Overflow::clip(),
                                    ..default()
                                },
                                BackgroundColor(THEME.ui.hud_pollen_track),
                                BorderColor::all(if is_full {
                                    UiPalette::BORDER_RED
                                } else {
                                    THEME.ui.hud_bar_border
                                }),
                            ))
                            .with_children(|pollen_bar| {
                                pollen_bar.spawn((
                                    HudLiveFill::Pollen,
                                    Node {
                                        position_type: PositionType::Absolute,
                                        left: Val::Px(0.0),
                                        top: Val::Px(0.0),
                                        bottom: Val::Px(0.0),
                                        width: Val::Percent(ratio * 100.0),
                                        ..default()
                                    },
                                    BackgroundColor(pollen_fill_col),
                                ));
                                // Глянцевый верхний блик полосы пыльцы
                                pollen_bar.spawn((
                                    Node {
                                        position_type: PositionType::Absolute,
                                        left: Val::Px(0.0),
                                        right: Val::Px(0.0),
                                        top: Val::Px(0.0),
                                        height: Val::Px(5.0),
                                        ..default()
                                    },
                                    BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.14)),
                                ));
                                // Отсечки 25% / 50% / 75% заполнения рюкзака
                                for tick_pct in [25.0_f32, 50.0, 75.0] {
                                    pollen_bar.spawn((
                                        Node {
                                            position_type: PositionType::Absolute,
                                            left: Val::Percent(tick_pct),
                                            top: Val::Px(2.0),
                                            bottom: Val::Px(2.0),
                                            width: Val::Px(1.5),
                                            ..default()
                                        },
                                        BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.24)),
                                    ));
                                }
                                if let Some(overlay_h) =
                                    artwork.and_then(|a| a.icon(UiArtIcon::PollenBarOverlay))
                                {
                                    pollen_bar.spawn((
                                        tinted_image_node(
                                            overlay_h,
                                            Color::srgba(1.0, 1.0, 1.0, 0.44),
                                        ),
                                        Node {
                                            position_type: PositionType::Absolute,
                                            left: Val::Px(0.0),
                                            right: Val::Px(0.0),
                                            top: Val::Px(0.0),
                                            bottom: Val::Px(0.0),
                                            ..default()
                                        },
                                    ));
                                }
                                spawn_3d_portrait_or_fallback(
                                    pollen_bar,
                                    portraits,
                                    PortraitKey::Backpack(save.backpack_id),
                                    24.0,
                                    pollen_col,
                                    is_full,
                                    |fb| spawn_pollen_flower_icon(fb, 16.0, pollen_col, artwork),
                                );
                                pollen_bar.spawn((
                                    HudLiveText::Pollen,
                                    Text::new(pollen_bar_txt),
                                    TextFont {
                                        font_size: FontSize::Px(THEME.ui_design.font_subtitle),
                                        ..default()
                                    },
                                    TextColor(Color::WHITE),
                                    TextShadow {
                                        offset: Vec2::new(1.5, 1.5),
                                        color: Color::srgba(0.05, 0.03, 0.02, 0.92),
                                    },
                                ));
                            });
                    });

                // Компактная полоска текущего поля и HP под двумя большими плашками
                if let Some(s) = snap {
                    let hp_ratio =
                        (s.player_hp / s.player_max_hp.max(1.0)).clamp(0.0, 1.0) as f32;
                    let hp_col = if hp_ratio < 0.35 {
                        UiPalette::ACCENT_RED
                    } else {
                        UiPalette::BSS_TIER_GRANDMASTER
                    };
                    center
                        .spawn((
                            Node {
                                padding: UiRect::axes(Val::Px(10.0), Val::Px(3.0)),
                                column_gap: Val::Px(10.0),
                                align_items: AlignItems::Center,
                                border: UiRect::all(Val::Px(1.0)),
                                border_radius: BorderRadius::all(Val::Px(6.0)),
                                ..default()
                            },
                            BackgroundColor(UiPalette::BSS_HUD_CHIP_BG),
                            BorderColor::all(Color::srgba(1.0, 1.0, 1.0, 0.18)),
                        ))
                        .with_children(|sub| {
                            let field_col = s
                                .field_id
                                .and_then(|fid| catalog.field_by_id.get(&fid))
                                .map(|f| dominant_color_ui(f.dominant_color))
                                .unwrap_or(UiPalette::ACCENT_GOLD);
                            let in_field = s.field_id.is_some();
                            sub.spawn((
                                HudFieldChip,
                                if in_field { Visibility::Visible } else { Visibility::Hidden },
                                Node {
                                    display: if in_field { Display::Flex } else { Display::None },
                                    column_gap: Val::Px(4.0),
                                    align_items: AlignItems::Center,
                                    ..default()
                                },
                            ))
                            .with_children(|fl| {
                                spawn_pollen_flower_icon(fl, 12.0, field_col, artwork);
                                fl.spawn((
                                    HudLiveText::FieldLabel,
                                    Text::new(s.field_color_label.clone()),
                                    TextFont {
                                        font_size: FontSize::Px(THEME.ui_design.font_xs),
                                        ..default()
                                    },
                                    TextColor(field_col),
                                ));
                            });
                            sub.spawn((
                                Node {
                                    width: Val::Px(96.0),
                                    height: Val::Px(5.0),
                                    border: UiRect::all(Val::Px(1.5)),
                                    border_radius: BorderRadius::all(Val::Px(2.5)),
                                    overflow: Overflow::clip(),
                                    ..default()
                                },
                                BackgroundColor(UiPalette::PANEL_HEADER),
                                BorderColor::all(UiPalette::BORDER_WOOD),
                            ))
                            .with_children(|hp_track| {
                                hp_track.spawn((
                                    HudLiveFill::PlayerHp,
                                    Node {
                                        width: Val::Percent(hp_ratio * 100.0),
                                        height: Val::Percent(100.0),
                                        border_radius: BorderRadius::all(Val::Px(2.5)),
                                        ..default()
                                    },
                                    BackgroundColor(hp_col),
                                ));
                            });
                            sub.spawn((
                                HudLiveText::PlayerHp,
                                Text::new(match lang {
                                    AppLanguage::Ru => format!(
                                        "ХП {:.0}/{:.0}",
                                        s.player_hp.max(0.0),
                                        s.player_max_hp.max(1.0)
                                    ),
                                    AppLanguage::En => format!(
                                        "HP {:.0}/{:.0}",
                                        s.player_hp.max(0.0),
                                        s.player_max_hp.max(1.0)
                                    ),
                                }),
                                TextFont {
                                    font_size: FontSize::Px(THEME.ui_design.font_xs),
                                    ..default()
                                },
                                TextColor(hp_col),
                            ));
                        });
                }

                if let Some(ref toast) = ui.banner_toast {
                    if !toast.text.trim().is_empty() {
                        center
                            .spawn((
                                Node {
                                    min_width: Val::Px(240.0),
                                    max_width: Val::Px(560.0),
                                    padding: UiRect::axes(Val::Px(16.0), Val::Px(8.0)),
                                    flex_direction: FlexDirection::Column,
                                    align_items: AlignItems::Center,
                                    row_gap: Val::Px(2.0),
                                    border: UiRect::all(Val::Px(1.5)),
                                    border_radius: BorderRadius::all(Val::Px(8.0)),
                                    ..default()
                                },
                                BackgroundColor(UiPalette::BSS_TOOLTIP_BG),
                                BorderColor::all(toast.color),
                            ))
                            .with_children(|b| {
                                b.spawn((
                                    Text::new(toast.text.clone()),
                                    TextFont {
                                        font_size: FontSize::Px(THEME.ui_design.font_body),
                                        ..default()
                                    },
                                    TextColor(toast.color),
                                    TextLayout::new(Justify::Center, LineBreak::WordBoundary),
                                ));
                                if let Some(ref sub) = toast.subtext {
                                    if !sub.trim().is_empty() {
                                        b.spawn((
                                            Text::new(sub.clone()),
                                            TextFont {
                                                font_size: FontSize::Px(THEME.ui_design.font_xs),
                                                ..default()
                                            },
                                            TextColor(UiPalette::TEXT_MUTED),
                                            TextLayout::new(Justify::Center, LineBreak::WordBoundary),
                                        ));
                                    }
                                }
                            });
                    }
                }

                if let Some(s) = snap {
                    if let Some(ref boss) = s.boss_bar {
                        let col = parse_theme_color_or(&boss.color, UiPalette::ACCENT_RED);
                        center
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
                                BackgroundColor(UiPalette::BSS_TOOLTIP_BG),
                                BorderColor::all(col),
                            ))
                            .with_children(|b| {
                                let rogue = if boss.is_rogue == Some(true) {
                                    pick(lang, " [БРОД.]", " [ROGUE]")
                                } else {
                                    ""
                                };
                                b.spawn(Node {
                                    width: Val::Percent(100.0),
                                    column_gap: Val::Px(7.0),
                                    row_gap: Val::Px(2.0),
                                    flex_wrap: FlexWrap::Wrap,
                                    align_items: AlignItems::Center,
                                    ..default()
                                })
                                .with_children(|hdr| {
                                    spawn_rank_crest_icon(hdr, 18.0, col, artwork);
                                    spawn_label(
                                        hdr,
                                        match lang {
                                            AppLanguage::Ru => format!(
                                                "{} · Ур.{} (Ф.{}){}",
                                                boss.name, boss.level, boss.phase, rogue
                                            ),
                                            AppLanguage::En => format!(
                                                "{} · Lv.{} (Ph.{}){}",
                                                boss.name, boss.level, boss.phase, rogue
                                            ),
                                        },
                                        12.5,
                                        Color::WHITE,
                                    );
                                });
                                let boss_ratio = (boss.hp / boss.max_hp.max(1.0)).clamp(0.0, 1.0) as f32;
                                let boss_hp_txt = format!(
                                    "{} / {}",
                                    format_num_ui(boss.hp.max(0.0), lang),
                                    format_num_ui(boss.max_hp.max(1.0), lang)
                                );
                                b.spawn((
                                    Node {
                                        width: Val::Percent(100.0),
                                        min_height: Val::Px(18.0),
                                        position_type: PositionType::Relative,
                                        padding: UiRect::axes(Val::Px(8.0), Val::Px(3.0)),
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
                                        HudLiveFill::BossHp,
                                        Node {
                                            position_type: PositionType::Absolute,
                                            left: Val::Px(0.0),
                                            top: Val::Px(0.0),
                                            bottom: Val::Px(0.0),
                                            width: Val::Percent(boss_ratio * 100.0),
                                            ..default()
                                        },
                                        BackgroundColor(UiPalette::BSS_BAR_FILL),
                                    ));
                                    bar.spawn((
                                        HudLiveText::BossHp,
                                        Text::new(boss_hp_txt),
                                        TextFont {
                                            font_size: FontSize::Px(11.0),
                                            ..default()
                                        },
                                        TextColor(UiPalette::TEXT),
                                        TextShadow {
                                            offset: Vec2::new(1.0, 1.0),
                                            color: Color::srgba(0.04, 0.06, 0.10, 0.88),
                                        },
                                    ));
                                });
                            });
                    }
                }
            });

        // Правый верхний угол: Zoom -/+, Звук + интерактивные статусы Shift Lock / Auto Swing
        top_bar
            .spawn(Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::FlexEnd,
                row_gap: Val::Px(6.0),
                ..default()
            })
            .with_children(|right_col| {
                right_col
                    .spawn(Node {
                        column_gap: Val::Px(6.0),
                        align_items: AlignItems::Center,
                        ..default()
                    })
                    .with_children(|right| {
                        let zoom = snap.map(|s| s.zoom_scale).unwrap_or(1.0);
                        spawn_hud_tooltip_button(
                            right,
                            UiAction::ZoomAdjust(-0.15),
                            "Z-",
                            BtnVariant::BssLight,
                            12.0,
                            8.0,
                            5.0,
                            HudHoverTooltip {
                                key: format!("zoom-out-{lang:?}"),
                                title: pick(lang, "Отдалить камеру [Z-]", "Zoom Out [Z-]").to_string(),
                                title_color: UiPalette::ACCENT_BLUE,
                                lines: vec![(
                                    pick(lang, "Уменьшить масштаб камеры (колесо мыши или -).", "Zoom out camera (scroll or -).").to_string(),
                                    UiPalette::TEXT,
                                )],
                            },
                        );
                        right
                            .spawn((
                                Hovered::default(),
                                HudHoverTooltip {
                                    key: format!("zoom-pct-{lang:?}"),
                                    title: pick(lang, "Масштаб камеры", "Camera Zoom").to_string(),
                                    title_color: UiPalette::ACCENT_GOLD,
                                    lines: vec![(
                                        pick(lang, "Текущее приближение камеры.", "Current camera zoom level.").to_string(),
                                        UiPalette::TEXT,
                                    )],
                                },
                                Node {
                                    padding: UiRect::axes(Val::Px(THEME.ui_design.space_2), Val::Px(3.0)),
                                    border: UiRect::all(Val::Px(1.5)),
                                    border_radius: BorderRadius::all(Val::Px(THEME.ui_design.radius_sm)),
                                    align_items: AlignItems::Center,
                                    justify_content: JustifyContent::Center,
                                    ..default()
                                },
                                BackgroundColor(UiPalette::BSS_HUD_CHIP_BG),
                                BorderColor::all(Color::srgba(1.0, 1.0, 1.0, 0.25)),
                            ))
                            .with_children(|z| {
                                z.spawn((
                                    HudLiveText::Zoom,
                                    Text::new(format!("{:.0}%", zoom * 100.0)),
                                    TextFont {
                                        font_size: FontSize::Px(11.5),
                                        ..default()
                                    },
                                    TextColor(Color::WHITE),
                                ));
                            });
                        spawn_hud_tooltip_button(
                            right,
                            UiAction::ZoomAdjust(0.15),
                            "Z+",
                            BtnVariant::BssLight,
                            12.0,
                            8.0,
                            5.0,
                            HudHoverTooltip {
                                key: format!("zoom-in-{lang:?}"),
                                title: pick(lang, "Приблизить камеру [Z+]", "Zoom In [Z+]").to_string(),
                                title_color: UiPalette::ACCENT_BLUE,
                                lines: vec![(
                                    pick(lang, "Приблизить камеру (колесо мыши или +).", "Zoom in camera (scroll or +).").to_string(),
                                    UiPalette::TEXT,
                                )],
                            },
                        );
                        spawn_hud_tooltip_button(
                            right,
                            UiAction::ToggleMute,
                            if sound_state.is_muted() {
                                pick(lang, "Звук: ВЫКЛ", "Sound: OFF")
                            } else {
                                pick(lang, "Звук: ВКЛ", "Sound: ON")
                            },
                            if sound_state.is_muted() {
                                BtnVariant::Danger
                            } else {
                                BtnVariant::BssLight
                            },
                            12.0,
                            9.0,
                            5.0,
                            HudHoverTooltip {
                                key: format!("hud-sound-{lang:?}"),
                                title: pick(lang, "Звуковые эффекты", "Audio & SFX").to_string(),
                                title_color: UiPalette::ACCENT_GOLD,
                                lines: vec![(
                                    pick(lang, "Включить или выключить все звуки игры.", "Toggle all game audio & SFX.").to_string(),
                                    UiPalette::TEXT,
                                )],
                            },
                        );
                    });

                right_col
                    .spawn(Node {
                        column_gap: Val::Px(6.0),
                        align_items: AlignItems::Center,
                        flex_wrap: FlexWrap::Wrap,
                        ..default()
                    })
                    .with_children(|toggles| {
                        spawn_hud_tooltip_button(
                            toggles,
                            UiAction::ToggleShiftLock,
                            if roblox_ctrl.shift_lock {
                                pick(lang, "SHIFT LOCK: ВКЛ", "SHIFT LOCK: ON")
                            } else {
                                pick(lang, "SHIFT LOCK: ВЫКЛ", "SHIFT LOCK: OFF")
                            },
                            if roblox_ctrl.shift_lock {
                                BtnVariant::BssMint
                            } else {
                                BtnVariant::Ghost
                            },
                            11.0,
                            9.0,
                            4.0,
                            HudHoverTooltip {
                                key: format!("hud-shiftlock-{lang:?}"),
                                title: pick(lang, "Фиксация камеры [Shift]", "Shift Lock [Shift]").to_string(),
                                title_color: UiPalette::ACCENT_TEAL,
                                lines: vec![(
                                    pick(lang, "Привязывает поворот пчеловода к направлению взгляда камеры.", "Locks player facing direction to camera look vector.").to_string(),
                                    UiPalette::TEXT,
                                )],
                            },
                        );
                        spawn_hud_tooltip_button(
                            toggles,
                            UiAction::ToggleAutoSwing,
                            if roblox_ctrl.auto_swing {
                                pick(lang, "AUTO SWING [T]: ВКЛ", "AUTO SWING [T]: ON")
                            } else {
                                pick(lang, "AUTO SWING [T]: ВЫКЛ", "AUTO SWING [T]: OFF")
                            },
                            if roblox_ctrl.auto_swing {
                                BtnVariant::BssBuyGold
                            } else {
                                BtnVariant::Ghost
                            },
                            11.0,
                            9.0,
                            4.0,
                            HudHoverTooltip {
                                key: format!("hud-autoswing-{lang:?}"),
                                title: pick(lang, "Авто-сбор [T]", "Auto Swing [T]").to_string(),
                                title_color: UiPalette::ACCENT_GOLD,
                                lines: vec![(
                                    pick(lang, "Автоматически взмахивает инструментом на поле.", "Automatically swings your equipped tool continuously.").to_string(),
                                    UiPalette::TEXT,
                                )],
                            },
                        );
                    });
            });
    });

    // Нижняя панель: контекстные действия + 10-слотовый хотбар (1..0)

    root.spawn(Node {
        position_type: PositionType::Absolute,
        left: Val::Px(12.0),
        right: Val::Px(12.0),
        bottom: Val::Px(12.0),
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        row_gap: Val::Px(8.0),
        ..default()
    })
    .with_children(|bottom| {
        // Контекстные кнопки рядом со станциями / ульем (всегда в дереве, переключаются через Visibility/Display)
        {
            let show_hive = snap.is_some_and(|s| s.in_hive_zone);
            let show_convert = snap.is_some_and(|s| s.in_hive_zone && s.pollen > 0.5 && !s.converting);
            let show_blender = snap.is_some_and(|s| s.near_blender == Some(true));
            let show_robo = snap.is_some_and(|s| s.near_robo_station == Some(true));
            let any_ctx = show_hive || show_convert || show_blender || show_robo;

            let spawn_ctx_btn = |parent: &mut ChildSpawnerCommands,
                                 kind: HudCtxBtn,
                                 visible: bool,
                                 action: UiAction,
                                 label: &str,
                                 variant: BtnVariant| {
                let (bg, border, fg) = variant.colors();
                parent
                    .spawn((
                        UiButton,
                        Hovered::default(),
                        ButtonBaseBg(bg),
                        UiTransform::default(),
                        action,
                        kind,
                        if visible { Visibility::Visible } else { Visibility::Hidden },
                        Node {
                            display: if visible { Display::Flex } else { Display::None },
                            padding: UiRect::axes(Val::Px(12.0), Val::Px(7.0)),
                            border: UiRect::new(Val::Px(2.0), Val::Px(2.0), Val::Px(2.0), Val::Px(4.0)),
                            border_radius: BorderRadius::all(Val::Px(THEME.ui_design.radius_md)),
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            ..default()
                        },
                        BackgroundColor(bg),
                        BorderColor::all(border),
                    ))
                    .with_children(|btn| {
                        btn.spawn((
                            Text::new(label),
                            TextFont {
                                font_size: FontSize::Px(13.0),
                                ..default()
                            },
                            TextColor(fg),
                        ));
                    });
            };

            bottom
                .spawn((
                    HudCtxRow,
                    if any_ctx { Visibility::Visible } else { Visibility::Hidden },
                    Node {
                        display: if any_ctx { Display::Flex } else { Display::None },
                        column_gap: Val::Px(8.0),
                        row_gap: Val::Px(6.0),
                        flex_wrap: FlexWrap::Wrap,
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                ))
                .with_children(|ctx_row| {
                    spawn_ctx_btn(
                        ctx_row,
                        HudCtxBtn::Hive,
                        show_hive,
                        UiAction::ToggleTab(WorkshopTab::Swarm),
                        pick(
                            lang,
                            "[H] Улей, яйца и лакомства",
                            "[H] Hive, Eggs & Treats",
                        ),
                        if ui.active_tab == Some(WorkshopTab::Swarm) {
                            BtnVariant::BssMint
                        } else {
                            BtnVariant::BssBuyGold
                        },
                    );
                    spawn_ctx_btn(
                        ctx_row,
                        HudCtxBtn::Convert,
                        show_convert,
                        UiAction::ConvertPollen,
                        pick(
                            lang,
                            "[C] Переработать пыльцу в мёд",
                            "[C] Convert Pollen to Honey",
                        ),
                        BtnVariant::Buy,
                    );
                    spawn_ctx_btn(
                        ctx_row,
                        HudCtxBtn::Blender,
                        show_blender,
                        UiAction::OpenBlenderModal,
                        pick(lang, "[E] Открыть Блендер", "[E] Open Blender"),
                        BtnVariant::Info,
                    );
                    spawn_ctx_btn(
                        ctx_row,
                        HudCtxBtn::Robo,
                        show_robo,
                        UiAction::OpenRoboTerminalModal,
                        pick(lang, "[E] Робо-Терминал", "[E] Robo Terminal"),
                        BtnVariant::Info,
                    );
                });
        }

        // 10-слотовый хотбар: крупные слоты с клавишей сверху, названием и количеством
        if let Some(s) = snap {
            bottom
                .spawn((
                    Node {
                        padding: UiRect::all(Val::Px(THEME.ui_design.space_2)),
                        column_gap: Val::Px(6.0),
                        row_gap: Val::Px(6.0),
                        flex_wrap: FlexWrap::Wrap,
                        justify_content: JustifyContent::Center,
                        border: UiRect::new(Val::Px(2.0), Val::Px(2.0), Val::Px(2.0), Val::Px(4.0)),
                        border_radius: BorderRadius::all(Val::Px(THEME.ui_design.radius_lg)),
                        ..default()
                    },
                    BackgroundColor(UiPalette::HUD_GLASS),
                    BorderColor::all(UiPalette::BORDER_WOOD),
                ))
                .with_children(|bar| {
                    for (idx, &slot_item) in s.hotbar_slots.iter().enumerate().take(10) {
                        let key_num = if idx == 9 { 0 } else { idx + 1 };
                        let count = s.hotbar_counts.get(&slot_item).copied().unwrap_or(0);
                        let is_sprinkler =
                            slot_item == HotbarAssignableId::Sprinkler;
                        let short = hotbar_short_label(catalog, slot_item, lang);
                        let count_str = if is_sprinkler {
                            format!("{}/{}", s.placed_sprinklers_count, s.max_sprinklers)
                        } else {
                            format!("x{count}")
                        };
                        let enabled = if is_sprinkler {
                            s.sprinkler_id.is_some()
                        } else {
                            count > 0
                        };
                        let (slot_bg, slot_border, name_col, count_col) = if enabled {
                            (
                                UiPalette::CARD_BG,
                                UiPalette::BORDER_GOLD,
                                UiPalette::TEXT,
                                UiPalette::ACCENT_GOLD,
                            )
                        } else {
                            (
                                UiPalette::BTN_DISABLED_BG,
                                UiPalette::BTN_DISABLED_BORDER,
                                UiPalette::BTN_DISABLED_TEXT,
                                UiPalette::BTN_DISABLED_TEXT,
                            )
                        };
                        let slot_tooltip = if is_sprinkler {
                            if let Some(sp) = s.sprinkler_id.and_then(|id| catalog.sprinkler_by_id.get(&id)) {
                                HudHoverTooltip {
                                    key: format!("hb-sp-{idx}-{lang:?}"),
                                    title: format!("[{key_num}] {}", sprinkler_name(catalog, sp.id, lang)),
                                    title_color: UiPalette::ACCENT_BLUE,
                                    lines: vec![
                                        (sprinkler_description(catalog, sp.id, lang).to_string(), UiPalette::TEXT),
                                        (
                                            match lang {
                                                AppLanguage::Ru => format!("Установлено: {}/{} | Нажмите [{key_num}]", s.placed_sprinklers_count, s.max_sprinklers),
                                                AppLanguage::En => format!("Placed: {}/{} | Press [{key_num}]", s.placed_sprinklers_count, s.max_sprinklers),
                                            },
                                            UiPalette::ACCENT_GOLD,
                                        ),
                                    ],
                                }
                            } else {
                                HudHoverTooltip {
                                    key: format!("hb-sp-none-{idx}-{lang:?}"),
                                    title: format!("[{key_num}] {short}"),
                                    title_color: UiPalette::TEXT_MUTED,
                                    lines: vec![(
                                        pick(lang, "Купите спринклер в магазине [B].", "Buy a sprinkler in the Shop [B].").to_string(),
                                        UiPalette::TEXT_MUTED,
                                    )],
                                }
                            }
                        } else if let Some(iid) = hotbar_assignable_to_item_id(slot_item) {
                            let item_col = catalog
                                .equipment
                                .unified_item_defs
                                .get(&iid)
                                .map(|d| parse_theme_color_or(&d.color, UiPalette::ACCENT_GOLD))
                                .unwrap_or(UiPalette::ACCENT_GOLD);
                            HudHoverTooltip {
                                key: format!("hb-item-{idx}-{iid:?}-{lang:?}"),
                                title: format!("[{key_num}] {}", item_name(catalog, iid, lang)),
                                title_color: item_col,
                                lines: vec![
                                    (item_description(catalog, iid, lang).to_string(), UiPalette::TEXT),
                                    (
                                        match lang {
                                            AppLanguage::Ru => format!("В сумке: x{count} | Нажмите [{key_num}] для активации"),
                                            AppLanguage::En => format!("Owned: x{count} | Press [{key_num}] to activate"),
                                        },
                                        if count > 0 { UiPalette::ACCENT_GOLD } else { UiPalette::TEXT_MUTED },
                                    ),
                                ],
                            }
                        } else {
                            HudHoverTooltip {
                                key: format!("hb-slot-{idx}-{lang:?}"),
                                title: format!("[{key_num}] {short}"),
                                title_color: UiPalette::TEXT,
                                lines: vec![],
                            }
                        };
                        bar.spawn((
                            UiButton,
                            Hovered::default(),
                            ButtonBaseBg(slot_bg),
                            UiTransform::default(),
                            UiAction::UseHotbarSlot(idx + 1),
                            HudHotbarSlotNode(idx),
                            slot_tooltip,
                            Node {
                                min_width: Val::Px(82.0),
                                min_height: Val::Px(58.0),
                                padding: UiRect::axes(Val::Px(8.0), Val::Px(6.0)),
                                flex_direction: FlexDirection::Column,
                                justify_content: JustifyContent::SpaceBetween,
                                row_gap: Val::Px(4.0),
                                border: UiRect::new(
                                    Val::Px(2.0),
                                    Val::Px(2.0),
                                    Val::Px(2.0),
                                    Val::Px(4.0),
                                ),
                                border_radius: BorderRadius::all(Val::Px(THEME.ui_design.radius_md)),
                                ..default()
                            },
                            BackgroundColor(slot_bg),
                            BorderColor::all(slot_border),
                        ))
                        .with_children(|slot_node| {
                            slot_node
                                .spawn(Node {
                                    width: Val::Percent(100.0),
                                    justify_content: JustifyContent::SpaceBetween,
                                    align_items: AlignItems::Center,
                                    column_gap: Val::Px(6.0),
                                    ..default()
                                })
                                .with_children(|top_row| {
                                    top_row
                                        .spawn((
                                            Node {
                                                min_width: Val::Px(20.0),
                                                height: Val::Px(19.0),
                                                flex_shrink: 0.0,
                                                align_items: AlignItems::Center,
                                                justify_content: JustifyContent::Center,
                                                padding: UiRect::axes(Val::Px(5.0), Val::Px(1.0)),
                                                border: UiRect::all(Val::Px(1.0)),
                                                border_radius: BorderRadius::all(Val::Px(4.0)),
                                                ..default()
                                            },
                                            BackgroundColor(UiPalette::PANEL_HEADER),
                                            BorderColor::all(UiPalette::BORDER_GOLD.with_alpha(0.65)),
                                        ))
                                        .with_children(|kc| {
                                            kc.spawn((
                                                Text::new(format!("{key_num}")),
                                                TextFont {
                                                    font_size: FontSize::Px(THEME.ui_design.font_xs),
                                                    ..default()
                                                },
                                                TextColor(UiPalette::ACCENT_GOLD),
                                                TextLayout::new_with_justify(Justify::Center),
                                            ));
                                        });
                                    top_row.spawn((
                                        HudLiveText::HotbarCount(idx),
                                        Text::new(count_str),
                                        TextFont {
                                            font_size: FontSize::Px(THEME.ui_design.font_sm),
                                            ..default()
                                        },
                                        TextColor(count_col),
                                        TextShadow {
                                            offset: Vec2::new(1.5, 1.5),
                                            color: Color::srgba(0.05, 0.03, 0.02, 0.92),
                                        },
                                    ));
                                });
                            slot_node
                                .spawn(Node {
                                    column_gap: Val::Px(5.0),
                                    align_items: AlignItems::Center,
                                    ..default()
                                })
                                .with_children(|lbl_row| {
                                    if is_sprinkler {
                                        let sp_col = s
                                            .sprinkler_id
                                            .and_then(|id| catalog.sprinkler_by_id.get(&id))
                                            .map(|sp| parse_theme_color_or(&sp.accent_color, UiPalette::ACCENT_BLUE))
                                            .unwrap_or(UiPalette::ACCENT_BLUE);
                                        if let Some(sp_id) = s.sprinkler_id {
                                            spawn_3d_portrait_or_fallback(
                                                lbl_row,
                                                portraits,
                                                PortraitKey::Sprinkler(sp_id),
                                                22.0,
                                                sp_col,
                                                false,
                                                |fb| {
                                                    spawn_gear_icon(
                                                        fb,
                                                        14.0,
                                                        GearIconKind::Sprinkler,
                                                        sp_col,
                                                        UiPalette::TEXT,
                                                        artwork,
                                                    );
                                                },
                                            );
                                        } else {
                                            spawn_gear_icon(
                                                lbl_row,
                                                16.0,
                                                GearIconKind::Sprinkler,
                                                sp_col,
                                                UiPalette::TEXT,
                                                artwork,
                                            );
                                        }
                                    } else if let Some(iid) = hotbar_assignable_to_item_id(slot_item) {
                                        let item_col = catalog
                                            .equipment
                                            .unified_item_defs
                                            .get(&iid)
                                            .map(|d| parse_theme_color_or(&d.color, UiPalette::ACCENT_GOLD))
                                            .unwrap_or(UiPalette::ACCENT_GOLD);
                                        spawn_3d_portrait_or_fallback(
                                            lbl_row,
                                            portraits,
                                            PortraitKey::Item(iid),
                                            22.0,
                                            item_col,
                                            false,
                                            |fb| spawn_resource_pip_icon(fb, 14.0, iid, item_col, artwork),
                                        );
                                    }
                                    spawn_label(lbl_row, short, THEME.ui_design.font_sm, name_col);
                                });
                        });
                    }
                });
        }
    });

    // Компактная правая панель активных испытаний/событий (Робо-Челлендж, Муравьи, Палочник, Росток)
    if ui.active_tab.is_none() && !ui.is_modal_open() {
        if let Some(s) = snap {
            let has_robo = s.robo_challenge.as_ref().is_some_and(|r| r.active);
            let has_ant = s.ant_challenge.as_ref().is_some_and(|a| a.active);
            let has_sb = s.stick_bug_challenge.as_ref().is_some_and(|b| b.active);
            let has_sprout = s.active_sprout.is_some();

            if has_robo || has_ant || has_sb || has_sprout {
                root.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        right: Val::Px(12.0),
                        top: Val::Px(THEME.ui_design.bss_right_panel_top_px),
                        width: Val::Px(296.0),
                        max_width: Val::Percent(36.0),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(8.0),
                        ..default()
                    },
                    ZIndex(30),
                ))
                .with_children(|right_col| {
                    if let Some(ref robo) = s.robo_challenge {
                        if robo.active {
                            let cogs = s.cogs.unwrap_or(0);
                            let obj_met = robo.pollen_collected >= robo.target_pollen
                                && robo.mobs_defeated >= robo.target_mobs;
                            right_col
                                .spawn((
                                    Node {
                                        width: Val::Percent(100.0),
                                        padding: UiRect::all(Val::Px(10.0)),
                                        flex_direction: FlexDirection::Column,
                                        row_gap: Val::Px(6.0),
                                        border: UiRect::new(
                                            Val::Px(2.0),
                                            Val::Px(2.0),
                                            Val::Px(2.0),
                                            Val::Px(4.0),
                                        ),
                                        border_radius: BorderRadius::all(Val::Px(THEME.ui_design.radius_md)),
                                        ..default()
                                    },
                                    BackgroundColor(UiPalette::HUD_GLASS),
                                    BorderColor::all(if obj_met || robo.phase == RoboRunPhase::UpgradeChoice {
                                        UiPalette::BORDER_GREEN
                                    } else {
                                        UiPalette::BORDER_BLUE
                                    }),
                                ))
                                .with_children(|card| {
                                    card.spawn(Node {
                                        width: Val::Percent(100.0),
                                        justify_content: JustifyContent::SpaceBetween,
                                        align_items: AlignItems::Center,
                                        ..default()
                                    })
                                    .with_children(|hdr| {
                                        hdr.spawn(Node {
                                            column_gap: Val::Px(6.0),
                                            align_items: AlignItems::Center,
                                            ..default()
                                        })
                                        .with_children(|t| {
                                            spawn_resource_pip_icon(t, 15.0, ItemId::GlitchedDrive, UiPalette::ACCENT_BLUE, artwork);
                                            spawn_label(
                                                t,
                                                match lang {
                                                    AppLanguage::Ru => {
                                                        format!("РОБО РАУНД {}/25", robo.round)
                                                    }
                                                    AppLanguage::En => {
                                                        format!("ROBO ROUND {}/25", robo.round)
                                                    }
                                                },
                                                THEME.ui_design.font_sm,
                                                UiPalette::ACCENT_BLUE,
                                            );
                                        });
                                        hdr.spawn((
                                            Node {
                                                padding: UiRect::axes(Val::Px(7.0), Val::Px(2.0)),
                                                border: UiRect::all(Val::Px(1.5)),
                                                border_radius: BorderRadius::all(Val::Px(THEME.ui_design.radius_sm)),
                                                align_items: AlignItems::Center,
                                                justify_content: JustifyContent::Center,
                                                ..default()
                                            },
                                            BackgroundColor(UiPalette::CARD_SUBTLE),
                                            BorderColor::all(UiPalette::BORDER_BLUE),
                                        ))
                                        .with_children(|bd| {
                                            bd.spawn((
                                                HudLiveText::RightRoboTime,
                                                Text::new(if robo.phase == RoboRunPhase::UpgradeChoice {
                                                    pick(lang, "ПЕРЕРЫВ", "BREAK").to_string()
                                                } else {
                                                    format_cooldown_ui(robo.remaining_sec, lang)
                                                }),
                                                TextFont {
                                                    font_size: FontSize::Px(THEME.ui_design.font_xs),
                                                    ..default()
                                                },
                                                TextColor(if robo.phase == RoboRunPhase::Round && robo.remaining_sec <= 12.0 {
                                                    UiPalette::ACCENT_RED
                                                } else {
                                                    UiPalette::TEXT
                                                }),
                                            ));
                                        });
                                    });

                                    card.spawn(Node {
                                        width: Val::Percent(100.0),
                                        justify_content: JustifyContent::SpaceBetween,
                                        align_items: AlignItems::Center,
                                        ..default()
                                    })
                                    .with_children(|meta_row| {
                                        spawn_label(
                                            meta_row,
                                            match lang {
                                                AppLanguage::Ru => {
                                                    format!("Поле: {}", robo.target_field_name)
                                                }
                                                AppLanguage::En => {
                                                    format!("Field: {}", robo.target_field_name)
                                                }
                                            },
                                            THEME.ui_design.font_xs,
                                            UiPalette::TEXT_MUTED,
                                        );
                                        meta_row.spawn((
                                            HudLiveText::RightRoboCogs,
                                            Text::new(match lang {
                                                AppLanguage::Ru => {
                                                    format!("Шестерни: {} (+{})", cogs, robo.cogs_in_run)
                                                }
                                                AppLanguage::En => {
                                                    format!("Cogs: {} (+{})", cogs, robo.cogs_in_run)
                                                }
                                            }),
                                            TextFont {
                                                font_size: FontSize::Px(THEME.ui_design.font_xs),
                                                ..default()
                                            },
                                            TextColor(UiPalette::ACCENT_GOLD),
                                        ));
                                    });

                                    if robo.phase == RoboRunPhase::Round {
                                        let pol_ratio = (robo.pollen_collected / robo.target_pollen.max(1.0)).clamp(0.0, 1.0) as f32;
                                        card.spawn((
                                            HudLiveText::RightRoboPollen,
                                            Text::new(match lang {
                                                AppLanguage::Ru => format!(
                                                    "Пыльца: {} / {}",
                                                    format_num_ui(robo.pollen_collected, lang),
                                                    format_num_ui(robo.target_pollen, lang)
                                                ),
                                                AppLanguage::En => format!(
                                                    "Pollen: {} / {}",
                                                    format_num_ui(robo.pollen_collected, lang),
                                                    format_num_ui(robo.target_pollen, lang)
                                                ),
                                            }),
                                            TextFont {
                                                font_size: FontSize::Px(THEME.ui_design.font_xs),
                                                ..default()
                                            },
                                            TextColor(if robo.pollen_collected >= robo.target_pollen {
                                                UiPalette::ACCENT_GREEN
                                            } else {
                                                UiPalette::TEXT
                                            }),
                                        ));
                                        card.spawn((
                                            Node {
                                                width: Val::Percent(100.0),
                                                height: Val::Px(8.0),
                                                border: UiRect::all(Val::Px(1.5)),
                                                border_radius: BorderRadius::all(Val::Px(4.0)),
                                                overflow: Overflow::clip(),
                                                ..default()
                                            },
                                            BackgroundColor(UiPalette::PANEL_HEADER),
                                            BorderColor::all(UiPalette::BORDER_WOOD),
                                        ))
                                        .with_children(|track| {
                                            track.spawn((
                                                HudLiveFill::RightRoboPollen,
                                                Node {
                                                    width: Val::Percent(pol_ratio * 100.0),
                                                    height: Val::Percent(100.0),
                                                    border_radius: BorderRadius::all(Val::Px(4.0)),
                                                    ..default()
                                                },
                                                BackgroundColor(if robo.pollen_collected >= robo.target_pollen {
                                                    UiPalette::ACCENT_GREEN
                                                } else {
                                                    UiPalette::ACCENT_GOLD
                                                }),
                                            ));
                                        });

                                        let mob_ratio = if robo.target_mobs > 0 {
                                            (f64::from(robo.mobs_defeated) / f64::from(robo.target_mobs)).clamp(0.0, 1.0) as f32
                                        } else {
                                            1.0
                                        };
                                        card.spawn((
                                            HudLiveText::RightRoboMobs,
                                            Text::new(match lang {
                                                AppLanguage::Ru => format!(
                                                    "Робо-мобы: {} / {}",
                                                    robo.mobs_defeated, robo.target_mobs
                                                ),
                                                AppLanguage::En => format!(
                                                    "Robo Mobs: {} / {}",
                                                    robo.mobs_defeated, robo.target_mobs
                                                ),
                                            }),
                                            TextFont {
                                                font_size: FontSize::Px(THEME.ui_design.font_xs),
                                                ..default()
                                            },
                                            TextColor(if robo.mobs_defeated >= robo.target_mobs {
                                                UiPalette::ACCENT_GREEN
                                            } else {
                                                UiPalette::TEXT
                                            }),
                                        ));
                                        card.spawn((
                                            Node {
                                                width: Val::Percent(100.0),
                                                height: Val::Px(8.0),
                                                border: UiRect::all(Val::Px(1.5)),
                                                border_radius: BorderRadius::all(Val::Px(4.0)),
                                                overflow: Overflow::clip(),
                                                ..default()
                                            },
                                            BackgroundColor(UiPalette::PANEL_HEADER),
                                            BorderColor::all(UiPalette::BORDER_WOOD),
                                        ))
                                        .with_children(|track| {
                                            track.spawn((
                                                HudLiveFill::RightRoboMobs,
                                                Node {
                                                    width: Val::Percent(mob_ratio * 100.0),
                                                    height: Val::Percent(100.0),
                                                    border_radius: BorderRadius::all(Val::Px(4.0)),
                                                    ..default()
                                                },
                                                BackgroundColor(if robo.mobs_defeated >= robo.target_mobs {
                                                    UiPalette::ACCENT_GREEN
                                                } else {
                                                    UiPalette::ACCENT_BLUE
                                                }),
                                            ));
                                        });

                                        if obj_met {
                                            spawn_action_button(
                                                card,
                                                UiAction::CompleteRoboRound,
                                                pick(lang, "Завершить раунд", "Complete Round"),
                                                BtnVariant::Primary,
                                                THEME.ui_design.font_sm,
                                                10.0,
                                                6.0,
                                            );
                                        }
                                    } else if !robo.offered_upgrades.is_empty() {
                                        spawn_label(
                                            card,
                                            pick(
                                                lang,
                                                "Выберите 1 модуль (или пропустите):",
                                                "Pick 1 Module (or Skip):",
                                            ),
                                            THEME.ui_design.font_sm,
                                            UiPalette::ACCENT_GOLD,
                                        );
                                        for &uid in &robo.offered_upgrades {
                                            if let Some(up) = catalog.robo_upgrade_by_id.get(&uid) {
                                                let up_name = robo_upgrade_name(catalog, uid, lang);
                                                let up_desc =
                                                    robo_upgrade_description(catalog, uid, lang);
                                                spawn_action_button(
                                                    card,
                                                    UiAction::BuyRoboUpgrade(uid),
                                                    match lang {
                                                        AppLanguage::Ru => format!(
                                                            "{up_name} ({} шест.)\n{up_desc}",
                                                            up.cog_cost
                                                        ),
                                                        AppLanguage::En => format!(
                                                            "{up_name} ({} Cogs)\n{up_desc}",
                                                            up.cog_cost
                                                        ),
                                                    },
                                                    if cogs >= up.cog_cost {
                                                        BtnVariant::Buy
                                                    } else {
                                                        BtnVariant::Disabled
                                                    },
                                                    THEME.ui_design.font_xs,
                                                    8.0,
                                                    5.0,
                                                );
                                            }
                                        }
                                        card.spawn(Node {
                                            flex_wrap: FlexWrap::Wrap,
                                            column_gap: Val::Px(6.0),
                                            row_gap: Val::Px(4.0),
                                            ..default()
                                        })
                                        .with_children(|r_btns| {
                                            spawn_action_button(
                                                r_btns,
                                                UiAction::RerollRoboUpgrades,
                                                match lang {
                                                    AppLanguage::Ru => {
                                                        format!("Реролл ({})", robo.reroll_cost)
                                                    }
                                                    AppLanguage::En => {
                                                        format!("Reroll ({})", robo.reroll_cost)
                                                    }
                                                },
                                                if cogs >= robo.reroll_cost {
                                                    BtnVariant::Info
                                                } else {
                                                    BtnVariant::Disabled
                                                },
                                                THEME.ui_design.font_xs,
                                                8.0,
                                                5.0,
                                            );
                                            spawn_action_button(
                                                r_btns,
                                                UiAction::StartNextRoboRound,
                                                pick(
                                                    lang,
                                                    "Пропустить -> След. раунд",
                                                    "Skip -> Next Round",
                                                ),
                                                BtnVariant::Ghost,
                                                THEME.ui_design.font_xs,
                                                8.0,
                                                5.0,
                                            );
                                        });
                                    } else {
                                        spawn_label(
                                            card,
                                            pick(
                                                lang,
                                                "Модуль готов! Запускайте следующий раунд.",
                                                "Module ready! Launch the next round when ready.",
                                            ),
                                            THEME.ui_design.font_xs,
                                            UiPalette::ACCENT_GREEN,
                                        );
                                        spawn_action_button(
                                            card,
                                            UiAction::StartNextRoboRound,
                                            pick(lang, "Начать след. раунд", "Start Next Round"),
                                            BtnVariant::Primary,
                                            THEME.ui_design.font_sm,
                                            10.0,
                                            6.0,
                                        );
                                    }

                                    spawn_action_button(
                                        card,
                                        UiAction::AbandonRoboChallenge,
                                        pick(lang, "Завершить забег", "End Run"),
                                        BtnVariant::Danger,
                                        THEME.ui_design.font_xs,
                                        8.0,
                                        5.0,
                                    );
                                });
                        }
                    }

                    if let Some(ref ant) = s.ant_challenge {
                        if ant.active {
                            right_col
                                .spawn((
                                    Node {
                                        width: Val::Percent(100.0),
                                        padding: UiRect::all(Val::Px(8.0)),
                                        flex_direction: FlexDirection::Column,
                                        row_gap: Val::Px(4.0),
                                        border: UiRect::all(Val::Px(2.0)),
                                        border_radius: BorderRadius::all(Val::Px(THEME.ui_design.radius_md)),
                                        ..default()
                                    },
                                    BackgroundColor(UiPalette::CARD_DANGER),
                                    BorderColor::all(UiPalette::BORDER_RED),
                                ))
                                .with_children(|b| {
                                    b.spawn(Node {
                                        column_gap: Val::Px(6.0),
                                        align_items: AlignItems::Center,
                                        ..default()
                                    })
                                    .with_children(|hdr| {
                                        spawn_resource_pip_icon(hdr, 15.0, ItemId::AntPass, UiPalette::ACCENT_RED, artwork);
                                        hdr.spawn((
                                            HudLiveText::RightAntHdr,
                                            Text::new(match lang {
                                                AppLanguage::Ru => format!(
                                                    "Волна муравьёв {} ({})",
                                                    ant.wave,
                                                    format_cooldown_ui(ant.remaining_sec, lang)
                                                ),
                                                AppLanguage::En => format!(
                                                    "Ant Wave {} ({})",
                                                    ant.wave,
                                                    format_cooldown_ui(ant.remaining_sec, lang)
                                                ),
                                            }),
                                            TextFont {
                                                font_size: FontSize::Px(THEME.ui_design.font_sm),
                                                ..default()
                                            },
                                            TextColor(UiPalette::ACCENT_RED),
                                        ));
                                    });
                                    b.spawn((
                                        HudLiveText::RightAntStats,
                                        Text::new(match lang {
                                            AppLanguage::Ru => format!(
                                                "Очки: {} | Мобов живо: {}",
                                                format_num_ui(ant.score, lang),
                                                ant.mobs_alive
                                            ),
                                            AppLanguage::En => format!(
                                                "Score: {} | Alive Mobs: {}",
                                                format_num_ui(ant.score, lang),
                                                ant.mobs_alive
                                            ),
                                        }),
                                        TextFont {
                                            font_size: FontSize::Px(THEME.ui_design.font_xs),
                                            ..default()
                                        },
                                        TextColor(UiPalette::TEXT),
                                    ));
                                });
                        }
                    }

                    if let Some(ref sb) = s.stick_bug_challenge {
                        if sb.active {
                            right_col
                                .spawn((
                                    Node {
                                        width: Val::Percent(100.0),
                                        padding: UiRect::all(Val::Px(8.0)),
                                        flex_direction: FlexDirection::Column,
                                        row_gap: Val::Px(4.0),
                                        border: UiRect::all(Val::Px(2.0)),
                                        border_radius: BorderRadius::all(Val::Px(THEME.ui_design.radius_md)),
                                        ..default()
                                    },
                                    BackgroundColor(UiPalette::CARD_SUCCESS),
                                    BorderColor::all(UiPalette::BORDER_GREEN),
                                ))
                                .with_children(|b| {
                                    b.spawn(Node {
                                        column_gap: Val::Px(6.0),
                                        align_items: AlignItems::Center,
                                        ..default()
                                    })
                                    .with_children(|hdr| {
                                        spawn_pollen_flower_icon(hdr, 14.0, UiPalette::ACCENT_GREEN, artwork);
                                        hdr.spawn((
                                            HudLiveText::RightStickBugHdr,
                                            Text::new(match lang {
                                                AppLanguage::Ru => format!(
                                                    "Палочник @ {} ({})",
                                                    sb.field_name,
                                                    format_cooldown_ui(sb.remaining_sec, lang)
                                                ),
                                                AppLanguage::En => format!(
                                                    "Stick Bug @ {} ({})",
                                                    sb.field_name,
                                                    format_cooldown_ui(sb.remaining_sec, lang)
                                                ),
                                            }),
                                            TextFont {
                                                font_size: FontSize::Px(THEME.ui_design.font_sm),
                                                ..default()
                                            },
                                            TextColor(UiPalette::ACCENT_GREEN),
                                        ));
                                    });
                                    let sb_ratio = (sb.hp / sb.max_hp.max(1.0)).clamp(0.0, 1.0) as f32;
                                    b.spawn((
                                        Node {
                                            width: Val::Percent(100.0),
                                            height: Val::Px(7.0),
                                            border: UiRect::all(Val::Px(1.5)),
                                            border_radius: BorderRadius::all(Val::Px(3.5)),
                                            overflow: Overflow::clip(),
                                            ..default()
                                        },
                                        BackgroundColor(UiPalette::PANEL_HEADER),
                                        BorderColor::all(UiPalette::BORDER_WOOD),
                                    ))
                                    .with_children(|track| {
                                        track.spawn((
                                            HudLiveFill::RightStickBugHp,
                                            Node {
                                                width: Val::Percent(sb_ratio * 100.0),
                                                height: Val::Percent(100.0),
                                                border_radius: BorderRadius::all(Val::Px(3.5)),
                                                ..default()
                                            },
                                            BackgroundColor(UiPalette::ACCENT_GREEN),
                                        ));
                                    });
                                    b.spawn((
                                        HudLiveText::RightStickBugStats,
                                        Text::new(match lang {
                                            AppLanguage::Ru => format!(
                                                "ХП {}/{} | Урон {} | Тотемы {}",
                                                format_num_ui(sb.hp, lang),
                                                format_num_ui(sb.max_hp, lang),
                                                format_num_ui(sb.total_damage, lang),
                                                sb.totems_alive,
                                            ),
                                            AppLanguage::En => format!(
                                                "HP {}/{} | Dmg {} | Totems {}",
                                                format_num_ui(sb.hp, lang),
                                                format_num_ui(sb.max_hp, lang),
                                                format_num_ui(sb.total_damage, lang),
                                                sb.totems_alive,
                                            ),
                                        }),
                                        TextFont {
                                            font_size: FontSize::Px(THEME.ui_design.font_xs),
                                            ..default()
                                        },
                                        TextColor(UiPalette::TEXT_MUTED),
                                    ));
                                });
                        }
                    }

                    if let Some(ref sprout) = s.active_sprout {
                        let col = parse_theme_color_or(&sprout.color, UiPalette::ACCENT_GREEN);
                        let progress = if sprout.pollen_max > 0.0 {
                            (1.0 - sprout.pollen_remaining / sprout.pollen_max).clamp(0.0, 1.0) as f32
                        } else {
                            1.0
                        };
                        right_col
                            .spawn((
                                Node {
                                    width: Val::Percent(100.0),
                                    padding: UiRect::all(Val::Px(8.0)),
                                    flex_direction: FlexDirection::Column,
                                    row_gap: Val::Px(4.0),
                                    border: UiRect::all(Val::Px(2.0)),
                                    border_radius: BorderRadius::all(Val::Px(THEME.ui_design.radius_md)),
                                    ..default()
                                },
                                BackgroundColor(UiPalette::CARD_SUCCESS),
                                BorderColor::all(col),
                            ))
                            .with_children(|b| {
                                b.spawn(Node {
                                    column_gap: Val::Px(6.0),
                                    align_items: AlignItems::Center,
                                    ..default()
                                })
                                .with_children(|hdr| {
                                    spawn_pollen_flower_icon(hdr, 14.0, col, artwork);
                                    hdr.spawn((
                                        HudLiveText::RightSproutHdr,
                                        Text::new(format!(
                                            "{} @ {} ({})",
                                            sprout.tier_name,
                                            sprout.field_name,
                                            format_cooldown_ui(sprout.remaining_sec, lang),
                                        )),
                                        TextFont {
                                            font_size: FontSize::Px(THEME.ui_design.font_sm),
                                            ..default()
                                        },
                                        TextColor(col),
                                    ));
                                });
                                b.spawn((
                                    Node {
                                        width: Val::Percent(100.0),
                                        height: Val::Px(7.0),
                                        border: UiRect::all(Val::Px(1.5)),
                                        border_radius: BorderRadius::all(Val::Px(3.5)),
                                        overflow: Overflow::clip(),
                                        ..default()
                                    },
                                    BackgroundColor(UiPalette::PANEL_HEADER),
                                    BorderColor::all(UiPalette::BORDER_WOOD),
                                ))
                                .with_children(|track| {
                                    track.spawn((
                                        HudLiveFill::RightSproutProgress,
                                        Node {
                                            width: Val::Percent(progress * 100.0),
                                            height: Val::Percent(100.0),
                                            border_radius: BorderRadius::all(Val::Px(3.5)),
                                            ..default()
                                        },
                                        BackgroundColor(col),
                                    ));
                                });
                                b.spawn((
                                    HudLiveText::RightSproutStats,
                                    Text::new(match lang {
                                        AppLanguage::Ru => format!(
                                            "Осталось: {}/{}",
                                            format_num_ui(sprout.pollen_remaining, lang),
                                            format_num_ui(sprout.pollen_max, lang),
                                        ),
                                        AppLanguage::En => format!(
                                            "Remaining: {}/{}",
                                            format_num_ui(sprout.pollen_remaining, lang),
                                            format_num_ui(sprout.pollen_max, lang),
                                        ),
                                    }),
                                    TextFont {
                                        font_size: FontSize::Px(THEME.ui_design.font_xs),
                                        ..default()
                                    },
                                    TextColor(UiPalette::TEXT_MUTED),
                                ));
                            });
                    }
                });
            }
        }
    }

    // Нижний правый угол: экипированные амулеты и текущая экипировка с тултипом по наведению
    root.spawn((
        Node {
            position_type: PositionType::Absolute,
            right: Val::Px(12.0),
            bottom: Val::Px(12.0),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::FlexEnd,
            row_gap: Val::Px(5.0),
            max_width: Val::Px(360.0),
            ..default()
        },
        ZIndex(25),
    ))
    .with_children(|br| {
        // Ряд экипированных амулетов
        let equipped_amulets = save.amulets.as_ref();
        let has_amulets = equipped_amulets.is_some_and(|m| !m.is_empty());
        if has_amulets {
            br.spawn((
                Node {
                    padding: UiRect::all(Val::Px(5.0)),
                    column_gap: Val::Px(5.0),
                    row_gap: Val::Px(5.0),
                    flex_wrap: FlexWrap::Wrap,
                    justify_content: JustifyContent::FlexEnd,
                    border: UiRect::all(Val::Px(1.5)),
                    border_radius: BorderRadius::all(Val::Px(THEME.ui_design.radius_sm)),
                    ..default()
                },
                BackgroundColor(UiPalette::HUD_GLASS),
                BorderColor::all(UiPalette::BORDER_GOLD),
            ))
            .with_children(|row| {
                if let Some(map) = equipped_amulets {
                    for &kind in &catalog.amulets.amulet_kinds {
                        let Some(entry) = map.get(&kind) else {
                            continue;
                        };
                        let meta = catalog.amulets.amulet_meta.get(&kind);
                        let accent = meta
                            .map(|m| parse_theme_color_or(&m.accent_color, UiPalette::ACCENT_GOLD))
                            .unwrap_or(UiPalette::ACCENT_GOLD);
                        let bg = meta
                            .map(|m| parse_theme_color_or(&m.color, UiPalette::CARD_GOLD))
                            .unwrap_or(UiPalette::CARD_GOLD)
                            .with_alpha(0.32);
                        let title = format!(
                            "{} ({})",
                            amulet_meta_name(catalog, kind, lang),
                            amulet_tier_name(kind, entry.tier, &entry.tier_name, lang)
                        );
                        let mut lines = vec![(
                            match lang {
                                AppLanguage::Ru => {
                                    format!("Ранг {} | Попыток: {}", entry.tier, entry.rolls)
                                }
                                AppLanguage::En => {
                                    format!("Tier {} | Rolls: {}", entry.tier, entry.rolls)
                                }
                            },
                            UiPalette::TEXT_MUTED,
                        )];
                        lines.extend(format_amulet_bonus_lines(&entry.bonuses, lang));
                        let tier_tag = format!("T{}", entry.tier);
                        let base_col = meta
                            .map(|m| parse_theme_color_or(&m.color, accent))
                            .unwrap_or(accent);
                        spawn_bottom_right_icon_tile(
                            row,
                            portraits,
                            artwork,
                            None,
                            GearIconKind::Amulet,
                            base_col,
                            accent,
                            Some(&tier_tag),
                            bg,
                            accent,
                            HudHoverTooltip {
                                key: format!(
                                    "amulet-{kind:?}-{}-{}-{lang:?}",
                                    entry.tier, entry.rolls
                                ),
                                title,
                                title_color: accent,
                                lines,
                            },
                        );
                    }
                }
            });
        }

        // Ряд экипировки (Tool, Backpack, Mask, Boots, Belt, Guard, Sprinkler)
        br.spawn((
            Node {
                padding: UiRect::all(Val::Px(5.0)),
                column_gap: Val::Px(5.0),
                row_gap: Val::Px(5.0),
                flex_wrap: FlexWrap::Wrap,
                justify_content: JustifyContent::FlexEnd,
                border: UiRect::all(Val::Px(1.5)),
                border_radius: BorderRadius::all(Val::Px(THEME.ui_design.radius_sm)),
                ..default()
            },
            BackgroundColor(UiPalette::HUD_GLASS),
            BorderColor::all(UiPalette::BORDER_WOOD),
        ))
        .with_children(|gear_row| {
            if let Some(tool) = catalog.tool_by_id.get(&save.tool_id) {
                let col = parse_theme_color_or(&tool.color, UiPalette::ACCENT_GOLD);
                let mut lines = vec![
                    (
                        match lang {
                            AppLanguage::Ru => format!(
                                "Сила: {} | Слои: {} | КД: {:.2}с",
                                format_num_ui(tool.power, lang),
                                tool.layer_break.unwrap_or(1),
                                tool.cooldown
                            ),
                            AppLanguage::En => format!(
                                "Power: {} | Layers: {} | CD: {:.2}s",
                                format_num_ui(tool.power, lang),
                                tool.layer_break.unwrap_or(1),
                                tool.cooldown
                            ),
                        },
                        UiPalette::TEXT,
                    ),
                    (
                        tool_shape_label(catalog, tool.id, lang).to_string(),
                        UiPalette::TEXT_MUTED,
                    ),
                ];
                if let Some(p) = tool_passive_desc(catalog, tool.id, lang) {
                    lines.push((
                        format!("{}: {p}", pick(lang, "Пассив", "Passive")),
                        UiPalette::ACCENT_GOLD,
                    ));
                }
                spawn_bottom_right_icon_tile(
                    gear_row,
                    portraits,
                    artwork,
                    Some(PortraitKey::Tool(tool.id)),
                    GearIconKind::Tool,
                    col,
                    UiPalette::ACCENT_GOLD,
                    None,
                    UiPalette::CARD_SUBTLE,
                    col,
                    HudHoverTooltip {
                        key: format!("tool-{:?}-{lang:?}", tool.id),
                        title: tool_name(catalog, tool.id, lang).to_string(),
                        title_color: col,
                        lines,
                    },
                );
            }

            if let Some(pack) = catalog.backpack_by_id.get(&save.backpack_id) {
                let col = parse_theme_color_or(&pack.accent_color, UiPalette::ACCENT_GOLD);
                let mut lines = vec![(
                    match lang {
                        AppLanguage::Ru => {
                            format!("Вместимость: {}", format_num_ui(pack.capacity, lang))
                        }
                        AppLanguage::En => {
                            format!("Capacity: {}", format_num_ui(pack.capacity, lang))
                        }
                    },
                    UiPalette::ACCENT_GOLD,
                )];
                if let Some(p) = backpack_passive_desc(catalog, pack.id, lang) {
                    lines.push((
                        format!("{}: {p}", pick(lang, "Пассив", "Passive")),
                        UiPalette::ACCENT_GREEN,
                    ));
                }
                spawn_bottom_right_icon_tile(
                    gear_row,
                    portraits,
                    artwork,
                    Some(PortraitKey::Backpack(pack.id)),
                    GearIconKind::Backpack,
                    col,
                    UiPalette::ACCENT_GOLD,
                    None,
                    UiPalette::CARD_SUBTLE,
                    col,
                    HudHoverTooltip {
                        key: format!("pack-{:?}-{lang:?}", pack.id),
                        title: backpack_name(catalog, pack.id, lang).to_string(),
                        title_color: col,
                        lines,
                    },
                );
            }

            if let Some(mask) = save.mask_id.and_then(|id| catalog.mask_by_id.get(&id)) {
                let col = parse_theme_color_or(&mask.accent_color, UiPalette::ACCENT_GOLD);
                let mut lines = Vec::new();
                append_gear_bonus_lines(&mut lines, &mask.bonuses, lang);
                spawn_bottom_right_icon_tile(
                    gear_row,
                    portraits,
                    artwork,
                    Some(PortraitKey::Mask(mask.id)),
                    GearIconKind::Mask,
                    UiPalette::CARD_BG,
                    col,
                    None,
                    UiPalette::CARD_SUBTLE,
                    col,
                    HudHoverTooltip {
                        key: format!("mask-{:?}-{lang:?}", mask.id),
                        title: mask_name(catalog, mask.id, lang).to_string(),
                        title_color: col,
                        lines,
                    },
                );
            }

            if let Some(boots) = save.boots_id.and_then(|id| catalog.boots_by_id.get(&id)) {
                let col = parse_theme_color_or(&boots.accent_color, UiPalette::ACCENT_BLUE);
                let mut lines = Vec::new();
                append_gear_bonus_lines(&mut lines, &boots.bonuses, lang);
                spawn_bottom_right_icon_tile(
                    gear_row,
                    portraits,
                    artwork,
                    Some(PortraitKey::Boots(boots.id)),
                    GearIconKind::Boots,
                    col,
                    UiPalette::TEXT,
                    None,
                    UiPalette::CARD_SUBTLE,
                    col,
                    HudHoverTooltip {
                        key: format!("boots-{:?}-{lang:?}", boots.id),
                        title: boots_name(catalog, boots.id, lang).to_string(),
                        title_color: col,
                        lines,
                    },
                );
            }

            if let Some(belt) = save.belt_id.and_then(|id| catalog.belt_by_id.get(&id)) {
                let col = parse_theme_color_or(&belt.accent_color, UiPalette::ACCENT_GOLD);
                let mut lines = Vec::new();
                append_gear_bonus_lines(&mut lines, &belt.bonuses, lang);
                spawn_bottom_right_icon_tile(
                    gear_row,
                    portraits,
                    artwork,
                    Some(PortraitKey::Belt(belt.id)),
                    GearIconKind::Belt,
                    THEME.characters.leather_dark,
                    col,
                    None,
                    UiPalette::CARD_SUBTLE,
                    col,
                    HudHoverTooltip {
                        key: format!("belt-{:?}-{lang:?}", belt.id),
                        title: belt_name(catalog, belt.id, lang).to_string(),
                        title_color: col,
                        lines,
                    },
                );
            }

            let branch_col = |branch: roymed_core::types::EquipmentColorBranch| -> Color {
                match branch {
                    roymed_core::types::EquipmentColorBranch::White => UiPalette::POLLEN_WHITE,
                    roymed_core::types::EquipmentColorBranch::Blue => UiPalette::POLLEN_BLUE,
                    roymed_core::types::EquipmentColorBranch::Red => UiPalette::POLLEN_RED,
                    roymed_core::types::EquipmentColorBranch::Mixed => UiPalette::ACCENT_GOLD,
                }
            };
            let (left_guard_id, right_guard_id) = resolve_equipped_guards(catalog, save);
            if let Some(guard) = left_guard_id.and_then(|id| catalog.guard_by_id.get(&id)) {
                let col = parse_theme_color_or(&guard.accent_color, UiPalette::ACCENT_BLUE);
                let b_tag = branch_badge_code(guard.branch, lang);
                let b_col = branch_col(guard.branch);
                let mut lines = vec![(
                    match lang {
                        AppLanguage::Ru => format!(
                            "Слот: Левое плечо | Ветка: {}",
                            branch_tag_label(guard.branch, lang)
                        ),
                        AppLanguage::En => format!(
                            "Slot: Left Shoulder | Branch: {}",
                            branch_tag_label(guard.branch, lang)
                        ),
                    },
                    b_col,
                )];
                append_gear_bonus_lines(&mut lines, &guard.bonuses, lang);
                spawn_bottom_right_icon_tile(
                    gear_row,
                    portraits,
                    artwork,
                    Some(PortraitKey::Guard(guard.id)),
                    GearIconKind::Guard,
                    col,
                    b_col,
                    Some(b_tag),
                    UiPalette::CARD_SUBTLE,
                    col,
                    HudHoverTooltip {
                        key: format!("lguard-{:?}-{lang:?}", guard.id),
                        title: guard_name(catalog, guard.id, lang).to_string(),
                        title_color: col,
                        lines,
                    },
                );
            }
            if let Some(guard) = right_guard_id.and_then(|id| catalog.guard_by_id.get(&id)) {
                let col = parse_theme_color_or(&guard.accent_color, UiPalette::ACCENT_RED);
                let b_tag = branch_badge_code(guard.branch, lang);
                let b_col = branch_col(guard.branch);
                let mut lines = vec![(
                    match lang {
                        AppLanguage::Ru => format!(
                            "Слот: Правое плечо | Ветка: {}",
                            branch_tag_label(guard.branch, lang)
                        ),
                        AppLanguage::En => format!(
                            "Slot: Right Shoulder | Branch: {}",
                            branch_tag_label(guard.branch, lang)
                        ),
                    },
                    b_col,
                )];
                append_gear_bonus_lines(&mut lines, &guard.bonuses, lang);
                spawn_bottom_right_icon_tile(
                    gear_row,
                    portraits,
                    artwork,
                    Some(PortraitKey::Guard(guard.id)),
                    GearIconKind::Guard,
                    col,
                    b_col,
                    Some(b_tag),
                    UiPalette::CARD_SUBTLE,
                    col,
                    HudHoverTooltip {
                        key: format!("rguard-{:?}-{lang:?}", guard.id),
                        title: guard_name(catalog, guard.id, lang).to_string(),
                        title_color: col,
                        lines,
                    },
                );
            }

            if let Some(sp) = save
                .sprinkler_id
                .and_then(|id| catalog.sprinkler_by_id.get(&id))
            {
                let col = parse_theme_color_or(&sp.accent_color, UiPalette::ACCENT_BLUE);
                let preserve_pct = (sp.layer_preserve_chance.unwrap_or(0.0) * 100.0).round();
                let lines = vec![
                    (
                        match lang {
                            AppLanguage::Ru => format!(
                                "Макс.: {} | Сила: {}/с | Радиус: {:.0}",
                                sp.max_placed,
                                format_num_ui(sp.power_per_sec, lang),
                                sp.radius
                            ),
                            AppLanguage::En => format!(
                                "Max: {} | Power: {}/s | Radius: {:.0}",
                                sp.max_placed,
                                format_num_ui(sp.power_per_sec, lang),
                                sp.radius
                            ),
                        },
                        UiPalette::TEXT,
                    ),
                    (
                        match lang {
                            AppLanguage::Ru => format!("Сохр. слоя: {:.0}%", preserve_pct),
                            AppLanguage::En => format!("Preserve Layer: {:.0}%", preserve_pct),
                        },
                        UiPalette::CRIT_GREEN,
                    ),
                ];
                spawn_bottom_right_icon_tile(
                    gear_row,
                    portraits,
                    artwork,
                    Some(PortraitKey::Sprinkler(sp.id)),
                    GearIconKind::Sprinkler,
                    col,
                    UiPalette::TEXT,
                    None,
                    UiPalette::CARD_SUBTLE,
                    col,
                    HudHoverTooltip {
                        key: format!("sprk-{:?}-{lang:?}", sp.id),
                        title: sprinkler_name(catalog, sp.id, lang).to_string(),
                        title_color: col,
                        lines,
                    },
                );
            }
        });
    });
}

/// Патчит живые числа, прогресс-бары и счётчики хотбара HUD на месте (без пересоздания UI-дерева).
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn patch_hud_live_system(
    sim: Res<SimEngineResource>,
    mut text_q: Query<
        (&mut Text, &mut TextColor, &HudLiveText),
        (
            Without<HudLiveFill>,
            Without<HudPollenBarBorder>,
            Without<HudHotbarSlotNode>,
            Without<HudFieldChip>,
            Without<HudCtxRow>,
            Without<HudCtxBtn>,
            Without<HudNavBadgeContainer>,
        ),
    >,
    mut fill_q: Query<
        (&mut Node, &mut BackgroundColor, &HudLiveFill),
        (
            Without<HudPollenBarBorder>,
            Without<HudHotbarSlotNode>,
            Without<HudLiveText>,
            Without<HudFieldChip>,
            Without<HudCtxRow>,
            Without<HudCtxBtn>,
            Without<HudNavBadgeContainer>,
        ),
    >,
    mut bar_border_q: Query<
        &mut BorderColor,
        (
            With<HudPollenBarBorder>,
            Without<HudLiveFill>,
            Without<HudHotbarSlotNode>,
            Without<HudLiveText>,
            Without<HudFieldChip>,
            Without<HudCtxRow>,
            Without<HudCtxBtn>,
            Without<HudNavBadgeContainer>,
        ),
    >,
    mut slot_q: Query<
        (
            &mut BackgroundColor,
            &mut BorderColor,
            &mut ButtonBaseBg,
            &HudHotbarSlotNode,
        ),
        (
            Without<HudLiveFill>,
            Without<HudPollenBarBorder>,
            Without<HudLiveText>,
            Without<HudFieldChip>,
            Without<HudCtxRow>,
            Without<HudCtxBtn>,
            Without<HudNavBadgeContainer>,
        ),
    >,
    mut field_chip_q: Query<
        (&mut Node, &mut Visibility),
        (
            With<HudFieldChip>,
            Without<HudLiveFill>,
            Without<HudCtxRow>,
            Without<HudCtxBtn>,
            Without<HudNavBadgeContainer>,
        ),
    >,
    mut ctx_row_q: Query<
        (&mut Node, &mut Visibility),
        (
            With<HudCtxRow>,
            Without<HudLiveFill>,
            Without<HudFieldChip>,
            Without<HudCtxBtn>,
            Without<HudNavBadgeContainer>,
        ),
    >,
    mut ctx_btn_q: Query<
        (&mut Node, &mut Visibility, &HudCtxBtn),
        (
            Without<HudLiveFill>,
            Without<HudFieldChip>,
            Without<HudCtxRow>,
            Without<HudNavBadgeContainer>,
        ),
    >,
    mut badge_box_q: Query<
        (&mut Node, &mut Visibility, &HudNavBadgeContainer),
        (
            Without<HudLiveFill>,
            Without<HudFieldChip>,
            Without<HudCtxRow>,
            Without<HudCtxBtn>,
        ),
    >,
    mut tooltip_q: Query<(&mut HudHoverTooltip, &HudLiveTooltipKind)>,
) {
    let Some(s) = sim.engine.latest_hud_snapshot() else {
        return;
    };
    let catalog = sim.engine.catalog();
    let save = sim.engine.save();
    let lang = save.resolved_language();

    let honey = s.honey;
    let pollen = s.pollen;
    let capacity = s.capacity.max(1.0);
    let ratio = (pollen / capacity).clamp(0.0, 1.0) as f32;
    let is_full = s.is_backpack_full;
    let is_converting = s.converting;
    let pollen_fill_col = if is_full {
        THEME.ui.danger_soft
    } else {
        THEME.ui.hud_pollen_fill
    };
    let status = if is_converting {
        match lang {
            AppLanguage::Ru => format!(" +{}/с", format_num_ui(s.convert_rate, lang)),
            AppLanguage::En => format!(" +{}/s", format_num_ui(s.convert_rate, lang)),
        }
    } else if is_full {
        pick(lang, " ПОЛН.", " FULL").to_string()
    } else {
        String::new()
    };
    let pollen_bar_txt = format!(
        "{} / {}{}",
        format_num_ui(pollen, lang),
        format_num_ui(capacity, lang),
        status
    );

    let hp_ratio = (s.player_hp / s.player_max_hp.max(1.0)).clamp(0.0, 1.0) as f32;
    let hp_col = if hp_ratio < 0.35 {
        UiPalette::ACCENT_RED
    } else {
        UiPalette::BSS_TIER_GRANDMASTER
    };

    let field_col = s
        .field_id
        .and_then(|fid| catalog.field_by_id.get(&fid))
        .map(|f| dominant_color_ui(f.dominant_color))
        .unwrap_or(UiPalette::ACCENT_GOLD);
    let badges = get_tab_badge_counts(catalog, save);
    let speed_mult = get_blender_speed_multiplier(save);
    let now_ms = now_epoch_ms();
    let robo_free_cd = get_robo_pass_free_cooldown_remaining_sec(catalog, save, now_ms);

    let set_vis = |node: &mut Node, vis: &mut Visibility, show: bool| {
        let target_vis = if show {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
        let target_disp = if show { Display::Flex } else { Display::None };
        if *vis != target_vis {
            *vis = target_vis;
        }
        if node.display != target_disp {
            node.display = target_disp;
        }
    };

    for (mut node, mut vis) in &mut field_chip_q {
        set_vis(&mut node, &mut vis, s.field_id.is_some());
    }

    let show_hive = s.in_hive_zone;
    let show_convert = s.in_hive_zone && s.pollen > 0.5 && !s.converting;
    let show_blender = s.near_blender == Some(true);
    let show_robo = s.near_robo_station == Some(true);
    let any_ctx = show_hive || show_convert || show_blender || show_robo;
    for (mut node, mut vis) in &mut ctx_row_q {
        set_vis(&mut node, &mut vis, any_ctx);
    }
    for (mut node, mut vis, kind) in &mut ctx_btn_q {
        let show = match *kind {
            HudCtxBtn::Hive => show_hive,
            HudCtxBtn::Convert => show_convert,
            HudCtxBtn::Blender => show_blender,
            HudCtxBtn::Robo => show_robo,
        };
        set_vis(&mut node, &mut vis, show);
    }
    for (mut node, mut vis, container) in &mut badge_box_q {
        let cnt = match container.0 {
            WorkshopTab::Map => badges.map + badges.new_locations,
            WorkshopTab::Ranks => badges.ranks,
            WorkshopTab::Shop => badges.shop,
            WorkshopTab::Inventory => badges.inventory,
            WorkshopTab::Swarm => badges.swarm,
            WorkshopTab::BeeIndex => 0,
        };
        set_vis(&mut node, &mut vis, cnt > 0);
    }

    for (mut txt, mut col, kind) in &mut text_q {
        match *kind {
            HudLiveText::Honey => {
                let v = format_num_ui(honey, lang);
                if **txt != v {
                    **txt = v;
                }
            }
            HudLiveText::Pollen => {
                if **txt != pollen_bar_txt {
                    **txt = pollen_bar_txt.clone();
                }
            }
            HudLiveText::FieldLabel => {
                if **txt != s.field_color_label {
                    **txt = s.field_color_label.clone();
                }
                if col.0 != field_col {
                    col.0 = field_col;
                }
            }
            HudLiveText::PlayerHp => {
                let v = match lang {
                    AppLanguage::Ru => format!(
                        "ХП {:.0}/{:.0}",
                        s.player_hp.max(0.0),
                        s.player_max_hp.max(1.0)
                    ),
                    AppLanguage::En => format!(
                        "HP {:.0}/{:.0}",
                        s.player_hp.max(0.0),
                        s.player_max_hp.max(1.0)
                    ),
                };
                if **txt != v {
                    **txt = v;
                }
                if col.0 != hp_col {
                    col.0 = hp_col;
                }
            }
            HudLiveText::BossHp => {
                if let Some(ref boss) = s.boss_bar {
                    let v = format!(
                        "{} / {}",
                        format_num_ui(boss.hp.max(0.0), lang),
                        format_num_ui(boss.max_hp.max(1.0), lang)
                    );
                    if **txt != v {
                        **txt = v;
                    }
                }
            }
            HudLiveText::Zoom => {
                let v = format!("{:.0}%", s.zoom_scale * 100.0);
                if **txt != v {
                    **txt = v;
                }
            }
            HudLiveText::BuffChip(idx) => {
                if let Some(buff) = s.buffs.get(idx) {
                    let stack_part = if buff.stacks > 1 {
                        format!(" x{}", buff.stacks)
                    } else {
                        String::new()
                    };
                    let v = match lang {
                        AppLanguage::Ru => {
                            format!("{}{} ({:.0}с)", buff.label, stack_part, buff.sec.ceil())
                        }
                        AppLanguage::En => {
                            format!("{}{} ({:.0}s)", buff.label, stack_part, buff.sec.ceil())
                        }
                    };
                    if **txt != v {
                        **txt = v;
                    }
                }
            }
            HudLiveText::HotbarCount(idx) => {
                if let Some(&slot_item) = s.hotbar_slots.get(idx) {
                    let count = s.hotbar_counts.get(&slot_item).copied().unwrap_or(0);
                    let is_sprinkler = slot_item == HotbarAssignableId::Sprinkler;
                    let enabled = if is_sprinkler {
                        s.sprinkler_id.is_some()
                    } else {
                        count > 0
                    };
                    let v = if is_sprinkler {
                        format!("{}/{}", s.placed_sprinklers_count, s.max_sprinklers)
                    } else {
                        format!("x{count}")
                    };
                    if **txt != v {
                        **txt = v;
                    }
                    let count_col = if enabled {
                        UiPalette::ACCENT_GOLD
                    } else {
                        UiPalette::BTN_DISABLED_TEXT
                    };
                    if col.0 != count_col {
                        col.0 = count_col;
                    }
                }
            }
            HudLiveText::NavBadge(tab) => {
                let cnt = match tab {
                    WorkshopTab::Map => badges.map + badges.new_locations,
                    WorkshopTab::Ranks => badges.ranks,
                    WorkshopTab::Shop => badges.shop,
                    WorkshopTab::Inventory => badges.inventory,
                    WorkshopTab::Swarm => badges.swarm,
                    WorkshopTab::BeeIndex => 0,
                };
                let v = format!("{cnt}");
                if **txt != v {
                    **txt = v;
                }
            }
            HudLiveText::DrawerHoney => {
                let v = format!(
                    "{}: {}",
                    pick(lang, "Мёд", "Honey"),
                    format_num_ui(save.honey, lang)
                );
                if **txt != v {
                    **txt = v;
                }
            }
            HudLiveText::DrawerTickets => {
                let v = format!(
                    "{}: {}",
                    pick(lang, "Билеты", "Tickets"),
                    format_num_ui(save.tickets, lang)
                );
                if **txt != v {
                    **txt = v;
                }
            }
            HudLiveText::DrawerBees => {
                let v = format!(
                    "{}: {}/{}",
                    pick(lang, "Пчёлы", "Bees"),
                    save.bees.len(),
                    save.hive_slots
                );
                if **txt != v {
                    **txt = v;
                }
            }
            HudLiveText::BlenderStatus => {
                if let Some(job) = save.blender_queue.as_ref() {
                    let ready = is_blender_ready(Some(job));
                    let (out_name, total_out) = catalog
                        .blender_recipe_by_id
                        .get(&job.recipe_id)
                        .map(|r| {
                            (
                                item_name(catalog, r.output_item_id, lang).to_string(),
                                r.output_count.saturating_mul(job.count),
                            )
                        })
                        .unwrap_or_else(|| (format!("{:?}", job.recipe_id), job.count));
                    let rem_real_sec =
                        ((job.duration_sec - job.progress_sec).max(0.0)) / speed_mult.max(1.0);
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
                    let v = format!(
                        "{}: {out_name} x{total_out} ({status_str})",
                        pick(lang, "Крафт", "Crafting")
                    );
                    if **txt != v {
                        **txt = v;
                    }
                    let target_col = if ready {
                        UiPalette::ACCENT_GREEN
                    } else {
                        UiPalette::ACCENT_GOLD
                    };
                    if col.0 != target_col {
                        col.0 = target_col;
                    }
                }
            }
            HudLiveText::BlenderBar => {
                if let Some(job) = save.blender_queue.as_ref() {
                    let ready = is_blender_ready(Some(job));
                    let b_ratio = if job.duration_sec > 0.0 {
                        (job.progress_sec / job.duration_sec).clamp(0.0, 1.0) as f32
                    } else {
                        1.0
                    };
                    let rem_real_sec =
                        ((job.duration_sec - job.progress_sec).max(0.0)) / speed_mult.max(1.0);
                    let v = if ready {
                        pick(lang, "ГОТОВО!", "READY!").to_string()
                    } else {
                        format!(
                            "{:.0}% | {}",
                            b_ratio * 100.0,
                            format_cooldown_ui(rem_real_sec, lang)
                        )
                    };
                    if **txt != v {
                        **txt = v;
                    }
                }
            }
            HudLiveText::RoboFreePass => {
                let enough_bees = (save.bees.len() as u32) >= catalog.robo.robo_required_bees;
                let v = if !enough_bees {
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
                } else if robo_free_cd > 0.0 {
                    match lang {
                        AppLanguage::Ru => format!(
                            "Беспл. пропуск ({})",
                            format_cooldown_ui(robo_free_cd, lang)
                        ),
                        AppLanguage::En => format!(
                            "Free Pass ({})",
                            format_cooldown_ui(robo_free_cd, lang)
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
                if **txt != v {
                    **txt = v;
                }
            }
            HudLiveText::RightRoboTime => {
                if let Some(ref robo) = s.robo_challenge {
                    if robo.active {
                        let v = if robo.phase == RoboRunPhase::UpgradeChoice {
                            pick(lang, "ПЕРЕРЫВ", "BREAK").to_string()
                        } else {
                            format_cooldown_ui(robo.remaining_sec, lang)
                        };
                        if **txt != v {
                            **txt = v;
                        }
                        let target_col =
                            if robo.phase == RoboRunPhase::Round && robo.remaining_sec <= 12.0 {
                                UiPalette::ACCENT_RED
                            } else {
                                UiPalette::TEXT
                            };
                        if col.0 != target_col {
                            col.0 = target_col;
                        }
                    }
                }
            }
            HudLiveText::RightRoboCogs => {
                if let Some(ref robo) = s.robo_challenge {
                    if robo.active {
                        let cogs = s.cogs.unwrap_or(0);
                        let v = match lang {
                            AppLanguage::Ru => format!("Шестерни: {} (+{})", cogs, robo.cogs_in_run),
                            AppLanguage::En => format!("Cogs: {} (+{})", cogs, robo.cogs_in_run),
                        };
                        if **txt != v {
                            **txt = v;
                        }
                    }
                }
            }
            HudLiveText::RightRoboPollen => {
                if let Some(ref robo) = s.robo_challenge {
                    if robo.active {
                        let v = match lang {
                            AppLanguage::Ru => format!(
                                "Пыльца: {} / {}",
                                format_num_ui(robo.pollen_collected, lang),
                                format_num_ui(robo.target_pollen, lang)
                            ),
                            AppLanguage::En => format!(
                                "Pollen: {} / {}",
                                format_num_ui(robo.pollen_collected, lang),
                                format_num_ui(robo.target_pollen, lang)
                            ),
                        };
                        if **txt != v {
                            **txt = v;
                        }
                        let target_col = if robo.pollen_collected >= robo.target_pollen {
                            UiPalette::ACCENT_GREEN
                        } else {
                            UiPalette::TEXT
                        };
                        if col.0 != target_col {
                            col.0 = target_col;
                        }
                    }
                }
            }
            HudLiveText::RightRoboMobs => {
                if let Some(ref robo) = s.robo_challenge {
                    if robo.active {
                        let v = match lang {
                            AppLanguage::Ru => format!(
                                "Робо-мобы: {} / {}",
                                robo.mobs_defeated, robo.target_mobs
                            ),
                            AppLanguage::En => format!(
                                "Robo Mobs: {} / {}",
                                robo.mobs_defeated, robo.target_mobs
                            ),
                        };
                        if **txt != v {
                            **txt = v;
                        }
                        let target_col = if robo.mobs_defeated >= robo.target_mobs {
                            UiPalette::ACCENT_GREEN
                        } else {
                            UiPalette::TEXT
                        };
                        if col.0 != target_col {
                            col.0 = target_col;
                        }
                    }
                }
            }
            HudLiveText::RightAntHdr => {
                if let Some(ref ant) = s.ant_challenge {
                    if ant.active {
                        let v = match lang {
                            AppLanguage::Ru => format!(
                                "Волна муравьёв {} ({})",
                                ant.wave,
                                format_cooldown_ui(ant.remaining_sec, lang)
                            ),
                            AppLanguage::En => format!(
                                "Ant Wave {} ({})",
                                ant.wave,
                                format_cooldown_ui(ant.remaining_sec, lang)
                            ),
                        };
                        if **txt != v {
                            **txt = v;
                        }
                    }
                }
            }
            HudLiveText::RightAntStats => {
                if let Some(ref ant) = s.ant_challenge {
                    if ant.active {
                        let v = match lang {
                            AppLanguage::Ru => format!(
                                "Очки: {} | Мобов живо: {}",
                                format_num_ui(ant.score, lang),
                                ant.mobs_alive
                            ),
                            AppLanguage::En => format!(
                                "Score: {} | Alive Mobs: {}",
                                format_num_ui(ant.score, lang),
                                ant.mobs_alive
                            ),
                        };
                        if **txt != v {
                            **txt = v;
                        }
                    }
                }
            }
            HudLiveText::RightStickBugHdr => {
                if let Some(ref sb) = s.stick_bug_challenge {
                    if sb.active {
                        let v = match lang {
                            AppLanguage::Ru => format!(
                                "Палочник @ {} ({})",
                                sb.field_name,
                                format_cooldown_ui(sb.remaining_sec, lang)
                            ),
                            AppLanguage::En => format!(
                                "Stick Bug @ {} ({})",
                                sb.field_name,
                                format_cooldown_ui(sb.remaining_sec, lang)
                            ),
                        };
                        if **txt != v {
                            **txt = v;
                        }
                    }
                }
            }
            HudLiveText::RightStickBugStats => {
                if let Some(ref sb) = s.stick_bug_challenge {
                    if sb.active {
                        let v = match lang {
                            AppLanguage::Ru => format!(
                                "ХП {}/{} | Урон {} | Тотемы {}",
                                format_num_ui(sb.hp, lang),
                                format_num_ui(sb.max_hp, lang),
                                format_num_ui(sb.total_damage, lang),
                                sb.totems_alive,
                            ),
                            AppLanguage::En => format!(
                                "HP {}/{} | Dmg {} | Totems {}",
                                format_num_ui(sb.hp, lang),
                                format_num_ui(sb.max_hp, lang),
                                format_num_ui(sb.total_damage, lang),
                                sb.totems_alive,
                            ),
                        };
                        if **txt != v {
                            **txt = v;
                        }
                    }
                }
            }
            HudLiveText::RightSproutHdr => {
                if let Some(ref sprout) = s.active_sprout {
                    let v = format!(
                        "{} @ {} ({})",
                        sprout.tier_name,
                        sprout.field_name,
                        format_cooldown_ui(sprout.remaining_sec, lang),
                    );
                    if **txt != v {
                        **txt = v;
                    }
                }
            }
            HudLiveText::RightSproutStats => {
                if let Some(ref sprout) = s.active_sprout {
                    let v = match lang {
                        AppLanguage::Ru => format!(
                            "Осталось: {}/{}",
                            format_num_ui(sprout.pollen_remaining, lang),
                            format_num_ui(sprout.pollen_max, lang),
                        ),
                        AppLanguage::En => format!(
                            "Remaining: {}/{}",
                            format_num_ui(sprout.pollen_remaining, lang),
                            format_num_ui(sprout.pollen_max, lang),
                        ),
                    };
                    if **txt != v {
                        **txt = v;
                    }
                }
            }
        }
    }

    for (mut node, mut bg, kind) in &mut fill_q {
        match *kind {
            HudLiveFill::Pollen => {
                let w = Val::Percent(ratio * 100.0);
                if node.width != w {
                    node.width = w;
                }
                if bg.0 != pollen_fill_col {
                    bg.0 = pollen_fill_col;
                }
            }
            HudLiveFill::PlayerHp => {
                let w = Val::Percent(hp_ratio * 100.0);
                if node.width != w {
                    node.width = w;
                }
                if bg.0 != hp_col {
                    bg.0 = hp_col;
                }
            }
            HudLiveFill::BossHp => {
                if let Some(ref boss) = s.boss_bar {
                    let br = (boss.hp / boss.max_hp.max(1.0)).clamp(0.0, 1.0) as f32;
                    let w = Val::Percent(br * 100.0);
                    if node.width != w {
                        node.width = w;
                    }
                }
            }
            HudLiveFill::BlenderProgress => {
                if let Some(job) = save.blender_queue.as_ref() {
                    let br = if job.duration_sec > 0.0 {
                        (job.progress_sec / job.duration_sec).clamp(0.0, 1.0) as f32
                    } else {
                        1.0
                    };
                    let w = Val::Percent(br * 100.0);
                    if node.width != w {
                        node.width = w;
                    }
                }
            }
            HudLiveFill::RightRoboPollen => {
                if let Some(ref robo) = s.robo_challenge {
                    let pr = (robo.pollen_collected / robo.target_pollen.max(1.0)).clamp(0.0, 1.0) as f32;
                    let w = Val::Percent(pr * 100.0);
                    if node.width != w {
                        node.width = w;
                    }
                    let target_bg = if robo.pollen_collected >= robo.target_pollen {
                        UiPalette::ACCENT_GREEN
                    } else {
                        UiPalette::ACCENT_GOLD
                    };
                    if bg.0 != target_bg {
                        bg.0 = target_bg;
                    }
                }
            }
            HudLiveFill::RightRoboMobs => {
                if let Some(ref robo) = s.robo_challenge {
                    let mr = if robo.target_mobs > 0 {
                        (f64::from(robo.mobs_defeated) / f64::from(robo.target_mobs)).clamp(0.0, 1.0) as f32
                    } else {
                        1.0
                    };
                    let w = Val::Percent(mr * 100.0);
                    if node.width != w {
                        node.width = w;
                    }
                    let target_bg = if robo.mobs_defeated >= robo.target_mobs {
                        UiPalette::ACCENT_GREEN
                    } else {
                        UiPalette::ACCENT_BLUE
                    };
                    if bg.0 != target_bg {
                        bg.0 = target_bg;
                    }
                }
            }
            HudLiveFill::RightStickBugHp => {
                if let Some(ref sb) = s.stick_bug_challenge {
                    let sr = (sb.hp / sb.max_hp.max(1.0)).clamp(0.0, 1.0) as f32;
                    let w = Val::Percent(sr * 100.0);
                    if node.width != w {
                        node.width = w;
                    }
                }
            }
            HudLiveFill::RightSproutProgress => {
                if let Some(ref sprout) = s.active_sprout {
                    let pr = if sprout.pollen_max > 0.0 {
                        (1.0 - sprout.pollen_remaining / sprout.pollen_max).clamp(0.0, 1.0) as f32
                    } else {
                        1.0
                    };
                    let w = Val::Percent(pr * 100.0);
                    if node.width != w {
                        node.width = w;
                    }
                }
            }
        }
    }

    let target_pollen_border = BorderColor::all(if is_full {
        UiPalette::BORDER_RED
    } else {
        THEME.ui.hud_bar_border
    });
    for mut bc in &mut bar_border_q {
        if *bc != target_pollen_border {
            *bc = target_pollen_border;
        }
    }

    for (mut bg, mut border, mut base_bg, slot_node) in &mut slot_q {
        if let Some(&slot_item) = s.hotbar_slots.get(slot_node.0) {
            let count = s.hotbar_counts.get(&slot_item).copied().unwrap_or(0);
            let is_sprinkler = slot_item == HotbarAssignableId::Sprinkler;
            let enabled = if is_sprinkler {
                s.sprinkler_id.is_some()
            } else {
                count > 0
            };
            let (target_bg, target_border) = if enabled {
                (UiPalette::CARD_BG, UiPalette::BORDER_GOLD)
            } else {
                (UiPalette::BTN_DISABLED_BG, UiPalette::BTN_DISABLED_BORDER)
            };
            if base_bg.0 != target_bg {
                base_bg.0 = target_bg;
                bg.0 = target_bg;
                *border = BorderColor::all(target_border);
            }
        }
    }

    let pollen_pct = (ratio * 100.0).round();
    for (mut tt, kind) in &mut tooltip_q {
        let next_line = match *kind {
            HudLiveTooltipKind::Honey => match lang {
                AppLanguage::Ru => format!("На счету: {}", format_num_ui(honey, lang)),
                AppLanguage::En => format!("Balance: {}", format_num_ui(honey, lang)),
            },
            HudLiveTooltipKind::Pollen => match lang {
                AppLanguage::Ru => format!(
                    "Пыльца: {} / {} ({pollen_pct:.0}%)",
                    format_num_ui(pollen, lang),
                    format_num_ui(capacity, lang),
                ),
                AppLanguage::En => format!(
                    "Pollen: {} / {} ({pollen_pct:.0}%)",
                    format_num_ui(pollen, lang),
                    format_num_ui(capacity, lang),
                ),
            },
        };
        if tt.lines.first().is_some_and(|l| l.0 != next_line) {
            if let Some(line0) = tt.lines.first_mut() {
                line0.0 = next_line;
            }
        }
    }
}


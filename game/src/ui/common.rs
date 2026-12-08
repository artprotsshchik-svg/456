//! Общие примитивы Chunky Game UI, палитра, локализованные вспомогательные блоки
//! и локальное сохранение прогресса для `roymed_game`.

use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui::UiTransform;
use bevy::ui_widgets::Button as UiButton;
use roymed_core::catalog::GameCatalog;
use roymed_core::i18n::{pick, token_label, token_short_desc};
use roymed_core::logic::{
    apply_offline_progress, compute_offline_summary, create_initial_save_state,
    deserialize_save_state, serialize_save_state, SAVE_STORAGE_KEY,
};
use roymed_core::types::{
    AbilityKind, AmuletKind, AppLanguage, BadgeId, BeeSpecies, BeeSpeciesId, BossKind,
    EntityInspectKind, GameSaveState, ItemId, MobKind, OfflineSummary, PartialAmuletBonuses,
    RarityTier, ScheduledWorldEventId, StickerId,
};

use crate::render::{PortraitKey, StudioPortraitCache};
use crate::theme::{parse_theme_color_or, THEME};

pub use super::artwork::GearIconKind;
use super::artwork::{UiArtIcon, UiArtworkCache};
use super::hud::HudHoverTooltip;

#[inline]
pub(super) fn tinted_image_node(handle: Handle<Image>, color: Color) -> ImageNode {
    let mut node = ImageNode::new(handle);
    node.color = color;
    node
}

/// Палитра «Тёмно-синий сланец и золото» для Chunky Game UI.
pub struct UiPalette;

impl UiPalette {
    pub const PANEL_BG: Color = Color::srgb_u8(0x14, 0x1D, 0x2E);
    pub const PANEL_HEADER: Color = Color::srgb_u8(0x0D, 0x15, 0x24);
    pub const PANEL_SUBTLE: Color = Color::srgb_u8(0x1B, 0x27, 0x3D);
    pub const CARD_BG: Color = Color::srgb_u8(0x1F, 0x2D, 0x46);
    pub const CARD_SUBTLE: Color = Color::srgb_u8(0x27, 0x38, 0x54);
    pub const CARD_GOLD: Color = Color::srgb_u8(0x30, 0x27, 0x18);
    pub const CARD_SUCCESS: Color = Color::srgb_u8(0x15, 0x36, 0x2C);
    pub const CARD_DANGER: Color = Color::srgb_u8(0x3B, 0x1E, 0x26);
    pub const CARD_INFO: Color = Color::srgb_u8(0x18, 0x2F, 0x4D);
    pub const CARD_MYTHIC: Color = Color::srgb_u8(0x2B, 0x1E, 0x47);

    pub const BORDER_GOLD: Color = Color::srgb_u8(0xF5, 0xB8, 0x2E);
    pub const BORDER_WOOD: Color = Color::srgb_u8(0x3B, 0x4F, 0x72);
    pub const BORDER_GREEN: Color = Color::srgb_u8(0x38, 0xD3, 0x99);
    pub const BORDER_RED: Color = Color::srgb_u8(0xF4, 0x5B, 0x69);
    pub const BORDER_BLUE: Color = Color::srgb_u8(0x4F, 0xA8, 0xF5);

    pub const TEXT: Color = Color::srgb_u8(0xF8, 0xFA, 0xFC);
    pub const TEXT_MUTED: Color = Color::srgb_u8(0xB8, 0xC7, 0xDC);
    pub const ACCENT_GOLD: Color = Color::srgb_u8(0xF5, 0xB8, 0x2E);
    pub const ACCENT_GREEN: Color = Color::srgb_u8(0x4A, 0xDE, 0x80);
    pub const CRIT_GREEN: Color = Color::srgb_u8(0x68, 0xE3, 0x99);
    pub const ACCENT_TEAL: Color = Color::srgb_u8(0x4D, 0xD0, 0xE1);
    pub const ACCENT_RED: Color = Color::srgb_u8(0xFB, 0x71, 0x85);
    pub const ACCENT_BLUE: Color = Color::srgb_u8(0x60, 0xA5, 0xFA);
    pub const ACCENT_MYTHIC: Color = Color::srgb_u8(0xD8, 0x96, 0xFF);
    pub const POLLEN_WHITE: Color = Color::srgb_u8(0xF1, 0xF5, 0xF9);
    pub const POLLEN_BLUE: Color = Color::srgb_u8(0x60, 0xA5, 0xFA);
    pub const POLLEN_RED: Color = Color::srgb_u8(0xFB, 0x71, 0x85);

    pub const BTN_BUY_BG: Color = Color::srgb_u8(0xF5, 0xB8, 0x2E);
    pub const BTN_BUY_BORDER: Color = Color::srgb_u8(0xB4, 0x6A, 0x08);
    pub const BTN_BUY_TEXT: Color = Color::srgb_u8(0x0B, 0x12, 0x20);

    pub const BTN_PRIMARY_BG: Color = Color::srgb_u8(0x24, 0x8A, 0x5B);
    pub const BTN_PRIMARY_BORDER: Color = Color::srgb_u8(0x16, 0x5A, 0x3B);

    pub const BTN_INFO_BG: Color = Color::srgb_u8(0x28, 0x5B, 0x9E);
    pub const BTN_INFO_BORDER: Color = Color::srgb_u8(0x1A, 0x3D, 0x6E);

    pub const BTN_DANGER_BG: Color = Color::srgb_u8(0xB8, 0x38, 0x45);
    pub const BTN_DANGER_BORDER: Color = Color::srgb_u8(0x7A, 0x1E, 0x28);

    pub const BTN_GHOST_BG: Color = Color::srgb_u8(0x22, 0x30, 0x48);
    pub const BTN_GHOST_BORDER: Color = Color::srgb_u8(0x3B, 0x4F, 0x72);

    pub const BTN_DISABLED_BG: Color = Color::srgb_u8(0x18, 0x22, 0x34);
    pub const BTN_DISABLED_BORDER: Color = Color::srgb_u8(0x26, 0x34, 0x4E);
    pub const BTN_DISABLED_TEXT: Color = Color::srgb_u8(0x88, 0x99, 0xB3);

    pub const BACKDROP: Color = Color::srgba(0.03, 0.05, 0.09, 0.78);
    pub const HUD_GLASS: Color = Color::srgba(0.07, 0.11, 0.19, 0.92);

    // Палитра Slate-Navy & Gold для боковых меню и HUD
    pub const BSS_NAV_BG: Color = Color::srgb_u8(0x1B, 0x28, 0x40);
    pub const BSS_NAV_ACTIVE_BG: Color = Color::srgb_u8(0x2D, 0x42, 0x66);
    pub const BSS_NAV_ICON: Color = Color::srgb_u8(0xF5, 0xB8, 0x2E);
    pub const BSS_NAV_BORDER: Color = Color::srgb_u8(0x47, 0x5E, 0x84);

    pub const BSS_DRAWER_SWARM: Color = Color::srgb_u8(0x1C, 0x26, 0x3B);
    pub const BSS_DRAWER_INDEX: Color = Color::srgb_u8(0x1A, 0x24, 0x38);
    pub const BSS_DRAWER_SHOP: Color = Color::srgb_u8(0x17, 0x29, 0x38);
    pub const BSS_DRAWER_INV: Color = Color::srgb_u8(0x1A, 0x26, 0x3B);
    pub const BSS_DRAWER_MAP: Color = Color::srgb_u8(0x17, 0x26, 0x3D);
    pub const BSS_DRAWER_RANKS: Color = Color::srgb_u8(0x1C, 0x24, 0x3B);
    pub const BSS_DRAWER_BORDER: Color = Color::srgba(0.96, 0.72, 0.18, 0.75);

    pub const BSS_CARD_BG: Color = Color::srgb_u8(0x1F, 0x2D, 0x46);
    pub const BSS_CARD_SUBTLE: Color = Color::srgb_u8(0x27, 0x38, 0x54);
    pub const BSS_CARD_ACTIVE: Color = Color::srgb_u8(0x15, 0x38, 0x2E);
    pub const BSS_CARD_MASTER: Color = THEME.ui_design.bss_card_master_bg;
    pub const BSS_CARD_GRANDMASTER: Color = THEME.ui_design.bss_card_grandmaster_bg;
    pub const BSS_CARD_GOLD: Color = Color::srgb_u8(0x30, 0x27, 0x18);
    pub const BSS_CARD_BORDER: Color = Color::srgb_u8(0x3B, 0x4F, 0x72);
    pub const BSS_HEADER_STRIP: Color = Color::srgb_u8(0x14, 0x1F, 0x33);

    pub const BSS_TEXT_DARK: Color = Color::srgb_u8(0xF8, 0xFA, 0xFC);
    pub const BSS_TEXT_MUTED: Color = Color::srgb_u8(0xB8, 0xC7, 0xDC);

    pub const BSS_BAR_TRACK: Color = Color::srgb_u8(0x12, 0x1B, 0x2B);
    pub const BSS_BAR_FILL: Color = Color::srgb_u8(0x24, 0x8F, 0x5C);
    pub const BSS_BAR_TEXT: Color = Color::srgb_u8(0x0B, 0x12, 0x20);

    pub const BSS_TIER_CADET: Color = Color::srgb_u8(0x94, 0xA3, 0xB8);
    pub const BSS_TIER_HOTSHOT: Color = Color::srgb_u8(0x60, 0xA5, 0xFA);
    pub const BSS_TIER_ACE: Color = Color::srgb_u8(0xF5, 0xB8, 0x2E);
    pub const BSS_TIER_MASTER: Color = Color::srgb_u8(0x22, 0xD3, 0xEE);
    pub const BSS_TIER_GRANDMASTER: Color = Color::srgb_u8(0x4A, 0xDE, 0x80);
    pub const BSS_TIER_LOCKED: Color = Color::srgb_u8(0x64, 0x74, 0x8B);

    pub const BSS_TOOLTIP_BG: Color = Color::srgb_u8(0x0B, 0x11, 0x1D);
    pub const BSS_HUD_CHIP_BG: Color =
        Color::srgba(13.0 / 255.0, 21.0 / 255.0, 36.0 / 255.0, 0.92);
    pub const BSS_PILL_GOLD: Color = Color::srgb_u8(0xF5, 0xB8, 0x2E);
    pub const BSS_PILL_MINT: Color = Color::srgb_u8(0x6E, 0xE7, 0xB7);
    pub const BSS_OFF_BADGE: Color = Color::srgb_u8(0xEF, 0x44, 0x44);
}

pub fn pollen_color_ui(c: roymed_core::types::PollenColor) -> Color {
    match c {
        roymed_core::types::PollenColor::White => UiPalette::POLLEN_WHITE,
        roymed_core::types::PollenColor::Blue => UiPalette::POLLEN_BLUE,
        roymed_core::types::PollenColor::Red => UiPalette::POLLEN_RED,
    }
}

pub fn dominant_color_ui(c: roymed_core::types::DominantColor) -> Color {
    match c {
        roymed_core::types::DominantColor::White => UiPalette::POLLEN_WHITE,
        roymed_core::types::DominantColor::Blue => UiPalette::POLLEN_BLUE,
        roymed_core::types::DominantColor::Red => UiPalette::POLLEN_RED,
        roymed_core::types::DominantColor::Mixed => UiPalette::ACCENT_GOLD,
    }
}

pub fn bee_color_ui(c: roymed_core::types::BeeColor) -> Color {
    match c {
        roymed_core::types::BeeColor::White => UiPalette::POLLEN_WHITE,
        roymed_core::types::BeeColor::Blue => UiPalette::POLLEN_BLUE,
        roymed_core::types::BeeColor::Red => UiPalette::POLLEN_RED,
        roymed_core::types::BeeColor::Neutral => UiPalette::ACCENT_GOLD,
    }
}

/// Единая цветовая шкала редкостей для всех окон (улей, индекс, инкубация, сувениры).
pub fn rarity_color(rarity: RarityTier) -> Color {
    let d = THEME.ui_design;
    match rarity {
        RarityTier::Common => d.rarity_common,
        RarityTier::Rare => d.rarity_rare,
        RarityTier::Epic => d.rarity_epic,
        RarityTier::Legendary => d.rarity_legendary,
        RarityTier::Mythic => d.rarity_mythic,
        RarityTier::Event => d.rarity_event,
    }
}

/// Приглушённый фон карточек под редкость пчелы.
pub fn rarity_card_bg(rarity: RarityTier) -> Color {
    let d = THEME.ui_design;
    match rarity {
        RarityTier::Common => d.rarity_bg_common,
        RarityTier::Rare => d.rarity_bg_rare,
        RarityTier::Epic => d.rarity_bg_epic,
        RarityTier::Legendary => d.rarity_bg_legendary,
        RarityTier::Mythic => d.rarity_bg_mythic,
        RarityTier::Event => d.rarity_bg_event,
    }
}

/// Вычисляет адаптивный `UiScale` по высоте окна (эталон 1080p).
pub fn compute_ui_scale_for_height(height_px: f32) -> f32 {
    if !height_px.is_finite() || height_px <= 0.0 {
        return 1.0;
    }
    let d = THEME.ui_design;
    (height_px / d.ui_ref_height).clamp(d.ui_scale_min, d.ui_scale_max)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BtnVariant {
    Primary,
    Buy,
    Info,
    Danger,
    Ghost,
    Disabled,
    BssLight,
    BssActive,
    BssBuyGold,
    BssMint,
}

impl BtnVariant {
    pub fn colors(self) -> (Color, Color, Color) {
        match self {
            BtnVariant::Primary => (
                UiPalette::BTN_PRIMARY_BG,
                UiPalette::BTN_PRIMARY_BORDER,
                UiPalette::TEXT,
            ),
            BtnVariant::Buy => (
                UiPalette::BTN_BUY_BG,
                UiPalette::BTN_BUY_BORDER,
                UiPalette::BTN_BUY_TEXT,
            ),
            BtnVariant::Info => (
                UiPalette::BTN_INFO_BG,
                UiPalette::BTN_INFO_BORDER,
                UiPalette::TEXT,
            ),
            BtnVariant::Danger => (
                UiPalette::BTN_DANGER_BG,
                UiPalette::BTN_DANGER_BORDER,
                UiPalette::TEXT,
            ),
            BtnVariant::Ghost => (
                UiPalette::BTN_GHOST_BG,
                UiPalette::BTN_GHOST_BORDER,
                UiPalette::TEXT,
            ),
            BtnVariant::Disabled => (
                UiPalette::BTN_DISABLED_BG,
                UiPalette::BTN_DISABLED_BORDER,
                UiPalette::BTN_DISABLED_TEXT,
            ),
            BtnVariant::BssLight => (
                UiPalette::BSS_CARD_SUBTLE,
                UiPalette::BSS_CARD_BORDER,
                UiPalette::TEXT,
            ),
            BtnVariant::BssActive => (
                UiPalette::BSS_NAV_ACTIVE_BG,
                UiPalette::BORDER_GOLD,
                UiPalette::TEXT,
            ),
            BtnVariant::BssBuyGold => (
                UiPalette::BSS_PILL_GOLD,
                Color::srgb_u8(0xB4, 0x6A, 0x08),
                UiPalette::BSS_BAR_TEXT,
            ),
            BtnVariant::BssMint => (
                UiPalette::BSS_PILL_MINT,
                Color::srgb_u8(0x05, 0x96, 0x69),
                UiPalette::BSS_BAR_TEXT,
            ),
        }
    }
}

/// Текущая epoch-метка в миллисекундах.
pub fn now_epoch_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(1_700_000_000_000, |d| d.as_millis() as u64)
}

pub fn amulet_short_glyph(kind: AmuletKind) -> &'static str {
    match kind {
        AmuletKind::Star => "STR",
        AmuletKind::Moon => "MON",
        AmuletKind::KingBeetle => "KBG",
        AmuletKind::StickBug => "STK",
        AmuletKind::Cog => "COG",
        AmuletKind::Ant => "ANT",
        AmuletKind::Shell => "SHL",
    }
}

pub fn format_amulet_bonus_lines(
    bonuses: &PartialAmuletBonuses,
    lang: AppLanguage,
) -> Vec<(String, Color)> {
    let mut lines = Vec::new();
    let mut push = |val: Option<f64>, ru: &str, en: &str, color: Color| {
        if let Some(v) = val {
            if v.abs() > 1e-6 && !v.is_nan() {
                let pct = v * 100.0;
                let label = pick(lang, ru, en);
                let formatted = if (pct - pct.round()).abs() >= 0.05 {
                    format!("+{pct:.1}% {label}")
                } else {
                    format!("+{:.0}% {label}", pct.round())
                };
                lines.push((formatted, color));
            }
        }
    };

    push(bonuses.capacity_bonus, "Вместимость", "Capacity", UiPalette::ACCENT_GOLD);
    push(bonuses.pollen_bonus, "Вся пыльца", "Total Pollen", UiPalette::ACCENT_GOLD);
    push(bonuses.white_pollen_bonus, "Белая пыльца", "White Pollen", UiPalette::POLLEN_WHITE);
    push(bonuses.blue_pollen_bonus, "Синяя пыльца", "Blue Pollen", UiPalette::POLLEN_BLUE);
    push(bonuses.red_pollen_bonus, "Красная пыльца", "Red Pollen", UiPalette::POLLEN_RED);
    push(bonuses.convert_bonus, "Конверсия мёда", "Convert Rate", UiPalette::ACCENT_GOLD);
    push(bonuses.attack_bonus, "Атака пчёл", "Bee Attack", UiPalette::ACCENT_RED);
    push(bonuses.defense_bonus, "Защита", "Defense", UiPalette::ACCENT_GREEN);
    push(bonuses.speed_bonus, "Скорость", "Move Speed", UiPalette::ACCENT_BLUE);
    push(bonuses.crit_chance_bonus, "Шанс крита", "Crit Chance", UiPalette::CRIT_GREEN);
    push(bonuses.crit_power_bonus, "Сила крита", "Crit Power", UiPalette::CRIT_GREEN);
    push(bonuses.instant_convert_ratio, "Мгновенный мёд", "Instant Honey", UiPalette::ACCENT_GOLD);

    if lines.is_empty() {
        lines.push((
            pick(lang, "Нет активных бонусов", "No active bonuses").to_string(),
            UiPalette::TEXT_MUTED,
        ));
    }
    lines
}

/// Путь локального файла сохранения.
pub fn local_save_file_path() -> PathBuf {
    PathBuf::from(format!("{SAVE_STORAGE_KEY}.json"))
}

/// Загружает сохранение с диска (если есть), применяет оффлайн-прогресс.
pub fn load_save_from_disk(
    catalog: &GameCatalog,
    now_ms: u64,
) -> (GameSaveState, bool, Option<OfflineSummary>) {
    let path = local_save_file_path();
    let Ok(raw) = std::fs::read_to_string(path) else {
        return (create_initial_save_state(catalog, now_ms), false, None);
    };
    let parsed = deserialize_save_state(catalog, Some(&raw));
    let progressed = apply_offline_progress(catalog, &parsed, now_ms);
    let summary = compute_offline_summary(catalog, &parsed, &progressed, now_ms);
    let has_saved = progressed.stats.total_pollen > 0.0 || progressed.honey > 0.0;
    (progressed, has_saved, summary)
}

/// Сохраняет текущее состояние в локальный JSON-файл.
pub fn save_state_to_disk(
    catalog: &GameCatalog,
    state: &GameSaveState,
    now_ms: u64,
) -> Result<String, String> {
    let json =
        serialize_save_state(catalog, state, now_ms).map_err(|e| format!("Serialize error: {e}"))?;
    let path = local_save_file_path();
    std::fs::write(&path, &json).map_err(|e| format!("Write error: {e}"))?;
    Ok(path.display().to_string())
}

pub fn export_save_file_path() -> PathBuf {
    PathBuf::from("roymed_export.json")
}

pub fn import_save_file_path() -> PathBuf {
    PathBuf::from("roymed_import.json")
}

pub fn write_text_to_clipboard(text: &str) -> bool {
    use std::io::Write;
    use std::process::{Command, Stdio};

    let candidates: &[(&str, &[&str])] = if cfg!(target_os = "windows") {
        &[("clip", &[])]
    } else if cfg!(target_os = "macos") {
        &[("pbcopy", &[])]
    } else {
        &[
            ("wl-copy", &[]),
            ("xclip", &["-selection", "clipboard"]),
            ("xsel", &["--clipboard", "--input"]),
        ]
    };

    for (prog, args) in candidates {
        if let Ok(mut child) = Command::new(prog)
            .args(*args)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
        {
            if let Some(mut stdin) = child.stdin.take() {
                if stdin.write_all(text.as_bytes()).is_ok() {
                    drop(stdin);
                    if child.wait().is_ok_and(|s| s.success()) {
                        return true;
                    }
                }
            }
        }
    }
    false
}

pub fn read_save_from_clipboard() -> Result<String, String> {
    use std::process::Command;

    let candidates: &[(&str, &[&str])] = if cfg!(target_os = "windows") {
        &[(
            "powershell",
            &["-NoProfile", "-Command", "Get-Clipboard -Raw"],
        )]
    } else if cfg!(target_os = "macos") {
        &[("pbpaste", &[])]
    } else {
        &[
            ("wl-paste", &["-n"]),
            ("xclip", &["-o", "-selection", "clipboard"]),
            ("xsel", &["--clipboard", "--output"]),
        ]
    };

    for (prog, args) in candidates {
        if let Ok(out) = Command::new(prog).args(*args).output() {
            if out.status.success() {
                let txt = String::from_utf8_lossy(&out.stdout).trim().to_string();
                if !txt.is_empty() {
                    return Ok(txt);
                }
            }
        }
    }
    Err("Clipboard unavailable or empty".to_string())
}

pub fn export_save_to_file_and_clipboard(
    catalog: &GameCatalog,
    state: &GameSaveState,
    now_ms: u64,
) -> Result<(String, bool), String> {
    let json =
        serialize_save_state(catalog, state, now_ms).map_err(|e| format!("Serialize error: {e}"))?;
    let path = export_save_file_path();
    std::fs::write(&path, &json).map_err(|e| format!("Write error: {e}"))?;
    let copied = write_text_to_clipboard(&json);
    Ok((path.display().to_string(), copied))
}

pub fn read_import_file_text() -> Result<(String, String), String> {
    for path in [
        import_save_file_path(),
        export_save_file_path(),
        local_save_file_path(),
    ] {
        if let Ok(raw) = std::fs::read_to_string(&path) {
            if !raw.trim().is_empty() {
                return Ok((path.display().to_string(), raw));
            }
        }
    }
    Err("roymed_import.json not found".to_string())
}

#[derive(Component, Clone, Copy)]
pub struct ButtonBaseBg(pub Color);

/// Вычисляет цвет текста для UI-подсказок на базе THEME.
pub fn text_style(size: f32, color: Color) -> (TextFont, TextColor) {
    (
        TextFont {
            font_size: FontSize::Px(size),
            ..default()
        },
        TextColor(color),
    )
}

/// Вспомогательный конструктор текстового узла без схлопывания ширины до одного слова.
pub fn spawn_label(parent: &mut ChildSpawnerCommands, text: impl Into<String>, size: f32, color: Color) {
    parent.spawn((
        Text::new(text.into()),
        TextFont {
            font_size: FontSize::Px(size),
            ..default()
        },
        TextColor(color),
    ));
}

/// Текстовый узел с контролируемым переносом по ширине родительского контейнера (100%).
pub fn spawn_label_wrap(
    parent: &mut ChildSpawnerCommands,
    text: impl Into<String>,
    size: f32,
    color: Color,
) {
    parent.spawn((
        Node {
            width: Val::Percent(100.0),
            min_width: Val::Px(0.0),
            flex_shrink: 1.0,
            ..default()
        },
        Text::new(text.into()),
        TextFont {
            font_size: FontSize::Px(size),
            ..default()
        },
        TextColor(color),
        TextLayout::new(Justify::Left, LineBreak::WordBoundary),
    ));
}

/// Определяет семантический цвет строки характеристики по ключевым словам (RU/EN).
pub fn classify_stat_line_color(line: &str) -> Color {
    let low = line.to_lowercase();
    let is_red = low.contains("красн") || low.contains("red");
    let is_blue = low.contains("син")
        || low.contains("голуб")
        || low.contains("blue")
        || low.contains("azure");
    let is_white = low.contains("бел") || low.contains("white");
    let has_pollen_ctx = low.contains("пыльц")
        || low.contains("pollen")
        || low.contains("ветк")
        || low.contains("branch")
        || low.contains("экстр")
        || low.contains("extract")
        || low.contains("бомб")
        || low.contains("bomb")
        || low.contains("способ")
        || low.contains("ability")
        || low.contains("драйв")
        || low.contains("drive");

    if is_red && has_pollen_ctx {
        return UiPalette::POLLEN_RED;
    }
    if is_blue && has_pollen_ctx {
        return UiPalette::POLLEN_BLUE;
    }
    if is_white && has_pollen_ctx {
        return UiPalette::POLLEN_WHITE;
    }
    if low.contains("крит") || low.contains("crit") {
        return UiPalette::CRIT_GREEN;
    }
    if low.contains("скорост") || low.contains("speed") || low.contains("move") || low.contains("цикл") {
        return UiPalette::ACCENT_BLUE;
    }
    if low.contains("атак") || low.contains("урон") || low.contains("attack") || low.contains("damage") || low.contains("atk") {
        return UiPalette::ACCENT_RED;
    }
    if low.contains("защит") || low.contains("defense") || low.contains("def") {
        return UiPalette::ACCENT_GREEN;
    }
    if low.contains("вмест")
        || low.contains("capacity")
        || low.contains("конвер")
        || low.contains("перераб")
        || low.contains("convert")
        || low.contains("мёд")
        || low.contains("мед")
        || low.contains("honey")
        || low.contains("мгнов")
        || low.contains("instant")
        || low.contains("пыльц")
        || low.contains("pollen")
        || low.contains("сбор")
        || low.contains("gather")
    {
        return UiPalette::ACCENT_GOLD;
    }
    if line.contains('+') || line.contains('%') {
        UiPalette::TEXT
    } else {
        UiPalette::BSS_TEXT_MUTED
    }
}

fn split_conjunction_bonuses(segment: &str, out: &mut Vec<String>) {
    let mut rest = segment.trim();
    for sep in [" & ", " и "] {
        if let Some(idx) = rest.find(sep) {
            let left = rest[..idx].trim();
            let right = rest[idx + sep.len()..].trim();
            if right.starts_with('+')
                || right.starts_with('-')
                || right.chars().next().is_some_and(|c| c.is_ascii_digit())
            {
                if !left.is_empty() {
                    out.push(left.to_string());
                }
                split_conjunction_bonuses(right, out);
                return;
            }
        }
    }
    if !rest.is_empty() {
        rest = rest.trim_end_matches('.');
        if !rest.is_empty() {
            out.push(rest.to_string());
        }
    }
}

/// Разбивает описание предмета или характеристики на отдельные строки с цветовым выделением ключевых слов.
pub fn parse_colored_stat_lines(raw: &str) -> Vec<(String, Color)> {
    let mut clauses: Vec<String> = Vec::new();
    for nl_part in raw.split('\n') {
        for pipe_part in nl_part.split(" | ") {
            for semi_part in pipe_part.split("; ") {
                let trimmed = semi_part.trim();
                if trimmed.is_empty() {
                    continue;
                }
                let colon_split = trimmed.find(": ").and_then(|pos| {
                    let left = trimmed[..pos].trim();
                    let right = trimmed[pos + 2..].trim();
                    if !left.is_empty() && (right.contains('+') || right.contains('%')) {
                        Some((left, right))
                    } else {
                        None
                    }
                });
                if let Some((header, body)) = colon_split {
                    clauses.push(header.trim_end_matches('.').to_string());
                    for comma_part in body.split(", ") {
                        split_conjunction_bonuses(comma_part, &mut clauses);
                    }
                } else {
                    for comma_part in trimmed.split(", ") {
                        split_conjunction_bonuses(comma_part, &mut clauses);
                    }
                }
            }
        }
    }
    clauses
        .into_iter()
        .filter(|s| !s.trim().is_empty())
        .map(|s| {
            let col = classify_stat_line_color(&s);
            (s, col)
        })
        .collect()
}

/// Рендерит характеристики или описание построчно с семантическими цветами (в стиле магазина BSS).
pub fn spawn_colored_stat_lines(
    parent: &mut ChildSpawnerCommands,
    raw: &str,
    font_size: f32,
    centered: bool,
) {
    let lines = parse_colored_stat_lines(raw);
    if lines.is_empty() {
        return;
    }
    let justify = if centered { Justify::Center } else { Justify::Left };
    let align = if centered {
        AlignItems::Center
    } else {
        AlignItems::FlexStart
    };
    parent
        .spawn(Node {
            width: Val::Percent(100.0),
            min_width: Val::Px(0.0),
            flex_direction: FlexDirection::Column,
            align_items: align,
            row_gap: Val::Px(2.0),
            ..default()
        })
        .with_children(|col| {
            for (line, color) in lines {
                col.spawn((
                    Node {
                        width: Val::Percent(100.0),
                        min_width: Val::Px(0.0),
                        flex_shrink: 1.0,
                        ..default()
                    },
                    Text::new(line),
                    TextFont {
                        font_size: FontSize::Px(font_size),
                        ..default()
                    },
                    TextColor(color),
                    TextLayout::new(justify, LineBreak::WordBoundary),
                ));
            }
        });
}

/// Текстовый узел с читаемой тенью (для крупных чисел HUD, заголовков и портретных меток).
pub fn spawn_label_shadowed(
    parent: &mut ChildSpawnerCommands,
    text: impl Into<String>,
    size: f32,
    color: Color,
) {
    parent.spawn((
        Text::new(text.into()),
        TextFont {
            font_size: FontSize::Px(size),
            ..default()
        },
        TextColor(color),
        TextShadow {
            offset: Vec2::new(1.5, 1.5),
            color: Color::srgba(0.05, 0.03, 0.02, 0.92),
        },
    ));
}

/// Компактный ключевой стат-тайл для карточек пчёл и сводок.
pub fn spawn_key_stat_tile(
    parent: &mut ChildSpawnerCommands,
    label: impl Into<String>,
    value: impl Into<String>,
    accent: Color,
) {
    parent
        .spawn((
            Node {
                flex_grow: 1.0,
                flex_basis: Val::Px(104.0),
                min_width: Val::Px(104.0),
                flex_direction: FlexDirection::Column,
                padding: UiRect::axes(Val::Px(THEME.ui_design.space_2), Val::Px(6.0)),
                row_gap: Val::Px(2.0),
                border: UiRect::all(Val::Px(1.5)),
                border_radius: BorderRadius::all(Val::Px(THEME.ui_design.radius_sm)),
                ..default()
            },
            BackgroundColor(UiPalette::PANEL_HEADER),
            BorderColor::all(UiPalette::BORDER_WOOD),
        ))
        .with_children(|tile| {
            spawn_label(tile, label, THEME.ui_design.font_xs, UiPalette::TEXT_MUTED);
            spawn_label_shadowed(tile, value, THEME.ui_design.font_subtitle, accent);
        });
}

fn mix_ui_color(a: Color, b: Color, t: f32) -> Color {
    let sa = Srgba::from(a);
    let sb = Srgba::from(b);
    let k = t.clamp(0.0, 1.0);
    Color::srgba(
        sa.red + (sb.red - sa.red) * k,
        sa.green + (sb.green - sa.green) * k,
        sa.blue + (sb.blue - sa.blue) * k,
        sa.alpha + (sb.alpha - sa.alpha) * k,
    )
}

/// Рендерит предзагруженный 3D-портрет 45° (3/4) в глубокой тёмной рамке `#0D1524`, либо фолбэк.
pub fn spawn_portrait_well(
    parent: &mut ChildSpawnerCommands,
    handle: Handle<Image>,
    size_px: f32,
    border_col: Color,
    is_highlighted: bool,
) {
    let s = size_px.max(20.0);
    let pad = (s * 0.04).clamp(1.5, 4.0);
    parent
        .spawn((
            Node {
                width: Val::Px(s),
                height: Val::Px(s),
                flex_shrink: 0.0,
                position_type: PositionType::Relative,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                padding: UiRect::all(Val::Px(pad)),
                overflow: Overflow::clip(),
                border: UiRect::all(Val::Px(if is_highlighted { 2.5 } else { 1.8 })),
                border_radius: BorderRadius::all(Val::Px(if s <= 32.0 {
                    6.0
                } else {
                    THEME.ui_design.radius_md
                })),
                ..default()
            },
            BackgroundColor(UiPalette::PANEL_HEADER),
            BorderColor::all(border_col),
        ))
        .with_children(|well| {
            well.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(2.0),
                    right: Val::Px(2.0),
                    top: Val::Px(1.5),
                    height: Val::Px((s * 0.14).clamp(3.0, 9.0)),
                    border_radius: BorderRadius::all(Val::Px(3.0)),
                    ..default()
                },
                BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.07)),
            ));
            well.spawn((
                ImageNode::new(handle),
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Percent(100.0),
                    ..default()
                },
            ));
        });
}

/// Удобный помощник: рендерит 3D-портрет 45° из `StudioPortraitCache`, либо процедурный 2D-фолбэк.
pub fn spawn_3d_portrait_or_fallback(
    parent: &mut ChildSpawnerCommands,
    portraits: Option<&StudioPortraitCache>,
    key: PortraitKey,
    size_px: f32,
    border_col: Color,
    is_highlighted: bool,
    fallback: impl FnOnce(&mut ChildSpawnerCommands),
) {
    if let Some(handle) = portraits.and_then(|c| c.get(key)) {
        spawn_portrait_well(parent, handle, size_px, border_col, is_highlighted);
    } else {
        parent
            .spawn((
                Node {
                    width: Val::Px(size_px),
                    height: Val::Px(size_px),
                    flex_shrink: 0.0,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    border: UiRect::all(Val::Px(if is_highlighted { 2.5 } else { 1.8 })),
                    border_radius: BorderRadius::all(Val::Px(if size_px <= 32.0 {
                        6.0
                    } else {
                        THEME.ui_design.radius_md
                    })),
                    ..default()
                },
                BackgroundColor(UiPalette::PANEL_HEADER),
                BorderColor::all(border_col),
            ))
            .with_children(fallback);
    }
}

/// 3D-портрет пчелы 45° (3/4) в рамке редкости (или 2D-фолбэк при отсутствии кэша).
pub fn spawn_bee_portrait_3d(
    parent: &mut ChildSpawnerCommands,
    portraits: Option<&StudioPortraitCache>,
    sp: &BeeSpecies,
    is_gifted: bool,
    size_px: f32,
    artwork: Option<&UiArtworkCache>,
) {
    let rarity_col = rarity_color(sp.rarity);
    let border_col = if is_gifted {
        UiPalette::ACCENT_GOLD
    } else {
        rarity_col
    };
    if let Some(handle) = portraits.and_then(|c| c.get(PortraitKey::Bee(sp.id, is_gifted))) {
        let s = size_px.max(20.0);
        let pad = (s * 0.04).clamp(1.5, 4.0);
        parent
            .spawn((
                Node {
                    width: Val::Px(s),
                    height: Val::Px(s),
                    flex_shrink: 0.0,
                    position_type: PositionType::Relative,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    padding: UiRect::all(Val::Px(pad)),
                    overflow: Overflow::clip(),
                    border: UiRect::all(Val::Px(if is_gifted { 2.5 } else { 1.8 })),
                    border_radius: BorderRadius::all(Val::Px(if s <= 32.0 {
                        6.0
                    } else {
                        THEME.ui_design.radius_md
                    })),
                    ..default()
                },
                BackgroundColor(UiPalette::PANEL_HEADER),
                BorderColor::all(border_col),
            ))
            .with_children(|well| {
                well.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(2.0),
                        right: Val::Px(2.0),
                        top: Val::Px(1.5),
                        height: Val::Px((s * 0.14).clamp(3.0, 9.0)),
                        border_radius: BorderRadius::all(Val::Px(3.0)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.07)),
                ));
                well.spawn((
                    ImageNode::new(handle),
                    Node {
                        width: Val::Percent(100.0),
                        height: Val::Percent(100.0),
                        ..default()
                    },
                ));
                if is_gifted {
                    if let Some(star_handle) = artwork.and_then(|a| a.icon(UiArtIcon::GiftedStar)) {
                        let star_sz = (s * 0.28).clamp(11.0, 18.0);
                        well.spawn((
                            Node {
                                position_type: PositionType::Absolute,
                                right: Val::Px(2.0),
                                top: Val::Px(2.0),
                                width: Val::Px(star_sz),
                                height: Val::Px(star_sz),
                                border_radius: BorderRadius::all(Val::Px(4.0)),
                                align_items: AlignItems::Center,
                                justify_content: JustifyContent::Center,
                                ..default()
                            },
                            BackgroundColor(UiPalette::PANEL_HEADER.with_alpha(0.88)),
                        ))
                        .with_children(|star| {
                            star.spawn((
                                ImageNode::new(star_handle),
                                Node {
                                    width: Val::Px(star_sz - 2.0),
                                    height: Val::Px(star_sz - 2.0),
                                    ..default()
                                },
                            ));
                        });
                    } else {
                        well.spawn((
                            Node {
                                position_type: PositionType::Absolute,
                                right: Val::Px(2.0),
                                top: Val::Px(1.0),
                                padding: UiRect::axes(Val::Px(3.0), Val::Px(0.0)),
                                border_radius: BorderRadius::all(Val::Px(4.0)),
                                ..default()
                            },
                            BackgroundColor(UiPalette::PANEL_HEADER.with_alpha(0.92)),
                        ))
                        .with_children(|star| {
                            spawn_label_shadowed(
                                star,
                                "*",
                                (s * 0.24).clamp(10.0, 16.0),
                                UiPalette::ACCENT_GOLD,
                            );
                        });
                    }
                }
            });
    } else {
        spawn_bee_portrait(parent, sp, is_gifted, size_px, artwork);
    }
}

/// Стилизованный процедурный 2D-портрет пчелы в рамке редкости (крылья, усики, блик, глаза, аксессуар вида).
pub fn spawn_bee_portrait(
    parent: &mut ChildSpawnerCommands,
    sp: &BeeSpecies,
    is_gifted: bool,
    size_px: f32,
    artwork: Option<&UiArtworkCache>,
) {
    let rarity_col = rarity_color(sp.rarity);
    let card_bg = rarity_card_bg(sp.rarity);
    let body_col = parse_theme_color_or(&sp.body_color, UiPalette::ACCENT_GOLD);
    let stripe_col = parse_theme_color_or(&sp.stripe_color, UiPalette::PANEL_HEADER);
    let accent_col = parse_theme_color_or(&sp.accent_color, rarity_col);
    let border_col = if is_gifted {
        UiPalette::ACCENT_GOLD
    } else {
        rarity_col
    };
    let wing_col = THEME.ui.cream_text.with_alpha(0.78);
    let gloss_col = mix_ui_color(body_col, Color::WHITE, 0.45);
    let cheek_col = THEME.characters.cheek_blush.with_alpha(0.85);
    let glint_col = THEME.characters.eye_glint;

    let body_w = (size_px * 0.62).max(20.0);
    let body_h = (size_px * 0.44).max(15.0);
    let wing_w = (size_px * 0.25).max(8.0);
    let wing_h = (size_px * 0.22).max(7.0);

    parent
        .spawn((
            Node {
                width: Val::Px(size_px),
                height: Val::Px(size_px),
                flex_shrink: 0.0,
                position_type: PositionType::Relative,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                overflow: Overflow::clip(),
                border: UiRect::all(Val::Px(if is_gifted { 2.5 } else { 2.0 })),
                border_radius: BorderRadius::all(Val::Px(THEME.ui_design.radius_md)),
                ..default()
            },
            BackgroundColor(card_bg),
            BorderColor::all(border_col),
        ))
        .with_children(|frame| {
            // Верхний мягкий глянцевый блик рамки портрета
            frame.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(3.0),
                    right: Val::Px(3.0),
                    top: Val::Px(2.0),
                    height: Val::Px((size_px * 0.16).max(5.0)),
                    border_radius: BorderRadius::all(Val::Px(4.0)),
                    ..default()
                },
                BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.08)),
            ));

            // Пара полупрозрачных крылышек за корпусом
            for dx in [-0.14_f32, 0.04_f32] {
                frame.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(size_px * (0.42 + dx)),
                        top: Val::Px(size_px * 0.14),
                        width: Val::Px(wing_w),
                        height: Val::Px(wing_h),
                        border: UiRect::all(Val::Px(1.0)),
                        border_radius: BorderRadius::all(Val::Px(wing_h * 0.5)),
                        ..default()
                    },
                    BackgroundColor(wing_col),
                    BorderColor::all(Color::srgba(1.0, 1.0, 1.0, 0.55)),
                ));
            }

            // Пара усиков с капельками на голове
            for ant_x in [0.56_f32, 0.68_f32] {
                frame.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(size_px * ant_x),
                        top: Val::Px(size_px * 0.21),
                        width: Val::Px(1.6),
                        height: Val::Px((size_px * 0.14).max(4.0)),
                        ..default()
                    },
                    BackgroundColor(UiPalette::PANEL_HEADER),
                ));
                frame.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(size_px * ant_x - 1.2),
                        top: Val::Px(size_px * 0.18),
                        width: Val::Px(3.8),
                        height: Val::Px(3.8),
                        border_radius: BorderRadius::all(Val::Px(2.0)),
                        ..default()
                    },
                    BackgroundColor(accent_col),
                ));
            }

            // Основной округлый корпус пчелы с глянцевой спинкой, полосами и мордочкой
            frame
                .spawn((
                    Node {
                        position_type: PositionType::Relative,
                        margin: UiRect::top(Val::Px(size_px * 0.08)),
                        width: Val::Px(body_w),
                        height: Val::Px(body_h),
                        border: UiRect::all(Val::Px(1.5)),
                        border_radius: BorderRadius::all(Val::Px(body_h * 0.48)),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::SpaceBetween,
                        overflow: Overflow::clip(),
                        padding: UiRect::axes(Val::Px(3.0), Val::Px(0.0)),
                        ..default()
                    },
                    BackgroundColor(body_col),
                    BorderColor::all(UiPalette::PANEL_HEADER),
                ))
                .with_children(|body| {
                    // Верхний блик корпуса
                    body.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(body_w * 0.14),
                            right: Val::Px(body_w * 0.14),
                            top: Val::Px(1.5),
                            height: Val::Px((body_h * 0.24).max(3.0)),
                            border_radius: BorderRadius::all(Val::Px(3.0)),
                            ..default()
                        },
                        BackgroundColor(gloss_col.with_alpha(0.65)),
                    ));

                    // Двойная полоса пчелы
                    body.spawn(Node {
                        column_gap: Val::Px(2.0),
                        height: Val::Percent(100.0),
                        margin: UiRect::left(Val::Px(body_w * 0.08)),
                        ..default()
                    })
                    .with_children(|stripes| {
                        stripes.spawn((
                            Node {
                                width: Val::Px((body_w * 0.15).max(3.5)),
                                height: Val::Percent(100.0),
                                ..default()
                            },
                            BackgroundColor(stripe_col),
                        ));
                        stripes.spawn((
                            Node {
                                width: Val::Px((body_w * 0.12).max(3.0)),
                                height: Val::Percent(100.0),
                                ..default()
                            },
                            BackgroundColor(stripe_col),
                        ));
                    });

                    // Глазки с бликами + опциональный визор/румянец
                    body.spawn(Node {
                        position_type: PositionType::Relative,
                        column_gap: Val::Px(2.5),
                        align_items: AlignItems::Center,
                        margin: UiRect::right(Val::Px(2.0)),
                        ..default()
                    })
                    .with_children(|eyes| {
                        for _ in 0..2 {
                            eyes.spawn((
                                Node {
                                    width: Val::Px((size_px * 0.09).clamp(3.2, 5.5)),
                                    height: Val::Px((size_px * 0.11).clamp(4.0, 6.8)),
                                    border_radius: BorderRadius::all(Val::Px(3.0)),
                                    align_items: AlignItems::FlexStart,
                                    justify_content: JustifyContent::FlexStart,
                                    padding: UiRect::all(Val::Px(0.8)),
                                    ..default()
                                },
                                BackgroundColor(UiPalette::PANEL_HEADER),
                            ))
                            .with_children(|eye| {
                                eye.spawn((
                                    Node {
                                        width: Val::Px(1.8),
                                        height: Val::Px(1.8),
                                        border_radius: BorderRadius::all(Val::Px(1.0)),
                                        ..default()
                                    },
                                    BackgroundColor(glint_col),
                                ));
                            });
                        }

                        // Тёплый румянец под глазами
                        eyes.spawn((
                            Node {
                                position_type: PositionType::Absolute,
                                right: Val::Px(-1.0),
                                bottom: Val::Px(-3.0),
                                width: Val::Px(4.0),
                                height: Val::Px(2.4),
                                border_radius: BorderRadius::all(Val::Px(1.5)),
                                ..default()
                            },
                            BackgroundColor(cheek_col),
                        ));

                        // Очки / визоры конкретных видов
                        match sp.id {
                            BeeSpeciesId::Cool => {
                                eyes.spawn((
                                    Node {
                                        position_type: PositionType::Absolute,
                                        left: Val::Px(-1.5),
                                        right: Val::Px(-1.5),
                                        top: Val::Px(-0.5),
                                        height: Val::Px(5.2),
                                        border_radius: BorderRadius::all(Val::Px(1.5)),
                                        ..default()
                                    },
                                    BackgroundColor(Color::srgb_u8(0x11, 0x16, 0x1F)),
                                ));
                            }
                            BeeSpeciesId::Digital => {
                                eyes.spawn((
                                    Node {
                                        position_type: PositionType::Absolute,
                                        left: Val::Px(-1.5),
                                        right: Val::Px(-1.5),
                                        top: Val::Px(0.0),
                                        height: Val::Px(4.5),
                                        border_radius: BorderRadius::all(Val::Px(1.5)),
                                        ..default()
                                    },
                                    BackgroundColor(THEME.characters.crystal_cyan),
                                ));
                            }
                            BeeSpeciesId::Crimson | BeeSpeciesId::Cobalt => {
                                let vcol = if sp.id == BeeSpeciesId::Crimson {
                                    UiPalette::POLLEN_RED
                                } else {
                                    UiPalette::POLLEN_BLUE
                                };
                                eyes.spawn((
                                    Node {
                                        position_type: PositionType::Absolute,
                                        left: Val::Px(-1.5),
                                        right: Val::Px(-1.5),
                                        top: Val::Px(-0.5),
                                        height: Val::Px(4.5),
                                        border_radius: BorderRadius::all(Val::Px(2.0)),
                                        ..default()
                                    },
                                    BackgroundColor(vcol.with_alpha(0.88)),
                                ));
                            }
                            _ => {}
                        }
                    });
                });

            // Характерные головные уборы / короны / ушки видов поверх портрета
            match sp.id {
                BeeSpeciesId::Royal | BeeSpeciesId::Photon => {
                    let crown_col = if sp.id == BeeSpeciesId::Photon {
                        THEME.ui.cream_text
                    } else {
                        UiPalette::ACCENT_GOLD
                    };
                    frame.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(size_px * 0.44),
                            top: Val::Px(size_px * 0.22),
                            width: Val::Px((size_px * 0.24).max(10.0)),
                            height: Val::Px((size_px * 0.11).max(4.5)),
                            border: UiRect::all(Val::Px(1.0)),
                            border_radius: BorderRadius::all(Val::Px(2.0)),
                            ..default()
                        },
                        BackgroundColor(crown_col),
                        BorderColor::all(UiPalette::PANEL_HEADER),
                    ));
                }
                BeeSpeciesId::Music => {
                    frame.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(size_px * 0.46),
                            top: Val::Px(size_px * 0.24),
                            width: Val::Px((size_px * 0.22).max(9.0)),
                            height: Val::Px(3.5),
                            border_radius: BorderRadius::all(Val::Px(2.0)),
                            ..default()
                        },
                        BackgroundColor(THEME.characters.candy_mint),
                    ));
                }
                BeeSpeciesId::Tabby => {
                    for ex in [0.46_f32, 0.62_f32] {
                        frame.spawn((
                            Node {
                                position_type: PositionType::Absolute,
                                left: Val::Px(size_px * ex),
                                top: Val::Px(size_px * 0.25),
                                width: Val::Px(5.0),
                                height: Val::Px(5.0),
                                border_radius: BorderRadius::all(Val::Px(1.5)),
                                ..default()
                            },
                            BackgroundColor(UiPalette::ACCENT_GOLD),
                        ));
                    }
                }
                BeeSpeciesId::Bomber | BeeSpeciesId::Rascal | BeeSpeciesId::Festive => {
                    let cap_col = match sp.id {
                        BeeSpeciesId::Rascal => UiPalette::ACCENT_RED,
                        BeeSpeciesId::Festive => UiPalette::ACCENT_GREEN,
                        _ => UiPalette::PANEL_HEADER,
                    };
                    frame.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(size_px * 0.45),
                            top: Val::Px(size_px * 0.24),
                            width: Val::Px((size_px * 0.26).max(11.0)),
                            height: Val::Px((size_px * 0.10).max(4.5)),
                            border_radius: BorderRadius::all(Val::Px(3.0)),
                            ..default()
                        },
                        BackgroundColor(cap_col),
                    ));
                }
                BeeSpeciesId::Spicy => {
                    frame.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(size_px * 0.48),
                            top: Val::Px(size_px * 0.21),
                            width: Val::Px(7.0),
                            height: Val::Px(7.0),
                            border_radius: BorderRadius::all(Val::Px(3.5)),
                            ..default()
                        },
                        BackgroundColor(Color::srgb_u8(0xF9, 0x73, 0x16)),
                    ));
                }
                _ => {}
            }

            if is_gifted {
                if let Some(star_handle) = artwork.and_then(|a| a.icon(UiArtIcon::GiftedStar)) {
                    let star_sz = (size_px * 0.28).clamp(11.0, 18.0);
                    frame
                        .spawn((
                            Node {
                                position_type: PositionType::Absolute,
                                right: Val::Px(2.0),
                                top: Val::Px(2.0),
                                width: Val::Px(star_sz),
                                height: Val::Px(star_sz),
                                border_radius: BorderRadius::all(Val::Px(4.0)),
                                align_items: AlignItems::Center,
                                justify_content: JustifyContent::Center,
                                ..default()
                            },
                            BackgroundColor(UiPalette::PANEL_HEADER.with_alpha(0.85)),
                        ))
                        .with_children(|star| {
                            star.spawn((
                                ImageNode::new(star_handle),
                                Node {
                                    width: Val::Px(star_sz - 2.0),
                                    height: Val::Px(star_sz - 2.0),
                                    ..default()
                                },
                            ));
                        });
                } else {
                    frame
                        .spawn((
                            Node {
                                position_type: PositionType::Absolute,
                                right: Val::Px(2.0),
                                top: Val::Px(1.0),
                                padding: UiRect::axes(Val::Px(2.5), Val::Px(0.0)),
                                border_radius: BorderRadius::all(Val::Px(4.0)),
                                ..default()
                            },
                            BackgroundColor(UiPalette::PANEL_HEADER.with_alpha(0.85)),
                        ))
                        .with_children(|star| {
                            spawn_label_shadowed(
                                star,
                                "*",
                                THEME.ui_design.font_sm,
                                UiPalette::ACCENT_GOLD,
                            );
                        });
                }
            }
        });
}

/// Строит кнопку Chunky Game UI с привязанным `UiAction`.
pub fn spawn_action_button<A: Component>(
    parent: &mut ChildSpawnerCommands,
    action: A,
    label: impl Into<String>,
    variant: BtnVariant,
    font_size: f32,
    pad_x: f32,
    pad_y: f32,
) {
    let (bg, border, fg) = variant.colors();
    parent
        .spawn((
            UiButton,
            Hovered::default(),
            ButtonBaseBg(bg),
            UiTransform::default(),
            action,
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

/// Строит кнопку Chunky Game UI с кастомной процедурной 2D-иконкой слева от текста.
pub fn spawn_icon_action_button<A: Component>(
    parent: &mut ChildSpawnerCommands,
    action: A,
    label: impl Into<String>,
    variant: BtnVariant,
    font_size: f32,
    pad_x: f32,
    pad_y: f32,
    icon_builder: impl FnOnce(&mut ChildSpawnerCommands, Color),
) {
    let (bg, border, fg) = variant.colors();
    parent
        .spawn((
            UiButton,
            Hovered::default(),
            ButtonBaseBg(bg),
            UiTransform::default(),
            action,
            Node {
                padding: UiRect::axes(Val::Px(pad_x), Val::Px(pad_y)),
                border: UiRect::new(Val::Px(2.0), Val::Px(2.0), Val::Px(2.0), Val::Px(4.0)),
                border_radius: BorderRadius::all(Val::Px(THEME.ui_design.radius_md)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                column_gap: Val::Px(6.0),
                ..default()
            },
            BackgroundColor(bg),
            BorderColor::all(border),
        ))
        .with_children(|btn| {
            icon_builder(btn, fg);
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

/// Строит бейдж.
pub fn spawn_badge(
    parent: &mut ChildSpawnerCommands,
    label: impl Into<String>,
    bg: Color,
    border: Color,
    fg: Color,
    font_size: f32,
) {
    parent
        .spawn((
            Node {
                padding: UiRect::axes(Val::Px(THEME.ui_design.space_2), Val::Px(3.0)),
                border: UiRect::all(Val::Px(1.5)),
                border_radius: BorderRadius::all(Val::Px(THEME.ui_design.radius_sm)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(bg),
            BorderColor::all(border),
        ))
        .with_children(|b| {
            spawn_label(b, label, font_size, fg);
        });
}

/// Строит горизонтальную полосу прогресса.
pub fn spawn_progress_bar(
    parent: &mut ChildSpawnerCommands,
    ratio: f32,
    height_px: f32,
    fill_color: Color,
    bg_color: Color,
) {
    let pct = (ratio.clamp(0.0, 1.0)) * 100.0;
    parent
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Px(height_px),
                border: UiRect::all(Val::Px(1.5)),
                border_radius: BorderRadius::all(Val::Px(height_px * 0.5)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(bg_color),
            BorderColor::all(UiPalette::BORDER_WOOD),
        ))
        .with_children(|track| {
            track.spawn((
                Node {
                    width: Val::Percent(pct),
                    height: Val::Percent(100.0),
                    border_radius: BorderRadius::all(Val::Px(height_px * 0.5)),
                    ..default()
                },
                BackgroundColor(fill_color),
            ));
        });
}

/// Осветляет слишком тёмные акцентные цвета для чёткой читаемости на тёмно-синих сланцевых карточках (`#1F2D46`).
pub fn bss_readable_accent(color: Color) -> Color {
    let s = Srgba::from(color);
    let lum = 0.2126 * s.red + 0.7152 * s.green + 0.0722 * s.blue;
    if lum < 0.22 {
        mix_ui_color(color, Color::WHITE, 0.56)
    } else if lum < 0.36 {
        mix_ui_color(color, Color::WHITE, 0.34)
    } else {
        color
    }
}

/// Название и цвет ранга значка в стиле BSS по количеству полученных уровней (`0..=5`).
pub fn bss_badge_rank_meta(claimed_tier: u32, lang: AppLanguage) -> (&'static str, Color) {
    match claimed_tier {
        0 => (pick(lang, "Новичок", "Unranked"), UiPalette::BSS_TIER_LOCKED),
        1 => (pick(lang, "Кадет", "Cadet"), UiPalette::BSS_TIER_CADET),
        2 => (pick(lang, "Стрелок", "Hotshot"), UiPalette::BSS_TIER_HOTSHOT),
        3 => (pick(lang, "Ас", "Ace"), UiPalette::BSS_TIER_ACE),
        4 => (pick(lang, "Мастер", "Master"), UiPalette::BSS_TIER_MASTER),
        _ => (pick(lang, "Грандмастер", "Grandmaster"), UiPalette::BSS_TIER_GRANDMASTER),
    }
}

/// Фирменная кораллово-лаймовая полоса прогресса BSS с центрированным тёмным текстом.
pub fn spawn_bss_progress_bar(
    parent: &mut ChildSpawnerCommands,
    ratio: f32,
    height_px: f32,
    label_text: impl Into<String>,
    font_size: f32,
) {
    spawn_bss_badge_progress_bar(parent, ratio, height_px, label_text, None, font_size, None);
}

/// Полоса прогресса BSS с опциональной иконкой билета и наградой справа внутри бара.
pub fn spawn_bss_badge_progress_bar(
    parent: &mut ChildSpawnerCommands,
    ratio: f32,
    height_px: f32,
    label_text: impl Into<String>,
    reward_tickets: Option<String>,
    font_size: f32,
    artwork: Option<&UiArtworkCache>,
) {
    let clamped = ratio.clamp(0.0, 1.0);
    let pct = clamped * 100.0;
    let track_col = if clamped >= 0.999 {
        UiPalette::BSS_BAR_FILL
    } else {
        UiPalette::BSS_BAR_TRACK
    };
    let border_w = if height_px >= 30.0 { 1.5 } else { 1.0 };
    parent
        .spawn((
            Node {
                width: Val::Percent(100.0),
                min_height: Val::Px(height_px),
                position_type: PositionType::Relative,
                padding: UiRect::axes(Val::Px(8.0), Val::Px(3.0)),
                column_gap: Val::Px(6.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(Val::Px(border_w)),
                border_radius: BorderRadius::all(Val::Px(6.0)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(track_col),
            BorderColor::all(Color::srgba(0.06, 0.09, 0.12, 0.35)),
        ))
        .with_children(|bar| {
            if clamped > 0.0 && clamped < 0.999 {
                bar.spawn((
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
            }
            bar.spawn((
                Text::new(label_text.into()),
                TextFont {
                    font_size: FontSize::Px(font_size),
                    ..default()
                },
                TextColor(UiPalette::TEXT),
                TextShadow {
                    offset: Vec2::new(1.0, 1.0),
                    color: Color::srgba(0.03, 0.05, 0.10, 0.90),
                },
                TextLayout::justify(Justify::Center),
            ));
            if let Some(tkt_label) = reward_tickets {
                bar.spawn((
                    Node {
                        padding: UiRect::axes(Val::Px(6.0), Val::Px(1.5)),
                        column_gap: Val::Px(4.0),
                        align_items: AlignItems::Center,
                        border: UiRect::all(Val::Px(1.0)),
                        border_radius: BorderRadius::all(Val::Px(4.0)),
                        ..default()
                    },
                    BackgroundColor(UiPalette::PANEL_HEADER),
                    BorderColor::all(UiPalette::BORDER_GOLD),
                ))
                .with_children(|rew| {
                    spawn_ticket_icon(rew, (font_size + 2.0).max(13.0), artwork);
                    spawn_label_shadowed(rew, tkt_label, font_size - 0.5, UiPalette::ACCENT_GOLD);
                });
            }
        });
}

/// Компактная плашка-пилюля в стиле BSS (`Grandmaster`, `Master`, `+50%`).
pub fn spawn_bss_pill(
    parent: &mut ChildSpawnerCommands,
    text: impl Into<String>,
    bg: Color,
    fg: Color,
    font_size: f32,
) {
    parent
        .spawn((
            Node {
                flex_shrink: 0.0,
                padding: UiRect::axes(Val::Px(8.0), Val::Px(3.0)),
                border_radius: BorderRadius::all(Val::Px(4.0)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(bg),
        ))
        .with_children(|p| {
            spawn_label(p, text, font_size, fg);
        });
}

/// Интерактивный чекбокс `[x] Grid View` в стиле BSS.
pub fn spawn_bss_checkbox<A: Component>(
    parent: &mut ChildSpawnerCommands,
    action: A,
    checked: bool,
    label: impl Into<String>,
    label_color: Color,
    artwork: Option<&UiArtworkCache>,
) {
    let box_bg = if checked {
        UiPalette::ACCENT_GOLD
    } else {
        UiPalette::PANEL_HEADER
    };
    parent
        .spawn((
            UiButton,
            Hovered::default(),
            ButtonBaseBg(Color::NONE),
            UiTransform::default(),
            action,
            Node {
                column_gap: Val::Px(6.0),
                align_items: AlignItems::Center,
                padding: UiRect::axes(Val::Px(4.0), Val::Px(2.0)),
                ..default()
            },
            BackgroundColor(Color::NONE),
        ))
        .with_children(|row| {
            row.spawn((
                Node {
                    width: Val::Px(18.0),
                    height: Val::Px(18.0),
                    border: UiRect::all(Val::Px(1.5)),
                    border_radius: BorderRadius::all(Val::Px(4.0)),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                BackgroundColor(box_bg),
                BorderColor::all(UiPalette::BORDER_GOLD),
            ))
            .with_children(|bx| {
                if checked {
                    if let Some(tick_h) = artwork.and_then(|a| a.icon(UiArtIcon::CheckboxTick)) {
                        bx.spawn((
                            ImageNode::new(tick_h),
                            Node {
                                width: Val::Px(13.0),
                                height: Val::Px(13.0),
                                ..default()
                            },
                        ));
                    } else {
                        spawn_label(bx, "v", 11.5, UiPalette::BSS_BAR_TEXT);
                    }
                }
            });
            spawn_label(row, label, 12.5, label_color);
        });
}

#[derive(Clone, Copy)]
pub enum BssBadgeVisual {
    General(BadgeId, Color),
    Field(Color),
}

/// Круглая медаль значка BSS с цветным кольцом ранга, эмблемой из `artwork` и пчелиной печатью внизу.
pub fn spawn_bss_circle_badge(
    parent: &mut ChildSpawnerCommands,
    size_px: f32,
    claimed_tier: u32,
    accent: Color,
    visual: BssBadgeVisual,
    artwork: Option<&UiArtworkCache>,
) {
    let s = size_px.max(38.0);
    let (_, ring_col) = bss_badge_rank_meta(claimed_tier, AppLanguage::En);
    let inner_bg = match visual {
        BssBadgeVisual::General(_, c) => mix_ui_color(Color::srgb_u8(0x1E, 0x29, 0x3B), c, 0.34),
        BssBadgeVisual::Field(c) => mix_ui_color(Color::srgb_u8(0x16, 0x35, 0x24), c, 0.38),
    };
    parent
        .spawn((
            Node {
                width: Val::Px(s),
                height: Val::Px(s),
                flex_shrink: 0.0,
                position_type: PositionType::Relative,
                border: UiRect::all(Val::Px(4.0)),
                border_radius: BorderRadius::all(Val::Px(s * 0.5)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(inner_bg),
            BorderColor::all(ring_col),
        ))
        .with_children(|circle| {
            // Внутренний бликовый ободок
            circle.spawn((
                Node {
                    width: Val::Px(s * 0.74),
                    height: Val::Px(s * 0.74),
                    border: UiRect::all(Val::Px(1.5)),
                    border_radius: BorderRadius::all(Val::Px(s * 0.37)),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.24)),
                BorderColor::all(accent.with_alpha(0.68)),
            ))
            .with_children(|core| match visual {
                BssBadgeVisual::General(id, c) => {
                    if let Some(emblem_h) = artwork.and_then(|a| a.badge(id)) {
                        core.spawn((
                            ImageNode::new(emblem_h),
                            Node {
                                width: Val::Px(s * 0.56),
                                height: Val::Px(s * 0.56),
                                ..default()
                            },
                        ));
                    } else {
                        core.spawn((
                            Node {
                                width: Val::Px(s * 0.34),
                                height: Val::Px(s * 0.34),
                                border_radius: BorderRadius::all(Val::Px(s * 0.14)),
                                ..default()
                            },
                            BackgroundColor(c),
                        ));
                    }
                }
                BssBadgeVisual::Field(c) => {
                    if let Some(flower_h) = artwork.and_then(|a| a.field_badge_center.clone()) {
                        core.spawn((
                            tinted_image_node(flower_h, c),
                            Node {
                                width: Val::Px(s * 0.58),
                                height: Val::Px(s * 0.58),
                                ..default()
                            },
                        ));
                    } else {
                        spawn_pollen_flower_icon(core, s * 0.42, c, artwork);
                    }
                }
            });

            // Маленькая жёлтая пчелиная печать снизу по центру с двумя тёмными полосками, как в BSS
            circle
                .spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        bottom: Val::Px(1.5),
                        width: Val::Px((s * 0.28).max(13.0)),
                        height: Val::Px((s * 0.23).max(11.0)),
                        border: UiRect::all(Val::Px(1.2)),
                        border_radius: BorderRadius::all(Val::Px(6.0)),
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::SpaceEvenly,
                        padding: UiRect::axes(Val::Px(2.0), Val::Px(0.0)),
                        ..default()
                    },
                    BackgroundColor(UiPalette::BSS_PILL_GOLD),
                    BorderColor::all(UiPalette::BSS_BAR_TEXT),
                ))
                .with_children(|seal| {
                    for _ in 0..2 {
                        seal.spawn((
                            Node {
                                width: Val::Px(2.0),
                                height: Val::Px((s * 0.13).max(5.5)),
                                border_radius: BorderRadius::all(Val::Px(1.0)),
                                ..default()
                            },
                            BackgroundColor(UiPalette::BSS_BAR_TEXT),
                        ));
                    }
                });
        });
}

pub struct AbilityIconMeta {
    pub glyph: &'static str,
    pub default_label: &'static str,
    pub accent: Color,
}

pub fn ability_icon_meta(kind: AbilityKind) -> AbilityIconMeta {
    match kind {
        AbilityKind::Haste => AbilityIconMeta {
            glyph: ">>",
            default_label: "Haste",
            accent: Color::srgb_u8(0xFA, 0xCC, 0x15),
        },
        AbilityKind::Focus => AbilityIconMeta {
            glyph: "(+)",
            default_label: "Focus",
            accent: Color::srgb_u8(0xA3, 0xE6, 0x35),
        },
        AbilityKind::Melody => AbilityIconMeta {
            glyph: "d/",
            default_label: "Melody",
            accent: Color::srgb_u8(0xF4, 0x72, 0xB6),
        },
        AbilityKind::Bomb => AbilityIconMeta {
            glyph: "(*)",
            default_label: "Bomb",
            accent: Color::srgb_u8(0xFB, 0x92, 0x3C),
        },
        AbilityKind::HoneyMark => AbilityIconMeta {
            glyph: "[H]",
            default_label: "Honey Mark",
            accent: Color::srgb_u8(0xF5, 0x9E, 0x0B),
        },
        AbilityKind::PollenMark => AbilityIconMeta {
            glyph: "[P]",
            default_label: "Pollen Mark",
            accent: Color::srgb_u8(0xFE, 0xF0, 0x8A),
        },
        AbilityKind::Inspire => AbilityIconMeta {
            glyph: "*+*",
            default_label: "Inspire",
            accent: Color::srgb_u8(0xFD, 0xE0, 0x47),
        },
        AbilityKind::BlueBoost => AbilityIconMeta {
            glyph: "^B",
            default_label: "Blue Boost",
            accent: Color::srgb_u8(0x60, 0xA5, 0xFA),
        },
        AbilityKind::RedBoost => AbilityIconMeta {
            glyph: "^R",
            default_label: "Red Boost",
            accent: Color::srgb_u8(0xFB, 0x71, 0x85),
        },
        AbilityKind::WhiteBoost => AbilityIconMeta {
            glyph: "^W",
            default_label: "White Boost",
            accent: Color::srgb_u8(0xF8, 0xFA, 0xFC),
        },
        AbilityKind::TabbyLove => AbilityIconMeta {
            glyph: "=^=",
            default_label: "Tabby Love",
            accent: Color::srgb_u8(0xFB, 0x92, 0x3C),
        },
        AbilityKind::Beamstorm => AbilityIconMeta {
            glyph: "\\|/",
            default_label: "Beamstorm",
            accent: Color::srgb_u8(0xFE, 0xF0, 0x8A),
        },
        AbilityKind::GumdropBarrage => AbilityIconMeta {
            glyph: "oOo",
            default_label: "Gumdrop Barrage",
            accent: Color::srgb_u8(0xF4, 0x72, 0xB6),
        },
        AbilityKind::RedPulse => AbilityIconMeta {
            glyph: "(R)",
            default_label: "Red Pulse",
            accent: Color::srgb_u8(0xEF, 0x44, 0x44),
        },
        AbilityKind::BluePulse => AbilityIconMeta {
            glyph: "(B)",
            default_label: "Blue Pulse",
            accent: Color::srgb_u8(0x3B, 0x82, 0xF6),
        },
        AbilityKind::FestiveGift => AbilityIconMeta {
            glyph: "[G]",
            default_label: "Festive Gift",
            accent: Color::srgb_u8(0x22, 0xC5, 0x5E),
        },
        AbilityKind::MindHack => AbilityIconMeta {
            glyph: "[#]",
            default_label: "Mind Hack",
            accent: Color::srgb_u8(0x22, 0xD3, 0xEE),
        },
    }
}

/// Компактная стилизованная иконка жетона способности пчелы (SDF-иконка из `artwork` или глиф-фолбэк).
pub fn spawn_ability_token_icon(
    parent: &mut ChildSpawnerCommands,
    catalog: &GameCatalog,
    kind: AbilityKind,
    size_px: f32,
    artwork: Option<&UiArtworkCache>,
) {
    let meta = ability_icon_meta(kind);
    let token_color = catalog
        .bees
        .token_meta
        .get(&kind)
        .map(|t| parse_theme_color_or(&t.color, meta.accent))
        .unwrap_or(meta.accent);
    let rim_col = mix_ui_color(token_color, THEME.effects.token_rim_highlight, 0.35);

    if let Some(handle) = artwork.and_then(|a| a.ability(kind)) {
        parent
            .spawn((
                Node {
                    width: Val::Px(size_px),
                    height: Val::Px(size_px),
                    flex_shrink: 0.0,
                    position_type: PositionType::Relative,
                    padding: UiRect::all(Val::Px(1.5)),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    overflow: Overflow::clip(),
                    border: UiRect::all(Val::Px(1.5)),
                    border_radius: BorderRadius::all(Val::Px(if size_px <= 26.0 {
                        6.0
                    } else {
                        THEME.ui_design.radius_sm
                    })),
                    ..default()
                },
                BackgroundColor(mix_ui_color(UiPalette::PANEL_HEADER, token_color, 0.18)),
                BorderColor::all(rim_col),
            ))
            .with_children(|tile| {
                tile.spawn((
                    ImageNode::new(handle),
                    Node {
                        width: Val::Percent(100.0),
                        height: Val::Percent(100.0),
                        ..default()
                    },
                ));
            });
        return;
    }

    parent
        .spawn((
            Node {
                width: Val::Px(size_px),
                height: Val::Px(size_px),
                flex_shrink: 0.0,
                position_type: PositionType::Relative,
                padding: UiRect::all(Val::Px(2.0)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                overflow: Overflow::clip(),
                border: UiRect::all(Val::Px(2.0)),
                border_radius: BorderRadius::all(Val::Px(if size_px <= 26.0 {
                    5.0
                } else {
                    THEME.ui_design.radius_sm
                })),
                ..default()
            },
            BackgroundColor(mix_ui_color(UiPalette::PANEL_HEADER, token_color, 0.16)),
            BorderColor::all(rim_col),
        ))
        .with_children(|tile| {
            tile.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(2.0),
                    right: Val::Px(2.0),
                    top: Val::Px(1.5),
                    height: Val::Px((size_px * 0.22).max(4.0)),
                    border_radius: BorderRadius::all(Val::Px(3.0)),
                    ..default()
                },
                BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.14)),
            ));
            spawn_label_shadowed(
                tile,
                meta.glyph,
                (size_px * 0.42).clamp(10.0, 14.0),
                token_color,
            );
        });
}

/// Ряд с иконкой способности, названием и кратким описанием (для карточки пчелы и индекса).
pub fn spawn_ability_token_chips(
    parent: &mut ChildSpawnerCommands,
    catalog: &GameCatalog,
    pool: &[AbilityKind],
    show_descriptions: bool,
    lang: AppLanguage,
    artwork: Option<&UiArtworkCache>,
) {
    parent
        .spawn(Node {
            width: Val::Percent(100.0),
            flex_wrap: FlexWrap::Wrap,
            column_gap: Val::Px(6.0),
            row_gap: Val::Px(5.0),
            align_items: AlignItems::Center,
            ..default()
        })
        .with_children(|row| {
            for &kind in pool {
                let meta = ability_icon_meta(kind);
                let token_def = catalog.bees.token_meta.get(&kind);
                let token_color = token_def
                    .map(|t| parse_theme_color_or(&t.color, meta.accent))
                    .unwrap_or(meta.accent);
                let label = token_label(catalog, kind, lang);
                let desc = token_short_desc(catalog, kind, lang);

                let tip_desc = if desc.is_empty() {
                    label.to_string()
                } else {
                    desc.to_string()
                };
                row.spawn((
                    Hovered::default(),
                    HudHoverTooltip {
                        key: format!("ability_chip_{kind:?}_{lang:?}"),
                        title: label.to_string(),
                        title_color: token_color,
                        lines: vec![(tip_desc, UiPalette::TEXT)],
                    },
                    Node {
                        max_width: Val::Percent(100.0),
                        min_width: Val::Px(0.0),
                        flex_shrink: 1.0,
                        overflow: Overflow::clip(),
                        padding: UiRect::axes(Val::Px(7.0), Val::Px(4.0)),
                        column_gap: Val::Px(6.0),
                        align_items: AlignItems::Center,
                        border: UiRect::all(Val::Px(1.5)),
                        border_radius: BorderRadius::all(Val::Px(THEME.ui_design.radius_sm)),
                        ..default()
                    },
                    BackgroundColor(UiPalette::PANEL_HEADER),
                    BorderColor::all(token_color),
                ))
                .with_children(|chip| {
                    spawn_ability_token_icon(chip, catalog, kind, 26.0, artwork);
                    chip.spawn(Node {
                        flex_direction: FlexDirection::Column,
                        min_width: Val::Px(0.0),
                        flex_shrink: 1.0,
                        row_gap: Val::Px(1.0),
                        ..default()
                    })
                    .with_children(|txt| {
                        spawn_label(txt, label, THEME.ui_design.font_sm, token_color);
                        if show_descriptions && !desc.is_empty() {
                            spawn_label(txt, desc, THEME.ui_design.font_xs, UiPalette::TEXT_MUTED);
                        }
                    });
                });
            }
        });
}

pub fn safe_theme_bg() -> Color {
    THEME.ui.cream_text
}

/// 2D-иконка медового горшочка / золотой капли (`ImageNode` PNG с контуром или векторный фолбэк).
pub fn spawn_honey_drop_icon(
    parent: &mut ChildSpawnerCommands,
    size_px: f32,
    artwork: Option<&UiArtworkCache>,
) {
    let s = size_px.max(16.0);
    if let Some(handle) = artwork.and_then(|a| a.honey_pot()) {
        parent.spawn((
            ImageNode::new(handle),
            Node {
                width: Val::Px(s),
                height: Val::Px(s),
                flex_shrink: 0.0,
                ..default()
            },
        ));
        return;
    }
    let honey = UiPalette::ACCENT_GOLD;
    let deep = UiPalette::BTN_BUY_BORDER;
    let rim = THEME.ui.cream_text;
    parent
        .spawn((
            Node {
                width: Val::Px(s),
                height: Val::Px(s),
                flex_shrink: 0.0,
                position_type: PositionType::Relative,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
        ))
        .with_children(|root| {
            // Верхняя капелька / горлышко горшочка
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    top: Val::Px(s * 0.08),
                    width: Val::Px(s * 0.44),
                    height: Val::Px(s * 0.22),
                    border: UiRect::all(Val::Px(1.2)),
                    border_radius: BorderRadius::all(Val::Px(s * 0.12)),
                    ..default()
                },
                BackgroundColor(mix_ui_color(honey, Color::WHITE, 0.18)),
                BorderColor::all(deep),
            ));
            // Округлый пузатый горшочек мёда
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    bottom: Val::Px(s * 0.06),
                    width: Val::Px(s * 0.78),
                    height: Val::Px(s * 0.68),
                    border: UiRect::all(Val::Px(1.4)),
                    border_radius: BorderRadius::all(Val::Px(s * 0.34)),
                    ..default()
                },
                BackgroundColor(honey),
                BorderColor::all(deep),
            ))
            .with_children(|pot| {
                // Глянцевый медовый блик
                pot.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(s * 0.14),
                        top: Val::Px(s * 0.12),
                        width: Val::Px((s * 0.20).max(3.0)),
                        height: Val::Px((s * 0.22).max(3.5)),
                        border_radius: BorderRadius::all(Val::Px(3.0)),
                        ..default()
                    },
                    BackgroundColor(rim.with_alpha(0.85)),
                ));
            });
        });
}

/// 2D-иконка золотого билета (`ImageNode` PNG с контуром или векторный фолбэк).
pub fn spawn_ticket_icon(
    parent: &mut ChildSpawnerCommands,
    size_px: f32,
    artwork: Option<&UiArtworkCache>,
) {
    let s = size_px.max(16.0);
    if let Some(handle) = artwork.and_then(|a| a.ticket()) {
        parent.spawn((
            ImageNode::new(handle),
            Node {
                width: Val::Px(s),
                height: Val::Px(s),
                flex_shrink: 0.0,
                ..default()
            },
        ));
        return;
    }
    let ticket_bg = UiPalette::ACCENT_GOLD;
    let ticket_inner = mix_ui_color(UiPalette::ACCENT_GOLD, Color::srgb_u8(0xB4, 0x53, 0x09), 0.25);
    let shine = Color::srgba(1.0, 1.0, 1.0, 0.45);
    parent
        .spawn((
            Node {
                width: Val::Px(s),
                height: Val::Px(s * 0.72),
                flex_shrink: 0.0,
                position_type: PositionType::Relative,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(Val::Px(1.5)),
                border_radius: BorderRadius::all(Val::Px(4.0)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(ticket_bg),
            BorderColor::all(UiPalette::BSS_BAR_TEXT),
        ))
        .with_children(|tk| {
            // Внутренняя тонкая золотая рамка билета
            tk.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(2.0),
                    right: Val::Px(2.0),
                    top: Val::Px(2.0),
                    bottom: Val::Px(2.0),
                    border: UiRect::all(Val::Px(1.0)),
                    border_radius: BorderRadius::all(Val::Px(2.5)),
                    ..default()
                },
                BackgroundColor(Color::NONE),
                BorderColor::all(ticket_inner),
            ));
            // Верхний глянцевый блик
            tk.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(3.0),
                    right: Val::Px(3.0),
                    top: Val::Px(1.5),
                    height: Val::Px(2.2),
                    ..default()
                },
                BackgroundColor(shine),
            ));
            // Центральная круглая печать с яркой сердцевиной
            tk.spawn((
                Node {
                    width: Val::Px((s * 0.34).max(6.0)),
                    height: Val::Px((s * 0.34).max(6.0)),
                    border: UiRect::all(Val::Px(1.0)),
                    border_radius: BorderRadius::all(Val::Px(s * 0.17)),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                BackgroundColor(Color::srgb_u8(0xFE, 0xF9, 0xC3)),
                BorderColor::all(ticket_inner),
            ))
            .with_children(|core| {
                core.spawn((
                    Node {
                        width: Val::Px((s * 0.15).max(3.0)),
                        height: Val::Px((s * 0.15).max(3.0)),
                        border_radius: BorderRadius::all(Val::Px(2.0)),
                        ..default()
                    },
                    BackgroundColor(UiPalette::ACCENT_BLUE),
                ));
            });
            // Боковые вырезы перфорации
            for side_left in [true, false] {
                tk.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: if side_left { Val::Px(-2.8) } else { Val::Auto },
                        right: if side_left { Val::Auto } else { Val::Px(-2.8) },
                        width: Val::Px(5.0),
                        height: Val::Px(5.0),
                        border_radius: BorderRadius::all(Val::Px(2.5)),
                        ..default()
                    },
                    BackgroundColor(UiPalette::PANEL_HEADER),
                ));
            }
        });
}

/// 2D-иконка цветка пыльцы (`ImageNode` PNG с контуром или векторный фолбэк).
pub fn spawn_pollen_flower_icon(
    parent: &mut ChildSpawnerCommands,
    size_px: f32,
    petal_col: Color,
    artwork: Option<&UiArtworkCache>,
) {
    let s = size_px.max(16.0);
    if let Some(handle) = artwork.and_then(|a| a.pollen_flower()) {
        parent.spawn((
            tinted_image_node(handle, petal_col),
            Node {
                width: Val::Px(s),
                height: Val::Px(s),
                flex_shrink: 0.0,
                ..default()
            },
        ));
        return;
    }
    let ps = (s * 0.42).max(5.0);
    parent
        .spawn(Node {
            width: Val::Px(s),
            height: Val::Px(s),
            flex_shrink: 0.0,
            position_type: PositionType::Relative,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        })
        .with_children(|fl| {
            let offsets = [
                (0.5, 0.06),
                (0.5, 0.52),
                (0.06, 0.29),
                (0.52, 0.29),
            ];
            for (fx, fy) in offsets {
                fl.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(s * fx - if fx == 0.5 { ps * 0.5 } else { 0.0 }),
                        top: Val::Px(s * fy),
                        width: Val::Px(ps),
                        height: Val::Px(ps),
                        border: UiRect::all(Val::Px(1.0)),
                        border_radius: BorderRadius::all(Val::Px(ps * 0.5)),
                        ..default()
                    },
                    BackgroundColor(petal_col),
                    BorderColor::all(UiPalette::PANEL_HEADER),
                ));
            }
            // Золотая сердцевина
            let cs = (s * 0.36).max(5.0);
            fl.spawn((
                Node {
                    width: Val::Px(cs),
                    height: Val::Px(cs),
                    border: UiRect::all(Val::Px(1.0)),
                    border_radius: BorderRadius::all(Val::Px(cs * 0.5)),
                    ..default()
                },
                BackgroundColor(UiPalette::ACCENT_GOLD),
                BorderColor::all(UiPalette::PANEL_HEADER),
            ));
        });
}

/// 2D-иконка яйца пчелы (`ImageNode` PNG с контуром или векторный фолбэк).
pub fn spawn_egg_icon(
    parent: &mut ChildSpawnerCommands,
    size_px: f32,
    primary: Color,
    accent: Color,
    artwork: Option<&UiArtworkCache>,
) {
    let s = size_px.max(16.0);
    if let Some(handle) = artwork.and_then(|a| a.item(ItemId::BasicEgg)) {
        parent.spawn((
            tinted_image_node(handle, primary),
            Node {
                width: Val::Px(s),
                height: Val::Px(s),
                flex_shrink: 0.0,
                ..default()
            },
        ));
        return;
    }
    let egg_w = s * 0.76;
    let egg_h = s * 0.94;
    parent
        .spawn((
            Node {
                width: Val::Px(s),
                height: Val::Px(s),
                flex_shrink: 0.0,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
        ))
        .with_children(|wrap| {
            wrap.spawn((
                Node {
                    width: Val::Px(egg_w),
                    height: Val::Px(egg_h),
                    position_type: PositionType::Relative,
                    overflow: Overflow::clip(),
                    border: UiRect::all(Val::Px(1.5)),
                    border_radius: BorderRadius::px(
                        egg_w * 0.50,
                        egg_w * 0.50,
                        egg_w * 0.38,
                        egg_w * 0.38,
                    ),
                    ..default()
                },
                BackgroundColor(primary),
                BorderColor::all(UiPalette::PANEL_HEADER),
            ))
            .with_children(|egg| {
                // Поясная лента / крапинки
                egg.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(0.0),
                        right: Val::Px(0.0),
                        top: Val::Px(egg_h * 0.44),
                        height: Val::Px((egg_h * 0.22).max(3.5)),
                        ..default()
                    },
                    BackgroundColor(accent),
                ));
                // Блик сверху слева
                egg.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(egg_w * 0.20),
                        top: Val::Px(egg_h * 0.14),
                        width: Val::Px((egg_w * 0.26).max(3.0)),
                        height: Val::Px((egg_h * 0.18).max(3.0)),
                        border_radius: BorderRadius::all(Val::Px(4.0)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.75)),
                ));
            });
        });
}

/// 2D-иконка конкретного предмета экипировки по `PortraitKey` (PNG с контуром) или фолбэк по категории.
pub fn spawn_portrait_gear_icon(
    parent: &mut ChildSpawnerCommands,
    size_px: f32,
    key: PortraitKey,
    fallback_kind: GearIconKind,
    primary: Color,
    accent: Color,
    artwork: Option<&UiArtworkCache>,
) {
    let specific = artwork.and_then(|a| match key {
        PortraitKey::Mask(id) => a.mask(id),
        PortraitKey::Boots(id) => a.boots(id),
        PortraitKey::Belt(id) => a.belt(id),
        PortraitKey::Guard(id) => a.guard(id),
        _ => None,
    });
    if let Some(handle) = specific {
        let s = size_px.max(16.0);
        parent.spawn((
            ImageNode::new(handle),
            Node {
                width: Val::Px(s),
                height: Val::Px(s),
                flex_shrink: 0.0,
                ..default()
            },
        ));
        return;
    }
    spawn_gear_icon(parent, size_px, fallback_kind, primary, accent, artwork);
}

/// 2D-иконка экипировки (`ImageNode` PNG с контуром или векторный фолбэк).
pub fn spawn_gear_icon(
    parent: &mut ChildSpawnerCommands,
    size_px: f32,
    kind: GearIconKind,
    primary: Color,
    accent: Color,
    artwork: Option<&UiArtworkCache>,
) {
    let s = size_px.max(16.0);
    if let Some(handle) = artwork.and_then(|a| a.gear(kind)) {
        parent.spawn((
            ImageNode::new(handle),
            Node {
                width: Val::Px(s),
                height: Val::Px(s),
                flex_shrink: 0.0,
                ..default()
            },
        ));
        return;
    }
    parent
        .spawn(Node {
            width: Val::Px(s),
            height: Val::Px(s),
            flex_shrink: 0.0,
            position_type: PositionType::Relative,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        })
        .with_children(|g| match kind {
            GearIconKind::Tool => {
                // Рукоять + широкая головка инструмента
                g.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        bottom: Val::Px(s * 0.10),
                        width: Val::Px((s * 0.22).max(3.5)),
                        height: Val::Px(s * 0.56),
                        border: UiRect::all(Val::Px(1.0)),
                        border_radius: BorderRadius::all(Val::Px(2.0)),
                        ..default()
                    },
                    BackgroundColor(THEME.characters.leather_light),
                    BorderColor::all(UiPalette::PANEL_HEADER),
                ));
                g.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        top: Val::Px(s * 0.12),
                        width: Val::Px(s * 0.78),
                        height: Val::Px(s * 0.34),
                        border: UiRect::all(Val::Px(1.2)),
                        border_radius: BorderRadius::all(Val::Px(4.0)),
                        ..default()
                    },
                    BackgroundColor(primary),
                    BorderColor::all(accent),
                ));
            }
            GearIconKind::Backpack => {
                // Верхняя ручка
                g.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        top: Val::Px(s * 0.06),
                        width: Val::Px(s * 0.36),
                        height: Val::Px(s * 0.18),
                        border: UiRect::all(Val::Px(1.2)),
                        border_radius: BorderRadius::all(Val::Px(3.0)),
                        ..default()
                    },
                    BackgroundColor(UiPalette::PANEL_HEADER),
                    BorderColor::all(accent),
                ));
                // Корпус рюкзака с карманом
                g.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        bottom: Val::Px(s * 0.08),
                        width: Val::Px(s * 0.72),
                        height: Val::Px(s * 0.72),
                        border: UiRect::all(Val::Px(1.4)),
                        border_radius: BorderRadius::all(Val::Px(5.0)),
                        align_items: AlignItems::FlexEnd,
                        justify_content: JustifyContent::Center,
                        padding: UiRect::bottom(Val::Px(2.0)),
                        ..default()
                    },
                    BackgroundColor(primary),
                    BorderColor::all(UiPalette::PANEL_HEADER),
                ))
                .with_children(|pack| {
                    pack.spawn((
                        Node {
                            width: Val::Px(s * 0.44),
                            height: Val::Px(s * 0.24),
                            border_radius: BorderRadius::all(Val::Px(2.5)),
                            ..default()
                        },
                        BackgroundColor(accent),
                    ));
                });
            }
            GearIconKind::Mask => {
                // Шлем/маска с переносицей и ушками-рожками + пара светящихся линз
                for is_left in [true, false] {
                    g.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            top: Val::Px(s * 0.08),
                            left: if is_left { Val::Px(s * 0.14) } else { Val::Auto },
                            right: if is_left { Val::Auto } else { Val::Px(s * 0.14) },
                            width: Val::Px((s * 0.16).max(3.0)),
                            height: Val::Px((s * 0.18).max(3.5)),
                            border: UiRect::all(Val::Px(1.0)),
                            border_radius: BorderRadius::top(Val::Px(3.0)),
                            ..default()
                        },
                        BackgroundColor(accent),
                        BorderColor::all(UiPalette::PANEL_HEADER),
                    ));
                }
                g.spawn((
                    Node {
                        width: Val::Px(s * 0.86),
                        height: Val::Px(s * 0.66),
                        border: UiRect::all(Val::Px(1.4)),
                        border_radius: BorderRadius::all(Val::Px(s * 0.26)),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::SpaceEvenly,
                        padding: UiRect::axes(Val::Px(2.0), Val::Px(0.0)),
                        ..default()
                    },
                    BackgroundColor(primary),
                    BorderColor::all(UiPalette::PANEL_HEADER),
                ))
                .with_children(|m| {
                    for _ in 0..2 {
                        m.spawn((
                            Node {
                                width: Val::Px((s * 0.24).max(4.0)),
                                height: Val::Px((s * 0.22).max(4.0)),
                                border: UiRect::all(Val::Px(0.8)),
                                border_radius: BorderRadius::all(Val::Px(3.0)),
                                ..default()
                            },
                            BackgroundColor(accent),
                            BorderColor::all(Color::srgba(1.0, 1.0, 1.0, 0.55)),
                        ));
                    }
                });
            }
            GearIconKind::Boots => {
                g.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(s * 0.16),
                        top: Val::Px(s * 0.14),
                        width: Val::Px(s * 0.38),
                        height: Val::Px(s * 0.58),
                        border: UiRect::all(Val::Px(1.2)),
                        border_radius: BorderRadius::all(Val::Px(3.0)),
                        ..default()
                    },
                    BackgroundColor(primary),
                    BorderColor::all(UiPalette::PANEL_HEADER),
                ));
                g.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(s * 0.14),
                        bottom: Val::Px(s * 0.10),
                        width: Val::Px(s * 0.72),
                        height: Val::Px(s * 0.28),
                        border: UiRect::all(Val::Px(1.2)),
                        border_radius: BorderRadius::all(Val::Px(3.5)),
                        ..default()
                    },
                    BackgroundColor(accent),
                    BorderColor::all(UiPalette::PANEL_HEADER),
                ));
            }
            GearIconKind::Belt => {
                g.spawn((
                    Node {
                        width: Val::Px(s * 0.88),
                        height: Val::Px(s * 0.36),
                        border: UiRect::all(Val::Px(1.2)),
                        border_radius: BorderRadius::all(Val::Px(3.0)),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                    BackgroundColor(primary),
                    BorderColor::all(UiPalette::PANEL_HEADER),
                ))
                .with_children(|b| {
                    b.spawn((
                        Node {
                            width: Val::Px(s * 0.30),
                            height: Val::Px(s * 0.44),
                            border: UiRect::all(Val::Px(1.4)),
                            border_radius: BorderRadius::all(Val::Px(2.5)),
                            ..default()
                        },
                        BackgroundColor(UiPalette::PANEL_HEADER),
                        BorderColor::all(accent),
                    ));
                });
            }
            GearIconKind::Guard => {
                // Двуслойный наплечный щиток
                g.spawn((
                    Node {
                        width: Val::Px(s * 0.82),
                        height: Val::Px(s * 0.68),
                        border: UiRect::all(Val::Px(1.4)),
                        border_radius: BorderRadius::px(s * 0.38, s * 0.38, 4.0, 4.0),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                    BackgroundColor(primary),
                    BorderColor::all(UiPalette::PANEL_HEADER),
                ))
                .with_children(|gd| {
                    gd.spawn((
                        Node {
                            width: Val::Px(s * 0.36),
                            height: Val::Px(s * 0.28),
                            border_radius: BorderRadius::all(Val::Px(3.0)),
                            ..default()
                        },
                        BackgroundColor(accent),
                    ));
                });
            }
            GearIconKind::Sprinkler => {
                // Стойка + верхний купол + капельки воды по бокам
                g.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        bottom: Val::Px(s * 0.08),
                        width: Val::Px(s * 0.52),
                        height: Val::Px((s * 0.16).max(3.0)),
                        border: UiRect::all(Val::Px(1.0)),
                        border_radius: BorderRadius::all(Val::Px(2.5)),
                        ..default()
                    },
                    BackgroundColor(primary),
                    BorderColor::all(UiPalette::PANEL_HEADER),
                ));
                g.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        bottom: Val::Px(s * 0.16),
                        width: Val::Px((s * 0.24).max(4.0)),
                        height: Val::Px(s * 0.52),
                        border: UiRect::all(Val::Px(1.0)),
                        border_radius: BorderRadius::all(Val::Px(2.0)),
                        ..default()
                    },
                    BackgroundColor(primary),
                    BorderColor::all(UiPalette::PANEL_HEADER),
                ));
                g.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        top: Val::Px(s * 0.16),
                        width: Val::Px(s * 0.72),
                        height: Val::Px((s * 0.22).max(4.0)),
                        border: UiRect::all(Val::Px(1.1)),
                        border_radius: BorderRadius::all(Val::Px(4.0)),
                        ..default()
                    },
                    BackgroundColor(accent),
                    BorderColor::all(UiPalette::PANEL_HEADER),
                ));
                for is_left in [true, false] {
                    g.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            top: Val::Px(s * 0.06),
                            left: if is_left { Val::Px(s * 0.10) } else { Val::Auto },
                            right: if is_left { Val::Auto } else { Val::Px(s * 0.10) },
                            width: Val::Px((s * 0.14).max(3.0)),
                            height: Val::Px((s * 0.14).max(3.0)),
                            border_radius: BorderRadius::all(Val::Px(s * 0.07)),
                            ..default()
                        },
                        BackgroundColor(Color::srgb_u8(0x93, 0xC5, 0xFD)),
                    ));
                }
            }
            GearIconKind::Amulet => {
                // Двухкольцевой медальон с самоцветом и блеском
                g.spawn((
                    Node {
                        width: Val::Px(s * 0.86),
                        height: Val::Px(s * 0.86),
                        border: UiRect::all(Val::Px(1.8)),
                        border_radius: BorderRadius::all(Val::Px(s * 0.43)),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                    BackgroundColor(mix_ui_color(primary, UiPalette::PANEL_HEADER, 0.30)),
                    BorderColor::all(accent),
                ))
                .with_children(|am| {
                    am.spawn((
                        Node {
                            width: Val::Px(s * 0.44),
                            height: Val::Px(s * 0.44),
                            border: UiRect::all(Val::Px(1.2)),
                            border_radius: BorderRadius::all(Val::Px(s * 0.14)),
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            ..default()
                        },
                        BackgroundColor(accent),
                        BorderColor::all(THEME.ui.cream_text),
                    ))
                    .with_children(|gem| {
                        gem.spawn((
                            Node {
                                width: Val::Px((s * 0.16).max(3.0)),
                                height: Val::Px((s * 0.16).max(3.0)),
                                border_radius: BorderRadius::all(Val::Px(2.0)),
                                ..default()
                            },
                            BackgroundColor(Color::WHITE),
                        ));
                    });
                });
            }
        });
}

/// 2D-иконка ресурса/предмета (`ImageNode` PNG с контуром или векторный фолбэк).
pub fn spawn_resource_pip_icon(
    parent: &mut ChildSpawnerCommands,
    size_px: f32,
    item_id: ItemId,
    color: Color,
    artwork: Option<&UiArtworkCache>,
) {
    let s = size_px.max(16.0);
    if let Some(handle) = artwork.and_then(|a| a.item(item_id)) {
        parent.spawn((
            ImageNode::new(handle),
            Node {
                width: Val::Px(s),
                height: Val::Px(s),
                flex_shrink: 0.0,
                ..default()
            },
        ));
        return;
    }
    parent
        .spawn(Node {
            width: Val::Px(s),
            height: Val::Px(s),
            flex_shrink: 0.0,
            position_type: PositionType::Relative,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        })
        .with_children(|root| match item_id {
            ItemId::RoyalJelly | ItemId::StarJelly => {
                let jar_col = if item_id == ItemId::StarJelly {
                    UiPalette::ACCENT_GOLD
                } else {
                    color
                };
                // Крышка банки
                root.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        top: Val::Px(s * 0.10),
                        width: Val::Px(s * 0.54),
                        height: Val::Px(s * 0.18),
                        border_radius: BorderRadius::all(Val::Px(2.0)),
                        ..default()
                    },
                    BackgroundColor(UiPalette::TEXT),
                ));
                // Банка с желе
                root.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        bottom: Val::Px(s * 0.08),
                        width: Val::Px(s * 0.70),
                        height: Val::Px(s * 0.68),
                        border: UiRect::all(Val::Px(1.2)),
                        border_radius: BorderRadius::all(Val::Px(4.0)),
                        ..default()
                    },
                    BackgroundColor(jar_col),
                    BorderColor::all(UiPalette::PANEL_HEADER),
                ))
                .with_children(|jar| {
                    jar.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(2.5),
                            top: Val::Px(2.5),
                            width: Val::Px(3.0),
                            height: Val::Px(4.0),
                            border_radius: BorderRadius::all(Val::Px(1.5)),
                            ..default()
                        },
                        BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.72)),
                    ));
                });
            }
            ItemId::Strawberry | ItemId::Blueberry | ItemId::Pineapple => {
                // Зелёный листик / корона сверху
                root.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        top: Val::Px(s * 0.06),
                        width: Val::Px(s * if item_id == ItemId::Pineapple { 0.50 } else { 0.42 }),
                        height: Val::Px(s * 0.22),
                        border_radius: BorderRadius::all(Val::Px(3.0)),
                        ..default()
                    },
                    BackgroundColor(UiPalette::ACCENT_GREEN),
                ));
                // Плод
                root.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        bottom: Val::Px(s * 0.07),
                        width: Val::Px(s * if item_id == ItemId::Pineapple { 0.62 } else { 0.68 }),
                        height: Val::Px(s * if item_id == ItemId::Pineapple { 0.68 } else { 0.66 }),
                        border: UiRect::all(Val::Px(1.2)),
                        border_radius: BorderRadius::all(Val::Px(
                            if item_id == ItemId::Pineapple { s * 0.22 } else { s * 0.34 },
                        )),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                    BackgroundColor(color),
                    BorderColor::all(UiPalette::PANEL_HEADER),
                ))
                .with_children(|fr| {
                    if item_id == ItemId::Pineapple {
                        fr.spawn((
                            Node {
                                width: Val::Px(s * 0.36),
                                height: Val::Px(2.0),
                                ..default()
                            },
                            BackgroundColor(mix_ui_color(color, UiPalette::PANEL_HEADER, 0.42)),
                        ));
                    } else {
                        fr.spawn((
                            Node {
                                position_type: PositionType::Absolute,
                                left: Val::Px(s * 0.14),
                                top: Val::Px(s * 0.14),
                                width: Val::Px((s * 0.14).max(2.5)),
                                height: Val::Px((s * 0.14).max(2.5)),
                                border_radius: BorderRadius::all(Val::Px(2.0)),
                                ..default()
                            },
                            BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.72)),
                        ));
                    }
                });
            }
            ItemId::BasicEgg
            | ItemId::SilverEgg
            | ItemId::GoldEgg
            | ItemId::DiamondEgg
            | ItemId::MythicEgg => {
                let accent = match item_id {
                    ItemId::BasicEgg => UiPalette::BSS_CARD_SUBTLE,
                    ItemId::SilverEgg => Color::WHITE,
                    ItemId::GoldEgg => UiPalette::ACCENT_GOLD,
                    ItemId::DiamondEgg => THEME.characters.crystal_cyan,
                    ItemId::MythicEgg => UiPalette::ACCENT_GOLD,
                    _ => Color::WHITE,
                };
                spawn_egg_icon(root, s, color, accent, artwork);
            }
            ItemId::Oil
            | ItemId::Enzymes
            | ItemId::RedExtract
            | ItemId::BlueExtract
            | ItemId::Glue
            | ItemId::Glitter => {
                // Узкое горлышко с пробкой
                root.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        top: Val::Px(s * 0.08),
                        width: Val::Px(s * 0.32),
                        height: Val::Px(s * 0.24),
                        border_radius: BorderRadius::all(Val::Px(2.0)),
                        ..default()
                    },
                    BackgroundColor(THEME.characters.leather_light),
                ));
                // Колба с эликсиром
                root.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        bottom: Val::Px(s * 0.08),
                        width: Val::Px(s * 0.72),
                        height: Val::Px(s * 0.64),
                        border: UiRect::all(Val::Px(1.2)),
                        border_radius: BorderRadius::all(Val::Px(s * 0.32)),
                        ..default()
                    },
                    BackgroundColor(color),
                    BorderColor::all(UiPalette::PANEL_HEADER),
                ))
                .with_children(|fl| {
                    fl.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(3.0),
                            top: Val::Px(2.5),
                            width: Val::Px(3.0),
                            height: Val::Px(3.0),
                            border_radius: BorderRadius::all(Val::Px(1.5)),
                            ..default()
                        },
                        BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.78)),
                    ));
                });
            }
            ItemId::TropicalDrink | ItemId::SuperSmoothie => {
                // Трубочка
                root.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        right: Val::Px(s * 0.22),
                        top: Val::Px(s * 0.05),
                        width: Val::Px((s * 0.11).max(2.0)),
                        height: Val::Px(s * 0.34),
                        ..default()
                    },
                    BackgroundColor(UiPalette::ACCENT_RED),
                ));
                // Крышка / пена
                root.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        top: Val::Px(s * 0.24),
                        width: Val::Px(s * 0.68),
                        height: Val::Px(s * 0.16),
                        border: UiRect::all(Val::Px(1.0)),
                        border_radius: BorderRadius::all(Val::Px(4.0)),
                        ..default()
                    },
                    BackgroundColor(Color::WHITE),
                    BorderColor::all(UiPalette::PANEL_HEADER),
                ));
                // Стакан
                root.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        bottom: Val::Px(s * 0.08),
                        width: Val::Px(s * 0.58),
                        height: Val::Px(s * 0.54),
                        border: UiRect::all(Val::Px(1.2)),
                        border_radius: BorderRadius::px(2.0, 2.0, 5.0, 5.0),
                        ..default()
                    },
                    BackgroundColor(color),
                    BorderColor::all(UiPalette::PANEL_HEADER),
                ));
            }
            ItemId::MicroConverter => {
                root.spawn((
                    Node {
                        width: Val::Px(s * 0.66),
                        height: Val::Px(s * 0.80),
                        border: UiRect::all(Val::Px(1.4)),
                        border_radius: BorderRadius::all(Val::Px(4.0)),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                    BackgroundColor(mix_ui_color(color, Color::WHITE, 0.20)),
                    BorderColor::all(UiPalette::PANEL_HEADER),
                ))
                .with_children(|mc| {
                    mc.spawn((
                        Node {
                            width: Val::Px(s * 0.42),
                            height: Val::Px(s * 0.30),
                            border_radius: BorderRadius::all(Val::Px(2.0)),
                            ..default()
                        },
                        BackgroundColor(UiPalette::ACCENT_GOLD),
                    ));
                });
            }
            ItemId::FieldDice | ItemId::SmoothDice | ItemId::LoadedDice => {
                root.spawn((
                    Node {
                        width: Val::Px(s * 0.74),
                        height: Val::Px(s * 0.74),
                        border: UiRect::all(Val::Px(1.5)),
                        border_radius: BorderRadius::all(Val::Px(4.0)),
                        position_type: PositionType::Relative,
                        ..default()
                    },
                    BackgroundColor(color),
                    BorderColor::all(UiPalette::PANEL_HEADER),
                ))
                .with_children(|die| {
                    let pip_col = if item_id == ItemId::LoadedDice {
                        UiPalette::ACCENT_GOLD
                    } else {
                        UiPalette::BSS_TEXT_DARK
                    };
                    for (lx, ty) in [(0.16, 0.16), (0.52, 0.52)] {
                        die.spawn((
                            Node {
                                position_type: PositionType::Absolute,
                                left: Val::Px(s * 0.74 * lx),
                                top: Val::Px(s * 0.74 * ty),
                                width: Val::Px((s * 0.18).max(3.0)),
                                height: Val::Px((s * 0.18).max(3.0)),
                                border_radius: BorderRadius::all(Val::Px(3.0)),
                                ..default()
                            },
                            BackgroundColor(pip_col),
                        ));
                    }
                });
            }
            ItemId::MagicBean => {
                root.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        top: Val::Px(s * 0.08),
                        width: Val::Px(s * 0.48),
                        height: Val::Px(s * 0.22),
                        border_radius: BorderRadius::all(Val::Px(4.0)),
                        ..default()
                    },
                    BackgroundColor(UiPalette::ACCENT_GREEN),
                ));
                root.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        bottom: Val::Px(s * 0.09),
                        width: Val::Px(s * 0.68),
                        height: Val::Px(s * 0.60),
                        border: UiRect::all(Val::Px(1.3)),
                        border_radius: BorderRadius::all(Val::Px(s * 0.28)),
                        ..default()
                    },
                    BackgroundColor(color),
                    BorderColor::all(UiPalette::PANEL_HEADER),
                ));
            }
            ItemId::Stinger => {
                root.spawn((
                    Node {
                        width: Val::Px(s * 0.56),
                        height: Val::Px(s * 0.82),
                        border: UiRect::all(Val::Px(1.3)),
                        border_radius: BorderRadius::px(s * 0.25, s * 0.25, 2.0, 2.0),
                        align_items: AlignItems::FlexEnd,
                        justify_content: JustifyContent::Center,
                        padding: UiRect::bottom(Val::Px(2.0)),
                        ..default()
                    },
                    BackgroundColor(color),
                    BorderColor::all(UiPalette::PANEL_HEADER),
                ))
                .with_children(|st| {
                    st.spawn((
                        Node {
                            width: Val::Px(s * 0.20),
                            height: Val::Px(s * 0.26),
                            border_radius: BorderRadius::all(Val::Px(2.0)),
                            ..default()
                        },
                        BackgroundColor(UiPalette::ACCENT_GOLD),
                    ));
                });
            }
            ItemId::Gumdrops => {
                root.spawn((
                    Node {
                        width: Val::Px(s * 0.72),
                        height: Val::Px(s * 0.66),
                        border: UiRect::all(Val::Px(1.3)),
                        border_radius: BorderRadius::px(s * 0.36, s * 0.36, 4.0, 4.0),
                        align_items: AlignItems::FlexStart,
                        justify_content: JustifyContent::FlexStart,
                        padding: UiRect::all(Val::Px(3.0)),
                        ..default()
                    },
                    BackgroundColor(color),
                    BorderColor::all(UiPalette::PANEL_HEADER),
                ))
                .with_children(|gd| {
                    gd.spawn((
                        Node {
                            width: Val::Px((s * 0.16).max(3.0)),
                            height: Val::Px((s * 0.16).max(3.0)),
                            border_radius: BorderRadius::all(Val::Px(2.0)),
                            ..default()
                        },
                        BackgroundColor(Color::WHITE),
                    ));
                });
            }
            ItemId::CloudVial => {
                root.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        top: Val::Px(s * 0.08),
                        width: Val::Px(s * 0.34),
                        height: Val::Px(s * 0.20),
                        border_radius: BorderRadius::all(Val::Px(2.0)),
                        ..default()
                    },
                    BackgroundColor(THEME.characters.leather_light),
                ));
                root.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        bottom: Val::Px(s * 0.08),
                        width: Val::Px(s * 0.72),
                        height: Val::Px(s * 0.66),
                        border: UiRect::all(Val::Px(1.3)),
                        border_radius: BorderRadius::all(Val::Px(s * 0.32)),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                    BackgroundColor(mix_ui_color(color, UiPalette::ACCENT_BLUE, 0.35)),
                    BorderColor::all(UiPalette::PANEL_HEADER),
                ))
                .with_children(|cv| {
                    cv.spawn((
                        Node {
                            width: Val::Px(s * 0.44),
                            height: Val::Px(s * 0.24),
                            border_radius: BorderRadius::all(Val::Px(s * 0.12)),
                            ..default()
                        },
                        BackgroundColor(Color::WHITE),
                    ));
                });
            }
            ItemId::SunflowerSeed => {
                root.spawn((
                    Node {
                        width: Val::Px(s * 0.56),
                        height: Val::Px(s * 0.78),
                        border: UiRect::all(Val::Px(1.3)),
                        border_radius: BorderRadius::all(Val::Px(s * 0.28)),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                    BackgroundColor(UiPalette::PANEL_HEADER),
                    BorderColor::all(color),
                ))
                .with_children(|sd| {
                    sd.spawn((
                        Node {
                            width: Val::Px((s * 0.14).max(2.5)),
                            height: Val::Px(s * 0.54),
                            border_radius: BorderRadius::all(Val::Px(2.0)),
                            ..default()
                        },
                        BackgroundColor(color),
                    ));
                });
            }
            ItemId::MoonCharm => {
                root.spawn((
                    Node {
                        width: Val::Px(s * 0.72),
                        height: Val::Px(s * 0.72),
                        border: UiRect::all(Val::Px(1.4)),
                        border_radius: BorderRadius::all(Val::Px(s * 0.36)),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::FlexEnd,
                        ..default()
                    },
                    BackgroundColor(color),
                    BorderColor::all(UiPalette::PANEL_HEADER),
                ))
                .with_children(|mc| {
                    mc.spawn((
                        Node {
                            width: Val::Px(s * 0.30),
                            height: Val::Px(s * 0.38),
                            border_radius: BorderRadius::all(Val::Px(s * 0.18)),
                            ..default()
                        },
                        BackgroundColor(UiPalette::PANEL_HEADER),
                    ));
                });
            }
            ItemId::Treat | ItemId::StarTreat => {
                let col = if item_id == ItemId::StarTreat {
                    UiPalette::ACCENT_GOLD
                } else {
                    mix_ui_color(UiPalette::ACCENT_GOLD, THEME.characters.leather_light, 0.45)
                };
                root.spawn((
                    Node {
                        width: Val::Px(s * 0.80),
                        height: Val::Px(s * 0.58),
                        border: UiRect::all(Val::Px(1.3)),
                        border_radius: BorderRadius::all(Val::Px(s * 0.28)),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                    BackgroundColor(col),
                    BorderColor::all(UiPalette::PANEL_HEADER),
                ))
                .with_children(|tr| {
                    if item_id == ItemId::StarTreat {
                        tr.spawn((
                            Node {
                                width: Val::Px(s * 0.28),
                                height: Val::Px(s * 0.28),
                                border_radius: BorderRadius::all(Val::Px(2.0)),
                                ..default()
                            },
                            BackgroundColor(Color::WHITE),
                        ));
                    }
                });
            }
            ItemId::RoboPass | ItemId::AntPass => {
                root.spawn((
                    Node {
                        width: Val::Px(s * 0.86),
                        height: Val::Px(s * 0.62),
                        border: UiRect::all(Val::Px(1.4)),
                        border_radius: BorderRadius::all(Val::Px(3.0)),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::SpaceBetween,
                        padding: UiRect::axes(Val::Px(3.0), Val::Px(0.0)),
                        ..default()
                    },
                    BackgroundColor(color),
                    BorderColor::all(UiPalette::PANEL_HEADER),
                ))
                .with_children(|pass| {
                    pass.spawn((
                        Node {
                            width: Val::Px(3.5),
                            height: Val::Px(3.5),
                            border_radius: BorderRadius::all(Val::Px(2.0)),
                            ..default()
                        },
                        BackgroundColor(UiPalette::PANEL_HEADER),
                    ));
                    pass.spawn((
                        Node {
                            width: Val::Px(s * 0.34),
                            height: Val::Px(2.5),
                            ..default()
                        },
                        BackgroundColor(UiPalette::TEXT),
                    ));
                });
            }
            ItemId::RedDrive | ItemId::BlueDrive | ItemId::WhiteDrive | ItemId::GlitchedDrive => {
                let core_col = if item_id == ItemId::GlitchedDrive {
                    THEME.characters.crystal_cyan
                } else {
                    color
                };
                root.spawn((
                    Node {
                        width: Val::Px(s * 0.78),
                        height: Val::Px(s * 0.78),
                        border: UiRect::all(Val::Px(1.6)),
                        border_radius: BorderRadius::all(Val::Px(3.5)),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                    BackgroundColor(UiPalette::PANEL_HEADER),
                    BorderColor::all(core_col),
                ))
                .with_children(|drv| {
                    drv.spawn((
                        Node {
                            width: Val::Px(s * 0.36),
                            height: Val::Px(s * 0.36),
                            border_radius: BorderRadius::all(Val::Px(2.0)),
                            ..default()
                        },
                        BackgroundColor(core_col),
                    ));
                });
            }
        });
}

/// Процедурный 2D-герб ранга мастерства / достижения (SDF-иконка из `artwork` или векторный фолбэк).
pub fn spawn_rank_crest_icon(
    parent: &mut ChildSpawnerCommands,
    size_px: f32,
    rank_color: Color,
    artwork: Option<&UiArtworkCache>,
) {
    let s = size_px.max(18.0);
    if let Some(crest_h) = artwork.and_then(|a| a.icon(UiArtIcon::RankCrest)) {
        parent
            .spawn((
                Node {
                    width: Val::Px(s),
                    height: Val::Px(s),
                    flex_shrink: 0.0,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                },
            ))
            .with_children(|wrap| {
                wrap.spawn((
                    tinted_image_node(crest_h, rank_color),
                    Node {
                        width: Val::Px(s),
                        height: Val::Px(s),
                        ..default()
                    },
                ));
            });
        return;
    }

    parent
        .spawn((
            Node {
                width: Val::Px(s),
                height: Val::Px(s),
                flex_shrink: 0.0,
                border: UiRect::all(Val::Px(1.8)),
                border_radius: BorderRadius::px(4.0, 4.0, s * 0.45, s * 0.45),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(mix_ui_color(UiPalette::PANEL_HEADER, rank_color, 0.25)),
            BorderColor::all(rank_color),
        ))
        .with_children(|shield| {
            shield.spawn((
                Node {
                    width: Val::Px(s * 0.42),
                    height: Val::Px(s * 0.42),
                    border: UiRect::all(Val::Px(1.0)),
                    border_radius: BorderRadius::all(Val::Px(s * 0.21)),
                    ..default()
                },
                BackgroundColor(rank_color),
                BorderColor::all(THEME.ui.cream_text),
            ));
        });
}

/// Иконка мирового события (128x128 PNG с тёмным контуром или круговой глиф-фолбэк).
pub fn spawn_world_event_icon(
    parent: &mut ChildSpawnerCommands,
    size_px: f32,
    id: ScheduledWorldEventId,
    ev_color: Color,
    fallback_glyph: &str,
    artwork: Option<&UiArtworkCache>,
) {
    let s = size_px.max(24.0);
    if let Some(event_h) = artwork.and_then(|a| a.world_event(id)) {
        parent.spawn((
            ImageNode::new(event_h),
            Node {
                width: Val::Px(s),
                height: Val::Px(s),
                flex_shrink: 0.0,
                ..default()
            },
        ));
        return;
    }

    parent
        .spawn((
            Node {
                width: Val::Px(s),
                height: Val::Px(s),
                flex_shrink: 0.0,
                border: UiRect::all(Val::Px(2.0)),
                border_radius: BorderRadius::all(Val::Px(s * 0.5)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(UiPalette::BSS_CARD_SUBTLE),
            BorderColor::all(ev_color),
        ))
        .with_children(|ic| {
            ic.spawn((
                Node {
                    width: Val::Px(s * 0.67),
                    height: Val::Px(s * 0.67),
                    border_radius: BorderRadius::all(Val::Px(s * 0.34)),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                BackgroundColor(ev_color),
            ))
            .with_children(|badge| {
                spawn_label(badge, fallback_glyph, 11.5, Color::WHITE);
            });
        });
}

/// 2D-карточка коллекционного стикера (вырубной 128x128 PNG-арт из `artwork` или процедурный фолбэк).
pub fn spawn_sticker_icon(
    parent: &mut ChildSpawnerCommands,
    size_px: f32,
    id: StickerId,
    accent_color: Color,
    artwork: Option<&UiArtworkCache>,
) {
    let s = size_px.max(22.0);
    if let Some(sticker_h) = artwork.and_then(|a| a.sticker(id)) {
        parent.spawn((
            ImageNode::new(sticker_h),
            Node {
                width: Val::Px(s + 2.0),
                height: Val::Px(s + 2.0),
                flex_shrink: 0.0,
                ..default()
            },
        ));
        return;
    }

    let tag = format!("{id:?}").to_ascii_lowercase();
    let inner_bg = mix_ui_color(UiPalette::PANEL_HEADER, accent_color, 0.24);
    parent
        .spawn((
            Node {
                width: Val::Px(s),
                height: Val::Px(s),
                flex_shrink: 0.0,
                position_type: PositionType::Relative,
                border: UiRect::all(Val::Px(2.0)),
                border_radius: BorderRadius::px(6.0, 3.0, 6.0, 6.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(inner_bg),
            BorderColor::all(THEME.ui.cream_text),
        ))
        .with_children(|st| {
            // Загнутый правый верхний уголок наклейки
            st.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    right: Val::Px(0.0),
                    top: Val::Px(0.0),
                    width: Val::Px((s * 0.26).max(6.0)),
                    height: Val::Px((s * 0.26).max(6.0)),
                    border_radius: BorderRadius::bottom_left(Val::Px(4.0)),
                    ..default()
                },
                BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.85)),
            ));

            // Внутренний силуэт по виду стикера
            if tag.contains("crown") || tag.contains("king") || tag.contains("royal") {
                st.spawn(Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: Val::Px(1.5),
                    ..default()
                })
                .with_children(|c| {
                    c.spawn(Node {
                        column_gap: Val::Px(2.0),
                        align_items: AlignItems::FlexEnd,
                        ..default()
                    })
                    .with_children(|pts| {
                        for h in [0.22_f32, 0.34_f32, 0.22_f32] {
                            pts.spawn((
                                Node {
                                    width: Val::Px(s * 0.12),
                                    height: Val::Px(s * h),
                                    border_radius: BorderRadius::top(Val::Px(2.0)),
                                    ..default()
                                },
                                BackgroundColor(accent_color),
                            ));
                        }
                    });
                    c.spawn((
                        Node {
                            width: Val::Px(s * 0.52),
                            height: Val::Px(s * 0.16),
                            border_radius: BorderRadius::all(Val::Px(2.0)),
                            ..default()
                        },
                        BackgroundColor(THEME.ui.gold),
                    ));
                });
            } else if tag.contains("leaf") || tag.contains("clover") || tag.contains("sprout") {
                st.spawn((
                    Node {
                        width: Val::Px(s * 0.48),
                        height: Val::Px(s * 0.48),
                        border: UiRect::all(Val::Px(1.2)),
                        border_radius: BorderRadius::px(s * 0.24, 3.0, s * 0.24, 3.0),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                    BackgroundColor(accent_color),
                    BorderColor::all(THEME.ui.cream_text),
                ))
                .with_children(|leaf| {
                    leaf.spawn((
                        Node {
                            width: Val::Px(2.0),
                            height: Val::Px(s * 0.30),
                            ..default()
                        },
                        BackgroundColor(THEME.ui.cream_text),
                    ));
                });
            } else if tag.contains("honey") || tag.contains("drop") || tag.contains("nectar") {
                spawn_honey_drop_icon(st, s * 0.62, artwork);
            } else if tag.contains("star") || tag.contains("sun") || tag.contains("flower") {
                spawn_pollen_flower_icon(st, s * 0.66, accent_color, artwork);
            } else {
                // Кристалл / самоцвет-стикер по умолчанию с бликом
                st.spawn((
                    Node {
                        width: Val::Px(s * 0.48),
                        height: Val::Px(s * 0.48),
                        border: UiRect::all(Val::Px(1.5)),
                        border_radius: BorderRadius::all(Val::Px(s * 0.16)),
                        align_items: AlignItems::FlexStart,
                        justify_content: JustifyContent::FlexStart,
                        padding: UiRect::all(Val::Px(2.5)),
                        ..default()
                    },
                    BackgroundColor(accent_color),
                    BorderColor::all(THEME.ui.cream_text),
                ))
                .with_children(|gem| {
                    gem.spawn((
                        Node {
                            width: Val::Px((s * 0.14).max(3.0)),
                            height: Val::Px((s * 0.14).max(3.0)),
                            border_radius: BorderRadius::all(Val::Px(2.0)),
                            ..default()
                        },
                        BackgroundColor(Color::WHITE),
                    ));
                });
            }
        });
}

/// 2D-портрет полевого моба или босса (`ImageNode` PNG с контуром или векторный фолбэк).
pub fn spawn_entity_portrait(
    parent: &mut ChildSpawnerCommands,
    size_px: f32,
    kind: EntityInspectKind,
    accent: Color,
    artwork: Option<&UiArtworkCache>,
) {
    let s = size_px.max(20.0);
    if let Some(handle) = artwork.and_then(|a| a.entity(kind)) {
        parent.spawn((
            ImageNode::new(handle),
            Node {
                width: Val::Px(s),
                height: Val::Px(s),
                flex_shrink: 0.0,
                ..default()
            },
        ));
        return;
    }
    let (body_col, eye_col, badge_bg, is_boss) = match kind {
        EntityInspectKind::Mob(m) => match m {
            MobKind::Ladybug => (Color::srgb_u8(0xDC, 0x26, 0x26), Color::srgb_u8(0x1E, 0x29, 0x3B), UiPalette::CARD_DANGER, false),
            MobKind::RhinoBeetle => (Color::srgb_u8(0x25, 0x63, 0xEB), Color::srgb_u8(0xFE, 0xF0, 0x8A), UiPalette::CARD_INFO, false),
            MobKind::Spider => (Color::srgb_u8(0x1E, 0x29, 0x3B), THEME.characters.mob_eye_dark, UiPalette::PANEL_SUBTLE, false),
            MobKind::Scorpion => (Color::srgb_u8(0x6D, 0x28, 0xD9), THEME.characters.mob_scorpion_stinger, UiPalette::CARD_MYTHIC, false),
            MobKind::Werewolf => (Color::srgb_u8(0x64, 0x74, 0x8B), THEME.characters.mob_eye_dark, UiPalette::PANEL_SUBTLE, false),
            MobKind::Mantis => (Color::srgb_u8(0x16, 0xA3, 0x4A), Color::srgb_u8(0xFE, 0xF0, 0x8A), UiPalette::CARD_SUCCESS, false),
            MobKind::Ant => (Color::srgb_u8(0xEA, 0x58, 0x0C), THEME.characters.mob_eye_light, UiPalette::CARD_GOLD, false),
            MobKind::CaveMonster => (Color::srgb_u8(0x02, 0x84, 0xC7), THEME.characters.crystal_cyan, UiPalette::CARD_INFO, false),
            MobKind::MiniCrab => (Color::srgb_u8(0xF9, 0x73, 0x16), Color::WHITE, UiPalette::CARD_GOLD, false),
        },
        EntityInspectKind::Boss(b) => match b {
            BossKind::KingBeetle => (Color::srgb_u8(0x1D, 0x4E, 0xD8), THEME.characters.king_beetle_gold, UiPalette::CARD_INFO, true),
            BossKind::StumpSnail => (THEME.characters.snail_shell, THEME.characters.snail_shell_spiral, UiPalette::CARD_SUCCESS, true),
            BossKind::MondoChick => (Color::srgb_u8(0xFA, 0xCC, 0x15), THEME.characters.chick_beak, UiPalette::CARD_GOLD, true),
            BossKind::CoconutCrab => (THEME.characters.coconut_shell, THEME.characters.mob_eye_dark, UiPalette::CARD_DANGER, true),
            BossKind::TunnelGolem => (THEME.characters.tunnel_arch, THEME.characters.crystal_cyan, UiPalette::CARD_INFO, true),
        },
    };

    parent
        .spawn((
            Node {
                width: Val::Px(s),
                height: Val::Px(s),
                flex_shrink: 0.0,
                position_type: PositionType::Relative,
                border: UiRect::all(Val::Px(if is_boss { 2.0 } else { 1.5 })),
                border_radius: BorderRadius::all(Val::Px(s * 0.28)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(badge_bg),
            BorderColor::all(accent),
        ))
        .with_children(|box_n| {
            // Верхний глянцевый блик карточки существа
            box_n.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(2.0),
                    right: Val::Px(2.0),
                    top: Val::Px(1.5),
                    height: Val::Px((s * 0.14).clamp(3.0, 7.0)),
                    border_radius: BorderRadius::all(Val::Px(3.0)),
                    ..default()
                },
                BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.12)),
            ));
            // Корона или рожки/усики сверху для боссов и мобов
            if is_boss {
                box_n.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        top: Val::Px(s * 0.08),
                        width: Val::Px(s * 0.50),
                        height: Val::Px((s * 0.16).max(3.5)),
                        border_radius: BorderRadius::all(Val::Px(2.0)),
                        ..default()
                    },
                    BackgroundColor(THEME.ui.gold),
                ));
            } else {
                for is_left in [true, false] {
                    box_n.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            top: Val::Px(s * 0.10),
                            left: if is_left { Val::Px(s * 0.26) } else { Val::Auto },
                            right: if is_left { Val::Auto } else { Val::Px(s * 0.26) },
                            width: Val::Px((s * 0.10).max(2.5)),
                            height: Val::Px((s * 0.16).max(3.5)),
                            border_radius: BorderRadius::top(Val::Px(2.0)),
                            ..default()
                        },
                        BackgroundColor(eye_col),
                    ));
                }
            }
            // Голова / панцирь существа
            box_n
                .spawn((
                    Node {
                        width: Val::Px(s * 0.66),
                        height: Val::Px(s * 0.56),
                        margin: UiRect::top(Val::Px(if is_boss { s * 0.12 } else { s * 0.08 })),
                        border: UiRect::all(Val::Px(1.2)),
                        border_radius: BorderRadius::all(Val::Px(s * 0.26)),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::SpaceAround,
                        padding: UiRect::axes(Val::Px(2.0), Val::Px(0.0)),
                        ..default()
                    },
                    BackgroundColor(body_col),
                    BorderColor::all(UiPalette::PANEL_HEADER),
                ))
                .with_children(|head| {
                    for _ in 0..2 {
                        head.spawn((
                            Node {
                                width: Val::Px((s * 0.15).max(3.0)),
                                height: Val::Px((s * 0.15).max(3.0)),
                                border_radius: BorderRadius::all(Val::Px(3.0)),
                                ..default()
                            },
                            BackgroundColor(eye_col),
                        ));
                    }
                });
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn srgb_luminance(c: Color) -> f32 {
        let s = Srgba::from(c);
        0.2126 * s.red + 0.7152 * s.green + 0.0722 * s.blue
    }

    #[test]
    fn ui_palette_keeps_readable_contrast_and_semantic_distinction() {
        let panel_lum = srgb_luminance(UiPalette::PANEL_BG);
        let text_lum = srgb_luminance(UiPalette::TEXT);
        let muted_lum = srgb_luminance(UiPalette::TEXT_MUTED);
        assert!(text_lum - panel_lum > 0.65);
        assert!(muted_lum - panel_lum > 0.40);
        assert_ne!(UiPalette::POLLEN_RED, UiPalette::POLLEN_BLUE);
        assert_ne!(UiPalette::POLLEN_RED, UiPalette::CRIT_GREEN);
        assert_ne!(UiPalette::ACCENT_GOLD, UiPalette::ACCENT_GREEN);
    }

    #[test]
    fn ability_icon_meta_covers_all_17_abilities_with_unique_glyphs() {
        use std::collections::HashSet;
        let all = [
            AbilityKind::Haste,
            AbilityKind::Focus,
            AbilityKind::Melody,
            AbilityKind::Bomb,
            AbilityKind::HoneyMark,
            AbilityKind::PollenMark,
            AbilityKind::Inspire,
            AbilityKind::BlueBoost,
            AbilityKind::RedBoost,
            AbilityKind::WhiteBoost,
            AbilityKind::TabbyLove,
            AbilityKind::Beamstorm,
            AbilityKind::GumdropBarrage,
            AbilityKind::RedPulse,
            AbilityKind::BluePulse,
            AbilityKind::FestiveGift,
            AbilityKind::MindHack,
        ];
        let mut glyphs = HashSet::new();
        for kind in all {
            let m = ability_icon_meta(kind);
            assert!(!m.default_label.is_empty());
            assert!(glyphs.insert(m.glyph), "duplicate glyph for {kind:?}: {}", m.glyph);
        }
    }

    #[test]
    fn amulet_bonus_lines_respect_ru_and_en_languages() {
        let mut bonuses = PartialAmuletBonuses::default();
        bonuses.pollen_bonus = Some(0.15);
        bonuses.crit_chance_bonus = Some(0.04);

        let ru = format_amulet_bonus_lines(&bonuses, AppLanguage::Ru);
        assert_eq!(ru[0].0, "+15% Вся пыльца");

        let en = format_amulet_bonus_lines(&bonuses, AppLanguage::En);
        assert_eq!(en[0].0, "+15% Total Pollen");
        assert!(!en
            .iter()
            .any(|(s, _)| s.chars().any(|c| ('\u{0400}'..='\u{04FF}').contains(&c))));
    }

    #[test]
    fn ui_scale_and_rarity_palette_are_consistent() {
        assert_eq!(compute_ui_scale_for_height(1080.0), 1.0);
        assert_eq!(compute_ui_scale_for_height(0.0), 1.0);
        assert_eq!(compute_ui_scale_for_height(f32::NAN), 1.0);
        assert!(compute_ui_scale_for_height(720.0) >= THEME.ui_design.ui_scale_min);
        assert!(compute_ui_scale_for_height(2160.0) <= THEME.ui_design.ui_scale_max);
        assert_ne!(rarity_color(RarityTier::Epic), rarity_color(RarityTier::Legendary));
        assert_ne!(rarity_color(RarityTier::Legendary), rarity_color(RarityTier::Event));
        assert_ne!(rarity_card_bg(RarityTier::Rare), rarity_card_bg(RarityTier::Mythic));
    }

    #[test]
    fn parse_colored_stat_lines_splits_and_colors_keywords() {
        let lines = parse_colored_stat_lines(
            "Red branch: +55% red pollen, +28% swarm damage & +14% defense.",
        );
        assert_eq!(lines.len(), 4);
        assert_eq!(lines[0].0, "Red branch");
        assert_eq!(lines[0].1, UiPalette::BSS_TEXT_MUTED);
        assert_eq!(lines[1].0, "+55% red pollen");
        assert_eq!(lines[1].1, UiPalette::POLLEN_RED);
        assert_eq!(lines[2].0, "+28% swarm damage");
        assert_eq!(lines[2].1, UiPalette::ACCENT_RED);
        assert_eq!(lines[3].0, "+14% defense");
        assert_eq!(lines[3].1, UiPalette::ACCENT_GREEN);

        let crit = parse_colored_stat_lines("+4% шанс крита | +30% скорость | +40% вместимость");
        assert_eq!(crit.len(), 3);
        assert_eq!(crit[0].1, UiPalette::CRIT_GREEN);
        assert_eq!(crit[1].1, UiPalette::ACCENT_BLUE);
        assert_eq!(crit[2].1, UiPalette::ACCENT_GOLD);
    }
}

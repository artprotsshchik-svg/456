//! Полный Chunky Game UI на `bevy_ui` поверх `roymed_core` (`HudSnapshot`, `GameSaveState`, `GameCatalog`).

pub mod artwork;
pub mod common;
pub mod hud;
pub mod inventory_map_ranks;
pub mod modals;
pub mod screens;
pub mod shop;
pub mod swarm;

use bevy::input::mouse::AccumulatedMouseScroll;
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui::{Pressed, UiScale, UiTransform};
use bevy::ui_widgets::{Activate, Button as UiButton};
use bevy::window::PrimaryWindow;
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;
use roymed_core::catalog::JellyKind;
use roymed_core::logic::{
    apply_memory_match_completion, auto_transform_bee_with_jelly_opts, buy_and_hatch_egg,
    buy_ant_pass, buy_consumable_with_tickets, buy_hive_slot,
    buy_or_equip_backpack, buy_or_equip_belt, buy_or_equip_boots, buy_or_equip_guard,
    buy_or_equip_mask, buy_or_equip_sprinkler, buy_or_equip_tool, buy_or_place_event_bee,
    buy_robo_drive_offer, buy_robo_pass, buy_special_shop_item, buy_star_treat,
    buy_sticker_with_tickets, buy_treats_pack, claim_badge_reward,
    claim_free_ant_pass, claim_free_robo_pass, claim_meta_milestone, collect_blender_craft,
    create_initial_save_state, enhance_digital_bee_with_drive,
    feed_bee_treats,
    get_hive_slot_map, get_max_affordable_treats, get_treats_needed_for_next_level,
    give_bee_star_treat, hatch_inventory_egg, import_save_state_from_text_localized,
    level_all_bees_uniformly, mark_all_unlocked_fields_seen, move_bee_to_hive_slot,
    resolve_boss_amulet_drop, speed_up_blender_with_tickets, stack_sticker, start_blender_craft,
    start_memory_match_session, swap_hive_bees, transform_bee_with_jelly,
    unlock_or_place_digital_bee, AntPassPayment, BossAmuletDecision, BuyOrPlaceEventBeeOptions,
    EventBeePayment, RoboPassPayment,
};
use roymed_core::types::{
    AppLanguage, AutoJellyPreset, AutoJellyResult, AutoJellyTarget, BackpackId, BadgeId,
    BeeSpeciesId, BeltId, BlenderRecipeId, BootsId, BossAmuletDropOffer, ConsumableItemId,
    DriveItemId, EggHatchResult, EggId, EntityInspectKind, GamePhase, GuardId,
    HotbarAssignableId, ItemId, MaskId, MemoryMatchCard, MemoryMatchRewardDef, MemoryMatchTierId,
    MetaMilestoneId, OfflineSummary, PollenColor, RarityTier, RoboUpgradeId, SprinklerId,
    StickerId, ToolId,
};

use crate::app::{HudSnapshotState, RobloxControlsState, SimEngineResource};
use crate::audio::{
    play_memory_flip_sound, play_ui_sound, SoundBank, SoundChannel, SoundEngineState, UiSoundKind,
};
use crate::i18n::{
    auto_jelly_target_label, format_num_ui, language_button_label, pick, window_title,
};
use crate::render::{EntityInfoHotspot, GameUpdateSet, PortraitKey, StudioPortraitCache};
use crate::theme::{parse_theme_color_or, GraphicsSettings, THEME};

use self::artwork::UiArtworkCache;
use self::common::{
    compute_ui_scale_for_height, export_save_to_file_and_clipboard, now_epoch_ms,
    read_import_file_text, read_save_from_clipboard, save_state_to_disk,
    spawn_3d_portrait_or_fallback, ButtonBaseBg, UiPalette,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkshopTab {
    Swarm,
    BeeIndex,
    Shop,
    Inventory,
    Map,
    Ranks,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BeeIndexFilter {
    All,
    Owned,
    Missing,
    Gifted,
    DuplicateGifted,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShopSubtab {
    Gear,
    Equipment,
    Boosts,
}

#[derive(Debug, Clone)]
pub struct MemoryMatchSession {
    pub tier_id: MemoryMatchTierId,
    pub cards: Vec<MemoryMatchCard>,
    pub flipped: Vec<usize>,
    pub matched: Vec<usize>,
    pub rewards: Vec<MemoryMatchRewardDef>,
    pub tries_left: usize,
    pub reveal_timer: f32,
    pub settled: bool,
}

#[derive(Debug, Clone)]
pub struct ActiveBannerToast {
    pub text: String,
    pub subtext: Option<String>,
    pub color: Color,
    pub timer: f32,
}

#[derive(Debug, Clone)]
pub struct AutoJellyUiReport {
    pub bee_uid: String,
    pub target_label: String,
    pub before_species_name: String,
    pub before_gifted: bool,
    pub jelly_kind: JellyKind,
    pub budget_used: u64,
    pub result: AutoJellyResult,
}

#[derive(Resource)]
pub struct UiState {
    pub has_saved_progress: bool,
    pub offline_summary: Option<OfflineSummary>,
    pub offline_banner_shown: bool,
    pub active_tab: Option<WorkshopTab>,
    pub shop_subtab: ShopSubtab,
    pub selected_bee_uid: Option<String>,
    pub swap_source_uid: Option<String>,
    pub replace_selected_slot: bool,
    pub auto_jelly_kind: JellyKind,
    pub auto_jelly_target: AutoJellyTarget,
    pub auto_jelly_require_gifted: bool,
    pub auto_jelly_max_attempts: u64,
    pub auto_jelly_species_picker_open: bool,
    pub auto_jelly_report: Option<AutoJellyUiReport>,
    pub bee_index_filter: BeeIndexFilter,
    pub bee_index_rarity_filter: Option<RarityTier>,
    pub expanded_pollen_color: Option<PollenColor>,
    pub bag_drag: Option<BagDragState>,
    pub custom_treat_amount: u64,
    pub treat_input_active: bool,
    pub treat_input_fresh: bool,
    pub confirm_reset: bool,
    pub save_notice: Option<String>,
    pub save_import_open: bool,
    pub save_import_buffer: String,
    pub inspector_feedback: Option<String>,
    pub egg_hatch_result: Option<EggHatchResult>,
    pub blender_open: bool,
    pub robo_terminal_open: bool,
    pub boss_amulet_offer: Option<BossAmuletDropOffer>,
    pub memory_match: Option<MemoryMatchSession>,
    pub inspect_entity: Option<(EntityInfoHotspot, EntityInspectKind)>,
    pub banner_toast: Option<ActiveBannerToast>,
    pub rng: ChaCha8Rng,
    pub autosave_timer: f32,
    pub hud_rebuild_cooldown: f32,
    pub pending_hud_refresh: bool,
    pub saved_drawer_scroll_y: f32,
    pub bee_details_expanded: bool,
    pub last_animated_drawer_tab: Option<WorkshopTab>,
    pub last_animated_modal_sig: u8,
    pub animate_drawer_open: bool,
    pub animate_modal_open: bool,
    pub badges_grid_view: bool,
    pub inventory_grid_view: bool,
    pub dirty: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BagDragState {
    pub item_id: Option<ItemId>,
    pub assignable_id: Option<HotbarAssignableId>,
    pub can_use: bool,
    pub press_pos: Vec2,
    pub active: bool,
}

fn bag_drag_display_name<'a>(
    catalog: &'a roymed_core::catalog::GameCatalog,
    save: &roymed_core::types::GameSaveState,
    item_id: Option<ItemId>,
    assignable_id: Option<HotbarAssignableId>,
    lang: AppLanguage,
) -> &'a str {
    if let Some(iid) = item_id {
        roymed_core::i18n::item_name(catalog, iid, lang)
    } else if assignable_id == Some(HotbarAssignableId::Sprinkler) {
        if let Some(sid) = save.sprinkler_id {
            roymed_core::i18n::sprinkler_name(catalog, sid, lang)
        } else {
            pick(lang, "Постановщик спринклеров", "Sprinkler Builder")
        }
    } else {
        pick(lang, "Предмет", "Item")
    }
}

impl Default for UiState {
    fn default() -> Self {
        Self {
            has_saved_progress: false,
            offline_summary: None,
            offline_banner_shown: false,
            active_tab: None,
            shop_subtab: ShopSubtab::Gear,
            selected_bee_uid: None,
            swap_source_uid: None,
            replace_selected_slot: false,
            auto_jelly_kind: JellyKind::RoyalJelly,
            auto_jelly_target: AutoJellyTarget::Preset(AutoJellyPreset::LegendaryPlus),
            auto_jelly_require_gifted: false,
            auto_jelly_max_attempts: 100,
            auto_jelly_species_picker_open: false,
            auto_jelly_report: None,
            bee_index_filter: BeeIndexFilter::All,
            bee_index_rarity_filter: None,
            expanded_pollen_color: None,
            bag_drag: None,
            custom_treat_amount: 10,
            treat_input_active: false,
            treat_input_fresh: false,
            confirm_reset: false,
            save_notice: None,
            save_import_open: false,
            save_import_buffer: String::new(),
            inspector_feedback: None,
            egg_hatch_result: None,
            blender_open: false,
            robo_terminal_open: false,
            boss_amulet_offer: None,
            memory_match: None,
            inspect_entity: None,
            banner_toast: None,
            rng: ChaCha8Rng::seed_from_u64(0xB335_0A7A_1337),
            autosave_timer: 15.0,
            hud_rebuild_cooldown: 0.0,
            pending_hud_refresh: false,
            saved_drawer_scroll_y: 0.0,
            bee_details_expanded: false,
            last_animated_drawer_tab: None,
            last_animated_modal_sig: 0,
            animate_drawer_open: false,
            animate_modal_open: false,
            badges_grid_view: true,
            inventory_grid_view: true,
            dirty: true,
        }
    }
}

impl UiState {
    pub fn is_modal_open(&self) -> bool {
        self.egg_hatch_result.is_some()
            || self.blender_open
            || self.robo_terminal_open
            || self.boss_amulet_offer.is_some()
            || self.memory_match.is_some()
    }

    pub fn is_blocking_world(&self, phase: GamePhase) -> bool {
        phase != GamePhase::Playing || self.is_modal_open()
    }

    pub fn is_drawer_or_modal_open(&self, phase: GamePhase) -> bool {
        phase != GamePhase::Playing || self.active_tab.is_some() || self.is_modal_open()
    }

    pub fn mark_dirty(&mut self) {
        self.dirty = true;
    }
}

#[derive(Component)]
pub struct UiRootMarker;

#[derive(Component)]
pub struct UiDrawerPanel;

#[derive(Component)]
pub struct UiScrollContainer;

#[derive(Component, Clone, Copy)]
pub struct DraggableBagItem {
    pub item_id: Option<ItemId>,
    pub assignable_id: Option<HotbarAssignableId>,
    pub can_use: bool,
}

#[derive(Component)]
pub struct FreeScreenDropZone;

#[derive(Component)]
pub struct BagDragGhostOverlay;

/// Маркер плавного появления модального окна/дроуэра (`progress: 0..1`).
#[derive(Component, Clone, Copy)]
pub struct UiAnimatedPanel {
    pub progress: f32,
}

/// Возвращает пару компонентов для плавного появления панели только при открытии.
pub fn animated_panel_components(animate: bool) -> (UiAnimatedPanel, UiTransform) {
    if animate {
        (
            UiAnimatedPanel { progress: 0.0 },
            UiTransform {
                scale: Vec2::splat(THEME.ui_design.ui_open_start_scale),
                ..default()
            },
        )
    } else {
        (UiAnimatedPanel { progress: 1.0 }, UiTransform::default())
    }
}

#[derive(Component, Clone)]
pub enum UiAction {
    // Screens & global
    ResumeGame,
    ToggleMute,
    AdjustVolume(SoundChannel, f32),
    ToggleScreenShake,
    ToggleClickToMove,
    ToggleGraphicsPreset,
    CycleShadowQuality,
    CycleDrawDistance,
    CycleParticleDensity,
    CycleMsaa,
    ToggleVsync,
    CycleFpsCap,
    AdjustUiScale(f32),
    ToggleLanguage,
    ManualSave,
    ExportSaveData,
    ImportSaveFromClipboard,
    ImportSaveFromFile,
    ToggleSavePasteMode,
    ApplySavePasteText,
    ClearSavePasteText,
    AskResetConfirm(bool),
    ConfirmResetProgress,
    ZoomAdjust(f64),
    CloseInspectEntity,

    // Navigation & HUD actions
    ToggleTab(WorkshopTab),
    CloseDrawer,
    SetShopSubtab(ShopSubtab),
    ToggleBadgesGridView,
    ToggleInventoryGridView,
    ToggleShiftLock,
    ToggleAutoSwing,
    ConvertPollen,
    InteractNearby,
    UseHotbarSlot(usize),

    // Swarm / Hive / Bee Inspector
    SelectBee(Option<String>),
    StartSwapBee(String),
    CancelSwap,
    MoveBeeToSlot(u32),
    ToggleReplaceSelectedSlot,
    BuyHiveSlot,
    BuyAndHatchEgg(EggId),
    HatchInventoryEgg(EggId),
    BuyEventBee(BeeSpeciesId, bool),
    ToggleTreatInputActive,
    AdjustCustomTreatAmount(i64),
    SetMaxAffordableTreatAmount,
    BuyTreatsAmount(u64),
    LevelBeesUniformly(bool),
    BuyStarTreat,
    FeedBeeTreats(String, u64),
    FeedBeeToNextLevel(String),
    GiveBeeStarTreat(String),
    TransformBeeJelly(String, JellyKind),
    SetAutoJellyKind(JellyKind),
    SetAutoJellyTarget(AutoJellyTarget),
    ToggleAutoJellyRequireGifted,
    SetAutoJellyMaxAttempts(u64),
    ToggleAutoJellySpeciesPicker,
    ToggleBeeDetails,
    RunAutoJelly(String),
    TogglePollenBreakdownColor(PollenColor),
    SetBeeIndexFilter(BeeIndexFilter),
    SetBeeIndexRarityFilter(Option<RarityTier>),

    // Shop: Gear / Equipment / Boosts / Robo
    BuyOrEquipTool(ToolId),
    BuyOrEquipBackpack(BackpackId),
    BuyOrEquipSprinkler(SprinklerId),
    BuyOrEquipMask(MaskId),
    BuyOrEquipBoots(BootsId),
    BuyOrEquipBelt(BeltId),
    BuyOrEquipGuard(GuardId),
    BuyTicketConsumable(ConsumableItemId, i64),
    BuySpecialShopItem(ItemId),
    BuySticker(StickerId),
    StackSticker(StickerId),
    ClaimFreeRoboPass,
    BuyRoboPass(bool),
    StartRoboChallenge,
    CompleteRoboRound,
    StartNextRoboRound,
    BuyRoboUpgrade(RoboUpgradeId),
    SkipRoboUpgrade,
    RerollRoboUpgrades,
    AbandonRoboChallenge,
    BuyRoboDrive(DriveItemId),
    UnlockDigitalBee,
    EnhanceDigitalBee(DriveItemId),

    // Inventory & Hotbar
    UseBoostItem(ItemId),

    // Map & World Events
    PlantMagicBean,
    StartHoneystorm,
    StartStickBug,
    StartMeteorShower,
    StartGumdropRain,
    ClaimFreeAntPass,
    BuyAntPass(bool),
    StartAntChallenge,
    StartMemoryMatch(MemoryMatchTierId),

    // Ranks / Badges / Milestones
    ClaimBadge(BadgeId),
    ClaimMetaMilestone(MetaMilestoneId),

    // Modals
    CloseEggHatchModal,
    OpenBlenderModal,
    CloseBlenderModal,
    OpenRoboTerminalModal,
    CloseRoboTerminalModal,
    StartBlenderCraft(BlenderRecipeId, u32),
    CollectBlenderCraft,
    SpeedUpBlender,
    ResolveBossAmulet(bool),
    FlipMemoryCard(usize),
    FinishMemoryMatch,
}

#[derive(Resource, Default)]
struct LastHudSignature(Option<hud::HudStructuralSignature>);

pub struct GameUiPlugin;

impl Plugin for GameUiPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<UiState>()
            .init_resource::<LastHudSignature>()
            .add_observer(on_ui_button_activate)
            .add_systems(
                Update,
                (
                    sync_ui_scale_system,
                    update_button_visuals_system,
                    animate_ui_panels_system,
                    bag_drag_and_drop_system,
                    scroll_ui_system,
                    sync_ui_from_sim_events_system,
                    tick_ui_timers_system,
                    hud::patch_hud_live_system,
                    autosave_system,
                    rebuild_ui_when_dirty_system,
                    update_hud_hover_tooltip_system,
                )
                    .chain()
                    .in_set(GameUpdateSet::Camera),
            );
    }
}

fn trigger_offline_banner_if_needed(sim: &mut SimEngineResource, ui: &mut UiState) {
    if ui.offline_banner_shown {
        return;
    }
    let Some(sum) = ui.offline_summary else {
        return;
    };
    ui.offline_banner_shown = true;
    let lang = sim.engine.save().resolved_language();
    let mins = (sum.elapsed_sec / 60.0).round().max(1.0) as u64;
    let mut parts = vec![match lang {
        AppLanguage::Ru => format!("оффлайн {mins} мин"),
        AppLanguage::En => format!("offline {mins} min"),
    }];
    if sum.blender_completed {
        parts.push(pick(lang, "блендер готов", "blender ready").to_string());
    }
    let banner_msg = match lang {
        AppLanguage::Ru => format!("С возвращением! ({})", parts.join(" · ")),
        AppLanguage::En => format!("Welcome back! ({})", parts.join(" | ")),
    };
    sim.engine
        .announce_banner(&banner_msg, Some("#FDE047"), None);
}

fn sync_ui_from_sim_events_system(
    mut sim: ResMut<SimEngineResource>,
    mut hud: ResMut<HudSnapshotState>,
    mut ui: ResMut<UiState>,
    sound_state: Res<SoundEngineState>,
    roblox_ctrl: Res<RobloxControlsState>,
    last_sig: Res<LastHudSignature>,
) {
    if hud.dirty {
        hud.dirty = false;
        let phase = sim.engine.world().phase;
        let snap = sim.engine.latest_hud_snapshot();
        let sig = hud::compute_hud_structural_signature(
            sim.engine.catalog(),
            sim.engine.save(),
            snap,
            &ui,
            phase,
            &sound_state,
            &roblox_ctrl,
        );
        if last_sig.0.as_ref() != Some(&sig) {
            ui.pending_hud_refresh = true;
        }
    }

    // Проверяем накопленные UI-события в UiState (если app.rs переслал или через ресурс).
    // Чтобы не терять баннеры из HudSnapshot:
    if let Some(snap) = sim.engine.latest_hud_snapshot().cloned() {
        if let Some(banner) = snap.banner {
            if !banner.text.trim().is_empty() {
                let need_update = ui
                    .banner_toast
                    .as_ref()
                    .is_none_or(|cur| cur.text != banner.text);
                if need_update {
                    ui.banner_toast = Some(ActiveBannerToast {
                        text: banner.text,
                        subtext: banner.subtext,
                        color: parse_theme_color_or(&banner.color, UiPalette::ACCENT_GOLD),
                        timer: 2.6,
                    });
                    ui.dirty = true;
                }
            }
        }
        if ui.active_tab == Some(WorkshopTab::Swarm) && !snap.in_hive_zone {
            ui.active_tab = None;
            ui.selected_bee_uid = None;
            ui.dirty = true;
        }
    }

    // Если выбрана пчела в симуляции, синхронизируем выбранную пчелу
    let sim_sel = sim.engine.world().selected_bee_uid.clone();
    let in_hive = sim
        .engine
        .latest_hud_snapshot()
        .is_some_and(|s| s.in_hive_zone);
    if in_hive && sim_sel.is_some() && sim_sel != ui.selected_bee_uid {
        ui.selected_bee_uid = sim_sel;
        ui.active_tab = Some(WorkshopTab::Swarm);
        ui.dirty = true;
    }

    // Если блендер открылся или святилище открылось через Pending (см. app.rs)
    if sim.engine.world().phase == GamePhase::Playing && !ui.offline_banner_shown {
        trigger_offline_banner_if_needed(&mut sim, &mut ui);
    }
}

/// Адаптивно подстраивает `UiScale` под высоту окна (эталон 1080p) с пользовательским множителем.
fn sync_ui_scale_system(
    windows: Query<&Window, With<PrimaryWindow>>,
    graphics: Res<GraphicsSettings>,
    mut ui_scale: ResMut<UiScale>,
) {
    if let Ok(win) = windows.single() {
        let base = compute_ui_scale_for_height(win.height());
        let target = (base * graphics.ui_scale_mult.clamp(0.75, 1.35)).clamp(0.70, 1.85);
        if (ui_scale.0 - target).abs() > 0.005 {
            ui_scale.0 = target;
        }
    }
}

/// Плавная микро-анимация открытия модальных окон и дроуэра.
fn animate_ui_panels_system(
    time: Res<Time>,
    mut q: Query<(&mut UiAnimatedPanel, &mut UiTransform)>,
) {
    let dt = time.delta_secs();
    let d = THEME.ui_design;
    for (mut anim, mut tf) in &mut q {
        if anim.progress >= 1.0 {
            continue;
        }
        anim.progress = (anim.progress + dt * d.ui_open_speed).min(1.0);
        // Smoothstep easing для мягкого «доводчика»
        let t = anim.progress;
        let eased = t * t * (3.0 - 2.0 * t);
        let scale = d.ui_open_start_scale + (1.0 - d.ui_open_start_scale) * eased;
        tf.scale = Vec2::splat(scale);
    }
}

/// Обновляет цвет и микро-масштаб кнопок при наведении/нажатии (`Hovered` / `Pressed`) + hover SFX.
#[allow(clippy::too_many_arguments)]
fn update_button_visuals_system(
    mut commands: Commands,
    mut last_hovered: Local<Option<Entity>>,
    time: Res<Time>,
    sound_bank: Option<Res<SoundBank>>,
    sound_state: Res<SoundEngineState>,
    mut q: Query<
        (
            Entity,
            &Hovered,
            Has<Pressed>,
            &ButtonBaseBg,
            &mut BackgroundColor,
            Option<&mut UiTransform>,
        ),
        With<UiButton>,
    >,
) {
    let d = THEME.ui_design;
    let blend = (time.delta_secs() * 18.0).clamp(0.15, 1.0);
    let mut current_hovered: Option<Entity> = None;
    for (entity, hovered, pressed, base, mut bg, tf_opt) in &mut q {
        if hovered.get() && current_hovered.is_none() {
            current_hovered = Some(entity);
        }
        let (target_col, target_scale) = if pressed {
            (base.0.darker(0.12), d.ui_press_scale)
        } else if hovered.get() {
            (base.0.lighter(0.08), d.ui_hover_scale)
        } else {
            (base.0, 1.0)
        };
        if bg.0 != target_col {
            bg.0 = target_col;
        }
        if let Some(mut tf) = tf_opt {
            let next_s = tf.scale.x + (target_scale - tf.scale.x) * blend;
            if (next_s - tf.scale.x).abs() > 0.0005 {
                tf.scale = Vec2::splat(next_s);
            } else if (tf.scale.x - target_scale).abs() > 0.0005 {
                tf.scale = Vec2::splat(target_scale);
            }
        }
    }
    if current_hovered != *last_hovered {
        if current_hovered.is_some() {
            if let Some(bank) = sound_bank.as_deref() {
                play_ui_sound(&mut commands, bank, &sound_state, UiSoundKind::Hover);
            }
        }
        *last_hovered = current_hovered;
    }
}

/// Обрабатывает нажатия на все `UiAction`-кнопки через `Activate`.
#[allow(clippy::too_many_arguments)]
fn on_ui_button_activate(
    activate: On<Activate>,
    mut commands: Commands,
    actions: Query<&UiAction>,
    mut windows: Query<&mut Window, With<PrimaryWindow>>,
    mut sim: ResMut<SimEngineResource>,
    mut ui: ResMut<UiState>,
    sound_bank: Option<Res<SoundBank>>,
    mut sound_state: ResMut<SoundEngineState>,
    mut graphics: ResMut<GraphicsSettings>,
    mut roblox_ctrl: ResMut<RobloxControlsState>,
) {
    let Ok(action) = actions.get(activate.event().entity) else {
        return;
    };

    let catalog = sim.engine.catalog().clone();
    let now_ms = now_epoch_ms();
    sim.engine.set_now_ms(now_ms);
    let lang = sim.engine.save().resolved_language();
    ui.dirty = true;
    let is_equip_action = matches!(
        action,
        UiAction::BuyOrEquipTool(_)
            | UiAction::BuyOrEquipBackpack(_)
            | UiAction::BuyOrEquipSprinkler(_)
            | UiAction::BuyOrEquipMask(_)
            | UiAction::BuyOrEquipBoots(_)
            | UiAction::BuyOrEquipBelt(_)
            | UiAction::BuyOrEquipGuard(_)
            | UiAction::MoveBeeToSlot(_)
            | UiAction::GiveBeeStarTreat(_)
            | UiAction::ResolveBossAmulet(true)
    );
    let mut played_custom_sfx = false;

    match action.clone() {
        UiAction::ResumeGame => {
            sim.engine.clear_inputs();
            sim.engine.set_phase(GamePhase::Playing);
            ui.confirm_reset = false;
            ui.save_import_open = false;
            ui.save_notice = None;
            trigger_offline_banner_if_needed(&mut sim, &mut ui);
        }
        UiAction::ToggleMute => {
            sound_state.toggle_muted();
            let muted = sound_state.is_muted();
            sim.engine.mutate_save(|_, s| {
                let mut next = s.clone();
                next.muted = muted;
                next
            });
        }
        UiAction::AdjustVolume(channel, delta) => {
            let next_vol = sound_state.adjust_channel_volume(channel, delta);
            if channel != SoundChannel::Master && next_vol > 0.0 && sound_state.is_muted() {
                sound_state.set_muted(false);
                sim.engine.mutate_save(|_, s| {
                    let mut next = s.clone();
                    next.muted = false;
                    next
                });
            }
        }
        UiAction::ToggleScreenShake => {
            sim.engine.mutate_save(|_, s| {
                let mut next = s.clone();
                next.screen_shake = Some(!(s.screen_shake.unwrap_or(true)));
                next
            });
        }
        UiAction::ToggleClickToMove => {
            sim.engine.mutate_save(|_, s| {
                let mut next = s.clone();
                next.click_to_move = Some(!s.click_to_move.unwrap_or(false));
                next
            });
        }
        UiAction::ToggleGraphicsPreset => {
            let next_low = !graphics.low_preset;
            graphics.apply_preset(next_low);
        }
        UiAction::CycleShadowQuality => {
            graphics.shadow_quality = graphics.shadow_quality.next();
            if graphics.low_preset && graphics.shadow_quality != crate::theme::ShadowQuality::Off {
                graphics.low_preset = false;
            }
        }
        UiAction::CycleDrawDistance => {
            graphics.draw_distance = graphics.draw_distance.next();
        }
        UiAction::CycleParticleDensity => {
            graphics.particle_density = graphics.particle_density.next();
        }
        UiAction::CycleMsaa => {
            graphics.msaa = graphics.msaa.next();
        }
        UiAction::ToggleVsync => {
            graphics.vsync = !graphics.vsync;
        }
        UiAction::CycleFpsCap => {
            graphics.fps_cap = graphics.fps_cap.next();
        }
        UiAction::AdjustUiScale(delta) => {
            let next = ((graphics.ui_scale_mult + delta) * 20.0).round() / 20.0;
            graphics.ui_scale_mult = next.clamp(0.75, 1.35);
        }
        UiAction::ToggleLanguage => {
            let next_lang = match lang {
                AppLanguage::Ru => AppLanguage::En,
                AppLanguage::En => AppLanguage::Ru,
            };
            sim.engine.set_language(next_lang);
            if let Ok(mut win) = windows.single_mut() {
                win.title = window_title(next_lang).to_string();
            }
            ui.banner_toast = None;
            ui.inspector_feedback = None;
            ui.auto_jelly_report = None;
            ui.save_notice = Some(language_button_label(next_lang).to_string());
            let _ = save_state_to_disk(&catalog, sim.engine.save(), now_ms);
        }
        UiAction::ManualSave => {
            let mut save_copy = sim.engine.save().clone();
            save_copy.last_saved_at_ms = Some(now_ms);
            sim.engine.replace_save_state(save_copy.clone());
            match save_state_to_disk(&catalog, &save_copy, now_ms) {
                Ok(path) => {
                    ui.has_saved_progress = true;
                    ui.save_notice = Some(match lang {
                        AppLanguage::Ru => format!("Сохранено: {path}"),
                        AppLanguage::En => format!("Saved to {path}"),
                    });
                }
                Err(e) => {
                    ui.save_notice = Some(match lang {
                        AppLanguage::Ru => format!("Ошибка сохранения: {e}"),
                        AppLanguage::En => format!("Save warning: {e}"),
                    });
                }
            }
        }
        UiAction::ExportSaveData => {
            let mut save_copy = sim.engine.save().clone();
            save_copy.last_saved_at_ms = Some(now_ms);
            sim.engine.replace_save_state(save_copy.clone());
            match export_save_to_file_and_clipboard(&catalog, &save_copy, now_ms) {
                Ok((path, copied)) => {
                    ui.has_saved_progress = true;
                    ui.save_notice = Some(match (lang, copied) {
                        (AppLanguage::Ru, true) => {
                            format!("Экспорт: {path} (и скопировано в буфер обмена)")
                        }
                        (AppLanguage::Ru, false) => format!("Экспорт сохранён в файл: {path}"),
                        (AppLanguage::En, true) => {
                            format!("Exported to {path} (and copied to clipboard)")
                        }
                        (AppLanguage::En, false) => format!("Exported JSON to {path}"),
                    });
                }
                Err(e) => {
                    ui.save_notice = Some(match lang {
                        AppLanguage::Ru => format!("Ошибка экспорта: {e}"),
                        AppLanguage::En => format!("Export error: {e}"),
                    });
                }
            }
        }
        UiAction::ImportSaveFromClipboard => {
            match read_save_from_clipboard() {
                Ok(raw) => {
                    apply_imported_save_json_text(
                        &raw,
                        None,
                        &mut sim,
                        &mut ui,
                        &mut sound_state,
                        &mut windows,
                    );
                }
                Err(_) => {
                    ui.save_import_open = true;
                    ui.save_notice = Some(
                        pick(
                            lang,
                            "Буфер обмена пуст — вставьте JSON вручную ниже или поместите файл roymed_import.json.",
                            "Clipboard empty — paste JSON below or place roymed_import.json.",
                        )
                        .to_string(),
                    );
                }
            }
        }
        UiAction::ImportSaveFromFile => match read_import_file_text() {
            Ok((path, raw)) => {
                apply_imported_save_json_text(
                    &raw,
                    Some(&path),
                    &mut sim,
                    &mut ui,
                    &mut sound_state,
                    &mut windows,
                );
            }
            Err(_) => {
                ui.save_notice = Some(
                    pick(
                        lang,
                        "Не найден файл roymed_import.json или roymed_export.json.",
                        "Could not find roymed_import.json or roymed_export.json.",
                    )
                    .to_string(),
                );
            }
        },
        UiAction::ToggleSavePasteMode => {
            ui.save_import_open = !ui.save_import_open;
        }
        UiAction::ApplySavePasteText => {
            let raw = ui.save_import_buffer.clone();
            apply_imported_save_json_text(
                &raw,
                None,
                &mut sim,
                &mut ui,
                &mut sound_state,
                &mut windows,
            );
        }
        UiAction::ClearSavePasteText => {
            ui.save_import_buffer.clear();
            ui.save_notice = None;
        }
        UiAction::AskResetConfirm(confirm) => {
            ui.confirm_reset = confirm;
        }
        UiAction::ConfirmResetProgress => {
            let mut fresh = create_initial_save_state(&catalog, now_ms);
            fresh.language = Some(lang);
            sim.engine.replace_save_state(fresh.clone());
            let _ = save_state_to_disk(&catalog, &fresh, now_ms);
            ui.confirm_reset = false;
            ui.active_tab = None;
            ui.selected_bee_uid = None;
            ui.swap_source_uid = None;
            ui.auto_jelly_report = None;
            ui.auto_jelly_species_picker_open = false;
            ui.egg_hatch_result = None;
            ui.blender_open = false;
            ui.robo_terminal_open = false;
            ui.boss_amulet_offer = None;
            ui.memory_match = None;
            ui.has_saved_progress = false;
            ui.save_notice = Some(pick(lang, "Прогресс сброшен.", "Progress reset.").to_string());
            sim.engine.set_phase(GamePhase::Playing);
        }
            UiAction::ZoomAdjust(delta) => {
                sim.engine.adjust_zoom(delta);
            }
            UiAction::CloseInspectEntity => {
                ui.inspect_entity = None;
            }
            UiAction::ToggleTab(tab) => {
                if ui.active_tab == Some(tab) {
                    ui.active_tab = None;
                } else {
                    if tab == WorkshopTab::Swarm
                        && !sim
                            .engine
                            .latest_hud_snapshot()
                            .is_some_and(|s| s.in_hive_zone)
                    {
                        return;
                    }
                    ui.active_tab = Some(tab);
                    if tab == WorkshopTab::Map {
                        let next = mark_all_unlocked_fields_seen(&catalog, sim.engine.save());
                        sim.engine.replace_save_state(next);
                    }
                }
                ui.bag_drag = None;
                ui.treat_input_active = false;
                ui.treat_input_fresh = false;
                ui.saved_drawer_scroll_y = 0.0;
            }
            UiAction::CloseDrawer => {
                ui.active_tab = None;
                ui.bag_drag = None;
                ui.treat_input_active = false;
                ui.treat_input_fresh = false;
                ui.saved_drawer_scroll_y = 0.0;
            }
            UiAction::SetShopSubtab(sub) => {
                ui.shop_subtab = sub;
                ui.bag_drag = None;
                ui.treat_input_active = false;
                ui.treat_input_fresh = false;
                ui.saved_drawer_scroll_y = 0.0;
            }
            UiAction::ToggleBadgesGridView => {
                ui.badges_grid_view = !ui.badges_grid_view;
            }
            UiAction::ToggleInventoryGridView => {
                ui.inventory_grid_view = !ui.inventory_grid_view;
            }
            UiAction::ToggleShiftLock => {
                roblox_ctrl.shift_lock = !roblox_ctrl.shift_lock;
            }
            UiAction::ToggleAutoSwing => {
                roblox_ctrl.auto_swing = !roblox_ctrl.auto_swing;
            }
            UiAction::ConvertPollen => {
                sim.engine.start_conversion();
            }
            UiAction::InteractNearby => {
                sim.engine.interact_nearby();
            }
            UiAction::UseHotbarSlot(slot) => {
                sim.engine.use_hotbar_slot(slot);
            }
            UiAction::SelectBee(uid) => {
                if ui.selected_bee_uid != uid {
                    ui.auto_jelly_report = None;
                }
                ui.selected_bee_uid = uid.clone();
                ui.inspector_feedback = None;
                sim.engine.set_selected_bee_uid(uid);
            }
            UiAction::ToggleBeeDetails => {
                ui.bee_details_expanded = !ui.bee_details_expanded;
            }
            UiAction::StartSwapBee(uid) => {
                if ui.swap_source_uid.as_deref() == Some(uid.as_str()) {
                    ui.swap_source_uid = None;
                } else {
                    ui.swap_source_uid = Some(uid);
                }
            }
            UiAction::CancelSwap => {
                ui.swap_source_uid = None;
            }
            UiAction::MoveBeeToSlot(target_slot) => {
                if let Some(src_uid) = ui.swap_source_uid.clone() {
                    let save_now = sim.engine.save().clone();
                    let slot_map =
                        get_hive_slot_map(&catalog, &save_now.bees, catalog.constants.max_hive_slots);
                    if let Some(Some(dest_bee)) = slot_map.get(target_slot as usize) {
                        if dest_bee.uid != src_uid {
                            let res = swap_hive_bees(&save_now, &src_uid, &dest_bee.uid);
                            if res.ok {
                                sim.engine.replace_save_state(res.state);
                                ui.selected_bee_uid = Some(src_uid);
                            }
                        }
                    } else {
                        let res = move_bee_to_hive_slot(
                            &catalog,
                            &save_now,
                            &src_uid,
                            target_slot as i64,
                        );
                        if res.ok {
                            sim.engine.replace_save_state(res.state);
                            ui.selected_bee_uid = Some(src_uid);
                        }
                    }
                    ui.swap_source_uid = None;
                }
            }
            UiAction::ToggleReplaceSelectedSlot => {
                ui.replace_selected_slot = !ui.replace_selected_slot;
            }
            UiAction::BuyHiveSlot => {
                let res = buy_hive_slot(&catalog, sim.engine.save());
                if res.ok {
                    sim.engine.replace_save_state(res.state);
                }
            }
            UiAction::BuyAndHatchEgg(egg_id) => {
                let replace_uid = if ui.replace_selected_slot {
                    ui.selected_bee_uid.clone()
                } else {
                    None
                };
                if let Ok(res) = buy_and_hatch_egg(
                    &catalog,
                    sim.engine.save(),
                    egg_id,
                    replace_uid.as_deref(),
                    None,
                    None,
                    None,
                    now_ms,
                    &mut ui.rng,
                ) {
                    if res.ok {
                        sim.engine.replace_save_state(res.state);
                        if let Some(hatch) = res.hatch_result {
                            ui.selected_bee_uid = Some(hatch.bee.uid.clone());
                            ui.egg_hatch_result = Some(hatch);
                        }
                    }
                }
            }
            UiAction::HatchInventoryEgg(egg_id) => {
                let replace_uid = if ui.replace_selected_slot {
                    ui.selected_bee_uid.clone()
                } else {
                    None
                };
                if let Ok(res) = hatch_inventory_egg(
                    &catalog,
                    sim.engine.save(),
                    egg_id,
                    replace_uid.as_deref(),
                    None,
                    None,
                    None,
                    now_ms,
                    &mut ui.rng,
                ) {
                    if res.ok {
                        sim.engine.replace_save_state(res.state);
                        if let Some(hatch) = res.hatch_result {
                            ui.selected_bee_uid = Some(hatch.bee.uid.clone());
                            ui.egg_hatch_result = Some(hatch);
                        }
                    }
                }
            }
            UiAction::BuyEventBee(species_id, use_alt) => {
                let replace_uid = if ui.replace_selected_slot {
                    ui.selected_bee_uid.as_deref()
                } else {
                    None
                };
                let payment = if use_alt {
                    EventBeePayment::Alt
                } else {
                    EventBeePayment::Tickets
                };
                let res = buy_or_place_event_bee(
                    &catalog,
                    sim.engine.save(),
                    species_id,
                    &BuyOrPlaceEventBeeOptions {
                        replace_uid,
                        payment,
                        now_ms,
                    },
                );
                if res.ok {
                    sim.engine.replace_save_state(res.state);
                    if let Some(bee) = res.bee {
                        ui.selected_bee_uid = Some(bee.uid);
                    }
                }
            }
            UiAction::ToggleTreatInputActive => {
                ui.treat_input_active = !ui.treat_input_active;
                ui.treat_input_fresh = ui.treat_input_active;
            }
            UiAction::AdjustCustomTreatAmount(delta) => {
                ui.treat_input_active = false;
                ui.treat_input_fresh = false;
                let next = if delta >= 0 {
                    ui.custom_treat_amount.saturating_add(delta as u64)
                } else {
                    ui.custom_treat_amount.saturating_sub(delta.unsigned_abs())
                };
                ui.custom_treat_amount = next.clamp(1, 10_000_000);
            }
            UiAction::SetMaxAffordableTreatAmount => {
                ui.treat_input_active = false;
                ui.treat_input_fresh = false;
                let max_aff = get_max_affordable_treats(&catalog, sim.engine.save());
                ui.custom_treat_amount = max_aff.clamp(1, 10_000_000);
            }
            UiAction::BuyTreatsAmount(amount) => {
                ui.treat_input_active = false;
                ui.treat_input_fresh = false;
                if amount > 0 {
                    let res = buy_treats_pack(&catalog, sim.engine.save(), amount as i64, None);
                    if res.ok {
                        sim.engine.replace_save_state(res.state);
                    }
                }
            }
            UiAction::LevelBeesUniformly(plus_one) => {
                let res = level_all_bees_uniformly(&catalog, sim.engine.save(), plus_one);
                if res.ok {
                    sim.engine.replace_save_state(res.state);
                }
            }
            UiAction::BuyStarTreat => {
                let res = buy_star_treat(&catalog, sim.engine.save());
                if res.ok {
                    sim.engine.replace_save_state(res.state);
                }
            }
            UiAction::FeedBeeTreats(bee_uid, amount) => {
                let res = feed_bee_treats(&catalog, sim.engine.save(), &bee_uid, amount);
                if res.ok {
                    sim.engine.replace_save_state(res.state);
                }
            }
            UiAction::FeedBeeToNextLevel(bee_uid) => {
                let save_now = sim.engine.save().clone();
                if let Some(bee) = save_now.bees.iter().find(|b| b.uid == bee_uid) {
                    let need = get_treats_needed_for_next_level(&catalog, bee);
                    if need > 0 {
                        let res = feed_bee_treats(&catalog, &save_now, &bee_uid, need);
                        if res.ok {
                            sim.engine.replace_save_state(res.state);
                        }
                    }
                }
            }
            UiAction::GiveBeeStarTreat(bee_uid) => {
                let res = give_bee_star_treat(&catalog, sim.engine.save(), &bee_uid);
                if res.ok {
                    sim.engine.replace_save_state(res.state);
                }
            }
            UiAction::TransformBeeJelly(bee_uid, kind) => {
                if let Ok(res) = transform_bee_with_jelly(
                    &catalog,
                    sim.engine.save(),
                    &bee_uid,
                    kind,
                    None,
                    None,
                    None,
                    &mut ui.rng,
                ) {
                    if res.ok {
                        sim.engine.replace_save_state(res.state);
                        if let Some(sp) = res.new_species {
                            let gifted_str = if res.became_gifted == Some(true) {
                                pick(lang, " [ОДАРЁННАЯ]", " [GIFTED]")
                            } else {
                                ""
                            };
                            let sp_name = roymed_core::i18n::bee_name(&catalog, sp.id, lang);
                            ui.inspector_feedback = Some(match lang {
                                AppLanguage::Ru => format!("Превращение -> {sp_name}{gifted_str}"),
                                AppLanguage::En => format!("Transformed -> {sp_name}{gifted_str}"),
                            });
                        }
                    }
                }
            }
            UiAction::SetAutoJellyKind(kind) => {
                ui.auto_jelly_kind = kind;
            }
            UiAction::SetAutoJellyTarget(target) => {
                ui.auto_jelly_target = target;
                if matches!(target, AutoJellyTarget::Species(_)) {
                    ui.auto_jelly_species_picker_open = false;
                }
            }
            UiAction::ToggleAutoJellyRequireGifted => {
                ui.auto_jelly_require_gifted = !ui.auto_jelly_require_gifted;
            }
            UiAction::SetAutoJellyMaxAttempts(max_attempts) => {
                ui.auto_jelly_max_attempts = max_attempts.max(1);
            }
            UiAction::ToggleAutoJellySpeciesPicker => {
                ui.auto_jelly_species_picker_open = !ui.auto_jelly_species_picker_open;
            }
            UiAction::RunAutoJelly(bee_uid) => {
                let save_before = sim.engine.save();
                let before_bee = save_before.bees.iter().find(|b| b.uid == bee_uid);
                let before_species_name = before_bee
                    .map(|b| roymed_core::i18n::bee_name(&catalog, b.species_id, lang).to_string())
                    .unwrap_or_else(|| pick(lang, "Пчела", "Bee").to_string());
                let before_gifted = before_bee.and_then(|b| b.gifted).unwrap_or(false);
                let req_gifted = ui.auto_jelly_require_gifted
                    && !matches!(
                        ui.auto_jelly_target,
                        AutoJellyTarget::Preset(
                            AutoJellyPreset::Gifted
                                | AutoJellyPreset::GiftedLegendaryPlus
                                | AutoJellyPreset::GiftedOrMythic
                        )
                    );
                let target_full_label =
                    auto_jelly_target_label(&catalog, ui.auto_jelly_target, req_gifted, lang);
                if let Ok(res) = auto_transform_bee_with_jelly_opts(
                    &catalog,
                    save_before,
                    &bee_uid,
                    ui.auto_jelly_kind,
                    ui.auto_jelly_target,
                    req_gifted,
                    ui.auto_jelly_max_attempts,
                    &mut ui.rng,
                ) {
                    sim.engine.replace_save_state(res.state.clone());
                    let sp_name = res
                        .final_species
                        .as_ref()
                        .map(|s| roymed_core::i18n::bee_name(&catalog, s.id, lang).to_string())
                        .unwrap_or_else(|| before_species_name.clone());
                    ui.inspector_feedback = Some(if res.matched {
                        match lang {
                            AppLanguage::Ru => format!(
                                "Авто-желе: НАЙДЕНА {sp_name} за {} попыток!",
                                res.attempts
                            ),
                            AppLanguage::En => format!(
                                "Auto-Jelly MATCHED {sp_name} in {} tries!",
                                res.attempts
                            ),
                        }
                    } else if res.ok {
                        match lang {
                            AppLanguage::Ru => format!(
                                "Авто-желе: остановка на {} попытках -> {sp_name}",
                                res.attempts
                            ),
                            AppLanguage::En => format!(
                                "Auto-Jelly stopped at {} tries -> {sp_name}",
                                res.attempts
                            ),
                        }
                    } else {
                        pick(lang, "Авто-желе недоступно", "Auto-Jelly unavailable").to_string()
                    });
                    if res.ok {
                        ui.auto_jelly_report = Some(AutoJellyUiReport {
                            bee_uid,
                            target_label: target_full_label,
                            before_species_name,
                            before_gifted,
                            jelly_kind: ui.auto_jelly_kind,
                            budget_used: ui.auto_jelly_max_attempts,
                            result: res,
                        });
                    }
                }
            }
            UiAction::TogglePollenBreakdownColor(col) => {
                if ui.expanded_pollen_color == Some(col) {
                    ui.expanded_pollen_color = None;
                } else {
                    ui.expanded_pollen_color = Some(col);
                }
            }
            UiAction::SetBeeIndexFilter(filter) => {
                ui.bee_index_filter = filter;
                ui.saved_drawer_scroll_y = 0.0;
            }
            UiAction::SetBeeIndexRarityFilter(rarity) => {
                ui.bee_index_rarity_filter = rarity;
                ui.saved_drawer_scroll_y = 0.0;
            }
            UiAction::BuyOrEquipTool(id) => {
                let res = buy_or_equip_tool(&catalog, sim.engine.save(), id);
                if res.ok {
                    sim.engine.replace_save_state(res.state);
                }
            }
            UiAction::BuyOrEquipBackpack(id) => {
                let res = buy_or_equip_backpack(&catalog, sim.engine.save(), id);
                if res.ok {
                    sim.engine.replace_save_state(res.state);
                }
            }
            UiAction::BuyOrEquipSprinkler(id) => {
                let res = buy_or_equip_sprinkler(&catalog, sim.engine.save(), id);
                if res.ok {
                    sim.engine.replace_save_state(res.state);
                }
            }
            UiAction::BuyOrEquipMask(id) => {
                let res = buy_or_equip_mask(&catalog, sim.engine.save(), id);
                if res.ok {
                    sim.engine.replace_save_state(res.state);
                }
            }
            UiAction::BuyOrEquipBoots(id) => {
                let res = buy_or_equip_boots(&catalog, sim.engine.save(), id);
                if res.ok {
                    sim.engine.replace_save_state(res.state);
                }
            }
            UiAction::BuyOrEquipBelt(id) => {
                let res = buy_or_equip_belt(&catalog, sim.engine.save(), id);
                if res.ok {
                    sim.engine.replace_save_state(res.state);
                }
            }
            UiAction::BuyOrEquipGuard(id) => {
                let res = buy_or_equip_guard(&catalog, sim.engine.save(), id);
                if res.ok {
                    sim.engine.replace_save_state(res.state);
                }
            }
            UiAction::BuyTicketConsumable(id, amount) => {
                let res = buy_consumable_with_tickets(&catalog, sim.engine.save(), id, amount);
                if res.ok {
                    sim.engine.replace_save_state(res.state);
                }
            }
            UiAction::BuySpecialShopItem(id) => {
                let res = buy_special_shop_item(&catalog, sim.engine.save(), id, 1);
                if res.ok {
                    sim.engine.replace_save_state(res.state);
                }
            }
            UiAction::BuySticker(id) => {
                let res = buy_sticker_with_tickets(&catalog, sim.engine.save(), id);
                if res.ok {
                    sim.engine.replace_save_state(res.state);
                }
            }
            UiAction::StackSticker(id) => {
                let res = stack_sticker(&catalog, sim.engine.save(), id);
                if res.ok {
                    sim.engine.replace_save_state(res.state);
                }
            }
            UiAction::ClaimFreeRoboPass => {
                let res = claim_free_robo_pass(&catalog, sim.engine.save(), now_ms);
                if res.ok {
                    sim.engine.replace_save_state(res.state);
                }
            }
            UiAction::BuyRoboPass(use_tickets) => {
                let pay = if use_tickets {
                    RoboPassPayment::Tickets
                } else {
                    RoboPassPayment::Honey
                };
                let res = buy_robo_pass(&catalog, sim.engine.save(), pay);
                if res.ok {
                    sim.engine.replace_save_state(res.state);
                }
            }
            UiAction::StartRoboChallenge => {
                if sim.engine.start_robo_challenge() {
                    ui.active_tab = None;
                    ui.robo_terminal_open = false;
                }
            }
            UiAction::CompleteRoboRound => {
                sim.engine.complete_robo_round_now();
            }
            UiAction::StartNextRoboRound => {
                sim.engine.start_next_robo_round();
            }
            UiAction::BuyRoboUpgrade(uid) => {
                sim.engine.buy_robo_upgrade_choice(uid);
            }
            UiAction::SkipRoboUpgrade => {
                sim.engine.skip_robo_upgrade_choice();
            }
            UiAction::RerollRoboUpgrades => {
                sim.engine.reroll_robo_upgrade_choices();
            }
            UiAction::AbandonRoboChallenge => {
                sim.engine.abandon_robo_challenge();
            }
            UiAction::BuyRoboDrive(id) => {
                let res = buy_robo_drive_offer(&catalog, sim.engine.save(), id);
                if res.ok {
                    sim.engine.replace_save_state(res.state);
                }
            }
            UiAction::UnlockDigitalBee => {
                let replace_uid = if ui.replace_selected_slot {
                    ui.selected_bee_uid.as_deref()
                } else {
                    None
                };
                let res = unlock_or_place_digital_bee(&catalog, sim.engine.save(), replace_uid, now_ms);
                if res.ok {
                    sim.engine.replace_save_state(res.state);
                    if let Some(bee) = res.bee {
                        ui.selected_bee_uid = Some(bee.uid);
                    }
                }
            }
            UiAction::EnhanceDigitalBee(drive_id) => {
                let res = enhance_digital_bee_with_drive(&catalog, sim.engine.save(), drive_id);
                if res.ok {
                    sim.engine.replace_save_state(res.state);
                }
            }
            UiAction::UseBoostItem(id) => {
                sim.engine.use_inventory_boost(id);
            }
            UiAction::PlantMagicBean => {
                if sim.engine.plant_magic_bean_on_current_field() {
                    ui.active_tab = None;
                }
            }
            UiAction::StartHoneystorm => {
                if sim.engine.start_honeystorm_event() {
                    ui.active_tab = None;
                }
            }
            UiAction::StartStickBug => {
                if sim.engine.start_stick_bug_challenge() {
                    ui.active_tab = None;
                }
            }
            UiAction::StartMeteorShower => {
                if sim.engine.start_meteor_shower_event() {
                    ui.active_tab = None;
                }
            }
            UiAction::StartGumdropRain => {
                if sim.engine.start_gumdrop_rain_event() {
                    ui.active_tab = None;
                }
            }
            UiAction::ClaimFreeAntPass => {
                let res = claim_free_ant_pass(&catalog, sim.engine.save(), now_ms);
                if res.ok {
                    sim.engine.replace_save_state(res.state);
                }
            }
            UiAction::BuyAntPass(use_tickets) => {
                let pay = if use_tickets {
                    AntPassPayment::Tickets
                } else {
                    AntPassPayment::Honey
                };
                let res = buy_ant_pass(&catalog, sim.engine.save(), pay);
                if res.ok {
                    sim.engine.replace_save_state(res.state);
                }
            }
            UiAction::StartAntChallenge => {
                if sim.engine.start_ant_challenge_event() {
                    ui.active_tab = None;
                }
            }
            UiAction::StartMemoryMatch(tier_id) => {
                if let Ok(res) =
                    start_memory_match_session(&catalog, sim.engine.save(), tier_id, now_ms, &mut ui.rng)
                {
                    if res.ok {
                        sim.engine.replace_save_state(res.state);
                        if let Some(tier) = catalog.memory_match_by_id.get(&tier_id) {
                            ui.active_tab = None;
                            ui.memory_match = Some(MemoryMatchSession {
                                tier_id,
                                cards: res.cards,
                                flipped: Vec::new(),
                                matched: Vec::new(),
                                rewards: Vec::new(),
                                tries_left: tier.max_tries,
                                reveal_timer: 0.0,
                                settled: false,
                            });
                        }
                    }
                }
            }
            UiAction::ClaimBadge(id) => {
                let res = claim_badge_reward(&catalog, sim.engine.save(), id);
                if res.ok {
                    sim.engine.replace_save_state(res.state);
                }
            }
            UiAction::ClaimMetaMilestone(id) => {
                if let Ok(res) = claim_meta_milestone(&catalog, sim.engine.save(), id) {
                    if res.ok {
                        sim.engine.replace_save_state(res.state);
                    }
                }
            }
            UiAction::CloseEggHatchModal => {
                sim.engine.clear_inputs();
                ui.egg_hatch_result = None;
            }
            UiAction::OpenBlenderModal => {
                sim.engine.clear_inputs();
                ui.blender_open = true;
            }
            UiAction::CloseBlenderModal => {
                sim.engine.clear_inputs();
                ui.blender_open = false;
            }
            UiAction::OpenRoboTerminalModal => {
                sim.engine.clear_inputs();
                ui.robo_terminal_open = true;
            }
            UiAction::CloseRoboTerminalModal => {
                sim.engine.clear_inputs();
                ui.robo_terminal_open = false;
            }
            UiAction::StartBlenderCraft(recipe_id, count) => {
                let res = start_blender_craft(
                    &catalog,
                    sim.engine.save(),
                    recipe_id,
                    count as i64,
                    now_ms,
                );
                if res.ok {
                    sim.engine.replace_save_state(res.state);
                }
            }
            UiAction::CollectBlenderCraft => {
                let res = collect_blender_craft(&catalog, sim.engine.save());
                if res.ok {
                    sim.engine.replace_save_state(res.state);
                }
            }
            UiAction::SpeedUpBlender => {
                let res = speed_up_blender_with_tickets(&catalog, sim.engine.save());
                if res.ok {
                    sim.engine.replace_save_state(res.state);
                }
            }
            UiAction::ResolveBossAmulet(equip_new) => {
                if let Some(offer) = ui.boss_amulet_offer.take() {
                    let decision = if equip_new {
                        BossAmuletDecision::Equip
                    } else {
                        BossAmuletDecision::KeepOld
                    };
                    let res = resolve_boss_amulet_drop(sim.engine.save(), &offer, decision);
                    sim.engine.replace_save_state(res.state);
                }
            }
            UiAction::FlipMemoryCard(card_idx) => {
                if let Some(mm) = ui.memory_match.as_mut() {
                    if mm.reveal_timer > 0.0
                        || mm.settled
                        || mm.tries_left == 0
                        || mm.matched.contains(&card_idx)
                        || mm.flipped.contains(&card_idx)
                    {
                        return;
                    }
                    mm.flipped.push(card_idx);
                    if mm.flipped.len() >= 2 {
                        let a_idx = mm.flipped[0];
                        let b_idx = mm.flipped[1];
                        let matched_pair = match (mm.cards.get(a_idx), mm.cards.get(b_idx)) {
                            (Some(a), Some(b)) if a.pair_id == b.pair_id => {
                                Some(a.reward.clone())
                            }
                            _ => None,
                        };
                        if let Some(reward) = matched_pair {
                            mm.matched.push(a_idx);
                            mm.matched.push(b_idx);
                            mm.rewards.push(reward);
                            mm.flipped.clear();
                            if let Some(bank) = sound_bank.as_deref() {
                                play_memory_flip_sound(&mut commands, bank, &sound_state, true);
                                played_custom_sfx = true;
                            }
                        } else {
                            mm.tries_left = mm.tries_left.saturating_sub(1);
                            mm.reveal_timer = 0.65;
                            if let Some(bank) = sound_bank.as_deref() {
                                play_memory_flip_sound(&mut commands, bank, &sound_state, false);
                                played_custom_sfx = true;
                            }
                        }
                    }
                }
            }
            UiAction::FinishMemoryMatch => {
                if let Some(mm) = ui.memory_match.take() {
                    let next = apply_memory_match_completion(&catalog, sim.engine.save(), &mm.rewards);
                    sim.engine.replace_save_state(next);
                }
            }
    }

    if !played_custom_sfx {
        if let Some(bank) = sound_bank.as_deref() {
            let kind = if is_equip_action {
                UiSoundKind::Equip
            } else {
                UiSoundKind::Click
            };
            play_ui_sound(&mut commands, bank, &sound_state, kind);
        }
    }
}

/// Обрабатывает перетаскивание активных предметов из сумки на свободную часть экрана для активации.
#[allow(clippy::too_many_arguments)]
fn bag_drag_and_drop_system(
    mut commands: Commands,
    mouse: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    ui_scale: Res<UiScale>,
    draggable_q: Query<(&Hovered, &DraggableBagItem)>,
    free_zone_q: Query<&Hovered, With<FreeScreenDropZone>>,
    mut ghost_q: Query<(Entity, &mut Node), With<BagDragGhostOverlay>>,
    mut sim: ResMut<SimEngineResource>,
    mut ui: ResMut<UiState>,
    portraits: Option<Res<StudioPortraitCache>>,
    artwork: Option<Res<UiArtworkCache>>,
    sound_bank: Option<Res<SoundBank>>,
    sound_state: Res<SoundEngineState>,
) {
    let in_bag = sim.engine.world().phase == GamePhase::Playing
        && ui.active_tab == Some(WorkshopTab::Inventory)
        && !ui.is_modal_open();
    if !in_bag {
        ui.bag_drag = None;
        for (ent, _) in &ghost_q {
            commands.entity(ent).despawn();
        }
        return;
    }

    let scale = ui_scale.0.max(0.5);
    let cursor_pos = windows
        .single()
        .ok()
        .and_then(|w| w.cursor_position())
        .map(|p| p / scale);

    if mouse.just_pressed(MouseButton::Left) {
        if let Some(pos) = cursor_pos {
            if let Some((_, item)) = draggable_q.iter().find(|(h, _)| h.get()) {
                ui.bag_drag = Some(BagDragState {
                    item_id: item.item_id,
                    assignable_id: item.assignable_id,
                    can_use: item.can_use,
                    press_pos: pos,
                    active: false,
                });
            }
        }
    }

    if mouse.pressed(MouseButton::Left) {
        let mut became_active = false;
        let mut active_item = None;
        if let (Some(pos), Some(drag)) = (cursor_pos, ui.bag_drag.as_mut()) {
            if !drag.active && pos.distance(drag.press_pos) > 6.0 {
                drag.active = true;
                became_active = true;
            }
            if drag.active {
                active_item = Some((drag.item_id, drag.assignable_id, drag.can_use, pos));
            }
        }
        if became_active {
            ui.dirty = true;
            if let Some(bank) = sound_bank.as_deref() {
                play_ui_sound(&mut commands, bank, &sound_state, UiSoundKind::Click);
            }
        }
        if let Some((item_id, assignable_id, can_use, pos)) = active_item {
            if let Some((_, mut node)) = ghost_q.iter_mut().next() {
                node.left = Val::Px(pos.x + 18.0);
                node.top = Val::Px(pos.y + 14.0);
            } else {
                let save_ref = sim.engine.save();
                let lang = save_ref.resolved_language();
                let label = bag_drag_display_name(
                    sim.engine.catalog(),
                    save_ref,
                    item_id,
                    assignable_id,
                    lang,
                );
                let border_col = if can_use {
                    UiPalette::BORDER_GOLD
                } else {
                    UiPalette::BORDER_WOOD
                };
                let sprinkler_id = save_ref.sprinkler_id;
                let catalog_ref = sim.engine.catalog();
                let item_accent = item_id
                    .and_then(|iid| catalog_ref.equipment.unified_item_defs.get(&iid))
                    .map(|def| parse_theme_color_or(&def.color, border_col))
                    .unwrap_or(border_col);
                commands
                    .spawn((
                        BagDragGhostOverlay,
                        Pickable::IGNORE,
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(pos.x + 18.0),
                            top: Val::Px(pos.y + 14.0),
                            padding: UiRect::axes(Val::Px(10.0), Val::Px(6.0)),
                            flex_direction: FlexDirection::Row,
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(8.0),
                            border: UiRect::all(Val::Px(2.0)),
                            border_radius: BorderRadius::all(Val::Px(8.0)),
                            ..default()
                        },
                        BackgroundColor(UiPalette::CARD_GOLD.with_alpha(0.92)),
                        BorderColor::all(border_col),
                        ZIndex(95),
                    ))
                    .with_children(|g| {
                        if let Some(iid) = item_id {
                            spawn_3d_portrait_or_fallback(
                                g,
                                portraits.as_deref(),
                                PortraitKey::Item(iid),
                                38.0,
                                item_accent,
                                can_use,
                                |fb| {
                                    common::spawn_resource_pip_icon(
                                        fb,
                                        26.0,
                                        iid,
                                        item_accent,
                                        artwork.as_deref(),
                                    );
                                },
                            );
                        } else if assignable_id == Some(HotbarAssignableId::Sprinkler) {
                            if let Some(sid) = sprinkler_id {
                                spawn_3d_portrait_or_fallback(
                                    g,
                                    portraits.as_deref(),
                                    PortraitKey::Sprinkler(sid),
                                    38.0,
                                    UiPalette::ACCENT_BLUE,
                                    can_use,
                                    |fb| {
                                        common::spawn_gear_icon(
                                            fb,
                                            26.0,
                                            common::GearIconKind::Sprinkler,
                                            UiPalette::ACCENT_BLUE,
                                            border_col,
                                            artwork.as_deref(),
                                        );
                                    },
                                );
                            }
                        }
                        common::spawn_label(g, label, 13.0, UiPalette::ACCENT_GOLD);
                    });
            }
        }
    }

    if mouse.just_released(MouseButton::Left) {
        for (ent, _) in &ghost_q {
            commands.entity(ent).despawn();
        }
        if let Some(drag) = ui.bag_drag.take() {
            if drag.active {
                let over_free = free_zone_q.iter().any(|h| h.get());
                let right_of_drawer = windows
                    .single()
                    .ok()
                    .zip(cursor_pos)
                    .is_some_and(|(w, p)| {
                        let drawer_w = THEME
                            .ui_design
                            .drawer_width_px
                            .min(w.width() * THEME.ui_design.modal_max_width_pct * 0.01);
                        p.x > (drawer_w + 18.0)
                    });
                if over_free || right_of_drawer {
                    if let Some(iid) = drag.item_id {
                        if drag.can_use {
                            sim.engine.use_inventory_boost(iid);
                        } else {
                            let lang = sim.engine.save().resolved_language();
                            let name =
                                roymed_core::i18n::item_name(sim.engine.catalog(), iid, lang);
                            let banner = match lang {
                                AppLanguage::Ru => format!("Закончилось: {name}"),
                                AppLanguage::En => format!("Out of {name}"),
                            };
                            sim.engine.announce_banner(&banner, Some("#FBBF24"), None);
                        }
                    } else if drag.assignable_id == Some(HotbarAssignableId::Sprinkler) {
                        if drag.can_use {
                            sim.engine.place_sprinkler();
                        } else {
                            let lang = sim.engine.save().resolved_language();
                            let banner = pick(
                                lang,
                                "Спринклер не куплен",
                                "No Sprinkler Equipped",
                            );
                            sim.engine.announce_banner(banner, Some("#FBBF24"), None);
                        }
                    }
                }
                ui.dirty = true;
            }
        }
    }
}

/// Прокручивает открытые `Overflow::scroll_y` контейнеры колёсиком мыши.
fn scroll_ui_system(
    scroll: Res<AccumulatedMouseScroll>,
    sim: Res<SimEngineResource>,
    drawer_q: Query<&Hovered, With<UiDrawerPanel>>,
    mut ui: ResMut<UiState>,
    mut q: Query<&mut ScrollPosition, With<UiScrollContainer>>,
) {
    if scroll.delta.y.abs() <= 0.001 {
        return;
    }
    let phase = sim.engine.world().phase;
    if !ui.is_drawer_or_modal_open(phase) {
        return;
    }
    if ui.active_tab.is_some() && !ui.is_modal_open() && !drawer_q.iter().any(|h| h.get()) {
        return;
    }
    for mut pos in &mut q {
        pos.0.y = (pos.0.y - scroll.delta.y * 36.0).max(0.0);
        ui.saved_drawer_scroll_y = pos.0.y;
    }
}

/// Обновляет таймеры баннеров, переворота Memory Match и периодическое обновление UI-панелей.
fn tick_ui_timers_system(time: Res<Time>, mut ui: ResMut<UiState>) {
    let dt = time.delta_secs();
    if ui.hud_rebuild_cooldown > 0.0 {
        ui.hud_rebuild_cooldown = (ui.hud_rebuild_cooldown - dt).max(0.0);
    }
    if let Some(toast) = ui.banner_toast.as_mut() {
        toast.timer -= dt;
        if toast.timer <= 0.0 {
            ui.banner_toast = None;
            ui.dirty = true;
        }
    }
    if let Some(mm) = ui.memory_match.as_mut() {
        if mm.reveal_timer > 0.0 {
            mm.reveal_timer -= dt;
            if mm.reveal_timer <= 0.0 {
                mm.reveal_timer = 0.0;
                mm.flipped.clear();
                ui.dirty = true;
            }
        }
    }
    if ui.pending_hud_refresh && ui.hud_rebuild_cooldown <= 0.0 {
        ui.pending_hud_refresh = false;
        ui.dirty = true;
    }
}

/// Периодическое автосохранение прогресса на диск каждые 15 секунд.
fn autosave_system(time: Res<Time>, sim: Res<SimEngineResource>, mut ui: ResMut<UiState>) {
    if sim.engine.world().phase != GamePhase::Playing {
        return;
    }
    ui.autosave_timer -= time.delta_secs();
    if ui.autosave_timer <= 0.0 {
        ui.autosave_timer = 15.0;
        let _ = save_state_to_disk(sim.engine.catalog(), sim.engine.save(), now_epoch_ms());
    }
}

/// Перестраивает дерево `bevy_ui` при изменении `UiState::dirty`.
#[allow(clippy::too_many_arguments)]
fn rebuild_ui_when_dirty_system(
    mut commands: Commands,
    mut ui: ResMut<UiState>,
    sim: Res<SimEngineResource>,
    sound_state: Res<SoundEngineState>,
    graphics: Res<GraphicsSettings>,
    roblox_ctrl: Res<RobloxControlsState>,
    portraits: Option<Res<StudioPortraitCache>>,
    artwork: Option<Res<UiArtworkCache>>,
    mut last_sig: ResMut<LastHudSignature>,
    root_q: Query<Entity, With<UiRootMarker>>,
) {
    if !ui.dirty {
        return;
    }
    ui.dirty = false;
    ui.pending_hud_refresh = false;
    ui.hud_rebuild_cooldown = if ui.active_tab.is_some() || ui.is_modal_open() {
        0.85
    } else {
        0.20
    };

    for ent in &root_q {
        commands.entity(ent).despawn();
    }

    let phase = sim.engine.world().phase;
    let save = sim.engine.save();
    let lang = save.resolved_language();
    let catalog = sim.engine.catalog();
    let snap = sim.engine.latest_hud_snapshot();
    last_sig.0 = Some(hud::compute_hud_structural_signature(
        catalog,
        save,
        snap,
        &ui,
        phase,
        &sound_state,
        &roblox_ctrl,
    ));

    ui.animate_drawer_open = ui.active_tab.is_some() && ui.active_tab != ui.last_animated_drawer_tab;
    ui.last_animated_drawer_tab = ui.active_tab;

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
    ui.animate_modal_open = modal_sig != 0 && modal_sig != ui.last_animated_modal_sig;
    ui.last_animated_modal_sig = modal_sig;

    let portraits_ref = portraits.as_deref();
    let artwork_ref = artwork.as_deref();

    commands
        .spawn((
            UiRootMarker,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                top: Val::Px(0.0),
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                ..default()
            },
            ZIndex(50),
        ))
        .with_children(|root| {
            match phase {
                GamePhase::Paused => {
                    hud::spawn_hud_overlay(
                        root,
                        catalog,
                        save,
                        snap,
                        &ui,
                        &sound_state,
                        &roblox_ctrl,
                        portraits_ref,
                        artwork_ref,
                    );
                    screens::spawn_pause_modal(
                        root,
                        catalog,
                        save,
                        &ui,
                        &sound_state,
                        &graphics,
                        artwork_ref,
                    );
                }
                GamePhase::Playing | GamePhase::Title => {
                    hud::spawn_hud_overlay(
                        root,
                        catalog,
                        save,
                        snap,
                        &ui,
                        &sound_state,
                        &roblox_ctrl,
                        portraits_ref,
                        artwork_ref,
                    );

                    if let Some(tab) = ui.active_tab {
                        spawn_workshop_drawer(
                            root,
                            tab,
                            catalog,
                            save,
                            snap,
                            &ui,
                            portraits_ref,
                            artwork_ref,
                        );
                    }

                    if let Some((ref hotspot, kind)) = ui.inspect_entity {
                        screens::spawn_entity_inspect_popover(
                            root,
                            catalog,
                            hotspot,
                            kind,
                            lang,
                            portraits_ref,
                            artwork_ref,
                        );
                    }
                }
            }

            // Модальные окна поверх всего
            if let Some(ref hatch) = ui.egg_hatch_result {
                modals::spawn_egg_hatch_modal(
                    root,
                    catalog,
                    hatch,
                    lang,
                    ui.animate_modal_open,
                    portraits_ref,
                    artwork_ref,
                );
            } else if let Some(ref offer) = ui.boss_amulet_offer {
                modals::spawn_amulet_drop_modal(
                    root,
                    catalog,
                    offer,
                    lang,
                    ui.animate_modal_open,
                    artwork_ref,
                );
            } else if let Some(ref mm) = ui.memory_match {
                modals::spawn_memory_match_modal(
                    root,
                    catalog,
                    mm,
                    lang,
                    ui.animate_modal_open,
                    portraits_ref,
                    artwork_ref,
                );
            } else if ui.blender_open {
                modals::spawn_blender_modal(
                    root,
                    catalog,
                    save,
                    snap,
                    ui.animate_modal_open,
                    portraits_ref,
                    artwork_ref,
                );
            } else if ui.robo_terminal_open {
                modals::spawn_robo_terminal_modal(
                    root,
                    catalog,
                    save,
                    snap,
                    ui.animate_modal_open,
                    portraits_ref,
                    artwork_ref,
                );
            }
        });
}

fn compute_tooltip_ui_coords(
    cursor_ui: Vec2,
    ui_w: f32,
    ui_h: f32,
    title: &str,
    lines: &[(String, Color)],
) -> (f32, f32) {
    let tip_w = 308.0_f32;
    let title_rows = title.chars().count().div_ceil(22).max(1);
    let body_rows: usize = lines
        .iter()
        .map(|(line, _)| {
            line.split('\n')
                .map(|part| part.chars().count().div_ceil(28).max(1))
                .sum::<usize>()
        })
        .sum();
    let max_est_h = (ui_h - 32.0).max(88.0);
    let est_h = (34.0 + (title_rows as f32) * 20.0 + (body_rows as f32) * 18.5).clamp(72.0, max_est_h);
    let max_left = (ui_w - tip_w - 10.0).max(10.0);
    let max_top = (ui_h - est_h - 16.0).max(68.0);
    let mut left = cursor_ui.x + 18.0;
    if left + tip_w > ui_w - 10.0 {
        left = cursor_ui.x - tip_w - 14.0;
    }
    let mut top = cursor_ui.y - 14.0;
    if top + est_h > ui_h - 16.0 {
        top = cursor_ui.y - est_h - 10.0;
    }
    (left.clamp(10.0, max_left), top.clamp(68.0, max_top))
}

/// Отображает плавающий тёмный BSS-тултип при наведении на экипировку HUD, значки или предметы в сумке.
fn update_hud_hover_tooltip_system(
    mut commands: Commands,
    mut last_key: Local<Option<String>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    ui_scale: Res<UiScale>,
    sim: Res<SimEngineResource>,
    ui: Res<UiState>,
    hovered_q: Query<(&Hovered, &hud::HudHoverTooltip)>,
    mut overlay_q: Query<(Entity, &mut Node), With<hud::HudTooltipOverlay>>,
) {
    let show_allowed = sim.engine.world().phase == GamePhase::Playing && !ui.is_modal_open();
    let active_tip = if show_allowed {
        hovered_q.iter().find(|(h, _)| h.get()).map(|(_, t)| t)
    } else {
        None
    };

    let Some(tip) = active_tip else {
        if last_key.is_some() || !overlay_q.is_empty() {
            *last_key = None;
            for (ent, _) in &overlay_q {
                commands.entity(ent).despawn();
            }
        }
        return;
    };

    let scale = ui_scale.0.max(0.5);
    let cursor_info = windows
        .single()
        .ok()
        .and_then(|w| w.cursor_position().map(|p| (p / scale, w.width() / scale, w.height() / scale)));
    let drawer_mode = ui.active_tab.is_some();

    if last_key.as_deref() == Some(tip.key.as_str()) && !overlay_q.is_empty() {
        if drawer_mode {
            if let Some((p, ui_w, ui_h)) = cursor_info {
                let (left, top) = compute_tooltip_ui_coords(p, ui_w, ui_h, &tip.title, &tip.lines);
                for (_, mut node) in &mut overlay_q {
                    node.left = Val::Px(left);
                    node.top = Val::Px(top);
                }
            }
        }
        return;
    }

    *last_key = Some(tip.key.clone());
    for (ent, _) in &overlay_q {
        commands.entity(ent).despawn();
    }

    let mut pos_node = Node {
        position_type: PositionType::Absolute,
        width: Val::Px(308.0),
        padding: UiRect::axes(Val::Px(13.0), Val::Px(10.0)),
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        row_gap: Val::Px(5.0),
        border: UiRect::all(Val::Px(1.5)),
        border_radius: BorderRadius::all(Val::Px(7.0)),
        overflow: Overflow::visible(),
        ..default()
    };
    if drawer_mode {
        if let Some((p, ui_w, ui_h)) = cursor_info {
            let (left, top) = compute_tooltip_ui_coords(p, ui_w, ui_h, &tip.title, &tip.lines);
            pos_node.left = Val::Px(left);
            pos_node.top = Val::Px(top);
        } else {
            pos_node.left = Val::Px(THEME.ui_design.drawer_width_px + 18.0);
            pos_node.top = Val::Px(140.0);
        }
    } else {
        pos_node.right = Val::Px(14.0);
        pos_node.bottom = Val::Px(126.0);
    }

    commands
        .spawn((
            hud::HudTooltipOverlay,
            Pickable::IGNORE,
            pos_node,
            BackgroundColor(UiPalette::BSS_TOOLTIP_BG),
            BorderColor::all(Color::srgba(1.0, 1.0, 1.0, 0.30)),
            ZIndex(140),
        ))
        .with_children(|box_node| {
            box_node.spawn((
                Node {
                    width: Val::Percent(100.0),
                    min_width: Val::Px(0.0),
                    flex_shrink: 1.0,
                    ..default()
                },
                Text::new(tip.title.clone()),
                TextFont {
                    font_size: FontSize::Px(THEME.ui_design.font_body),
                    ..default()
                },
                TextColor(tip.title_color),
                TextLayout::new(Justify::Center, LineBreak::WordBoundary),
            ));
            for (line, col) in &tip.lines {
                box_node.spawn((
                    Node {
                        width: Val::Percent(100.0),
                        min_width: Val::Px(0.0),
                        flex_shrink: 1.0,
                        ..default()
                    },
                    Text::new(line.clone()),
                    TextFont {
                        font_size: FontSize::Px(THEME.ui_design.font_sm),
                        ..default()
                    },
                    TextColor(*col),
                    TextLayout::new(Justify::Center, LineBreak::WordBoundary),
                ));
            }
        });
}

fn spawn_workshop_drawer(
    root: &mut ChildSpawnerCommands,
    tab: WorkshopTab,
    catalog: &roymed_core::catalog::GameCatalog,
    save: &roymed_core::types::GameSaveState,
    snap: Option<&roymed_core::types::HudSnapshot>,
    ui: &UiState,
    portraits: Option<&StudioPortraitCache>,
    artwork: Option<&UiArtworkCache>,
) {
    let lang = save.resolved_language();
    let dragging_active_item = if tab == WorkshopTab::Inventory {
        ui.bag_drag.filter(|d| d.active)
    } else {
        None
    };

    let (drawer_bg, drawer_title) = match tab {
        WorkshopTab::Swarm => (
            UiPalette::BSS_DRAWER_SWARM,
            pick(lang, "Улей, яйца и лакомства", "Hive, Eggs & Treats"),
        ),
        WorkshopTab::BeeIndex => (
            UiPalette::BSS_DRAWER_INDEX,
            pick(lang, "Индекс Пчёл", "Bee Index"),
        ),
        WorkshopTab::Shop => (
            UiPalette::BSS_DRAWER_SHOP,
            pick(lang, "Магазин", "Shop"),
        ),
        WorkshopTab::Inventory => (
            UiPalette::BSS_DRAWER_INV,
            pick(lang, "Сумка и Предметы", "Inventory"),
        ),
        WorkshopTab::Map => (
            UiPalette::BSS_DRAWER_MAP,
            pick(lang, "Квесты, Карта и События", "Quests & Map"),
        ),
        WorkshopTab::Ranks => (
            UiPalette::BSS_DRAWER_RANKS,
            pick(lang, "Значки", "Badges"),
        ),
    };

    let has_buffs = snap.is_some_and(|s| !s.buffs.is_empty());
    let drawer_top = if has_buffs {
        THEME.ui_design.bss_drawer_top_with_buffs_px
    } else {
        THEME.ui_design.bss_drawer_top_px
    };

    root.spawn((
        Pickable::IGNORE,
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(10.0),
            right: Val::Px(10.0),
            top: Val::Px(drawer_top),
            bottom: Val::Px(10.0),
            flex_direction: FlexDirection::Row,
            justify_content: JustifyContent::FlexStart,
            ..default()
        },
        BackgroundColor(Color::NONE),
        ZIndex(58),
    ))
    .with_children(|overlay| {
        overlay
            .spawn((
                UiDrawerPanel,
                Hovered::default(),
                animated_panel_components(ui.animate_drawer_open),
                Node {
                    width: Val::Px(THEME.ui_design.drawer_width_px),
                    max_width: Val::Percent(92.0),
                    height: Val::Percent(100.0),
                    flex_direction: FlexDirection::Column,
                    border: UiRect::all(Val::Px(2.0)),
                    border_radius: BorderRadius::all(Val::Px(10.0)),
                    overflow: Overflow::clip(),
                    ..default()
                },
                BackgroundColor(drawer_bg),
                BorderColor::all(UiPalette::BSS_DRAWER_BORDER),
            ))
            .with_children(|drawer| {
                // Тёмно-сланцевая шапка дроуэра с золотым разделителем, названием и ресурсами
                drawer
                    .spawn((
                        Node {
                            width: Val::Percent(100.0),
                            padding: UiRect::axes(Val::Px(12.0), Val::Px(8.0)),
                            justify_content: JustifyContent::SpaceBetween,
                            align_items: AlignItems::Center,
                            border: UiRect::bottom(Val::Px(2.0)),
                            ..default()
                        },
                        BackgroundColor(UiPalette::PANEL_HEADER),
                        BorderColor::all(UiPalette::BORDER_GOLD),
                    ))
                    .with_children(|hdr| {
                        hdr.spawn(Node {
                            flex_direction: FlexDirection::Column,
                            row_gap: Val::Px(2.0),
                            ..default()
                        })
                        .with_children(|left| {
                            common::spawn_label_shadowed(
                                left,
                                drawer_title,
                                THEME.ui_design.font_title,
                                Color::WHITE,
                            );
                            left.spawn(Node {
                                column_gap: Val::Px(10.0),
                                flex_wrap: FlexWrap::Wrap,
                                align_items: AlignItems::Center,
                                ..default()
                            })
                            .with_children(|stats| {
                                stats.spawn((
                                    hud::HudLiveText::DrawerHoney,
                                    Text::new(format!(
                                        "{}: {}",
                                        pick(lang, "Мёд", "Honey"),
                                        format_num_ui(save.honey, lang)
                                    )),
                                    TextFont {
                                        font_size: FontSize::Px(THEME.ui_design.font_xs),
                                        ..default()
                                    },
                                    TextColor(UiPalette::ACCENT_GOLD),
                                    TextShadow {
                                        offset: Vec2::new(1.5, 1.5),
                                        color: Color::srgba(0.05, 0.03, 0.02, 0.92),
                                    },
                                ));
                                stats.spawn((
                                    hud::HudLiveText::DrawerTickets,
                                    Text::new(format!(
                                        "{}: {}",
                                        pick(lang, "Билеты", "Tickets"),
                                        format_num_ui(save.tickets, lang)
                                    )),
                                    TextFont {
                                        font_size: FontSize::Px(THEME.ui_design.font_xs),
                                        ..default()
                                    },
                                    TextColor(UiPalette::ACCENT_BLUE),
                                    TextShadow {
                                        offset: Vec2::new(1.5, 1.5),
                                        color: Color::srgba(0.05, 0.03, 0.02, 0.92),
                                    },
                                ));
                                stats.spawn((
                                    hud::HudLiveText::DrawerBees,
                                    Text::new(format!(
                                        "{}: {}/{}",
                                        pick(lang, "Пчёлы", "Bees"),
                                        save.bees.len(),
                                        save.hive_slots
                                    )),
                                    TextFont {
                                        font_size: FontSize::Px(THEME.ui_design.font_xs),
                                        ..default()
                                    },
                                    TextColor(UiPalette::BSS_TIER_GRANDMASTER),
                                    TextShadow {
                                        offset: Vec2::new(1.5, 1.5),
                                        color: Color::srgba(0.05, 0.03, 0.02, 0.92),
                                    },
                                ));
                            });
                        });
                        common::spawn_action_button(
                            hdr,
                            UiAction::CloseDrawer,
                            "X",
                            common::BtnVariant::Danger,
                            THEME.ui_design.font_sm,
                            10.0,
                            5.0,
                        );
                    });

                // Прокручиваемое тело вкладки
                drawer
                    .spawn((
                        UiScrollContainer,
                        ScrollPosition(Vec2::new(0.0, ui.saved_drawer_scroll_y)),
                        Node {
                            width: Val::Percent(100.0),
                            flex_grow: 1.0,
                            flex_direction: FlexDirection::Column,
                            padding: UiRect::all(Val::Px(10.0)),
                            row_gap: Val::Px(10.0),
                            overflow: Overflow::scroll_y(),
                            ..default()
                        },
                    ))
                    .with_children(|body| match tab {
                        WorkshopTab::Swarm => {
                            swarm::spawn_swarm_tab(body, catalog, save, snap, ui, portraits, artwork)
                        }
                        WorkshopTab::BeeIndex => {
                            swarm::spawn_bee_index_tab(body, catalog, save, ui, portraits, artwork)
                        }
                        WorkshopTab::Shop => {
                            shop::spawn_shop_tab(body, catalog, save, snap, ui, portraits, artwork)
                        }
                        WorkshopTab::Inventory => {
                            inventory_map_ranks::spawn_inventory_tab(
                                body,
                                catalog,
                                save,
                                snap,
                                ui,
                                portraits,
                                artwork,
                            )
                        }
                        WorkshopTab::Map => {
                            inventory_map_ranks::spawn_map_tab(body, catalog, save, snap, artwork)
                        }
                        WorkshopTab::Ranks => {
                            inventory_map_ranks::spawn_ranks_tab(body, catalog, save, ui, artwork)
                        }
                    });
            });

        let drop_pickable = if dragging_active_item.is_some() {
            Pickable::default()
        } else {
            Pickable::IGNORE
        };
        overlay
            .spawn((
                FreeScreenDropZone,
                Hovered::default(),
                drop_pickable,
                Node {
                    flex_grow: 1.0,
                    min_width: Val::Px(100.0),
                    height: Val::Percent(100.0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    padding: UiRect::all(Val::Px(20.0)),
                    ..default()
                },
                BackgroundColor(if dragging_active_item.is_some() {
                    Color::srgba(0.10, 0.28, 0.16, 0.42)
                } else {
                    Color::NONE
                }),
            ))
            .with_children(|zone| {
                if let Some(drag) = dragging_active_item {
                    let name = bag_drag_display_name(
                        catalog,
                        save,
                        drag.item_id,
                        drag.assignable_id,
                        lang,
                    );
                    let is_sprinkler = drag.item_id.is_none()
                        && drag.assignable_id == Some(HotbarAssignableId::Sprinkler);
                    zone.spawn((
                        Node {
                            padding: UiRect::axes(Val::Px(20.0), Val::Px(14.0)),
                            flex_direction: FlexDirection::Column,
                            align_items: AlignItems::Center,
                            row_gap: Val::Px(6.0),
                            border: UiRect::all(Val::Px(2.5)),
                            border_radius: BorderRadius::all(Val::Px(THEME.ui_design.radius_md)),
                            ..default()
                        },
                        BackgroundColor(if drag.can_use {
                            UiPalette::BSS_CARD_ACTIVE
                        } else {
                            UiPalette::CARD_DANGER
                        }),
                        BorderColor::all(if drag.can_use {
                            UiPalette::BSS_TIER_GRANDMASTER
                        } else {
                            UiPalette::BORDER_RED
                        }),
                    ))
                    .with_children(|box_node| {
                        common::spawn_label(
                            box_node,
                            if drag.can_use {
                                if is_sprinkler {
                                    match lang {
                                        AppLanguage::Ru => {
                                            format!("Отпустите, чтобы поставить: {name}")
                                        }
                                        AppLanguage::En => format!("Release to Place: {name}"),
                                    }
                                } else {
                                    match lang {
                                        AppLanguage::Ru => {
                                            format!("Отпустите, чтобы использовать: {name}")
                                        }
                                        AppLanguage::En => format!("Release to Use: {name}"),
                                    }
                                }
                            } else if is_sprinkler {
                                pick(lang, "Спринклер не куплен", "No Sprinkler Equipped")
                                    .to_string()
                            } else {
                                match lang {
                                    AppLanguage::Ru => format!("Закончилось: {name}"),
                                    AppLanguage::En => format!("Out of {name}"),
                                }
                            },
                            15.0,
                            if drag.can_use {
                                UiPalette::BSS_TEXT_DARK
                            } else {
                                UiPalette::ACCENT_RED
                            },
                        );
                    });
                }
            });
    });
}

pub fn apply_imported_save_json_text(
    raw: &str,
    source_path: Option<&str>,
    sim: &mut SimEngineResource,
    ui: &mut UiState,
    sound_state: &mut SoundEngineState,
    windows: &mut Query<&mut Window, With<PrimaryWindow>>,
) {
    let catalog = sim.engine.catalog().clone();
    let lang = sim.engine.save().resolved_language();
    let res = import_save_state_from_text_localized(&catalog, raw, lang);
    if res.ok {
        if let Some(imported) = res.state {
            let now_ms = now_epoch_ms();
            let resolved_lang = imported.resolved_language();
            sound_state.set_muted(imported.muted);
            sim.engine.replace_save_state(imported.clone());
            let _ = save_state_to_disk(&catalog, &imported, now_ms);
            if let Ok(mut win) = windows.single_mut() {
                win.title = window_title(resolved_lang).to_string();
            }
            ui.has_saved_progress = true;
            ui.save_import_open = false;
            ui.save_import_buffer.clear();
            ui.selected_bee_uid = None;
            ui.swap_source_uid = None;
            ui.confirm_reset = false;
            ui.banner_toast = None;
            ui.save_notice = Some(match (resolved_lang, source_path) {
                (AppLanguage::Ru, Some(p)) => format!("Сохранение импортировано из {p}"),
                (AppLanguage::Ru, None) => "Сохранение успешно импортировано!".to_string(),
                (AppLanguage::En, Some(p)) => format!("Save imported from {p}"),
                (AppLanguage::En, None) => "Save imported successfully!".to_string(),
            });
            ui.dirty = true;
        }
    } else {
        ui.save_notice = Some(
            res.error.unwrap_or_else(|| {
                pick(lang, "Ошибка импорта JSON.", "JSON import failed.").to_string()
            }),
        );
        ui.dirty = true;
    }
}

//! Палитры, масштабы и константы камеры/сетки презентационного слоя (`src/game/theme.ts` L1–323).

use bevy::prelude::{Color, Resource};
use roymed_core::types::PollenColor;

/// Качество динамических теней от солнца.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ShadowQuality {
    Off,
    #[default]
    BlobOnly,
    SoftDirectional,
}

impl ShadowQuality {
    pub fn next(self) -> Self {
        match self {
            Self::Off => Self::BlobOnly,
            Self::BlobOnly => Self::SoftDirectional,
            Self::SoftDirectional => Self::Off,
        }
    }
}

/// Дальность прорисовки чанков и атмосферного тумана.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum DrawDistanceTier {
    Near,
    #[default]
    Normal,
    Far,
    Ultra,
}

impl DrawDistanceTier {
    pub fn next(self) -> Self {
        match self {
            Self::Near => Self::Normal,
            Self::Normal => Self::Far,
            Self::Far => Self::Ultra,
            Self::Ultra => Self::Near,
        }
    }

    pub fn cull_multiplier(self) -> f64 {
        match self {
            Self::Near => 0.62,
            Self::Normal => 1.0,
            Self::Far => 1.45,
            Self::Ultra => 2.1,
        }
    }

    pub fn fog_multiplier(self) -> f32 {
        match self {
            Self::Near => 0.55,
            Self::Normal => 1.0,
            Self::Far => 1.45,
            Self::Ultra => 2.2,
        }
    }
}

/// Плотность частиц сбора, взрывов и сияния.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ParticleDensityTier {
    Low,
    Medium,
    #[default]
    High,
}

impl ParticleDensityTier {
    pub fn next(self) -> Self {
        match self {
            Self::Low => Self::Medium,
            Self::Medium => Self::High,
            Self::High => Self::Low,
        }
    }

    pub fn spawn_ratio(self) -> f32 {
        match self {
            Self::Low => 0.35,
            Self::Medium => 0.68,
            Self::High => 1.0,
        }
    }
}

/// Сглаживание (MSAA).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum MsaaTier {
    Off,
    #[default]
    Sample2,
    Sample4,
}

impl MsaaTier {
    pub fn next(self) -> Self {
        match self {
            Self::Off => Self::Sample2,
            Self::Sample2 => Self::Sample4,
            Self::Sample4 => Self::Off,
        }
    }
}

/// Лимит FPS (программный ограничитель кадра при выключенном или ограниченном лимите).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum FpsCapTier {
    #[default]
    Unlimited,
    Fps30,
    Fps60,
    Fps120,
    Fps144,
}

impl FpsCapTier {
    pub fn next(self) -> Self {
        match self {
            Self::Unlimited => Self::Fps30,
            Self::Fps30 => Self::Fps60,
            Self::Fps60 => Self::Fps120,
            Self::Fps120 => Self::Fps144,
            Self::Fps144 => Self::Unlimited,
        }
    }

    pub fn target_fps(self) -> Option<u32> {
        match self {
            Self::Unlimited => None,
            Self::Fps30 => Some(30),
            Self::Fps60 => Some(60),
            Self::Fps120 => Some(120),
            Self::Fps144 => Some(144),
        }
    }
}

/// Настройки качества графики, экрана и масштаба UI.
#[derive(Resource, Clone, Copy, Debug, PartialEq)]
pub struct GraphicsSettings {
    pub low_preset: bool,
    pub shadow_quality: ShadowQuality,
    pub draw_distance: DrawDistanceTier,
    pub particle_density: ParticleDensityTier,
    pub msaa: MsaaTier,
    pub vsync: bool,
    pub fps_cap: FpsCapTier,
    pub ui_scale_mult: f32,
}

impl Default for GraphicsSettings {
    fn default() -> Self {
        Self {
            low_preset: false,
            shadow_quality: ShadowQuality::BlobOnly,
            draw_distance: DrawDistanceTier::Normal,
            particle_density: ParticleDensityTier::High,
            msaa: MsaaTier::Sample2,
            vsync: true,
            fps_cap: FpsCapTier::Unlimited,
            ui_scale_mult: 1.0,
        }
    }
}

impl GraphicsSettings {
    pub fn apply_preset(&mut self, low: bool) {
        self.low_preset = low;
        if low {
            self.shadow_quality = ShadowQuality::Off;
            self.draw_distance = DrawDistanceTier::Near;
            self.particle_density = ParticleDensityTier::Low;
            self.msaa = MsaaTier::Off;
        } else {
            self.shadow_quality = ShadowQuality::BlobOnly;
            self.draw_distance = DrawDistanceTier::Normal;
            self.particle_density = ParticleDensityTier::High;
            self.msaa = MsaaTier::Sample2;
        }
    }
}

pub const CAMERA_ZOOM: f64 = 0.95;
pub const MOBILE_CAMERA_ZOOM: f64 = 0.78;
pub const CHUNK_SIZE: f64 = 360.0;
pub const FLOWERS_GRID: i32 = 10;
pub const TILE_GRID: i32 = 9;
pub const HIVE_ZONE_RADIUS: f64 = 98.0;

pub fn get_responsive_camera_zoom(viewport_width: f64) -> f64 {
    if viewport_width >= 768.0 {
        CAMERA_ZOOM
    } else {
        MOBILE_CAMERA_ZOOM
    }
}

#[derive(Debug, Clone, Copy)]
pub struct CameraTheme {
    pub zoom: f64,
    pub mobile_zoom: f64,
    pub shake_max_px: f64,
    pub min_pitch_rad: f64,
    pub max_pitch_rad: f64,
    pub min_world_y: f32,
}

#[derive(Debug, Clone, Copy)]
pub struct GridTheme {
    pub chunk_size: f64,
    pub flowers_grid: i32,
    pub tile_grid: i32,
    pub hive_zone_radius: f64,
}

#[derive(Debug, Clone, Copy)]
pub struct UiTheme {
    pub gold: Color,
    pub amber: Color,
    pub amber_warm: Color,
    pub pale_yellow: Color,
    pub cream_text: Color,
    pub emerald: Color,
    pub emerald_light: Color,
    pub sky: Color,
    pub rose: Color,
    pub danger: Color,
    pub danger_soft: Color,
    pub dark_stroke: Color,
    pub hud_bar_bg: Color,
    pub hud_bar_border: Color,
    pub hud_honey_fill: Color,
    pub hud_pollen_fill: Color,
    pub hud_pollen_track: Color,
    pub hud_slot_bg: Color,
    pub hud_slot_border: Color,
    pub hud_badge_lime: Color,
    pub hud_ticket_coral: Color,
}

#[derive(Debug, Clone, Copy)]
pub struct ScalesTheme {
    pub player: f64,
    pub player_shadow_rx: f64,
    pub player_shadow_ry: f64,
    pub bee_base: f64,
    pub bee_bomber: f64,
    pub bee_royal_or_mythic: f64,
    pub bee_gifted_mult: f64,
    /// Подписи в мире: множитель размера шрифта и дистанция до камеры (world), на которой они плавно гаснут.
    pub world_label_font_mult: f64,
    pub world_label_fade_start: f64,
    pub world_label_fade_end: f64,
    /// Крылья пчёл: множитель размера и непрозрачность.
    pub bee_wing_scale: f32,
    pub bee_wing_alpha: f32,
    pub flower_stamp_width: f64,
    pub flower_stamp_height: f64,
    pub flower_draw_normal: f64,
    pub flower_draw_special: f64,
    pub flower_draw_golden: f64,
    pub flower_anchor_y_ratio: f64,
    /// Дополнительный множитель размера золотых цветов (читаются издали).
    pub flower_golden_scale_bonus: f64,
    /// Амплитуда качания на ветру, рад: активный (с пыльцой) и обычный цветок.
    pub flower_sway_active: f64,
    pub flower_sway_idle: f64,
    /// Сила тёплого свечения золотого цветка (emissive, для bloom).
    pub flower_golden_emissive: f32,
    /// Масштаб inverted-hull обводки игрока и пчёл.
    pub outline_scale: f32,
    /// Смещение тени текста мировых подписей (px).
    pub world_label_shadow_offset: f32,
    /// Лёгкое покачивание улья (амплитуда в радианах и угловая скорость).
    pub hive_sway_amp_rad: f32,
    pub hive_sway_speed: f32,
    /// Масштаб и скорость вращения 3D-палки игрока в стиле Roblox.
    pub player_tool_scale: f32,
    pub player_tool_spin_idle: f32,
    pub player_tool_spin_swing: f32,
    /// Скорость плавного поворота игрока и мобов (рад/с).
    pub player_turn_speed: f32,
    pub mob_turn_speed: f32,
    /// Базовая ширина и полная высота кубика цветка (в sim-единицах).
    pub flower_cube_width_sim: f64,
    pub flower_cube_height_full_sim: f64,
    /// Широкий радиус куллинга чанков, декора и цветов (в sim-единицах).
    pub render_cull_radius_sim: f64,
    pub flower_cull_radius_sim: f64,
    /// Множитель размеров мирового декора (деревья, скалы, кактусы, пальмы).
    pub decor_scale_mult: f64,
    /// Увеличение крупных мобов (Werewolf, Mantis, Spider, Scorpion, CaveMonster, MiniCrab).
    pub large_mob_mult: f64,
    /// Масштаб гигантского ростка и его надголового HP-бара.
    pub sprout_scale_mult: f64,
    pub sprout_hp_bar_scale: f32,
    /// Размеры 3D-билбордов HP-баров мобов/боссов и игрока.
    pub hp_bar_width: f32,
    pub hp_bar_height: f32,
    pub player_hp_bar_width: f32,
    pub player_hp_bar_height: f32,
}

#[derive(Debug, Clone, Copy)]
pub struct WorldTheme {
    pub backdrop_bg: Color,
    /// Единая яркая роблоксовская зелёная трава для всей карты.
    pub grass_uniform_base: Color,
    pub grass_uniform_alt: Color,
    /// Сланцевые квадратные плиты-шаги на дорожках (вместо сплошных бежевых лент).
    pub road_slate_tile: Color,
    pub road_slate_dark: Color,
    pub road_slate_highlight: Color,
    /// Размер крупных пятен земли, в плитках (одна плитка = CHUNK_SIZE / TILE_GRID).
    pub ground_blob_tiles: f64,
    /// Доля мелкого шума (0..1) поверх крупных пятен.
    pub ground_detail_mix: f64,
    /// Ширина светлой каймы по краю поля (sim-единицы) и насколько она светлее цвета поля (0..1).
    pub field_rim_width: f64,
    pub field_rim_lighten: f32,
    /// Радиус плавного смешивания биомов на земле и амплитуда органического шума границы.
    pub biome_blend_radius_sim: f64,
    pub biome_blend_noise_amp: f64,
    pub road_shadow: Color,
    pub road_cobble: Color,
    pub road_highlight: Color,
    /// Кромка (бордюр) дороги: цвет и ширина в sim-единицах.
    pub road_curb: Color,
    pub road_curb_width: f64,
    /// Мягкая полоса перехода дороги в траву (цвет полупрозрачный) и её ширина.
    pub road_grass_blend: Color,
    pub road_grass_blend_width: f64,
    /// Разброс яркости плит мощения (0..1): каждая плита чуть светлее/темнее.
    pub road_paver_variation: f32,
    /// Пучки травы на кромках земли у дорог: шаг (sim) и доля плотности (0..1).
    pub edge_grass_step: f64,
    pub edge_grass_density: f64,
    pub edge_grass_color: Color,
    pub outer_wall: Color,
    pub outer_wall_top: Color,
    pub plaza_shadow: Color,
    pub plaza_skirt: Color,
    pub plaza_surface: Color,
    pub plaza_trim: Color,
    pub plaza_steps: Color,
    pub plaza_steps_light: Color,
    pub field_shadow: Color,
    pub curb_timber: Color,
    pub curb_timber_top: Color,
    pub curb_mountain: Color,
    pub curb_mountain_top: Color,
    pub rail_default: Color,
    pub rail_pine: Color,
    pub rail_mountain: Color,
    pub post_body: Color,
    pub post_top: Color,
    pub spider_web: Color,
    pub stump_shadow: Color,
    pub stump_bark: Color,
    pub stump_top: Color,
    pub stump_ring: Color,
    pub pine_shadow: Color,
    pub pine_trunk: Color,
    pub pine_foliage: Color,
    pub pine_foliage_light: Color,
    pub mountain_shadow: Color,
    pub mountain_rock: Color,
    pub mountain_rock_light: Color,
    pub mountain_snow: Color,
    pub cactus_body: Color,
    pub cactus_highlight: Color,
    pub cactus_bloom: Color,
    pub coconut_trunk: Color,
    pub coconut_frond: Color,
    pub coconut_frond_light: Color,
    pub coconut_fruit: Color,
    pub pepper_bush: Color,
    pub pepper_pod: Color,
    pub pepper_pod_hot: Color,
    pub sign_shadow: Color,
    pub sign_post: Color,
    pub sign_plaque_bg: Color,
    pub sign_plaque_border: Color,
    pub sign_text: Color,
    pub mixed_pollen_dot: Color,
    pub gate_pole_red: Color,
    pub gate_pole_white: Color,
    pub gate_plaque_bg: Color,
    pub gate_plaque_border: Color,
    pub gate_plaque_text: Color,
    pub hive_pad_active_fill: Color,
    pub hive_pad_idle_fill: Color,
    pub hive_pad_active_stroke: Color,
    pub hive_pad_idle_stroke: Color,
    pub hive_pad_text_stroke: Color,
    pub hive_pad_active_text: Color,
    pub hive_pad_idle_text: Color,
    pub hive_shadow: Color,
    pub hive_frame_outer: Color,
    pub hive_frame_bevel: Color,
    pub hive_roof: Color,
    pub hive_backplate: Color,
    /// Двускатная крыша улья: высота конька (sim), цвета передней/задней половины и конька.
    pub hive_roof_height: f64,
    pub hive_roof_tile_front: Color,
    pub hive_roof_tile_back: Color,
    pub hive_roof_ridge: Color,
    /// Мёд (капли на потёках, бочки), ступени и дерево бочек.
    pub hive_honey: Color,
    pub hive_step: Color,
    pub hive_barrel_wood: Color,
    pub hive_empty_cell: Color,
    pub hive_empty_highlight: Color,
    pub hive_filled_border: Color,
    pub hive_gifted_border: Color,
    pub hive_white_cell_text: Color,
    pub hive_cell_text: Color,
    pub dispenser_shadow: Color,
    pub dispenser_ready_fill: Color,
    pub dispenser_idle_fill: Color,
    pub dispenser_ready_stroke: Color,
    pub dispenser_near_stroke: Color,
    pub dispenser_idle_stroke: Color,
    pub dispenser_ready_label: Color,
    pub dispenser_idle_label: Color,
    /// Тёплые медовые фонари и мозаичные/кристальные акценты мира.
    pub plaza_mosaic_accent: Color,
    pub lantern_warm: Color,
    pub crystal_vein: Color,
    pub plaza_arch_stone: Color,
    pub plaza_planter_wood: Color,
    pub honey_jar_amber: Color,
    pub hive_column_gold: Color,
    pub hive_column_gold_shade: Color,
    pub hive_pad_yellow_rim: Color,
    pub hive_pad_white_center: Color,
}

#[derive(Debug, Clone, Copy)]
pub struct FlowerPalette {
    pub petal: Color,
    pub highlight: Color,
    pub shade: Color,
    pub core: Color,
    pub core_shine: Color,
}

#[derive(Debug, Clone, Copy)]
pub struct FlowerPalettes {
    pub white: FlowerPalette,
    pub blue: FlowerPalette,
    pub red: FlowerPalette,
    pub golden: FlowerPalette,
}

impl FlowerPalettes {
    pub const fn by_pollen_color(&self, color: PollenColor) -> FlowerPalette {
        match color {
            PollenColor::White => self.white,
            PollenColor::Blue => self.blue,
            PollenColor::Red => self.red,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct FlowerSpecialCores {
    pub rich: Color,
    pub sunflower: Color,
    pub pumpkin: Color,
    pub pineapple: Color,
    pub cactus: Color,
    pub coconut: Color,
    pub pepper: Color,
    pub mushroom_dot_on_white: Color,
    pub mushroom_dot_default: Color,
}

#[derive(Debug, Clone, Copy)]
pub struct FlowerSparkles {
    pub golden: Color,
    pub rich: Color,
}

#[derive(Debug, Clone, Copy)]
pub struct FlowersTheme {
    pub shadow: Color,
    pub palettes: FlowerPalettes,
    pub wilted_palette: FlowerPalette,
    pub special_cores: FlowerSpecialCores,
    pub sparkles: FlowerSparkles,
}

#[derive(Debug, Clone, Copy)]
pub struct CharactersTheme {
    pub shadow: Color,
    pub player_shadow: Color,
    pub player_tunic: Color,
    pub player_tunic_shade: Color,
    pub player_skin: Color,
    pub player_skin_shade: Color,
    pub player_default_belt: Color,
    pub player_hat: Color,
    pub player_hat_brim: Color,
    pub player_eye: Color,
    pub backpack_window_bg: Color,
    pub backpack_gloss: Color,
    pub magnet_tips: Color,
    pub vacuum_nozzle: Color,
    pub bear_pedestal_near: Color,
    pub bear_pedestal_idle: Color,
    pub bear_pedestal_near_glow: Color,
    pub bear_panda_patch: Color,
    pub bear_panda_eye: Color,
    pub bear_badge_complete: Color,
    pub bear_badge_active: Color,
    pub bear_badge_text: Color,
    pub bear_name_stroke: Color,
    pub bear_name_near: Color,
    pub bear_name_idle: Color,
    pub mob_hit_flash: Color,
    pub mob_ladybug_spot: Color,
    pub mob_rhino_horn: Color,
    pub mob_scorpion_stinger: Color,
    pub mob_ant_mandible: Color,
    pub mob_cave_crystal: Color,
    pub mob_crab_claw: Color,
    pub mob_eye_dark: Color,
    pub mob_eye_light: Color,
    pub mob_hp_bg: Color,
    pub mob_hp_fill: Color,
    pub player_hp_fill: Color,
    pub sprout_hp_fill: Color,
    pub boss_lair_bg: Color,
    pub boss_phase2_ring: Color,
    pub tunnel_arch: Color,
    pub tunnel_arch_inner: Color,
    pub boss_hit_flash: Color,
    pub king_beetle_gold: Color,
    pub king_beetle_stripe: Color,
    pub tunnel_bear_snout: Color,
    pub tunnel_bear_eyes: Color,
    pub snail_shell: Color,
    pub snail_shell_spiral: Color,
    pub chick_beak: Color,
    pub coconut_shell: Color,
    pub coconut_meat: Color,
    pub mondo_crown: Color,
    pub bee_gifted_aura_stroke: Color,
    pub bee_gifted_aura_fill: Color,
    pub bee_royal_aura: Color,
    pub bee_cool_sunglasses: Color,
    pub bee_cool_lens: Color,
    pub bee_spicy_eyes: Color,
    pub bee_bomber_helmet: Color,
    pub bee_rascal_helmet: Color,
    pub bee_shocked_horn: Color,
    pub bee_mythic_crown: Color,
    pub bee_royal_crown: Color,
    pub bee_bubble_tint: Color,
    /// Контрастная тёпло-тёмная обводка (inverted-hull) персонажей и пчёл.
    pub outline_color: Color,
    /// Тёплый румянец на щёчках игрока и дружелюбных пчёл.
    pub cheek_blush: Color,
    /// Белый блик в глазах 3D-персонажей, пчёл и боссов.
    pub eye_glint: Color,
    /// Золотая звезда-эмблема на одарённых пчёлах.
    pub bee_gifted_star: Color,
    /// Светлый металлический кант и заклёпки на снаряжении/улье.
    pub metal_trim: Color,
    /// Латунные детали, медные катушки, кожаные ремни, кристалл и мятная глазурь снаряжения.
    pub brass_trim: Color,
    pub copper_coil: Color,
    pub leather_dark: Color,
    pub leather_light: Color,
    pub crystal_cyan: Color,
    pub candy_mint: Color,
    pub hive_lantern_glow: Color,
}

#[derive(Debug, Clone, Copy)]
pub struct EffectsTheme {
    pub token_shadow: Color,
    pub token_bg: Color,
    pub token_inner_bg: Color,
    pub token_label_stroke: Color,
    pub token_label: Color,
    pub pollen_mark_aura: Color,
    pub honey_mark_aura: Color,
    pub tool_zone_full_stroke: Color,
    pub tool_zone_full_fill: Color,
    pub tool_zone_ok_stroke: Color,
    pub tool_zone_ok_fill: Color,
    pub lightning_stroke: Color,
    pub electric_flash_rgb: (u8, u8, u8),
    pub butterfly_colors: [Color; 4],
    pub float_stroke: Color,
    pub crit_font_px: f32,
    pub routine_font_px: f32,
    pub telegraph_fill: Color,
    pub telegraph_ring: Color,
    pub telegraph_wind_fill: Color,
    pub telegraph_wind_ring: Color,
    pub honeystorm_tint: Color,
    pub honeystorm_streak: Color,
    pub honey_drop_core: Color,
    pub honey_drop_shine: Color,
    pub stick_bug_body: Color,
    pub stick_bug_highlight: Color,
    pub stick_bug_eye: Color,
    pub stick_totem_wood: Color,
    pub stick_totem_glow: Color,
    pub meteor_shadow: Color,
    pub meteor_core: Color,
    pub meteor_glow: Color,
    pub meteor_ring: Color,
    pub gumdrop_palette: [Color; 5],
    /// Искры-частицы при сборе пыльцы.
    pub pollen_sparkle_count: usize,
    pub pollen_sparkle_speed: f64,
    pub pollen_sparkle_life: f64,
    /// Декоративные акценты жетонов, бабочек и ростков.
    pub token_rim_highlight: Color,
    pub butterfly_spot: Color,
    pub sprout_crystal_tip: Color,
}

/// Стиль A «мягкий low-poly, тёплый закат»: свет, небо, дымка.
/// Только данные (без Bevy-типов), чтобы тему можно было менять в одном месте.
#[derive(Debug, Clone, Copy)]
pub struct AtmosphereTheme {
    pub sky_zenith: Color,
    pub sky_horizon: Color,
    pub sky_cloud: Color,
    pub sun_color: Color,
    pub sun_illuminance: f32,
    pub ambient_color: Color,
    pub ambient_brightness: f32,
    pub fog_color: Color,
    pub fog_start: f32,
    pub fog_end: f32,
    pub camera_far: f32,
    pub shadow_max_distance: f32,
    pub shadow_cascades: usize,
    pub bloom_enabled: bool,
    pub bloom_intensity: f32,
    pub sun_halo_inner: Color,
    pub sun_halo_outer: Color,
    pub cloud_bob_amp: f32,
    pub cloud_bob_speed: f32,
    pub station_holo_ring_speed: f32,
}

/// Единая дизайн-система UI (шкала шрифтов, сетка отступов 4/8, масштаб окна, единые редкости).
#[derive(Debug, Clone, Copy)]
pub struct UiDesignTheme {
    pub font_xs: f32,
    pub font_sm: f32,
    pub font_body: f32,
    pub font_subtitle: f32,
    pub font_title: f32,
    pub font_hero: f32,
    pub space_1: f32,
    pub space_2: f32,
    pub space_3: f32,
    pub space_4: f32,
    pub radius_sm: f32,
    pub radius_md: f32,
    pub radius_lg: f32,
    pub modal_max_width_pct: f32,
    pub drawer_width_px: f32,
    pub ui_ref_height: f32,
    pub ui_scale_min: f32,
    pub ui_scale_max: f32,
    pub bss_nav_btn_px: f32,
    pub bss_hud_bar_w: f32,
    pub bss_hud_bar_h: f32,
    pub bss_quest_bar_h: f32,
    pub bss_drawer_top_px: f32,
    pub bss_drawer_top_with_buffs_px: f32,
    pub bss_right_panel_top_px: f32,
    pub bss_inv_divider_px: f32,
    pub bss_hud_honey_fill_hi: Color,
    pub bss_card_master_bg: Color,
    pub bss_card_grandmaster_bg: Color,
    pub rarity_common: Color,
    pub rarity_rare: Color,
    pub rarity_epic: Color,
    pub rarity_legendary: Color,
    pub rarity_mythic: Color,
    pub rarity_event: Color,
    pub rarity_bg_common: Color,
    pub rarity_bg_rare: Color,
    pub rarity_bg_epic: Color,
    pub rarity_bg_legendary: Color,
    pub rarity_bg_mythic: Color,
    pub rarity_bg_event: Color,
    /// Микро-анимации UI: hover/press масштаб кнопок и плавное открытие окон.
    pub ui_hover_scale: f32,
    pub ui_press_scale: f32,
    pub ui_open_start_scale: f32,
    pub ui_open_speed: f32,
}

#[derive(Debug, Clone, Copy)]
pub struct Theme {
    pub camera: CameraTheme,
    pub grid: GridTheme,
    pub ui: UiTheme,
    pub ui_design: UiDesignTheme,
    pub scales: ScalesTheme,
    pub world: WorldTheme,
    pub flowers: FlowersTheme,
    pub characters: CharactersTheme,
    pub effects: EffectsTheme,
    pub atmosphere: AtmosphereTheme,
}

pub const THEME: Theme = Theme {
    camera: CameraTheme {
        zoom: CAMERA_ZOOM,
        mobile_zoom: MOBILE_CAMERA_ZOOM,
        shake_max_px: 4.0,
        min_pitch_rad: -0.52,
        max_pitch_rad: 1.42,
        min_world_y: 0.14,
    },
    grid: GridTheme {
        chunk_size: CHUNK_SIZE,
        flowers_grid: FLOWERS_GRID,
        tile_grid: TILE_GRID,
        hive_zone_radius: HIVE_ZONE_RADIUS,
    },
    ui: UiTheme {
        gold: Color::srgb_u8(0xFA, 0xCC, 0x15),
        amber: Color::srgb_u8(0xFB, 0xBF, 0x24),
        amber_warm: Color::srgb_u8(0xF5, 0x9E, 0x0B),
        pale_yellow: Color::srgb_u8(0xFE, 0xF0, 0x8A),
        cream_text: Color::srgb_u8(0xFF, 0xFB, 0xEB),
        emerald: Color::srgb_u8(0x22, 0xC5, 0x5E),
        emerald_light: Color::srgb_u8(0x86, 0xEF, 0xAC),
        sky: Color::srgb_u8(0x38, 0xBD, 0xF8),
        rose: Color::srgb_u8(0xFB, 0x71, 0x85),
        danger: Color::srgb_u8(0xEF, 0x44, 0x44),
        danger_soft: Color::srgb_u8(0xF8, 0x71, 0x71),
        dark_stroke: Color::srgb_u8(0x2D, 0x1A, 0x0B),
        hud_bar_bg: Color::srgba_u8(0x0D, 0x15, 0x24, 0xF5),
        hud_bar_border: Color::srgb_u8(0xF5, 0xB8, 0x2E),
        hud_honey_fill: Color::srgb_u8(0xD9, 0x94, 0x18),
        hud_pollen_fill: Color::srgb_u8(0x2E, 0xD9, 0x6A),
        hud_pollen_track: Color::srgb_u8(0x0D, 0x15, 0x24),
        hud_slot_bg: Color::srgba_u8(0x18, 0x24, 0x38, 0xEE),
        hud_slot_border: Color::srgb_u8(0x47, 0x5E, 0x84),
        hud_badge_lime: Color::srgb_u8(0x4A, 0xDE, 0x80),
        hud_ticket_coral: Color::srgb_u8(0xF8, 0x71, 0x71),
    },
    ui_design: UiDesignTheme {
        font_xs: 12.0,
        font_sm: 13.5,
        font_body: 15.0,
        font_subtitle: 17.5,
        font_title: 22.0,
        font_hero: 26.0,
        space_1: 4.0,
        space_2: 8.0,
        space_3: 12.0,
        space_4: 16.0,
        radius_sm: 6.0,
        radius_md: 10.0,
        radius_lg: 14.0,
        modal_max_width_pct: 64.0,
        drawer_width_px: 560.0,
        ui_ref_height: 1080.0,
        ui_scale_min: 0.90,
        ui_scale_max: 1.50,
        bss_nav_btn_px: 54.0,
        bss_hud_bar_w: 268.0,
        bss_hud_bar_h: 52.0,
        bss_quest_bar_h: 34.0,
        bss_drawer_top_px: 76.0,
        bss_drawer_top_with_buffs_px: 110.0,
        bss_right_panel_top_px: 74.0,
        bss_inv_divider_px: 1.5,
        bss_hud_honey_fill_hi: Color::srgb_u8(0xFB, 0xBF, 0x24),
        bss_card_master_bg: Color::srgb_u8(0x16, 0x35, 0x4D),
        bss_card_grandmaster_bg: Color::srgb_u8(0x15, 0x3B, 0x2E),
        rarity_common: Color::srgb_u8(0x94, 0xA3, 0xB8),
        rarity_rare: Color::srgb_u8(0x38, 0xBD, 0xF8),
        rarity_epic: Color::srgb_u8(0xC0, 0x84, 0xFC),
        rarity_legendary: Color::srgb_u8(0xFA, 0xCC, 0x15),
        rarity_mythic: Color::srgb_u8(0xE8, 0x79, 0xF9),
        rarity_event: Color::srgb_u8(0x4A, 0xDE, 0x80),
        rarity_bg_common: Color::srgb_u8(0x1E, 0x2A, 0x3F),
        rarity_bg_rare: Color::srgb_u8(0x16, 0x2C, 0x4A),
        rarity_bg_epic: Color::srgb_u8(0x28, 0x1E, 0x47),
        rarity_bg_legendary: Color::srgb_u8(0x33, 0x28, 0x16),
        rarity_bg_mythic: Color::srgb_u8(0x36, 0x1B, 0x45),
        rarity_bg_event: Color::srgb_u8(0x15, 0x33, 0x2D),
        ui_hover_scale: 1.03,
        ui_press_scale: 0.96,
        ui_open_start_scale: 0.94,
        ui_open_speed: 14.0,
    },
    scales: ScalesTheme {
        player: 1.55,
        player_shadow_rx: 27.0,
        player_shadow_ry: 11.0,
        bee_base: 0.82,
        bee_bomber: 0.90,
        bee_royal_or_mythic: 1.02,
        bee_gifted_mult: 1.10,
        world_label_font_mult: 1.25,
        world_label_fade_start: 110.0,
        world_label_fade_end: 210.0,
        bee_wing_scale: 1.16,
        bee_wing_alpha: 0.9,
        flower_stamp_width: 64.0,
        flower_stamp_height: 64.0,
        flower_draw_normal: 48.0,
        flower_draw_special: 53.0,
        flower_draw_golden: 58.0,
        flower_anchor_y_ratio: 0.56,
        flower_golden_scale_bonus: 1.12,
        flower_sway_active: 0.11,
        flower_sway_idle: 0.05,
        flower_golden_emissive: 0.45,
        outline_scale: 1.07,
        world_label_shadow_offset: 1.5,
        hive_sway_amp_rad: 0.012,
        hive_sway_speed: 1.35,
        player_tool_scale: 1.55,
        player_tool_spin_idle: 0.0,
        player_tool_spin_swing: 0.0,
        player_turn_speed: 12.0,
        mob_turn_speed: 10.0,
        flower_cube_width_sim: 36.0,
        flower_cube_height_full_sim: 18.0,
        render_cull_radius_sim: 16_000.0,
        flower_cull_radius_sim: 16_000.0,
        decor_scale_mult: 2.85,
        large_mob_mult: 1.5,
        sprout_scale_mult: 2.6,
        sprout_hp_bar_scale: 3.5,
        hp_bar_width: 1.85,
        hp_bar_height: 0.24,
        player_hp_bar_width: 1.65,
        player_hp_bar_height: 0.22,
    },
    world: WorldTheme {
        backdrop_bg: Color::srgb_u8(0x2F, 0x9E, 0x35),
        grass_uniform_base: Color::srgb_u8(0x33, 0xA6, 0x39),
        grass_uniform_alt: Color::srgb_u8(0x3B, 0xB2, 0x42),
        road_slate_tile: Color::srgb_u8(0x52, 0x57, 0x60),
        road_slate_dark: Color::srgb_u8(0x3E, 0x42, 0x4A),
        road_slate_highlight: Color::srgb_u8(0x6B, 0x71, 0x7C),
        ground_blob_tiles: 6.0,
        ground_detail_mix: 0.20,
        field_rim_width: 7.0,
        field_rim_lighten: 0.45,
        biome_blend_radius_sim: 620.0,
        biome_blend_noise_amp: 0.22,
        road_shadow: Color::srgba(24.0 / 255.0, 48.0 / 255.0, 20.0 / 255.0, 0.26),
        road_cobble: Color::srgb_u8(0x52, 0x57, 0x60),
        road_highlight: Color::srgb_u8(0x6B, 0x71, 0x7C),
        road_curb: Color::srgb_u8(0x3E, 0x42, 0x4A),
        road_curb_width: 6.0,
        road_grass_blend: Color::srgba(0x33 as f32 / 255.0, 0xA6 as f32 / 255.0, 0x39 as f32 / 255.0, 0.45),
        road_grass_blend_width: 14.0,
        road_paver_variation: 0.08,
        edge_grass_step: 34.0,
        edge_grass_density: 0.7,
        edge_grass_color: Color::srgb_u8(0x36, 0xAB, 0x3C),
        outer_wall: Color::srgb_u8(0x3E, 0x8E, 0x41),
        outer_wall_top: Color::srgb_u8(0x4E, 0xAA, 0x52),
        plaza_shadow: Color::srgba(20.0 / 255.0, 48.0 / 255.0, 18.0 / 255.0, 0.16),
        plaza_skirt: Color::srgb_u8(0xD4, 0xC3, 0x9D),
        plaza_surface: Color::srgb_u8(0xF5, 0xEA, 0xD0),
        plaza_trim: Color::srgb_u8(0xFF, 0xF6, 0xE3),
        plaza_steps: Color::srgb_u8(0xF5, 0x9E, 0x0B),
        plaza_steps_light: Color::srgb_u8(0xFB, 0xBF, 0x24),
        field_shadow: Color::srgba(22.0 / 255.0, 54.0 / 255.0, 18.0 / 255.0, 0.14),
        curb_timber: Color::srgb_u8(0xC7, 0x8A, 0x47),
        curb_timber_top: Color::srgb_u8(0xDF, 0x9F, 0x59),
        curb_mountain: Color::srgb_u8(0x94, 0xA3, 0xB8),
        curb_mountain_top: Color::srgb_u8(0xCB, 0xD5, 0xE1),
        rail_default: Color::srgb_u8(0xFB, 0xBF, 0x24),
        rail_pine: Color::srgb_u8(0x9E, 0x62, 0x34),
        rail_mountain: Color::srgb_u8(0xE2, 0xE8, 0xF0),
        post_body: Color::srgb_u8(0xD9, 0x82, 0x2B),
        post_top: Color::srgb_u8(0xF5, 0x9E, 0x0B),
        spider_web: Color::srgba(1.0, 1.0, 1.0, 0.65),
        stump_shadow: Color::srgba(20.0 / 255.0, 46.0 / 255.0, 16.0 / 255.0, 0.18),
        stump_bark: Color::srgb_u8(0x9E, 0x62, 0x34),
        stump_top: Color::srgb_u8(0xE5, 0xA6, 0x5A),
        stump_ring: Color::srgb_u8(0xB6, 0x74, 0x3D),
        pine_shadow: Color::srgba(18.0 / 255.0, 44.0 / 255.0, 24.0 / 255.0, 0.18),
        pine_trunk: Color::srgb_u8(0x9E, 0x62, 0x34),
        pine_foliage: Color::srgb_u8(0x2E, 0x8B, 0x57),
        pine_foliage_light: Color::srgb_u8(0x3E, 0xA8, 0x6B),
        mountain_shadow: Color::srgba(26.0 / 255.0, 40.0 / 255.0, 56.0 / 255.0, 0.2),
        mountain_rock: Color::srgb_u8(0x94, 0xA3, 0xB8),
        mountain_rock_light: Color::srgb_u8(0xB0, 0xC0, 0xD4),
        mountain_snow: Color::srgb_u8(0xFF, 0xFF, 0xFF),
        cactus_body: Color::srgb_u8(0x16, 0xA3, 0x4A),
        cactus_highlight: Color::srgb_u8(0x4A, 0xDE, 0x80),
        cactus_bloom: Color::srgb_u8(0xF4, 0x72, 0xB6),
        coconut_trunk: Color::srgb_u8(0x92, 0x40, 0x0E),
        coconut_frond: Color::srgb_u8(0x22, 0xC5, 0x5E),
        coconut_frond_light: Color::srgb_u8(0x86, 0xEF, 0xAC),
        coconut_fruit: Color::srgb_u8(0x78, 0x35, 0x0F),
        pepper_bush: Color::srgb_u8(0x15, 0x80, 0x3D),
        pepper_pod: Color::srgb_u8(0xEF, 0x44, 0x44),
        pepper_pod_hot: Color::srgb_u8(0xF9, 0x73, 0x16),
        sign_shadow: Color::srgba(20.0 / 255.0, 46.0 / 255.0, 16.0 / 255.0, 0.18),
        sign_post: Color::srgb_u8(0xB5, 0x71, 0x35),
        sign_plaque_bg: Color::srgb_u8(0xFF, 0xFB, 0xEB),
        sign_plaque_border: Color::srgb_u8(0xE5, 0xA9, 0x3B),
        sign_text: Color::srgb_u8(0x3B, 0x23, 0x13),
        mixed_pollen_dot: Color::srgb_u8(0x22, 0xC5, 0x5E),
        gate_pole_red: Color::srgb_u8(0xEF, 0x44, 0x44),
        gate_pole_white: Color::srgb_u8(0xFF, 0xFF, 0xFF),
        gate_plaque_bg: Color::srgb_u8(0xFF, 0xFB, 0xEB),
        gate_plaque_border: Color::srgb_u8(0xF5, 0x9E, 0x0B),
        gate_plaque_text: Color::srgb_u8(0xB4, 0x53, 0x09),
        hive_pad_active_fill: Color::srgb_u8(0xFF, 0xFF, 0xFF),
        hive_pad_idle_fill: Color::srgb_u8(0xF8, 0xFA, 0xFC),
        hive_pad_active_stroke: Color::srgb_u8(0xFA, 0xCC, 0x15),
        hive_pad_idle_stroke: Color::srgb_u8(0xEA, 0xB3, 0x08),
        hive_pad_text_stroke: Color::srgba(69.0 / 255.0, 26.0 / 255.0, 3.0 / 255.0, 0.85),
        hive_pad_active_text: Color::srgb_u8(0x1E, 0x29, 0x3B),
        hive_pad_idle_text: Color::srgb_u8(0x33, 0x41, 0x55),
        hive_shadow: Color::srgba(30.0 / 255.0, 52.0 / 255.0, 22.0 / 255.0, 0.2),
        hive_frame_outer: Color::srgb_u8(0xEA, 0xB3, 0x08),
        hive_frame_bevel: Color::srgb_u8(0xFA, 0xCC, 0x15),
        hive_roof: Color::srgb_u8(0xFA, 0xCC, 0x15),
        hive_backplate: Color::srgb_u8(0xA1, 0x62, 0x07),
        hive_roof_height: 70.0,
        hive_roof_tile_front: Color::srgb_u8(0xD9, 0x77, 0x06),
        hive_roof_tile_back: Color::srgb_u8(0xB4, 0x53, 0x09),
        hive_roof_ridge: Color::srgb_u8(0xFD, 0xE6, 0x8A),
        hive_honey: Color::srgb_u8(0xFB, 0xBF, 0x24),
        hive_step: Color::srgb_u8(0xD6, 0xBF, 0x93),
        hive_barrel_wood: Color::srgb_u8(0x92, 0x40, 0x0E),
        hive_empty_cell: Color::srgb_u8(0xCA, 0x8A, 0x04),
        hive_empty_highlight: Color::srgb_u8(0xEA, 0xB3, 0x08),
        hive_filled_border: Color::srgb_u8(0xFF, 0xFB, 0xEB),
        hive_gifted_border: Color::srgb_u8(0xFE, 0xF0, 0x8A),
        hive_white_cell_text: Color::srgb_u8(0x1E, 0x29, 0x3B),
        hive_cell_text: Color::srgb_u8(0xFF, 0xFF, 0xFF),
        dispenser_shadow: Color::srgba(20.0 / 255.0, 48.0 / 255.0, 18.0 / 255.0, 0.18),
        dispenser_ready_fill: Color::srgba(52.0 / 255.0, 211.0 / 255.0, 153.0 / 255.0, 0.32),
        dispenser_idle_fill: Color::srgba(1.0, 251.0 / 255.0, 235.0 / 255.0, 0.28),
        dispenser_ready_stroke: Color::srgb_u8(0x22, 0xC5, 0x5E),
        dispenser_near_stroke: Color::srgb_u8(0xFA, 0xCC, 0x15),
        dispenser_idle_stroke: Color::srgb_u8(0xD9, 0x77, 0x06),
        dispenser_ready_label: Color::srgb_u8(0xDC, 0xFC, 0xE7),
        dispenser_idle_label: Color::srgb_u8(0xFF, 0xFB, 0xEB),
        plaza_mosaic_accent: Color::srgb_u8(0xF5, 0x9E, 0x0B),
        lantern_warm: Color::srgb_u8(0xFE, 0xF0, 0x8A),
        crystal_vein: Color::srgb_u8(0x67, 0xE8, 0xF9),
        plaza_arch_stone: Color::srgb_u8(0xE7, 0xDF, 0xCB),
        plaza_planter_wood: Color::srgb_u8(0x9A, 0x58, 0x26),
        honey_jar_amber: Color::srgba(245.0 / 255.0, 158.0 / 255.0, 11.0 / 255.0, 0.88),
        hive_column_gold: Color::srgb_u8(0xE0, 0xB0, 0x10),
        hive_column_gold_shade: Color::srgb_u8(0xC8, 0x96, 0x08),
        hive_pad_yellow_rim: Color::srgb_u8(0xF5, 0xD0, 0x18),
        hive_pad_white_center: Color::srgb_u8(0xF8, 0xFA, 0xFC),
    },
    flowers: FlowersTheme {
        shadow: Color::srgba(20.0 / 255.0, 48.0 / 255.0, 16.0 / 255.0, 0.18),
        palettes: FlowerPalettes {
            white: FlowerPalette {
                petal: Color::srgb_u8(0xFF, 0xFF, 0xFF),
                highlight: Color::srgb_u8(0xFF, 0xFF, 0xFF),
                shade: Color::srgb_u8(0xDB, 0xEA, 0xFE),
                core: Color::srgb_u8(0xFA, 0xCC, 0x15),
                core_shine: Color::srgb_u8(0xFE, 0xF0, 0x8A),
            },
            blue: FlowerPalette {
                petal: Color::srgb_u8(0x38, 0xBD, 0xF8),
                highlight: Color::srgb_u8(0x93, 0xC5, 0xFD),
                shade: Color::srgb_u8(0x25, 0x63, 0xEB),
                core: Color::srgb_u8(0xFE, 0xF0, 0x8A),
                core_shine: Color::srgb_u8(0xFF, 0xFF, 0xFF),
            },
            red: FlowerPalette {
                petal: Color::srgb_u8(0xFB, 0x71, 0x85),
                highlight: Color::srgb_u8(0xFD, 0xA4, 0xAF),
                shade: Color::srgb_u8(0xE1, 0x1D, 0x48),
                core: Color::srgb_u8(0xFE, 0xF0, 0x8A),
                core_shine: Color::srgb_u8(0xFF, 0xFF, 0xFF),
            },
            golden: FlowerPalette {
                petal: Color::srgb_u8(0xFD, 0xE0, 0x47),
                highlight: Color::srgb_u8(0xFE, 0xF9, 0xC3),
                shade: Color::srgb_u8(0xF5, 0x9E, 0x0B),
                core: Color::srgb_u8(0xEA, 0x58, 0x0C),
                core_shine: Color::srgb_u8(0xFD, 0xBA, 0x74),
            },
        },
        wilted_palette: FlowerPalette {
            petal: Color::srgb_u8(0xCB, 0xD5, 0xE1),
            highlight: Color::srgb_u8(0xE2, 0xE8, 0xF0),
            shade: Color::srgb_u8(0x94, 0xA3, 0xB8),
            core: Color::srgb_u8(0xA8, 0xA2, 0x9E),
            core_shine: Color::srgb_u8(0xD6, 0xD3, 0xD1),
        },
        special_cores: FlowerSpecialCores {
            rich: Color::srgb_u8(0x22, 0xC5, 0x5E),
            sunflower: Color::srgb_u8(0x78, 0x35, 0x0F),
            pumpkin: Color::srgb_u8(0xF9, 0x73, 0x16),
            pineapple: Color::srgb_u8(0xFA, 0xCC, 0x15),
            cactus: Color::srgb_u8(0xEC, 0x48, 0x99),
            coconut: Color::srgb_u8(0xFE, 0xF3, 0xC7),
            pepper: Color::srgb_u8(0xDC, 0x26, 0x26),
            mushroom_dot_on_white: Color::srgb_u8(0xFA, 0xCC, 0x15),
            mushroom_dot_default: Color::srgb_u8(0xFF, 0xFF, 0xFF),
        },
        sparkles: FlowerSparkles {
            golden: Color::srgb_u8(0xFE, 0xF9, 0xC3),
            rich: Color::srgb_u8(0x6E, 0xE7, 0xB7),
        },
    },
    characters: CharactersTheme {
        shadow: Color::srgba(22.0 / 255.0, 48.0 / 255.0, 18.0 / 255.0, 0.22),
        player_shadow: Color::srgba(22.0 / 255.0, 48.0 / 255.0, 18.0 / 255.0, 0.28),
        player_tunic: Color::srgb_u8(0xFF, 0xFB, 0xEB),
        player_tunic_shade: Color::srgb_u8(0xFD, 0xE6, 0x8A),
        player_skin: Color::srgb_u8(0xFD, 0xBA, 0x74),
        player_skin_shade: Color::srgb_u8(0xFB, 0x92, 0x3C),
        player_default_belt: Color::srgb_u8(0x92, 0x40, 0x0E),
        player_hat: Color::srgb_u8(0xF5, 0x9E, 0x0B),
        player_hat_brim: Color::srgb_u8(0xFB, 0xBF, 0x24),
        player_eye: Color::srgb_u8(0x1E, 0x29, 0x3B),
        backpack_window_bg: Color::srgb_u8(0x45, 0x1A, 0x03),
        backpack_gloss: Color::srgba(1.0, 1.0, 1.0, 0.28),
        magnet_tips: Color::srgb_u8(0xF1, 0xF5, 0xF9),
        vacuum_nozzle: Color::srgb_u8(0xF3, 0xE8, 0xFF),
        bear_pedestal_near: Color::srgb_u8(0xFA, 0xCC, 0x15),
        bear_pedestal_idle: Color::srgb_u8(0xD6, 0xD3, 0xD1),
        bear_pedestal_near_glow: Color::srgba(253.0 / 255.0, 224.0 / 255.0, 71.0 / 255.0, 0.42),
        bear_panda_patch: Color::srgb_u8(0x1E, 0x29, 0x3B),
        bear_panda_eye: Color::srgb_u8(0xFF, 0xFF, 0xFF),
        bear_badge_complete: Color::srgb_u8(0x22, 0xC5, 0x5E),
        bear_badge_active: Color::srgb_u8(0xFA, 0xCC, 0x15),
        bear_badge_text: Color::srgb_u8(0xFF, 0xFF, 0xFF),
        bear_name_stroke: Color::srgba(45.0 / 255.0, 26.0 / 255.0, 11.0 / 255.0, 0.9),
        bear_name_near: Color::srgb_u8(0xFE, 0xF0, 0x8A),
        bear_name_idle: Color::srgb_u8(0xFF, 0xFF, 0xFF),
        mob_hit_flash: Color::srgb_u8(0xFF, 0xFF, 0xFF),
        mob_ladybug_spot: Color::srgb_u8(0x1E, 0x29, 0x3B),
        mob_rhino_horn: Color::srgb_u8(0xFF, 0xFF, 0xFF),
        mob_scorpion_stinger: Color::srgb_u8(0xFD, 0xE0, 0x47),
        mob_ant_mandible: Color::srgb_u8(0xF9, 0x73, 0x16),
        mob_cave_crystal: Color::srgb_u8(0x38, 0xBD, 0xF8),
        mob_crab_claw: Color::srgb_u8(0xFB, 0x92, 0x3C),
        mob_eye_dark: Color::srgb_u8(0xF4, 0x3F, 0x5E),
        mob_eye_light: Color::srgb_u8(0xFE, 0xF0, 0x8A),
        mob_hp_bg: Color::srgba(20.0 / 255.0, 11.0 / 255.0, 6.0 / 255.0, 0.94),
        mob_hp_fill: Color::srgb_u8(0xEF, 0x44, 0x44),
        player_hp_fill: Color::srgb_u8(0x22, 0xC5, 0x5E),
        sprout_hp_fill: Color::srgb_u8(0x3B, 0xE8, 0x62),
        boss_lair_bg: Color::srgba(41.0 / 255.0, 37.0 / 255.0, 36.0 / 255.0, 0.25),
        boss_phase2_ring: Color::srgba(244.0 / 255.0, 63.0 / 255.0, 94.0 / 255.0, 0.72),
        tunnel_arch: Color::srgb_u8(0x57, 0x53, 0x4E),
        tunnel_arch_inner: Color::srgb_u8(0x29, 0x25, 0x24),
        boss_hit_flash: Color::srgb_u8(0xFF, 0xFF, 0xFF),
        king_beetle_gold: Color::srgb_u8(0xFA, 0xCC, 0x15),
        king_beetle_stripe: Color::srgb_u8(0x93, 0xC5, 0xFD),
        tunnel_bear_snout: Color::srgb_u8(0xD6, 0xD3, 0xD1),
        tunnel_bear_eyes: Color::srgb_u8(0xFB, 0x92, 0x3C),
        snail_shell: Color::srgb_u8(0x22, 0xC5, 0x5E),
        snail_shell_spiral: Color::srgb_u8(0xA3, 0xE6, 0x35),
        chick_beak: Color::srgb_u8(0xF9, 0x73, 0x16),
        coconut_shell: Color::srgb_u8(0x78, 0x35, 0x0F),
        coconut_meat: Color::srgb_u8(0xFF, 0xFB, 0xEB),
        mondo_crown: Color::srgb_u8(0xFD, 0xE0, 0x47),
        bee_gifted_aura_stroke: Color::srgba(253.0 / 255.0, 224.0 / 255.0, 71.0 / 255.0, 0.85),
        bee_gifted_aura_fill: Color::srgba(253.0 / 255.0, 224.0 / 255.0, 71.0 / 255.0, 0.2),
        bee_royal_aura: Color::srgba(34.0 / 255.0, 211.0 / 255.0, 238.0 / 255.0, 0.28),
        bee_cool_sunglasses: Color::srgb_u8(0x0F, 0x17, 0x2A),
        bee_cool_lens: Color::srgb_u8(0x38, 0xBD, 0xF8),
        bee_spicy_eyes: Color::srgb_u8(0xFE, 0xF0, 0x8A),
        bee_bomber_helmet: Color::srgb_u8(0xFB, 0x92, 0x3C),
        bee_rascal_helmet: Color::srgb_u8(0xFB, 0x71, 0x85),
        bee_shocked_horn: Color::srgb_u8(0x7D, 0xD3, 0xFC),
        bee_mythic_crown: Color::srgb_u8(0xE8, 0x79, 0xF9),
        bee_royal_crown: Color::srgb_u8(0xFA, 0xCC, 0x15),
        bee_bubble_tint: Color::srgba(125.0 / 255.0, 211.0 / 255.0, 252.0 / 255.0, 0.65),
        outline_color: Color::srgb_u8(0x1E, 0x12, 0x0A),
        cheek_blush: Color::srgba(244.0 / 255.0, 114.0 / 255.0, 182.0 / 255.0, 0.78),
        eye_glint: Color::srgb_u8(0xFF, 0xFB, 0xEB),
        bee_gifted_star: Color::srgb_u8(0xFE, 0xF0, 0x8A),
        metal_trim: Color::srgb_u8(0x94, 0xA3, 0xB8),
        brass_trim: Color::srgb_u8(0xF5, 0x9E, 0x0B),
        copper_coil: Color::srgb_u8(0xEA, 0x58, 0x0C),
        leather_dark: Color::srgb_u8(0x5B, 0x2C, 0x10),
        leather_light: Color::srgb_u8(0x9A, 0x58, 0x26),
        crystal_cyan: Color::srgb_u8(0x67, 0xE8, 0xF9),
        candy_mint: Color::srgb_u8(0x6E, 0xE7, 0xB7),
        hive_lantern_glow: Color::srgb_u8(0xFE, 0xF0, 0x8A),
    },
    effects: EffectsTheme {
        token_shadow: Color::srgba(22.0 / 255.0, 48.0 / 255.0, 18.0 / 255.0, 0.24),
        token_bg: Color::srgb_u8(0xFF, 0xFB, 0xEB),
        token_inner_bg: Color::srgb_u8(0x1E, 0x1B, 0x4B),
        token_label_stroke: Color::srgba(45.0 / 255.0, 26.0 / 255.0, 11.0 / 255.0, 0.9),
        token_label: Color::srgb_u8(0xFF, 0xFF, 0xFF),
        pollen_mark_aura: Color::srgb_u8(0xFD, 0xE0, 0x47),
        honey_mark_aura: Color::srgba(245.0 / 255.0, 158.0 / 255.0, 11.0 / 255.0, 0.85),
        tool_zone_full_stroke: Color::srgba(239.0 / 255.0, 68.0 / 255.0, 68.0 / 255.0, 0.55),
        tool_zone_full_fill: Color::srgba(239.0 / 255.0, 68.0 / 255.0, 68.0 / 255.0, 0.12),
        tool_zone_ok_stroke: Color::srgba(1.0, 1.0, 1.0, 0.55),
        tool_zone_ok_fill: Color::srgba(253.0 / 255.0, 224.0 / 255.0, 71.0 / 255.0, 0.16),
        lightning_stroke: Color::srgb_u8(0xBA, 0xE6, 0xFD),
        electric_flash_rgb: (186, 230, 253),
        butterfly_colors: [
            Color::srgb_u8(0xFD, 0xE0, 0x47),
            Color::srgb_u8(0xF9, 0xA8, 0xD4),
            Color::srgb_u8(0x93, 0xC5, 0xFD),
            Color::srgb_u8(0xFD, 0xBA, 0x74),
        ],
        float_stroke: Color::srgba(36.0 / 255.0, 20.0 / 255.0, 8.0 / 255.0, 0.92),
        crit_font_px: 20.0,
        routine_font_px: 15.0,
        telegraph_fill: Color::srgba(239.0 / 255.0, 68.0 / 255.0, 68.0 / 255.0, 0.22),
        telegraph_ring: Color::srgba(239.0 / 255.0, 68.0 / 255.0, 68.0 / 255.0, 0.85),
        telegraph_wind_fill: Color::srgba(56.0 / 255.0, 189.0 / 255.0, 248.0 / 255.0, 0.22),
        telegraph_wind_ring: Color::srgba(56.0 / 255.0, 189.0 / 255.0, 248.0 / 255.0, 0.85),
        honeystorm_tint: Color::srgba(250.0 / 255.0, 204.0 / 255.0, 21.0 / 255.0, 0.09),
        honeystorm_streak: Color::srgba(253.0 / 255.0, 224.0 / 255.0, 71.0 / 255.0, 0.55),
        honey_drop_core: Color::srgb_u8(0xF5, 0x9E, 0x0B),
        honey_drop_shine: Color::srgb_u8(0xFE, 0xF0, 0x8A),
        stick_bug_body: Color::srgb_u8(0x65, 0xA3, 0x0D),
        stick_bug_highlight: Color::srgb_u8(0xBE, 0xF2, 0x64),
        stick_bug_eye: Color::srgb_u8(0xFE, 0xF0, 0x8A),
        stick_totem_wood: Color::srgb_u8(0xA1, 0x62, 0x07),
        stick_totem_glow: Color::srgb_u8(0x84, 0xCC, 0x16),
        meteor_shadow: Color::srgba(139.0 / 255.0, 92.0 / 255.0, 246.0 / 255.0, 0.22),
        meteor_core: Color::srgb_u8(0xC0, 0x84, 0xFC),
        meteor_glow: Color::srgb_u8(0xF5, 0xD0, 0xFE),
        meteor_ring: Color::srgba(192.0 / 255.0, 132.0 / 255.0, 252.0 / 255.0, 0.85),
        gumdrop_palette: [
            Color::srgb_u8(0xF4, 0x72, 0xB6),
            Color::srgb_u8(0x4A, 0xDE, 0x80),
            Color::srgb_u8(0x38, 0xBD, 0xF8),
            Color::srgb_u8(0xFA, 0xCC, 0x15),
            Color::srgb_u8(0xC0, 0x84, 0xFC),
        ],
        pollen_sparkle_count: 4,
        pollen_sparkle_speed: 95.0,
        pollen_sparkle_life: 0.36,
        token_rim_highlight: Color::srgb_u8(0xFE, 0xF9, 0xC3),
        butterfly_spot: Color::srgb_u8(0xFF, 0xFB, 0xEB),
        sprout_crystal_tip: Color::srgb_u8(0xA7, 0xF3, 0xD0),
    },
    atmosphere: AtmosphereTheme {
        sky_zenith: Color::srgb_u8(0x56, 0xA9, 0xF5),
        sky_horizon: Color::srgb_u8(0xBA, 0xE6, 0xFD),
        sky_cloud: Color::srgb_u8(0xFF, 0xFF, 0xFF),
        sun_color: Color::srgb_u8(0xFF, 0xF7, 0xD6),
        sun_illuminance: 13_500.0,
        ambient_color: Color::srgb_u8(0xFF, 0xF8, 0xEB),
        ambient_brightness: 480.0,
        fog_color: Color::srgb_u8(0xBA, 0xE6, 0xFD),
        fog_start: 920.0,
        fog_end: 3100.0,
        camera_far: 3400.0,
        shadow_max_distance: 110.0,
        shadow_cascades: 2,
        bloom_enabled: true,
        bloom_intensity: 0.10,
        sun_halo_inner: Color::srgba_u8(0xFE, 0xF0, 0x8A, 0x58),
        sun_halo_outer: Color::srgba_u8(0xFD, 0xE0, 0x47, 0x26),
        cloud_bob_amp: 4.5,
        cloud_bob_speed: 0.45,
        station_holo_ring_speed: 2.4,
    },
};

/// Парсит CSS hex (`#RGB`, `#RRGGBB`, `#RRGGBBAA`) или `rgb(...)`/`rgba(...)` в Bevy `Color`.
pub fn parse_theme_color(raw: &str) -> Option<Color> {
    let s = raw.trim();
    if let Some(hex) = s.strip_prefix('#') {
        return match hex.len() {
            3 => {
                let r = u8::from_str_radix(&hex[0..1], 16).ok()? * 17;
                let g = u8::from_str_radix(&hex[1..2], 16).ok()? * 17;
                let b = u8::from_str_radix(&hex[2..3], 16).ok()? * 17;
                Some(Color::srgb_u8(r, g, b))
            }
            6 => {
                let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
                let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
                let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
                Some(Color::srgb_u8(r, g, b))
            }
            8 => {
                let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
                let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
                let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
                let a = u8::from_str_radix(&hex[6..8], 16).ok()?;
                Some(Color::srgba_u8(r, g, b, a))
            }
            _ => None,
        };
    }

    if let Some(inner) = s
        .strip_prefix("rgba(")
        .and_then(|v| v.strip_suffix(')'))
    {
        let mut parts = inner.split(',').map(str::trim);
        let r = parts.next()?.parse::<f32>().ok()?.clamp(0.0, 255.0) / 255.0;
        let g = parts.next()?.parse::<f32>().ok()?.clamp(0.0, 255.0) / 255.0;
        let b = parts.next()?.parse::<f32>().ok()?.clamp(0.0, 255.0) / 255.0;
        let a = parts.next()?.parse::<f32>().ok()?.clamp(0.0, 1.0);
        return Some(Color::srgba(r, g, b, a));
    }

    if let Some(inner) = s
        .strip_prefix("rgb(")
        .and_then(|v| v.strip_suffix(')'))
    {
        let mut parts = inner.split(',').map(str::trim);
        let r = parts.next()?.parse::<f32>().ok()?.clamp(0.0, 255.0) / 255.0;
        let g = parts.next()?.parse::<f32>().ok()?.clamp(0.0, 255.0) / 255.0;
        let b = parts.next()?.parse::<f32>().ok()?.clamp(0.0, 255.0) / 255.0;
        return Some(Color::srgb(r, g, b));
    }

    None
}

pub fn parse_theme_color_or(raw: &str, fallback: Color) -> Color {
    parse_theme_color(raw).unwrap_or(fallback)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn responsive_zoom_matches_ts() {
        assert_eq!(get_responsive_camera_zoom(1280.0), CAMERA_ZOOM);
        assert_eq!(get_responsive_camera_zoom(768.0), CAMERA_ZOOM);
        assert_eq!(get_responsive_camera_zoom(767.0), MOBILE_CAMERA_ZOOM);
    }

    #[test]
    fn parses_hex_and_rgba_colors() {
        assert_eq!(parse_theme_color("#FACC15"), Some(THEME.ui.gold));
        assert_eq!(
            parse_theme_color("#fff"),
            Some(Color::srgb_u8(255, 255, 255))
        );
        let parsed = parse_theme_color("rgba(239, 68, 68, 0.55)").expect("rgba");
        assert_eq!(parsed, THEME.effects.tool_zone_full_stroke);
    }

    #[test]
    fn graphics_settings_defaults_and_cycles_work() {
        let mut g = GraphicsSettings::default();
        assert!(!g.low_preset);
        assert_eq!(g.shadow_quality, ShadowQuality::BlobOnly);
        assert_eq!(g.draw_distance, DrawDistanceTier::Normal);
        assert_eq!(g.particle_density, ParticleDensityTier::High);
        assert_eq!(g.msaa, MsaaTier::Sample2);
        assert!(g.vsync);
        assert_eq!(g.fps_cap, FpsCapTier::Unlimited);
        assert!((g.ui_scale_mult - 1.0).abs() < 1e-5);

        g.apply_preset(true);
        assert_eq!(g.msaa, MsaaTier::Off);
        assert_eq!(g.particle_density, ParticleDensityTier::Low);
        assert_eq!(g.shadow_quality.next(), ShadowQuality::BlobOnly);
        assert_eq!(g.fps_cap.next().target_fps(), Some(30));
    }
}

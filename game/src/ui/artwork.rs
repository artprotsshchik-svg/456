//! Процедурный 2D векторно-пиксельный (SDF) генератор UI-арта высокого разрешения:
//! вырубные глянцевые стикеры (все 22 `StickerId`), восьмиугольные жетоны способностей
//! (все 17 `AbilityKind`), эмблемы значков (`BadgeId`), иконки навигации и текстуры плашек HUD.

use std::collections::HashMap;

use bevy::asset::RenderAssetUsages;
use bevy::image::ImageSampler;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use roymed_core::types::{AbilityKind, BadgeId, ItemId, StickerId};

use crate::theme::parse_theme_color_or;

/// Ключи процедурных 2D-иконок и паттернов интерфейса.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum UiArtIcon {
    NavSwarm,
    NavMap,
    NavIndex,
    NavRanks,
    NavPause,
    NavShop,
    NavBag,
    CheckboxTick,
    GiftedStar,
    RankCrest,
    HoneyBarOverlay,
    PollenBarOverlay,
}

/// Предзагруженный в `Startup` кэш 2D-арта (`Handle<Image>`) для `bevy_ui`.
#[derive(Resource, Default)]
pub struct UiArtworkCache {
    pub stickers: HashMap<StickerId, Handle<Image>>,
    pub abilities: HashMap<AbilityKind, Handle<Image>>,
    pub badges: HashMap<BadgeId, Handle<Image>>,
    pub field_badge_center: Option<Handle<Image>>,
    pub ui_icons: HashMap<UiArtIcon, Handle<Image>>,
    pub items: HashMap<ItemId, Handle<Image>>,
    pub honey_pot: Option<Handle<Image>>,
    pub ticket: Option<Handle<Image>>,
    pub pollen_flower: Option<Handle<Image>>,
}

impl UiArtworkCache {
    #[inline]
    pub fn sticker(&self, id: StickerId) -> Option<Handle<Image>> {
        self.stickers.get(&id).cloned()
    }

    #[inline]
    pub fn ability(&self, kind: AbilityKind) -> Option<Handle<Image>> {
        self.abilities.get(&kind).cloned()
    }

    #[inline]
    pub fn badge(&self, id: BadgeId) -> Option<Handle<Image>> {
        self.badges.get(&id).cloned()
    }

    #[inline]
    pub fn icon(&self, icon: UiArtIcon) -> Option<Handle<Image>> {
        self.ui_icons.get(&icon).cloned()
    }

    #[inline]
    pub fn item(&self, id: ItemId) -> Option<Handle<Image>> {
        self.items.get(&id).cloned()
    }
}

/// Плагин предгенерации и предзагрузки 2D-арта для UI при старте.
pub struct UiArtworkPlugin;

impl Plugin for UiArtworkPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<UiArtworkCache>()
            .add_systems(Startup, setup_ui_artwork_system);
    }
}

const ALL_STICKER_IDS: [StickerId; 22] = [
    StickerId::SimpleSun,
    StickerId::GoldenFlower,
    StickerId::HoneyDrop,
    StickerId::BlueHive,
    StickerId::CrimsonFlame,
    StickerId::CobaltStar,
    StickerId::RubberDuck,
    StickerId::RobotBee,
    StickerId::CogGear,
    StickerId::GlitchCube,
    StickerId::DiamondCrown,
    StickerId::TrafficLight,
    StickerId::TinyHouse,
    StickerId::RainbowCloud,
    StickerId::MythicEggSticker,
    StickerId::LadybugSpot,
    StickerId::RhinoHorn,
    StickerId::SpiderFang,
    StickerId::MantisBlade,
    StickerId::ScorpionTail,
    StickerId::StumpShroom,
    StickerId::CrystalShard,
];

const ALL_ABILITY_KINDS: [AbilityKind; 17] = [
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

const ALL_BADGE_IDS: [BadgeId; 7] = [
    BadgeId::Pollen,
    BadgeId::White,
    BadgeId::Blue,
    BadgeId::Red,
    BadgeId::Honey,
    BadgeId::Battle,
    BadgeId::Hive,
];

const ALL_ITEM_IDS: [ItemId; 36] = [
    ItemId::Strawberry,
    ItemId::Blueberry,
    ItemId::Pineapple,
    ItemId::SunflowerSeed,
    ItemId::Stinger,
    ItemId::Treat,
    ItemId::StarTreat,
    ItemId::BasicEgg,
    ItemId::SilverEgg,
    ItemId::GoldEgg,
    ItemId::DiamondEgg,
    ItemId::MythicEgg,
    ItemId::RoyalJelly,
    ItemId::StarJelly,
    ItemId::MoonCharm,
    ItemId::Gumdrops,
    ItemId::MagicBean,
    ItemId::CloudVial,
    ItemId::TropicalDrink,
    ItemId::MicroConverter,
    ItemId::FieldDice,
    ItemId::SmoothDice,
    ItemId::LoadedDice,
    ItemId::SuperSmoothie,
    ItemId::Oil,
    ItemId::Enzymes,
    ItemId::RedExtract,
    ItemId::BlueExtract,
    ItemId::Glue,
    ItemId::Glitter,
    ItemId::RoboPass,
    ItemId::AntPass,
    ItemId::RedDrive,
    ItemId::BlueDrive,
    ItemId::WhiteDrive,
    ItemId::GlitchedDrive,
];

pub fn item_icon_asset_path(id: ItemId) -> &'static str {
    match id {
        ItemId::Strawberry => "icons/strawberry.png",
        ItemId::Blueberry => "icons/blueberry.png",
        ItemId::Pineapple => "icons/pineapple.png",
        ItemId::SunflowerSeed => "icons/sunflower_seed.png",
        ItemId::Stinger => "icons/stinger.png",
        ItemId::Treat => "icons/treat.png",
        ItemId::StarTreat => "icons/star_treat.png",
        ItemId::BasicEgg => "icons/basic_egg.png",
        ItemId::SilverEgg => "icons/silver_egg.png",
        ItemId::GoldEgg => "icons/gold_egg.png",
        ItemId::DiamondEgg => "icons/diamond_egg.png",
        ItemId::MythicEgg => "icons/mythic_egg.png",
        ItemId::RoyalJelly => "icons/royal_jelly.png",
        ItemId::StarJelly => "icons/star_jelly.png",
        ItemId::MoonCharm => "icons/moon_charm.png",
        ItemId::Gumdrops => "icons/gumdrops.png",
        ItemId::MagicBean => "icons/magic_bean.png",
        ItemId::CloudVial => "icons/cloud_vial.png",
        ItemId::TropicalDrink => "icons/tropical_drink.png",
        ItemId::MicroConverter => "icons/micro_converter.png",
        ItemId::FieldDice => "icons/field_dice.png",
        ItemId::SmoothDice => "icons/smooth_dice.png",
        ItemId::LoadedDice => "icons/loaded_dice.png",
        ItemId::SuperSmoothie => "icons/super_smoothie.png",
        ItemId::Oil => "icons/oil.png",
        ItemId::Enzymes => "icons/enzymes.png",
        ItemId::RedExtract => "icons/red_extract.png",
        ItemId::BlueExtract => "icons/blue_extract.png",
        ItemId::Glue => "icons/glue.png",
        ItemId::Glitter => "icons/glitter.png",
        ItemId::RoboPass => "icons/robo_pass.png",
        ItemId::AntPass => "icons/ant_pass.png",
        ItemId::RedDrive => "icons/red_drive.png",
        ItemId::BlueDrive => "icons/blue_drive.png",
        ItemId::WhiteDrive => "icons/white_drive.png",
        ItemId::GlitchedDrive => "icons/glitched_drive.png",
    }
}

pub fn badge_portrait_asset_path(id: Option<BadgeId>) -> &'static str {
    match id {
        Some(BadgeId::Pollen) => "portraits/badge_pollen.png",
        Some(BadgeId::White) => "portraits/badge_white.png",
        Some(BadgeId::Blue) => "portraits/badge_blue.png",
        Some(BadgeId::Red) => "portraits/badge_red.png",
        Some(BadgeId::Honey) => "portraits/badge_honey.png",
        Some(BadgeId::Battle) => "portraits/badge_battle.png",
        Some(BadgeId::Hive) => "portraits/badge_hive.png",
        None => "portraits/badge_field.png",
    }
}

fn setup_ui_artwork_system(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    asset_server: Option<Res<AssetServer>>,
    catalog_res: Option<Res<crate::app::SimEngineResource>>,
) {
    let mut cache = UiArtworkCache::default();

    for id in ALL_STICKER_IDS {
        let accent = catalog_res
            .as_ref()
            .and_then(|sim| {
                sim.engine
                    .catalog()
                    .stickers
                    .stickers
                    .iter()
                    .find(|s| s.id == id)
                    .map(|s| parse_theme_color_or(&s.accent_color, Color::srgb_u8(0xFA, 0xCC, 0x15)))
            })
            .unwrap_or_else(|| default_sticker_accent(id));
        let img = build_sticker_image(id, accent);
        cache.stickers.insert(id, images.add(img));
    }

    for kind in ALL_ABILITY_KINDS {
        let img = build_ability_image(kind);
        cache.abilities.insert(kind, images.add(img));
    }

    if let Some(server) = asset_server.as_deref() {
        for id in ALL_ITEM_IDS {
            cache.items.insert(id, server.load(item_icon_asset_path(id)));
        }
        cache.honey_pot = Some(server.load("icons/honey_pot.png"));
        cache.ticket = Some(server.load("icons/ticket.png"));
        cache.pollen_flower = Some(server.load("icons/pollen_flower.png"));

        for id in ALL_BADGE_IDS {
            cache
                .badges
                .insert(id, server.load(badge_portrait_asset_path(Some(id))));
        }
        cache.field_badge_center = Some(server.load(badge_portrait_asset_path(None)));
    } else {
        for id in ALL_BADGE_IDS {
            let img = build_badge_emblem_image(Some(id));
            cache.badges.insert(id, images.add(img));
        }
        cache.field_badge_center = Some(images.add(build_badge_emblem_image(None)));
    }

    for icon in [
        UiArtIcon::NavSwarm,
        UiArtIcon::NavMap,
        UiArtIcon::NavIndex,
        UiArtIcon::NavRanks,
        UiArtIcon::NavPause,
        UiArtIcon::NavShop,
        UiArtIcon::NavBag,
        UiArtIcon::CheckboxTick,
        UiArtIcon::GiftedStar,
        UiArtIcon::RankCrest,
        UiArtIcon::HoneyBarOverlay,
        UiArtIcon::PollenBarOverlay,
    ] {
        cache.ui_icons.insert(icon, images.add(build_ui_icon_image(icon)));
    }

    commands.insert_resource(cache);
}

#[inline]
fn color_to_rgba(c: Color) -> [u8; 4] {
    let s = Srgba::from(c);
    [
        (s.red.clamp(0.0, 1.0) * 255.0).round() as u8,
        (s.green.clamp(0.0, 1.0) * 255.0).round() as u8,
        (s.blue.clamp(0.0, 1.0) * 255.0).round() as u8,
        (s.alpha.clamp(0.0, 1.0) * 255.0).round() as u8,
    ]
}

#[inline]
fn darken_rgba(c: [u8; 4], factor: f32) -> [u8; 4] {
    [
        ((c[0] as f32) * factor).round().clamp(0.0, 255.0) as u8,
        ((c[1] as f32) * factor).round().clamp(0.0, 255.0) as u8,
        ((c[2] as f32) * factor).round().clamp(0.0, 255.0) as u8,
        c[3],
    ]
}

#[inline]
fn lighten_rgba(c: [u8; 4], t: f32) -> [u8; 4] {
    let u = t.clamp(0.0, 1.0);
    [
        ((c[0] as f32) + (255.0 - c[0] as f32) * u).round() as u8,
        ((c[1] as f32) + (255.0 - c[1] as f32) * u).round() as u8,
        ((c[2] as f32) + (255.0 - c[2] as f32) * u).round() as u8,
        c[3],
    ]
}

/// Простой 2D SDF-холст с анти-алиасингом по краям (coverage alpha-over композитинг).
struct Canvas2D {
    w: usize,
    h: usize,
    buf: Vec<u8>,
}

impl Canvas2D {
    fn new(w: usize, h: usize) -> Self {
        Self {
            w,
            h,
            buf: vec![0u8; w * h * 4],
        }
    }

    #[inline]
    fn blend_px(&mut self, x: i32, y: i32, col: [u8; 4], cov: f32) {
        if x < 0 || y < 0 || (x as usize) >= self.w || (y as usize) >= self.h {
            return;
        }
        let src_a = cov.clamp(0.0, 1.0) * (col[3] as f32 / 255.0);
        if src_a <= 0.002 {
            return;
        }
        let idx = ((y as usize) * self.w + (x as usize)) * 4;
        let dst_a = self.buf[idx + 3] as f32 / 255.0;
        let out_a = src_a + dst_a * (1.0 - src_a);
        if out_a <= 0.001 {
            return;
        }
        for c in 0..3 {
            let sr = col[c] as f32;
            let dr = self.buf[idx + c] as f32;
            let premul = sr * src_a + dr * dst_a * (1.0 - src_a);
            self.buf[idx + c] = (premul / out_a).round().clamp(0.0, 255.0) as u8;
        }
        self.buf[idx + 3] = (out_a * 255.0).round().clamp(0.0, 255.0) as u8;
    }

    fn circle(&mut self, cx: f32, cy: f32, r: f32, col: [u8; 4]) {
        let x0 = (cx - r - 1.5).floor() as i32;
        let x1 = (cx + r + 1.5).ceil() as i32;
        let y0 = (cy - r - 1.5).floor() as i32;
        let y1 = (cy + r + 1.5).ceil() as i32;
        for y in y0..=y1 {
            for x in x0..=x1 {
                let d = ((x as f32 + 0.5 - cx).powi(2) + (y as f32 + 0.5 - cy).powi(2)).sqrt();
                let cov = (r - d + 0.5).clamp(0.0, 1.0);
                if cov > 0.0 {
                    self.blend_px(x, y, col, cov);
                }
            }
        }
    }

    fn ring(&mut self, cx: f32, cy: f32, r_mid: f32, half_thick: f32, col: [u8; 4]) {
        let bound = r_mid + half_thick + 2.0;
        let x0 = (cx - bound).floor() as i32;
        let x1 = (cx + bound).ceil() as i32;
        let y0 = (cy - bound).floor() as i32;
        let y1 = (cy + bound).ceil() as i32;
        for y in y0..=y1 {
            for x in x0..=x1 {
                let d = ((x as f32 + 0.5 - cx).powi(2) + (y as f32 + 0.5 - cy).powi(2)).sqrt();
                let dist = (d - r_mid).abs();
                let cov = (half_thick - dist + 0.5).clamp(0.0, 1.0);
                if cov > 0.0 {
                    self.blend_px(x, y, col, cov);
                }
            }
        }
    }

    fn ellipse(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, angle: f32, col: [u8; 4]) {
        let (sa, ca) = angle.sin_cos();
        let bound = rx.max(ry) + 2.0;
        let x0 = (cx - bound).floor() as i32;
        let x1 = (cx + bound).ceil() as i32;
        let y0 = (cy - bound).floor() as i32;
        let y1 = (cy + bound).ceil() as i32;
        let inv_rx = 1.0 / rx.max(0.25);
        let inv_ry = 1.0 / ry.max(0.25);
        let min_r = rx.min(ry);
        for y in y0..=y1 {
            for x in x0..=x1 {
                let dx = x as f32 + 0.5 - cx;
                let dy = y as f32 + 0.5 - cy;
                let lx = dx * ca + dy * sa;
                let ly = -dx * sa + dy * ca;
                let k = ((lx * inv_rx).powi(2) + (ly * inv_ry).powi(2)).sqrt();
                let cov = ((1.0 - k) * min_r + 0.5).clamp(0.0, 1.0);
                if cov > 0.0 {
                    self.blend_px(x, y, col, cov);
                }
            }
        }
    }

    fn capsule(&mut self, ax: f32, ay: f32, bx: f32, by: f32, r: f32, col: [u8; 4]) {
        let x0 = (ax.min(bx) - r - 1.5).floor() as i32;
        let x1 = (ax.max(bx) + r + 1.5).ceil() as i32;
        let y0 = (ay.min(by) - r - 1.5).floor() as i32;
        let y1 = (ay.max(by) + r + 1.5).ceil() as i32;
        let vx = bx - ax;
        let vy = by - ay;
        let len2 = (vx * vx + vy * vy).max(1e-5);
        for y in y0..=y1 {
            for x in x0..=x1 {
                let px = x as f32 + 0.5 - ax;
                let py = y as f32 + 0.5 - ay;
                let t = ((px * vx + py * vy) / len2).clamp(0.0, 1.0);
                let dx = px - vx * t;
                let dy = py - vy * t;
                let d = (dx * dx + dy * dy).sqrt();
                let cov = (r - d + 0.5).clamp(0.0, 1.0);
                if cov > 0.0 {
                    self.blend_px(x, y, col, cov);
                }
            }
        }
    }

    fn round_rect(&mut self, cx: f32, cy: f32, hx: f32, hy: f32, r: f32, col: [u8; 4]) {
        let rr = r.min(hx).min(hy).max(0.0);
        let x0 = (cx - hx - 2.0).floor() as i32;
        let x1 = (cx + hx + 2.0).ceil() as i32;
        let y0 = (cy - hy - 2.0).floor() as i32;
        let y1 = (cy + hy + 2.0).ceil() as i32;
        let ix = hx - rr;
        let iy = hy - rr;
        for y in y0..=y1 {
            for x in x0..=x1 {
                let qx = (x as f32 + 0.5 - cx).abs() - ix;
                let qy = (y as f32 + 0.5 - cy).abs() - iy;
                let outside = (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt();
                let inside = qx.max(qy).min(0.0);
                let sdf = outside + inside - rr;
                let cov = (-sdf + 0.5).clamp(0.0, 1.0);
                if cov > 0.0 {
                    self.blend_px(x, y, col, cov);
                }
            }
        }
    }

    fn polygon(&mut self, pts: &[(f32, f32)], col: [u8; 4]) {
        if pts.len() < 3 {
            return;
        }
        let mut min_x = f32::MAX;
        let mut max_x = f32::MIN;
        let mut min_y = f32::MAX;
        let mut max_y = f32::MIN;
        for &(px, py) in pts {
            min_x = min_x.min(px);
            max_x = max_x.max(px);
            min_y = min_y.min(py);
            max_y = max_y.max(py);
        }
        let x0 = (min_x - 2.0).floor() as i32;
        let x1 = (max_x + 2.0).ceil() as i32;
        let y0 = (min_y - 2.0).floor() as i32;
        let y1 = (max_y + 2.0).ceil() as i32;
        for y in y0..=y1 {
            for x in x0..=x1 {
                let px = x as f32 + 0.5;
                let py = y as f32 + 0.5;
                let mut inside = false;
                let mut min_d2 = f32::MAX;
                let mut j = pts.len() - 1;
                for i in 0..pts.len() {
                    let (ax, ay) = pts[i];
                    let (bx, by) = pts[j];
                    if ((ay > py) != (by > py))
                        && (px < (bx - ax) * (py - ay) / (by - ay + 1e-6) + ax)
                    {
                        inside = !inside;
                    }
                    let ex = bx - ax;
                    let ey = by - ay;
                    let len2 = (ex * ex + ey * ey).max(1e-6);
                    let t = (((px - ax) * ex + (py - ay) * ey) / len2).clamp(0.0, 1.0);
                    let dx = px - (ax + ex * t);
                    let dy = py - (ay + ey * t);
                    min_d2 = min_d2.min(dx * dx + dy * dy);
                    j = i;
                }
                let dist = min_d2.sqrt();
                let sdf = if inside { -dist } else { dist };
                let cov = (-sdf + 0.5).clamp(0.0, 1.0);
                if cov > 0.0 {
                    self.blend_px(x, y, col, cov);
                }
            }
        }
    }

    fn star(&mut self, cx: f32, cy: f32, points: usize, r_out: f32, r_in: f32, rot: f32, col: [u8; 4]) {
        let total = points.max(3) * 2;
        let mut pts = Vec::with_capacity(total);
        for i in 0..total {
            let a = rot + (i as f32) * std::f32::consts::TAU / (total as f32);
            let r = if i % 2 == 0 { r_out } else { r_in };
            pts.push((cx + a.cos() * r, cy + a.sin() * r));
        }
        self.polygon(&pts, col);
    }

    fn regular_poly(&mut self, cx: f32, cy: f32, sides: usize, r: f32, rot: f32, col: [u8; 4]) {
        let n = sides.max(3);
        let mut pts = Vec::with_capacity(n);
        for i in 0..n {
            let a = rot + (i as f32) * std::f32::consts::TAU / (n as f32);
            pts.push((cx + a.cos() * r, cy + a.sin() * r));
        }
        self.polygon(&pts, col);
    }

    fn into_image(self) -> Image {
        let mut img = Image::new(
            Extent3d {
                width: self.w as u32,
                height: self.h as u32,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            self.buf,
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::default(),
        );
        img.sampler = ImageSampler::linear();
        img
    }
}

fn default_sticker_accent(id: StickerId) -> Color {
    match id {
        StickerId::SimpleSun => Color::srgb_u8(0xFA, 0xCC, 0x15),
        StickerId::GoldenFlower => Color::srgb_u8(0xFB, 0xBF, 0x24),
        StickerId::HoneyDrop => Color::srgb_u8(0xF5, 0x9E, 0x0B),
        StickerId::BlueHive => Color::srgb_u8(0x3B, 0x82, 0xF6),
        StickerId::CrimsonFlame => Color::srgb_u8(0xEF, 0x44, 0x44),
        StickerId::CobaltStar => Color::srgb_u8(0x60, 0xA5, 0xFA),
        StickerId::RubberDuck => Color::srgb_u8(0xFD, 0xE0, 0x47),
        StickerId::RobotBee => Color::srgb_u8(0x94, 0xA3, 0xB8),
        StickerId::CogGear => Color::srgb_u8(0x38, 0xBD, 0xF8),
        StickerId::GlitchCube => Color::srgb_u8(0x22, 0xD3, 0xEE),
        StickerId::DiamondCrown => Color::srgb_u8(0x67, 0xE8, 0xF9),
        StickerId::TrafficLight => Color::srgb_u8(0x4A, 0xDE, 0x80),
        StickerId::TinyHouse => Color::srgb_u8(0xFB, 0x92, 0x3C),
        StickerId::RainbowCloud => Color::srgb_u8(0xF4, 0x72, 0xB6),
        StickerId::MythicEggSticker => Color::srgb_u8(0xC0, 0x84, 0xFC),
        StickerId::LadybugSpot => Color::srgb_u8(0xF4, 0x3F, 0x5E),
        StickerId::RhinoHorn => Color::srgb_u8(0x63, 0x66, 0xF1),
        StickerId::SpiderFang => Color::srgb_u8(0xA8, 0x55, 0xF7),
        StickerId::MantisBlade => Color::srgb_u8(0x22, 0xC5, 0x5E),
        StickerId::ScorpionTail => Color::srgb_u8(0x8B, 0x5C, 0xF6),
        StickerId::StumpShroom => Color::srgb_u8(0xFB, 0x71, 0x85),
        StickerId::CrystalShard => Color::srgb_u8(0x38, 0xBD, 0xF8),
    }
}

/// Генерирует 96x96 вырубной глянцевый коллекционный стикер для каждого из 22 `StickerId`.
fn build_sticker_image(id: StickerId, accent: Color) -> Image {
    let mut c = Canvas2D::new(96, 96);
    let ac = color_to_rgba(accent);
    let ink = [0x14, 0x1B, 0x29, 255];
    let white = [0xFA, 0xFC, 0xFF, 255];
    let paper_bg = [
        ((0x13 as f32) * 0.72 + (ac[0] as f32) * 0.28).round() as u8,
        ((0x1B as f32) * 0.72 + (ac[1] as f32) * 0.28).round() as u8,
        ((0x2C as f32) * 0.72 + (ac[2] as f32) * 0.28).round() as u8,
        255,
    ];

    // Мягкая тень под вырубной наклейкой
    c.round_rect(49.5, 51.0, 39.0, 39.0, 14.0, [0x06, 0x09, 0x12, 130]);
    // Белая виниловая вырубная рамка стикера
    c.round_rect(48.0, 48.0, 39.0, 39.0, 14.0, white);
    // Внутренняя цветная основа
    c.round_rect(48.0, 48.0, 34.0, 34.0, 10.5, paper_bg);
    // Тонкий внутренний градиентный круг подсветки
    c.circle(48.0, 46.0, 26.0, [ac[0], ac[1], ac[2], 38]);

    let cx = 48.0;
    let cy = 49.0;
    match id {
        StickerId::SimpleSun => {
            c.star(cx, cy, 12, 27.0, 17.5, 0.0, [0xF5, 0x9E, 0x0B, 255]);
            c.circle(cx, cy, 16.5, [0xFE, 0xF0, 0x8A, 255]);
            c.circle(cx, cy, 13.5, [0xFA, 0xCC, 0x15, 255]);
            c.circle(cx - 5.0, cy - 2.0, 2.2, ink);
            c.circle(cx + 5.0, cy - 2.0, 2.2, ink);
            c.capsule(cx - 4.0, cy + 4.5, cx + 4.0, cy + 4.5, 1.5, ink);
        }
        StickerId::GoldenFlower => {
            for i in 0..8usize {
                let a = (i as f32) * std::f32::consts::TAU / 8.0;
                c.ellipse(cx + a.cos() * 14.5, cy + a.sin() * 14.5, 11.0, 6.2, a, darken_rgba(ac, 0.72));
                c.ellipse(cx + a.cos() * 14.0, cy + a.sin() * 14.0, 9.5, 4.8, a, [0xFE, 0xF0, 0x8A, 255]);
            }
            c.circle(cx, cy, 9.5, [0x78, 0x35, 0x0F, 255]);
            c.circle(cx, cy, 7.2, [0xD9, 0x77, 0x06, 255]);
            c.circle(cx - 2.5, cy - 2.5, 2.2, white);
        }
        StickerId::HoneyDrop => {
            let pts = [(cx, cy - 25.0), (cx + 16.0, cy - 1.0), (cx, cy + 16.0), (cx - 16.0, cy - 1.0)];
            c.polygon(&pts, [0xD9, 0x77, 0x06, 255]);
            c.circle(cx, cy + 7.5, 16.5, [0xD9, 0x77, 0x06, 255]);
            c.circle(cx, cy + 7.5, 13.5, [0xFB, 0xBF, 0x24, 255]);
            c.capsule(cx, cy - 19.0, cx, cy + 4.0, 6.0, [0xFB, 0xBF, 0x24, 255]);
            c.ellipse(cx - 5.5, cy + 4.0, 3.2, 6.8, -0.35, [0xFE, 0xF9, 0xC3, 255]);
        }
        StickerId::BlueHive => {
            let hex = [(0.0, -10.5), (9.0, -5.2), (9.0, 5.2), (0.0, 10.5), (-9.0, 5.2), (-9.0, -5.2)];
            for &(ox, oy) in &[(-9.5, -9.0), (9.5, -9.0), (0.0, 6.5), (-9.5, 15.0), (9.5, 15.0)] {
                let p: Vec<(f32, f32)> = hex.iter().map(|&(x, y)| (cx + ox + x, cy + oy + y)).collect();
                c.polygon(&p, [0x1D, 0x4E, 0xD8, 255]);
                let p_in: Vec<(f32, f32)> = hex
                    .iter()
                    .map(|&(x, y)| (cx + ox + x * 0.74, cy + oy + y * 0.74))
                    .collect();
                c.polygon(&p_in, [0x60, 0xA5, 0xFA, 255]);
            }
        }
        StickerId::CrimsonFlame => {
            let outer = [
                (cx, cy - 26.0),
                (cx + 17.0, cy - 4.0),
                (cx + 15.0, cy + 16.0),
                (cx, cy + 24.0),
                (cx - 15.0, cy + 16.0),
                (cx - 17.0, cy - 4.0),
            ];
            c.polygon(&outer, [0xDC, 0x26, 0x26, 255]);
            c.circle(cx, cy + 8.0, 14.5, [0xEF, 0x44, 0x44, 255]);
            c.ellipse(cx, cy + 6.0, 8.5, 13.5, 0.0, [0xFB, 0x92, 0x3C, 255]);
            c.ellipse(cx, cy + 10.0, 4.8, 7.5, 0.0, [0xFE, 0xF0, 0x8A, 255]);
        }
        StickerId::CobaltStar => {
            c.star(cx, cy, 5, 27.0, 11.5, -std::f32::consts::FRAC_PI_2, [0x1D, 0x4E, 0xD8, 255]);
            c.star(cx, cy, 5, 22.5, 9.5, -std::f32::consts::FRAC_PI_2, [0x60, 0xA5, 0xFA, 255]);
            c.star(cx, cy, 5, 11.0, 4.6, -std::f32::consts::FRAC_PI_2, [0xDB, 0xEA, 0xFE, 255]);
        }
        StickerId::RubberDuck => {
            // Тело, голова, клюв и крыло уточки
            c.ellipse(cx + 2.0, cy + 9.0, 19.0, 13.0, 0.0, [0xFA, 0xCC, 0x15, 255]);
            c.circle(cx - 7.0, cy - 8.0, 11.5, [0xFE, 0xF0, 0x8A, 255]);
            c.ellipse(cx - 19.0, cy - 6.0, 7.0, 3.8, 0.1, [0xF9, 0x73, 0x16, 255]);
            c.ellipse(cx + 5.0, cy + 9.0, 9.5, 5.5, -0.2, [0xEA, 0xB3, 0x08, 255]);
            c.circle(cx - 10.0, cy - 10.5, 2.4, ink);
            c.circle(cx - 10.7, cy - 11.2, 0.9, white);
        }
        StickerId::RobotBee => {
            c.ellipse(cx - 11.0, cy - 18.0, 8.0, 5.0, -0.5, [0xBF, 0xDB, 0xFE, 220]);
            c.ellipse(cx + 11.0, cy - 18.0, 8.0, 5.0, 0.5, [0xBF, 0xDB, 0xFE, 220]);
            c.round_rect(cx, cy + 2.0, 20.0, 16.0, 6.0, [0x94, 0xA3, 0xB8, 255]);
            c.round_rect(cx, cy + 2.0, 16.0, 12.0, 4.0, [0x1E, 0x29, 0x3B, 255]);
            c.round_rect(cx - 6.0, cy, 4.0, 3.0, 1.5, [0x22, 0xD3, 0xEE, 255]);
            c.round_rect(cx + 6.0, cy, 4.0, 3.0, 1.5, [0x22, 0xD3, 0xEE, 255]);
            c.capsule(cx, cy - 14.0, cx, cy - 23.0, 2.0, [0x64, 0x74, 0x8B, 255]);
            c.circle(cx, cy - 24.0, 3.5, [0xEF, 0x44, 0x44, 255]);
        }
        StickerId::CogGear => {
            c.star(cx, cy, 8, 25.5, 18.0, 0.0, [0x02, 0x84, 0xC7, 255]);
            c.circle(cx, cy, 17.5, [0x38, 0xBD, 0xF8, 255]);
            c.circle(cx, cy, 11.5, [0x0E, 0x74, 0x90, 255]);
            c.circle(cx, cy, 7.0, paper_bg);
        }
        StickerId::GlitchCube => {
            c.round_rect(cx + 4.0, cy - 3.0, 16.0, 16.0, 3.0, [0xEC, 0x48, 0x99, 210]);
            c.round_rect(cx - 4.0, cy + 3.0, 16.0, 16.0, 3.0, [0x22, 0xD3, 0xEE, 210]);
            c.round_rect(cx, cy, 15.0, 15.0, 3.0, ink);
            c.round_rect(cx - 3.0, cy - 4.0, 7.0, 2.5, 1.0, [0x22, 0xD3, 0xEE, 255]);
            c.round_rect(cx + 4.0, cy + 4.0, 7.0, 2.5, 1.0, [0xA8, 0x55, 0xF7, 255]);
        }
        StickerId::DiamondCrown => {
            let crown = [
                (cx - 21.0, cy + 14.0),
                (cx - 23.0, cy - 10.0),
                (cx - 10.0, cy + 2.0),
                (cx, cy - 18.0),
                (cx + 10.0, cy + 2.0),
                (cx + 23.0, cy - 10.0),
                (cx + 21.0, cy + 14.0),
            ];
            c.polygon(&crown, [0x02, 0x84, 0xC7, 255]);
            let inner = [
                (cx - 17.0, cy + 10.0),
                (cx - 19.0, cy - 5.0),
                (cx - 9.0, cy + 4.0),
                (cx, cy - 12.0),
                (cx + 9.0, cy + 4.0),
                (cx + 19.0, cy - 5.0),
                (cx + 17.0, cy + 10.0),
            ];
            c.polygon(&inner, [0x67, 0xE8, 0xF9, 255]);
            c.circle(cx, cy + 3.0, 4.2, [0xEC, 0xFE, 0xFF, 255]);
            c.circle(cx - 11.0, cy + 6.0, 2.6, [0xFA, 0xCC, 0x15, 255]);
            c.circle(cx + 11.0, cy + 6.0, 2.6, [0xFA, 0xCC, 0x15, 255]);
        }
        StickerId::TrafficLight => {
            c.round_rect(cx, cy, 12.5, 25.0, 5.5, [0x1E, 0x29, 0x3B, 255]);
            c.circle(cx, cy - 14.0, 5.2, [0xEF, 0x44, 0x44, 255]);
            c.circle(cx, cy, 5.2, [0xFA, 0xCC, 0x15, 255]);
            c.circle(cx, cy + 14.0, 5.2, [0x22, 0xC5, 0x5E, 255]);
        }
        StickerId::TinyHouse => {
            c.round_rect(cx, cy + 8.0, 17.0, 12.5, 2.5, [0xFE, 0xF3, 0xC7, 255]);
            let roof = [(cx - 23.0, cy - 2.0), (cx, cy - 22.0), (cx + 23.0, cy - 2.0)];
            c.polygon(&roof, [0xEA, 0x58, 0x0C, 255]);
            c.round_rect(cx, cy + 11.5, 5.0, 8.5, 1.5, [0x78, 0x35, 0x0F, 255]);
            c.round_rect(cx - 9.0, cy + 6.5, 3.8, 3.8, 1.0, [0x38, 0xBD, 0xF8, 255]);
            c.round_rect(cx + 9.0, cy + 6.5, 3.8, 3.8, 1.0, [0x38, 0xBD, 0xF8, 255]);
        }
        StickerId::RainbowCloud => {
            let cols = [
                [0xEF, 0x44, 0x44, 255],
                [0xFA, 0xCC, 0x15, 255],
                [0x22, 0xC5, 0x5E, 255],
                [0x3B, 0x82, 0xF6, 255],
            ];
            for (i, &rc) in cols.iter().enumerate() {
                c.ring(cx, cy + 8.0, 22.0 - (i as f32) * 3.5, 1.8, rc);
            }
            c.circle(cx - 11.0, cy + 10.0, 9.0, white);
            c.circle(cx, cy + 6.0, 11.0, white);
            c.circle(cx + 11.0, cy + 10.0, 8.5, white);
            c.round_rect(cx, cy + 13.0, 15.0, 5.5, 4.0, white);
        }
        StickerId::MythicEggSticker => {
            c.ellipse(cx, cy + 2.0, 16.5, 22.0, 0.0, [0x7E, 0x22, 0xCE, 255]);
            c.ellipse(cx, cy + 1.0, 13.8, 19.2, 0.0, [0xC0, 0x84, 0xFC, 255]);
            c.ellipse(cx - 4.5, cy - 6.0, 4.0, 8.0, -0.3, [0xF3, 0xE8, 0xFF, 255]);
            c.star(cx + 2.0, cy + 5.0, 4, 8.0, 3.2, 0.0, [0xFE, 0xF0, 0x8A, 255]);
        }
        StickerId::LadybugSpot => {
            c.circle(cx, cy + 2.0, 20.0, [0xDC, 0x26, 0x26, 255]);
            c.circle(cx, cy - 16.0, 9.0, ink);
            c.capsule(cx, cy - 9.0, cx, cy + 20.0, 1.5, ink);
            for &(sx, sy) in &[(-8.0, -1.0), (8.0, -1.0), (-9.0, 10.0), (9.0, 10.0)] {
                c.circle(cx + sx, cy + sy, 3.6, ink);
            }
        }
        StickerId::RhinoHorn => {
            c.ellipse(cx + 4.0, cy + 6.0, 17.5, 13.5, 0.0, [0x1D, 0x4E, 0xD8, 255]);
            let horn = [(cx - 8.0, cy + 4.0), (cx - 24.0, cy - 16.0), (cx - 4.0, cy - 6.0)];
            c.polygon(&horn, [0xFE, 0xF0, 0x8A, 255]);
            c.circle(cx - 7.0, cy + 3.0, 2.5, white);
        }
        StickerId::SpiderFang => {
            c.circle(cx, cy - 4.0, 12.0, ink);
            for side in [-1.0_f32, 1.0] {
                for row in 0..3 {
                    let y0 = cy - 4.0 + (row as f32) * 5.0;
                    c.capsule(cx + side * 8.0, y0, cx + side * 22.0, y0 - 8.0 + (row as f32) * 7.0, 2.0, ink);
                }
                c.polygon(
                    &[
                        (cx + side * 4.0, cy + 4.0),
                        (cx + side * 9.0, cy + 21.0),
                        (cx + side * 1.5, cy + 10.0),
                    ],
                    white,
                );
            }
            c.circle(cx - 4.0, cy - 4.0, 2.3, [0xEF, 0x44, 0x44, 255]);
            c.circle(cx + 4.0, cy - 4.0, 2.3, [0xEF, 0x44, 0x44, 255]);
        }
        StickerId::MantisBlade => {
            let blade = [
                (cx - 18.0, cy + 18.0),
                (cx - 6.0, cy - 14.0),
                (cx + 21.0, cy - 22.0),
                (cx + 12.0, cy + 6.0),
                (cx - 8.0, cy + 16.0),
            ];
            c.polygon(&blade, [0x15, 0x80, 0x3D, 255]);
            let edge = [
                (cx - 4.0, cy - 11.0),
                (cx + 19.0, cy - 20.0),
                (cx + 10.0, cy + 3.0),
            ];
            c.polygon(&edge, [0x86, 0xEF, 0xAC, 255]);
        }
        StickerId::ScorpionTail => {
            let mut prev = (cx - 12.0, cy + 18.0);
            for (px, py, r) in [
                (cx + 4.0, cy + 14.0, 5.5),
                (cx + 15.0, cy + 2.0, 5.2),
                (cx + 12.0, cy - 13.0, 4.8),
                (cx - 2.0, cy - 19.0, 4.5),
            ] {
                c.capsule(prev.0, prev.1, px, py, r, [0x6D, 0x28, 0xD9, 255]);
                c.circle(px, py, r * 0.72, [0xA7, 0x8B, 0xFA, 255]);
                prev = (px, py);
            }
            c.polygon(
                &[(cx - 2.0, cy - 19.0), (cx - 18.0, cy - 11.0), (cx - 6.0, cy - 14.0)],
                [0xF4, 0x3F, 0x5E, 255],
            );
        }
        StickerId::StumpShroom => {
            c.round_rect(cx, cy + 12.0, 7.5, 11.0, 3.0, [0xFE, 0xF3, 0xC7, 255]);
            c.ellipse(cx, cy - 2.0, 22.0, 14.5, 0.0, [0xE1, 0x1D, 0x48, 255]);
            c.circle(cx - 9.0, cy - 5.0, 4.0, white);
            c.circle(cx + 8.0, cy - 3.0, 3.5, white);
            c.circle(cx, cy - 11.0, 3.0, white);
        }
        StickerId::CrystalShard => {
            let shard = [
                (cx, cy - 25.0),
                (cx + 15.0, cy - 3.0),
                (cx + 9.0, cy + 22.0),
                (cx - 9.0, cy + 22.0),
                (cx - 15.0, cy - 3.0),
            ];
            c.polygon(&shard, [0x02, 0x84, 0xC7, 255]);
            let hi = [(cx, cy - 22.0), (cx + 11.0, cy - 3.0), (cx, cy + 16.0), (cx - 5.0, cy - 3.0)];
            c.polygon(&hi, [0x7D, 0xD3, 0xFC, 255]);
        }
    }

    // Загнутый уголок виниловой наклейки (правый верхний угол)
    c.polygon(&[(68.0, 11.0), (85.0, 28.0), (68.0, 28.0)], [0xCB, 0xD5, 0xE1, 235]);
    // Мягкий глянцевый блик
    c.ellipse(31.0, 23.0, 14.0, 4.2, -0.55, [255, 255, 255, 48]);

    c.into_image()
}

/// Генерирует 72x72 восьмиугольный жетон способности (`AbilityKind`).
fn build_ability_image(kind: AbilityKind) -> Image {
    let mut c = Canvas2D::new(72, 72);
    let white = [0xFA, 0xFC, 0xFF, 255];
    let dark = [0x0F, 0x17, 0x2A, 255];
    let cx = 36.0;
    let cy = 36.0;

    let accent = match kind {
        AbilityKind::Haste => [0xFA, 0xCC, 0x15, 255],
        AbilityKind::Focus => [0xA3, 0xE6, 0x35, 255],
        AbilityKind::Melody => [0xF4, 0x72, 0xB6, 255],
        AbilityKind::Bomb => [0xFB, 0x92, 0x3C, 255],
        AbilityKind::HoneyMark => [0xF5, 0x9E, 0x0B, 255],
        AbilityKind::PollenMark => [0xFE, 0xF0, 0x8A, 255],
        AbilityKind::Inspire => [0xFD, 0xE0, 0x47, 255],
        AbilityKind::BlueBoost => [0x60, 0xA5, 0xFA, 255],
        AbilityKind::RedBoost => [0xFB, 0x71, 0x85, 255],
        AbilityKind::WhiteBoost => [0xF8, 0xFA, 0xFC, 255],
        AbilityKind::TabbyLove => [0xFB, 0x92, 0x3C, 255],
        AbilityKind::Beamstorm => [0xFE, 0xF0, 0x8A, 255],
        AbilityKind::GumdropBarrage => [0xF4, 0x72, 0xB6, 255],
        AbilityKind::RedPulse => [0xEF, 0x44, 0x44, 255],
        AbilityKind::BluePulse => [0x3B, 0x82, 0xF6, 255],
        AbilityKind::FestiveGift => [0x22, 0xC5, 0x5E, 255],
        AbilityKind::MindHack => [0x22, 0xD3, 0xEE, 255],
    };

    // Восьмиугольная медаль токена
    c.regular_poly(cx, cy + 1.5, 8, 32.0, std::f32::consts::FRAC_PI_8, [0x04, 0x08, 0x12, 140]);
    c.regular_poly(cx, cy, 8, 32.0, std::f32::consts::FRAC_PI_8, lighten_rgba(accent, 0.35));
    c.regular_poly(cx, cy, 8, 28.0, std::f32::consts::FRAC_PI_8, darken_rgba(accent, 0.25));
    c.regular_poly(cx, cy, 8, 24.5, std::f32::consts::FRAC_PI_8, [0x11, 0x18, 0x27, 235]);
    c.circle(cx, cy, 19.0, [accent[0], accent[1], accent[2], 42]);

    match kind {
        AbilityKind::Haste => {
            // Две динамичные стрелки скорости / молнии
            for dx in [-6.5_f32, 6.5] {
                c.capsule(cx + dx - 4.0, cy - 11.0, cx + dx + 4.0, cy, 2.8, accent);
                c.capsule(cx + dx - 4.0, cy + 11.0, cx + dx + 4.0, cy, 2.8, accent);
            }
        }
        AbilityKind::Focus => {
            c.ring(cx, cy, 12.0, 2.2, accent);
            c.circle(cx, cy, 4.2, white);
            for (x1, y1, x2, y2) in [
                (cx, cy - 17.0, cx, cy - 8.0),
                (cx, cy + 8.0, cx, cy + 17.0),
                (cx - 17.0, cy, cx - 8.0, cy),
                (cx + 8.0, cy, cx + 17.0, cy),
            ] {
                c.capsule(x1, y1, x2, y2, 1.8, accent);
            }
        }
        AbilityKind::Melody => {
            c.capsule(cx - 5.0, cy - 12.0, cx + 10.0, cy - 15.0, 2.8, accent);
            c.capsule(cx - 5.0, cy - 12.0, cx - 5.0, cy + 9.0, 2.2, accent);
            c.capsule(cx + 10.0, cy - 15.0, cx + 10.0, cy + 6.0, 2.2, accent);
            c.ellipse(cx - 8.5, cy + 10.0, 5.5, 4.0, -0.35, accent);
            c.ellipse(cx + 6.5, cy + 7.0, 5.5, 4.0, -0.35, accent);
        }
        AbilityKind::Bomb => {
            c.circle(cx - 1.5, cy + 3.0, 12.5, [0x1F, 0x29, 0x37, 255]);
            c.ring(cx - 1.5, cy + 3.0, 12.5, 1.6, accent);
            c.capsule(cx + 3.0, cy - 9.0, cx + 11.0, cy - 15.0, 2.0, [0xD9, 0x77, 0x06, 255]);
            c.star(cx + 12.5, cy - 16.0, 4, 6.5, 2.4, 0.0, [0xFE, 0xF0, 0x8A, 255]);
            c.circle(cx - 6.0, cy - 1.5, 3.2, white);
        }
        AbilityKind::HoneyMark => {
            c.regular_poly(cx, cy, 6, 16.0, 0.0, accent);
            c.regular_poly(cx, cy, 6, 12.0, 0.0, dark);
            c.capsule(cx - 5.0, cy - 6.0, cx - 5.0, cy + 6.0, 2.0, accent);
            c.capsule(cx + 5.0, cy - 6.0, cx + 5.0, cy + 6.0, 2.0, accent);
            c.capsule(cx - 5.0, cy, cx + 5.0, cy, 2.0, accent);
        }
        AbilityKind::PollenMark => {
            for i in 0..5usize {
                let a = (i as f32) * std::f32::consts::TAU / 5.0 - std::f32::consts::FRAC_PI_2;
                c.circle(cx + a.cos() * 10.0, cy + a.sin() * 10.0, 6.2, accent);
            }
            c.circle(cx, cy, 5.5, white);
        }
        AbilityKind::Inspire => {
            c.star(cx, cy, 4, 18.0, 5.5, 0.0, accent);
            c.star(cx, cy, 4, 10.0, 3.2, std::f32::consts::FRAC_PI_4, white);
        }
        AbilityKind::BlueBoost | AbilityKind::RedBoost | AbilityKind::WhiteBoost => {
            for dy in [-6.5_f32, 3.5] {
                c.capsule(cx, cy + dy - 5.0, cx - 10.0, cy + dy + 4.0, 2.6, accent);
                c.capsule(cx, cy + dy - 5.0, cx + 10.0, cy + dy + 4.0, 2.6, accent);
            }
        }
        AbilityKind::TabbyLove => {
            // Котячье сердечко с ушками
            c.polygon(&[(cx - 13.0, cy - 2.0), (cx - 14.0, cy - 16.0), (cx - 3.0, cy - 8.0)], accent);
            c.polygon(&[(cx + 13.0, cy - 2.0), (cx + 14.0, cy - 16.0), (cx + 3.0, cy - 8.0)], accent);
            c.circle(cx - 6.5, cy - 2.0, 7.5, accent);
            c.circle(cx + 6.5, cy - 2.0, 7.5, accent);
            c.polygon(&[(cx - 13.5, cy), (cx + 13.5, cy), (cx, cy + 15.0)], accent);
            c.circle(cx - 4.0, cy, 1.8, dark);
            c.circle(cx + 4.0, cy, 1.8, dark);
        }
        AbilityKind::Beamstorm => {
            for a in [-0.55_f32, 0.0, 0.55] {
                c.capsule(
                    cx + a.sin() * 16.0,
                    cy - 15.0,
                    cx - a.sin() * 16.0,
                    cy + 15.0,
                    2.2,
                    accent,
                );
            }
            c.circle(cx, cy, 5.0, white);
        }
        AbilityKind::GumdropBarrage => {
            for (gx, gy, gc) in [
                (cx - 7.5, cy + 5.0, [0xF4, 0x72, 0xB6, 255]),
                (cx + 7.5, cy + 5.0, [0x38, 0xBD, 0xF8, 255]),
                (cx, cy - 6.5, [0xA3, 0xE6, 0x35, 255]),
            ] {
                c.circle(gx, gy, 6.2, gc);
                c.circle(gx - 1.8, gy - 1.8, 1.8, white);
            }
        }
        AbilityKind::RedPulse | AbilityKind::BluePulse => {
            c.ring(cx, cy, 15.0, 2.0, accent);
            c.ring(cx, cy, 8.5, 2.0, lighten_rgba(accent, 0.45));
            c.circle(cx, cy, 3.8, white);
        }
        AbilityKind::FestiveGift => {
            c.round_rect(cx, cy + 3.0, 13.0, 11.0, 2.5, [0xEF, 0x44, 0x44, 255]);
            c.round_rect(cx, cy - 5.0, 15.0, 3.5, 1.5, [0x22, 0xC5, 0x5E, 255]);
            c.capsule(cx, cy - 8.0, cx, cy + 14.0, 2.2, [0xFA, 0xCC, 0x15, 255]);
            c.capsule(cx - 13.0, cy + 2.0, cx + 13.0, cy + 2.0, 2.0, [0xFA, 0xCC, 0x15, 255]);
        }
        AbilityKind::MindHack => {
            c.round_rect(cx, cy, 11.0, 11.0, 3.0, accent);
            c.round_rect(cx, cy, 6.5, 6.5, 1.5, dark);
            c.circle(cx, cy, 2.8, white);
            for d in [-6.0_f32, 6.0] {
                c.capsule(cx + d, cy - 16.0, cx + d, cy + 16.0, 1.3, accent);
                c.capsule(cx - 16.0, cy + d, cx + 16.0, cy + d, 1.3, accent);
            }
        }
    }

    c.ellipse(26.0, 18.0, 11.0, 3.2, -0.45, [255, 255, 255, 55]);
    c.into_image()
}

/// Генерирует 96x96 центральную эмблему круглого значка BSS (`BadgeId` или `Field`).
fn build_badge_emblem_image(badge_id: Option<BadgeId>) -> Image {
    let mut c = Canvas2D::new(96, 96);
    let cx = 48.0;
    let cy = 48.0;
    let white = [0xFA, 0xFC, 0xFF, 255];
    let gold = [0xFA, 0xCC, 0x15, 255];

    match badge_id {
        Some(BadgeId::Pollen) => {
            for i in 0..6usize {
                let a = (i as f32) * std::f32::consts::TAU / 6.0;
                c.circle(cx + a.cos() * 17.0, cy + a.sin() * 17.0, 10.5, gold);
            }
            c.circle(cx, cy, 10.5, [0xD9, 0x77, 0x06, 255]);
            c.circle(cx - 3.0, cy - 3.0, 3.0, white);
        }
        Some(BadgeId::White) => {
            c.star(cx, cy, 8, 28.0, 13.0, 0.0, white);
            c.circle(cx, cy, 10.5, [0xCB, 0xD5, 0xE1, 255]);
        }
        Some(BadgeId::Blue) => {
            c.capsule(cx, cy - 22.0, cx, cy + 10.0, 9.0, [0x60, 0xA5, 0xFA, 255]);
            c.circle(cx, cy + 10.0, 18.0, [0x3B, 0x82, 0xF6, 255]);
            c.ellipse(cx - 6.0, cy + 7.0, 3.5, 8.0, -0.3, [0xDB, 0xEA, 0xFE, 255]);
        }
        Some(BadgeId::Red) => {
            let pts = [
                (cx, cy - 26.0),
                (cx + 19.0, cy),
                (cx + 13.0, cy + 20.0),
                (cx, cy + 25.0),
                (cx - 13.0, cy + 20.0),
                (cx - 19.0, cy),
            ];
            c.polygon(&pts, [0xEF, 0x44, 0x44, 255]);
            c.ellipse(cx, cy + 7.0, 9.0, 13.0, 0.0, [0xFB, 0x92, 0x3C, 255]);
        }
        Some(BadgeId::Honey) => {
            c.regular_poly(cx - 12.0, cy - 8.0, 6, 12.0, 0.0, gold);
            c.regular_poly(cx + 12.0, cy - 8.0, 6, 12.0, 0.0, gold);
            c.regular_poly(cx, cy + 12.0, 6, 12.0, 0.0, [0xF5, 0x9E, 0x0B, 255]);
        }
        Some(BadgeId::Battle) => {
            for s in [-1.0_f32, 1.0] {
                c.capsule(cx - s * 18.0, cy + 18.0, cx + s * 18.0, cy - 18.0, 3.5, [0xE2, 0xE8, 0xF0, 255]);
                c.capsule(cx - s * 19.0, cy + 10.0, cx - s * 9.0, cy + 20.0, 2.8, gold);
            }
        }
        Some(BadgeId::Hive) => {
            c.ellipse(cx - 10.0, cy - 16.0, 9.0, 5.5, -0.5, [0xE0, 0xF2, 0xFE, 230]);
            c.ellipse(cx + 10.0, cy - 16.0, 9.0, 5.5, 0.5, [0xE0, 0xF2, 0xFE, 230]);
            c.ellipse(cx, cy + 3.0, 21.0, 15.0, 0.0, gold);
            c.round_rect(cx - 4.0, cy + 3.0, 3.0, 13.5, 1.0, [0x1E, 0x29, 0x3B, 255]);
            c.round_rect(cx + 6.0, cy + 3.0, 3.0, 12.0, 1.0, [0x1E, 0x29, 0x3B, 255]);
        }
        None => {
            // Универсальный 5-лепестковый цветок поля (оттеняется цветом через ImageNode::color)
            for i in 0..5usize {
                let a = (i as f32) * std::f32::consts::TAU / 5.0 - std::f32::consts::FRAC_PI_2;
                c.circle(cx + a.cos() * 17.5, cy + a.sin() * 17.5, 12.0, white);
            }
            c.circle(cx, cy, 10.5, [0xFD, 0xE0, 0x47, 255]);
        }
    }

    c.into_image()
}

fn build_ui_icon_image(icon: UiArtIcon) -> Image {
    match icon {
        UiArtIcon::HoneyBarOverlay => {
            let w = 256;
            let h = 48;
            let mut c = Canvas2D::new(w, h);
            // Мягкий верхний глянец и тонкий сотовый паттерн на плашке мёда
            for y in 0..14i32 {
                let a = ((14 - y) as f32 / 14.0 * 38.0).round() as u8;
                for x in 0..(w as i32) {
                    c.blend_px(x, y, [255, 252, 220, a], 1.0);
                }
            }
            for row in 0..3 {
                for col in 0..12 {
                    let cx = (col as f32) * 24.0 + if row % 2 == 1 { 12.0 } else { 0.0 };
                    let cy = (row as f32) * 18.0 + 9.0;
                    c.ring(cx, cy, 8.2, 0.7, [255, 240, 150, 28]);
                }
            }
            return c.into_image();
        }
        UiArtIcon::PollenBarOverlay => {
            let w = 256;
            let h = 48;
            let mut c = Canvas2D::new(w, h);
            for y in 0..13i32 {
                let a = ((13 - y) as f32 / 13.0 * 32.0).round() as u8;
                for x in 0..(w as i32) {
                    c.blend_px(x, y, [255, 255, 255, a], 1.0);
                }
            }
            for gx in [64.0, 128.0, 192.0] {
                c.capsule(gx, 2.0, gx, 46.0, 0.9, [255, 255, 255, 42]);
            }
            return c.into_image();
        }
        _ => {}
    }

    let mut c = Canvas2D::new(64, 64);
    let ink = [0x1E, 0x29, 0x3B, 255];
    let white = [0xFA, 0xFC, 0xFF, 255];
    let gold = [0xFA, 0xCC, 0x15, 255];
    let cx = 32.0;
    let cy = 32.0;

    match icon {
        UiArtIcon::NavSwarm => {
            c.ellipse(cx, cy + 2.0, 17.5, 22.5, 0.0, [0xB4, 0x53, 0x09, 255]);
            c.ellipse(cx, cy + 1.5, 14.8, 19.8, 0.0, [0xFE, 0xF3, 0xC7, 255]);
            c.circle(cx - 5.0, cy - 6.0, 4.2, gold);
            c.circle(cx + 6.0, cy + 4.0, 4.8, gold);
            c.circle(cx - 3.0, cy + 11.0, 3.0, gold);
            c.ellipse(cx - 5.5, cy - 10.0, 3.0, 6.0, -0.3, white);
        }
        UiArtIcon::NavMap => {
            // Складная карта сокровищ с красной точкой и золотой рамкой
            c.polygon(&[(10.0, 16.0), (26.0, 12.0), (26.0, 48.0), (10.0, 52.0)], [0xFD, 0xE6, 0x8A, 255]);
            c.polygon(&[(26.0, 12.0), (40.0, 17.0), (40.0, 52.0), (26.0, 48.0)], [0xF5, 0x9E, 0x0B, 255]);
            c.polygon(&[(40.0, 17.0), (54.0, 12.0), (54.0, 47.0), (40.0, 52.0)], [0xFD, 0xE6, 0x8A, 255]);
            c.capsule(17.0, 40.0, 32.0, 27.0, 1.5, [0x78, 0x35, 0x0F, 255]);
            c.capsule(32.0, 27.0, 45.0, 34.0, 1.5, [0x78, 0x35, 0x0F, 255]);
            c.circle(45.0, 23.0, 5.5, [0xEF, 0x44, 0x44, 255]);
            c.circle(45.0, 23.0, 2.2, white);
        }
        UiArtIcon::NavIndex => {
            // Симпатичная векторная пчёлка
            c.ellipse(cx - 10.0, cy - 15.0, 8.0, 4.8, -0.5, [0x93, 0xC5, 0xFD, 255]);
            c.ellipse(cx + 10.0, cy - 15.0, 8.0, 4.8, 0.5, [0x93, 0xC5, 0xFD, 255]);
            c.round_rect(cx, cy + 3.0, 18.0, 15.0, 9.0, gold);
            c.round_rect(cx, cy + 3.0, 15.0, 12.0, 7.0, [0xFE, 0xF0, 0x8A, 255]);
            c.circle(cx - 6.0, cy + 1.0, 2.8, ink);
            c.circle(cx + 6.0, cy + 1.0, 2.8, ink);
            c.capsule(cx - 4.0, cy + 8.0, cx + 4.0, cy + 8.0, 1.8, ink);
        }
        UiArtIcon::NavRanks => {
            let shield = [
                (cx - 17.0, 12.0),
                (cx + 17.0, 12.0),
                (cx + 16.0, 34.0),
                (cx, 54.0),
                (cx - 16.0, 34.0),
            ];
            c.polygon(&shield, [0xB4, 0x53, 0x09, 255]);
            let inner = [
                (cx - 13.0, 16.0),
                (cx + 13.0, 16.0),
                (cx + 12.0, 33.0),
                (cx, 48.0),
                (cx - 12.0, 33.0),
            ];
            c.polygon(&inner, gold);
            c.star(cx, 31.0, 5, 9.0, 3.8, -std::f32::consts::FRAC_PI_2, white);
        }
        UiArtIcon::NavPause => {
            c.star(cx, cy, 8, 22.0, 15.5, 0.0, [0x47, 0x55, 0x69, 255]);
            c.circle(cx, cy, 15.5, [0x64, 0x74, 0x8B, 255]);
            c.circle(cx, cy, 7.5, [0xF8, 0xFA, 0xFC, 255]);
        }
        UiArtIcon::NavShop => {
            c.ring(cx, 20.0, 9.0, 2.5, [0x78, 0x35, 0x0F, 255]);
            c.round_rect(cx, 36.0, 17.0, 15.0, 5.0, [0xD9, 0x77, 0x06, 255]);
            c.round_rect(cx, 36.0, 14.0, 12.0, 3.5, gold);
            c.circle(cx, 36.0, 6.5, [0xFE, 0xF0, 0x8A, 255]);
        }
        UiArtIcon::NavBag => {
            c.ring(cx, 18.0, 7.0, 2.2, [0x78, 0x35, 0x0F, 255]);
            c.round_rect(cx, 35.0, 16.5, 16.5, 6.5, [0x1D, 0x4E, 0xD8, 255]);
            c.round_rect(cx, 27.0, 17.0, 7.0, 4.0, [0x3B, 0x82, 0xF6, 255]);
            c.round_rect(cx, 41.0, 10.5, 6.5, 3.0, [0x1E, 0x40, 0xAF, 255]);
            c.round_rect(cx, 33.0, 4.5, 3.5, 1.5, gold);
        }
        UiArtIcon::CheckboxTick => {
            c.capsule(16.0, 34.0, 27.0, 46.0, 4.5, [0x1E, 0x29, 0x3B, 255]);
            c.capsule(27.0, 46.0, 49.0, 19.0, 4.5, [0x1E, 0x29, 0x3B, 255]);
        }
        UiArtIcon::GiftedStar => {
            c.star(cx, cy + 1.5, 5, 25.0, 11.0, -std::f32::consts::FRAC_PI_2, [0xB4, 0x53, 0x09, 255]);
            c.star(cx, cy, 5, 23.0, 10.0, -std::f32::consts::FRAC_PI_2, gold);
            c.star(cx, cy, 5, 12.0, 5.2, -std::f32::consts::FRAC_PI_2, [0xFE, 0xF9, 0xC3, 255]);
        }
        UiArtIcon::RankCrest => {
            let shield = [
                (cx - 17.0, 11.0),
                (cx + 17.0, 11.0),
                (cx + 16.0, 34.0),
                (cx, 54.0),
                (cx - 16.0, 34.0),
            ];
            c.polygon(&shield, white);
            let inner = [
                (cx - 12.0, 16.0),
                (cx + 12.0, 16.0),
                (cx + 11.0, 33.0),
                (cx, 47.0),
                (cx - 11.0, 33.0),
            ];
            c.polygon(&inner, [0xCB, 0xD5, 0xE1, 255]);
            c.star(cx, 31.0, 5, 8.5, 3.5, -std::f32::consts::FRAC_PI_2, white);
        }
        UiArtIcon::HoneyBarOverlay | UiArtIcon::PollenBarOverlay => unreachable!(),
    }

    c.into_image()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn sticker_artwork_is_distinct_and_non_empty_for_all_22_ids() {
        let mut hashes = HashSet::new();
        for id in ALL_STICKER_IDS {
            let img = build_sticker_image(id, default_sticker_accent(id));
            assert_eq!(img.width(), 96);
            assert_eq!(img.height(), 96);
            let data = img.data.as_ref().expect("image bytes");
            assert_eq!(data.len(), 96 * 96 * 4);
            assert!(data.iter().skip(3).step_by(4).any(|&a| a > 200));
            assert!(hashes.insert(data.clone()), "duplicate sticker artwork for {id:?}");
        }
    }

    #[test]
    fn ability_and_badge_artwork_cover_all_variants() {
        let mut ability_hashes = HashSet::new();
        for kind in ALL_ABILITY_KINDS {
            let img = build_ability_image(kind);
            assert_eq!(img.width(), 72);
            let data = img.data.as_ref().expect("ability image bytes");
            assert!(ability_hashes.insert(data.clone()), "duplicate ability icon for {kind:?}");
        }
        let mut badge_hashes = HashSet::new();
        for id in ALL_BADGE_IDS {
            let img = build_badge_emblem_image(Some(id));
            assert_eq!(img.width(), 96);
            let data = img.data.as_ref().expect("badge image bytes");
            assert!(badge_hashes.insert(data.clone()), "duplicate badge icon for {id:?}");
        }
        assert_eq!(build_badge_emblem_image(None).width(), 96);
    }

    #[test]
    fn all_ui_art_icons_render_distinct_non_empty_images() {
        let mut seen = HashSet::new();
        for icon in [
            UiArtIcon::NavSwarm,
            UiArtIcon::NavMap,
            UiArtIcon::NavIndex,
            UiArtIcon::NavRanks,
            UiArtIcon::NavPause,
            UiArtIcon::NavShop,
            UiArtIcon::NavBag,
            UiArtIcon::CheckboxTick,
            UiArtIcon::GiftedStar,
            UiArtIcon::RankCrest,
            UiArtIcon::HoneyBarOverlay,
            UiArtIcon::PollenBarOverlay,
        ] {
            let img = build_ui_icon_image(icon);
            let data = img.data.as_ref().expect("ui icon image bytes");
            assert!(!data.is_empty());
            assert!(data.iter().skip(3).step_by(4).any(|&a| a > 10), "empty alpha for {icon:?}");
            assert!(seen.insert(data.clone()), "duplicate ui icon for {icon:?}");
        }
    }
}

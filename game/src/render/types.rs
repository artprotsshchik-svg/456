//! ECS-компоненты и визуальные структуры (`src/game/render/types.ts` L1–436).
//! В дополнение к чистым сущностям симуляции из `roymed_core::engine::entities`,
//! здесь заданы визуальные пулы VFX, компоненты привязки к Bevy 3D и 2D->3D маппинг координат.

use bevy::prelude::*;
use roymed_core::engine::{
    CombatAiState, FloatGroupKey, MobPatternKind, TelegraphShape,
};
use roymed_core::types::{
    AbilityKind, AntMobVariantKind, BeeSpeciesId, BossKind, FieldId,
    FlowerSpecialType, FlowerStyle, MobKind, PlacedSprinkler, PollenColor, RoboMobKind,
    SproutTierId, ToolDef, ToolZoneShape, WorldPoint,
};

/// Масштаб перевода 2D-координат симуляции (пиксели TS-мира) в метры сцены Bevy 3D.
pub const SIM_TO_WORLD: f32 = 0.05;

/// Переводит 2D-координату мира `(x, y)` симуляции в Bevy 3D `(X, Y_up, Z)`.
#[inline]
pub fn sim_to_world_xz(x: f64, y: f64, y_up: f32) -> Vec3 {
    Vec3::new((x as f32) * SIM_TO_WORLD, y_up, (y as f32) * SIM_TO_WORLD)
}

/// Обратный перевод Bevy 3D `(X, _, Z)` в 2D-координаты симуляции `(x, y)`.
#[inline]
pub fn world_xz_to_sim(pos: Vec3) -> (f64, f64) {
    (
        (pos.x / SIM_TO_WORLD) as f64,
        (pos.z / SIM_TO_WORLD) as f64,
    )
}

/// Маркер 3D-билбордов (частицы, эффекты, всплывающие числа, токены),
/// ориентируемых лицом к наклонной камере.
#[derive(Component, Debug, Clone, Copy, Default)]
pub struct BillboardSprite;

/// Маркер основной игровой камеры мира (отделяет её от оффлайн-камер портретной студии).
#[derive(Component, Debug, Clone, Copy, Default)]
pub struct MainWorldCameraMarker;

/// Порядок фаз в расписании `Update`: ввод -> симуляция -> камера -> рендер 3D.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub enum GameUpdateSet {
    Input,
    Sim,
    Camera,
    Render,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RoadRect {
    pub x1: f64,
    pub y1: f64,
    pub x2: f64,
    pub y2: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FlowerPhase {
    Full,
    Mid,
    Low,
    Empty,
    Sprout,
    Bud,
    BloomPop,
}

#[derive(Component, Debug, Clone, PartialEq)]
pub struct FlowerVisual {
    pub key: String,
    pub id: u64,
    pub field_id: FieldId,
    pub style: FlowerStyle,
    pub tier: u8,
    pub pollen_color: PollenColor,
    pub special_type: FlowerSpecialType,
    pub phase: FlowerPhase,
    pub draw_size: f64,
    pub bounce: f64,
    pub bloom_pop: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FlowerToolHighlight {
    pub active: bool,
    pub player_x: f64,
    pub player_y: f64,
    pub look_angle: f64,
    pub tool: ToolDef,
    pub backpack_full: bool,
}

#[derive(Resource, Debug, Clone, Default)]
pub struct FlowerRenderState {
    pub placed_sprinklers: Vec<PlacedSprinkler>,
    pub boosted_field_ids: Vec<FieldId>,
    pub tool_highlight: Option<FlowerToolHighlight>,
}

#[derive(Component, Debug, Clone, PartialEq)]
pub struct WorldChunkVisual {
    pub cx: i32,
    pub cy: i32,
    pub key: String,
    pub world_x: f64,
    pub world_y: f64,
    pub terrain_spawned: bool,
}

#[derive(Component, Debug, Clone, PartialEq)]
pub struct AbilityTokenVisual {
    pub id: u64,
    pub kind: AbilityKind,
    pub species_id: BeeSpeciesId,
    pub x: f64,
    pub y: f64,
    pub label: String,
    pub color: Color,
    pub life: f64,
    pub pulse: f64,
}

#[derive(Component, Debug, Clone, PartialEq)]
pub struct BeeVisual {
    pub uid: String,
    pub species_id: BeeSpeciesId,
    pub level: u32,
    pub gifted: bool,
    pub altitude: f64,
    pub wing_phase: f64,
    pub slot_index: usize,
}

#[derive(Component, Debug, Clone, PartialEq)]
pub struct ParticleVfx {
    pub active: bool,
    pub x: f64,
    pub y: f64,
    pub z_height: f64,
    pub vx: f64,
    pub vy: f64,
    pub vz: f64,
    pub size: f64,
    pub color: Color,
    pub life: f64,
    pub max_life: f64,
    pub gravity: f64,
}

#[derive(Component, Debug, Clone, PartialEq)]
pub struct FlyingOrbVfx {
    pub active: bool,
    pub start_x: f64,
    pub start_y: f64,
    pub ctrl_x: f64,
    pub ctrl_y: f64,
    pub target_x: f64,
    pub target_y: f64,
    pub progress: f64,
    pub duration: f64,
    pub color: Color,
    pub radius: f64,
}

#[derive(Component, Debug, Clone, PartialEq)]
pub struct HiveFlowOrbVfx {
    pub active: bool,
    pub start_x: f64,
    pub start_y: f64,
    pub ctrl_x: f64,
    pub ctrl_y: f64,
    pub target_x: f64,
    pub target_y: f64,
    pub progress: f64,
    pub duration: f64,
    pub color: Color,
    pub radius: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FloatingTextPriority {
    Routine,
    Important,
    Crit,
}

#[derive(Component, Debug, Clone, PartialEq)]
pub struct FloatingTextVfx {
    pub active: bool,
    pub x: f64,
    pub y: f64,
    pub vy: f64,
    pub text: String,
    pub color: Color,
    pub life: f64,
    pub max_life: f64,
    pub scale: f64,
    pub priority: FloatingTextPriority,
    pub group_key: FloatGroupKey,
    pub numeric_value: f64,
}

#[derive(Component, Debug, Clone, PartialEq)]
pub struct ShockwaveVfx {
    pub active: bool,
    pub x: f64,
    pub y: f64,
    pub radius: f64,
    pub max_radius: f64,
    pub color: Color,
    pub life: f64,
    pub max_life: f64,
}

#[derive(Component, Debug, Clone, PartialEq)]
pub struct LightningArcVfx {
    pub active: bool,
    pub points: Vec<WorldPoint>,
    pub color: Color,
    pub life: f64,
    pub max_life: f64,
}

#[derive(Component, Debug, Clone, PartialEq)]
pub struct ButterflyVfx {
    pub x: f64,
    pub y: f64,
    pub vx: f64,
    pub vy: f64,
    pub wing_phase: f64,
    pub color: Color,
}

#[derive(Component, Debug, Clone, PartialEq)]
pub struct SwingArcVfx {
    pub active: bool,
    pub x: f64,
    pub y: f64,
    pub look_angle: f64,
    pub arc_deg: f64,
    pub shape: ToolZoneShape,
    pub radius: f64,
    pub color: Color,
    pub life: f64,
    pub max_life: f64,
}

#[derive(Component, Debug, Clone, PartialEq)]
pub struct MobVisual {
    pub id: String,
    pub kind: MobKind,
    pub field_id: FieldId,
    pub level: u32,
    pub hit_flash: f64,
    pub bob_phase: f64,
    pub ai_state: CombatAiState,
    pub pattern_kind: Option<MobPatternKind>,
}

#[derive(Component, Debug, Clone, PartialEq)]
pub struct RoboMobVisual {
    pub id: u64,
    pub kind: RoboMobKind,
    pub field_id: FieldId,
    pub hit_flash: f64,
    pub bob_phase: f64,
}

#[derive(Component, Debug, Clone, PartialEq)]
pub struct BossVisual {
    pub kind: BossKind,
    pub active: bool,
    pub field_id: Option<FieldId>,
    pub level: u32,
    pub phase: u8,
    pub hit_flash: f64,
    pub bob_phase: f64,
    pub ai_state: CombatAiState,
}

#[derive(Component, Debug, Clone, PartialEq)]
pub struct TelegraphStrikeVfx {
    pub active: bool,
    pub x: f64,
    pub y: f64,
    pub radius: f64,
    pub progress: f64,
    pub duration: f64,
    pub color: Color,
    pub is_wind: bool,
    pub shape: TelegraphShape,
    pub end_x: Option<f64>,
    pub end_y: Option<f64>,
    pub width: Option<f64>,
}

#[derive(Component, Debug, Clone, PartialEq)]
pub struct ActiveSproutVisual {
    pub id: u64,
    pub tier_id: SproutTierId,
    pub field_id: FieldId,
    pub pollen_remaining: f64,
    pub pollen_max: f64,
    pub pulse: f64,
    pub pop_hit: f64,
}

#[derive(Component, Debug, Clone, PartialEq)]
pub struct HoneyDropVisual {
    pub id: u64,
    pub fall_progress: f64,
    pub pulse: f64,
}

#[derive(Component, Debug, Clone, PartialEq)]
pub struct StickTotemVisual {
    pub id: u64,
    pub field_id: FieldId,
    pub hit_flash: f64,
    pub pulse: f64,
}

#[derive(Component, Debug, Clone, PartialEq)]
pub struct StickBugVisual {
    pub active: bool,
    pub field_id: FieldId,
    pub hit_flash: f64,
    pub wave: u32,
}

#[derive(Component, Debug, Clone, PartialEq)]
pub struct MeteorDropVisual {
    pub id: u64,
    pub fall_progress: f64,
    pub radius: f64,
    pub pulse: f64,
    pub landed: bool,
}

#[derive(Component, Debug, Clone, PartialEq)]
pub struct GumdropDropVisual {
    pub id: u64,
    pub fall_progress: f64,
    pub color: Color,
    pub pulse: f64,
}

#[derive(Component, Debug, Clone, PartialEq)]
pub struct AntChallengeMobVisual {
    pub id: u64,
    pub kind: AntMobVariantKind,
    pub field_id: FieldId,
    pub hit_flash: f64,
    pub bob_phase: f64,
}

/// Ориентирует видимые сущности с `BillboardSprite` параллельно повороту активной камеры.
pub fn sync_billboards_to_camera(
    cameras: Query<&Transform, (With<MainWorldCameraMarker>, Without<BillboardSprite>)>,
    mut billboards: Query<
        (&mut Transform, &Visibility),
        (With<BillboardSprite>, Without<MainWorldCameraMarker>),
    >,
) {
    let Ok(cam_tf) = cameras.single() else {
        return;
    };
    let cam_rot = cam_tf.rotation;
    for (mut tf, vis) in &mut billboards {
        if *vis != Visibility::Hidden && !tf.rotation.abs_diff_eq(cam_rot, 1e-4) {
            tf.rotation = cam_rot;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sim_to_world_xz_roundtrips_cleanly() {
        let p = sim_to_world_xz(120.0, -640.0, 2.5);
        assert!((p.x - 6.0).abs() < 1e-4);
        assert!((p.y - 2.5).abs() < 1e-4);
        assert!((p.z + 32.0).abs() < 1e-4);
        let (sx, sy) = world_xz_to_sim(p);
        assert!((sx - 120.0).abs() < 1e-3);
        assert!((sy + 640.0).abs() < 1e-3);
    }
}

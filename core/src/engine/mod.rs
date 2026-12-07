//! Чистый слой детерминированной симуляции мира (`src/game/engine/*` и `src/game/engine.ts`).
//! Без Canvas2D, DOM, `AudioContext` и Bevy — визуальные и звуковые эффекты эмитятся через `SimEvent`.

pub mod colliders;
pub mod ctx;
pub mod entities;
pub mod mobs;
pub mod simulation;
pub mod sprinkler;
pub mod swarm;
pub mod token;
pub mod world_events;

pub use colliders::{SpatialHashColliderGrid, StaticCollider};
pub use ctx::{
    harvest_flower_entity, harvest_flower_entity_with_preserve, mark_flower_harvested_entity,
    EngineRuntimeContext, SimAbilitySound, SimEvent, SimSound, WorldCombatTarget,
    WorldCombatTargetKind,
};
pub use entities::{
    AbilityTokenEntity, ActiveSproutEntity, AntChallengeMobEntity, BeeActor, BeeConvertPhase,
    BeeState, BossEntity, CombatAiState, FloatGroupKey, FlowerEntity,
    GumdropDropEntity, HoneyDropEntity, MeteorDropEntity, MobEntity, MobPatternKind,
    RoboMobEntity, StickBugEntity, StickTotemEntity, TelegraphShape, TelegraphStrike,
};
pub use mobs::MobBossController;
pub use simulation::{
    get_responsive_camera_zoom, SimWorldState, SwarmSimulationEngine, WorldChunk, WorldChunkMeta,
    CAMERA_ZOOM, CHUNK_SIZE, FLOWERS_GRID, HIVE_ZONE_RADIUS, MOBILE_CAMERA_ZOOM,
};
pub use sprinkler::SprinklerController;
pub use swarm::{
    get_hive_cell_3d_position, get_hive_cell_world_position, BeeSwarmController,
    WORLD_HIVE_WALL_FRONT_OFFSET_Y,
};
pub use token::TokenController;
pub use world_events::{AntChallengeWorldState, WorldEventController};

//! Чистое игровое ядро «Рой и Мёд» (без Bevy и графики).
//! Модули логики, типов, каталогов и симуляции добавляются инкрементально по `migration/TASKS.md`.

pub mod catalog;
pub mod engine;
pub mod error;
pub mod i18n;
pub mod logic;
pub mod math;
pub mod random;
pub mod sim;
pub mod systems;
pub mod types;

pub use catalog::{global_catalog, GameCatalog};
pub use error::{CoreError, CoreResult};
pub use math::js_round;
pub use random::hash2d;
pub use sim::{
    estimate_field_economy, run_economy_simulation, FieldEconomyEstimate, MilestoneRecord,
    Mulberry32, SimStepMetrics, SimulationResult,
};

#[cfg(test)]
mod tests {
    use rand::{RngExt, SeedableRng};
    use rand_chacha::ChaCha8Rng;
    use serde::{Deserialize, Serialize};

    #[derive(Debug, PartialEq, Serialize, Deserialize)]
    struct WorkspaceSmoke {
        save_version: u32,
        pollen: f64,
    }

    #[test]
    fn workspace_scaffold_smoke() {
        let state = WorkspaceSmoke {
            save_version: 10,
            pollen: 42.5,
        };
        let json = serde_json::to_string(&state).expect("serialize smoke struct");
        let back: WorkspaceSmoke = serde_json::from_str(&json).expect("deserialize smoke struct");
        assert_eq!(state, back);

        let mut rng = ChaCha8Rng::seed_from_u64(12345);
        let sample: f64 = rng.random();
        assert!((0.0..1.0).contains(&sample));
    }
}

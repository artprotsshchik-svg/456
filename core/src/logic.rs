//! Единый фасад игровой логики, портируемый из `src/game/logic.ts` (L1–21).
//! Реэкспортирует все публичные типы, константы и функции систем из `crate::systems::*`.

pub use crate::systems::amulets::*;
pub use crate::systems::badges::*;
pub use crate::systems::bees::*;
pub use crate::systems::buffs::*;
pub use crate::systems::combat::*;
pub use crate::systems::crafting::*;
pub use crate::systems::economy::*;
pub use crate::systems::events::*;
pub use crate::systems::format::*;
pub use crate::systems::items::*;
pub use crate::systems::meta::*;
pub use crate::systems::minigames::*;
pub use crate::systems::realtime::*;
pub use crate::systems::robo_challenge::*;
pub use crate::systems::save::*;
pub use crate::systems::stickers::*;
pub use crate::systems::world::*;

//! Рендер статического 3D-мира, ландшафта, сланцевых тропинок, 17 полей и мировых станций.

mod buildings;
mod decor;
mod terrain;
#[cfg(test)]
mod tests;

pub use buildings::{build_sprinkler_body_mesh, WorldRenderPlugin};
pub use decor::{build_field_structure_mesh, build_world_colliders, is_clear_decor_spot};
pub use terrain::{
    build_distant_horizon_ring_mesh, build_hive_plaza_mesh, build_world_macro_chunk_mesh,
};

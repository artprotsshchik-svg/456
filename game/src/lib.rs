//! Презентационный слой, 3D-рендер на Bevy `0.20.1`, процедурное аудио и полный `bevy_ui` HUD «Рой и Мёд».

pub mod app;
pub mod audio;
pub mod font;
pub mod i18n;
pub mod render;
pub mod theme;
pub mod ui;

pub use app::run;

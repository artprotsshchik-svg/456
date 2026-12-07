//! Встроенный шрифт с полной поддержкой кириллицы (DejaVu Sans) для Bevy `0.20.1`.

use bevy::prelude::*;

/// Встроенные байты шрифта `DejaVuSans.ttf` (полная поддержка кириллицы, латиницы и символов).
pub const DEJAVU_SANS_TTF: &[u8] = include_bytes!("../assets/fonts/DejaVuSans.ttf");

/// Глобальный ресурс загруженного кириллического шрифта `GameFont`.
#[derive(Resource, Clone)]
pub struct GameFont(pub Handle<Font>);

fn init_game_font_system(mut commands: Commands, mut fonts: ResMut<Assets<Font>>) {
    let font = Font::from_bytes(DEJAVU_SANS_TTF.to_vec());
    let handle = fonts.add(font);
    commands.insert_resource(GameFont(handle));
}

/// Назначает встроенный кириллический шрифт всем новым `TextFont` в `bevy_ui`, HUD и 3D-метках.
fn apply_game_font_system(
    game_font: Option<Res<GameFont>>,
    mut query: Query<&mut TextFont, Added<TextFont>>,
) {
    let Some(game_font) = game_font else {
        return;
    };
    for mut text_font in &mut query {
        text_font.font = game_font.0.clone().into();
    }
}

/// Плагин, подключающий `GameFont` в `PreStartup` и применяющий его ко всем текстовым узлам.
pub struct GameFontPlugin;

impl Plugin for GameFontPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PreStartup, init_game_font_system)
            .add_systems(PostUpdate, apply_game_font_system);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_dejavu_sans_ttf_is_valid_font() {
        assert!(
            DEJAVU_SANS_TTF.len() > 200_000,
            "expected full DejaVuSans.ttf with Cyrillic glyphs, got {} bytes",
            DEJAVU_SANS_TTF.len()
        );
        // TrueType SFNT magic bytes: 0x00 0x01 0x00 0x00
        assert_eq!(&DEJAVU_SANS_TTF[0..4], &[0x00, 0x01, 0x00, 0x00]);
        let _font = Font::from_bytes(DEJAVU_SANS_TTF.to_vec());
    }
}

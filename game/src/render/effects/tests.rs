use super::sprouts::build_sprout_mesh;
use super::tokens_vfx::{bezier_quadratic_2d, normalize_vfx_text};
use super::*;
use roymed_core::global_catalog;

#[test]
fn builds_meshes_for_all_tools_and_ability_tokens() {
    let cat = global_catalog().expect("catalog");
    for tool in &cat.equipment.tools {
        let mesh = build_tool_zone_mesh(
            tool,
            THEME.effects.tool_zone_ok_fill,
            THEME.effects.tool_zone_ok_stroke,
        );
        assert!(
            mesh.count_vertices() > 6,
            "empty tool zone mesh for {:?}",
            tool.id
        );
    }

    let abilities = [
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
    for kind in abilities {
        let mesh = build_ability_token_mesh(kind, THEME.ui.gold);
        assert!(mesh.count_vertices() >= 24, "empty token {:?}", kind);
    }

    let sprout_mesh = build_sprout_mesh(THEME.ui.emerald, THEME.ui.gold, 0.5);
    assert!(sprout_mesh.count_vertices() > 40, "sprout mesh too small");
}

#[test]
fn bezier_and_utf8_vfx_text_behave_cleanly() {
    let mid = bezier_quadratic_2d(
        Vec2::new(0.0, 0.0),
        Vec2::new(50.0, -100.0),
        Vec2::new(100.0, 0.0),
        0.5,
    );
    assert!((mid.x - 50.0).abs() < 1e-4);
    assert!((mid.y + 50.0).abs() < 1e-4);
    assert_eq!(
        normalize_vfx_text("КРИТ! +42\u{00a0}мёда"),
        "КРИТ! +42 мёда"
    );
    assert_eq!(normalize_vfx_text("CRIT! +42 honey"), "CRIT! +42 honey");
}

#[test]
fn pooled_token_ring_and_world_drop_meshes_are_valid() {
    let ring = build_ring_mesh_xz(0.84, 1.0, 0.025, 24, Color::WHITE);
    assert!(ring.count_vertices() >= 48);
    assert!(build_honey_drop_mesh().count_vertices() > 24);
    assert!(build_meteor_orb_mesh(false).count_vertices() > 24);
    assert!(build_meteor_orb_mesh(true).count_vertices() > 24);
    let sb_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("assets")
        .join(STICK_BUG_MODEL_PATH);
    assert!(sb_path.exists(), "missing stick bug glb: {:?}", sb_path);
    assert!(std::fs::metadata(&sb_path).unwrap().len() > 256);
}

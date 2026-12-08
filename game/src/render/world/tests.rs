use super::*;
use roymed_core::global_catalog;

#[test]
fn builds_world_meshes_for_all_fields_sprinklers_and_plaza() {
    let cat = global_catalog().expect("catalog");
    assert!(build_hive_plaza_mesh(cat).count_vertices() > 24);
    assert!(build_world_macro_chunk_mesh(cat, 0, 0).count_vertices() > 100);
    assert!(build_world_macro_chunk_mesh(cat, -5, -5).count_vertices() > 100);

    for field in &cat.world.fields {
        let m = build_field_structure_mesh(cat, field);
        assert!(m.count_vertices() > 40, "empty field mesh {:?}", field.id);
    }
    for sp in &cat.equipment.sprinklers {
        let m = build_sprinkler_body_mesh(cat, sp.id);
        assert!(m.count_vertices() > 12, "empty sprinkler {:?}", sp.id);
    }
    assert!(
        buildings::build_blender_chassis_mesh().count_vertices() > 60,
        "blender chassis mesh too small"
    );
    assert!(
        buildings::build_robo_station_chassis_mesh().count_vertices() > 60,
        "robo station chassis mesh too small"
    );
}

#[test]
fn e1_expanded_world_keeps_hive_plaza_centered_unstretched_road_widths_and_valid_field_boss_road_bounds() {
    let cat = global_catalog().expect("catalog");
    let half = cat.constants.world_half_size;
    assert_eq!(half, 5400.0);
    assert_eq!(cat.constants.hive_plaza.cx, 0.0);
    assert_eq!(cat.constants.hive_plaza.cy, -120.0);

    for boss in &cat.entities.bosses {
        assert!(
            boss.x.abs() <= half - 100.0,
            "boss {:?} x out of bounds",
            boss.kind
        );
        assert!(
            boss.y.abs() <= half - 100.0,
            "boss {:?} y out of bounds",
            boss.kind
        );
    }

    for (idx, r) in cat.road_segments.iter().enumerate() {
        let w = r.x2 - r.x1;
        let h = r.y2 - r.y1;
        assert!(w > 0.0 && h > 0.0, "road {idx} has non-positive dimensions");
        assert!(
            w.min(h) <= 112.0,
            "road {idx} minor width {} exceeds unstretched 112px",
            w.min(h)
        );
        assert!(
            r.x1 >= -half + 80.0 && r.x2 <= half - 80.0,
            "road {idx} X out of bounds"
        );
        assert!(
            r.y1 >= -half + 80.0 && r.y2 <= half - 80.0,
            "road {idx} Y out of bounds"
        );

        for f in &cat.world.fields {
            let ix = r.x2.min(f.cx + f.half_w) - r.x1.max(f.cx - f.half_w);
            let iy = r.y2.min(f.cy + f.half_h) - r.y1.max(f.cy - f.half_h);
            if ix > 0.0 && iy > 0.0 {
                assert!(
                    ix.min(iy) <= 20.0,
                    "road {idx} overlaps field {:?} interior by {}px",
                    f.id,
                    ix.min(iy)
                );
            }
        }
    }

    // Центр улья занят и не является чистым местом для декора
    assert!(!is_clear_decor_spot(cat, 0.0, 0.0, half - 56.0));
}

#[test]
fn station_glb_models_exist_and_world_colliders_match_visual_bounds() {
    let assets_root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
    for rel in [
        buildings::BLENDER_STATION_MODEL_PATH,
        buildings::ROBO_STATION_MODEL_PATH,
    ] {
        let full = assets_root.join(rel);
        let meta = std::fs::metadata(&full)
            .unwrap_or_else(|e| panic!("missing station glb {}: {e}", full.display()));
        assert!(
            meta.len() > 256,
            "station glb {} looks too small ({} bytes)",
            full.display(),
            meta.len()
        );
    }

    let cat = global_catalog().expect("catalog");
    for sp in &cat.equipment.sprinklers {
        let full = assets_root.join(buildings::sprinkler_model_asset_path(sp.id));
        let meta = std::fs::metadata(&full)
            .unwrap_or_else(|e| panic!("missing sprinkler glb {}: {e}", full.display()));
        assert!(
            meta.len() > 256,
            "sprinkler glb {} looks too small ({} bytes)",
            full.display(),
            meta.len()
        );
    }
    let colliders = build_world_colliders(cat);
    assert!(colliders.len() > 100);

    // Non-MountainTop flower beds must stay completely clear of static obstacle colliders.
    for f in &cat.world.fields {
        if f.id == roymed_core::types::FieldId::MountainTop {
            // Ensure MountainTop has no phantom corner blocks at ±54 / -24, +26
            let rx = f.cx - f.half_w;
            let ry = f.cy - f.half_h;
            let r_right = f.cx + f.half_w;
            let r_bot = f.cy + f.half_h;
            for &(px, py) in &[
                (rx - 54.0, ry - 24.0),
                (r_right + 54.0, ry - 24.0),
                (rx - 54.0, r_bot + 26.0),
                (r_right + 54.0, r_bot + 26.0),
            ] {
                assert!(
                    !colliders.iter().any(|c| {
                        let cx = (c.min_x + c.max_x) * 0.5;
                        let cy = (c.min_y + c.max_y) * 0.5;
                        (cx - px).abs() < 1.0 && (cy - py).abs() < 1.0
                    }),
                    "MountainTop must not spawn phantom corner collider at ({px}, {py})"
                );
            }
            continue;
        }

        let in_min_x = f.cx - f.half_w + 4.0;
        let in_max_x = f.cx + f.half_w - 4.0;
        let in_min_y = f.cy - f.half_h + 4.0;
        let in_max_y = f.cy + f.half_h - 4.0;
        for c in &colliders {
            let overlaps = c.max_x > in_min_x
                && c.min_x < in_max_x
                && c.max_y > in_min_y
                && c.min_y < in_max_y;
            assert!(
                !overlaps,
                "collider {:?} overlaps flower bed {:?}",
                c, f.id
            );
        }

        if f.landmark == Some(roymed_core::types::FieldLandmark::Coconut) {
            let rx = f.cx - f.half_w;
            let r_bot = f.cy + f.half_h;
            let target_x = rx - 62.0;
            let target_y = r_bot + 30.0;
            assert!(
                colliders.iter().any(|c| {
                    let cx = (c.min_x + c.max_x) * 0.5;
                    let cy = (c.min_y + c.max_y) * 0.5;
                    (cx - target_x).abs() < 0.5 && (cy - target_y).abs() < 0.5
                }),
                "Coconut collider missing at ({target_x}, {target_y})"
            );
        }

        if f.landmark == Some(roymed_core::types::FieldLandmark::Stump) {
            let ry = f.cy - f.half_h;
            let expected_half = 56.0 * crate::theme::THEME.scales.decor_scale_mult * 0.65;
            let stump_col = colliders
                .iter()
                .find(|c| {
                    let cx = (c.min_x + c.max_x) * 0.5;
                    let cy = (c.min_y + c.max_y) * 0.5;
                    (cx - f.cx).abs() < 0.5 && (cy - (ry - 72.0)).abs() < 0.5
                })
                .expect("Stump landmark collider missing");
            let half_w = (stump_col.max_x - stump_col.min_x) * 0.5;
            assert!(
                (half_w - expected_half).abs() < 0.5,
                "Stump collider half_w {half_w} != expected {expected_half}"
            );
        }
    }
}


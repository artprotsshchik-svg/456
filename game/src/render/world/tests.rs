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

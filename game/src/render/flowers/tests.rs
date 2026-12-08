use super::*;

fn sample_flower() -> SimFlowerEntity {
    SimFlowerEntity {
        key: "0,0:1".to_string(),
        id: 42,
        field_id: FieldId::Sunflower,
        style: FlowerStyle::Sunflower,
        tier: 2,
        pollen_color: PollenColor::Red,
        x: 100.0,
        y: 200.0,
        pollen: 30.0,
        max_pollen: 30.0,
        layers: 3,
        max_layers: 3,
        pollen_scale: 1.0,
        special_type: FlowerSpecialType::Normal,
        regrow_timer: 0.0,
        regrow_duration: 6.0,
        bounce: 0.0,
        bloom_pop: 0.0,
    }
}

#[test]
fn flower_phases_and_sprite_keys_match_ts() {
    let mut f = sample_flower();
    assert_eq!(get_flower_phase(&f), FlowerPhase::Full);

    f.bloom_pop = 0.5;
    assert_eq!(get_flower_phase(&f), FlowerPhase::BloomPop);
    f.bloom_pop = 0.0;

    f.pollen = 12.0;
    f.layers = 1;
    assert_eq!(get_flower_phase(&f), FlowerPhase::Mid);

    f.pollen = 4.0;
    f.layers = 1;
    assert_eq!(get_flower_phase(&f), FlowerPhase::Low);

    f.pollen = 0.0;
    f.layers = 0;
    f.regrow_timer = 5.0;
    assert_eq!(get_flower_phase(&f), FlowerPhase::Empty);
    f.regrow_timer = 3.0;
    assert_eq!(get_flower_phase(&f), FlowerPhase::Sprout);
    f.regrow_timer = 1.0;
    assert_eq!(get_flower_phase(&f), FlowerPhase::Bud);

    assert_eq!(
        get_flower_phase_sprite_key(
            FlowerStyle::Rose,
            PollenColor::Red,
            2,
            FlowerSpecialType::Golden,
            FlowerPhase::Empty
        ),
        "empty_dandelion_k2"
    );
    assert_eq!(
        get_flower_phase_sprite_key(
            FlowerStyle::Rose,
            PollenColor::Red,
            1,
            FlowerSpecialType::Golden,
            FlowerPhase::Full
        ),
        "full_golden_dandelion_white_k1"
    );
    assert_eq!(
        get_flower_phase_sprite_key(
            FlowerStyle::BlueFlower,
            PollenColor::Blue,
            0,
            FlowerSpecialType::Rich,
            FlowerPhase::Mid
        ),
        "mid_rich_blue_flower_blue_k0"
    );
}

#[test]
fn builds_non_empty_3d_meshes_for_all_styles_and_phases() {
    let styles = [
        FlowerStyle::Dandelion,
        FlowerStyle::Sunflower,
        FlowerStyle::Mushroom,
        FlowerStyle::BlueFlower,
        FlowerStyle::Clover,
        FlowerStyle::Spider,
        FlowerStyle::Strawberry,
        FlowerStyle::Bamboo,
        FlowerStyle::Pineapple,
        FlowerStyle::Stump,
        FlowerStyle::Pumpkin,
        FlowerStyle::PineTree,
        FlowerStyle::Cactus,
        FlowerStyle::Rose,
        FlowerStyle::Coconut,
        FlowerStyle::MountainTop,
        FlowerStyle::Pepper,
    ];
    for style in styles {
        for phase in [
            FlowerPhase::Empty,
            FlowerPhase::Sprout,
            FlowerPhase::Bud,
            FlowerPhase::Low,
            FlowerPhase::Mid,
            FlowerPhase::Full,
            FlowerPhase::BloomPop,
        ] {
            let mesh = build_flower_mesh_for_spec(
                style,
                PollenColor::Blue,
                2,
                FlowerSpecialType::Normal,
                phase,
            );
            assert!(
                mesh.count_vertices() > 12,
                "empty mesh for {:?} {:?}",
                style,
                phase
            );
        }
    }
}

#[test]
fn phase_and_layer_scales_are_clearly_differentiated() {
    let mut f = sample_flower();
    let s_full_3 = compute_flower_scale(&f, FlowerPhase::Full, false);
    f.layers = 1;
    f.pollen = 30.0;
    let s_full_1 = compute_flower_scale(&f, FlowerPhase::Full, false);
    assert!(s_full_3 > s_full_1);

    f.pollen = 15.0;
    let s_mid = compute_flower_scale(&f, FlowerPhase::Mid, false);
    f.pollen = 4.0;
    let s_low = compute_flower_scale(&f, FlowerPhase::Low, false);
    let s_empty = compute_flower_scale(&f, FlowerPhase::Empty, false);
    let s_sprout = compute_flower_scale(&f, FlowerPhase::Sprout, false);
    let s_bud = compute_flower_scale(&f, FlowerPhase::Bud, false);

    assert!(s_empty < s_sprout);
    assert!(s_sprout < s_bud);
    assert!(s_low < s_mid);
    assert!(s_mid < s_full_1);
}

#[test]
fn high_layer_flowers_build_denser_3d_meshes() {
    let single_layer = build_flower_mesh_for_spec_layered(
        FlowerStyle::Pepper,
        PollenColor::Red,
        1,
        FlowerSpecialType::Normal,
        FlowerPhase::Full,
        1,
    );
    let five_layer = build_flower_mesh_for_spec_layered(
        FlowerStyle::Pepper,
        PollenColor::Red,
        1,
        FlowerSpecialType::Normal,
        FlowerPhase::Full,
        5,
    );
    assert!(five_layer.count_vertices() > single_layer.count_vertices());
}

#[test]
fn full_phase_flowers_have_flat_uniform_step_height_and_flush_width() {
    let f = sample_flower();
    let y_full = compute_flower_step_y_scale(&f, FlowerPhase::Full);
    assert!((y_full - 1.0).abs() < 1e-4);
    assert!(THEME.scales.flower_cube_width_sim >= 36.0);
}

#[test]
fn flower_block_maps_sprite_uv_only_to_top_face() {
    for layers in [1u32, 5] {
        let mesh = build_flower_mesh_for_spec_layered(
            FlowerStyle::Sunflower,
            PollenColor::White,
            1,
            FlowerSpecialType::Normal,
            FlowerPhase::Full,
            layers,
        );
        let uvs = mesh
            .attribute(Mesh::ATTRIBUTE_UV_0)
            .expect("uv0")
            .as_float2()
            .expect("float2");
        let normals = mesh
            .attribute(Mesh::ATTRIBUTE_NORMAL)
            .expect("normals")
            .as_float3()
            .expect("float3");
        let mut top_sprite_uvs = 0usize;
        let mut side_white_uvs = 0usize;
        for (uv, n) in uvs.iter().zip(normals.iter()) {
            let is_white_uv = (uv[0] - 0.992).abs() < 1e-3 && (uv[1] - 0.992).abs() < 1e-3;
            if n[1] > 0.99 && (n[0].abs() + n[2].abs()) < 0.05 && !is_white_uv {
                top_sprite_uvs += 1;
            } else {
                assert!(is_white_uv, "stepped/side/bottom vertex should carry white_uv");
                side_white_uvs += 1;
            }
        }
        assert_eq!(top_sprite_uvs, 4);
        assert!(side_white_uvs >= 20);
    }
}

#[test]
fn flower_grid_parity_y_separates_orthogonal_and_diagonal_neighbors() {
    let cell = CHUNK_SIZE / (FLOWERS_GRID as f64);
    let y00 = compute_flower_grid_parity_y(0.0, 0.0);
    let y10 = compute_flower_grid_parity_y(cell, 0.0);
    let y01 = compute_flower_grid_parity_y(0.0, cell);
    let y11 = compute_flower_grid_parity_y(cell, cell);
    assert!((y00 - y10).abs() > 1e-4);
    assert!((y00 - y01).abs() > 1e-4);
    assert!((y00 - y11).abs() > 1e-4);
    assert!((y10 - y01).abs() > 1e-4);
    assert!((y10 - y11).abs() > 1e-4);
    assert!((y01 - y11).abs() > 1e-4);
}

#[test]
fn flower_top_textures_are_128x128_distinct_across_styles_and_preserve_white_corner() {
    use std::collections::HashSet;
    let all_styles = [
        FlowerStyle::Dandelion,
        FlowerStyle::Sunflower,
        FlowerStyle::Mushroom,
        FlowerStyle::BlueFlower,
        FlowerStyle::Clover,
        FlowerStyle::Spider,
        FlowerStyle::Strawberry,
        FlowerStyle::Bamboo,
        FlowerStyle::Pineapple,
        FlowerStyle::Stump,
        FlowerStyle::Pumpkin,
        FlowerStyle::PineTree,
        FlowerStyle::Cactus,
        FlowerStyle::Rose,
        FlowerStyle::Coconut,
        FlowerStyle::MountainTop,
        FlowerStyle::Pepper,
    ];
    let mut seen = HashSet::new();
    for style in all_styles {
        let bytes = generate_flower_top_texture_bytes(
            style,
            PollenColor::White,
            0,
            FlowerSpecialType::Normal,
            FlowerPhase::Full,
        );
        assert_eq!(bytes.len(), 128 * 128 * 4);
        for y in 123..128usize {
            for x in 123..128usize {
                let idx = (y * 128 + x) * 4;
                assert_eq!(&bytes[idx..idx + 4], &[255, 255, 255, 255]);
            }
        }
        assert!(seen.insert(bytes), "duplicate flower texture for {style:?}");
    }
}

#[test]
fn flower_base_spec_key_matches_canonical_sprite_key_equivalence() {
    let k1 = FlowerBaseSpecKey::from_flower(
        FlowerStyle::Rose,
        PollenColor::Red,
        5,
        FlowerSpecialType::Golden,
        FlowerPhase::Empty,
    );
    let k2 = FlowerBaseSpecKey::from_flower(
        FlowerStyle::Dandelion,
        PollenColor::Blue,
        2,
        FlowerSpecialType::Normal,
        FlowerPhase::Empty,
    );
    assert_eq!(k1, k2);

    let g1 = FlowerBaseSpecKey::from_flower(
        FlowerStyle::Rose,
        PollenColor::Red,
        1,
        FlowerSpecialType::Golden,
        FlowerPhase::Full,
    );
    let g2 = FlowerBaseSpecKey::from_flower(
        FlowerStyle::Dandelion,
        PollenColor::White,
        1,
        FlowerSpecialType::Golden,
        FlowerPhase::Full,
    );
    assert_eq!(g1, g2);
}

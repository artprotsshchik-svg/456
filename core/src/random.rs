//! Детерминированный 2D-хэш для процедурной генерации цветов и декора чанков.
//! Порт `src/game/random.ts` (1:1 побитовая 32-битная арифметика).

/// Детерминированный 2D-хэш для процедурной генерации цветов и декора чанков.
/// Возвращает число в полуинтервале `[0, 1)`.
#[inline]
pub fn hash2d(ix: i32, iy: i32) -> f64 {
    // TS-QUIRK: в TS используется `Math.imul(ix | 0, ...)` и `(a + b) | 0` (32-битное знаковое переполнение)
    // с последующим беззнаковым сдвигом `>>>`. В Rust это эквивалентно `wrapping_mul`/`wrapping_add`
    // на `i32` и логическому сдвигу через `u32`.
    let mut h = ix
        .wrapping_mul(374_761_393)
        .wrapping_add(iy.wrapping_mul(668_265_263));
    h = (h ^ ((h as u32) >> 13) as i32).wrapping_mul(1_274_126_177);
    let u = (h ^ ((h as u32) >> 16) as i32) as u32;
    (u as f64) / 4_294_967_296.0
}

#[cfg(test)]
mod tests {
    use super::hash2d;

    #[test]
    fn hash2d_is_deterministic_and_bounded_in_0_1() {
        let sample_a1 = hash2d(17, -42);
        let sample_a2 = hash2d(17, -42);
        assert_eq!(sample_a1, sample_a2);

        let mut min = 1.0_f64;
        let mut max = 0.0_f64;
        for ix in -15..=15 {
            for iy in -15..=15 {
                let v = hash2d(ix * 7 + 3, iy * 11 - 5);
                assert!(
                    (0.0..1.0).contains(&v),
                    "out-of-range hash2D value: {v}"
                );
                if v < min {
                    min = v;
                }
                if v > max {
                    max = v;
                }
            }
        }
        assert!(
            max - min > 0.7,
            "hash2D values should span most of [0, 1)"
        );
        assert_ne!(hash2d(1, 2), hash2d(2, 1));
    }

    #[test]
    fn hash2d_matches_ts_bit_exact_vectors() {
        let cases: &[(i32, i32, u32)] = &[
            (0, 0, 0),
            (17, -42, 1_840_587_372),
            (1, 2, 3_792_824_159),
            (2, 1, 4_203_579_281),
            (-1, -1, 731_167_729),
            (12345, -67890, 83_488_423),
        ];
        for &(ix, iy, expected_u32) in cases {
            let expected = (expected_u32 as f64) / 4_294_967_296.0;
            assert_eq!(hash2d(ix, iy), expected, "mismatch for ({ix}, {iy})");
        }
    }
}

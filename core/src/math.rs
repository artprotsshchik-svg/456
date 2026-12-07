//! Математические хелперы с семантикой JavaScript (1:1 с TS).

/// Эквивалент `Math.round(x)` в ECMAScript:
/// - `NaN`, `±Infinity`, `±0.0` возвращаются без изменений;
/// - значения в полуинтервале `[-0.5, 0.0)` дают `-0.0`;
/// - половинки округляются в сторону `+Infinity` (например, `-1.5 -> -1.0`, `2.5 -> 3.0`);
/// - не ломается на `0.49999999999999994` и больших нечётных целых `>= 2^52`.
#[inline]
pub fn js_round(x: f64) -> f64 {
    if !x.is_finite() || x == 0.0 {
        return x;
    }
    // TS-QUIRK: в JS `Math.round(-0.5)` возвращает `-0`, а `Math.round(x)` для
    // `[-0.5, 0)` сохраняет знак `-0.0`.
    if (-0.5..0.0).contains(&x) {
        return -0.0;
    }
    if x > 0.0 && x < 0.5 {
        return 0.0;
    }
    let f = x.floor();
    if x - f >= 0.5 {
        f + 1.0
    } else {
        f
    }
}

#[cfg(test)]
mod tests {
    use super::js_round;

    #[test]
    fn js_round_matches_ecmascript_semantics() {
        assert_eq!(js_round(0.0), 0.0);
        assert!(js_round(0.0).is_sign_positive());
        assert!(js_round(-0.0).is_sign_negative());

        assert_eq!(js_round(0.49999999999999994), 0.0);
        assert_eq!(js_round(0.5), 1.0);
        assert_eq!(js_round(2.5), 3.0);

        let neg_half = js_round(-0.5);
        assert_eq!(neg_half, 0.0);
        assert!(neg_half.is_sign_negative());

        assert_eq!(js_round(-0.5000000000000001), -1.0);
        assert_eq!(js_round(-1.5), -1.0);
        assert_eq!(js_round(-1.5000000000000002), -2.0);
        assert_eq!(js_round(-2.5), -2.0);

        assert_eq!(js_round(4_503_599_627_370_497.0), 4_503_599_627_370_497.0);
        assert_eq!(js_round(-4_503_599_627_370_497.0), -4_503_599_627_370_497.0);

        assert!(js_round(f64::NAN).is_nan());
        assert_eq!(js_round(f64::INFINITY), f64::INFINITY);
        assert_eq!(js_round(f64::NEG_INFINITY), f64::NEG_INFINITY);
    }
}

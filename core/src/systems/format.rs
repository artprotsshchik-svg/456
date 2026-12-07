//! Форматирование чисел для UI/инспекции (`src/game/systems/format.ts`).

use crate::math::js_round;
use crate::types::AppLanguage;

/// Форматирует число для заданного языка (`Ru` с `\u{00a0}`, `En` с `,`).
pub fn format_num_localized(n: f64, lang: AppLanguage) -> String {
    let rounded = js_round(n);
    if rounded.is_nan() {
        return match lang {
            AppLanguage::Ru => "не\u{00a0}число".to_string(),
            AppLanguage::En => "NaN".to_string(),
        };
    }
    // TS-QUIRK: пороги >= 1_000_000 и >= 10_000 проверяются без Math.abs(), поэтому отрицательные числа (и -Infinity) идут в ветку локали.
    if rounded >= 1_000_000.0 {
        if rounded.is_infinite() {
            return "InfinityM".to_string();
        }
        return format!("{:.1}M", rounded / 1_000_000.0);
    }
    if rounded >= 10_000.0 {
        return format!("{:.1}K", rounded / 1_000.0);
    }
    if rounded.is_infinite() {
        return "-∞".to_string();
    }

    let sep = match lang {
        AppLanguage::Ru => '\u{00a0}',
        AppLanguage::En => ',',
    };
    let negative = rounded.is_sign_negative();
    let abs_digits = format!("{:.0}", rounded.abs());
    let grouped = group_thousands(&abs_digits, sep);
    if negative {
        format!("-{grouped}")
    } else {
        grouped
    }
}

/// Форматирует число так же, как `formatNum` в TS (`M`, `K` и разделитель разрядов `\u{00a0}` для `ru-RU`).
pub fn format_num(n: f64) -> String {
    format_num_localized(n, AppLanguage::Ru)
}

fn group_thousands(digits: &str, sep: char) -> String {
    let len = digits.len();
    if len <= 3 {
        return digits.to_string();
    }
    let mut out = String::with_capacity(len + (len - 1) / 3);
    for (idx, ch) in digits.chars().enumerate() {
        if idx > 0 && (len - idx) % 3 == 0 {
            out.push(sep);
        }
        out.push(ch);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{format_num, format_num_localized};
    use crate::types::AppLanguage;

    #[test]
    fn format_num_matches_ts_thresholds_and_ru_grouping() {
        assert_eq!(format_num(0.0), "0");
        assert_eq!(format_num(-0.1), "-0");
        assert_eq!(format_num(999.0), "999");
        assert_eq!(format_num(1000.0), "1\u{00a0}000");
        assert_eq!(format_num(9999.4), "9\u{00a0}999");
        assert_eq!(format_num(9999.6), "10.0K");
        assert_eq!(format_num(12345.0), "12.3K");
        assert_eq!(format_num(999949.0), "999.9K");
        assert_eq!(format_num(999999.6), "1.0M");
        assert_eq!(format_num(1234567.0), "1.2M");
        assert_eq!(format_num(-1500.0), "-1\u{00a0}500");
        assert_eq!(format_num(-1_000_000.0), "-1\u{00a0}000\u{00a0}000");
        assert_eq!(format_num_localized(1250.0, AppLanguage::En), "1,250");
        assert_eq!(format_num_localized(f64::NAN, AppLanguage::En), "NaN");
    }
}

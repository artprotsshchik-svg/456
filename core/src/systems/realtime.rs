//! Хелперы реального времени, кулдаунов и оффлайн-прогресса (`src/game/systems/realtime.ts`).

/// Максимальный оффлайн-прогресс по умолчанию (12 часов в секундах).
pub const DEFAULT_MAX_OFFLINE_SEC: f64 = 12.0 * 3600.0;

/// Санитизирует временную метку `now_ms` из внешнего/непроверенного `f64` (1:1 `clampNowMs`).
pub fn clamp_now_ms(now_ms: Option<f64>, fallback_ms: u64) -> u64 {
    match now_ms {
        Some(ms) if ms.is_finite() && ms >= 0.0 => ms.floor() as u64,
        _ => fallback_ms,
    }
}

/// Возвращает прошедшее время в секундах между `last_timestamp_ms` и `now_ms` (1:1 `getElapsedSeconds`).
pub fn get_elapsed_seconds(last_timestamp_ms: Option<u64>, now_ms: u64) -> f64 {
    let safe_last = last_timestamp_ms.unwrap_or(0);
    if safe_last == 0 || now_ms <= safe_last {
        return 0.0;
    }
    ((now_ms - safe_last) as f64) / 1000.0
}

/// Оставшееся время кулдауна в секундах, округлённое вверх (`ceil`) и ограниченное снизу нулём (1:1 `getRemainingSeconds`).
pub fn get_remaining_seconds(
    last_timestamp_ms: Option<u64>,
    cooldown_sec: f64,
    now_ms: u64,
) -> f64 {
    let safe_last = last_timestamp_ms.unwrap_or(0);
    if safe_last == 0 || cooldown_sec <= 0.0 {
        return 0.0;
    }
    let elapsed = get_elapsed_seconds(Some(safe_last), now_ms);
    let remaining = (cooldown_sec - elapsed).ceil();
    if remaining.is_nan() {
        f64::NAN
    } else if remaining > 0.0 {
        remaining
    } else {
        0.0
    }
}

/// Проверяет, истёк ли кулдаун (1:1 `isCooldownReady`).
pub fn is_cooldown_ready(
    last_timestamp_ms: Option<u64>,
    cooldown_sec: f64,
    now_ms: u64,
) -> bool {
    get_remaining_seconds(last_timestamp_ms, cooldown_sec, now_ms) <= 0.0
}

/// Вычисляет длительность оффлайн-прогресса в секундах с верхним порогом `max_offline_sec` (1:1 `computeOfflineElapsedSeconds`).
pub fn compute_offline_elapsed_seconds(
    last_saved_at_ms: Option<u64>,
    now_ms: u64,
    max_offline_sec: f64,
) -> f64 {
    let elapsed = get_elapsed_seconds(last_saved_at_ms, now_ms);
    if elapsed <= 0.0 {
        return 0.0;
    }
    if max_offline_sec.is_nan() {
        return f64::NAN;
    }
    let capped_max = if max_offline_sec > 0.0 {
        max_offline_sec
    } else {
        0.0
    };
    capped_max.min(elapsed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn phase_0_realtime_helpers_match_logic_test() {
        // Из `src/game/logic.test.ts` L1008-1014
        assert_eq!(clamp_now_ms(Some(-5.0), 100), 100);
        assert_eq!(clamp_now_ms(Some(1234.9), 0), 1234);
        assert_eq!(get_elapsed_seconds(Some(1000), 6000), 5.0);
        assert_eq!(get_elapsed_seconds(Some(6000), 1000), 0.0);
        assert_eq!(get_remaining_seconds(Some(1000), 30.0, 11_000), 20.0);
        assert!(is_cooldown_ready(Some(1000), 30.0, 31_000));
        assert_eq!(
            compute_offline_elapsed_seconds(Some(1_000), 100_000_000, 3600.0),
            3600.0
        );
    }

    #[test]
    fn realtime_edge_cases() {
        assert_eq!(clamp_now_ms(None, 55), 55);
        assert_eq!(clamp_now_ms(Some(f64::NAN), 55), 55);
        assert_eq!(clamp_now_ms(Some(f64::INFINITY), 55), 55);
        assert_eq!(get_elapsed_seconds(None, 5000), 0.0);
        assert_eq!(get_elapsed_seconds(Some(0), 5000), 0.0);
        assert_eq!(get_remaining_seconds(None, 30.0, 5000), 0.0);
        assert_eq!(get_remaining_seconds(Some(1000), 0.0, 5000), 0.0);
        assert_eq!(get_remaining_seconds(Some(1000), 10.0, 1500), 10.0);
        assert!(!is_cooldown_ready(Some(1000), 10.0, 10_999));
        assert!(is_cooldown_ready(Some(1000), 10.0, 11_000));
        assert_eq!(
            compute_offline_elapsed_seconds(Some(1_000), 100_000_000, DEFAULT_MAX_OFFLINE_SEC),
            43_200.0
        );
        assert_eq!(
            compute_offline_elapsed_seconds(Some(1_000), 6_000, DEFAULT_MAX_OFFLINE_SEC),
            5.0
        );
    }
}

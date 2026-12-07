//! Giới hạn tần suất theo cửa sổ cố định 60 giây (GĐ1d23, FR-002, Q-028).
//! Bộ đếm nằm trong bộ nhớ tiến trình; khởi động lại thì đếm lại (spec mục 12).
use std::collections::HashMap;
use std::sync::Mutex;
use time::OffsetDateTime;

pub const WINDOW_SECONDS: i64 = 60;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RateClass {
    /// Đăng nhập, đăng ký bằng lời mời, MFA, cấp token, phát lời mời — theo IP.
    Auth,
    /// Thao tác ghi thường — theo người dùng.
    Write,
    /// Gọi mô hình AI — theo người dùng.
    Ai,
    /// Tạo gói xuất — theo người dùng.
    Export,
}

impl RateClass {
    pub fn as_str(self) -> &'static str {
        match self {
            RateClass::Auth => "auth",
            RateClass::Write => "write",
            RateClass::Ai => "ai",
            RateClass::Export => "export",
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Limits {
    pub auth: u32,
    pub write: u32,
    pub ai: u32,
    pub export: u32,
}

impl Limits {
    pub fn per_minute(self, class: RateClass) -> u32 {
        match class {
            RateClass::Auth => self.auth,
            RateClass::Write => self.write,
            RateClass::Ai => self.ai,
            RateClass::Export => self.export,
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Decision {
    Allow,
    /// `retry_after` tính bằng giây (≥ 1). `first` chỉ đúng ở lần từ chối đầu tiên của cửa sổ
    /// (dùng để lấy mẫu nhật ký `rate_limited`, spec mục 5).
    Limited { retry_after: i64, first: bool },
}

#[derive(Debug, Clone, Copy)]
struct Window {
    /// Chỉ số cửa sổ = `unix_timestamp().div_euclid(60)`.
    index: i64,
    count: u32,
}

pub struct RateLimiter {
    limits: Limits,
    inner: Mutex<HashMap<(RateClass, String), Window>>,
}

impl RateLimiter {
    pub fn new(limits: Limits) -> RateLimiter {
        RateLimiter { limits, inner: Mutex::new(HashMap::new()) }
    }

    pub fn limits(&self) -> Limits {
        self.limits
    }

    pub fn check(&self, class: RateClass, key: &str, now: OffsetDateTime) -> Decision {
        let ts = now.unix_timestamp();
        let index = ts.div_euclid(WINDOW_SECONDS);
        let retry_after = (WINDOW_SECONDS - ts.rem_euclid(WINDOW_SECONDS)).max(1);
        let limit = self.limits.per_minute(class).max(1);
        let mut map = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        if map.len() > 4096 {
            map.retain(|_, w| w.index >= index);
        }
        let entry = map.entry((class, key.to_owned())).or_insert(Window { index, count: 0 });
        if entry.index != index {
            entry.index = index;
            entry.count = 0;
        }
        if entry.count >= limit {
            let first = entry.count == limit;
            if first {
                entry.count = limit + 1;
            }
            return Decision::Limited { retry_after, first };
        }
        entry.count += 1;
        Decision::Allow
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use time::Duration;

    fn at(secs: i64) -> OffsetDateTime {
        OffsetDateTime::from_unix_timestamp(secs).unwrap()
    }

    fn limiter() -> RateLimiter {
        RateLimiter::new(Limits { auth: 2, write: 3, ai: 1, export: 1 })
    }

    #[test]
    fn allows_up_to_limit_then_limits_with_retry_after() {
        let r = limiter();
        let t = at(1_000);
        assert_eq!(r.check(RateClass::Auth, "ip", t), Decision::Allow);
        assert_eq!(r.check(RateClass::Auth, "ip", t), Decision::Allow);
        assert_eq!(r.check(RateClass::Auth, "ip", t), Decision::Limited { retry_after: 20, first: true });
        assert_eq!(r.check(RateClass::Auth, "ip", t), Decision::Limited { retry_after: 20, first: false });
    }

    #[test]
    fn window_resets_and_retry_after_shrinks() {
        let r = limiter();
        let t = at(1_000);
        r.check(RateClass::Auth, "ip", t);
        r.check(RateClass::Auth, "ip", t);
        assert_eq!(r.check(RateClass::Auth, "ip", t + Duration::seconds(10)), Decision::Limited { retry_after: 10, first: true });
        assert_eq!(r.check(RateClass::Auth, "ip", t + Duration::seconds(20)), Decision::Allow);
    }

    #[test]
    fn keys_and_classes_are_separate() {
        let r = limiter();
        let t = at(1_000);
        assert_eq!(r.check(RateClass::Write, "a", t), Decision::Allow);
        assert_eq!(r.check(RateClass::Write, "b", t), Decision::Allow);
        assert_eq!(r.check(RateClass::Write, "a", t), Decision::Allow);
        assert_eq!(r.check(RateClass::Write, "a", t), Decision::Allow);
        assert_eq!(r.check(RateClass::Write, "a", t), Decision::Limited { retry_after: 20, first: true });
        assert_eq!(r.check(RateClass::Ai, "a", t), Decision::Allow);
        assert_eq!(r.check(RateClass::Ai, "a", t), Decision::Limited { retry_after: 20, first: true });
    }

    #[test]
    fn stale_keys_are_evicted_when_map_grows() {
        let r = limiter();
        let t = at(1_000);
        for i in 0..5000 {
            r.check(RateClass::Write, &format!("k{i}"), t);
        }
        // Cửa sổ sau: bản đồ được dọn, khóa mới vẫn đếm từ 0.
        let later = t + Duration::seconds(120);
        for _ in 0..3 {
            assert_eq!(r.check(RateClass::Write, "fresh", later), Decision::Allow);
        }
        assert!(matches!(r.check(RateClass::Write, "fresh", later), Decision::Limited { .. }));
    }
}

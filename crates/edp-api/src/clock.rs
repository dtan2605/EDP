//! Đồng hồ có thể thay trong test, và định dạng thời gian ISO-8601 UTC (giây) để so sánh được như chuỗi.
use std::sync::Arc;
use time::format_description::FormatItem;
use time::macros::format_description;
use time::{OffsetDateTime, PrimitiveDateTime, UtcOffset};

pub type Clock = Arc<dyn Fn() -> OffsetDateTime + Send + Sync>;

const FMT: &[FormatItem<'static>] = format_description!("[year]-[month]-[day]T[hour]:[minute]:[second]Z");

pub fn system_clock() -> Clock {
    Arc::new(OffsetDateTime::now_utc)
}

pub fn fmt(t: OffsetDateTime) -> String {
    t.to_offset(UtcOffset::UTC).format(FMT).expect("định dạng thời gian cố định")
}

pub fn parse(s: &str) -> Option<OffsetDateTime> {
    PrimitiveDateTime::parse(s, FMT).ok().map(|p| p.assume_utc())
}

use chrono::{DateTime, FixedOffset, TimeZone, Utc};

pub const BULAN: [&str; 12] = [
    "Januari",
    "Februari",
    "Maret",
    "April",
    "Mei",
    "Juni",
    "Juli",
    "Agustus",
    "September",
    "Oktober",
    "November",
    "Desember",
];

pub fn wib_offset() -> FixedOffset {
    FixedOffset::east_opt(7 * 3600).expect("offset WIB selalu valid")
}

pub fn wib_datetime(epoch: i64) -> DateTime<FixedOffset> {
    Utc.timestamp_opt(epoch, 0)
        .single()
        .expect("epoch valid")
        .with_timezone(&wib_offset())
}

pub fn indonesian_date(epoch: i64) -> String {
    let dt = wib_datetime(epoch);
    format!(
        "{} {} {}",
        dt.day(),
        BULAN[dt.month() as usize - 1],
        dt.year()
    )
}

pub fn indonesian_date_now() -> String {
    let now = Utc::now().timestamp();
    indonesian_date(now)
}

pub fn fmt_dur(seconds: i64) -> String {
    let seconds = seconds.max(0);
    let h = seconds / 3600;
    let rem = seconds % 3600;
    let m = rem / 60;
    let s = rem % 60;
    if h >= 24 {
        let d = h / 24;
        let h = h % 24;
        return format!("{d} hari {h} jam {m} menit");
    }
    if h > 0 {
        return format!("{h} jam {m} menit");
    }
    if m > 0 {
        return format!("{m} menit {s} detik");
    }
    format!("{s} detik")
}

pub fn fmt_short(seconds: i64) -> String {
    let seconds = seconds.max(0);
    let d = seconds / 86400;
    let rem = seconds % 86400;
    let h = rem / 3600;
    let rem = rem % 3600;
    let m = rem / 60;
    let s = rem % 60;
    if d > 0 {
        return format!("{d} hari {h}j");
    }
    if h > 0 {
        return format!("{h}j {m}m");
    }
    if m > 0 {
        return format!("{m}m {s}d");
    }
    format!("{s}d")
}

pub fn fmt_session(seconds: i64) -> String {
    let seconds = seconds.max(0);
    let h = seconds / 3600;
    let rem = seconds % 3600;
    let m = rem / 60;
    let d = h / 24;
    let h = h % 24;
    if d > 0 {
        return format!("{d} hari {h} jam {m} menit");
    }
    format!("{h} jam {m} menit")
}

pub fn milestone_label(ms: i64) -> String {
    if ms >= 86400 {
        return format!("{} HARI", ms / 86400);
    }
    if ms >= 3600 {
        return format!("{} JAM", ms / 3600);
    }
    format!("{} MENIT", ms / 60)
}

use chrono::Datelike;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dur_matches_python() {
        assert_eq!(fmt_dur(45), "45 detik");
        assert_eq!(fmt_dur(125), "2 menit 5 detik");
        assert_eq!(fmt_dur(3600), "1 jam 0 menit");
        assert_eq!(fmt_dur(90061), "1 hari 1 jam 1 menit");
        assert_eq!(fmt_dur(0), "0 detik");
    }

    #[test]
    fn short_matches_python() {
        assert_eq!(fmt_short(45), "45d");
        assert_eq!(fmt_short(125), "2m 5d");
        assert_eq!(fmt_short(3661), "1j 1m");
        assert_eq!(fmt_short(90061), "1 hari 1j");
    }

    #[test]
    fn session_matches_python() {
        assert_eq!(fmt_session(11 * 3600 + 26 * 60), "11 jam 26 menit");
        assert_eq!(fmt_session(90061), "1 hari 1 jam 1 menit");
    }

    #[test]
    fn label_matches_python() {
        assert_eq!(milestone_label(3600), "1 JAM");
        assert_eq!(milestone_label(86400), "1 HARI");
        assert_eq!(milestone_label(2592000), "30 HARI");
    }

    #[test]
    fn date_matches_anchor() {
        assert_eq!(indonesian_date(1795020485), "18 November 2026");
        assert_eq!(indonesian_date(1796922840), "11 Desember 2026");
    }
}

//! Read only the active Claude Desktop organization's local quota samples.
//! No login, refresh, decryption, or network fallback.
use super::{PollError, UsageData, UsageSection};
use serde::Deserialize;
use std::path::Path;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const MAX_AGE: Duration = Duration::from_secs(20 * 60);

#[derive(Deserialize)]
struct Desktop {
    #[serde(rename = "lastKnownAccountUuid")]
    account: String,
    #[serde(rename = "lastActiveOrgUuid")]
    org: String,
}

#[derive(Deserialize)]
struct History {
    version: u32,
    samples: Vec<Sample>,
}

#[derive(Deserialize)]
struct Sample {
    t: u64,
    org: String,
    u: Buckets,
}

#[derive(Deserialize)]
struct Buckets {
    fh: Option<f64>,
    sd: Option<f64>,
}

pub(crate) fn matches(path: &Path) -> bool {
    path.file_name()
        .is_some_and(|s| s == "plan-usage-history.json")
}

fn active(path: &Path) -> Option<Desktop> {
    let file = std::fs::File::open(path.with_file_name("config.json")).ok()?;
    let info: Desktop = serde_json::from_reader(std::io::BufReader::new(file)).ok()?;
    (!info.org.trim().is_empty() && !info.account.trim().is_empty()).then_some(info)
}

pub(super) fn identity(path: &Path) -> Option<String> {
    Some(crate::accounts::fingerprint(&active(path)?.account))
}

pub(super) fn signature(path: &Path) -> String {
    let scope = active(path)
        .map(|d| crate::accounts::fingerprint(&format!("{}:{}", d.account, d.org)))
        .unwrap_or_default();
    format!("{}-{scope}", crate::accounts::file_signature(path))
}

pub(super) fn read(path: &Path) -> Result<UsageData, PollError> {
    let info = active(path).ok_or(PollError::NoCredentials)?;
    let file = std::fs::File::open(path).map_err(|_| PollError::NoCredentials)?;
    let history: History = serde_json::from_reader(std::io::BufReader::new(file))
        .map_err(|_| PollError::UnexpectedResponse)?;
    latest(history, &info.org, SystemTime::now())
}

fn latest(history: History, org: &str, now: SystemTime) -> Result<UsageData, PollError> {
    if history.version != 2 {
        return Err(PollError::UnexpectedResponse);
    }
    let sample = history
        .samples
        .into_iter()
        .filter(|s| s.org == org)
        .max_by_key(|s| s.t)
        .ok_or(PollError::NoCredentials)?;
    let time = UNIX_EPOCH
        .checked_add(Duration::from_millis(sample.t))
        .ok_or(PollError::UnexpectedResponse)?;
    let age = now
        .duration_since(time)
        .map_err(|_| PollError::UnexpectedResponse)?;
    let section = |value: Option<f64>| match value {
        Some(percentage) if (0.0..=100.0).contains(&percentage) => Ok(UsageSection {
            available: true,
            percentage,
            resets_at: None,
        }),
        None => Ok(UsageSection::default()),
        _ => Err(PollError::UnexpectedResponse),
    };
    if sample.u.fh.is_none() && sample.u.sd.is_none() {
        return Err(PollError::UnexpectedResponse);
    }
    Ok(UsageData {
        desktop_sample: Some(time),
        session: section(sample.u.fh)?,
        weekly: section(sample.u.sd)?,
        stale: age > MAX_AGE,
        ..Default::default()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sample() -> History {
        serde_json::from_str(r#"{"version":2,"samples":[{"t":3000,"org":"other","u":{"fh":85}},{"t":2000,"org":"active","u":{"fh":0,"sd":29}},{"t":1000,"org":"active","u":{"fh":70}}]}"#).unwrap()
    }
    #[test]
    fn only_latest_active_organization_and_no_synthetic_reset() {
        let data = latest(sample(), "active", UNIX_EPOCH + Duration::from_secs(3)).unwrap();
        assert!(data.session.available && !data.stale);
        assert_eq!(data.session.percentage, 0.0);
        assert_eq!(data.weekly.percentage, 29.0);
        assert!(data.weekly.resets_at.is_none());
        assert_eq!(
            data.desktop_sample,
            Some(UNIX_EPOCH + Duration::from_secs(2))
        );
        assert!(
            latest(sample(), "active", UNIX_EPOCH + Duration::from_secs(1300))
                .unwrap()
                .stale
        );
    }
    #[test]
    fn unknown_organization_future_invalid_and_unknown_format_fail_closed() {
        let now = UNIX_EPOCH + Duration::from_secs(5);
        assert!(latest(sample(), "missing", now).is_err());
        assert!(latest(sample(), "active", UNIX_EPOCH).is_err());
        let mut h = sample();
        h.samples[1].u.sd = Some(-2.0);
        assert!(latest(h, "active", now).is_err());
        let mut h = sample();
        h.version = 3;
        assert!(latest(h, "active", now).is_err());
    }
    #[test]
    fn desktop_scope_change_invalidates_cached_sample() {
        let dir = tempfile::tempdir().unwrap();
        let config = dir.path().join("config.json");
        let path = dir.path().join("plan-usage-history.json");
        std::fs::write(
            &path,
            r#"{"version":2,"samples":[{"t":1000,"org":"a","u":{"sd":17}}]}"#,
        )
        .unwrap();
        assert!(read(&path).is_err());
        std::fs::write(
            &config,
            r#"{"lastKnownAccountUuid":"one","lastActiveOrgUuid":"a"}"#,
        )
        .unwrap();
        let before = signature(&path);
        let data = read(&path).unwrap();
        assert!(!data.session.available && data.weekly.available);
        std::fs::write(
            &config,
            r#"{"lastKnownAccountUuid":"one","lastActiveOrgUuid":"b"}"#,
        )
        .unwrap();
        assert_ne!(before, signature(&path));
        assert!(read(&path).is_err());
    }
}

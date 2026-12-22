//! The only crate that exposes the mobile API (UniFFI).

uniffi::setup_scaffolding!("rustoon");

mod app;
mod types;

pub use app::RustoonCore;
pub use types::{ApiError, ChapterInfo, ContentInfo, ContentRef, Progress};

/// Version of the exported mobile API. Bump on breaking changes.
pub const API_VERSION: u32 = 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum HealthStatus {
    Ok,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct HealthReport {
    pub status: HealthStatus,
    pub core_version: String,
    pub api_version: u32,
}

/// Cheap call used by the platform apps to prove the bridge works.
#[uniffi::export]
pub fn health_check() -> HealthReport {
    HealthReport {
        status: HealthStatus::Ok,
        core_version: env!("CARGO_PKG_VERSION").to_owned(),
        api_version: API_VERSION,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn health_check_reports_ok() {
        let report = health_check();
        assert_eq!(report.status, HealthStatus::Ok);
        assert_eq!(report.api_version, API_VERSION);
        assert!(!report.core_version.is_empty());
    }
}

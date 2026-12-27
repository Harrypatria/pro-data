//! Deterministic validation primitives.
//! This crate intentionally does not infer that unimplemented checks passed.

use senior_data_core::Severity;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationIssue {
    pub code: String,
    pub severity: Severity,
    pub message: String,
    pub check_id: String,
    pub evidence_refs: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationReport {
    pub status: String,
    pub issues: Vec<ValidationIssue>,
    pub checks_run: Vec<String>,
    pub checks_not_run: Vec<String>,
}

impl ValidationReport {
    pub fn from_issues(
        issues: Vec<ValidationIssue>,
        checks_run: Vec<String>,
        checks_not_run: Vec<String>,
    ) -> Self {
        let blocked = issues.iter().any(|i| i.severity == Severity::Blocked);
        let warning = issues.iter().any(|i| i.severity == Severity::Warning);
        let status = if blocked {
            "blocked"
        } else if warning || !checks_not_run.is_empty() {
            "warning"
        } else {
            "passed"
        };
        Self {
            status: status.into(),
            issues,
            checks_run,
            checks_not_run,
        }
    }
}

/// Validates only the supplied, deterministic project-manifest invariants.
/// File contents, SQL safety, privacy, and statistical assumptions need
/// dedicated validators and must not be inferred from this function.
pub fn validate_required_text(name: &str, value: &str) -> Result<(), String> {
    if value.trim().is_empty() {
        Err(format!("{name} must not be empty"))
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_required_text_fails() {
        assert!(validate_required_text("objective", "  ").is_err());
    }

    #[test]
    fn unrun_checks_prevent_green_status() {
        let report =
            ValidationReport::from_issues(vec![], vec!["manifest".into()], vec!["privacy".into()]);
        assert_eq!(report.status, "warning");
    }

    #[test]
    fn blocked_issue_takes_precedence_over_warning() {
        let issue = ValidationIssue {
            code: "missing_consent".into(),
            severity: Severity::Blocked,
            message: "Consent evidence is required".into(),
            check_id: "privacy.consent".into(),
            evidence_refs: vec![],
        };
        let report = ValidationReport::from_issues(vec![issue], vec!["manifest".into()], vec![]);
        assert_eq!(report.status, "blocked");
    }

    #[test]
    fn warning_issue_prevents_passed_status() {
        let issue = ValidationIssue {
            code: "small_sample".into(),
            severity: Severity::Warning,
            message: "Sample size is limited".into(),
            check_id: "statistics.sample_size".into(),
            evidence_refs: vec![],
        };
        let report = ValidationReport::from_issues(vec![issue], vec!["manifest".into()], vec![]);
        assert_eq!(report.status, "warning");
    }

    #[test]
    fn all_checks_run_without_issues_can_pass() {
        let report =
            ValidationReport::from_issues(vec![], vec!["manifest".into(), "schema".into()], vec![]);
        assert_eq!(report.status, "passed");
    }
}

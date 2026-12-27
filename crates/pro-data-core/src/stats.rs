//! Deterministic statistical checks on CSV records.
//!
//! Each check names its assumptions, states what it rejects, and returns an
//! explicit status: Passed, Warning, Blocked, or NotRun. The caller must treat
//! Blocked and NotRun as absence of evidence, not as proof of correctness.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum StatCheckStatus {
    Passed,
    Warning,
    Blocked,
    NotRun,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StatOutcome {
    pub column: String,
    pub check: String,
    pub status: StatCheckStatus,
    pub assumptions: Vec<String>,
    pub detail: String,
    pub statistic: Option<f64>,
}

const MIN_SAMPLE: usize = 8;

fn column_index(headers: &[String], name: &str) -> Option<usize> {
    headers.iter().position(|h| h == name)
}

fn parse_numeric(cell: &str) -> Option<f64> {
    let t = cell.trim();
    if t.is_empty() {
        return None;
    }
    t.parse::<f64>().ok()
}

fn collect_numeric(records: &[Vec<String>], idx: usize) -> (Vec<f64>, usize) {
    let mut vals = Vec::new();
    let mut parsed_failures = 0usize;
    for row in records {
        if idx >= row.len() {
            continue;
        }
        let cell = &row[idx];
        if cell.trim().is_empty() {
            continue;
        }
        match parse_numeric(cell) {
            Some(v) if v.is_finite() => vals.push(v),
            _ => parsed_failures += 1,
        }
    }
    (vals, parsed_failures)
}

fn mean(xs: &[f64]) -> f64 {
    xs.iter().sum::<f64>() / xs.len() as f64
}

fn sample_variance(xs: &[f64]) -> f64 {
    let m = mean(xs);
    let n = xs.len() as f64;
    xs.iter().map(|x| (x - m).powi(2)).sum::<f64>() / (n - 1.0)
}

fn sample_std(xs: &[f64]) -> f64 {
    sample_variance(xs).sqrt()
}

fn blocked(column: &str, check: &str, detail: &str, assumptions: Vec<String>) -> StatOutcome {
    StatOutcome {
        column: column.into(),
        check: check.into(),
        status: StatCheckStatus::Blocked,
        assumptions,
        detail: detail.into(),
        statistic: None,
    }
}

/// Finite-sample check: at least MIN_SAMPLE finite values present.
pub fn check_sample_size(column: &str, records: &[Vec<String>], idx: usize) -> StatOutcome {
    let (vals, bad) = collect_numeric(records, idx);
    let assumptions = vec![
        format!("Minimum of {MIN_SAMPLE} finite numeric values required"),
        "Non-numeric cells and blanks are excluded".into(),
    ];
    if bad > 0 {
        return StatOutcome {
            column: column.into(),
            check: "sample_size".into(),
            status: StatCheckStatus::Warning,
            assumptions,
            detail: format!("{} cell(s) failed to parse as finite numbers", bad),
            statistic: Some(vals.len() as f64),
        };
    }
    if vals.len() < MIN_SAMPLE {
        return blocked(
            column,
            "sample_size",
            &format!(
                "Only {} finite value(s); need at least {MIN_SAMPLE}",
                vals.len()
            ),
            assumptions,
        );
    }
    StatOutcome {
        column: column.into(),
        check: "sample_size".into(),
        status: StatCheckStatus::Passed,
        assumptions,
        detail: format!("{} finite value(s)", vals.len()),
        statistic: Some(vals.len() as f64),
    }
}

/// Descriptive summary: mean, sample std (n-1), min, max. Reports Blocked if
/// sample too small or variance is zero (std undefined for scale comparisons).
pub fn check_descriptive(column: &str, records: &[Vec<String>], idx: usize) -> StatOutcome {
    let (vals, _) = collect_numeric(records, idx);
    let assumptions = vec![
        "Finite numeric values only; blanks excluded".into(),
        "Sample standard deviation uses Bessel correction (n-1)".into(),
    ];
    if vals.len() < MIN_SAMPLE {
        return blocked(
            column,
            "descriptive",
            &format!(
                "Only {} finite value(s); need at least {MIN_SAMPLE}",
                vals.len()
            ),
            assumptions,
        );
    }
    let m = mean(&vals);
    let s = sample_std(&vals);
    let (min, max) = vals
        .iter()
        .copied()
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), v| {
            (lo.min(v), hi.max(v))
        });
    if s == 0.0 {
        return StatOutcome {
            column: column.into(),
            check: "descriptive".into(),
            status: StatCheckStatus::Warning,
            assumptions,
            detail: format!("Zero variance; all {} value(s) equal {}", vals.len(), m),
            statistic: Some(0.0),
        };
    }
    StatOutcome {
        column: column.into(),
        check: "descriptive".into(),
        status: StatCheckStatus::Passed,
        assumptions,
        detail: format!(
            "n={}, mean={:.6}, sd={:.6}, min={}, max={}",
            vals.len(),
            m,
            s,
            min,
            max
        ),
        statistic: Some(m),
    }
}

/// IQR outlier count using Tukey's 1.5*IQR rule.
pub fn check_outliers_iqr(column: &str, records: &[Vec<String>], idx: usize) -> StatOutcome {
    let (mut vals, _) = collect_numeric(records, idx);
    let assumptions = vec![
        "Tukey 1.5*IQR rule; sensitive to skew".into(),
        "Reports count, does not label points as errors".into(),
    ];
    if vals.len() < MIN_SAMPLE {
        return blocked(
            column,
            "outliers_iqr",
            &format!(
                "Only {} finite value(s); need at least {MIN_SAMPLE}",
                vals.len()
            ),
            assumptions,
        );
    }
    vals.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let q = |p: f64| -> f64 {
        let pos = p * (vals.len() as f64 - 1.0);
        let lo = pos.floor() as usize;
        let hi = pos.ceil() as usize;
        if lo == hi {
            vals[lo]
        } else {
            let frac = pos - lo as f64;
            vals[lo] * (1.0 - frac) + vals[hi] * frac
        }
    };
    let q1 = q(0.25);
    let q3 = q(0.75);
    let iqr = q3 - q1;
    let lower = q1 - 1.5 * iqr;
    let upper = q3 + 1.5 * iqr;
    let n_out = vals.iter().filter(|&&v| v < lower || v > upper).count();
    let status = if n_out == 0 {
        StatCheckStatus::Passed
    } else {
        StatCheckStatus::Warning
    };
    StatOutcome {
        column: column.into(),
        check: "outliers_iqr".into(),
        status,
        assumptions,
        detail: format!(
            "q1={:.6}, q3={:.6}, iqr={:.6}, lower={:.6}, upper={:.6}, outliers={}",
            q1, q3, iqr, lower, upper, n_out
        ),
        statistic: Some(n_out as f64),
    }
}

/// Run the full battery on each requested column. If `columns` is empty, runs
/// on every column that parses as numeric for at least MIN_SAMPLE records.
pub fn run_checks(
    headers: &[String],
    records: &[Vec<String>],
    columns: &[String],
) -> Vec<StatOutcome> {
    let targets: Vec<(String, usize)> = if columns.is_empty() {
        headers
            .iter()
            .enumerate()
            .filter(|(i, _)| collect_numeric(records, *i).0.len() >= MIN_SAMPLE)
            .map(|(i, h)| (h.clone(), i))
            .collect()
    } else {
        columns
            .iter()
            .filter_map(|c| column_index(headers, c).map(|i| (c.clone(), i)))
            .collect()
    };
    let mut out = Vec::new();
    if targets.is_empty() {
        return out;
    }
    for (name, idx) in targets {
        out.push(check_sample_size(&name, records, idx));
        out.push(check_descriptive(&name, records, idx));
        out.push(check_outliers_iqr(&name, records, idx));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rows(xs: &[f64]) -> Vec<Vec<String>> {
        xs.iter().map(|v| vec![v.to_string()]).collect()
    }

    #[test]
    fn descriptive_passes_on_well_sized_sample() {
        let data = rows(&[1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]);
        let out = check_descriptive("x", &data, 0);
        assert_eq!(out.status, StatCheckStatus::Passed);
        assert!((out.statistic.unwrap() - 4.5).abs() < 1e-9);
    }

    #[test]
    fn small_sample_is_blocked_not_falsely_passed() {
        let data = rows(&[1.0, 2.0, 3.0]);
        let out = check_descriptive("x", &data, 0);
        assert_eq!(out.status, StatCheckStatus::Blocked);
    }

    #[test]
    fn non_numeric_cells_produce_warning_and_do_not_crash() {
        let records: Vec<Vec<String>> = ["1", "two", "3", "4", "5", "6", "7", "8", "9"]
            .into_iter()
            .map(|s| vec![s.to_string()])
            .collect();
        let out = check_sample_size("x", &records, 0);
        assert_eq!(out.status, StatCheckStatus::Warning);
    }

    #[test]
    fn zero_variance_is_warning_not_passed() {
        let data = rows(&[2.0; 10]);
        let out = check_descriptive("x", &data, 0);
        assert_eq!(out.status, StatCheckStatus::Warning);
    }

    #[test]
    fn iqr_flags_a_clear_outlier() {
        let mut xs = vec![10.0_f64; 20];
        xs.push(1000.0);
        let data = rows(&xs);
        let out = check_outliers_iqr("x", &data, 0);
        assert_eq!(out.status, StatCheckStatus::Warning);
        assert_eq!(out.statistic.unwrap() as i64, 1);
    }

    #[test]
    fn run_checks_returns_empty_when_no_numeric_columns() {
        let headers = vec!["name".to_string()];
        let data: Vec<Vec<String>> = vec![vec!["alice".into()], vec!["bob".into()]];
        let out = run_checks(&headers, &data, &[]);
        assert!(out.is_empty());
    }
}

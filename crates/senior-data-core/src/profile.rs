//! Deterministic CSV profiling: dimensions, inferred schema, missingness,
//! duplicates, candidate ID columns, and basic numeric distributions.
//! Inference is heuristic; call sites must treat these as hypotheses.

use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum InferredType {
    Integer,
    Float,
    Boolean,
    Date,
    String,
    Empty,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NumericSummary {
    pub count: usize,
    pub min: f64,
    pub max: f64,
    pub mean: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ColumnProfile {
    pub name: String,
    pub index: usize,
    pub inferred_type: InferredType,
    pub missing: usize,
    pub distinct: usize,
    pub type_anomalies: usize,
    pub is_candidate_id: bool,
    pub numeric: Option<NumericSummary>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Profile {
    pub rows: usize,
    pub columns: usize,
    pub duplicate_rows: usize,
    pub columns_profile: Vec<ColumnProfile>,
    pub candidate_id_columns: Vec<String>,
}

fn is_missing(s: &str) -> bool {
    let t = s.trim();
    t.is_empty()
        || t.eq_ignore_ascii_case("na")
        || t.eq_ignore_ascii_case("n/a")
        || t.eq_ignore_ascii_case("null")
        || t.eq_ignore_ascii_case("none")
}

fn classify(s: &str) -> InferredType {
    let t = s.trim();
    if t.is_empty() {
        return InferredType::Empty;
    }
    if t.parse::<i64>().is_ok() {
        return InferredType::Integer;
    }
    if t.parse::<f64>().is_ok() {
        return InferredType::Float;
    }
    let lower = t.to_ascii_lowercase();
    if matches!(lower.as_str(), "true" | "false") {
        return InferredType::Boolean;
    }
    if looks_like_date(t) {
        return InferredType::Date;
    }
    InferredType::String
}

fn looks_like_date(s: &str) -> bool {
    // ISO 8601 date (YYYY-MM-DD) prefix only; avoid locale guessing.
    if s.len() < 10 {
        return false;
    }
    let b = s.as_bytes();
    b[4] == b'-'
        && b[7] == b'-'
        && b[..4].iter().all(|c| c.is_ascii_digit())
        && b[5..7].iter().all(|c| c.is_ascii_digit())
        && b[8..10].iter().all(|c| c.is_ascii_digit())
}

fn majority_type(counts: &HashMap<InferredType, usize>) -> InferredType {
    // Prefer concrete types over Empty; promote Integer to Float if any Float present.
    let mut best = InferredType::String;
    let mut best_n = 0usize;
    for (ty, n) in counts {
        if *ty == InferredType::Empty {
            continue;
        }
        if *n > best_n {
            best = *ty;
            best_n = *n;
        }
    }
    if best == InferredType::Integer && counts.get(&InferredType::Float).copied().unwrap_or(0) > 0 {
        return InferredType::Float;
    }
    if best_n == 0 {
        return InferredType::Empty;
    }
    best
}

pub fn profile_records(headers: &[String], records: &[Vec<String>]) -> Profile {
    let cols = headers.len();
    let rows = records.len();

    // Duplicate row count.
    let mut seen: HashSet<Vec<String>> = HashSet::with_capacity(rows);
    let mut duplicate_rows = 0usize;
    for r in records {
        if !seen.insert(r.clone()) {
            duplicate_rows += 1;
        }
    }

    let mut columns_profile: Vec<ColumnProfile> = Vec::with_capacity(cols);
    for (i, name) in headers.iter().enumerate() {
        let mut missing = 0usize;
        let mut distinct: HashSet<String> = HashSet::new();
        let mut counts: HashMap<InferredType, usize> = HashMap::new();
        for r in records {
            let v = r.get(i).map(String::as_str).unwrap_or("");
            if is_missing(v) {
                missing += 1;
                continue;
            }
            distinct.insert(v.to_string());
            *counts.entry(classify(v)).or_insert(0) += 1;
        }
        let inferred = majority_type(&counts);
        let type_anomalies: usize = counts
            .iter()
            .filter(|(ty, _)| {
                **ty != inferred
                    && **ty != InferredType::Empty
                    && !(inferred == InferredType::Float && **ty == InferredType::Integer)
            })
            .map(|(_, n)| *n)
            .sum();

        let non_null = rows.saturating_sub(missing);
        let is_candidate_id = non_null > 0 && distinct.len() == non_null && missing == 0;

        let numeric = if matches!(inferred, InferredType::Integer | InferredType::Float) {
            let xs: Vec<f64> = records
                .iter()
                .filter_map(|r| r.get(i).and_then(|s| s.trim().parse::<f64>().ok()))
                .collect();
            if xs.is_empty() {
                None
            } else {
                let min = xs.iter().cloned().fold(f64::INFINITY, f64::min);
                let max = xs.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
                let mean = xs.iter().sum::<f64>() / xs.len() as f64;
                Some(NumericSummary {
                    count: xs.len(),
                    min,
                    max,
                    mean,
                })
            }
        } else {
            None
        };

        columns_profile.push(ColumnProfile {
            name: name.clone(),
            index: i,
            inferred_type: inferred,
            missing,
            distinct: distinct.len(),
            type_anomalies,
            is_candidate_id,
            numeric,
        });
    }

    let candidate_id_columns = columns_profile
        .iter()
        .filter(|c| c.is_candidate_id)
        .map(|c| c.name.clone())
        .collect();

    Profile {
        rows,
        columns: cols,
        duplicate_rows,
        columns_profile,
        candidate_id_columns,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hdr(xs: &[&str]) -> Vec<String> {
        xs.iter().map(|s| s.to_string()).collect()
    }
    fn row(xs: &[&str]) -> Vec<String> {
        xs.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn detects_dimensions_types_and_candidate_id() {
        let headers = hdr(&["id", "value", "label"]);
        let records = vec![
            row(&["1", "3.14", "a"]),
            row(&["2", "2.71", "b"]),
            row(&["3", "1.41", "c"]),
        ];
        let p = profile_records(&headers, &records);
        assert_eq!(p.rows, 3);
        assert_eq!(p.columns, 3);
        assert_eq!(p.duplicate_rows, 0);
        assert_eq!(p.columns_profile[0].inferred_type, InferredType::Integer);
        assert_eq!(p.columns_profile[1].inferred_type, InferredType::Float);
        assert_eq!(p.columns_profile[2].inferred_type, InferredType::String);
        assert!(p.candidate_id_columns.contains(&"id".to_string()));
    }

    #[test]
    fn counts_missing_duplicates_and_type_anomalies() {
        let headers = hdr(&["x", "y"]);
        let records = vec![
            row(&["1", "a"]),
            row(&["", "a"]),
            row(&["1", "a"]),
            row(&["oops", "b"]),
        ];
        let p = profile_records(&headers, &records);
        assert_eq!(p.duplicate_rows, 1);
        assert_eq!(p.columns_profile[0].missing, 1);
        assert_eq!(p.columns_profile[0].type_anomalies, 1);
        assert!(!p.columns_profile[0].is_candidate_id);
    }

    #[test]
    fn integer_column_promotes_to_float_when_mixed() {
        let headers = hdr(&["n"]);
        let records = vec![row(&["1"]), row(&["2.5"]), row(&["3"])];
        let p = profile_records(&headers, &records);
        assert_eq!(p.columns_profile[0].inferred_type, InferredType::Float);
        let n = p.columns_profile[0].numeric.as_ref().unwrap();
        assert_eq!(n.count, 3);
        assert!((n.mean - 2.1666666).abs() < 1e-4);
    }

    #[test]
    fn detects_iso_date() {
        let headers = hdr(&["d"]);
        let records = vec![row(&["2026-01-02"]), row(&["2026-03-04"])];
        let p = profile_records(&headers, &records);
        assert_eq!(p.columns_profile[0].inferred_type, InferredType::Date);
    }
}

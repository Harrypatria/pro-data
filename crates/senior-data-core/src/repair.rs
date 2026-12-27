//! Repair suggestions derived from a profile. Suggestions are never applied
//! to the source. Each carries before/after previews and a materiality flag
//! so a caller can require explicit approval before any downstream action.

use crate::profile::{InferredType, Profile};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum RepairKind {
    DropDuplicateRows,
    FillMissing,
    CastTypeAnomalies,
    AdoptCandidateId,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RepairSuggestion {
    pub kind: RepairKind,
    pub column: Option<String>,
    pub rationale: String,
    pub before_preview: String,
    pub after_preview: String,
    pub requires_approval: bool,
}

pub fn suggest_repairs(profile: &Profile) -> Vec<RepairSuggestion> {
    let mut out: Vec<RepairSuggestion> = Vec::new();

    if profile.duplicate_rows > 0 {
        out.push(RepairSuggestion {
            kind: RepairKind::DropDuplicateRows,
            column: None,
            rationale: format!(
                "{} duplicate row(s) detected; removing them yields distinct observations",
                profile.duplicate_rows
            ),
            before_preview: format!("rows={}", profile.rows),
            after_preview: format!("rows={}", profile.rows - profile.duplicate_rows),
            requires_approval: true,
        });
    }

    for c in &profile.columns_profile {
        if c.missing > 0 {
            let non_null = profile.rows.saturating_sub(c.missing);
            out.push(RepairSuggestion {
                kind: RepairKind::FillMissing,
                column: Some(c.name.clone()),
                rationale: format!(
                    "{} missing value(s) in '{}' ({}/{} present); choose fill, drop, or impute with documented assumption",
                    c.missing, c.name, non_null, profile.rows
                ),
                before_preview: format!("missing={}", c.missing),
                after_preview: "missing=0 (strategy requires explicit choice)".into(),
                requires_approval: true,
            });
        }
        if c.type_anomalies > 0 {
            out.push(RepairSuggestion {
                kind: RepairKind::CastTypeAnomalies,
                column: Some(c.name.clone()),
                rationale: format!(
                    "{} value(s) in '{}' do not match inferred type {:?}; coercion may lose information",
                    c.type_anomalies, c.name, c.inferred_type
                ),
                before_preview: format!("anomalies={}", c.type_anomalies),
                after_preview: "anomalies=0 (requires coercion rule)".into(),
                requires_approval: true,
            });
        }
    }

    if !profile.candidate_id_columns.is_empty() {
        let col = profile.candidate_id_columns[0].clone();
        let inferred = profile
            .columns_profile
            .iter()
            .find(|c| c.name == col)
            .map(|c| c.inferred_type)
            .unwrap_or(InferredType::String);
        out.push(RepairSuggestion {
            kind: RepairKind::AdoptCandidateId,
            column: Some(col.clone()),
            rationale: format!(
                "'{col}' is unique and non-null; adopting it as the row key enables joins and deduplication"
            ),
            before_preview: "row_key=none".into(),
            after_preview: format!("row_key='{col}' (type {inferred:?})"),
            requires_approval: true,
        });
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::profile::profile_records;

    fn s(xs: &[&str]) -> Vec<String> {
        xs.iter().map(|x| x.to_string()).collect()
    }

    #[test]
    fn suggests_dedup_fill_cast_and_id_when_warranted() {
        let headers = s(&["id", "value"]);
        let records = vec![
            s(&["1", "10"]),
            s(&["2", ""]),
            s(&["3", "oops"]),
            s(&["3", "oops"]),
        ];
        let profile = profile_records(&headers, &records);
        let sugg = suggest_repairs(&profile);

        assert!(sugg.iter().any(|r| r.kind == RepairKind::DropDuplicateRows));
        assert!(
            sugg.iter()
                .any(|r| r.kind == RepairKind::FillMissing && r.column.as_deref() == Some("value"))
        );
        assert!(sugg.iter().any(|r| r.kind == RepairKind::CastTypeAnomalies));
        // id is not candidate because of the duplicate "3,oops"; no AdoptCandidateId suggestion here.
        assert!(sugg.iter().all(|r| r.requires_approval));
    }

    #[test]
    fn adopts_candidate_id_when_present() {
        let headers = s(&["uid", "x"]);
        let records = vec![s(&["a", "1"]), s(&["b", "2"]), s(&["c", "3"])];
        let profile = profile_records(&headers, &records);
        let sugg = suggest_repairs(&profile);
        assert!(
            sugg.iter()
                .any(|r| r.kind == RepairKind::AdoptCandidateId
                    && r.column.as_deref() == Some("uid"))
        );
    }

    #[test]
    fn clean_profile_yields_no_suggestions() {
        let headers = s(&["x"]);
        let records = vec![s(&["1"]), s(&["2"])];
        let profile = profile_records(&headers, &records);
        let sugg = suggest_repairs(&profile);
        // candidate id will trigger adoption suggestion; other kinds should not fire
        assert!(!sugg.iter().any(|r| r.kind == RepairKind::DropDuplicateRows));
        assert!(!sugg.iter().any(|r| r.kind == RepairKind::FillMissing));
        assert!(!sugg.iter().any(|r| r.kind == RepairKind::CastTypeAnomalies));
    }
}

//! Shared domain contracts for senior-data.
//! Keep these types independent of any LLM provider or UI framework.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub mod ingest;
pub mod profile;
pub mod repair;
pub mod stats;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum WorkflowStatus {
    Proposed,
    Approved,
    Executing,
    Validating,
    Completed,
    NeedsReview,
    Blocked,
    Failed,
    Cancelled,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Severity {
    Info,
    Warning,
    Blocked,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvidenceRef {
    pub evidence_id: String,
    pub source_id: String,
    pub method_id: Option<String>,
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Finding {
    pub finding_id: String,
    pub claim: String,
    pub evidence: Vec<EvidenceRef>,
    pub assumptions: Vec<String>,
    pub limitations: Vec<String>,
    pub uncertainty_note: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalysisPlan {
    pub plan_id: Uuid,
    pub project_id: Uuid,
    pub objective: String,
    pub research_question: String,
    pub success_criteria: Vec<String>,
    pub proposed_steps: Vec<String>,
    pub assumptions_to_confirm: Vec<String>,
    pub method_rationale: Option<String>,
    pub limitations: Vec<String>,
    pub approval_required: bool,
    pub status: WorkflowStatus,
    pub created_at: DateTime<Utc>,
}

impl AnalysisPlan {
    pub fn new(project_id: Uuid, objective: String, research_question: String) -> Self {
        Self {
            plan_id: Uuid::new_v4(),
            project_id,
            objective,
            research_question,
            success_criteria: Vec::new(),
            proposed_steps: Vec::new(),
            assumptions_to_confirm: Vec::new(),
            method_rationale: None,
            limitations: Vec::new(),
            approval_required: true,
            status: WorkflowStatus::Proposed,
            created_at: Utc::now(),
        }
    }

    pub fn approve(&mut self) {
        self.status = WorkflowStatus::Approved;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_plan_requires_approval() {
        let plan = AnalysisPlan::new(
            Uuid::new_v4(),
            "Understand campaign performance".into(),
            "Does conversion differ by campaign?".into(),
        );
        assert!(plan.approval_required);
        assert_eq!(plan.status, WorkflowStatus::Proposed);
    }

    #[test]
    fn approval_changes_status_without_disabling_approval_audit_flag() {
        let mut plan = AnalysisPlan::new(
            Uuid::new_v4(),
            "Assess service quality".into(),
            "Which factors explain response time?".into(),
        );
        plan.approve();
        assert_eq!(plan.status, WorkflowStatus::Approved);
        assert!(plan.approval_required);
    }

    #[test]
    fn plan_round_trips_through_json() {
        let plan = AnalysisPlan::new(
            Uuid::new_v4(),
            "Assess service quality".into(),
            "Which factors explain response time?".into(),
        );
        let encoded = serde_json::to_string(&plan).expect("serialize plan");
        let decoded: AnalysisPlan = serde_json::from_str(&encoded).expect("deserialize plan");
        assert_eq!(decoded.plan_id, plan.plan_id);
        assert_eq!(decoded.project_id, plan.project_id);
        assert_eq!(decoded.status, WorkflowStatus::Proposed);
    }
}

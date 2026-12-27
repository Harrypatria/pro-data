use clap::{Parser, Subcommand};
use senior_data_core::AnalysisPlan;
use senior_data_core::ingest::{CsvOptions, DEFAULT_MAX_BYTES, ingest_csv};
use senior_data_core::profile::profile_records;
use senior_data_core::repair::suggest_repairs;
use senior_data_core::stats::{StatCheckStatus, StatOutcome, run_checks};
use senior_data_validation::validate_required_text;
use std::path::PathBuf;
use uuid::Uuid;

#[derive(Parser)]
#[command(
    name = "senior-data",
    version,
    about = "senior-data analytical workflow scaffold"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Draft an analysis plan (always requires explicit approval downstream).
    Plan {
        #[arg(long)]
        project_id: Option<Uuid>,
        #[arg(long)]
        objective: String,
        #[arg(long)]
        question: String,
        /// Method rationale: why the chosen approach fits the question.
        #[arg(long)]
        method: Option<String>,
        /// Success criterion; repeat for multiple.
        #[arg(long = "criterion")]
        criteria: Vec<String>,
        /// Assumption to confirm; repeat for multiple.
        #[arg(long = "assumption")]
        assumptions: Vec<String>,
        /// Known limitation; repeat for multiple.
        #[arg(long = "limitation")]
        limitations: Vec<String>,
    },
    /// Run deterministic manifest checks on objective/question.
    Validate {
        #[arg(long)]
        objective: String,
        #[arg(long)]
        question: String,
    },
    /// Ingest a CSV file and emit immutable source metadata as JSON.
    Ingest {
        #[arg(long)]
        path: PathBuf,
        #[arg(long, default_value_t = ',')]
        delimiter: char,
        #[arg(long, default_value_t = true)]
        has_header: bool,
        #[arg(long, default_value = "utf-8")]
        encoding: String,
        #[arg(long, default_value_t = DEFAULT_MAX_BYTES)]
        max_bytes: u64,
    },
    /// Run deterministic statistical checks on named numeric columns.
    Check {
        #[arg(long)]
        path: PathBuf,
        /// Column name to include; repeat for multiple. Omit to check all numeric columns.
        #[arg(long = "column")]
        columns: Vec<String>,
        #[arg(long, default_value_t = ',')]
        delimiter: char,
        #[arg(long, default_value_t = true)]
        has_header: bool,
        #[arg(long, default_value = "utf-8")]
        encoding: String,
        #[arg(long, default_value_t = DEFAULT_MAX_BYTES)]
        max_bytes: u64,
    },
    /// Profile a CSV and emit non-destructive repair suggestions with before/after previews.
    Repairs {
        #[arg(long)]
        path: PathBuf,
        #[arg(long, default_value_t = ',')]
        delimiter: char,
        #[arg(long, default_value_t = true)]
        has_header: bool,
        #[arg(long, default_value = "utf-8")]
        encoding: String,
        #[arg(long, default_value_t = DEFAULT_MAX_BYTES)]
        max_bytes: u64,
    },
    /// Ingest a CSV file and emit a profile (dims, schema, missing, duplicates, IDs).
    Profile {
        #[arg(long)]
        path: PathBuf,
        #[arg(long, default_value_t = ',')]
        delimiter: char,
        #[arg(long, default_value_t = true)]
        has_header: bool,
        #[arg(long, default_value = "utf-8")]
        encoding: String,
        #[arg(long, default_value_t = DEFAULT_MAX_BYTES)]
        max_bytes: u64,
    },
}

fn build_opts(delimiter: char, has_header: bool, encoding: String, max_bytes: u64) -> CsvOptions {
    CsvOptions {
        delimiter: delimiter as u8,
        has_header,
        encoding,
        max_bytes,
    }
}

fn main() {
    let cli = Cli::parse();
    match cli.command {
        Commands::Plan {
            project_id,
            objective,
            question,
            method,
            criteria,
            assumptions,
            limitations,
        } => {
            let failures: Vec<String> = [
                validate_required_text("objective", &objective),
                validate_required_text("question", &question),
            ]
            .into_iter()
            .filter_map(Result::err)
            .collect();
            if !failures.is_empty() {
                eprintln!(
                    "{}",
                    serde_json::json!({"status": "blocked", "errors": failures})
                );
                std::process::exit(2);
            }
            let project_id = project_id.unwrap_or_else(Uuid::new_v4);
            let mut plan = AnalysisPlan::new(project_id, objective, question);
            plan.proposed_steps = vec![
                "Inspect source and schema".into(),
                "Profile quality and suitability".into(),
                "Select method with user approval".into(),
                "Execute deterministic analysis".into(),
                "Validate and explain findings".into(),
            ];
            plan.method_rationale = method;
            plan.success_criteria = criteria;
            plan.assumptions_to_confirm = assumptions;
            plan.limitations = limitations;
            println!(
                "{}",
                serde_json::to_string_pretty(&plan).expect("serialize plan")
            );
        }
        Commands::Validate {
            objective,
            question,
        } => {
            let results = [
                validate_required_text("objective", &objective),
                validate_required_text("question", &question),
            ];
            let failures: Vec<String> = results.into_iter().filter_map(Result::err).collect();
            if failures.is_empty() {
                println!(
                    r#"{{"status":"passed","checks_run":["objective_present","question_present"],"checks_not_run":["data_quality","method","privacy","security","statistics"]}}"#
                );
            } else {
                println!(
                    "{}",
                    serde_json::json!({"status":"blocked","errors":failures})
                );
                std::process::exit(2);
            }
        }
        Commands::Ingest {
            path,
            delimiter,
            has_header,
            encoding,
            max_bytes,
        } => {
            let opts = build_opts(delimiter, has_header, encoding, max_bytes);
            match ingest_csv(&path, &opts) {
                Ok(out) => println!(
                    "{}",
                    serde_json::to_string_pretty(&out.metadata).expect("serialize metadata")
                ),
                Err(e) => {
                    eprintln!(
                        "{}",
                        serde_json::json!({"status":"blocked","error":e.to_string()})
                    );
                    std::process::exit(2);
                }
            }
        }
        Commands::Check {
            path,
            columns,
            delimiter,
            has_header,
            encoding,
            max_bytes,
        } => {
            let opts = build_opts(delimiter, has_header, encoding, max_bytes);
            match ingest_csv(&path, &opts) {
                Ok(out) => {
                    let outcomes: Vec<StatOutcome> =
                        run_checks(&out.metadata.headers, &out.records, &columns);
                    let overall = if outcomes.is_empty() {
                        "not_run"
                    } else if outcomes
                        .iter()
                        .any(|o| o.status == StatCheckStatus::Blocked)
                    {
                        "blocked"
                    } else if outcomes
                        .iter()
                        .any(|o| o.status == StatCheckStatus::Warning)
                    {
                        "warning"
                    } else {
                        "passed"
                    };
                    let payload = serde_json::json!({
                        "source": out.metadata,
                        "overall_status": overall,
                        "checks": outcomes,
                    });
                    println!(
                        "{}",
                        serde_json::to_string_pretty(&payload).expect("serialize checks")
                    );
                }
                Err(e) => {
                    eprintln!(
                        "{}",
                        serde_json::json!({"status":"blocked","error":e.to_string()})
                    );
                    std::process::exit(2);
                }
            }
        }
        Commands::Repairs {
            path,
            delimiter,
            has_header,
            encoding,
            max_bytes,
        } => {
            let opts = build_opts(delimiter, has_header, encoding, max_bytes);
            match ingest_csv(&path, &opts) {
                Ok(out) => {
                    let profile = profile_records(&out.metadata.headers, &out.records);
                    let suggestions = suggest_repairs(&profile);
                    let payload = serde_json::json!({
                        "source": out.metadata,
                        "profile": profile,
                        "repair_suggestions": suggestions,
                        "approval_required": true,
                        "note": "Source is never mutated. Each suggestion is a preview; apply only after user approval.",
                    });
                    println!(
                        "{}",
                        serde_json::to_string_pretty(&payload).expect("serialize repairs")
                    );
                }
                Err(e) => {
                    eprintln!(
                        "{}",
                        serde_json::json!({"status":"blocked","error":e.to_string()})
                    );
                    std::process::exit(2);
                }
            }
        }
        Commands::Profile {
            path,
            delimiter,
            has_header,
            encoding,
            max_bytes,
        } => {
            let opts = build_opts(delimiter, has_header, encoding, max_bytes);
            match ingest_csv(&path, &opts) {
                Ok(out) => {
                    let profile = profile_records(&out.metadata.headers, &out.records);
                    let payload = serde_json::json!({
                        "source": out.metadata,
                        "profile": profile,
                    });
                    println!(
                        "{}",
                        serde_json::to_string_pretty(&payload).expect("serialize profile")
                    );
                }
                Err(e) => {
                    eprintln!(
                        "{}",
                        serde_json::json!({"status":"blocked","error":e.to_string()})
                    );
                    std::process::exit(2);
                }
            }
        }
    }
}

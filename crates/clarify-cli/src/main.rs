use clap::{Parser, Subcommand};
use clarify_core::AnalysisPlan;
use clarify_core::ingest::{CsvOptions, DEFAULT_MAX_BYTES, ingest_csv};
use clarify_core::profile::profile_records;
use clarify_validation::validate_required_text;
use std::path::PathBuf;
use uuid::Uuid;

#[derive(Parser)]
#[command(
    name = "clarify",
    version,
    about = "Clarify analytical workflow scaffold"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Draft an analysis plan skeleton (requires explicit approval downstream).
    Plan {
        #[arg(long)]
        project_id: Option<Uuid>,
        #[arg(long)]
        objective: String,
        #[arg(long)]
        question: String,
    },
    /// Run deterministic manifest checks on objective/question.
    Check {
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
        } => {
            let project_id = project_id.unwrap_or_else(Uuid::new_v4);
            let mut plan = AnalysisPlan::new(project_id, objective, question);
            plan.proposed_steps = vec![
                "Inspect source and schema".into(),
                "Profile quality and suitability".into(),
                "Select method with user approval".into(),
                "Execute deterministic analysis".into(),
                "Validate and explain findings".into(),
            ];
            println!(
                "{}",
                serde_json::to_string_pretty(&plan).expect("serialize plan")
            );
        }
        Commands::Check {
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

use clap::{Parser, Subcommand};
use clarify_core::AnalysisPlan;
use clarify_validation::validate_required_text;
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
    Plan {
        #[arg(long)]
        project_id: Option<Uuid>,
        #[arg(long)]
        objective: String,
        #[arg(long)]
        question: String,
    },
    Check {
        #[arg(long)]
        objective: String,
        #[arg(long)]
        question: String,
    },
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
    }
}

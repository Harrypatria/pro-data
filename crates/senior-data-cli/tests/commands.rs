use std::process::Command;

fn senior_data() -> Command {
    Command::new(env!("CARGO_BIN_EXE_senior-data"))
}

#[test]
fn check_accepts_non_empty_objective_and_question() {
    let output = senior_data()
        .args([
            "validate",
            "--objective",
            "Assess campaign performance",
            "--question",
            "Which campaign has the highest conversion rate?",
        ])
        .output()
        .expect("run senior-data check");

    assert!(output.status.success());
    let value: serde_json::Value = serde_json::from_slice(&output.stdout).expect("valid JSON");
    assert_eq!(value["status"], "passed");
    assert_eq!(value["checks_not_run"].as_array().unwrap().len(), 5);
}

#[test]
fn check_blocks_empty_objective() {
    let output = senior_data()
        .args([
            "validate",
            "--objective",
            "   ",
            "--question",
            "Is the result reliable?",
        ])
        .output()
        .expect("run senior-data check");

    assert_eq!(output.status.code(), Some(2));
    let value: serde_json::Value = serde_json::from_slice(&output.stdout).expect("valid JSON");
    assert_eq!(value["status"], "blocked");
    assert!(value["errors"][0].as_str().unwrap().contains("objective"));
}

#[test]
fn plan_emits_proposed_plan_and_requires_approval() {
    let output = senior_data()
        .args([
            "plan",
            "--objective",
            "Understand customer retention",
            "--question",
            "Which factors are associated with renewal?",
        ])
        .output()
        .expect("run senior-data plan");

    assert!(output.status.success());
    let value: serde_json::Value = serde_json::from_slice(&output.stdout).expect("valid JSON");
    assert_eq!(value["status"], "proposed");
    assert_eq!(value["approval_required"], true);
    assert_eq!(value["proposed_steps"].as_array().unwrap().len(), 5);
}

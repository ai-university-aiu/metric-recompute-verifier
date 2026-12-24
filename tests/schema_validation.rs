// Declare the shared helpers - Purpose: Reuse the builders
mod common;
// Import the builders - Purpose: Make reports
use common::*;
// Import the report writer - Purpose: The JSON to validate
use metric_recompute_verifier::report::report_json;
// Import the checker - Purpose: Make a check report
use metric_recompute_verifier::verdict::verdict_check;

// Define a function called validator with a schema file name - Purpose: Load one published schema
fn validator(name: &str) -> jsonschema::Validator {
    // Read the schema - Purpose: From the schemas folder
    let text = std::fs::read_to_string(format!("schemas/{name}")).expect(name);
    // Compile it - Purpose: A broken schema fails the test
    jsonschema::validator_for(&serde_json::from_str(&text).expect("json")).expect("schema")
}

// Mark the test - Purpose: Let cargo run it
#[test]
// Define the report schema test - Purpose: Every case report fits the schema
fn check_reports_and_claims_fit_the_schemas() {
    // Load the two schemas - Purpose: Claim and report
    let (claims, reports) = (validator("claim.schema.json"), validator("check_report.schema.json"));
    // Loop block: for each case, validate both - Purpose: Published shapes are true
    for entry in std::fs::read_dir("conformance/cases").expect("cases") {
        // Take the folder - Purpose: One case
        let folder = entry.expect("entry").path();
        // Read the claim - Purpose: Input shape
        let claim: serde_json::Value = serde_json::from_slice(&std::fs::read(folder.join("claim.json")).expect("claim")).expect("json");
        // Require a valid claim - Purpose: The schema accepts what the program accepts
        assert!(claims.is_valid(&claim), "{claim}");
        // Read the report - Purpose: Output shape
        let report: serde_json::Value = serde_json::from_slice(&std::fs::read(folder.join("expected.json")).expect("report")).expect("json");
        // Require a valid report - Purpose: The schema describes the output
        assert!(reports.is_valid(&report), "{}", folder.display());
    }
    // Require refusal of an unknown field - Purpose: The schema is not empty
    assert!(!claims.is_valid(&serde_json::json!({"metric": "f1", "value": 0.5, "extra": 1})));
}

// Mark the test - Purpose: Let cargo run it
#[test]
// Define the other schemas test - Purpose: Variants report and JSON predictions
fn variants_reports_and_json_rows_fit_the_schemas() {
    // Enumerate a report like the command does - Purpose: Use a real run
    let arguments: Vec<String> = ["x", "variants", "--predictions", "conformance/cases/verified_macro_f1/predictions.csv", "--metric", "precision"].iter().map(|text| text.to_string()).collect();
    // Prepare the buffers - Purpose: Capture output
    let (mut out, mut err) = (Vec::new(), Vec::new());
    // Run it - Purpose: Real files
    assert_eq!(metric_recompute_verifier::command_line::command_line_execute(&arguments, &metric_recompute_verifier::storage_adapter::LocalStorage, &mut out, &mut err), 0);
    // Require a valid report - Purpose: The schema describes the output
    assert!(validator("variants_report.schema.json").is_valid(&serde_json::from_slice(&out).expect("json")));
    // Require JSON rows to fit and nested rows not to - Purpose: The input schema is true
    let rows = validator("predictions_json.schema.json");
    // Require the accepted shape - Purpose: Flat objects with a label
    assert!(rows.is_valid(&serde_json::json!([{"label": 1, "score": 0.5}])) && !rows.is_valid(&serde_json::json!([{"label": [1]}])));
    // Keep the checker reachable - Purpose: The text form of a report also works
    assert!(report_json(&verdict_check(&table(TEN_ROWS), &claim(r#"{"metric":"accuracy","value":0.7}"#)).expect("report")).ends_with('\n'));
}

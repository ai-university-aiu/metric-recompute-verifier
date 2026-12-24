// Define a function called program with words - Purpose: Run the built program
fn program(words: &[&str]) -> (i32, String, String) {
    // Run the binary that cargo built - Purpose: The real entry point
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_metric_recompute_verifier")).args(words).output().expect("run");
    // Return the code and texts - Purpose: Inspect them
    (output.status.code().unwrap_or(-1), String::from_utf8_lossy(&output.stdout).to_string(), String::from_utf8_lossy(&output.stderr).to_string())
}

// Mark the test - Purpose: Let cargo run it
#[test]
// Define the exit code test - Purpose: The published table holds for the real program
fn exit_codes_follow_the_table() {
    // Name a passing case - Purpose: Real files
    let rows = "conformance/cases/verified_macro_f1/predictions.csv";
    // Require success - Purpose: Code zero
    assert_eq!(program(&["check", "--predictions", rows, "--claim", "conformance/cases/verified_macro_f1/claim.json", "--output_format", "text"]).0, 0);
    // Require a finding - Purpose: Code one
    assert_eq!(program(&["check", "--predictions", rows, "--claim", "conformance/cases/no_variant_matches/claim.json"]).0, 1);
    // Require a schema error - Purpose: Code two for a claim that is not a claim
    assert_eq!(program(&["check", "--predictions", rows, "--claim", "schemas/claim.schema.json"]).0, 2);
    // Loop block: for each unreadable input, require code three - Purpose: Missing file, folder, device and cloud in a local build
    for location in ["no_such_file.csv", "src", "/dev/null"] {
        // Require the code - Purpose: Unreadable
        assert_eq!(program(&["variants", "--predictions", location, "--metric", "f1"]).0, 3, "{location}");
    }
    // Require help to succeed - Purpose: Code zero
    assert_eq!(program(&["--help"]).0, 0);
    // Require the self test to pass - Purpose: Shipped vectors
    let (code, out, _) = program(&["self_test"]);
    // Require the count line - Purpose: Ten vectors and no failure
    assert!(code == 0 && out.contains("10 vectors, 0 failures"), "{out}");
}

// Mark the test - Purpose: Let cargo run it
#[test]
// Define the repeatability test - Purpose: Same input, same bytes
fn two_runs_give_identical_bytes() {
    // Name the words - Purpose: A many variant listing
    let words = ["variants", "--predictions", "conformance/cases/verified_one_against_one/predictions.csv", "--metric", "roc_auc"];
    // Require equality - Purpose: Determinism
    assert_eq!(program(&words), program(&words));
}

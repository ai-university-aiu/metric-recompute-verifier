// Import the command runner - Purpose: Replay each case through the whole program
use metric_recompute_verifier::command_line::command_line_execute;
// Import the local door - Purpose: Cases are files
use metric_recompute_verifier::storage_adapter::LocalStorage;

// Mark the test - Purpose: Let cargo run it
#[test]
// Define the replay - Purpose: Verdicts and bytes must not change
fn every_conformance_case_replays_byte_for_byte() {
    // Collect the case folders in order - Purpose: Stable run order
    let mut folders: Vec<_> = std::fs::read_dir("conformance/cases").expect("cases").map(|entry| entry.expect("entry").path()).collect();
    // Sort them - Purpose: Deterministic
    folders.sort();
    // Require the suite to exist - Purpose: An empty suite proves nothing
    assert!(folders.len() >= 8);
    // Loop block: for each case, run and compare - Purpose: Hand verdict first, then recorded bytes
    for folder in folders {
        // Build the arguments - Purpose: The check command
        let arguments: Vec<String> = ["metric_recompute_verifier", "check", "--predictions", folder.join("predictions.csv").to_str().expect("path"), "--claim", folder.join("claim.json").to_str().expect("path")].iter().map(|text| text.to_string()).collect();
        // Prepare the buffers - Purpose: Capture output
        let (mut out, mut err) = (Vec::new(), Vec::new());
        // Run the case - Purpose: Real files
        let code = command_line_execute(&arguments, &LocalStorage, &mut out, &mut err);
        // Read the hand written verdict - Purpose: Decided before the code ran
        let wanted = std::fs::read_to_string(folder.join("verdict.txt")).expect("verdict");
        // Parse the report - Purpose: Look at the verdict word
        let report: serde_json::Value = serde_json::from_slice(&out).expect("report");
        // Require the verdict and code - Purpose: As decided by hand
        assert_eq!(format!("{} {code}\n", report["verdict"].as_str().expect("word")), wanted, "{}", folder.display());
        // Require the recorded bytes - Purpose: Byte exact output
        assert_eq!(out, std::fs::read(folder.join("expected.json")).expect("expected"), "{}", folder.display());
    }
}

// Declare the shared helpers - Purpose: Reuse the hand-worked tables
mod common;
// Import the hand-worked tables - Purpose: Feed the fake store
use common::{TEN_ROWS, TIED_SCORES};
// Import the command runner - Purpose: The conversation under test starts here
use metric_recompute_verifier::command_line::command_line_execute;
// Import the fake store - Purpose: Record every call without a disk
use metric_recompute_verifier::storage_adapter::MemoryStorage;

// Define a function called run with a store and words - Purpose: Execute one command and keep its output
fn run(store: &MemoryStorage, words: &[&str]) -> (i32, String, String) {
    // Build the arguments - Purpose: The program name comes first
    let arguments: Vec<String> = std::iter::once("metric_recompute_verifier").chain(words.iter().copied()).map(str::to_string).collect();
    // Prepare the two output buffers - Purpose: Capture what would be printed
    let (mut out, mut err) = (Vec::new(), Vec::new());
    // Execute the command - Purpose: Real core, fake store
    let code = command_line_execute(&arguments, store, &mut out, &mut err);
    // Return the code and texts - Purpose: Let the test inspect them
    (code, String::from_utf8(out).expect("text"), String::from_utf8(err).expect("text"))
}

// Define a function called store with named texts - Purpose: Fill a fake store
fn store(files: &[(&str, &str)]) -> MemoryStorage {
    // Create the empty fake - Purpose: Nothing is stored yet
    let fake = MemoryStorage::default();
    // Loop block: for each file, keep it - Purpose: Seed the fake
    for (name, text) in files { fake.files.borrow_mut().insert(name.to_string(), text.as_bytes().to_vec()); }
    // Return the fake - Purpose: Ready for use
    fake
}

// Mark the test - Purpose: Let cargo run it
#[test]
// Define the reading order test - Purpose: Check reads exactly two files and writes none
fn check_reads_predictions_then_claim_and_writes_nothing() {
    // Seed the fake - Purpose: A claim that passes
    let fake = store(&[("s3://bucket/rows.csv", TEN_ROWS), ("claim.json", r#"{"metric":"accuracy","value":0.7}"#)]);
    // Run the check - Purpose: A cloud address is just a name to the core
    let (code, out, _) = run(&fake, &["check", "--predictions", "s3://bucket/rows.csv", "--claim", "claim.json"]);
    // Require success - Purpose: Exit code zero
    assert_eq!(code, 0, "{out}");
    // Require the conversation - Purpose: Two reads and no writes
    assert_eq!(*fake.calls.borrow(), vec!["read s3://bucket/rows.csv".to_string(), "read claim.json".to_string()]);
}

// Mark the test - Purpose: Let cargo run it
#[test]
// Define the output location test - Purpose: The report goes through the door when asked
fn out_writes_the_report_through_the_store() {
    // Seed the fake - Purpose: A claim that fails
    let fake = store(&[("rows.csv", TEN_ROWS), ("claim.json", r#"{"metric":"accuracy","value":0.9}"#)]);
    // Run with an output location - Purpose: Write instead of print
    let (code, out, _) = run(&fake, &["check", "--predictions", "rows.csv", "--claim", "claim.json", "--out", "report.json"]);
    // Require a finding - Purpose: Exit code one
    assert_eq!((code, out.as_str()), (1, ""));
    // Require the write - Purpose: The last call stores the report
    assert_eq!(fake.calls.borrow().last().map(String::as_str), Some("write report.json"));
    // Require the verdict inside - Purpose: The stored bytes are the report
    assert!(String::from_utf8_lossy(&fake.files.borrow()["report.json"]).contains("no_variant_matches"));
}

// Mark the test - Purpose: Let cargo run it
#[test]
// Define the unreadable test - Purpose: A failing store gives code three and stops
fn unreadable_predictions_stop_before_the_claim() {
    // Seed nothing - Purpose: Every read fails
    let fake = store(&[]);
    // Run the check - Purpose: The first read fails
    let (code, _, err) = run(&fake, &["check", "--predictions", "rows.csv", "--claim", "claim.json"]);
    // Require code three with the name - Purpose: Tell the user what failed
    assert!(code == 3 && err.contains("rows.csv"), "{code} {err}");
    // Require one call only - Purpose: Nothing else was touched
    assert_eq!(fake.calls.borrow().len(), 1);
}

// Mark the test - Purpose: Let cargo run it
#[test]
// Define the variants command test - Purpose: Only the predictions are read
fn variants_command_reads_one_file() {
    // Seed the fake - Purpose: A scored table
    let fake = store(&[("rows.csv", TIED_SCORES)]);
    // List the variants - Purpose: Exit code zero
    let (code, out, _) = run(&fake, &["variants", "--predictions", "rows.csv", "--metric", "roc_auc", "--output_format", "text"]);
    // Require the list - Purpose: Names and values are printed
    assert!(code == 0 && out.contains("tie_rule=half") && out.contains("0.875"), "{out}");
    // Require one read - Purpose: No claim is involved
    assert_eq!(fake.calls.borrow().len(), 1);
}

// Mark the test - Purpose: Let cargo run it
#[test]
// Define the usage test - Purpose: Wrong command lines give code two without touching storage
fn wrong_command_lines_give_code_two() {
    // Seed nothing - Purpose: Storage must stay untouched
    let fake = store(&[]);
    // Loop block: for each wrong command, require code two - Purpose: Configuration errors
    for words in [&["bogus"][..], &["check"], &["variants", "--predictions", "a.csv", "--metric", "nothing"], &["variants", "--predictions", "a.csv", "--metric", "f1", "--threshold", "nan"]] {
        // Require the code - Purpose: Exit code two
        assert_eq!(run(&fake, words).0, 2, "{words:?}");
    }
    // Require silence toward storage - Purpose: Arguments are checked first
    assert!(fake.calls.borrow().is_empty());
}

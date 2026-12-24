// Allow unused helpers - Purpose: Each test file uses only some of them
#![allow(dead_code)]

// Import the claim reader - Purpose: Build claims from text in tests
use metric_recompute_verifier::claim::{claim_parse, Claim};
// Import the table reader - Purpose: Build tables from text in tests
use metric_recompute_verifier::predictions::{predictions_parse, Table};
// Import the variant types - Purpose: Enumerate and search variants
use metric_recompute_verifier::variant::{variant_enumerate, Metric, Options, Variant};

// Define ten binary rows with a prediction column - Purpose: The first hand-worked vector
pub const TEN_ROWS: &str = "label,prediction\n1,1\n1,1\n1,0\n1,0\n0,1\n0,0\n0,0\n0,0\n0,0\n0,0\n";
// Define four binary rows with one tied score - Purpose: The hand-worked ranking vector
pub const TIED_SCORES: &str = "label,score\n1,0.8\n1,0.5\n0,0.5\n0,0.2\n";
// Define six rows of three classes - Purpose: The hand-worked many-class label vector
pub const THREE_CLASSES: &str = "label,prediction\na,a\na,a\na,b\nb,b\nb,c\nc,c\n";
// Define four rows of three classes with one score per class - Purpose: The hand-worked many-class ranking vector
pub const THREE_SCORES: &str = "label,score_a,score_b,score_c\na,0.7,0.2,0.1\na,0.4,0.5,0.1\nb,0.5,0.4,0.1\nc,0.1,0.2,0.7\n";

// Define a function called table with CSV text - Purpose: Parse a table or stop the test
pub fn table(text: &str) -> Table {
    // Parse the text as a CSV file - Purpose: Use the real reader
    predictions_parse(text.as_bytes(), "predictions.csv").expect("table")
}

// Define a function called claim with JSON text - Purpose: Parse a claim or stop the test
pub fn claim(text: &str) -> Claim {
    // Parse the text - Purpose: Use the real reader
    claim_parse(text.as_bytes()).expect("claim")
}

// Define a function called variants with CSV text and a metric name - Purpose: Enumerate with default options
pub fn variants(text: &str, metric: &str) -> Vec<Variant> {
    // Name the metric - Purpose: Turn the text into the metric type
    let metric = Metric::metric_from_name(metric).expect("metric");
    // Enumerate and keep the variants - Purpose: Notes are not needed here
    variant_enumerate(&table(text), metric, &Options::default()).expect("variants").0
}

// Define a function called value with variants and choices - Purpose: Find the one standard variant holding all the choices
pub fn value(list: &[Variant], choices: &[(&str, &str)]) -> f64 {
    // Keep the standard variants that hold every choice - Purpose: Choices not listed must not differ
    let found: Vec<&Variant> = list.iter().filter(|item| item.standard && choices.iter().all(|(key, wanted)| item.choices.get(*key).map(String::as_str) == Some(*wanted))).collect();
    // Require exactly one - Purpose: An ambiguous search would hide a mistake
    assert_eq!(found.len(), 1, "{choices:?} found {found:?}");
    // Return its value - Purpose: Hand the number to the caller
    found[0].value.expect("defined value")
}

// Define a function called close with two numbers - Purpose: Compare against hand arithmetic
pub fn close(actual: f64, expected: f64) {
    // Require agreement to one part in one billion - Purpose: Rounding noise only
    assert!((actual - expected).abs() < 1e-9, "actual {actual} expected {expected}");
}

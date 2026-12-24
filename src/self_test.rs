// Import the table reader - Purpose: Parse the vector tables
use crate::predictions::predictions_parse;
// Import the enumeration - Purpose: Compute the vector values
use crate::variant::{variant_enumerate, Metric, Options};

// Define one shipped vector value - Purpose: A table, a metric, a variant name and the value worked by hand
type Vector = (&'static str, &'static str, &'static str, f64);

// Set the ten row table - Purpose: Binary labels
const SELF_TEST_TEN: &str = "label,prediction\n1,1\n1,1\n1,0\n1,0\n0,1\n0,0\n0,0\n0,0\n0,0\n0,0\n";
// Set the tied score table - Purpose: Binary ranking
const SELF_TEST_TIED: &str = "label,score\n1,0.8\n1,0.5\n0,0.5\n0,0.2\n";
// Set the three class table - Purpose: Many class labels
const SELF_TEST_THREE: &str = "label,prediction\na,a\na,a\na,b\nb,b\nb,c\nc,c\n";
// Set the three score table - Purpose: Many class ranking
const SELF_TEST_SCORES: &str = "label,score_a,score_b,score_c\na,0.7,0.2,0.1\na,0.4,0.5,0.1\nb,0.5,0.4,0.1\nc,0.1,0.2,0.7\n";

// List the vectors - Purpose: Each value is a fraction worked by hand
const SELF_TEST_VECTORS: [Vector; 10] = [
    // Check binary F1 - Purpose: Four sevenths
    (SELF_TEST_TEN, "f1", "f1,averaging=binary,positive_class=1", 4.0 / 7.0),
    // Check macro F1 as the mean of class scores - Purpose: Sixty one ninety-firsts
    (SELF_TEST_TEN, "f1", "f1,averaging=macro,formula=mean_of_class_scores", 61.0 / 91.0),
    // Check macro F1 as the score of class means - Purpose: The second formula
    (SELF_TEST_TEN, "f1", "f1,averaging=macro,formula=score_of_class_means", 2436.0 / 3591.0),
    // Check the ranking area - Purpose: Half credit for the tie
    (SELF_TEST_TIED, "roc_auc", "roc_auc,positive_class=1,tie_rule=half", 0.875),
    // Check average precision - Purpose: Five sixths
    (SELF_TEST_TIED, "pr_auc", "pr_auc,formula=average_precision,positive_class=1", 5.0 / 6.0),
    // Check the trapezoid area - Purpose: Eleven twelfths
    (SELF_TEST_TIED, "pr_auc", "pr_auc,formula=trapezoid,positive_class=1", 11.0 / 12.0),
    // Check three class macro F1 - Purpose: Fifty nine ninetieths
    (SELF_TEST_THREE, "f1", "f1,averaging=macro,formula=mean_of_class_scores", 59.0 / 90.0),
    // Check three class weighted recall - Purpose: Four of six
    (SELF_TEST_THREE, "recall", "recall,averaging=weighted", 2.0 / 3.0),
    // Check one against rest - Purpose: Twenty nine thirty-sixths
    (SELF_TEST_SCORES, "roc_auc", "roc_auc,averaging=macro,multiclass=one_vs_rest,tie_rule=half", 29.0 / 36.0),
    // Check one against one - Purpose: Thirteen sixteenths
    (SELF_TEST_SCORES, "roc_auc", "roc_auc,averaging=weighted,multiclass=one_vs_one,tie_rule=half", 13.0 / 16.0),
];

// Define a function running every vector - Purpose: Return the count and the failures
pub fn self_test_run() -> (usize, Vec<String>) {
    // Prepare the failures - Purpose: Collect names
    let mut failures = Vec::new();
    // Loop block: for each vector, recompute - Purpose: Compare with the hand value
    for (rows, metric, name, expected) in SELF_TEST_VECTORS {
        // Compute the named variant - Purpose: Any step failing counts as a failure
        let found = predictions_parse(rows.as_bytes(), "vector.csv").ok().zip(Metric::metric_from_name(metric)).and_then(|(table, metric)| variant_enumerate(&table, metric, &Options::default()).ok()).and_then(|(list, _)| list.into_iter().find(|item| item.name == name)).and_then(|item| item.value);
        // Record a difference - Purpose: One part in one billion
        if !found.is_some_and(|value| (value - expected).abs() < 1e-9) { failures.push(format!("{name}: expected {expected}, got {found:?}")); }
    }
    // Return the count and failures - Purpose: Report both
    (SELF_TEST_VECTORS.len(), failures)
}

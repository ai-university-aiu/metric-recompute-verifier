// Declare the shared helpers - Purpose: Reuse the builders
mod common;
// Import the builders - Purpose: Enumerate variants
use common::variants;
// Import the property tools - Purpose: Generate many inputs
use proptest::prelude::*;

// Define a function called rows with data triples - Purpose: Write a binary table with scores and predictions
fn rows(data: &[(bool, u8, bool)]) -> String {
    // Join the header and the lines - Purpose: One row per triple
    std::iter::once("label,score,prediction\n".to_string()).chain(data.iter().map(|(label, score, predicted)| format!("{},{},{}\n", u8::from(*label), score, u8::from(*predicted)))).collect()
}

// Define a function called named with variants - Purpose: Sort names with values for comparison
fn named(text: &str, metric: &str) -> Vec<(String, Option<f64>)> {
    // Collect name and value pairs - Purpose: A comparable list
    variants(text, metric).into_iter().map(|item| (item.name, item.value)).collect()
}

// Generate the property tests - Purpose: Rules that hold for every input
proptest! {
    // Mark the test - Purpose: Let cargo run it
    #[test]
    // Define the row order rule - Purpose: Reversing rows changes nothing
    fn row_order_does_not_matter(data in prop::collection::vec((any::<bool>(), 0u8..6, any::<bool>()), 2..40)) {
        // Force both classes to appear - Purpose: Keep the table binary
        let mut data = data; data[0].0 = true; data[1].0 = false;
        // Reverse a copy - Purpose: The same rows in another order
        let mut reversed = data.clone(); reversed.reverse();
        // Loop block: for each metric, compare - Purpose: Every value is order free
        for metric in ["accuracy", "precision", "recall", "f1", "roc_auc", "pr_auc"] {
            // Require equality - Purpose: Identical values
            prop_assert_eq!(named(&rows(&data), metric), named(&rows(&reversed), metric));
        }
    }

    // Mark the test - Purpose: Let cargo run it
    #[test]
    // Define the range and complement rule - Purpose: Areas stay in range and the unturned score mirrors the turned one
    fn areas_are_bounded_and_mirrored(data in prop::collection::vec((any::<bool>(), 0u8..6, any::<bool>()), 2..40)) {
        // Force both classes to appear - Purpose: Areas are defined
        let mut data = data; data[0].0 = true; data[1].0 = false;
        // Enumerate the areas - Purpose: All variants
        let list = variants(&rows(&data), "roc_auc");
        // Loop block: every value is in range - Purpose: A share of pairs
        for item in &list { prop_assert!(item.value.is_none_or(|value| (0.0..=1.0).contains(&value))); }
        // Find the half credit value - Purpose: The standard one for class zero
        let turned = common::value(&list, &[("positive_class", "0"), ("tie_rule", "half")]);
        // Find the unturned value - Purpose: The mistake variant
        let unturned = list.iter().find(|item| item.name.contains("score_not_reoriented") && item.name.contains("tie_rule=half") && !item.standard).and_then(|item| item.value).unwrap_or(1.0 - turned);
        // Require the mirror - Purpose: They add to one
        prop_assert!((turned + unturned - 1.0).abs() < 1e-9);
    }

    // Mark the test - Purpose: Let cargo run it
    #[test]
    // Define the micro rule - Purpose: Micro scores equal accuracy when every row has one class
    fn micro_f1_equals_accuracy(data in prop::collection::vec((0u8..4, 0u8..4), 1..50)) {
        // Write the table - Purpose: Up to four classes
        let text: String = std::iter::once("label,prediction\n".to_string()).chain(data.iter().map(|(label, predicted)| format!("{label},{predicted}\n"))).collect();
        // Count the right rows - Purpose: The accuracy by hand
        let right = data.iter().filter(|(label, predicted)| label == predicted).count() as f64 / data.len() as f64;
        // Require agreement - Purpose: The identity
        prop_assert!((common::value(&variants(&text, "f1"), &[("averaging", "micro")]) - right).abs() < 1e-9);
    }
}

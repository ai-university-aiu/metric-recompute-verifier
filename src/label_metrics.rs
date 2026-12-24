// Import the variant types - Purpose: Produce variants
use crate::variant::{variant_new, Metric, Variant};

// Derive copying - Purpose: Counts are small values
#[derive(Clone, Copy, Default)]
// Define the counts of one class - Purpose: Everything a label metric needs
pub struct Counts {
    // Field holding true positives - Purpose: Rightly predicted as the class
    pub true_positive: u64,
    // Field holding false positives - Purpose: Wrongly predicted as the class
    pub false_positive: u64,
    // Field holding false negatives - Purpose: Missed rows of the class
    pub false_negative: u64,
}

// Define a function counting each class from labels and predictions - Purpose: One pass over the rows
pub fn label_metrics_count(labels: &[usize], predicted: &[usize], classes: usize) -> Vec<Counts> {
    // Start every class at zero - Purpose: Absent classes stay zero
    let mut counts = vec![Counts::default(); classes];
    // Loop block: for each row, count it - Purpose: A hit or a miss and a false alarm
    for (&truth, &guess) in labels.iter().zip(predicted) {
        // Conditional block: right rows are true positives, wrong rows count twice - Purpose: Standard confusion counting
        if truth == guess { counts[truth].true_positive += 1; } else { counts[guess].false_positive += 1; counts[truth].false_negative += 1; }
    }
    // Return the counts - Purpose: Hand them on
    counts
}

// Define a function dividing two counts - Purpose: An empty ratio is undefined
fn label_metrics_ratio(top: u64, bottom: u64) -> Option<f64> {
    // Divide when there is something to divide by - Purpose: No silent zero
    (bottom > 0).then(|| top as f64 / bottom as f64)
}

// Define a function giving one score of one class - Purpose: Precision, recall or F1 from counts
fn label_metrics_score(metric: Metric, counts: Counts) -> Option<f64> {
    // Choose the ratio - Purpose: The textbook definitions
    match metric {
        // Arm for precision - Purpose: Right among predicted
        Metric::Precision => label_metrics_ratio(counts.true_positive, counts.true_positive + counts.false_positive),
        // Arm for recall - Purpose: Right among actual
        Metric::Recall => label_metrics_ratio(counts.true_positive, counts.true_positive + counts.false_negative),
        // Arm for F1 - Purpose: Twice the hits over twice the hits plus the errors
        _ => label_metrics_ratio(2 * counts.true_positive, 2 * counts.true_positive + counts.false_positive + counts.false_negative),
    }
}

// Define a function replacing an undefined score by the chosen rule - Purpose: Zero, one or left out
fn label_metrics_fill(score: Option<f64>, rule: &str) -> Option<f64> {
    // Apply the rule - Purpose: Excluded keeps it undefined
    match rule { "zero" => score.or(Some(0.0)), "one" => score.or(Some(1.0)), _ => score }
}

// Define a function averaging defined scores with weights - Purpose: Macro and weighted share it
fn label_metrics_average(scores: &[Option<f64>], weights: &[u64]) -> Option<f64> {
    // Sum weights and weighted scores of defined classes - Purpose: Undefined classes are left out
    let (total, weight) = scores.iter().zip(weights).filter_map(|(score, &weight)| score.map(|score| (score * weight as f64, weight))).fold((0.0, 0u64), |(total, sum), (part, weight)| (total + part, sum + weight));
    // Divide when some weight remains - Purpose: Otherwise undefined
    (weight > 0).then(|| total / weight as f64)
}

// Define a function taking the harmonic mean of two shares - Purpose: The second macro F1 formula
fn label_metrics_harmonic(left: Option<f64>, right: Option<f64>) -> Option<f64> {
    // Combine when both exist, zero when both are zero - Purpose: Follow the published convention
    Some(match (left?, right?) { (a, b) if a + b == 0.0 => 0.0, (a, b) => 2.0 * a * b / (a + b) })
}

// Define a function listing the variants of one rule for undefined ratios - Purpose: Every averaging of precision, recall or F1
fn label_metrics_rule_variants(metric: Metric, classes: &[String], counts: &[Counts], rule: &str) -> Vec<Variant> {
    // Prepare the list - Purpose: Collect variants
    let mut list = Vec::new();
    // Score every class - Purpose: The base of most averages
    let scores: Vec<Option<f64>> = counts.iter().map(|&one| label_metrics_fill(label_metrics_score(metric, one), rule)).collect();
    // Loop block: for each class as positive, add the binary variant - Purpose: One class against the rest
    for (class, score) in classes.iter().zip(&scores) { list.push(variant_new(metric, true, &[("averaging", "binary"), ("positive_class", class)], *score)); }
    // Sum the counts over classes - Purpose: Micro averaging pools them
    let pooled = counts.iter().fold(Counts::default(), |sum, one| Counts { true_positive: sum.true_positive + one.true_positive, false_positive: sum.false_positive + one.false_positive, false_negative: sum.false_negative + one.false_negative });
    // Add the micro variant - Purpose: One score from the pooled counts
    list.push(variant_new(metric, true, &[("averaging", "micro")], label_metrics_fill(label_metrics_score(metric, pooled), rule)));
    // Count the true rows of each class - Purpose: Weights of the weighted average
    let support: Vec<u64> = counts.iter().map(|one| one.true_positive + one.false_negative).collect();
    // Loop block: for macro and weighted, average the class scores - Purpose: Equal weights or support weights
    for (name, weights) in [("macro", vec![1; counts.len()]), ("weighted", support)] {
        // Conditional block: F1 has two formulas, the others one - Purpose: Name the formula only where it exists
        if metric == Metric::F1 {
            // Add the mean of class scores - Purpose: The common formula
            list.push(variant_new(metric, true, &[("averaging", name), ("formula", "mean_of_class_scores")], label_metrics_average(&scores, &weights)));
            // Average precision and recall first - Purpose: Inputs of the second formula
            let mean = |part: Metric| label_metrics_average(&counts.iter().map(|&one| label_metrics_fill(label_metrics_score(part, one), rule)).collect::<Vec<_>>(), &weights);
            // Add the score of class means - Purpose: The second documented formula
            list.push(variant_new(metric, true, &[("averaging", name), ("formula", "score_of_class_means")], label_metrics_harmonic(mean(Metric::Precision), mean(Metric::Recall))));
        // Otherwise take the other branch - Purpose: Cover the remaining case
        } else {
            // Add the plain average - Purpose: Precision or recall
            list.push(variant_new(metric, true, &[("averaging", name)], label_metrics_average(&scores, &weights)));
        }
    }
    // Return the list - Purpose: Hand it on
    list
}

// Define a function listing the label variants of one set of predictions - Purpose: Accuracy, precision, recall or F1
pub fn label_metrics_variants(metric: Metric, classes: &[String], labels: &[usize], predicted: &[usize]) -> Vec<Variant> {
    // Count the classes - Purpose: One pass
    let counts = label_metrics_count(labels, predicted, classes.len());
    // Conditional block: accuracy has a standard and an alternative variant - Purpose: Balanced accuracy is sometimes called accuracy
    if metric == Metric::Accuracy {
        // Count the right rows - Purpose: The numerator
        let right: u64 = counts.iter().map(|one| one.true_positive).sum();
        // Take the recall of each true class - Purpose: Balanced accuracy is their mean
        let recalls: Vec<Option<f64>> = counts.iter().map(|&one| label_metrics_score(Metric::Recall, one)).collect();
        // Return both - Purpose: The share of right rows and the alternative
        return vec![variant_new(metric, true, &[], label_metrics_ratio(right, labels.len() as u64)), variant_new(metric, false, &[("formula", "balanced_accuracy")], label_metrics_average(&recalls, &vec![1; classes.len()]))];
    }
    // Compute the variants under each rule - Purpose: Three rules for undefined ratios
    let rules: Vec<Vec<Variant>> = ["zero", "one", "excluded"].iter().map(|rule| label_metrics_rule_variants(metric, classes, &counts, rule)).collect();
    // Prepare the list - Purpose: Collect variants
    let mut list = Vec::new();
    // Loop block: for each variant, name the rule only when it matters - Purpose: No needless choices
    for (index, first) in rules[0].iter().enumerate() {
        // Conditional block: equal values collapse into one - Purpose: The rule changes nothing here
        if rules[1][index].value == first.value && rules[2][index].value == first.value { list.push(first.clone()); continue; }
        // Loop block: for each rule, keep a named variant - Purpose: The reader sees which rule gives what
        for (position, rule) in ["zero", "one", "excluded"].iter().enumerate() { list.push(rules[position][index].clone().variant_with("zero_division", rule)); }
    }
    // Return the list - Purpose: Hand it on
    list
}

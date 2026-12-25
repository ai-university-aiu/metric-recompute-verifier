// Import the failure helpers - Purpose: Report impossible requests
use crate::error_model::{error_model_configuration, Outcome};
// Import the label metrics - Purpose: Accuracy, precision, recall and F1
use crate::label_metrics::label_metrics_variants;
// Import the table - Purpose: The data
use crate::predictions::Table;
// Import the areas - Purpose: Ranking metrics
use crate::score_metrics::{score_metrics_precision_recall_area as area_precision_recall, score_metrics_pair_counts as area_pairs, score_metrics_roc_auc as area_roc};
// Import ordered maps - Purpose: Deterministic choice order
use std::collections::BTreeMap;

// Derive copying and comparing - Purpose: A small value used everywhere
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// Define the enumeration of metrics - Purpose: The six supported names
pub enum Metric {
    // Variant for accuracy - Purpose: Share of right rows
    Accuracy,
    // Variant for precision - Purpose: Right among predicted
    Precision,
    // Variant for recall - Purpose: Right among actual
    Recall,
    // Variant for F1 - Purpose: Blend of precision and recall
    F1,
    // Variant for the ranking area - Purpose: ROC AUC
    RocAuc,
    // Variant for the precision-recall area - Purpose: PR AUC
    PrAuc,
}

// Add behaviour to metrics - Purpose: Names in both directions
impl Metric {
    // Define reading a name - Purpose: Unknown names give nothing
    pub fn metric_from_name(name: &str) -> Option<Metric> {
        // Choose by name - Purpose: Exact whole names only
        match name { "accuracy" => Some(Metric::Accuracy), "precision" => Some(Metric::Precision), "recall" => Some(Metric::Recall), "f1" => Some(Metric::F1), "roc_auc" => Some(Metric::RocAuc), "pr_auc" => Some(Metric::PrAuc), _ => None }
    }

    // Define giving a name - Purpose: Reports use the same words
    pub fn metric_name(self) -> &'static str {
        // Choose by metric - Purpose: The reverse of reading
        match self { Metric::Accuracy => "accuracy", Metric::Precision => "precision", Metric::Recall => "recall", Metric::F1 => "f1", Metric::RocAuc => "roc_auc", Metric::PrAuc => "pr_auc" }
    }

    // Define whether predicted labels are needed - Purpose: Areas use scores instead
    pub fn metric_uses_labels(self) -> bool {
        // Test for the two areas - Purpose: All others count predicted labels
        !matches!(self, Metric::RocAuc | Metric::PrAuc)
    }
}

// Derive printing, copying and serialising - Purpose: Variants are reported as they are
#[derive(Clone, Debug, serde::Serialize)]
// Define one variant with its value - Purpose: One exact way of computing
pub struct Variant {
    // Field holding the name - Purpose: Metric and choices in one line
    pub name: String,
    // Field marking a documented convention - Purpose: Alternatives never verify a claim
    pub standard: bool,
    // Field holding the choices by field name - Purpose: Compare with the claim
    pub choices: BTreeMap<String, String>,
    // Field holding the formula in words - Purpose: The reader can check it by hand
    pub formula: String,
    // Field holding the value - Purpose: Absent when undefined
    pub value: Option<f64>,
}

// Define a function describing the computation of a metric in words - Purpose: Every variant states its formula
fn variant_formula(metric: Metric, choices: &BTreeMap<String, String>) -> String {
    // Read a choice or an empty word - Purpose: Absent choices select the default text
    let word = |key: &str| choices.get(key).map(String::as_str).unwrap_or("");
    // Choose the base sentence - Purpose: One per metric and formula
    let base = match (metric, word("formula")) {
        // Arm for balanced accuracy - Purpose: The alternative
        (Metric::Accuracy, "balanced_accuracy") => "mean of the recall of each true class",
        // Arm for accuracy - Purpose: Plain share
        (Metric::Accuracy, _) => "right rows divided by all rows",
        // Arm for precision - Purpose: Definition
        (Metric::Precision, _) => "true positives / (true positives + false positives)",
        // Arm for recall - Purpose: Definition
        (Metric::Recall, _) => "true positives / (true positives + false negatives)",
        // Arm for the second F1 formula - Purpose: Harmonic mean of averages
        (Metric::F1, "score_of_class_means") => "harmonic mean of the averaged precision and the averaged recall",
        // Arm for F1 - Purpose: Definition
        (Metric::F1, _) => "2 true positives / (2 true positives + false positives + false negatives)",
        // Arm for the ranking area - Purpose: Pair counting
        (Metric::RocAuc, _) => "share of positive and negative pairs ranked rightly, ties counted as the tie_rule says",
        // Arm for the trapezoid - Purpose: Linear joining
        (Metric::PrAuc, "trapezoid") => "trapezoids under the precision-recall points, starting at recall 0 and precision 1",
        // Arm for average precision - Purpose: Step sum
        (Metric::PrAuc, _) => "sum of the gain in recall times the precision at each distinct score",
    };
    // Add the averaging sentence - Purpose: Say how classes are combined
    base.to_string() + match word("averaging") { "macro" => "; plain mean over classes", "weighted" => "; mean over classes weighted by their true row counts", "micro" => "; counts or rows of all classes pooled first", "binary" => "; the positive class only", _ => "" }
}

// Define a function building a variant from metric, standing, choices and value - Purpose: The name and formula follow from the choices
pub fn variant_new(metric: Metric, standard: bool, choices: &[(&str, &str)], value: Option<f64>) -> Variant {
    // Store the choices - Purpose: Ordered by field name
    let choices: BTreeMap<String, String> = choices.iter().map(|(key, word)| (key.to_string(), word.to_string())).collect();
    // Build the variant and name it - Purpose: Hand it on
    let mut built = Variant { name: String::new(), standard, formula: variant_formula(metric, &choices), choices, value };
    // Give it its name - Purpose: Metric then choices
    built.variant_rename(metric.metric_name());
    // Return it - Purpose: Ready
    built
}

// Add behaviour to variants - Purpose: Add a choice after building
impl Variant {
    // Define naming - Purpose: A stable readable name
    fn variant_rename(&mut self, metric: &str) {
        // Join the metric and the choices - Purpose: Fields come in alphabetical order
        self.name = std::iter::once(metric.to_string()).chain(self.choices.iter().map(|(key, word)| format!("{key}={word}"))).collect::<Vec<_>>().join(",");
    }

    // Define adding a choice - Purpose: Label rules, threshold rules and sources are added late
    pub fn variant_with(mut self, key: &str, word: &str) -> Variant {
        // Keep the metric part of the name - Purpose: It stays first
        let metric = self.name.split(',').next().unwrap_or("").to_string();
        // Add the choice - Purpose: Record it
        self.choices.insert(key.to_string(), word.to_string());
        // Rename - Purpose: The name shows every choice
        self.variant_rename(&metric);
        // Return the variant - Purpose: Chaining
        self
    }
}

// Derive the empty default - Purpose: Variants can be listed with no options
#[derive(Clone, Debug, Default)]
// Define the options of an enumeration - Purpose: What the claim or command fixes
pub struct Options {
    // Field holding a stated threshold - Purpose: Predictions come from scores
    pub threshold: Option<f64>,
    // Field holding the scored class - Purpose: Orient the score column
    pub scored_class: Option<String>,
}

// Define a function finding the two class score column - Purpose: A score column, or the column of the scored class
fn variant_binary_scores(table: &Table, scored: usize) -> Option<&[f64]> {
    // Require two classes and take what exists - Purpose: The plain column wins
    if table.classes.len() != 2 { return None; }
    // Return the plain or the class column - Purpose: Both name the scored class
    table.score.as_deref().or(table.class_scores[scored].as_deref())
}

// Define a function finding the scored class - Purpose: The stated one, or the greater name
fn variant_scored_class(table: &Table, options: &Options) -> Outcome<usize> {
    // Conditional block: a stated class must exist - Purpose: A typing slip is not ignored
    if let Some(name) = &options.scored_class { return table.classes.iter().position(|class| class == name).ok_or_else(|| error_model_configuration(format!("scored_class \"{name}\" is not a class in the predictions"))); }
    // Return the last class - Purpose: The greater of the two names
    Ok(table.classes.len() - 1)
}

// Define a function listing label variants from every prediction source - Purpose: The prediction column and thresholds
fn variant_label_sources(table: &Table, metric: Metric, options: &Options, notes: &mut Vec<String>) -> Outcome<Vec<Variant>> {
    // Find the scored class - Purpose: Needed when predictions come from scores
    let scored = variant_scored_class(table, options)?;
    // Find the score column - Purpose: Only with two classes
    let scores = variant_binary_scores(table, scored);
    // Prepare the list - Purpose: Collect variants
    let mut list = Vec::new();
    // Decide whether thresholds are applied - Purpose: A stated one, or no prediction column
    let apply = scores.filter(|_| options.threshold.is_some() || table.predicted.is_none());
    // Conditional block: apply the threshold under both rules - Purpose: A score equal to it may count either way
    if let Some(scores) = apply {
        // Take the threshold or one half - Purpose: One half is only an assumption
        let threshold = options.threshold.unwrap_or(0.5);
        // Note the assumption - Purpose: Nothing is hidden
        notes.push(format!("predictions come from scores at threshold {threshold}{}; the scored class is {}", if options.threshold.is_none() { ", assumed because none was named" } else { "" }, table.classes[scored]));
        // Loop block: for each rule, predict and count - Purpose: Both conventions
        for (rule, strict) in [("greater_or_equal", false), ("greater", true)] {
            // Predict the scored class above the threshold, otherwise the other - Purpose: Two classes only
            let predicted: Vec<usize> = scores.iter().map(|&score| if score > threshold || (!strict && score == threshold) { scored } else { 1 - scored }).collect();
            // Add the variants of this rule - Purpose: Name the rule
            list.extend(label_metrics_variants(metric, &table.classes, &table.labels, &predicted).into_iter().map(|item| item.variant_with("threshold_rule", rule)));
        }
        // Keep the column as an alternative when a threshold was stated - Purpose: It may disagree with the threshold
        if let Some(column) = &table.predicted { list.extend(label_metrics_variants(metric, &table.classes, &table.labels, column).into_iter().map(|item| { let mut item = item.variant_with("source", "prediction_column"); item.standard = false; item })); }
        // Conditional block: the other class may have its own real column instead of a turned one - Purpose: The scored class choice decides which column is read, even when both exist, the same hazard already covered for roc_auc and pr_auc
        if table.score.is_none() && table.classes.len() == 2 && let Some(own) = table.class_scores[1 - scored].as_deref() {
            // Loop block: for each rule, predict from the other class's own column and count - Purpose: Both conventions, the same as the scored column above
            for (rule, strict) in [("greater_or_equal", false), ("greater", true)] {
                // Predict the other class above the threshold, otherwise the scored one - Purpose: A high value in its own column means that class, not the scored one
                let predicted: Vec<usize> = own.iter().map(|&score| if score > threshold || (!strict && score == threshold) { 1 - scored } else { scored }).collect();
                // Add the variants of this rule - Purpose: Tagged as the independent column, never the default reading
                list.extend(label_metrics_variants(metric, &table.classes, &table.labels, &predicted).into_iter().map(|item| { let mut item = item.variant_with("threshold_rule", rule).variant_with("source", "independent_score_column"); item.standard = false; item }));
            }
        }
    // Otherwise take the other branch - Purpose: Cover the remaining case
    } else {
        // Require the prediction column - Purpose: There is no other way to predict labels
        let column = table.predicted.as_ref().ok_or_else(|| error_model_configuration("this metric needs a prediction column, or a score column with exactly two classes"))?;
        // Note an unused threshold - Purpose: Nothing is hidden
        if options.threshold.is_some() { notes.push("the threshold was not checked because there is no two class score column".to_string()); }
        // Use the column - Purpose: The stored predictions
        list = label_metrics_variants(metric, &table.classes, &table.labels, column);
    }
    // Return the list - Purpose: Hand it on
    Ok(list)
}

// Define a function computing the areas of one positive list - Purpose: Every tie rule or formula
fn variant_areas(metric: Metric, scores: &[f64], positives: &[bool]) -> Vec<(&'static str, &'static str, Option<f64>)> {
    // Count the pairs once for the ranking area - Purpose: One sort serves all three tie rules
    let pairs = if metric == Metric::RocAuc { area_pairs(scores, positives) } else { None };
    // Choose by metric - Purpose: Tie rules for one, formulas for the other
    if metric == Metric::RocAuc { [("tie_rule", "half", 0.5), ("tie_rule", "optimistic", 1.0), ("tie_rule", "pessimistic", 0.0)].iter().map(|&(key, word, credit)| (key, word, pairs.map(|counts| counts.pair_counts_area(credit)))).collect() } else { [("formula", "average_precision", false), ("formula", "trapezoid", true)].iter().map(|&(key, word, trapezoid)| (key, word, area_precision_recall(scores, positives, trapezoid))).collect() }
}

// Define a function listing the areas for two classes - Purpose: Both positive classes and the known mistakes
fn variant_binary_areas(table: &Table, metric: Metric, scores: &[f64], scored: usize) -> Vec<Variant> {
    // Prepare the list - Purpose: Collect variants
    let mut list = Vec::new();
    // Turn the scores around - Purpose: Higher then means the other class
    let turned: Vec<f64> = scores.iter().map(|score| -score).collect();
    // Loop block: for each class as positive, compute - Purpose: The hidden positive class choice
    for (index, class) in table.classes.iter().enumerate() {
        // Mark the positive rows - Purpose: Truth for this class
        let positives: Vec<bool> = table.labels.iter().map(|&label| label == index).collect();
        // Add the rightly oriented variants - Purpose: Standard
        for (key, word, value) in variant_areas(metric, if index == scored { scores } else { &turned }, &positives) { list.push(variant_new(metric, true, &[("positive_class", class), (key, word)], value)); }
        // Conditional block: the other class with the unturned score is a known mistake - Purpose: It explains many wrong reports
        if index != scored { for (key, word, value) in variant_areas(metric, scores, &positives) { list.push(variant_new(metric, false, &[("positive_class", class), (key, word), ("source", "score_not_reoriented")], value)); } }
        // Conditional block: the other class may have its own real column instead of a turned one - Purpose: The scored class choice decides which column is read, even when both exist
        if index != scored && table.score.is_none() && let Some(own) = table.class_scores[index].as_deref() { for (key, word, value) in variant_areas(metric, own, &positives) { list.push(variant_new(metric, false, &[("positive_class", class), (key, word), ("source", "independent_score_column")], value)); } }
        // Conditional block: ranking from predicted labels is another known mistake - Purpose: Labels are not scores
        if let Some(predicted) = table.predicted.as_ref().filter(|_| metric == Metric::RocAuc) {
            // Score each row one or zero - Purpose: Predicted positive or not
            let hard: Vec<f64> = predicted.iter().map(|&guess| if guess == index { 1.0 } else { 0.0 }).collect();
            // Add the alternative with half credit - Purpose: The usual library result
            list.push(variant_new(metric, false, &[("positive_class", class), ("tie_rule", "half"), ("source", "from_predicted_labels")], area_roc(&hard, &positives, 0.5)));
        }
    }
    // Return the list - Purpose: Hand it on
    list
}

// Define a function averaging areas with weights - Purpose: Undefined parts make the average undefined
fn variant_mean(parts: &[(Option<f64>, f64)]) -> Option<f64> {
    // Sum weighted values and weights - Purpose: Any undefined part stops it
    let (total, weight) = parts.iter().try_fold((0.0, 0.0), |(total, sum), &(value, weight)| value.map(|value| (total + value * weight, sum + weight)))?;
    // Divide when some weight remains - Purpose: Otherwise undefined
    (weight > 0.0).then(|| total / weight)
}

// Name the areas of one positive list - Purpose: Field, word and value
type Areas = Vec<(&'static str, &'static str, Option<f64>)>;

// Define a function listing the areas for many classes - Purpose: One against rest and one against one
fn variant_many_areas(table: &Table, metric: Metric) -> Outcome<Vec<Variant>> {
    // Require one score column per class - Purpose: Otherwise many class areas cannot be computed
    let columns: Vec<&Vec<f64>> = table.class_scores.iter().map(|column| column.as_ref().ok_or_else(|| error_model_configuration("this metric needs a score column, or score_<class> columns for every class"))).collect::<Outcome<_>>()?;
    // Count the true rows of each class - Purpose: Weights
    let support: Vec<f64> = (0..table.classes.len()).map(|class| table.labels.iter().filter(|&&label| label == class).count() as f64).collect();
    // Mark the positive rows of each class - Purpose: Truth for one against rest
    let truths: Vec<Vec<bool>> = (0..table.classes.len()).map(|class| table.labels.iter().map(|&label| label == class).collect()).collect();
    // Pool every class and row - Purpose: Micro averaging
    let (pooled, pooled_truth): (Vec<f64>, Vec<bool>) = (columns.iter().flat_map(|column| column.iter().copied()).collect(), truths.iter().flatten().copied().collect());
    // Compute each class against the rest - Purpose: Every tie rule or formula
    let rest: Vec<_> = columns.iter().zip(&truths).map(|(column, truth)| variant_areas(metric, column, truth)).collect();
    // Compute the pooled values - Purpose: Every tie rule or formula
    let micro = variant_areas(metric, &pooled, &pooled_truth);
    // Prepare the list - Purpose: Collect variants
    let mut list = Vec::new();
    // Loop block: for each tie rule or formula, average - Purpose: Three one against rest averages
    for (position, &(key, word, pooled_value)) in micro.iter().enumerate() {
        // Loop block: for macro and weighted - Purpose: Equal or support weights
        for (name, weighted) in [("macro", false), ("weighted", true)] {
            // Average the classes - Purpose: One against rest
            let value = variant_mean(&rest.iter().zip(&support).filter(|(_, rows)| !weighted || **rows > 0.0).map(|(areas, &rows)| (areas[position].2, if weighted { rows } else { 1.0 })).collect::<Vec<_>>());
            // Add the variant - Purpose: Record it
            list.push(variant_new(metric, true, &[("multiclass", "one_vs_rest"), ("averaging", name), (key, word)], value));
        }
        // Add the pooled variant - Purpose: Micro
        list.push(variant_new(metric, true, &[("multiclass", "one_vs_rest"), ("averaging", "micro"), (key, word)], pooled_value));
    }
    // Conditional block: one against one exists for the ranking area only - Purpose: Hand and Till averaging
    if metric == Metric::RocAuc {
        // Compute every pair once - Purpose: Both directions over the rows of the pair
        let mut pairs: Vec<(Areas, f64)> = Vec::new();
        // Split the row numbers by class - Purpose: Each pair visits only its own rows
        let members: Vec<Vec<usize>> = (0..table.classes.len()).map(|class| (0..table.labels.len()).filter(|&row| table.labels[row] == class).collect()).collect();
        // Loop block: for each first class - Purpose: Unordered pairs
        for first in 0..table.classes.len() {
            // Loop block: for each later class - Purpose: Unordered pairs
            for second in first + 1..table.classes.len() {
                // Define one direction - Purpose: Rank the pair rows by one class score
                let direction = |class: usize| { let rows: Vec<usize> = members[first].iter().chain(&members[second]).copied().collect(); let scores: Vec<f64> = rows.iter().map(|&row| columns[class][row]).collect(); let truth: Vec<bool> = rows.iter().map(|&row| table.labels[row] == class).collect(); variant_areas(metric, &scores, &truth) };
                // Average the two directions - Purpose: The pair value
                let both = direction(first).into_iter().zip(direction(second)).map(|(a, b)| (a.0, a.1, variant_mean(&[(a.2, 1.0), (b.2, 1.0)]))).collect();
                // Keep the pair with its row count - Purpose: The weight of the weighted average
                pairs.push((both, support[first] + support[second]));
            }
        }
        // Loop block: for each tie rule, average the pairs - Purpose: Macro and weighted
        for (position, &(key, word, _)) in micro.iter().enumerate() {
            // Loop block: for macro and weighted - Purpose: Equal or row weights
            for (name, weighted) in [("macro", false), ("weighted", true)] {
                // Average the pairs - Purpose: One against one
                let value = variant_mean(&pairs.iter().map(|(areas, rows)| (areas[position].2, if weighted { *rows } else { 1.0 })).collect::<Vec<_>>());
                // Add the variant - Purpose: Record it
                list.push(variant_new(metric, true, &[("multiclass", "one_vs_one"), ("averaging", name), (key, word)], value));
            }
        }
    }
    // Return the list - Purpose: Hand it on
    Ok(list)
}

// Define a function listing every variant of a metric for a table - Purpose: The heart of the tool
pub fn variant_enumerate(table: &Table, metric: Metric, options: &Options) -> Outcome<(Vec<Variant>, Vec<String>)> {
    // Prepare the notes - Purpose: Say what was assumed or unused
    let mut notes = Vec::new();
    // Conditional block: note unused columns - Purpose: Nothing is skipped silently
    if !table.ignored_columns.is_empty() { notes.push(format!("columns not used: {}", table.ignored_columns.join(", "))); }
    // Conditional block: a plain score means nothing with many classes - Purpose: Say that it is unused
    if table.score.is_some() && table.classes.len() > 2 { notes.push("the score column is not used with more than two classes".to_string()); }
    // Choose the family - Purpose: Labels or scores
    let list = if metric.metric_uses_labels() {
        // Count predicted labels - Purpose: Four metrics
        variant_label_sources(table, metric, options, &mut notes)?
    // Otherwise take the other branch - Purpose: Cover the remaining case
    } else {
        // Find the scored class - Purpose: Orient the score
        let scored = variant_scored_class(table, options)?;
        // Note an unused threshold - Purpose: Areas use every threshold
        if options.threshold.is_some() { notes.push("the threshold is not used by this metric".to_string()); }
        // Conditional block: two classes with a score, otherwise many - Purpose: Different formulas apply
        if let Some(scores) = variant_binary_scores(table, scored) {
            // Note the orientation - Purpose: Nothing is hidden
            notes.push(format!("the score column is read as the score of class {}", table.classes[scored]));
            // Compute the two class areas - Purpose: Both positive classes
            variant_binary_areas(table, metric, scores, scored)
        // Otherwise take the other branch - Purpose: Cover the remaining case
        } else {
            // Require at least two classes - Purpose: One class gives no area
            if table.classes.len() < 2 { return Err(error_model_configuration("an area needs at least two classes")); }
            // Compute the many class areas - Purpose: Score columns per class
            variant_many_areas(table, metric)?
        }
    };
    // Return the variants and notes - Purpose: Hand them on
    Ok((list, notes))
}

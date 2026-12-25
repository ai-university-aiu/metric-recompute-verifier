// Import the claim - Purpose: What the author said
use crate::claim::Claim;
// Import the failure helpers - Purpose: Report impossible claims
use crate::error_model::{error_model_configuration, Outcome};
// Import the table - Purpose: The data
use crate::predictions::Table;
// Import the variants - Purpose: Every known way
use crate::variant::{variant_enumerate, Options, Variant};
// Import ordered collections - Purpose: Deterministic grouping
use std::collections::{BTreeMap, BTreeSet};

// Allow this much rounding noise - Purpose: Floating point results differ in the last digits
const VERDICT_NOISE: f64 = 1e-9;

// Derive printing and serialising - Purpose: The report is written as it is
#[derive(Clone, Debug, serde::Serialize)]
// Define the report of one check - Purpose: The verdict with its reasons
pub struct Report {
    // Field holding the tool name - Purpose: Say who produced it
    pub tool: String,
    // Field holding the version - Purpose: Say which rules were used
    pub version: String,
    // Field holding the verdict word - Purpose: The answer
    pub verdict: String,
    // Field holding the metric - Purpose: What was judged
    pub metric: String,
    // Field holding the claimed value - Purpose: What was said
    pub claimed_value: f64,
    // Field holding the tolerance - Purpose: How close was required
    pub tolerance: f64,
    // Field holding the hash - Purpose: Which data was used
    pub predictions_sha256: String,
    // Field holding the row count - Purpose: How much data
    pub rows: usize,
    // Field holding the classes - Purpose: What was found
    pub classes: Vec<String>,
    // Field holding the unnamed choices - Purpose: What the claim left out
    pub missing_fields: Vec<String>,
    // Field holding every matching variant - Purpose: All ways that give the number
    pub matching_variants: Vec<String>,
    // Field holding the matching variants that agree with the claim - Purpose: The stated reading
    pub verifying_variants: Vec<String>,
    // Field holding the notes - Purpose: Assumptions and unused items
    pub notes: Vec<String>,
    // Field holding all variants - Purpose: The reader can check each
    pub variants: Vec<Variant>,
}

// Define a function turning a value into comparable text - Purpose: Tiny noise must not count as a difference
fn verdict_key(value: Option<f64>) -> String {
    // Round to eleven places - Purpose: Undefined stays distinct
    value.map(|value| format!("{value:.11}")).unwrap_or_else(|| "undefined".to_string())
}

// Define a function finding the choices that change the answer and were not stated - Purpose: The underspecified gate
pub fn verdict_missing_fields(table: &Table, claim: &Claim, agreeing: &[&Variant], variants: &[Variant]) -> Vec<String> {
    // Prepare the list - Purpose: Collect field names
    let mut missing = BTreeSet::new();
    // Conditional block: compare averaging groups as whole sets - Purpose: Averagings differ in their other choices
    if !claim.choices.contains_key("averaging") {
        // Group the values by averaging - Purpose: One set per word
        let mut groups: BTreeMap<&str, BTreeSet<String>> = BTreeMap::new();
        // Loop block: for each variant with an averaging, add its value - Purpose: Fill the sets
        for item in agreeing { if let Some(word) = item.choices.get("averaging") { groups.entry(word).or_default().insert(verdict_key(item.value)); } }
        // Report a difference between sets - Purpose: The word changes what can result
        if groups.values().collect::<BTreeSet<_>>().len() > 1 { missing.insert("averaging"); }
    }
    // Loop block: for each other field, compare variants equal in all else - Purpose: Only that choice differs
    for field in ["positive_class", "threshold_rule", "tie_rule", "formula", "zero_division", "multiclass"] {
        // Skip stated fields - Purpose: Nothing is missing there
        if claim.choices.contains_key(field) { continue; }
        // Group values by the remaining choices - Purpose: Pairs that differ only here
        let mut groups: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        // Loop block: for each variant having the field, add its value - Purpose: Fill the groups
        for item in agreeing.iter().filter(|item| item.choices.contains_key(field)) { let rest: Vec<String> = item.choices.iter().filter(|(key, _)| key.as_str() != field).map(|(key, word)| format!("{key}={word}")).collect(); groups.entry(rest.join(",")).or_default().insert(verdict_key(item.value)); }
        // Report any group holding two values - Purpose: The choice changes the answer
        if groups.values().any(|values| values.len() > 1) { missing.insert(field); }
    }
    // Require a threshold when predictions must come from scores - Purpose: There are endless thresholds
    if claim.metric.metric_uses_labels() && claim.threshold.is_none() && table.predicted.is_none() { missing.insert("threshold"); }
    // Conditional block: compare a negated reading against the other class's own real column - Purpose: scored_class is not a claim choice, so the per-field loop above cannot see it
    if claim.scored_class.is_none() {
        // Loop block: for each agreeing reading, find its real-column alternative - Purpose: Same positive class and tie rule, a genuinely different source
        for item in agreeing.iter().filter(|item| item.choices.contains_key("positive_class")) {
            // Find the alternative sharing every other choice - Purpose: Only the column read differs
            if let Some(alternative) = variants.iter().find(|other| other.choices.get("source").is_some_and(|source| source == "independent_score_column") && item.choices.iter().filter(|(key, _)| key.as_str() != "source").all(|(key, word)| other.choices.get(key).is_some_and(|have| have == word)))
                // Report the choice only when the two readings truly disagree - Purpose: A genuine complement gives the same answer either way
                && verdict_key(item.value) != verdict_key(alternative.value) { missing.insert("scored_class"); }
        }
    }
    // Return the names in order - Purpose: Deterministic output
    missing.into_iter().map(str::to_string).collect()
}

// Define a function judging a claim against a table - Purpose: The check command
pub fn verdict_check(table: &Table, claim: &Claim) -> Outcome<Report> {
    // Require a stated positive class to exist - Purpose: A typing slip is not ignored
    if let Some(name) = claim.choices.get("positive_class") && !table.classes.contains(name) { return Err(error_model_configuration(format!("claim: positive_class \"{name}\" is not a class in the predictions"))); }
    // Enumerate under the claimed threshold and scored class - Purpose: All known ways
    let (variants, mut notes) = variant_enumerate(table, claim.metric, &Options { threshold: claim.threshold, scored_class: claim.scored_class.clone() })?;
    // Note stated choices that no variant uses - Purpose: Nothing is ignored silently
    for key in claim.choices.keys() { if !variants.iter().any(|item| item.choices.contains_key(key)) { notes.push(format!("the claim field {key} does not change anything for this data")); } }
    // Test one variant against the number - Purpose: Within the tolerance
    let matches = |item: &&Variant| item.value.is_some_and(|value| (value - claim.value).abs() <= claim.tolerance + VERDICT_NOISE);
    // Notice a named positive class that implies binary averaging - Purpose: No other averaging has a positive class
    let implied_binary = claim.choices.contains_key("positive_class") && !claim.choices.contains_key("averaging") && variants.iter().any(|item| item.choices.get("averaging").is_some_and(|word| word == "binary"));
    // Keep the standard variants that contradict nothing stated or implied - Purpose: The claim as written
    let agreeing: Vec<&Variant> = variants.iter().filter(|item| item.standard && claim.choices.iter().all(|(key, word)| item.choices.get(key).is_none_or(|have| have == word)) && (!implied_binary || item.choices.get("averaging").is_none_or(|have| have == "binary"))).collect();
    // Find the missing choices - Purpose: The gate
    let missing = verdict_missing_fields(table, claim, &agreeing, &variants);
    // Collect all matching names - Purpose: List every explanation
    let matching: Vec<String> = variants.iter().filter(matches).map(|item| item.name.clone()).collect();
    // Collect the agreeing matches - Purpose: What can verify the claim
    let verifying: Vec<String> = agreeing.iter().copied().filter(matches).map(|item| item.name.clone()).collect();
    // Choose the verdict - Purpose: Data first, then completeness, then the number
    let verdict = if claim.predictions_sha256.as_ref().is_some_and(|hash| *hash != table.sha256) { "data_hash_mismatch" } else if !missing.is_empty() { "underspecified" } else if !verifying.is_empty() { "verified" } else if !matching.is_empty() { "matches_other_variant" } else { "no_variant_matches" };
    // Return the report - Purpose: Everything the reader needs
    Ok(Report { tool: env!("CARGO_PKG_NAME").to_string(), version: env!("CARGO_PKG_VERSION").to_string(), verdict: verdict.to_string(), metric: claim.metric.metric_name().to_string(), claimed_value: claim.value, tolerance: claim.tolerance, predictions_sha256: table.sha256.clone(), rows: table.labels.len(), classes: table.classes.clone(), missing_fields: missing, matching_variants: matching, verifying_variants: verifying, notes, variants })
}

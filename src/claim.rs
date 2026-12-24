// Import the failure helpers - Purpose: Report bad claims
use crate::error_model::{error_model_configuration, Outcome};
// Import the strict reader - Purpose: Refuse repeated keys and nesting
use crate::strict_json::{strict_json_failure, strict_json_scalar, FlatObject, Scalar};
// Import the metric names - Purpose: Check the metric
use crate::variant::Metric;
// Import ordered maps - Purpose: Deterministic field order
use std::collections::BTreeMap;

// Set the largest claim file - Purpose: A claim is small
pub const CLAIM_MAXIMUM_BYTES: usize = 64 * 1024;
// Set the largest tolerance a claim may ask for - Purpose: A wide tolerance would match anything
pub const CLAIM_MAXIMUM_TOLERANCE: f64 = 0.05;
// Set the largest tolerance derived from decimals - Purpose: A one decimal claim still needs a close match
pub const CLAIM_DERIVED_TOLERANCE_CAP: f64 = 0.005;

// List the choice fields with their allowed words - Purpose: Unknown words are refused
const CLAIM_WORDS: [(&str, &[&str]); 6] = [
    // Allow the four averaging words - Purpose: How classes are combined
    ("averaging", &["binary", "micro", "macro", "weighted"]),
    // Allow the two threshold rules - Purpose: Whether the threshold itself counts
    ("threshold_rule", &["greater_or_equal", "greater"]),
    // Allow the three tie rules - Purpose: How equal scores count
    ("tie_rule", &["half", "optimistic", "pessimistic"]),
    // Allow the four formulas - Purpose: Which formula of a family
    ("formula", &["mean_of_class_scores", "score_of_class_means", "average_precision", "trapezoid"]),
    // Allow the three zero division words - Purpose: What an empty ratio becomes
    ("zero_division", &["zero", "one", "excluded"]),
    // Allow the two many class methods - Purpose: How ROC AUC handles many classes
    ("multiclass", &["one_vs_rest", "one_vs_one"]),
];

// Derive printing - Purpose: Tests and reports show claims
#[derive(Clone, Debug)]
// Define the structure of one claim - Purpose: Everything the author said
pub struct Claim {
    // Field holding the metric - Purpose: What was measured
    pub metric: Metric,
    // Field holding the claimed number - Purpose: What must be reproduced
    pub value: f64,
    // Field holding the stated choices by field name - Purpose: Compare them with variant choices
    pub choices: BTreeMap<String, String>,
    // Field holding the threshold - Purpose: Turn scores into predictions
    pub threshold: Option<f64>,
    // Field holding the scored class - Purpose: Which class the score column is about
    pub scored_class: Option<String>,
    // Field holding the accepted difference - Purpose: Allow for rounding
    pub tolerance: f64,
    // Field holding the expected hash - Purpose: Notice different predictions
    pub predictions_sha256: Option<String>,
    // Field holding the named tool - Purpose: Recorded and never used
    pub stated_tool: Option<String>,
}

// Define a function reading a number written without an exponent - Purpose: Count its decimals safely
fn claim_number(name: &str, scalar: Scalar) -> Outcome<(f64, String)> {
    // Require a number - Purpose: Quoted numbers are refused
    let Scalar::Number(text) = scalar else { return Err(error_model_configuration(format!("claim: {name} must be a number"))) };
    // Parse the digits - Purpose: Get the value
    let value: f64 = text.parse().map_err(|_| error_model_configuration(format!("claim: {name} is not a number")))?;
    // Refuse exponents and infinities - Purpose: The decimals must be visible
    if text.contains(['e', 'E']) || !value.is_finite() { return Err(error_model_configuration(format!("claim: {name} must be written as a plain number"))); }
    // Return the value and its text - Purpose: The text gives the decimals
    Ok((value, text))
}

// Define a function reading a class name from a text, number or boolean - Purpose: Classes are compared as text
fn claim_class(name: &str, scalar: Scalar) -> Outcome<String> {
    // Choose by kind - Purpose: Accept the three plain kinds
    let text = match scalar {
        // Arm for text and number - Purpose: Use the written form
        Scalar::Text(text) | Scalar::Number(text) => text,
        // Arm for boolean - Purpose: Use the word
        Scalar::Truth(truth) => truth.to_string(),
        // Arm for the rest - Purpose: Refuse null and containers
        _ => return Err(error_model_configuration(format!("claim: {name} must be a class name"))),
    };
    // Return the canonical class name - Purpose: One and one point zero are the same class
    Ok(crate::predictions::predictions_class_name(&text))
}

// Define a function reading a claim from bytes - Purpose: Refuse anything unclear
pub fn claim_parse(bytes: &[u8]) -> Outcome<Claim> {
    // Refuse a huge claim - Purpose: Bounded work
    if bytes.len() > CLAIM_MAXIMUM_BYTES { return Err(error_model_configuration("claim: the file is larger than 64 KiB")); }
    // Read the object with unique keys - Purpose: A repeated key is an error
    let object: FlatObject = serde_json::from_slice(bytes).map_err(|error| strict_json_failure("claim", error, false))?;
    // Prepare the collected parts - Purpose: Required ones start empty
    let (mut metric, mut value, mut tolerance) = (None, None, None);
    // Prepare the optional parts - Purpose: Filled as fields appear
    let mut claim = Claim { metric: Metric::Accuracy, value: 0.0, choices: BTreeMap::new(), threshold: None, scored_class: None, tolerance: 0.0, predictions_sha256: None, stated_tool: None };
    // Loop block: for each field, check and keep it - Purpose: Unknown fields are refused
    for (key, raw) in object.0 {
        // Read the kind of the value - Purpose: Check types
        let scalar = strict_json_scalar(&raw);
        // Choose by field name - Purpose: Each field has its own rule
        match key.as_str() {
            // Arm for the metric - Purpose: One of six names
            "metric" => metric = Some(match scalar { Scalar::Text(text) => Metric::metric_from_name(&text).ok_or_else(|| error_model_configuration(format!("claim: unknown metric \"{text}\"")))?, _ => return Err(error_model_configuration("claim: metric must be text")) }),
            // Arm for the value - Purpose: Keep the written text too
            "value" => value = Some(claim_number("value", scalar)?),
            // Arm for the tolerance - Purpose: A bounded number
            "tolerance" => tolerance = Some(claim_number("tolerance", scalar)?.0),
            // Arm for the threshold - Purpose: Any plain number
            "threshold" => claim.threshold = Some(claim_number("threshold", scalar)?.0),
            // Arm for the positive class - Purpose: Stored as a choice
            "positive_class" => { claim.choices.insert(key.clone(), claim_class(&key, scalar)?); }
            // Arm for the scored class - Purpose: Orient the score column
            "scored_class" => claim.scored_class = Some(claim_class(&key, scalar)?),
            // Arm for the hash - Purpose: Sixty four hexadecimal digits
            "predictions_sha256" => claim.predictions_sha256 = Some(match scalar { Scalar::Text(text) if text.len() == 64 && text.chars().all(|c| c.is_ascii_hexdigit()) => text.to_ascii_lowercase(), _ => return Err(error_model_configuration("claim: predictions_sha256 must be 64 hexadecimal digits")) }),
            // Arm for the tool name - Purpose: Free text
            "stated_tool" => claim.stated_tool = Some(match scalar { Scalar::Text(text) => text, _ => return Err(error_model_configuration("claim: stated_tool must be text")) }),
            // Arm for choice words and unknown names - Purpose: Check against the table
            other => {
                // Find the allowed words - Purpose: An unknown field is refused
                let Some((_, words)) = CLAIM_WORDS.iter().find(|(name, _)| *name == other) else { return Err(error_model_configuration(format!("claim: unknown field \"{other}\""))) };
                // Require an allowed word - Purpose: An unknown value is refused
                let word = match scalar { Scalar::Text(text) if words.contains(&text.as_str()) => text, _ => return Err(error_model_configuration(format!("claim: {other} must be one of {}", words.join(", ")))) };
                // Keep the choice - Purpose: Compare it later
                claim.choices.insert(key.clone(), word);
            }
        }
    }
    // Require the metric - Purpose: Nothing can be checked without it
    claim.metric = metric.ok_or_else(|| error_model_configuration("claim: metric is required"))?;
    // Require the value - Purpose: Nothing can be checked without it
    let (number, text) = value.ok_or_else(|| error_model_configuration("claim: value is required"))?;
    // Require a share - Purpose: All six metrics lie between zero and one
    if !(0.0..=1.0).contains(&number) { return Err(error_model_configuration("claim: value must be between 0 and 1")); }
    // Keep the value - Purpose: Store it
    claim.value = number;
    // Require a fitting formula - Purpose: A precision-recall formula cannot describe F1
    if let Some(formula) = claim.choices.get("formula") {
        // Check the formula family - Purpose: Only F1 and the precision-recall area have formulas
        let fits = match claim.metric { Metric::F1 => formula.ends_with("class_scores") || formula.ends_with("class_means"), Metric::PrAuc => formula == "average_precision" || formula == "trapezoid", _ => false };
        // Refuse a misfit - Purpose: Never ignore a stated choice silently
        if !fits { return Err(error_model_configuration(format!("claim: formula \"{formula}\" does not belong to metric {}", claim.metric.metric_name()))); }
    }
    // Count the written decimals - Purpose: They say how the number was rounded
    let decimals = text.split_once('.').map(|(_, after)| after.len()).unwrap_or(0).min(15);
    // Choose the tolerance - Purpose: The stated one, or half a unit of the last decimal, capped
    claim.tolerance = tolerance.unwrap_or_else(|| (0.5 * 10f64.powi(-(decimals as i32))).min(CLAIM_DERIVED_TOLERANCE_CAP));
    // Require a sensible tolerance - Purpose: Bounded and not negative
    if !(0.0..=CLAIM_MAXIMUM_TOLERANCE).contains(&claim.tolerance) { return Err(error_model_configuration("claim: tolerance must be between 0 and 0.05")); }
    // Return the claim - Purpose: It is complete and typed
    Ok(claim)
}

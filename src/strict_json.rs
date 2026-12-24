// Import the failure helpers - Purpose: Report bad documents
use crate::error_model::{error_model_configuration, error_model_unreadable, Failure};
// Import the visitor tools - Purpose: See every key as it is read
use serde::de::{Deserialize, Deserializer, Error as _, MapAccess, Visitor};
// Import the raw value type - Purpose: Keep the written text of each value
use serde_json::value::RawValue;

// Derive printing - Purpose: Tests show objects
#[derive(Debug)]
// Define one flat object whose keys are unique - Purpose: A repeated key is never silently dropped
pub struct FlatObject(pub Vec<(String, Box<RawValue>)>);

// Define the visitor that builds a flat object - Purpose: Serde calls it for every object
struct FlatVisitor;

// Implement the visiting rules - Purpose: Accept objects only
impl<'de> Visitor<'de> for FlatVisitor {
    // Name the produced type - Purpose: A flat object
    type Value = FlatObject;

    // Describe what is wanted - Purpose: Used in serde messages
    fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
        // Write the description - Purpose: Say that an object is needed
        formatter.write_str("a JSON object")
    }

    // Read one object - Purpose: Check every key against the ones already seen
    fn visit_map<A: MapAccess<'de>>(self, mut access: A) -> Result<FlatObject, A::Error> {
        // Keep the entries in order - Purpose: Columns keep their order
        let mut entries: Vec<(String, Box<RawValue>)> = Vec::new();
        // Keep the keys seen - Purpose: Find repeats quickly
        let mut seen = std::collections::BTreeSet::new();
        // Loop block: for each entry, refuse a repeat and keep it - Purpose: Unique keys only
        while let Some((key, value)) = access.next_entry::<String, Box<RawValue>>()? {
            // Refuse a repeated key - Purpose: Two values for one name are ambiguous
            if !seen.insert(key.clone()) { return Err(A::Error::custom(format!("the key \"{key}\" is repeated"))); }
            // Keep the entry - Purpose: Store it
            entries.push((key, value));
        }
        // Return the object - Purpose: All keys were unique
        Ok(FlatObject(entries))
    }
}

// Let serde build flat objects - Purpose: Use them inside lists
impl<'de> Deserialize<'de> for FlatObject {
    // Read through the visitor - Purpose: Apply the unique key rule
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<FlatObject, D::Error> {
        // Ask for a map - Purpose: Anything else is an error
        deserializer.deserialize_map(FlatVisitor)
    }
}

// Define one plain value - Purpose: Nested values are never accepted
pub enum Scalar {
    // Variant for text - Purpose: A quoted string
    Text(String),
    // Variant for a number - Purpose: Keep the written digits
    Number(String),
    // Variant for true or false - Purpose: A boolean
    Truth(bool),
    // Variant for null - Purpose: An absent value
    Null,
    // Variant for a list or object - Purpose: Refused by every caller
    Nested,
}

// Define a function reading the kind of one raw value - Purpose: Decide from its first character
pub fn strict_json_scalar(raw: &RawValue) -> Scalar {
    // Take the written text - Purpose: It is already valid JSON
    let text = raw.get().trim();
    // Choose by the first character - Purpose: JSON values are told apart that way
    match text.chars().next() {
        // Arm for a string - Purpose: Decode its escapes
        Some('"') => serde_json::from_str::<String>(text).map(Scalar::Text).unwrap_or(Scalar::Nested),
        // Arm for a boolean - Purpose: Compare with the word true
        Some('t') | Some('f') => Scalar::Truth(text == "true"),
        // Arm for null - Purpose: No value
        Some('n') => Scalar::Null,
        // Arm for containers - Purpose: Mark them nested
        Some('{') | Some('[') => Scalar::Nested,
        // Arm for numbers - Purpose: Keep the digits
        _ => Scalar::Number(text.to_string()),
    }
}

// Define a function turning a JSON error into a failure - Purpose: Syntax faults differ from shape faults
pub fn strict_json_failure(what: &str, error: serde_json::Error, syntax_is_unreadable: bool) -> Failure {
    // Build the message - Purpose: Name the document and the place
    let message = format!("{what}: {error}");
    // Choose the kind - Purpose: A broken predictions file is unreadable input, anything else is a schema error
    if syntax_is_unreadable && (error.is_syntax() || error.is_eof()) { error_model_unreadable(message) } else { error_model_configuration(message) }
}

// Import the variant - Purpose: List them
use crate::variant::Variant;
// Import the check report - Purpose: Write it
use crate::verdict::Report;

// Derive serialising - Purpose: Written as JSON
#[derive(serde::Serialize)]
// Define the report of the variants command - Purpose: Values without a claim
pub struct VariantsReport {
    // Field holding the tool name - Purpose: Say who produced it
    pub tool: String,
    // Field holding the version - Purpose: Say which rules were used
    pub version: String,
    // Field holding the metric - Purpose: What was computed
    pub metric: String,
    // Field holding the hash - Purpose: Which data was used
    pub predictions_sha256: String,
    // Field holding the row count - Purpose: How much data
    pub rows: usize,
    // Field holding the classes - Purpose: What was found
    pub classes: Vec<String>,
    // Field holding the notes - Purpose: Assumptions and unused items
    pub notes: Vec<String>,
    // Field holding the variants - Purpose: The list
    pub variants: Vec<Variant>,
}

// Define a function writing any report as JSON - Purpose: Stable order from the structure
pub fn report_json<T: serde::Serialize>(report: &T) -> String {
    // Serialise with indentation and a final line end - Purpose: Readable and repeatable
    serde_json::to_string_pretty(report).unwrap_or_default() + "\n"
}

// Define a function writing variants as text lines - Purpose: One line per variant
fn report_variant_lines(variants: &[Variant]) -> String {
    // Write value, standing and name - Purpose: Scan by eye
    variants.iter().map(|item| format!("  {} {}{}\n", item.value.map(|value| value.to_string()).unwrap_or_else(|| "undefined".to_string()), item.name, if item.standard { "" } else { " (alternative)" })).collect()
}

// Define a function cleaning a text for a terminal - Purpose: Data must not send control codes
fn report_clean(text: &str) -> String {
    // Replace control characters except line ends - Purpose: Class and column names come from files
    text.chars().map(|c| if c.is_control() && c != '\n' { '?' } else { c }).collect()
}

// Define a function writing a check report as text - Purpose: For people
pub fn report_check_text(report: &Report) -> String {
    // Write the headline facts - Purpose: Verdict first
    let mut text = format!("verdict: {}\nmetric: {}\nclaimed value: {}\ntolerance: {}\nrows: {}\nclasses: {}\npredictions sha256: {}\n", report.verdict, report.metric, report.claimed_value, report.tolerance, report.rows, report.classes.join(", "), report.predictions_sha256);
    // Loop block: for each list, write it - Purpose: Missing fields, matches and notes
    for (title, items) in [("missing fields", &report.missing_fields), ("matching variants", &report.matching_variants), ("notes", &report.notes)] {
        // Write the title and items - Purpose: An empty list says none
        text += &format!("{title}:{}\n", if items.is_empty() { " none".to_string() } else { items.iter().map(|item| format!("\n  {item}")).collect() });
    }
    // Append all variants and clean - Purpose: Every value is visible
    report_clean(&(text + "all variants:\n" + &report_variant_lines(&report.variants)))
}

// Define a function writing a variants report as text - Purpose: For people
pub fn report_variants_text(report: &VariantsReport) -> String {
    // Write the facts, notes and variants and clean - Purpose: Every value is visible
    report_clean(&format!("metric: {}\nrows: {}\nclasses: {}\npredictions sha256: {}\n{}variants:\n{}", report.metric, report.rows, report.classes.join(", "), report.predictions_sha256, report.notes.iter().map(|note| format!("note: {note}\n")).collect::<String>(), report_variant_lines(&report.variants)))
}

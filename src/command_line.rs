// Import the claim reader - Purpose: The check command
use crate::claim::{claim_parse, CLAIM_MAXIMUM_BYTES};
// Import the failure types - Purpose: Map to exit codes
use crate::error_model::{error_model_configuration, Outcome};
// Import the table reader - Purpose: Both data commands
use crate::predictions::{predictions_parse, Table, PREDICTIONS_MAXIMUM_BYTES};
// Import the writers - Purpose: JSON and text
use crate::report::{report_check_text, report_json, report_variants_text, VariantsReport};
// Import the storage door - Purpose: All bytes pass through it
use crate::storage_adapter::Storage;
// Import the variants - Purpose: The variants command
use crate::variant::{variant_enumerate, Metric, Options};
// Import the verdict - Purpose: The check command
use crate::verdict::verdict_check;
// Import the argument parser tools - Purpose: Declare the commands
use clap::{Parser, Subcommand, ValueEnum};

// Derive the parser - Purpose: clap builds it
#[derive(Parser)]
// Describe the program - Purpose: Help and version text
#[command(name = "metric_recompute_verifier", version, about = "Recompute a claimed model metric from stored predictions.")]
// Define the whole command line - Purpose: One subcommand
struct Arguments {
    // Mark the field as a subcommand - Purpose: clap reads it
    #[command(subcommand)]
    // Field holding the command - Purpose: What to do
    command: Command,
}

// Derive the value parser and copying - Purpose: A two word option
#[derive(Clone, Copy, ValueEnum)]
// Define the output formats - Purpose: Machines or people
enum OutputFormat {
    // Variant for JSON - Purpose: The default
    Json,
    // Variant for text - Purpose: For people
    Text,
}

// Derive the subcommands - Purpose: clap builds them
#[derive(Subcommand)]
// Define the three commands - Purpose: The published contract
enum Command {
    // Describe check - Purpose: Help text
    #[command(rename_all = "snake_case", about = "Judge a claim against stored predictions.")]
    // Variant for check - Purpose: The main gate
    Check {
        // Mark as an option - Purpose: Named
        #[arg(long)]
        // Field holding the predictions location - Purpose: The data
        predictions: String,
        // Mark as an option - Purpose: Named
        #[arg(long)]
        // Field holding the claim location - Purpose: The claim
        claim: String,
        // Mark as an option with a default - Purpose: JSON unless asked
        #[arg(long, value_enum, default_value = "json")]
        // Field holding the format - Purpose: Choose the writer
        output_format: OutputFormat,
        // Mark as an option - Purpose: Named
        #[arg(long)]
        // Field holding the report location - Purpose: Write there instead of printing
        out: Option<String>,
    },
    // Describe variants - Purpose: Help text
    #[command(rename_all = "snake_case", about = "List every known variant of a metric with its value.")]
    // Variant for variants - Purpose: Explore without a claim
    Variants {
        // Mark as an option - Purpose: Named
        #[arg(long)]
        // Field holding the predictions location - Purpose: The data
        predictions: String,
        // Mark as an option - Purpose: Named
        #[arg(long)]
        // Field holding the metric name - Purpose: What to compute
        metric: String,
        // Mark as an option that may be negative - Purpose: Scores may be below zero
        #[arg(long, allow_negative_numbers = true)]
        // Field holding the threshold - Purpose: Turn scores into predictions
        threshold: Option<f64>,
        // Mark as an option - Purpose: Named
        #[arg(long)]
        // Field holding the scored class - Purpose: Orient the score column
        scored_class: Option<String>,
        // Mark as an option with a default - Purpose: JSON unless asked
        #[arg(long, value_enum, default_value = "json")]
        // Field holding the format - Purpose: Choose the writer
        output_format: OutputFormat,
        // Mark as an option - Purpose: Named
        #[arg(long)]
        // Field holding the report location - Purpose: Write there instead of printing
        out: Option<String>,
    },
    // Describe self_test - Purpose: Help text
    #[command(name = "self_test", about = "Check the arithmetic against the shipped test vectors.")]
    // Variant for the self test - Purpose: Trust on this machine
    SelfTest,
}

// Define a function loading a table from a location - Purpose: Both data commands do it
fn command_line_table(store: &dyn Storage, location: &str) -> Outcome<Table> {
    // Read and parse - Purpose: The name ending chooses the format
    predictions_parse(&store.storage_read(location, PREDICTIONS_MAXIMUM_BYTES)?, location)
}

// Define a function delivering a report - Purpose: Print it or store it
fn command_line_deliver(store: &dyn Storage, out: Option<String>, text: String, printed: &mut Vec<u8>) -> Outcome<()> {
    // Conditional block: store when a location was given, otherwise print - Purpose: One or the other
    match out { Some(location) => store.storage_write(&location, text.as_bytes()), None => { printed.extend_from_slice(text.as_bytes()); Ok(()) } }
}

// Define a function running one parsed command - Purpose: Return the exit code of success or finding
fn command_line_run(command: Command, store: &dyn Storage, printed: &mut Vec<u8>) -> Outcome<i32> {
    // Choose by command - Purpose: Three commands
    match command {
        // Arm for check - Purpose: Read, judge, report
        Command::Check { predictions, claim, output_format, out } => {
            // Load the table - Purpose: Data first
            let table = command_line_table(store, &predictions)?;
            // Load the claim - Purpose: Then the claim
            let claim = claim_parse(&store.storage_read(&claim, CLAIM_MAXIMUM_BYTES as u64)?)?;
            // Judge - Purpose: The gate
            let report = verdict_check(&table, &claim)?;
            // Write the chosen format - Purpose: Text or JSON
            let text = match output_format { OutputFormat::Json => report_json(&report), OutputFormat::Text => report_check_text(&report) };
            // Deliver it - Purpose: Print or store
            command_line_deliver(store, out, text, printed)?;
            // Return zero only for verified - Purpose: Everything else is a finding
            Ok(if report.verdict == "verified" { 0 } else { 1 })
        }
        // Arm for variants - Purpose: Read, compute, list
        Command::Variants { predictions, metric, threshold, scored_class, output_format, out } => {
            // Require a known metric - Purpose: Before reading anything
            let metric = Metric::metric_from_name(&metric).ok_or_else(|| error_model_configuration(format!("unknown metric \"{metric}\"")))?;
            // Require a finite threshold - Purpose: Not a number cannot split scores
            if threshold.is_some_and(|value| !value.is_finite()) { return Err(error_model_configuration("the threshold must be a finite number")); }
            // Load the table - Purpose: The data
            let table = command_line_table(store, &predictions)?;
            // Enumerate - Purpose: Every variant
            let (variants, notes) = variant_enumerate(&table, metric, &Options { threshold, scored_class: scored_class.map(|name| crate::predictions::predictions_class_name(&name)) })?;
            // Build the report - Purpose: Facts and values
            let report = VariantsReport { tool: env!("CARGO_PKG_NAME").to_string(), version: env!("CARGO_PKG_VERSION").to_string(), metric: metric.metric_name().to_string(), predictions_sha256: table.sha256.clone(), rows: table.labels.len(), classes: table.classes.clone(), notes, variants };
            // Write the chosen format - Purpose: Text or JSON
            let text = match output_format { OutputFormat::Json => report_json(&report), OutputFormat::Text => report_variants_text(&report) };
            // Deliver it - Purpose: Print or store
            command_line_deliver(store, out, text, printed)?;
            // Return success - Purpose: Listing is never a finding
            Ok(0)
        }
        // Arm for the self test - Purpose: Run the shipped vectors
        Command::SelfTest => {
            // Run them - Purpose: Collect failures
            let (count, failures) = crate::self_test::self_test_run();
            // Write the outcome - Purpose: Name each failure
            printed.extend_from_slice(format!("self_test: {count} vectors, {} failures\n{}", failures.len(), failures.iter().map(|line| format!("{line}\n")).collect::<String>()).as_bytes());
            // Return four on failure - Purpose: Wrong arithmetic is an internal error
            Ok(if failures.is_empty() { 0 } else { 4 })
        }
    }
}

// Define a function executing a whole command line - Purpose: Arguments in, exit code out
pub fn command_line_execute(arguments: &[String], store: &dyn Storage, printed: &mut Vec<u8>, errors: &mut Vec<u8>) -> i32 {
    // Parse the arguments - Purpose: Before touching storage
    let parsed = match Arguments::try_parse_from(arguments) {
        // Arm for a good command line - Purpose: Go on
        Ok(parsed) => parsed,
        // Arm for help, version and mistakes - Purpose: Help succeeds, mistakes exit two
        Err(error) => {
            // Choose the stream - Purpose: Help is printed, mistakes are errors
            let target = if error.use_stderr() { errors } else { printed };
            // Write the message - Purpose: Show it
            target.extend_from_slice(error.to_string().as_bytes());
            // Return the code - Purpose: Zero for help, two otherwise
            return if error.use_stderr() { 2 } else { 0 };
        }
    };
    // Run and translate failures - Purpose: One place for error output
    command_line_run(parsed.command, store, printed).unwrap_or_else(|failure| {
        // Write the message without control codes - Purpose: File names and data may appear in it
        errors.extend_from_slice(format!("error: {}\n", failure.message.chars().map(|c| if c.is_control() { '?' } else { c }).collect::<String>()).as_bytes());
        // Return the code of the failure - Purpose: The published table
        failure.exit_code()
    })
}

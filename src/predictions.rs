// Import the failure helpers - Purpose: Report bad tables
use crate::error_model::{error_model_configuration, error_model_unreadable, Outcome};
// Import the strict reader - Purpose: Refuse repeated keys
use crate::strict_json::{strict_json_failure, strict_json_scalar, FlatObject, Scalar};
// Import the hash - Purpose: Identify the file
use sha2::{Digest, Sha256};
// Import ordered collections - Purpose: Deterministic class and column order
use std::collections::{BTreeMap, BTreeSet};

// Set the largest predictions file - Purpose: Bounded memory
pub const PREDICTIONS_MAXIMUM_BYTES: u64 = 64 * 1024 * 1024;
// Set the largest row count - Purpose: Bounded work
pub const PREDICTIONS_MAXIMUM_ROWS: usize = 1_000_000;
// Set the largest class count - Purpose: Pairwise work grows with the square
pub const PREDICTIONS_MAXIMUM_CLASSES: usize = 100;
// Set the largest number of columns - Purpose: Sixty four others plus one score per class
pub const PREDICTIONS_MAXIMUM_COLUMNS: usize = 164;
// Set the largest decoded Parquet size - Purpose: A small file cannot expand without bound
pub const PREDICTIONS_MAXIMUM_DECODED_BYTES: i64 = 256 * 1024 * 1024;

// Set the largest number of cells - Purpose: Rows times columns is bounded
pub const PREDICTIONS_MAXIMUM_CELLS: usize = 10_000_000;
// Set the longest class name - Purpose: Reports stay small
pub const PREDICTIONS_MAXIMUM_CLASS_LENGTH: usize = 256;
// Set the most cell text a Parquet file may expand to - Purpose: A dictionary can repeat a long text endlessly
pub const PREDICTIONS_MAXIMUM_TEXT_BYTES: usize = 256 * 1024 * 1024;

// Define a function checking the cell count - Purpose: Every reader applies the same limit
fn predictions_cells(rows: usize, columns: usize) -> Outcome<()> {
    // Refuse too many cells - Purpose: Bounded memory
    if rows.saturating_mul(columns) > PREDICTIONS_MAXIMUM_CELLS { return Err(error_model_configuration("predictions: rows times columns is over ten million")); }
    // Accept the size - Purpose: Within limits
    Ok(())
}

// Derive printing - Purpose: Tests show tables
#[derive(Clone, Debug)]
// Define the table of predictions - Purpose: Columns ready for counting
pub struct Table {
    // Field holding the class names in order - Purpose: Everything else refers to them by position
    pub classes: Vec<String>,
    // Field holding the true class of each row - Purpose: The reference
    pub labels: Vec<usize>,
    // Field holding the predicted class of each row - Purpose: Present when the file has the column
    pub predicted: Option<Vec<usize>>,
    // Field holding the score of each row - Purpose: Present when the file has the column
    pub score: Option<Vec<f64>>,
    // Field holding one score list per class - Purpose: Empty for classes without a column
    pub class_scores: Vec<Option<Vec<f64>>>,
    // Field holding unused column names - Purpose: Nothing is skipped silently
    pub ignored_columns: Vec<String>,
    // Field holding the hash of the file bytes - Purpose: Show which data was used
    pub sha256: String,
}

// Define the columns read from a file - Purpose: A common shape for the three formats
struct Columns {
    // Field holding the names - Purpose: Unique column names
    names: Vec<String>,
    // Field holding the cells by column - Purpose: None means an absent value
    cells: Vec<Vec<Option<String>>>,
}

// Define a function giving the hexadecimal hash of bytes - Purpose: Identify the data
pub fn predictions_sha256(bytes: &[u8]) -> String {
    // Hash and write two digits per byte - Purpose: The usual text form
    Sha256::digest(bytes).iter().map(|byte| format!("{byte:02x}")).collect()
}

// Define a function giving the canonical name of a class - Purpose: One and one point zero are the same class
pub fn predictions_class_name(text: &str) -> String {
    // Drop surrounding space - Purpose: Space is not part of a name
    let text = text.trim();
    // Conditional block: a whole number with a zero fraction loses it - Purpose: Libraries write labels both ways
    if let Some((whole, fraction)) = text.split_once('.') {
        // Take the digits after an optional minus - Purpose: Only plain numbers are changed
        let digits = whole.strip_prefix('-').unwrap_or(whole);
        // Return the whole part when the rest is zeros - Purpose: Same class
        if !digits.is_empty() && digits.chars().all(|c| c.is_ascii_digit()) && !fraction.is_empty() && fraction.chars().all(|c| c == '0') { return whole.to_string(); }
    }
    // Return the text - Purpose: Every other name stays
    text.to_string()
}

// Define a function making empty columns from names - Purpose: Check the names once for every format
fn predictions_new_columns(names: Vec<String>) -> Outcome<Columns> {
    // Refuse too many columns - Purpose: Bounded memory
    if names.len() > PREDICTIONS_MAXIMUM_COLUMNS { return Err(error_model_configuration("predictions: too many columns")); }
    // Refuse a repeated column - Purpose: Two columns of one name are ambiguous
    if names.iter().collect::<BTreeSet<_>>().len() != names.len() { return Err(error_model_configuration("predictions: a column name is repeated")); }
    // Return the empty columns - Purpose: Rows are added next
    Ok(Columns { cells: names.iter().map(|_| Vec::new()).collect(), names })
}

// Define a function reading comma separated values - Purpose: The first input format
fn predictions_read_csv(bytes: &[u8]) -> Outcome<Columns> {
    // Open the reader - Purpose: The first line names the columns
    let mut reader = csv::ReaderBuilder::new().from_reader(bytes);
    // Read the names - Purpose: A broken header is unreadable
    let header = reader.headers().map_err(|error| error_model_unreadable(format!("predictions: {error}")))?;
    // Make the columns - Purpose: Trim the names
    let mut columns = predictions_new_columns(header.iter().map(|name| name.trim_start_matches('\u{feff}').trim().to_string()).collect())?;
    // Loop block: for each record, keep its cells - Purpose: Every row has every column
    for (number, record) in reader.records().enumerate() {
        // Refuse too many rows - Purpose: Bounded work
        if number >= PREDICTIONS_MAXIMUM_ROWS { return Err(error_model_configuration("predictions: more than 1000000 rows")); }
        // Refuse too many cells - Purpose: Bounded memory
        predictions_cells(number + 1, columns.names.len())?;
        // Decode the record - Purpose: A ragged or non text row is unreadable
        let record = record.map_err(|error| error_model_unreadable(format!("predictions: {error}")))?;
        // Loop block: for each cell, keep it - Purpose: An empty cell is absent
        for (index, cell) in record.iter().enumerate() { columns.cells[index].push(Some(cell.trim().to_string()).filter(|text| !text.is_empty())); }
    }
    // Return the columns - Purpose: Hand them on
    Ok(columns)
}

// Define a function reading a JSON array of flat objects - Purpose: The second input format
fn predictions_read_json(bytes: &[u8]) -> Outcome<Columns> {
    // Read the rows with unique keys - Purpose: A repeated key is an error
    let rows: Vec<FlatObject> = serde_json::from_slice(bytes).map_err(|error| strict_json_failure("predictions", error, true))?;
    // Refuse too many rows - Purpose: Bounded work
    if rows.len() > PREDICTIONS_MAXIMUM_ROWS { return Err(error_model_configuration("predictions: more than 1000000 rows")); }
    // Take the names from the first row - Purpose: All rows must share them
    let mut columns = predictions_new_columns(rows.first().map(|row| row.0.iter().map(|(key, _)| key.clone()).collect()).unwrap_or_default())?;
    // Map each name to its position - Purpose: Key order may differ between rows
    let positions: BTreeMap<String, usize> = columns.names.iter().cloned().zip(0..).collect();
    // Refuse too many cells - Purpose: Bounded memory
    predictions_cells(rows.len(), columns.names.len())?;
    // Loop block: for each row, place its cells - Purpose: Missing or extra keys are refused
    for row in rows {
        // Require the same number of keys - Purpose: Keys are unique, so equal counts and known names mean equal sets
        if row.0.len() != positions.len() { return Err(error_model_configuration("predictions: every JSON row must have the same keys")); }
        // Loop block: for each entry, keep it - Purpose: Convert plain values to text
        for (key, raw) in row.0 {
            // Find the column - Purpose: An unknown key is refused
            let index = *positions.get(&key).ok_or_else(|| error_model_configuration("predictions: every JSON row must have the same keys"))?;
            // Convert the value - Purpose: Containers are refused
            let cell = match strict_json_scalar(&raw) { Scalar::Text(text) => Some(text).filter(|text| !text.trim().is_empty()), Scalar::Number(text) => Some(text), Scalar::Truth(truth) => Some(truth.to_string()), Scalar::Null => None, Scalar::Nested => return Err(error_model_configuration("predictions: nested values are not accepted")) };
            // Keep the cell - Purpose: Store it
            columns.cells[index].push(cell);
        }
    }
    // Return the columns - Purpose: Hand them on
    Ok(columns)
}

// Define a function writing a fixed point number as text - Purpose: A decimal column holds a whole number and a scale
fn predictions_decimal_text(bytes: &[u8], scale: i32) -> Option<String> {
    // Accept up to sixteen bytes and a sensible scale - Purpose: Wider numbers are refused when the column is used
    if bytes.is_empty() || bytes.len() > 16 || !(0..=38).contains(&scale) { return None; }
    // Start from the sign of the first byte - Purpose: The bytes are a signed number, most significant first
    let start: i128 = if bytes[0] & 0x80 == 0 { 0 } else { -1 };
    // Take in the bytes one by one - Purpose: Build the whole number
    let number = bytes.iter().fold(start, |number, &byte| (number << 8) | i128::from(byte));
    // Write the digits with at least one before the point - Purpose: Small numbers need leading zeros
    let mut digits = format!("{:0>width$}", number.unsigned_abs(), width = scale as usize + 1);
    // Conditional block: place the point - Purpose: A scale of zero has none
    if scale > 0 { digits.insert(digits.len() - scale as usize, '.'); }
    // Return the text with its sign - Purpose: The exact value
    Some(if number < 0 { format!("-{digits}") } else { digits })
}

// Define a function giving the truth value a class name stands for - Purpose: Data frames write True, true or TRUE
fn predictions_truth_word(name: &str) -> Option<bool> {
    // Choose by the written word - Purpose: Only the three usual spellings
    match name { "True" | "true" | "TRUE" => Some(true), "False" | "false" | "FALSE" => Some(false), _ => None }
}

// Define a function giving another class name the style of the labels - Purpose: True and 1 are one class, as in the usual libraries
fn predictions_like_labels(name: String, labels: &[String]) -> String {
    // Conditional block: numbered labels turn a truth word into its number - Purpose: One is true and zero is false
    if labels.iter().all(|label| label == "0" || label == "1") {
        // Return the number or the name - Purpose: Other names stay
        return predictions_truth_word(&name).map_or(name, |truth| u8::from(truth).to_string());
    }
    // Keep the name unless every label is a truth word and it is a number for one - Purpose: No guessing
    if !(labels.iter().all(|label| predictions_truth_word(label).is_some()) && (name == "0" || name == "1")) { return name; }
    // Note the wanted value - Purpose: One is true
    let wanted = name == "1";
    // Use a label of that value when one exists - Purpose: The exact spelling of the file
    if let Some(label) = labels.iter().find(|label| predictions_truth_word(label) == Some(wanted)) { return label.clone(); }
    // Write the missing word in the style of the first label - Purpose: All labels may share one value
    let word = if wanted { "true" } else { "false" };
    // Choose the letter case - Purpose: Match the file
    match labels.first().map(String::as_str) { Some("True" | "False") => if wanted { "True" } else { "False" }.to_string(), Some("TRUE" | "FALSE") => word.to_uppercase(), _ => word.to_string() }
}

// Define a function reading a Parquet file - Purpose: The third input format
fn predictions_read_parquet(bytes: &[u8]) -> Outcome<Columns> {
    // Import the reader parts - Purpose: Row by row reading needs no other library
    use parquet::file::reader::{FileReader, SerializedFileReader};
    // Import the field kinds - Purpose: Convert every cell to text
    use parquet::record::Field;
    // Turn a decoder error into a failure - Purpose: Corrupt files are unreadable
    let broken = |error: parquet::errors::ParquetError| error_model_unreadable(format!("predictions: {error}"));
    // Open the file - Purpose: The footer is read first
    let reader = SerializedFileReader::new(bytes::Bytes::copy_from_slice(bytes)).map_err(broken)?;
    // Take the metadata - Purpose: Sizes are known before decoding
    let metadata = reader.metadata();
    // Refuse too many rows or too much decoded data - Purpose: Bounded memory
    if metadata.file_metadata().num_rows() > PREDICTIONS_MAXIMUM_ROWS as i64 || metadata.row_groups().iter().map(|group| group.total_byte_size().max(0)).fold(0i64, i64::saturating_add) > PREDICTIONS_MAXIMUM_DECODED_BYTES { return Err(error_model_configuration("predictions: the Parquet file is over the row or size limit")); }
    // Make the columns from the schema - Purpose: Only top level columns are read
    let mut columns = predictions_new_columns(metadata.file_metadata().schema().get_fields().iter().map(|field| field.name().to_string()).collect())?;
    // Refuse too many cells - Purpose: Bounded memory
    predictions_cells(metadata.file_metadata().num_rows().max(0) as usize, columns.names.len())?;
    // Count the text decoded so far - Purpose: Stop an expanding file early
    let mut text_bytes = 0usize;
    // Loop block: for each row, keep its cells - Purpose: Decode in order
    for (number, row) in reader.get_row_iter(None).map_err(broken)?.enumerate() {
        // Refuse more rows than announced limits - Purpose: The footer could lie
        if number >= PREDICTIONS_MAXIMUM_ROWS { return Err(error_model_configuration("predictions: more than 1000000 rows")); }
        // Decode the row - Purpose: A corrupt page is unreadable
        let row = row.map_err(broken)?;
        // Loop block: for each field, convert it - Purpose: Containers are refused
        for (index, (_, field)) in row.get_column_iter().enumerate() {
            // Convert the field to text - Purpose: The same shape as the other formats
            let cell = match field {
                // Arm for absent - Purpose: No value
                Field::Null => None,
                // Arm for text - Purpose: Use it
                Field::Str(text) => Some(text.clone()).filter(|text| !text.trim().is_empty()),
                // Arm for truth values - Purpose: Use the word
                Field::Bool(truth) => Some(truth.to_string()),
                // Arm for small signed numbers - Purpose: Digits
                Field::Byte(number) => Some(number.to_string()),
                // Arm for short numbers - Purpose: Digits
                Field::Short(number) => Some(number.to_string()),
                // Arm for numbers - Purpose: Digits
                Field::Int(number) => Some(number.to_string()),
                // Arm for long numbers - Purpose: Digits
                Field::Long(number) => Some(number.to_string()),
                // Arm for small unsigned numbers - Purpose: Digits
                Field::UByte(number) => Some(number.to_string()),
                // Arm for unsigned short numbers - Purpose: Digits
                Field::UShort(number) => Some(number.to_string()),
                // Arm for unsigned numbers - Purpose: Digits
                Field::UInt(number) => Some(number.to_string()),
                // Arm for unsigned long numbers - Purpose: Digits
                Field::ULong(number) => Some(number.to_string()),
                // Arm for single precision - Purpose: Widen exactly so the value is unchanged
                Field::Float(number) => Some(f64::from(*number).to_string()),
                // Arm for double precision - Purpose: Shortest exact text
                Field::Double(number) => Some(number.to_string()),
                // Arm for half precision - Purpose: Widen exactly so the value is unchanged
                Field::Float16(number) => Some(f64::from(*number).to_string()),
                // Arm for fixed point - Purpose: Database exports store scores this way
                Field::Decimal(number) => Some(predictions_decimal_text(number.data(), number.scale()).unwrap_or_else(|| "\u{0}unsupported".to_string())),
                // Arm for the rest - Purpose: Dates, bytes and containers are refused when the column is used
                _ => Some("\u{0}unsupported".to_string()),
            };
            // Count its text - Purpose: Measure the expansion
            text_bytes = text_bytes.saturating_add(cell.as_ref().map_or(0, String::len));
            // Refuse an expanding file - Purpose: Bounded memory
            if text_bytes > PREDICTIONS_MAXIMUM_TEXT_BYTES { return Err(error_model_configuration("predictions: the Parquet file expands to more than 256 MiB of text")); }
            // Keep the cell - Purpose: Store it
            columns.cells[index].push(cell);
        }
    }
    // Return the columns - Purpose: Hand them on
    Ok(columns)
}

// Define a function reading a required cell list - Purpose: Absent and unsupported values are refused
fn predictions_texts(columns: &Columns, index: usize) -> Outcome<Vec<&str>> {
    // Collect every cell or fail - Purpose: A used column must be complete
    columns.cells[index].iter().enumerate().map(|(row, cell)| cell.as_deref().filter(|text| !text.starts_with('\u{0}')).ok_or_else(|| error_model_configuration(format!("predictions: column \"{}\" has no usable value in row {}", columns.names[index], row + 1)))).collect()
}

// Define a function reading a column of finite numbers - Purpose: Scores must be comparable
fn predictions_numbers(columns: &Columns, index: usize) -> Outcome<Vec<f64>> {
    // Parse every cell or fail - Purpose: Not a number and infinity are refused
    predictions_texts(columns, index)?.into_iter().map(|text| text.parse::<f64>().ok().filter(|value| value.is_finite()).ok_or_else(|| error_model_configuration(format!("predictions: column \"{}\" holds \"{text}\", which is not a finite number", columns.names[index])))).collect()
}

// Define a function ordering class names - Purpose: Numbers by size, other names by text
fn predictions_order(left: &String, right: &String) -> std::cmp::Ordering {
    // Compare as numbers when both are numbers, then as text - Purpose: A total order on every input
    match (left.parse::<f64>(), right.parse::<f64>()) {
        // Arm for two numbers - Purpose: Two comes before ten
        (Ok(a), Ok(b)) => a.total_cmp(&b).then_with(|| left.cmp(right)),
        // Arm for a number against a word - Purpose: Numbers come first
        (Ok(_), Err(_)) => std::cmp::Ordering::Less,
        // Arm for a word against a number - Purpose: Numbers come first
        (Err(_), Ok(_)) => std::cmp::Ordering::Greater,
        // Arm for two words - Purpose: Text order
        (Err(_), Err(_)) => left.cmp(right),
    }
}

// Define a function reading a predictions file from bytes and its name - Purpose: The name ending chooses the format
pub fn predictions_parse(bytes: &[u8], name: &str) -> Outcome<Table> {
    // Refuse a huge file - Purpose: Bounded memory
    if bytes.len() as u64 > PREDICTIONS_MAXIMUM_BYTES { return Err(error_model_configuration("predictions: the file is larger than 64 MiB")); }
    // Lowercase the name - Purpose: Endings in any letter case
    let lower = name.to_ascii_lowercase();
    // Choose the reader - Purpose: Never guess from content
    let columns = if lower.ends_with(".csv") { predictions_read_csv(bytes)? } else if lower.ends_with(".json") { predictions_read_json(bytes)? } else if lower.ends_with(".parquet") {
        // Catch a decoder panic - Purpose: A corrupt file must not look like a program fault
        std::panic::catch_unwind(|| predictions_read_parquet(bytes)).map_err(|_| error_model_unreadable("predictions: the Parquet file could not be decoded"))??
    // Otherwise take the other branch - Purpose: Cover the remaining case
    } else { return Err(error_model_configuration("predictions: the file name must end in .csv, .json or .parquet")) };
    // Find the label column - Purpose: It is required
    let position = |wanted: &str| columns.names.iter().position(|name| name == wanted);
    // Require the label column - Purpose: There is nothing to compare without it
    let label_index = position("label").ok_or_else(|| error_model_configuration("predictions: the column label is required"))?;
    // Read the labels - Purpose: Canonical names
    let labels: Vec<String> = predictions_texts(&columns, label_index)?.into_iter().map(predictions_class_name).collect();
    // Require rows - Purpose: A metric of nothing is meaningless
    if labels.is_empty() { return Err(error_model_configuration("predictions: the file has no rows")); }
    // Read the predictions when present - Purpose: Canonical names in the style of the labels
    let predicted: Option<Vec<String>> = match position("prediction") { Some(index) => Some(predictions_texts(&columns, index)?.into_iter().map(|text| predictions_like_labels(predictions_class_name(text), &labels)).collect()), None => None };
    // Collect the class names - Purpose: From labels and predictions
    let mut names: BTreeSet<String> = labels.iter().cloned().chain(predicted.iter().flatten().cloned()).collect();
    // Read the score column when present - Purpose: Finite numbers
    let score = match position("score") { Some(index) => Some(predictions_numbers(&columns, index)?), None => None };
    // Keep the class score columns and the unused names - Purpose: Sort the other columns
    let (mut scored, mut ignored) = (BTreeMap::new(), Vec::new());
    // Loop block: for each other column, classify it - Purpose: A score column counts only for a class in the data
    for (index, column) in columns.names.iter().enumerate() {
        // Skip the three fixed names - Purpose: Already read
        if ["label", "prediction", "score"].contains(&column.as_str()) { continue; }
        // Find the class of a score column - Purpose: The name after the prefix
        match column.strip_prefix("score_").map(|suffix| predictions_like_labels(predictions_class_name(suffix), &labels)) {
            // Arm for a known class - Purpose: Read its scores
            Some(class) if names.contains(&class) => { if scored.insert(class, predictions_numbers(&columns, index)?).is_some() { return Err(error_model_configuration("predictions: two score columns name one class")); } }
            // Arm for anything else - Purpose: Report it as unused
            _ => ignored.push(column.clone()),
        }
    }
    // Require something to judge - Purpose: A label column alone says nothing about the model
    if predicted.is_none() && score.is_none() && scored.is_empty() { return Err(error_model_configuration("predictions: a column prediction, score or score_<class> is required")); }
    // Refuse too many classes - Purpose: Bounded work
    if names.len() > PREDICTIONS_MAXIMUM_CLASSES { return Err(error_model_configuration("predictions: more than 100 classes")); }
    // Refuse more other columns than the limit - Purpose: Only class score columns may go past it
    if columns.names.len() - scored.len() > 64 { return Err(error_model_configuration("predictions: too many columns")); }
    // Refuse very long class names - Purpose: Reports stay small
    if names.iter().any(|name| name.len() > PREDICTIONS_MAXIMUM_CLASS_LENGTH) { return Err(error_model_configuration("predictions: a class name is longer than 256 bytes")); }
    // Order the classes - Purpose: Numbers by size, words by text
    let mut classes: Vec<String> = std::mem::take(&mut names).into_iter().collect();
    // Sort with the class order - Purpose: Deterministic positions
    classes.sort_by(predictions_order);
    // Map each name to its position - Purpose: Quick lookup
    let positions: BTreeMap<&str, usize> = classes.iter().map(String::as_str).zip(0..).collect();
    // Convert names to positions - Purpose: Counting uses numbers
    let index_of = |list: &[String]| -> Vec<usize> { list.iter().map(|name| positions[name.as_str()]).collect() };
    // Return the table - Purpose: Everything is checked
    Ok(Table { labels: index_of(&labels), predicted: predicted.as_deref().map(index_of), score, class_scores: classes.iter().map(|class| scored.remove(class)).collect(), ignored_columns: ignored, sha256: predictions_sha256(bytes), classes })
}

// Import the table reader - Purpose: The behaviour under test
use metric_recompute_verifier::predictions::predictions_parse;
// Import the writer parts - Purpose: Write small Parquet files in memory
use parquet::{data_type::{ByteArray, DataType, FixedLenByteArray, FixedLenByteArrayType, Int32Type, Int64Type}, file::writer::SerializedFileWriter, schema::parser::parse_message_type};

// Define a function writing one column of a row group - Purpose: Every column is written the same way
fn column<T: DataType>(group: &mut parquet::file::writer::SerializedRowGroupWriter<'_, Vec<u8>>, values: &[T::T]) {
    // Open the next column - Purpose: Columns follow the schema order
    let mut writer = group.next_column().expect("column").expect("present");
    // Store the values - Purpose: Every value is present
    writer.typed::<T>().write_batch(values, None, None).expect("values");
    // Close the column - Purpose: Move on
    writer.close().expect("close");
}

// Define a function writing a two row file of a label and a score - Purpose: Try one score type at a time
fn score_file<T: DataType>(score: &str, values: &[T::T]) -> Vec<u8> {
    // Describe the columns - Purpose: A whole number label and the score under test
    let schema = std::sync::Arc::new(parse_message_type(&format!("message rows {{ required int64 label; required {score}; }}")).expect("schema"));
    // Open the writer over a buffer - Purpose: Nothing touches the disk
    let mut writer = SerializedFileWriter::new(Vec::new(), schema, Default::default()).expect("writer");
    // Start one row group - Purpose: All rows together
    let mut group = writer.next_row_group().expect("group");
    // Write the labels - Purpose: One negative and one positive
    column::<Int64Type>(&mut group, &[0, 1]);
    // Write the scores - Purpose: The type under test
    column::<T>(&mut group, values);
    // Close the group - Purpose: The row group is complete
    group.close().expect("group close");
    // Return the file bytes - Purpose: Hand them to the reader
    writer.into_inner().expect("bytes")
}

// Mark the test - Purpose: Let cargo run it
#[test]
// Define the half precision test - Purpose: Models often save half precision scores
fn half_precision_scores_are_read() {
    // Give a quarter and three quarters as two bytes each - Purpose: Both are exact in half precision
    let values = [FixedLenByteArray::from(ByteArray::from(0x3400u16.to_le_bytes().to_vec())), FixedLenByteArray::from(ByteArray::from(0x3A00u16.to_le_bytes().to_vec()))];
    // Read the file - Purpose: It must be accepted
    let table = predictions_parse(&score_file::<FixedLenByteArrayType>("fixed_len_byte_array(2) score (FLOAT16)", &values), "a.parquet").expect("float16");
    // Compare the scores - Purpose: Exact values
    assert_eq!(table.score, Some(vec![0.25, 0.75]));
}

// Mark the test - Purpose: Let cargo run it
#[test]
// Define the decimal test - Purpose: Database exports hold fixed point scores
fn decimal_scores_are_read_in_every_storage_form() {
    // Read the narrow integer form - Purpose: Four byte storage with a negative value
    let narrow = predictions_parse(&score_file::<Int32Type>("int32 score (DECIMAL(9,3))", &[-5, 750]), "a.parquet").expect("int32");
    // Compare the scores - Purpose: The point is placed by the scale
    assert_eq!(narrow.score, Some(vec![-0.005, 0.75]));
    // Read the wide integer form - Purpose: Eight byte storage
    let wide = predictions_parse(&score_file::<Int64Type>("int64 score (DECIMAL(18,6))", &[250_000, 1_000_000]), "a.parquet").expect("int64");
    // Compare the scores - Purpose: Exact values
    assert_eq!(wide.score, Some(vec![0.25, 1.0]));
    // Give two signed sixteen byte values - Purpose: The form pyarrow writes for wide decimals
    let values: Vec<FixedLenByteArray> = [-1i128, 75].iter().map(|number| FixedLenByteArray::from(ByteArray::from(number.to_be_bytes().to_vec()))).collect();
    // Read the byte form - Purpose: It must be accepted
    let bytes = predictions_parse(&score_file::<FixedLenByteArrayType>("fixed_len_byte_array(16) score (DECIMAL(38,2))", &values), "a.parquet").expect("bytes");
    // Compare the scores - Purpose: Exact values
    assert_eq!(bytes.score, Some(vec![-0.01, 0.75]));
}

// Mark the test - Purpose: Let cargo run it
#[test]
// Define the truth label test - Purpose: True and 1 are one class, as in the usual libraries
fn truth_labels_and_numbered_predictions_share_classes() {
    // Read truth labels against numbered predictions and a numbered score column - Purpose: A common table from data frames
    let table = predictions_parse(b"label,prediction,score_1\nTrue,1,0.9\nFalse,0,0.2\nTrue,0,0.4\n", "a.csv").expect("table");
    // Require two classes named as the labels are - Purpose: Not four
    assert_eq!(table.classes, vec!["False", "True"]);
    // Require matching positions - Purpose: One is true and zero is false
    assert_eq!((table.labels.clone(), table.predicted.clone()), (vec![1, 0, 1], Some(vec![1, 0, 0])));
    // Require the score column to belong to the true class - Purpose: The column names follow too
    assert!(table.class_scores[1].is_some());
}

// Mark the test - Purpose: Let cargo run it
#[test]
// Define the opposite direction test - Purpose: Numbered labels keep their numbers
fn numbered_labels_and_truth_predictions_share_classes() {
    // Read numbered labels against truth predictions - Purpose: The labels decide the names
    let table = predictions_parse(b"label,prediction\n1,true\n0,false\n", "a.csv").expect("table");
    // Require the numbered classes - Purpose: Two classes
    assert_eq!((table.classes.clone(), table.predicted.clone()), (vec!["0".to_string(), "1".to_string()], Some(vec![1, 0])));
    // Read labels with more than two numbers - Purpose: Truth words are then different classes
    let many = predictions_parse(b"label,prediction\n2,true\n0,false\n", "a.csv").expect("table");
    // Require the names to stay apart - Purpose: No guessing
    assert_eq!(many.classes.len(), 4);
}

// Declare the shared helpers - Purpose: Reuse the hand-worked tables
mod common;
// Import the helpers - Purpose: Build tables and search variants
use common::*;
// Import the claim reader - Purpose: Check refusals
use metric_recompute_verifier::claim::claim_parse;
// Import the table reader - Purpose: Check refusals
use metric_recompute_verifier::predictions::predictions_parse;
// Import the verdict checker - Purpose: The main gate
use metric_recompute_verifier::verdict::{verdict_check, Report};

// Define a function called judged with CSV text and claim text - Purpose: Run the whole check in memory
fn judged(rows: &str, text: &str) -> Report {
    // Check the claim against the table - Purpose: Use the real core
    verdict_check(&table(rows), &claim(text)).expect("report")
}

// Mark the test - Purpose: Let cargo run it
#[test]
// Define the binary label test - Purpose: Every averaging variant matches hand arithmetic
fn binary_f1_variants_match_hand_arithmetic() {
    // Enumerate F1 - Purpose: Ten rows
    let list = variants(TEN_ROWS, "f1");
    // Check class one - Purpose: Four sevenths
    close(value(&list, &[("averaging", "binary"), ("positive_class", "1")]), 4.0 / 7.0);
    // Check class zero - Purpose: Ten thirteenths
    close(value(&list, &[("averaging", "binary"), ("positive_class", "0")]), 10.0 / 13.0);
    // Check micro - Purpose: Equal to accuracy
    close(value(&list, &[("averaging", "micro")]), 0.7);
    // Check macro as mean of class scores - Purpose: Sixty one ninety-firsts
    close(value(&list, &[("averaging", "macro"), ("formula", "mean_of_class_scores")]), 61.0 / 91.0);
    // Check macro as score of class means - Purpose: The second documented formula
    close(value(&list, &[("averaging", "macro"), ("formula", "score_of_class_means")]), 2436.0 / 3591.0);
    // Check weighted - Purpose: Supports four and six
    close(value(&list, &[("averaging", "weighted"), ("formula", "mean_of_class_scores")]), 0.4 * 4.0 / 7.0 + 0.6 * 10.0 / 13.0);
    // Check weighted as score of means - Purpose: Weighted precision and recall first
    close(value(&list, &[("averaging", "weighted"), ("formula", "score_of_class_means")]), 2.0 * (73.0 / 105.0) * 0.7 / (73.0 / 105.0 + 0.7));
}

// Mark the test - Purpose: Let cargo run it
#[test]
// Define the precision, recall and accuracy test - Purpose: The other label metrics
fn precision_recall_and_accuracy_match_hand_arithmetic() {
    // Enumerate precision - Purpose: Ten rows
    let precision = variants(TEN_ROWS, "precision");
    // Check macro precision - Purpose: Twenty nine forty-seconds
    close(value(&precision, &[("averaging", "macro")]), 29.0 / 42.0);
    // Check weighted recall - Purpose: Equal to accuracy
    close(value(&variants(TEN_ROWS, "recall"), &[("averaging", "weighted")]), 0.7);
    // Enumerate accuracy - Purpose: Two variants
    let accuracy = variants(TEN_ROWS, "accuracy");
    // Check the standard value - Purpose: Seven of ten
    close(accuracy.iter().find(|item| item.standard).and_then(|item| item.value).expect("value"), 0.7);
    // Check the alternative - Purpose: Balanced accuracy is two thirds
    close(accuracy.iter().find(|item| !item.standard).and_then(|item| item.value).expect("value"), 2.0 / 3.0);
}

// Mark the test - Purpose: Let cargo run it
#[test]
// Define the ranking tie test - Purpose: Three tie rules and two areas
fn tied_scores_match_hand_arithmetic() {
    // Enumerate ROC AUC - Purpose: One tied pair
    let area = variants(TIED_SCORES, "roc_auc");
    // Check half credit - Purpose: Three and a half of four pairs
    close(value(&area, &[("positive_class", "1"), ("tie_rule", "half")]), 0.875);
    // Check optimistic - Purpose: Ties won
    close(value(&area, &[("positive_class", "1"), ("tie_rule", "optimistic")]), 1.0);
    // Check pessimistic - Purpose: Ties lost
    close(value(&area, &[("positive_class", "1"), ("tie_rule", "pessimistic")]), 0.75);
    // Check the other class turned around - Purpose: The same area
    close(value(&area, &[("positive_class", "0"), ("tie_rule", "half")]), 0.875);
    // Check the other class not turned around - Purpose: The classic mistake gives one minus the area
    assert!(area.iter().any(|item| !item.standard && item.value == Some(0.125)));
    // Enumerate the precision-recall area - Purpose: Two formulas
    let recall_area = variants(TIED_SCORES, "pr_auc");
    // Check average precision - Purpose: Five sixths
    close(value(&recall_area, &[("positive_class", "1"), ("formula", "average_precision")]), 5.0 / 6.0);
    // Check the trapezoid - Purpose: Eleven twelfths
    close(value(&recall_area, &[("positive_class", "1"), ("formula", "trapezoid")]), 11.0 / 12.0);
}

// Mark the test - Purpose: Let cargo run it
#[test]
// Define the three class label test - Purpose: Two macro formulas with three classes
fn three_class_f1_matches_hand_arithmetic() {
    // Enumerate F1 - Purpose: Six rows
    let list = variants(THREE_CLASSES, "f1");
    // Check mean of class scores - Purpose: Fifty nine ninetieths
    close(value(&list, &[("averaging", "macro"), ("formula", "mean_of_class_scores")]), 59.0 / 90.0);
    // Check score of class means - Purpose: Fifty two seventy-fifths
    close(value(&list, &[("averaging", "macro"), ("formula", "score_of_class_means")]), 52.0 / 75.0);
    // Check weighted - Purpose: Sixty one ninetieths
    close(value(&list, &[("averaging", "weighted"), ("formula", "mean_of_class_scores")]), 61.0 / 90.0);
    // Check micro - Purpose: Four of six
    close(value(&list, &[("averaging", "micro")]), 2.0 / 3.0);
}

// Mark the test - Purpose: Let cargo run it
#[test]
// Define the three class ranking test - Purpose: One against rest and one against one
fn three_class_ranking_matches_hand_arithmetic() {
    // Enumerate ROC AUC - Purpose: Four rows
    let list = variants(THREE_SCORES, "roc_auc");
    // Check one against rest macro - Purpose: Twenty nine thirty-sixths
    close(value(&list, &[("multiclass", "one_vs_rest"), ("averaging", "macro"), ("tie_rule", "half")]), 29.0 / 36.0);
    // Check one against rest weighted - Purpose: Nineteen twenty-fourths
    close(value(&list, &[("multiclass", "one_vs_rest"), ("averaging", "weighted"), ("tie_rule", "half")]), 19.0 / 24.0);
    // Check one against rest micro - Purpose: Seven eighths
    close(value(&list, &[("multiclass", "one_vs_rest"), ("averaging", "micro"), ("tie_rule", "half")]), 0.875);
    // Check one against one macro - Purpose: Five sixths
    close(value(&list, &[("multiclass", "one_vs_one"), ("averaging", "macro"), ("tie_rule", "half")]), 5.0 / 6.0);
    // Check one against one weighted - Purpose: Thirteen sixteenths
    close(value(&list, &[("multiclass", "one_vs_one"), ("averaging", "weighted"), ("tie_rule", "half")]), 13.0 / 16.0);
    // Check the precision-recall area - Purpose: Mean of five sixths, one half and one
    close(value(&variants(THREE_SCORES, "pr_auc"), &[("averaging", "macro"), ("formula", "average_precision")]), 7.0 / 9.0);
}

// Mark the test - Purpose: Let cargo run it
#[test]
// Define the published matrix test - Purpose: The Opitz and Burst example
fn published_matrix_gives_two_far_apart_macro_scores() {
    // Build the rows - Purpose: One hundred right of each class and ten thousand wrong
    let rows = format!("label,prediction\n{}{}{}", "a,a\n".repeat(100), "b,a\n".repeat(10000), "b,b\n".repeat(100));
    // Enumerate F1 - Purpose: Both formulas
    let list = variants(&rows, "f1");
    // Check the first formula - Purpose: One fifty-first
    close(value(&list, &[("averaging", "macro"), ("formula", "mean_of_class_scores")]), 1.0 / 51.0);
    // Check the second formula - Purpose: Fifty one one hundred and firsts
    close(value(&list, &[("averaging", "macro"), ("formula", "score_of_class_means")]), 51.0 / 101.0);
}

// Mark the test - Purpose: Let cargo run it
#[test]
// Define the zero division test - Purpose: Nothing predicted positive
fn zero_division_choices_are_listed() {
    // Enumerate precision - Purpose: No row is predicted as one
    let list = variants("label,prediction\n1,0\n1,0\n0,0\n0,0\n", "precision");
    // Check zero - Purpose: First choice
    close(value(&list, &[("averaging", "binary"), ("positive_class", "1"), ("zero_division", "zero")]), 0.0);
    // Check one - Purpose: Second choice
    close(value(&list, &[("averaging", "binary"), ("positive_class", "1"), ("zero_division", "one")]), 1.0);
    // Check macro with exclusion - Purpose: Only class zero counts
    close(value(&list, &[("averaging", "macro"), ("zero_division", "excluded")]), 0.5);
}

// Mark the test - Purpose: Let cargo run it
#[test]
// Define the verified test - Purpose: A complete claim that matches passes
fn complete_claim_is_verified() {
    // Judge a complete claim - Purpose: Rounded to three places
    let report = judged(TEN_ROWS, r#"{"metric":"f1","value":0.678,"averaging":"macro","formula":"score_of_class_means"}"#);
    // Require the verdict - Purpose: It passes
    assert_eq!(report.verdict, "verified");
    // Require the tolerance from the decimals - Purpose: Half of one thousandth
    close(report.tolerance, 0.0005);
}

// Mark the test - Purpose: Let cargo run it
#[test]
// Define the underspecified test - Purpose: A missing formula fails and is named
fn missing_formula_is_underspecified() {
    // Judge without the formula - Purpose: Two formulas differ
    let report = judged(TEN_ROWS, r#"{"metric":"f1","value":0.678,"averaging":"macro"}"#);
    // Require the verdict - Purpose: It fails
    assert_eq!(report.verdict, "underspecified");
    // Require the named field - Purpose: Only the formula is missing
    assert_eq!(report.missing_fields, vec!["formula".to_string()]);
    // Require the match to be listed - Purpose: The reader learns which variant fits
    assert_eq!(report.matching_variants, vec!["f1,averaging=macro,formula=score_of_class_means".to_string()]);
}

// Mark the test - Purpose: Let cargo run it
#[test]
// Define the other variant test - Purpose: A wrong description is found
fn claim_matching_another_variant_is_reported() {
    // Claim weighted but give the macro number - Purpose: A wrong description
    let report = judged(TEN_ROWS, r#"{"metric":"f1","value":0.670,"averaging":"weighted","formula":"mean_of_class_scores"}"#);
    // Require the verdict - Purpose: It fails and points elsewhere
    assert_eq!(report.verdict, "matches_other_variant");
}

// Mark the test - Purpose: Let cargo run it
#[test]
// Define the no match test - Purpose: An unexplained number is only unmatched
fn unexplained_number_matches_nothing() {
    // Claim an impossible number - Purpose: No variant gives it
    let report = judged(TEN_ROWS, r#"{"metric":"f1","value":0.93,"averaging":"micro"}"#);
    // Require the verdict - Purpose: Never called wrong
    assert_eq!(report.verdict, "no_variant_matches");
    // Require two decimals to give the cap - Purpose: Half of one hundredth
    close(report.tolerance, 0.005);
}

// Mark the test - Purpose: Let cargo run it
#[test]
// Define the positive class test - Purpose: Binary claims must say which class counts
fn missing_positive_class_and_averaging_are_named() {
    // Judge a bare claim - Purpose: Nothing but the number
    let report = judged(TEN_ROWS, r#"{"metric":"f1","value":0.571}"#);
    // Require the verdict - Purpose: Choices are open
    assert_eq!(report.verdict, "underspecified");
    // Require the fields - Purpose: Both choices are named
    assert!(report.missing_fields.contains(&"averaging".to_string()) && report.missing_fields.contains(&"positive_class".to_string()));
}

// Mark the test - Purpose: Let cargo run it
#[test]
// Define the tie rule test - Purpose: Needed only when ties exist
fn tie_rule_is_needed_only_with_ties() {
    // Judge the tied table without a tie rule - Purpose: Ties change the answer
    assert_eq!(judged(TIED_SCORES, r#"{"metric":"roc_auc","value":0.875}"#).missing_fields, vec!["tie_rule".to_string()]);
    // Judge an untied table - Purpose: No tie, nothing to name
    assert_eq!(judged("label,score\n1,0.9\n1,0.3\n0,0.5\n0,0.2\n", r#"{"metric":"roc_auc","value":0.75}"#).verdict, "verified");
}

// Mark the test - Purpose: Let cargo run it
#[test]
// Define the threshold test - Purpose: Score-only files need a stated threshold
fn threshold_is_needed_for_score_only_files() {
    // Judge without a threshold - Purpose: Half is only assumed
    assert!(judged(TIED_SCORES, r#"{"metric":"accuracy","value":0.75}"#).missing_fields.contains(&"threshold".to_string()));
    // Judge with threshold and rule - Purpose: Scores of one half count as positive
    assert_eq!(judged(TIED_SCORES, r#"{"metric":"accuracy","value":0.75,"threshold":0.5,"threshold_rule":"greater_or_equal"}"#).verdict, "verified");
    // Judge a threshold that no score touches - Purpose: The rule is not needed then
    assert_eq!(judged(TIED_SCORES, r#"{"metric":"accuracy","value":0.75,"threshold":0.6}"#).verdict, "verified");
}

// Mark the test - Purpose: Let cargo run it
#[test]
// Define the hash test - Purpose: Different predictions are noticed
fn different_predictions_hash_is_a_finding() {
    // Judge with a wrong hash - Purpose: The file is not the claimed one
    let report = judged(TEN_ROWS, r#"{"metric":"accuracy","value":0.7,"predictions_sha256":"0000000000000000000000000000000000000000000000000000000000000000"}"#);
    // Require the verdict - Purpose: It fails
    assert_eq!(report.verdict, "data_hash_mismatch");
}

// Define a function called parquet_of with CSV text of labels and predictions - Purpose: Write the same rows as a Parquet file in memory
fn parquet_of(text: &str) -> Vec<u8> {
    // Import the writer parts - Purpose: Write without any other library
    use parquet::{data_type::{ByteArray, ByteArrayType, Int64Type}, file::writer::SerializedFileWriter, schema::parser::parse_message_type};
    // Split the rows into two columns - Purpose: Parquet is written column by column
    let (labels, predictions): (Vec<i64>, Vec<ByteArray>) = text.lines().skip(1).map(|line| line.split_once(',').expect("pair")).map(|(label, prediction)| (label.parse::<i64>().expect("number"), ByteArray::from(prediction))).unzip();
    // Describe the columns - Purpose: One whole number and one text column
    let schema = std::sync::Arc::new(parse_message_type("message rows { required int64 label; required binary prediction (UTF8); }").expect("schema"));
    // Open the writer over a buffer - Purpose: Nothing touches the disk
    let mut writer = SerializedFileWriter::new(Vec::new(), schema, Default::default()).expect("writer");
    // Start one row group - Purpose: All rows together
    let mut group = writer.next_row_group().expect("group");
    // Write the label column - Purpose: Whole numbers
    let mut column = group.next_column().expect("column").expect("label");
    // Store the labels - Purpose: Every value is present
    column.typed::<Int64Type>().write_batch(&labels, None, None).expect("labels");
    // Close the label column - Purpose: Move on
    column.close().expect("close");
    // Write the prediction column - Purpose: Texts
    let mut column = group.next_column().expect("column").expect("prediction");
    // Store the predictions - Purpose: Every value is present
    column.typed::<ByteArrayType>().write_batch(&predictions, None, None).expect("predictions");
    // Close the column, the group and the file - Purpose: Finish the file
    column.close().expect("close");
    // Close the group - Purpose: The row group is complete
    group.close().expect("group close");
    // Return the file bytes - Purpose: Hand them to the reader
    writer.into_inner().expect("bytes")
}

// Mark the test - Purpose: Let cargo run it
#[test]
// Define the format test - Purpose: CSV, JSON and Parquet give the same variants
fn json_and_parquet_give_the_same_values_as_csv() {
    // Write the rows as JSON - Purpose: The same ten rows
    let rows: Vec<String> = TEN_ROWS.lines().skip(1).map(|line| line.split_once(',').expect("pair")).map(|(label, prediction)| format!("{{\"label\":{label},\"prediction\":\"{prediction}.0\"}}")).collect();
    // Read the JSON - Purpose: Numbers and texts name the same class
    let from_json = predictions_parse(format!("[{}]", rows.join(",")).as_bytes(), "rows.json").expect("json");
    // Read a Parquet file made from the same rows - Purpose: The third format
    let from_parquet = predictions_parse(&parquet_of(TEN_ROWS), "rows.parquet").expect("parquet");
    // Read the CSV - Purpose: The reference
    let from_csv = table(TEN_ROWS);
    // Compare the classes and labels - Purpose: JSON agrees
    assert_eq!((&from_json.classes, &from_json.labels, &from_json.predicted), (&from_csv.classes, &from_csv.labels, &from_csv.predicted));
    // Compare the classes and labels - Purpose: Parquet agrees
    assert_eq!((&from_parquet.classes, &from_parquet.labels, &from_parquet.predicted), (&from_csv.classes, &from_csv.labels, &from_csv.predicted));
}

// Mark the test - Purpose: Let cargo run it
#[test]
// Define the claim refusal test - Purpose: Bad claims are schema errors
fn bad_claims_are_refused() {
    // Loop block: for each bad claim, require a refusal - Purpose: Never guess
    for text in [r#"{"metric":"f1","metric":"f1","value":0.5}"#, r#"{"metric":"f1"}"#, r#"{"metric":"f2","value":0.5}"#, r#"{"metric":"f1","value":1.5}"#, r#"{"metric":"f1","value":5e-1}"#, r#"{"metric":"f1","value":"0.5"}"#, r#"{"metric":"f1","value":0.5,"extra":1}"#, r#"{"metric":"f1","value":0.5,"averaging":"samples"}"#, r#"{"metric":"f1","value":0.5,"tolerance":0.1}"#, r#"{"metric":"f1","value":0.5,"formula":"trapezoid"}"#, r#"{"metric":"f1","value":0.5,"averaging":{}}"#, "[]", "{"] {
        // Require a configuration failure - Purpose: Exit code two
        assert_eq!(claim_parse(text.as_bytes()).expect_err(text).exit_code(), 2, "{text}");
    }
}

// Mark the test - Purpose: Let cargo run it
#[test]
// Define the predictions refusal test - Purpose: Bad tables are refused with the right code
fn bad_predictions_are_refused() {
    // Loop block: for each schema problem, require code two - Purpose: Content is wrong
    for (text, name) in [("prediction\n1\n", "a.csv"), ("label\n1\n", "a.csv"), ("label,label,prediction\n1,1,1\n", "a.csv"), ("label,prediction\n", "a.csv"), ("label,score\n1,nan\n0,1\n", "a.csv"), ("label,prediction\n,1\n", "a.csv"), (r#"[{"label":1,"label":0,"prediction":1}]"#, "a.json"), (r#"[{"label":[1],"prediction":1}]"#, "a.json"), ("label,prediction\n1,1\n", "a.txt")] {
        // Require a configuration failure - Purpose: Exit code two
        assert_eq!(predictions_parse(text.as_bytes(), name).expect_err(text).exit_code(), 2, "{text}");
    }
    // Loop block: for each unreadable file, require code three - Purpose: Bytes cannot be decoded
    for (text, name) in [("[{", "a.json"), ("label,prediction\n1\n", "a.csv"), ("not parquet", "a.parquet")] {
        // Require an unreadable failure - Purpose: Exit code three
        assert_eq!(predictions_parse(text.as_bytes(), name).expect_err(text).exit_code(), 3, "{text}");
    }
}

// Mark the test - Purpose: Let cargo run it
#[test]
// Define the class limit test - Purpose: Too many classes are refused
fn too_many_classes_are_refused() {
    // Build one hundred and one classes - Purpose: Over the limit
    let rows: String = (0..101).map(|number| format!("{number},{number}\n")).collect();
    // Require a refusal - Purpose: Bounded work
    assert_eq!(predictions_parse(format!("label,prediction\n{rows}").as_bytes(), "a.csv").expect_err("limit").exit_code(), 2);
}

// Mark the test - Purpose: Let cargo run it
#[test]
// Define the self test check - Purpose: The shipped vectors pass
fn shipped_vectors_pass() {
    // Run them - Purpose: No failure is allowed
    let (count, failures) = metric_recompute_verifier::self_test::self_test_run();
    // Require vectors and no failures - Purpose: An empty suite would prove nothing
    assert!(count >= 5 && failures.is_empty(), "{count} {failures:?}");
}

// Mark the test - Purpose: Let cargo run it
#[test]
// Define the unused score test - Purpose: A column that is not used is said so
fn score_column_with_three_classes_is_noted() {
    // Judge a table with a plain score and three classes - Purpose: The score means nothing there
    let report = judged("label,prediction,score\na,a,1\nb,b,2\nc,c,3\n", r#"{"metric":"accuracy","value":1.0}"#);
    // Require the note - Purpose: Never skipped silently
    assert!(report.notes.iter().any(|note| note.contains("score column is not used")), "{:?}", report.notes);
}

// Mark the test - Purpose: Let cargo run it
#[test]
// Define the size limits test - Purpose: Cells, class names and expanding files are bounded
fn cell_count_class_length_and_expansion_are_limited() {
    // Build more than ten million cells - Purpose: Over the limit
    let header: String = (0..49).map(|number| format!(",extra_{number}")).collect();
    // Build the rows - Purpose: Two hundred thousand of fifty one cells
    let rows = format!("label,prediction{header}\n{}", format!("1,1{}\n", ",".repeat(49)).repeat(200_000));
    // Require a refusal - Purpose: Bounded memory
    assert_eq!(predictions_parse(rows.as_bytes(), "a.csv").expect_err("cells").exit_code(), 2);
    // Require a refusal of a very long class name - Purpose: Reports stay small
    assert_eq!(predictions_parse(format!("label,prediction\n{},1\n", "x".repeat(257)).as_bytes(), "a.csv").expect_err("name").exit_code(), 2);
    // Build a tiny file that expands hugely - Purpose: One long text repeated by the dictionary
    let text = format!("label,prediction\n{}", format!("1,{}\n", "x".repeat(300_000)).repeat(1000));
    // Write it as Parquet - Purpose: The dictionary stores the text once
    let file = parquet_of(&text);
    // Require the file to be small and refused - Purpose: Expansion is capped
    assert!(file.len() < 2_000_000 && predictions_parse(&file, "a.parquet").expect_err("expansion").message.contains("expands"), "{}", file.len());
}

// Mark the test - Purpose: Let cargo run it
#[test]
// Define the named positive class test - Purpose: Only binary averaging has a positive class, so naming one names the averaging
fn a_named_positive_class_names_binary_averaging() {
    // Judge a claim that names the class and not the averaging - Purpose: The statement is complete
    let report = judged(TEN_ROWS, r#"{"metric":"f1","value":0.571,"positive_class":1}"#);
    // Require no missing choice - Purpose: Neither averaging nor formula can change the answer
    assert_eq!((report.verdict.as_str(), report.missing_fields.len()), ("verified", 0));
    // Judge the mean over both classes under the same words - Purpose: A macro number is not the number of one class
    let other = judged(TEN_ROWS, r#"{"metric":"f1","value":0.670,"positive_class":1}"#);
    // Require the other variant verdict - Purpose: The number is found, only under an averaging the claim rules out
    assert_eq!(other.verdict, "matches_other_variant");
}

// Declare the two column score table - Purpose: Shared by the tests below, each class scored by its own column
const TWO_SCORE_COLUMNS: &str = "label,score_0,score_1\n0,0.90,0.1\n0,0.10,0.2\n1,0.80,0.8\n1,0.20,0.9\n";

// Mark the test - Purpose: Let cargo run it
#[test]
// Define the hidden column test - Purpose: An independent review found a value verified only by a silent scored_class default
fn an_unstated_scored_class_that_changes_the_answer_is_named() {
    // Judge the dishonest claim - Purpose: 1.0 is only reached by negating class 1's column, never by reading class 0's own column
    let report = judged(TWO_SCORE_COLUMNS, r#"{"metric":"roc_auc","value":1.0,"positive_class":"0"}"#);
    // Require the verdict - Purpose: The hidden column choice is named, not silently verified
    assert_eq!(report.verdict, "underspecified");
    // Require the named field - Purpose: Only scored_class is missing
    assert_eq!(report.missing_fields, vec!["scored_class".to_string()]);
}

// Mark the test - Purpose: Let cargo run it
#[test]
// Define the pinned column test - Purpose: Naming scored_class settles which real column is read
fn a_stated_scored_class_reads_its_own_real_column() {
    // Judge the true value from class 0's own column - Purpose: 0.5, confirmed by the tool's own machinery
    assert_eq!(judged(TWO_SCORE_COLUMNS, r#"{"metric":"roc_auc","value":0.5,"positive_class":"0","scored_class":"0"}"#).verdict, "verified");
    // Judge the same dishonest value with the column pinned - Purpose: 1.0 is still not reachable from class 0's own column
    assert_ne!(judged(TWO_SCORE_COLUMNS, r#"{"metric":"roc_auc","value":1.0,"positive_class":"0","scored_class":"0"}"#).verdict, "verified");
}

// Mark the test - Purpose: Let cargo run it
#[test]
// Define the ordinary file test - Purpose: A genuine complementary pair must not be called underspecified
fn a_genuine_complementary_pair_of_columns_is_not_underspecified() {
    // Judge a file where score_1 is exactly one minus score_0 - Purpose: The usual well-posed export
    let report = judged("label,score_0,score_1\n0,0.9,0.1\n0,0.6,0.4\n1,0.3,0.7\n1,0.2,0.8\n", r#"{"metric":"roc_auc","value":1.0,"positive_class":"0"}"#);
    // Require no missing choice - Purpose: Either column gives the same ranking, so nothing hidden changes the answer
    assert!(!report.missing_fields.contains(&"scored_class".to_string()), "{report:?}");
}

// Mark the test - Purpose: Let cargo run it
#[test]
// Define the hidden column test for a threshold metric - Purpose: A third independent review found the same hazard left open for accuracy, precision, recall, and f1
fn an_unstated_scored_class_that_changes_a_threshold_metric_is_named() {
    // Judge the dishonest accuracy claim - Purpose: 1.0 is only reached by the default column, never by class 0's own column
    let accuracy = judged(TWO_SCORE_COLUMNS, r#"{"metric":"accuracy","value":1.0,"threshold":0.5}"#);
    // Require the named field - Purpose: Accuracy has no positive_class choice, yet the hidden column still changes the answer
    assert_eq!(accuracy.missing_fields, vec!["scored_class".to_string()], "{accuracy:?}");
    // Judge the dishonest f1 claim on the same file - Purpose: The same hazard, a metric with a positive_class choice this time
    let f1 = judged(TWO_SCORE_COLUMNS, r#"{"metric":"f1","value":1.0,"threshold":0.5}"#);
    // Require the named field - Purpose: Still caught, now through the positive_class comparison
    assert_eq!(f1.missing_fields, vec!["scored_class".to_string()], "{f1:?}");
}

// Mark the test - Purpose: Let cargo run it
#[test]
// Define the pinned column test for a threshold metric - Purpose: Naming scored_class settles which real column a threshold metric reads too
fn a_stated_scored_class_reads_its_own_real_column_for_a_threshold_metric() {
    // Judge the true accuracy from class 0's own column - Purpose: 0.5, confirmed by the tool's own machinery
    assert_eq!(judged(TWO_SCORE_COLUMNS, r#"{"metric":"accuracy","value":0.5,"threshold":0.5,"scored_class":"0"}"#).verdict, "verified");
    // Judge the same dishonest value with the column pinned - Purpose: 1.0 is still not reachable from class 0's own column
    assert_ne!(judged(TWO_SCORE_COLUMNS, r#"{"metric":"accuracy","value":1.0,"threshold":0.5,"scored_class":"0"}"#).verdict, "verified");
}

// Mark the test - Purpose: Let cargo run it
#[test]
// Define the ordinary file test for a threshold metric - Purpose: A genuine complementary pair must not be called underspecified for accuracy either
fn a_genuine_complementary_pair_of_columns_is_not_underspecified_for_a_threshold_metric() {
    // Judge a file where score_1 is exactly one minus score_0 - Purpose: The usual well-posed export
    let report = judged("label,score_0,score_1\n0,0.9,0.1\n0,0.6,0.4\n1,0.3,0.7\n1,0.2,0.8\n", r#"{"metric":"accuracy","value":1.0,"threshold":0.5}"#);
    // Require no missing choice - Purpose: Either column gives the same predictions, so nothing hidden changes the answer
    assert!(!report.missing_fields.contains(&"scored_class".to_string()), "{report:?}");
}

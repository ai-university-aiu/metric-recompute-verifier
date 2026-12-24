// Offer the claim reader - Purpose: The claim file and its tolerance
pub mod claim;
// Offer the cloud adapter when asked for - Purpose: The default build holds no cloud code
#[cfg(feature = "cloud_storage")]
// Offer the cloud storage module - Purpose: Reach gs, s3 and abfss addresses
pub mod cloud_storage;
// Offer the command runner - Purpose: Arguments to exit codes
pub mod command_line;
// Offer the failure types - Purpose: One exit code per kind of failure
pub mod error_model;
// Offer the label metrics - Purpose: Accuracy, precision, recall and F1
pub mod label_metrics;
// Offer the location parser - Purpose: Recognise local and cloud addresses
pub mod location;
// Offer the table readers - Purpose: CSV, JSON and Parquet predictions
pub mod predictions;
// Offer the report writers - Purpose: JSON and text output
pub mod report;
// Offer the score metrics - Purpose: Ranking areas
pub mod score_metrics;
// Offer the shipped vectors - Purpose: Prove the arithmetic on any machine
pub mod self_test;
// Offer the storage door - Purpose: The only way to stored bytes
pub mod storage_adapter;
// Offer the strict JSON reader - Purpose: Refuse repeated keys
pub mod strict_json;
// Offer the variant enumeration - Purpose: Every known way to compute a metric
pub mod variant;
// Offer the verdict - Purpose: Judge a claim
pub mod verdict;

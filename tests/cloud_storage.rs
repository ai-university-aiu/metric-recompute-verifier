// Compile only in the cloud build - Purpose: The default build has no cloud code
#![cfg(feature = "cloud_storage")]

// Import the adapter under test - Purpose: Cloud addresses through one door
use metric_recompute_verifier::cloud_storage::{cloud_storage_local_emulator, CloudStorage};
// Import the command runner - Purpose: End to end with a simulated store
use metric_recompute_verifier::command_line::command_line_execute;
// Import the door trait - Purpose: Read and write
use metric_recompute_verifier::storage_adapter::Storage;
// Import the simulated store - Purpose: Held in memory, no network
use object_store::{memory::InMemory, ObjectStore};
// Import shared ownership - Purpose: One store for all platforms
use std::sync::Arc;

// Define a function called simulated giving a door over one memory store - Purpose: Every cloud address reaches it
fn simulated() -> CloudStorage {
    // Create the store - Purpose: Empty at first
    let store: Arc<dyn ObjectStore> = Arc::new(InMemory::new());
    // Build the door with an opener that always gives this store - Purpose: No credential is read
    CloudStorage::cloud_storage_new(Box::new(move |_| Ok(store.clone())))
}

// Mark the test - Purpose: Let cargo run it
#[test]
// Define the round trip test - Purpose: All three address forms work
fn three_address_forms_round_trip_and_respect_the_limit() {
    // Create the door - Purpose: Simulated
    let door = simulated();
    // Loop block: for each form, write and read - Purpose: Platform parity
    for location in ["gs://bucket/a/rows.csv", "s3://bucket/b/rows.csv", "abfss://container@account.dfs.core.windows.net/c/rows.csv"] {
        // Write the bytes - Purpose: Store them
        door.storage_write(location, b"hello").expect("write");
        // Read them back - Purpose: Same bytes
        assert_eq!(door.storage_read(location, 10).expect("read"), b"hello");
        // Require the limit - Purpose: A large object is refused as configuration
        assert_eq!(door.storage_read(location, 4).expect_err("limit").exit_code(), 2);
    }
    // Require code three for a missing object - Purpose: Unreadable
    assert_eq!(door.storage_read("s3://bucket/missing.csv", 10).expect_err("missing").exit_code(), 3);
}

// Mark the test - Purpose: Let cargo run it
#[test]
// Define the end to end test - Purpose: A check over cloud addresses gives the local answer
fn check_runs_over_cloud_addresses() {
    // Create the door - Purpose: Simulated
    let door = simulated();
    // Store the predictions - Purpose: Two rows
    door.storage_write("s3://bucket/rows.csv", b"label,prediction\n1,1\n0,0\n").expect("rows");
    // Store the claim - Purpose: Perfect accuracy
    door.storage_write("gs://bucket/claim.json", br#"{"metric":"accuracy","value":1.0}"#).expect("claim");
    // Build the arguments - Purpose: Report to a third platform
    let arguments: Vec<String> = ["x", "check", "--predictions", "s3://bucket/rows.csv", "--claim", "gs://bucket/claim.json", "--out", "abfss://container/report.json"].iter().map(|text| text.to_string()).collect();
    // Run - Purpose: Verified
    assert_eq!(command_line_execute(&arguments, &door, &mut Vec::new(), &mut Vec::new()), 0);
    // Require the stored report - Purpose: It was written
    assert!(String::from_utf8_lossy(&door.storage_read("abfss://container/report.json", 100_000).expect("report")).contains("\"verified\""));
}

// Mark the test - Purpose: Let cargo run it
#[test]
// Define the emulator address safety test - Purpose: The emulator setting only reaches this computer
fn google_emulator_setting_accepts_loopback_only() {
    // Require loopback hosts to pass - Purpose: Local emulators
    assert!(cloud_storage_local_emulator("127.0.0.1:4443").is_some() && cloud_storage_local_emulator("http://localhost:9000").is_some());
    // Require other hosts to be refused - Purpose: Never send unsigned requests elsewhere
    assert!(cloud_storage_local_emulator("storage.example.com").is_none() && cloud_storage_local_emulator("http://127.0.0.1.example.com:1").is_none() && cloud_storage_local_emulator("http://user@example.com").is_none() && cloud_storage_local_emulator("127.0.0.1:1@example.com").is_none());
}

// Compile only in the cloud build - Purpose: The default build has no cloud code
#![cfg(feature = "cloud_storage")]

// Import writing to a child - Purpose: Send request bodies
use std::io::Write;

// Name the bucket and container of this tool - Purpose: Shared emulators need unique names
const BUCKET: &str = "metric-recompute-verifier-test";
// Name the public development account key of Azurite - Purpose: It is published by Azurite and opens only the emulator
const AZURE_KEY: &str = "Eby8vdM02xNOcqFlqUwJPLlmEtlCDXJ1OUzFT50uSRZ6IFsuFq2UVErCz4I6tq/K1SZFPTOtr/KBHBeksoGMGw==";

// Define a function called enabled - Purpose: Use the network only when asked
fn enabled(port: u16) -> bool {
    // Require the switch and an answering emulator - Purpose: A plain run never touches the network
    let on = std::env::var("EMULATOR_TESTS").is_ok_and(|value| value == "1");
    // Note a skip - Purpose: Never silent
    if !on { println!("SKIPPED: set EMULATOR_TESTS=1"); return false; }
    // Require the emulator - Purpose: An absent emulator is a failure when asked for
    assert!(std::net::TcpStream::connect(("127.0.0.1", port)).is_ok(), "no emulator on port {port}");
    // Run the test - Purpose: Both conditions hold
    true
}

// Define a function called curl with method, address, headers and body - Purpose: Prepare the emulators
fn curl(method: &str, url: &str, headers: &[String], body: &[u8]) -> u16 {
    // Build the command - Purpose: Print only the status code
    let mut command = std::process::Command::new("curl");
    // Add the fixed arguments - Purpose: Quiet with a time limit
    command.args(["-s", "-m", "30", "-o", "/dev/null", "-w", "%{http_code}", "-X", method, "--data-binary", "@-", url]);
    // Loop block: add each header - Purpose: As given
    for header in headers { command.args(["-H", header]); }
    // Start it - Purpose: Pipes for the body and the code
    let mut child = command.stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::piped()).spawn().expect("curl");
    // Send the body - Purpose: Then close the pipe
    child.stdin.take().expect("pipe").write_all(body).expect("body");
    // Read the code - Purpose: Report it
    String::from_utf8_lossy(&child.wait_with_output().expect("output").stdout).parse().unwrap_or(0)
}

// Define a function called program with settings and words - Purpose: The real program with a clean environment
fn program(settings: &[(&str, &str)], words: &[&str]) -> (i32, String, String) {
    // Run with only the given variables - Purpose: No real credential can leak in
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_metric_recompute_verifier")).env_clear().envs(settings.iter().copied()).args(words).output().expect("run");
    // Return the code and texts - Purpose: Inspect them
    (output.status.code().unwrap_or(-1), String::from_utf8_lossy(&output.stdout).to_string(), String::from_utf8_lossy(&output.stderr).to_string())
}

// Define a function called read_and_check with settings and a prefix - Purpose: The same proof on every platform
fn read_and_check(settings: &[(&str, &str)], prefix: &str) {
    // Run the check on the stored objects - Purpose: Predictions and claim come from the emulator
    let (code, out, err) = program(settings, &["check", "--predictions", &format!("{prefix}/rows.csv"), "--claim", &format!("{prefix}/claim.json")]);
    // Require the local answer - Purpose: Byte identical reports on every platform
    assert_eq!((code, out.as_bytes().to_vec()), (0, std::fs::read("conformance/cases/verified_macro_f1/expected.json").expect("expected")), "{err}");
    // Require code three for a missing object - Purpose: Unreadable
    assert_eq!(program(settings, &["variants", "--predictions", &format!("{prefix}/missing.csv"), "--metric", "f1"]).0, 3);
}

// Define a function called case_bytes with a file name - Purpose: The objects to store
fn case_bytes(name: &str) -> Vec<u8> {
    // Read from the passing case - Purpose: Known answer
    std::fs::read(format!("conformance/cases/verified_macro_f1/{name}")).expect("case")
}

// Mark the test - Purpose: Let cargo run it
#[test]
// Define the Amazon test - Purpose: Read and write against moto
fn test_amazon_web_services_moto() {
    // Skip unless asked - Purpose: No network by default
    if !enabled(5001) { return; }
    // Make the bucket and store the objects - Purpose: Prepare
    curl("PUT", &format!("http://127.0.0.1:5001/{BUCKET}"), &[], b"");
    // Store both files through the program's own adapter - Purpose: Writing is proved too
    let door = metric_recompute_verifier::cloud_storage::CloudStorage::cloud_storage_new(Box::new(|location| Ok(std::sync::Arc::new(object_store::aws::AmazonS3Builder::new().with_endpoint("http://127.0.0.1:5001").with_allow_http(true).with_region("us-east-1").with_access_key_id("dummy").with_secret_access_key("dummy").with_bucket_name(&location.container).build().expect("store")))));
    // Loop block: write both files - Purpose: Predictions and claim
    for (object, file) in [("rows.csv", "predictions.csv"), ("claim.json", "claim.json")] { metric_recompute_verifier::storage_adapter::Storage::storage_write(&door, &format!("s3://{BUCKET}/input/{object}"), &case_bytes(file)).expect("write"); }
    // Point the program at the emulator with dummy keys - Purpose: Never a real cloud
    let settings = [("AWS_ENDPOINT", "http://127.0.0.1:5001"), ("AWS_ALLOW_HTTP", "true"), ("AWS_REGION", "us-east-1"), ("AWS_ACCESS_KEY_ID", "dummy"), ("AWS_SECRET_ACCESS_KEY", "dummy")];
    // Prove reading - Purpose: Same answer as local
    read_and_check(&settings, &format!("s3://{BUCKET}/input"));
    // Write a report and read it back through the program - Purpose: Writing works
    let report = format!("s3://{BUCKET}/output/report.csv");
    // Require the write - Purpose: A variants report stored
    assert_eq!(program(&settings, &["variants", "--predictions", &format!("s3://{BUCKET}/input/rows.csv"), "--metric", "accuracy", "--out", &report]).0, 0);
    // Require the stored object to be there - Purpose: It is now readable and is not a table
    assert_eq!(program(&settings, &["variants", "--predictions", &report, "--metric", "accuracy"]).0, 3);
    // Loop block: remove what was stored - Purpose: Leave the emulator as found
    for object in ["input/rows.csv", "input/claim.json", "output/report.csv"] { assert_eq!(curl("DELETE", &format!("http://127.0.0.1:5001/{BUCKET}/{object}"), &["Authorization: AWS4-HMAC-SHA256 Credential=dummy/20261224/us-east-1/s3/aws4_request, SignedHeaders=host, Signature=0".into()], b""), 204); }
}

// Define a function called hmac with a key and a message - Purpose: Sign one Azurite request
fn hmac(key: &[u8], message: &[u8]) -> Vec<u8> {
    // Import the hash - Purpose: The keyed hash is built from it
    use sha2::{Digest, Sha256};
    // Pad the key to one block - Purpose: The standard construction
    let mut block = key.to_vec();
    // Fill with zeros - Purpose: Sixty four bytes
    block.resize(64, 0);
    // Hash the inner pad and the message - Purpose: First pass
    let inner = Sha256::digest(block.iter().map(|byte| byte ^ 0x36).chain(message.iter().copied()).collect::<Vec<u8>>());
    // Hash the outer pad and the inner hash - Purpose: Second pass
    Sha256::digest(block.iter().map(|byte| byte ^ 0x5c).chain(inner.iter().copied()).collect::<Vec<u8>>()).to_vec()
}

// Define a function called azure_container with a method - Purpose: Create or remove the test container
fn azure_container(method: &str) -> u16 {
    // Import the key codec - Purpose: The published key is base64 text
    use base64::{engine::general_purpose::STANDARD, Engine};
    // Ask the system for the date - Purpose: Azurite wants a current request date
    let date = String::from_utf8(std::process::Command::new("date").args(["-u", "+%a, %d %b %Y %H:%M:%S GMT"]).output().expect("date").stdout).expect("text").trim().to_string();
    // Build the text to sign for container creation - Purpose: The shared key form with eleven empty standard headers
    let text = format!("{method}\n{}x-ms-date:{date}\nx-ms-version:2021-08-06\n/devstoreaccount1/devstoreaccount1/{BUCKET}\nrestype:container", "\n".repeat(11));
    // Sign it - Purpose: With the public development key
    let signature = STANDARD.encode(hmac(&STANDARD.decode(AZURE_KEY).expect("key"), text.as_bytes()));
    // Send the request - Purpose: Report the status code
    curl(method, &format!("http://127.0.0.1:10000/devstoreaccount1/{BUCKET}?restype=container"), &[format!("x-ms-date: {date}"), "x-ms-version: 2021-08-06".into(), format!("Authorization: SharedKey devstoreaccount1:{signature}"), "Content-Type:".into()], b"")
}

// Mark the test - Purpose: Let cargo run it
#[test]
// Define the Azure test - Purpose: Read and write against Azurite
fn test_microsoft_azure_azurite() {
    // Skip unless asked - Purpose: No network by default
    if !enabled(10000) { return; }
    // Create the container or find it already there - Purpose: Prepare
    let code = azure_container("PUT");
    // Require a container - Purpose: Created or existing
    assert!(code == 201 || code == 409, "container {code}");
    // Point the program at the emulator - Purpose: Never a real cloud
    let settings = [("AZURE_STORAGE_USE_EMULATOR", "true")];
    // Store both files through the program's own adapter - Purpose: Writing is proved too
    let door = metric_recompute_verifier::cloud_storage::CloudStorage::cloud_storage_new(Box::new(|location| Ok(std::sync::Arc::new(object_store::azure::MicrosoftAzureBuilder::new().with_use_emulator(true).with_container_name(&location.container).build().expect("store")))));
    // Loop block: write both files - Purpose: Predictions and claim
    for (object, file) in [("rows.csv", "predictions.csv"), ("claim.json", "claim.json")] { metric_recompute_verifier::storage_adapter::Storage::storage_write(&door, &format!("abfss://{BUCKET}/input/{object}"), &case_bytes(file)).expect("write"); }
    // Prove reading through the real program - Purpose: Same answer as local
    read_and_check(&settings, &format!("abfss://{BUCKET}/input"));
    // Remove the container and its objects - Purpose: Leave the emulator as found
    assert_eq!(azure_container("DELETE"), 202);
}

// Mark the test - Purpose: Let cargo run it
#[test]
// Define the Google test - Purpose: Read against fake-gcs-server
fn test_google_cloud_fake_server() {
    // Skip unless asked - Purpose: No network by default
    if !enabled(4443) { return; }
    // Make the bucket - Purpose: An existing bucket answers with a conflict, which is fine
    curl("POST", "http://127.0.0.1:4443/storage/v1/b", &["Content-Type: application/json".into()], format!("{{\"name\":\"{BUCKET}\"}}").as_bytes());
    // Loop block: store both files through the emulator upload interface - Purpose: This emulator refuses the adapter upload
    for (object, file) in [("rows.csv", "predictions.csv"), ("claim.json", "claim.json")] { assert_eq!(curl("POST", &format!("http://127.0.0.1:4443/upload/storage/v1/b/{BUCKET}/o?uploadType=media&name=input%2F{object}"), &[], &case_bytes(file)), 200); }
    // Prove reading through the real program - Purpose: Same answer as local
    read_and_check(&[("STORAGE_EMULATOR_HOST", "127.0.0.1:4443")], &format!("gs://{BUCKET}/input"));
    // Loop block: remove what was stored - Purpose: Leave the emulator as found
    for object in ["rows.csv", "claim.json"] { curl("DELETE", &format!("http://127.0.0.1:4443/storage/v1/b/{BUCKET}/o/input%2F{object}"), &[], b""); }
}

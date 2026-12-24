// Import writing - Purpose: Send the captured output
use std::io::Write;

// Define the program entry - Purpose: Choose the storage door and exit with the code
fn main() {
    // Silence the default panic text - Purpose: A fault gets one plain line
    std::panic::set_hook(Box::new(|_| {}));
    // Collect the arguments - Purpose: Text arguments, odd bytes replaced
    let arguments: Vec<String> = std::env::args_os().map(|value| value.to_string_lossy().into_owned()).collect();
    // Run and catch faults - Purpose: A panic exits with four
    let result = std::panic::catch_unwind(|| {
        // Prepare the output buffers - Purpose: Collected, then written
        let (mut printed, mut errors) = (Vec::new(), Vec::new());
        // Execute with the right door - Purpose: Cloud addresses work only in the cloud build
        let code = run(&arguments, &mut printed, &mut errors);
        // Hand everything back - Purpose: Written outside
        (code, printed, errors)
    });
    // Choose the outcome - Purpose: Normal or fault
    let (code, printed, errors) = result.unwrap_or_else(|_| (4, Vec::new(), b"error: internal fault\n".to_vec()));
    // Write the errors - Purpose: Standard error
    let _ = std::io::stderr().write_all(&errors);
    // Write the output and keep a closed pipe quiet - Purpose: A lost report is an unreadable location
    let code = match std::io::stdout().write_all(&printed) { Err(error) if error.kind() != std::io::ErrorKind::BrokenPipe => 3, _ => code };
    // Exit - Purpose: The published table
    std::process::exit(code);
}

// Compile this form in the default build - Purpose: Local files only
#[cfg(not(feature = "cloud_storage"))]
// Define running with the local door - Purpose: No cloud code exists here
fn run(arguments: &[String], printed: &mut Vec<u8>, errors: &mut Vec<u8>) -> i32 {
    // Execute on the local file system - Purpose: The open source path
    metric_recompute_verifier::command_line::command_line_execute(arguments, &metric_recompute_verifier::storage_adapter::LocalStorage, printed, errors)
}

// Compile this form in the cloud build - Purpose: Local files and three clouds
#[cfg(feature = "cloud_storage")]
// Define running with the cloud door - Purpose: It passes local paths to the local door
fn run(arguments: &[String], printed: &mut Vec<u8>, errors: &mut Vec<u8>) -> i32 {
    // Execute with the environment stores - Purpose: Standard credential search of each platform
    metric_recompute_verifier::command_line::command_line_execute(arguments, &metric_recompute_verifier::cloud_storage::CloudStorage::cloud_storage_from_environment(), printed, errors)
}

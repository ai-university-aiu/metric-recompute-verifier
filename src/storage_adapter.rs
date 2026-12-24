// Import the failure helpers - Purpose: Report unreadable locations
use crate::error_model::{error_model_configuration, error_model_unreadable, Outcome};
// Import the location parser - Purpose: Refuse cloud addresses honestly
use crate::location::{location_parse, LocationPlatform};
// Import reading - Purpose: Stop at the limit
use std::io::Read;

// Define the storage door - Purpose: The only way the tool touches stored bytes
pub trait Storage {
    // Declare reading with a limit - Purpose: Never load more than allowed
    fn storage_read(&self, location: &str, limit: u64) -> Outcome<Vec<u8>>;
    // Declare writing - Purpose: Store a report
    fn storage_write(&self, location: &str, bytes: &[u8]) -> Outcome<()>;
}

// Define the local file system door - Purpose: The open source path
pub struct LocalStorage;

// Define a function requiring a local path - Purpose: This door has no cloud part
fn storage_adapter_local_path(location: &str) -> Outcome<String> {
    // Parse the location - Purpose: Learn its platform
    let parsed = location_parse(location)?;
    // Refuse cloud addresses - Purpose: Say which build is needed
    if parsed.platform != LocationPlatform::Local { return Err(error_model_unreadable(format!("cannot reach {location}: this build is local only; rebuild with the feature cloud_storage"))); }
    // Return the path - Purpose: Use it
    Ok(parsed.path)
}

// Implement the door for files - Purpose: Read and write the disk
impl Storage for LocalStorage {
    // Define reading - Purpose: Only regular files, only up to the limit
    fn storage_read(&self, location: &str, limit: u64) -> Outcome<Vec<u8>> {
        // Require a local path - Purpose: No cloud here
        let path = storage_adapter_local_path(location)?;
        // Make the failure message - Purpose: Name the location
        let fail = |error: std::io::Error| error_model_unreadable(format!("cannot read {location}: {error}"));
        // Require a regular file - Purpose: A device or a pipe could block or never end
        if !std::fs::metadata(&path).map_err(fail)?.is_file() { return Err(error_model_unreadable(format!("cannot read {location}: it is not a regular file"))); }
        // Read at most one byte past the limit - Purpose: Detect a too large file
        let mut bytes = Vec::new();
        // Fill the buffer - Purpose: Bounded read
        std::fs::File::open(&path).map_err(fail)?.take(limit + 1).read_to_end(&mut bytes).map_err(fail)?;
        // Refuse a too large file - Purpose: Bounded memory
        if bytes.len() as u64 > limit { return Err(error_model_configuration(format!("{location} is larger than the limit of {limit} bytes"))); }
        // Return the bytes - Purpose: Hand them on
        Ok(bytes)
    }
    // Define writing - Purpose: Store the report
    fn storage_write(&self, location: &str, bytes: &[u8]) -> Outcome<()> {
        // Require a local path - Purpose: No cloud here
        let path = storage_adapter_local_path(location)?;
        // Write the file - Purpose: Failures are unreadable locations
        std::fs::write(&path, bytes).map_err(|error| error_model_unreadable(format!("cannot write {location}: {error}")))
    }
}

// Derive the empty default - Purpose: Tests start empty
#[derive(Default)]
// Define the in-memory door - Purpose: A fake that records calls for tests
pub struct MemoryStorage {
    // Field holding the files - Purpose: Location to bytes
    pub files: std::cell::RefCell<std::collections::BTreeMap<String, Vec<u8>>>,
    // Field holding the calls - Purpose: Tests check the conversation
    pub calls: std::cell::RefCell<Vec<String>>,
}

// Implement the door for memory - Purpose: No disk needed
impl Storage for MemoryStorage {
    // Define reading - Purpose: Record and return
    fn storage_read(&self, location: &str, limit: u64) -> Outcome<Vec<u8>> {
        // Record the call - Purpose: Tests look at it
        self.calls.borrow_mut().push(format!("read {location}"));
        // Find the bytes within the limit - Purpose: Missing or too large fails
        self.files.borrow().get(location).filter(|bytes| bytes.len() as u64 <= limit).cloned().ok_or_else(|| error_model_unreadable(format!("cannot read {location}")))
    }
    // Define writing - Purpose: Record and keep
    fn storage_write(&self, location: &str, bytes: &[u8]) -> Outcome<()> {
        // Record the call - Purpose: Tests look at it
        self.calls.borrow_mut().push(format!("write {location}"));
        // Keep the bytes - Purpose: Tests read them
        self.files.borrow_mut().insert(location.to_string(), bytes.to_vec());
        // Succeed - Purpose: Memory writes cannot fail
        Ok(())
    }
}

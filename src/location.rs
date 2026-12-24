// Import the failure helpers - Purpose: Report unusable locations
use crate::error_model::{error_model_unreadable, Outcome};

// Derive comparing and printing - Purpose: Tests check the platform
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// Define the enumeration of places - Purpose: Local disk and three clouds
pub enum LocationPlatform {
    // Variant for plain paths - Purpose: The open source path
    Local,
    // Variant for gs addresses - Purpose: Google Cloud Storage
    GoogleCloud,
    // Variant for s3 addresses - Purpose: Amazon S3
    AmazonWebServices,
    // Variant for abfss addresses - Purpose: Azure storage
    MicrosoftAzure,
}

// Derive comparing and printing - Purpose: Tests check the parts
#[derive(Clone, Debug, PartialEq, Eq)]
// Define one parsed location - Purpose: Platform, container, account and path
pub struct Location {
    // Field holding the platform - Purpose: Choose the adapter
    pub platform: LocationPlatform,
    // Field holding the bucket or container - Purpose: Empty for local paths
    pub container: String,
    // Field holding the Azure account when named - Purpose: Otherwise empty
    pub account: String,
    // Field holding the object path or the local path - Purpose: What to read
    pub path: String,
}

// Define a function parsing a location text - Purpose: Never guess and never climb out
pub fn location_parse(text: &str) -> Outcome<Location> {
    // Refuse empty text - Purpose: There is nothing to open
    if text.trim().is_empty() { return Err(error_model_unreadable("a location must not be empty")); }
    // List the cloud schemes - Purpose: The three address forms
    let schemes = [("gs://", LocationPlatform::GoogleCloud), ("s3://", LocationPlatform::AmazonWebServices), ("abfss://", LocationPlatform::MicrosoftAzure)];
    // Find the scheme - Purpose: Everything else is a local path
    let Some((rest, platform)) = schemes.iter().find_map(|(scheme, platform)| text.strip_prefix(scheme).map(|rest| (rest, *platform))) else { return Ok(Location { platform: LocationPlatform::Local, container: String::new(), account: String::new(), path: text.to_string() }) };
    // Split the authority from the path - Purpose: The first slash divides them
    let (authority, path) = rest.split_once('/').unwrap_or((rest, ""));
    // Start from the whole authority - Purpose: Azure may add an account
    let (mut container, mut account) = (authority, "");
    // Conditional block: Azure may write container at account host - Purpose: The documented form
    if platform == LocationPlatform::MicrosoftAzure && let Some((name, host)) = authority.split_once('@') {
        // Require the standard host - Purpose: Never send credentials elsewhere
        account = host.strip_suffix(".dfs.core.windows.net").filter(|found| !found.is_empty() && !found.contains(['.', '@', ':'])).ok_or_else(|| error_model_unreadable(format!("the location {text} must name its account as account.dfs.core.windows.net")))?;
        // Keep the container name - Purpose: The part before the at sign
        container = name;
    }
    // Require a plain container - Purpose: No user names or ports
    if container.is_empty() || container.contains(['@', ':', '\\']) { return Err(error_model_unreadable(format!("the location {text} has no valid container name"))); }
    // Require a plain object path - Purpose: Dotted and empty parts could climb out
    if path.is_empty() || path.split('/').any(|part| part.is_empty() || matches!(part.to_ascii_lowercase().as_str(), "." | ".." | "%2e" | "%2e%2e" | ".%2e" | "%2e.")) { return Err(error_model_unreadable(format!("the location {text} has no valid object path"))); }
    // Return the parts - Purpose: Ready for an adapter
    Ok(Location { platform, container: container.to_string(), account: account.to_string(), path: path.to_string() })
}

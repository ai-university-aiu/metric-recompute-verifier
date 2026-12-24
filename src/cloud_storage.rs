// Import the failure helpers - Purpose: Report unreachable objects
use crate::error_model::{error_model_configuration, error_model_internal, error_model_unreadable, Outcome};
// Import the location parser - Purpose: Choose the platform
use crate::location::{location_parse, Location, LocationPlatform};
// Import the doors - Purpose: Local paths pass to the local door
use crate::storage_adapter::{LocalStorage, Storage};
// Import streaming - Purpose: Stop a large object early
use futures::TryStreamExt;
// Import the store interface - Purpose: One interface for three clouds
use object_store::{path::Path as ObjectPath, ObjectStore, ObjectStoreExt};
// Import shared ownership - Purpose: Stores are shared
use std::sync::Arc;

// Define the way a store is opened - Purpose: Tests give a memory store instead
pub type StoreOpener = Box<dyn Fn(&Location) -> Outcome<Arc<dyn ObjectStore>>>;

// Define the cloud door - Purpose: Cloud addresses and local paths
pub struct CloudStorage {
    // Field holding the opener - Purpose: Make one store per request
    opener: StoreOpener,
}

// Define a function accepting an emulator setting only for this computer - Purpose: Unsigned requests must never leave the machine
pub fn cloud_storage_local_emulator(setting: &str) -> Option<String> {
    // Drop a plain http prefix - Purpose: Emulators speak plain http
    let authority = setting.strip_prefix("http://").unwrap_or(setting).trim_end_matches('/');
    // Split the host from the port - Purpose: Only the host decides
    let (host, port) = authority.rsplit_once(':')?;
    // Accept loopback hosts with a numeric port only - Purpose: No user names, paths or other hosts
    (["127.0.0.1", "localhost", "[::1]"].contains(&host) && port.parse::<u16>().is_ok()).then(|| format!("http://{authority}"))
}

// Define a function opening a store from the standard settings of each platform - Purpose: The program never handles a secret
fn cloud_storage_open(location: &Location) -> Outcome<Arc<dyn ObjectStore>> {
    // Make the failure without details - Purpose: Details could echo settings
    let fail = |_| error_model_unreadable(format!("the store for {} could not be set up; check the standard credentials and settings of the platform", location.container));
    // Choose by platform - Purpose: One builder each
    let store: Arc<dyn ObjectStore> = match location.platform {
        // Arm for Amazon - Purpose: Standard environment variables
        LocationPlatform::AmazonWebServices => Arc::new(object_store::aws::AmazonS3Builder::from_env().with_bucket_name(&location.container).build().map_err(fail)?),
        // Arm for Azure - Purpose: Standard environment variables and the named account
        LocationPlatform::MicrosoftAzure => {
            // Start from the environment - Purpose: Credentials come from there
            let mut builder = object_store::azure::MicrosoftAzureBuilder::from_env().with_container_name(&location.container);
            // Use the account from the address - Purpose: The address is explicit
            if !location.account.is_empty() { builder = builder.with_account(&location.account); }
            // Build the store - Purpose: Ready
            Arc::new(builder.build().map_err(fail)?)
        }
        // Arm for Google - Purpose: Standard credentials, or a local emulator
        LocationPlatform::GoogleCloud => {
            // Start from the environment - Purpose: Credentials come from there
            let mut builder = object_store::gcp::GoogleCloudStorageBuilder::from_env().with_bucket_name(&location.container);
            // Conditional block: an emulator setting replaces the service - Purpose: Testing without an account
            if let Ok(setting) = std::env::var("STORAGE_EMULATOR_HOST") && !setting.trim().is_empty() {
                // Require a loopback address - Purpose: Never send unsigned requests elsewhere
                let base = cloud_storage_local_emulator(setting.trim()).ok_or_else(|| error_model_configuration("STORAGE_EMULATOR_HOST must be a loopback address with a port"))?;
                // Give a placeholder credential - Purpose: No real credential is searched or sent
                let placeholder = Arc::new(object_store::StaticCredentialProvider::new(object_store::gcp::GcpCredential { bearer: "local-emulator".to_string() }));
                // Point at the emulator without signing - Purpose: Emulators check nothing
                builder = builder.with_base_url(&base).with_skip_signature(true).with_credentials(placeholder);
            }
            // Build the store - Purpose: Ready
            Arc::new(builder.build().map_err(fail)?)
        }
        // Arm for local paths - Purpose: They never come here
        LocationPlatform::Local => return Err(error_model_internal("a local path reached the cloud adapter")),
    };
    // Return the store - Purpose: Use it
    Ok(store)
}

// Add the constructors and helpers - Purpose: Real and simulated doors
impl CloudStorage {
    // Define building with an opener - Purpose: Tests inject a store
    pub fn cloud_storage_new(opener: StoreOpener) -> CloudStorage {
        // Keep the opener - Purpose: Nothing is opened yet
        CloudStorage { opener }
    }

    // Define the real door - Purpose: Standard platform settings
    pub fn cloud_storage_from_environment() -> CloudStorage {
        // Use the environment opener - Purpose: The program path
        CloudStorage::cloud_storage_new(Box::new(cloud_storage_open))
    }

    // Define opening a parsed location - Purpose: Store, object path and runtime together
    fn cloud_storage_prepare(&self, location: &Location) -> Outcome<(Arc<dyn ObjectStore>, ObjectPath, tokio::runtime::Runtime)> {
        // Start a small runtime - Purpose: The store library is asynchronous
        let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().map_err(|_| error_model_internal("the runtime for cloud storage could not be started"))?;
        // Parse the object path - Purpose: Refuse odd paths
        let path = ObjectPath::parse(&location.path).map_err(|_| error_model_unreadable(format!("the object path {} cannot be used", location.path)))?;
        // Open the store - Purpose: Ready to read or write
        Ok(((self.opener)(location)?, path, runtime))
    }
}

// Define a function naming the reason of a store error - Purpose: Plain words without secrets
fn cloud_storage_reason(error: object_store::Error) -> &'static str {
    // Choose by kind - Purpose: The user learns what to check
    match error { object_store::Error::NotFound { .. } => "the object was not found", object_store::Error::PermissionDenied { .. } | object_store::Error::Unauthenticated { .. } => "access was denied or credentials are missing", _ => "the store could not be reached or refused the request" }
}

// Implement the door - Purpose: Same interface as the local one
impl Storage for CloudStorage {
    // Define reading - Purpose: Local paths pass through, cloud objects are streamed up to the limit
    fn storage_read(&self, location: &str, limit: u64) -> Outcome<Vec<u8>> {
        // Parse the location - Purpose: Learn the platform
        let parsed = location_parse(location)?;
        // Pass local paths on - Purpose: One rule for local files
        if parsed.platform == LocationPlatform::Local { return LocalStorage.storage_read(location, limit); }
        // Prepare the store - Purpose: Open it
        let (store, path, runtime) = self.cloud_storage_prepare(&parsed)?;
        // Make the failure - Purpose: Name the location
        let fail = |error| error_model_unreadable(format!("cannot read {location}: {}", cloud_storage_reason(error)));
        // Run the download - Purpose: Wait for it here
        runtime.block_on(async {
            // Ask for the object - Purpose: A stream of pieces
            let mut stream = store.get(&path).await.map_err(fail)?.into_stream();
            // Prepare the buffer - Purpose: Collect pieces
            let mut bytes = Vec::new();
            // Loop block: for each piece, keep it within the limit - Purpose: Bounded memory
            while let Some(piece) = stream.try_next().await.map_err(fail)? {
                // Refuse a too large object - Purpose: Stop early
                if (bytes.len() + piece.len()) as u64 > limit { return Err(error_model_configuration(format!("{location} is larger than the limit of {limit} bytes"))); }
                // Keep the piece - Purpose: Append it
                bytes.extend_from_slice(&piece);
            }
            // Return the bytes - Purpose: Complete object
            Ok(bytes)
        })
    }
    // Define writing - Purpose: Local paths pass through, cloud objects are put
    fn storage_write(&self, location: &str, bytes: &[u8]) -> Outcome<()> {
        // Parse the location - Purpose: Learn the platform
        let parsed = location_parse(location)?;
        // Pass local paths on - Purpose: One rule for local files
        if parsed.platform == LocationPlatform::Local { return LocalStorage.storage_write(location, bytes); }
        // Prepare the store - Purpose: Open it
        let (store, path, runtime) = self.cloud_storage_prepare(&parsed)?;
        // Put the object - Purpose: Wait for the answer
        runtime.block_on(store.put(&path, bytes.to_vec().into())).map(|_| ()).map_err(|error| error_model_unreadable(format!("cannot write {location}: {}", cloud_storage_reason(error))))
    }
}

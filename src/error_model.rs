// Derive printing and comparing - Purpose: Tests look at the kind
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// Define the enumeration of failure kinds - Purpose: Each kind has its own exit code
pub enum ErrorKind {
    // Variant for configuration and schema errors - Purpose: The content is not acceptable
    Configuration,
    // Variant for unreadable input or location - Purpose: The bytes cannot be had or decoded
    Unreadable,
    // Variant for internal errors - Purpose: A fault of the program itself
    Internal,
}

// Derive printing and comparing - Purpose: Tests show failures
#[derive(Clone, Debug, PartialEq, Eq)]
// Define the structure of one failure - Purpose: A kind and a message for the user
pub struct Failure {
    // Field holding the kind - Purpose: Choose the exit code
    pub kind: ErrorKind,
    // Field holding the message - Purpose: Say what happened
    pub message: String,
}

// Define the result type of the tool - Purpose: Every fallible step returns it
pub type Outcome<T> = Result<T, Failure>;

// Add behaviour to failures - Purpose: Map them to exit codes
impl Failure {
    // Define the exit code of a failure - Purpose: Follow the published table
    pub fn exit_code(&self) -> i32 {
        // Choose by kind - Purpose: Two for schema, three for unreadable, four for internal
        match self.kind {
            // Arm for configuration - Purpose: Exit two
            ErrorKind::Configuration => 2,
            // Arm for unreadable - Purpose: Exit three
            ErrorKind::Unreadable => 3,
            // Arm for internal - Purpose: Exit four
            ErrorKind::Internal => 4,
        }
    }
}

// Define a function making a configuration failure from a message - Purpose: Short construction
pub fn error_model_configuration(message: impl Into<String>) -> Failure {
    // Build the failure - Purpose: Mark it as a schema error
    Failure { kind: ErrorKind::Configuration, message: message.into() }
}

// Define a function making an unreadable failure from a message - Purpose: Short construction
pub fn error_model_unreadable(message: impl Into<String>) -> Failure {
    // Build the failure - Purpose: Mark it as unreadable
    Failure { kind: ErrorKind::Unreadable, message: message.into() }
}

// Define a function making an internal failure from a message - Purpose: Short construction
pub fn error_model_internal(message: impl Into<String>) -> Failure {
    // Build the failure - Purpose: Mark it as internal
    Failure { kind: ErrorKind::Internal, message: message.into() }
}

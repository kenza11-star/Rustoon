//! Provider registration and dispatch. A provider that fails, hangs, panics or
//! returns data outside its own namespace affects only its own call.

mod registry;
mod validation;

pub use registry::{Health, ProviderManager, SearchFailure, SearchOutcome};

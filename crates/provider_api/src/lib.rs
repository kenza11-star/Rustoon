//! The contract every content provider implements. Providers get no database,
//! file system or secret access: they only turn requests into domain values.

mod capabilities;
mod manifest;
mod traits;

pub use capabilities::Capability;
pub use manifest::ProviderManifest;
pub use traits::Provider;

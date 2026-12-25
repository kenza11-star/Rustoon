//! SQLite implementation of the application ports.

mod cache_index;
mod database;
mod downloads;
mod provider_data;
mod repositories;
mod shelf;

pub use database::Database;

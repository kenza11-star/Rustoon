//! Browser build of the reader's logic. The DOM user interface lives in
//! `apps/web/www`; everything it decides is asked of [`Session`].

mod session;
mod store;
#[cfg(all(target_family = "wasm", target_os = "unknown"))]
mod wasm;

pub use session::{ChapterView, DetailsView, HistoryView, Session, StepView};
pub use store::MemoryStore;

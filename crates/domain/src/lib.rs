//! Pure domain types and validation. No network, SQL, UI or FFI dependencies.

mod chapter;
mod content;
mod errors;
mod ids;
mod meta;
mod page;
mod reading_progress;
mod settings;

pub use chapter::Chapter;
pub use content::{Content, License};
pub use errors::{CoreError, Result};
pub use ids::{ContentKey, ProviderId, SourceId};
pub use meta::{ContentMeta, ContentType, PublicationStatus, ReadingStatus};
pub use page::{PageRef, PageSource};
pub use reading_progress::{Bookmark, LibraryEntry, ReadingProgress};
pub use settings::{Background, FitMode, ReaderSettings, ReadingDirection, ReadingMode};

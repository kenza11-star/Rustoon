/// Operations a provider declares. Undeclared operations are never called.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Capability {
    Search,
    Details,
    Chapters,
    Pages,
}

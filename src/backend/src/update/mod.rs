//! Updates from GitHub releases on demand (#148): check for a newer release,
//! download it, verify the minisign signature over `SHA256SUMS` and every
//! package, and install it through a root helper. Never automatic, never an
//! older release (going back only from the own cache).

pub mod manager;
pub mod release;
pub mod signature;
pub mod version;

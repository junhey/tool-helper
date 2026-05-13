//! Module permission declarations. Surfaced to the user at first-enable.

#[derive(Debug, Clone, Copy)]
pub enum ClipboardAccess {
    None,
    Read,
    ReadWrite,
}

#[derive(Debug, Clone)]
pub struct Permissions {
    pub clipboard: ClipboardAccess,
    pub storage: bool,
    pub network: bool,
    pub accessibility: bool,
    pub screen_recording: bool,
    /// Explicit filesystem paths the module may access. Empty means none beyond its sandbox.
    pub fs_paths: &'static [&'static str],
}

impl Permissions {
    pub const NONE: Self = Self {
        clipboard: ClipboardAccess::None,
        storage: false,
        network: false,
        accessibility: false,
        screen_recording: false,
        fs_paths: &[],
    };
}

//! Module manifest definitions.

use crate::permissions::Permissions;

#[derive(Debug, Clone)]
pub struct ModuleManifest {
    pub id: &'static str,
    pub name: &'static str,
    pub version: &'static str,
    pub author: &'static str,
    pub permissions: Permissions,
    pub default_shortcuts: &'static [Shortcut],
}

#[derive(Debug, Clone, Copy)]
pub struct Shortcut {
    pub id: &'static str,
    pub default: &'static str,
    pub description_key: &'static str,
}

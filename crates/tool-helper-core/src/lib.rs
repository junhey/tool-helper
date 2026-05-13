//! tool-helper-core
//!
//! Defines the `Module` trait that every tool-helper built-in module implements,
//! plus the runtime `ModuleContext` injected at load time.
//!
//! See `SPEC.md` §5 for the contract design.

use serde_json::Value;

pub mod manifest;
pub mod permissions;
pub mod context;

pub use manifest::{ModuleManifest, Shortcut};
pub use permissions::{ClipboardAccess, Permissions};
pub use context::ModuleContext;

/// Result type used across modules.
pub type Result<T> = anyhow::Result<T>;

/// The single trait every built-in module implements.
///
/// Lifecycle order:
///   `on_load` → `on_enable` → ...user toggles... → `on_disable` → `on_unload`
pub trait Module: Send + Sync + 'static {
    fn manifest(&self) -> &ModuleManifest;

    fn on_load(&mut self, ctx: &ModuleContext) -> Result<()>;
    fn on_enable(&mut self, ctx: &ModuleContext) -> Result<()>;
    fn on_disable(&mut self, ctx: &ModuleContext) -> Result<()>;
    fn on_unload(&mut self, _ctx: &ModuleContext) -> Result<()> {
        Ok(())
    }

    /// IPC commands this module exposes to the frontend.
    fn commands(&self) -> Vec<CommandSpec> {
        Vec::new()
    }

    /// JSON Schema describing this module's settings UI.
    /// The host renders a unified form so plugins don't ship their own UI.
    fn settings_schema(&self) -> Option<Value> {
        None
    }

    fn on_settings_changed(&mut self, _v: &Value) -> Result<()> {
        Ok(())
    }

    /// Event bus topics this module subscribes to.
    fn subscriptions(&self) -> Vec<&'static str> {
        Vec::new()
    }

    fn on_event(&mut self, _topic: &str, _payload: &Value) -> Result<()> {
        Ok(())
    }
}

/// Describes a single IPC command (frontend-callable).
#[derive(Debug, Clone)]
pub struct CommandSpec {
    pub name: &'static str,
    pub description: &'static str,
}

/// Compile-time module registry. Modules register themselves via `inventory::submit!`.
inventory::collect!(ModuleEntry);

pub struct ModuleEntry {
    pub factory: fn() -> Box<dyn Module>,
}

#[macro_export]
macro_rules! register_module {
    ($factory:expr) => {
        ::inventory::submit! {
            $crate::ModuleEntry { factory: $factory }
        }
    };
}

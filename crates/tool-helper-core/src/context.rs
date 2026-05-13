//! Runtime context handed to every module on load.
//!
//! These are trait references rather than concrete impls so the host can
//! swap implementations (test fixture vs real Tauri-backed runtime).

use serde_json::Value;

/// Per-module sandboxed key-value + SQL storage.
pub trait Storage: Send + Sync {
    fn get(&self, key: &str) -> Option<Vec<u8>>;
    fn put(&self, key: &str, value: &[u8]) -> anyhow::Result<()>;
    fn delete(&self, key: &str) -> anyhow::Result<()>;
}

/// Global shortcut registration. The host owns conflict resolution.
pub trait ShortcutBus: Send + Sync {
    fn register(&self, id: &str, accelerator: &str) -> anyhow::Result<()>;
    fn unregister(&self, id: &str) -> anyhow::Result<()>;
}

/// User-facing notifications (system + in-app toast).
pub trait Notifier: Send + Sync {
    fn notify(&self, title: &str, body: &str);
    fn toast(&self, message: &str);
}

/// Pub/sub event bus shared by all modules.
/// v0.1: internal use only. v0.3+ may open this to third-party plugins.
pub trait EventBus: Send + Sync {
    fn publish(&self, topic: &str, payload: Value);
    fn subscribe(&self, topic: &str, subscriber_id: &str);
}

/// Spawns native or webview windows on demand.
pub trait WindowFactory: Send + Sync {
    fn open_panel(&self, id: &str, url: &str) -> anyhow::Result<()>;
    fn close(&self, id: &str) -> anyhow::Result<()>;
}

/// i18n lookups using Fluent message ids.
pub trait I18n: Send + Sync {
    fn t(&self, key: &str) -> String;
}

pub struct ModuleContext<'a> {
    pub storage: &'a dyn Storage,
    pub shortcuts: &'a dyn ShortcutBus,
    pub notify: &'a dyn Notifier,
    pub events: &'a dyn EventBus,
    pub window: &'a dyn WindowFactory,
    pub i18n: &'a dyn I18n,
}

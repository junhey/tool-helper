//! tool-helper — macOS modular productivity toolbox.
//!
//! Bootstrap sequence (v0.1 target):
//!   1. Init tracing
//!   2. Discover modules via `inventory`
//!   3. Build shared services (storage / shortcut bus / event bus / i18n)
//!   4. For each module: on_load → on_enable (if user-enabled)
//!   5. Hand control to Tauri main loop
//!
//! Tauri wiring is intentionally absent from this commit — it gets filled in
//! after `cargo tauri init` so the generated config stays canonical.

use tool_helper_core::{Module, ModuleEntry};

fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info,tool_helper=debug".into()),
        )
        .init();

    tracing::info!("tool-helper starting up");

    // Compile-time module discovery.
    let entries: Vec<&ModuleEntry> = inventory::iter::<ModuleEntry>().collect();
    tracing::info!("discovered {} module(s)", entries.len());

    let modules: Vec<Box<dyn Module>> = entries.iter().map(|e| (e.factory)()).collect();
    for m in &modules {
        let mf = m.manifest();
        tracing::info!(
            id = mf.id,
            name = mf.name,
            version = mf.version,
            "module registered"
        );
    }

    // TODO §5 in SPEC: build ModuleContext, call on_load/on_enable per module.
    // TODO: hand off to Tauri builder once `cargo tauri init` is run.

    tracing::info!("bootstrap complete (placeholder main — no UI yet)");
    Ok(())
}

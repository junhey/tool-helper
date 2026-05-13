//! Finder+ module — Spotlight alternative.
//!
//! v0.1 scope (per SPEC.md §2.3):
//!   - Trigger: ⌥Space (NOT ⌘Space — leave system Spotlight alone)
//!   - Sources:
//!       * App launcher: scan /Applications, ~/Applications, /System/Applications
//!       * File search: mdfind passthrough, top 20
//!       * System actions: lock / sleep / show desktop / empty trash / quit front app
//!   - Ranking: Mozilla frecency algorithm, grouped display (no global mix-rank)
//!   - Enter to run, ⌘Enter to reveal in Finder
//!
//! v0.1 explicitly DOES NOT include: calculator, translation, web search,
//! workspace switching, cross-module command calls, clipboard integration.

use tool_helper_core::{
    register_module, ClipboardAccess, CommandSpec, Module, ModuleContext, ModuleManifest,
    Permissions, Result, Shortcut,
};

const MANIFEST: ModuleManifest = ModuleManifest {
    id: "cc.toolhelper.finder",
    name: "Finder+",
    version: "0.1.0",
    author: "junhey",
    permissions: Permissions {
        clipboard: ClipboardAccess::None,
        storage: true,
        network: false,
        accessibility: true, // needed to "quit front app" action
        screen_recording: false,
        fs_paths: &["/Applications", "/System/Applications"],
    },
    default_shortcuts: &[Shortcut {
        id: "open_finder",
        default: "Alt+Space",
        description_key: "finder.shortcut.open",
    }],
};

pub struct FinderModule;

impl FinderModule {
    pub fn new() -> Self {
        Self
    }
}

impl Default for FinderModule {
    fn default() -> Self {
        Self::new()
    }
}

impl Module for FinderModule {
    fn manifest(&self) -> &ModuleManifest {
        &MANIFEST
    }

    fn on_load(&mut self, _ctx: &ModuleContext) -> Result<()> {
        tracing::info!("finder: on_load");
        // TODO: index Applications, build frecency store
        Ok(())
    }

    fn on_enable(&mut self, _ctx: &ModuleContext) -> Result<()> {
        tracing::info!("finder: on_enable");
        // TODO: register Alt+Space global shortcut
        Ok(())
    }

    fn on_disable(&mut self, _ctx: &ModuleContext) -> Result<()> {
        tracing::info!("finder: on_disable");
        Ok(())
    }

    fn commands(&self) -> Vec<CommandSpec> {
        vec![
            CommandSpec {
                name: "finder.query",
                description: "Run a query against all sources",
            },
            CommandSpec {
                name: "finder.run",
                description: "Execute a result item",
            },
            CommandSpec {
                name: "finder.reveal",
                description: "Reveal a result in macOS Finder",
            },
        ]
    }
}

register_module!(|| Box::new(FinderModule::new()));

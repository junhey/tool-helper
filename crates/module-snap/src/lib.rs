//! Snap module — region screenshot + pin-to-screen (Snipaste-style).
//!
//! v0.1 scope (per SPEC.md §2.2):
//!   - Capture: ScreenCaptureKit (macOS 12.3+), Retina + multi-monitor correct
//!   - Pin: native NSWindow + NSImageView, level=.floating,
//!          collectionBehavior=[.canJoinAllSpaces, .stationary] → cross-Space + fullscreen
//!   - Interactions: drag, right-click menu (close/copy/save), double-click → pass-through
//!   - Shortcuts: ⌃⌥A capture, F3 pin
//!   - First-launch: guide kTCCServiceScreenCapture, prompt App restart
//!
//! v0.1 explicitly DOES NOT include annotation (arrows/text/mosaic).

use tool_helper_core::{
    register_module, ClipboardAccess, CommandSpec, Module, ModuleContext, ModuleManifest,
    Permissions, Result, Shortcut,
};

const MANIFEST: ModuleManifest = ModuleManifest {
    id: "cc.toolhelper.snap",
    name: "Snap",
    version: "0.1.0",
    author: "junhey",
    permissions: Permissions {
        clipboard: ClipboardAccess::ReadWrite,
        storage: true,
        network: false,
        accessibility: false,
        screen_recording: true,
        fs_paths: &[],
    },
    default_shortcuts: &[
        Shortcut {
            id: "capture_region",
            default: "Ctrl+Alt+A",
            description_key: "snap.shortcut.capture_region",
        },
        Shortcut {
            id: "pin_last",
            default: "F3",
            description_key: "snap.shortcut.pin_last",
        },
    ],
};

pub struct SnapModule;

impl SnapModule {
    pub fn new() -> Self {
        Self
    }
}

impl Default for SnapModule {
    fn default() -> Self {
        Self::new()
    }
}

impl Module for SnapModule {
    fn manifest(&self) -> &ModuleManifest {
        &MANIFEST
    }

    fn on_load(&mut self, _ctx: &ModuleContext) -> Result<()> {
        tracing::info!("snap: on_load");
        // TODO: check TCC screen recording permission, prompt guide if missing
        Ok(())
    }

    fn on_enable(&mut self, _ctx: &ModuleContext) -> Result<()> {
        tracing::info!("snap: on_enable");
        // TODO: register Ctrl+Alt+A and F3, initialize ScreenCaptureKit
        Ok(())
    }

    fn on_disable(&mut self, _ctx: &ModuleContext) -> Result<()> {
        tracing::info!("snap: on_disable");
        Ok(())
    }

    fn commands(&self) -> Vec<CommandSpec> {
        vec![
            CommandSpec {
                name: "snap.capture",
                description: "Start region capture",
            },
            CommandSpec {
                name: "snap.pin",
                description: "Pin the last captured image to screen",
            },
            CommandSpec {
                name: "snap.list_pinned",
                description: "List currently pinned windows",
            },
        ]
    }
}

register_module!(|| Box::new(SnapModule::new()));

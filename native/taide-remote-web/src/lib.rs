#[cfg(target_arch = "wasm32")]
mod browser;

#[path = "app-file-opens.rs"]
pub mod app_file_opens;
#[path = "app-files.rs"]
pub mod app_files;
pub mod channels;
pub mod close;
pub mod dirty;
#[path = "explorer-ui.rs"]
pub mod explorer_ui;
pub mod files;
#[path = "mirror-writes.rs"]
pub mod mirror_writes;
pub mod mirrors;
pub mod preferences;
pub mod presentation;
#[path = "remote-domains/commands.rs"]
pub mod remote_commands;
#[path = "remote-domains/editor.rs"]
pub mod remote_editor;
#[path = "remote-domains/explorer_search.rs"]
pub mod remote_explorer_search;
#[path = "remote-domains/git.rs"]
pub mod remote_git;
#[path = "remote-domains/preview.rs"]
pub mod remote_preview;
#[path = "remote-domains/settings.rs"]
pub mod remote_settings;
#[path = "remote-domains/shell.rs"]
pub mod remote_shell;
#[path = "remote-surfaces.rs"]
pub mod remote_surfaces;
#[path = "remote-domains/terminal_agent.rs"]
pub mod remote_terminal_agent;
#[path = "settings-catalog.rs"]
pub mod settings_catalog;
#[path = "settings-folders.rs"]
pub mod settings_folders;
#[path = "settings-resources.rs"]
pub mod settings_resources;
pub mod shell;
#[path = "snippet-operations.rs"]
pub mod snippet_operations;
#[path = "theme-operations.rs"]
pub mod theme_operations;

#[cfg(target_arch = "wasm32")]
#[path = "browser-shell.rs"]
mod browser_shell;

#[cfg(target_arch = "wasm32")]
pub use browser::{BrowserClient, BrowserError, BrowserEvent};

#[cfg(target_arch = "wasm32")]
pub use browser_shell::BrowserShell;

#[cfg(target_arch = "wasm32")]
#[path = "browser-workbench.rs"]
mod browser_workbench;

#[cfg(target_arch = "wasm32")]
pub use browser_workbench::{BrowserWorkbench, WorkbenchError};

#[cfg(target_arch = "wasm32")]
#[path = "browser-editor.rs"]
mod browser_editor;

#[cfg(target_arch = "wasm32")]
#[path = "font-preview.rs"]
mod font_preview;

#[cfg(target_arch = "wasm32")]
pub use browser_editor::{BrowserEditor, EditorBrowserError};

#[cfg(target_arch = "wasm32")]
#[path = "mirror-runtime.rs"]
mod mirror_runtime;

#[cfg(target_arch = "wasm32")]
#[path = "browser-application.rs"]
mod browser_application;

#[cfg(target_arch = "wasm32")]
pub use browser_application::{ApplicationError, BrowserApplication};

#[cfg(target_arch = "wasm32")]
#[path = "browser-platform.rs"]
pub mod browser_platform;

#[cfg(all(target_arch = "wasm32", feature = "canvas"))]
pub mod canvas;

#[cfg(all(target_arch = "wasm32", feature = "web-entry"))]
#[path = "web-entry.rs"]
mod web_entry;

#[cfg(target_arch = "wasm32")]
#[path = "web-fonts.rs"]
pub mod web_fonts;

#[cfg(test)]
#[path = "remote-preview-tests.rs"]
mod remote_preview_tests;

#[cfg(test)]
#[path = "remote-surfaces-tests.rs"]
mod remote_surfaces_tests;

pub use taide_remote_wire::client::{Delivery, InvokeError, ResponsePayload};

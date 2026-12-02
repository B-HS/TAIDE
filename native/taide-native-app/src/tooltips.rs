pub use taide_native_ui::tooltips::{Appearance, Icon, Line, Provider, Trigger};

#[cfg(test)]
#[path = "preview-tooltip-tests.rs"]
mod preview_tests;

#[cfg(test)]
#[path = "tooltip-controlled-tests.rs"]
mod controlled_tests;

#[cfg(test)]
#[path = "tooltip-key-tests.rs"]
mod key_tests;

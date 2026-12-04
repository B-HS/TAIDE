#[rustfmt::skip]
#[path = "../../../vendor/alacritty-terminal/src/event.rs"]
pub mod event;
#[rustfmt::skip]
#[path = "../../../vendor/alacritty-terminal/src/grid/mod.rs"]
pub mod grid;
#[rustfmt::skip]
#[path = "../../../vendor/alacritty-terminal/src/index.rs"]
pub mod index;
#[rustfmt::skip]
#[path = "../../../vendor/alacritty-terminal/src/selection.rs"]
pub mod selection;
#[rustfmt::skip]
#[path = "../../../vendor/alacritty-terminal/src/sync.rs"]
pub mod sync;
#[rustfmt::skip]
#[path = "../../../vendor/alacritty-terminal/src/term/mod.rs"]
pub mod term;
#[rustfmt::skip]
#[path = "../../../vendor/alacritty-terminal/src/vi_mode.rs"]
pub mod vi_mode;

#[rustfmt::skip]
#[cfg(feature = "native-retained")]
#[path = "../../../vendor/alacritty-terminal/src/retained.rs"]
mod retained;

pub use crate::grid::Grid;
pub use crate::term::Term;
pub use vte;

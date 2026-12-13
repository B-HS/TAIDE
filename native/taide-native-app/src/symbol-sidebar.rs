pub(crate) use taide_native_ui::symbol_sidebar::{View, window_tree};

pub(crate) type Sidebar = taide_native_ui::symbol_sidebar::Sidebar<
    crate::search_panel::Panel,
    crate::search_panel::Request,
>;
pub(crate) type Views = taide_native_ui::symbol_sidebar::Views<
    crate::search_panel::Panel,
    crate::search_panel::Request,
>;

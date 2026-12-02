use std::{cell::RefCell, sync::Arc};

use winit::window::Window;

thread_local! {
    static WINDOW: RefCell<Option<Arc<Window>>> = const { RefCell::new(None) };
}

/// The window of the immediate viewport whose UI pass is running on this thread.
///
/// Only the wgpu backend records it. It is `None` outside an immediate viewport's UI pass and
/// with the glow backend.
pub fn immediate_viewport_window() -> Option<Arc<Window>> {
    WINDOW.with_borrow(Clone::clone)
}

#[cfg(feature = "wgpu_no_default_features")]
pub(crate) fn with_window<R>(window: Arc<Window>, run: impl FnOnce() -> R) -> R {
    let _guard = WindowGuard(WINDOW.replace(Some(window)));
    run()
}

#[cfg(feature = "wgpu_no_default_features")]
struct WindowGuard(Option<Arc<Window>>);

#[cfg(feature = "wgpu_no_default_features")]
impl Drop for WindowGuard {
    fn drop(&mut self) {
        WINDOW.set(self.0.take());
    }
}

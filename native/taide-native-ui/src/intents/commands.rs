use crate::command_registry::PaletteEntry;

#[derive(Debug, Clone)]
pub enum Intent {
    OpenPalette(PaletteEntry),
    OpenKeybindings,
    #[cfg(feature = "native-host")]
    OpenTaskRunner(taide_model::ids::ProjectId),
    #[cfg(feature = "native-host")]
    SyncUpload,
    #[cfg(feature = "native-host")]
    SyncDownload {
        force: bool,
    },
    #[cfg(feature = "native-host")]
    ReloadWindow,
    #[cfg(feature = "native-host")]
    CloseWindow,
    #[cfg(feature = "native-host")]
    ToggleFullScreen,
}

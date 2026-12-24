use std::collections::BTreeMap;
use std::io::Read;
use std::path::Path;
use std::sync::OnceLock;

use taide_infra::persist;
use taide_model::error::{AppError, AppResult};
use taide_model::locale::{LocalePack, LocaleSummary, ResolvedLocale, LOCALE_SCHEMA_VERSION};
use taide_model::paths::AppPaths;

pub const BUILTIN_EN_ID: &str = "en";
pub const BUILTIN_KO_ID: &str = "ko";
pub const BUILTIN_JA_ID: &str = "ja";

const MESSAGE_NAMESPACES: &[(&str, &[&str])] = &[
    (
        "common",
        &[
            "cancel",
            "durationHoursMinutes",
            "durationMinutesSeconds",
            "durationSeconds",
            "confirm",
            "close",
            "save",
            "loading",
            "retry",
            "discardChanges",
            "unsavedChangesTitle",
            "unsavedChangesDescription",
            "openExternalLinkFailed",
            "copyFailed",
        ],
    ),
    (
        "app",
        &[
            "selectProject",
            "noProjectOpen",
            "openProject",
            "openSettingsFile",
            "openFolder",
            "openFolderHint",
            "openFile",
            "openFileHint",
            "openFileOutsideRoot",
            "openProjectFirst",
            "externalEditorTabHint",
            "recentItems",
            "recentProjectRootMissing",
            "recentProjectsUnavailable",
            "reloadWindow",
            "dropToOpen",
            "keyboardShortcutsTitle",
            "welcome",
        ],
    ),
    (
        "explorer",
        &[
            "title",
            "newFile",
            "newFolder",
            "refresh",
            "collapseAll",
            "entryNamePlaceholder",
            "reveal",
            "copyPath",
            "sidebarSwitchLabel",
            "openToTheSide",
            "openWith",
            "openWithEditor",
            "openWithPreview",
            "openInBrowser",
            "revealInFinder",
            "openInTerminal",
            "findInFolder",
            "selectForCompare",
            "compareWithSelected",
            "cut",
            "copy",
            "paste",
            "copyRelativePath",
            "rename",
            "delete",
            "deleteConfirmTitle",
            "deleteConfirmDescription",
            "pasteConflictSuffix",
            "searchScopeLabel",
            "entryNameDuplicate",
            "entryNameInvalidChar",
            "entryNameReserved",
            "projectRootMissing",
            "reopenProject",
        ],
    ),
    (
        "search",
        &[
            "title",
            "placeholder",
            "noResults",
            "matchCount",
            "caseSensitive",
            "wholeWord",
            "searching",
            "noMatches",
            "pressEnterHint",
            "replaceToggle",
            "replacePlaceholder",
            "replaceAll",
            "replaceConfirmTitle",
            "replaceConfirmDescription",
            "selectFile",
            "replaceDone",
            "regex",
            "clearScope",
            "respectGitignore",
            "recentSearches",
            "excludeGlobPlaceholder",
            "failed",
            "truncated",
            "replaceStaleHint",
            "replaceSkipped",
            "replaceSkippedMore",
            "replaceSkipReason.tooLarge",
            "replaceSkipReason.binary",
            "replaceSkipReason.notUtf8",
            "replaceSkipReason.unreadable",
            "replaceSkipReason.writeFailed",
            "liveSearchHint",
        ],
    ),
    ("searchEditor", &["title", "contextLinesLabel", "noResults"]),
    (
        "git",
        &[
            "title",
            "stage",
            "unstage",
            "discard",
            "commit",
            "noChanges",
            "notARepository",
            "noRepositoryLabel",
            "initRepository",
            "initSuccess",
            "initFailed",
            "sync",
            "branchFilterPlaceholder",
            "branchNotFound",
            "branchCreateNamed",
            "branchLocal",
            "branchRemote",
            "branchSwitch",
            "branchSwitched",
            "mergeChanges",
            "stagedChanges",
            "changes",
            "unstageAll",
            "stageAll",
            "openFile",
            "openChanges",
            "unstageChanges",
            "stageChanges",
            "graph",
            "stash",
            "stashPush",
            "discardHunkTitle",
            "discardHunkDescription",
            "stashApply",
            "stashDrop",
            "stashPushed",
            "discardTitle",
            "discardDescription",
            "discardConfirm",
            "stageAllTitle",
            "stageAllDescription",
            "commitMessagePlaceholder",
            "committing",
            "generateCommitMessage",
            "generatingCommitMessage",
            "generateCommitMessageFailed",
            "noChangesForCommitMessage",
            "commitMessageGenerated",
            "commitMessageDiffTruncated",
            "commitMessageFilesSkipped",
            "commitMessageEmptyResponse",
            "timeJustNow",
            "timeDaysAgo",
            "timeHoursAgo",
            "timeMinutesAgo",
            "fileCount",
            "acceptCurrentChange",
            "acceptIncomingChange",
            "acceptBothChanges",
            "conflictResolved",
            "resolveConflictTitle",
            "resolveConflictDescription",
            "compareChanges",
            "changedFiles",
            "fileHistory",
            "noFileHistory",
            "revert",
            "revertSuccess",
            "revertConflict",
            "createTag",
            "deleteTag",
            "tagNamePlaceholder",
            "tagMessagePlaceholder",
            "tagCreated",
            "tagDeleted",
            "checkoutRemoteBranch",
            "toggleBlame",
            "commitMessageUsedUnstaged",
            "commitBlockedByConflicts",
        ],
    ),
    (
        "terminal",
        &[
            "title",
            "processExited",
            "restart",
            "copyImeDebugLog",
            "imeDebugCopied",
            "runSelectedText",
            "openLinkFailed",
            "copy",
            "paste",
            "pasteTooLarge",
            "selectAll",
            "clear",
            "kill",
        ],
    ),
    ("task", &["runTask", "sourceNpm", "sourceMake", "sourceCargo", "noTasksFound"]),
    (
        "editor",
        &[
            "noFileOpen",
            "keepMine",
            "openFailed",
            "cannotOpen",
            "binaryOrTooLarge",
            "readOnlyLargeFile",
            "readOnlyLossyEncoding",
            "readOnlySaveBlocked",
            "changedOnDisk",
            "viewDiskContent",
            "renameUnavailable",
            "diffLoadFailed",
            "toggleMarkdownPreview",
            "markdownPreviewError",
            "toggleMinimap",
            "openExternally",
            "cursorPosition",
            "mirrorRestored",
            "mirrorRestoredConflict",
            "codeActionsOnSaveSkipped",
            "workspaceEditApplyFailed",
            "sourceDeleted",
            "saveDraftAs",
        ],
    ),
    (
        "tab",
        &[
            "close",
            "closeOthers",
            "closeAll",
            "closeToRight",
            "closeSaved",
            "confirmCloseDirtyTitle",
            "confirmCloseDirtyDescription",
            "confirmCloseDirtyDescriptionMany",
            "confirmCloseDirtySave",
            "confirmCloseDirtyDiscard",
            "pin",
            "unpin",
            "split",
            "copyRelativePath",
            "openChanges",
            "closeAriaLabel",
            "unpinAriaLabel",
            "pinnedCloseBlocked",
            "keepOpen",
            "revealInExplorerView",
            "reopenEditorWith",
            "newUntitledFile",
            "newTerminal",
            "saveAsTitle",
            "newTabMenu",
            "moveToNewWindow",
            "moveToMainWindow",
            "moveToWindowNumbered",
            "rename",
            "openWelcome",
            "contentUnavailable",
        ],
    ),
    ("editorArea", &["splitLeft", "splitRight", "splitTop", "splitBottom"]),
    (
        "palette",
        &[
            "commandPlaceholder",
            "filePlaceholder",
            "noResults",
            "commands",
            "files",
            "filesRefreshing",
            "title",
            "symbolPlaceholder",
            "linePlaceholder",
            "workspaceSymbolPlaceholder",
            "symbols",
            "workspaceSymbols",
            "noActiveFile",
            "indentationPlaceholder",
            "codeLensPlaceholder",
            "configuredTabSize",
            "defaultTabSize",
            "currentTabSize",
        ],
    ),
    (
        "settings",
        &[
            "title",
            "appearance",
            "theme",
            "followSystemTheme",
            "language",
            "editorFontSize",
            "terminalFontSize",
            "shell",
            "lspStatus",
            "plugins",
            "loading",
            "lspDescription",
            "themeDark",
            "themeLight",
            "lspInstalled",
            "lspNotInstalled",
            "lspCopyCommand",
            "lspCommandCopied",
            "lspCommandCopyFailed",
            "lspInstall",
            "lspInstalling",
            "lspInstallFailed",
            "lspCancel",
            "lspToolchainMissing",
            "lspSdkMissing",
            "lspExperimental",
            "lspChecksumPending",
            "pluginsManifestHint",
            "pluginsOpenFolder",
            "pluginsReload",
            "pluginsEmpty",
            "pluginEnabled",
            "pluginDisabled",
            "pluginError.parseFailed",
            "pluginError.idMismatch",
            "pluginError.versionMismatch",
            "pluginError.pathEscape",
            "pluginError.grammarMissing",
            "pluginError.grammarInvalid",
            "pluginError.grammarConflict",
            "editorMinimap",
            "showSystemUsage",
            "performance",
            "performanceDescription",
            "performanceFrontend",
            "performanceMemory",
            "performanceNative",
            "performanceRead",
            "performanceReset",
            "languageSelectPlaceholder",
            "localesOpenFolder",
            "fontFamilySelectPlaceholder",
            "agentStatusBadge",
            "agentHooks",
            "agentHooksHint",
            "agentHooksAgentClaude",
            "agentHooksAgentCodex",
            "agentHooksAgentGemini",
            "agentHooksAgentOpencode",
            "agentHooksAgentPi",
            "agentHooksUserLevelDescription",
            "agentHooksUserLevelWarning",
            "agentHooksCliMissing",
            "cliInstallButton",
            "cliUninstallButton",
            "cliInstallSuccess",
            "cliUninstallSuccess",
            "cliInstallFailed",
            "cliUninstallFailed",
            "cliStatusInstalled",
            "cliStatusDangling",
            "cliExternalEditorConnected",
            "ideIntegration",
            "ideIntegrationHint",
            "ideAutoOpenDiff",
            "editorWordWrap",
            "editorLineNumbers",
            "editorTabSize",
            "editorInsertSpaces",
            "editorDetectIndentation",
            "editorDetectIndentationHint",
            "editorRenderWhitespace",
            "editorBracketPairColorization",
            "editorFontLigatures",
            "editorCursorStyle",
            "editorCursorBlinking",
            "editorScrollBeyondLastLine",
            "editorStickyScroll",
            "editorStickyScrollDescription",
            "editorBracketPairGuides",
            "editorBracketPairGuidesDescription",
            "editorRulers",
            "editorRulersHint",
            "editorRulersPlaceholder",
            "editorSmoothScrolling",
            "editorSmoothScrollingDescription",
            "editorCursorSmoothCaretAnimation",
            "editorCursorSmoothCaretAnimationDescription",
            "editorSuggestPreview",
            "editorSuggestPreviewDescription",
            "editorDiffHideUnchangedRegions",
            "editorDiffHideUnchangedRegionsDescription",
            "editorDiffShowMoves",
            "editorDiffShowMovesDescription",
            "organizeImportsOnSave",
            "organizeImportsOnSaveDescription",
            "fixAllOnSave",
            "fixAllOnSaveDescription",
            "trimTrailingWhitespaceOnSave",
            "trimTrailingWhitespaceOnSaveDescription",
            "insertFinalNewlineOnSave",
            "insertFinalNewlineOnSaveDescription",
            "editorConfigEnabled",
            "editorConfigEnabledDescription",
            "editorCodeLens",
            "editorCodeLensDescription",
            "terminalScrollback",
            "terminalScrollbackHint",
            "terminalCursorStyle",
            "terminalCursorBlink",
            "enablePreviewTabs",
            "enablePreviewTabsHint",
            "explorerAutoReveal",
            "explorerAutoRevealDescription",
            "cursorStyleLine",
            "cursorStyleBlock",
            "cursorStyleUnderline",
            "cursorStyleBar",
            "cursorBlinkingBlink",
            "cursorBlinkingSmooth",
            "cursorBlinkingPhase",
            "cursorBlinkingExpand",
            "cursorBlinkingSolid",
            "renderWhitespaceNone",
            "renderWhitespaceBoundary",
            "renderWhitespaceSelection",
            "renderWhitespaceAll",
            "bundledThemesSection",
            "builtinThemesSection",
            "themesOpenFolder",
            "themeImportSuccess",
            "themeImportDuplicate",
            "themeImportThemeParseFailure",
            "themeImportThemeIncomplete",
            "themeImportThemeContrastFailure",
            "aiSectionTitle",
            "aiProviderLabel",
            "aiProviderOllamaCloud",
            "aiProviderCodex",
            "aiProviderAnthropic",
            "aiProviderGemini",
            "aiTokenPlaceholder",
            "aiTokenSave",
            "aiTokenSaved",
            "aiTokenClear",
            "aiTokenClearFailed",
            "aiTokenSaveFailed",
            "aiTokenNotSet",
            "aiModelLabel",
            "aiModelSelectPlaceholder",
            "aiModelLoadFailed",
            "aiAutoTabToggle",
            "aiAutoTabToggleHint",
            "aiAutoTabProviderRequired",
            "aiCodexUnofficialWarning",
            "syncSectionTitle",
            "syncDescription",
            "syncTokenScopeHint",
            "syncTokenPlaceholder",
            "syncConnect",
            "syncConnectFailed",
            "syncGistIdLabel",
            "syncGistIdNone",
            "syncLastSyncedLabel",
            "syncLastSyncedNever",
            "syncUploadNow",
            "syncUploadFailed",
            "syncUploadSuccess",
            "syncDownloadNow",
            "syncDownloadFailed",
            "syncDownloadSuccess",
            "syncDisconnect",
            "syncDisconnectFailed",
            "syncDisconnected",
            "syncRemoteNewerBadge",
            "syncSecretGistWarning",
            "syncConflictTitle",
            "syncConflictDescription",
            "syncConflictKeepLocal",
            "syncConflictPullRemote",
            "interface",
            "toastPosition",
            "resizerThickness",
            "positionTopLeft",
            "positionTopCenter",
            "positionTopRight",
            "positionMiddleLeft",
            "positionMiddleCenter",
            "positionMiddleRight",
            "positionBottomLeft",
            "positionBottomCenter",
            "positionBottomRight",
            "editor",
            "terminal",
            "systemLanguage",
            "editorFontFamily",
            "terminalFontFamily",
            "fontFamilySystemDefault",
            "fontFamilySearchPlaceholder",
            "fontFamilyMonospaceOnly",
            "fontFamilyNoResults",
            "formatOnSave",
            "autoSaveDelayMs",
            "autoSaveDelayHint",
            "keymap",
            "keymapDescription",
            "keymapChange",
            "keymapReset",
            "keymapCapturePrompt",
            "keymapConflictWarning",
            "keymapOpenEditor",
            "keymapEditorTitle",
            "keymapSearchPlaceholder",
            "keymapSearchAriaLabel",
            "keymapSearchByKey",
            "keymapUnassigned",
            "keymapUnbind",
            "keymapResetOne",
            "keymapSourceDefault",
            "keymapSourceUser",
            "keymapConflictBadge",
            "keymapConflictFilter",
            "keymapUnassignedFilter",
            "keymapCommandColumn",
            "keymapKeyColumn",
            "keymapKeyNotBindable",
            "keymapModifierRequired",
            "keymapSourceColumn",
            "keymapNoResults",
            "aiProviderOmlx",
            "aiOmlxBaseUrlLabel",
            "aiOmlxBaseUrlPlaceholder",
            "aiOmlxApiKeyOptional",
            "aiOmlxConnectFailed",
            "editorSemanticHighlighting",
            "editorSemanticHighlightingDescription",
            "editorFormatOnType",
            "editorFormatOnTypeDescription",
            "editorFormatOnPaste",
            "editorFormatOnPasteDescription",
            "emmetEnabled",
            "emmetEnabledDescription",
            "snippetsSectionTitle",
            "snippetsOpenFolder",
            "snippetsManage",
            "keymapChordWaitingBadge",
            "keymapChordCapturePrompt",
            "keymapChordConfirmSingle",
            "keymapInspectorTitle",
            "keymapInspectorEmpty",
            "settingsJsonInvalid",
            "saveFailed",
            "zenFullscreen",
            "zenFullscreenDescription",
            "zenHideStatusBar",
            "zenHideStatusBarDescription",
            "pluginInstallButton",
            "pluginInstallDialogTitle",
            "pluginInstallSuccess",
            "pluginInstallFailed",
            "pluginUninstallButton",
            "pluginUninstallConfirmTitle",
            "pluginUninstallConfirmDescription",
            "pluginUninstallSuccess",
            "pluginUninstallFailed",
            "pluginImportVsixButton",
            "pluginImportVsixDialogTitle",
            "pluginImportVsixThemesSection",
            "pluginImportVsixGrammarsSection",
            "pluginImportVsixNoThemes",
            "pluginImportVsixSuccess",
            "welcomeOnEmptyEditor",
            "welcomeOnEmptyEditorDescription",
            "notifications",
            "notificationsEnabled",
            "notificationsEnabledDescription",
            "notificationsOnlyWhenUnfocused",
            "notificationsOnlyWhenUnfocusedDescription",
            "notificationsAgentCompleted",
            "notificationsAgentAwaitingInput",
            "notificationsAgentAwaitingInputDescription",
            "notificationsTaskCompleted",
            "notificationsGitRemote",
            "notificationsSearchReplace",
            "notificationsLspInstall",
            "notificationsError",
            "notificationsOpenSystemSettings",
            "notificationsSendTest",
            "notificationsDevHint",
            "searchOnType",
            "searchOnTypeDescription",
            "searchOnTypeDebounceMs",
            "searchOnTypeDebounceMsDescription",
        ],
    ),
    (
        "notification",
        &[
            "enableHint",
            "agentCompleted",
            "agentAwaitingInputBody",
            "agentPermissionBody",
            "agentQuestionBody",
            "agentFinishedBody",
            "exitCode",
            "taskCompletedSucceeded",
            "taskCompletedFailed",
            "gitPushSucceeded",
            "gitPushFailed",
            "gitPullSucceeded",
            "gitPullFailed",
            "searchReplaceDone",
            "lspInstallSucceeded",
            "lspInstallFailed",
        ],
    ),
    ("theme", &["loadFailed"]),
    (
        "themeEditor",
        &[
            "backToSettings",
            "createNew",
            "duplicateTheme",
            "editTheme",
            "deleteTheme",
            "deleteConfirmTitle",
            "deleteConfirmDescription",
            "customThemes",
            "noCustomThemes",
            "themeNamePlaceholder",
            "duplicateNameTemplate",
            "save",
            "searchTokensPlaceholder",
            "searchTokensAriaLabel",
            "changedCount",
            "resetToken",
            "invalidColor",
            "colorValuePlaceholder",
            "transparentLabel",
            "pickColor",
            "saturationValueSliderLabel",
            "saturationValueValueText",
            "hueSliderLabel",
            "boldAbbreviation",
            "italicAbbreviation",
            "boldToggle",
            "italicToggle",
            "previewTitle",
            "previewEditorTab",
            "previewTerminalTab",
            "previewTerminalPrompt",
            "previewTerminalCommand",
            "previewCommentText",
            "syntaxSectionTitle",
            "terminalSectionTitle",
            "previewSyntaxTitle",
            "previewAnsiTitle",
            "livePreviewHint",
            "ns.app",
            "ns.appSidebar",
            "ns.tabBar",
            "ns.explorer",
            "ns.panel",
            "ns.editor",
            "ns.editorGutter",
            "ns.editorBlame",
            "ns.diff",
            "ns.terminal",
            "ns.git",
            "ns.graph",
            "ns.statusIndicator",
            "ns.menu",
            "ns.popover",
            "ns.tooltip",
            "ns.modal",
            "ns.scrollbar",
            "ns.input",
            "ns.button",
            "ns.list",
        ],
    ),
    (
        "snippetEditor",
        &[
            "backToSettings",
            "fileListTitle",
            "noFiles",
            "newFileButton",
            "newFileDialogTitle",
            "newFileLanguagePlaceholder",
            "newFileGlobalOption",
            "newFileGlobalNamePlaceholder",
            "deleteFileButton",
            "deleteFileConfirmTitle",
            "deleteFileConfirmDescription",
            "snippetListTitle",
            "noSnippets",
            "addSnippetButton",
            "nameLabel",
            "namePlaceholder",
            "prefixLabel",
            "prefixPlaceholder",
            "prefixHint",
            "bodyLabel",
            "bodyPlaceholder",
            "bodyHint",
            "descriptionLabel",
            "descriptionPlaceholder",
            "scopeLabel",
            "scopePlaceholder",
            "scopeHint",
            "save",
            "saveSuccess",
            "saveFailed",
            "deleteSnippetButton",
            "deleteConfirmTitle",
            "deleteConfirmDescription",
            "parseError",
            "invalidFileName",
            "duplicateNameError",
            "incompleteEntryError",
        ],
    ),
    (
        "project",
        &[
            "close",
            "openInFileManager",
            "copyPath",
            "displayColor",
            "displayDialogTitle",
            "displayIconSearch",
            "displayLabelField",
            "displayLabelHint",
            "displayMenu",
            "displayModeDefault",
            "displayModeIcon",
            "displayModeLabel",
            "displayPreview",
            "displayReset",
            "clearRecentKeptDrafts",
        ],
    ),
    (
        "projectGroup",
        &[
            "addTo",
            "color",
            "create",
            "createTitle",
            "delete",
            "deleteConfirmDescription",
            "deleteConfirmTitle",
            "edit",
            "editTitle",
            "nameField",
            "newGroup",
            "open",
            "openResult",
            "removeFrom",
            "ungrouped",
        ],
    ),
    (
        "sidebar",
        &[
            "projectsAriaLabel",
            "settingsAriaLabel",
            "addProjectMenu",
            "openByPath",
            "openByPathTitle",
            "openByPathPlaceholder",
            "openViaFinder",
        ],
    ),
    ("shellSlot", &["close", "openToTheRight", "openBelow", "openToTheLeft", "openAbove"]),
    (
        "window",
        &[
            "titleSeparator",
            "editorFontSize",
            "terminalFontSize",
            "decreaseFontSize",
            "increaseFontSize",
            "resetFontSize",
            "lspStatus",
            "systemUsage",
            "systemUsageHint",
            "systemUsageDetailTitle",
            "systemUsageKindApp",
            "systemUsageKindTerminal",
            "systemUsageKindLsp",
            "systemUsageKindAgent",
            "systemUsageKindOther",
            "systemUsageProcessColumn",
            "systemUsageCpuColumn",
            "systemUsageMemoryColumn",
            "systemUsageEmpty",
        ],
    ),
    ("menu", &["file", "openRecent", "noRecentProjects", "clearRecent"]),
    (
        "keymap",
        &[
            "quickOpen",
            "closeTab",
            "toggleSidebar",
            "toggleZenMode",
            "find",
            "search",
            "searchReplace",
            "explorer",
            "split",
            "tabCycleNext",
            "tabCyclePrev",
            "editorPrevious",
            "editorNext",
            "focusGroupLeft",
            "focusGroupRight",
            "focusGroupUp",
            "focusGroupDown",
            "moveTabToGroupLeft",
            "moveTabToGroupRight",
            "closeAllTabs",
            "focusGroup1",
            "focusGroup2",
            "focusGroup3",
            "focusGroup4",
            "focusGroup5",
            "focusGroup6",
            "focusGroup7",
            "focusGroup8",
            "focusGroup9",
            "reopenClosedTab",
            "save",
            "toggleTerminal",
            "newTerminal",
            "terminalJumpToPreviousCommand",
            "terminalJumpToNextCommand",
            "commandPalette",
            "fontSizeUp",
            "fontSizeDown",
            "toggleWordWrap",
            "togglePanel",
            "saveAll",
            "closeWindow",
            "toggleFullScreen",
            "togglePinTab",
            "navigateBack",
            "navigateForward",
            "category.app",
            "category.view",
            "category.editor",
            "category.tab",
            "category.terminal",
            "category.search",
            "category.file",
            "category.sync",
            "category.window",
            "category.editorSuggest",
            "category.editorNavigation",
            "category.editorSelection",
            "category.editorLines",
            "category.editorFolding",
            "category.editorFormat",
            "category.editorRefactor",
            "category.editorDisplay",
            "category.shellCommand",
            "category.git",
            "cliInstall",
            "cliUninstall",
            "cliConnectExternalEditor",
            "monaco.editor.action.triggerSuggest",
            "monaco.editor.action.triggerParameterHints",
            "monaco.editor.action.showHover",
            "monaco.editor.action.revealDefinition",
            "monaco.editor.action.peekDefinition",
            "monaco.editor.action.goToReferences",
            "monaco.editor.action.quickOutline",
            "monaco.editor.action.gotoLine",
            "monaco.editor.action.marker.next",
            "monaco.editor.action.marker.prev",
            "monaco.editor.action.marker.nextInFiles",
            "monaco.editor.action.marker.prevInFiles",
            "monaco.editor.action.rename",
            "monaco.editor.action.quickFix",
            "monaco.editor.action.refactor",
            "monaco.editor.action.formatDocument",
            "monaco.editor.action.formatSelection",
            "monaco.editor.action.organizeImports",
            "monaco.editor.action.smartSelect.expand",
            "monaco.editor.action.smartSelect.shrink",
            "monaco.editor.action.insertCursorAbove",
            "monaco.editor.action.insertCursorBelow",
            "monaco.editor.action.insertCursorAtEndOfEachLineSelected",
            "monaco.editor.action.addSelectionToNextFindMatch",
            "monaco.editor.action.selectHighlights",
            "monaco.editor.action.duplicateSelection",
            "monaco.editor.action.copyLinesUpAction",
            "monaco.editor.action.copyLinesDownAction",
            "monaco.editor.action.moveLinesUpAction",
            "monaco.editor.action.moveLinesDownAction",
            "monaco.editor.action.deleteLines",
            "monaco.editor.action.joinLines",
            "monaco.editor.action.indentLines",
            "monaco.editor.action.outdentLines",
            "monaco.editor.action.commentLine",
            "monaco.editor.action.blockComment",
            "monaco.editor.action.transformToUppercase",
            "monaco.editor.action.transformToLowercase",
            "monaco.editor.fold",
            "monaco.editor.unfold",
            "monaco.editor.foldAll",
            "monaco.editor.unfoldAll",
            "chordPending",
            "chordNoMatch",
        ],
    ),
    (
        "preview",
        &[
            "notSupported",
            "openExternally",
            "pdf.loadFailed",
            "pdf.previousPage",
            "pdf.nextPage",
            "pdf.pageIndicator",
            "pdf.zoomIn",
            "pdf.zoomOut",
            "spreadsheet.loadFailed",
            "spreadsheet.noSheets",
            "spreadsheet.emptySheet",
            "spreadsheet.truncatedNotice",
            "hwp.loadFailed",
            "hwp.noPages",
            "hwp.previousPage",
            "hwp.nextPage",
            "hwp.pageIndicator",
            "presentation.loadFailed",
            "presentation.layoutDisclaimer",
            "presentation.slideLabel",
            "presentation.noText",
        ],
    ),
    (
        "problems",
        &[
            "title",
            "empty",
            "emptyFiltered",
            "filterAriaLabel",
            "toggleAriaLabel",
            "severity.error",
            "severity.warning",
            "severity.info",
            "severity.hint",
        ],
    ),
    ("outline", &["title", "empty", "noActiveFile"]),
    ("breadcrumbs", &["title", "noActiveFile", "dropdownAriaLabel"]),
    (
        "agent",
        &[
            "status.idle",
            "status.working",
            "status.awaitingInput",
            "status.unknown",
            "blocked.permission",
            "blocked.question",
            "blocked.dialog",
            "sessionTooltip",
            "hooksInstall",
            "hooksUninstall",
            "hooksInstalled",
            "hooksConsentTitle",
            "hooksConsentDescription",
            "hooksFileInvalid",
        ],
    ),
    (
        "ide",
        &[
            "title",
            "connected",
            "disconnected",
            "starting",
            "acceptChanges",
            "rejectChanges",
            "diffAccepted",
            "diffRejected",
        ],
    ),
    (
        "ai",
        &[
            "inlineEditLabel",
            "inlineEditPlaceholder",
            "inlineEditGenerating",
            "inlineEditAccept",
            "inlineEditReject",
            "inlineEditFailed",
            "inlineEditEmptyResponse",
            "inlineEditCancelled",
            "inlineEditPaletteLabel",
        ],
    ),
    (
        "remote",
        &[
            "title",
            "description",
            "enableToggle",
            "enableToggleHint",
            "statusRunning",
            "statusStopped",
            "clientCountLabel",
            "issueLink",
            "linkCopied",
            "revokeSessions",
            "sessionsRevoked",
            "startFailed",
            "securityWarning",
            "passwordLabel",
            "passwordPlaceholder",
            "passwordSet",
            "passwordClear",
            "passwordConfigured",
            "passwordNotConfigured",
            "passwordHint",
            "passwordTooShort",
            "passwordOnlyToggle",
            "passwordOnlyToggleDescription",
            "passwordSessionsRevoked",
            "passwordSaveFailed",
            "loginTitle",
            "loginPasswordLabel",
            "loginSubmit",
            "loginFailed",
            "loginLocked",
            "loginLinkExpired",
            "loginInsecureNotice",
            "allowedHostsLabel",
            "allowedHostsDescription",
            "allowedHostsPlaceholder",
            "allowedHostsAdd",
            "allowedHostsRemove",
            "allowedHostsInvalid",
            "allowedHostsSaveFailed",
        ],
    ),
    ("zen", &["hint", "hintExit"]),
    ("prompts", &["autoTabTitle", "inlineEditTitle", "commitMessageTitle", "editEntry"]),
    (
        "error",
        &[
            "ai.endpointNotFound",
            "ai.networkFailed",
            "ai.providerUnavailable",
            "ai.rateLimited",
            "ai.requestFailed",
            "ai.timeout",
            "ai.unauthorized",
            "app.promptTemplateInvalidJson",
            "archive.entryReadFailed",
            "archive.extractSizeLimitExceeded",
            "archive.gzExtractFailed",
            "archive.openFailed",
            "archive.tarGzExtractFailed",
            "archive.tarXzExtractFailed",
            "archive.tooManyEntries",
            "archive.unzipFailed",
            "archive.zipOpenFailed",
            "file.copyIntoSelf",
            "file.destinationExists",
            "file.mtimeConvertFailed",
            "file.mtimeReadFailed",
            "file.notAFile",
            "file.notFound",
            "file.previewTooLarge",
            "file.trashFailed",
            "git.alreadyExists",
            "git.authFailed",
            "git.bareUnsupported",
            "git.blobTooLarge",
            "git.branchNotMerged",
            "git.branchTargetUnresolvable",
            "git.cannotDeleteCheckedOutBranch",
            "git.checkoutConflict",
            "git.commandFailed",
            "git.commandTimedOut",
            "git.conflict",
            "git.conflictInfoNotFound",
            "git.headUnresolvable",
            "git.hunkNotFound",
            "git.hunkRangeOutOfFile",
            "git.indexNotClean",
            "git.locked",
            "git.network",
            "git.noChanges",
            "git.noNewlineAtEofLineStageUnsupported",
            "git.objectNotFound",
            "git.operationFailed",
            "git.pathOutsideRepository",
            "git.rangeHasNoChangedLines",
            "git.rangeHunkNotFound",
            "git.rangeSpansMultipleHunks",
            "git.remoteBranchNotFound",
            "git.remoteRefMalformed",
            "git.repositoryNotFound",
            "git.repositoryOpenFailed",
            "git.spawnFailed",
            "git.stashApplyConflict",
            "git.unbornBranch",
            "git.uncommittedChanges",
            "ide.serverPortUnavailable",
            "layout.paneNotFound",
            "lsp.checksumMismatch",
            "lsp.checksumUnpublished",
            "lsp.downloadHttpStatus",
            "lsp.downloadInfoMissing",
            "lsp.downloadRequestFailed",
            "lsp.downloadStreamFailed",
            "lsp.extractTaskFailed",
            "lsp.installAlreadyRunning",
            "lsp.installCancelled",
            "lsp.platformUnsupported",
            "lsp.sdkDetectOnly",
            "lsp.serverSpawnFailed",
            "lsp.stdinUnavailable",
            "lsp.stdoutUnavailable",
            "lsp.toolchainInfoMissing",
            "lsp.toolchainNotFound",
            "lsp.toolchainRunFailed",
            "lsp.unresolvedArgTemplate",
            "notification.settingsUnsupported",
            "path.invalid",
            "path.invalidIdentifier",
            "path.outsideOpenProjects",
            "path.outsideProjectRoot",
            "plugin.alreadyInstalled",
            "plugin.manifestNotFound",
            "plugin.manifestParseFailed",
            "plugin.manifestVersionUnsupported",
            "plugin.pathOutsideRoot",
            "plugin.reloadAfterInstallFailed",
            "project.displayInvalid",
            "project.pathNotDirectory",
            "project.pathNotFound",
            "projectGroup.invalid",
            "projectGroup.memberUnknown",
            "remote.channelArgRequired",
            "remote.deniedCredentialStoreTampering",
            "remote.deniedDesktopCliInterception",
            "remote.deniedDesktopExitControl",
            "remote.deniedDesktopProcessDiagnostics",
            "remote.deniedInstallOrProcessExecution",
            "remote.deniedLocalFilesystemEscape",
            "remote.deniedLocalProjectHistoryExposure",
            "remote.deniedSelfAccessExpansion",
            "remote.deniedSharedSingletonStateRace",
            "remote.deniedUnclassified",
            "remote.deniedUnreachableDesktopWindow",
            "remote.disconnected",
            "remote.passwordTooShort",
            "remote.serverNotRunning",
            "search.invalidRegex",
            "secret.accessFailed",
            "secret.deleteFailed",
            "secret.readFailed",
            "secret.storeFailed",
            "settings.jsonInvalid",
            "settings.schemaInvalid",
            "shellSlot.projectAlreadyInSlot",
            "system.urlHasControlChars",
            "system.urlHasUserInfo",
            "system.urlSchemeNotAllowed",
            "vsix.entryNotFound",
            "vsix.entryNotUtf8",
            "vsix.entryPathEscape",
            "vsix.entryReadFailed",
            "vsix.entryTooLarge",
            "vsix.nameMissing",
            "vsix.noImportableLanguages",
            "vsix.noLanguageContributions",
            "vsix.openFailed",
            "vsix.packageJsonParseFailed",
            "vsix.publisherMissing",
            "vsix.reloadAfterImportFailed",
            "vsix.themeExtractLimitExceeded",
            "vsix.unzipFailed",
            "watcher.emptyRoot",
            "watcher.registerFailed",
            "watcher.startFailed",
            "window.auxiliaryOpenFailed",
            "window.fullscreenToggleFailed",
        ],
    ),
    (
        "errorBoundary",
        &[
            "app",
            "description",
            "editorArea",
            "sidebar",
            "sidebarPanel",
            "statusBar",
            "welcome",
        ],
    ),
];

pub fn required_message_keys() -> Vec<String> {
    MESSAGE_NAMESPACES
        .iter()
        .flat_map(|(namespace, keys)| keys.iter().map(move |key| format!("{namespace}.{key}")))
        .collect()
}

/// Panics when a bundled catalog fails to parse. The JSON is fixed at compile time by
/// `include_str!`, so a parse failure is a programmer error, and the `builtin_*` signatures are
/// infallible — an empty-map fallback would silently break the required-key contract enforced by
/// [`MESSAGE_NAMESPACES`]. This is a deliberate departure from both bundled-data precedents:
/// theme's `.ok()` skip (a missing optional theme degrades gracefully) and the lsp manifest's
/// empty-list fallback (a degraded feature, not a broken contract). The panic is fixed by a
/// `should_panic` test, and [`warm_builtin_catalogs`] moves its first contact to boot.
fn parse_builtin_messages(locale_id: &str, source: &str) -> BTreeMap<String, String> {
    serde_json::from_str(source).unwrap_or_else(|error| panic!("bundled locale catalog '{locale_id}' is not valid JSON: {error}"))
}

fn en_messages() -> &'static BTreeMap<String, String> {
    static MESSAGES: OnceLock<BTreeMap<String, String>> = OnceLock::new();
    MESSAGES.get_or_init(|| parse_builtin_messages(BUILTIN_EN_ID, include_str!("../resources/locales/en.json")))
}

fn ko_messages() -> &'static BTreeMap<String, String> {
    static MESSAGES: OnceLock<BTreeMap<String, String>> = OnceLock::new();
    MESSAGES.get_or_init(|| parse_builtin_messages(BUILTIN_KO_ID, include_str!("../resources/locales/ko.json")))
}

fn ja_messages() -> &'static BTreeMap<String, String> {
    static MESSAGES: OnceLock<BTreeMap<String, String>> = OnceLock::new();
    MESSAGES.get_or_init(|| parse_builtin_messages(BUILTIN_JA_ID, include_str!("../resources/locales/ja.json")))
}

/// Eagerly parses all three bundled catalogs during boot, before any window is created.
/// `parse_builtin_messages` deliberately panics on a corrupt bundled catalog, but left lazy that
/// panic would first fire inside an async Tauri command, where it kills only the spawned task: the
/// invoke promise never settles, and the main window — revealed only after the locale query
/// settles — stays invisible forever with no diagnostic. Calling this from `setup` turns the same
/// programmer error into the loud boot-time process crash the contract intended.
pub fn warm_builtin_catalogs() {
    en_messages();
    ko_messages();
    ja_messages();
}

pub fn builtin_en() -> LocalePack {
    LocalePack {
        version: LOCALE_SCHEMA_VERSION,
        id: BUILTIN_EN_ID.to_string(),
        name: "English".to_string(),
        extends: None,
        messages: en_messages().clone(),
    }
}

pub fn builtin_ko() -> LocalePack {
    LocalePack {
        version: LOCALE_SCHEMA_VERSION,
        id: BUILTIN_KO_ID.to_string(),
        name: "한국어".to_string(),
        extends: None,
        messages: ko_messages().clone(),
    }
}

pub fn builtin_ja() -> LocalePack {
    LocalePack {
        version: LOCALE_SCHEMA_VERSION,
        id: BUILTIN_JA_ID.to_string(),
        name: "日本語".to_string(),
        extends: None,
        messages: ja_messages().clone(),
    }
}

/// One message out of a bundled catalog, for the rare consumer that has to render UI text from
/// Rust instead of handing the frontend a key: the native app menu (`domain::window::menu`), which
/// the OS draws outside every webview. Builtin catalogs only — a user-installed locale pack lives
/// on disk and would put a file read on the menu-rebuild path — and `None` when `locale_id` names
/// no builtin or that catalog has no such key, so the caller owns its own fallback text. Keeps the
/// catalog JSON readable from exactly one module (this one), the same containment
/// [`load_locale`] gives every other consumer.
pub fn lookup_builtin_message(locale_id: &str, key: &str) -> Option<String> {
    let messages = match locale_id {
        BUILTIN_EN_ID => en_messages(),
        BUILTIN_KO_ID => ko_messages(),
        BUILTIN_JA_ID => ja_messages(),
        _ => return None,
    };
    messages.get(key).cloned()
}

/// Which bundled catalog Rust-side UI text should read, given the raw `Settings::language` value.
///
/// Unlike [`resolve_language`] there is no `system_language` argument to consult: the OS's own
/// locale reaches this app only as the frontend's `navigator.language`, handed in per call to
/// `locale_get_current`, and nothing in the Rust process observes it. So `"system"` — the default
/// — and any non-builtin id both resolve to English here, while an explicitly chosen `ko`/`ja`
/// resolves to that catalog. See `docs/features/window-chrome.md` for the menu-label consequence.
pub fn builtin_locale_for_language(language: &str) -> &'static str {
    match language {
        BUILTIN_KO_ID => BUILTIN_KO_ID,
        BUILTIN_JA_ID => BUILTIN_JA_ID,
        _ => BUILTIN_EN_ID,
    }
}

pub fn builtin_by_id(locale_id: &str) -> Option<LocalePack> {
    match locale_id {
        BUILTIN_EN_ID => Some(builtin_en()),
        BUILTIN_KO_ID => Some(builtin_ko()),
        BUILTIN_JA_ID => Some(builtin_ja()),
        _ => None,
    }
}

fn summarize(pack: &LocalePack, builtin: bool) -> LocaleSummary {
    LocaleSummary {
        id: pack.id.clone(),
        name: pack.name.clone(),
        builtin,
    }
}

fn resolve_pack(pack: &LocalePack, base: Option<&LocalePack>, mut warnings: Vec<String>) -> ResolvedLocale {
    let mut messages = pack.messages.clone();

    if let Some(base_pack) = base {
        for (key, value) in &base_pack.messages {
            messages.entry(key.clone()).or_insert_with(|| {
                warnings.push(format!("messages.{key} filled from base locale '{}'", base_pack.id));
                value.clone()
            });
        }
    }

    ResolvedLocale {
        id: pack.id.clone(),
        name: pack.name.clone(),
        messages,
        warnings,
    }
}

fn is_valid_locale_id(locale_id: &str) -> bool {
    !locale_id.trim().is_empty() && !locale_id.contains(['/', '\\', '.', ':', '\0'])
}

fn is_regular_locale_file(path: &Path) -> bool {
    std::fs::symlink_metadata(path).is_ok_and(|metadata| metadata.file_type().is_file())
}

fn read_locale_file(path: &Path) -> AppResult<Option<LocalePack>> {
    let metadata = match std::fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error.into()),
    };
    if !metadata.file_type().is_file() {
        return Ok(None);
    }
    #[cfg(unix)]
    let opened = {
        use std::os::unix::fs::OpenOptionsExt;

        std::fs::OpenOptions::new()
            .read(true)
            .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
            .open(path)
    };
    #[cfg(not(unix))]
    let opened = std::fs::File::open(path);
    let mut file = match opened {
        Ok(file) => file,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        #[cfg(unix)]
        Err(error) if error.raw_os_error() == Some(libc::ELOOP) => return Ok(None),
        Err(error) => return Err(error.into()),
    };
    if !file.metadata()?.is_file() {
        return Ok(None);
    }
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)?;
    Ok(Some(serde_json::from_slice(&bytes)?))
}

pub fn list_locales(paths: &AppPaths) -> Vec<LocaleSummary> {
    let mut list = vec![
        summarize(&builtin_en(), true),
        summarize(&builtin_ko(), true),
        summarize(&builtin_ja(), true),
    ];

    let Ok(entries) = std::fs::read_dir(paths.locales_dir()) else {
        return list;
    };

    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|ext| ext.to_str()) != Some("json") {
            continue;
        }
        if let Ok(Some(pack)) = read_locale_file(&path) {
            if !is_valid_locale_id(&pack.id) {
                continue;
            }
            match list.iter_mut().find(|summary| summary.id == pack.id) {
                Some(existing) => *existing = summarize(&pack, false),
                None => list.push(summarize(&pack, false)),
            }
        }
    }

    list
}

pub fn load_locale(paths: &AppPaths, locale_id: &str) -> AppResult<ResolvedLocale> {
    if !is_valid_locale_id(locale_id) {
        return Err(AppError::InvalidArgument(format!("invalid locale id: {locale_id}")));
    }
    if let Some(builtin) = builtin_by_id(locale_id) {
        return Ok(resolve_pack(&builtin, None, Vec::new()));
    }

    let path = paths.locales_dir().join(format!("{locale_id}.json"));
    let pack = read_locale_file(&path)?.ok_or_else(|| AppError::NotFound(format!("locale not found: {locale_id}")))?;

    let mut warnings = Vec::new();
    let base = match pack.extends.as_deref() {
        Some(extends_id) => builtin_by_id(extends_id).unwrap_or_else(|| {
            warnings.push(format!(
                "unresolved locale extends '{extends_id}', falling back to '{BUILTIN_EN_ID}'"
            ));
            builtin_en()
        }),
        None => builtin_en(),
    };

    Ok(resolve_pack(&pack, Some(&base), warnings))
}

pub fn locale_exists(paths: &AppPaths, locale_id: &str) -> bool {
    is_valid_locale_id(locale_id)
        && (builtin_by_id(locale_id).is_some() || is_regular_locale_file(&paths.locales_dir().join(format!("{locale_id}.json"))))
}

pub fn save_locale(paths: &AppPaths, pack: &LocalePack) -> AppResult<LocaleSummary> {
    if pack.id.trim().is_empty() {
        return Err(AppError::InvalidArgument("locale id must not be empty".to_string()));
    }
    if !is_valid_locale_id(&pack.id) {
        return Err(AppError::InvalidArgument(format!("invalid locale id: {}", pack.id)));
    }
    if builtin_by_id(&pack.id).is_some() {
        return Err(AppError::InvalidArgument(format!("cannot overwrite builtin locale: {}", pack.id)));
    }

    std::fs::create_dir_all(paths.locales_dir())?;
    persist::write_json(&paths.locales_dir().join(format!("{}.json", pack.id)), pack)?;
    Ok(summarize(pack, false))
}

pub fn resolve_language(paths: &AppPaths, language: &str, system_language: &str) -> String {
    if language != "system" {
        if locale_exists(paths, language) {
            return language.to_string();
        }
        return BUILTIN_EN_ID.to_string();
    }

    let lower = system_language.to_lowercase();
    let prefix = lower.get(0..2).unwrap_or("");

    match prefix {
        "ko" => BUILTIN_KO_ID.to_string(),
        "ja" => BUILTIN_JA_ID.to_string(),
        _ => BUILTIN_EN_ID.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_data_dir(name: &str) -> std::path::PathBuf {
        std::env::temp_dir().join(format!("taide-locale-{name}-{}", uuid::Uuid::new_v4()))
    }

    #[test]
    fn 내장_3종_로케일은_같은_키_집합을_가진다() {
        let en_keys: std::collections::BTreeSet<_> = builtin_en().messages.keys().cloned().collect();
        let ko_keys: std::collections::BTreeSet<_> = builtin_ko().messages.keys().cloned().collect();
        let ja_keys: std::collections::BTreeSet<_> = builtin_ja().messages.keys().cloned().collect();

        assert_eq!(en_keys, ko_keys);
        assert_eq!(en_keys, ja_keys);

        for key in required_message_keys() {
            assert!(en_keys.contains(&key), "missing message key: {key}");
        }
    }

    #[test]
    fn en_메시지의_모든_키는_required_message_keys에_포함된다() {
        let en_keys: std::collections::BTreeSet<_> = builtin_en().messages.keys().cloned().collect();
        let required_keys: std::collections::BTreeSet<_> = required_message_keys().into_iter().collect();

        for key in &en_keys {
            assert!(required_keys.contains(key), "MESSAGE_NAMESPACES에 등록되지 않은 키: {key}");
        }
    }

    #[test]
    fn 내장_카탈로그는_한_번만_파싱되어_캐시된다() {
        assert!(std::ptr::eq(en_messages(), en_messages()));
        assert!(std::ptr::eq(ko_messages(), ko_messages()));
        assert!(std::ptr::eq(ja_messages(), ja_messages()));
    }

    #[test]
    fn 내장_카탈로그_대표_값이_언어별로_정확하다() {
        assert_eq!(builtin_en().messages.get("common.cancel").map(String::as_str), Some("Cancel"));
        assert_eq!(builtin_ko().messages.get("common.cancel").map(String::as_str), Some("취소"));
        assert_eq!(builtin_ja().messages.get("common.cancel").map(String::as_str), Some("キャンセル"));
        assert_eq!(
            builtin_en().messages.get("explorer.deleteConfirmTitle").map(String::as_str),
            Some("Delete {{name}}?")
        );
        assert_eq!(
            builtin_en().messages.get("snippetEditor.invalidFileName").map(String::as_str),
            Some("This file name isn't valid — avoid /, \\, .., and :")
        );
        assert_eq!(
            builtin_ko().messages.get("snippetEditor.invalidFileName").map(String::as_str),
            Some("올바른 파일 이름이 아닙니다 — /, \\, .., : 는 사용할 수 없습니다")
        );
        assert_eq!(
            builtin_ja()
                .messages
                .get("settings.pluginUninstallConfirmTitle")
                .map(String::as_str),
            Some("{{name}} をアンインストールしますか？")
        );
    }

    #[test]
    #[should_panic(expected = "is not valid JSON")]
    fn 손상된_내장_카탈로그는_패닉한다() {
        parse_builtin_messages(BUILTIN_EN_ID, "{");
    }

    #[test]
    fn 내장_카탈로그_원문에_중복_키가_없다() {
        const CATALOG_ENTRY_LINE_PREFIX: &str = "    \"";
        for (locale_id, source, parsed_len) in [
            (BUILTIN_EN_ID, include_str!("../resources/locales/en.json"), en_messages().len()),
            (BUILTIN_KO_ID, include_str!("../resources/locales/ko.json"), ko_messages().len()),
            (BUILTIN_JA_ID, include_str!("../resources/locales/ja.json"), ja_messages().len()),
        ] {
            let raw_entry_count = source.lines().filter(|line| line.starts_with(CATALOG_ENTRY_LINE_PREFIX)).count();
            assert_eq!(
                raw_entry_count, parsed_len,
                "bundled catalog '{locale_id}' raw entry count differs from parsed map size — a duplicate key was silently collapsed by serde (or the prettier one-entry-per-line format changed)"
            );
        }
    }

    #[test]
    fn extends_병합이_누락_키를_base로_채운다() {
        let data_dir = temp_data_dir("extends-merge");
        let paths = AppPaths::new(data_dir);
        std::fs::create_dir_all(paths.locales_dir()).expect("create locales dir");

        let mut messages = BTreeMap::new();
        messages.insert("common.cancel".to_string(), "그만".to_string());
        let custom = LocalePack {
            version: LOCALE_SCHEMA_VERSION,
            id: "custom-ko".to_string(),
            name: "Custom Korean".to_string(),
            extends: Some(BUILTIN_KO_ID.to_string()),
            messages,
        };
        persist::write_json(&paths.locales_dir().join("custom-ko.json"), &custom).expect("write custom locale");

        let resolved = load_locale(&paths, "custom-ko").expect("load custom locale");

        assert_eq!(resolved.messages.get("common.cancel"), Some(&"그만".to_string()));
        assert_eq!(resolved.messages.get("common.save"), builtin_ko().messages.get("common.save"));
        assert!(!resolved.warnings.is_empty());
        for key in required_message_keys() {
            assert!(resolved.messages.contains_key(&key));
        }

        std::fs::remove_dir_all(paths.locales_dir()).ok();
    }

    #[test]
    fn 해석_불가_extends는_경고를_남기고_en으로_폴백한다() {
        let data_dir = temp_data_dir("extends-unresolved");
        let paths = AppPaths::new(data_dir);
        std::fs::create_dir_all(paths.locales_dir()).expect("create locales dir");

        let custom = LocalePack {
            version: LOCALE_SCHEMA_VERSION,
            id: "custom-broken".to_string(),
            name: "Broken".to_string(),
            extends: Some("does-not-exist".to_string()),
            messages: BTreeMap::new(),
        };
        persist::write_json(&paths.locales_dir().join("custom-broken.json"), &custom).expect("write broken locale");

        let resolved = load_locale(&paths, "custom-broken").expect("load broken locale");

        assert_eq!(resolved.messages.get("common.cancel"), builtin_en().messages.get("common.cancel"));
        assert!(resolved
            .warnings
            .iter()
            .any(|warning| warning.contains("unresolved locale extends")));

        std::fs::remove_dir_all(paths.locales_dir()).ok();
    }

    #[test]
    fn 없는_로케일_아이디는_notfound를_반환한다() {
        let paths = AppPaths::new(temp_data_dir("missing"));
        let result = load_locale(&paths, "does-not-exist");
        assert!(matches!(result, Err(AppError::NotFound(_))));
    }

    #[test]
    fn 경로로_해석될_수_있는_로케일_아이디는_조회와_선택을_거부한다() {
        let paths = AppPaths::new(temp_data_dir("invalid-id"));
        std::fs::create_dir_all(paths.locales_dir()).expect("create locales dir");
        let mut outside = builtin_en();
        outside.id = "outside".to_string();
        persist::write_json(&paths.data_dir.join("outside.json"), &outside).expect("write outside pack");
        outside.id = "../outside".to_string();
        persist::write_json(&paths.locales_dir().join("invalid.json"), &outside).expect("write invalid pack");

        for locale_id in ["../outside", "nested/name", "nested\\name", "name.with.dot", "name:stream", "", " "] {
            assert!(
                matches!(load_locale(&paths, locale_id), Err(AppError::InvalidArgument(_))),
                "{locale_id:?}"
            );
            assert!(!locale_exists(&paths, locale_id), "{locale_id:?}");
            assert_eq!(resolve_language(&paths, locale_id, "ko-KR"), BUILTIN_EN_ID, "{locale_id:?}");
        }
        assert!(!list_locales(&paths).iter().any(|summary| summary.id == "../outside"));

        std::fs::remove_dir_all(&paths.data_dir).expect("remove fixture data");
    }

    #[cfg(unix)]
    #[test]
    fn 외부_파일을_가리키는_로케일_링크는_읽거나_목록에_넣지_않는다() {
        use std::os::unix::fs::{symlink, OpenOptionsExt};

        let paths = AppPaths::new(temp_data_dir("linked-pack"));
        std::fs::create_dir_all(paths.locales_dir()).expect("create locales dir");
        let mut outside = builtin_en();
        outside.id = "linked".to_string();
        let outside_path = paths.data_dir.join("outside.json");
        persist::write_json(&outside_path, &outside).expect("write outside pack");
        let link_path = paths.locales_dir().join("linked.json");
        symlink(&outside_path, &link_path).expect("link outside pack");
        let open_error = std::fs::OpenOptions::new()
            .read(true)
            .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
            .open(&link_path)
            .unwrap_err();
        assert_eq!(open_error.raw_os_error(), Some(libc::ELOOP));

        assert!(load_locale(&paths, "linked").is_err());
        assert!(!locale_exists(&paths, "linked"));
        assert_eq!(resolve_language(&paths, "linked", "ko-KR"), BUILTIN_EN_ID);
        assert!(!list_locales(&paths).iter().any(|summary| summary.id == "linked"));

        std::fs::remove_dir_all(&paths.data_dir).expect("remove fixture data");
    }

    #[test]
    fn list_locales는_내장_3종과_사용자_팩을_반환하고_겹치면_사용자_팩이_이긴다() {
        let data_dir = temp_data_dir("list");
        let paths = AppPaths::new(data_dir);
        std::fs::create_dir_all(paths.locales_dir()).expect("create locales dir");

        let mut overriding_en = builtin_en();
        overriding_en.name = "English (custom)".to_string();
        persist::write_json(&paths.locales_dir().join("en.json"), &overriding_en).expect("write overriding pack");

        let list = list_locales(&paths);

        assert_eq!(list.len(), 3);
        let en_summary = list.iter().find(|summary| summary.id == BUILTIN_EN_ID).expect("en summary exists");
        assert!(!en_summary.builtin);
        assert_eq!(en_summary.name, "English (custom)");

        std::fs::remove_dir_all(paths.locales_dir()).ok();
    }

    #[test]
    fn resolve_language는_system을_시스템_언어로_매핑한다() {
        let paths = AppPaths::new(temp_data_dir("resolve-system"));
        assert_eq!(resolve_language(&paths, "system", "ko-KR"), BUILTIN_KO_ID);
        assert_eq!(resolve_language(&paths, "system", "ja-JP"), BUILTIN_JA_ID);
        assert_eq!(resolve_language(&paths, "system", "fr-FR"), BUILTIN_EN_ID);
    }

    #[test]
    fn resolve_language는_명시된_언어를_그대로_사용한다() {
        let paths = AppPaths::new(temp_data_dir("resolve-explicit"));
        assert_eq!(resolve_language(&paths, BUILTIN_JA_ID, "en-US"), BUILTIN_JA_ID);
    }

    #[test]
    fn 내장_로케일_아이디로는_저장할_수_없다() {
        let paths = AppPaths::new(temp_data_dir("save-builtin"));
        let mut pack = builtin_en();
        pack.id = BUILTIN_EN_ID.to_string();
        assert!(save_locale(&paths, &pack).is_err());
    }

    #[test]
    fn 경로_구분자가_섞인_아이디는_저장을_거부한다() {
        let paths = AppPaths::new(temp_data_dir("save-path"));
        let mut pack = builtin_en();
        for locale_id in ["../evil", "name:stream"] {
            pack.id = locale_id.to_string();
            assert!(matches!(save_locale(&paths, &pack), Err(AppError::InvalidArgument(_))));
        }
        assert!(!paths.locales_dir().exists());
    }

    #[test]
    fn 사용자_로케일_팩은_저장하고_목록에_나타난다() {
        let data_dir = temp_data_dir("save-ok");
        let paths = AppPaths::new(data_dir);
        let mut pack = builtin_en();
        pack.id = "my-locale".to_string();
        pack.name = "My Locale".to_string();
        pack.extends = Some(BUILTIN_EN_ID.to_string());

        let summary = save_locale(&paths, &pack).expect("save");

        assert!(!summary.builtin);
        assert!(list_locales(&paths).iter().any(|item| item.id == "my-locale"));

        std::fs::remove_dir_all(paths.locales_dir()).ok();
    }

    #[test]
    fn resolve_language는_존재하지_않는_언어를_en으로_폴백한다() {
        let paths = AppPaths::new(temp_data_dir("resolve-missing"));
        assert_eq!(resolve_language(&paths, "xx", "en-US"), BUILTIN_EN_ID);
    }

    /// The two set-comparison tests above (en ⊆ required, required ⊆ en) both go through
    /// `BTreeSet`, which silently absorbs a key listed twice in [`MESSAGE_NAMESPACES`]. A duplicate
    /// is harmless at runtime but hides a copy-paste in the table that a later edit would then
    /// "fix" in only one of the two places.
    #[test]
    fn required_message_keys_에는_중복이_없다() {
        let keys = required_message_keys();
        let unique: std::collections::BTreeSet<_> = keys.iter().cloned().collect();

        assert_eq!(unique.len(), keys.len(), "MESSAGE_NAMESPACES 에 같은 키가 두 번 등재되어 있습니다");
    }

    fn placeholders(text: &str) -> std::collections::BTreeSet<String> {
        static PATTERN: OnceLock<regex::Regex> = OnceLock::new();
        PATTERN
            .get_or_init(|| regex::Regex::new(r"\{\{\s*([A-Za-z0-9_]+)\s*\}\}").expect("유효한 정규식"))
            .captures_iter(text)
            .map(|capture| capture[1].to_string())
            .collect()
    }

    /// Interpolation parity across the three bundled catalogs. The frontend passes one argument map
    /// per key regardless of the active language, so a translation that drops `{{name}}` renders a
    /// sentence with the subject missing, and one that invents a placeholder the caller never
    /// supplies renders the raw `{{…}}` braces on screen — neither is visible to the compiler, to
    /// `bindings.ts`, or to the key-set tests above.
    #[test]
    fn 세_언어의_보간_플레이스홀더_집합은_키마다_같다() {
        let en = builtin_en().messages;
        let mut mismatches: Vec<String> = Vec::new();

        for (locale_id, pack) in [(BUILTIN_KO_ID, builtin_ko()), (BUILTIN_JA_ID, builtin_ja())] {
            for (key, en_text) in &en {
                let Some(translated) = pack.messages.get(key) else {
                    continue;
                };
                let (expected, actual) = (placeholders(en_text), placeholders(translated));
                if expected != actual {
                    mismatches.push(format!("{locale_id} / {key}: en={expected:?} vs {locale_id}={actual:?}"));
                }
            }
        }

        assert!(
            mismatches.is_empty(),
            "번역문의 보간 플레이스홀더가 en 과 다릅니다 (인자가 사라지거나 원문 중괄호가 화면에 노출됩니다):\n{}",
            mismatches.join("\n")
        );
    }
}

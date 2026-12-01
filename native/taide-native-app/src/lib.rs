#[path = "agent-cli.rs"]
mod agent_cli;
#[path = "agent-hooks.rs"]
pub mod agent_hooks;
#[path = "app-file.rs"]
pub mod app_file;
#[path = "app-file-views.rs"]
mod app_file_views;
#[path = "app-file-write.rs"]
pub mod app_file_write;
#[path = "app-menu.rs"]
mod app_menu;
#[cfg(target_os = "macos")]
#[path = "app-menu-bar.rs"]
mod app_menu_bar;
pub mod application;
#[path = "application-ports.rs"]
pub mod application_ports;
#[path = "auxiliary-windows.rs"]
mod auxiliary_windows;
pub mod bootstrap;
#[path = "breadcrumb-host.rs"]
mod breadcrumb_host;
#[path = "breadcrumb-menu.rs"]
mod breadcrumb_menu;
#[path = "breadcrumbs.rs"]
pub mod breadcrumbs;
#[cfg(test)]
#[path = "button-key-tests.rs"]
mod button_key_tests;
pub mod close_dialog;
#[path = "command-dispatch.rs"]
mod command_dispatch;
#[path = "command-palette.rs"]
mod command_palette;
#[path = "command-registry.rs"]
pub mod command_registry;
#[path = "css-motion.rs"]
#[cfg(test)]
mod css_motion;
pub mod delete_dialog;
pub mod diagnostics;
#[path = "editor-ai-completion.rs"]
mod editor_ai_completion;
#[path = "editor-ai-edit.rs"]
mod editor_ai_edit;
#[path = "editor-code-actions.rs"]
mod editor_code_actions;
#[path = "editor-code-actions-controller.rs"]
mod editor_code_actions_controller;
#[path = "editor-code-lenses.rs"]
mod editor_code_lenses;
#[path = "editor-colors.rs"]
mod editor_colors;
#[path = "editor-command-text.rs"]
mod editor_command_text;
#[path = "editor-completion.rs"]
mod editor_completion;
#[path = "editor-context-menu.rs"]
mod editor_context_menu;
#[path = "editor-css.rs"]
mod editor_css;
#[path = "editor-documentation.rs"]
mod editor_documentation;
#[path = "editor-documentation-code.rs"]
mod editor_documentation_code;
#[path = "editor-documentation-images.rs"]
mod editor_documentation_images;
#[path = "editor-folding.rs"]
mod editor_folding;
#[path = "editor-fonts.rs"]
mod editor_fonts;
#[path = "editor-formatting.rs"]
mod editor_formatting;
#[path = "editor-highlights.rs"]
mod editor_highlights;
#[path = "editor-html.rs"]
mod editor_html;
#[path = "editor-ide-selection.rs"]
mod editor_ide_selection;
#[path = "editor-indentation.rs"]
mod editor_indentation;
#[path = "editor-inlay-hints.rs"]
mod editor_inlay_hints;
#[path = "editor-json.rs"]
mod editor_json;
#[path = "editor-json-formatting.rs"]
mod editor_json_formatting;
#[path = "editor-json-validation.rs"]
mod editor_json_validation;
#[path = "editor-links.rs"]
mod editor_links;
#[path = "editor-locations.rs"]
mod editor_locations;
#[path = "editor-markdown.rs"]
mod editor_markdown;
#[path = "editor-markdown-parse.rs"]
mod editor_markdown_parse;
#[path = "editor-markup.rs"]
mod editor_markup;
#[path = "editor-problems.rs"]
mod editor_problems;
#[path = "editor-rename.rs"]
mod editor_rename;
#[path = "editor-rename-controller.rs"]
mod editor_rename_controller;
pub mod editor_reveal;
#[path = "editor-rich-copy.rs"]
mod editor_rich_copy;
#[path = "editor-schema-transport.rs"]
pub mod editor_schema_transport;
#[path = "editor-section-headers.rs"]
mod editor_section_headers;
#[path = "editor-selection-highlight.rs"]
mod editor_selection_highlight;
#[path = "editor-selection-ranges.rs"]
mod editor_selection_ranges;
#[path = "editor-semantic-tokens.rs"]
mod editor_semantic_tokens;
#[path = "editor-symbols.rs"]
mod editor_symbols;
#[path = "editor-syntax.rs"]
pub mod editor_syntax;
#[cfg(target_os = "macos")]
#[path = "editor-typescript.rs"]
mod editor_typescript;
#[path = "editor-unicode-highlight.rs"]
mod editor_unicode_highlight;
#[path = "editor-view-state.rs"]
mod editor_view_state;
#[path = "editor-view-state-sync.rs"]
mod editor_view_state_sync;
#[path = "event-relay.rs"]
pub mod event_relay;
pub mod events;
pub mod explorer;
#[path = "explorer-auto-reveal.rs"]
mod explorer_auto_reveal;
pub mod explorer_clipboard;
pub mod explorer_clipboard_owners;
pub mod explorer_delete;
#[path = "explorer-git-decorations.rs"]
pub mod explorer_git_decorations;
#[path = "explorer-mounts.rs"]
mod explorer_mounts;
pub mod explorer_move;
pub mod explorer_source_missing;
pub mod explorer_toolbar;
#[path = "external-open.rs"]
pub mod external_open;
#[path = "file-dialogs.rs"]
mod file_dialogs;
#[path = "file-drop.rs"]
pub mod file_drop;
#[path = "file-group-header.rs"]
mod file_group_header;
#[path = "file-loading.rs"]
mod file_loading;
#[path = "file-log.rs"]
pub mod file_log;
pub mod file_sync;
#[path = "font-preview.rs"]
mod font_preview;
#[path = "git-blame.rs"]
mod git_blame;
#[path = "git-branch.rs"]
mod git_branch;
#[path = "git-cache.rs"]
mod git_cache;
#[path = "git-claude-diff.rs"]
mod git_claude_diff;
#[path = "git-commit.rs"]
mod git_commit;
#[path = "git-commit-detail.rs"]
mod git_commit_detail;
#[path = "git-conflict.rs"]
mod git_conflict;
#[path = "git-diff.rs"]
mod git_diff;
#[path = "git-graph.rs"]
mod git_graph;
#[path = "git-gutter.rs"]
mod git_gutter;
#[path = "git-history.rs"]
mod git_history;
#[path = "git-scm.rs"]
mod git_scm;
#[path = "git-scm-model.rs"]
mod git_scm_model;
pub mod host;
#[path = "ide-server.rs"]
pub mod ide_server;
#[path = "ide-sync.rs"]
mod ide_sync;
#[path = "ide-tools.rs"]
pub mod ide_tools;
#[cfg(target_os = "macos")]
#[path = "javascript-core.rs"]
mod javascript_core;
#[path = "keybinding-editor.rs"]
pub mod keybinding_editor;
#[path = "keybinding-search.rs"]
pub mod keybinding_search;
pub mod keymap;
pub mod lsp;
#[cfg(test)]
#[path = "../tests/support/lsp-mock.rs"]
mod lsp_mock;
#[path = "lsp-process.rs"]
pub mod lsp_process;
pub mod lsp_workspace;
pub mod lsp_workspace_worker;
#[path = "mirror-sweep.rs"]
mod mirror_sweep;
pub mod missing_draft;
#[cfg(test)]
mod modal;
#[path = "motion-preference.rs"]
mod motion_preference;
#[path = "native-notifications.rs"]
pub mod native_notifications;
#[path = "navigation-icons.rs"]
mod navigation_icons;
mod open_path_dialog;
pub mod open_with;
#[path = "peek-models.rs"]
mod peek_models;
pub mod persistence;
pub mod presentation;
#[path = "presentation-refresh.rs"]
pub mod presentation_refresh;
pub mod preview;
mod preview_animation;
pub mod preview_hwp;
mod preview_hwp_cache;
pub mod preview_hwp_preflight;
pub mod preview_hwp_surface;
#[cfg(target_os = "macos")]
mod preview_macos;
pub mod preview_pdf;
#[cfg(target_os = "macos")]
mod preview_pdf_macos;
pub mod preview_pdf_surface;
pub mod preview_presentation;
pub mod preview_presentation_cache;
pub mod preview_presentation_surface;
pub mod preview_spreadsheet;
pub mod preview_spreadsheet_biff;
pub mod preview_spreadsheet_cache;
pub mod preview_spreadsheet_csv;
pub mod preview_spreadsheet_html;
pub mod preview_spreadsheet_surface;
pub mod preview_spreadsheet_xlml;
pub mod preview_spreadsheet_xls;
pub mod preview_status;
mod preview_svg;
pub mod preview_web;
pub mod preview_web_cache;
pub mod preview_web_client;
pub mod preview_web_document;
mod preview_web_file;
pub mod preview_web_helper;
pub mod preview_web_host;
pub mod preview_web_http;
mod preview_web_io;
pub mod preview_web_media;
mod preview_web_published;
pub mod preview_web_range;
pub mod preview_web_resource;
pub mod preview_web_view;
mod problems;
#[path = "problems-icons.rs"]
mod problems_icons;
pub mod projects;
#[path = "provider-events.rs"]
mod provider_events;
#[path = "remote-agents.rs"]
pub mod remote_agents;
#[path = "remote-ai.rs"]
pub mod remote_ai;
#[path = "remote-assets.rs"]
pub mod remote_assets;
#[cfg(test)]
#[path = "remote-content-tests.rs"]
mod remote_content_tests;
#[path = "remote-dispatch.rs"]
pub mod remote_dispatch;
#[path = "remote-files.rs"]
pub mod remote_files;
#[path = "remote-gateway.rs"]
pub mod remote_gateway;
#[path = "remote-git.rs"]
pub mod remote_git;
#[path = "remote-http.rs"]
pub mod remote_http;
#[path = "remote-ide.rs"]
pub mod remote_ide;
#[path = "remote-layout.rs"]
pub mod remote_layout;
#[path = "remote-lsp.rs"]
pub mod remote_lsp;
#[path = "remote-plugins.rs"]
pub mod remote_plugins;
#[path = "remote-preferences.rs"]
pub mod remote_preferences;
#[path = "remote-projects.rs"]
pub mod remote_projects;
#[path = "remote-search.rs"]
pub mod remote_search;
#[path = "remote-serving.rs"]
pub mod remote_serving;
#[path = "remote-sync.rs"]
pub mod remote_sync;
#[path = "remote-terminal.rs"]
pub mod remote_terminal;
#[path = "remote-utilities.rs"]
pub mod remote_utilities;
#[path = "remote-ws.rs"]
pub mod remote_ws;
pub mod save;
#[path = "search-editor.rs"]
mod search_editor;
#[path = "search-history.rs"]
mod search_history;
#[path = "search-panel.rs"]
pub mod search_panel;
#[path = "search-results.rs"]
mod search_results;
#[path = "search-stream.rs"]
pub mod search_stream;
#[path = "settings-controls.rs"]
pub mod settings_controls;
#[path = "settings-integrations.rs"]
pub mod settings_integrations;
#[path = "settings-ports.rs"]
pub mod settings_ports;
#[path = "settings-sync-time.rs"]
mod settings_sync_time;
#[path = "settings-view.rs"]
pub mod settings_view;
mod shell_keymap;
#[cfg(unix)]
#[path = "single-instance.rs"]
pub mod single_instance;
#[cfg(test)]
#[path = "snippet-host-tests.rs"]
mod snippet_host_tests;
#[path = "status-chord.rs"]
mod status_chord;
#[path = "status-editor.rs"]
mod status_editor;
#[path = "status-error-banner.rs"]
mod status_error_banner;
#[path = "status-ide.rs"]
mod status_ide;
#[path = "stderr-log.rs"]
pub mod stderr_log;
#[path = "symbol-location-host.rs"]
mod symbol_location_host;
#[path = "symbol-navigation.rs"]
mod symbol_navigation;
#[path = "symbol-outline.rs"]
mod symbol_outline;
#[path = "symbol-sidebar.rs"]
mod symbol_sidebar;
mod system_fonts;
#[path = "system-usage.rs"]
mod system_usage;
#[path = "system-usage-view.rs"]
mod system_usage_view;
mod tab_close_batch;
pub mod tabs;
pub mod terminal_dispatch;
pub mod terminal_environment;
pub mod terminal_file_links;
mod terminal_fonts;
pub mod terminal_frames;
pub mod terminal_host;
pub mod terminal_links;
mod terminal_ruler;
mod terminal_settings;
pub mod terminal_surface;
pub mod terminal_tabs;
pub mod terminal_writer;
#[path = "theme-color-picker.rs"]
pub mod theme_color_picker;
#[path = "theme-draft.rs"]
pub mod theme_draft;
#[path = "theme-edit.rs"]
pub mod theme_edit;
#[path = "theme-editor.rs"]
#[cfg(test)]
pub(crate) mod theme_editor;
#[path = "theme-editor-tokens.rs"]
#[cfg(test)]
mod theme_editor_tokens;
#[path = "theme-live-preview.rs"]
#[cfg(test)]
mod theme_live_preview;
mod toast;
#[path = "toast-layers.rs"]
mod toast_layers;
mod tooltips;
#[path = "ui-fonts.rs"]
mod ui_fonts;
#[path = "keybinding-icons.rs"]
#[cfg(test)]
pub(crate) mod ui_icons;
pub mod untitled;
mod welcome;
#[path = "window-state.rs"]
pub mod window_state;
pub mod workspace_activity;
pub mod workspace_delete;
pub mod workspace_rename;
#[path = "workspace-symbol-host.rs"]
pub mod workspace_symbol_host;
#[path = "workspace-symbols.rs"]
pub mod workspace_symbols;
mod zen;

pub use application::domains;

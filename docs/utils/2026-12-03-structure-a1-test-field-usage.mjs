import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";

const SOURCE_DIRECTORY = join(import.meta.dir, "../../native/taide-native-app/src");

const MOVED_FIELDS = [
  "save_picker", "lsp", "pending_format_saves", "workspace_activity", "workspace_suspended",
  "deleted_documents", "resumed_save_epochs", "lsp_diagnostics", "editor_symbols", "editor_folding",
  "editor_json", "editor_json_validation", "problem_opens", "editor_locations", "editor_documentation",
  "editor_completion", "editor_highlights", "editor_inlay_hints", "editor_code_lenses",
  "editor_selection_ranges", "editor_view_state", "editor_markdown", "view_state_flush",
  "editor_clipboard", "editor_menu_changes", "editor_terminal_writes", "peek_models", "problems",
  "editor_formatting", "editor_rename", "editor_code_actions", "editor_find", "editor_problems",
  "find_history", "find_appearance", "editor_minimap_colors", "editor_diagnostic_colors",
  "editor_overview_colors", "editor_problem_colors", "editor_location_colors",
  "editor_documentation_colors", "editor_markdown_colors", "editor_completion_colors",
  "editor_ai_edit_colors", "editor_highlight_colors", "editor_code_action_colors",
  "editor_inlay_hint_colors", "editor_code_lens_colors", "editor_sticky_scroll", "editor_syntax",
  "editor_keymap_targets", "banner_appearance", "restore_notices", "loading_file_tabs",
  "pending_disk_choice", "pending_file_observations", "observing_files", "untitled_loading",
  "untitled_failed", "saving_untitled", "missing_drafts", "saving_missing_draft", "loading", "failed",
  "refused", "pending_dirty", "persistence", "last_edited_views", "pending_tab_close", "focused",
  "document_edits", "fold_commands",
];

const SURFACE_FIELDS = [
  "semantic", "selection_highlight", "section_headers", "unicode_highlight", "links", "font_zoom",
  "value_replacements", "colors", "editor_area", "document_mounts", "message", "problems_paint",
];

const isTestFile = (name) =>
  (name.startsWith("application-") && name.endsWith(".rs")) || name === "string-audit-tests.rs";

const covering = (field) =>
  MOVED_FIELDS.find((other) => other !== field && field.startsWith(other)) ?? null;

const plan = (text) =>
  MOVED_FIELDS.filter((field) => covering(field) === null).flatMap((field) => {
    const continuations = [...text.matchAll(new RegExp(`(\\b\\w+)?(\\s*)\\.${field}(\\w*)`, "g"))];
    const owned = continuations.filter(
      (match) =>
        match[1] === "application" &&
        (match[3] === "" || MOVED_FIELDS.includes(`${field}${match[3]}`)),
    );
    if (owned.length === 0) {
      return [];
    }
    if (owned.length === continuations.length) {
      return [`  BLANKET .${field} (${owned.length})`];
    }
    const single = owned.filter((match) => match[2] === "").length;
    const indents = [
      ...new Set(owned.filter((match) => match[2] !== "").map((match) => match[2].length - 1)),
    ];
    const foreign = continuations
      .filter((match) => !owned.includes(match))
      .map((match) => `${match[1] ?? "?"}.${field}${match[3]}`);
    return [
      `  CAREFUL ${field} single=${single} indents=[${indents.join(",")}] foreign=${[...new Set(foreign)].join("|")}`,
    ];
  });

const surface = (text) =>
  SURFACE_FIELDS.flatMap((field) => {
    const count = [...text.matchAll(new RegExp(`editor_state(\\s*)\\.${field}\\b`, "g"))];
    return count.length === 0
      ? []
      : [`  SURFACE ${field} (${count.length}, indents=[${[...new Set(count.map((match) => match[1].length))].join(",")}])`];
  });

const rows = readdirSync(SOURCE_DIRECTORY)
  .filter(isTestFile)
  .sort()
  .flatMap((name) => {
    const text = readFileSync(join(SOURCE_DIRECTORY, name), "utf8");
    const lines = [...plan(text), ...surface(text)];
    return lines.length === 0 ? [] : [name, ...lines];
  });

console.log(rows.join("\n"));

use egui::Context;
use serde_json::json;
use taide_model::error::AppError;
use taide_model::ids::{PaneId, ProjectId};
use taide_model::theme::ResolvedTheme;
use taide_native_editor::document::{DocumentId, DocumentSnapshot};
use taide_native_editor::editing::line_content_range;
use taide_native_editor::line_tokens::{LineTokens, TokenStyleTable};
use taide_native_syntax::{
    DocumentTokens, LineState, TextmateTokenizer, TokenTheme, TokenizerLimits, bundled_grammar_set,
    is_too_large_for_tokenization,
};
use taide_native_ui::editor_surface::EditorTokens;
use taide_native_ui::intents::editor::Intent;
use taide_native_ui::snapshot::ShellSnapshot;

use crate::remote_surfaces::{RemoteActions, Strings};
use crate::shell::Call;

#[derive(Default)]
pub struct State {}

pub struct HighlightedDocument {
    document: DocumentId,
    revision: u64,
    language: String,
    theme: ResolvedTheme,
    lines: LineTokens,
    styles: TokenStyleTable,
}

impl HighlightedDocument {
    pub fn build(document: &DocumentSnapshot, theme: &ResolvedTheme) -> Option<Self> {
        if is_too_large_for_tokenization(document.rope.len_utf16_cu(), document.rope.len_lines()) {
            return None;
        }
        let language = document.metadata.language_id.as_str();
        let grammars = bundled_grammar_set(&[language]).ok()?;
        let token_theme = TokenTheme::from_resolved(theme).ok()?;
        let mut tokenizer = TextmateTokenizer::new(
            &grammars,
            token_theme.settings(),
            TokenizerLimits::default(),
        )
        .ok()?;
        let styles = token_theme.style_table(&tokenizer).ok()?;
        let line_count = document.rope.len_lines();
        let mut tokens = DocumentTokens::new(line_count);
        let mut state: Option<LineState> = None;
        let mut text = String::new();
        for line in 0..line_count {
            text.clear();
            text.extend(
                document
                    .rope
                    .byte_slice(line_content_range(document, line))
                    .chunks(),
            );
            let tokenized = tokenizer
                .try_tokenize_line(language, &text, state.as_ref())
                .ok()?;
            state = Some(tokenized.end_state.clone());
            tokens.accept(line, vec![tokenized]);
        }
        Some(Self {
            document: document.id,
            revision: document.revision,
            language: language.into(),
            theme: theme.clone(),
            lines: tokens.tokens().clone(),
            styles,
        })
    }

    pub fn matches(&self, document: &DocumentSnapshot, theme: &ResolvedTheme) -> bool {
        self.document == document.id
            && self.revision == document.revision
            && self.language == document.metadata.language_id
            && &self.theme == theme
    }

    pub fn frame(&self) -> EditorTokens<'_> {
        EditorTokens {
            revision: self.revision,
            lines: &self.lines,
            styles: &self.styles,
        }
    }
}

pub fn new_untitled_call(project: &ProjectId, pane: &PaneId) -> Call {
    Call {
        command: "layout_open_untitled",
        args: json!({"projectId": project, "target": pane}),
    }
}

pub fn apply_intent(
    _state: &mut State,
    actions: &mut dyn RemoteActions,
    _strings: &Strings,
    _snapshot: &ShellSnapshot,
    _context: &Context,
    intent: Intent,
) {
    match intent {
        Intent::NewUntitled { project, pane } => {
            let call = new_untitled_call(&project, &pane);
            if let Err(error) = actions.invoke(call.command, call.args) {
                actions.notify_error(AppError::Internal(format!(
                    "layout_open_untitled failed: {error:?}"
                )));
            }
        }
        Intent::ChooseIndentation { .. } => {}
        Intent::FormatEditor { .. } => {}
        Intent::RenameEditor { .. } => {}
        Intent::CodeActions { .. } => {}
        Intent::ToggleEditorStickyScroll => {}
        Intent::RequestSaveTab(_) => {}
        Intent::EditDocument { .. } => {}
        Intent::FoldDocument { .. } => {}
        Intent::UnicodeHighlight(_) => {}
        Intent::FontZoom(_) => {}
        Intent::ToggleInlineSuggestToolbar => {}
        Intent::ToggleTabFocusMode => {}
        Intent::ShowOrFocusStandaloneColorPicker { .. } => {}
    }
}

pub use taide_native_ui::git_diff::*;

use taide_native_editor::document::DocumentId;
use taide_native_editor::language_configuration::LanguageRules;
use taide_native_editor::store::EditorStore;
use taide_native_ui::diff_view::{SideSyntax, Tokens};
use taide_native_ui::editor_surface::EditorTokens;

use crate::editor_syntax::SyntaxLease;

pub struct SyntaxTokens<'a>(pub &'a mut crate::editor_syntax::EditorSyntax);

impl Tokens for SyntaxTokens<'_> {
    fn tokens(&mut self, store: &EditorStore, document: DocumentId) -> Option<EditorTokens<'_>> {
        self.0.tokens(store, document)
    }

    fn rules(&self, language_id: &str) -> Option<&'static dyn LanguageRules> {
        crate::editor_syntax::language_rules(language_id)
    }

    fn side(&mut self, document: DocumentId) -> Box<dyn SideSyntax + '_> {
        Box::new(SyntaxLease::new(self.0, document))
    }
}

impl SideSyntax for SyntaxLease<'_> {
    fn shown_tokens(&self, store: &EditorStore) -> Option<EditorTokens<'_>> {
        self.frame_tokens(store)
    }
}

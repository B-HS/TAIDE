pub use taide_native_ui::git_diff::*;

use taide_native_editor::document::DocumentId;
use taide_native_editor::store::EditorStore;
use taide_native_ui::diff_view::Tokens;
use taide_native_ui::editor_surface::EditorTokens;

pub struct SyntaxTokens<'a>(pub &'a mut crate::editor_syntax::EditorSyntax);

impl Tokens for SyntaxTokens<'_> {
    fn tokens(&mut self, store: &EditorStore, document: DocumentId) -> Option<EditorTokens<'_>> {
        self.0.tokens(store, document)
    }
}

use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

use eframe::egui;
use taide_model::file::FileSizeTier;
use taide_native_editor::document::{DocumentId, DocumentSnapshot};
use taide_native_editor::section_headers::SectionHeader;
use taide_native_editor::store::EditorStore;
use taide_native_editor::syntax::TokenKind;
use taide_native_ui::editor_surface::EditorTokens;

const CONTENT_CHANGE_DELAY: Duration = Duration::from_millis(250);
const TOKEN_CHANGE_DELAY: Duration = Duration::from_millis(1000);

struct Entry {
    language: String,
    revision: u64,
    observed_revision: u64,
    token_generation: Option<u64>,
    due: Option<Instant>,
    headers: Arc<Vec<SectionHeader>>,
}

#[derive(Default)]
pub(crate) struct State {
    entries: HashMap<DocumentId, Entry>,
}

pub(crate) fn token_style(
    snapshot: &DocumentSnapshot,
    tokens: &EditorTokens<'_>,
    byte: usize,
) -> Option<taide_native_editor::line_tokens::TokenStyle> {
    if byte > snapshot.rope.len_bytes() {
        return None;
    }
    let line = snapshot.rope.byte_to_line(byte);
    if !tokens.lines.is_valid(line) {
        return None;
    }
    let offset = byte - snapshot.rope.line_to_byte(line);
    tokens
        .lines
        .spans(line)
        .as_chunks::<2>()
        .0
        .iter()
        .take_while(|span| span[0] as usize <= offset)
        .last()
        .map(|span| tokens.styles.style(span[1]))
}

fn is_comment(snapshot: &DocumentSnapshot, tokens: &EditorTokens<'_>, byte: usize) -> bool {
    token_style(snapshot, tokens, byte).is_some_and(|style| style.kind == TokenKind::Comment)
}

fn compute(snapshot: &DocumentSnapshot, tokens: Option<&EditorTokens<'_>>) -> Entry {
    let mut headers = crate::editor_syntax::language_rules(&snapshot.metadata.language_id)
        .map(|rules| taide_native_editor::section_headers::find(snapshot, rules))
        .unwrap_or_default()
        .into_iter()
        .filter(|header| {
            !header.should_be_in_comments
                || tokens.is_some_and(|tokens| is_comment(snapshot, tokens, header.start_byte))
        })
        .collect::<Vec<_>>();
    headers.sort_by_key(|header| header.start_byte);
    Entry {
        language: snapshot.metadata.language_id.clone(),
        revision: snapshot.revision,
        observed_revision: snapshot.revision,
        token_generation: tokens.map(|tokens| tokens.lines.generation()),
        due: None,
        headers: Arc::new(headers),
    }
}

impl State {
    pub(crate) fn headers(
        &mut self,
        store: &EditorStore,
        document: DocumentId,
        tokens: Option<EditorTokens<'_>>,
        context: &egui::Context,
        now: Instant,
    ) -> Option<Arc<Vec<SectionHeader>>> {
        self.entries
            .retain(|candidate, _| store.documents().snapshot(*candidate).is_ok());
        let snapshot = store.documents().snapshot(document).ok()?;
        if snapshot.metadata.tier != FileSizeTier::Normal {
            self.entries.remove(&document);
            return None;
        }
        let tokens = tokens.filter(|tokens| tokens.revision == snapshot.revision);
        let token_generation = tokens.as_ref().map(|tokens| tokens.lines.generation());
        let entry = match self.entries.get_mut(&document) {
            Some(entry) if entry.language == snapshot.metadata.language_id => entry,
            _ => {
                self.entries
                    .insert(document, compute(&snapshot, tokens.as_ref()));
                self.entries.get_mut(&document)?
            }
        };
        if entry.observed_revision != snapshot.revision {
            entry.observed_revision = snapshot.revision;
            entry.due = Some(now + CONTENT_CHANGE_DELAY);
        } else if entry.token_generation != token_generation && entry.due.is_none() {
            entry.due = Some(now + TOKEN_CHANGE_DELAY);
        }
        entry.token_generation = token_generation;
        if entry.revision != snapshot.revision {
            let tracked = store
                .changes_since(document, entry.revision)
                .ok()
                .and_then(|changes| {
                    taide_native_editor::section_headers::track(&entry.headers, changes, &snapshot)
                });
            match tracked {
                Some(headers) => {
                    entry.headers = Arc::new(headers);
                    entry.revision = snapshot.revision;
                }
                None => entry.due = Some(now),
            }
        }
        match entry.due {
            Some(due) if now >= due => *entry = compute(&snapshot, tokens.as_ref()),
            Some(due) => context.request_repaint_after(due - now),
            None => {}
        }
        (!entry.headers.is_empty()).then(|| entry.headers.clone())
    }
}

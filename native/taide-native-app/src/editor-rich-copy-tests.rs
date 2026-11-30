use super::*;
use taide_model::file::{EditorConfigOptions, FileSizeTier, OpenedFile};
use taide_model::ids::{PaneId, TabId};
use taide_native_editor::line_tokens::{LineTokens, TokenStyleTable};
use taide_native_editor::store::{EditorLimits, EditorStore};
use taide_native_editor::syntax::TokenKind;
use taide_native_editor::view::{Selection, ViewKey};

include!("../tests/fixtures/rich-copy-oracle.rs");

const ITALIC: u8 = 1;
const BOLD: u8 = 2;
const UNDERLINE: u8 = 4;
const STRIKETHROUGH: u8 = 8;
const FONT_SIZE: f32 = 13.0;
const LINE_HEIGHT: f32 = 20.0;
const TAB_SIZE: usize = 4;
const BYTE_LIMIT: usize = 64 * 1024;
const HISTORY_LIMIT: usize = 4;
const MAC_WRAPPER: &str = "<div style=\"color: #d4d4d4;background-color: #1e1e1e;font-family: ui-monospace, SFMono-Regular, Menlo, 'Apple SD Gothic Neo', monospace, Menlo, Monaco, 'Courier New', monospace;font-weight: normal;font-size: 13px;line-height: 20px;white-space: pre;\">";

fn token_style(color: &str, font: u8) -> TokenStyle {
    let channel = |index: usize| u8::from_str_radix(&color[index..index + 2], 16).unwrap();
    TokenStyle {
        foreground: [channel(1), channel(3), channel(5), u8::MAX],
        is_italic: font & ITALIC != 0,
        is_bold: font & BOLD != 0,
        is_underlined: font & UNDERLINE != 0,
        is_struck_through: font & STRIKETHROUGH != 0,
        kind: TokenKind::Other,
    }
}

fn style(tab_size: usize, os: OperatingSystem) -> Style<'static> {
    Style {
        font_family: None,
        font_size: FONT_SIZE,
        line_height: LINE_HEIGHT,
        foreground: Color32::from_rgb(0xd4, 0xd4, 0xd4),
        background: Color32::from_rgb(0x1e, 0x1e, 0x1e),
        tab_size,
        os,
    }
}

fn document(text: &str, language: &str) -> DocumentSnapshot {
    let mut store = EditorStore::new(EditorLimits {
        max_documents: 1,
        max_views: 1,
        max_undo_groups: HISTORY_LIMIT,
        max_document_bytes: BYTE_LIMIT,
    })
    .unwrap();
    let document = store
        .open_file(
            "/synthetic/rich-copy.rs".into(),
            OpenedFile {
                path: "/synthetic/rich-copy.rs".into(),
                content: text.into(),
                language_id: language.into(),
                byte_size: text.len().try_into().unwrap(),
                line_count: text.lines().count().try_into().unwrap(),
                tier: FileSizeTier::Normal,
                read_only: false,
                encoding_lossy: false,
                modified_ms: 1.0,
                editor_config: EditorConfigOptions::default(),
            },
        )
        .unwrap();
    store
        .attach_view(
            ViewKey {
                window: "main".into(),
                pane: PaneId::new(),
                tab: TabId::new(),
            },
            document,
        )
        .unwrap();
    store.documents().snapshot(document).unwrap()
}

fn selections(ranges: &[(usize, usize)]) -> SelectionSet {
    SelectionSet {
        primary: 0,
        selections: ranges
            .iter()
            .map(|(anchor, head)| Selection {
                anchor: *anchor,
                head: *head,
            })
            .collect(),
    }
}

#[test]
fn 줄_html은_원본_tokenize_line_to_html과_같다() {
    for (text, tokens, start, end, tab_size, uses_nbsp, expected) in LINE_HTML_CASES {
        let units = text.encode_utf16().collect::<Vec<_>>();
        let styled = tokens
            .iter()
            .map(|(token_end, color, font)| (*token_end, token_style(color, *font)))
            .collect::<Vec<_>>();
        let os = if *uses_nbsp {
            OperatingSystem::Windows
        } else {
            OperatingSystem::Mac
        };
        assert_eq!(
            line_html(&units, &styled, *start, *end, &style(*tab_size, os)),
            *expected,
            "{text:?}"
        );
    }
}

#[test]
fn 글꼴_목록은_ts_스택과_원본_정리_규칙을_따른다() {
    assert_eq!(
        font_family(None, OperatingSystem::Mac),
        "ui-monospace, SFMono-Regular, Menlo, 'Apple SD Gothic Neo', monospace, Menlo, Monaco, 'Courier New', monospace"
    );
    assert_eq!(
        font_family(Some("Fira Code"), OperatingSystem::Mac),
        "'Fira Code', ui-monospace, SFMono-Regular, Menlo, 'Apple SD Gothic Neo', monospace, Menlo, Monaco, 'Courier New', monospace"
    );
    assert_eq!(
        font_family(Some("a;b"), OperatingSystem::Mac),
        MAC_DEFAULT_FONT_FAMILY
    );
}

#[test]
fn 문서_html은_한_선택만_감싸고_평문_문서와_다중_커서는_만들지_않는다() {
    let source = document("fn main() {}\n\nlet x = 1;", "rust");
    let wrapper = MAC_WRAPPER;
    assert_eq!(
        html(
            &source,
            &selections(&[(3, 7)]),
            None,
            &style(TAB_SIZE, OperatingSystem::Mac)
        )
        .unwrap(),
        format!("{wrapper}<div><span style=\"color: #d4d4d4;\">main</span></div></div>")
    );
    assert_eq!(
        html(
            &source,
            &selections(&[(14, 14)]),
            None,
            &style(TAB_SIZE, OperatingSystem::Mac)
        )
        .unwrap(),
        format!("{wrapper}<div><span style=\"color: #d4d4d4;\">let x = 1;</span></div></div>")
    );
    assert_eq!(
        html(
            &source,
            &selections(&[(3, 18)]),
            None,
            &style(TAB_SIZE, OperatingSystem::Mac)
        )
        .unwrap(),
        format!(
            "{wrapper}<div><span style=\"color: #d4d4d4;\">main() {{}}</span></div><br><div><span style=\"color: #d4d4d4;\">let </span></div></div>"
        )
    );
    assert_eq!(
        html(
            &source,
            &selections(&[(0, 2), (3, 7)]),
            None,
            &style(TAB_SIZE, OperatingSystem::Mac)
        ),
        None
    );
    let plain = document("plain text", "plaintext");
    assert_eq!(
        html(
            &plain,
            &selections(&[(0, 5)]),
            None,
            &style(TAB_SIZE, OperatingSystem::Mac)
        ),
        None
    );
}

#[test]
fn 문서_토큰은_utf16_끝_위치와_스타일로_바뀌고_낡은_revision은_단색으로_돌아간다() {
    let source = document("한 = 1;\n", "rust");
    let default = token_style("#d4d4d4", 0);
    let keyword = token_style("#569cd6", 0);
    let number = token_style("#b5cea8", BOLD);
    let styles = TokenStyleTable::new(default, vec![keyword, number]);
    let mut lines = LineTokens::new(source.rope.len_lines());
    lines.set_line(0, vec![3, 0, 6, 1], false);
    let tokens = |revision| EditorTokens {
        revision,
        lines: &lines,
        styles: &styles,
    };
    assert_eq!(
        line_tokens("한 = 1;", lines.spans(0), Some(&tokens(source.revision))),
        vec![(1, default), (4, keyword), (6, number)]
    );
    let render = |revision| {
        html(
            &source,
            &selections(&[(0, 8)]),
            Some(tokens(revision)),
            &style(TAB_SIZE, OperatingSystem::Mac),
        )
        .unwrap()
    };
    assert_eq!(
        render(source.revision),
        format!(
            "{MAC_WRAPPER}<div><span style=\"color: #d4d4d4;\">한</span><span style=\"color: #569cd6;\"> = </span><span style=\"color: #b5cea8;font-weight: bold;\">1;</span></div></div>"
        )
    );
    assert_eq!(
        render(source.revision + 1),
        format!("{MAC_WRAPPER}<div><span style=\"color: #d4d4d4;\">한 = 1;</span></div></div>")
    );
}

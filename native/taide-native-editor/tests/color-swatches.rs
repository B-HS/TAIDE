use taide_model::ids::TabId;
use taide_native_editor::display_map::{COLOR_SWATCH_TEXT, ColorSwatch, DisplayMap};
use taide_native_editor::document::{DocumentSnapshot, EditorError};
use taide_native_editor::inlay_hints::{DEFAULT_MAXIMUM_LENGTH, Hint};
use taide_native_editor::store::{EditorLimits, EditorStore};

const BYTE_LIMIT: usize = 4096;
const HISTORY_LIMIT: usize = 8;
const TEXT: &str = "a { color: #ff0000; }\nb { background: rgb(0, 0, 255) }";
const RED: [u8; 4] = [255, 0, 0, 255];
const BLUE: [u8; 4] = [0, 0, 255, 255];

fn fixture(text: &str) -> DocumentSnapshot {
    let mut store = EditorStore::new(EditorLimits {
        max_documents: 1,
        max_views: 1,
        max_undo_groups: HISTORY_LIMIT,
        max_document_bytes: BYTE_LIMIT,
    })
    .unwrap();
    let id = store
        .open_untitled(TabId::new(), text, "css".into())
        .unwrap();
    store.documents().snapshot(id).unwrap()
}

#[test]
fn 색_견본은_색_앞에_한_글자로_주입되고_원문_바이트와_색을_보존한다() {
    let document = fixture(TEXT);
    let red = TEXT.find('#').unwrap();
    let blue = TEXT.find("rgb").unwrap();
    let swatches = [
        ColorSwatch {
            byte: red,
            color: RED,
        },
        ColorSwatch {
            byte: blue,
            color: BLUE,
        },
    ];
    let mut display = DisplayMap::build(&document, None);
    assert!(display.set_color_swatches(&document, &swatches).unwrap());
    assert!(!display.set_color_swatches(&document, &swatches).unwrap());
    assert_eq!(display.color_swatches(), swatches);
    assert_eq!(display.row_count(), 2);
    let first = display.row_projection(0).unwrap();
    assert_eq!(
        first.text,
        format!("a {{ color: {COLOR_SWATCH_TEXT}#ff0000; }}")
    );
    let injected = first
        .units
        .iter()
        .filter(|unit| unit.injected)
        .collect::<Vec<_>>();
    assert_eq!(injected.len(), 1);
    assert_eq!(
        (
            injected[0].source_byte,
            injected[0].swatch,
            injected[0].hint
        ),
        (red, Some(RED), None)
    );
    let second = display.row_projection(1).unwrap();
    assert!(second.units.iter().any(|unit| unit.swatch == Some(BLUE)));
    assert_eq!(display.row_of_byte(&document, blue), 1);
}

#[test]
fn 같은_위치의_표시_힌트는_견본_앞에_오고_힌트_교체는_견본을_유지한다() {
    let document = fixture(TEXT);
    let red = TEXT.find('#').unwrap();
    let mut display = DisplayMap::build(&document, None);
    display
        .set_color_swatches(
            &document,
            &[ColorSwatch {
                byte: red,
                color: RED,
            }],
        )
        .unwrap();
    display
        .set_inlay_hints(
            &document,
            &[Hint {
                byte: red,
                label: "c".into(),
                kind: None,
                tooltip: None,
                padding_left: false,
                padding_right: false,
            }],
            DEFAULT_MAXIMUM_LENGTH,
        )
        .unwrap();
    assert_eq!(display.color_swatches().len(), 1);
    assert_eq!(
        display.row_projection(0).unwrap().text,
        format!("a {{ color: c{COLOR_SWATCH_TEXT}#ff0000; }}")
    );
    display.set_color_swatches(&document, &[]).unwrap();
    assert_eq!(
        display.row_projection(0).unwrap().text,
        "a { color: c#ff0000; }"
    );
}

#[test]
fn 문자_경계가_아니거나_문서_밖의_견본은_거절한다() {
    let document = fixture("é #fff");
    let mut display = DisplayMap::build(&document, None);
    for byte in [1, 64] {
        assert_eq!(
            display.set_color_swatches(&document, &[ColorSwatch { byte, color: RED }]),
            Err(EditorError::InvalidBoundary)
        );
    }
}

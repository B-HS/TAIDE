use super::*;
use crate::button_audit::line_box_findings;
use crate::font_families::{BOLD_FAMILY, CODE_BOLD_FAMILY, MEDIUM_FAMILY, SEMIBOLD_FAMILY};
use crate::settings_view::paint_probe::{
    bordered, boxes, has_edge_fade, register_weights, screen, shapes, text, text_in, texts,
};
use egui::{CornerRadius, pos2, vec2};

const HEADER_HEIGHT: f32 = 64.0;
const HEADER_LEFT: f32 = 24.0;
const GAP_3: f32 = 12.0;
const GAP_4: f32 = 16.0;
const NAME_SIZE: egui::Vec2 = vec2(198.0, 30.0);
const SEARCH_HEIGHT: f32 = 26.0;
const INPUT_INSET_X: f32 = 9.0;
const RADIUS_4: CornerRadius = CornerRadius::same(4);
const TEXT_SM: f32 = 14.0;
const TEXT_SM_LINE: f32 = 20.0;
const TEXT_XS: f32 = 12.0;
const TEXT_XS_LINE: f32 = 16.0;
const CARD_INSET: f32 = 21.0;
const ROW_HEIGHT: f32 = 32.0;
const PREVIEW_PANE: f32 = 384.0;
const PREVIEW_HEIGHT: f32 = 252.0;
const TAB_STRIP_HEIGHT: f32 = 30.0;
const ACTIVE_TAB_HEIGHT: f32 = 26.0;
const CODE_PERIOD: f32 = 18.0;
const CELL: f32 = 12.0;
const CELL_GAP: f32 = 4.0;
const CELL_COLUMNS: usize = 8;
const TOGGLE: f32 = 24.0;
const NARROW_ROW: f32 = 250.0;
const TOOLTIP_FRAMES: usize = 30;
const PIXEL: f32 = 0.5;
const TOLERANCE: f32 = 0.1;

fn ready(query: &str) -> (Fixture, Editor) {
    let mut fixture = Fixture::new();
    register_weights(&fixture.context);
    let theme = theme_actions::theme_get(&fixture.state, "taide-dark".into()).unwrap();
    crate::ui_tokens::Tokens::new(&theme)
        .unwrap()
        .store(&fixture.context);
    let mut editor = fixture.editor();
    fixture.ready(&mut editor);
    editor.search = query.into();
    (fixture, editor)
}

fn settle(fixture: &mut Fixture, editor: &mut Editor) -> (Output, egui::FullOutput) {
    fixture.frame(editor, Vec::new());
    fixture.frame(editor, Vec::new())
}

fn assert_near(actual: f32, expected: f32, what: &str) {
    assert!(
        (actual - expected).abs() <= TOLERANCE,
        "{what}: {actual}, expected {expected}"
    );
}

fn message_of(fixture: &Fixture, key: &str) -> String {
    message(&fixture.locale, key, &[])
}

fn preview_box(drawing: &egui::FullOutput, appearance: &Appearance) -> egui::epaint::RectShape {
    boxes(drawing)
        .into_iter()
        .find(|shape| {
            shape.rect.left() > SCREEN[0] - PREVIEW_PANE
                && shape.stroke.color == appearance.border
                && shape.rect.height() > PREVIEW_HEIGHT / 2.0
        })
        .expect("the preview box")
}

#[test]
fn 머리_줄은_원본처럼_64px이고_이름_입력은_198x30_medium이며_요소_사이는_12px다() {
    let (mut fixture, mut editor) = ready("");
    let (output, drawing) = settle(&mut fixture, &mut editor);
    let back = target(&output, "back");
    let name = target(&output, "name");
    assert_near(back.left(), HEADER_LEFT, "back left");
    assert_near(name.left(), back.right() + GAP_3, "name left");
    assert_near(name.width(), NAME_SIZE.x, "name width");
    assert_near(name.height(), NAME_SIZE.y, "name height");
    assert_near(name.center().y, HEADER_HEIGHT / 2.0, "name middle");
    let shape = bordered(&drawing, name);
    assert_eq!(shape.corner_radius, RADIUS_4);
    assert_eq!(shape.stroke.color, fixture.appearance.input_border);
    let value = text_in(&drawing, "Native copy", name);
    assert_eq!(value.family(), MEDIUM_FAMILY);
    assert_eq!(value.format().font_id.size, TEXT_SM);
    assert_near(value.rect.left(), name.left() + INPUT_INSET_X, "name text");
    let count = message(
        &fixture.locale,
        "themeEditor.changedCount",
        &[("count", "0")],
    );
    let count = text(&drawing, &count);
    assert_near(count.rect.left(), name.right() + GAP_3, "count left");
    assert_eq!(count.format().line_height, Some(TEXT_XS_LINE));
    let line = shapes(&drawing)
        .into_iter()
        .find_map(|shape| match shape {
            egui::Shape::LineSegment { points, stroke }
                if stroke.color == fixture.appearance.border && points[0].y == points[1].y =>
            {
                Some(points[0].y)
            }
            _ => None,
        })
        .expect("the header border");
    assert_near(line, HEADER_HEIGHT + 0.5, "header border");
    let search = target(&output, "search");
    assert_near(search.top(), HEADER_HEIGHT + 1.0 + GAP_4, "search top");
    fixture.frame(&mut editor, click(name));
    let (_, drawing) = settle(&mut fixture, &mut editor);
    let shape = bordered(&drawing, name);
    assert_eq!(shape.corner_radius, RADIUS_4);
    assert_eq!(
        shape.stroke.color,
        color(
            &theme_actions::theme_get(&fixture.state, "taide-dark".into()).unwrap(),
            "app.focusBorder"
        )
        .unwrap()
    );
}

#[test]
fn 토큰_검색은_원본_w_full_px_2_py_1처럼_26px이고_카드는_16px_아래에서_시작한다() {
    let (mut fixture, mut editor) = ready("");
    let (output, drawing) = settle(&mut fixture, &mut editor);
    let search = target(&output, "search");
    assert_near(search.height(), SEARCH_HEIGHT, "search height");
    assert_near(
        search.width(),
        SCREEN[0] - PREVIEW_PANE - HEADER_LEFT * 2.0,
        "search width",
    );
    assert_eq!(bordered(&drawing, search).corner_radius, RADIUS_4);
    let hint = text(
        &drawing,
        &message_of(&fixture, "themeEditor.searchTokensPlaceholder"),
    );
    assert_near(hint.rect.left(), search.left() + INPUT_INSET_X, "hint left");
    assert_eq!(
        hint.color,
        crate::ui_tokens::Tokens::resolve(&fixture.context).placeholder()
    );
    let title = text(&drawing, &message_of(&fixture, "themeEditor.ns.app"));
    assert_near(
        title.rect.top(),
        search.bottom() + GAP_4 + CARD_INSET,
        "first card title",
    );
}

#[test]
fn 카드는_원본_settings_section처럼_제목_아래_16px이고_행의_주기는_44px이며_색_버튼은_안쪽_끝에_붙는다()
 {
    let (mut fixture, mut editor) = ready("");
    let (output, drawing) = settle(&mut fixture, &mut editor);
    let title = text(&drawing, &message_of(&fixture, "themeEditor.ns.app"));
    assert_eq!(title.family(), SEMIBOLD_FAMILY);
    assert_eq!(title.format().font_id.size, TEXT_SM);
    assert_eq!(title.format().line_height, Some(TEXT_SM_LINE));
    let card = Rect::from_min_max(
        title.rect.min - vec2(CARD_INSET, CARD_INSET),
        pos2(target(&output, "search").right(), f32::INFINITY),
    );
    let first = title.rect.bottom() + GAP_4;
    for (index, token) in ["background", "foreground", "border"].iter().enumerate() {
        let trigger = target(&output, &format!("picker-Colors-app.{token}-0"));
        let row = first + index as f32 * (ROW_HEIGHT + GAP_3);
        assert_near(trigger.center().y, row + ROW_HEIGHT / 2.0, token);
        assert_near(trigger.right(), card.right() - CARD_INSET, token);
        let label = text_in(
            &drawing,
            token,
            Rect::from_x_y_ranges(card.x_range(), trigger.y_range()),
        );
        assert_near(label.rect.left(), title.rect.left(), token);
        assert_eq!(label.format().line_height, Some(TEXT_XS_LINE), "{token}");
        assert!((label.rect.center().y - trigger.center().y).abs() <= PIXEL);
    }
    let has_shadow = boxes(&drawing)
        .iter()
        .any(|shape| shape.blur_width > 0.0 && shape.rect.width() >= card.width());
    assert!(has_shadow, "the shadow-sm of the card");
}

#[test]
fn 바뀐_토큰은_medium이고_굵게_지정한_구문은_목록과_미리보기에서_bold다() {
    let (mut fixture, mut editor) = ready("accent");
    let draft = editor.draft.as_mut().unwrap();
    draft
        .set_color(ColorDomain::Colors, "app.accent", "#ff0000".into())
        .unwrap();
    let (output, drawing) = settle(&mut fixture, &mut editor);
    let row = target(&output, "picker-Colors-app.accent-0").y_range();
    let label = text_in(
        &drawing,
        "accent",
        Rect::from_x_y_ranges(0.0..=SCREEN[0], row),
    );
    assert_eq!(label.family(), MEDIUM_FAMILY);
    editor.search = "keyword".into();
    for (is_bold, expected) in [(true, BOLD_FAMILY), (false, MEDIUM_FAMILY)] {
        let base = editor.draft.as_ref().unwrap().base().syntax["keyword"].bold;
        let patch = SyntaxPatch {
            bold: Some(is_bold),
            italic: Some(base == is_bold),
            ..Default::default()
        };
        editor
            .draft
            .as_mut()
            .unwrap()
            .set_syntax("keyword", patch)
            .unwrap();
        let (output, drawing) = settle(&mut fixture, &mut editor);
        let row = target(&output, "bold-keyword").y_range();
        let token = text_in(
            &drawing,
            "keyword",
            Rect::from_x_y_ranges(0.0..=SCREEN[0] - PREVIEW_PANE, row),
        );
        assert_eq!(token.family(), expected, "bold {is_bold}");
        let keyword = texts(&drawing)
            .into_iter()
            .find(|text| text.value.starts_with("const"))
            .expect("the preview code");
        let family = keyword.family();
        if is_bold {
            assert_eq!(family, CODE_BOLD_FAMILY);
        } else {
            assert_eq!(keyword.format().font_id.family, egui::FontFamily::Monospace);
        }
    }
    let title = text(
        &drawing_of(&mut fixture, &mut editor),
        &message_of(&fixture, "themeEditor.previewTitle"),
    );
    assert_eq!(title.family(), MEDIUM_FAMILY);
}

fn drawing_of(fixture: &mut Fixture, editor: &mut Editor) -> egui::FullOutput {
    settle(fixture, editor).1
}

#[test]
fn 굵게와_기울임_버튼은_원본처럼_배경이_없고_hover에도_그대로이며_켜지면_item_active다() {
    let (mut fixture, mut editor) = ready("keyword");
    for is_on in [false, true] {
        let patch = SyntaxPatch {
            bold: Some(is_on),
            italic: Some(is_on),
            ..Default::default()
        };
        editor
            .draft
            .as_mut()
            .unwrap()
            .set_syntax("keyword", patch)
            .unwrap();
        for is_hovered in [false, true] {
            let (output, _) = settle(&mut fixture, &mut editor);
            for (key, abbreviation, family, is_italic) in [
                (
                    "bold-keyword",
                    "themeEditor.boldAbbreviation",
                    BOLD_FAMILY.to_owned(),
                    false,
                ),
                (
                    "italic-keyword",
                    "themeEditor.italicAbbreviation",
                    egui::FontFamily::Proportional.to_string(),
                    true,
                ),
            ] {
                let rect = target(&output, key);
                fixture.frame(
                    &mut editor,
                    vec![if is_hovered {
                        egui::Event::PointerMoved(rect.center())
                    } else {
                        egui::Event::PointerGone
                    }],
                );
                let drawing = drawing_of(&mut fixture, &mut editor);
                let what = format!("{key} on {is_on} hovered {is_hovered}");
                assert_eq!(rect.size(), vec2(TOGGLE, TOGGLE), "{what}");
                let shape = bordered(&drawing, rect);
                let fill = if is_on {
                    fixture.appearance.active
                } else {
                    Color32::TRANSPARENT
                };
                assert_eq!(shape.fill, fill, "{what}");
                assert_eq!(shape.stroke.color, fixture.appearance.border, "{what}");
                assert_eq!(shape.corner_radius, RADIUS_4, "{what}");
                let letter = text_in(&drawing, &message_of(&fixture, abbreviation), rect);
                assert_eq!(letter.family(), family, "{what}");
                assert_eq!(letter.format().italics, is_italic, "{what}");
                assert_eq!(letter.format().font_id.size, TEXT_XS, "{what}");
                assert_eq!(letter.color, fixture.appearance.foreground, "{what}");
                assert!((letter.rect.center() - rect.center()).abs().max_elem() <= PIXEL);
            }
        }
        fixture.frame(&mut editor, vec![egui::Event::PointerGone]);
    }
}

#[test]
fn 미리보기는_원본_간격과_252px_상자_안에_탭_줄과_코드와_색_칸을_그린다() {
    let (mut fixture, mut editor) = ready("");
    let drawing = drawing_of(&mut fixture, &mut editor);
    let pane = SCREEN[0] - PREVIEW_PANE + 1.0;
    let title = text(&drawing, &message_of(&fixture, "themeEditor.previewTitle"));
    let hint = text(
        &drawing,
        &message_of(&fixture, "themeEditor.livePreviewHint"),
    );
    assert_near(title.rect.left(), pane + GAP_4, "preview title left");
    assert_near(
        title.rect.top(),
        HEADER_HEIGHT + 1.0 + GAP_4,
        "preview title top",
    );
    assert_near(hint.rect.top(), title.rect.bottom() + 8.0, "hint top");
    let outer = preview_box(&drawing, &fixture.appearance).rect;
    assert_near(outer.top(), hint.rect.bottom() + GAP_3, "box top");
    assert_near(outer.left(), pane + GAP_4, "box left");
    assert_near(outer.right(), SCREEN[0] - GAP_4, "box right");
    assert_near(outer.height(), PREVIEW_HEIGHT, "box height");
    let inner = outer.shrink(1.0);
    let theme = editor.preview().unwrap();
    let fill = |key: &str| color(&theme, key).unwrap();
    let find = |color: Color32, height: f32| {
        boxes(&drawing)
            .into_iter()
            .find(|shape| {
                outer.contains_rect(shape.rect)
                    && shape.fill == color
                    && (shape.rect.height() - height).abs() <= TOLERANCE
            })
            .unwrap_or_else(|| panic!("no {height}px box of {color:?}"))
    };
    let strip = find(fill("tabBar.background"), TAB_STRIP_HEIGHT);
    assert_near(strip.rect.top(), inner.top(), "tab strip top");
    assert_near(strip.rect.width(), inner.width(), "tab strip width");
    let tab = find(fill("tabBar.tabActiveIndicator"), ACTIVE_TAB_HEIGHT);
    assert_near(
        tab.rect.bottom(),
        strip.rect.bottom(),
        "the tab sits on the editor",
    );
    assert_eq!((tab.corner_radius.nw, tab.corner_radius.ne), (4, 4));
    let lines = texts(&drawing)
        .into_iter()
        .filter(|text| outer.contains(text.rect.center()) && text.format().font_id.size == TEXT_XS)
        .map(|text| (text.value, text.rect))
        .collect::<Vec<_>>();
    let code = |prefix: &str| {
        lines
            .iter()
            .find(|(value, _)| value.trim_start().starts_with(prefix))
            .unwrap_or_else(|| panic!("{prefix} in {lines:?}"))
            .1
    };
    let first = code("const").top();
    assert_near(first, strip.rect.bottom() + GAP_3, "first code line");
    for (index, prefix) in ["const", "function", "@decorator", "//", "return", "}"]
        .into_iter()
        .enumerate()
    {
        assert_near(
            code(prefix).top(),
            first + index as f32 * CODE_PERIOD,
            prefix,
        );
        assert_near(code(prefix).height(), TEXT_XS_LINE, prefix);
    }
    let cells = boxes(&drawing)
        .into_iter()
        .filter(|shape| {
            outer.contains_rect(shape.rect)
                && shape.rect.size() == vec2(CELL, CELL)
                && shape.corner_radius == RADIUS_4
        })
        .map(|shape| shape.rect)
        .collect::<Vec<_>>();
    assert_eq!(cells.len(), CELL_COLUMNS * 2);
    let content = inner.width() - GAP_3 * 2.0;
    let gaps = (CELL_COLUMNS - 1) as f32 * CELL_GAP;
    let period = (content - gaps) / CELL_COLUMNS as f32 + CELL_GAP;
    for (index, cell) in cells.iter().enumerate() {
        let column = (index % CELL_COLUMNS) as f32;
        let row = (index / CELL_COLUMNS) as f32;
        let left = inner.left() + GAP_3 + column * period;
        assert!(
            (cell.left() - left).abs() <= PIXEL,
            "{index} {cell:?} {left}"
        );
        assert_near(
            cell.top(),
            cells[0].top() + row * (CELL + CELL_GAP),
            "cell row",
        );
    }
    assert_near(
        cells[CELL_COLUMNS * 2 - 1].bottom(),
        inner.bottom() - 8.0,
        "the cells end inside the terminal padding",
    );
}

#[test]
fn 줄어든_토큰_이름에_포인터를_올려도_원본처럼_도움말이_뜨지_않는다() {
    let context = egui::Context::default();
    let name = "a very long token name that never fits ".repeat(4);
    let mut time = 0.0;
    let mut draw = |events: Vec<egui::Event>| {
        time += FRAME_TIME;
        let mut output = context.run_ui(
            egui::RawInput {
                screen_rect: Some(screen(SCREEN)),
                time: Some(time),
                events,
                ..Default::default()
            },
            |ui| {
                leading_label(ui, vec2(NARROW_ROW, TOGGLE), name.as_str());
            },
        );
        output.textures_delta.clear();
        output
    };
    let label = text(&draw(Vec::new()), &name);
    assert!(label.is_elided);
    draw(vec![egui::Event::PointerMoved(label.rect.center())]);
    let mut drawing = draw(Vec::new());
    for _ in 0..TOOLTIP_FRAMES {
        drawing = draw(Vec::new());
    }
    assert_eq!(
        texts(&drawing)
            .iter()
            .filter(|text| text.value == name)
            .count(),
        1
    );
}

#[test]
fn 테마_편집기의_줄_높이가_있는_글은_줄_상자_가운데이고_스크롤_끝은_흐려지지_않는다() {
    let (mut fixture, mut editor) = ready("");
    let drawing = drawing_of(&mut fixture, &mut editor);
    let findings = line_box_findings(&drawing, screen(SCREEN));
    assert!(findings.is_empty(), "{findings:#?}");
    assert!(!has_edge_fade(&drawing, screen(SCREEN)));
}

#[test]
fn 굵게_버튼과_색_버튼은_원본_focus_visible처럼_키보드_초점에만_테두리를_그린다() {
    let (mut fixture, mut editor) = ready("keyword");
    let (output, _) = settle(&mut fixture, &mut editor);
    let focus = fixture.appearance.focus;
    let trigger = editor.pickers[&PickerKey::Syntax("keyword".into())].input_traces()[0].unwrap();
    let toggle = output
        .traces
        .iter()
        .find(|trace| trace.0 == "bold-keyword")
        .map(|trace| (trace.1, trace.2))
        .unwrap();
    for (id, rect) in [toggle, trigger] {
        fixture
            .context
            .memory_mut(|memory| memory.request_focus(id));
        let has_outline = |drawing: &egui::FullOutput| {
            boxes(drawing)
                .iter()
                .any(|shape| shape.stroke.color == focus && shape.rect == rect)
        };
        assert!(has_outline(&drawing_of(&mut fixture, &mut editor)));
        fixture
            .context
            .memory_mut(|memory| memory.surrender_focus(id));
        assert!(!has_outline(&drawing_of(&mut fixture, &mut editor)));
    }
    fixture.frame(&mut editor, click(toggle.1));
    let drawing = drawing_of(&mut fixture, &mut editor);
    assert!(
        !boxes(&drawing)
            .iter()
            .any(|shape| shape.stroke.color == focus && shape.rect == toggle.1)
    );
}

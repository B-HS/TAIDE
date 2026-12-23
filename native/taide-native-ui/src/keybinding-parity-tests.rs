use super::*;
use crate::button_audit::line_box_findings;
use crate::font_families::SEMIBOLD_FAMILY;
use crate::settings_view::paint_probe::{
    bordered, boxes, has_edge_fade, is_near, register_weights, screen, text, text_in, texts,
};
use egui::{Rect, pos2, vec2};

const DIALOG_WIDTH: f32 = 768.0;
const DIALOG_INSET: f32 = 25.0;
const GAP_4: f32 = 16.0;
const TITLE_HEIGHT: f32 = 18.0;
const SEARCH_HEIGHT: f32 = 29.5;
const BODY_SIZE: f32 = 13.0;
const BODY_LINE: f32 = 19.5;
const INPUT_INSET_X: f32 = 9.0;
const PILL_HEIGHT: f32 = 22.0;
const DETAIL_SIZE: f32 = 10.0;
const DETAIL_LINE: f32 = 15.0;
const TEXT_XS: f32 = 12.0;
const TEXT_XS_LINE: f32 = 16.0;
const WIDE_TRACKING: f32 = 0.25;
const ROW_DETAIL_LINE: f32 = 10.0 * 4.0 / 3.0;
const LIST_PADDING_RIGHT: f32 = 8.0;
const ROW_CHROME_Y: f32 = 14.0;
const ROW_GAP_Y: f32 = 4.0;
const ROW_INSET_X: f32 = 13.0;
const COLUMN_GAP: f32 = 12.0;
const RADIUS: egui::CornerRadius = egui::CornerRadius::same(4);
const BADGE_HEIGHT: f32 = ROW_DETAIL_LINE + 4.0;
const CAPTURE_HEIGHT: f32 = 26.0;
const WARNING_ICON: f32 = 12.0;
const EMPTY_PADDING: f32 = 16.0;
const RETINA: f32 = 2.0;
const PIXEL: f32 = 0.5;
const HALF_PIXEL: f32 = 0.1;
const WHEN_ROW: &str = "toggle-zen-mode";
const TOOLTIP_SECONDS: f64 = 3.0;
const LONG_KEY: &str = r#"[{"actionId":"font-size-up","key":"s","mods":["mod"]}]"#;

struct Scene {
    context: egui::Context,
    locale: ResolvedLocale,
    editor: Editor,
    time: f64,
    overrides: Option<&'static str>,
    pixels_per_point: f32,
}

impl Scene {
    fn new(query: &str) -> Self {
        let context = egui::Context::default();
        context.enable_accesskit();
        register_weights(&context);
        let theme = theme();
        Tokens::new(&theme).unwrap().store(&context);
        let mut editor = Editor::new(&theme, "en-US", true).unwrap();
        editor.open(&context);
        editor.query = query.into();
        Self {
            context,
            locale: locale("en"),
            editor,
            time: 0.0,
            overrides: None,
            pixels_per_point: 1.0,
        }
    }

    fn draw(&mut self, events: Vec<Event>) -> egui::FullOutput {
        self.time += INPUT_FRAME_TIME;
        let mut input = raw(events);
        input.time = Some(self.time);
        input
            .viewports
            .entry(input.viewport_id)
            .or_default()
            .native_pixels_per_point = Some(self.pixels_per_point);
        frame(
            &mut self.editor,
            &self.context,
            &self.locale,
            input,
            self.overrides,
            true,
        )
        .1
    }

    fn settle(&mut self) -> egui::FullOutput {
        self.draw(Vec::new());
        self.draw(Vec::new());
        self.draw(Vec::new())
    }

    fn message(&self, key: &str) -> String {
        message(&self.locale, key, &[])
    }

    fn content(&self) -> Rect {
        let height = SCREEN[1] * 0.7;
        Rect::from_center_size(
            screen(SCREEN).center(),
            vec2(DIALOG_WIDTH, height) - vec2(DIALOG_INSET, DIALOG_INSET) * 2.0,
        )
    }

    fn search_row(&self) -> Rect {
        let content = self.content();
        Rect::from_min_size(
            pos2(content.left(), content.top() + TITLE_HEIGHT + GAP_4),
            vec2(content.width(), SEARCH_HEIGHT),
        )
    }

    fn list_top(&self) -> f32 {
        self.search_row().bottom()
            + GAP_4
            + PILL_HEIGHT
            + GAP_4
            + DETAIL_LINE
            + GAP_4
            + DETAIL_LINE
            + GAP_4
    }

    fn label(&self, id: &str) -> String {
        row_label(&self.editor, &self.locale, id)
    }

    fn row_box(&self, drawing: &egui::FullOutput, id: &str) -> egui::epaint::RectShape {
        let label = text(drawing, &self.label(id)).rect.center();
        boxes(drawing)
            .into_iter()
            .filter(|shape| {
                shape.stroke.color == self.editor.appearance.border
                    && shape.rect.contains(label)
                    && shape.rect.height() < SCREEN[1] * 0.3
            })
            .max_by(|a, b| a.rect.width().total_cmp(&b.rect.width()))
            .expect("the border of a row")
    }
}

fn assert_near(actual: f32, expected: f32, what: &str) {
    assert!(
        (actual - expected).abs() <= HALF_PIXEL,
        "{what}: {actual}, expected {expected}"
    );
}

#[test]
fn 제목은_원본_dialog_title처럼_semibold_18px_줄_18이다() {
    let mut scene = Scene::new("");
    let drawing = scene.settle();
    let title = text(&drawing, &scene.message("settings.keymapEditorTitle"));
    assert_eq!(title.family(), SEMIBOLD_FAMILY);
    assert_eq!(title.format().font_id.size, TITLE_HEIGHT);
    assert_eq!(title.format().line_height, Some(TITLE_HEIGHT));
    assert_near(title.rect.top(), scene.content().top(), "title top");
}

#[test]
fn 검색_입력은_원본_px_2_py_1_rounded_sm처럼_29_5px이고_초점과_hover에도_모서리가_같다() {
    let mut scene = Scene::new("");
    let focused = scene.settle();
    let row = scene.search_row();
    let id = scene.editor.search_focus.unwrap();
    let rect = scene.context.read_response(id).unwrap().rect;
    assert_near(rect.top(), row.top(), "input top");
    assert!((rect.height() - SEARCH_HEIGHT).abs() <= PIXEL, "{rect:?}");
    let shape = bordered(&focused, rect);
    assert_eq!(shape.corner_radius, RADIUS);
    assert_eq!(shape.stroke.color, scene.editor.appearance.focus);
    scene
        .context
        .memory_mut(|memory| memory.surrender_focus(id));
    let resting = scene.draw(vec![Event::PointerGone]);
    let shape = bordered(&resting, rect);
    assert_eq!(
        (shape.corner_radius, shape.stroke.color),
        (RADIUS, scene.editor.appearance.input_border)
    );
    let hovered = scene.draw(vec![Event::PointerMoved(rect.center())]);
    let shape = bordered(&hovered, rect);
    assert_eq!(
        (shape.corner_radius, shape.stroke.color),
        (RADIUS, scene.editor.appearance.input_border)
    );
    let hint = text_in(
        &resting,
        &scene.message("settings.keymapSearchPlaceholder"),
        rect,
    );
    assert_eq!(hint.format().font_id.size, BODY_SIZE);
    assert_near(hint.rect.left(), rect.left() + INPUT_INSET_X, "hint left");
    assert!((hint.rect.center().y - rect.center().y).abs() <= PIXEL);
    assert_eq!(hint.color, Tokens::resolve(&scene.context).placeholder());
    let button = text(&resting, &scene.message("settings.keymapSearchByKey"));
    assert!((button.rect.center().y - rect.center().y).abs() <= PIXEL);
}

#[test]
fn 키로_검색_상자는_원본_text_left_font_mono처럼_검색_입력과_같은_자리에서_왼쪽부터_쓴다() {
    let mut scene = Scene::new("");
    scene.pixels_per_point = RETINA;
    scene.settle();
    let input = scene
        .context
        .read_response(scene.editor.search_focus.unwrap())
        .unwrap()
        .rect;
    scene.editor.capture.toggle_search();
    scene.editor.focus_next = true;
    let drawing = scene.settle();
    let capture = scene
        .context
        .read_response(scene.editor.capture_focus.unwrap())
        .unwrap()
        .rect;
    assert!(is_near(capture, input), "{capture:?} {input:?}");
    let shape = bordered(&drawing, capture);
    assert_eq!(shape.corner_radius, RADIUS);
    assert_eq!(shape.fill, scene.editor.appearance.active);
    let prompt = text(&drawing, &scene.message("settings.keymapCapturePrompt"));
    assert_eq!(prompt.format().font_id, egui::FontId::monospace(BODY_SIZE));
    assert_eq!(prompt.format().line_height, Some(BODY_LINE));
    assert_near(prompt.rect.left(), capture.left() + INPUT_INSET_X, "prompt");
    assert_near(prompt.rect.center().y, capture.center().y, "prompt middle");
}

#[test]
fn 필터_단추와_inspector와_열_머리는_원본_줄_높이와_자간으로_16px씩_떨어진다() {
    let mut scene = Scene::new("");
    let drawing = scene.settle();
    let content = scene.content();
    let pills_top = scene.search_row().bottom() + GAP_4;
    let count = scene
        .editor
        .rows
        .iter()
        .filter(|row| row.is_unassigned())
        .count();
    let label = text(
        &drawing,
        &format!(
            "{} ({count})",
            scene.message("settings.keymapUnassignedFilter")
        ),
    );
    let pill = boxes(&drawing)
        .into_iter()
        .find(|shape| {
            shape.stroke.color == scene.editor.appearance.border
                && shape.rect.contains(label.rect.center())
                && shape.rect.height() < TEXT_XS_LINE * 2.0
        })
        .expect("the pill");
    assert_near(pill.rect.top(), pills_top, "pill top");
    assert_near(pill.rect.height(), PILL_HEIGHT, "pill height");
    assert_near(
        label.rect.left(),
        pill.rect.left() + INPUT_INSET_X,
        "pill text",
    );
    assert_near(
        label.rect.right(),
        pill.rect.right() - INPUT_INSET_X,
        "pill text end",
    );
    assert_eq!(
        label.format().line_height.map(f32::round),
        Some(TEXT_XS_LINE)
    );
    let inspector_top = pills_top + PILL_HEIGHT + GAP_4;
    let inspector = text(
        &drawing,
        &scene
            .message("settings.keymapInspectorTitle")
            .to_uppercase(),
    );
    assert_near(inspector.rect.top(), inspector_top, "inspector top");
    let header_top = inspector_top + DETAIL_LINE + GAP_4;
    for (key, is_wide) in [
        ("settings.keymapInspectorTitle", true),
        ("settings.keymapCommandColumn", true),
        ("settings.keymapKeyColumn", true),
        ("settings.keymapSourceColumn", true),
        ("settings.keymapInspectorEmpty", false),
    ] {
        let value = scene.message(key);
        let value = if is_wide { value.to_uppercase() } else { value };
        let line = text(&drawing, &value);
        assert_eq!(line.format().font_id.size, DETAIL_SIZE, "{key}");
        assert_eq!(line.format().line_height, Some(DETAIL_LINE), "{key}");
        assert_eq!(
            line.format().extra_letter_spacing,
            if is_wide { WIDE_TRACKING } else { 0.0 },
            "{key}"
        );
    }
    let command = text(
        &drawing,
        &scene.message("settings.keymapCommandColumn").to_uppercase(),
    );
    assert_near(
        command.rect.left(),
        content.left() + COLUMN_GAP,
        "command column",
    );
    assert_near(command.rect.top(), header_top, "column header top");
    let source = text(
        &drawing,
        &scene.message("settings.keymapSourceColumn").to_uppercase(),
    );
    assert_near(
        source.rect.right(),
        content.right() - COLUMN_GAP,
        "source column",
    );
    assert_near(
        scene.list_top(),
        header_top + DETAIL_LINE + GAP_4,
        "list top",
    );
}

#[test]
fn 결과가_없으면_원본처럼_위아래_16px를_두고_가운데에_12px로_안내한다() {
    let mut scene = Scene::new("synthetic-no-matching-row");
    let drawing = scene.settle();
    let empty = text(&drawing, &scene.message("settings.keymapNoResults"));
    assert_eq!(empty.format().font_id.size, TEXT_XS);
    assert_eq!(empty.format().line_height, Some(TEXT_XS_LINE));
    assert_eq!(empty.color, scene.editor.appearance.muted);
    assert!((empty.rect.center().x - scene.content().center().x).abs() <= PIXEL);
    assert!((empty.rect.top() - scene.list_top() - EMPTY_PADDING).abs() <= PIXEL);
}

#[test]
fn 행은_원본_grid처럼_오른쪽_8px를_비운_폭을_채우고_열의_세로_가운데가_같다() {
    let mut scene = Scene::new("");
    let drawing = scene.settle();
    let content = scene.content();
    let visible = scene
        .editor
        .inspection_visible_row_ids(&scene.locale)
        .into_iter()
        .map(str::to_owned)
        .collect::<Vec<_>>();
    let mut top = scene.row_box(&drawing, &visible[0]).rect.top();
    assert!((top - scene.list_top()).abs() <= PIXEL, "list top {top}");
    let mut has_when = false;
    for id in visible.iter().take(6) {
        let row = scene
            .editor
            .rows
            .iter()
            .find(|row| row.id == *id)
            .unwrap()
            .clone();
        let shape = scene.row_box(&drawing, id);
        assert_eq!(shape.corner_radius, RADIUS, "{id}");
        assert_near(shape.rect.left(), content.left(), id);
        assert_near(shape.rect.right(), content.right() - LIST_PADDING_RIGHT, id);
        assert_near(shape.rect.top(), top, id);
        let is_conflicted = ConflictIndex::new(&scene.editor.rows, true)
            .find(&row)
            .is_some();
        has_when |= row.when.is_some();
        let lines = TEXT_XS_LINE
            + row
                .when
                .as_ref()
                .map_or(0.0, |_| LABEL_GAP + ROW_DETAIL_LINE)
            + if is_conflicted {
                LABEL_GAP + ICON_BUTTON_SIZE
            } else {
                0.0
            };
        let expected = ROW_CHROME_Y + lines.max(ICON_BUTTON_SIZE);
        assert_near(shape.rect.height(), expected, id);
        top += expected + ROW_GAP_Y;
        let center = shape.rect.center().y;
        for value in [
            scene.message("settings.keymapSourceDefault"),
            scene.message("settings.keymapChange"),
        ] {
            let line = text_in(&drawing, &value, shape.rect);
            assert!(
                (line.rect.center().y - center).abs() <= PIXEL,
                "{id} {value} {:?} {center}",
                line.rect
            );
        }
        let name = text_in(&drawing, &label(&row, &scene.locale), shape.rect);
        assert_eq!(name.format().line_height, Some(TEXT_XS_LINE), "{id}");
        assert_near(name.rect.left(), shape.rect.left() + ROW_INSET_X, id);
        if let Some(when) = &row.when {
            let detail = text_in(&drawing, when, shape.rect);
            assert_near(detail.rect.top(), name.rect.bottom() + 2.0, id);
            assert_eq!(detail.format().line_height, Some(ROW_DETAIL_LINE), "{id}");
        } else if !is_conflicted {
            assert!((name.rect.center().y - center).abs() <= PIXEL, "{id}");
        }
    }
    assert!(has_when, "{visible:?}");
    let mut scene = Scene::new(CONFLICT_ROW);
    let drawing = scene.settle();
    let row = scene.row_box(&drawing, CONFLICT_ROW).rect;
    let unbind = icon_position(
        &drawing,
        scene.editor.icons.texture_id(Icon::Unbind).unwrap(),
    );
    assert_near(
        unbind.x + ICON_BUTTON_SIZE / 2.0,
        row.right() - ROW_INSET_X,
        "the last button ends inside the row",
    );
}

#[test]
fn 충돌_경고는_원본_gap_1처럼_아이콘과_글과_해제_버튼이_4px씩_이어진다() {
    let mut scene = Scene::new(CONFLICT_ROW);
    scene.overrides = Some(LONG_KEY);
    let drawing = scene.settle();
    let row = scene.row_box(&drawing, CONFLICT_ROW).rect;
    let name = text_in(&drawing, &scene.label(CONFLICT_ROW), row);
    let warning = message(
        &scene.locale,
        "settings.keymapConflictWarning",
        &[("action", &scene.label(CONFLICT_OWNER))],
    );
    let warning = text(&drawing, &warning);
    let icon = icon_position(
        &drawing,
        scene.editor.icons.texture_id(Icon::Warning).unwrap(),
    );
    assert_near(
        icon.x - WARNING_ICON / 2.0,
        name.rect.left(),
        "warning icon",
    );
    assert_near(
        warning.rect.left(),
        name.rect.left() + WARNING_ICON + CONTROL_GAP,
        "warning text",
    );
    assert!(!warning.is_elided);
    let resolve = text_in(&drawing, &scene.message("settings.keymapUnbind"), row);
    assert_near(
        resolve.rect.left(),
        warning.rect.right() + CONTROL_GAP + BUTTON_PADDING,
        "resolve button",
    );
    assert!((warning.rect.center().y - resolve.rect.center().y).abs() <= PIXEL);
    assert!((warning.rect.center().y - icon.y).abs() <= PIXEL);
    assert_near(
        warning.rect.center().y,
        name.rect.bottom() + LABEL_GAP + ICON_BUTTON_SIZE / 2.0,
        "warning line",
    );
    let badge = text_in(
        &drawing,
        &scene.message("settings.keymapConflictBadge"),
        row,
    );
    let shape = boxes(&drawing)
        .into_iter()
        .find(|shape| {
            shape.rect.contains(badge.rect.center()) && shape.rect.height() < TEXT_XS_LINE * 1.5
        })
        .expect("the badge");
    assert_eq!(shape.corner_radius, RADIUS);
    assert_near(shape.rect.height(), BADGE_HEIGHT, "badge height");
    assert_near(shape.rect.center().y, row.center().y, "badge middle");
}

#[test]
fn 입력을_기다리는_키_상자는_원본_px_2_py_1처럼_26px이고_행의_가운데다() {
    let mut scene = Scene::new(CONFLICT_ROW);
    scene.settle();
    scene.editor.capture.start_row(CONFLICT_ROW.into());
    scene.editor.focus_next = true;
    let drawing = scene.settle();
    let row = scene.row_box(&drawing, CONFLICT_ROW).rect;
    let capture = scene
        .context
        .read_response(scene.editor.capture_focus.unwrap())
        .unwrap()
        .rect;
    assert_near(capture.height(), CAPTURE_HEIGHT, "capture height");
    assert_near(capture.center().y, row.center().y, "capture middle");
    let shape = bordered(&drawing, capture);
    assert_eq!(shape.corner_radius, RADIUS);
    let prompt = text_in(
        &drawing,
        &scene.message("settings.keymapCapturePrompt"),
        capture,
    );
    assert_near(prompt.rect.left(), capture.left() + INPUT_INSET_X, "prompt");
}

#[test]
fn 줄어든_명령_이름에_포인터를_올려도_원본처럼_도움말이_뜨지_않는다() {
    let mut scene = Scene::new(WHEN_ROW);
    scene.settle();
    let name = "a very long command name that never fits ".repeat(8);
    let index = scene
        .editor
        .rows
        .iter()
        .position(|row| row.id == WHEN_ROW)
        .unwrap();
    scene.editor.rows[index].when = Some(name.clone());
    let drawing = scene.settle();
    let detail = text(&drawing, &name);
    assert!(detail.is_elided);
    scene.draw(vec![Event::PointerMoved(detail.rect.center())]);
    scene.time += TOOLTIP_SECONDS;
    scene.draw(Vec::new());
    scene.time += TOOLTIP_SECONDS;
    let drawing = scene.settle();
    assert_eq!(
        texts(&drawing)
            .iter()
            .filter(|text| text.value == name)
            .count(),
        1
    );
}

#[test]
fn 편집기의_줄_높이가_있는_글은_모두_줄_상자_가운데이고_목록의_끝은_흐려지지_않는다() {
    let mut scene = Scene::new("");
    crate::presentation::disable_scroll_fade(&scene.context);
    scene.pixels_per_point = RETINA;
    let drawing = scene.settle();
    let findings = line_box_findings(&drawing, screen(SCREEN));
    assert!(findings.is_empty(), "{findings:#?}");
    assert!(!has_edge_fade(&drawing, screen(SCREEN)));
}

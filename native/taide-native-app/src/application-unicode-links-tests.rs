use super::*;
use crate::application::inlay_hints_tests::{body_view, fixture_with_language, key, paint};
use crate::application::json_tests::{pointer_diagnosis, response_diagnosis, visible_overlays};
use crate::application::selection_ranges_tests::run_palette;
use taide_native_editor::view::{Selection, SelectionSet};

const DEADLINE: Duration = Duration::from_secs(10);
const POLL: Duration = Duration::from_millis(20);
const FRAME_SIZE: egui::Vec2 = egui::vec2(1000.0, 700.0);
const BORDER_WIDTH: f32 = 1.0;
const SETTLE_FRAMES: usize = 4;
const UNICODE_TEXT: &str = "const a = 1;\u{200b}\n// note\u{200b}\nlet b\u{a0}= 2;\n";
const LINK: &str = "https://example.com/docs";
const LINK_TEXT: &str = "// see https://example.com/docs.\nconst x = 1;\n";
const MANY_INVISIBLE: usize = 1001;
const INVISIBLE_BANNER: &str = "This document contains many invisible unicode characters";
const INVISIBLE_ACTION: &str = "Disable Invisible Highlight";
const DISABLE_INVISIBLE: &str =
    "monaco.editor.action.unicodeHighlight.disableHighlightingOfInvisibleCharacters";
const OPEN_LINK: &str = "monaco.editor.action.openLink";
const ZOOM_TEXT: &str = "row01\nrow02\n";
const ZOOM_IN: &str = "monaco.editor.action.fontZoomIn";
const ZOOM_RESET: &str = "monaco.editor.action.fontZoomReset";
const TWO_STEP_ZOOM: f32 = 1.2;
const LINE_TOLERANCE: f32 = 0.5;
const TOGGLE_TOOLBAR: &str = "monaco.editor.action.inlineSuggest.toggleAlwaysShowToolbar";
const NBSP_HOVER: &str = "The character U+00a0 is invisible.";
const HOVER_POINT_FRACTION: f32 = 0.25;
const TOOLTIP_SETTLE_SECONDS: f64 = 1.0;
const FILE_LINK_PREFIX: &str = "see ";

fn shapes(output: &egui::FullOutput) -> Vec<&egui::Shape> {
    let mut pending = output
        .shapes
        .iter()
        .map(|clipped| &clipped.shape)
        .collect::<Vec<_>>();
    let mut flat = Vec::new();
    while let Some(shape) = pending.pop() {
        match shape {
            egui::Shape::Vec(shapes) => pending.extend(shapes),
            shape => flat.push(shape),
        }
    }
    flat
}

fn borders(output: &egui::FullOutput, color: egui::Color32) -> usize {
    shapes(output)
        .into_iter()
        .filter(|shape| {
            matches!(shape, egui::Shape::Rect(rect)
                if rect.stroke.color == color && rect.stroke.width == BORDER_WIDTH)
        })
        .count()
}

fn underlines(output: &egui::FullOutput, color: egui::Color32) -> usize {
    shapes(output)
        .into_iter()
        .filter(|shape| {
            matches!(shape, egui::Shape::LineSegment { stroke, .. } if stroke.color == color)
        })
        .count()
}

fn text_rect(output: &egui::FullOutput, label: &str) -> Option<egui::Rect> {
    shapes(output).into_iter().find_map(|shape| match shape {
        egui::Shape::Text(text) if text.galley.text() == label => Some(text.visual_bounding_rect()),
        _ => None,
    })
}

fn opened_urls(output: &egui::FullOutput) -> Vec<String> {
    output
        .platform_output
        .commands
        .iter()
        .filter_map(|command| match command {
            egui::OutputCommand::OpenUrl(open) => Some(open.url.clone()),
            _ => None,
        })
        .collect()
}

fn frame(
    application: &mut NativeApplication,
    context: &egui::Context,
    events: Vec<egui::Event>,
    modifiers: egui::Modifiers,
) -> egui::FullOutput {
    frame_at(application, context, events, modifiers, None)
}

fn frame_at(
    application: &mut NativeApplication,
    context: &egui::Context,
    events: Vec<egui::Event>,
    modifiers: egui::Modifiers,
    time: Option<f64>,
) -> egui::FullOutput {
    eframe::App::logic(application, context, &mut eframe::Frame::_new_kittest());
    let mut output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, FRAME_SIZE)),
            events: std::iter::once(egui::Event::ModifiersChanged(modifiers))
                .chain(events)
                .collect(),
            time,
            ..Default::default()
        },
        |ui| eframe::App::ui(application, ui, &mut eframe::Frame::_new_kittest()),
    );
    output.textures_delta.clear();
    output
}

fn frame_until(
    application: &mut NativeApplication,
    context: &egui::Context,
    phase: &str,
    ready: impl Fn(&egui::FullOutput) -> bool,
) -> egui::FullOutput {
    frame_until_diagnosed(application, context, phase, ready, |_, _| String::new())
}

fn frame_until_diagnosed(
    application: &mut NativeApplication,
    context: &egui::Context,
    phase: &str,
    ready: impl Fn(&egui::FullOutput) -> bool,
    diagnose: impl Fn(&NativeApplication, &egui::FullOutput) -> String,
) -> egui::FullOutput {
    let deadline = std::time::Instant::now() + DEADLINE;
    loop {
        let output = frame(application, context, Vec::new(), egui::Modifiers::NONE);
        if ready(&output) {
            return output;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "{phase}; {}",
            diagnose(application, &output)
        );
        std::thread::sleep(POLL);
    }
}

fn painted_texts(output: &egui::FullOutput) -> Vec<String> {
    shapes(output)
        .into_iter()
        .filter_map(|shape| match shape {
            egui::Shape::Text(text) => Some(text.galley.text().to_owned()),
            _ => None,
        })
        .collect()
}

fn hover_diagnosis(
    application: &NativeApplication,
    context: &egui::Context,
    output: &egui::FullOutput,
    view: ViewId,
    point: egui::Pos2,
) -> String {
    let body = crate::editor_context_menu::body(context, view);
    let body_response = body.and_then(|body| response_diagnosis(context, body));
    let body_tooltip = body.map(|body| egui::Tooltip::was_tooltip_open_last_frame(context, body));
    let byte = application
        .editor_state
        .surface
        .links
        .geometry(view)
        .and_then(|geometry| geometry.content_byte_at(point));
    let documentation = (
        application
            .editor_state
            .editor_documentation
            .request(
                &application.store,
                view,
                crate::editor_documentation::Kind::Hover,
            )
            .is_some(),
        application
            .editor_state
            .editor_documentation
            .payload(
                &application.store,
                view,
                crate::editor_documentation::Kind::Hover,
            )
            .is_some(),
    );
    format!(
        "point={point:?}; {}; layer_at_point={:?}; body={body:?}; body_response(rect, hovered, contains, layer)={body_response:?}; body_tooltip_open_last_frame={body_tooltip:?}; popup_open={}; visible_overlays={:?}; byte_at_point={byte:?}; documentation(request, payload)={documentation:?}; painted={:?}",
        pointer_diagnosis(context),
        context.layer_id_at(point),
        egui::Popup::is_any_open(context),
        visible_overlays(context),
        painted_texts(output),
    )
}

fn focus_body(context: &egui::Context, view: ViewId) {
    let body = crate::editor_context_menu::body(context, view).unwrap();
    context.memory_mut(|memory| memory.request_focus(body));
}

#[test]
fn 실제_app_보이지_않는_문자는_테두리로_강조하고_주석_안은_숨기며_disable_명령으로_끈다() {
    #[cfg(target_os = "macos")]
    let _turn = crate::editor_typescript::tests::exclusive_engine_test();
    let mut fixture = fixture_with_language(UNICODE_TEXT, "ts");
    let context = fixture.context.clone();
    let path = fixture.path.clone();
    let application = fixture.application.as_mut().unwrap();
    let view = body_view(application, &path, &fixture.tab);
    let border = application
        .editor_state
        .editor_highlight_colors
        .unicode_border;
    frame_until(application, &context, "강조 두 개", |output| {
        borders(output, border) == 2
    });
    for _ in 0..SETTLE_FRAMES {
        let output = frame(application, &context, Vec::new(), egui::Modifiers::NONE);
        assert_eq!(borders(&output, border), 2);
    }
    let nbsp = UNICODE_TEXT.find('\u{a0}').unwrap();
    let rect = application
        .editor_state
        .surface
        .links
        .geometry(view)
        .and_then(|geometry| {
            geometry
                .range_rects(nbsp..nbsp + '\u{a0}'.len_utf8())
                .first()
                .copied()
        })
        .unwrap();
    let point = egui::pos2(
        rect.left() + rect.width() * HOVER_POINT_FRACTION,
        rect.center().y,
    );
    frame(
        application,
        &context,
        vec![egui::Event::PointerMoved(point)],
        egui::Modifiers::NONE,
    );
    let still = context.input(|input| input.time)
        + f64::from(context.global_style().interaction.tooltip_delay)
        + TOOLTIP_SETTLE_SECONDS;
    frame_at(
        application,
        &context,
        Vec::new(),
        egui::Modifiers::NONE,
        Some(still),
    );
    frame_until_diagnosed(
        application,
        &context,
        "unicode hover 문구",
        |output| text_rect(output, NBSP_HOVER).is_some(),
        |application, output| hover_diagnosis(application, &context, output, view, point),
    );
    frame(
        application,
        &context,
        vec![egui::Event::PointerGone],
        egui::Modifiers::NONE,
    );
    focus_body(&context, view);
    run_palette(application, &context, DISABLE_INVISIBLE);
    frame_until(application, &context, "invisible 끄기", |output| {
        borders(output, border) == 0
    });
}

#[test]
fn 실제_app_강조가_천개를_넘으면_배너를_띄우고_배너_버튼으로_끈다() {
    let text = format!("a{}\n", "\u{200b}a".repeat(MANY_INVISIBLE));
    let mut fixture = fixture_with_language(&text, "txt");
    let context = fixture.context.clone();
    let application = fixture.application.as_mut().unwrap();
    let border = application
        .editor_state
        .editor_highlight_colors
        .unicode_border;
    let shown = frame_until(application, &context, "배너", |output| {
        text_rect(output, INVISIBLE_BANNER).is_some()
    });
    assert_eq!(borders(&shown, border), 0);
    let action = text_rect(&shown, INVISIBLE_ACTION).unwrap().center();
    let click = vec![
        egui::Event::PointerMoved(action),
        egui::Event::PointerButton {
            pos: action,
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: egui::Modifiers::NONE,
        },
        egui::Event::PointerButton {
            pos: action,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: egui::Modifiers::NONE,
        },
    ];
    frame(
        application,
        &context,
        vec![egui::Event::PointerMoved(action)],
        egui::Modifiers::NONE,
    );
    frame(application, &context, click, egui::Modifiers::NONE);
    let hidden = frame_until(application, &context, "배너 닫힘", |output| {
        text_rect(output, INVISIBLE_BANNER).is_none()
    });
    assert_eq!(borders(&hidden, border), 0);
}

#[test]
fn 실제_app_링크는_밑줄을_긋고_cmd_hover는_활성색이며_cmd_클릭과_open_link는_url을_연다() {
    #[cfg(target_os = "macos")]
    let _turn = crate::editor_typescript::tests::exclusive_engine_test();
    let mut fixture = fixture_with_language(LINK_TEXT, "ts");
    let context = fixture.context.clone();
    let path = fixture.path.clone();
    let application = fixture.application.as_mut().unwrap();
    let view = body_view(application, &path, &fixture.tab);
    let active = application.editor_state.editor_highlight_colors.active_link;
    let start = LINK_TEXT.find(LINK).unwrap();
    let link = start..start + LINK.len();
    paint(application, &context, Vec::new());
    let center = application
        .editor_state
        .surface
        .links
        .geometry(view)
        .and_then(|geometry| geometry.range_rects(link.clone()).first().copied())
        .unwrap()
        .center();
    let command = egui::Modifiers {
        mac_cmd: true,
        command: true,
        ..Default::default()
    };
    let plain = frame(
        application,
        &context,
        vec![egui::Event::PointerMoved(center)],
        egui::Modifiers::NONE,
    );
    assert_eq!(underlines(&plain, active), 0);
    let hovered = frame(
        application,
        &context,
        vec![egui::Event::PointerMoved(center)],
        command,
    );
    assert_eq!(underlines(&hovered, active), 1);
    assert_eq!(
        hovered.platform_output.cursor_icon,
        egui::CursorIcon::PointingHand
    );
    let press = |pressed| egui::Event::PointerButton {
        pos: center,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: command,
    };
    let pressed = frame(application, &context, vec![press(true)], command);
    assert!(opened_urls(&pressed).is_empty());
    let released = frame(application, &context, vec![press(false)], command);
    assert_eq!(opened_urls(&released), vec![LINK.to_owned()]);
    application
        .store
        .set_view_state(
            view,
            SelectionSet {
                primary: 0,
                selections: vec![Selection {
                    anchor: link.start + 1,
                    head: link.start + 1,
                }],
            },
            Default::default(),
            Vec::new(),
        )
        .unwrap();
    frame(application, &context, Vec::new(), egui::Modifiers::NONE);
    focus_body(&context, view);
    run_palette(application, &context, OPEN_LINK);
    let opened = (0..SETTLE_FRAMES)
        .flat_map(|_| {
            opened_urls(&frame(
                application,
                &context,
                Vec::new(),
                egui::Modifiers::NONE,
            ))
        })
        .collect::<Vec<_>>();
    assert_eq!(opened, vec![LINK.to_owned()]);
}

#[test]
fn 실제_app_file_링크의_cmd_클릭은_같은_프로젝트_파일을_탭으로_연다() {
    let mut fixture = fixture_with_language(ZOOM_TEXT, "txt");
    let context = fixture.context.clone();
    let path = fixture.path.clone();
    let peek_path = fixture.peek_path.clone();
    let project = fixture.project.clone();
    let application = fixture.application.as_mut().unwrap();
    let view = body_view(application, &path, &fixture.tab);
    let active = application.editor_state.editor_highlight_colors.active_link;
    let url = url::Url::from_file_path(&peek_path).unwrap().to_string();
    let scheme = FILE_LINK_PREFIX.len()..FILE_LINK_PREFIX.len() + url.find(':').unwrap();
    application
        .store
        .set_view_state(
            view,
            SelectionSet {
                primary: 0,
                selections: vec![Selection { anchor: 0, head: 0 }],
            },
            Default::default(),
            Vec::new(),
        )
        .unwrap();
    frame(application, &context, Vec::new(), egui::Modifiers::NONE);
    focus_body(&context, view);
    frame(
        application,
        &context,
        vec![egui::Event::Text(format!("{FILE_LINK_PREFIX}{url} "))],
        egui::Modifiers::NONE,
    );
    let document = application.files[&path].id;
    assert_eq!(
        application
            .store
            .documents()
            .snapshot(document)
            .unwrap()
            .rope
            .to_string(),
        format!("{FILE_LINK_PREFIX}{url} {ZOOM_TEXT}")
    );
    assert_eq!(
        taide_native_editor::link_computer::compute(
            &application
                .store
                .documents()
                .snapshot(document)
                .unwrap()
                .rope
        )
        .into_iter()
        .map(|link| link.url)
        .collect::<Vec<_>>(),
        vec![url.clone()]
    );
    frame(
        application,
        &context,
        key(egui::Key::Home, egui::Modifiers::NONE),
        egui::Modifiers::NONE,
    );
    let command = egui::Modifiers {
        mac_cmd: true,
        command: true,
        ..Default::default()
    };
    let deadline = std::time::Instant::now() + DEADLINE;
    let center = loop {
        let center = application
            .editor_state
            .surface
            .links
            .geometry(view)
            .and_then(|geometry| geometry.range_rects(scheme.clone()).first().copied())
            .unwrap()
            .center();
        let hovered = frame(
            application,
            &context,
            vec![egui::Event::PointerMoved(center)],
            command,
        );
        if underlines(&hovered, active) > 0 {
            break center;
        }
        assert!(std::time::Instant::now() < deadline, "file 링크 감지");
        std::thread::sleep(POLL);
    };
    let press = |pressed| egui::Event::PointerButton {
        pos: center,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: command,
    };
    frame(application, &context, vec![press(true)], command);
    let released = frame(application, &context, vec![press(false)], command);
    assert!(opened_urls(&released).is_empty());
    let deadline = std::time::Instant::now() + DEADLINE;
    loop {
        frame(application, &context, Vec::new(), egui::Modifiers::NONE);
        let snapshot = application.controller.snapshot();
        let is_active = match &snapshot.layouts[&project].root {
            taide_model::layout::PaneNode::Leaf { tabs, active, .. } => tabs.iter().any(|tab| {
                matches!(&tab.kind, taide_model::layout::TabKind::File { path } if path == &peek_path)
                    && active.as_ref() == Some(&tab.id)
            }),
            taide_model::layout::PaneNode::Split { .. } => false,
        };
        if is_active && application.files.contains_key(&peek_path) {
            break;
        }
        assert!(std::time::Instant::now() < deadline, "file 링크 탭");
        std::thread::sleep(POLL);
    }
}

fn row_gap(output: &egui::FullOutput) -> f32 {
    text_rect(output, "row02").unwrap().top() - text_rect(output, "row01").unwrap().top()
}

#[test]
fn 실제_app_font_zoom은_창의_글꼴과_줄높이를_배율로_바꾸고_reset은_되돌린다() {
    let mut fixture = fixture_with_language(ZOOM_TEXT, "txt");
    let context = fixture.context.clone();
    let path = fixture.path.clone();
    let application = fixture.application.as_mut().unwrap();
    let view = body_view(application, &path, &fixture.tab);
    let before = row_gap(&frame(
        application,
        &context,
        Vec::new(),
        egui::Modifiers::NONE,
    ));
    for _ in 0..2 {
        focus_body(&context, view);
        run_palette(application, &context, ZOOM_IN);
        frame(application, &context, Vec::new(), egui::Modifiers::NONE);
    }
    let zoomed = row_gap(&frame(
        application,
        &context,
        Vec::new(),
        egui::Modifiers::NONE,
    ));
    assert!(
        (zoomed - before * TWO_STEP_ZOOM).abs() < LINE_TOLERANCE,
        "{before} {zoomed}"
    );
    focus_body(&context, view);
    run_palette(application, &context, ZOOM_RESET);
    frame(application, &context, Vec::new(), egui::Modifiers::NONE);
    let reset = row_gap(&frame(
        application,
        &context,
        Vec::new(),
        egui::Modifiers::NONE,
    ));
    assert!((reset - before).abs() < LINE_TOLERANCE, "{before} {reset}");
}

#[test]
fn 실제_app_toolbar_항상_표시_명령은_팔레트에서_창_메모리_값을_뒤집는다() {
    let mut fixture = fixture_with_language(ZOOM_TEXT, "txt");
    let context = fixture.context.clone();
    let application = fixture.application.as_mut().unwrap();
    frame(application, &context, Vec::new(), egui::Modifiers::NONE);
    let before = taide_native_ui::editor_inline_suggest_toolbar::is_always_shown(&context);
    run_palette(application, &context, TOGGLE_TOOLBAR);
    frame(application, &context, Vec::new(), egui::Modifiers::NONE);
    assert_eq!(
        taide_native_ui::editor_inline_suggest_toolbar::is_always_shown(&context),
        !before
    );
}

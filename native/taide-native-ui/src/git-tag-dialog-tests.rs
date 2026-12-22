use super::*;

const WIDE_WINDOW: f32 = 800.0;
const NARROW_WINDOW: f32 = 500.0;
const OPENING_FRAMES: usize = 30;
const ORIGINAL_WIDTH: f32 = 512.0;
const ORIGINAL_NARROW_MARGIN: f32 = 32.0;
const ORIGINAL_INSET: f32 = 25.0;
const ORIGINAL_TITLE_LINE: f32 = 18.0;
const ORIGINAL_CONTENT_GAP: f32 = 16.0;
const ORIGINAL_SMALL_GAP: f32 = 8.0;
const ORIGINAL_INPUT_HEIGHT: f32 = 30.0;
const ORIGINAL_INPUT_TEXT_X: f32 = 9.0;
const ORIGINAL_INPUT_TEXT_Y: f32 = 5.0;
const ORIGINAL_INPUT_RADIUS: u8 = 4;
const ORIGINAL_FOOTER_BUTTON: f32 = 36.0;
const ORIGINAL_CORNER_CLOSE: f32 = 16.0;
const ORIGINAL_CORNER_INSET: f32 = 17.0;
const TARGET: &str = "0123456";
const TAG: &str = "v1.2.3";

fn opened(width: f32) -> (Scene, egui::FullOutput) {
    let mut scene = Scene::new(width);
    let state = taide_runtime::AppState::new(AppPaths::new(
        std::env::temp_dir().join(format!("taide-git-tag-dialog-{}", ProjectId::new())),
    ));
    let theme = taide_runtime::theme_actions::theme_get(&state, "taide-dark".into()).unwrap();
    presentation::apply_visuals(
        &scene.harness.context,
        &presentation::visuals(&theme).unwrap(),
    );
    scene.settle();
    let (project, slot) = (scene.harness.project.clone(), scene.harness.slot.clone());
    scene
        .panels
        .request_tag(&project, &slot, TARGET.into(), || Collapsed::from_ids(&[]));
    for _ in 0..OPENING_FRAMES {
        scene.frame(Vec::new());
    }
    scene.frame(vec![egui::Event::Text(TAG.into())]);
    let output = scene.settle();
    (scene, output)
}

fn dialog_frame(scene: &Scene, output: &egui::FullOutput) -> Rect {
    let tokens = crate::ui_tokens::Tokens::resolve(&scene.harness.context);
    let frames = flat_shapes(output)
        .filter_map(|(shape, _)| match shape {
            egui::Shape::Rect(rect)
                if rect.fill == tokens.modal_background
                    && rect.stroke.color == tokens.modal_border
                    && rect.stroke.width == ORIGINAL_BORDER_WIDTH =>
            {
                Some(rect.rect)
            }
            _ => None,
        })
        .collect::<Vec<_>>();
    let [frame] = frames[..] else {
        panic!("one bordered dialog: {frames:?}");
    };
    frame
}

fn is_painted_input(scene: &Scene, output: &egui::FullOutput, input: Rect) -> bool {
    let appearance = &scene.harness.appearance;
    flat_shapes(output).any(|(shape, _)| {
        matches!(shape, egui::Shape::Rect(rect)
            if rect.fill == appearance.input
                && rect.stroke == Stroke::new(ORIGINAL_BORDER_WIDTH, appearance.input_border)
                && rect.corner_radius == egui::CornerRadius::same(ORIGINAL_INPUT_RADIUS)
                && (rect.rect.min - input.min).length() <= PRECISION
                && (rect.rect.max - input.max).length() <= PRECISION)
    })
}

#[test]
fn 태그_만들기_대화상자는_원본_dialog_content처럼_머리_입력_두_줄_footer를_16px_간격으로_쌓고_입력은_text_sm_px_2_py_1_테두리라_30px이다()
 {
    let mut found = Vec::new();
    let mut measured = 0;
    for window in [WIDE_WINDOW, NARROW_WINDOW] {
        let (scene, output) = opened(window);
        let is_wide = window == WIDE_WINDOW;
        let frame = dialog_frame(&scene, &output);
        let inner = frame.shrink(ORIGINAL_INSET);
        let inputs_top = inner.top()
            + ORIGINAL_TITLE_LINE
            + ORIGINAL_SMALL_GAP
            + ORIGINAL_TEXT_SM_LINE
            + ORIGINAL_CONTENT_GAP;
        let footer_top =
            inputs_top + 2.0 * ORIGINAL_INPUT_HEIGHT + ORIGINAL_SMALL_GAP + ORIGINAL_CONTENT_GAP;
        let footer_height = if is_wide {
            ORIGINAL_FOOTER_BUTTON
        } else {
            2.0 * ORIGINAL_FOOTER_BUTTON + ORIGINAL_SMALL_GAP
        };
        let size = egui::vec2(
            if is_wide {
                ORIGINAL_WIDTH
            } else {
                window - ORIGINAL_NARROW_MARGIN
            },
            footer_top + footer_height + ORIGINAL_INSET - frame.top(),
        );
        expect_box(
            &mut found,
            &format!("{window} dialog"),
            frame,
            Rect::from_center_size(scene.screen().center(), size),
        );
        measured += 1;

        let title = scene.harness.text_of("git.createTag");
        let header = Rect::from_min_max(inner.min, egui::pos2(inner.right(), inputs_top));
        for (what, text, center) in [
            (
                "title",
                title.as_str(),
                inner.top() + ORIGINAL_TITLE_LINE / 2.0,
            ),
            (
                "description",
                TARGET,
                inputs_top - ORIGINAL_CONTENT_GAP - ORIGINAL_TEXT_SM_LINE / 2.0,
            ),
        ] {
            let rect = text_named(&output, header, text);
            measured += 1;
            expect(
                &mut found,
                &format!("{window} {what} center"),
                rect.center().y,
                center,
            );
            let (side, actual, wanted) = if is_wide {
                ("left", rect.left(), inner.left())
            } else {
                ("middle", rect.center().x, inner.center().x)
            };
            expect(
                &mut found,
                &format!("{window} {what} {side}"),
                actual,
                wanted,
            );
        }

        let inputs = top_down(button_audit::controls(
            &output,
            frame,
            &[egui::accesskit::Role::TextInput],
        ));
        assert_eq!(inputs.len(), 2, "{inputs:#?}");
        let hint = scene.harness.text_of("git.tagMessagePlaceholder");
        for (index, (input, text)) in inputs.iter().zip([TAG, hint.as_str()]).enumerate() {
            let what = format!("{window} input {index}");
            let top = inputs_top + index as f32 * (ORIGINAL_INPUT_HEIGHT + ORIGINAL_SMALL_GAP);
            expect_box(
                &mut found,
                &what,
                input.rect,
                Rect::from_x_y_ranges(inner.x_range(), top..=top + ORIGINAL_INPUT_HEIGHT),
            );
            if !is_painted_input(&scene, &output, input.rect) {
                found.push(format!(
                    "{what}: no rounded-sm border-panel-input-border bg-panel-input-background box"
                ));
            }
            let rect = text_named(&output, input.rect, text);
            for (side, actual, wanted) in [
                (
                    "left",
                    rect.left(),
                    input.rect.left() + ORIGINAL_INPUT_TEXT_X,
                ),
                ("top", rect.top(), top + ORIGINAL_INPUT_TEXT_Y),
                ("line", rect.height(), ORIGINAL_TEXT_SM_LINE),
            ] {
                expect(&mut found, &format!("{what} text {side}"), actual, wanted);
            }
            measured += 2;
        }

        let buttons = button_audit::buttons(&output, frame);
        let cancel = scene.harness.text_of("common.cancel");
        let footer = [&cancel, &title]
            .map(|label| labelled(&buttons, label))
            .concat();
        let [cancel, create] = &footer[..] else {
            panic!("Cancel and Create Tag: {buttons:#?}");
        };
        found.extend(button_audit::findings(&footer, |_| true));
        for (button, what) in [(cancel, "cancel"), (create, "create")] {
            assert!(button.block().is_some(), "{what} shows its label");
            measured += 1;
        }
        let row = |index: f32| {
            let top = footer_top + index * (ORIGINAL_FOOTER_BUTTON + ORIGINAL_SMALL_GAP);
            Rect::from_x_y_ranges(inner.x_range(), top..=top + ORIGINAL_FOOTER_BUTTON)
        };
        if is_wide {
            for (side, actual, wanted) in [
                ("create right", create.rect.right(), inner.right()),
                ("create top", create.rect.top(), footer_top),
                (
                    "create height",
                    create.rect.height(),
                    ORIGINAL_FOOTER_BUTTON,
                ),
                (
                    "cancel right",
                    cancel.rect.right(),
                    create.rect.left() - ORIGINAL_SMALL_GAP,
                ),
                ("cancel top", cancel.rect.top(), footer_top),
                (
                    "cancel height",
                    cancel.rect.height(),
                    ORIGINAL_FOOTER_BUTTON,
                ),
            ] {
                expect(&mut found, &format!("{window} {side}"), actual, wanted);
            }
        } else {
            expect_box(&mut found, "narrow create", create.rect, row(0.0));
            expect_box(&mut found, "narrow cancel", cancel.rect, row(1.0));
        }

        let close = labelled(&buttons, &scene.harness.text_of("common.close"));
        let [close] = &close[..] else {
            panic!("one corner close: {close:#?}");
        };
        measured += 1;
        expect_box(
            &mut found,
            &format!("{window} close"),
            close.rect,
            Rect::from_min_size(
                egui::pos2(
                    frame.right() - ORIGINAL_CORNER_INSET - ORIGINAL_CORNER_CLOSE,
                    frame.top() + ORIGINAL_CORNER_INSET,
                ),
                egui::Vec2::splat(ORIGINAL_CORNER_CLOSE),
            ),
        );
    }
    assert_eq!(measured, 2 * MEASURED_PER_WINDOW);
    assert!(found.is_empty(), "{found:#?}");
}

const MEASURED_PER_WINDOW: usize = 10;

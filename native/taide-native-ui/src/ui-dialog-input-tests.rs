use egui::accesskit::Role;
use egui::{Rect, Stroke, pos2, vec2};
use taide_model::ids::ProjectId;
use taide_model::locale::ResolvedLocale;
use taide_model::paths::AppPaths;
use taide_model::project::{ProjectDisplay, ProjectRef};
use taide_model::theme::ResolvedTheme;
use taide_runtime::AppState;

use crate::button_audit;
use crate::open_path_dialog::OpenPathDialog;
use crate::presentation;
use crate::project_display_dialog::ProjectDisplayDialog;
use crate::project_group_dialog::ProjectGroupDialog;

const SCREEN: egui::Vec2 = vec2(800.0, 900.0);
const SCALE: f32 = 2.0;
const PRECISION: f32 = 0.3;
const FRAME_SECONDS: f64 = 1.0 / 60.0;
const OPENING_FRAMES: usize = 30;
const ORIGINAL_BORDER_WIDTH: f32 = 1.0;
const ORIGINAL_RADIUS: u8 = 4;
const ORIGINAL_TEXT_X: f32 = 9.0;
const ORIGINAL_TEXT_Y: f32 = 5.0;
const ORIGINAL_TEXT_SM_LINE: f32 = 20.0;
const ORIGINAL_TEXT_XS_LINE: f32 = 16.0;
const ORIGINAL_CONTENT_WIDTH: f32 = 462.0;
const ORIGINAL_ROW_GAP: f32 = 12.0;
const ORIGINAL_LABEL_INPUT_WIDTH: f32 = 96.0;
const TYPED: &str = "ab";
const STORED_LABEL: &str = "c";
const TYPED_LABEL: &str = "cab";

fn theme() -> ResolvedTheme {
    let state = AppState::new(AppPaths::new(
        std::env::temp_dir().join(format!("taide-dialog-input-{}", ProjectId::new())),
    ));
    taide_runtime::theme_actions::theme_get(&state, "taide-dark".into()).unwrap()
}

fn typed(theme: &ResolvedTheme, mut show: impl FnMut(&egui::Context)) -> egui::FullOutput {
    let context = egui::Context::default();
    context.enable_accesskit();
    context.set_pixels_per_point(SCALE);
    presentation::apply_visuals(&context, &presentation::visuals(theme).unwrap());
    let mut last = None;
    for frame in 0..2 * OPENING_FRAMES {
        let mut output = context.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, SCREEN)),
                time: Some(frame as f64 * FRAME_SECONDS),
                events: if frame == OPENING_FRAMES {
                    vec![egui::Event::Text(TYPED.into())]
                } else {
                    Vec::new()
                },
                ..Default::default()
            },
            |ui| show(ui.ctx()),
        );
        output.textures_delta.clear();
        last = Some(output);
    }
    last.unwrap()
}

fn texts(output: &egui::FullOutput) -> Vec<(String, Rect)> {
    output
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            egui::Shape::Text(text) => Some((
                text.galley.text().to_owned(),
                text.galley.rect.translate(text.pos.to_vec2()),
            )),
            _ => None,
        })
        .collect()
}

struct Expected<'a> {
    what: &'a str,
    typed: &'a str,
    width: f32,
    line: f32,
    is_centered: bool,
    beside: &'a [&'a str],
}

fn findings(
    output: &egui::FullOutput,
    theme: &ResolvedTheme,
    Expected {
        what,
        typed,
        width,
        line,
        is_centered,
        beside,
    }: Expected<'_>,
) -> Vec<String> {
    let screen = Rect::from_min_size(egui::Pos2::ZERO, SCREEN);
    let inputs = button_audit::controls(output, screen, &[Role::TextInput]);
    let [input] = &inputs[..] else {
        panic!("{what}: one input: {inputs:#?}");
    };
    let input = input.rect;
    let texts = texts(output);
    let named = |wanted: &str| {
        texts
            .iter()
            .find(|(text, _)| text == wanted)
            .unwrap_or_else(|| panic!("{what}: no {wanted:?} in {texts:?}"))
            .1
    };
    let typed = named(typed);
    let mut found = Vec::new();
    let mut expect = |side: &str, actual: f32, wanted: f32| {
        if (actual - wanted).abs() > PRECISION {
            found.push(format!("{what} {side}: {actual} instead of {wanted}"));
        }
    };
    expect("input width", input.width(), width);
    expect("input height", input.height(), line + 2.0 * ORIGINAL_TEXT_Y);
    expect("text top", typed.top(), input.top() + ORIGINAL_TEXT_Y);
    expect("text line", typed.height(), line);
    if is_centered {
        expect("text center", typed.center().x, input.center().x);
    } else {
        expect("text left", typed.left(), input.left() + ORIGINAL_TEXT_X);
    }
    for (index, text) in beside.iter().enumerate() {
        let text = named(text);
        expect(
            &format!("beside {index} center"),
            text.center().y,
            input.center().y,
        );
        if index == 0 {
            expect("label gap", input.left() - text.right(), ORIGINAL_ROW_GAP);
        } else {
            expect("hint gap", text.left() - input.right(), ORIGINAL_ROW_GAP);
        }
    }
    let color = |key| presentation::color(theme, key).unwrap();
    let is_painted = output.shapes.iter().any(|clipped| {
        matches!(&clipped.shape, egui::Shape::Rect(rect)
            if rect.fill == color("panel.inputBackground")
                && rect.stroke
                    == Stroke::new(ORIGINAL_BORDER_WIDTH, color("panel.inputBorder"))
                && rect.corner_radius == egui::CornerRadius::same(ORIGINAL_RADIUS)
                && (rect.rect.min - input.min).length() <= PRECISION
                && (rect.rect.max - input.max).length() <= PRECISION)
    });
    if !is_painted {
        found.push(format!(
            "{what}: the focused input has no rounded-sm border-panel-input-border box"
        ));
    }
    found
}

#[test]
fn 대화상자_입력은_원본_px_2_py_1_rounded_sm처럼_text_sm은_30px_text_xs는_26px이고_초점에도_테두리색이_같으며_옆_글과_가운데가_같다()
 {
    let theme = theme();
    let locale = ResolvedLocale {
        id: "en".into(),
        name: "English".into(),
        warnings: Vec::new(),
        messages: serde_json::from_str(include_str!(
            "../../../crates/taide-locale/resources/locales/en.json"
        ))
        .unwrap(),
    };
    let colors = presentation::shell_colors(&theme).unwrap();
    let text = |key: &str| key.to_owned();

    let mut path = OpenPathDialog::default();
    path.open();
    let output = typed(&theme, |context| {
        path.show(context, &locale);
    });
    let mut found = findings(
        &output,
        &theme,
        Expected {
            what: "open path",
            typed: TYPED,
            width: ORIGINAL_CONTENT_WIDTH,
            line: ORIGINAL_TEXT_SM_LINE,
            is_centered: false,
            beside: &[],
        },
    );

    let mut group = ProjectGroupDialog::default();
    group.create(ProjectId::new());
    let output = typed(&theme, |context| {
        group.show(context, &colors, &text);
    });
    let label = "projectGroup.nameField";
    let label_width = texts(&output)
        .into_iter()
        .find(|(text, _)| text == label)
        .expect("the name label")
        .1
        .width();
    found.extend(findings(
        &output,
        &theme,
        Expected {
            what: "project group",
            typed: TYPED,
            width: ORIGINAL_CONTENT_WIDTH - label_width - ORIGINAL_ROW_GAP,
            line: ORIGINAL_TEXT_XS_LINE,
            is_centered: false,
            beside: &[label],
        },
    ));

    let mut display = ProjectDisplayDialog::default();
    display.open(&ProjectRef {
        id: ProjectId::new(),
        root: "/synthetic/alpha".into(),
        name: "alpha".into(),
        display: ProjectDisplay {
            icon: None,
            label: Some(STORED_LABEL.into()),
            color: None,
        },
        root_missing: false,
    });
    let output = typed(&theme, |context| {
        display.show(context, &colors, &text, &mut |_, _, _, _| ());
    });
    found.extend(findings(
        &output,
        &theme,
        Expected {
            what: "project display",
            typed: TYPED_LABEL,
            width: ORIGINAL_LABEL_INPUT_WIDTH,
            line: ORIGINAL_TEXT_XS_LINE,
            is_centered: true,
            beside: &["project.displayLabelField", "project.displayLabelHint"],
        },
    ));
    assert!(found.is_empty(), "{found:#?}");
}

#[test]
fn 대화상자_입력은_빈칸의_안내_글도_입력_글과_같은_줄에_둔다() {
    let theme = theme();
    let context = egui::Context::default();
    context.enable_accesskit();
    context.set_pixels_per_point(SCALE);
    presentation::apply_visuals(&context, &presentation::visuals(&theme).unwrap());
    let mut value = String::new();
    let mut tops = Vec::new();
    for shown in [String::new(), TYPED.to_owned()] {
        value = shown;
        let mut output = context.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, SCREEN)),
                ..Default::default()
            },
            |ui| {
                let area = Rect::from_min_size(pos2(0.0, 0.0), vec2(ORIGINAL_CONTENT_WIDTH, 0.0));
                ui.scope_builder(egui::UiBuilder::new().max_rect(area), |ui| {
                    super::input(
                        ui,
                        &mut value,
                        super::TextSize::Sm,
                        super::Align::Min,
                        "hint",
                        |edit| edit,
                    )
                });
            },
        );
        output.textures_delta.clear();
        let mut texts = texts(&output);
        texts.retain(|(text, _)| !text.is_empty());
        let [(_, text)] = &texts[..] else {
            panic!("one text: {texts:?}");
        };
        tops.push((text.left_top(), text.height()));
    }
    assert_eq!(
        tops,
        vec![
            (
                pos2(ORIGINAL_TEXT_X, ORIGINAL_TEXT_Y),
                ORIGINAL_TEXT_SM_LINE
            );
            2
        ]
    );
    assert_eq!(value, TYPED);
}

#[test]
fn 대화상자_입력의_안내_글은_원본_placeholder처럼_글자색의_절반이고_입력_글과_함께_줄_상자_가운데다()
 {
    const HINT: &str = "Synthetic hint";
    let theme = theme();
    let tokens = crate::ui_tokens::Tokens::new(&theme).unwrap();
    for value in ["", TYPED] {
        let mut text = value.to_owned();
        let mut input = Rect::NOTHING;
        let output = typed_nothing(&theme, |ui| {
            tokens.store(ui.ctx());
            input = crate::ui_dialog::input(
                ui,
                &mut text,
                crate::ui_command_list::TextSize::Sm,
                egui::Align::Min,
                HINT,
                |edit| edit,
            )
            .rect;
        });
        let shown = if value.is_empty() { HINT } else { value };
        let painted = crate::line_text::tests::painted(&output, shown);
        assert!(
            (painted.center().y - input.center().y).abs()
                <= crate::line_text::tests::HALF_PIXEL / SCALE,
            "{shown}: {painted:?} in {input:?}"
        );
        if value.is_empty() {
            let color = output
                .shapes
                .iter()
                .find_map(|clipped| match &clipped.shape {
                    egui::Shape::Text(text) if text.galley.text() == HINT => {
                        Some(text.galley.job.sections[0].format.color)
                    }
                    _ => None,
                });
            assert_eq!(color, Some(tokens.foreground.gamma_multiply(0.5)));
        }
    }
}

fn typed_nothing(theme: &ResolvedTheme, mut show: impl FnMut(&mut egui::Ui)) -> egui::FullOutput {
    let context = egui::Context::default();
    context.set_pixels_per_point(SCALE);
    presentation::apply_visuals(&context, &presentation::visuals(theme).unwrap());
    let mut last = None;
    for _ in 0..2 {
        let mut output = context.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, SCREEN)),
                ..Default::default()
            },
            &mut show,
        );
        output.textures_delta.clear();
        last = Some(output);
    }
    last.unwrap()
}

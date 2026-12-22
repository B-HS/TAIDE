use super::*;
use crate::button_audit;
use taide_model::git::{GitChangeKind, GitStatus, StatusRow};
use taide_model::paths::AppPaths;

const SCREEN: egui::Vec2 = egui::vec2(360.0, 640.0);
const ORIGINAL_HEADER_HEIGHT: f32 = 32.0;
const ORIGINAL_BORDER_WIDTH: f32 = 1.0;
const ROOT: &str = "/synthetic/git";
const HEADER_MIN_BUTTONS: usize = 3;
const PANEL_MIN_MEASURED: usize = 4;
const COMMIT_MESSAGE: &str = "Synthetic commit message";

struct Harness {
    context: egui::Context,
    appearance: Appearance,
    tooltip_appearance: crate::tooltips::Appearance,
    tooltips: crate::tooltips::Provider,
    locale: ResolvedLocale,
    project: ProjectId,
    slot: ShellSlotId,
    glyphs: crate::icons::glyphs::Icons,
    icons: crate::navigation_icons::Icons,
}

impl Harness {
    fn new() -> Self {
        let state = taide_runtime::AppState::new(AppPaths::new(
            std::env::temp_dir().join(format!("taide-git-scm-ui-{}", ProjectId::new())),
        ));
        let theme = taide_runtime::theme_actions::theme_get(&state, "taide-dark".into()).unwrap();
        let context = egui::Context::default();
        context.enable_accesskit();
        Self {
            context,
            appearance: Appearance::new(&theme).unwrap(),
            tooltip_appearance: crate::tooltips::Appearance::new(&theme).unwrap(),
            tooltips: crate::tooltips::Provider::default(),
            locale: ResolvedLocale {
                id: "en".into(),
                name: "English".into(),
                messages: serde_json::from_str(include_str!(
                    "../../../crates/taide-locale/resources/locales/en.json"
                ))
                .unwrap(),
                warnings: Vec::new(),
            },
            project: ProjectId::new(),
            slot: ShellSlotId::new(),
            glyphs: crate::icons::glyphs::Icons::new().unwrap(),
            icons: crate::navigation_icons::Icons::new().unwrap(),
        }
    }

    fn frame(&mut self, status: Option<Result<&GitStatus, &AppError>>) -> egui::FullOutput {
        self.frame_with(status, COMMIT_MESSAGE, Vec::new())
    }

    fn frame_with(
        &mut self,
        status: Option<Result<&GitStatus, &AppError>>,
        message: &str,
        events: Vec<egui::Event>,
    ) -> egui::FullOutput {
        let view = View {
            project: &self.project,
            slot: &self.slot,
            status,
            collapsed: Collapsed::from_ids(&[]),
            panel: None,
            is_initializing: false,
            remotes: &[],
            branches: &[],
            stashes: &[],
            is_stashing: false,
            is_syncing: false,
            commit: Commit {
                message,
                is_committing: false,
                is_generating: false,
            },
            graph: Graph::default(),
            appearance: &self.appearance,
            locale: &self.locale,
            tooltips: &self.tooltips,
            tooltip_appearance: &self.tooltip_appearance,
        };
        let mut intents = Vec::new();
        let (glyphs, icons) = (&mut self.glyphs, &mut self.icons);
        let mut output = self.context.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, SCREEN)),
                events,
                ..Default::default()
            },
            |ui| {
                let mut deferred = crate::navigation_icons::Deferred::default();
                show(ui, &view, &mut deferred, &mut intents).unwrap();
                deferred.fill(glyphs, icons).unwrap();
            },
        );
        output.textures_delta.clear();
        output
    }
}

fn row(path: &str, staged: Option<GitChangeKind>, unstaged: Option<GitChangeKind>) -> StatusRow {
    StatusRow {
        path: path.into(),
        abs_path: format!("{ROOT}/{path}"),
        orig_path: None,
        orig_abs_path: None,
        staged,
        unstaged,
        is_conflicted: false,
    }
}

fn status() -> GitStatus {
    GitStatus {
        rows: vec![
            row("src/staged.rs", Some(GitChangeKind::Modified), None),
            row("src/changed.rs", None, Some(GitChangeKind::Modified)),
            row("notes.txt", None, Some(GitChangeKind::Untracked)),
        ],
        branch: Some("main".into()),
        ahead: 1,
        behind: 2,
        has_remote: true,
    }
}

#[test]
fn git_패널_머리_아이콘과_커밋_버튼과_구역_행_버튼은_원본_h_8_items_center처럼_내용이_상자_가운데이고_머리_내용은_머리_세로_가운데다()
 {
    let mut harness = Harness::new();
    let status = status();
    harness.frame(Some(Ok(&status)));
    let output = harness.frame(Some(Ok(&status)));
    let screen = Rect::from_min_size(egui::Pos2::ZERO, SCREEN);
    let header = Rect::from_min_size(
        egui::Pos2::ZERO,
        egui::vec2(SCREEN.x, ORIGINAL_HEADER_HEIGHT),
    );
    let header_center = (ORIGINAL_HEADER_HEIGHT - ORIGINAL_BORDER_WIDTH) / 2.0;
    let buttons = button_audit::buttons(&output, screen);
    let section_titles = [
        Section::Merge,
        Section::Staged,
        Section::Changes,
        Section::Stashes,
        Section::Graph,
    ]
    .map(|section| harness.text_of(model::section_title(section)));
    let is_left_aligned_row = |button: &button_audit::Button| {
        section_titles.contains(&button.label)
            || status.rows.iter().any(|row| {
                row.path
                    .rsplit('/')
                    .next()
                    .is_some_and(|name| button.label.starts_with(name))
            })
    };
    let mut failures = button_audit::findings(&buttons, |button| !is_left_aligned_row(button));
    let header_buttons = buttons
        .iter()
        .filter(|button| header.contains_rect(button.rect))
        .collect::<Vec<_>>();
    if header_buttons.len() < HEADER_MIN_BUTTONS {
        failures.push(format!("header buttons {header_buttons:#?}"));
    }
    for button in &header_buttons {
        if (button.rect.center().y - header_center).abs() > button_audit::TOLERANCE {
            failures.push(format!(
                "header button {} {:?} is off the h-8 items-center line {header_center}",
                button.label, button.rect
            ));
        }
    }
    for content in button_audit::content(&output, header) {
        if (content.rect.center().y - header_center).abs() > button_audit::TOLERANCE {
            failures.push(format!(
                "header {:?} {:?} is off the h-8 items-center line {header_center}",
                content.kind, content.rect
            ));
        }
    }
    let measured = buttons
        .iter()
        .filter(|button| button.block().is_some())
        .count();
    if measured < PANEL_MIN_MEASURED {
        failures.push(format!("{measured} of {} buttons measured", buttons.len()));
    }
    let commit = harness.text_of("git.commit");
    if !buttons
        .iter()
        .any(|button| button.label == commit && button.block().is_some())
    {
        failures.push(format!("no measured {commit} button in {buttons:#?}"));
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn git_저장소가_아닐_때_저장소_만들기_버튼은_원본_button_outline_sm처럼_글자가_상자_가운데다() {
    let mut harness = Harness::new();
    let error = AppError::NotFound("synthetic: not a repository".into());
    harness.frame(Some(Err(&error)));
    let output = harness.frame(Some(Err(&error)));
    let buttons = button_audit::buttons(&output, Rect::from_min_size(egui::Pos2::ZERO, SCREEN));
    let init = harness.text_of("git.initRepository");
    let mut failures = button_audit::findings(&buttons, |_| true);
    match buttons.iter().find(|button| button.label == init) {
        Some(button) if button.block().is_some() => {
            if (button.rect.height() - Size::Sm.height()).abs() > button_audit::TOLERANCE {
                failures.push(format!("{init} {:?} is not size sm", button.rect));
            }
        }
        button => failures.push(format!("no measured {init} button: {button:?}")),
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

const ORIGINAL_TEXT_SM: f32 = 14.0;
const ORIGINAL_TEXT_SM_LINE: f32 = 20.0;
const ORIGINAL_GAP_3: f32 = 12.0;

#[test]
fn git_저장소가_아닐_때_안내는_원본_flex_col_gap_3_text_sm처럼_20px_줄의_글과_버튼을_패널_가로세로_가운데에_12px_띄워_쌓는다()
 {
    let mut harness = Harness::new();
    let error = AppError::NotFound("synthetic: not a repository".into());
    harness.frame(Some(Err(&error)));
    let output = harness.frame(Some(Err(&error)));
    let area = Rect::from_min_size(egui::Pos2::ZERO, SCREEN);
    let message = harness.text_of("git.notARepository");
    let init = harness.text_of("git.initRepository");
    let mut failures = button_audit::empty_state_findings(&output, area);
    let text = output
        .shapes
        .iter()
        .find_map(|clipped| match &clipped.shape {
            egui::Shape::Text(shape) if shape.galley.text() == message => Some((
                shape.galley.rect.translate(shape.pos.to_vec2()),
                shape.galley.job.sections[0].format.clone(),
                shape.galley.rows.len(),
            )),
            _ => None,
        });
    let button = button_audit::buttons(&output, area)
        .into_iter()
        .find(|button| button.label == init);
    match (text, button) {
        (Some((text, format, rows)), Some(button)) => {
            if format.font_id.size != ORIGINAL_TEXT_SM
                || (text.height() - ORIGINAL_TEXT_SM_LINE * rows as f32).abs()
                    > button_audit::TOLERANCE
                || format.color != harness.appearance.muted
            {
                failures.push(format!("text-sm {text:?} {format:?}"));
            }
            if (button.rect.top() - text.bottom() - ORIGINAL_GAP_3).abs() > button_audit::TOLERANCE
            {
                failures.push(format!("gap-3 between {text:?} and {:?}", button.rect));
            }
            for rect in [text, button.rect] {
                if (rect.center().x - area.center().x).abs() > button_audit::TOLERANCE {
                    failures.push(format!("{rect:?} is off the items-center line"));
                }
            }
        }
        pieces => failures.push(format!("missing pieces {pieces:?}")),
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

impl Harness {
    fn text_of(&self, key: &str) -> String {
        presentation::message(&self.locale, key, &[])
    }
}

#[path = "git-scm-sweep-tests.rs"]
mod sweep_tests;

const ORIGINAL_SCROLLBAR_SIZE: f32 = 10.0;
const ORIGINAL_TEXTAREA_PADDING_LEFT: f32 = 8.0;
const ORIGINAL_TEXTAREA_PADDING_RIGHT: f32 = 28.0;
const ORIGINAL_TEXTAREA_PADDING_Y: f32 = 6.0;
const ORIGINAL_TEXTAREA_ROWS: f32 = 3.0;
const ORIGINAL_TEXT_XS_LINE: f32 = 16.0;
const OVERFLOWING_MESSAGE_LINES: usize = 12;
const SCROLLBAR_THUMB: Color32 = Color32::from_rgb(0x21, 0x43, 0x65);
const SCROLLBAR_THUMB_HOVER: Color32 = Color32::from_rgb(0x87, 0x65, 0x43);
const SCROLLBAR_TRACK: Color32 = Color32::from_rgb(0x13, 0x57, 0x9b);

fn filled(output: &egui::FullOutput, fill: Color32) -> Vec<Rect> {
    output
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            egui::Shape::Rect(rect) if rect.fill == fill => Some(rect.rect),
            _ => None,
        })
        .collect()
}

fn multiline_inputs(output: &egui::FullOutput) -> Vec<Rect> {
    output
        .platform_output
        .accesskit_update
        .iter()
        .flat_map(|update| &update.nodes)
        .filter(|(_, node)| node.role() == egui::accesskit::Role::MultilineTextInput)
        .filter_map(|(_, node)| node.bounds())
        .map(|bounds| {
            Rect::from_min_max(
                egui::pos2(bounds.x0 as f32, bounds.y0 as f32),
                egui::pos2(bounds.x1 as f32, bounds.y1 as f32),
            )
        })
        .collect()
}

#[test]
fn 커밋_메시지_textarea가_세로로_넘치면_원본_textarea_overflow_auto처럼_테두리_안_오른쪽에_padding_상자_높이의_10px_기본_막대를_두고_글은_막대_왼쪽_pr_7_안에서_줄바꿈한다()
 {
    let mut harness = Harness::new();
    crate::ui_tokens::Tokens {
        scrollbar_thumb: SCROLLBAR_THUMB,
        scrollbar_thumb_hover: SCROLLBAR_THUMB_HOVER,
        scrollbar_track: SCROLLBAR_TRACK,
        ..crate::ui_tokens::Tokens::resolve(&harness.context)
    }
    .store(&harness.context);
    let status = status();
    let near = |actual: f32, expected: f32| (actual - expected).abs() <= button_audit::TOLERANCE;
    let textarea_height = ORIGINAL_TEXTAREA_ROWS * ORIGINAL_TEXT_XS_LINE
        + 2.0 * (ORIGINAL_TEXTAREA_PADDING_Y + ORIGINAL_BORDER_WIDTH);
    let textarea = |output: &egui::FullOutput, input: Color32| {
        let boxes = output
            .shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Rect(rect)
                    if rect.fill == input && rect.stroke.width == ORIGINAL_BORDER_WIDTH =>
                {
                    Some(rect.rect)
                }
                _ => None,
            })
            .collect::<Vec<_>>();
        let [textarea] = boxes[..] else {
            panic!("one bordered commit textarea: {boxes:?}");
        };
        textarea
    };

    harness.frame_with(Some(Ok(&status)), COMMIT_MESSAGE, Vec::new());
    let fitting = harness.frame_with(Some(Ok(&status)), COMMIT_MESSAGE, Vec::new());
    let input = textarea(&fitting, harness.appearance.input);
    assert!(
        near(input.height(), textarea_height),
        "rows=3 text-xs py-1.5 border: {input:?}"
    );
    assert!(
        filled(&fitting, SCROLLBAR_THUMB).is_empty(),
        "no bar while the message fits"
    );
    let [field] = multiline_inputs(&fitting)[..] else {
        panic!("one multiline input");
    };
    assert!(
        near(
            field.right(),
            input.right() - ORIGINAL_BORDER_WIDTH - ORIGINAL_TEXTAREA_PADDING_RIGHT
        ),
        "without a bar the text ends pr-7 inside the border: {field:?} {input:?}"
    );

    let long = (0..OVERFLOWING_MESSAGE_LINES)
        .map(|line| format!("line {line}"))
        .collect::<Vec<_>>()
        .join("\n");
    let overflowing = harness.frame_with(Some(Ok(&status)), &long, Vec::new());
    let input = textarea(&overflowing, harness.appearance.input);
    let thumbs = filled(&overflowing, SCROLLBAR_THUMB);
    let [thumb] = thumbs[..] else {
        panic!(
            "one vertical scrollbar.thumb thumb in the first overflowing frame: {thumbs:?} {input:?}"
        );
    };
    let bar = Rect::from_min_max(
        egui::pos2(
            input.right() - ORIGINAL_BORDER_WIDTH - ORIGINAL_SCROLLBAR_SIZE,
            input.top() + ORIGINAL_BORDER_WIDTH,
        ),
        input.right_bottom() - egui::Vec2::splat(ORIGINAL_BORDER_WIDTH),
    );
    assert!(
        near(thumb.left(), bar.left())
            && near(thumb.right(), bar.right())
            && near(thumb.top(), bar.top()),
        "the 10px bar sits inside the right border from the top of the padding box: {thumb:?} {bar:?}"
    );
    let tracks = filled(&overflowing, SCROLLBAR_TRACK);
    assert!(
        tracks.iter().any(|track| near(track.left(), bar.left())
            && near(track.right(), bar.right())
            && near(track.top(), bar.top())
            && near(track.bottom(), bar.bottom())),
        "the scrollbar.track track spans the padding box height: {tracks:?} {bar:?}"
    );
    let [field] = multiline_inputs(&overflowing)[..] else {
        panic!("one multiline input");
    };
    assert!(
        near(
            field.left(),
            input.left() + ORIGINAL_BORDER_WIDTH + ORIGINAL_TEXTAREA_PADDING_LEFT
        ) && near(
            field.top(),
            input.top() + ORIGINAL_BORDER_WIDTH + ORIGINAL_TEXTAREA_PADDING_Y
        ) && near(field.right(), bar.left() - ORIGINAL_TEXTAREA_PADDING_RIGHT),
        "the text wraps in the content box left of the bar: {field:?} {bar:?}"
    );

    let hovered = harness.frame_with(
        Some(Ok(&status)),
        &long,
        vec![egui::Event::PointerMoved(thumb.center())],
    );
    assert!(
        filled(&hovered, SCROLLBAR_THUMB).is_empty()
            && filled(&hovered, SCROLLBAR_THUMB_HOVER)
                .iter()
                .any(|rect| near(rect.left(), thumb.left()) && near(rect.top(), thumb.top())),
        "a hovered thumb is scrollbar.thumbHover"
    );

    let shrunk = harness.frame_with(Some(Ok(&status)), COMMIT_MESSAGE, Vec::new());
    assert!(
        filled(&shrunk, SCROLLBAR_THUMB).is_empty()
            && filled(&shrunk, SCROLLBAR_THUMB_HOVER).is_empty(),
        "the bar leaves in the frame the message fits again"
    );
}

const COMMIT_LINES: &str = "feat: first\n\nthird";
const FITTING_COMMIT_LINES: usize = 3;
const COMMIT_LINE_PRECISION: f32 = 0.3;

#[test]
fn 커밋_메시지_입력_줄은_원본_text_xs처럼_16px_간격이고_입력_전_안내도_16px_줄이며_넷째_줄부터_막대가_생긴다()
 {
    let mut harness = Harness::new();
    crate::ui_tokens::Tokens {
        scrollbar_thumb: SCROLLBAR_THUMB,
        ..crate::ui_tokens::Tokens::resolve(&harness.context)
    }
    .store(&harness.context);
    let status = status();
    let mut found = Vec::new();
    let mut expect = |what: &str, actual: f32, wanted: f32| {
        if (actual - wanted).abs() > COMMIT_LINE_PRECISION {
            found.push(format!("{what}: {actual} instead of {wanted}"));
        }
    };
    let galley = |output: &egui::FullOutput, wanted: &str| {
        output
            .shapes
            .iter()
            .find_map(|clipped| match &clipped.shape {
                egui::Shape::Text(text) if text.galley.text() == wanted => {
                    Some((text.pos, text.galley.clone()))
                }
                _ => None,
            })
            .unwrap_or_else(|| panic!("no {wanted:?}"))
    };
    let placeholder = harness.text_of("git.commitMessagePlaceholder");
    for message in ["", COMMIT_LINES] {
        harness.frame_with(Some(Ok(&status)), message, Vec::new());
        let output = harness.frame_with(Some(Ok(&status)), message, Vec::new());
        let [field] = multiline_inputs(&output)[..] else {
            panic!("one multiline input");
        };
        let shown = if message.is_empty() {
            placeholder.as_str()
        } else {
            message
        };
        let (position, galley) = galley(&output, shown);
        expect(&format!("{shown:?} top"), position.y, field.top());
        for (index, row) in galley.rows.iter().enumerate() {
            expect(
                &format!("{shown:?} row {index} top"),
                row.pos.y,
                index as f32 * ORIGINAL_TEXT_XS_LINE,
            );
            expect(
                &format!("{shown:?} row {index} height"),
                row.size.y,
                ORIGINAL_TEXT_XS_LINE,
            );
        }
        expect(
            &format!("{shown:?} field height"),
            field.height(),
            ORIGINAL_TEXTAREA_ROWS * ORIGINAL_TEXT_XS_LINE,
        );
    }
    let client = ORIGINAL_TEXTAREA_ROWS * ORIGINAL_TEXT_XS_LINE + 2.0 * ORIGINAL_TEXTAREA_PADDING_Y;
    for lines in [FITTING_COMMIT_LINES, FITTING_COMMIT_LINES + 1] {
        let message = vec!["line"; lines].join("\n");
        harness.frame_with(Some(Ok(&status)), &message, Vec::new());
        let output = harness.frame_with(Some(Ok(&status)), &message, Vec::new());
        let thumbs = filled(&output, SCROLLBAR_THUMB);
        if lines == FITTING_COMMIT_LINES {
            assert!(thumbs.is_empty(), "{lines} lines fit rows=3: {thumbs:?}");
            continue;
        }
        let [thumb] = thumbs[..] else {
            panic!("one thumb for {lines} lines: {thumbs:?}");
        };
        let content = lines as f32 * ORIGINAL_TEXT_XS_LINE + 2.0 * ORIGINAL_TEXTAREA_PADDING_Y;
        expect(
            &format!("{lines} lines thumb height"),
            thumb.height(),
            client * client / content,
        );
    }
    assert!(found.is_empty(), "{found:#?}");
}

use super::*;
use crate::button_audit::{Button, Content, Kind};
use crate::git_history;
use taide_model::ids::{PaneId, TabId};

const SCALE: f32 = 2.0;
const PRECISION: f32 = 0.3;
const WIDTHS: [f32; 2] = [240.0, 360.0];
const HEIGHT: f32 = 640.0;
const GRAPH_SIZE: f32 = 240.0;
const DETAIL_GRAPH_SIZE: f32 = 360.0;
const RESIZER_THICKNESS: f32 = 4.0;
const NOW: f64 = 1_000.0;
const SETTLE_FRAMES: usize = 3;
const SCROLL_FRAMES: usize = 60;
const ORIGINAL_ROW: f32 = 24.0;
const ORIGINAL_ROW_PADDING_X: f32 = 8.0;
const ORIGINAL_ROW_INDENT: f32 = 16.0;
const ORIGINAL_ROW_GAP: f32 = 6.0;
const ORIGINAL_ROW_ACTION: f32 = 16.0;
const ORIGINAL_ROW_ACTION_GAP: f32 = 2.0;
const ORIGINAL_SMALL_ICON: f32 = 12.0;
const ORIGINAL_ICON: f32 = 14.0;
const ORIGINAL_LETTER_WIDTH: f32 = 12.0;
const ORIGINAL_STASH_ROW: f32 = 30.0;
const ORIGINAL_APPLY_HEIGHT: f32 = 20.0;
const ORIGINAL_DROP_SIZE: f32 = 22.0;
const ORIGINAL_CLOSE_SIZE: f32 = 20.0;
const ORIGINAL_DETAIL_TITLE: f32 = 28.0;
const ORIGINAL_DETAIL_NOTICE: f32 = 28.0;
const ORIGINAL_HISTORY_HEADER: f32 = 36.0;
const ORIGINAL_HISTORY_ENTRY: f32 = 40.0;
const ORIGINAL_HISTORY_NOTICE: f32 = 32.0;
const ORIGINAL_SUMMARY_LINE: f32 = 16.0;
const ORIGINAL_META_LINE: f32 = 40.0 / 3.0;
const ORIGINAL_META_GAP: f32 = 2.0;
const ORIGINAL_TRACKING_WIDE_EM: f32 = 0.025;
const ORIGINAL_KEYBOARD_STEP: f32 = 0.05;
const ORIGINAL_GRAPH_MIN: f32 = 120.0;
const ORIGINAL_GRAPH_COLLAPSED: f32 = 24.0;
const PERCENT: f32 = 100.0;
const LONG_PATH: &str =
    "packages/synthetic/very/long/directory/name/component-with-a-very-long-file-name.tsx";
const LONG_MESSAGE: &str =
    "WIP on feature/synthetic-long-branch-name: 0123456 a stash message that does not fit";
const MANY_ROWS: usize = 40;
const PARTIAL_SCROLL: f32 = 10.0;
const MANY_STASHES: u32 = 40;
const SCROLLED_STASHES: f32 = 5.0;

struct Scene {
    harness: Harness,
    panels: Panels,
    status: GitStatus,
    stashes: Vec<GitStashEntry>,
    is_stashing: bool,
    log: Vec<LogEntry>,
    files: Option<Result<Vec<CommitFile>, AppError>>,
    graph_size: f32,
    width: f32,
    height: f32,
    branches: Vec<GitBranch>,
    resized: Vec<Option<f32>>,
}

fn stash(index: u32, message: &str) -> GitStashEntry {
    GitStashEntry {
        index,
        message: message.into(),
    }
}

fn commit(id: char, summary: &str) -> LogEntry {
    LogEntry {
        id: id.to_string().repeat(40),
        parents: Vec::new(),
        summary: summary.into(),
        author: "Synthetic Author".into(),
        time_unix: 0.0,
        refs: Vec::new(),
    }
}

fn changed_file(path: &str, kind: GitChangeKind) -> CommitFile {
    CommitFile {
        path: path.into(),
        abs_path: format!("{ROOT}/{path}"),
        orig_path: None,
        orig_abs_path: None,
        kind,
    }
}

fn scaled_input(size: egui::Vec2, events: Vec<egui::Event>) -> egui::RawInput {
    egui::RawInput {
        screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, size)),
        viewports: std::iter::once((
            egui::ViewportId::ROOT,
            egui::ViewportInfo {
                native_pixels_per_point: Some(SCALE),
                ..Default::default()
            },
        ))
        .collect(),
        events,
        ..Default::default()
    }
}

impl Scene {
    fn new(width: f32) -> Self {
        Self {
            harness: Harness::new(),
            panels: Panels::default(),
            status: status(),
            stashes: Vec::new(),
            is_stashing: false,
            log: Vec::new(),
            files: None,
            graph_size: GRAPH_SIZE,
            width,
            height: HEIGHT,
            branches: Vec::new(),
            resized: Vec::new(),
        }
    }

    fn frame(&mut self, events: Vec<egui::Event>) -> egui::FullOutput {
        let Self {
            harness, panels, ..
        } = self;
        panels.shown(&harness.project, &harness.slot, || Collapsed::from_ids(&[]));
        let view = View {
            project: &harness.project,
            slot: &harness.slot,
            status: Some(Ok(&self.status)),
            collapsed: panels
                .collapsed(&harness.project, &harness.slot)
                .expect("the panel is mounted"),
            panel: panels.panel(&harness.project, &harness.slot),
            is_initializing: false,
            remotes: &[],
            branches: &self.branches,
            stashes: &self.stashes,
            is_stashing: self.is_stashing,
            is_syncing: false,
            commit: Commit {
                message: COMMIT_MESSAGE,
                is_committing: false,
                is_generating: false,
            },
            graph: Graph {
                log: &self.log,
                tags: &[],
                commit_files: self
                    .files
                    .as_ref()
                    .map(|files| files.as_ref().map(Vec::as_slice)),
                size: self.graph_size,
                resizer_thickness: RESIZER_THICKNESS,
                now_unix: NOW,
            },
            appearance: &harness.appearance,
            locale: &harness.locale,
            tooltips: &harness.tooltips,
            tooltip_appearance: &harness.tooltip_appearance,
        };
        let mut intents = Vec::new();
        let (glyphs, icons) = (&mut harness.glyphs, &mut harness.icons);
        let mut output = harness.context.run_ui(
            scaled_input(egui::vec2(self.width, self.height), events),
            |ui| {
                let mut deferred = crate::navigation_icons::Deferred::default();
                show(ui, &view, &mut deferred, &mut intents).unwrap();
                deferred.fill(glyphs, icons).unwrap();
            },
        );
        output.textures_delta.clear();
        for intent in intents {
            match intent {
                ShellIntent::Git(Intent::ResizeGraph { height, .. }) => {
                    self.resized.push(height);
                    panels.resize_graph(&harness.project, &harness.slot, height, Instant::now());
                }
                ShellIntent::Git(Intent::Select {
                    selected, anchor, ..
                }) => {
                    panels.select(&harness.project, &harness.slot, selected, anchor);
                }
                ShellIntent::Git(Intent::RowMenu { target, .. }) => {
                    panels.open_menu(&harness.project, &harness.slot, target);
                }
                ShellIntent::Git(Intent::GraphMenu { commit, .. }) => {
                    panels.open_graph_menu(&harness.project, &harness.slot, commit);
                }
                _ => {}
            }
        }
        panels.finish_frame();
        output
    }

    fn settle(&mut self) -> egui::FullOutput {
        let mut output = self.frame(Vec::new());
        for _ in 1..SETTLE_FRAMES {
            output = self.frame(Vec::new());
        }
        output
    }

    fn hover(&mut self, position: egui::Pos2) -> egui::FullOutput {
        self.frame(vec![egui::Event::PointerMoved(position)]);
        self.settle()
    }

    fn scroll(&mut self, position: egui::Pos2, distance: f32) {
        self.frame(vec![
            egui::Event::PointerMoved(position),
            egui::Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: egui::vec2(0.0, -distance),
                phase: egui::TouchPhase::Move,
                modifiers: egui::Modifiers::NONE,
            },
        ]);
        for _ in 0..SCROLL_FRAMES {
            self.frame(Vec::new());
        }
    }

    fn press_key(&mut self, key: Key) -> egui::FullOutput {
        self.frame(
            [true, false]
                .map(|pressed| egui::Event::Key {
                    key,
                    physical_key: None,
                    pressed,
                    repeat: false,
                    modifiers: egui::Modifiers::NONE,
                })
                .into(),
        );
        self.settle()
    }

    fn screen(&self) -> Rect {
        Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(self.width, self.height))
    }

    fn buttons(&self, output: &egui::FullOutput) -> Vec<Button> {
        button_audit::buttons(output, self.screen())
    }

    fn section(&self, output: &egui::FullOutput, section: Section) -> Rect {
        let title = self.harness.text_of(model::section_title(section));
        labelled(&self.buttons(output), &title)
            .first()
            .unwrap_or_else(|| panic!("no {title} header"))
            .rect
    }

    fn graph_line(&self, output: &egui::FullOutput) -> Rect {
        let header = self.section(output, Section::Graph);
        Rect::from_x_y_ranges(
            0.0..=self.width,
            header.top() - RESIZER_THICKNESS..=header.top(),
        )
    }

    fn with_graph(mut self) -> Self {
        self.log = vec![
            commit('a', "test(fixture): first"),
            commit('b', "test(fixture): second"),
        ];
        self
    }

    fn with_detail(self, files: Option<Result<Vec<CommitFile>, AppError>>) -> Self {
        let mut scene = self.with_graph();
        scene.files = files;
        scene.graph_size = DETAIL_GRAPH_SIZE;
        scene.settle();
        let (project, slot) = (scene.harness.project.clone(), scene.harness.slot.clone());
        let selected = scene.log[0].id.clone();
        scene.panels.select_commit(&project, &slot, Some(selected));
        scene
    }
}

fn top_down(mut buttons: Vec<Button>) -> Vec<Button> {
    buttons.sort_by(|a, b| a.rect.top().total_cmp(&b.rect.top()));
    buttons
}

fn labelled(buttons: &[Button], label: &str) -> Vec<Button> {
    top_down(
        buttons
            .iter()
            .filter(|button| button.label == label)
            .cloned()
            .collect(),
    )
}

fn flat_shapes(output: &egui::FullOutput) -> impl Iterator<Item = (&egui::Shape, Rect)> {
    output.shapes.iter().flat_map(|clipped| {
        let shapes = match &clipped.shape {
            egui::Shape::Vec(shapes) => shapes.iter().collect::<Vec<_>>(),
            shape => vec![shape],
        };
        shapes
            .into_iter()
            .map(|shape| (shape, clipped.clip_rect))
            .collect::<Vec<_>>()
    })
}

fn texts(output: &egui::FullOutput, area: Rect) -> Vec<(String, Rect)> {
    flat_shapes(output)
        .filter_map(|(shape, clip)| match shape {
            egui::Shape::Text(text) => Some((
                text.galley.text().to_owned(),
                text.galley
                    .rect
                    .translate(text.pos.to_vec2())
                    .intersect(clip),
            )),
            _ => None,
        })
        .filter(|(_, rect)| rect.is_positive() && area.contains(rect.center()))
        .collect()
}

fn text_named(output: &egui::FullOutput, area: Rect, wanted: &str) -> Rect {
    texts(output, area)
        .into_iter()
        .find(|(text, _)| text == wanted)
        .unwrap_or_else(|| panic!("no {wanted:?} in {area:?}: {:?}", texts(output, area)))
        .1
}

fn letter_spacing(output: &egui::FullOutput, wanted: &str) -> Option<f32> {
    flat_shapes(output).find_map(|(shape, _)| match shape {
        egui::Shape::Text(text) if text.galley.text() == wanted => {
            Some(text.galley.job.sections[0].format.extra_letter_spacing)
        }
        _ => None,
    })
}

fn icons(output: &egui::FullOutput, area: Rect) -> Vec<Content> {
    button_audit::content(output, area)
        .into_iter()
        .filter(|content| content.kind == Kind::Icon)
        .collect()
}

fn horizontal_lines(output: &egui::FullOutput, color: Color32) -> Vec<Rect> {
    flat_shapes(output)
        .filter_map(|(shape, _)| match shape {
            egui::Shape::LineSegment { points, stroke }
                if points[0].y == points[1].y && stroke.color == color =>
            {
                Some(Rect::from_x_y_ranges(
                    points[0].x..=points[1].x,
                    points[0].y - stroke.width / 2.0..=points[0].y + stroke.width / 2.0,
                ))
            }
            egui::Shape::Rect(rect)
                if rect.fill == color && rect.rect.height() <= ORIGINAL_BORDER_WIDTH =>
            {
                Some(rect.rect)
            }
            _ => None,
        })
        .collect()
}

fn expect(found: &mut Vec<String>, what: &str, actual: f32, wanted: f32) {
    if (actual - wanted).abs() > PRECISION {
        found.push(format!("{what}: {actual} instead of {wanted}"));
    }
}

fn expect_box(found: &mut Vec<String>, what: &str, actual: Rect, wanted: Rect) {
    for (side, actual, wanted) in [
        ("left", actual.left(), wanted.left()),
        ("right", actual.right(), wanted.right()),
        ("top", actual.top(), wanted.top()),
        ("bottom", actual.bottom(), wanted.bottom()),
    ] {
        expect(found, &format!("{what} {side}"), actual, wanted);
    }
}

fn right_box(right: f32, center: f32, size: f32) -> Rect {
    Rect::from_min_size(
        egui::pos2(right - size, center - size / 2.0),
        egui::Vec2::splat(size),
    )
}

#[test]
fn stash_목록의_행은_원본_px_2_py_1_gap_1_5처럼_30px이고_아이콘_글_apply_drop이_행_세로_가운데이며_버튼_내용은_상자_가운데다()
 {
    let mut found = Vec::new();
    let mut measured = 0;
    for (width, is_stashing) in WIDTHS.into_iter().flat_map(|width| {
        [false, true]
            .into_iter()
            .map(move |is_stashing| (width, is_stashing))
    }) {
        let mut scene = Scene::new(width);
        scene.stashes = vec![stash(0, "WIP: short"), stash(1, LONG_MESSAGE)];
        scene.is_stashing = is_stashing;
        let output = scene.settle();
        let buttons = scene.buttons(&output);
        let applies = labelled(&buttons, &scene.harness.text_of("git.stashApply"));
        let drops = labelled(&buttons, &scene.harness.text_of("git.stashDrop"));
        assert_eq!((applies.len(), drops.len()), (2, 2), "{buttons:#?}");
        for group in [&applies, &drops] {
            measured += group
                .iter()
                .filter(|button| button.block().is_some())
                .count();
            found.extend(button_audit::findings(group, |_| true));
        }
        let top = scene.section(&output, Section::Stashes).bottom();
        for (index, (apply, drop)) in applies.iter().zip(&drops).enumerate() {
            let what = format!("{width} stash {index}");
            let row = Rect::from_x_y_ranges(
                ORIGINAL_ROW_INDENT..=width,
                top + index as f32 * ORIGINAL_STASH_ROW
                    ..=top + (index + 1) as f32 * ORIGINAL_STASH_ROW,
            );
            let center = row.center().y;
            expect_box(
                &mut found,
                &format!("{what} drop"),
                drop.rect,
                right_box(
                    row.right() - ORIGINAL_ROW_PADDING_X,
                    center,
                    ORIGINAL_DROP_SIZE,
                ),
            );
            for (side, actual, wanted) in [
                (
                    "right",
                    apply.rect.right(),
                    drop.rect.left() - ORIGINAL_ROW_GAP,
                ),
                ("center", apply.rect.center().y, center),
                ("height", apply.rect.height(), ORIGINAL_APPLY_HEIGHT),
            ] {
                expect(&mut found, &format!("{what} apply {side}"), actual, wanted);
            }
            let left = Rect::from_min_max(row.min, egui::pos2(apply.rect.left(), row.bottom()));
            let [archive] = icons(&output, left)[..] else {
                panic!("one archive icon in {left:?}");
            };
            expect_box(
                &mut found,
                &format!("{what} archive"),
                archive.rect,
                Rect::from_min_size(
                    egui::pos2(
                        row.left() + ORIGINAL_ROW_PADDING_X,
                        center - ORIGINAL_ICON / 2.0,
                    ),
                    egui::Vec2::splat(ORIGINAL_ICON),
                ),
            );
            let messages = texts(&output, left);
            let [(message, text)] = &messages[..] else {
                panic!("one message in {left:?}: {messages:?}");
            };
            expect(
                &mut found,
                &format!("{what} message left"),
                text.left(),
                archive.rect.right() + ORIGINAL_ROW_GAP,
            );
            expect(
                &mut found,
                &format!("{what} message center"),
                text.center().y,
                center,
            );
            if text.right() > apply.rect.left() - ORIGINAL_ROW_GAP + PRECISION {
                found.push(format!("{what}: {message:?} {text:?} runs under Apply"));
            }
        }
    }
    assert!(found.is_empty(), "{found:#?}");
    assert_eq!(measured, 16);
}

#[test]
fn 커밋_상세의_제목_닫기_파일_행은_원본_h_6_px_2_gap_1_5와_size_5처럼_자기_줄_세로_가운데다() {
    let mut found = Vec::new();
    let mut measured = 0;
    let files = [
        ("src/short.rs", GitChangeKind::Modified, "M"),
        (LONG_PATH, GitChangeKind::Added, "A"),
        ("removed.txt", GitChangeKind::Deleted, "D"),
    ];
    for width in WIDTHS {
        let mut scene = Scene::new(width).with_detail(Some(Ok(files
            .iter()
            .map(|(path, kind, _)| changed_file(path, *kind))
            .collect())));
        let output = scene.settle();
        let buttons = scene.buttons(&output);
        let [close] = &labelled(&buttons, &scene.harness.text_of("common.close"))[..] else {
            panic!("one close button: {buttons:#?}");
        };
        let rows = files.map(|(path, ..)| {
            labelled(&buttons, path)
                .pop()
                .unwrap_or_else(|| panic!("no {path} row"))
        });
        let header_top = rows[0].rect.top() - ORIGINAL_ROW;
        let title =
            Rect::from_x_y_ranges(0.0..=width, header_top - ORIGINAL_DETAIL_TITLE..=header_top);
        found.extend(button_audit::findings(std::slice::from_ref(close), |_| {
            true
        }));
        found.extend(button_audit::findings(&rows, |_| false));
        measured += rows
            .iter()
            .chain(std::iter::once(close))
            .filter(|button| button.block().is_some())
            .count();
        let what = |name: &str| format!("{width} {name}");
        expect_box(
            &mut found,
            &what("close"),
            close.rect,
            right_box(
                width - ORIGINAL_ROW_PADDING_X,
                title.center().y,
                ORIGINAL_CLOSE_SIZE,
            ),
        );
        let beside = Rect::from_min_max(title.min, egui::pos2(close.rect.left(), title.bottom()));
        let title_texts = texts(&output, beside);
        let [(_, summary), (_, hash)] = &title_texts[..] else {
            panic!("a summary and a hash: {title_texts:?}");
        };
        for (name, actual, wanted) in [
            ("summary left", summary.left(), ORIGINAL_ROW_PADDING_X),
            ("summary center", summary.center().y, title.center().y),
            ("hash left", hash.left(), summary.right() + ORIGINAL_ROW_GAP),
            ("hash center", hash.center().y, title.center().y),
        ] {
            expect(&mut found, &what(name), actual, wanted);
        }
        let heading = scene.harness.text_of("git.changedFiles").to_uppercase();
        let header = Rect::from_x_y_ranges(0.0..=width, header_top..=header_top + ORIGINAL_ROW);
        let heading_text = text_named(&output, header, &heading);
        let count = text_named(&output, header, "3");
        for (name, actual, wanted) in [
            ("heading left", heading_text.left(), ORIGINAL_ROW_PADDING_X),
            ("heading center", heading_text.center().y, header.center().y),
            ("count center", count.center().y, header.center().y),
        ] {
            expect(&mut found, &what(name), actual, wanted);
        }
        for (index, (row, (_, _, letter))) in rows.iter().zip(&files).enumerate() {
            let name = |part: &str| what(&format!("file {index} {part}"));
            expect_box(
                &mut found,
                &name("row"),
                row.rect,
                Rect::from_x_y_ranges(
                    0.0..=width,
                    header.bottom() + index as f32 * ORIGINAL_ROW
                        ..=header.bottom() + (index + 1) as f32 * ORIGINAL_ROW,
                ),
            );
            let letter = text_named(&output, row.rect, letter);
            let path = texts(&output, row.rect)
                .into_iter()
                .map(|(_, rect)| rect)
                .min_by(|a, b| a.left().total_cmp(&b.left()))
                .unwrap();
            let letter_center = width - ORIGINAL_ROW_PADDING_X - ORIGINAL_LETTER_WIDTH / 2.0;
            for (part, actual, wanted) in [
                ("letter x", letter.center().x, letter_center),
                ("letter y", letter.center().y, row.rect.center().y),
                ("path left", path.left(), ORIGINAL_ROW_PADDING_X),
                ("path center", path.center().y, row.rect.center().y),
            ] {
                expect(&mut found, &name(part), actual, wanted);
            }
            let path_end =
                letter_center - ORIGINAL_LETTER_WIDTH / 2.0 - ORIGINAL_ROW_GAP + PRECISION;
            if path.right() > path_end {
                found.push(format!("{} {path:?} runs under the letter", name("path")));
            }
        }
    }
    assert!(found.is_empty(), "{found:#?}");
    assert_eq!(measured, 8);
}

#[test]
fn 커밋_상세의_실패와_로딩_안내는_원본_px_2_py_1_5_text_xs처럼_파일_머리_아래_왼쪽_28px_줄에_놓인다()
 {
    let mut found = Vec::new();
    for (files, key) in [
        (
            Some(Err(AppError::NotFound("synthetic".into()))),
            "editor.diffLoadFailed",
        ),
        (None, "common.loading"),
    ] {
        let mut scene = Scene::new(WIDTHS[0]).with_detail(files);
        let output = scene.settle();
        let notice = text_named(&output, scene.screen(), &scene.harness.text_of(key));
        expect(
            &mut found,
            &format!("{key} left"),
            notice.left(),
            ORIGINAL_ROW_PADDING_X,
        );
        expect(
            &mut found,
            &format!("{key} center"),
            notice.center().y,
            HEIGHT - ORIGINAL_DETAIL_NOTICE / 2.0,
        );
    }
    assert!(found.is_empty(), "{found:#?}");
}

fn history(
    harness: &mut Harness,
    panel: &git_history::Panel,
    entries: Option<Result<&[LogEntry], &AppError>>,
) -> egui::FullOutput {
    let theme = {
        let state = taide_runtime::AppState::new(AppPaths::new(
            std::env::temp_dir().join(format!("taide-git-history-ui-{}", ProjectId::new())),
        ));
        taide_runtime::theme_actions::theme_get(&state, "taide-dark".into()).unwrap()
    };
    let view = git_history::View {
        panel,
        entries,
        appearance: git_history::Appearance::new(&theme).unwrap(),
        locale: &harness.locale,
        tooltips: &harness.tooltips,
        tooltip_appearance: &harness.tooltip_appearance,
        now_unix: NOW,
    };
    let (glyphs, icons) = (&mut harness.glyphs, &mut harness.icons);
    let mut output = harness.context.run_ui(
        scaled_input(egui::vec2(git_history::PANEL_WIDTH, HEIGHT), Vec::new()),
        |ui| {
            let mut deferred = crate::navigation_icons::Deferred::default();
            let rect = ui.max_rect();
            let (body, _) =
                git_history::header(ui, rect, &view, &mut deferred, &mut Vec::new()).unwrap();
            git_history::list(ui, body, &view);
            deferred.fill(glyphs, icons).unwrap();
        },
    );
    output.textures_delta.clear();
    output
}

fn history_panel(selected: Option<LogEntry>) -> git_history::Panel {
    git_history::Panel {
        project: ProjectId::new(),
        path: "/synthetic/git/src/file.rs".into(),
        selected,
        owner: TabId::new(),
        pane: PaneId::new(),
    }
}

#[test]
fn 파일_이력_머리는_원본_h_9_border_b처럼_뒤로_제목_닫기를_테두리_위_35px의_가운데에_놓는다() {
    let mut found = Vec::new();
    let mut measured = 0;
    let center = (ORIGINAL_HISTORY_HEADER - ORIGINAL_BORDER_WIDTH) / 2.0;
    for selected in [None, Some(commit('a', "test(fixture): first"))] {
        let mut harness = Harness::new();
        let is_selected = selected.is_some();
        let panel = history_panel(selected);
        history(&mut harness, &panel, Some(Ok(&[])));
        let output = history(&mut harness, &panel, Some(Ok(&[])));
        let header = Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(git_history::PANEL_WIDTH, ORIGINAL_HISTORY_HEADER),
        );
        let buttons = button_audit::buttons(&output, header);
        found.extend(button_audit::findings(&buttons, |_| true));
        measured += buttons
            .iter()
            .filter(|button| button.block().is_some())
            .count();
        let what = |name: &str| format!("selected={is_selected} {name}");
        let [close] = &labelled(&buttons, &harness.text_of("common.close"))[..] else {
            panic!("one close button: {buttons:#?}");
        };
        expect_box(
            &mut found,
            &what("close"),
            close.rect,
            right_box(
                header.right() - ORIGINAL_ROW_PADDING_X,
                center,
                ORIGINAL_CLOSE_SIZE,
            ),
        );
        let title = if is_selected {
            "file.rs".to_owned()
        } else {
            harness.text_of("git.fileHistory")
        };
        let title = text_named(&output, header, &title);
        let title_left = if is_selected {
            let [back] = &labelled(&buttons, &harness.text_of("git.fileHistory"))[..] else {
                panic!("one back button: {buttons:#?}");
            };
            expect_box(
                &mut found,
                &what("back"),
                back.rect,
                right_box(
                    ORIGINAL_ROW_PADDING_X + ORIGINAL_CLOSE_SIZE,
                    center,
                    ORIGINAL_CLOSE_SIZE,
                ),
            );
            back.rect.right() + ORIGINAL_ROW_GAP
        } else {
            ORIGINAL_ROW_PADDING_X
        };
        expect(&mut found, &what("title left"), title.left(), title_left);
        expect(&mut found, &what("title center"), title.center().y, center);
    }
    assert!(found.is_empty(), "{found:#?}");
    assert_eq!(measured, 3);
}

#[test]
fn 파일_이력_항목은_원본_h_10_flex_col_justify_center_gap_0_5처럼_16px_요약_줄과_13px_메타_줄을_가운데에_쌓는다()
 {
    let mut found = Vec::new();
    let mut harness = Harness::new();
    let panel = history_panel(None);
    let log = [
        commit('a', "test(fixture): first"),
        commit('b', LONG_MESSAGE),
        commit('c', "test(fixture): third"),
    ];
    history(&mut harness, &panel, Some(Ok(&log)));
    let output = history(&mut harness, &panel, Some(Ok(&log)));
    let body = Rect::from_min_max(
        egui::pos2(0.0, ORIGINAL_HISTORY_HEADER),
        egui::pos2(git_history::PANEL_WIDTH, HEIGHT),
    );
    let rows = top_down(button_audit::buttons(&output, body));
    found.extend(button_audit::findings(&rows, |_| false));
    let block = ORIGINAL_SUMMARY_LINE + ORIGINAL_META_GAP + ORIGINAL_META_LINE;
    let summary_center = (ORIGINAL_HISTORY_ENTRY - block + ORIGINAL_SUMMARY_LINE) / 2.0;
    let meta_center = (ORIGINAL_HISTORY_ENTRY + block - ORIGINAL_META_LINE) / 2.0;
    for (index, row) in rows.iter().enumerate() {
        let what = |name: &str| format!("entry {index} {name}");
        expect_box(
            &mut found,
            &what("row"),
            row.rect,
            Rect::from_min_size(
                egui::pos2(0.0, body.top() + index as f32 * ORIGINAL_HISTORY_ENTRY),
                egui::vec2(git_history::PANEL_WIDTH, ORIGINAL_HISTORY_ENTRY),
            ),
        );
        let lines = texts(&output, row.rect);
        let [(_, summary), meta @ ..] = &lines[..] else {
            panic!("a summary and its meta line: {lines:?}");
        };
        assert_eq!(meta.len(), 3, "author, age and hash: {meta:?}");
        expect(
            &mut found,
            &what("summary center"),
            summary.center().y - row.rect.top(),
            summary_center,
        );
        expect(
            &mut found,
            &what("summary left"),
            summary.left(),
            ORIGINAL_ROW_PADDING_X,
        );
        let mut left = ORIGINAL_ROW_PADDING_X;
        for (text, rect) in meta {
            expect(
                &mut found,
                &what(&format!("{text} left")),
                rect.left(),
                left,
            );
            expect(
                &mut found,
                &what(&format!("{text} center")),
                rect.center().y - row.rect.top(),
                meta_center,
            );
            left = rect.right() + ORIGINAL_ROW_GAP;
        }
    }
    assert!(found.is_empty(), "{found:#?}");
    assert_eq!(rows.len(), log.len());
}

#[test]
fn 파일_이력_목록의_실패_로딩_빈_안내는_원본_px_2_py_2_text_xs처럼_왼쪽_32px_줄에_놓인다() {
    let mut found = Vec::new();
    let error = AppError::NotFound("synthetic".into());
    let panel = history_panel(None);
    for (entries, key) in [
        (Some(Err(&error)), "editor.diffLoadFailed"),
        (None, "common.loading"),
        (Some(Ok(&[][..])), "git.noFileHistory"),
    ] {
        let mut harness = Harness::new();
        history(&mut harness, &panel, entries);
        let output = history(&mut harness, &panel, entries);
        let notice = text_named(&output, Rect::EVERYTHING, &harness.text_of(key));
        expect(
            &mut found,
            &format!("{key} left"),
            notice.left(),
            ORIGINAL_ROW_PADDING_X,
        );
        expect(
            &mut found,
            &format!("{key} center"),
            notice.center().y,
            ORIGINAL_HISTORY_HEADER + ORIGINAL_HISTORY_NOTICE / 2.0,
        );
    }
    assert!(found.is_empty(), "{found:#?}");
}

#[test]
fn 변경_행_hover_동작은_원본_size_4_gap_0_5처럼_행_세로_가운데에_놓이고_상태_글자를_대신하며_경로는_덮이지_않고_줄어든다()
 {
    let mut found = Vec::new();
    let mut measured = 0;
    let cases = [
        (LONG_PATH, true, vec!["git.unstageChanges", "git.openFile"]),
        (
            LONG_PATH,
            false,
            vec!["git.stageChanges", "git.discard", "git.openFile"],
        ),
        ("a.txt", true, vec!["git.unstageChanges", "git.openFile"]),
        (
            "a.txt",
            false,
            vec!["git.stageChanges", "git.discard", "git.openFile"],
        ),
    ];
    for (width, (path, is_staged, keys)) in WIDTHS
        .into_iter()
        .flat_map(|width| cases.clone().map(|case| (width, case)))
    {
        let mut scene = Scene::new(width);
        let kind = Some(GitChangeKind::Modified);
        scene.status.rows = vec![if is_staged {
            row(path, kind, None)
        } else {
            row(path, None, kind)
        }];
        let what = |name: &str| format!("{width} staged={is_staged} {path} {name}");
        let resting = scene.settle();
        let section = if is_staged {
            Section::Staged
        } else {
            Section::Changes
        };
        let header = scene.section(&resting, section);
        let line = Rect::from_min_size(
            egui::pos2(ORIGINAL_ROW_INDENT, header.bottom()),
            egui::vec2(width - ORIGINAL_ROW_INDENT, ORIGINAL_ROW),
        );
        let path_end = |output: &egui::FullOutput| {
            texts(output, line)
                .into_iter()
                .filter(|(text, _)| text != "M")
                .map(|(_, rect)| rect.right())
                .fold(0.0, f32::max)
        };
        let letter = text_named(&resting, line, "M");
        expect(
            &mut found,
            &what("letter x"),
            letter.center().x,
            width - ORIGINAL_ROW_PADDING_X - ORIGINAL_LETTER_WIDTH / 2.0,
        );
        expect(
            &mut found,
            &what("letter y"),
            letter.center().y,
            line.center().y,
        );
        let hovered = scene.hover(line.left_center() + egui::vec2(ORIGINAL_ROW, 0.0));
        if texts(&hovered, line).iter().any(|(text, _)| text == "M") {
            found.push(what("still shows its status letter"));
        }
        let buttons = scene.buttons(&hovered);
        let actions = keys
            .iter()
            .flat_map(|key| labelled(&buttons, &scene.harness.text_of(key)))
            .collect::<Vec<_>>();
        assert_eq!(actions.len(), keys.len(), "{}", what("actions"));
        found.extend(button_audit::findings(&actions, |_| true));
        for (index, action) in actions.iter().rev().enumerate() {
            let right = width
                - ORIGINAL_ROW_PADDING_X
                - index as f32 * (ORIGINAL_ROW_ACTION + ORIGINAL_ROW_ACTION_GAP);
            expect_box(
                &mut found,
                &what(&action.label),
                action.rect,
                right_box(right, line.center().y, ORIGINAL_ROW_ACTION),
            );
            let [icon] = icons(&hovered, action.rect)[..] else {
                panic!("one icon in {action:?}");
            };
            measured += 1;
            expect_box(
                &mut found,
                &what(&format!("{} icon", action.label)),
                icon.rect,
                Rect::from_center_size(
                    action.rect.center(),
                    egui::Vec2::splat(ORIGINAL_SMALL_ICON),
                ),
            );
        }
        let limit = actions[0].rect.left() - ORIGINAL_ROW_GAP;
        if path_end(&hovered) > limit + PRECISION {
            found.push(format!(
                "{}: {} past {limit}",
                what("path is covered"),
                path_end(&hovered)
            ));
        }
        if path == LONG_PATH && path_end(&resting) <= limit {
            found.push(what("path was not shortened by the hover"));
        }
        for (text, rect) in texts(&hovered, line) {
            expect(&mut found, &what(&text), rect.center().y, line.center().y);
        }
        let on_action = scene.hover(actions[0].rect.center());
        if !filled(&on_action, scene.harness.appearance.button_hover)
            .iter()
            .any(|rect| {
                (rect.size() - egui::Vec2::splat(ORIGINAL_ROW_ACTION)).length() <= PRECISION
            })
        {
            found.push(what("no hover background on the pointed action"));
        }
    }
    assert!(found.is_empty(), "{found:#?}");
    assert_eq!(measured, 20);
}

#[test]
fn 구역_머리는_원본_h_6_border_t처럼_테두리를_상자_안_첫_1px에_두고_글자_배지_hover_동작을_그_아래_23px의_가운데에_놓는다()
 {
    let mut found = Vec::new();
    let mut measured = 0;
    for width in WIDTHS {
        let mut scene = Scene::new(width).with_graph();
        scene.stashes = vec![stash(0, "WIP: short")];
        let resting = scene.settle();
        for (section, action) in [
            (Section::Staged, Some("git.unstageAll")),
            (Section::Changes, Some("git.stageAll")),
            (Section::Stashes, None),
            (Section::Graph, None),
        ] {
            let header = scene.section(&resting, section);
            let what = |name: &str| format!("{width} {section:?} {name}");
            let center =
                header.top() + ORIGINAL_BORDER_WIDTH + (ORIGINAL_ROW - ORIGINAL_BORDER_WIDTH) / 2.0;
            let hovered = scene.hover(egui::pos2(ORIGINAL_ROW_ACTION, header.center().y));
            let border = Rect::from_min_size(
                header.min,
                egui::vec2(header.width(), ORIGINAL_BORDER_WIDTH),
            );
            if !horizontal_lines(&hovered, scene.harness.appearance.border)
                .iter()
                .any(|line| {
                    (line.top() - border.top()).abs() <= PRECISION
                        && (line.bottom() - border.bottom()).abs() <= PRECISION
                })
            {
                found.push(what("border-t is not the first pixel of the box"));
            }
            for content in button_audit::content(&hovered, header) {
                measured += 1;
                expect(
                    &mut found,
                    &what(&format!("{:?} center", content.kind)),
                    content.rect.center().y,
                    center,
                );
            }
            let title = scene
                .harness
                .text_of(model::section_title(section))
                .to_uppercase();
            let spacing = letter_spacing(&hovered, &title).expect("the whole title fits");
            let tracking = HEADER_TEXT_SIZE * ORIGINAL_TRACKING_WIDE_EM;
            if (spacing - tracking).abs() > f32::EPSILON {
                found.push(format!(
                    "{}: {spacing} instead of {tracking}",
                    what("letter spacing")
                ));
            }
            let buttons = scene.buttons(&hovered);
            if let Some(key) = action {
                let [button] = &labelled(&buttons, &scene.harness.text_of(key))[..] else {
                    panic!("one {key} action: {buttons:#?}");
                };
                expect_box(
                    &mut found,
                    &what(key),
                    button.rect,
                    right_box(width - ORIGINAL_ROW_PADDING_X, center, ORIGINAL_ROW_ACTION),
                );
                found.extend(button_audit::findings(std::slice::from_ref(button), |_| {
                    true
                }));
                for (text, rect) in texts(&hovered, header) {
                    if rect.right() > button.rect.left() - ORIGINAL_ROW_GAP + PRECISION {
                        found.push(format!("{}: {text} {rect:?}", what("covered")));
                    }
                }
            }
        }
    }
    assert!(found.is_empty(), "{found:#?}");
    assert_eq!(measured, 28);
}

#[test]
fn 커밋_상세의_파일_머리_글자는_원본_tracking_wide_자간을_쓴다() {
    let mut scene = Scene::new(WIDTHS[1]).with_detail(Some(Ok(Vec::new())));
    let output = scene.settle();
    let heading = scene.harness.text_of("git.changedFiles").to_uppercase();
    assert_eq!(
        letter_spacing(&output, &heading),
        Some(HEADER_TEXT_SIZE * ORIGINAL_TRACKING_WIDE_EM)
    );
}

#[test]
fn git_패널_머리의_내용은_원본_h_8_border_b처럼_테두리_위_31px의_가운데에_놓인다() {
    let mut scene = Scene::new(WIDTHS[1]);
    let output = scene.settle();
    let header = Rect::from_min_size(
        egui::Pos2::ZERO,
        egui::vec2(WIDTHS[1], ORIGINAL_HEADER_HEIGHT),
    );
    let center = (ORIGINAL_HEADER_HEIGHT - ORIGINAL_BORDER_WIDTH) / 2.0;
    let mut found = Vec::new();
    let contents = button_audit::content(&output, header);
    for content in &contents {
        expect(
            &mut found,
            &format!("{:?} {:?}", content.kind, content.rect),
            content.rect.center().y,
            center,
        );
    }
    let buttons = button_audit::buttons(&output, header);
    for button in &buttons {
        expect(
            &mut found,
            &format!("{} {:?}", button.label, button.rect),
            button.rect.center().y,
            center,
        );
    }
    assert!(found.is_empty(), "{found:#?}");
    assert!(contents.len() >= 6 && buttons.len() == HEADER_MIN_BUTTONS);
}

#[test]
fn 고정된_구역_머리_위의_포인터는_원본_sticky_z_10처럼_그_머리만_hover하고_아래에_깔린_행과_머리는_hover하지_않는다()
 {
    let mut found = Vec::new();
    for (staged, scrolled_rows) in [(0, 3), (2, 2)] {
        let mut scene = Scene::new(WIDTHS[1]);
        let kind = Some(GitChangeKind::Modified);
        scene.status.rows = (0..staged)
            .map(|index| row(&format!("staged-{index}.rs"), kind, None))
            .chain((0..MANY_ROWS).map(|index| row(&format!("changed-{index}.rs"), None, kind)))
            .collect();
        let resting = scene.settle();
        let section = if staged > 0 {
            Section::Staged
        } else {
            Section::Changes
        };
        let pinned = scene.section(&resting, section);
        let scroll = scrolled_rows as f32 * ORIGINAL_ROW + PARTIAL_SCROLL;
        scene.scroll(
            pinned.center() + egui::vec2(0.0, 4.0 * ORIGINAL_ROW),
            scroll,
        );
        let pointer = egui::pos2(
            pinned.center().x,
            pinned.bottom() - (ORIGINAL_ROW - PARTIAL_SCROLL) / 2.0 + PARTIAL_SCROLL / 2.0,
        );
        let output = scene.hover(pointer);
        let what = format!("staged={staged}");
        let covered = scene
            .buttons(&output)
            .into_iter()
            .filter(|button| {
                button.rect.top() < pinned.bottom() - PRECISION
                    && button.rect.bottom() > pinned.bottom() + PRECISION
                    && button.rect.contains(pointer)
            })
            .count();
        assert_eq!(
            covered, 1,
            "{what}: one item is half under the pinned header"
        );
        let shown = |keys: &[&str]| {
            let buttons = scene.buttons(&output);
            keys.iter()
                .map(|key| labelled(&buttons, &scene.harness.text_of(key)).len())
                .sum::<usize>()
        };
        let rows = shown(&["git.stageChanges", "git.unstageChanges", "git.discard"]);
        let headers = shown(&["git.stageAll", "git.unstageAll"]);
        if rows != 0 || headers != 1 {
            found.push(format!(
                "{what}: {rows} row actions and {headers} header actions under one pointer"
            ));
        }
    }
    assert!(found.is_empty(), "{found:#?}");
}

#[test]
fn stash_구역_머리는_원본_sticky_top_0처럼_stash를_내려도_목록_위에_붙고_아래에_깔린_stash는_hover하지_않는다()
 {
    let mut scene = Scene::new(WIDTHS[1]);
    scene.stashes = (0..MANY_STASHES)
        .map(|index| stash(index, "WIP: short"))
        .collect();
    let resting = scene.settle();
    let list_top = scene.section(&resting, Section::Staged).top();
    let header = scene.section(&resting, Section::Stashes);
    let scroll = header.top() - list_top + SCROLLED_STASHES * ORIGINAL_STASH_ROW + PARTIAL_SCROLL;
    scene.scroll(header.center(), scroll);
    let output = scene.settle();
    let pinned = scene.section(&output, Section::Stashes);
    let mut found = Vec::new();
    expect(&mut found, "pinned stash header", pinned.top(), list_top);
    let pointer = egui::pos2(
        pinned.center().x,
        list_top + ORIGINAL_ROW - PARTIAL_SCROLL / 2.0,
    );
    let output = scene.hover(pointer);
    let hover = scene.harness.appearance.hover;
    let hovered = filled(&output, hover)
        .into_iter()
        .filter(|rect| rect.height() > ORIGINAL_ROW + PRECISION)
        .collect::<Vec<_>>();
    if !hovered.is_empty() {
        found.push(format!("covered stashes are hovered: {hovered:?}"));
    }
    assert!(found.is_empty(), "{found:#?}");
}

#[test]
fn 목록_위에_붙은_stash_머리로_그래프_머리에서_위_화살표로_가면_원본처럼_스크롤하지_않고_초점만_옮긴다()
 {
    let mut scene = Scene::new(WIDTHS[1]).with_graph();
    scene.stashes = (0..MANY_STASHES)
        .map(|index| stash(index, "WIP: short"))
        .collect();
    let resting = scene.settle();
    let list_top = scene.section(&resting, Section::Staged).top();
    let header = scene.section(&resting, Section::Stashes);
    let scroll = header.top() - list_top + SCROLLED_STASHES * ORIGINAL_STASH_ROW + PARTIAL_SCROLL;
    scene.scroll(
        egui::pos2(header.center().x, list_top + ORIGINAL_ROW),
        scroll,
    );
    scene.frame(vec![egui::Event::PointerGone]);
    let applies = |scene: &Scene, output: &egui::FullOutput| {
        labelled(
            &scene.buttons(output),
            &scene.harness.text_of("git.stashApply"),
        )
        .into_iter()
        .map(|button| button.rect.top())
        .collect::<Vec<_>>()
    };
    let output = scene.settle();
    assert_eq!(scene.section(&output, Section::Stashes).top(), list_top);
    let before = applies(&scene, &output);
    assert!(!before.is_empty());
    let label = |section| scene.harness.text_of(model::section_title(section));
    let (graph, stashes) = (label(Section::Graph), label(Section::Stashes));
    let focused = |output: &egui::FullOutput| {
        let update = output.platform_output.accesskit_update.as_ref().unwrap();
        update
            .nodes
            .iter()
            .find(|(id, _)| *id == update.focus)
            .and_then(|(_, node)| node.label().map(str::to_owned))
    };
    let update = output.platform_output.accesskit_update.as_ref().unwrap();
    let target_node = update
        .nodes
        .iter()
        .find(|(_, node)| {
            node.label() == Some(graph.as_str())
                && node.supports_action(egui::accesskit::Action::Focus)
        })
        .map(|(id, _)| *id)
        .expect("the graph header");
    scene.frame(vec![egui::Event::AccessKitActionRequest(
        egui::accesskit::ActionRequest {
            action: egui::accesskit::Action::Focus,
            target_tree: egui::accesskit::TreeId::ROOT,
            target_node,
            data: None,
        },
    )]);
    let output = scene.settle();
    assert_eq!(focused(&output), Some(graph));
    assert_eq!(applies(&scene, &output), before);
    let output = scene.press_key(Key::ArrowUp);
    assert_eq!(focused(&output), Some(stashes));
    assert_eq!(applies(&scene, &output), before);
}

#[test]
fn stash_구역은_원본_dom_순서처럼_tab이_머리_다음에_첫_stash의_apply와_drop으로_간다() {
    let mut scene = Scene::new(WIDTHS[1]);
    scene.stashes = vec![stash(0, "WIP: short")];
    scene.settle();
    let order = ["git.stash", "git.stashApply", "git.stashDrop"];
    let mut visited = Vec::new();
    for _ in 0..MANY_ROWS {
        let output = scene.press_key(Key::Tab);
        let update = output.platform_output.accesskit_update.as_ref().unwrap();
        let label = update
            .nodes
            .iter()
            .find(|(id, _)| *id == update.focus)
            .and_then(|(_, node)| node.label())
            .unwrap_or_default();
        visited.extend(
            order
                .into_iter()
                .filter(|key| scene.harness.text_of(key) == label),
        );
        if visited.len() == order.len() {
            break;
        }
    }
    assert_eq!(visited, order);
}

struct Separator {
    is_focused: bool,
    node: egui::accesskit::Node,
    has_controlled_node: bool,
}

fn separator(output: &egui::FullOutput) -> Separator {
    let update = output
        .platform_output
        .accesskit_update
        .as_ref()
        .expect("accesskit update");
    let (id, node) = update
        .nodes
        .iter()
        .find(|(_, node)| node.role() == egui::accesskit::Role::Splitter)
        .expect("the graph separator");
    Separator {
        is_focused: update.focus == *id,
        node: node.clone(),
        has_controlled_node: !node.controls().is_empty()
            && node
                .controls()
                .iter()
                .all(|control| update.nodes.iter().any(|(id, _)| id == control)),
    }
}

fn primary(position: egui::Pos2, pressed: bool) -> egui::Event {
    egui::Event::PointerButton {
        pos: position,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    }
}

fn click(scene: &mut Scene, position: egui::Pos2) -> egui::FullOutput {
    scene.hover(position);
    scene.frame(vec![primary(position, true)]);
    scene.settle();
    scene.frame(vec![primary(position, false)]);
    scene.settle()
}

#[test]
fn 그래프_분리선은_누르면_초점을_얻고_원본_separator처럼_화살표_5퍼센트와_home_end로_크기를_바꾸며_최소에서_접히고_접힘에서_최소로_펼친다()
 {
    let mut scene = Scene::new(WIDTHS[1]).with_graph();
    let resting = scene.settle();
    let top = scene.section(&resting, Section::Staged).top();
    let max = HEIGHT - top - RESIZER_THICKNESS;
    let step = max * ORIGINAL_KEYBOARD_STEP;
    let line = scene.graph_line(&resting);
    let mut found = Vec::new();
    let pressed = click(&mut scene, line.center());
    if !separator(&pressed).is_focused {
        found.push("the press left the separator unfocused".to_owned());
        let id = scene
            .panels
            .panel(&scene.harness.project, &scene.harness.slot)
            .map(|panel| Id::new((GRAPH_SEPARATOR_ID, &scene.harness.slot, Some(panel.mount))))
            .unwrap();
        scene
            .harness
            .context
            .memory_mut(|memory| memory.request_focus(id));
        scene.settle();
    }
    if !scene.resized.is_empty() {
        found.push(format!(
            "a press without a move recorded {:?}",
            scene.resized
        ));
    }
    let expanded =
        ORIGINAL_GRAPH_COLLAPSED + step.max(ORIGINAL_GRAPH_MIN - ORIGINAL_GRAPH_COLLAPSED);
    for (key, height, is_recorded) in [
        (Key::ArrowUp, GRAPH_SIZE + step, true),
        (Key::ArrowDown, GRAPH_SIZE, true),
        (Key::Home, max, true),
        (Key::Home, max, false),
        (Key::ArrowUp, max, false),
        (Key::End, ORIGINAL_GRAPH_COLLAPSED, true),
        (Key::End, ORIGINAL_GRAPH_COLLAPSED, false),
        (Key::ArrowDown, ORIGINAL_GRAPH_COLLAPSED, false),
        (Key::ArrowUp, expanded, true),
        (Key::ArrowDown, ORIGINAL_GRAPH_COLLAPSED, true),
        (Key::ArrowUp, expanded, true),
        (Key::Enter, expanded, false),
        (Key::ArrowLeft, expanded, false),
        (Key::ArrowRight, expanded, false),
        (Key::F6, expanded, false),
    ] {
        scene.resized.clear();
        let output = scene.press_key(key);
        let shown = HEIGHT - scene.section(&output, Section::Graph).top();
        expect(&mut found, &format!("{key:?} height"), shown, height);
        let recorded = scene
            .resized
            .iter()
            .map(|height| height.map(f32::round))
            .collect::<Vec<_>>();
        let wanted = is_recorded
            .then_some((height > ORIGINAL_GRAPH_COLLAPSED).then_some(height.round()))
            .into_iter()
            .collect::<Vec<_>>();
        if recorded != wanted {
            found.push(format!(
                "{key:?} recorded {recorded:?} instead of {wanted:?}"
            ));
        }
        let separator = separator(&output);
        if !separator.is_focused {
            found.push(format!("{key:?} moved the focus away"));
        }
        let percent = |height: f32| (1.0 - height / max) * PERCENT;
        let values = [
            separator.node.numeric_value(),
            separator.node.min_numeric_value(),
            separator.node.max_numeric_value(),
        ];
        let wanted = [percent(height), 0.0, percent(ORIGINAL_GRAPH_COLLAPSED)];
        if values.iter().zip(wanted).any(|(value, wanted)| {
            value.is_none_or(|value| (value as f32 - wanted).abs() > PRECISION)
        }) || separator.node.orientation() != Some(egui::accesskit::Orientation::Horizontal)
            || !separator.has_controlled_node
        {
            found.push(format!(
                "{key:?} separator values {values:?} instead of {wanted:?}, {:?}, controls {:?}",
                separator.node.orientation(),
                separator.node.controls()
            ));
        }
    }
    assert!(found.is_empty(), "{found:#?}");
}

#[test]
fn 그래프_분리선은_화살표로_조절하는_동안_변경_목록_초점을_옮기지_않고_tab으로도_닿는다() {
    let mut scene = Scene::new(WIDTHS[1]).with_graph();
    scene.settle();
    let mut is_reached = false;
    for _ in 0..MANY_ROWS {
        let output = scene.press_key(Key::Tab);
        if separator(&output).is_focused {
            is_reached = true;
            break;
        }
    }
    assert!(is_reached, "Tab reaches the separator like tabIndex 0");
    scene.press_key(Key::ArrowUp);
    let output = scene.press_key(Key::ArrowUp);
    assert!(separator(&output).is_focused);
    assert_eq!(scene.resized.len(), 2, "{:?}", scene.resized);
}

#[path = "git-tag-dialog-tests.rs"]
mod tag_dialog_tests;

#[path = "git-scm-parity-tests.rs"]
mod parity_tests;

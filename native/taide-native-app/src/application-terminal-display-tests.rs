use super::*;

const RESIZED_SCREENS: [[f32; 2]; 6] = [
    [1400.0, 900.0],
    [560.0, 900.0],
    [420.0, 900.0],
    [820.0, 700.0],
    [500.0, 900.0],
    [1400.0, 900.0],
];
const WIDE_SCREEN: [f32; 2] = [3400.0, 900.0];
const HALVED_SCREEN: [f32; 2] = [1700.0, 900.0];
const RESIZED_LINES: [&str; 2] = ["first line", "right"];
const RESIZED_PROMPT: &str =
    "user@HOST ~/development/TAIDE-lanes/parity/lanes/audit-terminal/play main";

fn prompt_shell(directory: &std::path::Path) -> String {
    let path = directory.join("prompt-shell");
    std::fs::write(
        &path,
        format!(
            "#!/bin/sh\nprintf '{}\\n'\nexport ZDOTDIR='{}' PS1='{RESIZED_PROMPT} '\nexec /bin/zsh -f -i\n",
            RESIZED_LINES.join("\\n"),
            directory.display(),
        ),
    )
    .unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(EXECUTABLE_MODE)).unwrap();
    path.to_str().unwrap().into()
}

fn sized_step(
    application: &mut NativeApplication,
    context: &egui::Context,
    [width, height]: [f32; 2],
) {
    eframe::App::logic(application, context, &mut eframe::Frame::_new_kittest());
    let mut output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(width, height),
            )),
            ..Default::default()
        },
        |ui| eframe::App::ui(application, ui, &mut eframe::Frame::_new_kittest()),
    );
    output.textures_delta.clear();
}

fn buffer_lines(session: &crate::terminal_host::Session) -> (usize, Vec<String>) {
    use taide_native_terminal::{CellFlags, Column, GridDimensions, Line};
    session
        .snapshot(|snapshot| {
            let grid = snapshot.core.grid().unwrap();
            let mut lines = vec![String::new()];
            for line in grid.topmost_line().0..=grid.bottommost_line().0 {
                let row = &grid[Line(line)];
                let last = lines.last_mut().unwrap();
                last.extend((0..grid.columns()).map(|column| row[Column(column)].c));
                if !row[grid.last_column()].flags.contains(CellFlags::WRAPLINE) {
                    *last = last.trim_end().into();
                    lines.push(String::new());
                }
            }
            lines.retain(|line| !line.is_empty());
            (grid.columns(), lines)
        })
        .unwrap()
}

#[test]
fn 실제_app_터미널_폭을_여러_번_바꿔도_zsh_프롬프트는_하나이고_앞선_출력이_남는다() {
    let mut terminals = launch_terminals("terminal-resize", 1);
    let shell = prompt_shell(&terminals.fixture.directory);
    let application = terminals.fixture.application.as_mut().unwrap();
    application.services.state.settings.write().shell_override = Some(shell);
    let expected: Vec<&str> = RESIZED_LINES.into_iter().chain([RESIZED_PROMPT]).collect();
    let mut widths = Vec::new();
    for screen in RESIZED_SCREENS {
        let deadline = Instant::now() + DEADLINE;
        loop {
            sized_step(application, &terminals.context, screen);
            let shown = session(application, &terminals.project, &terminals.tabs[0])
                .map(|session| buffer_lines(&session))
                .filter(|(columns, _)| widths.last() != Some(columns));
            if let Some((columns, lines)) = shown {
                if lines == expected {
                    widths.push(columns);
                    break;
                }
                assert!(Instant::now() < deadline, "{screen:?} {columns} {lines:#?}");
            }
            assert!(Instant::now() < deadline, "{screen:?} {widths:?}");
            crate::idle_step::idle(&terminals.context);
        }
    }
    assert!(widths.iter().any(|columns| *columns < RESIZED_PROMPT.len()));
}

#[test]
fn 실제_app_터미널을_나눴다가_되돌려_폭이_돌아와도_기본_되돌려보기를_모두_남긴다() {
    use taide_native_terminal::GridDimensions;
    let (mut terminals, first) = launch_flooded("terminal-resize-flood", None);
    let application = terminals.fixture.application.as_mut().unwrap();
    let kept = || {
        first
            .snapshot(|snapshot| {
                let grid = snapshot.core.grid().unwrap();
                (grid.columns(), grid.history_size())
            })
            .unwrap()
    };
    let mut seen = vec![kept()];
    for screen in [WIDE_SCREEN, HALVED_SCREEN, WIDE_SCREEN] {
        let deadline = Instant::now() + DEADLINE;
        while kept().0 == seen.last().unwrap().0 {
            assert!(Instant::now() < deadline, "{screen:?} {seen:?}");
            sized_step(application, &terminals.context, screen);
            crate::idle_step::idle(&terminals.context);
        }
        seen.push(kept());
    }
    let [_, wide, halved, returned] = seen.try_into().unwrap();
    assert!(halved.0 * 2 <= wide.0, "{halved:?} {wide:?}");
    assert_eq!(halved.1, wide.1);
    assert_eq!(returned, wide);
}

#[test]
fn 실제_app_터미널의_이모지는_네모가_아니라_자기_칸에_컬러_그림으로_나온다() {
    const SHOWN: [&str; 4] = ["🤖", "🟢", "🧪", "⚠\u{fe0f}"];
    const EMOJI_TEXTURE: &str = "native-emoji";
    let mut terminals = launch_terminals("terminal-emoji", 1);
    let shell = staged_shell(
        &terminals.fixture.directory,
        &format!("printf 'state: {}\\n'", SHOWN.join(" ")),
    );
    let application = terminals.fixture.application.as_mut().unwrap();
    let context = &terminals.context;
    application.services.state.settings.write().shell_override = Some(shell);
    let shown = |output: &egui::FullOutput, emoji: &str| {
        text_shapes(output)
            .into_iter()
            .find(|text| text.galley.text() == emoji)
            .map(text_rect)
    };
    let output = step_until(application, context, "emoji cells", |_, output| {
        SHOWN.iter().all(|emoji| shown(output, emoji).is_some())
    });
    let textures = context.tex_manager();
    let pictures: Vec<egui::Rect> = output
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            egui::Shape::Vec(shapes) => Some(shapes),
            _ => None,
        })
        .flatten()
        .filter_map(|shape| match shape {
            egui::Shape::Mesh(mesh) => Some(mesh),
            _ => None,
        })
        .filter(|mesh| {
            textures
                .read()
                .meta(mesh.texture_id)
                .is_some_and(|meta| meta.name == EMOJI_TEXTURE)
        })
        .map(|mesh| mesh.calc_bounds())
        .collect();
    assert_eq!(pictures.len(), SHOWN.len());
    for (emoji, picture) in SHOWN.iter().zip(pictures) {
        let cell = shown(&output, emoji).unwrap();
        assert!(
            (picture.left() - cell.left()).abs() <= CELL_TOLERANCE * 2.0
                && picture.y_range().contains(cell.center().y)
                && picture.width() >= cell.height() / 2.0,
            "{emoji} {picture:?} {cell:?}"
        );
    }
}

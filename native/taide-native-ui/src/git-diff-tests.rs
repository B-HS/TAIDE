use taide_model::git::{GitChangeKind, StatusRow};
use taide_model::ids::TabId;

use super::{Tabs, is_stageable};

fn conflicted_row() -> StatusRow {
    StatusRow {
        path: "src/a.ts".into(),
        abs_path: "/repo/src/a.ts".into(),
        orig_path: None,
        orig_abs_path: None,
        staged: None,
        unstaged: Some(GitChangeKind::Conflicted),
        is_conflicted: true,
    }
}

#[test]
fn 충돌_파일과_파일_비교는_hunk_stage를_제공하지_않고_나머지는_제공한다() {
    let conflicted = [conflicted_row()];
    assert!(!is_stageable(None, "/repo/src/a.ts", &conflicted));
    assert!(!is_stageable(None, "src/a.ts", &conflicted));
    assert!(is_stageable(None, "/repo/src/b.ts", &conflicted));
    let modified = [StatusRow {
        unstaged: Some(GitChangeKind::Modified),
        is_conflicted: false,
        ..conflicted_row()
    }];
    assert!(is_stageable(None, "/repo/src/a.ts", &modified));
    assert!(!is_stageable(Some("/repo/src/b.ts"), "/repo/src/a.ts", &[]));
}

#[test]
fn 탭_보기_방식은_처음_좌우이고_토글되며_그리지_않은_탭은_초기화된다() {
    let mut tabs = Tabs::default();
    let (first, second) = (TabId::new(), TabId::new());
    tabs.shown(first.clone());
    tabs.shown(second.clone());
    assert!(tabs.is_side_by_side(&first));
    tabs.toggle(&first);
    assert!(!tabs.is_side_by_side(&first));
    let shown = tabs.finish_frame();
    assert!(shown.contains(&first) && shown.contains(&second));

    tabs.shown(second.clone());
    let shown = tabs.finish_frame();
    assert!(!shown.contains(&first));
    tabs.shown(first.clone());
    assert!(
        tabs.is_side_by_side(&first),
        "다시 마운트된 탭은 좌우 보기입니다"
    );
}

#[test]
fn diff의_편집기와_표시_설정은_원본이_넘기지_않은_옵션의_monaco_기본값이다() {
    use super::{editor, presentation};
    use crate::editor_surface::{CursorBlinking, CursorStyle, EditorAppearance, RenderWhitespace};
    const MONACO_FONT_SIZE: f32 = 12.0;
    const MONACO_LINE_HEIGHT: f32 = 18.0;
    let file = EditorAppearance {
        font: egui::FontId::proportional(20.0),
        line_height: 30.0,
        horizontal_padding: 8.0,
        background: egui::Color32::BLACK,
        foreground: egui::Color32::WHITE,
        muted: egui::Color32::GRAY,
        selection: egui::Color32::BLUE,
        cursor: egui::Color32::RED,
        current_line: egui::Color32::GREEN,
        line_numbers: false,
        indent: "\t".into(),
    };
    let mut shown = None;
    let mut output = egui::Context::default().run_ui(egui::RawInput::default(), |ui| {
        shown = Some(editor(ui, &file).appearance);
    });
    output.textures_delta.clear();
    let shown = shown.unwrap();
    assert_eq!(shown.font, egui::FontId::monospace(MONACO_FONT_SIZE));
    assert_eq!(shown.line_height, MONACO_LINE_HEIGHT);
    assert_eq!(shown.indent, "    ");
    assert!(shown.line_numbers);
    assert_eq!(shown.cursor, file.cursor);

    let options = presentation().options;
    assert!(!options.word_wrap && options.rulers.is_empty() && !options.minimap);
    assert!(!options.bracket_pair_guides && !options.smooth_scrolling && !options.smooth_caret);
    assert!(options.scroll_beyond_last_line && options.bracket_pair_colorization);
    assert_eq!(options.render_whitespace, RenderWhitespace::Selection);
    assert_eq!(options.cursor_style, CursorStyle::Line);
    assert_eq!(options.cursor_blinking, CursorBlinking::Blink);
}

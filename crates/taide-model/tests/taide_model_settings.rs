use std::collections::BTreeSet;

use taide_model::settings::{
    EditorCursorBlinking, EditorCursorStyle, EditorRenderWhitespace, Settings, SettingsPatch, TerminalCursorStyle,
};

const RELEASED_FIELDS: &str = include_str!("fixtures/settings-fields-v0.3.0.json");

#[test]
fn 설정_필드_집합은_v0_3_0이_저장한_필드와_같다() {
    let released: serde_json::Value = serde_json::from_str(RELEASED_FIELDS).expect("v0.3.0 설정 필드 fixture");
    let released: BTreeSet<&str> = released["fields"]
        .as_array()
        .expect("필드 배열")
        .iter()
        .map(|field| field.as_str().expect("필드 이름"))
        .collect();
    let current = serde_json::to_value(Settings::default()).expect("설정 직렬화");
    let current: BTreeSet<&str> = current.as_object().expect("설정 객체").keys().map(String::as_str).collect();
    assert_eq!(current, released);
}

#[test]
fn 설정_선택지의_기본값과_기존_wire를_유지한다() {
    let whitespace: EditorRenderWhitespace = serde_json::from_str("\"boundary\"").expect("공백 표시 선택지");
    assert_eq!(whitespace, EditorRenderWhitespace::Boundary);
    assert_eq!(
        serde_json::to_value(EditorRenderWhitespace::default()).expect("기본 공백 표시"),
        "selection"
    );

    let cursor: EditorCursorStyle = serde_json::from_str("\"underline\"").expect("편집기 커서 선택지");
    assert_eq!(cursor, EditorCursorStyle::Underline);
    assert_eq!(
        serde_json::to_value(EditorCursorStyle::default()).expect("기본 편집기 커서"),
        "line"
    );

    let blinking: EditorCursorBlinking = serde_json::from_str("\"phase\"").expect("커서 깜빡임 선택지");
    assert_eq!(blinking, EditorCursorBlinking::Phase);
    assert_eq!(serde_json::to_value(EditorCursorBlinking::default()).expect("기본 깜빡임"), "blink");

    let terminal: TerminalCursorStyle = serde_json::from_str("\"block\"").expect("터미널 커서 선택지");
    assert_eq!(terminal, TerminalCursorStyle::Block);
    assert_eq!(
        serde_json::to_value(TerminalCursorStyle::default()).expect("기본 터미널 커서"),
        "bar"
    );
}

#[test]
fn 설정과_패치의_선택지_필드가_기존_wire를_유지한다() {
    let legacy = serde_json::json!({
        "version": 1,
        "editorRenderWhitespace": "all",
        "editorCursorStyle": "block",
        "editorCursorBlinking": "smooth",
        "terminalCursorStyle": "underline"
    });
    let settings: Settings = serde_json::from_value(legacy.clone()).expect("기존 설정");
    assert_eq!(settings.editor_render_whitespace, EditorRenderWhitespace::All);
    assert_eq!(settings.editor_cursor_style, EditorCursorStyle::Block);
    assert_eq!(settings.editor_cursor_blinking, EditorCursorBlinking::Smooth);
    assert_eq!(settings.terminal_cursor_style, TerminalCursorStyle::Underline);
    let saved = serde_json::to_value(settings).expect("설정 직렬화");
    for key in [
        "editorRenderWhitespace",
        "editorCursorStyle",
        "editorCursorBlinking",
        "terminalCursorStyle",
    ] {
        assert_eq!(saved[key], legacy[key], "기존 설정 필드: {key}");
    }

    let patch: SettingsPatch = serde_json::from_value(serde_json::json!({
        "editorRenderWhitespace": "none",
        "editorCursorStyle": "underline",
        "editorCursorBlinking": "solid",
        "terminalCursorStyle": "block"
    }))
    .expect("기존 설정 패치");
    assert_eq!(patch.editor_render_whitespace, Some(EditorRenderWhitespace::None));
    assert_eq!(patch.editor_cursor_style, Some(EditorCursorStyle::Underline));
    assert_eq!(patch.editor_cursor_blinking, Some(EditorCursorBlinking::Solid));
    assert_eq!(patch.terminal_cursor_style, Some(TerminalCursorStyle::Block));
    let saved_patch = serde_json::to_value(patch).expect("설정 패치 직렬화");
    assert_eq!(saved_patch["editorCursorBlinking"], "solid");
    assert_eq!(saved_patch["terminalCursorStyle"], "block");
}

#[test]
fn 설정_dto의_타입과_구버전_wire를_유지한다() {
    let settings: Settings = serde_json::from_value(serde_json::json!({
        "version": 1,
        "themeId": "legacy-theme",
        "aiProvider": "codex",
        "zenHideStatusBar": false
    }))
    .expect("구버전 설정");
    assert_eq!(settings.theme_id, "legacy-theme");
    assert!(settings.notifications_enabled);
    assert_eq!(serde_json::to_value(settings.ai_provider).expect("AI provider 직렬화"), "codex");
    assert!(!settings.zen_hide_status_bar);

    let patch: SettingsPatch = serde_json::from_value(serde_json::json!({
        "editorFontSize": 15,
        "aiProvider": "ollamaCloud",
        "editorRulers": [80, 120]
    }))
    .expect("구버전 설정 패치");
    assert_eq!(patch.editor_font_size, Some(15));
    assert_eq!(patch.editor_rulers, Some(vec![80, 120]));
    let saved = serde_json::to_value(patch).expect("설정 패치 직렬화");
    assert_eq!(saved["aiProvider"], "ollamaCloud");
}

use std::collections::BTreeMap;

use taide_model::snippet::{SnippetFile, SnippetStringOrList};
use taide_model::theme::ThemeType;

#[test]
fn 구버전_언어팩의_기본값과_공개_타입을_유지한다() {
    let legacy = serde_json::json!({ "version": 1, "id": "custom", "name": "Custom" });
    let pack: taide_model::locale::LocalePack = serde_json::from_value(legacy).expect("구버전 언어팩");
    assert_eq!(pack.extends, None);
    assert!(pack.messages.is_empty());
    assert_eq!(
        serde_json::to_value(&pack).expect("언어팩 직렬화")["messages"],
        serde_json::json!({})
    );

    let resolved: taide_model::locale::ResolvedLocale = serde_json::from_value(serde_json::json!({
        "id": "custom", "name": "Custom", "messages": {}
    }))
    .expect("warnings 없는 기존 언어팩");
    assert!(serde_json::to_value(resolved)
        .expect("해석된 언어팩 직렬화")
        .get("warnings")
        .is_none());
}

#[test]
fn 스니펫의_기존_문자열_배열과_선택적_필드를_유지한다() {
    let wire = serde_json::json!({ "prefix": "log", "body": ["console.log($1)"] });
    let entry: taide_model::snippet::SnippetEntry = serde_json::from_value(wire.clone()).expect("기존 스니펫");
    assert_eq!(entry.prefix, SnippetStringOrList::Single("log".into()));
    assert_eq!(entry.body, SnippetStringOrList::Multiple(vec!["console.log($1)".into()]));
    assert_eq!(serde_json::to_value(&entry).expect("스니펫 직렬화"), wire);

    let snippets: taide_model::snippet::SnippetMap = BTreeMap::from([("Log".into(), entry)]);
    let file = SnippetFile {
        file_name: "javascript.json".into(),
        snippets,
    };
    assert_eq!(
        serde_json::to_value(file).expect("스니펫 파일 직렬화")["fileName"],
        "javascript.json"
    );
}

#[test]
fn 구버전_테마의_기본값과_type_필드를_유지한다() {
    let legacy = serde_json::json!({ "version": 1, "id": "custom", "name": "Custom", "type": "dark" });
    let theme: taide_model::theme::Theme = serde_json::from_value(legacy).expect("구버전 테마");
    assert_eq!(theme.theme_type, ThemeType::Dark);
    assert!(theme.colors.is_empty());
    assert!(theme.syntax.is_empty());
    assert_eq!(theme.token_colors, None);
    let saved = serde_json::to_value(theme).expect("테마 직렬화");
    assert_eq!(saved["type"], "dark");
    assert!(saved.get("themeType").is_none());
    assert!(saved.get("tokenColors").is_none());
}

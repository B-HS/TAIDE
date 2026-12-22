use taide_model::search::{ReplaceSkipReason, SearchQuery, SearchReplaceResult};

#[test]
fn 구버전_검색_쿼리의_기본값과_공개_타입이_유지된다() {
    let wire = serde_json::json!({ "text": "needle" });
    let query: SearchQuery = serde_json::from_value(wire).expect("기존 검색 쿼리");
    assert!(!query.case_sensitive);
    assert!(!query.whole_word);
    assert!(!query.regex);
    assert_eq!(query.context_lines, 0);
    assert!(query.respect_gitignore);
    assert!(query.scope_dir.is_none());
    assert_eq!(serde_json::to_value(&query).expect("검색 쿼리 직렬화")["respectGitignore"], true);
}

#[test]
fn 검색_결과와_치환_실패_사유는_기존_wire를_유지한다() {
    let result: SearchReplaceResult = serde_json::from_value(serde_json::json!({
        "changedFiles": 0,
        "replacedMatches": 0,
        "skipped": [{ "path": "binary.png", "reason": "notUtf8" }],
        "skippedCount": 1
    }))
    .expect("기존 검색 치환 결과");
    assert_eq!(result.skipped[0].reason, ReplaceSkipReason::NotUtf8);
    assert_eq!(serde_json::to_value(result).expect("검색 결과 직렬화")["skippedCount"], 1);

    let matches: taide_model::search::SearchFileMatches = serde_json::from_value(serde_json::json!({
        "path": "main.rs",
        "matches": [{
            "line": 1,
            "column": 2,
            "preview": "needle",
            "matchStart": 1,
            "matchEnd": 3,
            "before": [],
            "after": []
        }]
    }))
    .expect("기존 검색 결과 채널");
    assert_eq!(matches.path, "main.rs");
    assert_eq!(matches.matches[0].match_end, 3);
}

use taide_model::git::{CommitFile, CommitOptions, DiffMode, GitChangeKind, GitStatus, StagedDiffText};

#[test]
fn git_status와_변경_종류의_기존_wire를_유지한다() {
    let wire = serde_json::json!({
        "rows": [{
            "path": "src/main.rs",
            "absPath": "/repo/src/main.rs",
            "staged": "modified",
            "isConflicted": false
        }],
        "branch": "main",
        "ahead": 0,
        "behind": 0,
        "hasRemote": true
    });
    let model: GitStatus = serde_json::from_value(wire).expect("기존 Git 상태");
    assert_eq!(model.rows[0].staged, Some(GitChangeKind::Modified));
    assert_eq!(model.rows[0].orig_path, None);
    assert_eq!(model.rows[0].abs_path, "/repo/src/main.rs");

    let mode: DiffMode = serde_json::from_str("\"indexVsHead\"").expect("기존 diff 모드");
    assert_eq!(mode, DiffMode::IndexVsHead);
}

#[test]
fn git_commit과_diff_결과의_기존_wire를_유지한다() {
    let options: CommitOptions = serde_json::from_value(serde_json::json!({})).expect("기본 커밋 옵션");
    assert!(!options.amend);
    assert!(!options.stage_all);

    let file: CommitFile = serde_json::from_value(serde_json::json!({
        "path": "old.txt",
        "absPath": "/repo/old.txt",
        "kind": "deleted"
    }))
    .expect("기존 커밋 파일");
    assert_eq!(file.kind, GitChangeKind::Deleted);
    assert_eq!(file.orig_abs_path, None);

    let model: StagedDiffText = serde_json::from_value(serde_json::json!({
        "diffText": "diff --git a/a b/a",
        "truncated": false,
        "skippedFiles": [],
        "usedFallback": true
    }))
    .expect("기존 staged diff");
    assert!(model.used_fallback);
}

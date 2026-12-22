use taide_model::lsp::{LspCommandSpec, LspManifest, LspRootStrategy, LspSessionInfo, LspSpawnRequest};

#[test]
fn lsp_manifest의_기존_기본값과_command_wire를_유지한다() {
    let model: LspManifest = serde_json::from_value(serde_json::json!({
        "servers": [{
            "id": "rust-analyzer",
            "name": "Rust Analyzer",
            "languageIds": ["rust"],
            "command": { "kind": "path", "bin": "rust-analyzer" },
            "install": { "strategy": "toolchain" }
        }]
    }))
    .expect("기존 LSP manifest");
    assert_eq!(model.servers[0].root_strategy, LspRootStrategy::NearestMarker);
    assert!(model.servers[0].root_markers.is_empty());

    let command: LspCommandSpec = serde_json::from_value(serde_json::json!({
        "kind": "managed",
        "bin": "rust-analyzer"
    }))
    .expect("기존 LSP command");
    assert!(command.is_managed());
    assert!(command.args().is_empty());
}

#[test]
fn lsp_spawn과_session의_기존_wire를_유지한다() {
    let spawn: LspSpawnRequest = serde_json::from_value(serde_json::json!({
        "projectId": "prj-1",
        "serverId": "rust-analyzer",
        "root": "/repo",
        "owner": "main"
    }))
    .expect("기존 LSP spawn");
    assert_eq!(spawn.server_id.as_str(), "rust-analyzer");

    let session: LspSessionInfo = serde_json::from_value(serde_json::json!({
        "sessionId": "lsp-1",
        "projectId": "prj-1",
        "serverId": "rust-analyzer",
        "root": "/repo",
        "status": "running",
        "generation": 1
    }))
    .expect("기존 LSP session");
    assert_eq!(session.last_error, None);
    assert_eq!(session.generation, 1);
}

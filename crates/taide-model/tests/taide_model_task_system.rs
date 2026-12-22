use taide_model::system::{AppDataPathKind, SystemUsageProcess};
use taide_model::task::{Task, TaskSource};

#[test]
fn 작업_목록의_기존_wire와_공개_타입을_유지한다() {
    let wire = serde_json::json!({
        "label": "build", "command": "cargo build", "source": "cargo", "cwd": "/project"
    });
    let model: Task = serde_json::from_value(wire.clone()).expect("기존 작업 항목");
    assert_eq!(model.source, TaskSource::Cargo);
    assert_eq!(serde_json::to_value(model).expect("작업 직렬화"), wire);
    assert_eq!(serde_json::to_value(TaskSource::Npm).expect("npm 이름"), "npm");
}

#[test]
fn 시스템_사용량의_null과_프로세스_분류_wire를_유지한다() {
    let usage_wire = serde_json::json!({ "cpuPercent": null, "memoryBytes": 0.0 });
    let usage: taide_model::system::SystemUsage = serde_json::from_value(usage_wire.clone()).expect("기존 시스템 사용량");
    assert!(usage.cpu_percent.is_none());
    assert_eq!(serde_json::to_value(usage).expect("시스템 사용량 직렬화"), usage_wire);

    let process_wire = serde_json::json!({
        "pid": 42, "kind": "lsp", "label": "rust-analyzer", "cpuPercent": null, "memoryBytes": 1.0
    });
    let process: SystemUsageProcess = serde_json::from_value(process_wire.clone()).expect("기존 프로세스 사용량");
    assert!(process.cpu_percent.is_none());
    assert_eq!(serde_json::to_value(process).expect("프로세스 직렬화"), process_wire);
}

#[test]
fn 앱_데이터_경로_분류의_기존_wire와_타입을_유지한다() {
    let model: AppDataPathKind = serde_json::from_str("\"snippets\"").expect("경로 분류");
    assert_eq!(model, AppDataPathKind::Snippets);
    assert_eq!(serde_json::to_string(&model).expect("경로 분류 직렬화"), "\"snippets\"");
}

use std::process::Command;
use std::sync::OnceLock;

use serde_json::Value;
use taide_model::error::{AppError, AppErrorKind};
use taide_model::ids::{ProjectId, TabId};

const MODEL_ALLOWED_DEPENDENCIES: &[&str] = &["serde", "serde_json", "thiserror", "uuid"];

fn cargo_metadata() -> &'static Value {
    static METADATA: OnceLock<Value> = OnceLock::new();
    METADATA.get_or_init(|| {
        let output = Command::new(env!("CARGO"))
            .args(["metadata", "--no-deps", "--offline", "--format-version", "1"])
            .current_dir(env!("CARGO_MANIFEST_DIR"))
            .output()
            .expect("cargo metadata 를 실행하지 못했습니다");
        assert!(
            output.status.success(),
            "cargo metadata 가 실패했습니다 (exit {:?}): {}",
            output.status.code(),
            String::from_utf8_lossy(&output.stderr)
        );
        serde_json::from_slice(&output.stdout).expect("cargo metadata 출력이 유효한 JSON 이 아닙니다")
    })
}

fn metadata_package<'a>(metadata: &'a Value, package_name: &str) -> &'a Value {
    metadata["packages"]
        .as_array()
        .expect("cargo metadata 의 packages 가 배열이 아닙니다")
        .iter()
        .find(|package| package["name"].as_str() == Some(package_name))
        .unwrap_or_else(|| panic!("cargo metadata 에 {package_name} 패키지가 없습니다"))
}

fn metadata_dependency_names(metadata: &Value, package_name: &str) -> Vec<String> {
    let mut names: Vec<String> = metadata_package(metadata, package_name)["dependencies"]
        .as_array()
        .expect("cargo metadata 의 dependencies 가 배열이 아닙니다")
        .iter()
        .map(|dependency| dependency["name"].as_str().expect("의존성 name 이 문자열이 아닙니다").to_string())
        .collect();
    names.sort();
    names.dedup();
    names
}

#[test]
fn 새_프로젝트_아이디는_접두사를_가진다() {
    assert!(ProjectId::new().as_str().starts_with("prj-"));
}

#[test]
fn 번역되는_에러와_기본_에러는_자기_종류를_보고한다() {
    let localized = AppError::localized(AppErrorKind::NotFound, "error.file.notFound", "file not found").with_arg("path", "/tmp/a");
    assert_eq!(localized.kind(), AppErrorKind::NotFound);
    assert_eq!(AppError::Internal("boom".into()).kind(), AppErrorKind::Internal);
}

#[test]
fn 아이디와_에러_wire_형태가_유지된다() {
    let id = TabId("tab-fixed".to_string());
    assert_eq!(serde_json::to_string(&id).expect("직렬화"), "\"tab-fixed\"");

    let forbidden = serde_json::to_value(AppError::Forbidden("outside root".into())).expect("직렬화");
    assert_eq!(forbidden["code"], "Forbidden");
    assert_eq!(forbidden["message"], "outside root");

    let localized =
        AppError::localized(AppErrorKind::InvalidArgument, "error.archive.openFailed", "could not open").with_arg("detail", "eof");
    let value = serde_json::to_value(&localized).expect("직렬화");
    assert_eq!(value["code"], "Localized");
    assert_eq!(value["message"]["kind"], "InvalidArgument");
    assert_eq!(value["message"]["key"], "error.archive.openFailed");
    assert_eq!(value["message"]["args"]["detail"], "eof");
    assert_eq!(value["message"]["fallback"], "could not open");
}

fn error_wire_code(error: &AppError) -> &'static str {
    match error {
        AppError::Io(_) => "Io",
        AppError::NotFound(_) => "NotFound",
        AppError::InvalidArgument(_) => "InvalidArgument",
        AppError::Forbidden(_) => "Forbidden",
        AppError::Internal(_) => "Internal",
        AppError::Localized(_) => "Localized",
    }
}

#[test]
fn 에러_code는_여섯_변형의_이름으로_직렬화되고_같은_변형으로_다시_읽힌다() {
    for error in [
        AppError::Io("disk".into()),
        AppError::NotFound("a.txt".into()),
        AppError::InvalidArgument("bad".into()),
        AppError::Forbidden("outside root".into()),
        AppError::Internal("boom".into()),
        AppError::localized(AppErrorKind::Io, "error.some.key", "fallback").with_arg("detail", "eof"),
    ] {
        let code = error_wire_code(&error);
        let value = serde_json::to_value(&error).expect("직렬화");
        assert_eq!(value["code"], code);

        let decoded: AppError = serde_json::from_value(value.clone()).expect("역직렬화");
        assert_eq!(error_wire_code(&decoded), code);
        assert_eq!(serde_json::to_value(&decoded).expect("재직렬화"), value);
    }
}

#[test]
fn 모델_crate는_tauri_의존을_가지지_않는다() {
    let names = metadata_dependency_names(cargo_metadata(), "taide-model");

    assert!(
        names.iter().any(|name| name == "serde"),
        "cargo metadata 에서 taide-model 의 serde 의존을 찾지 못했습니다: {names:#?}"
    );

    let unexpected: Vec<&String> = names
        .iter()
        .filter(|name| !MODEL_ALLOWED_DEPENDENCIES.contains(&name.as_str()))
        .collect();
    assert!(
        unexpected.is_empty(),
        "taide-model 의존성 허용 목록 밖 항목이 있습니다 — dev/build/target/cfg 를 포함한 모든 kind 를 검사합니다:\n{unexpected:#?}"
    );

    let tauri_dependencies: Vec<&String> = names.iter().filter(|name| name.contains("tauri")).collect();
    assert!(
        tauri_dependencies.is_empty(),
        "taide-model 은 Tauri 에 의존할 수 없습니다 (모든 kind 포함):\n{tauri_dependencies:#?}"
    );
}

#[test]
fn metadata_수집은_일반과_dev_의존_kind를_모두_담는다() {
    let names = metadata_dependency_names(cargo_metadata(), "taide-theme");

    for expected in ["serde_json", "uuid"] {
        assert!(
            names.contains(&expected.to_string()),
            "cargo metadata 수집이 {expected} 를 놓쳤습니다 — kind 수집이 비면 의존 gate 가 거짓 green 이 됩니다: {names:#?}"
        );
    }
}

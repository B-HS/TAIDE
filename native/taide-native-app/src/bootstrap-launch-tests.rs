use std::cell::Cell;

use taide_model::agent::ExternalOpenRequest;

use super::*;

const TAURI_IDENTIFIER: &str = "net.gumyo.taide";
const NATIVE_ISOLATED_SERVICE: &str = "net.gumyo.taide.native-isolated";
const SYNTHETIC_HOME: &str = "/synthetic-home";
const SYNTHETIC_PRODUCT: &str = "/synthetic-home/Library/Application Support/net.gumyo.taide";
const SYNTHETIC_PRODUCT_LOGS: &str = "/synthetic-home/Library/Logs/net.gumyo.taide";
const ISOLATED: &str = "/tmp/native-test-data";
const CLI_FILE: &str = "/work/notes.md";
const CLI_SECOND_FILE: &str = "/work/other.md";
const WAIT_MARKER: &str = "/tmp/taide-wait-synthetic";

fn arguments(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| (*value).to_owned()).collect()
}

fn synthetic_product() -> AppResult<PathBuf> {
    Ok(PathBuf::from(SYNTHETIC_PRODUCT))
}

#[test]
fn data_dir가_없는_실행은_주입한_제품_경로와_tauri_keychain_서비스를_쓰고_cli_인자를_그대로_중계한다()
 {
    let cli = arguments(&[CLI_FILE, CLI_SECOND_FILE, "--wait-marker", WAIT_MARKER]);
    let launch = Launch::parse(cli.clone(), synthetic_product).unwrap();
    assert_eq!(launch.config.data_dir, PathBuf::from(SYNTHETIC_PRODUCT));
    assert_eq!(launch.scope, DataScope::Product);
    assert_eq!(launch.scope.secret_service(), TAURI_IDENTIFIER);
    assert_eq!(launch.relay_arguments, cli);
    assert_eq!(
        launch.external_open,
        Some(ExternalOpenRequest {
            path: CLI_FILE.into(),
            wait_marker: Some(WAIT_MARKER.into()),
        })
    );

    let bare = Launch::parse(Vec::new(), synthetic_product).unwrap();
    assert_eq!(bare.scope, DataScope::Product);
    assert!(bare.relay_arguments.is_empty() && bare.external_open.is_none());

    let trailing = arguments(&[CLI_FILE, DATA_DIR_FLAG, ISOLATED]);
    let launch = Launch::parse(trailing.clone(), synthetic_product).unwrap();
    assert_eq!(launch.scope, DataScope::Product);
    assert_eq!(launch.config.data_dir, PathBuf::from(SYNTHETIC_PRODUCT));
    assert_eq!(launch.relay_arguments, trailing);
}

#[test]
fn data_dir_실행은_격리_경로와_격리_keychain_서비스를_유지하고_제품_경로를_묻지_않는다() {
    let asked = Cell::new(false);
    let product = || {
        asked.set(true);
        synthetic_product()
    };
    let launch = Launch::parse(arguments(&[DATA_DIR_FLAG, ISOLATED, CLI_FILE]), product).unwrap();
    assert_eq!(launch.config.data_dir, PathBuf::from(ISOLATED));
    assert_eq!(launch.scope, DataScope::Isolated);
    assert_eq!(launch.scope.secret_service(), NATIVE_ISOLATED_SERVICE);
    assert_eq!(launch.relay_arguments, arguments(&[CLI_FILE]));
    for invalid in [
        vec![DATA_DIR_FLAG],
        vec![DATA_DIR_FLAG, "/"],
        vec![DATA_DIR_FLAG, "relative", CLI_FILE],
        vec![DATA_DIR_FLAG, "/tmp/../data", CLI_FILE],
        vec!["--data-dir=/tmp/native-test-data", CLI_FILE],
        vec!["--data-directory", ISOLATED, CLI_FILE],
    ] {
        let product = || {
            asked.set(true);
            synthetic_product()
        };
        assert!(Launch::parse(arguments(&invalid), product).is_err());
    }
    assert!(!asked.get());
}

#[cfg(target_os = "macos")]
#[test]
fn 제품_data_dir는_home_아래_tauri_app_data_경로이고_home이_절대경로가_아니면_실행을_거부한다() {
    assert_eq!(
        product_data_dir(Some(PathBuf::from(SYNTHETIC_HOME))).unwrap(),
        PathBuf::from(SYNTHETIC_PRODUCT)
    );
    for home in [
        None,
        Some(PathBuf::new()),
        Some(PathBuf::from("relative-home")),
    ] {
        assert!(product_data_dir(home.clone()).is_err());
        assert!(product_log_dir(home.clone()).is_err());
        assert!(Launch::parse(arguments(&[CLI_FILE]), move || product_data_dir(home)).is_err());
    }
}

#[cfg(target_os = "macos")]
#[test]
fn 파일_로그는_제품_실행이면_tauri_app_log_dir이고_data_dir_실행이면_그_디렉터리_아래이며_제품_경로를_묻지_않는다()
 {
    let home = || Some(PathBuf::from(SYNTHETIC_HOME));
    let product = Launch::parse(arguments(&[CLI_FILE]), || product_data_dir(home())).unwrap();
    assert_eq!(
        product
            .scope
            .log_dir(&product.config.data_dir, || product_log_dir(home()))
            .unwrap(),
        PathBuf::from(SYNTHETIC_PRODUCT_LOGS)
    );
    assert!(
        DataScope::Product
            .log_dir(&product.config.data_dir, || product_log_dir(None))
            .is_err()
    );

    let asked = Cell::new(false);
    let isolated = Launch::parse(
        arguments(&[DATA_DIR_FLAG, ISOLATED, CLI_FILE]),
        synthetic_product,
    )
    .unwrap();
    let log_dir = isolated
        .scope
        .log_dir(&isolated.config.data_dir, || {
            asked.set(true);
            product_log_dir(home())
        })
        .unwrap();
    assert_eq!(
        log_dir,
        PathBuf::from(ISOLATED).join(ISOLATED_LOG_DIRECTORY)
    );
    assert!(log_dir.starts_with(ISOLATED) && !asked.get());
}

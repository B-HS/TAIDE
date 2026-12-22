use taide_model::error::AppErrorKind;
use taide_model::settings::Settings;
use taide_settings::service;

#[test]
fn 기본_설정은_왕복하고_깨진_json은_거절한다() {
    let default_json = serde_json::to_string(&Settings::default()).expect("기본 설정 직렬화");
    assert_eq!(
        service::parse_settings_json(&default_json).expect("기본 설정 파싱"),
        Settings::default()
    );
    assert_eq!(service::parse_settings_json("{").unwrap_err().kind(), AppErrorKind::InvalidArgument);
}

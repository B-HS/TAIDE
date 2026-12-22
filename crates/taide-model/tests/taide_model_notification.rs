use taide_model::notification::{NotificationCategory, NotificationDelivery, NotificationSuppressionReason};

#[test]
fn 알림_카테고리와_억제_사유의_기존_wire와_공개_타입을_유지한다() {
    let category: NotificationCategory = serde_json::from_str("\"agentAwaitingInput\"").expect("기존 카테고리");
    assert_eq!(category, NotificationCategory::AgentAwaitingInput);
    assert_eq!(
        serde_json::to_value(NotificationCategory::LspInstall).expect("LSP 이름"),
        "lspInstall"
    );

    let reason: NotificationSuppressionReason = serde_json::from_str("\"windowFocused\"").expect("기존 억제 사유");
    assert_eq!(reason, NotificationSuppressionReason::WindowFocused);
    assert_eq!(serde_json::to_value(reason).expect("억제 사유 직렬화"), "windowFocused");
}

#[test]
fn 알림_전달_결과의_태그와_내용_wire를_유지한다() {
    let delivered: NotificationDelivery = serde_json::from_value(serde_json::json!({
        "outcome": "delivered"
    }))
    .expect("기존 전달 결과");
    assert_eq!(delivered, NotificationDelivery::Delivered);

    let legacy = serde_json::json!({"outcome": "suppressed", "reason": "categoryDisabled"});
    let suppressed: NotificationDelivery = serde_json::from_value(legacy.clone()).expect("기존 억제 결과");
    assert_eq!(
        suppressed,
        NotificationDelivery::Suppressed(NotificationSuppressionReason::CategoryDisabled)
    );
    assert_eq!(serde_json::to_value(suppressed).expect("억제 결과 직렬화"), legacy);
}

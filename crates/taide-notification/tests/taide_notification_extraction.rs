use taide_model::notification::{NotificationCategory, NotificationDelivery, NotificationSuppressionReason};
use taide_model::settings::Settings;

#[test]
fn 알림을_끄면_포커스와_무관하게_억제한다() {
    let settings = Settings {
        notifications_enabled: false,
        ..Settings::default()
    };
    assert_eq!(
        taide_notification::service::decide_delivery(&settings, NotificationCategory::GitRemote, true),
        NotificationDelivery::Suppressed(NotificationSuppressionReason::NotificationsDisabled)
    );
}

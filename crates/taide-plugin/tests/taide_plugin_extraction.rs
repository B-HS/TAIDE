#[test]
fn 플러그인이_없으면_언어_overlay도_없다() {
    assert!(taide_plugin::service::language_overlays(&[]).is_empty());
}

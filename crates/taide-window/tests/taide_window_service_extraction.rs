#[test]
fn 보조_창_라벨_접두사는_저장된_창_상태와_같은_값이다() {
    assert_eq!(taide_window::service::AUXILIARY_WINDOW_LABEL_PREFIX, "editor-");
}

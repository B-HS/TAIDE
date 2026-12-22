use taide_runtime::TreeStore;

#[test]
fn 새_트리_캐시는_비어있다() {
    let store = TreeStore::new();
    assert!(store.0.read().is_empty());
}

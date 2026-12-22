use std::sync::atomic::Ordering;

use taide_runtime::SearchStore;

#[test]
fn 같은_패널의_새_검색은_앞_검색만_취소한다() {
    let store = SearchStore::new();
    let first = store.begin("main", "panel");
    let second = store.begin("main", "panel");

    assert!(first.load(Ordering::SeqCst));
    assert!(!second.load(Ordering::SeqCst));
}

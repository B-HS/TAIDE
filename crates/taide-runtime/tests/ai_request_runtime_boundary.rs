use taide_runtime::AiRequestStore;

#[tokio::test]
async fn ai_요청을_취소하면_대기하던_수신자가_깨어난다() {
    let store = AiRequestStore::new();
    let (_token, receiver) = store.begin("main", "req-1").expect("first request");

    store.cancel("main", "req-1");

    assert!(receiver.await.is_ok());
}

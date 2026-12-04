use egui::Context;
use serde_json::json;

use crate::ResponsePayload;
use crate::remote_preview::{Decoded, Failure, Reply, State, can_preview, mime_type, read_args};

fn decoded(size: [usize; 2]) -> Decoded {
    Decoded {
        size,
        rgba: vec![255; size[0] * size[1] * 4],
    }
}

#[test]
fn 미리보기_확장자는_원본_이미지_목록만_허용한다() {
    for (path, mime) in [
        ("a.png", "image/png"),
        ("a.jpg", "image/jpeg"),
        ("a.jpeg", "image/jpeg"),
        ("a.gif", "image/gif"),
        ("a.webp", "image/webp"),
        ("a.bmp", "image/bmp"),
        ("a.svg", "image/svg+xml"),
        ("a.avif", "image/avif"),
        ("A.PNG", "image/png"),
    ] {
        assert!(can_preview(path), "{path}");
        assert_eq!(mime_type(path), Some(mime), "{path}");
    }
    for path in ["a.txt", "a.html", "a.mp4", "a", "a.", ".png", "dir.png/a"] {
        assert!(!can_preview(path), "{path}");
        assert_eq!(mime_type(path), None, "{path}");
    }
}

#[test]
fn 미리보기_요청은_경로_인자와_중복_방지를_지킨다() {
    let mut state = State::default();
    let context = Context::default();
    let pending = state.begin("dir/a.png", &context).expect("request");
    assert_eq!(read_args("dir/a.png"), json!({"path": "dir/a.png"}));
    assert!(state.begin("dir/a.png", &context).is_none());
    assert!(state.begin("dir/b.txt", &context).is_none());
    state.sent(pending, 7);
    let job = state
        .response(7, &Ok(ResponsePayload::Binary(vec![1, 2, 3])))
        .expect("decode job");
    drop(job);
    assert!(
        state
            .response(7, &Ok(ResponsePayload::Binary(vec![1])))
            .is_none()
    );
}

#[test]
fn 미리보기_응답은_디코드_뒤_텍스처로_저장된다() {
    let mut state = State::default();
    let context = Context::default();
    let pending = state.begin("a.png", &context).expect("request");
    state.sent(pending, 3);
    let job = state
        .response(3, &Ok(ResponsePayload::Binary(vec![137, 80, 78, 71])))
        .expect("decode job");
    drop(job);
    state.sink().borrow_mut().push(Reply {
        path: "a.png".into(),
        result: Ok(decoded([2, 3])),
    });
    assert!(state.texture("a.png").is_none());
    state.drain(&context);
    assert!(state.texture("a.png").is_some());
    assert!(state.failure("a.png").is_none());
}

#[test]
fn 미리보기_읽기_실패와_디코드_실패는_상태를_구분한다() {
    let mut state = State::default();
    let context = Context::default();
    let pending = state.begin("a.png", &context).expect("request");
    state.sent(pending, 9);
    let error = json!({"code": "NotFound", "message": "missing"});
    assert!(state.response(9, &Err(error)).is_none());
    assert!(matches!(state.failure("a.png"), Some(Failure::Read(_))));

    let pending = state.begin("b.png", &context).expect("request");
    state.sent(pending, 10);
    let job = state
        .response(10, &Ok(ResponsePayload::Binary(vec![1])))
        .expect("decode job");
    drop(job);
    state.accept_decoded(
        &context,
        "b.png",
        Ok(Decoded {
            size: [2, 2],
            rgba: vec![0; 3],
        }),
    );
    assert!(matches!(state.failure("b.png"), Some(Failure::Decode(_))));
}

#[test]
fn 미리보기_픽셀_예산과_렌더러_한계를_거절한다() {
    let mut state = State::default();
    let context = Context::default();
    state.accept_decoded(
        &context,
        "a.png",
        Ok(Decoded {
            size: [0, 2],
            rgba: vec![],
        }),
    );
    assert!(matches!(state.failure("a.png"), Some(Failure::Decode(_))));
    state.accept_decoded(
        &context,
        "b.png",
        Ok(Decoded {
            size: [100_000, 100_000],
            rgba: vec![],
        }),
    );
    assert!(matches!(state.failure("b.png"), Some(Failure::Decode(_))));
    assert!(state.texture("a.png").is_none());
    assert!(state.texture("b.png").is_none());
}

#[test]
fn 미리보기_편집기_강제는_왕복한다() {
    let mut state = State::default();
    assert!(!state.editor_forced("a.png"));
    state.force_editor("a.png", true);
    assert!(state.editor_forced("a.png"));
    state.force_editor("a.png", false);
    assert!(!state.editor_forced("a.png"));
}

#[test]
fn 미리보기_연결_끊김은_로딩만_버린다() {
    let mut state = State::default();
    let context = Context::default();
    state.accept_decoded(&context, "ready.png", Ok(decoded([1, 1])));
    assert!(state.begin("loading.png", &context).is_some());
    state.disconnected();
    assert!(state.texture("ready.png").is_some());
    assert!(state.begin("loading.png", &context).is_some());
}

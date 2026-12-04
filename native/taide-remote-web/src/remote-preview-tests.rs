use egui::Context;
use serde_json::json;

use crate::ResponsePayload;
use crate::remote_preview::{
    Decoded, Failure, PreviewKind, Reply, State, can_preview, file_url, hierarchical_file_url,
    html_preview_document, mime_type, overlay_rect, preview_kind, read_args,
};

fn decoded(size: [usize; 2]) -> Decoded {
    Decoded {
        size,
        rgba: vec![255; size[0] * size[1] * 4],
    }
}

#[test]
fn 미리보기_확장자는_원본_미리보기_목록만_허용한다() {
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
        assert_eq!(preview_kind(path), Some(PreviewKind::Image), "{path}");
        assert!(can_preview(path), "{path}");
        assert_eq!(mime_type(path), Some(mime), "{path}");
    }
    for (path, kind) in [
        ("a.mp4", PreviewKind::Video),
        ("a.webm", PreviewKind::Video),
        ("a.mov", PreviewKind::Video),
        ("a.m4v", PreviewKind::Video),
        ("A.MP4", PreviewKind::Video),
        ("a.mp3", PreviewKind::Audio),
        ("a.wav", PreviewKind::Audio),
        ("a.flac", PreviewKind::Audio),
        ("a.m4a", PreviewKind::Audio),
        ("a.ogg", PreviewKind::Audio),
        ("a.html", PreviewKind::Html),
        ("a.htm", PreviewKind::Html),
        ("A.HTML", PreviewKind::Html),
        ("a.pdf", PreviewKind::Pdf),
        ("A.PDF", PreviewKind::Pdf),
        ("a.xlsx", PreviewKind::Spreadsheet),
        ("a.xls", PreviewKind::Spreadsheet),
        ("a.csv", PreviewKind::Spreadsheet),
        ("A.XLSX", PreviewKind::Spreadsheet),
        ("a.pptx", PreviewKind::Presentation),
        ("A.PPTX", PreviewKind::Presentation),
        ("a.odp", PreviewKind::Presentation),
    ] {
        assert_eq!(preview_kind(path), Some(kind), "{path}");
        assert!(can_preview(path), "{path}");
        assert_eq!(mime_type(path), None, "{path}");
    }
    for path in ["a.txt", "a.hwp", "a", "a.", ".png", "dir.png/a"] {
        assert!(!can_preview(path), "{path}");
        assert_eq!(preview_kind(path), None, "{path}");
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

#[test]
fn 미리보기_url은_원본_변환규칙대로_경로를_인코딩한다() {
    assert_eq!(
        file_url("/Users/a b/x.mp4"),
        "/__taide/file?path=%2FUsers%2Fa%20b%2Fx.mp4"
    );
    assert_eq!(
        file_url("dir/한글.mp3"),
        "/__taide/file?path=dir%2F%ED%95%9C%EA%B8%80.mp3"
    );
    assert_eq!(file_url("a!~*'()b.wav"), "/__taide/file?path=a!~*'()b.wav");
    assert_eq!(
        hierarchical_file_url("/Users/a b/x.html"),
        "/__taide/file//Users/a%20b/x.html"
    );
    assert_eq!(
        hierarchical_file_url("dir/x y.htm"),
        "/__taide/file/dir/x%20y.htm"
    );
}

#[test]
fn html_미리보기_문서는_base와_csp를_head에_넣는다() {
    let source = "<!DOCTYPE html><html><head><base href=\"https://example.com/\"><title>T</title></head><body>x</body></html>";
    let document = html_preview_document(source, "/__taide/file/dir/a%20b.html");
    assert!(document.starts_with("<!doctype html>"));
    let policy = document
        .find("<meta http-equiv=\"Content-Security-Policy\"")
        .expect("policy meta");
    let base = document
        .find("<base href=\"https://example.com/\">")
        .expect("base");
    let title = document.find("<title>").expect("title");
    assert!(policy < base, "{document}");
    assert!(base < title, "{document}");
    assert_eq!(document.matches("<base").count(), 1, "{document}");
    assert!(
        document
            .contains("script-src 'none'; object-src 'none'; frame-src 'none'; form-action 'none'"),
        "{document}"
    );
    assert!(document.contains("<body>x</body>"), "{document}");
}

#[test]
fn html_미리보기_문서는_head가_없으면_만들고_url을_이스케이프한다() {
    let document = html_preview_document("<p>hi</p>", "/__taide/file/a\"b.html");
    assert!(document.starts_with("<!doctype html><head>"), "{document}");
    assert!(
        document.contains("<base href=\"/__taide/file/a&quot;b.html\">"),
        "{document}"
    );
    assert!(document.ends_with("<p>hi</p>"), "{document}");
    let korean = html_preview_document("한글", "/__taide/file/한글.html");
    assert!(korean.ends_with("한글"), "{korean}");
}

#[test]
fn html_미리보기_응답은_바이트를_base가_든_문서로_저장한다() {
    let mut state = State::default();
    let context = Context::default();
    let pending = state.begin("dir/page.html", &context).expect("request");
    assert!(state.begin("dir/page.html", &context).is_none());
    state.sent(pending, 4);
    assert!(
        state
            .response(4, &Ok(ResponsePayload::Binary(b"<p>x</p>".to_vec())))
            .is_none()
    );
    let document = state.document("dir/page.html").expect("document");
    assert!(
        document.contains("<base href=\"/__taide/file/dir/page.html\">"),
        "{document}"
    );
}

#[test]
fn 영상과_오디오_미리보기는_raw요청없이_표시한다() {
    let mut state = State::default();
    let context = Context::default();
    assert!(state.begin("a.mp4", &context).is_none());
    assert!(state.begin("a.mp3", &context).is_none());
    assert!(state.begin("a.html", &context).is_some());
}

#[test]
fn pdf_미리보기는_raw요청없이_iframe_src_url을_쓴다() {
    let mut state = State::default();
    let context = Context::default();
    assert_eq!(preview_kind("dir/a b.pdf"), Some(PreviewKind::Pdf));
    assert!(state.begin("dir/a b.pdf", &context).is_none());
    assert_eq!(
        file_url("dir/a b.pdf"),
        "/__taide/file?path=dir%2Fa%20b.pdf"
    );
    assert!(state.begin("dir/a.html", &context).is_some());
}

#[test]
fn 미리보기_겹침_좌표는_zoom을_따른다() {
    let rect = egui::Rect::from_min_size(egui::pos2(10.0, 20.0), egui::vec2(100.0, 50.0));
    assert_eq!(overlay_rect(rect, 1.0), [10.0, 20.0, 100.0, 50.0]);
    assert_eq!(overlay_rect(rect, 2.0), [20.0, 40.0, 200.0, 100.0]);
}

#[test]
fn html_미리보기_base는_기존_base를_source_url_기준으로_해석한다() {
    let document = html_preview_document(
        "<html><head><base href=\"../assets/\"><title>T</title></head><body><img src=\"logo.png\"></body></html>",
        "https://example.test/__taide/file/dir/page.html",
    );
    assert!(
        document.contains("<base href=\"https://example.test/__taide/file/assets/\">"),
        "{document}"
    );
    let absolute = html_preview_document(
        "<html><head><base href=\"https://cdn.example/x/\"></head><body></body></html>",
        "https://example.test/__taide/file/dir/page.html",
    );
    assert!(
        absolute.contains("<base href=\"https://cdn.example/x/\">"),
        "{absolute}"
    );
    let missing = html_preview_document(
        "<html><head></head><body></body></html>",
        "https://example.test/__taide/file/dir/page.html",
    );
    assert!(
        missing.contains("<base href=\"https://example.test/__taide/file/dir/page.html\">"),
        "{missing}"
    );
}

#[test]
fn html_미리보기_문서는_utf8_bom을_doctype_앞에서_제거한다() {
    let document = html_preview_document(
        "\u{feff}<!doctype html><html><head></head><body>x</body></html>",
        "/__taide/file/dir/page.html",
    );
    assert!(document.starts_with("<!doctype html>"), "{document}");
    assert!(!document.contains('\u{feff}'), "{document}");
    assert_eq!(document.matches("<!doctype").count(), 1, "{document}");
}

#[test]
fn 발표_미리보기는_raw요청을_디코드한다() {
    let mut state = State::default();
    let context = Context::default();
    let pending = state.begin("dir/a.pptx", &context).expect("request");
    state.sent(pending, 13);
    assert!(
        state
            .response(13, &Ok(ResponsePayload::Binary(vec![0])))
            .is_none()
    );
    assert!(matches!(
        state.failure("dir/a.pptx"),
        Some(Failure::Decode(_))
    ));
    assert!(state.presentation("dir/a.pptx").is_none());
}

#[test]
fn 미리보기_실패는_탭이_닫혔다_다시_열리면_다시_요청한다() {
    let mut state = State::default();
    let context = Context::default();
    let pending = state.begin_pass("a.png", &context, 3).expect("request");
    state.sent(pending, 1);
    assert!(state.begin_pass("a.png", &context, 4).is_none());
    assert!(
        state
            .response(1, &Err(json!({"code": "NotFound", "message": "missing"})))
            .is_none()
    );
    assert!(state.begin_pass("a.png", &context, 5).is_none());
    assert!(state.begin_pass("a.png", &context, 7).is_some());
}

use std::path::{Path, PathBuf};

use taide_infra::{crypto, external_url, http, lsp_install, lsp_proc, perf, persist, range_file, root_guard, self_write, watcher};
use taide_model::error::AppErrorKind;
use taide_model::file::{FsChange, FsChangeKind};

#[test]
fn 상수시간_비교는_같은_바이트만_같다고_본다() {
    assert!(crypto::constant_time_eq(b"same", b"same"));
}

#[test]
fn self_write_추적기는_한_배치에서만_마킹을_소비한다() {
    let tracker = self_write::SelfWriteTracker::new();
    tracker.mark(Path::new("/repo/a.rs"));

    let change = FsChange {
        kind: FsChangeKind::Modified,
        paths: vec!["/repo/a.rs".to_string()],
        from_app: false,
    };
    let first = self_write::resolve_from_app(&tracker, vec![change.clone(), change.clone()]);
    assert!(first.iter().all(|item| item.from_app));

    let second = self_write::resolve_from_app(&tracker, vec![change]);
    assert!(!second[0].from_app);
}

#[test]
fn root_guard는_안전한_컴포넌트만_허용한다() {
    assert!(root_guard::ensure_safe_component("safe-name").is_ok());
    assert!(root_guard::ensure_safe_component("../escape").is_err());
}

#[test]
fn persist는_자기_임시_파일_형식만_판별한다() {
    let sibling = Path::new("/repo/.main.rs.00000000-0000-0000-0000-000000000000.tmp");
    let unrelated = Path::new("/repo/.notes.tmp");

    assert!(persist::is_temp_sibling(sibling));
    assert!(!persist::is_temp_sibling(unrelated));
}

#[test]
fn watcher는_빈_루트의_감시를_거절한다() {
    let error = watcher::start_watch(PathBuf::new(), watcher::WatchScope::Project, |_| {})
        .err()
        .expect("빈 루트는 감시를 시작할 수 없어야 한다");
    assert_eq!(error.kind(), AppErrorKind::InvalidArgument);
}

#[test]
fn 파일_범위_파서는_뒤집힌_범위를_거절한다() {
    assert_eq!(range_file::parse_range("bytes=9-2", 10), None);
}

#[test]
fn 외부_url_검증은_위장_주소를_거부한다() {
    assert!(external_url::validate_external_url("https://trusted.example@evil.example/").is_err());
}

#[test]
fn lsp_설치_자원은_자기_해시를_검증한다() {
    assert!(lsp_install::verify_sha256(b"lsp", &lsp_install::sha256_hex(b"lsp")));
}

#[test]
fn http_클라이언트는_두_프로필로_만들어진다() {
    let _: reqwest::Client = http::outbound_http_client(http::HttpClientProfile::Download);
    let _: reqwest::Client = http::outbound_http_client(http::HttpClientProfile::Api);
}

#[test]
fn 성능_계측은_한_전역_레지스트리와_wire_이름을_쓴다() {
    assert!(std::ptr::eq(perf::global(), perf::global()));
    assert_eq!(perf::SpanSlot::GitStatus.name(), "git_status");
    assert_eq!(perf::CounterSlot::PtyOutputBytes.name(), "pty.output_bytes");
}

#[test]
fn lsp_프로세스_프레이밍은_메시지를_왕복한다() {
    let payload = "{\"jsonrpc\":\"2.0\"}";
    let mut buffer = lsp_proc::MessageBuffer::new();
    buffer.extend(&lsp_proc::encode_message(payload));
    assert_eq!(buffer.take_message().as_deref(), Some(payload));
}

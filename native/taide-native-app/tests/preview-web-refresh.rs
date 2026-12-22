#![cfg(unix)]

#[path = "support/idle-step-async.rs"]
mod idle_step;

use std::{net::SocketAddr, path::PathBuf, sync::Arc, time::Duration};

use taide_model::{app_event::AppEvent, ids::ProjectId, paths::AppPaths, project::Project};
use taide_native_app::{
    bootstrap::services,
    preview_web::{Prepared, Request},
    preview_web_host::{Bridge, Reply},
    preview_web_http::{Limits, Server},
};
use taide_runtime::{AppState, EventSink, TaskSupervisor};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpStream,
};
use url::Url;

const EXECUTABLE: &str = env!("CARGO_BIN_EXE_taide-native-app");
const TIMEOUT: Duration = Duration::from_secs(20);
const RESPONSE_BYTES: u64 = 512 * 1024;
const CONNECTIONS: usize = 2;
const SOURCES: usize = 2;
const FIRST: &str = "first synthetic version";
const SECOND: &str = "second synthetic version after an external save";

struct Fixture(PathBuf);

impl Drop for Fixture {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0).unwrap();
    }
}

struct Sink;

impl EventSink for Sink {
    fn publish(&self, _: AppEvent) {}
}

async fn get(address: SocketAddr, url: &Url) -> (String, Vec<u8>) {
    tokio::time::timeout(TIMEOUT, async {
        let mut socket = TcpStream::connect(address).await.unwrap();
        let target = match url.query() {
            Some(query) => format!("{}?{query}", url.path()),
            None => url.path().to_owned(),
        };
        socket
            .write_all(format!("GET {target} HTTP/1.1\r\nHost: {address}\r\n\r\n").as_bytes())
            .await
            .unwrap();
        let mut bytes = Vec::new();
        socket
            .take(RESPONSE_BYTES)
            .read_to_end(&mut bytes)
            .await
            .unwrap();
        let separator = bytes
            .windows(b"\r\n\r\n".len())
            .position(|bytes| bytes == b"\r\n\r\n")
            .unwrap();
        let body = bytes.split_off(separator + b"\r\n\r\n".len());
        (
            String::from_utf8(bytes[..separator].to_vec())
                .unwrap()
                .to_ascii_lowercase(),
            body,
        )
    })
    .await
    .unwrap()
}

async fn prepared(bridge: &mut Bridge, expected: &Request) -> Prepared {
    tokio::time::timeout(TIMEOUT, async {
        loop {
            match bridge.poll() {
                Some(Reply::SourceReady(request)) => assert_eq!(&request, expected),
                Some(Reply::Prepared { request, result }) => {
                    assert_eq!(&request, expected);
                    return result.unwrap();
                }
                None => crate::idle_step::idle_async(None).await,
            }
        }
    })
    .await
    .unwrap()
}

#[tokio::test(flavor = "multi_thread")]
async fn html_미리보기는_외부_수정_뒤_새_token_요청에서_새_내용_바이트를_응답한다() {
    let fixture =
        Fixture(std::env::temp_dir().join(format!("taide-web-refresh-{}", ProjectId::new())));
    let root = fixture.0.join("synthetic project");
    std::fs::create_dir_all(&root).unwrap();
    let source = root.join("page.html");
    std::fs::write(&source, format!("<p>{FIRST}</p>")).unwrap();
    let state = AppState::new(AppPaths::new(fixture.0.join("data")));
    let project = ProjectId::new();
    state.projects.write().insert(
        project.clone(),
        Project {
            id: project,
            root: root.to_str().unwrap().into(),
            name: "synthetic refresh".into(),
            capabilities: Vec::new(),
            root_missing: false,
            last_opened_at: 0.0,
            display: Default::default(),
        },
    );
    let tasks = TaskSupervisor::new(tokio::runtime::Handle::current());
    let services = services(state, tasks.clone(), Arc::new(Sink));
    let server = Arc::new(
        Server::start(
            tasks.clone(),
            Limits {
                connections: CONNECTIONS,
                sources: SOURCES,
                header_timeout: TIMEOUT,
                idle_timeout: TIMEOUT,
            },
        )
        .await
        .unwrap(),
    );
    let mut bridge = Bridge::connect_served(
        services,
        Arc::new(|| {}),
        PathBuf::from(EXECUTABLE),
        TIMEOUT,
        server.clone(),
    )
    .unwrap();
    let first_request = Request {
        path: source.to_str().unwrap().into(),
        token: 1,
    };
    bridge.submit(first_request.clone()).unwrap();
    let first = prepared(&mut bridge, &first_request).await;
    let (headers, body) = get(server.address(), &first.source).await;
    assert!(headers.starts_with("http/1.1 200"));
    assert_eq!(body, first.html.as_bytes());
    assert!(first.html.contains(FIRST));
    std::fs::write(&source, format!("<p>{SECOND}</p>")).unwrap();
    assert!(
        get(server.address(), &first.source)
            .await
            .0
            .starts_with("http/1.1 403")
    );
    let second_request = Request {
        path: first_request.path.clone(),
        token: first_request.token + 1,
    };
    bridge.submit(second_request.clone()).unwrap();
    let second = prepared(&mut bridge, &second_request).await;
    assert!(second.html.contains(SECOND));
    assert!(!second.html.contains(FIRST));
    let (headers, body) = get(server.address(), &second.source).await;
    assert!(headers.starts_with("http/1.1 200"));
    assert_eq!(body, second.html.as_bytes());
    assert_eq!(
        std::fs::read_to_string(&source).unwrap(),
        format!("<p>{SECOND}</p>")
    );
    drop(first);
    drop(second);
    bridge.disconnect().await.unwrap();
    Arc::try_unwrap(server)
        .ok()
        .unwrap()
        .shutdown()
        .await
        .unwrap();
    tasks.shutdown().await;
    assert_eq!(tasks.tracked_count(), 0);
}

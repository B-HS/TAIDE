use std::io::{BufRead, BufReader, Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::mpsc;
use std::thread::JoinHandle;

const LOOPBACK_ADDRESS: &str = "127.0.0.1:0";
const HEADER_END: &str = "\r\n";

pub(crate) struct CannedResponse {
    pub status: u16,
    pub body: String,
}

pub(crate) fn respond(status: u16, body: serde_json::Value) -> CannedResponse {
    CannedResponse {
        status,
        body: body.to_string(),
    }
}

pub(crate) fn respond_text(status: u16, body: &str) -> CannedResponse {
    CannedResponse {
        status,
        body: body.to_string(),
    }
}

#[derive(Debug)]
pub(crate) struct RecordedRequest {
    pub method: String,
    pub target: String,
    pub headers: Vec<(String, String)>,
    pub body: String,
}

impl RecordedRequest {
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(header, _)| header.eq_ignore_ascii_case(name))
            .map(|(_, value)| value.as_str())
    }

    pub fn path(&self) -> &str {
        self.target.split_once('?').map_or(self.target.as_str(), |(path, _)| path)
    }

    pub fn query(&self) -> Option<&str> {
        self.target.split_once('?').map(|(_, query)| query)
    }

    pub fn json(&self) -> serde_json::Value {
        serde_json::from_str(&self.body).expect("요청 body 는 JSON 이어야 한다")
    }
}

/// A one-shot HTTP/1.1 server on a loopback ephemeral port: it accepts one connection per canned
/// response, answers it with `connection: close` (so the client never reuses the connection) and
/// stops after the last response or at the first connection that sends no request.
pub(crate) struct LoopbackServer {
    pub base_url: String,
    address: SocketAddr,
    requests: mpsc::Receiver<RecordedRequest>,
    worker: JoinHandle<()>,
}

pub(crate) fn serve(responses: Vec<CannedResponse>) -> LoopbackServer {
    let listener = TcpListener::bind(LOOPBACK_ADDRESS).expect("loopback 포트를 열 수 있어야 한다");
    let address = listener.local_addr().expect("loopback 주소");
    let (sender, requests) = mpsc::channel();
    let worker = std::thread::spawn(move || {
        for response in responses {
            let Ok((stream, _)) = listener.accept() else {
                return;
            };
            let Some(request) = read_request(&stream) else {
                return;
            };
            if sender.send(request).is_err() {
                return;
            }
            write_response(stream, &response);
        }
    });
    LoopbackServer {
        base_url: format!("http://{address}"),
        address,
        requests,
        worker,
    }
}

impl LoopbackServer {
    /// Ends the server — a connection without a request wakes an `accept` that is still waiting for
    /// a request the client never sent — and returns every request it received, in order.
    pub fn finish(self) -> Vec<RecordedRequest> {
        let _ = TcpStream::connect(self.address);
        self.worker.join().expect("loopback 서버 스레드");
        self.requests.try_iter().collect()
    }
}

fn read_request(stream: &TcpStream) -> Option<RecordedRequest> {
    let mut reader = BufReader::new(stream);
    let mut request_line = String::new();
    if reader.read_line(&mut request_line).ok()? == 0 {
        return None;
    }
    let mut parts = request_line.split_whitespace();
    let method = parts.next()?.to_string();
    let target = parts.next()?.to_string();

    let mut headers = Vec::new();
    loop {
        let mut line = String::new();
        reader.read_line(&mut line).ok()?;
        let line = line.trim_end_matches(HEADER_END);
        if line.is_empty() {
            break;
        }
        let (name, value) = line.split_once(':')?;
        headers.push((name.trim().to_ascii_lowercase(), value.trim().to_string()));
    }

    let length = headers
        .iter()
        .find(|(name, _)| name == "content-length")
        .and_then(|(_, value)| value.parse::<usize>().ok())
        .unwrap_or(0);
    let mut body = vec![0; length];
    reader.read_exact(&mut body).ok()?;

    Some(RecordedRequest {
        method,
        target,
        headers,
        body: String::from_utf8(body).ok()?,
    })
}

fn write_response(mut stream: TcpStream, response: &CannedResponse) {
    let head = format!(
        "HTTP/1.1 {} Canned\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n",
        response.status,
        response.body.len()
    );
    stream.write_all(head.as_bytes()).expect("응답 머리 쓰기");
    stream.write_all(response.body.as_bytes()).expect("응답 body 쓰기");
}

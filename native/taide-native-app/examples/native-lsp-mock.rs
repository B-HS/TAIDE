use std::collections::BTreeMap;
use std::io::{self, BufRead, Read, Write};
use std::process::ExitCode;

use serde_json::{Value, json};

const MAX_HEADER_BYTES: usize = 4 * 1024;
const MAX_BODY_BYTES: usize = 1024 * 1024;
const MAX_METHODS: usize = 32;
const MAX_DOCUMENTS: usize = 8;
const CRASH_EXIT_CODE: u8 = 7;
const FULL_SYNC_KIND: u64 = 1;
const OVERSIZED_BODY_LENGTH: usize = 1025;
const NOTIFICATION_BURST_COUNT: usize = 3;
const SERVER_REQUEST_ID: i32 = -1;
const INITIALIZE_TRANSIENT_FAILURES: usize = 2;
const INITIALIZE_EXHAUSTED_FAILURES: usize = 3;
const INITIALIZE_FAILURE_CODE: i64 = -32002;
const RENAME_ERROR_CODE: i64 = -32603;
const COMPLETION_TRIGGER_KINDS: [u64; 3] = [1, 2, 3];
const TRIGGER_CHARACTER_KIND: u64 = 2;
const PUBLISH_DIAGNOSTICS: &str = "textDocument/publishDiagnostics";
const DIAGNOSTIC_BURST_FILES: usize = 2_000;
const CONTENT_MODIFIED_CODE: i32 = -32801;
const SHOW_REFERENCES_COMMAND: &str = "rust-analyzer.showReferences";
const GOTO_LOCATION_COMMAND: &str = "rust-analyzer.gotoLocation";
const UNDECLARED_COMMAND: &str = "_synthetic.didOrganizeImports";
const REJECTED_COMMAND: &str = "synthetic.rejected";
const RUN_COMMANDS: [&str; 2] = ["rust-analyzer.runSingle", "rust-analyzer.debugSingle"];
const SEMANTIC_WORDS: [&str; 3] = ["main", "value", "Self"];
const SEMANTIC_TYPES: [&str; 3] = ["function", "variable", "constructor"];

#[derive(Default)]
struct MockServer {
    initialize_count: usize,
    initialize_failures: usize,
    is_initialized: bool,
    is_shutdown: bool,
    should_crash_on_hover: bool,
    should_ignore_exit: bool,
    should_ignore_hover: bool,
    should_malformed_hover_once: bool,
    should_ignore_initialize: bool,
    should_send_client_requests: bool,
    should_send_client_progress: bool,
    should_track_saves: bool,
    should_format_documents: bool,
    should_echo_format_options: bool,
    should_format_ranges: bool,
    should_format_on_type: bool,
    should_expand_format_ranges: bool,
    should_wait_formatting: bool,
    held_formatting: BTreeMap<u64, Value>,
    should_run_save_actions: bool,
    code_actions: Option<&'static str>,
    has_answered_marker_fixes: bool,
    held_code_actions: BTreeMap<u64, Value>,
    should_publish_raw_diagnostics: bool,
    should_publish_inactive_diagnostics: bool,
    should_track_workspace_roots: bool,
    document_symbols: Option<&'static str>,
    held_symbol: Option<Value>,
    folding: Option<&'static str>,
    held_fold: Option<Value>,
    highlights: Option<&'static str>,
    inlay_hints: Option<&'static str>,
    held_inlay_hints: BTreeMap<u64, Value>,
    has_answered_inlay_hints: bool,
    accepts_inlay_refresh: bool,
    code_lenses: Option<&'static str>,
    held_code_lenses: BTreeMap<u64, Value>,
    code_lens_counts: BTreeMap<String, usize>,
    code_lens_refresh_uri: Option<String>,
    semantic_tokens: Option<&'static str>,
    semantic_results: BTreeMap<String, (String, Vec<u64>)>,
    semantic_count: usize,
    has_sent_semantic_refresh: bool,
    selection_ranges: Option<&'static str>,
    held_selection_ranges: BTreeMap<u64, Value>,
    selection_range_counts: BTreeMap<String, usize>,
    has_registered_highlight_revision: bool,
    locations: Option<&'static str>,
    held_location: Option<Value>,
    documentation: Option<&'static str>,
    held_documentation: BTreeMap<u64, Value>,
    completion: Option<&'static str>,
    rename: Option<&'static str>,
    held_rename: BTreeMap<u64, Value>,
    held_completion: BTreeMap<u64, Value>,
    workspace_symbols: Option<&'static str>,
    held_workspace_symbol: Option<Value>,
    workspace_folders: Vec<Value>,
    workspace_reply: Option<Value>,
    pending_action_command: Option<Value>,
    held_progress: BTreeMap<u64, Value>,
    has_dynamic_registration: bool,
    diagnostic_feed: Option<&'static str>,
    has_request_probe: bool,
    pending_probe: Option<(usize, String)>,
    client_commands: Vec<String>,
    resource_operations: Vec<String>,
    unregister_trigger: Option<Value>,
    documents: BTreeMap<String, Value>,
    methods: Vec<String>,
}

fn invalid(detail: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, detail)
}

fn position_byte(text: &str, position: &Value) -> io::Result<usize> {
    let line = position["line"]
        .as_u64()
        .and_then(|line| usize::try_from(line).ok())
        .ok_or_else(|| invalid("format requires a line"))?;
    let character = position["character"]
        .as_u64()
        .and_then(|character| usize::try_from(character).ok())
        .ok_or_else(|| invalid("format requires a character"))?;
    let content = text
        .split('\n')
        .nth(line)
        .ok_or_else(|| invalid("format line is outside the document"))?
        .trim_end_matches('\r');
    let start = text
        .split_inclusive('\n')
        .take(line)
        .map(str::len)
        .sum::<usize>();
    let mut units = 0;
    for (byte, value) in content.char_indices() {
        if units == character {
            return Ok(start + byte);
        }
        units += value.len_utf16();
    }
    if units == character {
        return Ok(start + content.len());
    }
    Err(invalid("format character is not a UTF-16 boundary"))
}

fn semantic_data(text: &str) -> Vec<u64> {
    let mut data = Vec::new();
    let mut previous = (0u64, 0u64);
    for (line, content) in text.split('\n').enumerate() {
        let mut tokens = SEMANTIC_WORDS
            .iter()
            .enumerate()
            .flat_map(|(kind, word)| {
                content
                    .match_indices(word)
                    .map(move |(byte, _)| (byte, word.len(), kind))
            })
            .collect::<Vec<_>>();
        tokens.sort_unstable();
        let line = line as u64;
        for (byte, length, kind) in tokens {
            let start = content[..byte].encode_utf16().count() as u64;
            let delta_line = line - previous.0;
            let delta_start = if delta_line == 0 {
                start - previous.1
            } else {
                start
            };
            data.extend([delta_line, delta_start, length as u64, kind as u64, 0]);
            previous = (line, start);
        }
    }
    data
}

fn read_message(reader: &mut impl BufRead) -> io::Result<Option<Value>> {
    let mut header_bytes = 0;
    let mut content_length = None;
    loop {
        let mut line = Vec::new();
        let remaining = u64::try_from(MAX_HEADER_BYTES + 1 - header_bytes)
            .map_err(|_| invalid("header size cannot be represented"))?;
        let count = (&mut *reader)
            .take(remaining)
            .read_until(b'\n', &mut line)?;
        if count == 0 && header_bytes == 0 {
            return Ok(None);
        }
        header_bytes += count;
        if count == 0 || header_bytes > MAX_HEADER_BYTES || !line.ends_with(b"\r\n") {
            return Err(invalid("invalid or oversized framing header"));
        }
        if line == b"\r\n" {
            break;
        }
        let header = std::str::from_utf8(&line)
            .map_err(|_| invalid("header must be ASCII-compatible UTF-8"))?;
        let (name, value) = header
            .split_once(':')
            .ok_or_else(|| invalid("header must have a colon"))?;
        if !name.eq_ignore_ascii_case("Content-Length") || content_length.is_some() {
            return Err(invalid("fixture accepts exactly one Content-Length header"));
        }
        let length = value
            .trim()
            .parse::<usize>()
            .map_err(|_| invalid("Content-Length must be a nonnegative byte count"))?;
        if length == 0 || length > MAX_BODY_BYTES {
            return Err(invalid("invalid or oversized framing body"));
        }
        content_length = Some(length);
    }
    let length = content_length.ok_or_else(|| invalid("missing Content-Length"))?;
    let mut body = vec![0; length];
    reader.read_exact(&mut body)?;
    serde_json::from_slice(&body)
        .map(Some)
        .map_err(|_| invalid("body must be valid JSON"))
}

struct ClientOutput<W> {
    stream: W,
    accepts_diagnostics: bool,
}

fn write_response(
    output: &mut ClientOutput<impl Write>,
    id: &Value,
    result: Value,
) -> io::Result<()> {
    if id.as_u64().is_none() {
        return Err(invalid("fixture request ID must be an unsigned integer"));
    }
    write_payload(output, &json!({"jsonrpc":"2.0","id":id,"result":result}))
}

fn write_payload(output: &mut ClientOutput<impl Write>, payload: &Value) -> io::Result<()> {
    if payload["method"] == PUBLISH_DIAGNOSTICS && !output.accepts_diagnostics {
        return Ok(());
    }
    let body = payload.to_string();
    write!(output.stream, "Content-Length: {}\r\n\r\n", body.len())?;
    output.stream.write_all(body.as_bytes())?;
    output.stream.flush()
}

fn write_document_diagnostic(
    output: &mut ClientOutput<impl Write>,
    uri: &str,
    version: &Value,
    message: &str,
) -> io::Result<()> {
    write_payload(
        output,
        &json!({"jsonrpc":"2.0","method":"textDocument/publishDiagnostics","params":{
            "uri":uri, "version":version, "diagnostics":[{
                "range":{"start":{"line":0,"character":0},"end":{"line":0,"character":1}},
                "message":message, "code":"NATIVE_LIFETIME", "source":"synthetic lifetime"
            }]
        }}),
    )
}

fn strings(value: &Value) -> Vec<String> {
    value
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(str::to_owned)
        .collect()
}

fn package_edits(uri: &str, mode: &str, edit: &Value) -> io::Result<Vec<Value>> {
    let mut folders = uri
        .match_indices('/')
        .rev()
        .map(|(index, _)| &uri[..index])
        .skip(1);
    let mut names = vec!["peek.rs"];
    if mode == "outside" {
        names.push("outside.rs");
    }
    names
        .into_iter()
        .map(|name| {
            let folder = folders
                .next()
                .ok_or_else(|| invalid("package fixture requires nested folders"))?;
            Ok(json!({"textDocument":{"uri":format!("{folder}/{name}"),"version":null},"edits":[edit]}))
        })
        .collect()
}

fn diagnostic_feed(uri: &str, version: i64, text: &str) -> Value {
    let word = json!({"start":{"line":0,"character":0},"end":{"line":0,"character":5}});
    let name = json!({"start":{"line":1,"character":4},"end":{"line":1,"character":10}});
    if text.starts_with("fixed ") {
        return json!({"uri":uri,"version":version - 1,"diagnostics":[]});
    }
    if text.starts_with("late ") {
        return json!({"uri":uri,"version":version - 1,"diagnostics":[
            {"range":word,"severity":2,"message":"synthetic late warning"}
        ]});
    }
    if text.starts_with("current ") {
        return json!({"uri":uri,"version":version,"diagnostics":[
            {"range":word,"severity":3,"message":"synthetic current information"}
        ]});
    }
    if text.starts_with("loose ") {
        return json!({"uri":uri,"version":null,"diagnostics":[
            {"range":word,"severity":null,"code":null,"codeDescription":null,"source":null,"tags":null,"relatedInformation":null,"data":null,"message":"synthetic nullable error"},
            {"range":{"start":{"line":0,"character":5},"end":{"line":0,"character":0}},"severity":2,"message":"synthetic reversed warning",
                "relatedInformation":[{"location":{"uri":"not a uri","range":word},"message":"synthetic broken relation"}]},
            {"range":{"start":{"line":0,"character":0},"end":{"line":0,"character":u64::from(u32::MAX)}},"severity":3,"message":"synthetic line information"},
            {"severity":1,"message":"synthetic error without range"}
        ]});
    }
    json!({"uri":uri,"diagnostics":[
        {"range":word,"severity":1,"code":2322,"source":"ts","message":"synthetic typed error",
            "relatedInformation":[{"location":{"uri":uri,"range":name},"message":"synthetic related location"}]},
        {"range":name,"severity":4,"code":"6133","source":"ts","message":"synthetic unused hint","tags":[1]}
    ]})
}

fn request_probe(step: usize, uri: &str, version: &Value) -> Option<Value> {
    let (id, method, params) = match step {
        0 => (
            "configuration",
            "workspace/configuration",
            json!({"items":[{"section":"synthetic"},{},{"scopeUri":null,"section":null}]}),
        ),
        1 => (
            "register",
            "client/registerCapability",
            json!({"registrations":[
                {"id":"watch","method":"workspace/didChangeWatchedFiles","registerOptions":{"watchers":[{"globPattern":"**/*"}]}},
                {"id":"configuration","method":"workspace/didChangeConfiguration"},
                {"id":"hover","method":"textDocument/hover","registerOptions":{"documentSelector":null}},
                {"id":"completion","method":"textDocument/completion","registerOptions":{"documentSelector":null,"triggerCharacters":["."]}}
            ]}),
        ),
        2 => (
            "unregister",
            "client/unregisterCapability",
            json!({"unregisterations":[
                {"id":"watch","method":"workspace/didChangeWatchedFiles"},
                {"id":"hover","method":"textDocument/hover"}
            ]}),
        ),
        3 => (
            "progress",
            "window/workDoneProgress/create",
            json!({"token":"probe"}),
        ),
        4 => (
            "message",
            "window/showMessageRequest",
            json!({"type":3,"message":"synthetic choice","actions":[{"title":"Open"}]}),
        ),
        5 => (
            "edit",
            "workspace/applyEdit",
            json!({"label":"synthetic probe","edit":{"documentChanges":[
                {"textDocument":{"uri":uri,"version":version},"edits":[
                    {"range":{"start":{"line":0,"character":0},"end":{"line":0,"character":0}},"newText":"probed:"}
                ]}
            ]}}),
        ),
        _ => return None,
    };
    Some(json!({"jsonrpc":"2.0","id":format!("probe-{id}"),"method":method,"params":params}))
}

fn is_expected_probe_reply(message: &Value) -> bool {
    match message["id"].as_str() {
        Some("probe-configuration") => message["result"] == json!([null, null, null]),
        Some("probe-register" | "probe-unregister" | "probe-progress") => {
            message.get("result") == Some(&Value::Null)
        }
        Some("probe-message") => message["error"].is_object(),
        Some("probe-edit") => message["result"]["applied"] == true,
        _ => false,
    }
}

impl MockServer {
    fn handle_probe_reply(
        &mut self,
        message: &Value,
        output: &mut ClientOutput<impl Write>,
    ) -> io::Result<()> {
        let (step, uri) = self
            .pending_probe
            .take()
            .ok_or_else(|| invalid("unexpected probe reply"))?;
        if !is_expected_probe_reply(message) {
            return Err(invalid("server request must be answered like the original"));
        }
        let version = self.documents[&uri]["version"].clone();
        let next = step + 1;
        if let Some(request) = request_probe(next, &uri, &version) {
            self.pending_probe = Some((next, uri));
            return write_payload(output, &request);
        }
        write_document_diagnostic(output, &uri, &version, "synthetic requests answered")
    }

    fn handle_rust_analyzer_lens(
        &self,
        method: &str,
        message: &Value,
        output: &mut ClientOutput<impl Write>,
    ) -> io::Result<()> {
        let id = &message["id"];
        let params = &message["params"];
        let name = json!({"start":{"line":1,"character":4},"end":{"line":1,"character":10}});
        let has_command = |command: &str| self.client_commands.iter().any(|known| known == command);
        if method == "textDocument/codeLens" {
            let uri = &params["textDocument"]["uri"];
            let line = |line: u64| json!({"start":{"line":line,"character":0},"end":{"line":line,"character":0}});
            let mut lenses = Vec::new();
            if RUN_COMMANDS.iter().any(|command| has_command(command)) {
                lenses.push(json!({"range":line(0),"command":{"title":"Run","command":RUN_COMMANDS[0],"arguments":[]}}));
            }
            if has_command(SHOW_REFERENCES_COMMAND) {
                lenses.push(json!({"range":line(0),"data":{"uri":uri,"kind":"implementations"}}));
                lenses.push(json!({"range":line(1),"data":{"uri":uri,"kind":"references"}}));
            }
            if has_command(GOTO_LOCATION_COMMAND) {
                lenses.push(json!({"range":line(2),"data":{"uri":uri,"kind":"goto"}}));
            }
            return write_response(output, id, json!(lenses));
        }
        if method != "codeLens/resolve" {
            return Err(invalid("client commands must not reach the server"));
        }
        let uri = params["data"]["uri"]
            .as_str()
            .ok_or_else(|| invalid("lens resolve requires raw data"))?;
        let peer = uri.replace("/current.rs", "/peek.rs");
        let command = match params["data"]["kind"].as_str() {
            Some("implementations") => {
                json!({"title":"1 implementation","command":SHOW_REFERENCES_COMMAND,"arguments":[uri,name["start"],[{"uri":peer,"range":name}]]})
            }
            Some("references") => {
                json!({"title":"2 references","command":SHOW_REFERENCES_COMMAND,"arguments":[uri,name["start"],[{"uri":uri,"range":name},{"uri":peer,"range":name}]]})
            }
            _ => {
                json!({"title":"Go to parent","command":GOTO_LOCATION_COMMAND,"arguments":[{"targetUri":peer,"targetRange":name,"targetSelectionRange":name}]})
            }
        };
        let mut resolved = params.clone();
        resolved["command"] = command;
        write_response(output, id, resolved)
    }

    fn handle_selection_ranges(
        &mut self,
        message: &Value,
        output: &mut ClientOutput<impl Write>,
    ) -> io::Result<()> {
        let mode = self
            .selection_ranges
            .ok_or_else(|| invalid("selection range mode missing"))?;
        let id = message
            .get("id")
            .ok_or_else(|| invalid("selection range requires ID"))?;
        let params = &message["params"];
        let uri = params["textDocument"]["uri"]
            .as_str()
            .ok_or_else(|| invalid("selection range requires URI"))?;
        let document = self
            .documents
            .get(uri)
            .ok_or_else(|| invalid("selection range requires mirror"))?;
        let text = document["text"]
            .as_str()
            .ok_or_else(|| invalid("selection range requires text"))?;
        let positions = params["positions"]
            .as_array()
            .ok_or_else(|| invalid("selection range requires positions"))?;
        let mut result = Vec::new();
        let last_line = text.split('\n').count() - 1;
        let last_width = text
            .split('\n')
            .next_back()
            .ok_or_else(|| invalid("selection text missing"))?
            .trim_end_matches('\r')
            .encode_utf16()
            .count();
        for (index, position) in positions.iter().enumerate() {
            position_byte(text, position)?;
            if mode == "partial-null" && index == 1 {
                result.push(Value::Null);
                continue;
            }
            let line = position["line"]
                .as_u64()
                .ok_or_else(|| invalid("selection line missing"))?;
            let content = text
                .split('\n')
                .nth(line as usize)
                .ok_or_else(|| invalid("selection line outside mirror"))?
                .trim_end_matches('\r');
            result.push(json!({"range":{"start":{"line":line,"character":0},"end":{"line":line,"character":content.encode_utf16().count()}},"parent":{"range":{"start":{"line":0,"character":0},"end":{"line":last_line,"character":last_width}}}}));
        }
        let count = self.selection_range_counts.entry(uri.into()).or_default();
        *count += 1;
        write_document_diagnostic(
            output,
            uri,
            &document["version"],
            &format!("synthetic selection requested {}", *count),
        )?;
        if mode == "error" {
            return write_payload(
                output,
                &json!({"jsonrpc":"2.0","id":id,"error":{"code":-32603,"message":"synthetic selection failure"}}),
            );
        }
        let result = match mode {
            "empty" => json!([]),
            "null" => Value::Null,
            "bad" => {
                json!([{"range":{"start":{"line":0,"character":8},"end":{"line":0,"character":1}}}])
            }
            "bad-length" => json!([null, null, null]),
            _ => json!(result),
        };
        if mode == "wait" {
            self.held_selection_ranges.insert(
                id.as_u64()
                    .ok_or_else(|| invalid("selection ID must be numeric"))?,
                json!({"id":id,"uri":uri,"version":document["version"],"result":result}),
            );
            return write_document_diagnostic(
                output,
                uri,
                &document["version"],
                "synthetic selection waiting",
            );
        }
        write_response(output, id, result)
    }

    fn handle_semantic_tokens(
        &mut self,
        method: &str,
        message: &Value,
        output: &mut ClientOutput<impl Write>,
    ) -> io::Result<()> {
        let mode = self
            .semantic_tokens
            .ok_or_else(|| invalid("semantic token mode missing"))?;
        let id = message
            .get("id")
            .ok_or_else(|| invalid("semantic token request ID required"))?;
        let params = &message["params"];
        let uri = params["textDocument"]["uri"]
            .as_str()
            .ok_or_else(|| invalid("semantic token URI required"))?;
        let text = self
            .documents
            .get(uri)
            .and_then(|document| document["text"].as_str())
            .ok_or_else(|| invalid("semantic token mirror required"))?
            .to_owned();
        if mode == "error" {
            return write_payload(
                output,
                &json!({"jsonrpc":"2.0","id":id,"error":{"code":RENAME_ERROR_CODE,"message":"synthetic semantic error"}}),
            );
        }
        if mode == "null" {
            return write_response(output, id, Value::Null);
        }
        let data = semantic_data(&text);
        self.semantic_count += 1;
        let (result_id, result) = if method == "textDocument/semanticTokens/full/delta" {
            if mode == "full-only" {
                return Err(invalid("semantic delta was not advertised"));
            }
            let (previous_id, previous) = self
                .semantic_results
                .get(uri)
                .ok_or_else(|| invalid("semantic delta without a previous result"))?;
            if params["previousResultId"] != previous_id.as_str() {
                return Err(invalid("semantic delta must name the previous result"));
            }
            let prefix = previous
                .iter()
                .zip(&data)
                .take_while(|(left, right)| left == right)
                .count();
            let suffix = previous[prefix..]
                .iter()
                .rev()
                .zip(data[prefix..].iter().rev())
                .take_while(|(left, right)| left == right)
                .count();
            let result_id = format!("delta-{}", self.semantic_count);
            let edit = json!({"start":prefix,"deleteCount":previous.len() - prefix - suffix,"data":data[prefix..data.len() - suffix]});
            (
                result_id.clone(),
                json!({"resultId":result_id,"edits":[edit]}),
            )
        } else {
            let result_id = format!("full-{}", self.semantic_count);
            (result_id.clone(), json!({"resultId":result_id,"data":data}))
        };
        self.semantic_results.insert(uri.into(), (result_id, data));
        write_response(output, id, result)?;
        if mode == "refresh" && !self.has_sent_semantic_refresh {
            self.has_sent_semantic_refresh = true;
            write_payload(
                output,
                &json!({"jsonrpc":"2.0","id":"semantic-refresh","method":"workspace/semanticTokens/refresh"}),
            )?;
        }
        Ok(())
    }

    fn handle_code_lens(
        &mut self,
        method: &str,
        message: &Value,
        output: &mut ClientOutput<impl Write>,
    ) -> io::Result<()> {
        let mode = self
            .code_lenses
            .ok_or_else(|| invalid("CodeLens mode missing"))?;
        if mode == "rust-analyzer" {
            return self.handle_rust_analyzer_lens(method, message, output);
        }
        let id = message
            .get("id")
            .ok_or_else(|| invalid("CodeLens ID required"))?;
        let params = &message["params"];
        let uri = match method {
            "textDocument/codeLens" => params["textDocument"]["uri"].as_str(),
            "codeLens/resolve" => params["data"]["uri"].as_str(),
            _ => params["arguments"][0].as_str(),
        }
        .ok_or_else(|| invalid("CodeLens URI required"))?;
        let current = self
            .documents
            .get(uri)
            .ok_or_else(|| invalid("CodeLens latest mirror required"))?;
        if method == "workspace/executeCommand" {
            if params["command"] != "synthetic.lens" || params["arguments"][1] != current["version"]
            {
                return Err(invalid(
                    "CodeLens execute must preserve its server and arguments",
                ));
            }
            write_response(output, id, Value::Null)?;
            write_document_diagnostic(output, uri, &current["version"], "synthetic lens executed")?;
            if mode == "refresh" {
                self.code_lens_refresh_uri = Some(uri.into());
                write_payload(
                    output,
                    &json!({"jsonrpc":"2.0","id":"lens-refresh","method":"workspace/codeLens/refresh"}),
                )?;
            }
            return Ok(());
        }
        let resolving = method == "codeLens/resolve";
        if resolving
            && (params["data"]["payload"] != json!({"kept":true})
                || params["command"].is_object()
                || params["data"]["version"] != current["version"]
                || params["range"]["start"]["line"] != params["data"]["row"])
        {
            return Err(invalid("CodeLens resolve must preserve raw range and data"));
        }
        if mode == "wait" || (resolving && mode == "resolve-wait") {
            self.held_code_lenses.insert(id.as_u64().ok_or_else(|| invalid("held lens ID"))?, json!({"id":id,"uri":uri,"version":current["version"],"resolve":resolving,"lens":params}));
            write_document_diagnostic(
                output,
                uri,
                &current["version"],
                if resolving {
                    "synthetic lens resolve held"
                } else {
                    "synthetic lens held"
                },
            )?;
            return Ok(());
        }
        if mode == "error" || (resolving && mode == "resolve-error") {
            return write_payload(
                output,
                &json!({"jsonrpc":"2.0","id":id,"error":{"code":RENAME_ERROR_CODE,"message":"synthetic lens error"}}),
            );
        }
        let version = current["version"].clone();
        if resolving {
            let row = params["data"]["row"]
                .as_u64()
                .ok_or_else(|| invalid("lens row"))?;
            let command = if row == 1 {
                json!({"title":format!("Resolved v{version}"),"command":"synthetic.lens","arguments":[uri,version]})
            } else {
                json!({"title":"Show references","command":"editor.action.showReferences","arguments":[uri,{"line":0,"character":0},[{"uri":uri,"range":{"start":{"line":0,"character":0},"end":{"line":0,"character":1}}}]]})
            };
            return write_response(
                output,
                id,
                json!({"range":{"start":{"line":0,"character":0},"end":{"line":0,"character":0}},"command":command,"data":"discard resolved data"}),
            );
        }
        let count = self.code_lens_counts.entry(uri.into()).or_default();
        *count += 1;
        write_document_diagnostic(
            output,
            uri,
            &version,
            &format!("synthetic lens provided {count}"),
        )?;
        let result = match mode {
            "empty" => json!([]),
            "null" => Value::Null,
            "bad" => json!([{"range":false}]),
            _ => json!([
                {"range":{"start":{"line":0,"character":0},"end":{"line":0,"character":0}},"command":{"title":format!("Run v{version}"),"command":"synthetic.lens","arguments":[uri,version]}},
                {"range":{"start":{"line":1,"character":4},"end":{"line":1,"character":4}},"data":{"uri":uri,"version":version,"row":1,"payload":{"kept":true}}},
                {"range":{"start":{"line":2,"character":0},"end":{"line":2,"character":0}},"data":{"uri":uri,"version":version,"row":2,"payload":{"kept":true}}}
            ]),
        };
        write_response(output, id, result)
    }

    fn handle(
        &mut self,
        message: Value,
        output: &mut ClientOutput<impl Write>,
    ) -> io::Result<Option<ExitCode>> {
        if message.get("jsonrpc").and_then(Value::as_str) != Some("2.0") {
            return Err(invalid("fixture requires JSON-RPC 2.0"));
        }
        if self.should_track_workspace_roots && message.get("method").is_none() {
            if !message["id"]
                .as_str()
                .is_some_and(|id| id.starts_with("roots-"))
                || message["result"] != json!(self.workspace_folders)
            {
                return Err(invalid(
                    "workspace roots reply must reflect every joined root",
                ));
            }
            self.workspace_reply = Some(message["result"].clone());
            return Ok(None);
        }
        if self.should_run_save_actions && message.get("method").is_none() {
            if message["id"] != "action-edit" || message["result"]["applied"] != true {
                return Err(invalid("save action edit must be acknowledged"));
            }
            let id = self
                .pending_action_command
                .take()
                .ok_or_else(|| invalid("unexpected action edit reply"))?;
            write_response(output, &id, Value::Null)?;
            return Ok(None);
        }
        if self.has_request_probe && message.get("method").is_none() {
            self.handle_probe_reply(&message, output)?;
            return Ok(None);
        }
        if message.get("method").is_none()
            && (self.should_send_client_requests
                || self.has_dynamic_registration
                || self.highlights == Some("dynamic")
                || self.inlay_hints == Some("refresh")
                || self.code_lenses.is_some()
                || self.semantic_tokens.is_some())
        {
            if message.get("id").is_none()
                || message.get("result").is_some() == message.get("error").is_some()
            {
                return Err(invalid("client reply requires ID and one result or error"));
            }
            write_payload(
                output,
                &json!({"jsonrpc":"2.0","method":"synthetic/clientReply","params":message}),
            )?;
            if message["id"] == "lens-refresh" {
                if message.get("result") != Some(&Value::Null) {
                    return Err(invalid("CodeLens refresh must be acknowledged"));
                }
                let uri = self
                    .code_lens_refresh_uri
                    .take()
                    .ok_or_else(|| invalid("unexpected CodeLens refresh response"))?;
                let current = self
                    .documents
                    .get(&uri)
                    .ok_or_else(|| invalid("refresh mirror missing"))?;
                write_document_diagnostic(
                    output,
                    &uri,
                    &current["version"],
                    "synthetic lens refresh acknowledged",
                )?;
            }
            if message["id"] == "inlay-refresh" && message.get("result") != Some(&Value::Null) {
                return Err(invalid("inlay hint refresh must be acknowledged"));
            }
            if message["id"] == "semantic-refresh" && message.get("result") != Some(&Value::Null) {
                return Err(invalid("semantic token refresh must be acknowledged"));
            }
            if self.has_dynamic_registration && message["id"] == "unregister" {
                if message.get("result") != Some(&Value::Null) {
                    return Err(invalid("unregister must be acknowledged"));
                }
                let trigger = self
                    .unregister_trigger
                    .take()
                    .ok_or_else(|| invalid("missing unregister trigger"))?;
                write_response(output, &trigger, Value::Null)?;
            }
            if message["id"] == "progress" && message.get("result") == Some(&Value::Null) {
                for value in [
                    json!({"kind":"begin","title":"합성"}),
                    json!({"kind":"report","percentage":100}),
                    json!({"kind":"end"}),
                ] {
                    write_payload(
                        output,
                        &json!({"jsonrpc":"2.0","method":"$/progress","params":{"token":"index","value":value}}),
                    )?;
                }
            }
            return Ok(None);
        }
        let method = message
            .get("method")
            .and_then(Value::as_str)
            .ok_or_else(|| invalid("fixture requires a method"))?;
        if self.semantic_tokens.is_some() && method.starts_with("textDocument/semanticTokens/") {
            self.handle_semantic_tokens(method, &message, output)?;
            return Ok(None);
        }
        if self.methods.len() >= MAX_METHODS {
            return Err(invalid("fixture method budget exhausted"));
        }
        self.methods.push(method.into());
        let id = message.get("id");
        if method == "exit" {
            if id.is_some() {
                return Err(invalid("exit must be a notification"));
            }
            if self.should_ignore_exit && self.is_shutdown {
                write_payload(
                    output,
                    &json!({"jsonrpc":"2.0","method":"synthetic/ignoredExit"}),
                )?;
                return Ok(None);
            }
            return Ok(Some(if self.is_shutdown {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }));
        }
        if self.is_shutdown {
            return Err(invalid("only exit may follow shutdown"));
        }
        if method == "initialize" {
            if self.is_initialized
                || (self.initialize_failures == 0
                    && (self.initialize_count != 0 || self.methods.len() != 1))
            {
                return Err(invalid(
                    "initialize must be the first request and occur once",
                ));
            }
            let params = message
                .get("params")
                .ok_or_else(|| invalid("initialize requires params"))?;
            let has_valid_root = if self.should_format_documents
                || self.should_format_ranges
                || self.workspace_symbols.is_some()
                || self.locations.is_some()
                || self.documentation.is_some()
                || self.completion.is_some()
                || self.highlights.is_some()
                || self.inlay_hints.is_some()
                || self.rename.is_some()
                || self.code_actions.is_some()
                || self.semantic_tokens.is_some()
                || self.diagnostic_feed.is_some()
                || self.has_request_probe
            {
                params["rootUri"]
                    .as_str()
                    .is_some_and(|root| root.starts_with("file:///"))
                    && params["workspaceFolders"][0]["uri"] == params["rootUri"]
                    && params["rootPath"].as_str().is_some()
            } else {
                params.get("rootUri") == Some(&Value::Null)
            };
            if params.get("processId") != Some(&Value::Null)
                || !has_valid_root
                || params
                    .get("capabilities")
                    .and_then(Value::as_object)
                    .is_none()
            {
                return Err(invalid(
                    "fixture requires valid roots and client capabilities",
                ));
            }
            output.accepts_diagnostics =
                params["capabilities"]["textDocument"]["publishDiagnostics"].is_object();
            self.client_commands =
                strings(&params["capabilities"]["experimental"]["commands"]["commands"]);
            self.resource_operations = strings(
                &params["capabilities"]["workspace"]["workspaceEdit"]["resourceOperations"],
            );
            self.initialize_count += 1;
            if self.initialize_count <= self.initialize_failures {
                write_payload(
                    output,
                    &json!({"jsonrpc":"2.0","id":id.ok_or_else(|| invalid("initialize requires ID"))?,
                    "error":{"code":INITIALIZE_FAILURE_CODE,"message":"synthetic transient initialize failure","data":{"retry":true}}}),
                )?;
                return Ok(None);
            }
            if self.should_track_workspace_roots {
                self.workspace_folders = params["workspaceFolders"]
                    .as_array()
                    .ok_or_else(|| invalid("workspace roots must be an array"))?
                    .clone();
            }
            if self.should_ignore_initialize {
                return Ok(None);
            }
            if self.should_send_client_progress {
                let token = params
                    .get("workDoneToken")
                    .ok_or_else(|| invalid("initialize progress token required"))?;
                for value in [
                    json!({"kind":"begin","title":"합성 초기화"}),
                    json!({"kind":"report","percentage":100}),
                ] {
                    write_payload(
                        output,
                        &json!({"jsonrpc":"2.0","method":"$/progress","params":{"token":token,"value":value}}),
                    )?;
                }
            }
            let mut capabilities = json!({"positionEncoding":"utf-16","textDocumentSync":FULL_SYNC_KIND,"hoverProvider":!self.has_dynamic_registration});
            if self.should_track_saves {
                capabilities["textDocumentSync"] =
                    json!({"openClose":true,"change":FULL_SYNC_KIND,"save":{"includeText":true}});
            }
            if self.should_format_documents {
                capabilities["documentFormattingProvider"] = json!(true);
            }
            if self.should_format_ranges {
                capabilities["documentRangeFormattingProvider"] = json!(true);
            }
            if self.should_format_on_type {
                capabilities["documentOnTypeFormattingProvider"] =
                    json!({"firstTriggerCharacter":";","moreTriggerCharacter":["\n"]});
            }
            if let Some(mode) = self.rename {
                if params["capabilities"]["textDocument"]["rename"]["prepareSupport"] != true {
                    return Err(invalid("native rename requires prepare support"));
                }
                capabilities["renameProvider"] = match mode {
                    "unsupported" => json!(false),
                    "no-prepare" => json!(true),
                    _ => json!({"prepareProvider":true}),
                };
            }
            if self.document_symbols.is_some() {
                if params["capabilities"]["textDocument"]["documentSymbol"]["hierarchicalDocumentSymbolSupport"]
                    != true
                {
                    return Err(invalid(
                        "native document symbols require hierarchical support",
                    ));
                }
                capabilities["documentSymbolProvider"] = json!(true);
            }
            if self.folding.is_some() {
                if params["capabilities"]["textDocument"]["foldingRange"]["lineFoldingOnly"] != true
                {
                    return Err(invalid("native folding requires line support"));
                }
                capabilities["foldingRangeProvider"] = json!(true);
            }
            if self.highlights.is_some_and(|mode| mode != "unsupported") {
                capabilities["documentHighlightProvider"] = json!(true);
            }
            if let Some(mode) = self.inlay_hints {
                if params["capabilities"]["textDocument"]["inlayHint"]
                    .as_object()
                    .is_none()
                {
                    return Err(invalid("native inlay hints require client capability"));
                }
                self.accepts_inlay_refresh =
                    params["capabilities"]["workspace"]["inlayHint"]["refreshSupport"] == true;
                capabilities["inlayHintProvider"] = json!(mode != "unsupported");
            }
            if let Some(mode) = self.code_lenses {
                if params["capabilities"]["textDocument"]["codeLens"]
                    .as_object()
                    .is_none()
                    || params["capabilities"]["workspace"]["codeLens"]["refreshSupport"] != true
                {
                    return Err(invalid(
                        "CodeLens requires provide and refresh capabilities",
                    ));
                }
                if mode != "unsupported" {
                    capabilities["codeLensProvider"] = json!({"resolveProvider":true});
                }
                if mode != "rust-analyzer" {
                    capabilities["executeCommandProvider"] = json!({"commands":["synthetic.lens"]});
                }
            }
            if let Some(mode) = self.semantic_tokens {
                let client = &params["capabilities"]["textDocument"]["semanticTokens"];
                if client["requests"]["full"]["delta"] != true
                    || client["tokenTypes"].as_array().is_none_or(Vec::is_empty)
                    || client["formats"] != json!(["relative"])
                    || client["augmentsSyntaxTokens"] != true
                    || params["capabilities"]["workspace"]["semanticTokens"]["refreshSupport"]
                        != true
                {
                    return Err(invalid(
                        "semantic tokens require delta and refresh capabilities",
                    ));
                }
                if mode != "unsupported" {
                    capabilities["semanticTokensProvider"] = json!({
                        "legend":{"tokenTypes":SEMANTIC_TYPES,"tokenModifiers":["declaration"]},
                        "full": if mode == "full-only" { json!(true) } else { json!({"delta":true}) }
                    });
                }
            }
            if let Some(mode) = self.selection_ranges {
                if params["capabilities"]["textDocument"]["selectionRange"]
                    .as_object()
                    .is_none()
                {
                    return Err(invalid("selection ranges require client capability"));
                }
                capabilities["selectionRangeProvider"] = json!(mode != "unsupported");
            }
            if self.locations.is_some() {
                for feature in [
                    "definition",
                    "declaration",
                    "typeDefinition",
                    "implementation",
                ] {
                    if params["capabilities"]["textDocument"][feature]["linkSupport"] != true {
                        return Err(invalid("native locations require link support"));
                    }
                }
                for provider in [
                    "definitionProvider",
                    "declarationProvider",
                    "typeDefinitionProvider",
                    "implementationProvider",
                    "referencesProvider",
                ] {
                    capabilities[provider] = json!(true);
                }
            }
            if self.workspace_symbols.is_some() {
                if params["capabilities"]["workspace"]["symbol"]["symbolKind"]["valueSet"]
                    .as_array()
                    .is_none()
                {
                    return Err(invalid("native workspace symbols require kind support"));
                }
                capabilities["workspaceSymbolProvider"] = json!(true);
            }
            if self.should_track_workspace_roots {
                capabilities["workspace"] =
                    json!({"workspaceFolders":{"supported":true,"changeNotifications":true}});
            }
            if let Some(mode) = self.documentation {
                if params["capabilities"]["textDocument"]["hover"]["contentFormat"]
                    != json!(["markdown", "plaintext"])
                    || !params["capabilities"]["textDocument"]["signatureHelp"].is_object()
                {
                    return Err(invalid(
                        "native documentation requires typed client capabilities",
                    ));
                }
                capabilities["hoverProvider"] = json!(mode != "unsupported");
                if mode != "unsupported" {
                    capabilities["signatureHelpProvider"] =
                        json!({"triggerCharacters":["(",","],"retriggerCharacters":[")"]});
                }
            }
            if let Some(mode) = self.completion {
                if params["capabilities"]["textDocument"]["completion"]["completionItem"]["snippetSupport"]
                    != true
                    || params["capabilities"]["textDocument"]["completion"]["contextSupport"]
                        != true
                {
                    return Err(invalid(
                        "native completion requires typed snippet capabilities",
                    ));
                }
                if mode == "contexts" {
                    capabilities["completionProvider"] =
                        json!({"triggerCharacters":[" ","."],"resolveProvider":false});
                } else if mode != "unsupported" {
                    capabilities["completionProvider"] =
                        json!({"triggerCharacters":[".",":"],"resolveProvider":false});
                }
            }
            if let Some(mode) = self.code_actions {
                capabilities["codeActionProvider"] = if mode == "unsupported" {
                    json!(false)
                } else {
                    json!({"resolveProvider":true,"codeActionKinds":["quickfix","refactor","source"]})
                };
                capabilities["executeCommandProvider"] =
                    json!({"commands":["synthetic.action","synthetic.bare",REJECTED_COMMAND]});
            }
            if self.should_run_save_actions {
                capabilities["codeActionProvider"] = json!({"resolveProvider":true,"codeActionKinds":["source.fixAll","source.organizeImports"]});
                capabilities["executeCommandProvider"] =
                    json!({"commands":["synthetic.verify","synthetic.push"]});
            }
            if self.should_send_client_progress {
                capabilities["definitionProvider"] = json!(true);
            }
            write_response(
                output,
                id.ok_or_else(|| invalid("initialize requires ID"))?,
                json!({"capabilities":capabilities}),
            )?;
            if self.should_send_client_progress {
                write_payload(
                    output,
                    &json!({"jsonrpc":"2.0","method":"$/progress","params":{"token":params["workDoneToken"],"value":{"kind":"begin","title":false}}}),
                )?;
            }
            return Ok(None);
        }
        if self.initialize_count == 0
            || (self.initialize_failures == 0 && self.initialize_count != 1)
        {
            return Err(invalid("fixture cannot accept methods before initialize"));
        }
        if method == "initialized" {
            if self.is_initialized
                || self.methods.len() != self.initialize_count + 1
                || id.is_some()
            {
                return Err(invalid("initialized must follow initialize once"));
            }
            self.is_initialized = true;
            if self.has_dynamic_registration {
                write_payload(
                    output,
                    &json!({"jsonrpc":"2.0","id":"register","method":"client/registerCapability","params":{"registrations":[{"id":"dynamic-hover","method":"textDocument/hover","registerOptions":{"documentSelector":[{"language":"rust","scheme":"file","pattern":"**/*.rs"}]}}]}}),
                )?;
            }
            if self.should_send_client_requests {
                write_payload(
                    output,
                    &json!({"jsonrpc":"2.0","id":SERVER_REQUEST_ID,"method":"workspace/configuration","params":{"items":[{"section":"synthetic"},{}]}}),
                )?;
                write_payload(
                    output,
                    &json!({"jsonrpc":"2.0","id":"unsupported","method":"synthetic/unknownRequest"}),
                )?;
                write_payload(
                    output,
                    &json!({"jsonrpc":"2.0","id":"invalid","method":"workspace/configuration","params":{"items":[{"section":null}]}}),
                )?;
                write_payload(
                    output,
                    &json!({"jsonrpc":"2.0","id":"edit","method":"workspace/applyEdit","params":{"edit":{"changes":{"file:///synthetic/outside.rs":[{"range":{"start":{"line":0,"character":0},"end":{"line":0,"character":0}},"newText":"합성"}]}}}}),
                )?;
                write_payload(
                    output,
                    &json!({"jsonrpc":"2.0","id":"progress","method":"window/workDoneProgress/create","params":{"token":"index"}}),
                )?;
                write_payload(
                    output,
                    &json!({"jsonrpc":"2.0","id":"refresh","method":"workspace/codeLens/refresh"}),
                )?;
                write_payload(
                    output,
                    &json!({"jsonrpc":"2.0","method":"textDocument/publishDiagnostics","params":{"uri":"file:///synthetic/native.rs","version":0,"diagnostics":[{"range":{"start":{"line":0,"character":0},"end":{"line":0,"character":1}},"message":"합성 진단","code":"SYNTHETIC","data":null,"experimental":{"retained":true}}]}}),
                )?;
                write_payload(
                    output,
                    &json!({"jsonrpc":"2.0","method":"$/progress","params":{"token":"partial","value":[{"synthetic":true}]}}),
                )?;
                write_payload(
                    output,
                    &json!({"jsonrpc":"2.0","method":"window/logMessage","params":{"type":3,"message":"합성 로그"}}),
                )?;
            }
            return Ok(None);
        }
        if !self.is_initialized {
            return Err(invalid("fixture cannot accept methods before initialized"));
        }
        if self.should_track_workspace_roots && method == "workspace/didChangeWorkspaceFolders" {
            if id.is_some() || message["params"]["event"]["removed"] != json!([]) {
                return Err(invalid("joined roots must be an added-only notification"));
            }
            let added = message["params"]["event"]["added"]
                .as_array()
                .ok_or_else(|| invalid("joined roots require an array"))?;
            for folder in added {
                if self
                    .workspace_folders
                    .iter()
                    .any(|existing| existing["uri"] == folder["uri"])
                {
                    return Err(invalid("joined workspace root must not be duplicated"));
                }
                self.workspace_folders.push(folder.clone());
            }
            write_payload(
                output,
                &json!({"jsonrpc":"2.0","id":format!("roots-{}",self.workspace_folders.len()),"method":"workspace/workspaceFolders"}),
            )?;
            return Ok(None);
        }
        if method == "shutdown" {
            write_response(
                output,
                id.ok_or_else(|| invalid("shutdown requires ID"))?,
                Value::Null,
            )?;
            self.is_shutdown = true;
            return Ok(None);
        }
        if method == "$/cancelRequest" {
            if id.is_some()
                || message
                    .get("params")
                    .and_then(|params| params.get("id"))
                    .and_then(Value::as_u64)
                    .is_none()
            {
                return Err(invalid(
                    "cancelRequest requires a numeric target ID notification",
                ));
            }
            let cancelled_id = message["params"]["id"]
                .as_u64()
                .ok_or_else(|| invalid("cancel must identify a numeric request"))?;
            if let Some(held) = self.held_selection_ranges.remove(&cancelled_id) {
                write_response(output, &held["id"], held["result"].clone())?;
                write_document_diagnostic(
                    output,
                    held["uri"]
                        .as_str()
                        .ok_or_else(|| invalid("selection cancel URI missing"))?,
                    &held["version"],
                    "synthetic selection cancelled",
                )?;
            }
            if let Some(held) = self.held_code_lenses.remove(&cancelled_id) {
                write_response(
                    output,
                    &held["id"],
                    if held["resolve"] == true {
                        held["lens"].clone()
                    } else {
                        json!([])
                    },
                )?;
                write_document_diagnostic(
                    output,
                    held["uri"]
                        .as_str()
                        .ok_or_else(|| invalid("lens cancel URI"))?,
                    &held["version"],
                    "synthetic lens cancelled",
                )?;
            }
            if let Some(held) = self.held_inlay_hints.remove(&cancelled_id) {
                write_response(
                    output,
                    &held["id"],
                    json!([{"position":{"line":0,"character":0},"label":"late cancelled"}]),
                )?;
                write_document_diagnostic(
                    output,
                    held["uri"]
                        .as_str()
                        .ok_or_else(|| invalid("inlay cancel URI"))?,
                    &held["version"],
                    "synthetic inlay cancelled",
                )?;
            }
            if let Some(held) = self.held_code_actions.remove(&cancelled_id) {
                write_response(output, &held["id"], Value::Null)?;
                write_document_diagnostic(
                    output,
                    held["uri"]
                        .as_str()
                        .ok_or_else(|| invalid("action cancel requires URI"))?,
                    &held["version"],
                    "synthetic action cancelled",
                )?;
            }
            if let Some(held) = self.held_rename.remove(&cancelled_id) {
                let range =
                    json!({"start":{"line":1,"character":4},"end":{"line":1,"character":10}});
                let response = if held["method"] == "textDocument/prepareRename" {
                    json!({"range":range,"placeholder":"stale-cancelled"})
                } else {
                    json!({"documentChanges":[{"textDocument":{"uri":held["uri"],"version":held["version"]},"edits":[{"range":range,"newText":"stale-cancelled"}]}]})
                };
                write_response(output, &held["id"], response)?;
                write_document_diagnostic(
                    output,
                    held["uri"]
                        .as_str()
                        .ok_or_else(|| invalid("held rename requires URI"))?,
                    &held["version"],
                    "synthetic rename cancelled",
                )?;
            }
            if let Some(held) = self.held_formatting.remove(&cancelled_id) {
                write_response(output, &held["id"], Value::Null)?;
                write_document_diagnostic(
                    output,
                    held["uri"]
                        .as_str()
                        .ok_or_else(|| invalid("held format requires URI"))?,
                    &held["version"],
                    "synthetic format cancelled",
                )?;
            }
            if let Some(held) = self.held_documentation.remove(&cancelled_id) {
                write_response(output, &held["id"], Value::Null)?;
                write_document_diagnostic(
                    output,
                    held["uri"]
                        .as_str()
                        .ok_or_else(|| invalid("held documentation requires URI"))?,
                    &held["version"],
                    "synthetic documentation cancelled",
                )?;
            }
            if let Some(held) = self.held_completion.remove(&cancelled_id) {
                write_response(output, &held["id"], json!([{"label":"stale-cancelled"}]))?;
                write_document_diagnostic(
                    output,
                    held["uri"]
                        .as_str()
                        .ok_or_else(|| invalid("held completion requires URI"))?,
                    &held["version"],
                    "synthetic completion cancelled",
                )?;
            }
            if self
                .held_location
                .as_ref()
                .is_some_and(|held| held["id"] == cancelled_id)
            {
                let held = self
                    .held_location
                    .take()
                    .ok_or_else(|| invalid("cancel requires held location"))?;
                write_response(output, &held["id"], Value::Null)?;
                write_document_diagnostic(
                    output,
                    held["uri"]
                        .as_str()
                        .ok_or_else(|| invalid("held location requires URI"))?,
                    &held["version"],
                    "synthetic location cancelled",
                )?;
            }
            if self
                .held_symbol
                .as_ref()
                .is_some_and(|held| held["id"] == cancelled_id)
            {
                let held = self
                    .held_symbol
                    .take()
                    .ok_or_else(|| invalid("cancel requires held symbols"))?;
                write_response(output, &held["id"], Value::Null)?;
                write_document_diagnostic(
                    output,
                    held["uri"]
                        .as_str()
                        .ok_or_else(|| invalid("held symbols require uri"))?,
                    &held["version"],
                    "synthetic symbol cancelled",
                )?;
            }
            if let Some(held) = self.held_progress.remove(&cancelled_id) {
                for field in ["workDoneToken", "partialResultToken"] {
                    write_payload(
                        output,
                        &json!({"jsonrpc":"2.0","method":"$/progress","params":{"token":held[field],"value":{"kind":"begin","title":false}}}),
                    )?;
                }
            }
            if self
                .held_fold
                .as_ref()
                .is_some_and(|held| held["id"] == cancelled_id)
            {
                let held = self
                    .held_fold
                    .take()
                    .ok_or_else(|| invalid("cancel requires held folding"))?;
                write_response(output, &held["id"], Value::Null)?;
                write_document_diagnostic(
                    output,
                    held["uri"]
                        .as_str()
                        .ok_or_else(|| invalid("folding hold requires URI"))?,
                    &held["version"],
                    "synthetic folding cancelled",
                )?;
            }
            if self
                .held_workspace_symbol
                .as_ref()
                .is_some_and(|held| held["id"] == cancelled_id)
            {
                let held = self
                    .held_workspace_symbol
                    .take()
                    .ok_or_else(|| invalid("cancel requires held workspace symbols"))?;
                write_response(output, &held["id"], Value::Null)?;
                write_document_diagnostic(
                    output,
                    held["uri"]
                        .as_str()
                        .ok_or_else(|| invalid("workspace hold requires URI"))?,
                    &held["version"],
                    "synthetic workspace cancelled",
                )?;
            }
            return Ok(None);
        }
        if method == "synthetic/unregister" && self.has_dynamic_registration {
            self.unregister_trigger = Some(
                id.ok_or_else(|| invalid("unregister trigger needs ID"))?
                    .clone(),
            );
            write_payload(
                output,
                &json!({"jsonrpc":"2.0","id":"unregister","method":"client/unregisterCapability","params":{"unregisterations":[{"id":"dynamic-hover","method":"textDocument/hover"}]}}),
            )?;
            return Ok(None);
        }
        if self.code_lenses.is_some()
            && matches!(
                method,
                "textDocument/codeLens" | "codeLens/resolve" | "workspace/executeCommand"
            )
        {
            self.handle_code_lens(method, &message, output)?;
            return Ok(None);
        }
        if method == "textDocument/selectionRange" && self.selection_ranges.is_some() {
            self.handle_selection_ranges(&message, output)?;
            return Ok(None);
        }
        if self.code_actions.is_some() && method == "codeAction/resolve" {
            let params = &message["params"];
            let id = id.ok_or_else(|| invalid("resolve requires ID"))?;
            if params["title"] != "Resolved fix" {
                write_response(output, id, params.clone())?;
                return Ok(None);
            }
            let uri = params["data"]["uri"]
                .as_str()
                .ok_or_else(|| invalid("resolve must preserve raw data"))?;
            if params["data"]["payload"] != "preserved" || params["title"] != "Resolved fix" {
                return Err(invalid("resolve must preserve the selected action"));
            }
            if self.code_actions == Some("resolve-error") {
                write_payload(
                    output,
                    &json!({"jsonrpc":"2.0","id":id,"error":{"code":RENAME_ERROR_CODE,"message":"synthetic resolve error"}}),
                )?;
                return Ok(None);
            }
            let mut resolved = params.clone();
            resolved["edit"] = json!({"changes":{uri:[{"range":{"start":{"line":0,"character":0},"end":{"line":0,"character":0}},"newText":"applied:"}]}});
            resolved["command"] = json!({"title":"verify edit","command":"synthetic.action","arguments":[uri,"applied:"]});
            write_response(output, id, resolved)?;
            return Ok(None);
        }
        if self.code_actions.is_some()
            && method == "workspace/executeCommand"
            && message["params"]["command"] == REJECTED_COMMAND
        {
            write_payload(
                output,
                &json!({"jsonrpc":"2.0","id":id,"error":{"code":RENAME_ERROR_CODE,"message":"synthetic command error"}}),
            )?;
            return Ok(None);
        }
        if self.code_actions.is_some() && method == "workspace/executeCommand" {
            let params = &message["params"];
            let uri = params["arguments"][0]
                .as_str()
                .ok_or_else(|| invalid("action command requires URI"))?;
            let document = self
                .documents
                .get(uri)
                .ok_or_else(|| invalid("action command requires its own session mirror"))?;
            if params["command"] == "synthetic.action" {
                let prefix = params["arguments"][1]
                    .as_str()
                    .ok_or_else(|| invalid("action command requires expected edit"))?;
                if !document["text"]
                    .as_str()
                    .is_some_and(|text| text.starts_with(prefix))
                {
                    return Err(invalid("action command must follow mirror edit"));
                }
            } else if params["command"] != "synthetic.bare" {
                return Err(invalid("unregistered command reached the server"));
            }
            write_response(
                output,
                id.ok_or_else(|| invalid("action command requires ID"))?,
                Value::Null,
            )?;
            write_document_diagnostic(
                output,
                uri,
                &document["version"],
                "synthetic action executed",
            )?;
            return Ok(None);
        }
        if self.should_run_save_actions && method == "codeAction/resolve" {
            let params = &message["params"];
            let uri = params["data"]["uri"]
                .as_str()
                .ok_or_else(|| invalid("resolve requires document metadata"))?;
            let current = self
                .documents
                .get(uri)
                .ok_or_else(|| invalid("resolve requires open document"))?;
            write_response(
                output,
                id.ok_or_else(|| invalid("resolve requires ID"))?,
                json!({
                    "title":"resolved", "kind":"source.fixAll.synthetic", "edit":{"documentChanges":[{
                        "textDocument":{"uri":uri,"version":current["version"]},
                        "edits":[{"range":{"start":{"line":0,"character":0},"end":{"line":0,"character":0}},"newText":"fixed:"}]
                    }]}, "command":{"title":"verify","command":"synthetic.verify","arguments":[uri]}
                }),
            )?;
            return Ok(None);
        }
        if self.should_run_save_actions && method == "workspace/executeCommand" {
            let params = &message["params"];
            let uri = params["arguments"][0]
                .as_str()
                .ok_or_else(|| invalid("command requires URI argument"))?;
            let current = self
                .documents
                .get(uri)
                .ok_or_else(|| invalid("command requires open mirror"))?;
            let id = id.ok_or_else(|| invalid("command requires ID"))?;
            match params["command"].as_str() {
                Some("synthetic.verify")
                    if current["text"]
                        .as_str()
                        .is_some_and(|text| text.starts_with("fixed:")) =>
                {
                    write_response(output, id, Value::Null)?
                }
                Some("synthetic.push") => {
                    self.pending_action_command = Some(id.clone());
                    write_payload(
                        output,
                        &json!({"jsonrpc":"2.0","id":"action-edit","method":"workspace/applyEdit","params":{"edit":{"changes":{uri:[{
                            "range":{"start":{"line":0,"character":0},"end":{"line":0,"character":0}},"newText":"command:"
                        }]}}}}),
                    )?;
                }
                _ => return Err(invalid("code action command must follow its edit")),
            }
            return Ok(None);
        }
        if method == "workspace/symbol" {
            let id = id.ok_or_else(|| invalid("workspace symbols require ID"))?;
            let query = message["params"]["query"]
                .as_str()
                .filter(|query| !query.is_empty())
                .ok_or_else(|| invalid("workspace symbols require query"))?;
            let mode = self
                .workspace_symbols
                .ok_or_else(|| invalid("workspace symbols are not advertised"))?;
            if mode == "--native-workspace-symbols-crash" && query == "restart" {
                return Ok(Some(ExitCode::FAILURE));
            }
            let (uri, current) = self
                .documents
                .first_key_value()
                .ok_or_else(|| invalid("workspace symbols require a fixture mirror"))?;
            if mode == "--native-workspace-symbols-wait" && query == "hold" {
                self.held_workspace_symbol =
                    Some(json!({"id":id,"uri":uri,"version":current["version"]}));
                write_document_diagnostic(
                    output,
                    uri,
                    &current["version"],
                    "synthetic workspace held",
                )?;
                return Ok(None);
            }
            if mode == "--native-workspace-symbols-error" {
                write_payload(
                    output,
                    &json!({"jsonrpc":"2.0","id":id,"error":{"code":-32001,"message":"synthetic workspace error"}}),
                )?;
                return Ok(None);
            }
            let range = json!({"start":{"line":1,"character":4},"end":{"line":1,"character":10}});
            let mut result = json!([
                {"name":format!("ServerOnly:{uri}"),"kind":12,"containerName":"Container","location":{"uri":uri,"range":range}},
                {"name":format!("Workspace:{query}"),"kind":6,"location":{"uri":uri,"range":range}}
            ]);
            if mode == "--native-workspace-symbols-nested" {
                result
                    .as_array_mut()
                    .ok_or_else(|| invalid("workspace response must be an array"))?
                    .push(json!({"name":"Lazy","kind":12,"location":{"uri":uri},"data":{"id":1}}));
            }
            write_response(output, id, result)?;
            return Ok(None);
        }
        let params = message
            .get("params")
            .ok_or_else(|| invalid("document method requires params"))?;
        let document = params
            .get("textDocument")
            .ok_or_else(|| invalid("document method requires identifier"))?;
        let uri = document
            .get("uri")
            .and_then(Value::as_str)
            .ok_or_else(|| invalid("document requires URI"))?;
        match method {
            "textDocument/completion" if self.completion.is_some() => {
                let current = self
                    .documents
                    .get(uri)
                    .ok_or_else(|| invalid("completion requires current mirror"))?;
                let id = id.ok_or_else(|| invalid("completion requires ID"))?;
                let mode = self
                    .completion
                    .ok_or_else(|| invalid("completion mode required"))?;
                let trigger_kind = params["context"]["triggerKind"].as_u64();
                let trigger_character = params["context"]["triggerCharacter"].as_str();
                if !trigger_kind.is_some_and(|kind| COMPLETION_TRIGGER_KINDS.contains(&kind))
                    || (trigger_kind == Some(TRIGGER_CHARACTER_KIND)) != trigger_character.is_some()
                    || !params["position"]["line"].is_u64()
                    || !params["position"]["character"].is_u64()
                {
                    return Err(invalid(
                        "completion requires a UTF-16 position and its trigger context",
                    ));
                }
                if mode == "wait" {
                    self.held_completion.insert(
                        id.as_u64()
                            .ok_or_else(|| invalid("hold requires numeric ID"))?,
                        json!({"id":id,"uri":uri,"version":current["version"]}),
                    );
                    write_document_diagnostic(
                        output,
                        uri,
                        &current["version"],
                        "synthetic completion held",
                    )?;
                    return Ok(None);
                }
                if mode == "error" {
                    write_payload(
                        output,
                        &json!({"jsonrpc":"2.0","id":id,"error":{"code":-32603,"message":"synthetic completion error"}}),
                    )?;
                    return Ok(None);
                }
                let items = json!([
                    {"label":"method","kind":3,"detail":"fn method(a)","documentation":{"kind":"markdown","value":"**method**"},
                    "sortText":"first","filterText":"method","insertTextFormat":2,"textEdit":{"range":{"start":{"line":params["position"]["line"],"character":4},"end":params["position"]},"newText":"method(${1|a,b|})$0"},"data":"opaque"},
                    {"label":"modifier","kind":999,"insertText":"modifier","documentation":"plain","sortText":"second"}
                ]);
                let result = match mode {
                    "contexts" if trigger_character == Some(" ") => json!([]),
                    "contexts" => {
                        let text = current["text"]
                            .as_str()
                            .ok_or_else(|| invalid("completion requires text"))?;
                        let before = &text[..position_byte(text, &params["position"])?];
                        let word = before
                            .rsplit(|character: char| !character.is_alphanumeric())
                            .next()
                            .unwrap_or_default();
                        json!({"isIncomplete":true,"items":[{
                            "label":format!(
                                "kind {} {}",
                                trigger_kind.unwrap_or_default(),
                                trigger_character.unwrap_or("none")
                            ),
                            "filterText":format!("{word}context"),
                            "insertText":"context"
                        }]})
                    }
                    "null" => Value::Null,
                    "empty" => json!([]),
                    "bad" => json!({"isIncomplete":true,"items":false}),
                    "array" => items,
                    _ => json!({"isIncomplete":true,"items":items}),
                };
                write_response(output, id, result)?;
            }
            "textDocument/hover" | "textDocument/signatureHelp" if self.documentation.is_some() => {
                let current = self
                    .documents
                    .get(uri)
                    .ok_or_else(|| invalid("documentation requires current mirror"))?;
                let id = id.ok_or_else(|| invalid("documentation requires ID"))?;
                let mode = self
                    .documentation
                    .ok_or_else(|| invalid("documentation mode required"))?;
                if params.get("context").is_some()
                    || !params["position"]["line"].is_u64()
                    || !params["position"]["character"].is_u64()
                {
                    return Err(invalid(
                        "documentation requires UTF-16 position without extra context",
                    ));
                }
                if mode == "wait" {
                    self.held_documentation.insert(
                        id.as_u64()
                            .ok_or_else(|| invalid("hold requires numeric ID"))?,
                        json!({"id":id,"uri":uri,"version":current["version"]}),
                    );
                    write_document_diagnostic(
                        output,
                        uri,
                        &current["version"],
                        "synthetic documentation held",
                    )?;
                    return Ok(None);
                }
                if mode == "crash"
                    && current["text"]
                        .as_str()
                        .is_some_and(|text| text.starts_with("crash"))
                {
                    return Ok(Some(ExitCode::from(CRASH_EXIT_CODE)));
                }
                if mode == "error" {
                    write_payload(
                        output,
                        &json!({"jsonrpc":"2.0","id":id,"error":{"code":-32603,"message":"synthetic documentation error"}}),
                    )?;
                    return Ok(None);
                }
                let result = if mode == "null" {
                    Value::Null
                } else if mode == "bad" {
                    if method == "textDocument/hover" {
                        json!({"contents":false})
                    } else {
                        json!({"signatures":true})
                    }
                } else if method == "textDocument/hover" {
                    if mode == "empty" {
                        json!({"contents":[]})
                    } else {
                        let name = if mode == "alternate" {
                            "alternate"
                        } else {
                            "primary"
                        };
                        json!({"contents":[format!("**{name} docs**"),{"language":"rust","value":format!("fn {name}() {{}}")}]})
                    }
                } else if mode == "empty" {
                    json!({"signatures":[]})
                } else {
                    let (label, parameter) = if mode == "alternate" {
                        ("alternate(\u{1f642}, x)", [10, 12])
                    } else {
                        ("f(\u{1f642}, x)", [2, 4])
                    };
                    json!({"activeSignature":0,"activeParameter":1,"signatures":[{
                        "label":label,"documentation":{"kind":"markdown","value":"**signature docs**"},"activeParameter":0,
                        "parameters":[{"label":parameter,"documentation":{"kind":"plaintext","value":"**literal parameter**"}},{"label":"x"}]
                    },{"label":"second(x)","parameters":[{"label":"x"}]}]})
                };
                write_response(output, id, result)?;
            }
            method
                if self.locations.is_some()
                    && matches!(
                        method,
                        "textDocument/definition"
                            | "textDocument/declaration"
                            | "textDocument/typeDefinition"
                            | "textDocument/implementation"
                            | "textDocument/references"
                    ) =>
            {
                let current = self
                    .documents
                    .get(uri)
                    .ok_or_else(|| invalid("locations require latest mirror"))?;
                let id = id.ok_or_else(|| invalid("locations require ID"))?;
                if self.locations == Some("wait")
                    && current["text"]
                        .as_str()
                        .is_some_and(|text| text.starts_with("hold"))
                {
                    self.held_location =
                        Some(json!({"id":id,"uri":uri,"version":current["version"]}));
                    write_document_diagnostic(
                        output,
                        uri,
                        &current["version"],
                        "synthetic location held",
                    )?;
                    return Ok(None);
                }
                if self.locations == Some("crash")
                    && current["text"]
                        .as_str()
                        .is_some_and(|text| text.starts_with("crash"))
                {
                    return Ok(Some(ExitCode::from(CRASH_EXIT_CODE)));
                }
                if self.locations == Some("error") {
                    write_payload(
                        output,
                        &json!({"jsonrpc":"2.0","id":id,"error":{"code":-32603,"message":"synthetic locations error"}}),
                    )?;
                    return Ok(None);
                }
                let selection =
                    json!({"start":{"line":1,"character":4},"end":{"line":1,"character":10}});
                let declaration =
                    json!({"start":{"line":0,"character":0},"end":{"line":0,"character":5}});
                let result = match (self.locations, method) {
                    (Some("null"), _) => Value::Null,
                    (Some("empty"), _) => json!([]),
                    (Some("bad"), _) => {
                        json!([{"uri":uri,"range":{"start":{"line":-1,"character":0},"end":{"line":0,"character":1}}}])
                    }
                    (Some("alternate"), "textDocument/definition") => {
                        json!({"uri":uri,"range":declaration})
                    }
                    (Some("cross-file"), "textDocument/definition") => {
                        let (parent, name) = uri
                            .rsplit_once('/')
                            .ok_or_else(|| invalid("location URI parent"))?;
                        let name = if name == "peek.rs" {
                            "destination.rs"
                        } else {
                            "peek.rs"
                        };
                        json!({"uri":format!("{parent}/{name}"),"range":selection})
                    }
                    (Some("cross-file-emmet"), "textDocument/definition") => {
                        let (parent, _) = uri
                            .rsplit_once('/')
                            .ok_or_else(|| invalid("location URI parent"))?;
                        json!({"uri":format!("{parent}/peek.html"),"range":{"start":{"line":0,"character":0},"end":{"line":0,"character":3}}})
                    }
                    (Some("cross-file-json"), "textDocument/definition") => {
                        let (parent, _) = uri
                            .rsplit_once('/')
                            .ok_or_else(|| invalid("location URI parent"))?;
                        json!({"uri":format!("{parent}/peek.json"),"range":{"start":{"line":0,"character":0},"end":{"line":0,"character":1}}})
                    }
                    (Some("sticky"), "textDocument/definition") => {
                        let line = params["position"]["line"]
                            .as_u64()
                            .and_then(|value| value.checked_add(1))
                            .ok_or_else(|| invalid("sticky position line"))?;
                        let character = params["position"]["character"]
                            .as_u64()
                            .ok_or_else(|| invalid("sticky position character"))?;
                        let end = character
                            .checked_add(1)
                            .ok_or_else(|| invalid("sticky end character"))?;
                        json!({"uri":uri,"range":{"start":{"line":line,"character":character},"end":{"line":line,"character":end}}})
                    }
                    (
                        Some("detached"),
                        "textDocument/definition"
                        | "textDocument/declaration"
                        | "textDocument/typeDefinition"
                        | "textDocument/implementation",
                    ) => {
                        json!([{
                            "targetUri":uri,
                            "targetRange":{"start":{"line":0,"character":26},"end":{"line":0,"character":73}},
                            "targetSelectionRange":{"start":{"line":0,"character":13},"end":{"line":0,"character":23}},
                            "originSelectionRange":{"start":{"line":1,"character":0},"end":{"line":1,"character":10}}
                        }])
                    }
                    (_, "textDocument/definition") => json!({"uri":uri,"range":selection}),
                    (_, "textDocument/declaration") => json!([{"uri":uri,"range":declaration}]),
                    (_, "textDocument/typeDefinition") => {
                        json!([{"targetUri":uri,"targetRange":{"start":{"line":0,"character":0},"end":{"line":2,"character":3}},"targetSelectionRange":selection,"originSelectionRange":{"start":params["position"],"end":params["position"]}}])
                    }
                    (_, "textDocument/implementation") => {
                        json!([{"uri":uri,"range":selection},{"uri":uri,"range":declaration},{"uri":uri,"range":selection}])
                    }
                    (_, "textDocument/references")
                        if params["context"]["includeDeclaration"] == true =>
                    {
                        json!([{"uri":uri,"range":declaration},{"uri":uri,"range":selection}])
                    }
                    (_, "textDocument/references")
                        if params["context"]["includeDeclaration"] == false =>
                    {
                        json!([{"uri":uri,"range":selection}])
                    }
                    _ => return Err(invalid("references require includeDeclaration")),
                };
                write_response(output, id, result)?;
            }
            "textDocument/foldingRange" => {
                let current = self
                    .documents
                    .get(uri)
                    .ok_or_else(|| invalid("folding requires open mirror"))?;
                let id = id.ok_or_else(|| invalid("folding requires ID"))?;
                if self.folding == Some("wait")
                    && current["text"]
                        .as_str()
                        .is_some_and(|text| text.starts_with("hold"))
                {
                    self.held_fold = Some(json!({"id":id,"uri":uri,"version":current["version"]}));
                    write_document_diagnostic(
                        output,
                        uri,
                        &current["version"],
                        "synthetic folding held",
                    )?;
                    return Ok(None);
                }
                if self.folding == Some("crash")
                    && current["text"]
                        .as_str()
                        .is_some_and(|text| text.starts_with("crash"))
                {
                    return Ok(Some(ExitCode::from(CRASH_EXIT_CODE)));
                }
                if self.folding == Some("error") {
                    write_payload(
                        output,
                        &json!({"jsonrpc":"2.0","id":id,"error":{"code":-32603,"message":"synthetic folding error"}}),
                    )?;
                    return Ok(None);
                }
                let result = match self.folding {
                    Some("empty") => json!([]),
                    Some("null") => Value::Null,
                    _ => json!([
                        {"startLine":0,"endLine":2,"kind":"imports"},
                        {"startLine":1,"endLine":2,"kind":"custom","startCharacter":0,"endCharacter":0}
                    ]),
                };
                write_response(output, id, result)?;
            }
            "textDocument/inlayHint" => {
                let id = id.ok_or_else(|| invalid("inlay hints require ID"))?;
                let current = self
                    .documents
                    .get(uri)
                    .ok_or_else(|| invalid("inlay hints require latest mirror"))?;
                let mode = self
                    .inlay_hints
                    .ok_or_else(|| invalid("inlay hints are not advertised"))?;
                let range = &message["params"]["range"];
                if range["start"]["line"].as_u64().is_none()
                    || range["end"]["character"].as_u64().is_none()
                {
                    return Err(invalid("inlay hints require range"));
                }
                if mode == "wait" {
                    self.held_inlay_hints.insert(
                        id.as_u64().ok_or_else(|| invalid("inlay ID"))?,
                        json!({"id":id,"uri":uri,"version":current["version"]}),
                    );
                    write_document_diagnostic(
                        output,
                        uri,
                        &current["version"],
                        "synthetic inlay held",
                    )?;
                    return Ok(None);
                }
                if mode == "error" {
                    write_payload(
                        output,
                        &json!({"jsonrpc":"2.0","id":id,"error":{"code":-32603,"message":"synthetic inlay error"}}),
                    )?;
                    return Ok(None);
                }
                if mode == "outdated" && !self.has_answered_inlay_hints {
                    self.has_answered_inlay_hints = true;
                    write_payload(
                        output,
                        &json!({"jsonrpc":"2.0","id":id,"error":{"code":CONTENT_MODIFIED_CODE,"message":"content modified"}}),
                    )?;
                    return Ok(None);
                }
                if matches!(mode, "loading" | "refresh") && !self.has_answered_inlay_hints {
                    self.has_answered_inlay_hints = true;
                    write_response(output, id, json!([]))?;
                    write_document_diagnostic(
                        output,
                        uri,
                        &current["version"],
                        "synthetic inlay loading",
                    )?;
                    if mode == "refresh" && self.accepts_inlay_refresh {
                        write_payload(
                            output,
                            &json!({"jsonrpc":"2.0","id":"inlay-refresh","method":"workspace/inlayHint/refresh"}),
                        )?;
                    }
                    return Ok(None);
                }
                let version = current["version"]
                    .as_u64()
                    .ok_or_else(|| invalid("inlay version"))?;
                let result = match mode {
                    "empty" => json!([]),
                    "null" => Value::Null,
                    "bad" => json!([{"position":false,"label":"bad"}]),
                    "alternate" => {
                        json!([{"position":{"line":0,"character":0},"label":"alternate"}])
                    }
                    _ => json!([
                        {"position":{"line":0,"character":0},"label":format!(": T{version}"),"kind":1},
                        {"position":{"line":1,"character":4},"label":[{"value":"arg: "},{"value":"T"}],"kind":2,"tooltip":{"kind":"markdown","value":"**parameter**"},"paddingLeft":true,"paddingRight":true},
                        {"position":{"line":0,"character":0},"label":"default"}
                    ]),
                };
                write_response(output, id, result)?;
            }
            "textDocument/documentHighlight" => {
                let id = id.ok_or_else(|| invalid("highlights require ID"))?;
                let current = self
                    .documents
                    .get(uri)
                    .ok_or_else(|| invalid("highlights require latest mirror"))?;
                let mode = self
                    .highlights
                    .ok_or_else(|| invalid("highlights are not advertised"))?;
                if mode == "crash"
                    && current["text"]
                        .as_str()
                        .is_some_and(|text| text.starts_with("crash "))
                {
                    return Ok(Some(ExitCode::from(CRASH_EXIT_CODE)));
                }
                if mode == "wait" {
                    write_document_diagnostic(
                        output,
                        uri,
                        &current["version"],
                        "synthetic highlights held",
                    )?;
                    return Ok(None);
                }
                if mode == "error" {
                    write_payload(
                        output,
                        &json!({"jsonrpc":"2.0","id":id,"error":{"code":-32603,"message":"synthetic highlight error"}}),
                    )?;
                    return Ok(None);
                }
                if current.get("text").and_then(Value::as_str).is_none() {
                    return Err(invalid("highlights require text"));
                }
                let result = match mode {
                    "empty" => json!([]),
                    "null" => Value::Null,
                    "bad" => json!([{ "range": false }]),
                    "alternate" => {
                        json!([{ "range": {"start":{"line":0,"character":0},"end":{"line":0,"character":3}}, "kind":3 }])
                    }
                    _ => json!([
                        { "range": {"start":{"line":0,"character":0},"end":{"line":0,"character":5}} },
                        { "range": {"start":{"line":1,"character":4},"end":{"line":1,"character":10}}, "kind":2 },
                        { "range": {"start":{"line":2,"character":0},"end":{"line":2,"character":3}}, "kind":3 }
                    ]),
                };
                write_response(output, id, result)?;
                if mode == "dynamic" && !self.has_registered_highlight_revision {
                    self.has_registered_highlight_revision = true;
                    write_payload(
                        output,
                        &json!({"jsonrpc":"2.0","id":"highlights-register","method":"client/registerCapability","params":{"registrations":[{"id":"dynamic-highlights-revision","method":"textDocument/completion","registerOptions":{"documentSelector":[{"language":"rust","scheme":"file","pattern":"**/*.rs"}]}}]}}),
                    )?;
                }
            }
            "textDocument/documentSymbol" => {
                let current = self
                    .documents
                    .get(uri)
                    .ok_or_else(|| invalid("document symbols require latest mirror"))?;
                let id = id.ok_or_else(|| invalid("document symbols require ID"))?;
                let mode = self
                    .document_symbols
                    .ok_or_else(|| invalid("document symbols are not advertised"))?;
                if mode == "--native-symbols-wait" && self.held_symbol.is_none() {
                    self.held_symbol =
                        Some(json!({"id":id,"uri":uri,"version":current["version"]}));
                    write_document_diagnostic(
                        output,
                        uri,
                        &current["version"],
                        "synthetic symbol held",
                    )?;
                    return Ok(None);
                }
                let range =
                    json!({"start":{"line":0,"character":0},"end":{"line":2,"character":3}});
                let selection =
                    json!({"start":{"line":1,"character":4},"end":{"line":1,"character":10}});
                let result = match mode {
                    "--native-symbols-flat" => {
                        json!([{"name":format!("flat:{}", current["version"]),"kind":12,"location":{"uri":uri,"range":selection},"containerName":"ignored"}])
                    }
                    "--native-symbols-bad" => {
                        json!([{"name":42,"kind":5,"range":range,"selectionRange":selection}])
                    }
                    _ => {
                        json!([{"name":format!("Class:{}", current["version"]),"detail":current["text"],"kind":5,"range":range,"selectionRange":{"start":{"line":0,"character":0},"end":{"line":0,"character":5}},"children":[{"name":"method","kind":6,"range":selection,"selectionRange":selection}]}])
                    }
                };
                write_response(output, id, result)?;
            }
            "textDocument/didOpen" => {
                if id.is_some()
                    || self.documents.contains_key(uri)
                    || self.documents.len() >= MAX_DOCUMENTS
                    || document.get("text").and_then(Value::as_str).is_none()
                    || document.get("languageId").and_then(Value::as_str).is_none()
                    || document.get("version").and_then(Value::as_i64).is_none()
                {
                    return Err(invalid("didOpen requires one balanced, valid mirror"));
                }
                self.documents.insert(uri.into(), document.clone());
                if self.diagnostic_feed == Some("burst") {
                    let mut burst = Vec::new();
                    for index in 0..DIAGNOSTIC_BURST_FILES {
                        write_document_diagnostic(
                            &mut ClientOutput {
                                stream: &mut burst,
                                accepts_diagnostics: output.accepts_diagnostics,
                            },
                            &format!("file:///synthetic/burst-{index}.rs"),
                            &json!(0),
                            "synthetic burst",
                        )?;
                    }
                    output.stream.write_all(&burst)?;
                    output.stream.flush()?;
                    write_document_diagnostic(
                        output,
                        uri,
                        &document["version"],
                        "synthetic burst finished",
                    )?;
                }
                if self.diagnostic_feed == Some("text") {
                    let text = document["text"].as_str().unwrap_or_default();
                    let version = document["version"].as_i64().unwrap_or_default();
                    write_payload(
                        output,
                        &json!({"jsonrpc":"2.0","method":PUBLISH_DIAGNOSTICS,"params":diagnostic_feed(uri, version, text)}),
                    )?;
                }
                if self.has_request_probe && self.pending_probe.is_none() {
                    let request = request_probe(0, uri, &document["version"])
                        .ok_or_else(|| invalid("probe requires a request"))?;
                    self.pending_probe = Some((0, uri.into()));
                    write_payload(output, &request)?;
                }
                if self.code_actions.is_some() {
                    let diagnostics = if matches!(self.code_actions, Some("nearby" | "late")) {
                        json!([
                            {"range":{"start":{"line":1,"character":1},"end":{"line":1,"character":2}},"severity":2,"message":"nearby action"},
                            {"range":{"start":{"line":1,"character":4},"end":{"line":1,"character":10}},"severity":2,"message":"farther action"}
                        ])
                    } else {
                        json!([{"range":{"start":{"line":1,"character":4},"end":{"line":1,"character":10}},"severity":2,"message":"synthetic action diagnostic","data":{"payload":"diagnostic retained"}}])
                    };
                    write_payload(
                        output,
                        &json!({"jsonrpc":"2.0","method":"textDocument/publishDiagnostics","params":{"uri":uri,"version":document["version"],"diagnostics":diagnostics}}),
                    )?;
                }
                if self.should_publish_raw_diagnostics {
                    write_payload(
                        output,
                        &json!({"jsonrpc":"2.0","method":"textDocument/publishDiagnostics","params":{
                            "uri":"file:///synthetic/native-unbound(a),.rs", "diagnostics":[{
                                "range":{"start":{"line":0,"character":0},"end":{"line":0,"character":1}},
                                "message":"synthetic unbound diagnostic", "code":42, "source":"synthetic raw",
                                "data":{"fix":"synthetic retained data"}
                            }]
                        }}),
                    )?;
                }
                if self.should_run_save_actions {
                    let published_uri = if self.should_publish_raw_diagnostics {
                        uri.replace("%28", "(")
                            .replace("%29", ")")
                            .replace("%2C", ",")
                    } else {
                        uri.to_owned()
                    };
                    write_payload(
                        output,
                        &json!({"jsonrpc":"2.0","method":"textDocument/publishDiagnostics","params":{
                            "uri":published_uri,"version":document["version"],"diagnostics":[{"range":{"start":{"line":0,"character":0},"end":{"line":0,"character":1}},"message":"synthetic diagnostic","severity":1}]
                        }}),
                    )?;
                }
            }
            "textDocument/didChange" => {
                let current = self
                    .documents
                    .get_mut(uri)
                    .ok_or_else(|| invalid("didChange requires an open mirror"))?;
                let version = document
                    .get("version")
                    .and_then(Value::as_i64)
                    .ok_or_else(|| invalid("change requires version"))?;
                let old_version = current["version"]
                    .as_i64()
                    .ok_or_else(|| invalid("mirror requires version"))?;
                let changes = params
                    .get("contentChanges")
                    .and_then(Value::as_array)
                    .ok_or_else(|| invalid("change requires contentChanges"))?;
                if id.is_some()
                    || version <= old_version
                    || changes.len() != 1
                    || changes[0].get("range").is_some()
                {
                    return Err(invalid("fixture requires increasing-version full sync"));
                }
                let text = changes[0]
                    .get("text")
                    .and_then(Value::as_str)
                    .ok_or_else(|| invalid("full change requires text"))?;
                current["version"] = json!(version);
                current["text"] = json!(text);
                if self.diagnostic_feed == Some("text") {
                    write_payload(
                        output,
                        &json!({"jsonrpc":"2.0","method":PUBLISH_DIAGNOSTICS,"params":diagnostic_feed(uri, version, text)}),
                    )?;
                }
                if self.highlights == Some("dynamic") && text.starts_with("enable ") {
                    write_payload(
                        output,
                        &json!({"jsonrpc":"2.0","id":"highlights-unregister","method":"client/unregisterCapability","params":{"unregisterations":[{"id":"dynamic-highlights-revision","method":"textDocument/completion"}]}}),
                    )?;
                }
                if self.should_publish_inactive_diagnostics {
                    write_document_diagnostic(
                        output,
                        uri,
                        &current["version"],
                        "synthetic updated diagnostic",
                    )?;
                }
            }
            "textDocument/didClose" => {
                if id.is_some() {
                    return Err(invalid("didClose requires one open mirror"));
                }
                let closed = self
                    .documents
                    .remove(uri)
                    .ok_or_else(|| invalid("didClose requires one open mirror"))?;
                if self.should_publish_inactive_diagnostics {
                    write_document_diagnostic(
                        output,
                        uri,
                        &closed["version"],
                        "synthetic inactive diagnostic",
                    )?;
                }
            }
            "textDocument/didSave" => {
                let current = self
                    .documents
                    .get(uri)
                    .ok_or_else(|| invalid("save requires an open mirror"))?;
                if id.is_some() || !self.should_track_saves || params["text"] != current["text"] {
                    return Err(invalid("save requires the latest mirror text"));
                }
                if self.should_publish_inactive_diagnostics {
                    write_document_diagnostic(
                        output,
                        uri,
                        &current["version"],
                        "synthetic stale diagnostic",
                    )?;
                }
            }
            "textDocument/formatting" => {
                if !self.should_format_documents {
                    return Err(invalid("formatter fixture is disabled"));
                }
                let current = self
                    .documents
                    .get(uri)
                    .ok_or_else(|| invalid("format requires an open mirror"))?;
                let text = current["text"]
                    .as_str()
                    .ok_or_else(|| invalid("format requires mirror text"))?;
                if self.should_wait_formatting {
                    let id = id
                        .and_then(Value::as_u64)
                        .ok_or_else(|| invalid("held format requires ID"))?;
                    self.held_formatting
                        .insert(id, json!({"id":id,"uri":uri,"version":current["version"]}));
                    write_document_diagnostic(
                        output,
                        uri,
                        &current["version"],
                        "synthetic format held",
                    )?;
                    return Ok(None);
                }
                let mut lines = text.split('\n').collect::<Vec<_>>();
                let line = lines.len() - 1;
                let character = lines
                    .pop()
                    .unwrap_or_default()
                    .trim_end_matches('\r')
                    .encode_utf16()
                    .count();
                let formatted = if self.should_echo_format_options {
                    let tab_size = params["options"]["tabSize"]
                        .as_u64()
                        .ok_or_else(|| invalid("format requires tabSize"))?;
                    let insert_spaces = params["options"]["insertSpaces"]
                        .as_bool()
                        .ok_or_else(|| invalid("format requires insertSpaces"))?;
                    format!("formatted:{tab_size}:{insert_spaces}:{text}")
                } else {
                    format!("formatted:{text}")
                };
                write_response(
                    output,
                    id.ok_or_else(|| invalid("format requires ID"))?,
                    json!([{
                        "range":{"start":{"line":0,"character":0},"end":{"line":line,"character":character}},
                        "newText":formatted
                    }]),
                )?;
            }
            "textDocument/prepareRename" | "textDocument/rename" => {
                let mode = self
                    .rename
                    .ok_or_else(|| invalid("rename fixture is disabled"))?;
                let uri = params["textDocument"]["uri"]
                    .as_str()
                    .ok_or_else(|| invalid("rename requires URI"))?;
                let current = self
                    .documents
                    .get(uri)
                    .ok_or_else(|| invalid("rename requires mirror"))?;
                let text = current["text"]
                    .as_str()
                    .ok_or_else(|| invalid("rename requires text"))?;
                let byte = position_byte(text, &params["position"])?;
                let word = "method";
                let start = text
                    .find(word)
                    .ok_or_else(|| invalid("rename requires fixture symbol"))?;
                if !(start..=start + word.len()).contains(&byte) {
                    return Err(invalid("rename requires current UTF-16 symbol position"));
                }
                let id = id.ok_or_else(|| invalid("rename requires ID"))?;
                if mode == "wait" || (mode == "wait-edits" && method == "textDocument/rename") {
                    self.held_rename.insert(
                        id.as_u64()
                            .ok_or_else(|| invalid("held rename requires numeric ID"))?,
                        json!({"id":id,"uri":uri,"version":current["version"],"method":method}),
                    );
                    write_document_diagnostic(
                        output,
                        uri,
                        &current["version"],
                        "synthetic rename held",
                    )?;
                    return Ok(None);
                }
                if mode == "error" || (mode == "edit-error" && method == "textDocument/rename") {
                    write_payload(
                        output,
                        &json!({"jsonrpc":"2.0","id":id,"error":{"code":RENAME_ERROR_CODE,"message":"synthetic rename error"}}),
                    )?;
                    return Ok(None);
                }
                let range =
                    json!({"start":{"line":1,"character":4},"end":{"line":1,"character":10}});
                let result = if method == "textDocument/prepareRename" {
                    match mode {
                        "null" => Value::Null,
                        "range" => range,
                        "default" => json!({"defaultBehavior":true}),
                        "bad" => {
                            json!({"range":{"start":{"line":1,"character":3},"end":{"line":1,"character":10}},"placeholder":word})
                        }
                        _ => json!({"range":range,"placeholder":word}),
                    }
                } else if mode == "empty" {
                    Value::Null
                } else {
                    let name = params["newName"]
                        .as_str()
                        .filter(|name| !name.trim().is_empty())
                        .ok_or_else(|| invalid("rename requires new name"))?;
                    let source = json!({"textDocument":{"uri":uri,"version":current["version"]},"edits":[{"range":range,"newText":name}]});
                    if mode == "workspace" {
                        let (directory, _) = uri
                            .rsplit_once('/')
                            .ok_or_else(|| invalid("rename fixture requires a file URI"))?;
                        let closed = format!("{directory}/rename-closed.rs");
                        let created = format!("{directory}/rename-created.rs");
                        let moved = format!("{directory}/rename-moved.rs");
                        json!({"documentChanges":[
                            source,
                            {"textDocument":{"uri":closed,"version":null},"edits":[{"range":{"start":{"line":0,"character":0},"end":{"line":0,"character":6}},"newText":name}]},
                            {"kind":"create","uri":created},
                            {"textDocument":{"uri":created,"version":null},"edits":[{"range":{"start":{"line":0,"character":0},"end":{"line":0,"character":0}},"newText":name}]},
                            {"kind":"rename","oldUri":created,"newUri":moved}
                        ]})
                    } else if mode == "file" {
                        let (directory, _) = uri
                            .rsplit_once('/')
                            .ok_or_else(|| invalid("rename fixture requires a file URI"))?;
                        let mut changes = vec![
                            source,
                            json!({"textDocument":{"uri":format!("{directory}/peek.rs"),"version":null},"edits":[{"range":range,"newText":name}]}),
                        ];
                        if self
                            .resource_operations
                            .iter()
                            .any(|operation| operation == "rename")
                        {
                            changes.push(json!({"kind":"rename","oldUri":uri,"newUri":format!("{directory}/{name}.rs")}));
                        }
                        json!({"documentChanges":changes})
                    } else if matches!(mode, "package" | "outside") {
                        let mut changes = vec![source];
                        changes.extend(package_edits(
                            uri,
                            mode,
                            &json!({"range":range,"newText":name}),
                        )?);
                        json!({"documentChanges":changes})
                    } else {
                        json!({"documentChanges":[source]})
                    }
                };
                write_response(output, id, result)?;
            }
            "textDocument/onTypeFormatting" => {
                if !self.should_format_on_type {
                    return Err(invalid("on type formatter fixture is disabled"));
                }
                let current = self
                    .documents
                    .get(uri)
                    .ok_or_else(|| invalid("on type format requires mirror"))?;
                let text = current["text"]
                    .as_str()
                    .ok_or_else(|| invalid("on type format requires text"))?;
                let position_byte = position_byte(text, &params["position"])?;
                let character = params["ch"]
                    .as_str()
                    .filter(|character| [";", "\n"].contains(character))
                    .ok_or_else(|| invalid("on type format requires trigger"))?;
                if !text[..position_byte].ends_with(character) {
                    return Err(invalid("on type format requires latest trigger position"));
                }
                let size = params["options"]["tabSize"]
                    .as_u64()
                    .ok_or_else(|| invalid("on type format requires tabSize"))?;
                let spaces = params["options"]["insertSpaces"]
                    .as_bool()
                    .ok_or_else(|| invalid("on type format requires insertSpaces"))?;
                let position = &params["position"];
                write_response(
                    output,
                    id.ok_or_else(|| invalid("on type format requires ID"))?,
                    json!([{"range":{"start":position,"end":position},"newText":format!("type:{size}:{spaces}:{character}")}]),
                )?;
            }
            "textDocument/rangeFormatting" => {
                if !self.should_format_ranges {
                    return Err(invalid("range formatter fixture is disabled"));
                }
                let current = self
                    .documents
                    .get(uri)
                    .ok_or_else(|| invalid("range format requires an open mirror"))?;
                let text = current["text"]
                    .as_str()
                    .ok_or_else(|| invalid("range format requires text"))?;
                let mut range = params["range"].clone();
                if self.should_expand_format_ranges {
                    let lines = text.split('\n').collect::<Vec<_>>();
                    let line = lines.len() - 1;
                    let character = lines
                        .last()
                        .unwrap()
                        .trim_end_matches('\r')
                        .encode_utf16()
                        .count();
                    range = json!({"start":{"line":0,"character":0},"end":{"line":line,"character":character}});
                }
                let start = position_byte(text, &range["start"])?;
                let end = position_byte(text, &range["end"])?;
                let selected = text
                    .get(start..end)
                    .ok_or_else(|| invalid("range format requires an ordered range"))?;
                let size = params["options"]["tabSize"]
                    .as_u64()
                    .ok_or_else(|| invalid("range format requires tabSize"))?;
                let spaces = params["options"]["insertSpaces"]
                    .as_bool()
                    .ok_or_else(|| invalid("range format requires insertSpaces"))?;
                write_response(
                    output,
                    id.ok_or_else(|| invalid("range format requires ID"))?,
                    json!([{"range":range,"newText":format!("range:{size}:{spaces}:{selected}") }]),
                )?;
            }
            "textDocument/codeAction" if self.code_actions.is_some() => {
                let id = id.ok_or_else(|| invalid("code actions require ID"))?;
                let current = self
                    .documents
                    .get(uri)
                    .ok_or_else(|| invalid("code actions require an open mirror"))?;
                if !matches!(params["context"]["triggerKind"].as_u64(), Some(1 | 2))
                    || params["context"]["diagnostics"].as_array().is_none()
                {
                    return Err(invalid(
                        "code actions require typed trigger and diagnostics",
                    ));
                }
                match self.code_actions {
                    Some(mode @ ("references-other" | "ra-references-other" | "goto-other")) => {
                        let origin_uri = uri.replace("/current.rs", "/peek.rs");
                        let range = json!({"start":{"line":1,"character":4},"end":{"line":1,"character":10}});
                        let command = if mode == "goto-other" {
                            json!({"title":"goto","command":"rust-analyzer.gotoLocation","arguments":[{"targetUri":origin_uri,"targetRange":{"start":{"line":1,"character":0},"end":{"line":1,"character":10}},"targetSelectionRange":range}]})
                        } else {
                            let name = if mode == "ra-references-other" {
                                "rust-analyzer.showReferences"
                            } else {
                                "editor.action.showReferences"
                            };
                            json!({"title":"references","command":name,"arguments":[origin_uri,{"line":1,"character":4},[{"uri":uri,"range":range}]]})
                        };
                        write_response(
                            output,
                            id,
                            json!([{"title":"Client navigation","kind":"quickfix","command":command}]),
                        )?;
                    }
                    Some("disabled") => {
                        let reference_uri = uri.replace("/current.rs", "/peek.rs");
                        write_response(
                            output,
                            id,
                            json!([
                                {"title":"Unavailable fix","kind":"quickfix","isPreferred":true,"disabled":{"reason":"Unavailable here"}},
                                {"title":"Client references","kind":"quickfix","command":{"title":"references","command":"editor.action.showReferences","arguments":[uri,{"line":0,"character":0},[{"uri":reference_uri,"range":{"start":{"line":1,"character":4},"end":{"line":1,"character":10}}}]]}}
                            ]),
                        )?;
                    }
                    Some("resource") => {
                        let zero = json!({"start":{"line":0,"character":0},"end":{"line":0,"character":0}});
                        let closed = uri.replace("/current.rs", "/peek.rs");
                        let created = uri.replace("/current.rs", "/created.rs");
                        let renamed = uri.replace("/current.rs", "/generated.rs");
                        write_response(
                            output,
                            id,
                            json!([{"title":"Workspace fix","kind":"quickfix","edit":{"documentChanges":[
                            {"textDocument":{"uri":closed,"version":null},"edits":[{"range":zero,"newText":"closed:"}]},
                            {"kind":"create","uri":created},
                            {"textDocument":{"uri":created,"version":null},"edits":[{"range":zero,"newText":"created"}]},
                            {"kind":"rename","oldUri":created,"newUri":renamed},
                            {"textDocument":{"uri":uri,"version":current["version"]},"edits":[{"range":zero,"newText":"resource:"}]}
                        ]},"command":{"title":"verify","command":"synthetic.action","arguments":[uri,"resource:"]}}]),
                        )?;
                    }
                    Some(mode @ ("package" | "outside")) => {
                        let edit = json!({"range":{"start":{"line":0,"character":0},"end":{"line":0,"character":0}},"newText":"scoped:"});
                        let mut changes = vec![
                            json!({"textDocument":{"uri":uri,"version":current["version"]},"edits":[edit]}),
                        ];
                        changes.extend(package_edits(uri, mode, &edit)?);
                        write_response(
                            output,
                            id,
                            json!([{"title":"Package fix","kind":"quickfix","edit":{"documentChanges":changes}}]),
                        )?;
                    }
                    Some(mode @ ("nearby" | "late")) => {
                        let position = &params["range"]["end"];
                        let column = position["character"].as_u64();
                        if position["line"] != 1
                            || !matches!(column, Some(2 | 10))
                            || mode == "late"
                                && !std::mem::replace(&mut self.has_answered_marker_fixes, true)
                        {
                            write_response(output, id, json!([]))?;
                        } else {
                            if params["context"]["only"] != json!(["quickfix"])
                                || params["context"]["diagnostics"]
                                    .as_array()
                                    .is_none_or(Vec::is_empty)
                            {
                                return Err(invalid(
                                    "nearby query requires quickfix kind and intersecting diagnostics",
                                ));
                            }
                            let prefix = if column == Some(2) { "near:" } else { "far:" };
                            let zero = json!({"start":{"line":0,"character":0},"end":{"line":0,"character":0}});
                            write_response(
                                output,
                                id,
                                json!([{"title":prefix,"kind":"quickfix","edit":{"changes":{uri:[{"range":zero,"newText":prefix}]}},"command":{"title":"verify","command":"synthetic.action","arguments":[uri,prefix]}}]),
                            )?;
                        }
                    }
                    Some("null") => write_response(output, id, Value::Null)?,
                    Some("error") => write_payload(
                        output,
                        &json!({"jsonrpc":"2.0","id":id,"error":{"code":RENAME_ERROR_CODE,"message":"synthetic action query error"}}),
                    )?,
                    Some("bad") => write_response(output, id, json!([{"title":false}]))?,
                    Some(mode @ ("undeclared" | "rejected")) => {
                        let zero = json!({"start":{"line":0,"character":0},"end":{"line":0,"character":0}});
                        let command = if mode == "undeclared" {
                            UNDECLARED_COMMAND
                        } else {
                            REJECTED_COMMAND
                        };
                        write_response(
                            output,
                            id,
                            json!([{"title":"Imports","kind":"source.organizeImports","edit":{"changes":{uri:[{"range":zero,"newText":"imports:"}]}},"command":{"title":"","command":command,"arguments":[]}}]),
                        )?;
                    }
                    Some("wait") => {
                        self.held_code_actions.insert(
                            id.as_u64()
                                .ok_or_else(|| invalid("held action needs numeric ID"))?,
                            json!({"id":id,"uri":uri,"version":current["version"]}),
                        );
                        write_document_diagnostic(
                            output,
                            uri,
                            &current["version"],
                            "synthetic action held",
                        )?;
                    }
                    _ => {
                        let zero = json!({"start":{"line":0,"character":0},"end":{"line":0,"character":0}});
                        let reference_uri = uri.replace("/current.rs", "/peek.rs");
                        write_response(
                            output,
                            id,
                            json!([
                                {"title":"Resolved fix","kind":"quickfix.synthetic","isPreferred":true,"data":{"uri":uri,"payload":"preserved"},"diagnostics":params["context"]["diagnostics"]},
                                {"title":"Direct fix","kind":"quickfix","edit":{"changes":{uri:[{"range":zero,"newText":"direct:"}]}},"command":{"title":"verify","command":"synthetic.action","arguments":[uri,"direct:"]}},
                                {"title":"Disabled fix","kind":"quickfix","disabled":{"reason":""}},
                                {"title":"Extract","kind":"refactor.extract","edit":{"changes":{uri:[{"range":zero,"newText":"extract:"}]}}},
                                {"title":"Imports","kind":"source.organizeImports","edit":{"changes":{uri:[{"range":zero,"newText":"imports:"}]}}},
                                {"title":"Fix all","kind":"source.fixAll","edit":{"changes":{uri:[{"range":zero,"newText":"all:"}]}}},
                                {"title":"Bare command","command":"synthetic.bare","arguments":[uri]},
                            {"title":"Client references","kind":"quickfix","command":{"title":"references","command":"editor.action.showReferences","arguments":[uri,{"line":0,"character":0},[{"uri":reference_uri,"range":{"start":{"line":1,"character":4},"end":{"line":1,"character":10}}}]]}}
                            ]),
                        )?;
                    }
                }
            }
            "textDocument/codeAction" if self.should_run_save_actions => {
                let current = self
                    .documents
                    .get(uri)
                    .ok_or_else(|| invalid("code actions require mirror"))?;
                if params["context"]["triggerKind"] != 2
                    || params["context"]["diagnostics"]
                        .as_array()
                        .is_none_or(|diagnostics| diagnostics.len() != 1)
                {
                    return Err(invalid(
                        "save actions require automatic trigger and server diagnostics",
                    ));
                }
                let actions = match params["context"]["only"][0].as_str() {
                    Some("source.fixAll") => json!([
                        {"title":"wrong kind","kind":"quickfix","edit":{"changes":{uri:[{"range":{"start":{"line":0,"character":0},"end":{"line":0,"character":0}},"newText":"wrong:"}]}}},
                        {"title":"resolve fix","kind":"source.fixAll.synthetic","data":{"uri":uri}},
                        {"title":"server push","command":"synthetic.push","arguments":[uri]}
                    ]),
                    Some("source.organizeImports")
                        if current["text"]
                            .as_str()
                            .is_some_and(|text| text.starts_with("command:fixed:")) =>
                    {
                        json!([{
                            "title":"organize", "kind":"source.organizeImports", "edit":{"changes":{uri:[{
                                "range":{"start":{"line":0,"character":0},"end":{"line":0,"character":0}},"newText":"imports:"
                            }]}}
                        }])
                    }
                    _ => {
                        return Err(invalid(
                            "organize imports must follow fix and completed command",
                        ));
                    }
                };
                write_response(
                    output,
                    id.ok_or_else(|| invalid("code actions require ID"))?,
                    actions,
                )?;
            }
            "textDocument/hover" | "textDocument/definition" => {
                let current = self
                    .documents
                    .get(uri)
                    .ok_or_else(|| invalid("hover requires an open mirror"))?;
                let id = id.ok_or_else(|| invalid("hover requires ID"))?;
                if method == "textDocument/definition" {
                    if !self.should_send_client_progress {
                        return Err(invalid("definition progress fixture not enabled"));
                    }
                    write_payload(
                        output,
                        &json!({"jsonrpc":"2.0","method":"$/progress","params":{"token":params["workDoneToken"],"value":{"kind":"begin","title":"합성 정의"}}}),
                    )?;
                    write_payload(
                        output,
                        &json!({"jsonrpc":"2.0","method":"$/progress","params":{"token":params["partialResultToken"],"value":{"kind":"begin","title":false}}}),
                    )?;
                    if params["syntheticHold"] == true {
                        let request_id = id
                            .as_u64()
                            .ok_or_else(|| invalid("held request requires numeric ID"))?;
                        if self
                            .held_progress
                            .insert(request_id, params.clone())
                            .is_some()
                        {
                            return Err(invalid("held request ID must be unique"));
                        }
                        return Ok(None);
                    }
                    for value in [
                        json!({"kind":"report","percentage":100}),
                        json!({"kind":"end"}),
                    ] {
                        write_payload(
                            output,
                            &json!({"jsonrpc":"2.0","method":"$/progress","params":{"token":params["workDoneToken"],"value":value}}),
                        )?;
                    }
                    write_response(output, id, Value::Null)?;
                    write_payload(
                        output,
                        &json!({"jsonrpc":"2.0","method":"$/progress","params":{"token":params["workDoneToken"],"value":{"kind":"begin","title":false}}}),
                    )?;
                    return Ok(None);
                }
                if self.should_ignore_hover {
                    return Ok(None);
                }
                if self.should_crash_on_hover {
                    io::stderr().write_all(b"synthetic crash\n")?;
                    return Ok(Some(ExitCode::from(CRASH_EXIT_CODE)));
                }
                if self.should_malformed_hover_once {
                    self.should_malformed_hover_once = false;
                    write_response(output, id, json!({"contents":false}))?;
                    return Ok(None);
                }
                let mut result = json!({
                    "contents":{"kind":"plaintext","value":current["text"]},
                    "experimental":{"version":current["version"],"initializeCount":self.initialize_count,"methods":self.methods}
                });
                if self.should_track_workspace_roots {
                    result["experimental"]["workspaceFolders"] = json!(self.workspace_folders);
                    result["experimental"]["workspaceReply"] = json!(self.workspace_reply);
                }
                write_response(output, id, result)?;
            }
            _ => return Err(invalid("unsupported synthetic fixture method")),
        }
        Ok(None)
    }
}

fn main() -> io::Result<ExitCode> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    if args.len() > 1 {
        return Err(invalid("unsupported synthetic server argument"));
    }
    let mut input = io::stdin().lock();
    let mut output = ClientOutput {
        stream: io::stdout().lock(),
        accepts_diagnostics: false,
    };
    let mut server = MockServer::default();
    match args.first().map(String::as_str) {
        None => {}
        Some(
            mode @ ("--native-rename"
            | "--native-rename-range"
            | "--native-rename-no-prepare"
            | "--native-rename-null"
            | "--native-rename-empty"
            | "--native-rename-bad"
            | "--native-rename-error"
            | "--native-rename-edit-error"
            | "--native-rename-workspace"
            | "--native-rename-file"
            | "--native-rename-package"
            | "--native-rename-outside"
            | "--native-rename-default"
            | "--native-rename-wait"
            | "--native-rename-wait-edits"
            | "--native-rename-unsupported"),
        ) => {
            server.rename = Some(match mode {
                "--native-rename-range" => "range",
                "--native-rename-no-prepare" => "no-prepare",
                "--native-rename-null" => "null",
                "--native-rename-empty" => "empty",
                "--native-rename-bad" => "bad",
                "--native-rename-error" => "error",
                "--native-rename-edit-error" => "edit-error",
                "--native-rename-workspace" => "workspace",
                "--native-rename-file" => "file",
                "--native-rename-package" => "package",
                "--native-rename-outside" => "outside",
                "--native-rename-default" => "default",
                "--native-rename-wait" => "wait",
                "--native-rename-wait-edits" => "wait-edits",
                "--native-rename-unsupported" => "unsupported",
                _ => "normal",
            });
        }
        Some("--native-code-actions") => server.code_actions = Some("normal"),
        Some("--native-code-actions-null") => server.code_actions = Some("null"),
        Some("--native-code-actions-error") => server.code_actions = Some("error"),
        Some("--native-code-actions-bad") => server.code_actions = Some("bad"),
        Some("--native-code-actions-wait") => server.code_actions = Some("wait"),
        Some("--native-code-actions-unsupported") => server.code_actions = Some("unsupported"),
        Some("--native-code-actions-resolve-error") => server.code_actions = Some("resolve-error"),
        Some("--native-code-actions-resource") => server.code_actions = Some("resource"),
        Some("--native-code-actions-package") => server.code_actions = Some("package"),
        Some("--native-code-actions-outside") => server.code_actions = Some("outside"),
        Some("--native-code-actions-nearby") => server.code_actions = Some("nearby"),
        Some("--native-code-actions-late") => server.code_actions = Some("late"),
        Some("--native-code-actions-undeclared") => server.code_actions = Some("undeclared"),
        Some("--native-code-actions-rejected") => server.code_actions = Some("rejected"),
        Some("--native-code-actions-disabled") => server.code_actions = Some("disabled"),
        Some("--native-code-actions-references-other") => {
            server.code_actions = Some("references-other")
        }
        Some("--native-code-actions-ra-references-other") => {
            server.code_actions = Some("ra-references-other")
        }
        Some("--native-code-actions-goto-other") => server.code_actions = Some("goto-other"),
        Some("--crash-on-hover") => server.should_crash_on_hover = true,
        Some("--ignore-exit") => server.should_ignore_exit = true,
        Some("--ignore-hover") => server.should_ignore_hover = true,
        Some("--malformed-hover") => server.should_malformed_hover_once = true,
        Some("--ignore-initialize") => server.should_ignore_initialize = true,
        Some(
            mode @ ("--native-completion"
            | "--native-completion-array"
            | "--native-completion-contexts"
            | "--native-completion-empty"
            | "--native-completion-null"
            | "--native-completion-error"
            | "--native-completion-bad"
            | "--native-completion-wait"
            | "--native-completion-unsupported"),
        ) => {
            server.should_track_saves = true;
            server.completion = Some(match mode {
                "--native-completion-array" => "array",
                "--native-completion-contexts" => "contexts",
                "--native-completion-empty" => "empty",
                "--native-completion-null" => "null",
                "--native-completion-error" => "error",
                "--native-completion-bad" => "bad",
                "--native-completion-wait" => "wait",
                "--native-completion-unsupported" => "unsupported",
                _ => "normal",
            });
        }
        Some("--client-requests") => server.should_send_client_requests = true,
        Some("--client-progress") => server.should_send_client_progress = true,
        Some("--save-lifecycle") => server.should_track_saves = true,
        Some(
            mode @ ("--native-highlights"
            | "--native-highlights-alternate"
            | "--native-highlights-empty"
            | "--native-highlights-null"
            | "--native-highlights-error"
            | "--native-highlights-bad"
            | "--native-highlights-wait"
            | "--native-highlights-unsupported"
            | "--native-highlights-crash"
            | "--native-highlights-dynamic"),
        ) => {
            server.should_track_saves = true;
            server.highlights = Some(match mode {
                "--native-highlights-alternate" => "alternate",
                "--native-highlights-empty" => "empty",
                "--native-highlights-null" => "null",
                "--native-highlights-error" => "error",
                "--native-highlights-bad" => "bad",
                "--native-highlights-wait" => "wait",
                "--native-highlights-unsupported" => "unsupported",
                "--native-highlights-crash" => "crash",
                "--native-highlights-dynamic" => "dynamic",
                _ => "normal",
            });
        }
        Some(
            mode @ ("--native-inlay-hints"
            | "--native-inlay-hints-alternate"
            | "--native-inlay-hints-empty"
            | "--native-inlay-hints-null"
            | "--native-inlay-hints-error"
            | "--native-inlay-hints-bad"
            | "--native-inlay-hints-wait"
            | "--native-inlay-hints-loading"
            | "--native-inlay-hints-refresh"
            | "--native-inlay-hints-outdated"
            | "--native-inlay-hints-unsupported"),
        ) => {
            server.should_track_saves = true;
            server.inlay_hints = Some(match mode {
                "--native-inlay-hints-alternate" => "alternate",
                "--native-inlay-hints-empty" => "empty",
                "--native-inlay-hints-null" => "null",
                "--native-inlay-hints-error" => "error",
                "--native-inlay-hints-bad" => "bad",
                "--native-inlay-hints-wait" => "wait",
                "--native-inlay-hints-loading" => "loading",
                "--native-inlay-hints-refresh" => "refresh",
                "--native-inlay-hints-outdated" => "outdated",
                "--native-inlay-hints-unsupported" => "unsupported",
                _ => "normal",
            });
            if mode == "--native-inlay-hints" {
                server.locations = Some("normal");
                server.completion = Some("normal");
            }
        }
        Some(
            mode @ ("--native-code-lenses"
            | "--native-code-lenses-empty"
            | "--native-code-lenses-null"
            | "--native-code-lenses-error"
            | "--native-code-lenses-bad"
            | "--native-code-lenses-unsupported"
            | "--native-code-lenses-wait"
            | "--native-code-lenses-resolve-error"
            | "--native-code-lenses-resolve-wait"
            | "--native-code-lenses-refresh"
            | "--native-code-lenses-rust-analyzer"),
        ) => {
            server.should_track_saves = true;
            server.locations = Some("normal");
            server.code_lenses = Some(match mode {
                "--native-code-lenses-empty" => "empty",
                "--native-code-lenses-null" => "null",
                "--native-code-lenses-error" => "error",
                "--native-code-lenses-bad" => "bad",
                "--native-code-lenses-unsupported" => "unsupported",
                "--native-code-lenses-wait" => "wait",
                "--native-code-lenses-resolve-error" => "resolve-error",
                "--native-code-lenses-resolve-wait" => "resolve-wait",
                "--native-code-lenses-refresh" => "refresh",
                "--native-code-lenses-rust-analyzer" => "rust-analyzer",
                _ => "normal",
            });
        }
        Some(
            mode @ ("--native-semantic-tokens"
            | "--native-semantic-tokens-null"
            | "--native-semantic-tokens-error"
            | "--native-semantic-tokens-refresh"
            | "--native-semantic-tokens-unsupported"
            | "--native-semantic-tokens-full-only"
            | "--native-semantic-tokens-cross-file"),
        ) => {
            server.locations = Some(if mode == "--native-semantic-tokens-cross-file" {
                "cross-file"
            } else {
                "normal"
            });
            server.semantic_tokens = Some(match mode {
                "--native-semantic-tokens-null" => "null",
                "--native-semantic-tokens-error" => "error",
                "--native-semantic-tokens-refresh" => "refresh",
                "--native-semantic-tokens-unsupported" => "unsupported",
                "--native-semantic-tokens-full-only" => "full-only",
                _ => "normal",
            });
        }
        Some(
            mode @ ("--native-selection-ranges"
            | "--native-selection-ranges-empty"
            | "--native-selection-ranges-null"
            | "--native-selection-ranges-partial-null"
            | "--native-selection-ranges-error"
            | "--native-selection-ranges-bad"
            | "--native-selection-ranges-bad-length"
            | "--native-selection-ranges-unsupported"
            | "--native-selection-ranges-wait"),
        ) => {
            server.should_track_saves = true;
            server.locations = Some("normal");
            server.selection_ranges = Some(match mode {
                "--native-selection-ranges-empty" => "empty",
                "--native-selection-ranges-null" => "null",
                "--native-selection-ranges-partial-null" => "partial-null",
                "--native-selection-ranges-error" => "error",
                "--native-selection-ranges-bad" => "bad",
                "--native-selection-ranges-bad-length" => "bad-length",
                "--native-selection-ranges-unsupported" => "unsupported",
                "--native-selection-ranges-wait" => "wait",
                _ => "normal",
            });
        }
        Some("--native-document") => {
            server.should_track_saves = true;
            server.should_format_documents = true;
        }
        Some("--native-format-options") => {
            server.should_track_saves = true;
            server.should_format_documents = true;
            server.should_echo_format_options = true;
            server.should_format_ranges = true;
            server.should_format_on_type = true;
        }
        Some(
            mode @ ("--native-format-range-only"
            | "--native-format-range-overlap"
            | "--native-format-wait"),
        ) => {
            server.should_track_saves = true;
            server.should_echo_format_options = true;
            server.should_format_documents = mode == "--native-format-wait";
            server.should_format_ranges = mode != "--native-format-wait";
            server.should_expand_format_ranges = mode == "--native-format-range-overlap";
            server.should_wait_formatting = mode == "--native-format-wait";
        }
        Some("--native-actions") => {
            server.should_track_saves = true;
            server.should_format_documents = true;
            server.should_run_save_actions = true;
        }
        Some(
            mode @ ("--native-documentation"
            | "--native-documentation-peek"
            | "--native-documentation-peek-highlights"
            | "--native-documentation-empty"
            | "--native-documentation-null"
            | "--native-documentation-error"
            | "--native-documentation-bad"
            | "--native-documentation-wait"
            | "--native-documentation-crash"
            | "--native-documentation-alternate"
            | "--native-documentation-unsupported"),
        ) => {
            server.should_track_saves = true;
            if matches!(
                mode,
                "--native-documentation-peek" | "--native-documentation-peek-highlights"
            ) {
                server.locations = Some("normal");
            }
            if mode == "--native-documentation-peek-highlights" {
                server.highlights = Some("normal");
            }
            server.documentation = Some(match mode {
                "--native-documentation-empty" => "empty",
                "--native-documentation-null" => "null",
                "--native-documentation-error" => "error",
                "--native-documentation-bad" => "bad",
                "--native-documentation-wait" => "wait",
                "--native-documentation-crash" => "crash",
                "--native-documentation-alternate" => "alternate",
                "--native-documentation-unsupported" => "unsupported",
                _ => "normal",
            });
        }
        Some(
            mode @ ("--native-locations"
            | "--native-locations-cross-file"
            | "--native-locations-cross-file-emmet"
            | "--native-locations-cross-file-json"
            | "--native-locations-sticky"
            | "--native-locations-detached"
            | "--native-locations-empty"
            | "--native-locations-null"
            | "--native-locations-error"
            | "--native-locations-bad"
            | "--native-locations-wait"
            | "--native-locations-crash"
            | "--native-locations-alternate"),
        ) => {
            server.should_track_saves = true;
            server.locations = Some(match mode {
                "--native-locations-cross-file" => "cross-file",
                "--native-locations-cross-file-emmet" => "cross-file-emmet",
                "--native-locations-cross-file-json" => "cross-file-json",
                "--native-locations-sticky" => "sticky",
                "--native-locations-detached" => "detached",
                "--native-locations-empty" => "empty",
                "--native-locations-null" => "null",
                "--native-locations-error" => "error",
                "--native-locations-bad" => "bad",
                "--native-locations-wait" => "wait",
                "--native-locations-crash" => "crash",
                "--native-locations-alternate" => "alternate",
                _ => "ranges",
            });
        }
        Some(
            mode @ ("--native-folding"
            | "--native-folding-empty"
            | "--native-folding-null"
            | "--native-folding-error"
            | "--native-folding-wait"
            | "--native-folding-crash"),
        ) => {
            server.should_track_saves = true;
            server.should_format_documents = true;
            server.folding = Some(match mode {
                "--native-folding-empty" => "empty",
                "--native-folding-null" => "null",
                "--native-folding-error" => "error",
                "--native-folding-wait" => "wait",
                "--native-folding-crash" => "crash",
                _ => "ranges",
            });
        }
        Some(
            mode @ ("--native-symbols"
            | "--native-symbols-flat"
            | "--native-symbols-wait"
            | "--native-symbols-bad"),
        ) => {
            server.should_track_saves = true;
            server.should_format_documents = true;
            server.document_symbols = Some(match mode {
                "--native-symbols-flat" => "--native-symbols-flat",
                "--native-symbols-wait" => "--native-symbols-wait",
                "--native-symbols-bad" => "--native-symbols-bad",
                _ => "--native-symbols",
            });
        }
        Some(
            mode @ ("--native-workspace-symbols"
            | "--native-workspace-symbols-folding"
            | "--native-workspace-symbols-folding-highlights"
            | "--native-workspace-symbols-nested"
            | "--native-workspace-symbols-wait"
            | "--native-workspace-symbols-crash"
            | "--native-workspace-symbols-error"),
        ) => {
            if matches!(
                mode,
                "--native-workspace-symbols-folding"
                    | "--native-workspace-symbols-folding-highlights"
            ) {
                server.folding = Some("ranges");
            }
            if mode == "--native-workspace-symbols-folding-highlights" {
                server.highlights = Some("normal");
            }
            server.workspace_symbols = Some(match mode {
                "--native-workspace-symbols-nested" => "--native-workspace-symbols-nested",
                "--native-workspace-symbols-wait" => "--native-workspace-symbols-wait",
                "--native-workspace-symbols-crash" => "--native-workspace-symbols-crash",
                "--native-workspace-symbols-error" => "--native-workspace-symbols-error",
                _ => "--native-workspace-symbols",
            });
        }
        Some(
            mode @ ("--native-raw-diagnostics"
            | "--native-idle-diagnostics"
            | "--native-workspace-roots"
            | "--native-reinitialize"
            | "--native-reinitialize-exhausted"),
        ) => {
            server.should_track_saves = true;
            server.should_format_documents = true;
            server.should_run_save_actions = true;
            server.should_publish_raw_diagnostics = true;
            server.should_publish_inactive_diagnostics = mode == "--native-idle-diagnostics";
            server.should_track_workspace_roots = mode == "--native-workspace-roots";
            if mode == "--native-reinitialize" {
                server.initialize_failures = INITIALIZE_TRANSIENT_FAILURES;
            }
            if mode == "--native-reinitialize-exhausted" {
                server.initialize_failures = INITIALIZE_EXHAUSTED_FAILURES;
            }
        }
        Some("--native-diagnostics") => {
            server.should_track_saves = true;
            server.diagnostic_feed = Some("text");
        }
        Some("--native-diagnostics-burst") => {
            server.should_track_saves = true;
            server.diagnostic_feed = Some("burst");
        }
        Some("--native-server-requests") => {
            server.should_track_saves = true;
            server.has_request_probe = true;
        }
        Some("--dynamic-registration") => server.has_dynamic_registration = true,
        Some("--oversized-output") => {
            write!(
                output.stream,
                "Content-Length: {OVERSIZED_BODY_LENGTH}\r\n\r\n"
            )?;
            output.stream.flush()?;
            loop {
                std::thread::park();
            }
        }
        Some("--notification-burst") => {
            for _ in 0..NOTIFICATION_BURST_COUNT {
                write_payload(
                    &mut output,
                    &json!({"jsonrpc":"2.0","method":"synthetic/notice"}),
                )?;
            }
            loop {
                std::thread::park();
            }
        }
        Some("--truncated-output") => {
            output.stream.write_all(b"Content-Length: 10\r\n\r\n{")?;
            output.stream.flush()?;
            return Ok(ExitCode::SUCCESS);
        }
        Some(_) => return Err(invalid("unsupported synthetic server argument")),
    }
    while let Some(message) = read_message(&mut input)? {
        if let Some(exit) = server.handle(message, &mut output)? {
            return Ok(exit);
        }
    }
    Err(invalid("unexpected stdin EOF before exit"))
}

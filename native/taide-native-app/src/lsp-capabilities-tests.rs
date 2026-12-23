use std::collections::BTreeMap;

use super::*;

const ORIGINAL: &str = include_str!("../tests/fixtures/lsp-client-capabilities.json");
const ROOT: &str = "/synthetic";
const NATIVE_ONLY: [(&str, &str); 6] = [
    (
        "/workspace/inlayHint/refreshSupport",
        "native asks for the hints again when the server says they changed, so hints show without scrolling once the project is loaded",
    ),
    (
        "/workspace/symbol/dynamicRegistration",
        "native states that workspace symbols are never registered at runtime",
    ),
    (
        "/textDocument/completion/dynamicRegistration",
        "native routes completion through the capability registry",
    ),
    (
        "/textDocument/rename/dynamicRegistration",
        "native routes rename through the capability registry",
    ),
    (
        "/textDocument/foldingRange/dynamicRegistration",
        "native states that folding is never registered at runtime",
    ),
    (
        "/textDocument/selectionRange/dynamicRegistration",
        "native asks servers for selection ranges and names the capability",
    ),
];

fn sent_capabilities() -> Vec<(String, Value)> {
    taide_lsp::manifest::servers()
        .into_iter()
        .map(|spec| {
            let name = spec.name.clone();
            let plan = Plan {
                key: SessionKey {
                    project: ProjectId::new(),
                    server: spec.id.clone(),
                    root: ROOT.into(),
                },
                spec,
                config: LspProcConfig {
                    command: String::new(),
                    args: Vec::new(),
                    cwd: ROOT.into(),
                },
            };
            (name, initialize(&plan)["capabilities"].take())
        })
        .collect()
}

fn leaves(value: &Value, path: String, found: &mut BTreeMap<String, Value>) {
    match value.as_object().filter(|fields| !fields.is_empty()) {
        Some(fields) => {
            for (name, child) in fields {
                leaves(child, format!("{path}/{name}"), found);
            }
        }
        None => {
            found.insert(path, value.clone());
        }
    }
}

fn is_declared(native: &Value, path: &str, expected: &Value) -> bool {
    native.pointer(path).is_some_and(|declared| {
        if expected.is_object() {
            declared.is_object()
        } else {
            declared == expected
        }
    })
}

#[test]
fn 원본이_선언한_능력은_native_initialize에_같은_값으로_모두_있다() {
    let original = serde_json::from_str::<Value>(ORIGINAL).unwrap();
    let mut expected = BTreeMap::new();
    leaves(&original, String::new(), &mut expected);
    let sent = sent_capabilities();
    assert!(!sent.is_empty());
    for (server, native) in sent {
        let missing = expected
            .iter()
            .filter(|(path, value)| !is_declared(&native, path, value))
            .map(|(path, value)| format!("{path} = {value}"))
            .collect::<Vec<_>>();
        assert!(
            missing.is_empty(),
            "{server} misses original capabilities: {missing:#?}"
        );
    }
}

#[test]
fn native만_선언한_능력은_이유를_적은_목록과_같다() {
    let original = serde_json::from_str::<Value>(ORIGINAL).unwrap();
    for (server, native) in sent_capabilities() {
        let mut declared = BTreeMap::new();
        leaves(&native, String::new(), &mut declared);
        let added = declared
            .keys()
            .filter(|path| original.pointer(path).is_none())
            .map(String::as_str)
            .collect::<HashSet<_>>();
        assert_eq!(
            added,
            NATIVE_ONLY
                .iter()
                .map(|(path, _)| *path)
                .collect::<HashSet<_>>(),
            "{server}"
        );
    }
}

use std::collections::BTreeMap;

use super::*;

const ORIGINAL: &str = include_str!("../tests/fixtures/lsp-client-capabilities.json");
const NATIVE_ONLY: [(&str, &str); 5] = [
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
    let native = client_capabilities();
    let mut expected = BTreeMap::new();
    leaves(&original, String::new(), &mut expected);
    let missing = expected
        .iter()
        .filter(|(path, value)| !is_declared(&native, path, value))
        .map(|(path, value)| format!("{path} = {value}"))
        .collect::<Vec<_>>();
    assert!(
        missing.is_empty(),
        "missing original capabilities: {missing:#?}"
    );
}

#[test]
fn native만_선언한_능력은_이유를_적은_목록과_같다() {
    let original = serde_json::from_str::<Value>(ORIGINAL).unwrap();
    let mut declared = BTreeMap::new();
    leaves(&client_capabilities(), String::new(), &mut declared);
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
            .collect::<HashSet<_>>()
    );
}

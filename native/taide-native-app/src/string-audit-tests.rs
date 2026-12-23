use std::path::{Path, PathBuf};

const WIDGET_TEXT_CALLS: &[&str] = &[
    ".label(",
    ".button(",
    ".heading(",
    ".small_button(",
    ".selectable_label(",
    ".on_hover_text(",
    ".hint_text(",
    "RichText::new(",
    "Label::new(",
    "Button::new(",
];
const ORIGINAL_FIXED_TEXTS: &[&str] = &["TAIDE", "Loading...", "Read More", "Copy"];
const TEST_FILE_SUFFIXES: &[&str] = &["-tests.rs", "_tests.rs"];
const TEST_MODULE_ATTRIBUTES: &[&str] = &["#[cfg(test)]", "#[cfg(all(test"];
const MODULE_END: &str = "}";

fn production_sources(directory: &Path, files: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(directory).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            production_sources(&path, files);
            continue;
        }
        let name = path.file_name().unwrap().to_string_lossy();
        if name.ends_with(".rs")
            && !TEST_FILE_SUFFIXES
                .iter()
                .any(|suffix| name.ends_with(suffix))
        {
            files.push(path);
        }
    }
}

fn without_tests_and_comments(source: &str) -> String {
    let lines = source.lines().collect::<Vec<_>>();
    let mut kept = Vec::new();
    let mut index = 0;
    while index < lines.len() {
        let line = lines[index];
        let opens_test_module = TEST_MODULE_ATTRIBUTES
            .iter()
            .any(|attribute| line.starts_with(attribute))
            && lines
                .get(index + 1)
                .is_some_and(|next| next.starts_with("mod ") || next.starts_with("pub mod "))
            && lines[index + 1].trim_end().ends_with('{');
        if opens_test_module {
            index += 2;
            while index < lines.len() && lines[index] != MODULE_END {
                index += 1;
            }
            index += 1;
            continue;
        }
        if !line.trim_start().starts_with("//") {
            kept.push(line);
        }
        index += 1;
    }
    kept.join("\n")
}

fn hardcoded_texts(source: &str) -> Vec<String> {
    let mut found = Vec::new();
    for call in WIDGET_TEXT_CALLS {
        for (start, _) in source.match_indices(call) {
            let rest = source[start + call.len()..].trim_start();
            let Some(literal) = rest.strip_prefix('"') else {
                continue;
            };
            if !literal.starts_with(|first: char| first.is_ascii_alphabetic()) {
                continue;
            }
            let text = &literal[..literal.find('"').unwrap_or(literal.len())];
            if !ORIGINAL_FIXED_TEXTS.contains(&text) {
                found.push(text.to_owned());
            }
        }
    }
    found
}

#[test]
fn 화면_위젯_문구는_원본도_고정_영어인_문구_말고는_locale_카탈로그를_거친다() {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut files = Vec::new();
    production_sources(&manifest.join("src"), &mut files);
    production_sources(&manifest.join("../taide-native-ui/src"), &mut files);
    assert!(files.iter().any(|file| file.ends_with("shell.rs")));

    let mut violations = Vec::new();
    let mut allowed = std::collections::BTreeSet::<&&str>::new();
    for file in &files {
        let source = std::fs::read_to_string(file).unwrap();
        let production = without_tests_and_comments(&source);
        allowed.extend(
            ORIGINAL_FIXED_TEXTS
                .iter()
                .filter(|text| production.contains(&format!("\"{text}\""))),
        );
        violations.extend(
            hardcoded_texts(&production)
                .into_iter()
                .map(|text| format!("{}: {text}", file.display())),
        );
    }
    assert!(violations.is_empty(), "{violations:#?}");
    assert_eq!(allowed.len(), ORIGINAL_FIXED_TEXTS.len());
}

#[test]
fn 문자열_감사는_검사_모듈과_주석을_빼고_위젯_리터럴을_찾는다() {
    let source = [
        "fn show(ui: &mut Ui) {",
        "    ui.label(text(\"palette.title\"));",
        "    ui.button(",
        "        \"Hard coded\",",
        "    );",
        "    // ui.label(\"Comment\");",
        "    ui.heading(\"TAIDE\");",
        "}",
        "#[cfg(test)]",
        "mod tests {",
        "    fn fixture(ui: &mut Ui) {",
        "        ui.label(\"synthetic\");",
        "    }",
        "}",
        "fn after(ui: &mut Ui) {",
        "    ui.small_button(\"After tests\");",
        "}",
    ]
    .join("\n");
    assert_eq!(
        hardcoded_texts(&without_tests_and_comments(&source)),
        ["Hard coded", "After tests"]
    );
}

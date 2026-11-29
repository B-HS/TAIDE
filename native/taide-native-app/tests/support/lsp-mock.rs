use std::path::PathBuf;

const EXAMPLE: &str = "examples/native-lsp-mock";

pub(crate) fn path() -> PathBuf {
    let executable = std::env::current_exe().unwrap();
    executable
        .ancestors()
        .map(|directory| directory.join(EXAMPLE))
        .find(|candidate| candidate.is_file())
        .expect("build the native-lsp-mock example before running this test")
}

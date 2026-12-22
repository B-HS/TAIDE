use std::path::PathBuf;

use taide_agent::hook_files::{read_settings_local, settings_local_path};
use uuid::Uuid;

const INVALID_JSON: &[u8] = b"{ not json";

struct ProjectRoot(PathBuf);

impl ProjectRoot {
    fn new(name: &str) -> Self {
        Self(std::env::temp_dir().join(format!("taide-agent-hook-files-{name}-{}", Uuid::new_v4())))
    }

    fn path(&self) -> String {
        self.0.to_string_lossy().into_owned()
    }
}

impl Drop for ProjectRoot {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0).expect("직접 만든 fixture만 정리");
    }
}

#[test]
fn 비_json_파일은_읽기_실패로_원본을_보존한다() {
    let root = ProjectRoot::new("invalid-json");
    let path = settings_local_path(&root.path());
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, INVALID_JSON).unwrap();

    assert!(read_settings_local(&root.path()).is_err());
    assert_eq!(std::fs::read(&path).unwrap(), INVALID_JSON);
}

#[cfg(unix)]
mod permissions {
    use std::os::unix::fs::PermissionsExt;

    use taide_agent::hook_files::{write_settings_local, NEW_HOOKS_FILE_MODE};

    use super::*;

    const EXISTING_FILE_MODE: u32 = 0o644;
    const FILE_MODE_MASK: u32 = 0o777;

    fn written_mode(root: &ProjectRoot) -> u32 {
        write_settings_local(&root.path(), &serde_json::json!({ "hooks": {} })).unwrap();
        std::fs::metadata(settings_local_path(&root.path())).unwrap().permissions().mode() & FILE_MODE_MASK
    }

    #[test]
    fn 기존_파일의_권한을_보존해서_재작성한다() {
        let root = ProjectRoot::new("preserve-mode");
        let path = settings_local_path(&root.path());
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, b"{}").unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(EXISTING_FILE_MODE)).unwrap();

        assert_eq!(written_mode(&root), EXISTING_FILE_MODE);
    }

    #[test]
    fn 신규_파일은_0600_권한으로_생성된다() {
        assert_eq!(written_mode(&ProjectRoot::new("new-file-mode")), NEW_HOOKS_FILE_MODE);
    }
}

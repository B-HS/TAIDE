use std::path::PathBuf;

use taide_model::error::AppErrorKind;
use taide_model::paths::AppPaths;
use taide_snippet::service;

#[test]
fn 스니펫_파일_이름은_폴더_밖과_json이_아닌_것을_거절한다() {
    let paths = AppPaths::new(PathBuf::from("unused-snippet-boundary"));
    for name in ["../outside.json", "C:outside.json", "notes.txt"] {
        assert_eq!(
            service::save_snippet_file(&paths, name, "{}").unwrap_err().kind(),
            AppErrorKind::InvalidArgument
        );
        assert_eq!(
            service::delete_snippet_file(&paths, name).unwrap_err().kind(),
            AppErrorKind::InvalidArgument
        );
    }
}

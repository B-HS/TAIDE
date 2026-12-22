use std::path::PathBuf;

use taide_model::tree::TreeRowPage;
use taide_tree::service;

#[test]
fn 새_트리의_첫_페이지는_비어있다() {
    let state = service::new_tree_state(PathBuf::from("unused-tree-boundary"));
    assert_eq!(
        service::rows_page(&state, 0, None),
        TreeRowPage {
            rows: Vec::new(),
            total: 0
        }
    );
}

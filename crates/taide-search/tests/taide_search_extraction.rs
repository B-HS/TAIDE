use taide_model::search::SearchQuery;
use taide_search::service;

#[test]
fn 글롭과_기본_쿼리는_이름과_본문에서_일치를_찾는다() {
    assert!(service::glob_match("*.rs", "main.rs"));

    let query: SearchQuery = serde_json::from_str(r#"{"text":"needle"}"#).expect("기본 검색 쿼리");
    assert_eq!(service::find_matches_in_line("needle", &query), [(0, 6)]);
}

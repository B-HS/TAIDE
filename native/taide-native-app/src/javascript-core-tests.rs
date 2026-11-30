use super::*;

#[test]
fn 스크립트는_전역_범위를_공유하고_완료값을_문자열로_돌려준다() {
    let context = Context::new().unwrap();
    assert_eq!(
        context.evaluate(c"const shared = { 'k\u{d55c}': 2 }; var total = 40;"),
        Ok(String::from("undefined"))
    );
    assert_eq!(
        context.evaluate(c"JSON.stringify([total + shared['k\u{d55c}'], '\u{1f600}'])"),
        Ok(String::from("[42,\"\u{1f600}\"]"))
    );
}

#[test]
fn 던진_예외는_오류_문자열로_돌려주고_context는_계속_쓸_수_있다() {
    let context = Context::new().unwrap();
    assert_eq!(
        context.evaluate(c"throw new TypeError('synthetic failure')"),
        Err(String::from("TypeError: synthetic failure"))
    );
    assert!(
        context
            .evaluate(c"missing.value")
            .unwrap_err()
            .starts_with("ReferenceError")
    );
    assert!(context.evaluate(c"function (").is_err());
    assert_eq!(context.evaluate(c"1 + 1"), Ok(String::from("2")));
}

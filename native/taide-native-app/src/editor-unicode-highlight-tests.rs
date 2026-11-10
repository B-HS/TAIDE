use super::*;

#[test]
fn hover_문구는_원본처럼_코드포인트와_보이는_글자만_표시한다() {
    let highlighter = Highlighter::new(Options::standalone("ko-KR"));
    let cyrillic = 'а';
    assert_eq!(
        reason_message(cyrillic, highlighter.reason(cyrillic).unwrap()),
        "The character U+0430 \"а\" could be confused with the ASCII character U+0061 \"a\", which is more common in source code."
    );
    assert_eq!(
        reason_message('\u{200b}', Reason::Invisible),
        "The character U+200b is invisible."
    );
    assert_eq!(
        reason_message('é', Reason::NonBasicAscii),
        "The character U+00e9 \"é\" is not a basic ASCII character."
    );
    assert_eq!(
        reason_message(
            '\u{ff1a}',
            Reason::Ambiguous {
                confusable_with: '\u{2236}',
                not_ambiguous_in_locales: Vec::new(),
            }
        ),
        "The character U+ff1a \"\u{ff1a}\" could be confused with the character U+2236 \"\u{2236}\", which is more common in source code."
    );
}

#[test]
fn 배너_문구와_버튼은_원본_disable_명령의_짧은_이름이다() {
    assert_eq!(
        banner_text(UnicodeHighlightCommand::DisableInvisible),
        (
            "This document contains many invisible unicode characters",
            "Disable Invisible Highlight"
        )
    );
}

use ropey::Rope;
use taide_native_editor::link_computer::compute;

include!("fixtures/link-computer-oracle.rs");

fn utf16_column(rope: &Rope, line_start: usize, byte: usize) -> usize {
    rope.byte_slice(line_start..byte)
        .chars()
        .map(char::len_utf16)
        .sum()
}

#[test]
fn 원본_링크_계산과_같은_범위와_url을_돌려준다() {
    for (text, expected) in LINK_CASES {
        let rope = Rope::from_str(text);
        let actual = compute(&rope)
            .into_iter()
            .map(|link| {
                let line = rope.byte_to_line(link.bytes.start);
                let line_start = rope.line_to_byte(line);
                (
                    line,
                    utf16_column(&rope, line_start, link.bytes.start),
                    utf16_column(&rope, line_start, link.bytes.end),
                    link.url,
                )
            })
            .collect::<Vec<_>>();
        let expected = expected
            .iter()
            .map(|(line, start, end, url)| (*line, *start, *end, (*url).to_owned()))
            .collect::<Vec<_>>();
        assert_eq!(actual, expected, "{text:?}");
    }
}

#[test]
fn 링크의_byte_범위는_url_글자와_같다() {
    let text = "주석 https://예시.example/경로 끝";
    let rope = Rope::from_str(text);
    let links = compute(&rope);
    assert_eq!(links.len(), 1);
    assert_eq!(&text[links[0].bytes.clone()], links[0].url);
    assert_eq!(links[0].url, "https://예시.example/경로");
}

type LinkCase = (&'static str, &'static [(usize, usize, usize, &'static str)]);
const LINK_CASES: &[LinkCase] = &[
    ("see https://example.com.", &[(0, 4, 23, "https://example.com")]),
    ("(https://a.b/c) and [https://a.b/d] and {https://a.b/e}", &[(0, 1, 14, "https://a.b/c"), (0, 21, 34, "https://a.b/d"), (0, 41, 54, "https://a.b/e")]),
    ("'http://x.y/a\"b' \"http://x.y/c'd\"", &[(0, 1, 15, "http://x.y/a\"b"), (0, 18, 32, "http://x.y/c'd")]),
    ("HTTPS://EXAMPLE.COM/x Http://a.b", &[(0, 0, 21, "HTTPS://EXAMPLE.COM/x"), (0, 22, 32, "Http://a.b")]),
    ("mailto:a@b.c ftp://a.b file:///tmp/a.txt", &[(0, 23, 40, "file:///tmp/a.txt")]),
    ("http://[::1]:80/a xhttp://a", &[(0, 0, 17, "http://[::1]:80/a"), (0, 19, 27, "http://a")]),
    ("https://a.b/c(d)e https://a.b/f)g", &[(0, 0, 17, "https://a.b/c(d)e"), (0, 18, 31, "https://a.b/f")]),
    ("`https://a.b/c` *https://a.b/d*", &[(0, 1, 14, "https://a.b/c"), (0, 17, 30, "https://a.b/d")]),
    ("http:// https://a.b/[x y]/z", &[(0, 8, 27, "https://a.b/[x y]/z")]),
    ("https://a.b/c\u{3002}\u{b2e4}\u{c74c} https://a.b/d\u{2026}", &[(0, 0, 13, "https://a.b/c"), (0, 17, 30, "https://a.b/d")]),
    ("one https://a.b/1\u{d}\u{a}two https://a.b/2\u{d}three https://a.b/3,;:", &[(0, 4, 17, "https://a.b/1"), (1, 4, 17, "https://a.b/2"), (2, 6, 19, "https://a.b/3")]),
    ("https://\u{d55c}\u{ae00}.example/\u{acbd}\u{b85c}?q=1#\u{c870}\u{ac01}", &[(0, 0, 28, "https://\u{d55c}\u{ae00}.example/\u{acbd}\u{b85c}?q=1#\u{c870}\u{ac01}")]),
    ("https://a.b/c|d https://a.b/e<f>", &[(0, 0, 13, "https://a.b/c"), (0, 16, 29, "https://a.b/e")]),
];

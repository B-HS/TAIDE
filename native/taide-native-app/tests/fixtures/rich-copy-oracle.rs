type LineHtmlCase = (&'static str, &'static [(usize, &'static str, u8)], usize, usize, usize, bool, &'static str);
const LINE_HTML_CASES: &[LineHtmlCase] = &[
    ("const a = 1;", &[(5, "#569cd6", 0), (6, "#d4d4d4", 0), (7, "#d4d4d4", 0), (9, "#d4d4d4", 0), (10, "#d4d4d4", 0), (11, "#ce9178", 0), (12, "#d4d4d4", 0)], 0, 12, 4, false, "<div><span style=\"color: #569cd6;\">const</span><span style=\"color: #d4d4d4;\"> </span><span style=\"color: #d4d4d4;\">a</span><span style=\"color: #d4d4d4;\"> =</span><span style=\"color: #d4d4d4;\"> </span><span style=\"color: #ce9178;\">1</span><span style=\"color: #d4d4d4;\">;</span></div>"),
    ("const a = 1;", &[(5, "#569cd6", 0), (12, "#d4d4d4", 0)], 2, 8, 4, false, "<div><span style=\"color: #569cd6;\">nst</span><span style=\"color: #d4d4d4;\"> a </span></div>"),
    ("\u{9}if (a < b && c > d) {", &[(1, "#d4d4d4", 0), (3, "#569cd6", 3), (22, "#d4d4d4", 12)], 0, 22, 4, false, "<div><span style=\"color: #d4d4d4;\">    </span><span style=\"color: #569cd6;font-style: italic;font-weight: bold;\">if</span><span style=\"color: #d4d4d4;text-decoration: underline line-through;\"> (a &lt; b &amp;&amp; c &gt; d) {</span></div>"),
    ("a\u{9}b  c\u{9}d", &[(8, "#6a9955", 1)], 0, 8, 4, true, "<div><span style=\"color: #6a9955;font-style: italic;\">a &#160; b &#160;c &#160; &#160;d</span></div>"),
    ("x\u{9}\u{9}y", &[(4, "#d4d4d4", 0)], 2, 4, 2, false, "<div><span style=\"color: #d4d4d4;\">  y</span></div>"),
    ("\u{d55c}\u{ae00}\u{9}\u{ac12} = \"\u{2028}\"", &[(3, "#ce9178", 0), (9, "#d4d4d4", 0)], 0, 9, 4, false, "<div><span style=\"color: #ce9178;\">\u{d55c}\u{ae00}    </span><span style=\"color: #d4d4d4;\">\u{ac12} = \"\u{fffd}</span></div>"),
    ("end", &[(3, "#569cd6", 0)], 0, 0, 4, false, "<div><span style=\"color: #569cd6;\"></span></div>"),
    ("\u{1f600}ab", &[(2, "#ce9178", 0), (4, "#d4d4d4", 0)], 0, 4, 4, false, "<div><span style=\"color: #ce9178;\">\u{1f600}</span><span style=\"color: #d4d4d4;\">ab</span></div>"),
];

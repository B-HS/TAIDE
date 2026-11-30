import { getLanguageService } from '/Users/hyunseokbyun/development/TAIDE/node_modules/monaco-editor/esm/external/vscode-html-languageservice/lib/esm/htmlLanguageService.js'
import { TextDocument } from '/Users/hyunseokbyun/development/TAIDE/node_modules/monaco-editor/esm/external/vscode-languageserver-textdocument/lib/esm/main.js'
import { rustLiteral } from './emmet-rust-literal.mjs'

const FILE_URI = 'file:///project/index.html'
const HTTPS_URI = 'https://example.test/site/index.html'
const UNTITLED_URI = 'untitled:Untitled-1'

const INPUTS = [
    [FILE_URI, '<a href="https://example.com/x?y=1#z">link</a>'],
    [FILE_URI, "<a href='style.css'>a</a>"],
    [FILE_URI, '<link href=style.css?v=1 rel=stylesheet>'],
    [FILE_URI, '<img src="file:///tmp/a.png?x#y">'],
    [FILE_URI, '<a href="#top">up</a>\n<p>text</p>\n  <div id="top">t</div>'],
    [FILE_URI, '<a href="#missing">x</a><div id="other"></div>'],
    [FILE_URI, '<script src="//cdn.example.com/x.js"></script>'],
    [HTTPS_URI, '<script src="//cdn.example.com/x.js"></script><a href="#k">k</a><b id=k>'],
    [FILE_URI, '<a href="javascript:void(0)">x</a><a href=" JavaScript:go()">y</a>'],
    [FILE_URI, '<a href="mailto:a@b.c">m</a><a href="c:\\dir\\x.html">c</a><a href="ftp://h/x">f</a>'],
    [FILE_URI, '<a href="">e</a><a href=\'\'>f</a><a href="..">g</a><a href="/">h</a><a href="#">i</a><a href="_">j</a>'],
    [FILE_URI, '<base href="https://base.example/"><a href="x.html">x</a><base href="y/"><a href="z">z</a>'],
    [FILE_URI, '<base href=""><base href="b"><a href=c>c</a><base target="_blank"><a href="d">d</a>'],
    [FILE_URI, '<base target="_blank"><img src=k.png><a href="q">q</a>'],
    [
        FILE_URI,
        '<video poster="p.png" src="v.mp4"></video><form action="/post"></form><blockquote cite="c.html"></blockquote><button formaction="f.php"></button>',
    ],
    [
        FILE_URI,
        '<html manifest="m.appcache"><object data="d.swf"></object><body background="bg.png"><img longdesc="l.txt"><input src=x.png formaction=y.php><command icon=i.png><frame src=fr.html longdesc=fl.html><q cite=q.html><del cite=d.html><ins cite=i.html><area href=ar.html><audio src=au.mp3><embed src=e.swf><source src=s.mp4><track src=t.vtt>',
    ],
    [FILE_URI, '<div data="x.html" action="y.html" cite="z.html" poster="p.png" icon="i.png"></div><img action="a.html">'],
    [FILE_URI, '<A HREF="X.HTML">x</A><IMG SRC=\'Y.PNG\'>'],
    [FILE_URI, '<a href="a\nb">x</a><a href="c\rd">y</a>'],
    [FILE_URI, '<a href="\uD55C\uAE00.html">k</a><a href="\uD55C\uAE00">l</a><p>\u{1F600}</p><a href="\u{1F600}x">m</a>'],
    [FILE_URI, '<a href="foo bar:baz">s</a><a href="file:////x">t</a><a href="http://a b">u</a>'],
    [UNTITLED_URI, '<a href="#t">t</a>\r\n<p id="t">p</p><a href="#u">u</a><a href="rel.html?q=1">r</a>'],
    [FILE_URI, '<a href="  https://x.example">w</a><a href="\thttp://y.example">v</a>'],
    [FILE_URI, '<a href="x\'>q</a><a href=\'y">r</a>'],
    [FILE_URI, '<a href="#d">a</a><p id="d">1</p><p id=\'d\'>2</p><p id=d>3</p>'],
    [FILE_URI, '<a href="file:///project/index.html#frag">a</a><span id="frag"></span><a href="file:///project/index.html#nope">b</a>'],
    [FILE_URI, '<a href="file:///other.html#3">a</a><a href="FILE:///x?q">b</a><a href="File:///y#z">c</a>'],
    [FILE_URI, '<a href="file:///a%20b.html?x">a</a><a href="file:///c%3Fd.html#e">b</a><a href="file:///\uD55C.html?x">c</a>'],
    [FILE_URI, '<a href="{{x}}">h</a><a href=https://x.example/a.b>u</a><a href = "spaced.html">s</a>'],
    [FILE_URI, '<script>var a = \'<a href="x.html">\'</script><style>a{background:url(y.png)}</style><!-- <a href="z.html"> --><a href="w.html">w</a>'],
    [FILE_URI, '<a title="x" href>e</a><a href id="i">f</a><a href="#i">g</a>'],
    [FILE_URI, '<a href="http://example.com/(x)">p</a><a href="https://example.com/a,b.">q</a><a href="HTTPS://EXAMPLE.COM/">r</a>'],
    [FILE_URI, '<a href="data:text/plain,x">d</a><a href="./rel.html">e</a><a href="../up.html#f">f</a><a href="?q=1">g</a>'],
    [FILE_URI, '<a href="file://host/share/x.html?y">h</a><a href="file:///C:/x.html?y">i</a><a href="file:x.html#z">j</a>'],
]

const service = getLanguageService()

const linksText = ([uri, text]) => {
    const document = TextDocument.create(uri, 'html', 0, text)
    return service
        .findDocumentLinks(document, null)
        .map((link) => {
            const span = `${document.offsetAt(link.range.start)}:${document.offsetAt(link.range.end)}`
            return link.target === undefined ? `${span}!` : `${span}=${link.target}`
        })
        .join('\n')
}

const source = INPUTS.map((input) =>
    ['    (', `        ${rustLiteral(input[0])},`, `        ${rustLiteral(input[1])},`, `        ${rustLiteral(linksText(input))},`, '    ),'].join(
        '\n',
    ),
)
await Bun.write(
    new URL('./html-links-oracle.rs', import.meta.url),
    `const HTML_LINK_CASES: &[(&str, &str, &str)] = &[\n${source.join('\n')}\n];\n`,
)
process.stdout.write(`${INPUTS.length} cases\n`)

const HTML_LINK_CASES: &[(&str, &str, &str)] = &[
    (
        "file:///project/index.html",
        "<a href=\"https://example.com/x?y=1#z\">link</a>",
        "9:36=https://example.com/x?y=1#z",
    ),
    (
        "file:///project/index.html",
        "<a href='style.css'>a</a>",
        "9:18=style.css",
    ),
    (
        "file:///project/index.html",
        "<link href=style.css?v=1 rel=stylesheet>",
        "11:22=file:///style.css",
    ),
    (
        "file:///project/index.html",
        "<img src=\"file:///tmp/a.png?x#y\">",
        "10:31=file:///tmp/a.png",
    ),
    (
        "file:///project/index.html",
        "<a href=\"#top\">up</a>\n<p>text</p>\n  <div id=\"top\">t</div>",
        "9:13=file:///project/index.html#3,11",
    ),
    (
        "file:///project/index.html",
        "<a href=\"#missing\">x</a><div id=\"other\"></div>",
        "9:17=file:///project/index.html",
    ),
    (
        "file:///project/index.html",
        "<script src=\"//cdn.example.com/x.js\"></script>",
        "13:35=http://cdn.example.com/x.js",
    ),
    (
        "https://example.test/site/index.html",
        "<script src=\"//cdn.example.com/x.js\"></script><a href=\"#k\">k</a><b id=k>",
        "13:35=https://cdn.example.com/x.js\n55:57=https://example.test/site/index.html#1,71",
    ),
    (
        "file:///project/index.html",
        "<a href=\"javascript:void(0)\">x</a><a href=\" JavaScript:go()\">y</a>",
        "",
    ),
    (
        "file:///project/index.html",
        "<a href=\"mailto:a@b.c\">m</a><a href=\"c:\\dir\\x.html\">c</a><a href=\"ftp://h/x\">f</a>",
        "",
    ),
    (
        "file:///project/index.html",
        "<a href=\"\">e</a><a href=''>f</a><a href=\"..\">g</a><a href=\"/\">h</a><a href=\"#\">i</a><a href=\"_\">j</a>",
        "93:94=_",
    ),
    (
        "file:///project/index.html",
        "<base href=\"https://base.example/\"><a href=\"x.html\">x</a><base href=\"y/\"><a href=\"z\">z</a>",
        "44:50=x.html\n69:71=y/\n82:83=z",
    ),
    (
        "file:///project/index.html",
        "<base href=\"\"><base href=\"b\"><a href=c>c</a><base target=\"_blank\"><a href=\"d\">d</a>",
        "37:38=c\n75:76=d",
    ),
    (
        "file:///project/index.html",
        "<base target=\"_blank\"><img src=k.png><a href=\"q\">q</a>",
        "31:36=k.png\n46:47=q",
    ),
    (
        "file:///project/index.html",
        "<video poster=\"p.png\" src=\"v.mp4\"></video><form action=\"/post\"></form><blockquote cite=\"c.html\"></blockquote><button formaction=\"f.php\"></button>",
        "15:20=p.png\n27:32=v.mp4\n56:61=/post\n88:94=c.html\n129:134=f.php",
    ),
    (
        "file:///project/index.html",
        "<html manifest=\"m.appcache\"><object data=\"d.swf\"></object><body background=\"bg.png\"><img longdesc=\"l.txt\"><input src=x.png formaction=y.php><command icon=i.png><frame src=fr.html longdesc=fl.html><q cite=q.html><del cite=d.html><ins cite=i.html><area href=ar.html><audio src=au.mp3><embed src=e.swf><source src=s.mp4><track src=t.vtt>",
        "16:26=m.appcache\n42:47=d.swf\n76:82=bg.png\n99:104=l.txt\n117:122=x.png\n134:139=y.php\n154:159=i.png\n171:178=fr.html\n188:195=fl.html\n204:210=q.html\n221:227=d.html\n238:244=i.html\n256:263=ar.html\n275:281=au.mp3\n293:298=e.swf\n311:316=s.mp4\n328:333=t.vtt",
    ),
    (
        "file:///project/index.html",
        "<div data=\"x.html\" action=\"y.html\" cite=\"z.html\" poster=\"p.png\" icon=\"i.png\"></div><img action=\"a.html\">",
        "",
    ),
    (
        "file:///project/index.html",
        "<A HREF=\"X.HTML\">x</A><IMG SRC='Y.PNG'>",
        "9:15=X.HTML\n32:37=Y.PNG",
    ),
    (
        "file:///project/index.html",
        "<a href=\"a\nb\">x</a><a href=\"c\rd\">y</a>",
        "",
    ),
    (
        "file:///project/index.html",
        "<a href=\"한글.html\">k</a><a href=\"한글\">l</a><p>\u{1f600}</p><a href=\"\u{1f600}x\">m</a>",
        "9:16=한글.html\n59:62=\u{1f600}x",
    ),
    (
        "file:///project/index.html",
        "<a href=\"foo bar:baz\">s</a><a href=\"file:////x\">t</a><a href=\"http://a b\">u</a>",
        "9:20!\n36:46!\n62:72=http://a b",
    ),
    (
        "untitled:Untitled-1",
        "<a href=\"#t\">t</a>\r\n<p id=\"t\">p</p><a href=\"#u\">u</a><a href=\"rel.html?q=1\">r</a>",
        "9:11=untitled:Untitled-1#2,7\n44:46=untitled:Untitled-1\n62:74=file:///rel.html",
    ),
    (
        "file:///project/index.html",
        "<a href=\"  https://x.example\">w</a><a href=\"\thttp://y.example\">v</a>",
        "9:28=https://x.example\n44:61=http://y.example",
    ),
    (
        "file:///project/index.html",
        "<a href=\"x'>q</a><a href='y\">r</a>",
        "9:27=x'>q</a><a href='y",
    ),
    (
        "file:///project/index.html",
        "<a href=\"#d\">a</a><p id=\"d\">1</p><p id='d'>2</p><p id=d>3</p>",
        "9:11=file:///project/index.html#1,55",
    ),
    (
        "file:///project/index.html",
        "<a href=\"file:///project/index.html#frag\">a</a><span id=\"frag\"></span><a href=\"file:///project/index.html#nope\">b</a>",
        "9:40=file:///project/index.html#1,57\n79:110=file:///project/index.html",
    ),
    (
        "file:///project/index.html",
        "<a href=\"file:///other.html#3\">a</a><a href=\"FILE:///x?q\">b</a><a href=\"File:///y#z\">c</a>",
        "9:29=file:///other.html\n45:56=FILE:///x?q\n72:83=File:///y#z",
    ),
    (
        "file:///project/index.html",
        "<a href=\"file:///a%20b.html?x\">a</a><a href=\"file:///c%3Fd.html#e\">b</a><a href=\"file:///한.html?x\">c</a>",
        "9:29=file:///a b.html\n45:65=file:///c%3Fd.html\n81:97=file:///한.html",
    ),
    (
        "file:///project/index.html",
        "<a href=\"{{x}}\">h</a><a href=https://x.example/a.b>u</a><a href = \"spaced.html\">s</a>",
        "9:14={{x}}\n29:50=https://x.example/a.b\n67:78=spaced.html",
    ),
    (
        "file:///project/index.html",
        "<script>var a = '<a href=\"x.html\">'</script><style>a{background:url(y.png)}</style><!-- <a href=\"z.html\"> --><a href=\"w.html\">w</a>",
        "118:124=w.html",
    ),
    (
        "file:///project/index.html",
        "<a title=\"x\" href>e</a><a href id=\"i\">f</a><a href=\"#i\">g</a>",
        "52:54=file:///project/index.html#1,35",
    ),
    (
        "file:///project/index.html",
        "<a href=\"http://example.com/(x)\">p</a><a href=\"https://example.com/a,b.\">q</a><a href=\"HTTPS://EXAMPLE.COM/\">r</a>",
        "9:31=http://example.com/(x)\n47:71=https://example.com/a,b.\n87:107=HTTPS://EXAMPLE.COM/",
    ),
    (
        "file:///project/index.html",
        "<a href=\"data:text/plain,x\">d</a><a href=\"./rel.html\">e</a><a href=\"../up.html#f\">f</a><a href=\"?q=1\">g</a>",
        "42:52=./rel.html\n68:80=file:///../up.html\n96:100=file:///",
    ),
    (
        "file:///project/index.html",
        "<a href=\"file://host/share/x.html?y\">h</a><a href=\"file:///C:/x.html?y\">i</a><a href=\"file:x.html#z\">j</a>",
        "9:35=file://host/share/x.html\n51:70=file:///c:/x.html\n86:99=file:///x.html",
    ),
];

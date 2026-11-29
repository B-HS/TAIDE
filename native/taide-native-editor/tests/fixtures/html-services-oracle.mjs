import { getLanguageService } from '/Users/hyunseokbyun/development/TAIDE/node_modules/monaco-editor/esm/external/vscode-html-languageservice/lib/esm/htmlLanguageService.js'
import { TextDocument } from '/Users/hyunseokbyun/development/TAIDE/node_modules/monaco-editor/esm/external/vscode-languageserver-textdocument/lib/esm/main.js'
import { rustLiteral } from './emmet-rust-literal.mjs'

const FNV_OFFSET = 0x811c9dc5
const FNV_PRIME = 0x01000193
const HEX_WIDTH = 8
const SNIPPET_FORMAT = 2
const FIELD = '\u0001'
const ITEM = '\u0002'
const RENAME_NAME = 'section'
const ASCII_END = 0x80
const TWO_BYTE_END = 0x800
const SURROGATE_START = 0xd800
const LOW_SURROGATE_START = 0xdc00
const LOW_SURROGATE_END = 0xdfff
const SURROGATE_HALF_BYTES = 2
const THREE_BYTES = 3

const INPUTS = [
    '',
    '<',
    '<d',
    '<!DOCTYPE html>\n<html>\n<body>\n<div class="a" id=x></div>\n</body>\n</html>',
    '<div><span></span></div>',
    '<DIV>text</div>',
    '<ul>\n  <li>one\n  </\n</ul>',
    '<div>\n    <p>\n  </',
    '<div><p></div>',
    '<input type="" disabled>',
    '<input type= >',
    '<a href="x" target=_blank data-foo="1" data-bar>link</a>',
    '<div data-one="1"><span data-two data-one></span><b data-</b></div>',
    '<img src="a.png" alt="" loading=>',
    '<button type=\'submit\' onclick="go()">ok</button>',
    '<p>&amp; &lt;b&gt; &nbsp &copy; &unknown; &</p>',
    'text &am',
    '<div>\n  <section>\n    <h1>title</h1>\n  </section>\n</div>',
    '<div  >  </div  >',
    '<my-element foo="bar"></my-element>',
    '<form method="get"><input name="q" autocomplete="off"><select><option value="1">1</option></select></form>',
    '<html lang="ko"><head><meta charset="utf-8"><title>한글 제목</title></head><body dir="rtl"><p>가나다 &hearts;</p></body></html>',
    '<div class="a"\n     id="b"\n     \n>',
    '<br/><hr><p/>',
    '<!-- comment --><div></div>',
    '<script>let a = 1</script><style>.a{}</style>',
    '<div></d',
    '<table><tr><td>1</td></tr></table>',
]

const unitBytes = (code) => {
    if (code < ASCII_END) return 1
    if (code < TWO_BYTE_END) return 2
    if (code >= SURROGATE_START && code <= LOW_SURROGATE_END) return SURROGATE_HALF_BYTES
    return THREE_BYTES
}

const hash = (text) => {
    let value = FNV_OFFSET
    for (let index = 0; index < text.length; index += 1) value = Math.imul(value ^ text.charCodeAt(index), FNV_PRIME) >>> 0
    return value.toString(16).padStart(HEX_WIDTH, '0')
}

const service = getLanguageService()

const open = (input) => {
    const document = TextDocument.create('file:///oracle.html', 'html', 1, input)
    const htmlDocument = service.parseHTMLDocument(document)
    const offsets = [0]
    for (let index = 0; index < input.length; index += 1) offsets.push(offsets[index] + unitBytes(input.charCodeAt(index)))
    const span = (range) => `${offsets[document.offsetAt(range.start)]}..${offsets[document.offsetAt(range.end)]}`
    const boundaries = []
    for (let offset = 0; offset <= input.length; offset += 1) {
        const code = input.charCodeAt(offset)
        if (offset < input.length && code >= LOW_SURROGATE_START && code <= LOW_SURROGATE_END) continue
        boundaries.push(offset)
    }
    return { document, htmlDocument, offsets, span, boundaries }
}

const documentation = (value) => {
    if (value === undefined || value === null) return '~'
    if (typeof value === 'string') return `P${value}`
    return `${value.kind === 'markdown' ? 'M' : 'P'}${value.value}`
}

const completionItems = (opened, offset) => {
    const { document, htmlDocument, span } = opened
    const result = service.doComplete(document, document.positionAt(offset), htmlDocument, {})
    return result.items.map((item) =>
        [
            item.label,
            item.kind,
            documentation(item.documentation),
            item.filterText ?? '~',
            item.textEdit.newText,
            span(item.textEdit.range ?? item.textEdit.replace),
            item.insertTextFormat === SNIPPET_FORMAT ? '1' : '0',
            item.command?.command ?? '~',
        ].join(FIELD),
    )
}

const completionLine = (opened, offset) => {
    try {
        const items = completionItems(opened, offset)
        return `${opened.offsets[offset]}:${items.length}:${hash(items.join(ITEM))}`
    } catch {
        return `${opened.offsets[offset]}:!`
    }
}

const hoverText = (opened, offset) => {
    const { document, htmlDocument, span } = opened
    const hover = service.doHover(document, document.positionAt(offset), htmlDocument)
    if (!hover) return '-'
    const contents = typeof hover.contents === 'string' ? hover.contents : hover.contents.value
    return `${span(hover.range)}|${contents}`
}

const highlightText = (opened, offset) => {
    const { document, htmlDocument, span } = opened
    const highlights = service.findDocumentHighlights(document, document.positionAt(offset), htmlDocument)
    return highlights.map((highlight) => `${span(highlight.range)}/${highlight.kind}`).join(',')
}

const renameText = (opened, offset) => {
    const { document, htmlDocument, span } = opened
    const edit = service.doRename(document, document.positionAt(offset), RENAME_NAME, htmlDocument)
    if (!edit) return '-'
    return edit.changes[document.uri].map((change) => `${span(change.range)}=${change.newText}`).join(',')
}

const collapsed = (opened, text, hashed) => {
    const lines = []
    let previous
    for (const offset of opened.boundaries) {
        const value = text(opened, offset)
        if (value !== previous) lines.push(`${opened.offsets[offset]}:${hashed && value !== '-' ? hash(value) : value}`)
        previous = value
    }
    return lines.join('\n')
}

const [, , detailCase, detailOffset] = process.argv
if (detailCase !== undefined) {
    const input = INPUTS[Number(detailCase)]
    const opened = open(input)
    const offset = opened.offsets.indexOf(Number(detailOffset))
    process.stdout.write(`${JSON.stringify(input)} @${detailOffset}\n${completionItems(opened, offset).join('\n').replaceAll(FIELD, ' | ')}\n`)
    process.stdout.write(`hover ${hoverText(opened, offset)}\n`)
    process.exit(0)
}

const counts = { cases: INPUTS.length, positions: 0, completionThrows: 0, hovers: 0, highlights: 0, renames: 0 }
const source = INPUTS.map((input) => {
    const opened = open(input)
    const completions = opened.boundaries.map((offset) => completionLine(opened, offset))
    counts.positions += opened.boundaries.length
    counts.completionThrows += completions.filter((line) => line.endsWith(':!')).length
    for (const offset of opened.boundaries) {
        if (hoverText(opened, offset) !== '-') counts.hovers += 1
        if (highlightText(opened, offset) !== '') counts.highlights += 1
        if (renameText(opened, offset) !== '-') counts.renames += 1
    }
    return [
        '    (',
        `        ${rustLiteral(input)},`,
        `        ${rustLiteral(completions.join('\n'))},`,
        `        ${rustLiteral(collapsed(opened, hoverText, true))},`,
        `        ${rustLiteral(collapsed(opened, highlightText, false))},`,
        `        ${rustLiteral(collapsed(opened, renameText, false))},`,
        '    ),',
    ].join('\n')
})
await Bun.write(
    new URL('./html-services-oracle.rs', import.meta.url),
    `const HTML_SERVICE_CASES: &[(&str, &str, &str, &str, &str)] = &[\n${source.join('\n')}\n];\n`,
)
process.stdout.write(`${JSON.stringify(counts)}\n`)

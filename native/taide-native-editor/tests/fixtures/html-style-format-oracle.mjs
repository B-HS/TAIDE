import { getLanguageService } from '/Users/hyunseokbyun/development/TAIDE/node_modules/monaco-editor/esm/external/vscode-html-languageservice/lib/esm/htmlLanguageService.js'
import { TextDocument } from '/Users/hyunseokbyun/development/TAIDE/node_modules/monaco-editor/esm/external/vscode-languageserver-textdocument/lib/esm/main.js'
import { rustLiteral } from './emmet-rust-literal.mjs'

const MONACO_HTML_FORMAT_DEFAULTS = {
    tabSize: 4,
    insertSpaces: false,
    wrapLineLength: 120,
    unformatted:
        'default": "a, abbr, acronym, b, bdo, big, br, button, cite, code, dfn, em, i, img, input, kbd, label, map, object, q, samp, select, small, span, strong, sub, sup, textarea, tt, var',
    contentUnformatted: 'pre',
    indentInnerHtml: false,
    preserveNewLines: true,
    maxPreserveNewLines: undefined,
    indentHandlebars: false,
    endWithNewline: false,
    extraLiners: 'head, body, /html',
    wrapAttributes: 'auto',
}

const LONG_FONTS = Array.from({ length: 12 }, (_, index) => `"Font Family Number ${index}"`).join(', ')
const LONG_URLS = Array.from({ length: 6 }, (_, index) => `url(https://example.com/images/background-${index}.png)`).join(',')
const LONG_SPACED = Array.from({ length: 30 }, (_, index) => `${index}px`).join(' ')
const LONG_SELECTORS = Array.from({ length: 14 }, (_, index) => `.selector-number-${index}`).join(', ')

const INPUTS = [
    `<style>.a{font-family:${LONG_FONTS};}</style>`,
    `<html><head><style>\n.a { background-image: ${LONG_URLS}; margin: ${LONG_SPACED} }\n</style></head></html>`,
    `<div><style>${LONG_SELECTORS} { color: red; transition: opacity 1s ease-in-out, transform 2s linear, color 3s ease, background-color 4s ease-out, border-color 5s step-end; }</style></div>`,
    `<style>\n  @media screen and (min-width: 100px) and (max-width: 2000px) and (orientation: landscape) and (prefers-reduced-motion: no-preference) { .b { box-shadow: ${LONG_SPACED}; } }\n</style>`,
]

const OPTIONS = [
    { tabSize: 4, insertSpaces: false },
    { tabSize: 2, insertSpaces: true },
]

const service = getLanguageService()
const cases = []
for (const input of INPUTS) {
    for (const options of OPTIONS) {
        const document = TextDocument.create('file:///oracle.html', 'html', 1, input)
        const edits = service.format(document, undefined, { ...MONACO_HTML_FORMAT_DEFAULTS, ...options })
        const output = TextDocument.applyEdits(document, edits)
        cases.push(`    (${rustLiteral(input)}, ${options.tabSize}, ${options.insertSpaces}, ${rustLiteral(output)}),`)
    }
}
await Bun.write(
    new URL('./html-style-format-oracle.rs', import.meta.url),
    `const STYLE_FORMAT_CASES: &[(&str, u32, bool, &str)] = &[\n${cases.join('\n')}\n];\n`,
)
process.stdout.write(`${JSON.stringify({ cases: cases.length })}\n`)

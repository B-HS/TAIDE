import { tokenizeLineToHTML } from '/Users/hyunseokbyun/development/TAIDE/node_modules/monaco-editor/esm/vs/editor/common/languages/textToHtmlTokenizer.js'
import { TokenMetadata } from '/Users/hyunseokbyun/development/TAIDE/node_modules/monaco-editor/esm/vs/editor/common/encodedTokenAttributes.js'
import { writeFileSync } from 'node:fs'
import { fileURLToPath } from 'node:url'

const ROOT = fileURLToPath(new URL('../../native/taide-native-app', import.meta.url))
const ORACLE_PATH = `${ROOT}/tests/fixtures/rich-copy-oracle.rs`
const PRINTABLE_ASCII_START = 0x20
const PRINTABLE_ASCII_END = 0x7e
const FONT_STYLE_OFFSET = 11
const FOREGROUND_OFFSET = 15
const ITALIC = 1
const BOLD = 2
const UNDERLINE = 4
const STRIKETHROUGH = 8
const COLORS = ['#000000', '#d4d4d4', '#1e1e1e', '#569cd6', '#ce9178', '#6a9955']

const CASES = [
    { text: 'const a = 1;', tokens: [[5, 3, 0], [6, 1, 0], [7, 1, 0], [9, 1, 0], [10, 1, 0], [11, 4, 0], [12, 1, 0]], start: 0, end: 12, tabSize: 4, nbsp: false },
    { text: 'const a = 1;', tokens: [[5, 3, 0], [12, 1, 0]], start: 2, end: 8, tabSize: 4, nbsp: false },
    { text: '\tif (a < b && c > d) {', tokens: [[1, 1, 0], [3, 3, ITALIC | BOLD], [22, 1, UNDERLINE | STRIKETHROUGH]], start: 0, end: 22, tabSize: 4, nbsp: false },
    { text: 'a\tb  c\td', tokens: [[8, 5, ITALIC]], start: 0, end: 8, tabSize: 4, nbsp: true },
    { text: 'x\t\ty', tokens: [[4, 1, 0]], start: 2, end: 4, tabSize: 2, nbsp: false },
    { text: '한글\t값 = " "', tokens: [[3, 4, 0], [9, 1, 0]], start: 0, end: 9, tabSize: 4, nbsp: false },
    { text: 'end', tokens: [[3, 3, 0]], start: 0, end: 0, tabSize: 4, nbsp: false },
    { text: '\u{1f600}ab', tokens: [[2, 4, 0], [4, 1, 0]], start: 0, end: 4, tabSize: 4, nbsp: false },
]

const rustString = (text) =>
    '"' +
    Array.from(text)
        .map((character) => {
            const code = character.codePointAt(0)
            if (character === '"') return '\\"'
            if (character === '\\') return '\\\\'
            if (code >= PRINTABLE_ASCII_START && code <= PRINTABLE_ASCII_END) return character
            return `\\u{${code.toString(16)}}`
        })
        .join('') +
    '"'

const viewTokens = (tokens) => ({
    getCount: () => tokens.length,
    getEndOffset: (index) => tokens[index][0],
    getInlineStyle: (index, colorMap) =>
        TokenMetadata.getInlineStyleFromMetadata((tokens[index][2] << FONT_STYLE_OFFSET) | (tokens[index][1] << FOREGROUND_OFFSET), colorMap),
})

const rows = CASES.map(({ text, tokens, start, end, tabSize, nbsp }) => {
    const html = tokenizeLineToHTML(text, viewTokens(tokens), COLORS, start, end, tabSize, nbsp)
    const tokenList = tokens.map(([offset, color, style]) => `(${offset}, ${rustString(COLORS[color])}, ${style})`).join(', ')
    return `    (${rustString(text)}, &[${tokenList}], ${start}, ${end}, ${tabSize}, ${nbsp}, ${rustString(html)}),`
})

writeFileSync(
    ORACLE_PATH,
    `type LineHtmlCase = (&'static str, &'static [(usize, &'static str, u8)], usize, usize, usize, bool, &'static str);\nconst LINE_HTML_CASES: &[LineHtmlCase] = &[\n${rows.join('\n')}\n];\n`,
)
console.log(JSON.stringify({ cases: rows.length }))
process.exit(0)

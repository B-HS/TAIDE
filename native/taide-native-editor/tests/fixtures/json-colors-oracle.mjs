import {
    getLanguageService,
    ClientCapabilities,
} from '/Users/hyunseokbyun/development/TAIDE/node_modules/monaco-editor/esm/external/vscode-json-languageservice/lib/esm/jsonLanguageService.js'
import { TextDocument } from '/Users/hyunseokbyun/development/TAIDE/node_modules/monaco-editor/esm/external/vscode-languageserver-textdocument/lib/esm/main.js'

import { rustLiteral } from './emmet-rust-literal.mjs'

const SCHEMA_URI = 'http://example.com/colors.json'
const RESOURCE = 'file:///project/colors.json'
const SCHEMA = {
    type: 'object',
    definitions: { swatch: { type: 'string', format: 'color' } },
    properties: {
        fg: { type: 'string', format: 'color' },
        bg: { format: 'color-hex' },
        plain: { type: 'string' },
        list: { type: 'array', items: { format: 'color' } },
        pair: { type: 'array', items: [{ format: 'color' }, { type: 'string' }] },
        either: { anyOf: [{ type: 'number' }, { type: 'string', format: 'color' }] },
        both: { allOf: [{ format: 'color' }, { format: 'color-hex' }] },
        negated: { not: { format: 'color' } },
        referenced: { $ref: '#/definitions/swatch' },
        nested: { type: 'object', properties: { inner: { format: 'color' } } },
        keyed: { type: 'object', propertyNames: { format: 'color' } },
        mapped: { type: 'object', patternProperties: { '^c': { format: 'color' } }, additionalProperties: { type: 'number' } },
        numeric: { format: 'color' },
    },
}
const PREFIX = `{"$schema":"${SCHEMA_URI}",`
const INPUTS = [
    `${PREFIX}"fg":"#f00","bg":"#00ff00","plain":"#0000ff"}`,
    `${PREFIX}"fg":"#ff000080","bg":"#abcd"}`,
    `${PREFIX}"fg":"red","bg":"#ff","list":["#123","#12345","#1234567"]}`,
    `${PREFIX}"list":["#aBcDeF","#GGG",1,"#fff"],"pair":["#010203","#040506"]}`,
    `${PREFIX}"either":"#ccc","both":"#ddd","negated":"#eee"}`,
    `${PREFIX}"referenced":"#9a9","nested":{"inner":"#ABC"}}`,
    `${PREFIX}"keyed":{"#fff":1,"x":2},"mapped":{"cA":"#111","dA":"#222"}}`,
    `${PREFIX}"numeric":12,"fg":"#fé0"}`,
    `${PREFIX}\n  "fg": "#é00",\n  "bg": "#0é0f"\n}`,
    `{"fg":"#fff"}`,
    `${PREFIX}"fg":"#fff"`,
]

const service = getLanguageService({ clientCapabilities: ClientCapabilities.LATEST })
service.configure({ validate: true, schemas: [{ uri: SCHEMA_URI, schema: SCHEMA }] })

const byteOffset = (text, offset) => new TextEncoder().encode(text.slice(0, offset)).length
const cases = []
for (const input of INPUTS) {
    const document = TextDocument.create(RESOURCE, 'json', 1, input)
    const parsed = service.parseJSONDocument(document)
    const colors = await service.findDocumentColors(document, parsed)
    const lines = colors.map(({ color, range }) => {
        const [presentation] = service.getColorPresentations(document, parsed, color, range)
        return [
            `${byteOffset(input, document.offsetAt(range.start))}..${byteOffset(input, document.offsetAt(range.end))}`,
            String(color.red),
            String(color.green),
            String(color.blue),
            String(color.alpha),
            presentation.label,
            presentation.textEdit.newText,
        ].join('\t')
    })
    cases.push(`    (${rustLiteral(input)}, ${rustLiteral(lines.join('\n'))}),`)
}
await Bun.write(
    new URL('./json-colors-oracle.rs', import.meta.url),
    `const COLORS_SCHEMA_URI: &str = ${rustLiteral(SCHEMA_URI)};\nconst COLORS_SCHEMA: &str = ${rustLiteral(JSON.stringify(SCHEMA))};\nconst COLOR_CASES: &[(&str, &str)] = &[\n${cases.join('\n')}\n];\n`,
)
process.stdout.write(`${JSON.stringify({ cases: cases.length, colors: cases.reduce((count, line) => count + (line.match(/\\t/g) ?? []).length / 6, 0) })}\n`)

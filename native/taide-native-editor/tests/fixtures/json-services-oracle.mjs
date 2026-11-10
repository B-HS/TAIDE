import {
    getLanguageService,
    ClientCapabilities,
} from '/Users/hyunseokbyun/development/TAIDE/node_modules/monaco-editor/esm/external/vscode-json-languageservice/lib/esm/jsonLanguageService.js'
import { TextDocument } from '/Users/hyunseokbyun/development/TAIDE/node_modules/monaco-editor/esm/external/vscode-languageserver-textdocument/lib/esm/main.js'

import { rustLiteral } from './emmet-rust-literal.mjs'

const CURSOR = '|'
const SCHEMA_URI = 'http://example.com/oracle.json'
const RESOURCE = 'file:///project/oracle.json'
const KIND_NAMES = [
    '',
    'Text',
    'Method',
    'Function',
    'Constructor',
    'Field',
    'Variable',
    'Class',
    'Interface',
    'Module',
    'Property',
    'Unit',
    'Value',
    'Enum',
    'Keyword',
    'Snippet',
    'Color',
    'File',
    'Reference',
    'Folder',
    'EnumMember',
    'Constant',
    'Struct',
    'Event',
    'Operator',
    'TypeParameter',
]
const SCHEMA = {
    type: 'object',
    properties: {
        tuple: {
            type: 'array',
            items: [{ enum: ['left', 'right'], enumDescriptions: ['L', 'R'] }, { type: 'boolean', description: 'second slot' }],
        },
        snippet: {
            type: 'object',
            defaultSnippets: [
                { label: 'deep', description: 'nested body', body: { a: [1, { b: ['$1', true] }] } },
                { label: 'text', markdownDescription: '*text* body', bodyText: '{\n"x": ${1:2}\n}' },
            ],
        },
        names: {
            type: 'object',
            propertyNames: { enum: ['alpha', 'beta'], enumDescriptions: ['first name', 'second name'] },
        },
        marked: {
            type: 'object',
            propertyNames: { enum: ['gamma'], markdownEnumDescriptions: ['**third** name'] },
        },
        mapped: {
            type: 'object',
            patternProperties: { '^x-': { type: 'string', enum: ['on', 'off'], description: 'extension value' } },
        },
        md: { markdownDescription: '**bold** text', markdownEnumDescriptions: ['*A*', '*B*'], enum: [1, 2] },
        matrix: { type: 'array', items: { type: 'array', items: { enum: ['m'] } } },
    },
}
const PREFIX = `{"$schema":"${SCHEMA_URI}",`
const COMPLETIONS = [
    `${PREFIX}${CURSOR}}`,
    `${PREFIX}"tuple":[${CURSOR}]}`,
    `${PREFIX}"tuple":["left",${CURSOR}]}`,
    `${PREFIX}"snippet":${CURSOR}}`,
    `${PREFIX}"names":{${CURSOR}}}`,
    `${PREFIX}"marked":{"${CURSOR}"}}`,
    `${PREFIX}"mapped":{"x-a":${CURSOR}}}`,
    `${PREFIX}"mapped":{"y-a":${CURSOR}}}`,
    `${PREFIX}"md":${CURSOR}}`,
    `${PREFIX}"matrix":${CURSOR}}`,
    `${PREFIX}"matrix":[${CURSOR}]}`,
]
const HOVERS = [
    `${PREFIX}"mapped":{"x${CURSOR}-a":"on"}}`,
    `${PREFIX}"mapped":{"x-a":"o${CURSOR}n"}}`,
    `${PREFIX}"tuple":["le${CURSOR}ft",true]}`,
    `${PREFIX}"tuple":["left",tr${CURSOR}ue]}`,
    `${PREFIX}"m${CURSOR}d":1}`,
    `${PREFIX}"md":${CURSOR}2}`,
    `${PREFIX}"names":{"al${CURSOR}pha":1}}`,
    `${PREFIX}"matrix":[["${CURSOR}m"]]}`,
]

const service = getLanguageService({ clientCapabilities: ClientCapabilities.LATEST })
service.configure({ validate: true, schemas: [{ uri: SCHEMA_URI, schema: SCHEMA }] })

const byteOffset = (text, offset) => new TextEncoder().encode(text.slice(0, offset)).length
const prepare = (marked) => {
    const offset = marked.indexOf(CURSOR)
    const input = marked.slice(0, offset) + marked.slice(offset + CURSOR.length)
    const document = TextDocument.create(RESOURCE, 'json', 1, input)
    return { input, offset, document, parsed: service.parseJSONDocument(document) }
}
const range = (document, input, value) => `${byteOffset(input, document.offsetAt(value.start))}..${byteOffset(input, document.offsetAt(value.end))}`
const documentation = (value) => {
    if (value === undefined) return '-'
    if (typeof value === 'string') return `P:${value}`
    return `M:${value.value}`
}

const completions = []
for (const marked of COMPLETIONS) {
    const { input, offset, document, parsed } = prepare(marked)
    const result = await service.doComplete(document, document.positionAt(offset), parsed)
    const items = result.items.map((item) =>
        [
            item.label,
            KIND_NAMES[item.kind],
            item.textEdit.newText,
            item.filterText ?? '-',
            item.sortText ?? '-',
            documentation(item.documentation),
            item.detail ?? '-',
            item.command?.command ?? '-',
            range(document, input, item.textEdit.range),
        ].join('\t'),
    )
    completions.push(`    (${rustLiteral(input)}, ${byteOffset(input, offset)}, ${result.isIncomplete}, ${rustLiteral(items.join('\n'))}),`)
}
const hovers = []
for (const marked of HOVERS) {
    const { input, offset, document, parsed } = prepare(marked)
    const result = await service.doHover(document, document.positionAt(offset), parsed)
    const contents = result === null ? [] : result.contents
    if (contents.length > 1) throw new Error('Unexpected multi-part JSON hover')
    const text = contents.length === 0 || contents[0] === '' ? '-' : `${range(document, input, result.range)}\t${contents[0]}`
    hovers.push(`    (${rustLiteral(input)}, ${byteOffset(input, offset)}, ${rustLiteral(text)}),`)
}
await Bun.write(
    new URL('./json-services-oracle.rs', import.meta.url),
    `const ORACLE_SCHEMA_URI: &str = ${rustLiteral(SCHEMA_URI)};\nconst ORACLE_SCHEMA: &str = ${rustLiteral(JSON.stringify(SCHEMA))};\nconst COMPLETION_CASES: &[(&str, usize, bool, &str)] = &[\n${completions.join('\n')}\n];\nconst HOVER_CASES: &[(&str, usize, &str)] = &[\n${hovers.join('\n')}\n];\n`,
)
process.stdout.write(`${JSON.stringify({ completions: completions.length, hovers: hovers.length })}\n`)

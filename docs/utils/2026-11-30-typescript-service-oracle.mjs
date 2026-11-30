import { TypeScriptWorker } from '/Users/hyunseokbyun/development/TAIDE/node_modules/monaco-editor/esm/vs/languages/features/typescript/tsWorker.js'
import { MirrorModel } from '/Users/hyunseokbyun/development/TAIDE/node_modules/monaco-editor/esm/vs/editor/common/services/textModelSync/textModelSync.impl.js'
import { URI } from '/Users/hyunseokbyun/development/TAIDE/node_modules/monaco-editor/esm/vs/base/common/uri.js'
import { MarkerSeverity, MarkerTag, SymbolKind } from '/Users/hyunseokbyun/development/TAIDE/node_modules/monaco-editor/esm/vs/editor/common/standalone/standaloneEnums.js'
import { readFileSync, writeFileSync } from 'node:fs'
import { fileURLToPath } from 'node:url'

const LANGUAGE_FEATURES = '/Users/hyunseokbyun/development/TAIDE/node_modules/monaco-editor/esm/vs/languages/features/typescript/languageFeatures.js'
const ORACLE_PATH = fileURLToPath(new URL('../../native/taide-native-app/tests/fixtures/typescript-service-oracle.rs', import.meta.url))
const PRINTABLE_ASCII_START = 0x20
const PRINTABLE_ASCII_END = 0x7e
const COMPILER_OPTIONS = {
    typescript: { allowNonTsExtensions: true, target: 99 },
    javascript: { allowNonTsExtensions: true, allowJs: true, target: 99 },
}

const CASES = [
    {
        name: 'class members',
        language: 'typescript',
        fileName: 'file:///project/class.ts',
        text: [
            '// \u{1f600} leading comment',
            'export class Counter<T> {',
            '    private count = 0;',
            '    static readonly zero = 0;',
            '    constructor(private readonly start: number) {}',
            '    get value(): number { return this.count; }',
            '    set value(next: number) { this.count = next; }',
            '    increment(): void { this.count += 1; }',
            '    #secret() {}',
            '    [Symbol.iterator]() {}',
            '}',
            '',
        ].join('\n'),
    },
    {
        name: 'declarations',
        language: 'typescript',
        fileName: 'file:///project/declarations.ts',
        text: [
            'interface Shape { area(): number; readonly name: string }',
            'type Point = { x: number; y: number }',
            "enum Color { Red, Green = 'g' }",
            'namespace Outer.Inner { export const depth = 2; }',
            "declare module 'virtual' { export function load(): void }",
            'function outer(value: number) {',
            '    function inner() { return value; }',
            '    const local = () => inner();',
            '    return local();',
            '}',
            'const handler = async (event: string) => { const \u{1d4b3} = event; return \u{1d4b3}; };',
            'let mutable = { method() {}, arrow: () => 1, nested: { deep: true } };',
            'var legacy = function named() {};',
            'export default function () {}',
            'const { a, b: [c] } = { a: 1, b: [2] };',
            'abstract class Base { abstract run(): void; protected constructor() {} }',
        ].join('\n'),
    },
    {
        name: 'anonymous callbacks',
        language: 'typescript',
        fileName: 'file:///project/callbacks.ts',
        text: [
            "describe('suite', () => {",
            "    it('case', function () {",
            '        [1, 2].map((item) => item * 2);',
            '    });',
            '});',
            'const Klass = class { field = 1; };',
            '(function iife() { const hidden = 1; })();',
            'export const exported = { key: 1 };',
        ].join('\n'),
    },
    {
        name: 'syntax errors',
        language: 'typescript',
        fileName: 'file:///project/broken.ts',
        text: ['function broken( {', '    const x = ;', '    let s = "unterminated', '}', 'class Missing {', '    method() {', ''].join('\n'),
    },
    {
        name: 'error at end',
        language: 'typescript',
        fileName: 'file:///project/end.ts',
        text: 'const x = ',
    },
    {
        name: 'empty',
        language: 'typescript',
        fileName: 'file:///project/empty.ts',
        text: '',
    },
    {
        name: 'utf16 offsets',
        language: 'typescript',
        fileName: 'file:///project/unicode.ts',
        text: [
            'const \u{d55c}\u{ae00} = "\u{1f600}\u{1f600}";',
            'function \u{1d4bb}() {}',
            'class \u{dc} { m\u{e9}todo() {} }',
            'const e = "\u{1f600}" +;',
            'let \u{1f600} = 1;',
        ].join('\n'),
    },
    {
        name: 'untitled typescript',
        language: 'typescript',
        fileName: 'untitled:a1b2',
        text: ['function typed(a: number): string { return `${a}`; }', 'const broken = <;'].join('\n'),
    },
    {
        name: 'javascript file grammar',
        language: 'javascript',
        fileName: 'file:///project/main.js',
        text: [
            'function f(a: number): string { return a; }',
            'class A { x = 1; m() {} }',
            'interface I {}',
            'const g = (b?) => b;',
        ].join('\n'),
    },
    {
        name: 'javascript untitled grammar',
        language: 'javascript',
        fileName: 'untitled:c3d4',
        text: ['function f(a: number) { return a; }', 'enum E { A }'].join('\n'),
    },
    {
        name: 'javascript commonjs',
        language: 'javascript',
        fileName: 'file:///project/common.js',
        text: [
            'module.exports = { a() {} };',
            'exports.b = function () {};',
            'function C() { this.x = 1; }',
            'C.prototype.m = function () {};',
            'const { readFile } = require("fs");',
            'class D extends C { static s = 1; get g() { return 1; } }',
        ].join('\n'),
    },
    {
        name: 'javascript syntax errors',
        language: 'javascript',
        fileName: 'file:///project/broken.js',
        text: ['if (a {', '  return', '}', 'const = 1;'].join('\n'),
    },
]

const MESSAGE_CHAINS = [
    'plain message',
    { messageText: 'root', category: 1, code: 1 },
    {
        messageText: 'root',
        category: 1,
        code: 1,
        next: [
            { messageText: 'child one', category: 1, code: 2, next: [{ messageText: 'grandchild', category: 1, code: 3 }] },
            { messageText: 'child two', category: 1, code: 4 },
        ],
    },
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

const adapters = new Function(
    'typescriptDefaults',
    'libFileSet',
    'Uri',
    'editor',
    'MarkerTag',
    'MarkerSeverity',
    'Range',
    'languages',
    `${readFileSync(LANGUAGE_FEATURES, 'utf8').replace(/^import .*$/gm, '').replace(/^export \{[^\n]*\};$/m, '')}\nreturn { OutlineAdapter, DiagnosticsAdapter, flattenDiagnosticMessageText }`,
)({}, {}, {}, {}, MarkerTag, MarkerSeverity, {}, { SymbolKind })

const range = (value) => [value.startLineNumber, value.startColumn, value.endLineNumber, value.endColumn]

const symbolTree = (symbols) =>
    (symbols ?? []).map((symbol) => ({
        name: symbol.name,
        kind: symbol.kind,
        range: range(symbol.range),
        selection: range(symbol.selectionRange),
        children: symbolTree(symbol.children),
    }))

const rows = await Promise.all(
    CASES.map(async ({ name, language, fileName, text }) => {
        const mirror = new MirrorModel(URI.parse(fileName), text.split('\n'), '\n', 1)
        const worker = new TypeScriptWorker(
            { getMirrorModels: () => [{ uri: URI.parse(fileName), version: 1, getValue: () => text }] },
            { compilerOptions: COMPILER_OPTIONS[language], extraLibs: {}, inlayHintsOptions: {} },
        )
        const model = { uri: URI.parse(fileName), isDisposed: () => false, getPositionAt: (offset) => mirror.positionAt(offset) }
        const outline = await new adapters.OutlineAdapter(async () => worker).provideDocumentSymbols(model, undefined)
        const diagnosticsAdapter = Object.create(adapters.DiagnosticsAdapter.prototype)
        diagnosticsAdapter._libFiles = { getOrCreateModel: () => null }
        const diagnostics = await worker.getSyntacticDiagnostics(fileName)
        const markers = diagnostics.map((diagnostic) => {
            const marker = diagnosticsAdapter._convertDiagnostics(model, diagnostic)
            return {
                severity: marker.severity,
                range: range(marker),
                message: marker.message,
                code: marker.code,
                tags: marker.tags,
                related: marker.relatedInformation.length,
            }
        })
        return { name, language, fileName, text, symbols: symbolTree(outline), markers }
    }),
)

const caseLines = rows.map(
    ({ name, language, fileName, text, symbols, markers }) =>
        `    (${rustString(name)}, ${rustString(language)}, ${rustString(fileName)}, ${rustString(text)}, ${rustString(JSON.stringify(symbols))}, ${rustString(JSON.stringify(markers))}),`,
)
const flattenLines = MESSAGE_CHAINS.map(
    (chain) => `    (${rustString(JSON.stringify(chain))}, ${rustString(adapters.flattenDiagnosticMessageText(chain, '\n'))}),`,
)

writeFileSync(
    ORACLE_PATH,
    `const TYPESCRIPT_SERVICE_CASES: &[(&str, &str, &str, &str, &str, &str)] = &[\n${caseLines.join('\n')}\n];\n\nconst FLATTEN_MESSAGE_CASES: &[(&str, &str)] = &[\n${flattenLines.join('\n')}\n];\n`,
)
console.log(
    JSON.stringify({
        cases: rows.length,
        symbols: rows.map(({ name, symbols }) => [name, symbols.length]),
        markers: rows.map(({ name, markers }) => [name, markers.length, markers.reduce((total, marker) => total + marker.related, 0)]),
        flatten: MESSAGE_CHAINS.length,
    }),
)
process.exit(0)

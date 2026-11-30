import { TypeScriptWorker } from '/Users/hyunseokbyun/development/TAIDE/node_modules/monaco-editor/esm/vs/languages/features/typescript/tsWorker.js'
import { libFileSet } from '/Users/hyunseokbyun/development/TAIDE/node_modules/monaco-editor/esm/vs/languages/features/typescript/lib/lib.index.js'
import { MirrorModel } from '/Users/hyunseokbyun/development/TAIDE/node_modules/monaco-editor/esm/vs/editor/common/services/textModelSync/textModelSync.impl.js'
import { Range } from '/Users/hyunseokbyun/development/TAIDE/node_modules/monaco-editor/esm/vs/editor/common/core/range.js'
import { URI } from '/Users/hyunseokbyun/development/TAIDE/node_modules/monaco-editor/esm/vs/base/common/uri.js'
import {
    CompletionItemKind,
    CompletionItemTag,
    DocumentHighlightKind,
    MarkerSeverity,
    MarkerTag,
    SignatureHelpTriggerKind,
    SymbolKind,
} from '/Users/hyunseokbyun/development/TAIDE/node_modules/monaco-editor/esm/vs/editor/common/standalone/standaloneEnums.js'
import { readFileSync, writeFileSync } from 'node:fs'
import { fileURLToPath } from 'node:url'

const LANGUAGE_FEATURES = '/Users/hyunseokbyun/development/TAIDE/node_modules/monaco-editor/esm/vs/languages/features/typescript/languageFeatures.js'
const LANGUAGE_CONFIGURATION = '/Users/hyunseokbyun/development/TAIDE/node_modules/monaco-editor/esm/vs/languages/definitions/typescript/typescript.js'
const ORACLE_PATH = fileURLToPath(new URL('../../native/taide-native-app/tests/fixtures/typescript-navigation-oracle.rs', import.meta.url))
const PRINTABLE_ASCII_START = 0x20
const PRINTABLE_ASCII_END = 0x7e
const COMPILER_OPTIONS = {
    typescript: { allowNonTsExtensions: true, target: 99 },
    javascript: { allowNonTsExtensions: true, allowJs: true, target: 99 },
}

const FILES = [
    {
        language: 'typescript',
        fileName: 'file:///project/shapes.ts',
        text: [
            '/**',
            ' * Adds two numbers.',
            ' * @param left the first value',
            ' * @param right the second value',
            ' * @returns the sum',
            ' * @deprecated use plus',
            ' */',
            'function add(left: number, right: number): number { return left + right; }',
            'function pick(value: string): string;',
            '/** Numeric pick. */',
            'function pick(value: number, flag?: boolean): number;',
            'function pick(value: string | number, flag?: boolean): string | number { return value; }',
            'class Point {',
            '    constructor(public x: number, public y: number) {}',
            '    /** Distance from the origin. */',
            '    get length(): number { return Math.hypot(this.x, this.y); }',
            '    scale(by: number): Point { return new Point(this.x * by, this.y * by); }',
            '    /** @deprecated */',
            '    old(): void {}',
            '}',
            "const \u{d55c}\u{ae00} = '\u{1f600}';",
            "type Mode = 'alpha' | 'beta';",
            '',
        ].join('\n'),
    },
    {
        language: 'typescript',
        fileName: 'file:///project/main.ts',
        text: [
            'const anchor = new Point(1, 2);',
            'anchor.;',
            'let total = add(1, 2);',
            'total = add(total, pick(3, true));',
            'const label = `${\u{d55c}\u{ae00}}${anchor.length}`;',
            'console.log(label, Math.max(1, 2));',
            "const mode: Mode = 'al';",
            'const grouped = (1 + 2);',
            '',
        ].join('\n'),
    },
    {
        language: 'typescript',
        fileName: 'untitled:t1',
        text: ['function twice(value: number) { return value.toFixed(2); }', 'twice(4);', ''].join('\n'),
    },
    {
        language: 'javascript',
        fileName: 'file:///project/app.js',
        text: ['/** @param {number} a the input */', 'function triple(a) { return a * 3; }', 'triple(', '[1, 2].', ''].join('\n'),
    },
]

const at = (fileName, needle, delta = needle.length) => {
    const file = FILES.find((candidate) => candidate.fileName === fileName)
    const index = file.text.indexOf(needle)
    if (index < 0) throw new Error(`missing ${needle} in ${fileName}`)
    return index + delta
}

const MAIN = 'file:///project/main.ts'
const SHAPES = 'file:///project/shapes.ts'
const UNTITLED = 'untitled:t1'
const SCRIPT = 'file:///project/app.js'
const TRIGGER = SignatureHelpTriggerKind.TriggerCharacter
const CONTENT = SignatureHelpTriggerKind.ContentChange
const INVOKE = SignatureHelpTriggerKind.Invoke

const CASES = [
    { name: 'member completion', op: 'completion', file: MAIN, offset: at(MAIN, 'anchor.;', 7) },
    { name: 'global completion with prefix', op: 'completion', file: MAIN, offset: at(MAIN, 'let total = ad', 14) },
    { name: 'string literal completion', op: 'completion', file: MAIN, offset: at(MAIN, "'al", 3) },
    { name: 'deprecated member detail', op: 'details', file: MAIN, offset: at(MAIN, 'anchor.;', 7), argument: 'old' },
    { name: 'getter detail', op: 'details', file: MAIN, offset: at(MAIN, 'anchor.;', 7), argument: 'length' },
    { name: 'method detail', op: 'details', file: MAIN, offset: at(MAIN, 'anchor.;', 7), argument: 'scale' },
    { name: 'function detail with tags', op: 'details', file: MAIN, offset: at(MAIN, 'let total = ad', 14), argument: 'add' },
    { name: 'keyword detail', op: 'details', file: MAIN, offset: at(MAIN, 'let total = ad', 14), argument: 'async' },
    { name: 'missing detail', op: 'details', file: MAIN, offset: at(MAIN, 'let total = ad', 14), argument: 'notAName' },
    { name: 'signature typed open', op: 'signature', file: MAIN, offset: at(MAIN, 'add(1', 4), argument: { triggerKind: TRIGGER, triggerCharacter: '(', isRetrigger: false } },
    { name: 'signature typed comma', op: 'signature', file: MAIN, offset: at(MAIN, 'add(total,', 10), argument: { triggerKind: TRIGGER, triggerCharacter: ',', isRetrigger: false } },
    { name: 'signature overload retrigger', op: 'signature', file: MAIN, offset: at(MAIN, 'pick(3,', 7), argument: { triggerKind: TRIGGER, triggerCharacter: ',', isRetrigger: true } },
    { name: 'signature content change', op: 'signature', file: MAIN, offset: at(MAIN, 'pick(3', 6), argument: { triggerKind: CONTENT, isRetrigger: true } },
    { name: 'signature invoked outside call', op: 'signature', file: MAIN, offset: at(MAIN, 'const anchor', 2), argument: { triggerKind: INVOKE, isRetrigger: false } },
    { name: 'signature typed paren in grouping', op: 'signature', file: MAIN, offset: at(MAIN, 'grouped = (', 11), argument: { triggerKind: TRIGGER, triggerCharacter: '(', isRetrigger: false } },
    { name: 'hover function with tags', op: 'hover', file: MAIN, offset: at(MAIN, 'add(1', 1) },
    { name: 'hover unicode constant', op: 'hover', file: MAIN, offset: at(MAIN, '${\u{d55c}', 3) },
    { name: 'hover getter', op: 'hover', file: MAIN, offset: at(MAIN, 'anchor.length', 9) },
    { name: 'hover keyword', op: 'hover', file: MAIN, offset: at(MAIN, 'const anchor', 1) },
    { name: 'hover whitespace', op: 'hover', file: MAIN, offset: at(MAIN, 'anchor = ', 7) },
    { name: 'highlights written and read', op: 'highlights', file: MAIN, offset: at(MAIN, 'let total', 5) },
    { name: 'highlights property', op: 'highlights', file: SHAPES, offset: at(SHAPES, 'this.x *', 6) },
    { name: 'highlights none', op: 'highlights', file: MAIN, offset: at(MAIN, 'anchor = ', 7) },
    { name: 'definition cross file', op: 'definition', file: MAIN, offset: at(MAIN, 'add(1', 1) },
    { name: 'definition overloads', op: 'definition', file: MAIN, offset: at(MAIN, 'pick(3', 1) },
    { name: 'definition same file', op: 'definition', file: MAIN, offset: at(MAIN, 'anchor.length', 2) },
    { name: 'definition lib', op: 'definition', file: MAIN, offset: at(MAIN, 'Math.max', 6) },
    { name: 'definition none', op: 'definition', file: MAIN, offset: at(MAIN, 'anchor = ', 7) },
    { name: 'references cross file', op: 'references', file: SHAPES, offset: at(SHAPES, 'function add', 10) },
    { name: 'references same file', op: 'references', file: MAIN, offset: at(MAIN, 'let total', 5) },
    { name: 'untitled hover', op: 'hover', file: UNTITLED, offset: at(UNTITLED, 'twice(4', 1) },
    { name: 'untitled completion', op: 'completion', file: UNTITLED, offset: at(UNTITLED, 'value.to', 8) },
    { name: 'javascript member completion', op: 'completion', file: SCRIPT, offset: at(SCRIPT, '[1, 2].', 7) },
    { name: 'javascript signature', op: 'signature', file: SCRIPT, offset: at(SCRIPT, 'triple(\n', 7), argument: { triggerKind: TRIGGER, triggerCharacter: '(', isRetrigger: false } },
    { name: 'javascript hover', op: 'hover', file: SCRIPT, offset: at(SCRIPT, 'triple(\n', 1) },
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

const wordPattern = new Function(`return ${readFileSync(LANGUAGE_CONFIGURATION, 'utf8').match(/wordPattern: (\/.*\/g),/)[1]}`)()

const mirrors = new Map(FILES.map((file) => [file.fileName, new MirrorModel(URI.parse(file.fileName), file.text.split('\n'), '\n', 1)]))

const fakeModel = (uri, mirror, lib) => ({
    uri,
    lib,
    isDisposed: () => false,
    getOffsetAt: (position) => mirror.offsetAt(position),
    getPositionAt: (offset) => mirror.positionAt(offset),
    getWordUntilPosition: (position) => {
        const word = mirror.getWordAtPosition(position, wordPattern)
        if (!word) return { word: '', startColumn: position.column, endColumn: position.column }
        return { startColumn: word.startColumn, endColumn: position.column }
    },
})

const models = new Map(FILES.map((file) => [URI.parse(file.fileName).toString(), fakeModel(URI.parse(file.fileName), mirrors.get(file.fileName), false)]))

const editorApi = {
    getModel: (uri) => models.get(uri.toString()) ?? null,
    createModel: (text, _language, uri) => {
        const model = fakeModel(uri, new MirrorModel(uri, text.split(/\r\n|\r|\n/), '\n', 1), true)
        models.set(uri.toString(), model)
        return model
    },
}

const adapters = new Function(
    'typescriptDefaults',
    'libFileSet',
    'Uri',
    'editor',
    'MarkerTag',
    'MarkerSeverity',
    'Range',
    'languages',
    `${readFileSync(LANGUAGE_FEATURES, 'utf8').replace(/^import .*$/gm, '').replace(/^export \{[^\n]*\};$/m, '')}\nreturn { SuggestAdapter, SignatureHelpAdapter, QuickInfoAdapter, DocumentHighlightAdapter, DefinitionAdapter, ReferenceAdapter, LibFiles }`,
)({ getExtraLibs: () => ({}) }, libFileSet, URI, editorApi, MarkerTag, MarkerSeverity, Range, {
    CompletionItemKind,
    CompletionItemTag,
    DocumentHighlightKind,
    SignatureHelpTriggerKind,
    SymbolKind,
})

const workers = Object.fromEntries(
    Object.entries(COMPILER_OPTIONS).map(([language, compilerOptions]) => [
        language,
        new TypeScriptWorker(
            {
                getMirrorModels: () =>
                    FILES.filter((file) => file.language === language).map((file) => ({
                        uri: URI.parse(file.fileName),
                        version: 1,
                        getValue: () => file.text,
                    })),
            },
            { compilerOptions, extraLibs: {}, inlayHintsOptions: {} },
        ),
    ]),
)

const range = (value) => [value.startLineNumber, value.startColumn, value.endLineNumber, value.endColumn]
const markdown = (value) => value?.value ?? null

const run = async ({ op, file, offset, argument }) => {
    const language = FILES.find((candidate) => candidate.fileName === file).language
    const worker = async () => workers[language]
    const model = models.get(URI.parse(file).toString())
    const position = model.getPositionAt(offset)
    const libFiles = new adapters.LibFiles(worker)
    if (op === 'completion') {
        const adapter = new adapters.SuggestAdapter(worker)
        const result = await adapter.provideCompletionItems(model, position, {}, undefined)
        const word = model.getWordUntilPosition(position)
        return {
            word: [position.lineNumber, word.startColumn, position.lineNumber, word.endColumn],
            result: result
                ? result.suggestions.map((suggestion) => [suggestion.label, suggestion.kind, suggestion.sortText, suggestion.insertText, suggestion.tags, range(suggestion.range)])
                : null,
        }
    }
    if (op === 'details') {
        const adapter = new adapters.SuggestAdapter(worker)
        const item = { uri: model.uri, position, offset, label: argument }
        const resolved = await adapter.resolveCompletionItem(item, undefined)
        if (resolved === item) return { result: null }
        return { result: { label: resolved.label, kind: resolved.kind, detail: resolved.detail, documentation: resolved.documentation.value } }
    }
    if (op === 'signature') {
        const adapter = new adapters.SignatureHelpAdapter(worker)
        const result = await adapter.provideSignatureHelp(model, position, undefined, argument)
        if (!result) return { result: null }
        return {
            result: {
                activeSignature: result.value.activeSignature,
                activeParameter: result.value.activeParameter,
                signatures: result.value.signatures.map((signature) => ({
                    label: signature.label,
                    documentation: markdown(signature.documentation),
                    parameters: signature.parameters.map((parameter) => ({ label: parameter.label, documentation: markdown(parameter.documentation) })),
                })),
            },
        }
    }
    if (op === 'hover') {
        const adapter = new adapters.QuickInfoAdapter(worker)
        const result = await adapter.provideHover(model, position, undefined)
        if (!result) return { result: null }
        return { result: { range: range(result.range), contents: result.contents.map((content) => content.value) } }
    }
    if (op === 'highlights') {
        const adapter = new adapters.DocumentHighlightAdapter(worker)
        const result = await adapter.provideDocumentHighlights(model, position, undefined)
        return { result: result ? result.map((highlight) => ({ range: range(highlight.range), kind: highlight.kind })) : null }
    }
    const adapter = op === 'definition' ? new adapters.DefinitionAdapter(libFiles, worker) : new adapters.ReferenceAdapter(libFiles, worker)
    const result = op === 'definition' ? await adapter.provideDefinition(model, position, undefined) : await adapter.provideReferences(model, position, {}, undefined)
    return {
        result: result
            ? result.map((location) => ({ uri: location.uri.toString(), range: range(location.range), lib: models.get(location.uri.toString())?.lib ?? false }))
            : null,
    }
}

const rows = []
for (const testCase of CASES) {
    const language = FILES.find((candidate) => candidate.fileName === testCase.file).language
    const outcome = await run(testCase)
    rows.push({ ...testCase, language, ...outcome })
}

const fileLines = FILES.map(({ language, fileName, text }) => `    (${rustString(language)}, ${rustString(fileName)}, ${rustString(text)}),`)
const caseLines = rows.map(
    ({ name, op, language, file, offset, argument, word, result }) =>
        `    (${rustString(name)}, ${rustString(op)}, ${rustString(language)}, ${rustString(file)}, ${offset}, ${rustString(JSON.stringify({ argument: argument ?? null, word: word ?? null }))}, ${rustString(JSON.stringify(result))}),`,
)

writeFileSync(
    ORACLE_PATH,
    `const TYPESCRIPT_NAVIGATION_FILES: &[(&str, &str, &str)] = &[\n${fileLines.join('\n')}\n];\n\nconst TYPESCRIPT_NAVIGATION_CASES: &[(&str, &str, &str, &str, usize, &str, &str)] = &[\n${caseLines.join('\n')}\n];\n`,
)
console.log(
    JSON.stringify(
        rows.map(({ name, result }) => [name, Array.isArray(result) ? result.length : result === null ? 'null' : Array.isArray(result?.signatures) ? result.signatures.length : 'object']),
    ),
)
process.exit(0)

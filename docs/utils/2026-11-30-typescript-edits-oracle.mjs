import { TypeScriptWorker } from '/Users/hyunseokbyun/development/TAIDE/node_modules/monaco-editor/esm/vs/languages/features/typescript/tsWorker.js'
import { libFileSet } from '/Users/hyunseokbyun/development/TAIDE/node_modules/monaco-editor/esm/vs/languages/features/typescript/lib/lib.index.js'
import { MirrorModel } from '/Users/hyunseokbyun/development/TAIDE/node_modules/monaco-editor/esm/vs/editor/common/services/textModelSync/textModelSync.impl.js'
import { Range } from '/Users/hyunseokbyun/development/TAIDE/node_modules/monaco-editor/esm/vs/editor/common/core/range.js'
import { URI } from '/Users/hyunseokbyun/development/TAIDE/node_modules/monaco-editor/esm/vs/base/common/uri.js'
import { InlayHintKind, MarkerSeverity, MarkerTag, SymbolKind } from '/Users/hyunseokbyun/development/TAIDE/node_modules/monaco-editor/esm/vs/editor/common/standalone/standaloneEnums.js'
import { readFileSync, writeFileSync } from 'node:fs'
import { fileURLToPath } from 'node:url'

const LANGUAGE_FEATURES = '/Users/hyunseokbyun/development/TAIDE/node_modules/monaco-editor/esm/vs/languages/features/typescript/languageFeatures.js'
const ORACLE_PATH = fileURLToPath(new URL('../../native/taide-native-app/tests/fixtures/typescript-edits-oracle.rs', import.meta.url))
const PRINTABLE_ASCII_START = 0x20
const PRINTABLE_ASCII_END = 0x7e
const SPACES = { tabSize: 4, insertSpaces: true }
const TABS = { tabSize: 2, insertSpaces: false }
const COMPILER_OPTIONS = {
    typescript: { allowNonTsExtensions: true, target: 99 },
    javascript: { allowNonTsExtensions: true, allowJs: true, target: 99 },
}

const FILES = [
    {
        language: 'typescript',
        fileName: 'file:///project/shapes.ts',
        text: ['function add(left: number, right: number): number { return left + right; }', 'class Point {', '    constructor(public x: number, public y: number) {}', '}', ''].join('\n'),
    },
    {
        language: 'typescript',
        fileName: 'file:///project/main.ts',
        text: [
            'let total = add(1, 2);',
            'function   messy ( a:number,b:string ){',
            'if(a>1){return b}',
            '      const   c=[1,2 ,3];',
            '}',
            "const \u{d55c}\u{ae00}={ name:'\u{1f600}' , size :total};",
            'const parsed = Math.max(total, add(3, 4));',
            'let x=1;',
            'if(x){x++}',
            'const  spaced  =  2;',
            '',
        ].join('\n'),
    },
    {
        language: 'typescript',
        fileName: 'file:///project/fix.ts',
        text: ['const value = { a: 1; b: 2 };', 'const list = [1, 2];', ''].join('\n'),
    },
    {
        language: 'typescript',
        fileName: 'untitled:t1',
        text: ['function twice(value: number) { return value * 2; }', 'twice( 4 );', ''].join('\n'),
    },
    {
        language: 'javascript',
        fileName: 'file:///project/app.js',
        text: ['function triple(a){return a*3}', 'triple( 2 );', ''].join('\n'),
    },
]

const text = (fileName) => FILES.find((file) => file.fileName === fileName).text

const at = (fileName, needle, delta = needle.length) => {
    const index = text(fileName).indexOf(needle)
    if (index < 0) throw new Error(`missing ${needle} in ${fileName}`)
    return index + delta
}

const MAIN = 'file:///project/main.ts'
const FIX = 'file:///project/fix.ts'
const UNTITLED = 'untitled:t1'
const SCRIPT = 'file:///project/app.js'

const CASES = [
    { name: 'document format', op: 'format', file: MAIN, offset: 0, argument: { end: text(MAIN).length, ...SPACES } },
    { name: 'document format with tabs', op: 'format', file: MAIN, offset: 0, argument: { end: text(MAIN).length, ...TABS } },
    { name: 'range format', op: 'format', file: MAIN, offset: at(MAIN, 'if(a>1)', 0), argument: { end: at(MAIN, 'return b}'), ...SPACES } },
    { name: 'range format inside line', op: 'format', file: MAIN, offset: at(MAIN, 'c=[', 0), argument: { end: at(MAIN, '2 ,3'), ...SPACES } },
    { name: 'on type semicolon', op: 'onType', file: MAIN, offset: at(MAIN, 'let x=1;'), argument: { character: ';', ...SPACES } },
    { name: 'on type closing brace', op: 'onType', file: MAIN, offset: at(MAIN, 'if(x){x++}'), argument: { character: '}', ...SPACES } },
    { name: 'on type new line', op: 'onType', file: MAIN, offset: at(MAIN, 'spaced  =  2;\n'), argument: { character: '\n', ...SPACES } },
    { name: 'on type unicode statement', op: 'onType', file: MAIN, offset: at(MAIN, 'size :total};'), argument: { character: ';', ...TABS } },
    { name: 'javascript document format', op: 'format', file: SCRIPT, offset: 0, argument: { end: text(SCRIPT).length, ...SPACES } },
    { name: 'javascript on type closing brace', op: 'onType', file: SCRIPT, offset: at(SCRIPT, 'a*3}'), argument: { character: '}', ...SPACES } },
    { name: 'untitled document format', op: 'format', file: UNTITLED, offset: 0, argument: { end: text(UNTITLED).length, ...TABS } },
    { name: 'rename across files', op: 'rename', file: MAIN, offset: at(MAIN, 'add(1', 1), argument: { name: 'plus' } },
    { name: 'rename unicode constant', op: 'rename', file: MAIN, offset: at(MAIN, '\u{d55c}\u{ae00}=', 1), argument: { name: 'card' } },
    { name: 'rename untitled parameter', op: 'rename', file: UNTITLED, offset: at(UNTITLED, 'value *', 1), argument: { name: 'input' } },
    { name: 'rename from declaration keyword', op: 'rename', file: MAIN, offset: at(MAIN, 'let total', 1), argument: { name: 'sum' } },
    { name: 'rename literal rejected', op: 'rename', file: MAIN, offset: at(MAIN, 'add(1', 4), argument: { name: 'one' } },
    { name: 'rename lib rejected', op: 'rename', file: MAIN, offset: at(MAIN, 'Math.max', 1), argument: { name: 'M' } },
    { name: 'javascript rename', op: 'rename', file: SCRIPT, offset: at(SCRIPT, 'triple(a', 1), argument: { name: 'thrice' } },
    { name: 'code action on marker', op: 'codeAction', file: FIX, offset: at(FIX, '1;', 1), argument: { end: at(FIX, '1;', 2), ...SPACES } },
    { name: 'code action at marker start', op: 'codeAction', file: FIX, offset: at(FIX, '1;', 1), argument: { end: at(FIX, '1;', 1), ...SPACES } },
    { name: 'code action at marker end', op: 'codeAction', file: FIX, offset: at(FIX, '1;', 2), argument: { end: at(FIX, '1;', 2), ...SPACES } },
    { name: 'code action away from marker', op: 'codeAction', file: FIX, offset: 0, argument: { end: 0, ...SPACES } },
    { name: 'code action without markers', op: 'codeAction', file: MAIN, offset: 0, argument: { end: 0, ...SPACES } },
    { name: 'inlay hints', op: 'inlayHints', file: MAIN, offset: 0, argument: { end: text(MAIN).length } },
    { name: 'javascript inlay hints', op: 'inlayHints', file: SCRIPT, offset: 0, argument: { end: text(SCRIPT).length } },
]

const rustString = (value) =>
    '"' +
    Array.from(value)
        .map((character) => {
            const code = character.codePointAt(0)
            if (character === '"') return '\\"'
            if (character === '\\') return '\\\\'
            if (code >= PRINTABLE_ASCII_START && code <= PRINTABLE_ASCII_END) return character
            return `\\u{${code.toString(16)}}`
        })
        .join('') +
    '"'

const mirrors = new Map(FILES.map((file) => [file.fileName, new MirrorModel(URI.parse(file.fileName), file.text.split('\n'), '\n', 1)]))

const fakeModel = (uri, mirror, lib) => ({
    uri,
    lib,
    isDisposed: () => false,
    getOffsetAt: (position) => mirror.offsetAt(position),
    getPositionAt: (offset) => mirror.positionAt(offset),
})

const models = new Map(FILES.map((file) => [URI.parse(file.fileName).toString(), fakeModel(URI.parse(file.fileName), mirrors.get(file.fileName), false)]))

const editorApi = {
    getModel: (uri) => models.get(uri.toString()) ?? null,
    createModel: (value, _language, uri) => {
        const model = fakeModel(uri, new MirrorModel(uri, value.split(/\r\n|\r|\n/), '\n', 1), true)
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
    `${readFileSync(LANGUAGE_FEATURES, 'utf8').replace(/^import .*$/gm, '').replace(/^export \{[^\n]*\};$/m, '')}\nreturn { FormatAdapter, FormatOnTypeAdapter, RenameAdapter, CodeActionAdaptor, InlayHintsAdapter, DiagnosticsAdapter, LibFiles }`,
)({ getExtraLibs: () => ({}) }, libFileSet, URI, editorApi, MarkerTag, MarkerSeverity, Range, { InlayHintKind, SymbolKind })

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
const textEdits = (edits) => (edits ? edits.map((edit) => ({ range: range(edit.range), text: edit.text })) : null)

const markersOf = async (worker, file, model) => {
    const diagnosticsAdapter = Object.create(adapters.DiagnosticsAdapter.prototype)
    diagnosticsAdapter._libFiles = { getOrCreateModel: () => null }
    const diagnostics = await worker.getSyntacticDiagnostics(file)
    return diagnostics.map((diagnostic) => diagnosticsAdapter._convertDiagnostics(model, diagnostic))
}

const run = async ({ op, file, offset, argument }) => {
    const language = FILES.find((candidate) => candidate.fileName === file).language
    const worker = async () => workers[language]
    const model = models.get(URI.parse(file).toString())
    const position = model.getPositionAt(offset)
    const span = () => Range.fromPositions(position, model.getPositionAt(argument.end))
    if (op === 'format') {
        const edits = await new adapters.FormatAdapter(worker).provideDocumentRangeFormattingEdits(model, span(), argument, undefined)
        return textEdits(edits)
    }
    if (op === 'onType') {
        const edits = await new adapters.FormatOnTypeAdapter(worker).provideOnTypeFormattingEdits(model, position, argument.character, argument, undefined)
        return textEdits(edits)
    }
    if (op === 'rename') {
        const adapter = new adapters.RenameAdapter(new adapters.LibFiles(worker), worker)
        const result = await adapter.provideRenameEdits(model, position, argument.name, undefined)
        if (!result) return null
        if (result.rejectReason !== undefined) return { rejectReason: result.rejectReason }
        return { edits: result.edits.map((edit) => ({ uri: edit.resource.toString(), range: range(edit.textEdit.range), text: edit.textEdit.text })) }
    }
    if (op === 'codeAction') {
        const requested = span()
        const markers = await markersOf(workers[language], file, { ...model, getOptions: () => argument })
        const touching = markers.filter((marker) => Range.areIntersectingOrTouching(marker, requested))
        const adapter = new adapters.CodeActionAdaptor(worker)
        const result = await adapter.provideCodeActions({ ...model, getOptions: () => argument }, requested, { markers: touching, only: undefined, trigger: 1 }, undefined)
        return {
            markers: markers.map(range),
            actions: result.actions.map((action) => ({
                title: action.title,
                kind: action.kind,
                edits: action.edit.edits.map((edit) => ({ uri: edit.resource.toString(), range: range(edit.textEdit.range), text: edit.textEdit.text })),
            })),
        }
    }
    const result = await new adapters.InlayHintsAdapter(worker).provideInlayHints(model, span(), undefined)
    return result.hints.map((hint) => ({ label: hint.label, position: [hint.position.lineNumber, hint.position.column], kind: hint.kind }))
}

const rows = []
for (const testCase of CASES) {
    rows.push({ ...testCase, result: await run(testCase) })
}

const fileLines = FILES.map(({ language, fileName, text: value }) => `    (${rustString(language)}, ${rustString(fileName)}, ${rustString(value)}),`)
const caseLines = rows.map(
    ({ name, op, file, offset, argument, result }) =>
        `    (${rustString(name)}, ${rustString(op)}, ${rustString(file)}, ${offset}, ${rustString(JSON.stringify(argument))}, ${rustString(JSON.stringify(result))}),`,
)

writeFileSync(
    ORACLE_PATH,
    `const TYPESCRIPT_EDITS_FILES: &[(&str, &str, &str)] = &[\n${fileLines.join('\n')}\n];\n\nconst TYPESCRIPT_EDITS_CASES: &[(&str, &str, &str, usize, &str, &str)] = &[\n${caseLines.join('\n')}\n];\n`,
)
console.log(JSON.stringify(rows.map(({ name, result }) => [name, result])))
process.exit(0)

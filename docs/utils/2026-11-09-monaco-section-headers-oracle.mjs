import { findSectionHeaders } from '/Users/hyunseokbyun/development/TAIDE/node_modules/monaco-editor/esm/vs/editor/common/services/findSectionHeaders.js'

const MARK_REGEX = '\\bMARK:\\s*(?<separator>-?)\\s*(?<label>.*)$'
const REGION_START = /^\/\/ #region/
const CHUNK_BOUNDARY_LINES = 102
const CHUNK_MARK_LINE = 96
const CHUNK_LAST_LINE = 99

const model = (text) => {
    const lines = text.split(/\r\n|\r|\n/)
    return { getLineCount: () => lines.length, getLineContent: (lineNumber) => lines[lineNumber - 1] }
}

const options = (hasMarkers) => ({
    foldingRules: hasMarkers ? { markers: { start: REGION_START, end: /^\/\/ #endregion/ } } : undefined,
    findMarkSectionHeaders: true,
    findRegionSectionHeaders: true,
    markSectionHeaderRegex: MARK_REGEX,
})

const summary = (headers) =>
    headers.map((header) => [
        header.range.startLineNumber - 1,
        header.range.endLineNumber - 1,
        header.text,
        header.hasSeparatorLine,
        header.shouldBeInComments,
    ])

const CASES = {
    mixed: [
        [
            '// #region Foo',
            '// #region -',
            '// #region',
            '// MARK: - Bar',
            '// MARK: Baz',
            '// MARK: - Qux',
            '// MARK:',
            '',
            'fn x()',
            'XMARK: no',
            '// MARK:Tail  ',
            '// MARK: -',
        ].join('\n'),
        true,
    ],
    crlfWithoutMarkers: ['// MARK: A\r\n// MARK: B\r\n// #region C', false],
    crlfWithMarkers: ['// MARK: A\r\n// MARK: B\r\n// #region C', true],
    chunkBoundary: [
        Array.from({ length: CHUNK_BOUNDARY_LINES }, (_, line) => {
            if (line === CHUNK_MARK_LINE) return '// MARK: A'
            if (line === CHUNK_LAST_LINE) return '// MARK:'
            if (line === CHUNK_LAST_LINE + 1) return 'Label'
            return 'x'
        }).join('\n'),
        false,
    ],
}

const result = Object.fromEntries(
    Object.entries(CASES).map(([name, [text, hasMarkers]]) => [name, summary(findSectionHeaders(model(text), options(hasMarkers)))]),
)
console.log(JSON.stringify(result))
process.exit(0)

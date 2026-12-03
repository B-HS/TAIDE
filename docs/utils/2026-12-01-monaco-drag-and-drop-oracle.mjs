import { DragAndDropCommand } from '/Users/hyunseokbyun/development/TAIDE/node_modules/monaco-editor/esm/vs/editor/contrib/dnd/browser/dragAndDropCommand.js'
import { Position } from '/Users/hyunseokbyun/development/TAIDE/node_modules/monaco-editor/esm/vs/editor/common/core/position.js'
import { Selection } from '/Users/hyunseokbyun/development/TAIDE/node_modules/monaco-editor/esm/vs/editor/common/core/selection.js'
import { writeFileSync } from 'node:fs'
import { fileURLToPath } from 'node:url'

const ROOT = fileURLToPath(new URL('../../native/taide-native-editor', import.meta.url))
const ORACLE_PATH = `${ROOT}/tests/fixtures/drag-and-drop-oracle.rs`
const PRINTABLE_ASCII_START = 0x20
const PRINTABLE_ASCII_END = 0x7e
const LINE_BREAK = '\n'

const TEXT = 'abc def\nghi jkl\nmno pqr'
const WIDE_TEXT = '가나 다라\n마바 사아'

const CASES = [
    [TEXT, 4, 7, 1, false],
    [TEXT, 4, 7, 0, false],
    [TEXT, 4, 7, 10, false],
    [TEXT, 4, 7, 23, false],
    [TEXT, 7, 4, 13, false],
    [TEXT, 4, 11, 1, false],
    [TEXT, 4, 11, 13, false],
    [TEXT, 4, 11, 15, false],
    [TEXT, 4, 11, 18, false],
    [TEXT, 11, 4, 20, false],
    [TEXT, 12, 15, 2, false],
    [TEXT, 12, 15, 9, false],
    [TEXT, 12, 15, 5, false],
    [TEXT, 12, 22, 3, false],
    [TEXT, 12, 22, 8, false],
    [TEXT, 0, 15, 20, false],
    [TEXT, 4, 7, 4, true],
    [TEXT, 4, 7, 7, true],
    [TEXT, 4, 7, 1, true],
    [TEXT, 4, 7, 20, true],
    [TEXT, 4, 11, 4, true],
    [TEXT, 4, 11, 11, true],
    [TEXT, 4, 11, 18, true],
    [TEXT, 12, 15, 2, true],
    [WIDE_TEXT, 0, 6, 10, false],
    [WIDE_TEXT, 7, 13, 24, false],
    [WIDE_TEXT, 7, 21, 3, false],
    [WIDE_TEXT, 14, 20, 7, true],
]

const lines = (text) => text.split(LINE_BREAK)

const utf16Offset = (text, byte) => Buffer.from(text).subarray(0, byte).toString().length

const byteOffset = (text, offset) => Buffer.byteLength(text.slice(0, offset))

const position = (text, byte) => {
    const before = text.slice(0, utf16Offset(text, byte)).split(LINE_BREAK)
    return new Position(before.length, before[before.length - 1].length + 1)
}

const offsetOf = (text, lineNumber, column) =>
    byteOffset(
        text,
        lines(text)
            .slice(0, lineNumber - 1)
            .reduce((sum, line) => sum + line.length + LINE_BREAK.length, 0) +
            column -
            1,
    )

const model = (text) => ({
    getValueInRange: (range) => {
        const start = utf16Offset(text, offsetOf(text, range.startLineNumber, range.startColumn))
        const end = utf16Offset(text, offsetOf(text, range.endLineNumber, range.endColumn))
        return text.slice(start, end)
    },
})

const run = ([text, anchor, head, target, copy]) => {
    const from = position(text, anchor)
    const to = position(text, head)
    const selection = new Selection(from.lineNumber, from.column, to.lineNumber, to.column)
    const command = new DragAndDropCommand(selection, position(text, target), copy)
    const operations = []
    command.getEditOperations(model(text), {
        addEditOperation: (range, value) =>
            operations.push({
                start: offsetOf(text, range.startLineNumber, range.startColumn),
                end: offsetOf(text, range.endLineNumber, range.endColumn),
                value: value ?? '',
            }),
    })
    const bytes = Buffer.from(text)
    const result = operations
        .toSorted((left, right) => right.start - left.start)
        .reduce(
            (current, operation) =>
                Buffer.concat([current.subarray(0, operation.start), Buffer.from(operation.value), current.subarray(operation.end)]),
            bytes,
        )
        .toString()
    const after = command.computeCursorState(null, null)
    return {
        result,
        anchor: offsetOf(result, after.selectionStartLineNumber, after.selectionStartColumn),
        head: offsetOf(result, after.positionLineNumber, after.positionColumn),
    }
}

const rustString = (text) =>
    '"' +
    Array.from(text)
        .map((character) => {
            const code = character.codePointAt(0)
            if (character === '"') return '\\"'
            if (character === '\\') return '\\\\'
            if (character === LINE_BREAK) return '\\n'
            if (code >= PRINTABLE_ASCII_START && code <= PRINTABLE_ASCII_END) return character
            return `\\u{${code.toString(16)}}`
        })
        .join('') +
    '"'

const rows = CASES.map((input) => {
    const [text, anchor, head, target, copy] = input
    const output = run(input)
    return `    (${rustString(text)}, (${anchor}, ${head}), ${target}, ${copy}, ${rustString(output.result)}, (${output.anchor}, ${output.head})),`
})

writeFileSync(
    ORACLE_PATH,
    `type DragAndDropCase = (\n    &'static str,\n    (usize, usize),\n    usize,\n    bool,\n    &'static str,\n    (usize, usize),\n);\nconst DRAG_AND_DROP_CASES: &[DragAndDropCase] = &[\n${rows.join('\n')}\n];\n`,
)
console.log(JSON.stringify({ cases: rows.length }))

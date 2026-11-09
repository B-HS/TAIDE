import { writeFileSync } from 'node:fs'
import { resolve } from 'node:path'
import { fileURLToPath } from 'node:url'

const NODE_MODULES = process.argv[2] ?? resolve(import.meta.dir, '../../node_modules')
const MONACO_DIFF = resolve(NODE_MODULES, 'monaco-editor/esm/vs/editor/common/diff/defaultLinesDiffComputer')
const { DefaultLinesDiffComputer } = await import(resolve(MONACO_DIFF, 'defaultLinesDiffComputer.js'))
const { InfiniteTimeout, SequenceDiff } = await import(resolve(MONACO_DIFF, 'algorithms/diffAlgorithm.js'))
const { OffsetRange } = await import(resolve(NODE_MODULES, 'monaco-editor/esm/vs/editor/common/core/ranges/offsetRange.js'))

const OUTPUT = fileURLToPath(new URL('../../native/taide-native-editor/tests/fixtures/diff-refine-reference.tsv', import.meta.url))
const SEED = 0x5eed1234
const SHORT_CASES = 260
const LONG_CASES = 40
const SHORT_LINES = 6
const SHORT_TOKENS = 6
const LONG_LINES = 12
const LONG_TOKENS = 40
const EDITS = 4
const UINT32 = 0x100000000
const TOKENS = ['foo', 'bar', 'Baz', 'qux1', 'value', 'Total', ' ', '  ', '\t', '(', ')', ',', ';', '.', '=', '가', '나다', '\u{1f600}', 'x', 'y', '_', '-', '{', '}', '42', 'fooBar']

const computer = new DefaultLinesDiffComputer()

const random = (() => {
    let state = SEED
    return () => {
        state = (state + 0x6d2b79f5) | 0
        let t = Math.imul(state ^ (state >>> 15), 1 | state)
        t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t
        return ((t ^ (t >>> 14)) >>> 0) / UINT32
    }
})()
const pick = (items) => items[Math.floor(random() * items.length)]
const integer = (limit) => Math.floor(random() * limit)
const line = (tokens) => Array.from({ length: 1 + integer(tokens) }, () => pick(TOKENS)).join('')

const editLine = (text) => {
    const parts = Array.from(text)
    const at = integer(parts.length + 1)
    const choice = integer(3)
    if (choice === 0) parts.splice(at, 0, pick(TOKENS))
    if (choice === 1 && parts.length > 0) parts.splice(Math.min(at, parts.length - 1), 1)
    if (choice === 2 && parts.length > 0) parts[Math.min(at, parts.length - 1)] = pick(TOKENS)
    return parts.join('')
}

const mutate = (lines, tokens) => {
    const result = [...lines]
    const edits = 1 + integer(EDITS)
    for (let index = 0; index < edits; index++) {
        const choice = integer(4)
        const at = integer(result.length)
        if (choice === 0 || choice === 1) result[at] = editLine(result[at])
        if (choice === 2) result.splice(at, 0, line(tokens))
        if (choice === 3 && result.length > 1) result.splice(at, 1)
    }
    return result
}

const escape = (lines) => lines.join('\n').replaceAll('\\', '\\\\').replaceAll('\t', '\\t').replaceAll('\n', '\\n').replaceAll('\r', '\\r')
const position = (range, prefix) => `${range[`${prefix}LineNumber`]}:${range[`${prefix}Column`]}`
const span = (range) => `${position(range, 'start')}-${position(range, 'end')}`

const rows = []
const record = (name, original, modified, [originalStart, originalEnd], [modifiedStart, modifiedEnd], considerWhitespaceChanges) => {
    const diff = new SequenceDiff(new OffsetRange(originalStart - 1, originalEnd - 1), new OffsetRange(modifiedStart - 1, modifiedEnd - 1))
    const result = computer.refineDiff(original, modified, diff, InfiniteTimeout.instance, considerWhitespaceChanges, {})
    if (result.hitTimeout) throw new Error(`timeout in ${name}`)
    const expected = result.mappings.map((mapping) => `${span(mapping.originalRange)}>${span(mapping.modifiedRange)}`).join(' ')
    rows.push([name, considerWhitespaceChanges ? 1 : 0, escape(original), escape(modified), originalStart, originalEnd, modifiedStart, modifiedEnd, expected].join('\t'))
}
const both = (name, original, modified, originalRange, modifiedRange) => {
    record(`${name}-ws`, original, modified, originalRange, modifiedRange, true)
    record(`${name}-trim`, original, modified, originalRange, modifiedRange, false)
}

const words = (count, changed) => Array.from({ length: count }, (_, index) => (changed.has(index) ? `w${index}x` : `w${index}`)).join(' ')
const sized = (length, filler) => filler.repeat(Math.ceil(length / filler.length)).slice(0, length)

both('word', ['const value = 1;'], ['const total = 1;'], [1, 2], [1, 2])
both('whitespace', ['    foo(bar);', 'x'], ['\tfoo( bar );', 'x'], [1, 2], [1, 2])
both('trailing-space', ['let a = 1;  ', 'end'], ['let a = 1;', 'end'], [1, 2], [1, 2])
both(
    'mixed-lines',
    ['a', 'function alpha() {', '  return 1;', '}', 'z'],
    ['a', 'function beta() {', '  const x = 2;', '  return x;', '}', 'z'],
    [2, 5],
    [2, 6],
)
both('empty-lines', ['', '', 'b'], ['x', '', 'b'], [1, 3], [1, 3])
both('tabs', ['\tif (a) {', '\t\tb();'], ['\tif (a && c) {', '\t\t\tb();'], [1, 3], [1, 3])
both('astral', ['a\u{1f600}b \u{1f600} tail'], ['a\u{1f601}b \u{1f600}\u{1f600} tail'], [1, 2], [1, 2])
both('hangul', ['안녕하세요 세계', 'next'], ['안녕히 가세요 세계', 'next'], [1, 2], [1, 2])
both('short-match', ['abcdefgh'], ['aXcdYfgh'], [1, 2], [1, 2])
both('camel', ['import { Baz, Bar } from "foo";'], ['import { Baz, Bar, Foo } from "foo";'], [1, 2], [1, 2])
both('insert-only', ['a', 'b'], ['a', 'b', 'c'], [3, 3], [3, 4])
both('insert-middle', ['a', 'b', 'c'], ['a', 'b', 'X', 'c'], [3, 3], [3, 4])
both('delete-middle', ['a', 'X', 'b', 'c'], ['a', 'b', 'c'], [2, 3], [2, 2])
both('dp-below-limit', [sized(249, 'lorem ipsum dolor ')], [sized(250, 'lorem ipsom dolor ')], [1, 2], [1, 2])
both('myers-at-limit', [sized(250, 'lorem ipsum dolor ')], [sized(250, 'lorem ipsom dolor ')], [1, 2], [1, 2])
both('myers-long', [words(120, new Set([1, 9, 33, 80]))], [words(124, new Set([2, 9, 40, 61, 100]))], [1, 2], [1, 2])
both('long-diffs-short-gap', [`${sized(70, 'abcdefg ')} = ${sized(70, 'hijklmn ')}`], [`${sized(70, 'ABCDEFG ')} = ${sized(70, 'HIJKLMN ')}`], [1, 2], [1, 2])
both('short-prefix', [`  x = ${sized(80, 'alpha beta ')}`, 'y'], [`  x = ${sized(80, 'gamma delta ')}`, 'y'], [1, 2], [1, 2])
both('multi-line-block', ['start', 'one two three', 'four five six', 'end'], ['start', 'one 2 three', 'seven', 'four five six!', 'end'], [2, 4], [2, 5])
both('all-whitespace', ['   ', '\t'], ['  ', ''], [1, 3], [1, 3])

for (let index = 0; index < SHORT_CASES + LONG_CASES; index++) {
    const isLong = index >= SHORT_CASES
    const lines = isLong ? LONG_LINES : SHORT_LINES
    const tokens = isLong ? LONG_TOKENS : SHORT_TOKENS
    const original = Array.from({ length: 1 + integer(lines) }, () => line(tokens))
    const modified = mutate(original, tokens)
    const considerWhitespaceChanges = index % 2 === 0
    if (integer(2) === 0) {
        record(`random-${index}`, original, modified, [1, original.length + 1], [1, modified.length + 1], considerWhitespaceChanges)
    } else {
        record(`random-${index}-tail`, [...original, 'end'], [...modified, 'end'], [1, original.length + 1], [1, modified.length + 1], considerWhitespaceChanges)
    }
}

writeFileSync(OUTPUT, `${rows.join('\n')}\n`)
console.log(`${rows.length} cases -> ${OUTPUT}`)

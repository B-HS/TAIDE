import { writeFileSync } from 'node:fs'
import { resolve } from 'node:path'
import { fileURLToPath } from 'node:url'

const NODE_MODULES = process.argv[2] ?? resolve(import.meta.dir, '../../node_modules')
const MONACO_DIFF = resolve(NODE_MODULES, 'monaco-editor/esm/vs/editor/common/diff/defaultLinesDiffComputer')
const { DefaultLinesDiffComputer } = await import(resolve(MONACO_DIFF, 'defaultLinesDiffComputer.js'))

const OUTPUT = fileURLToPath(new URL('../../native/taide-native-editor/tests/fixtures/diff-moves-reference.tsv', import.meta.url))
const SEED = 0x6d0e5eed
const RANDOM_CASES = 240
const MIN_LINES = 8
const EXTRA_LINES = 30
const MIN_BLOCK = 2
const EXTRA_BLOCK = 7
const EDIT_CHANCE = 0.35
const NOISE_EDITS = 3
const UINT32 = 0x100000000
const NAMES = ['alpha', 'beta', 'gamma', 'delta', 'total', 'value', 'count', 'index', 'result', 'buffer']
const OPERATORS = [' + ', ' - ', ' * ', ' / ', ' ?? ', ' && ']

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
const indent = () => ' '.repeat(4 * integer(3))
const codeLine = () => {
    const shape = integer(5)
    if (shape === 0) return `${indent()}function ${pick(NAMES)}${integer(50)}(${pick(NAMES)}) {`
    if (shape === 1) return `${indent()}const ${pick(NAMES)} = ${pick(NAMES)}${pick(OPERATORS)}${integer(1000)};`
    if (shape === 2) return `${indent()}return ${pick(NAMES)}.${pick(NAMES)}(${integer(100)});`
    if (shape === 3) return `${indent()}}`
    return integer(4) === 0 ? '' : `${indent()}${pick(NAMES)}[${integer(10)}] = ${pick(NAMES)};`
}
const editLine = (text) => {
    const choice = integer(3)
    if (choice === 0) return `${text} // ${pick(NAMES)}`
    if (choice === 1) return text.replace(/\d+/, String(integer(1000)))
    return `\t${text.trimStart()}`
}

const escape = (lines) => lines.join('\n').replaceAll('\\', '\\\\').replaceAll('\t', '\\t').replaceAll('\n', '\\n').replaceAll('\r', '\\r')
const lineRange = (range) => `${range.startLineNumber},${range.endLineNumberExclusive}`
const mapping = (change) => `${lineRange(change.original)}:${lineRange(change.modified)}`
const position = (range, prefix) => `${range[`${prefix}LineNumber`]}:${range[`${prefix}Column`]}`
const span = (range) => `${position(range, 'start')}-${position(range, 'end')}`
const inner = (change) => (change.innerChanges ?? []).map((item) => `${span(item.originalRange)}>${span(item.modifiedRange)}`).join(',')
const moved = (move) => `${mapping(move.lineRangeMapping)}|${move.changes.map((change) => `${mapping(change)}=${inner(change)}`).join(';')}`

const rows = []
const crashes = []
const compute = (name, original, modified, considerWhitespaceChanges) => {
    try {
        return computer.computeDiff(original, modified, {
            ignoreTrimWhitespace: !considerWhitespaceChanges,
            maxComputationTimeMs: 0,
            computeMoves: true,
            extendToSubwords: false,
        })
    } catch (error) {
        crashes.push(`${name}: ${error.message}`)
        return undefined
    }
}
const record = (name, original, modified) => {
    for (const considerWhitespaceChanges of [true, false]) {
        const result = compute(name, original, modified, considerWhitespaceChanges)
        if (!result) continue
        if (result.hitTimeout) throw new Error(`timeout in ${name}`)
        rows.push(
            [
                `${name}-${considerWhitespaceChanges ? 'ws' : 'trim'}`,
                considerWhitespaceChanges ? 1 : 0,
                escape(original),
                escape(modified),
                result.changes.map(mapping).join(' '),
                result.moves.map(moved).join(' '),
            ].join('\t'),
        )
    }
}

const block = ['function alpha(value) {', '    const total = value * 2;', '    if (total > 10) {', '        return total;', '    }', '    return value + 1;', '}']
const filler = (prefix, count) => Array.from({ length: count }, (_, index) => `const ${prefix}${index} = compute(${index}, ${index + 1});`)

record('function-moved', [...block, ...filler('a', 5)], [...filler('a', 5), ...block])
record('moved-with-change', [...block, ...filler('b', 5)], [...filler('b', 5), ...block.slice(0, 3), '        return total + 1;', ...block.slice(4)])
record('two-line-block', ['const first = alpha(1, 2, 3);', 'const second = beta(4, 5, 6);', ...filler('c', 5)], [...filler('c', 5), 'const first = alpha(1, 2, 3);', 'const second = beta(4, 5, 6);'])
record('short-text', ['a', 'b', 'c', 'd', ...filler('d', 5)], [...filler('d', 5), 'a', 'b', 'c', 'd'])
record('one-long-line', ['x', 'const onlyLongLineHere = 1;', 'y', ...filler('e', 5)], [...filler('e', 5), 'x', 'const onlyLongLineHere = 1;', 'y'])
record('swap-adjacent', [...block, ...filler('f', 4)], [...filler('f', 4), ...block])
record('same-hunk', ['keep();', ...block, 'tail();'], ['keep();', 'changed();', ...block.slice(3), ...block.slice(0, 3), 'tail();'])
record('close-moves-join', [...block, 'const between = 1 + 2 + 3;', ...block.map((line) => line.replace('alpha', 'beta')), ...filler('g', 6)], [...filler('g', 6), ...block, 'const middle = 4 + 5 + 6;', ...block.map((line) => line.replace('alpha', 'beta'))])
record('similar-insertion', ['start();', ...block, ...filler('h', 4), 'end();'], ['start();', ...filler('h', 4), ...block.map((line, index) => (index === 1 ? '    const total = value * 3;' : line)), 'end();'])
record('dissimilar-insertion', ['start();', ...block, ...filler('i', 4), 'end();'], ['start();', ...filler('i', 4), ...block.map((line) => line.toUpperCase()), 'end();'])
record('whitespace-only-change', [...block, ...filler('j', 5)], [...filler('j', 5), ...block.map((line) => `\t${line}`)])
record('repeated-lines', ['same();', 'same();', 'same();', 'same();', ...filler('k', 5)], [...filler('k', 5), 'same();', 'same();', 'same();', 'same();'])
record('empty-original', [''], [...block])

for (let index = 0; index < RANDOM_CASES; index++) {
    const original = Array.from({ length: MIN_LINES + integer(EXTRA_LINES) }, codeLine)
    const length = Math.min(MIN_BLOCK + integer(EXTRA_BLOCK), original.length - 1)
    const from = integer(original.length - length + 1)
    const moving = original.slice(from, from + length).map((line) => (random() < EDIT_CHANCE ? editLine(line) : line))
    const rest = [...original.slice(0, from), ...original.slice(from + length)]
    const to = integer(rest.length + 1)
    const modified = [...rest.slice(0, to), ...moving, ...rest.slice(to)]
    for (let edit = integer(NOISE_EDITS + 1); edit > 0; edit--) {
        const at = integer(modified.length)
        if (integer(2) === 0) modified[at] = editLine(modified[at])
        else modified.splice(at, 0, codeLine())
    }
    record(`random-${index}`, original, modified)
}

writeFileSync(OUTPUT, `${rows.join('\n')}\n`)
console.log(`${rows.length} cases, ${rows.filter((row) => row.split('\t')[5] !== '').length} with moves -> ${OUTPUT}`)
console.log(`${crashes.length} skipped because monaco threw:\n${crashes.join('\n')}`)

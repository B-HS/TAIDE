import { mkdirSync, readFileSync, writeFileSync } from 'node:fs'
import { dirname, resolve } from 'node:path'

const SOURCE = '/Users/hyunseokbyun/development/TAIDE/node_modules/@xterm/addon-webgl/src/CustomGlyphs.ts'
const FIXTURE = resolve(import.meta.dirname, '../../native/taide-native-app/tests/fixtures/terminal-glyphs.json')
const DOUBLE_LINE_RATIO = 0.15
const WEIGHT_BOLD = 3
const CELLS = [
    { width: 8, height: 16, ratio: 1 },
    { width: 7, height: 15, ratio: 1 },
    { width: 15, height: 31, ratio: 2 },
    { width: 14, height: 28, ratio: 2 },
]
const EDGES = [
    [0.5, 0],
    [1, 0.5],
    [0.5, 1],
    [0, 0.5],
]

const typescript = readFileSync(SOURCE, 'utf8')
    .replace(/^import .*$/m, '')
    .replace(/^const patternCharacterDefinitions/m, 'export const patternCharacterDefinitions')
const module = await import(
    `data:text/javascript;base64,${Buffer.from(new Bun.Transpiler({ loader: 'ts' }).transformSync(typescript)).toString('base64')}`
)

const evaluate = (definition, { width, height }) =>
    Object.entries(definition).map(([weight, path]) => [
        Number(weight),
        typeof path === 'function' ? path(DOUBLE_LINE_RATIO, (DOUBLE_LINE_RATIO / height) * width) : path,
    ])

const fixture = {
    blocks: Object.fromEntries(
        Object.entries(module.blockElementDefinitions).map(([glyph, boxes]) => [glyph, boxes.map(({ x, y, w, h }) => [x, y, w, h])]),
    ),
    patterns: module.patternCharacterDefinitions,
    boxes: CELLS.map((cell) => ({
        ...cell,
        glyphs: Object.fromEntries(Object.entries(module.boxDrawingDefinitions).map(([glyph, definition]) => [glyph, evaluate(definition, cell)])),
    })),
    powerline: Object.fromEntries(
        Object.entries(module.powerlineDefinitions).map(([glyph, { d, type, leftPadding, rightPadding }]) => [
            glyph,
            { path: d, isStroke: type === 1, left: leftPadding ?? 0, right: rightPadding ?? 0 },
        ]),
    ),
}
mkdirSync(dirname(FIXTURE), { recursive: true })
writeFileSync(FIXTURE, `${JSON.stringify(fixture)}\n`)

const arms = Object.entries(module.boxDrawingDefinitions).flatMap(([glyph, definition]) => {
    const paths = Object.entries(definition)
    if (paths.some(([, path]) => typeof path === 'function')) return []
    const ends = [0, 0, 0, 0]
    for (const [weight, path] of paths) {
        for (const [, x, y] of path.matchAll(/[ML]([\d.]+),([\d.]+)/g)) {
            const edge = EDGES.findIndex(([left, top]) => left === Number(x) && top === Number(y))
            if (edge >= 0) ends[edge] = Math.max(ends[edge], Number(weight) === WEIGHT_BOLD ? 2 : 1)
        }
    }
    return ends.some(Boolean) ? [[glyph, ends.join('')]] : []
})
console.log(arms.sort(([left], [right]) => left.codePointAt(0) - right.codePointAt(0)).map((entry) => entry.join(' ')).join('\n'))
const DOUBLE_OFFSET = 0.2
const STEPS = [0, 0.3, 0.5, 0.7, 1]
const doubles = Object.entries(module.boxDrawingDefinitions).flatMap(([glyph, definition]) => {
    const [path] = Object.values(definition)
    if (typeof path !== 'function' || path(DOUBLE_OFFSET, DOUBLE_OFFSET).includes('C')) return []
    const lines = path(DOUBLE_OFFSET, DOUBLE_OFFSET)
        .split('M')
        .filter(Boolean)
        .map((line) => [...line.matchAll(/([\d.]+),([\d.]+)/g)].flatMap(([, ...point]) => point.map((value) => STEPS.findIndex((step) => Math.abs(step - Number(value)) < 0.01))).join(''))
    return [[glyph, lines.join(' ')]]
})
console.log(doubles.map((entry) => entry.join(' ')).join('\n'))
console.log(Object.keys(fixture.blocks).length, Object.keys(fixture.powerline).length, Object.keys(module.boxDrawingDefinitions).length, JSON.stringify(fixture.patterns))

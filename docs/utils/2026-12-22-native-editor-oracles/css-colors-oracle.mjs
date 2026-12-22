import { Range } from '../../../node_modules/monaco-editor/esm/external/vscode-languageserver-types/lib/esm/main.js'

import { CSS_INPUTS, SCSS_INPUTS } from './css-parser-inputs.mjs'
import { dialectName, open, services } from './css-oracle-support.mjs'
import { rustLiteral } from './emmet-rust-literal.mjs'

const COLOR_CSS_INPUTS = [
    'a { color: #f00; background: #ff000080; border-color: #abcd #aabbcc }',
    'a { color: rgb(255, 0, 0); b: rgba(0, 128, 255, 0.5); c: rgb(100%, 50%, 0%); d: rgb(256, 0, 0); e: rgb(1, 2) }',
    'a { color: rgb(255 0 0 / 50%); b: rgb(10 20 30); c: hsl(120deg 100% 50% / .25) }',
    'a { color: hsl(0, 100%, 50%); b: hsla(240, 100%, 25%, 0.3); c: hsl(1.5rad, 50%, 50%); d: hsl(100grad, 10%, 90%); e: hsl(0.25turn, 0%, 50%); f: hsl(-30, 50%, 50%) }',
    'a { color: hwb(90 10% 10%); b: hwb(0 60% 60%); c: hwb(200 0% 0% / 0.7); d: hwb(10 20 30) }',
    'a { color: red; b: RebeccaPurple; c: none; d: transparent; e: currentColor; f: blue solid; }',
    'red { x: y } a { font-family: red; background: url(red.png) red }',
    'a { color: RGB(1, 2, 3); b: Rgb(1,2,3); c: rgb(1.5%, 2, 3) }',
    'a { color: rgb(+1, -0, .5); b: rgb(1., 2, 3); c: hsl(1e1, 1%, 1%) }',
    '.é { color: #abc } /* #fff */ a { b: "red"; c: #ABCDEF }',
]

const COLOR_SCSS_INPUTS = [
    '$c: red; $m: (red: 1, key: blue); a { color: darken($c, 10%); b: rgba(#fff, 0.5) }',
    '@include x(red); a { b: lighten(#ff0000, 5%); c: rgb(1 2 3 / 0.5) }',
]

const PRESENTATION_COLORS = [
    [1, 0, 0, 1],
    [0.5, 0.25, 0.75, 0.5],
    [0.2, 0.4, 0.6, 0.333],
    [0, 0, 0, 0],
    [1, 1, 1, 1],
    [0.1, 0.1, 0.1, 1e-7],
    [0.123456, 0.654321, 0.999, 0.999999],
    [0.3, 0.3, 0.30000000000000004, 1],
    [0.0019, 0.998, 0.5, 1],
]

const presentations = (dialect, color) => {
    const { document, stylesheet } = open(dialect, '')
    return services[dialect]
        .getColorPresentations(document, stylesheet, color, Range.create(0, 0, 0, 0))
        .map((presentation) => presentation.label)
        .join(';')
}

const channels = (color) => [color.red, color.green, color.blue, color.alpha].map(String).join(',')

const describe = (dialect, input) => {
    const { service, document, stylesheet, span } = open(dialect, input)
    const lines = service
        .findDocumentColors(document, stylesheet)
        .map((information) => `${span(information.range)}|${channels(information.color)}|${presentations(dialect, information.color)}`)
    return `    (Dialect::${dialectName(dialect)}, ${rustLiteral(input)}, ${rustLiteral(lines.join('\n'))}),`
}

const css = [...CSS_INPUTS, ...COLOR_CSS_INPUTS].map((input) => describe('css', input))
const scss = [...SCSS_INPUTS, ...COLOR_SCSS_INPUTS].map((input) => describe('scss', input))
const cases = [...css, ...scss]
const synthetic = PRESENTATION_COLORS.map(([red, green, blue, alpha]) => {
    const color = { red, green, blue, alpha }
    return `    ([${[red, green, blue, alpha].map((value) => `${value}f64`).join(', ')}], ${rustLiteral(presentations('css', color))}),`
})
const source = [
    `const COLOR_CASES: &[(Dialect, &str, &str)] = &[\n${cases.join('\n')}\n];`,
    `const PRESENTATION_CASES: &[([f64; 4], &str)] = &[\n${synthetic.join('\n')}\n];`,
    '',
].join('\n')
await Bun.write(new URL('../../../native/taide-native-editor/tests/fixtures/css-colors-oracle.rs', import.meta.url), source)
process.stdout.write(`${JSON.stringify({ css: css.length, scss: scss.length, presentations: synthetic.length })}\n`)

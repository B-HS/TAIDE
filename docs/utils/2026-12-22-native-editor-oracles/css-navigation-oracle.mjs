import { CSS_INPUTS, SCSS_INPUTS } from './css-parser-inputs.mjs'
import { dialectName, open } from './css-oracle-support.mjs'
import { rustLiteral } from './emmet-rust-literal.mjs'

const HIGHLIGHT_KIND_NAMES = { 1: 'T', 2: 'R', 3: 'W' }

const NAVIGATION_CSS_INPUTS = [
    '.a { color: red } .a:hover { color: blue } .b .a { } .a.c { }',
    ':root { --main-color: red; --x: 1 } a { color: var(--main-color); b: var(--x) } b { --main-color: blue }',
    '@keyframes spin { } a { animation: spin 1s; -webkit-animation-name: spin } b { animation-name: other; animation: 1s spin }',
    '#id { } #id > .c { } a#id { }',
    'a { color: red; } b { color: red } c { background: red url(red.png) }',
    '@media screen { .a { } } @media print { .a { } }',
    '.é { } .é:hover { } [data-x] { } [data-x="1"] { }',
]

const NAVIGATION_SCSS_INPUTS = [
    '$a: 1; .x { $a: 2; width: $a; } .y { width: $a }',
    '@mixin m($p) { width: $p; } .a { @include m(1px); } @mixin m($q) { height: $q }',
    '@function f($n) { @return $n; } .a { width: f($n: 2); height: f(3) } @function g($n: 1) { @return $n + 1; }',
    '%ph { a: b } .c { @extend %ph; } .d { @extend .c; }',
    '@for $i from 1 through 3 { .a-#{$i} { w: $i } } @each $k, $v in (a: 1) { .#{$k} { c: $v } }',
    '.a { &-b { x: $y } } $y: 1;',
    '.a { font: { family: x; } } @keyframes k { } .b { -moz-animation: k }',
    '@mixin outer { @content; } .a { @include outer { $inner: 1; width: $inner; } }',
    '@use "sass:math" as m; .a { width: m.div(1, 2); } $_private: 1; .b { c: $_private }',
]

const describe = (dialect, input) => {
    const { service, document, stylesheet, offsets, span, boundaries } = open(dialect, input)
    const lines = []
    for (const offset of boundaries) {
        const position = document.positionAt(offset)
        const definition = service.findDefinition(document, position, stylesheet)
        const highlights = service.findDocumentHighlights(document, position, stylesheet)
        if (!definition && highlights.length === 0) continue
        const kinds = highlights.map((highlight) => `${span(highlight.range)}${HIGHLIGHT_KIND_NAMES[highlight.kind]}`).join(',')
        lines.push(`${offsets[offset]}:${definition ? span(definition.range) : '-'}|${kinds}`)
    }
    return `    (Dialect::${dialectName(dialect)}, ${rustLiteral(input)}, ${rustLiteral(lines.join('\n'))}),`
}

const css = [...CSS_INPUTS, ...NAVIGATION_CSS_INPUTS].map((input) => describe('css', input))
const scss = [...SCSS_INPUTS, ...NAVIGATION_SCSS_INPUTS].map((input) => describe('scss', input))
const cases = [...css, ...scss]
const source = `const NAVIGATION_CASES: &[(Dialect, &str, &str)] = &[\n${cases.join('\n')}\n];\n`
await Bun.write(new URL('../../../native/taide-native-editor/tests/fixtures/css-navigation-oracle.rs', import.meta.url), source)
process.stdout.write(`${JSON.stringify({ css: css.length, scss: scss.length })}\n`)

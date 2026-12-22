import { CSS_INPUTS, SCSS_INPUTS } from './css-parser-inputs.mjs'
import { dialectName, open } from './css-oracle-support.mjs'
import { rustLiteral } from './emmet-rust-literal.mjs'

const FNV_OFFSET = 0x811c9dc5
const FNV_PRIME = 0x01000193
const HEX_WIDTH = 8
const SNIPPET_FORMAT = 2
const FIELD = '\u0001'
const ITEM = '\u0002'

const COMPLETION_CSS_INPUTS = [
    '.a{col}',
    '.a { color: }',
    '.a { color: r; background-color: tr }',
    '.a { width: 10 } .b { margin: -1.5 } .c { top: 2e }',
    '.a { background-image: ; transition-timing-function: e; shape-outside: ; border-style: ; border-width: }',
    '.a { background-repeat: ; mask-clip: ; background-clip: ; object-position: }',
    '.a { unknownprop: foo } .b { unknownprop: bar 10 2 #fff } .c { unknownprop: }',
    ':root { --x: red; --y: 10px } .a { color: var(--) } .b { c: var( } .d { e: var(--y, ) }',
    '@media screen { .a { } } @sup',
    '@supports (display: grid) and (not (displ)) { .a { } }',
    'a:hov { } a::bef { } a: { } ::',
    '@import "x"; .a { b: url() c: url(x.png) }',
    '.a { color: #fff; } .b { color: rgb(1,2,3); background: hsl(1, 2%, 3%) } .c { color: }',
    '.a { } .b.c { } #d { } .a { color: red; } .e { color:red }  ',
    '.a {\n  color:\n    red;\n  width: calc(\n    10px)\n}\n',
    '.a { font-family: ; display: in; content: attr() }',
    '@font-face { font-fam } @page { mar } @keyframes k { from { op } }',
    '.é { colör: rèd } .b { color: é }',
    '.a { --custom: 1px solid; border: var(--custom) } .b { --long: aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa }',
]

const COMPLETION_SCSS_INPUTS = [
    '$a: red; $b: 10px; .x { color: $ } .y { width: $b + $ }',
    '@mixin m($p: 1px, $q) { width: $ } .a { @include m(); @include  }',
    '@function f($n) { @return $n; } .a { width: f(1) + ; height: per }',
    '%ph { } .a { @extend %; @extend  } .b { @extend .a; }',
    '@use "sass:math"; @forward ""; @use \'\'; @import "";',
    '.a { &:hover { } &-b { col } .c { } }',
    '.a { font: { fam } }',
    '#{$x} { } .a { width: #{$} } .b-#{ } { }',
    '@each $i in a, b { .c-#{$i} { w: $ } } @for $j from 1 through 3 { .d { h: $ } }',
    '.a { $b: 1; c: d } $top: 1;',
    '$\n@',
    '.a { color: rgba($c, ) } $c: blue;',
    '@if $a { b { c: d } } @else { e { } }',
    '.a { @at-root .b { } }',
]

const HOVER_CSS_INPUTS = [
    '.a > .b + .c ~ .d .e { color: red }',
    'a[href|="x"][b^=\'y\'][c$=z][d~="w"][e*=v][f="q"][g] { }',
    '[a][a] { } [a=1][a=2] { }',
    ':not(.a, #b) { } :is(div, .c) { } :where(.x) { } :has(> img) { }',
    'li:nth-child(2n+1 of .a, #b) { } li:nth-child(n of .a, #b span) { } li:nth-child(-n of .c) { } li:nth-child(odd) { } li:nth-last-child(2) { }',
    '::slotted(span.a) { } :host(.x) { } :host-context(body.y) { } ::before { } ::-webkit-scrollbar { }',
    '@media screen and (min-width: 1px) { .a:hover { color: red } } @media print{ .b { } }',
    '@font-feature-values Font One { @styleset { nice-style: 12; } } @property --x { syntax: "*" } @counter-style x { }',
    '* { } *.a { } div#x.y { } \\31 23 { } .\\61 b { }',
    'a:hover { } a:visited:focus-within { } input::placeholder { } a:unknown { }',
    'li:nth-child() { }',
]

const HOVER_SCSS_INPUTS = [
    '.a { &:hover { } &-b { } & + & { } .c & { } &.d { } }',
    '.a { .b { .c { color: red } } } .x, .y { .z { } }',
    '.a { @at-root .b { } } @at-root .c { }',
    '@mixin m { .d { } } .e { @include m; }',
    '.a { font: { family: x; size: 1px } }',
    '%ph { } .f { @extend %ph; }',
    '@media screen { .g { .h { } } }',
]

const hash = (text) => {
    let value = FNV_OFFSET
    for (let index = 0; index < text.length; index += 1) value = Math.imul(value ^ text.charCodeAt(index), FNV_PRIME) >>> 0
    return value.toString(16).padStart(HEX_WIDTH, '0')
}

const documentation = (value) => {
    if (value === undefined || value === null) return '~'
    if (typeof value === 'string') return `P${value}`
    return `${value.kind === 'markdown' ? 'M' : 'P'}${value.value}`
}

const completionItems = (opened, offset) => {
    const { service, document, stylesheet, span } = opened
    const result = service.doComplete(document, document.positionAt(offset), stylesheet)
    return {
        incomplete: result.isIncomplete,
        items: result.items.map((item) =>
            [
                item.label,
                item.kind,
                item.detail ?? '~',
                documentation(item.documentation),
                item.sortText ?? '~',
                item.textEdit?.newText ?? item.insertText ?? item.label,
                item.textEdit ? span(item.textEdit.range) : '~',
                item.insertTextFormat === SNIPPET_FORMAT ? '1' : '0',
                item.command?.command ?? '~',
            ].join(FIELD),
        ),
    }
}

const completionLine = (opened, offset) => {
    try {
        const { incomplete, items } = completionItems(opened, offset)
        return `${opened.offsets[offset]}:${items.length}:${incomplete ? 1 : 0}:${hash(items.join(ITEM))}`
    } catch {
        return `${opened.offsets[offset]}:!`
    }
}

const hoverText = (opened, offset) => {
    const { service, document, stylesheet, span } = opened
    let hover
    try {
        hover = service.doHover(document, document.positionAt(offset), stylesheet)
    } catch {
        return '!'
    }
    if (!hover) return '-'
    const contents = Array.isArray(hover.contents) ? hover.contents : [hover.contents]
    const parts = contents.map((content) => {
        if (typeof content === 'string') return `M:${content}`
        if (content.language) return `H:${content.value}`
        return `M:${content.value}`
    })
    return `${span(hover.range)}|${parts.join(FIELD)}`
}

const hoverLines = (opened) => {
    const lines = []
    let previous
    for (const offset of opened.boundaries) {
        const text = hoverText(opened, offset)
        if (text !== previous) lines.push(`${opened.offsets[offset]}:${text === '!' || text === '-' ? text : hash(text)}`)
        previous = text
    }
    return lines
}

const cases = (inputs, extra) => [
    ...inputs.css.map((input) => ['css', input]),
    ...extra.css.map((input) => ['css', input]),
    ...inputs.scss.map((input) => ['scss', input]),
    ...extra.scss.map((input) => ['scss', input]),
]

const parserInputs = { css: CSS_INPUTS, scss: SCSS_INPUTS }
const completionCases = cases(parserInputs, { css: COMPLETION_CSS_INPUTS, scss: COMPLETION_SCSS_INPUTS })
const hoverCases = cases(parserInputs, { css: HOVER_CSS_INPUTS, scss: HOVER_SCSS_INPUTS })

const [, , detailCase, detailOffset] = process.argv
if (detailCase !== undefined) {
    const [dialect, input] = completionCases[Number(detailCase)]
    const opened = open(dialect, input)
    const offset = opened.offsets.indexOf(Number(detailOffset))
    process.stdout.write(`${JSON.stringify(input)} @${detailOffset}\n${completionItems(opened, offset).items.join('\n').replaceAll(FIELD, ' | ')}\n`)
    process.exit(0)
}

const counts = { completionPositions: 0, completionThrows: 0, hoverPositions: 0 }
const completionSource = completionCases.map(([dialect, input]) => {
    const opened = open(dialect, input)
    const lines = opened.boundaries.map((offset) => completionLine(opened, offset))
    counts.completionPositions += lines.length
    counts.completionThrows += lines.filter((line) => line.endsWith(':!')).length
    return `    (Dialect::${dialectName(dialect)}, ${rustLiteral(input)}, ${rustLiteral(lines.join('\n'))}),`
})
const hoverSource = hoverCases.map(([dialect, input]) => {
    const opened = open(dialect, input)
    counts.hoverPositions += opened.boundaries.length
    return `    (Dialect::${dialectName(dialect)}, ${rustLiteral(input)}, ${rustLiteral(hoverLines(opened).join('\n'))}),`
})
await Bun.write(
    new URL('../../../native/taide-native-editor/tests/fixtures/css-completion-oracle.rs', import.meta.url),
    `const COMPLETION_CASES: &[(Dialect, &str, &str)] = &[\n${completionSource.join('\n')}\n];\n`,
)
await Bun.write(new URL('../../../native/taide-native-editor/tests/fixtures/css-hover-oracle.rs', import.meta.url), `const HOVER_CASES: &[(Dialect, &str, &str)] = &[\n${hoverSource.join('\n')}\n];\n`)
process.stdout.write(`${JSON.stringify({ completion: completionCases.length, hover: hoverCases.length, ...counts })}\n`)

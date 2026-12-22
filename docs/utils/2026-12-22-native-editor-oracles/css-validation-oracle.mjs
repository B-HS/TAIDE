import { CSS_INPUTS, SCSS_INPUTS } from './css-parser-inputs.mjs'
import { dialectName, open } from './css-oracle-support.mjs'
import { rustLiteral } from './emmet-rust-literal.mjs'

const MONACO_LINT = {
    compatibleVendorPrefixes: 'ignore',
    vendorPrefix: 'warning',
    duplicateProperties: 'warning',
    emptyRules: 'warning',
    importStatement: 'ignore',
    boxModel: 'ignore',
    universalSelector: 'ignore',
    zeroUnits: 'ignore',
    fontFaceProperties: 'warning',
    hexColorLength: 'error',
    argumentsInColorFunction: 'error',
    unknownProperties: 'warning',
    ieHack: 'ignore',
    unknownVendorSpecificProperties: 'ignore',
    propertyIgnoredDueToDisplay: 'warning',
    important: 'ignore',
    float: 'ignore',
    idSelector: 'ignore',
}
const SEVERITY_NAMES = { 1: 'E', 2: 'W' }

const LINT_CSS_INPUTS = [
    'a { }',
    'a, b > c { }\n.x {}',
    'a { colr: red; Color: blue; }',
    'a { *zoom: 1; _height: 1px; *colr: 2 }',
    'a { -webkit-transition: none; }',
    'a { -webkit-transition: none; transition: none }',
    'a { -webkit-box-shadow: none; -moz-box-shadow: none; -ms-foo: 1 }',
    'a::-webkit-scrollbar { -webkit-appearance: none } a:hover::-moz-x { -webkit-appearance: none }',
    'a { color: red; color: blue; color: green }',
    'a { color: red; color: -webkit-x; background: red; background: blue }',
    'a { --x: 1; --x: 2; --y: -1; --y: 2 }',
    'a { display: inline-block; float: left; float: none }',
    'a { display: block; vertical-align: top } b { display: flex; vertical-align: top }',
    '@font-face { font-family: x }',
    '@font-face { src: url(a); font-family: x }',
    '@font-face { SRC: url(a); Font-Family: x }',
    '@font-face { }',
    '@-webkit-keyframes spin { } @-moz-keyframes spin { }',
    '@-webkit-keyframes spin { } @keyframes spin { }',
    '@keyframes spin { } @KEYFRAMES spin { }',
    '@foo bar; @starting-style { a { colr: x } } @font-feature-values f { @swash { a: 1 } }',
    ':export { a: b } :export, b { c: d }',
    'a { color: #ff; color: #fffff; color: #abc }',
    'a { color: rgb(1, 2); color: hsla(1, 2, 3) }',
    'a { width: 0px; height: 0 !important } #id { }',
    'a { b: }',
    'a { color: red',
    '@media screen { a { } b { colr: 1 } }',
    '@supports (display: grid) { a { -webkit-x: 1 } }',
    'a { -webkit-transition: none; colr: 1 }',
    'a { -webkit-transition: none; -webkit-transition: x }',
    'a { -moz-columns: 1; columns: 1; -ms-columns: 2 }',
    'é { colr: x } a { -webkit-é: 1 }',
]

const LINT_SCSS_INPUTS = [
    'a { font: { family: x; size: 1px } }',
    '$p: color; a { #{$p}: red; colr: x }',
    'a { @include m; }',
    '.a { &:hover { } &-b { colr: 1 } }',
    '@mixin m { colr: 1 } @function f() { @return 1; }',
    'a { b: c; .d { } }',
    '$x: 1; $x: 2; a { $y: 1 }',
    '@media screen { .a { colr: 1 } }',
    'a { color: red; color: blue; }',
]

const options = { validate: true, lint: MONACO_LINT }

const describe = (dialect, input) => {
    const { service, document, stylesheet, span } = open(dialect, input)
    service.configure(options)
    const lines = service.doValidation(document, stylesheet).map((diagnostic) => {
        if (diagnostic.source !== dialect) throw new Error(`Unexpected source ${diagnostic.source}`)
        const severity = SEVERITY_NAMES[diagnostic.severity]
        if (!severity) throw new Error(`Unexpected severity ${diagnostic.severity}`)
        return `${diagnostic.code}|${severity}|${span(diagnostic.range)}|${diagnostic.message}`
    })
    return `    (Dialect::${dialectName(dialect)}, ${rustLiteral(input)}, ${rustLiteral(lines.join('\n'))}),`
}

const css = [...CSS_INPUTS, ...LINT_CSS_INPUTS].map((input) => describe('css', input))
const scss = [...SCSS_INPUTS, ...LINT_SCSS_INPUTS].map((input) => describe('scss', input))
const cases = [...css, ...scss]
const source = `const VALIDATION_CASES: &[(Dialect, &str, &str)] = &[\n${cases.join('\n')}\n];\n`
await Bun.write(new URL('../../../native/taide-native-editor/tests/fixtures/css-validation-oracle.rs', import.meta.url), source)
process.stdout.write(`${JSON.stringify({ css: css.length, scss: scss.length })}\n`)

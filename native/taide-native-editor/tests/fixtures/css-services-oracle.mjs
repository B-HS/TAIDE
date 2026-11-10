import {
    getCSSLanguageService,
    getSCSSLanguageService,
} from '/Users/hyunseokbyun/development/TAIDE/node_modules/monaco-editor/esm/external/vscode-css-languageservice/lib/esm/cssLanguageService.js'
import { TextDocument } from '/Users/hyunseokbyun/development/TAIDE/node_modules/monaco-editor/esm/external/vscode-languageserver-textdocument/lib/esm/main.js'

import { CSS_INPUTS, SCSS_INPUTS } from './css-parser-inputs.mjs'
import { byteOffsets } from './css-parser-oracle.mjs'
import { rustLiteral } from './emmet-rust-literal.mjs'

const SYMBOL_KIND_NAMES = { 2: 'Module', 5: 'Class', 6: 'Method', 12: 'Function', 13: 'Variable' }
const LOW_SURROGATE_START = 0xdc00
const LOW_SURROGATE_END = 0xdfff

const services = { css: getCSSLanguageService(), scss: getSCSSLanguageService() }

const describe = (dialect, input) => {
    const service = services[dialect]
    const document = TextDocument.create(`file:///oracle.${dialect}`, dialect, 1, input)
    const stylesheet = service.parseStylesheet(document)
    const bytes = byteOffsets(input)
    const byte = (position) => bytes[document.offsetAt(position)]
    const symbols = service
        .findDocumentSymbols(document, stylesheet)
        .map((symbol) => {
            const kind = SYMBOL_KIND_NAMES[symbol.kind]
            if (!kind) throw new Error(`Unexpected symbol kind ${symbol.kind}`)
            return `${symbol.name}\t${kind}\t${byte(symbol.location.range.start)}..${byte(symbol.location.range.end)}`
        })
        .join('\n')
    const offsets = []
    for (let offset = 0; offset <= input.length; offset += 1) {
        const code = input.charCodeAt(offset)
        if (offset < input.length && code >= LOW_SURROGATE_START && code <= LOW_SURROGATE_END) continue
        offsets.push(offset)
    }
    const selections = service
        .getSelectionRanges(
            document,
            offsets.map((offset) => document.positionAt(offset)),
            stylesheet,
        )
        .map((selection, index) => {
            const ranges = []
            for (let current = selection; current; current = current.parent) ranges.push(`${byte(current.range.start)}..${byte(current.range.end)}`)
            return `${bytes[offsets[index]]}:${ranges.join(';')}`
        })
        .join('\n')
    return `    (Dialect::${dialect === 'css' ? 'Css' : 'Scss'}, ${rustLiteral(input)}, ${rustLiteral(symbols)}, ${rustLiteral(selections)}),`
}

const css = CSS_INPUTS.map((input) => describe('css', input))
const scss = SCSS_INPUTS.map((input) => describe('scss', input))
const cases = [...css, ...scss]
const source = `const SERVICE_CASES: &[(Dialect, &str, &str, &str)] = &[\n${cases.join('\n')}\n];\n`
await Bun.write(new URL('./css-services-oracle.rs', import.meta.url), source)
process.stdout.write(`${JSON.stringify({ cases: cases.length })}\n`)

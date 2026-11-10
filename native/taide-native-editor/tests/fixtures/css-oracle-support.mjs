import {
    getCSSLanguageService,
    getSCSSLanguageService,
} from '/Users/hyunseokbyun/development/TAIDE/node_modules/monaco-editor/esm/external/vscode-css-languageservice/lib/esm/cssLanguageService.js'
import { TextDocument } from '/Users/hyunseokbyun/development/TAIDE/node_modules/monaco-editor/esm/external/vscode-languageserver-textdocument/lib/esm/main.js'

const ASCII_END = 0x80
const TWO_BYTE_END = 0x800
const SURROGATE_START = 0xd800
const LOW_SURROGATE_START = 0xdc00
const LOW_SURROGATE_END = 0xdfff
const SURROGATE_HALF_BYTES = 2
const THREE_BYTES = 3

const unitBytes = (code) => {
    if (code < ASCII_END) return 1
    if (code < TWO_BYTE_END) return 2
    if (code >= SURROGATE_START && code <= LOW_SURROGATE_END) return SURROGATE_HALF_BYTES
    return THREE_BYTES
}

export const services = { css: getCSSLanguageService(), scss: getSCSSLanguageService() }

export const dialectName = (dialect) => (dialect === 'css' ? 'Css' : 'Scss')

export const open = (dialect, input) => {
    const document = TextDocument.create(`file:///oracle.${dialect}`, dialect, 1, input)
    const stylesheet = services[dialect].parseStylesheet(document)
    const offsets = [0]
    for (let index = 0; index < input.length; index += 1) offsets.push(offsets[index] + unitBytes(input.charCodeAt(index)))
    const byte = (position) => offsets[document.offsetAt(position)]
    const span = (range) => `${byte(range.start)}..${byte(range.end)}`
    const boundaries = []
    for (let offset = 0; offset <= input.length; offset += 1) {
        const code = input.charCodeAt(offset)
        if (offset < input.length && code >= LOW_SURROGATE_START && code <= LOW_SURROGATE_END) continue
        boundaries.push(offset)
    }
    return { service: services[dialect], document, stylesheet, offsets, span, boundaries }
}

import { Parser } from '/Users/hyunseokbyun/development/TAIDE/node_modules/monaco-editor/esm/external/vscode-css-languageservice/lib/esm/parser/cssParser.js'
import { SCSSParser } from '/Users/hyunseokbyun/development/TAIDE/node_modules/monaco-editor/esm/external/vscode-css-languageservice/lib/esm/parser/scssParser.js'
import {
    Medialist,
    Node,
    NodeType,
    Nodelist,
} from '/Users/hyunseokbyun/development/TAIDE/node_modules/monaco-editor/esm/external/vscode-css-languageservice/lib/esm/parser/cssNodes.js'
import { TextDocument } from '/Users/hyunseokbyun/development/TAIDE/node_modules/monaco-editor/esm/external/vscode-languageserver-textdocument/lib/esm/main.js'

import { CSS_INPUTS, SCSS_INPUTS } from './css-parser-inputs.mjs'
import { rustLiteral } from './emmet-rust-literal.mjs'

const MISSING = -1

export const byteOffsets = (input) => {
    const offsets = [0]
    let bytes = 0
    for (let index = 0; index < input.length; index += 1) {
        const code = input.charCodeAt(index)
        if (code < 0x80) bytes += 1
        else if (code < 0x800) bytes += 2
        else if (code >= 0xd800 && code <= 0xdbff) bytes += 2
        else if (code >= 0xdc00 && code <= 0xdfff) bytes += 2
        else bytes += 3
        offsets.push(bytes)
    }
    return offsets
}

export const parse = (input, dialect) => {
    const parser = dialect === 'scss' ? new SCSSParser() : new Parser()
    return parser.parseStylesheet(TextDocument.create(`file:///oracle.${dialect}`, dialect, 1, input))
}

const issueText = (issue, bytes) => {
    const start = bytes[issue.getOffset()]
    return `!${issue.getRule().id}@${start}+${bytes[issue.getOffset() + issue.getLength()] - start}`
}

export const serialize = (root, input) => {
    const bytes = byteOffsets(input)
    const order = new Map()
    const nodes = []
    const visit = (node, depth) => {
        order.set(node, nodes.length)
        nodes.push([node, depth])
        for (const child of node.children ?? []) visit(child, depth + 1)
    }
    visit(root, 0)
    return nodes
        .map(([node, depth]) => {
            const start = node.offset === MISSING ? MISSING : bytes[node.offset]
            const length = node.offset === MISSING || node.length === MISSING ? node.length : bytes[node.offset + node.length] - start
            const kind = `${NodeType[node.type]}${node instanceof Nodelist ? '[L]' : ''}${node instanceof Medialist ? '[M]' : ''}`
            const custom = node.isCustomProperty === true ? '*' : ''
            const fields = Object.entries(node)
                .filter(([key, value]) => key !== 'parent' && value instanceof Node)
                .map(([key, value]) => `${key}>${order.has(value) ? order.get(value) : '?'}`)
                .toSorted()
                .join(',')
            const issues = (node.issues ?? []).map((issue) => issueText(issue, bytes)).join('')
            return `${depth}:${kind}${custom}@${start}+${length}${fields ? `{${fields}}` : ''}${issues}`
        })
        .join('\n')
}

const caseLine = (dialect, input) => {
    const tree = serialize(parse(input, dialect.toLowerCase()), input)
    return `    (Dialect::${dialect}, ${rustLiteral(input)}, ${rustLiteral(tree)}),`
}

if (import.meta.main) {
    const css = CSS_INPUTS.map((input) => caseLine('Css', input))
    const scss = SCSS_INPUTS.map((input) => caseLine('Scss', input))
    const source = `const CASES: &[(Dialect, &str, &str)] = &[\n${[...css, ...scss].join('\n')}\n];\n`
    await Bun.write(new URL('./css-parser-oracle.rs', import.meta.url), source)
    process.stdout.write(`${JSON.stringify({ css: css.length, scss: scss.length })}\n`)
}

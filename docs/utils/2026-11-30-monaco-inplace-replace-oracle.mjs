import { BasicInplaceReplace } from '/Users/hyunseokbyun/development/TAIDE/node_modules/monaco-editor/esm/vs/editor/common/languages/supports/inplaceReplaceSupport.js'
import { writeFileSync } from 'node:fs'
import { fileURLToPath } from 'node:url'

const ROOT = fileURLToPath(new URL('../../native/taide-native-editor', import.meta.url))
const ORACLE_PATH = `${ROOT}/tests/fixtures/inplace-replace-oracle.rs`
const PRINTABLE_ASCII_START = 0x20
const PRINTABLE_ASCII_END = 0x7e

const TEXTS = [
    '5',
    '0',
    '9',
    '12',
    '007',
    '1.5',
    '1.15',
    '0.3',
    '0.1',
    '1.50',
    '99.99',
    '3.14159',
    '-5',
    '-1.5',
    '-0',
    '+3',
    '1.',
    '.5',
    '1e3',
    '1E3',
    '1e-7',
    'Infinity',
    '-Infinity',
    '0x10',
    '0b11',
    ' 5 ',
    '5 ',
    ' 5',
    '1,000',
    '١٢',
    '123456789012345678901234',
    '',
    'abc',
    'true',
    'false',
    'True',
    'False',
    'TRUE',
    'Private',
    'Public',
    'Friend',
    'ReadOnly',
    'Partial',
    'Protected',
    'WriteOnly',
    'public',
    'protected',
    'private',
]

const rustString = (text) =>
    '"' +
    Array.from(text)
        .map((character) => {
            const code = character.codePointAt(0)
            if (character === '"') return '\\"'
            if (character === '\\') return '\\\\'
            if (code >= PRINTABLE_ASCII_START && code <= PRINTABLE_ASCII_END) return character
            return `\\u{${code.toString(16)}}`
        })
        .join('') +
    '"'

const cases = TEXTS.flatMap((text) =>
    [false, true].map((up) => {
        const result = BasicInplaceReplace.INSTANCE.doNavigateValueSet(text, up)
        return `    (${rustString(text)}, ${up}, ${result === null ? 'None' : `Some(${rustString(result)})`}),`
    }),
)

writeFileSync(ORACLE_PATH, `const VALUE_SET_CASES: &[(&str, bool, Option<&str>)] = &[\n${cases.join('\n')}\n];\n`)
console.log(JSON.stringify({ texts: TEXTS.length, cases: cases.length }))

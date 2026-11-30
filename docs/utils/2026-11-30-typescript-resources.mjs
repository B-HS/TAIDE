import { mkdirSync, readFileSync, writeFileSync } from 'node:fs'
import { fileURLToPath } from 'node:url'
import { gzipSync } from 'node:zlib'

const MONACO = '/Users/hyunseokbyun/development/TAIDE/node_modules/monaco-editor'
const SOURCE = `${MONACO}/esm/vs/languages/features/typescript/lib`
const TARGET = fileURLToPath(new URL('../../native/taide-native-app/resources/typescript', import.meta.url))
const FILES = ['typescriptServices.js', 'lib.js']
const EXPORT_LINE = /\nexport \{[^\n]*\};\n?$/
const GZIP_LEVEL = 9
const EXPECTED_MONACO_VERSION = '0.56.0'
const EXPECTED_TYPESCRIPT_VERSION = '5.9.3'

const monacoVersion = JSON.parse(readFileSync(`${MONACO}/package.json`, 'utf8')).version
const typescriptVersion = readFileSync(`${SOURCE}/typescriptServicesMetadata.js`, 'utf8').match(/typescriptVersion = "([^"]+)"/)[1]
if (monacoVersion !== EXPECTED_MONACO_VERSION || typescriptVersion !== EXPECTED_TYPESCRIPT_VERSION) {
    throw new Error(`unexpected monaco ${monacoVersion} / typescript ${typescriptVersion}`)
}

mkdirSync(TARGET, { recursive: true })
const rows = FILES.map((name) => {
    const original = readFileSync(`${SOURCE}/${name}`, 'utf8')
    if (!EXPORT_LINE.test(original)) {
        throw new Error(`${name} does not end with one export line`)
    }
    const script = original.replace(EXPORT_LINE, '\n')
    if (script.includes('\0')) {
        throw new Error(`${name} contains a NUL character`)
    }
    const bytes = Buffer.from(script, 'utf8')
    const compressed = gzipSync(bytes, { level: GZIP_LEVEL })
    writeFileSync(`${TARGET}/${name}.gz`, compressed)
    return { name, original: Buffer.byteLength(original, 'utf8'), script: bytes.length, compressed: compressed.length }
})

console.log(JSON.stringify({ monacoVersion, typescriptVersion, rows }, null, 4))

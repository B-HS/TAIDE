import { writeFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'

const ORIGINAL_ROOT = '/Users/hyunseokbyun/development/TAIDE-lanes/old-taide'
const REPOSITORY_ROOT = join(dirname(fileURLToPath(import.meta.url)), '../..')
const FIXTURE = join(REPOSITORY_ROOT, 'native/taide-native-app/tests/fixtures/lsp-client-capabilities.json')
const INDENT = 4

Bun.plugin({
    name: 'monaco-uri-stub',
    setup: (build) => {
        build.module('@shared/lib/monaco/setup', () => ({
            exports: { monaco: { Uri: { file: (path) => ({ toString: () => `file://${path}` }) } } },
            loader: 'object',
        }))
    },
})

const { buildInitializeParams } = await import(join(ORIGINAL_ROOT, 'src/shared/lib/lsp/initialize-params.ts'))
const { capabilities } = buildInitializeParams(new Set(['/synthetic']))

writeFileSync(FIXTURE, `${JSON.stringify(capabilities, null, INDENT)}\n`)

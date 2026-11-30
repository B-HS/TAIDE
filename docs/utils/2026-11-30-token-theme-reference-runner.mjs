import { plugin } from 'bun'
import { fileURLToPath } from 'node:url'

const MAIN_NODE_MODULES = '/Users/hyunseokbyun/development/TAIDE/node_modules'
const GENERATOR_PATH = fileURLToPath(new URL('./2026-10-06-generate-syntax-reference.ts', import.meta.url))
const PACKAGE_SPECIFIER = /^(@shikijs\/|monaco-editor\/)/
const TOKEN_THEMES_FLAG = '--token-themes'

if (!Bun.argv.includes(TOKEN_THEMES_FLAG)) throw new Error(`run with ${TOKEN_THEMES_FLAG}: only the token theme references are regenerated here`)

const resolveFromMainNodeModules = (args) => {
    if (args.importer.startsWith(MAIN_NODE_MODULES)) return undefined
    return { path: Bun.resolveSync(args.path, MAIN_NODE_MODULES) }
}

plugin({
    name: 'main-repository-node-modules',
    setup: (build) => {
        build.onResolve({ filter: PACKAGE_SPECIFIER }, resolveFromMainNodeModules)
    },
})

await import(GENERATOR_PATH)
process.exit(0)

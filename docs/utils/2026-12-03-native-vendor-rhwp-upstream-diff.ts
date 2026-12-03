import { existsSync, readdirSync, readFileSync, statSync } from 'node:fs'
import { join, relative } from 'node:path'

const REPOSITORY = join(import.meta.dirname, '..', '..')
const FORK_ROOT = join(REPOSITORY, 'native', 'vendor', 'rhwp')
const IMPORTED_PATHS = ['src', 'Cargo.toml', 'LICENSE', 'THIRD_PARTY_LICENSES.md', 'saved/blank2010.hwp']
const UNSAFE_PATTERN = /\bunsafe\b/
const RUST_EXTENSION = '.rs'

const [, , upstreamRoot] = process.argv
if (!upstreamRoot) throw new Error('usage: bun 2026-12-03-native-vendor-rhwp-upstream-diff.ts <extracted upstream directory>')

const listFiles = (root: string, path: string): string[] => {
    const absolute = join(root, path)
    if (!existsSync(absolute)) return []
    if (statSync(absolute).isFile()) return [path]
    return readdirSync(absolute).flatMap((name) => listFiles(root, join(path, name)))
}

const unsafeLines = (root: string, path: string) =>
    readFileSync(join(root, path), 'utf8')
        .split('\n')
        .filter((line) => UNSAFE_PATTERN.test(line)).length

const upstreamFiles = new Set(IMPORTED_PATHS.flatMap((path) => listFiles(upstreamRoot, path)))
const forkFiles = new Set(IMPORTED_PATHS.flatMap((path) => listFiles(FORK_ROOT, path)))

const common = [...upstreamFiles].filter((path) => forkFiles.has(path)).sort()
const changed = common.filter((path) => !readFileSync(join(upstreamRoot, path)).equals(readFileSync(join(FORK_ROOT, path))))
const onlyFork = [...forkFiles].filter((path) => !upstreamFiles.has(path)).sort()
const onlyUpstream = [...upstreamFiles].filter((path) => !forkFiles.has(path)).sort()

console.log(`fork: ${relative(REPOSITORY, FORK_ROOT)}`)
console.log(`common ${common.length}, same ${common.length - changed.length}, changed ${changed.length}, only in fork ${onlyFork.length}, only upstream ${onlyUpstream.length}`)
console.log('')
console.log('| 파일 | 상태 | 상류 unsafe 줄 | fork unsafe 줄 |')
console.log('| --- | --- | --: | --: |')
changed.forEach((path) => {
    const isRust = path.endsWith(RUST_EXTENSION)
    console.log(`| ${path} | 변경 | ${isRust ? unsafeLines(upstreamRoot, path) : '-'} | ${isRust ? unsafeLines(FORK_ROOT, path) : '-'} |`)
})
onlyFork.forEach((path) => console.log(`| ${path} | fork에만 있음 | - | ${path.endsWith(RUST_EXTENSION) ? unsafeLines(FORK_ROOT, path) : '-'} |`))
onlyUpstream.forEach((path) => console.log(`| ${path} | 상류에만 있음 | ${path.endsWith(RUST_EXTENSION) ? unsafeLines(upstreamRoot, path) : '-'} | - |`))

const introduced = [...changed, ...onlyFork]
    .filter((path) => path.endsWith(RUST_EXTENSION))
    .reduce((total, path) => total + unsafeLines(FORK_ROOT, path) - (upstreamFiles.has(path) ? unsafeLines(upstreamRoot, path) : 0), 0)
console.log('')
console.log(`unsafe lines introduced by the fork: ${introduced}`)

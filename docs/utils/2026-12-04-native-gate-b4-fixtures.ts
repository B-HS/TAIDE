import { mkdir, readdir } from "node:fs/promises"
import { isAbsolute, join, resolve, sep } from "node:path"

const REPOSITORY = resolve(import.meta.dirname, "..", "..")
const USAGE = "usage: bun docs/utils/2026-12-04-native-gate-b4-fixtures.ts <absolute-target-directory>"
const LINE = "synthetic line 0123456789 abcdefghijklmnopqrstuvwxyz\n"
const TEXT_FIXTURES = [
    ["text-2mb.txt", 2_000_000],
    ["text-20mb.txt", 20_000_000],
    ["text-50mb.txt", 50_000_000],
] as const
const LINE_COUNT = 300_000
const TREE_FILE_COUNT = 10_000
const TAB_FILE_COUNT = 50
const WRITE_CONCURRENCY = 64
const CHUNK_BYTES = 1_000_000
const GIT_AUTHOR = ["-c", "user.name=synthetic", "-c", "user.email=synthetic@example.invalid"]

const fail = (message: string): never => {
    console.error(message)
    process.exit(1)
}

const targetArgument = process.argv[2]
if (targetArgument === undefined) fail(USAGE)
if (!isAbsolute(targetArgument)) fail(`${USAGE}\n대상 경로는 절대 경로여야 합니다: ${targetArgument}`)

const target = resolve(targetArgument)
if (target === REPOSITORY || target.startsWith(`${REPOSITORY}${sep}`)) {
    fail(`저장소 안에는 fixture를 만들지 않습니다: ${target}\n저장소 밖 임시 디렉터리를 넘기십시오.`)
}

const existing = await readdir(target).catch((error: NodeJS.ErrnoException) => {
    if (error.code === "ENOENT") return null
    return fail(`대상 경로를 읽지 못했습니다: ${target}: ${error.message}`)
})
if (existing !== null && existing.length > 0) {
    fail(`대상 경로가 비어 있지 않습니다. 빈 새 디렉터리를 넘기십시오: ${target}`)
}
await mkdir(target, { recursive: true })

const runGit = (args: string[]) => {
    const result = Bun.spawnSync(["git", ...args], { cwd: target, stdout: "pipe", stderr: "pipe" })
    if (result.exitCode !== 0) {
        fail(`git ${args.join(" ")} 실패(종료 ${result.exitCode}): ${result.stderr.toString().trim()}`)
    }
}

const fillChunk = (pattern: Buffer, size: number, offset: number): { bytes: Buffer; offset: number } => {
    const bytes = Buffer.allocUnsafe(size)
    let filled = 0
    let cursor = offset
    while (filled < size) {
        const take = Math.min(pattern.length - cursor, size - filled)
        pattern.copy(bytes, filled, cursor, cursor + take)
        filled += take
        cursor = (cursor + take) % pattern.length
    }
    return { bytes, offset: cursor }
}

const writeRepeated = async (path: string, size: number, patternText: string) => {
    const writer = Bun.file(path).writer()
    const pattern = Buffer.from(patternText)
    let offset = 0
    let written = 0
    while (written < size) {
        const take = Math.min(CHUNK_BYTES, size - written)
        const chunk = fillChunk(pattern, take, offset)
        await writer.write(chunk.bytes)
        offset = chunk.offset
        written += take
    }
    await writer.end()
}

const writeNumberedLines = async (path: string, count: number) => {
    const writer = Bun.file(path).writer()
    const batch = 10_000
    for (let start = 1; start <= count; start += batch) {
        const end = Math.min(start + batch - 1, count)
        let text = ""
        for (let number = start; number <= end; number += 1) text += `${number}\n`
        await writer.write(text)
    }
    await writer.end()
}

const createEmptyFiles = async (directory: string, names: string[]) => {
    for (let index = 0; index < names.length; index += WRITE_CONCURRENCY) {
        await Promise.all(names.slice(index, index + WRITE_CONCURRENCY).map((name) => Bun.write(join(directory, name), "")))
    }
}

const startedAt = performance.now()

for (const [name, size] of TEXT_FIXTURES) {
    await writeRepeated(join(target, name), size, LINE)
    console.log(`${name}: ${size} bytes`)
}

await writeNumberedLines(join(target, "lines-300k.txt"), LINE_COUNT)
console.log(`lines-300k.txt: ${LINE_COUNT} lines`)

const treeDirectory = join(target, "tree10k")
await mkdir(treeDirectory, { recursive: true })
const treeNames = Array.from({ length: TREE_FILE_COUNT }, (_, index) => `file-${String(index + 1).padStart(5, "0")}.txt`)
await createEmptyFiles(treeDirectory, treeNames)
console.log(`tree10k: ${treeNames.length} files`)

const tabsDirectory = join(target, "tabs50")
await mkdir(tabsDirectory, { recursive: true })
const tabNames = Array.from({ length: TAB_FILE_COUNT }, (_, index) => `tab-${String(index + 1).padStart(2, "0")}.txt`)
await createEmptyFiles(tabsDirectory, tabNames)
console.log(`tabs50: ${tabNames.length} files`)

runGit(["init", "-q"])
runGit(["add", "-A"])
runGit([...GIT_AUTHOR, "commit", "-qm", "synthetic"])
console.log("git: initialized with a single commit")

const elapsed = ((performance.now() - startedAt) / 1000).toFixed(1)
console.log(`fixture ready: ${target} (${elapsed}s)`)

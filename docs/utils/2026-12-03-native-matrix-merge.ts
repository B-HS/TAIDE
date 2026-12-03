import { $ } from 'bun'

const MATRIX = 'docs/quality-assurance/2026-10-09-native-function-matrix.md'
const ROW_PATTERN = /^\| ([a-z-]+-\d+[a-z]*) +\|/

const [, , laneRef, laneBase] = process.argv
if (!laneRef || !laneBase) {
    console.error('usage: bun 2026-12-03-native-matrix-merge.ts <lane ref> <lane base ref>')
    process.exit(1)
}

const read = async (ref: string) => (await $`git show ${`${ref}:${MATRIX}`}`.text()).split('\n')
const rowsOf = (lines: string[]) => new Map(lines.flatMap((line) => (ROW_PATTERN.test(line) ? [[line.match(ROW_PATTERN)![1], line] as const] : [])))

const ours = await read('HEAD')
const lane = rowsOf(await read(laneRef))
const base = rowsOf(await read(laneBase))
const changed = [...lane].filter(([id, line]) => base.get(id) !== line)
const added = changed.filter(([id]) => !base.has(id)).map(([id]) => id)
if (added.length > 0) {
    console.error(`lane added rows, merge by hand: ${added.join(' ')}`)
    process.exit(1)
}

const changedRows = new Map(changed)
const merged = ours.map((line) => changedRows.get(line.match(ROW_PATTERN)?.[1] ?? '') ?? line)
await Bun.write(MATRIX, merged.join('\n'))
console.log(`${changed.length} rows from ${laneRef}: ${changed.map(([id]) => id).join(' ')}`)

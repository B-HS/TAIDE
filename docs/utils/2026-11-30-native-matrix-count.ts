const MATRIX_PATH = new URL('../quality-assurance/2026-10-09-native-function-matrix.md', import.meta.url)
const ROW_PATTERN = /^\| ((?:shell|editor|terminal-agent|explorer-search|preview|git|settings|commands-ui)-\d+[a-z]*) +\|/
const STATUS_PATTERN = /\| (complete|partial|unwired|missing|not-applicable|frozen) +\|/
const EXCLUDED_FROM_DENOMINATOR = ['not-applicable', 'frozen']
const CLOSED_STATUSES = ['complete', ...EXCLUDED_FROM_DENOMINATOR]
const PERCENT = 100

const rows = (await Bun.file(MATRIX_PATH).text())
    .split('\n')
    .flatMap((line) => {
        const id = line.match(ROW_PATTERN)?.[1]
        return id ? [{ id, status: line.match(STATUS_PATTERN)?.[1] ?? 'unknown' }] : []
    })

const counts = rows.reduce<Record<string, number>>((result, row) => ({ ...result, [row.status]: (result[row.status] ?? 0) + 1 }), {})
const denominator = rows.length - EXCLUDED_FROM_DENOMINATOR.reduce((sum, status) => sum + (counts[status] ?? 0), 0)
const open = rows.filter((row) => !CLOSED_STATUSES.includes(row.status))

console.log(JSON.stringify({ ...counts, rows: rows.length, denominator, percent: (((counts.complete ?? 0) / denominator) * PERCENT).toFixed(1) }))
console.log(`${open.length} ${open.map((row) => `${row.id}(${row.status})`).join(' ')}`)

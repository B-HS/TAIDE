const MATRIX_PATH = new URL('../quality-assurance/2026-10-09-native-function-matrix.md', import.meta.url)
const ROW_PATTERN = /^\| ((?:shell|editor|terminal-agent|explorer-search|preview|git|settings|commands-ui)-\d+[a-z]*) +\|/
const STATUS_PATTERN = /\| (complete|partial|unwired|missing|not-applicable|frozen) +\|/
const REMOTE_ROW_PATTERN = /^\| (remote-[a-z-]+-\d+[a-z]*) +\|/
const EXCLUDED_FROM_DENOMINATOR = ['not-applicable', 'frozen']
const CLOSED_STATUSES = ['complete', ...EXCLUDED_FROM_DENOMINATOR]
const PERCENT = 100

const matrixLines = (await Bun.file(MATRIX_PATH).text()).split('\n')

const rows = matrixLines.flatMap((line) => {
    const id = line.match(ROW_PATTERN)?.[1]
    return id ? [{ id, status: line.match(STATUS_PATTERN)?.[1] ?? 'unknown' }] : []
})

const counts = rows.reduce<Record<string, number>>((result, row) => ({ ...result, [row.status]: (result[row.status] ?? 0) + 1 }), {})
const denominator = rows.length - EXCLUDED_FROM_DENOMINATOR.reduce((sum, status) => sum + (counts[status] ?? 0), 0)
const open = rows.filter((row) => !CLOSED_STATUSES.includes(row.status))

console.log(JSON.stringify({ ...counts, rows: rows.length, denominator, percent: (((counts.complete ?? 0) / denominator) * PERCENT).toFixed(1) }))
console.log(`${open.length} ${open.map((row) => `${row.id}(${row.status})`).join(' ')}`)

if (Bun.argv.includes('--areas')) {
    const AREAS = ['shell', 'editor', 'terminal-agent', 'explorer-search', 'preview', 'git', 'settings', 'commands-ui'] as const
    const STATUSES = ['complete', 'partial', 'unwired', 'missing', 'not-applicable', 'frozen'] as const
    const countIn = (area: string | null, status: string) =>
        rows.filter((row) => (area === null || row.id.replace(/-\d+[a-z]*$/, '') === area) && row.status === status).length
    const tableRow = (label: string, area: string | null) => {
        const cells = STATUSES.map((status) => countIn(area, status))
        return `| ${label} | ${cells.reduce((sum, count) => sum + count, 0)} | ${cells.join(' | ')} |`
    }

    console.log(`| 영역 | 행 | ${STATUSES.join(' | ')} |`)
    console.log(`| --- | --: | ${STATUSES.map(() => '--:').join(' | ')} |`)
    AREAS.forEach((area) => console.log(tableRow(area, area)))
    console.log(tableRow('합계', null))
}

if (Bun.argv.includes('--remote')) {
    const remoteRows = matrixLines.flatMap((line) => {
        const id = line.match(REMOTE_ROW_PATTERN)?.[1]
        return id ? [{ id, status: line.match(STATUS_PATTERN)?.[1] ?? 'unknown' }] : []
    })
    const remoteCounts = remoteRows.reduce<Record<string, number>>((result, row) => ({ ...result, [row.status]: (result[row.status] ?? 0) + 1 }), {})
    const remoteOpen = remoteRows.filter((row) => !CLOSED_STATUSES.includes(row.status))
    console.log(JSON.stringify({ scope: 'remote', ...remoteCounts, rows: remoteRows.length }))
    console.log(`${remoteOpen.length} ${remoteOpen.map((row) => `${row.id}(${row.status})`).join(' ')}`)
}

const ROOT = new URL('../../', import.meta.url).pathname
const MATRIX_PATH = `${ROOT}docs/quality-assurance/2026-10-09-native-function-matrix.md`
const AUDIT_PATH = `${ROOT}docs/quality-assurance/2026-12-03-native-gate-b1-matrix-audit.json`
const REPORT_PATH = `${ROOT}docs/quality-assurance/2026-12-03-native-gate-b1-matrix-audit.md`
const STATUS_CELL_PATTERN = /\| (complete)( +)\|/
const AREAS = ['shell', 'editor', 'terminal-agent', 'explorer-search', 'preview', 'git', 'settings', 'commands-ui'] as const
const VERDICTS = ['ok', 'weak', 'note-mismatch', 'unwired', 'missing'] as const
const NEXT_STATUS = { weak: 'partial', unwired: 'unwired', missing: 'missing', 'note-mismatch': 'complete' } as const
const VERDICT_NOTE = {
    weak: '구현과 제품 경로 도달은 확인했으나 그 동작을 단언하는 자동 검사를 찾지 못해 partial로 내림',
    unwired: '구현은 있으나 제품 경로에서 불리지 않아 unwired로 내림',
    missing: '행이 적은 동작의 구현을 찾지 못해 missing으로 내림',
    'note-mismatch': '구현·도달·검사는 확인했고 비고가 지금 코드와 달라 갱신이 필요함(판정 유지)',
} as const
const REPORT_NAME = '2026-12-03-native-gate-b1-matrix-audit.md'
const MANUAL_STATUS: Record<string, 'partial'> = { 'shell-43': 'partial' }

type Verdict = (typeof VERDICTS)[number]
type AuditRow = { id: string; verdict: Verdict; implementation: string; reach: string; tests: string; reason: string }
type Audit = { run: string; commit: string; chunks: { rows: AuditRow[] }[] }

const audit: Audit = await Bun.file(AUDIT_PATH).json()
const rows = audit.chunks.flatMap((chunk) => chunk.rows)
const flagged = rows.filter((row) => row.verdict !== 'ok')
const areaOf = (id: string) => id.replace(/-\d+[a-z]*$/, '')
const numberOf = (id: string) => Number(id.match(/-(\d+)[a-z]*$/)?.[1] ?? 0)
const cell = (text: string) => text.replaceAll('|', '\\|').replaceAll('\n', ' ')
const nextStatus = (row: AuditRow) => MANUAL_STATUS[row.id] ?? NEXT_STATUS[row.verdict as keyof typeof NEXT_STATUS]

if (Bun.argv.includes('--apply')) {
    const byId = new Map(flagged.map((row) => [row.id, row]))
    const lines = (await Bun.file(MATRIX_PATH).text()).split('\n').map((line) => {
        const id = line.match(/^\| ([a-z-]+-\d+[a-z]*) +\|/)?.[1]
        const row = id ? byId.get(id) : undefined
        if (!row || line.includes(REPORT_NAME)) return line
        const status = nextStatus(row)
        const withStatus = line.replace(STATUS_CELL_PATTERN, (_, current: string, padding: string) => {
            const width = current.length + padding.length
            return `| ${status.padEnd(width)}|`
        })
        const note = ` 재감사(2026-12-03, 31-B1): ${VERDICT_NOTE[row.verdict as keyof typeof VERDICT_NOTE]}. 근거 \`${REPORT_NAME}\`.`
        return withStatus.replace(/ *\|\s*$/, `${note} |`)
    })
    await Bun.write(MATRIX_PATH, lines.join('\n'))
}

const count = (area: string | null, verdict: Verdict) => rows.filter((row) => (area === null || areaOf(row.id) === area) && row.verdict === verdict).length
const summaryRow = (label: string, area: string | null) => {
    const cells = VERDICTS.map((verdict) => count(area, verdict))
    return `| ${label} | ${cells.reduce((sum, value) => sum + value, 0)} | ${cells.join(' | ')} |`
}
const sorted = [...flagged].sort((left, right) => AREAS.indexOf(areaOf(left.id) as (typeof AREAS)[number]) - AREAS.indexOf(areaOf(right.id) as (typeof AREAS)[number]) || numberOf(left.id) - numberOf(right.id))
const detail = (verdict: Verdict) =>
    sorted
        .filter((row) => row.verdict === verdict)
        .map((row) => `| ${row.id} | ${cell(row.implementation)} | ${cell(row.tests)} | ${cell(row.reason)} |`)
        .join('\n')

const report = `# 배치 31-B1: 기능표 재감사

> 작성일: 2026-12-03 · 대상 커밋: \`${audit.commit}\` · 실행: workflow \`${audit.run}\`(script \`docs/utils/2026-12-03-native-matrix-audit-workflow.js\`) · 원자료: \`2026-12-03-native-gate-b1-matrix-audit.json\`(행마다 구현 위치, 호출 사슬, 검사, 사유) · 이 문서는 \`bun docs/utils/2026-12-03-native-matrix-audit-apply.ts\`가 원자료에서 만듭니다.

## 1. 방법

- 기능표의 complete ${rows.length}행 전부를 영역별 20묶음으로 나눠 읽기 전용 작업자(sonnet·xhigh, 동시 3개)가 행마다 세 가지를 코드로 확인했습니다: 구현 위치, 제품 실행 경로(\`main.rs\` → \`NativeApplication\` → 영역 모듈·\`NativeShell\`)에서의 호출, 그 동작을 단언하는 자동 검사.
- 판정을 올리지 않고 근거가 없으면 내리는 방향입니다. 원본 TS와의 동작 일치와 사용자 실기 항목은 범위 밖입니다.
- 사전 기계 확인(\`bun docs/utils/2026-12-03-native-matrix-evidence.ts --list\`): 비고에 QA 문서·검사 이름이 backtick으로 적힌 163행 중 3행만 불일치 후보였고, 421행은 그런 표기가 없어 작업자 확인이 필요했습니다.
- 메인 확인: \`missing\`·\`unwired\` 3행은 메인이 코드로 다시 확인했습니다(5절). \`weak\`·\`note-mismatch\`는 수정 lane의 작업자가 행마다 다시 확인한 뒤 고칩니다.

## 2. 결과

| 영역 | 행 | ${VERDICTS.join(' | ')} |
| --- | --: | ${VERDICTS.map(() => '--:').join(' | ')} |
${AREAS.map((area) => summaryRow(area, area)).join('\n')}
${summaryRow('합계', null)}

- ok: 구현, 도달, 검사를 모두 확인.
- weak: 구현과 도달은 확인했으나 그 동작을 단언하는 자동 검사를 찾지 못함(또는 비고가 가리킨 검사·문서가 없음).
- note-mismatch: 세 가지는 확인했으나 비고가 지금 코드와 다름.
- unwired: 구현은 있으나 제품 경로에서 불리지 않음.
- missing: 행이 적은 동작의 구현을 찾지 못함.

## 3. 기능표 반영

- weak ${count(null, 'weak')}행은 partial로, unwired ${count(null, 'unwired')}행은 unwired로 내렸습니다. missing ${count(null, 'missing')}행 가운데 terminal-agent-10은 missing으로, shell-43은 partial로 내렸습니다(그룹 헤더·멤버·중복 소속 정리는 구현과 검사가 있고 미분류 구분선과 그룹 접근성 묶음만 없음).
- note-mismatch ${count(null, 'note-mismatch')}행은 판정을 유지하고 비고에 갱신 필요를 적었습니다.
- 각 행 비고 끝에 "재감사(2026-12-03, 31-B1)" 문장을 붙였습니다. 수정 lane이 근거를 채우면 그 문장을 결과로 바꾸고 판정을 되돌립니다.

## 4. 내린 행과 사유

### 4.1 missing

| 행 | 구현 | 검사 | 사유 |
| --- | --- | --- | --- |
${detail('missing')}

### 4.2 unwired

| 행 | 구현 | 검사 | 사유 |
| --- | --- | --- | --- |
${detail('unwired')}

### 4.3 weak

| 행 | 구현 | 검사 | 사유 |
| --- | --- | --- | --- |
${detail('weak')}

### 4.4 note-mismatch

| 행 | 구현 | 검사 | 사유 |
| --- | --- | --- | --- |
${detail('note-mismatch')}

## 5. 메인이 다시 확인한 3행

- terminal-agent-74(닫힌 프로젝트의 대기 요청 정리 루프): \`reconcile_stale_pending\`의 호출은 \`native/taide-native-app/src/ide-server-tests.rs\` 한 곳뿐입니다. 원본은 \`src-tauri/src/lib.rs\` 1070행의 1초 주기 루프(\`IDE_RECONCILE_INTERVAL_MS\`)가 부릅니다.
- terminal-agent-10(터미널 스크롤바의 끌 수 있는 thumb): \`terminal_surface.rs\`에서 scrollbar·thumb을 찾으면 폭 14를 예약하는 한 줄뿐입니다.
- shell-43(그룹 섹션 구성): 원본 \`src/widgets/app-sidebar/app-sidebar.tsx\` 155~177행은 그룹마다 \`role='group'\` 묶음을 두고, 그룹과 미분류가 함께 있으면 미분류 묶음 위에 구분선을 그립니다. \`native/taide-native-ui/src/shell.rs\`의 \`rail.ungrouped\` 루프 앞에는 구분선이 없습니다.

## 6. 다음

- 영역별 수정 lane이 내린 행을 닫습니다: weak는 기존 검사를 찾아 비고에 적거나 검사를 추가하고, missing·unwired는 원본을 확인해 구현·연결하고, note-mismatch는 비고를 고칩니다.
`
await Bun.write(REPORT_PATH, report)
console.log(JSON.stringify(Object.fromEntries(VERDICTS.map((verdict) => [verdict, count(null, verdict)]))))

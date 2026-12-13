import { readFile, writeFile } from 'node:fs/promises'

const SEVERITIES = ['critical', 'high', 'medium', 'low'] as const
const VERDICTS = ['confirmed', 'uncertain', 'refuted', 'unverified'] as const
const USAGE = 'usage: bun docs/utils/2026-12-13-native-review-summary.ts <workflow output json> <out json> <out md>'

type Severity = (typeof SEVERITIES)[number]
type Verdict = (typeof VERDICTS)[number]

type Finding = {
    id: string
    severity: Severity
    category: string
    file: string
    line: number
    title: string
    evidence: string
    failureScenario: string
    suggestedFix?: string
    suggestedCheck?: string
    confidence: string
    verdict: Verdict
    verifiedSeverity: Severity
    verdictReason: string
}

type Area = {
    area: string
    title: string
    summary: string
    coverage: { readFully: string[]; skimmed: string[]; notCovered: string[] }
    verified: boolean
    findings: Finding[]
}

const [outputPath, jsonPath, markdownPath] = process.argv.slice(2)
if (!outputPath || !jsonPath || !markdownPath) {
    console.error(USAGE)
    process.exit(2)
}

const output: { result: Area[] } = JSON.parse(await readFile(outputPath, 'utf8'))
const areas = output.result

const escapeCell = (text: string) => text.replaceAll('|', '\\|').replaceAll('\n', ' ')

const countBy = (findings: Finding[], verdict: Verdict) =>
    SEVERITIES.map((severity) => findings.filter((finding) => finding.verdict === verdict && finding.verifiedSeverity === severity).length)

const allFindings = areas.flatMap((area) => area.findings)

const totalRows = VERDICTS.map((verdict) => {
    const counts = countBy(allFindings, verdict)
    return `| ${verdict} | ${counts.reduce((sum, count) => sum + count, 0)} | ${counts.join(' | ')} |`
})

const areaRows = areas.map((area) => {
    const confirmed = countBy(area.findings, 'confirmed')
    const count = (verdict: Verdict) => area.findings.filter((finding) => finding.verdict === verdict).length
    return `| ${area.area} | ${escapeCell(area.title)} | ${area.findings.length} | ${confirmed.join(' / ')} | ${count('uncertain')} | ${count('refuted')} |`
})

const severityRank = (severity: Severity) => SEVERITIES.indexOf(severity)
const verdictRank = (verdict: Verdict) => VERDICTS.indexOf(verdict)

const areaSections = areas.map((area) => {
    const rows = area.findings
        .toSorted(
            (left, right) =>
                verdictRank(left.verdict) - verdictRank(right.verdict) || severityRank(left.verifiedSeverity) - severityRank(right.verifiedSeverity),
        )
        .map(
            (finding) =>
                `| ${finding.id} | ${finding.verdict} | ${finding.verifiedSeverity} | ${finding.category} | \`${finding.file}:${finding.line}\` | ${escapeCell(finding.title)} |`,
        )
    return [
        `### ${area.area}: ${area.title}`,
        '',
        '| id | 판정 | 심각도 | 분류 | 위치 | 제목 |',
        '| --- | --- | --- | --- | --- | --- |',
        ...rows,
        '',
        `보지 못한 파일: ${area.coverage.notCovered.length === 0 ? '없음' : area.coverage.notCovered.map((path) => escapeCell(path)).join(', ')}`,
        '',
    ].join('\n')
})

const markdown = [
    '## 판정별 집계',
    '',
    '| 판정 | 합계 | critical | high | medium | low |',
    '| --- | --- | --- | --- | --- | --- |',
    ...totalRows,
    '',
    '## 영역별 집계',
    '',
    '| 영역 | 내용 | finding | confirmed (critical / high / medium / low) | uncertain | refuted |',
    '| --- | --- | --- | --- | --- | --- |',
    ...areaRows,
    '',
    '## 영역별 finding',
    '',
    ...areaSections,
].join('\n')

await writeFile(jsonPath, `${JSON.stringify(areas, null, 4)}\n`)
await writeFile(markdownPath, markdown)
console.log(`areas ${areas.length}, findings ${allFindings.length}`)

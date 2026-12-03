import { readdirSync } from 'node:fs'
import { join } from 'node:path'

const REPORT_EXTENSION = '.json'

type Advisory = { id: string; title: string; date: string }
type Finding = { advisory: Advisory | null; package: { name: string; version: string }; kind?: string }
type Report = {
    database?: { 'advisory-count': number; 'last-updated': string }
    lockfile?: { 'dependency-count': number }
    vulnerabilities: { count: number; list: Finding[] }
    warnings: Record<string, Finding[]>
}

const [, , directory] = process.argv
if (!directory) throw new Error('usage: bun 2026-12-03-native-cargo-audit-summary.ts <output directory of the audit script>')

const describe = (finding: Finding) => {
    const target = `${finding.package.name} ${finding.package.version}`
    return finding.advisory ? `${finding.advisory.id} ${target} (${finding.advisory.title})` : target
}

const names = readdirSync(directory)
    .filter((name) => name.endsWith(REPORT_EXTENSION))
    .sort()

console.log('| lockfile | 의존 수 | 취약점 | 경고 |')
console.log('| --- | --: | --: | --- |')

const details: string[] = []
for (const name of names) {
    const report: Report = await Bun.file(join(directory, name)).json()
    const warnings = Object.entries(report.warnings ?? {})
    const warningCell = warnings.length === 0 ? '없음' : warnings.map(([kind, list]) => `${kind} ${list.length}`).join(', ')
    const label = name.slice(0, -REPORT_EXTENSION.length)
    console.log(`| ${label} | ${report.lockfile?.['dependency-count'] ?? '?'} | ${report.vulnerabilities.count} | ${warningCell} |`)
    report.vulnerabilities.list.forEach((finding) => details.push(`- ${label} 취약점: ${describe(finding)}`))
    warnings.forEach(([kind, list]) => list.forEach((finding) => details.push(`- ${label} ${kind}: ${describe(finding)}`)))
    if (name === names[0] && report.database) {
        details.unshift(`- advisory DB: ${report.database['advisory-count']}건, 마지막 갱신 ${report.database['last-updated']}`)
    }
}

console.log('')
details.forEach((line) => console.log(line))

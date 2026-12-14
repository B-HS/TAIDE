import { mkdir, readFile, writeFile } from 'node:fs/promises'
import { join } from 'node:path'

const REPO_ROOT = join(import.meta.dir, '..', '..')
const LANES_DIRECTORY = join(import.meta.dir, '2026-12-13-native-fix-lanes')
const PLAN_PATH = join(LANES_DIRECTORY, 'plan.json')
const FINDINGS_DIRECTORY = join(LANES_DIRECTORY, 'findings')
const COMMON_NOTE_PATH = join(LANES_DIRECTORY, 'fix-common-note.md')
const FINDINGS_RELATIVE_DIRECTORY = 'docs/utils/2026-12-13-native-fix-lanes/findings'
const LANE_WORKSPACE = '/Users/hyunseokbyun/development/TAIDE-lanes'
const AREA_DOCS = ['20-gates-31-33.md', '03-architecture.md']
const ASSIGNABLE_VERDICTS = new Set(['confirmed', 'uncertain'])
const LANE_FLAG = '--lane'
const BASE_FLAG = '--base'
const WITH_FLAG = '--with'
const DATE_FLAG = '--date'
const USAGE = `usage: bun docs/utils/2026-12-13-native-fix-lane-plan.ts [${LANE_FLAG} <lane key> ${BASE_FLAG} <commit> [${WITH_FLAG} <lane,lane>] [${DATE_FLAG} <QA 문서 날짜>]]`
const REMOTE_CARGO_RULE = 'Cargo.toml·Cargo.lock 은 바꾸지 않습니다. 새 의존이나 feature 가 꼭 필요하면 구현하지 말고 needsUserDecision 에 적습니다.'
const REMOTE_WEB_RULE =
    'native/taide-remote-web 의 동결은 2026-12-04 사용자 결정으로 풀렸습니다. 이 lane 은 그 crate 의 소스와 검사를 이 lane 의 finding 을 고치는 범위에서 바꿉니다. Cargo.toml 과 lockfile 은 바꾸지 않습니다.'
const REMOTE_REVIEW_SCOPE = 'Cargo 변경, 이 lane 의 finding 과 무관한 remote-web·UI crate 변경, 네트워크 사용'
const DESKTOP_EXCEPTIONS =
    '이 lane 은 .github/workflows 의 yml, scripts/package-native.ts, docs/utils 의 게이트·판정 script, src/ 아래 TS 검사 파일을 finding 을 고치는 범위에서 바꿉니다. TS 검사는 "bun test <worktree 아래 검사 파일 절대 경로>" 한 줄로 실행하고, worktree 에 node_modules 가 없어 실행할 수 없는 검사는 "실행하지 않음"으로 적습니다(메인이 병합 뒤 실행). yml 의 실제 실행 확인은 하지 않습니다.'
const REMOTE_CHECKS = [
    'cargo test --quiet --manifest-path <worktree>/native/taide-remote-web/Cargo.toml --features inspection --no-fail-fast <공통 꼬리> (게이트 gate-1213d, 5ed292ab 기준 283 통과)',
    'cargo check --quiet --manifest-path <worktree>/native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib --features web-entry <공통 꼬리>',
    'cargo check --quiet --manifest-path <worktree>/native/taide-remote-web/tests/browser-probe/Cargo.toml --target wasm32-unknown-unknown --lib <공통 꼬리>',
    'cargo fmt --manifest-path <worktree>/native/taide-remote-web/Cargo.toml -- --check',
    'UI crate 를 고쳤으면 cargo test --quiet --manifest-path <worktree>/native/taide-native-ui/Cargo.toml --features native-host,inspection --no-fail-fast <공통 꼬리> -- --skip snippet_ 와 앱 cargo check --all-targets (UI 전체 게이트 gate-1213d, 5ed292ab 기준 1071 통과, snippet 검사 포함)',
]
const DESKTOP_CHECKS = [
    '고친 crate 의 cargo check --quiet --all-targets 와 관련 이름 필터 검사(앱 lib 는 -- --test-threads=2)',
    'cargo clippy --quiet --manifest-path <worktree>/native/taide-native-app/Cargo.toml --all-targets --no-deps <공통 꼬리> -- -D warnings (앱을 고쳤을 때)',
    'cargo fmt --manifest-path <고친 crate 의 Cargo.toml> -- --check',
    'bash -n <고친 sh script> (문법 확인)',
]

type Finding = {
    id: string
    category: string
    file: string
    line: number
    title: string
    evidence: string
    failureScenario: string
    suggestedFix?: string
    suggestedCheck?: string
    verdict: string
    verifiedSeverity: string
    verdictReason: string
}

type Bundle = { key: string; title: string; findings: string[]; decisions: string[] }
type Lane = { key: string; wave: number; remote: boolean; owns: string; scope: string; bundles: Bundle[] }
type Plan = { review: string; date: string; lanes: Lane[] }

const readJson = async <T>(path: string): Promise<T> => JSON.parse(await readFile(path, 'utf8'))

const flagValue = (name: string) => {
    const index = process.argv.indexOf(name)
    return index < 0 ? undefined : process.argv[index + 1]
}

const plan = await readJson<Plan>(PLAN_PATH)
const areas = await readJson<{ findings: Finding[] }[]>(join(REPO_ROOT, plan.review))
const findingById = new Map(areas.flatMap((area) => area.findings).map((finding) => [finding.id, finding]))

const assignedIds = plan.lanes.flatMap((lane) => lane.bundles.flatMap((bundle) => bundle.findings))
const assignmentCount = Map.groupBy(assignedIds, (id) => id)
const unknownIds = assignedIds.filter((id) => !findingById.has(id))
const duplicateIds = [...assignmentCount.entries()].filter(([, ids]) => ids.length > 1).map(([id]) => id)
const notAssignable = assignedIds.filter((id) => findingById.has(id) && !ASSIGNABLE_VERDICTS.has(findingById.get(id)?.verdict ?? ''))
const unassignedIds = [...findingById.values()]
    .filter((finding) => ASSIGNABLE_VERDICTS.has(finding.verdict) && !assignmentCount.has(finding.id))
    .map((finding) => finding.id)

const problems = [
    ['unknown', unknownIds],
    ['duplicate', duplicateIds],
    ['refuted but assigned', notAssignable],
    ['unassigned', unassignedIds],
] as const
const failed = problems.filter(([, ids]) => ids.length > 0)
if (failed.length > 0) {
    failed.forEach(([name, ids]) => console.error(`${name}: ${ids.join(', ')}`))
    process.exit(1)
}

const findingSection = (finding: Finding) =>
    [
        `## ${finding.id} (${finding.verdict}, ${finding.verifiedSeverity}, ${finding.category})`,
        '',
        `- 위치: \`${finding.file}:${finding.line}\``,
        `- 제목: ${finding.title}`,
        '',
        '### 근거',
        '',
        finding.evidence,
        '',
        '### 실패 시나리오',
        '',
        finding.failureScenario,
        '',
        '### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)',
        '',
        finding.suggestedFix ?? '없음',
        '',
        '### 확인 명령 제안',
        '',
        finding.suggestedCheck ?? '없음',
        '',
        '### 반증 검증 사유',
        '',
        finding.verdictReason,
        '',
    ].join('\n')

const findingsFileName = (lane: Lane, bundle: Bundle) => `${lane.key}-${bundle.key}.md`

await mkdir(FINDINGS_DIRECTORY, { recursive: true })
for (const lane of plan.lanes) {
    for (const bundle of lane.bundles) {
        const findings = bundle.findings.flatMap((id) => findingById.get(id) ?? [])
        const header = [
            `# ${lane.key} / ${bundle.key}: ${bundle.title}`,
            '',
            `> 2026-12-13 검토(\`${plan.review}\`)에서 이 묶음에 배정한 finding ${findings.length}건의 전문입니다. \`bun docs/utils/2026-12-13-native-fix-lane-plan.ts\`가 만든 파일이므로 직접 고치지 않습니다.`,
            '> 줄 번호는 검토 시점(3b5fdeef) 기준입니다.',
            '',
        ].join('\n')
        await writeFile(join(FINDINGS_DIRECTORY, findingsFileName(lane, bundle)), `${header}${findings.map(findingSection).join('\n')}`)
    }
}
console.log(`findings ${assignedIds.length} in ${plan.lanes.length} lanes`)

const laneKey = flagValue(LANE_FLAG)
if (laneKey) {
    const base = flagValue(BASE_FLAG)
    const lane = plan.lanes.find((candidate) => candidate.key === laneKey)
    if (!base || !lane) {
        console.error(USAGE)
        process.exit(2)
    }
    const concurrent = (flagValue(WITH_FLAG) ?? '').split(',').filter((key) => key.length > 0)
    const date = flagValue(DATE_FLAG) ?? plan.date
    const checks = lane.remote ? REMOTE_CHECKS : DESKTOP_CHECKS
    const brief = (bundle: Bundle) =>
        [
            `${bundle.title}. finding ${bundle.findings.length}건을 고칩니다.`,
            `finding 전문: ${FINDINGS_RELATIVE_DIRECTORY}/${findingsFileName(lane, bundle)} (처음에 끝까지 읽습니다. 기능표 행이 아니라 이 파일의 id 가 대상입니다)`,
            `이 lane 이 고치는 파일: ${lane.owns}`,
            '메인 채택 결정:',
            ...bundle.decisions.map((decision, index) => `${index + 1}. ${decision}`),
            '검사(공통 꼬리는 절대 규칙의 cargo 형식):',
            ...checks.map((check) => `- ${check}`),
            `QA 문서: docs/quality-assurance/${date}-native-lane-${lane.key}-${bundle.key}.md`,
        ].join('\n')
    const instruction = {
        commonNote: COMMON_NOTE_PATH,
        base,
        date,
        lanes: [lane.key, ...concurrent],
        lane: {
            key: lane.key,
            root: `${LANE_WORKSPACE}/${lane.key}`,
            target: `${LANE_WORKSPACE}/targets/${lane.key}`,
            docs: AREA_DOCS,
            specs: [],
            ...(lane.remote
                ? { cargoRule: REMOTE_CARGO_RULE, remoteWebRule: REMOTE_WEB_RULE, reviewScopeRule: REMOTE_REVIEW_SCOPE }
                : { exceptions: DESKTOP_EXCEPTIONS }),
            note: `\n# 이 lane(${lane.key})의 범위\n${lane.scope}\n묶음은 위에서부터 직렬로 합니다. 대상은 기능표 행이 아니라 finding id 이므로 실행 순서 2번의 "기능표에서 대상 행" 대신 묶음의 finding 전문 파일을 읽습니다.`,
            bundles: lane.bundles.map((bundle) => ({ key: bundle.key, ids: bundle.findings, brief: brief(bundle) })),
        },
    }
    const instructionPath = join(LANES_DIRECTORY, `${lane.key}.json`)
    await writeFile(instructionPath, `${JSON.stringify(instruction, null, 4)}\n`)
    console.log(`${instructionPath} base=${base} bundles=${lane.bundles.map((bundle) => bundle.key).join(',')}`)
}

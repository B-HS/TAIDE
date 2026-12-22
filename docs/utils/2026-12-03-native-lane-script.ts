import { resolve } from 'node:path'

const RECORDED_ROOT = '/Users/hyunseokbyun/development/TAIDE'
const MACHINE_NOTE_ENV = 'TAIDE_LANE_MACHINE_NOTE'
const REPOSITORY_ROOT = resolve(import.meta.dir, '../..')
const LANE_SCRIPT = `${import.meta.dir}/2026-11-09-native-lane-workflow.js`
const BODY_START = 'const MAIN = '
const COMMON_ARGS_KEY = 'commonNote'
const PROMPTS_FLAG = '--prompts'
const USAGE = 'usage: bun 2026-12-03-native-lane-script.ts <args.json> <out.js> [--prompts <out.md>]'
const IMPLEMENT_PLACEHOLDER = {
    bundle: '<이 묶음의 이름>',
    summary: '<구현 단계가 돌려준 요약>',
    idStatus: [{ id: '<ID>', status: '<판정>', remaining: '<남은 것>' }],
    changedFiles: [],
    verification: [],
    unresolved: ['<구현 단계가 돌려준 미해결 항목>'],
    needsUserDecision: [],
    qaDocPath: '<QA 문서 경로>',
}
const REVIEW_PLACEHOLDER = {
    verdict: 'needs-fix',
    blocking: [{ file: '<파일>', problem: '<리뷰가 찾은 결함>', failureScenario: '<재현 시나리오>', fix: '<수정 방향>' }],
    nonBlocking: ['<리뷰의 비차단 항목>'],
    statusOverclaims: ['<리뷰가 과대 판정이라고 본 항목>'],
}
const RETURN_FORMAT = `구현·수정 단계는 마지막에 다음 필드를 가진 JSON 하나로 답합니다: bundle, summary, idStatus(각 항목 id·status·remaining), changedFiles, verification(각 항목 command·exitCode·result), unresolved, needsUserDecision, qaDocPath.
리뷰 단계는 다음 필드를 가진 JSON 하나로 답합니다: verdict("pass" 또는 "needs-fix"), blocking(각 항목 file·line·ids·problem·failureScenario·fix), nonBlocking, statusOverclaims.`

type Step = { label: string; model: string; effort: string; prompt: string }
type AgentOptions = { label: string; model: string; effort: string }
type LaneBundle = { key: string }

const [, , argsPath, outPath, flag, promptsPath] = process.argv
if (!argsPath || !outPath || (flag !== undefined && (flag !== PROMPTS_FLAG || !promptsPath))) {
    console.error(USAGE)
    process.exit(1)
}

const localize = (text: string) => text.replaceAll(RECORDED_ROOT, REPOSITORY_ROOT)

const source = localize(await Bun.file(LANE_SCRIPT).text())
const bodyIndex = source.indexOf(BODY_START)
if (bodyIndex < 0) {
    console.error(`${LANE_SCRIPT}: "${BODY_START}" not found`)
    process.exit(1)
}

const parsed = JSON.parse(localize(await Bun.file(argsPath).text()))
const commonNote = parsed[COMMON_ARGS_KEY] ? localize(await Bun.file(parsed[COMMON_ARGS_KEY]).text()) : ''
const machineNotePath = process.env[MACHINE_NOTE_ENV]
const machineNote = machineNotePath ? `\n${await Bun.file(machineNotePath).text()}` : ''
const args = {
    base: parsed.base,
    date: parsed.date,
    lanes: parsed.lanes,
    lane: { ...parsed.lane, note: `${commonNote}${parsed.lane.note ?? ''}`, exceptions: `${parsed.lane.exceptions ?? ''}${machineNote}` },
}
const body = `const ARGS = ${JSON.stringify(args)};\n${source.slice(bodyIndex).replaceAll('args.', 'ARGS.')}`

await Bun.write(outPath, `${source.slice(0, bodyIndex)}${body}`)
console.log(`${outPath} lane=${args.lane.key} bundles=${args.lane.bundles.map((bundle: LaneBundle) => bundle.key).join(',')} note=${args.lane.note.length}`)

if (promptsPath) {
    const modulePath = `${outPath}.prompts.mjs`
    await Bun.write(modulePath, `export default async (agent, phase, log) => {\n${body}\n}\n`)
    const steps: Step[] = []
    const agent = async (prompt: string, options: AgentOptions) => {
        steps.push({ label: options.label, model: options.model, effort: options.effort, prompt })
        return options.label.startsWith('review:') ? REVIEW_PLACEHOLDER : IMPLEMENT_PLACEHOLDER
    }
    const run = (await import(modulePath)).default
    await run(agent, () => undefined, () => undefined)
    const sections = steps.map(
        (step, index) => `## ${index + 1}단계: ${step.label} (모델 ${step.model}, effort ${step.effort})\n\n\`\`\`\`text\n${step.prompt.trim()}\n\`\`\`\`\n`,
    )
    const header = `# lane ${args.lane.key} 작업자 지시문 전문

> 이 파일은 \`bun docs/utils/2026-12-03-native-lane-script.ts ${argsPath} <out.js> ${PROMPTS_FLAG} <이 파일>\`이 만든 것입니다. 고치려면 지시문 원본(\`${argsPath}\`)을 고치고 다시 만듭니다.

Workflow 도구가 없는 실행 환경에서도 같은 lane을 그대로 돌릴 수 있게, 작업자에게 주는 지시문을 단계 순서대로 적었습니다. 절차는 \`docs/memory/2026-10-28-native-lane-operations.md\` 8절입니다.

- 기준 커밋: \`${args.base}\`. worktree \`${args.lane.root}\`(브랜치 \`lane/${args.lane.key}\`), cargo target \`${args.lane.target}\`.
- 단계마다 새 작업자 세션 하나를 worktree 에서 실행하고, 아래 지시문 전체를 그대로 줍니다. 구현 묶음은 적힌 순서대로 하나씩 합니다(동시에 돌리지 않음).
- 리뷰 단계 지시문의 "작업자 요약" JSON 과 수정 단계 지시문의 "차단"·"과대 판정"·"비차단" JSON 은 자리표시자입니다. 앞 단계가 실제로 돌려준 값으로 바꿔 넣습니다.
- 수정 단계는 리뷰의 verdict 가 "needs-fix"이거나 statusOverclaims 가 비어 있지 않을 때만 실행합니다.
- 모델: 구현·수정은 가장 강한 코딩 모델을 최고 추론 강도로(이 저장소의 합의는 opus·xhigh), 리뷰는 구현과 다른 모델로(sonnet·xhigh) 실행합니다. 해당 모델이 없는 환경에서는 같은 역할 구분만 지킵니다.
- 반환 형식: ${RETURN_FORMAT.replaceAll('\n', ' ')}

`
    await Bun.write(promptsPath, `${header}${sections.join('\n')}`)
    console.log(`${promptsPath} steps=${steps.map((step) => step.label).join(', ')}`)
}

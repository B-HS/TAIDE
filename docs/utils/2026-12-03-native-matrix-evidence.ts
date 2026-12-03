import { Glob } from 'bun'

const ROOT = new URL('../../', import.meta.url).pathname
const MATRIX_PATH = `${ROOT}docs/quality-assurance/2026-10-09-native-function-matrix.md`
const ROW_PATTERN = /^\| ((?:shell|editor|terminal-agent|explorer-search|preview|git|settings|commands-ui)-\d+[a-z]*) +\|/
const STATUS_PATTERN = /\| (complete|partial|unwired|missing|not-applicable|frozen) +\|/
const BACKTICK_PATTERN = /`([^`]+)`/g
const QA_DOC_PATTERN = /^20\d\d-\d\d-\d\d-[A-Za-z0-9-]+\.md$/
const TEST_NAME_PATTERN = /^[A-Za-z0-9_가-힣]+$/
const HANGUL_PATTERN = /[가-힣]/
const TEST_MODULE_SUFFIX = '_tests'
const DEFINITION_PATTERN = /\b(?:fn|mod) ([A-Za-z0-9_가-힣]+)/g
const SOURCE_GLOBS = ['native/**/*.rs', 'crates/**/*.rs']
const SKIPPED_SOURCE_PARTS = ['/target/', '/vendor/']
const DOC_GLOB = 'docs/**/*.md'
const ELLIPSIS = '…'

const definitions = new Set<string>()
for (const pattern of SOURCE_GLOBS) {
    for await (const path of new Glob(pattern).scan({ cwd: ROOT })) {
        if (SKIPPED_SOURCE_PARTS.some((part) => `/${path}`.includes(part))) continue
        for (const match of (await Bun.file(`${ROOT}${path}`).text()).matchAll(DEFINITION_PATTERN)) definitions.add(match[1])
    }
}

const docNames = new Set<string>()
for await (const path of new Glob(DOC_GLOB).scan({ cwd: ROOT })) docNames.add(path.split('/').at(-1) ?? path)

const definitionList = [...definitions]
const isDefined = (name: string) => {
    if (!name.includes(ELLIPSIS)) return definitions.has(name)
    const [prefix, suffix = ''] = name.split(ELLIPSIS)
    return definitionList.some((candidate) => candidate.startsWith(prefix) && candidate.endsWith(suffix))
}

const isTestReference = (token: string) =>
    TEST_NAME_PATTERN.test(token.replaceAll(ELLIPSIS, '')) && token.includes('_') && (HANGUL_PATTERN.test(token) || token.endsWith(TEST_MODULE_SUFFIX))

const rows = (await Bun.file(MATRIX_PATH).text()).split('\n').flatMap((line) => {
    const id = line.match(ROW_PATTERN)?.[1]
    if (!id) return []
    const tokens = [...line.matchAll(BACKTICK_PATTERN)].map((match) => match[1])
    const docs = tokens.filter((token) => QA_DOC_PATTERN.test(token))
    const tests = tokens.filter(isTestReference)
    return [
        {
            id,
            status: line.match(STATUS_PATTERN)?.[1] ?? 'unknown',
            docs: docs.length,
            tests: tests.length,
            missingDocs: [...new Set(docs.filter((doc) => !docNames.has(doc)))],
            missingTests: [...new Set(tests.filter((test) => !isDefined(test)))],
        },
    ]
})

const complete = rows.filter((row) => row.status === 'complete')
const withoutEvidence = complete.filter((row) => row.docs === 0 && row.tests === 0)
const withMissing = complete.filter((row) => row.missingDocs.length > 0 || row.missingTests.length > 0)

console.log(
    JSON.stringify({
        rows: rows.length,
        complete: complete.length,
        definitions: definitions.size,
        docs: docNames.size,
        completeWithoutDocOrTestReference: withoutEvidence.length,
        completeWithMissingReference: withMissing.length,
    }),
)
if (Bun.argv.includes('--list')) {
    console.log(`근거 표기 없음: ${withoutEvidence.map((row) => row.id).join(' ')}`)
    withMissing.forEach((row) => console.log(`${row.id} docs=[${row.missingDocs.join(', ')}] tests=[${row.missingTests.join(', ')}]`))
}

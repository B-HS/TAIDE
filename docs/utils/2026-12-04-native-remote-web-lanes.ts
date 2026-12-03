import { join } from 'node:path'

const REPOSITORY = join(import.meta.dirname, '..', '..')
const SPEC_PATH = 'docs/research/2026-12-03-native-remote-web-unfreeze-spec.md'
const LANES_DIRECTORY = 'docs/utils/2026-12-03-native-lanes'
const COMMON_NOTE = '/Users/hyunseokbyun/development/TAIDE/docs/utils/2026-12-03-native-lanes/remote-web-common-note.md'
const WORKTREE_ROOT = '/Users/hyunseokbyun/development/TAIDE-lanes'
const TABLE_START = '### 6.1 lane과 묶음'
const TABLE_END = '### 6.2'
const COLUMN_COUNT = 7
const ESCAPED_PIPE = '\\|'
const PIPE_PLACEHOLDER = '\u0000'
const CARGO_RULE =
    'Cargo.toml·Cargo.lock 은 사양 7.2절 표에 적힌 변경만, 그 절의 lock 갱신 절차로 합니다. 표에 없는 새 외부 의존이나 버전 변경이 필요하면 구현하지 말고 needsUserDecision 에 적습니다.'
const REMOTE_WEB_RULE =
    'native/taide-remote-web 의 동결은 2026-12-04 사용자 결정으로 풀렸습니다. 이 lane 은 그 crate 의 소스·Cargo.toml·lockfile 을 공통 배경에 적힌 범위 안에서 바꿉니다.'
const REVIEW_SCOPE_RULE = '사양 7.2절 표 밖의 Cargo 변경, 공통 배경의 허용 범위를 넘는 remote-web 변경과 네트워크 사용'
const NETWORK_EXCEPTIONS: Record<string, string> = {
    'rw-entry':
        '묶음 a2 에서만 wasm-bindgen CLI 0.2.129 를 cargo install --locked --version =0.2.129 --root <빌드 디렉터리 아래 경로> 로 설치하는 네트워크 사용을 허용합니다(사양 5.2절 A). 그 밖의 네트워크 사용은 금지입니다.',
    'rw-base':
        '묶음 b3 에서만 Noto Sans KR 과 Noto Sans JP 글꼴 파일과 라이선스 전문을 공식 배포처에서 받는 네트워크 사용을 허용합니다. 받은 URL·버전·SHA-256 을 QA 와 저장소에 기록합니다. 그 밖의 네트워크 사용은 금지입니다.',
}

type Row = { lane: string; bundle: string; files: string; done: string; checks: string; requires: string; size: string }

const spec = await Bun.file(join(REPOSITORY, SPEC_PATH)).text()
const section = spec.slice(spec.indexOf(TABLE_START), spec.indexOf(TABLE_END))

const rows = section
    .split('\n')
    .filter((line) => line.startsWith('| ') && !line.startsWith('| lane') && !line.startsWith('| ---'))
    .map((line) =>
        line
            .replaceAll(ESCAPED_PIPE, PIPE_PLACEHOLDER)
            .split('|')
            .slice(1, -1)
            .map((cell) => cell.replaceAll(PIPE_PLACEHOLDER, '|').trim()),
    )
    .map((cells) => {
        if (cells.length !== COLUMN_COUNT) throw new Error(`unexpected column count ${cells.length}: ${cells[1]}`)
        const [lane, bundle, files, done, checks, requires, size] = cells
        return { lane, bundle, files, done, checks, requires, size }
    })

const lanes = new Map<string, { letter: string; key: string; rows: Row[] }>()
let current = ''
rows.forEach((row) => {
    const [letter, key] = row.lane.split(' ')
    if (key) {
        current = letter
        lanes.set(letter, { letter, key, rows: [] })
    }
    const lane = lanes.get(letter ?? current)
    if (!lane) throw new Error(`row before its lane header: ${row.bundle}`)
    lane.rows.push(row)
})

for (const lane of lanes.values()) {
    const bundles = lane.rows.map((row) => {
        const [id, ...title] = row.bundle.split(' ')
        return {
            key: id.toLowerCase(),
            ids: [`remote-web-${id}`],
            brief: [
                `사양(${SPEC_PATH}) 6.1절 표의 ${id} 행(${title.join(' ')})입니다. 아래는 그 행을 옮긴 것이고, 사양 본문과 다르면 사양이 맞습니다.`,
                `대상 파일: ${row.files}`,
                `완료 조건: ${row.done}`,
                `검사: ${row.checks}. 여기에 사양 6.1절의 공통 검사를 모두 더합니다.`,
                `선행: ${row.requires}. 선행 묶음의 결과가 이 worktree 에 없으면 구현하지 말고 그 사실을 unresolved 에 적습니다.`,
                `크기(사양의 추정): ${row.size}`,
                `QA 문서: docs/quality-assurance/<날짜>-native-lane-${lane.key}-${id.toLowerCase()}.md. 기능표는 공통 배경의 D10 을 따릅니다.`,
            ].join('\n'),
        }
    })
    const instruction = {
        commonNote: COMMON_NOTE,
        base: 'BASE_COMMIT',
        date: '2026-12-04',
        lanes: [lane.key],
        lane: {
            key: lane.key,
            root: `${WORKTREE_ROOT}/${lane.key}`,
            target: `${WORKTREE_ROOT}/targets/${lane.key}`,
            docs: ['20-gates-31-33.md', '03-architecture.md'],
            specs: [],
            cargoRule: CARGO_RULE,
            remoteWebRule: REMOTE_WEB_RULE,
            reviewScopeRule: REVIEW_SCOPE_RULE,
            ...(NETWORK_EXCEPTIONS[lane.key] ? { exceptions: NETWORK_EXCEPTIONS[lane.key] } : {}),
            note: [
                `# 이 lane(${lane.key})의 범위`,
                `사양 6.1절의 lane ${lane.letter}(${lane.rows.map((row) => row.bundle.split(' ')[0]).join(', ')})입니다. 묶음은 위에서부터 직렬로 합니다.`,
                '시작 순서와 동시 실행 제약은 사양 6.2·6.3절입니다. lock 을 바꾸는 묶음(A1, D3, G1, I3, web-time 을 택한 D1)은 다른 lane 의 같은 종류 묶음과 동시에 돌지 않습니다(메인이 순서를 잡음).',
                'idStatus 의 id 는 remote-web-<묶음 번호> 로 적습니다. 묶음이 끝나도 브라우저 실기가 남으면 partial 로 적고 남은 실기 항목을 remaining 에 적습니다.',
            ].join('\n'),
            bundles,
        },
    }
    const path = join(REPOSITORY, LANES_DIRECTORY, `${lane.key}.json`)
    await Bun.write(path, `${JSON.stringify(instruction, null, 2)}\n`)
    console.log(`${lane.key} bundles=${bundles.map((bundle) => bundle.key).join(',')}`)
}

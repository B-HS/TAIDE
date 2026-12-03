export const meta = {
  name: "native-matrix-audit-31-b1",
  description: "기능표 complete 행 전부를 영역별 묶음으로 재감사(구현 위치, 실제 앱 도달, 자동 검사). 읽기 전용",
  phases: [{ title: "Audit", detail: "영역별 묶음 20개, 동시 3개", model: "sonnet" }],
};

const ROOT = "/Users/hyunseokbyun/development/TAIDE";
const MATRIX = ROOT + "/docs/quality-assurance/2026-10-09-native-function-matrix.md";
const CONCURRENCY = 3;
const CHUNKS = [
  { area: "shell", from: 1, to: 33 },
  { area: "shell", from: 34, to: 66 },
  { area: "shell", from: 67, to: 99 },
  { area: "editor", from: 1, to: 32 },
  { area: "editor", from: 33, to: 64 },
  { area: "editor", from: 65, to: 96 },
  { area: "terminal-agent", from: 1, to: 26 },
  { area: "terminal-agent", from: 27, to: 52 },
  { area: "terminal-agent", from: 53, to: 78 },
  { area: "explorer-search", from: 1, to: 23 },
  { area: "explorer-search", from: 24, to: 45 },
  { area: "preview", from: 1, to: 40 },
  { area: "git", from: 1, to: 34 },
  { area: "git", from: 35, to: 68 },
  { area: "settings", from: 1, to: 28 },
  { area: "settings", from: 29, to: 56 },
  { area: "settings", from: 57, to: 83 },
  { area: "commands-ui", from: 1, to: 34 },
  { area: "commands-ui", from: 35, to: 68 },
  { area: "commands-ui", from: 69, to: 102 },
];

const SCHEMA = {
  type: "object",
  properties: {
    area: { type: "string" },
    from: { type: "integer" },
    to: { type: "integer" },
    audited: { type: "integer" },
    rows: {
      type: "array",
      items: {
        type: "object",
        properties: {
          id: { type: "string" },
          verdict: { type: "string", enum: ["ok", "weak", "unwired", "missing", "note-mismatch"] },
          implementation: { type: "string" },
          reach: { type: "string" },
          tests: { type: "string" },
          reason: { type: "string" },
        },
        required: ["id", "verdict", "implementation", "reach", "tests", "reason"],
      },
    },
    notes: { type: "string" },
  },
  required: ["area", "from", "to", "audited", "rows", "notes"],
};

const prompt = (chunk) => `당신은 TAIDE Rust-native 전환의 기능표 재감사자입니다(배치 31-B1). 한국어로 답합니다. 읽기 전용입니다: 파일을 고치거나 만들지 않고, cargo·bun·git 상태 변경 명령과 GUI 실행을 하지 않습니다. Read, Grep, Glob 과 rg·ls·wc·sed -n 같은 읽기 명령만 씁니다. 다른 에이전트를 띄우지 않습니다. .env·키 파일을 읽지 않습니다.

저장소: ${ROOT} (브랜치 to_rust_native). native 코드는 native/ 아래 crate(taide-native-app, taide-native-ui, taide-native-editor, taide-native-syntax, taide-native-terminal, vendored fork 는 native/vendor), 공용 crate 는 crates/, 원본 TS 는 src/, Tauri 는 src-tauri/ 입니다.

대상: 기능표 ${MATRIX} 의 ${chunk.area}-${chunk.from} 부터 ${chunk.area}-${chunk.to} 까지의 행 가운데 판정 열이 complete 인 행 전부입니다. 다른 판정(partial, not-applicable, frozen)의 행은 건너뜁니다. 먼저 rg 로 그 행들을 뽑아 id 와 기능·원본·비고를 읽습니다.

배경: 과거에 구현은 있지만 실제 앱 경로에 연결되지 않은(unwired) 기능이 complete 로 적힌 적이 있습니다. 이 감사는 complete 행마다 근거를 실제 코드로 다시 확인합니다. 판정을 올리지 않습니다. 근거가 없으면 내립니다.

행마다 확인할 것:
1. 구현: 그 행의 기능이 가리키는 native 구현의 위치(파일과 함수·타입).
2. 실제 앱 도달: 그 구현이 제품 실행 경로에서 불리는지. 진입점은 native/taide-native-app/src/main.rs → NativeApplication(src/application.rs) → src/domains/<영역>.rs 와 UI crate 의 NativeShell(native/taide-native-ui/src/shell.rs)입니다. 호출부를 rg 로 한두 단계 거슬러 올라가 cfg(test)·tests/·examples/ 밖의 호출이 있는지 봅니다. 검사에서만 불리면 unwired 입니다.
3. 자동 검사: 그 동작을 단언하는 검사의 이름과 파일. 비고에 검사 이름이나 QA 문서(docs/quality-assurance/*.md)가 적혀 있으면 실제로 있는지 확인하고, 적혀 있지 않으면 그 구현을 다루는 검사를 찾습니다.

판정:
- ok: 1~3 이 모두 확인됨.
- weak: 구현과 도달은 확인되지만 그 동작을 단언하는 자동 검사를 찾지 못했거나, 비고가 가리킨 검사·QA 문서가 없음.
- unwired: 구현은 있으나 제품 경로에서 불리지 않음.
- missing: 구현을 찾지 못함.
- note-mismatch: 구현·도달·검사는 있으나 비고가 지금 코드와 다름(없어진 파일·함수 이름, 사실과 다른 설명). 2026-12-03 에 vendored fork 가 native/vendor 로 옮겨졌고 일부 검사가 앱에서 UI crate 로 옮겨졌으므로, 그 이동만으로 생긴 경로 차이는 note-mismatch 로 올리지 말고 ok 의 reason 에 한 줄로 적습니다.

효율: 행당 도구 호출은 평균 4~6회로 줄입니다. 같은 모듈에 속한 행은 한 번 읽고 함께 판정합니다. 큰 파일은 Grep 으로 위치를 찾아 구간만 읽습니다. 원본 TS 와의 동작 일치 여부는 이 감사의 범위가 아닙니다(구현 존재·도달·검사만 봄). 사용자 실기가 필요한 부분(픽셀, IME, 실제 OS)은 판정에서 빼고 reason 에 적습니다. 확신이 없으면 ok 로 두지 말고 weak·unwired 로 올리고 무엇을 찾지 못했는지 적습니다.

반환: rows 에 감사한 complete 행을 하나도 빠뜨리지 않고 넣습니다. implementation 은 '파일:함수' 한두 개, reach 는 호출 사슬 한 줄, tests 는 검사 이름 한두 개와 파일, reason 은 ok 면 빈 문자열이나 한 줄, 그 밖의 판정이면 찾은 것과 찾지 못한 것을 구체적으로 적습니다. audited 는 rows 의 개수, notes 는 묶음 전체에서 눈에 띈 점(없으면 빈 문자열)입니다.`;

phase("Audit");
const queue = CHUNKS.map((chunk, index) => ({ chunk, index }));
const results = [];
const worker = async () => {
  while (queue.length > 0) {
    const { chunk, index } = queue.shift();
    const result = await agent(prompt(chunk), {
      label: `audit:${chunk.area}:${chunk.from}-${chunk.to}`,
      phase: "Audit",
      schema: SCHEMA,
      model: "sonnet",
      effort: "xhigh",
    });
    results[index] = result;
    const flagged = result ? result.rows.filter((row) => row.verdict !== "ok") : [];
    log(
      `${chunk.area} ${chunk.from}-${chunk.to}: ${result ? `${result.audited}행, ok 아님 ${flagged.length}${flagged.length ? " (" + flagged.map((row) => row.id + "=" + row.verdict).join(", ") + ")" : ""}` : "실패"}`,
    );
  }
};
await parallel(Array.from({ length: CONCURRENCY }, () => worker));
return {
  chunks: CHUNKS.map((chunk, index) => ({ ...chunk, result: results[index] ?? null })),
};

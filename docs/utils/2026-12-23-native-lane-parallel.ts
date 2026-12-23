const BODY_START = "const ARGS = ";
const USAGE =
  "usage: bun 2026-12-23-native-lane-parallel.ts <name> <out.js> <lane.js>[@<marker file>] [...]";
const WAIT_SCRIPT = new URL("./2026-12-23-wait-for-marker.sh", import.meta.url)
  .pathname;

const [, , name, outPath, ...laneArguments] = process.argv;
if (!name || !outPath || laneArguments.length === 0) {
  console.error(USAGE);
  process.exit(1);
}

const lanes = await Promise.all(
  laneArguments.map(async (argument) => {
    const [path = "", marker = ""] = argument.split("@");
    const source = await Bun.file(path).text();
    const start = source.indexOf(BODY_START);
    if (start < 0) {
      console.error(`${path}: "${BODY_START}" not found`);
      process.exit(1);
    }
    return {
      key: path.split("/").at(-1)?.replace(/\.js$/, "") ?? path,
      marker,
      body: source.slice(start),
    };
  }),
);

const describe = ({ key, marker }: (typeof lanes)[number]) =>
  marker ? `${key}(신호 뒤 시작)` : key;
const meta = `export const meta = {
  name: ${JSON.stringify(name)},
  description: ${JSON.stringify(`결함 수정 lane 을 함께 실행: ${lanes.map(describe).join(", ")} (lane 마다 묶음별 구현, 리뷰, 수정)`)},
  phases: [
    { title: "Wait", detail: "앞 lane 의 병합 신호를 기다림", model: "sonnet" },
    { title: "Implement", detail: "묶음별 직렬 구현과 검증", model: "opus" },
    { title: "Review", detail: "lane 전체 diff 리뷰", model: "sonnet" },
    { title: "Fix", detail: "차단 항목 수정", model: "opus" },
  ],
};
`;
const runs = lanes.map(({ body }) => `async () => {\n${body}\n}`);
await Bun.write(
  outPath,
  `${meta}
const LANE_KEYS = ${JSON.stringify(lanes.map(({ key }) => key))};
const MARKERS = ${JSON.stringify(lanes.map(({ marker }) => marker))};
const LANE_RUNS = [
${runs.join(",\n")}
];
const WAIT_SCHEMA = {
  type: "object",
  properties: { state: { type: "string", enum: ["go", "stop"] } },
  required: ["state"],
};
const waitFor = (marker, key) =>
  agent(
    "파일이 생기기를 기다리는 일만 합니다. 다른 파일을 읽거나 고치지 않고 다른 명령을 실행하지 않습니다.\\n" +
      "다음 명령을 제한 시간 600000ms 로 실행합니다: bash ${WAIT_SCRIPT} " + marker + "\\n" +
      "출력이 waiting 이면 같은 명령을 다시 실행합니다. 몇 번이든 되풀이합니다. 출력이 go 또는 stop 이면 그 값을 state 로 답합니다.",
    { label: "wait:" + key, phase: "Wait", schema: WAIT_SCHEMA, model: "sonnet", effort: "low" },
  );
const runLane = async (index) => {
  const key = LANE_KEYS[index];
  try {
    if (MARKERS[index]) {
      const signal = await waitFor(MARKERS[index], key);
      if (!signal || signal.state !== "go") {
        log(key + " 건너뜀: 시작 신호를 받지 못함");
        return { lane: key, skipped: true };
      }
    }
    log(key + " 시작");
    return await LANE_RUNS[index]();
  } catch (error) {
    const message = String(error && error.message ? error.message : error).slice(0, 300);
    log(key + " 실패: " + message);
    return { lane: key, error: message };
  }
};
return await parallel(LANE_KEYS.map((_, index) => () => runLane(index)));
`,
);
console.log(`${outPath} lanes=${lanes.map(describe).join(",")}`);

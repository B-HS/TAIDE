const BODY_START = "const ARGS = ";
const USAGE =
  "usage: bun 2026-12-23-native-lane-chain.ts <name> <out.js> <lane.js> [<lane.js> ...]";

const [, , name, outPath, ...lanePaths] = process.argv;
if (!name || !outPath || lanePaths.length === 0) {
  console.error(USAGE);
  process.exit(1);
}

const lanes = await Promise.all(
  lanePaths.map(async (path) => {
    const source = await Bun.file(path).text();
    const start = source.indexOf(BODY_START);
    if (start < 0) {
      console.error(`${path}: "${BODY_START}" not found`);
      process.exit(1);
    }
    return {
      key: path.split("/").at(-1)?.replace(/\.js$/, "") ?? path,
      body: source.slice(start),
    };
  }),
);

const meta = `export const meta = {
  name: ${JSON.stringify(name)},
  description: ${JSON.stringify(`화면 수정 lane 을 차례로 실행: ${lanes.map((lane) => lane.key).join(" → ")} (lane 마다 묶음별 구현, 리뷰, 수정)`)},
  phases: [
    { title: "Implement", detail: "묶음별 직렬 구현과 검증", model: "opus" },
    { title: "Review", detail: "lane 전체 diff 리뷰", model: "sonnet" },
    { title: "Fix", detail: "차단 항목 수정", model: "opus" },
  ],
};
`;
const runs = lanes.map((lane) => `async () => {\n${lane.body}\n}`);
await Bun.write(
  outPath,
  `${meta}
const LANE_KEYS = ${JSON.stringify(lanes.map((lane) => lane.key))};
const LANE_RUNS = [
${runs.join(",\n")}
];
const outcomes = [];
for (let index = 0; index < LANE_RUNS.length; index++) {
  log(LANE_KEYS[index] + " 시작");
  try {
    outcomes.push(await LANE_RUNS[index]());
  } catch (error) {
    const message = String(error && error.message ? error.message : error).slice(0, 300);
    log(LANE_KEYS[index] + " 실패: " + message);
    outcomes.push({ lane: LANE_KEYS[index], error: message });
  }
}
return outcomes;
`,
);
console.log(`${outPath} lanes=${lanes.map((lane) => lane.key).join(",")}`);

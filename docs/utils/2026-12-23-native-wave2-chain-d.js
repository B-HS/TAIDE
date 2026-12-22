export const meta = {
  name: "native-wave2-chain-d",
  description:
    "화면 수정 2차 lane 실행: 공통 부품(fix-desktop-26) 병합을 기다린 뒤 fix-desktop-30, fix-desktop-31 를 차례로 구현, 리뷰, 수정",
  phases: [
    {
      title: "Wait",
      detail: "기준 커밋과 worktree 가 준비될 때까지 대기",
      model: "sonnet",
    },
    { title: "Lanes", detail: "fix-desktop-30 → fix-desktop-31" },
  ],
};

const LANES = ["fix-desktop-30", "fix-desktop-31"];
const SCRIPTS =
  "/Users/hyunseokbyun/development/TAIDE/docs/utils/2026-12-13-native-fix-lanes/target/";
const WAIT =
  "bash /Users/hyunseokbyun/development/TAIDE/docs/utils/2026-12-23-wait-for-lane-base.sh /Users/hyunseokbyun/development/TAIDE-lanes/parity/wave2";
const MAX_WAITERS = 6;
const WAIT_SCHEMA = {
  type: "object",
  properties: {
    state: { type: "string", enum: ["ready", "cancelled", "waiting"] },
  },
  required: ["state"],
};

phase("Wait");
let state = "waiting";
for (let turn = 0; turn < MAX_WAITERS && state === "waiting"; turn++) {
  const result = await agent(
    `다음 명령 하나를 Bash 로 실행합니다. Bash 의 timeout 은 600000 으로 줍니다: ${WAIT}
이 명령은 다른 작업이 끝나기를 최대 9분 기다린 뒤 ready, cancelled, waiting 가운데 하나를 출력합니다. waiting 이면 같은 명령을 다시 실행합니다. 최대 12번까지 되풀이하고, ready 나 cancelled 가 나오면 바로 그 값을 state 로 돌려줍니다. 12번 모두 waiting 이면 waiting 을 돌려줍니다. 다른 명령은 실행하지 않고, 파일을 만들거나 고치지 않습니다.`,
    {
      label: "wait:base",
      phase: "Wait",
      schema: WAIT_SCHEMA,
      model: "sonnet",
      effort: "low",
    },
  );
  state = result ? result.state : "waiting";
}
if (state !== "ready") {
  log("기준이 준비되지 않아 실행하지 않음: " + state);
  return { state, lanes: [] };
}

phase("Lanes");
const lanes = [];
for (const lane of LANES) {
  log(lane + " 시작");
  let result = null;
  try {
    result = await workflow({ scriptPath: SCRIPTS + lane + ".js" });
  } catch (error) {
    log(
      lane +
        " 실패: " +
        String(error && error.message ? error.message : error).slice(0, 300),
    );
  }
  lanes.push({ lane, result });
}
return { state, lanes };

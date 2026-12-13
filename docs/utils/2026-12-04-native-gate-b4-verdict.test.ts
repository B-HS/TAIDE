import { describe, expect, test } from "bun:test"
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises"
import { tmpdir } from "node:os"
import { join } from "node:path"
import {
    evaluateInputs,
    formatReport,
    loadInputs,
    parsePerfSnapshot,
    parseRssLog,
} from "./2026-12-04-native-gate-b4-verdict.ts"
import type {
    LatencyFile,
    LatencyMetric,
    LoadedInputs,
    PerfEntry,
    PerfSnapshot,
    RssSample,
} from "./2026-12-04-native-gate-b4-verdict.ts"

const LATENCY_NAMES = [
    "keypress_to_paint",
    "scroll_frame",
    "lsp_response_to_paint",
    "terminal_input_to_paint",
]
const SNAPSHOT_SLOTS = [
    "setup.main_window",
    "setup.locale_warm",
    "setup.state_restore",
    "setup.deferred_restore",
    "project_open",
    "file_open",
    "tree_toggle",
    "tree_reveal",
    "git_status",
    "search_run",
    "search_list_files",
]

const makeLatency = (options: { count?: number; p95Us?: number; p99Us?: number; hidden?: number } = {}): LatencyFile => {
    const metrics = new Map<string, LatencyMetric>()
    for (const name of LATENCY_NAMES) {
        metrics.set(name, {
            name,
            count: options.count ?? 1_000,
            p50Us: 5_000,
            p95Us: options.p95Us ?? 10_000,
            p99Us: options.p99Us ?? 20_000,
            maxUs: 40_000,
            overflow: 0,
        })
    }
    return {
        metrics,
        counters: new Map([["hidden_pane_repaint_requests", options.hidden ?? 0]]),
    }
}

const makeSnapshot = (options: { enabled?: boolean; slotMs?: Record<string, number> } = {}): PerfSnapshot => {
    const entries = new Map<string, PerfEntry>()
    for (const slot of SNAPSHOT_SLOTS) {
        const totalMs = options.slotMs?.[slot] ?? 1
        entries.set(slot, { name: slot, count: 1, totalMs, maxMs: totalMs })
    }
    return { enabled: options.enabled ?? true, entries, counters: new Map() }
}

const makeSnapshots = (count: number, options: { enabled?: boolean; slotMs?: Record<string, number> } = {}): PerfSnapshot[] =>
    Array.from({ length: count }, () => makeSnapshot(options))

const snapshotsPerRun = (slot: string, values: number[]): PerfSnapshot[] =>
    values.map((value) => makeSnapshot({ slotMs: { [slot]: value } }))

const idleLogsPerRun = (values: { rssKb: number; cpuPercent: number }[]): RssSample[][] =>
    values.map(({ rssKb, cpuPercent }) => makeIdleLog(rssKb, cpuPercent))

const makeIdleLog = (rssKb: number, cpuPercent: number): RssSample[] => [
    { time: "12:00:00", rssKb, cpuPercent, cycle: null, idle: false },
    { time: "12:00:05", rssKb, cpuPercent, cycle: null, idle: true },
    { time: "12:00:10", rssKb, cpuPercent, cycle: null, idle: true },
    { time: "12:00:15", rssKb, cpuPercent, cycle: null, idle: true },
    { time: "12:00:20", rssKb, cpuPercent, cycle: null, idle: false },
]

const makeCycleLog = (values: number[]): RssSample[] =>
    values.map((rssKb, index) => ({
        time: `12:00:${String(index * 5).padStart(2, "0")}`,
        rssKb,
        cpuPercent: 1,
        cycle: index + 1,
        idle: false,
    }))

const emptyInputs = (): LoadedInputs => ({
    latencyFiles: [],
    latencyErrors: [],
    nativeSnapshots: [],
    nativeSnapshotErrors: [],
    tauriSnapshots: [],
    tauriSnapshotErrors: [],
    nativeLogs: [],
    tauriLogs: [],
    nativeLogErrors: [],
    tauriLogErrors: [],
})

const row = (inputs: LoadedInputs, metric: string) => {
    const found = evaluateInputs(inputs).rows.find((item) => item.metric === metric)
    if (found === undefined) throw new Error(`${metric} row not found`)
    return found
}

const latencyJson = (count: number, p95Us: number, p99Us: number, hidden: number) =>
    JSON.stringify({
        format: "taide-native-latency",
        version: 1,
        bucket_width_us: 100,
        bucket_count: 1000,
        metrics: LATENCY_NAMES.map((name) => ({
            name,
            count,
            p50_us: 5000,
            p95_us: p95Us,
            p99_us: p99Us,
            max_us: 40000,
            overflow: 0,
            buckets: [],
        })),
        counters: [{ name: "hidden_pane_repaint_requests", value: hidden }],
    })

const snapshotJson = (enabled = true) =>
    JSON.stringify({
        enabled,
        entries: SNAPSHOT_SLOTS.map((name) => ({ name, count: 1, totalMs: 1, maxMs: 1 })),
        counters: [],
    })

const rssLog = (options: { rssKb: number; cpuPercent: number; cycles?: number[] }) => {
    const lines: string[] = []
    const cycles = options.cycles ?? []
    for (const [index, rssKb] of cycles.entries()) {
        lines.push(`# file-cycle ${index + 1}`, `12:00:${String(index * 5).padStart(2, "0")}`, `  ${rssKb}  1.0`)
    }
    lines.push("# idle")
    for (let index = 0; index < 3; index += 1) {
        lines.push(`12:01:0${index}`, `  ${options.rssKb}  ${options.cpuPercent}`)
    }
    lines.push("# /idle")
    return `${lines.join("\n")}\n`
}

describe("parseRssLog", () => {
    test("N-rss.log 형식의 시각·rss·%cpu와 file-cycle·idle 표식을 읽는다", () => {
        const samples = parseRssLog(
            [
                "# file-cycle 1",
                "12:00:00",
                "  100000  1.5",
                "# idle",
                "12:00:05",
                "  100100  0.2",
                "# /idle",
                "# file-cycle 2",
                "12:00:10",
                "  100200  2.0",
            ].join("\n"),
        )
        expect(samples).toHaveLength(3)
        expect(samples[0]).toMatchObject({ rssKb: 100000, cpuPercent: 1.5, cycle: 1, idle: false })
        expect(samples[1]).toMatchObject({ rssKb: 100100, cpuPercent: 0.2, cycle: 1, idle: true })
        expect(samples[2]).toMatchObject({ rssKb: 100200, cpuPercent: 2, cycle: 2, idle: false })
    })
})

describe("parsePerfSnapshot", () => {
    test("주변 텍스트와 다른 JSON 블록이 있어도 enabled·entries·counters 스냅샷을 찾는다", () => {
        const text = [
            "성능 진단",
            JSON.stringify({ frontend: true }),
            "네이티브",
            JSON.stringify({
                enabled: true,
                entries: [{ name: "file_open", count: 2, totalMs: 10, maxMs: 6 }],
                counters: [{ name: "pty.output_bytes", total: 123 }],
            }),
        ].join("\n")
        const snapshot = parsePerfSnapshot(text)
        expect(snapshot.enabled).toBe(true)
        expect(snapshot.entries.get("file_open")).toEqual({ name: "file_open", count: 2, totalMs: 10, maxMs: 6 })
        expect(snapshot.counters.get("pty.output_bytes")).toBe(123)
    })

    test("totalMs가 없는 perf entry는 null로 보존한다", () => {
        const text = JSON.stringify({
            enabled: true,
            entries: [{ name: "project_open", count: 1 }],
            counters: [],
        })
        const snapshot = parsePerfSnapshot(text)
        expect(snapshot.entries.get("project_open")?.totalMs).toBeNull()
    })
})

describe("evaluateInputs 지연 기준", () => {
    test("3회 모두 표본 1,000개 이상이고 기준 안이면 통과한다", () => {
        const inputs = emptyInputs()
        inputs.latencyFiles = [makeLatency(), makeLatency(), makeLatency()]
        expect(row(inputs, "keypress → paint p95").status).toBe("pass")
        expect(row(inputs, "keypress → paint p99").status).toBe("pass")
        expect(row(inputs, "scroll frame 작업 시간 p95").status).toBe("pass")
        expect(row(inputs, "LSP 응답 → paint p95").status).toBe("pass")
        expect(row(inputs, "터미널 입력 → paint p95(일반 입력)").status).toBe("pass")
    })

    test("한 회차라도 표본이 1,000개 미만이면 표본 부족이고 통과로 세지 않는다", () => {
        const inputs = emptyInputs()
        inputs.latencyFiles = [makeLatency(), makeLatency({ count: 999 }), makeLatency()]
        const latencyRow = row(inputs, "keypress → paint p95")
        expect(latencyRow.status).toBe("insufficient")
        expect(latencyRow.note).toContain("표본 부족")
        expect(row(inputs, "scroll frame 작업 시간 p95").status).toBe("insufficient")
    })

    test("scroll frame은 스크롤 프레임의 그리기 시작→끝 작업 시간으로 정의하고 16.7ms 기준을 그대로 쓴다", () => {
        const inputs = emptyInputs()
        inputs.latencyFiles = [makeLatency({ p95Us: 16_700 }), makeLatency(), makeLatency()]
        const scrollRow = row(inputs, "scroll frame 작업 시간 p95")
        expect(scrollRow.status).toBe("pass")
        expect(scrollRow.criterion).toContain("p95 ≤ 16.7ms")
        expect(scrollRow.criterion).toContain("스크롤 입력이 든 프레임의 그리기 시작→끝")
        expect(scrollRow.criterion).toContain("vsync 대기 제외")
        expect(formatReport(evaluateInputs(inputs), inputs)).toContain("vsync 대기 제외")

        inputs.latencyFiles = [makeLatency(), makeLatency({ p95Us: 16_800 }), makeLatency()]
        expect(row(inputs, "scroll frame 작업 시간 p95").status).toBe("fail")
    })

    test("표본이 충분해도 p95가 기준을 넘으면 미달이다", () => {
        const inputs = emptyInputs()
        inputs.latencyFiles = [makeLatency(), makeLatency({ p95Us: 17_000 }), makeLatency()]
        expect(row(inputs, "keypress → paint p95").status).toBe("fail")
        expect(row(inputs, "keypress → paint p99").status).toBe("pass")
    })

    test("p95가 없는 지연 metric은 0으로 통과시키지 않고 표본 부족이다", () => {
        const broken = makeLatency()
        const metric = broken.metrics.get("keypress_to_paint")
        if (metric === undefined) throw new Error("keypress_to_paint missing")
        metric.p95Us = null
        const inputs = emptyInputs()
        inputs.latencyFiles = [broken, makeLatency(), makeLatency()]
        const latencyRow = row(inputs, "keypress → paint p95")
        expect(latencyRow.status).toBe("insufficient")
        expect(latencyRow.note).toContain("백분위 누락")
    })

    test("터미널 지표는 일반 입력 근사로 판정하고 64KiB burst 중 입력은 통과 값이 있어도 수동 판정으로 남긴다", () => {
        const inputs = emptyInputs()
        inputs.latencyFiles = [makeLatency(), makeLatency(), makeLatency()]
        expect(row(inputs, "터미널 입력 → paint p95(일반 입력)").status).toBe("pass")
        const burst = row(inputs, "터미널 64KiB burst 중 입력 p95")
        expect(burst.status).toBe("insufficient")
        expect(burst.note).toContain("수동 판정")
        expect(evaluateInputs(inputs).rows.some((item) => item.metric === "터미널 입력 → paint p95")).toBe(false)
    })

    test("숨김 pane counter와 유실 counter를 각각 판정한다", () => {
        const inputs = emptyInputs()
        inputs.latencyFiles = [makeLatency(), makeLatency(), makeLatency({ hidden: 2 })]
        expect(row(inputs, "숨김 pane frame loop 요청").status).toBe("fail")
        expect(row(inputs, "터미널 입력 유실").status).toBe("insufficient")
        expect(row(inputs, "터미널 입력 유실").note).toContain("유실 계측 없음")
    })
})

describe("evaluateInputs 중앙값 비교", () => {
    test("양 앱 7회 중앙값이 Tauri × 1.05 안이면 통과한다", () => {
        const inputs = emptyInputs()
        inputs.nativeSnapshots = makeSnapshots(7, { slotMs: { project_open: 10 } })
        inputs.tauriSnapshots = makeSnapshots(7, { slotMs: { project_open: 20 } })
        const projectOpen = row(inputs, "프로젝트 열기(project_open)")
        expect(projectOpen.status).toBe("pass")
        expect(projectOpen.native).toContain("10.00ms")
        expect(projectOpen.note).toContain("21.00ms")
    })

    test("native 중앙값이 허용치를 넘으면 미달이다", () => {
        const inputs = emptyInputs()
        inputs.nativeSnapshots = makeSnapshots(7, { slotMs: { project_open: 22 } })
        inputs.tauriSnapshots = makeSnapshots(7, { slotMs: { project_open: 20 } })
        expect(row(inputs, "프로젝트 열기(project_open)").status).toBe("fail")
    })

    test("회차마다 값이 달라도 양 앱의 7회 중앙값만으로 판정하고 최댓값·최솟값·평균을 쓰지 않는다", () => {
        const nativeOutliers = emptyInputs()
        nativeOutliers.nativeSnapshots = snapshotsPerRun("project_open", [10, 100, 10, 10, 100, 10, 10])
        nativeOutliers.tauriSnapshots = snapshotsPerRun("project_open", [10, 10, 10, 10, 10, 10, 10])
        const outliers = row(nativeOutliers, "프로젝트 열기(project_open)")
        expect(outliers.status).toBe("pass")
        expect(outliers.native).toContain("10.00ms")

        const nativeLowTail = emptyInputs()
        nativeLowTail.nativeSnapshots = snapshotsPerRun("project_open", [22, 1, 22, 1, 22, 1, 22])
        nativeLowTail.tauriSnapshots = snapshotsPerRun("project_open", [20, 20, 20, 20, 20, 20, 20])
        const lowTail = row(nativeLowTail, "프로젝트 열기(project_open)")
        expect(lowTail.status).toBe("fail")
        expect(lowTail.native).toContain("22.00ms")

        const tauriLowTail = emptyInputs()
        tauriLowTail.nativeSnapshots = snapshotsPerRun("project_open", [21, 21, 21, 21, 21, 21, 21])
        tauriLowTail.tauriSnapshots = snapshotsPerRun("project_open", [20, 1, 20, 1, 20, 1, 20])
        const tauriMedian = row(tauriLowTail, "프로젝트 열기(project_open)")
        expect(tauriMedian.status).toBe("pass")
        expect(tauriMedian.tauri).toContain("20.00ms")
        expect(tauriMedian.note).toContain("21.00ms")
    })

    test("7회가 아니거나 게이트가 꺼진 스냅샷이 있으면 표본 부족이다", () => {
        const inputs = emptyInputs()
        inputs.nativeSnapshots = makeSnapshots(6)
        inputs.tauriSnapshots = makeSnapshots(7)
        expect(row(inputs, "파일 열기(file_open)").status).toBe("insufficient")
        inputs.nativeSnapshots = makeSnapshots(7)
        inputs.tauriSnapshots = [...makeSnapshots(6), makeSnapshot({ enabled: false })]
        const disabled = row(inputs, "파일 열기(file_open)")
        expect(disabled.status).toBe("insufficient")
        expect(disabled.note).toContain("게이트 꺼진")
    })

    test("totalMs가 없는 perf entry는 0으로 통과시키지 않고 표본 부족이다", () => {
        const snapshot = makeSnapshot()
        const entry = snapshot.entries.get("project_open")
        if (entry === undefined) throw new Error("project_open missing")
        entry.totalMs = null
        const inputs = emptyInputs()
        inputs.nativeSnapshots = Array.from({ length: 7 }, () => snapshot)
        inputs.tauriSnapshots = makeSnapshots(7)
        expect(row(inputs, "프로젝트 열기(project_open)").status).toBe("insufficient")
    })

    test("팔레트는 대응 계측이 없어 항상 표본 부족이다", () => {
        const inputs = emptyInputs()
        inputs.nativeSnapshots = makeSnapshots(7)
        inputs.tauriSnapshots = makeSnapshots(7)
        const palette = row(inputs, "팔레트 열기")
        expect(palette.status).toBe("insufficient")
        expect(palette.note).toContain("수동 판정")
    })
})

describe("evaluateInputs 비악화와 0 기준", () => {
    test("idle CPU와 RSS 중앙값이 Tauri 7회 최악보다 나쁘지 않으면 통과한다", () => {
        const inputs = emptyInputs()
        inputs.nativeLogs = Array.from({ length: 7 }, () => makeIdleLog(100_000, 1))
        inputs.tauriLogs = Array.from({ length: 7 }, () => makeIdleLog(120_000, 2))
        expect(row(inputs, "idle CPU").status).toBe("pass")
        expect(row(inputs, "aggregate RSS").status).toBe("pass")
    })

    test("native가 Tauri 최악보다 나쁘면 미달이다", () => {
        const inputs = emptyInputs()
        inputs.nativeLogs = Array.from({ length: 7 }, () => makeIdleLog(130_000, 3))
        inputs.tauriLogs = Array.from({ length: 7 }, () => makeIdleLog(120_000, 2))
        expect(row(inputs, "idle CPU").status).toBe("fail")
        expect(row(inputs, "aggregate RSS").status).toBe("fail")
    })

    test("회차마다 값이 달라도 native 7회 중앙값을 Tauri 7회 최악과 비교한다", () => {
        const tauriWorst = emptyInputs()
        tauriWorst.nativeLogs = idleLogsPerRun(Array.from({ length: 7 }, () => ({ rssKb: 110_000, cpuPercent: 4 })))
        tauriWorst.tauriLogs = idleLogsPerRun([
            { rssKb: 100_000, cpuPercent: 1 },
            { rssKb: 100_000, cpuPercent: 1 },
            { rssKb: 120_000, cpuPercent: 5 },
            { rssKb: 100_000, cpuPercent: 1 },
            { rssKb: 100_000, cpuPercent: 1 },
            { rssKb: 100_000, cpuPercent: 1 },
            { rssKb: 100_000, cpuPercent: 1 },
        ])
        expect(row(tauriWorst, "idle CPU").status).toBe("pass")
        expect(row(tauriWorst, "idle CPU").tauri).toContain("5.0%")
        expect(row(tauriWorst, "aggregate RSS").status).toBe("pass")

        const nativeMedian = emptyInputs()
        const nativeRuns = [
            { rssKb: 90_000, cpuPercent: 1 },
            { rssKb: 200_000, cpuPercent: 9 },
            { rssKb: 90_000, cpuPercent: 1 },
            { rssKb: 200_000, cpuPercent: 9 },
            { rssKb: 90_000, cpuPercent: 1 },
            { rssKb: 200_000, cpuPercent: 9 },
            { rssKb: 90_000, cpuPercent: 1 },
        ]
        nativeMedian.nativeLogs = idleLogsPerRun(nativeRuns)
        nativeMedian.tauriLogs = idleLogsPerRun(Array.from({ length: 7 }, () => ({ rssKb: 100_000, cpuPercent: 2 })))
        expect(row(nativeMedian, "idle CPU").status).toBe("pass")
        expect(row(nativeMedian, "idle CPU").native).toContain("1.0%")
        expect(row(nativeMedian, "aggregate RSS").status).toBe("pass")

        const nativeHighMedian = emptyInputs()
        nativeHighMedian.nativeLogs = idleLogsPerRun(nativeRuns.map(({ rssKb, cpuPercent }) => ({ rssKb: 300_000 - rssKb, cpuPercent: 10 - cpuPercent })))
        nativeHighMedian.tauriLogs = idleLogsPerRun(Array.from({ length: 7 }, () => ({ rssKb: 150_000, cpuPercent: 5 })))
        expect(row(nativeHighMedian, "idle CPU").status).toBe("fail")
        expect(row(nativeHighMedian, "aggregate RSS").status).toBe("fail")
    })

    test("비악화 로그가 7회씩 없으면 표본 부족이다", () => {
        const inputs = emptyInputs()
        inputs.nativeLogs = Array.from({ length: 6 }, () => makeIdleLog(100_000, 1))
        inputs.tauriLogs = Array.from({ length: 7 }, () => makeIdleLog(120_000, 2))
        expect(row(inputs, "idle CPU").status).toBe("insufficient")
    })

    test("20개 파일 5회 순환의 마지막 3회 RSS가 계속 오르면 미달, 아니면 통과다", () => {
        const rising = emptyInputs()
        rising.nativeLogs = [
            makeCycleLog([100_000, 101_000, 102_000, 103_000, 104_000]),
            makeCycleLog([100_000, 101_000, 102_000, 103_000, 104_000]),
            makeCycleLog([100_000, 101_000, 102_000, 103_000, 104_000]),
        ]
        expect(row(rising, "20개 파일 열고 닫기 5회 뒤 RSS 증가").status).toBe("fail")

        const stable = emptyInputs()
        stable.nativeLogs = [
            makeCycleLog([100_000, 102_000, 101_000, 103_000, 102_000]),
            makeCycleLog([100_000, 102_000, 101_000, 103_000, 102_000]),
            makeCycleLog([100_000, 102_000, 101_000, 103_000, 102_000]),
        ]
        expect(row(stable, "20개 파일 열고 닫기 5회 뒤 RSS 증가").status).toBe("pass")
    })

    test("순환 표식이 있는 로그가 3개를 넘으면 모두 평가해 4번째 이후 회차의 상승도 미달로 본다", () => {
        const stableRun = [100_000, 102_000, 101_000, 103_000, 102_000]
        const inputs = emptyInputs()
        inputs.nativeLogs = [
            makeCycleLog(stableRun),
            makeCycleLog(stableRun),
            makeCycleLog(stableRun),
            makeCycleLog(stableRun),
            makeCycleLog([100_000, 101_000, 102_000, 103_000, 104_000]),
            makeCycleLog(stableRun),
            makeCycleLog(stableRun),
        ]
        const rssGrowth = row(inputs, "20개 파일 열고 닫기 5회 뒤 RSS 증가")
        expect(rssGrowth.status).toBe("fail")
        expect(rssGrowth.native).toContain("(상승)")
        expect(rssGrowth.note).toContain("7개")
    })

    test("순환 표식이 있는 로그가 3회 미만이면 표본 부족이다", () => {
        const inputs = emptyInputs()
        inputs.nativeLogs = [
            makeCycleLog([100_000, 101_000, 102_000, 103_000, 104_000]),
            makeCycleLog([100_000, 101_000, 102_000, 103_000, 104_000]),
        ]
        expect(row(inputs, "20개 파일 열고 닫기 5회 뒤 RSS 증가").status).toBe("insufficient")
    })

    test("파일 순환 중간의 idle 표본은 그 주기의 RSS 값으로 쓰지 않는다", () => {
        const log = [
            "# file-cycle 1",
            "12:00:00",
            "  100000  1.0",
            "# file-cycle 2",
            "12:00:05",
            "  101000  1.0",
            "# file-cycle 3",
            "12:00:10",
            "  102000  1.0",
            "# file-cycle 4",
            "12:00:15",
            "  103000  1.0",
            "# file-cycle 5",
            "12:00:20",
            "  104000  1.0",
            "# idle",
            "12:00:25",
            "  999999  0.0",
            "# /idle",
        ].join("\n")
        const samples = parseRssLog(log)
        expect(samples.at(-1)?.idle).toBe(true)
        const inputs = emptyInputs()
        inputs.nativeLogs = [samples, samples, samples]
        const rssGrowth = row(inputs, "20개 파일 열고 닫기 5회 뒤 RSS 증가")
        expect(rssGrowth.native).toContain("101.6MB")
        expect(rssGrowth.native).not.toContain("976.6MB")
    })
})

describe("CLI 통합", () => {
    test("임시 디렉터리의 합성 입력을 실제 파일로 읽어 표를 출력한다", async () => {
        const root = await mkdtemp(join(tmpdir(), "gate-b4-verdict-"))
        try {
            const latencyDir = join(root, "latency")
            const nativeSnapshotDir = join(root, "snapshots", "native")
            const tauriSnapshotDir = join(root, "snapshots", "tauri")
            const nativeLogDir = join(root, "logs", "native")
            const tauriLogDir = join(root, "logs", "tauri")
            await Promise.all([
                mkdir(latencyDir, { recursive: true }),
                mkdir(nativeSnapshotDir, { recursive: true }),
                mkdir(tauriSnapshotDir, { recursive: true }),
                mkdir(nativeLogDir, { recursive: true }),
                mkdir(tauriLogDir, { recursive: true }),
            ])
            for (let index = 1; index <= 3; index += 1) {
                await writeFile(join(latencyDir, `run-${index}.json`), latencyJson(1_000, 10_000, 20_000, 0))
            }
            for (let index = 1; index <= 7; index += 1) {
                await writeFile(join(nativeSnapshotDir, `run-${index}.json`), snapshotJson())
                await writeFile(join(tauriSnapshotDir, `run-${index}.json`), snapshotJson())
                const cycles = index <= 3 ? [100_000, 102_000, 101_000, 103_000, 102_000] : undefined
                await writeFile(join(nativeLogDir, `run-${index}.log`), rssLog({ rssKb: 100_000, cpuPercent: 1, cycles }))
                await writeFile(join(tauriLogDir, `run-${index}.log`), rssLog({ rssKb: 100_000, cpuPercent: 1 }))
            }

            const loaded = await loadInputs(root)
            expect(loaded.latencyFiles).toHaveLength(3)
            expect(loaded.nativeSnapshots).toHaveLength(7)
            expect(loaded.nativeLogs).toHaveLength(7)

            const result = Bun.spawnSync([process.execPath, join(import.meta.dirname, "2026-12-04-native-gate-b4-verdict.ts"), root], {
                stdout: "pipe",
                stderr: "pipe",
            })
            const stdout = result.stdout.toString()
            expect(result.exitCode, result.stderr.toString()).toBe(2)
            expect(stdout).toContain("| keypress → paint p95 |")
            expect(stdout).toContain("| 20개 파일 열고 닫기 5회 뒤 RSS 증가 |")
            expect(stdout).toContain("표본 부족")
            expect(stdout).toContain("종료 코드: 2")
        } finally {
            await rm(root, { recursive: true, force: true })
        }
    })

    test("입력 디렉터리가 없으면 종료 코드 3으로 사용법을 출력한다", () => {
        const result = Bun.spawnSync([process.execPath, join(import.meta.dirname, "2026-12-04-native-gate-b4-verdict.ts")], {
            stdout: "pipe",
            stderr: "pipe",
        })
        expect(result.exitCode).toBe(3)
        expect(result.stderr.toString()).toContain("usage:")
    })

    test("잘못된 latency 파일은 종료 코드 3이다", async () => {
        const root = await mkdtemp(join(tmpdir(), "gate-b4-verdict-bad-"))
        try {
            const latencyDir = join(root, "latency")
            await mkdir(latencyDir, { recursive: true })
            await writeFile(join(latencyDir, "bad.json"), "{ not a latency file }")
            const result = Bun.spawnSync([process.execPath, join(import.meta.dirname, "2026-12-04-native-gate-b4-verdict.ts"), root], {
                stdout: "pipe",
                stderr: "pipe",
            })
            expect(result.exitCode).toBe(3)
            expect(result.stdout.toString()).toContain("입력 오류")
        } finally {
            await rm(root, { recursive: true, force: true })
        }
    })
})

describe("formatReport", () => {
    test("통과·미달·표본 부족 수와 종료 코드를 함께 출력한다", () => {
        const inputs = emptyInputs()
        inputs.latencyFiles = [makeLatency(), makeLatency(), makeLatency()]
        inputs.nativeSnapshots = makeSnapshots(7)
        inputs.tauriSnapshots = makeSnapshots(7)
        inputs.nativeLogs = Array.from({ length: 7 }, () => makeIdleLog(100_000, 1))
        inputs.tauriLogs = Array.from({ length: 7 }, () => makeIdleLog(100_000, 1))
        const report = evaluateInputs(inputs)
        const text = formatReport(report, inputs)
        expect(text).toContain("| 지표 | 기준 | native | Tauri | 판정 | 비고 |")
        expect(text).toContain("판정: 통과")
        expect(text).toContain("종료 코드: 2")
    })
})

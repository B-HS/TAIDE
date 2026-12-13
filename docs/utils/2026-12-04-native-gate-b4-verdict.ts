import { readdir, readFile, stat } from "node:fs/promises"
import { join, resolve } from "node:path"

export type VerdictStatus = "pass" | "fail" | "insufficient"

export type VerdictRow = {
    metric: string
    criterion: string
    native: string
    tauri: string
    status: VerdictStatus
    note: string
}

export type LatencyMetric = {
    name: string
    count: number
    p50Us: number | null
    p95Us: number | null
    p99Us: number | null
    maxUs: number | null
    overflow: number | null
}

export type LatencyFile = {
    metrics: Map<string, LatencyMetric>
    counters: Map<string, number>
}

export type PerfEntry = {
    name: string
    count: number
    totalMs: number | null
    maxMs: number | null
}

export type PerfSnapshot = {
    enabled: boolean
    entries: Map<string, PerfEntry>
    counters: Map<string, number>
}

export type RssSample = {
    time: string | null
    rssKb: number
    cpuPercent: number
    cycle: number | null
    idle: boolean
}

export type LoadedInputs = {
    latencyFiles: LatencyFile[]
    latencyErrors: string[]
    nativeSnapshots: PerfSnapshot[]
    nativeSnapshotErrors: string[]
    tauriSnapshots: PerfSnapshot[]
    tauriSnapshotErrors: string[]
    nativeLogs: RssSample[][]
    tauriLogs: RssSample[][]
    nativeLogErrors: string[]
    tauriLogErrors: string[]
}

export type VerdictReport = {
    rows: VerdictRow[]
    exitCode: 0 | 1 | 2
}

const USAGE = [
    "usage: bun docs/utils/2026-12-04-native-gate-b4-verdict.ts <measurement-directory>",
    "layout: <dir>/latency/*.json, <dir>/snapshots/{native,tauri}/*.json, <dir>/logs/{native,tauri}/*.log",
].join("\n")
const LATENCY_RUNS = 3
const MEDIAN_RUNS = 7
const RSS_GROWTH_RUNS = 3
const LATENCY_SAMPLE_MIN = 1_000
const IDLE_SAMPLE_MIN = 3
const MAX_SLOWDOWN = 1.05
const STATUS_LABEL: Record<VerdictStatus, string> = {
    pass: "통과",
    fail: "미달",
    insufficient: "표본 부족",
}
const LATENCY_FORMAT = "taide-native-latency"
const LATENCY_VERSION = 1
const HIDDEN_PANE_COUNTER = "hidden_pane_repaint_requests"
const INPUT_LOSS_COUNTER = "terminal_input_loss"
const FILE_CYCLE_COUNT = 5

const NUMERIC_COLLATOR = new Intl.Collator("en", { numeric: true })

const asRecord = (value: unknown): Record<string, unknown> | null =>
    typeof value === "object" && value !== null && !Array.isArray(value) ? (value as Record<string, unknown>) : null

const asNumber = (value: unknown): number | null => (typeof value === "number" && Number.isFinite(value) ? value : null)

const asString = (value: unknown): string | null => (typeof value === "string" ? value : null)

const median = (values: number[]): number => {
    const sorted = [...values].sort((left, right) => left - right)
    const middle = Math.floor(sorted.length / 2)
    return sorted.length % 2 === 0 ? (sorted[middle - 1] + sorted[middle]) / 2 : sorted[middle]
}

const formatMs = (milliseconds: number): string => `${milliseconds.toFixed(2)}ms`

const formatUs = (microseconds: number): string => `${(microseconds / 1_000).toFixed(2)}ms`

const formatRss = (kilobytes: number): string => `${(kilobytes / 1_024).toFixed(1)}MB`

const describeError = (error: unknown): string => (error instanceof Error ? error.message : String(error))

export const parseLatencyFile = (text: string): LatencyFile => {
    const root = asRecord(JSON.parse(text))
    if (root === null || root.format !== LATENCY_FORMAT) {
        throw new Error(`${LATENCY_FORMAT} 파일이 아닙니다`)
    }
    if (asNumber(root.version) !== LATENCY_VERSION) {
        throw new Error(`지원하지 않는 version 입니다: ${String(root.version)}`)
    }
    const metrics = new Map<string, LatencyMetric>()
    const metricItems = Array.isArray(root.metrics) ? root.metrics : []
    for (const item of metricItems) {
        const record = asRecord(item)
        const name = record === null ? null : asString(record.name)
        if (record === null || name === null) continue
        metrics.set(name, {
            name,
            count: asNumber(record.count) ?? 0,
            p50Us: asNumber(record.p50_us),
            p95Us: asNumber(record.p95_us),
            p99Us: asNumber(record.p99_us),
            maxUs: asNumber(record.max_us),
            overflow: asNumber(record.overflow),
        })
    }
    const counters = new Map<string, number>()
    const counterItems = Array.isArray(root.counters) ? root.counters : []
    for (const item of counterItems) {
        const record = asRecord(item)
        const name = record === null ? null : asString(record.name)
        const value = record === null ? null : asNumber(record.value)
        if (name === null || value === null) continue
        counters.set(name, value)
    }
    return { metrics, counters }
}

const findObjectEnd = (text: string, start: number): number => {
    let depth = 0
    let inString = false
    let escaped = false
    for (let index = start; index < text.length; index += 1) {
        const character = text[index]
        if (inString) {
            if (escaped) escaped = false
            else if (character === "\\") escaped = true
            else if (character === '"') inString = false
            continue
        }
        if (character === '"') inString = true
        else if (character === "{") depth += 1
        else if (character === "}") {
            depth -= 1
            if (depth === 0) return index
        }
    }
    return -1
}

export const findJsonObjects = (text: string): unknown[] => {
    const objects: unknown[] = []
    let cursor = 0
    while (cursor < text.length) {
        const start = text.indexOf("{", cursor)
        if (start < 0) break
        const end = findObjectEnd(text, start)
        if (end < 0) {
            cursor = start + 1
            continue
        }
        try {
            objects.push(JSON.parse(text.slice(start, end + 1)))
            cursor = end + 1
        } catch {
            cursor = start + 1
        }
    }
    return objects
}

const isPerfSnapshotRecord = (value: unknown): value is { enabled: boolean; entries: unknown[]; counters: unknown[] } => {
    const record = asRecord(value)
    return (
        record !== null &&
        typeof record.enabled === "boolean" &&
        Array.isArray(record.entries) &&
        Array.isArray(record.counters)
    )
}

export const parsePerfSnapshot = (text: string): PerfSnapshot => {
    const root = findJsonObjects(text).find(isPerfSnapshotRecord)
    if (root === undefined) throw new Error("perf snapshot JSON({ enabled, entries, counters })을 찾지 못했습니다")
    const entries = new Map<string, PerfEntry>()
    for (const item of root.entries) {
        const record = asRecord(item)
        const name = record === null ? null : asString(record.name)
        if (record === null || name === null) continue
        entries.set(name, {
            name,
            count: asNumber(record.count) ?? 0,
            totalMs: asNumber(record.totalMs),
            maxMs: asNumber(record.maxMs),
        })
    }
    const counters = new Map<string, number>()
    for (const item of root.counters) {
        const record = asRecord(item)
        const name = record === null ? null : asString(record.name)
        const total = record === null ? null : asNumber(record.total)
        if (name === null || total === null) continue
        counters.set(name, total)
    }
    return { enabled: root.enabled, entries, counters }
}

export const parseRssLog = (text: string): RssSample[] => {
    const samples: RssSample[] = []
    let time: string | null = null
    let cycle: number | null = null
    let idle = false
    for (const rawLine of text.split(/\r?\n/)) {
        const line = rawLine.trim()
        if (line.length === 0) continue
        if (line.startsWith("#")) {
            const cycleMatch = /^#\s*file-cycle\s*:?\s*(\d+)/i.exec(line)
            if (cycleMatch !== null) {
                cycle = Number(cycleMatch[1])
                continue
            }
            if (/^#\s*\/idle\b/i.test(line)) {
                idle = false
                continue
            }
            if (/^#\s*idle\b/i.test(line)) {
                idle = true
                continue
            }
            continue
        }
        if (/^\d{1,2}:\d{2}:\d{2}$/.test(line)) {
            time = line
            continue
        }
        const fields = line.split(/\s+/)
        if (fields.length < 2) continue
        const rssKb = Number(fields[0])
        const cpuPercent = Number(fields[1])
        if (!Number.isFinite(rssKb) || !Number.isFinite(cpuPercent)) continue
        samples.push({ time, rssKb, cpuPercent, cycle, idle })
    }
    return samples
}

const listFiles = async (directory: string, suffix: string): Promise<string[]> => {
    try {
        return (await readdir(directory)).filter((name) => name.endsWith(suffix)).sort(NUMERIC_COLLATOR.compare)
    } catch {
        return []
    }
}

const readParsedFiles = async <T>(
    directory: string,
    suffix: string,
    parser: (text: string) => T,
): Promise<{ values: T[]; errors: string[] }> => {
    const names = await listFiles(directory, suffix)
    const values: T[] = []
    const errors: string[] = []
    for (const name of names) {
        try {
            values.push(parser(await readFile(join(directory, name), "utf8")))
        } catch (error) {
            errors.push(`${name}: ${describeError(error)}`)
        }
    }
    return { values, errors }
}

export const loadInputs = async (root: string): Promise<LoadedInputs> => {
    const latency = await readParsedFiles(join(root, "latency"), ".json", parseLatencyFile)
    const nativeSnapshots = await readParsedFiles(join(root, "snapshots", "native"), ".json", parsePerfSnapshot)
    const tauriSnapshots = await readParsedFiles(join(root, "snapshots", "tauri"), ".json", parsePerfSnapshot)
    const nativeLogs = await readParsedFiles(join(root, "logs", "native"), ".log", parseRssLog)
    const tauriLogs = await readParsedFiles(join(root, "logs", "tauri"), ".log", parseRssLog)
    return {
        latencyFiles: latency.values,
        latencyErrors: latency.errors,
        nativeSnapshots: nativeSnapshots.values,
        nativeSnapshotErrors: nativeSnapshots.errors,
        tauriSnapshots: tauriSnapshots.values,
        tauriSnapshotErrors: tauriSnapshots.errors,
        nativeLogs: nativeLogs.values,
        tauriLogs: tauriLogs.values,
        nativeLogErrors: nativeLogs.errors,
        tauriLogErrors: tauriLogs.errors,
    }
}

type LatencyCriterion = {
    metric: string
    label: string
    quantile: "p95Us" | "p99Us"
    thresholdUs: number
    criterion: string
    tauri: string
}

const LATENCY_CRITERIA: LatencyCriterion[] = [
    {
        metric: "keypress_to_paint",
        label: "keypress → paint p95",
        quantile: "p95Us",
        thresholdUs: 16_700,
        criterion: "p95 ≤ 16.7ms · 3회 모두 · 실행당 표본 ≥1,000",
        tauri: "원본 계측 없음, 절대 기준만 적용",
    },
    {
        metric: "keypress_to_paint",
        label: "keypress → paint p99",
        quantile: "p99Us",
        thresholdUs: 33_300,
        criterion: "p99 ≤ 33.3ms · 3회 모두 · 실행당 표본 ≥1,000",
        tauri: "원본 계측 없음, 절대 기준만 적용",
    },
    {
        metric: "scroll_frame",
        label: "scroll frame 작업 시간 p95",
        quantile: "p95Us",
        thresholdUs: 16_700,
        criterion: "p95 ≤ 16.7ms · 3회 모두 · 실행당 표본 ≥1,000 · 표본 = 스크롤 입력이 든 프레임의 그리기 시작→끝(frame_ui, vsync 대기 제외)",
        tauri: "원본 계측 없음, 절대 기준만 적용",
    },
    {
        metric: "lsp_response_to_paint",
        label: "LSP 응답 → paint p95",
        quantile: "p95Us",
        thresholdUs: 16_700,
        criterion: "p95 ≤ 16.7ms · 3회 모두 · 실행당 표본 ≥1,000",
        tauri: "원본 계측 없음, 절대 기준만 적용",
    },
    {
        metric: "terminal_input_to_paint",
        label: "터미널 입력 → paint p95(일반 입력)",
        quantile: "p95Us",
        thresholdUs: 50_000,
        criterion: "p95 ≤ 50ms · 3회 모두 · 실행당 표본 ≥1,000 · echo = 입력 뒤 첫 터미널 출력(burst 구분 없음)",
        tauri: "원본 계측 없음, 절대 기준만 적용",
    },
]

const evaluateTerminalBurst = (): VerdictRow => ({
    metric: "터미널 64KiB burst 중 입력 p95",
    criterion: "p95 ≤ 50ms · 3회 모두",
    native: "자동 계측 없음",
    tauri: "원본 계측 없음, 절대 기준만 적용",
    status: "insufficient",
    note: "수동 판정: 지연 기록기는 입력 뒤 첫 터미널 출력을 echo로 보므로 burst 중에는 다음 burst 청크가 곧바로 echo로 잡혀 실제 echo 지연을 구분하지 못함(계측 QA 6절). 일반 입력 행은 이 기준을 대신하지 않음",
})

const evaluateLatencyCriterion = (files: LatencyFile[], criterion: LatencyCriterion): VerdictRow => {
    const metrics = files.map((file) => file.metrics.get(criterion.metric) ?? null)
    const counts = metrics.map((metric) => metric?.count ?? 0)
    const values = metrics.map((metric) => (metric === null ? null : metric[criterion.quantile]))
    const hasRuns = files.length === LATENCY_RUNS && metrics.every((metric) => metric !== null)
    const hasSamples = hasRuns && metrics.every((metric) => (metric?.count ?? 0) >= LATENCY_SAMPLE_MIN)
    const hasValues = values.every((value) => value !== null)
    const worst = hasValues ? Math.max(...(values as number[])) : null
    const native = worst === null ? "없음" : `최대 ${formatUs(worst)}`
    const noteParts = [`파일 ${files.length}/${LATENCY_RUNS}`, `표본 ${counts.join("/")}`]
    if (!hasRuns && files.length === LATENCY_RUNS) noteParts.push("지표 누락")
    if (hasRuns && !hasSamples) noteParts.push("표본 부족")
    if (hasRuns && hasSamples && !hasValues) noteParts.push("백분위 누락")
    if (worst !== null && hasSamples) noteParts.push(`회차별 ${(values as number[]).map(formatUs).join(" / ")}`)
    return {
        metric: criterion.label,
        criterion: criterion.criterion,
        native,
        tauri: criterion.tauri,
        status: !hasSamples || !hasValues ? "insufficient" : worst !== null && worst <= criterion.thresholdUs ? "pass" : "fail",
        note: noteParts.join(" · "),
    }
}

const evaluateHiddenPane = (files: LatencyFile[]): VerdictRow => {
    const values = files.map((file) => file.counters.get(HIDDEN_PANE_COUNTER) ?? null)
    const hasRuns = files.length === LATENCY_RUNS && values.every((value) => value !== null)
    const numbers = values.filter((value): value is number => value !== null)
    const status: VerdictStatus = !hasRuns
        ? "insufficient"
        : numbers.some((value) => value > 0)
          ? "fail"
          : "pass"
    return {
        metric: "숨김 pane frame loop 요청",
        criterion: "hidden_pane_repaint_requests = 0 · 3회 모두",
        native: hasRuns ? `회차별 ${numbers.join("/")}` : "없음",
        tauri: "원본 계측 없음, 절대 기준만 적용",
        status,
        note: hasRuns ? "지연 기록기 counter" : `파일 ${files.length}/${LATENCY_RUNS} · counter 누락`,
    }
}

const evaluateInputLoss = (files: LatencyFile[]): VerdictRow => {
    const values = files.map((file) => file.counters.get(INPUT_LOSS_COUNTER) ?? null)
    const hasRuns = files.length === LATENCY_RUNS && values.every((value) => value !== null)
    const numbers = values.filter((value): value is number => value !== null)
    return {
        metric: "터미널 입력 유실",
        criterion: "유실 0 · 3회 모두",
        native: hasRuns ? `회차별 ${numbers.join("/")}` : "없음",
        tauri: "원본 계측 없음, 절대 기준만 적용",
        status: !hasRuns || numbers.some((value) => value > 0) ? (hasRuns ? "fail" : "insufficient") : "pass",
        note: hasRuns
            ? "terminal_input_loss counter"
            : "지연 기록기에 유실 계측 없음(계측 QA 6절) · N-9를 수동 기록해야 합니다",
    }
}

type MedianMetric = {
    label: string
    slots: string[]
    criterion: string
    unavailableNote?: string
}

const MEDIAN_METRICS: MedianMetric[] = [
    {
        label: "부팅(setup.* 합)",
        slots: ["setup.main_window", "setup.state_restore", "setup.deferred_restore"],
        criterion: "native 중앙값 ≤ Tauri 중앙값 × 1.05 · 양 앱 각 7회",
    },
    {
        label: "프로젝트 열기(project_open)",
        slots: ["project_open"],
        criterion: "native 중앙값 ≤ Tauri 중앙값 × 1.05 · 양 앱 각 7회",
    },
    {
        label: "파일 열기(file_open)",
        slots: ["file_open"],
        criterion: "native 중앙값 ≤ Tauri 중앙값 × 1.05 · 양 앱 각 7회",
    },
    {
        label: "팔레트 열기",
        slots: [],
        criterion: "native 중앙값 ≤ Tauri 중앙값 × 1.05 · 양 앱 각 7회",
        unavailableNote: "수동 판정: Tauri palette.open과 native 지연 기록기는 계측 경계가 달라 자동 비교하지 않음. 체크시트 N에서 두 앱 release 중앙값을 수동 비교",
    },
    {
        label: "트리 펼치기(tree_toggle)",
        slots: ["tree_toggle"],
        criterion: "native 중앙값 ≤ Tauri 중앙값 × 1.05 · 양 앱 각 7회",
    },
    {
        label: "트리 항목 찾기(tree_reveal)",
        slots: ["tree_reveal"],
        criterion: "native 중앙값 ≤ Tauri 중앙값 × 1.05 · 양 앱 각 7회",
    },
    {
        label: "Git status(git_status)",
        slots: ["git_status"],
        criterion: "native 중앙값 ≤ Tauri 중앙값 × 1.05 · 양 앱 각 7회",
    },
    {
        label: "검색 실행(search_run)",
        slots: ["search_run"],
        criterion: "native 중앙값 ≤ Tauri 중앙값 × 1.05 · 양 앱 각 7회",
    },
    {
        label: "검색 파일 목록(search_list_files)",
        slots: ["search_list_files"],
        criterion: "native 중앙값 ≤ Tauri 중앙값 × 1.05 · 양 앱 각 7회",
    },
]

const snapshotValue = (snapshot: PerfSnapshot, metric: MedianMetric): number | null => {
    if (metric.slots.length === 0) return null
    let total = 0
    for (const slot of metric.slots) {
        const entry = snapshot.entries.get(slot)
        if (entry === undefined || entry.count <= 0 || entry.totalMs === null) return null
        total += entry.totalMs / entry.count
    }
    return total
}

const evaluateMedianMetric = (metric: MedianMetric, native: PerfSnapshot[], tauri: PerfSnapshot[]): VerdictRow => {
    if (metric.slots.length === 0) {
        return {
            metric: metric.label,
            criterion: metric.criterion,
            native: "계측 없음",
            tauri: "프런트 마크만 있음",
            status: "insufficient",
            note: metric.unavailableNote ?? "대응 계측 없음",
        }
    }
    const nativeValues = native.map((snapshot) => snapshotValue(snapshot, metric))
    const tauriValues = tauri.map((snapshot) => snapshotValue(snapshot, metric))
    const nativeReady = native.length === MEDIAN_RUNS && nativeValues.every((value) => value !== null)
    const tauriReady = tauri.length === MEDIAN_RUNS && tauriValues.every((value) => value !== null)
    const gateOff = native.some((snapshot) => !snapshot.enabled) || tauri.some((snapshot) => !snapshot.enabled)
    const nativeNumbers = nativeValues.filter((value): value is number => value !== null)
    const tauriNumbers = tauriValues.filter((value): value is number => value !== null)
    const missingNote = [
        `native ${nativeNumbers.length}/${MEDIAN_RUNS}`,
        `tauri ${tauriNumbers.length}/${MEDIAN_RUNS}`,
    ]
    if (gateOff) missingNote.push("게이트 꺼진 스냅샷 포함")
    if (!nativeReady || !tauriReady || gateOff) {
        return {
            metric: metric.label,
            criterion: metric.criterion,
            native: nativeReady ? `중앙값 ${formatMs(median(nativeNumbers))}` : "값 없음",
            tauri: tauriReady ? `중앙값 ${formatMs(median(tauriNumbers))}` : "값 없음",
            status: "insufficient",
            note: missingNote.join(" · "),
        }
    }
    const nativeMedian = median(nativeNumbers)
    const tauriMedian = median(tauriNumbers)
    const limit = tauriMedian * MAX_SLOWDOWN
    return {
        metric: metric.label,
        criterion: metric.criterion,
        native: `중앙값 ${formatMs(nativeMedian)}`,
        tauri: `중앙값 ${formatMs(tauriMedian)}`,
        status: nativeMedian <= limit ? "pass" : "fail",
        note: `허용 ${formatMs(limit)} (Tauri 중앙값 × 1.05)`,
    }
}

const perRunIdleCpu = (samples: RssSample[]): number | null => {
    const idle = samples.filter((sample) => sample.idle)
    return idle.length >= IDLE_SAMPLE_MIN ? median(idle.map((sample) => sample.cpuPercent)) : null
}

const perRunPeakRss = (samples: RssSample[]): number | null =>
    samples.length === 0 ? null : Math.max(...samples.map((sample) => sample.rssKb))

const evaluateNonRegression = (
    label: string,
    criterion: string,
    nativeValues: (number | null)[],
    tauriValues: (number | null)[],
    format: (value: number) => string,
    note: string,
    missing: string,
    tauri: string,
): VerdictRow => {
    const nativeReady = nativeValues.length === MEDIAN_RUNS && nativeValues.every((value) => value !== null)
    const tauriReady = tauriValues.length === MEDIAN_RUNS && tauriValues.every((value) => value !== null)
    const nativeNumbers = nativeValues.filter((value): value is number => value !== null)
    const tauriNumbers = tauriValues.filter((value): value is number => value !== null)
    if (!nativeReady || !tauriReady) {
        return {
            metric: label,
            criterion,
            native: `유효 ${nativeNumbers.length}/${MEDIAN_RUNS}`,
            tauri: `유효 ${tauriNumbers.length}/${MEDIAN_RUNS}`,
            status: "insufficient",
            note: `${note} · ${missing}`,
        }
    }
    const nativeMedian = median(nativeNumbers)
    const tauriWorst = Math.max(...tauriNumbers)
    return {
        metric: label,
        criterion,
        native: `중앙값 ${format(nativeMedian)}`,
        tauri: `7회 최악 ${format(tauriWorst)}`,
        status: nativeMedian <= tauriWorst ? "pass" : "fail",
        note,
    }
}

const cycleValues = (samples: RssSample[]): number[] | null => {
    const byCycle = new Map<number, RssSample[]>()
    for (const sample of samples) {
        if (sample.cycle === null || sample.idle) continue
        const bucket = byCycle.get(sample.cycle) ?? []
        bucket.push(sample)
        byCycle.set(sample.cycle, bucket)
    }
    const numbers = [...byCycle.entries()]
        .sort(([left], [right]) => left - right)
        .map(([, bucket]) => bucket[bucket.length - 1]?.rssKb ?? null)
    if (numbers.length < FILE_CYCLE_COUNT || numbers.some((value) => value === null)) return null
    return (numbers as number[]).slice(-FILE_CYCLE_COUNT)
}

const isRisingTail = (values: number[]): boolean =>
    values[values.length - 3] < values[values.length - 2] && values[values.length - 2] < values[values.length - 1]

const evaluateRssGrowth = (logs: RssSample[][]): VerdictRow => {
    const runs = logs.map((samples) => cycleValues(samples)).filter((values): values is number[] => values !== null)
    const details = runs.map((values) => `${values.slice(-3).map(formatRss).join("/")}${isRisingTail(values) ? "(상승)" : ""}`)
    if (runs.length < RSS_GROWTH_RUNS) {
        return {
            metric: "20개 파일 열고 닫기 5회 뒤 RSS 증가",
            criterion: "마지막 3회 값이 계속 오르지 않음 · 3회 이상 모두",
            native: `유효 ${runs.length}/${RSS_GROWTH_RUNS}`,
            tauri: "해당 없음(native 절대 기준)",
            status: "insufficient",
            note: `logs/native/*.log에 # file-cycle 1..5 표식이 있는 실행이 ${RSS_GROWTH_RUNS}개 이상 필요`,
        }
    }
    return {
        metric: "20개 파일 열고 닫기 5회 뒤 RSS 증가",
        criterion: "마지막 3회 값이 계속 오르지 않음 · 3회 이상 모두",
        native: details.join(" ; "),
        tauri: "해당 없음(native 절대 기준)",
        status: runs.some(isRisingTail) ? "fail" : "pass",
        note: `표식이 있는 실행 ${runs.length}개 모두의 마지막 3회 값`,
    }
}

export const evaluateInputs = (inputs: LoadedInputs): VerdictReport => {
    const rows: VerdictRow[] = [
        ...LATENCY_CRITERIA.map((criterion) => evaluateLatencyCriterion(inputs.latencyFiles, criterion)),
        evaluateTerminalBurst(),
        evaluateHiddenPane(inputs.latencyFiles),
        evaluateInputLoss(inputs.latencyFiles),
        ...MEDIAN_METRICS.map((metric) => evaluateMedianMetric(metric, inputs.nativeSnapshots, inputs.tauriSnapshots)),
        evaluateNonRegression(
            "터미널 처리량",
            "동일 fixture MB/s 비악화 · 양 앱 각 7회",
            [],
            [],
            (value) => String(value),
            "스냅샷 counter에는 경과 시간이 없어 이 도구가 계산하지 않음",
            "N-8의 time 출력과 pty.output_bytes를 수동으로 판정해야 합니다",
            "원본 계측 있음(pty.output_bytes), 시간 입력 없음",
        ),
        evaluateNonRegression(
            "idle CPU",
            "native 중앙값 ≤ Tauri 7회 최악 · 양 앱 각 7회",
            inputs.nativeLogs.map(perRunIdleCpu),
            inputs.tauriLogs.map(perRunIdleCpu),
            (value) => `${value.toFixed(1)}%`,
            "로그의 # idle ~ # /idle 구간 표본 중앙값",
            "로그와 # idle 표식이 7회씩 필요",
            "ps %CPU",
        ),
        evaluateNonRegression(
            "aggregate RSS",
            "native 중앙값 ≤ Tauri 7회 최악 · 양 앱 각 7회",
            inputs.nativeLogs.map(perRunPeakRss),
            inputs.tauriLogs.map(perRunPeakRss),
            formatRss,
            "실행별 RSS 최댓값의 중앙값",
            "로그가 7회씩 필요",
            "Tauri는 앱+WebKit helper 합계로 기록",
        ),
        evaluateRssGrowth(inputs.nativeLogs),
    ]
    const failCount = rows.filter((row) => row.status === "fail").length
    const insufficientCount = rows.filter((row) => row.status === "insufficient").length
    return { rows, exitCode: failCount > 0 ? 1 : insufficientCount > 0 ? 2 : 0 }
}

const inputNotes = (inputs: LoadedInputs): string[] => {
    const notes: string[] = []
    const errors = [
        ...inputs.latencyErrors.map((error) => `latency/${error}`),
        ...inputs.nativeSnapshotErrors.map((error) => `snapshots/native/${error}`),
        ...inputs.tauriSnapshotErrors.map((error) => `snapshots/tauri/${error}`),
        ...inputs.nativeLogErrors.map((error) => `logs/native/${error}`),
        ...inputs.tauriLogErrors.map((error) => `logs/tauri/${error}`),
    ]
    if (errors.length > 0) notes.push(...errors.map((error) => `입력 오류: ${error}`))
    if (inputs.latencyFiles.length !== LATENCY_RUNS) {
        notes.push(`latency 파일은 ${LATENCY_RUNS}개여야 합니다: 현재 ${inputs.latencyFiles.length}개`)
    }
    if (inputs.nativeSnapshots.length !== MEDIAN_RUNS) {
        notes.push(`snapshots/native 파일은 ${MEDIAN_RUNS}개여야 합니다: 현재 ${inputs.nativeSnapshots.length}개`)
    }
    if (inputs.tauriSnapshots.length !== MEDIAN_RUNS) {
        notes.push(`snapshots/tauri 파일은 ${MEDIAN_RUNS}개여야 합니다: 현재 ${inputs.tauriSnapshots.length}개`)
    }
    if (inputs.nativeLogs.length !== MEDIAN_RUNS) {
        notes.push(`logs/native 파일은 ${MEDIAN_RUNS}개여야 합니다: 현재 ${inputs.nativeLogs.length}개`)
    }
    if (inputs.tauriLogs.length !== MEDIAN_RUNS) {
        notes.push(`logs/tauri 파일은 ${MEDIAN_RUNS}개여야 합니다: 현재 ${inputs.tauriLogs.length}개`)
    }
    return notes
}

export const formatReport = (report: VerdictReport, inputs: LoadedInputs): string => {
    const rows = report.rows.map(
        (row) => `| ${row.metric} | ${row.criterion} | ${row.native} | ${row.tauri} | ${STATUS_LABEL[row.status]} | ${row.note} |`,
    )
    const counts = {
        pass: report.rows.filter((row) => row.status === "pass").length,
        fail: report.rows.filter((row) => row.status === "fail").length,
        insufficient: report.rows.filter((row) => row.status === "insufficient").length,
    }
    const lines = [
        "| 지표 | 기준 | native | Tauri | 판정 | 비고 |",
        "| --- | --- | --- | --- | --- | --- |",
        ...rows,
        "",
        `판정: 통과 ${counts.pass} · 미달 ${counts.fail} · 표본 부족 ${counts.insufficient}`,
        `종료 코드: ${report.exitCode} (0=전부 통과, 1=미달 있음, 2=미달 없음·표본 부족 있음)`,
    ]
    const notes = inputNotes(inputs)
    if (notes.length > 0) {
        lines.push("", "입력 메모:", ...notes.map((note) => `- ${note}`))
    }
    return lines.join("\n")
}

const main = async () => {
    const inputArgument = process.argv[2]
    if (inputArgument === undefined) {
        console.error(USAGE)
        process.exitCode = 3
        return
    }
    const root = resolve(inputArgument)
    const metadata = await stat(root).catch(() => null)
    if (metadata === null || !metadata.isDirectory()) {
        console.error(`${USAGE}\n측정 디렉터리가 없습니다: ${root}`)
        process.exitCode = 3
        return
    }
    const inputs = await loadInputs(root)
    const report = evaluateInputs(inputs)
    console.log(formatReport(report, inputs))
    const hasInputErrors =
        inputs.latencyErrors.length > 0 ||
        inputs.nativeSnapshotErrors.length > 0 ||
        inputs.tauriSnapshotErrors.length > 0 ||
        inputs.nativeLogErrors.length > 0 ||
        inputs.tauriLogErrors.length > 0
    process.exitCode = hasInputErrors ? 3 : report.exitCode
}

if (import.meta.main) await main()

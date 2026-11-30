import { z } from 'zod'

const ID_LIMIT = 300
const NOTE_LIMIT = 280

const bundleSchema = z.object({
    bundle: z.string(),
    idStatus: z.array(z.object({ id: z.string(), status: z.string(), remaining: z.string() })),
    unresolved: z.array(z.string()),
    needsUserDecision: z.array(z.string()),
    verification: z.array(z.object({ command: z.string(), exitCode: z.number(), result: z.string() })),
})

const reviewSchema = z.object({
    verdict: z.string(),
    blocking: z.array(z.object({ file: z.string(), line: z.number().optional(), problem: z.string() })),
    statusOverclaims: z.array(z.string()),
})

const laneSchema = z.object({
    lane: z.string(),
    impls: z.array(bundleSchema.nullable()),
    review: reviewSchema.nullable(),
    fix: bundleSchema.nullable(),
})

const outputSchema = z.union([laneSchema, z.object({ result: z.union([laneSchema, z.string()]) })])

type Bundle = z.infer<typeof bundleSchema>

const summarizeBundle = (bundle: Bundle | null) =>
    bundle && {
        bundle: bundle.bundle,
        ids: bundle.idStatus.map((entry) => `${entry.id}=${entry.status}: ${entry.remaining.slice(0, ID_LIMIT)}`),
        unresolved: bundle.unresolved.map((note) => note.slice(0, NOTE_LIMIT)),
        needsDecision: bundle.needsUserDecision.map((note) => note.slice(0, NOTE_LIMIT)),
        failedCommands: bundle.verification
            .filter((step) => step.exitCode !== 0)
            .map((step) => `${step.exitCode} ${step.command.slice(0, NOTE_LIMIT)} => ${step.result.slice(0, NOTE_LIMIT)}`),
    }

const raw = await Bun.file(Bun.argv[2]).text()
const parsed = outputSchema.parse(JSON.parse(raw.slice(raw.indexOf('{'))))
const unwrapped = 'result' in parsed ? parsed.result : parsed
const lane = typeof unwrapped === 'string' ? laneSchema.parse(JSON.parse(unwrapped)) : unwrapped

console.log(
    JSON.stringify(
        {
            lane: lane.lane,
            impls: lane.impls.map(summarizeBundle),
            review: lane.review && {
                verdict: lane.review.verdict,
                blocking: lane.review.blocking.map((item) => `${item.file}:${item.line ?? ''} ${item.problem.slice(0, NOTE_LIMIT)}`),
                overclaims: lane.review.statusOverclaims.map((note) => note.slice(0, NOTE_LIMIT)),
            },
            fix: summarizeBundle(lane.fix),
        },
        null,
        1,
    ),
)

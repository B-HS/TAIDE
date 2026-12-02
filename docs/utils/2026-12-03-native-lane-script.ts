const LANE_SCRIPT = `${import.meta.dir}/2026-11-09-native-lane-workflow.js`
const BODY_START = 'const MAIN = '
const COMMON_ARGS_KEY = 'commonNote'

const [, , argsPath, outPath] = process.argv
if (!argsPath || !outPath) {
    console.error('usage: bun 2026-12-03-native-lane-script.ts <args.json> <out.js>')
    process.exit(1)
}

const source = await Bun.file(LANE_SCRIPT).text()
const bodyIndex = source.indexOf(BODY_START)
if (bodyIndex < 0) {
    console.error(`${LANE_SCRIPT}: "${BODY_START}" not found`)
    process.exit(1)
}

const parsed = JSON.parse(await Bun.file(argsPath).text())
const commonNote = parsed[COMMON_ARGS_KEY] ? await Bun.file(parsed[COMMON_ARGS_KEY]).text() : ''
const args = {
    base: parsed.base,
    date: parsed.date,
    lanes: parsed.lanes,
    lane: { ...parsed.lane, note: `${commonNote}${parsed.lane.note ?? ''}` },
}

await Bun.write(outPath, `${source.slice(0, bodyIndex)}const ARGS = ${JSON.stringify(args)};\n${source.slice(bodyIndex).replaceAll('args.', 'ARGS.')}`)
console.log(`${outPath} lane=${args.lane.key} bundles=${args.lane.bundles.map((bundle: { key: string }) => bundle.key).join(',')} note=${args.lane.note.length}`)

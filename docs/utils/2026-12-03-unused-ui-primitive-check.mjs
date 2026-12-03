import { readdirSync, readFileSync } from 'node:fs'
import { join, relative } from 'node:path'

const LANE = join(import.meta.dirname, '..', '..')
const SOURCE = join(LANE, 'src')
const PRIMITIVE = process.argv[2] ?? 'separator'
const DEFINITION = join(SOURCE, 'shared', 'ui', `${PRIMITIVE}.tsx`)
const IMPORT = new RegExp(`from ['"](?:@shared/ui/|(?:\\.{1,2}/)+(?:[\\w-]+/)*)${PRIMITIVE}['"]`)

const sources = (directory) =>
    readdirSync(directory, { withFileTypes: true }).flatMap((entry) => {
        const path = join(directory, entry.name)
        if (entry.isDirectory()) return sources(path)
        return /\.(ts|tsx)$/.test(entry.name) ? [path] : []
    })

const consumers = sources(SOURCE).filter((path) => path !== DEFINITION && IMPORT.test(readFileSync(path, 'utf8')))

console.log(
    JSON.stringify({
        primitive: relative(LANE, DEFINITION),
        consumers: consumers.map((path) => relative(LANE, path)),
    }),
)
process.exitCode = consumers.length === 0 ? 0 : 1

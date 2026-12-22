const MONACO_PACKAGE = '/Users/woka/personal-repo/TAIDE/node_modules/monaco-editor/package.json'
const FIXTURES_URL = new URL('../../../native/taide-native-ui/tests/fixtures/', import.meta.url)
const REFERENCES = [
    { script: 'snippet-parser-oracle.mjs', modes: [], fixture: 'snippet-parser-syntax-reference.json' },
    { script: 'snippet-parser-oracle.mjs', modes: ['complete'], fixture: 'snippet-parser-complete-reference.json' },
    { script: 'snippet-parser-oracle.mjs', modes: ['variables'], fixture: 'snippet-parser-variables-reference.json' },
    { script: 'snippet-parser-oracle.mjs', modes: ['whitespace'], fixture: 'snippet-parser-whitespace-reference.json' },
    { script: 'snippet-variable-context-oracle.mjs', modes: [], fixture: 'snippet-variable-context-reference.json' },
    { script: 'snippet-session-oracle.mjs', modes: [], fixture: 'snippet-session-reference.json' },
]

const { version } = await Bun.file(MONACO_PACKAGE).json()

const runOracle = ({ script, modes }) => {
    const { exitCode, stdout, stderr } = Bun.spawnSync([process.execPath, new URL(script, import.meta.url).pathname, ...modes])
    if (exitCode !== 0) throw new Error(`${script} ${modes.join(' ')}: ${stderr.toString()}`)
    const output = JSON.parse(stdout.toString())
    return Array.isArray(output) ? { cases: output } : output
}

const serialize = (groups) => {
    const fields = Object.entries(groups).map(
        ([name, cases]) => `${JSON.stringify(name)}: [\n${cases.map((entry) => JSON.stringify(entry)).join(',\n')}\n]`,
    )
    return `{\n${[`"source": "monaco-editor@${version}"`, ...fields].join(',\n')}\n}\n`
}

for (const reference of REFERENCES) {
    const groups = runOracle(reference)
    await Bun.write(new URL(reference.fixture, FIXTURES_URL), serialize(groups))
    const counts = Object.fromEntries(Object.entries(groups).map(([name, cases]) => [name, cases.length]))
    process.stdout.write(`${JSON.stringify({ fixture: reference.fixture, ...counts })}\n`)
}

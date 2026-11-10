import { readdirSync, readFileSync, statSync, writeFileSync } from 'node:fs'
import { join, relative } from 'node:path'

const SCRIPT = 'docs/utils/2026-11-09-lucide-icon-inventory.mjs'
const LANE = join(import.meta.dirname, '..', '..')
const NODE_MODULES = process.argv[2] ?? join(LANE, 'node_modules')
const SOURCE = join(LANE, 'src')
const RESOURCES = join(LANE, 'native/taide-native-app/resources')
const LUCIDE_EXPORTS = join(NODE_MODULES, 'lucide-react/dist/esm/lucide-react.mjs')
const OUTPUT = join(LANE, 'docs/quality-assurance/2026-11-09-native-lucide-icon-inventory.md')

const PATH_PORTED = {
    'chevron-down': 'UI/settings-view.rs, UI/settings-code-view.rs `CHEVRON_POINTS`, UI/shell.rs `CHEVRON_DOWN_POINTS` (lucide `m6 9 6 6 6-6`)',
    'chevrons-down-up': 'APP/explorer_toolbar.rs `explorer.collapseAll`',
    'file-plus': 'APP/explorer_toolbar.rs `explorer.newFile`',
    'folder-plus': 'APP/explorer_toolbar.rs `explorer.newFolder`',
}

const walk = (directory, accept, files = []) => {
    for (const name of readdirSync(directory)) {
        const path = join(directory, name)
        if (statSync(path).isDirectory()) walk(path, accept, files)
        else if (accept(name)) files.push(path)
    }
    return files
}

const exportMap = new Map()
for (const match of readFileSync(LUCIDE_EXPORTS, 'utf8').matchAll(/export \{([^}]*)\} from '\.\/icons\/([^']+)\.mjs'/g)) {
    for (const alias of match[1].matchAll(/default as (\w+)/g)) exportMap.set(alias[1], match[2])
}

const importsByName = new Map()
const sourceFiles = walk(SOURCE, (name) => /\.(ts|tsx)$/.test(name) && !/\.test\./.test(name))
let importingFiles = 0
for (const file of sourceFiles) {
    const text = readFileSync(file, 'utf8')
    let imports = false
    for (const match of text.matchAll(/import(?:\s+type)?\s*\{([^}]*)\}\s*from\s*'lucide-react'/g)) {
        imports = true
        for (const part of match[1].split(',')) {
            const name = part.trim().replace(/^type\s+/, '').split(/\s+as\s+/)[0]
            if (!name) continue
            const files = importsByName.get(name) ?? new Set()
            files.add(relative(SOURCE, file))
            importsByName.set(name, files)
        }
    }
    if (imports) importingFiles += 1
}

const svgByName = new Map()
for (const file of walk(RESOURCES, (name) => name.endsWith('.svg'))) {
    const name = file.split('/').pop().replace(/\.svg$/, '')
    const directories = svgByName.get(name) ?? new Set()
    directories.add(relative(RESOURCES, file).split('/')[0])
    svgByName.set(name, directories)
}

const owner = (files) => {
    const areas = new Set(
        [...files].map((file) => {
            if (/(^|\/)(git|scm|blame|diff)/.test(file)) return 'git'
            if (/terminal|agent/.test(file)) return 'terminal-agent'
            if (/preview|media|image-viewer|pdf|spreadsheet|hwp/.test(file)) return 'preview'
            if (/explorer|search|problems|outline|symbol/.test(file)) return 'explorer-search'
            if (/settings|theme|snippet|keymap|keybinding/.test(file)) return 'settings'
            if (/editor|monaco/.test(file)) return 'editor'
            if (/shared\/ui|command|palette/.test(file)) return 'commands-ui'
            return 'shell'
        }),
    )
    return [...areas].sort().join(', ')
}

const legacyKebab = (name) =>
    name
        .replace(/([a-z0-9])([A-Z])/g, '$1-$2')
        .replace(/([A-Z])([A-Z][a-z])/g, '$1-$2')
        .toLowerCase()

const rows = [...importsByName.entries()]
    .filter(([name]) => exportMap.has(name))
    .map(([name, files]) => {
        const kebab = exportMap.get(name)
        const svg = svgByName.get(kebab) ?? svgByName.get(legacyKebab(name))
        const native = svg ? `SVG (${[...svg].sort().join(', ')})` : (PATH_PORTED[kebab] ? `path 이식: ${PATH_PORTED[kebab]}` : '없음')
        return { name, kebab, native, owner: owner(files), count: files.size }
    })
    .sort((left, right) => left.kebab.localeCompare(right.kebab) || left.name.localeCompare(right.name))

const kebabs = new Set(rows.map((row) => row.kebab))
const present = rows.filter((row) => row.native !== '없음')
const presentKebabs = new Set(present.map((row) => row.kebab))
const lines = [
    '# lucide 아이콘 원본·native 대조표 (commands-ui-98)',
    '',
    `> 생성: 저장소 루트에서 \`bun ${SCRIPT} [node_modules 경로]\` (2026-11-09, 경로를 주지 않으면 저장소의 \`node_modules\`). 직접 고치지 말고 스크립트를 다시 실행합니다.`,
    `> 원본: \`src\`의 비검사 .ts/.tsx 중 \`lucide-react\`를 import하는 파일 ${importingFiles}개, import 이름 ${rows.length}개, lucide 파일 ${kebabs.size}종.`,
    `> native 보유(파일 기준): SVG 또는 path 이식 ${presentKebabs.size}종 / ${kebabs.size}종. native SVG는 lucide 파일 이름 또는 옛 이름(import 이름의 kebab, 예: \`FileJson\` → \`file-json.svg\`, \`History\` → \`history.svg\`)으로 찾습니다. 소유 영역은 import한 원본 파일 경로로 추정한 값이고, 타입 import(\`LucideProps\` 등)는 뺐습니다.`,
    '',
    '| 원본 import 이름 | lucide 파일 | native | 원본 소유 영역(추정) | 원본 파일 수 |',
    '| --- | --- | --- | --- | ---: |',
    ...rows.map((row) => `| ${row.name} | ${row.kebab} | ${row.native} | ${row.owner} | ${row.count} |`),
    '',
]
writeFileSync(OUTPUT, lines.join('\n'))
console.log(`files=${importingFiles} names=${rows.length} kebabs=${kebabs.size} present=${presentKebabs.size}`)

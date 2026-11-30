import { writeFileSync } from 'node:fs'
import { join } from 'node:path'

const LANE = join(import.meta.dirname, '..', '..')
const NODE_MODULES = process.argv[2] ?? join(LANE, 'node_modules')
const OUTPUT = join(LANE, 'native/taide-native-app/resources/icons')
const OPEN = '<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="white" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">'

const ICONS = [
    'arrow-left-to-line',
    'columns-2',
    'panel-left',
    'panel-right',
    'panel-top',
    'panel-bottom',
    'pin',
    'pin-off',
    'clock',
    'type',
    'clipboard-paste',
    'eraser',
    'square-dashed-mouse-pointer',
    'square-terminal',
    'scissors',
    'git-compare',
    'chevron-left',
    'file-exclamation-point',
    'file-question-mark',
    'music',
    'table-properties',
    'zoom-in',
    'zoom-out',
    'file-plus',
    'folder-plus',
]

const attribute = ([name, value]) => `${name.replace(/[A-Z]/g, (letter) => `-${letter.toLowerCase()}`)}="${value === 'currentColor' ? 'white' : value}"`

for (const name of ICONS) {
    const { __iconNode } = await import(join(NODE_MODULES, 'lucide-react/dist/esm/icons', `${name}.mjs`))
    const children = __iconNode
        .map(([tag, attributes]) => `<${tag} ${Object.entries(attributes).filter(([key]) => key !== 'key').map(attribute).join(' ')}/>`)
        .join('')
    writeFileSync(join(OUTPUT, `${name}.svg`), `${OPEN}${children}</svg>\n`)
}
console.log(`${ICONS.length} icons -> ${OUTPUT}`)

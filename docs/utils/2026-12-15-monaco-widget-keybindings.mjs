import { readFileSync, writeFileSync } from 'node:fs'
import { resolve } from 'node:path'
import { KeyCodeUtils } from '/Users/hyunseokbyun/development/TAIDE/node_modules/monaco-editor/esm/vs/base/common/keyCodes.js'
import { EditorContextKeys } from '/Users/hyunseokbyun/development/TAIDE/node_modules/monaco-editor/esm/vs/editor/common/editorContextKeys.js'

const ROOT = resolve(import.meta.dir, '../..')
const SOURCE = '/Users/hyunseokbyun/development/TAIDE/node_modules/monaco-editor/esm/vs/editor/contrib'
const OUTPUT = resolve(ROOT, 'native/taide-native-ui/src/editor-widget-keymap-defaults.json')
const KEY_CODE_MASK = 255
const CTRL_CMD = 2048
const WIN_CTRL = 256
const SHIFT = 1024
const ALT = 512
const CHORD_SHIFT = 16
const PLATFORMS = ['mac', 'win', 'linux']
const ACTIONS = [
    { path: 'suggest/browser/suggestController.js', id: 'editor.action.triggerSuggest' },
    { path: 'gotoError/browser/gotoError.js', id: 'editor.action.marker.next' },
    { path: 'gotoError/browser/gotoError.js', id: 'editor.action.marker.prev' },
    { path: 'gotoError/browser/gotoError.js', id: 'editor.action.marker.nextInFiles' },
    { path: 'gotoError/browser/gotoError.js', id: 'editor.action.marker.prevInFiles' },
]

const objectLiteralAt = (source, start) => {
    const open = source.indexOf('{', start)
    let depth = 0
    for (let index = open; index < source.length; index += 1) {
        if (source[index] === '{') depth += 1
        if (source[index] === '}') depth -= 1
        if (depth === 0) return source.slice(open, index + 1)
    }
    throw new Error(`unclosed object at ${start}`)
}

const kbOpts = ({ path, id }) => {
    const source = readFileSync(resolve(SOURCE, path), 'utf8')
    const declaration = source.search(new RegExp(`this\\.(?:id|ID) = '${id.replaceAll('.', '\\.')}'`))
    if (declaration < 0) throw new Error(`${id}: no declaration in ${path}`)
    const options = source.indexOf('kbOpts:', declaration)
    if (options < 0) throw new Error(`${id}: no kbOpts in ${path}`)
    return new Function('EditorContextKeys', `return (${objectLiteralAt(source, options)})`)(EditorContextKeys)
}

const stage = (value) => ({
    key: KeyCodeUtils.toUserSettingsUS(value & KEY_CODE_MASK),
    mods: [
        [CTRL_CMD, 'mod'],
        [WIN_CTRL, 'ctrl'],
        [SHIFT, 'shift'],
        [ALT, 'alt'],
    ]
        .filter(([flag]) => (value & flag) !== 0)
        .map(([, name]) => name),
})

const result = ACTIONS.flatMap((action) => {
    const binding = kbOpts(action)
    return PLATFORMS.flatMap((platform) => {
        const selected = binding[platform] ?? binding
        return [selected.primary ?? binding.primary, ...(selected.secondary ?? binding.secondary ?? [])]
            .filter(Boolean)
            .map((value) => {
                if (value >>> CHORD_SHIFT) throw new Error(`${action.id}: chord defaults are not widget shortcuts`)
                return { id: `monaco.${action.id}`, platform, ...stage(value) }
            })
    })
})
writeFileSync(OUTPUT, `${JSON.stringify(result, null, 4)}\n`)
process.exit(0)

import { writeFileSync } from 'node:fs'
import { fileURLToPath } from 'node:url'

const XTERM_SOURCE = '/Users/hyunseokbyun/development/TAIDE/node_modules/@xterm/xterm/src/'
const ORACLE_PATH = fileURLToPath(new URL('../../native/taide-native-app/tests/fixtures/xterm-keyboard-oracle.rs', import.meta.url))

const bundle = await Bun.build({
    entrypoints: [`${XTERM_SOURCE}common/input/Keyboard.ts`],
    format: 'cjs',
    target: 'node',
    plugins: [
        {
            name: 'xterm-source-paths',
            setup(build) {
                build.onResolve({ filter: /^(common|browser|vs)\// }, (args) => ({ path: `${XTERM_SOURCE}${args.path}.ts` }))
                build.onResolve({ filter: /^@xterm\/xterm$/ }, () => ({ path: `${XTERM_SOURCE}common/Types.ts` }))
            },
        },
    ],
})
if (!bundle.success) throw new AggregateError(bundle.logs, 'xterm keyboard bundle failed')
const keyboardModule = { exports: {} }
new Function('module', 'exports', await bundle.outputs[0].text())(keyboardModule, keyboardModule.exports)
const { evaluateKeyboardEvent } = keyboardModule.exports

const IS_MAC = true
const MAC_OPTION_IS_META = true
const PAGE_UP = 2
const PAGE_DOWN = 3
const SELECT_ALL = 1

const SPECIAL_KEYS = [
    ['ArrowUp', 38],
    ['ArrowDown', 40],
    ['ArrowLeft', 37],
    ['ArrowRight', 39],
    ['Home', 36],
    ['End', 35],
    ['Insert', 45],
    ['Delete', 46],
    ['PageUp', 33],
    ['PageDown', 34],
    ['Tab', 9],
    ['Backspace', 8],
    ['Enter', 13],
    ['Escape', 27],
    ...Array.from({ length: 12 }, (_, index) => [`F${index + 1}`, 112 + index]),
]

const CHARACTER_KEYS = [
    ['A', 65, 'a', 'A', 'KeyA'],
    ['C', 67, 'c', 'C', 'KeyC'],
    ['Z', 90, 'z', 'Z', 'KeyZ'],
    ['Space', 32, ' ', ' ', 'Space'],
    ['2', 50, '2', '@', 'Digit2'],
    ['3', 51, '3', '#', 'Digit3'],
    ['5', 53, '5', '%', 'Digit5'],
    ['6', 54, '6', '^', 'Digit6'],
    ['7', 55, '7', '&', 'Digit7'],
    ['8', 56, '8', '*', 'Digit8'],
    ['OpenBracket', 219, '[', '{', 'BracketLeft'],
    ['Backslash', 220, '\\', '|', 'Backslash'],
    ['CloseBracket', 221, ']', '}', 'BracketRight'],
    ['Minus', 189, '-', '_', 'Minus'],
    ['Slash', 191, '/', '?', 'Slash'],
    ['Semicolon', 186, ';', ':', 'Semicolon'],
    ['Quote', 222, "'", '"', 'Quote'],
]

const MODIFIER_SETS = [
    [false, false, false, false],
    [true, false, false, false],
    [false, true, false, false],
    [false, false, true, false],
    [false, false, false, true],
    [true, true, false, false],
    [true, false, true, false],
    [false, true, true, false],
    [true, true, true, false],
    [true, false, false, true],
]

const isShiftEnterLineFeed = (event) => event.key === 'Enter' && event.shiftKey && !event.altKey && !event.ctrlKey && !event.metaKey

const expected = (event, applicationCursor) => {
    if (isShiftEnterLineFeed(event)) return 'Write(b"\\n")'
    const result = evaluateKeyboardEvent(event, applicationCursor, IS_MAC, MAC_OPTION_IS_META)
    if (result.type === PAGE_UP) return 'PageUp'
    if (result.type === PAGE_DOWN) return 'PageDown'
    if (result.type === SELECT_ALL) return 'SelectAll'
    if (!result.key) return 'None'
    const bytes = [...new TextEncoder().encode(result.key)].map((byte) => `\\x${byte.toString(16).padStart(2, '0')}`).join('')
    return `Write(b"${bytes}")`
}

const lines = []
const push = (name, keyCode, key, code, [shiftKey, altKey, ctrlKey, metaKey], applicationCursor) => {
    const event = { type: 'keydown', keyCode, key, code, shiftKey, altKey, ctrlKey, metaKey }
    lines.push(`    ("${name}", ${shiftKey}, ${altKey}, ${ctrlKey}, ${metaKey}, ${applicationCursor}, Expected::${expected(event, applicationCursor)}),`)
}

for (const [name, keyCode] of SPECIAL_KEYS) {
    for (const modifiers of MODIFIER_SETS) {
        for (const applicationCursor of [false, true]) {
            push(name, keyCode, name, name, modifiers, applicationCursor)
        }
    }
}

for (const [name, keyCode, unshifted, shifted, code] of CHARACTER_KEYS) {
    for (const modifiers of MODIFIER_SETS) {
        const [shiftKey, altKey, ctrlKey, metaKey] = modifiers
        if (!altKey && !ctrlKey && !metaKey) continue
        push(name, keyCode, shiftKey ? shifted : unshifted, code, modifiers, false)
    }
}

writeFileSync(
    ORACLE_PATH,
    ['const KEYBOARD_CASES: &[(&str, bool, bool, bool, bool, bool, Expected)] = &[', ...lines, '];', ''].join('\n'),
)

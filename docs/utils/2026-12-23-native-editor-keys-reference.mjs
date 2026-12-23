import { GlobalRegistrator } from '/Users/hyunseokbyun/development/TAIDE/node_modules/@happy-dom/global-registrator'

const EDITOR_WIDTH = 1000
const EDITOR_HEIGHT = 800
const CHARACTER_WIDTH = 8
const KEY_SETTLE_MS = 2
const LANGUAGE_LOAD_MS = 200
const SAFARI_ON_MAC =
    'Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/17.0 Safari/605.1.15'
const AUTO_WHITESPACE_FIXTURE = new URL('../../native/taide-native-app/tests/fixtures/editor-keys-reference.json', import.meta.url).pathname
const CURSOR_KEY_FIXTURE = new URL('../../native/taide-native-ui/tests/fixtures/editor-keys-reference.json', import.meta.url).pathname

GlobalRegistrator.register({ url: 'http://localhost/', settings: { navigator: { userAgent: SAFARI_ON_MAC } } })
const matchMedia = () => ({ matches: false, addEventListener() {}, removeEventListener() {}, addListener() {}, removeListener() {} })
globalThis.matchMedia = matchMedia
globalThis.window.matchMedia = matchMedia
globalThis.MonacoEnvironment = {
    getWorker: () => ({ postMessage() {}, addEventListener() {}, removeEventListener() {}, terminate() {}, onmessage: null }),
}
globalThis.window.MonacoEnvironment = globalThis.MonacoEnvironment
globalThis.document.queryCommandSupported ??= () => false
const canvas = new Proxy(
    {},
    {
        get: (_, name) =>
            name === 'measureText'
                ? () => ({ width: CHARACTER_WIDTH, actualBoundingBoxAscent: CHARACTER_WIDTH, actualBoundingBoxDescent: 2 })
                : () => ({ data: new Uint8ClampedArray(40000), width: 100, height: 100 }),
        set: () => true,
    },
)
globalThis.HTMLCanvasElement.prototype.getContext = () => canvas
const monaco = await import('/Users/hyunseokbyun/development/TAIDE/node_modules/monaco-editor/esm/vs/editor/editor.main.js')

const KEY_CODES = {
    Backspace: 8,
    Tab: 9,
    Enter: 13,
    End: 35,
    Home: 36,
    ArrowLeft: 37,
    ArrowUp: 38,
    ArrowRight: 39,
    ArrowDown: 40,
    Delete: 46,
}

const press = async (editor, element, chord) => {
    const parts = chord.split('+')
    const name = parts.pop()
    const isLetter = /^[A-Z]$/.test(name)
    const event = new globalThis.window.KeyboardEvent('keydown', {
        key: isLetter ? name.toLowerCase() : name,
        code: isLetter ? `Key${name}` : name,
        bubbles: true,
        cancelable: true,
        metaKey: parts.includes('cmd'),
        shiftKey: parts.includes('shift'),
        altKey: parts.includes('alt'),
        ctrlKey: parts.includes('ctrl'),
    })
    Object.defineProperty(event, 'keyCode', { value: KEY_CODES[name] ?? name.charCodeAt(0) })
    const input = element.querySelector('textarea.inputarea') ?? element.querySelector('.native-edit-context') ?? element.querySelector('textarea')
    input.dispatchEvent(event)
    if (name === 'Enter' && parts.length === 0 && !event.defaultPrevented) editor.trigger('keyboard', 'type', { text: '\n' })
    await new Promise((resolve) => setTimeout(resolve, KEY_SETTLE_MS))
}

const INDENTED = '    abc\n'
const CLASS = 'class A {\n    int a = 1;\n}\n'
const WORDS = 'hello world\n    second line\nthird\n'
const key = (chord) => ({ key: chord })
const text = (typed) => ({ text: typed })
const select = (...selections) => ({ select: selections })
const at = (offset) => [offset, offset]

const AUTO_WHITESPACE_CASES = [
    ['두 번 넣은 줄바꿈', INDENTED, [select(at(7)), key('Enter'), key('Enter'), key('Enter'), text('1'), key('cmd+Z'), key('cmd+Z'), key('cmd+Z')]],
    ['다른 줄로 옮겨 입력', `${INDENTED}xyz\n`, [select(at(7)), key('Enter'), key('ArrowDown'), text('12'), key('cmd+Z')]],
    ['위 줄로 옮겨 입력', INDENTED, [select(at(7)), key('Enter'), key('ArrowUp'), text('1')]],
    ['사용자가 친 공백', INDENTED, [select(at(7)), key('Enter'), text(' '), key('Enter'), text('1')]],
    ['자동 들여쓰기 줄에 글자를 이어 침', INDENTED, [select(at(7)), key('Enter'), text('1 '), key('Enter'), text('2')]],
    ['아래에 줄 넣기', INDENTED, [select(at(5)), key('cmd+Enter'), key('cmd+Enter'), text('1')]],
    ['위에 줄 넣기', `${INDENTED}    def\n`, [select(at(13)), key('cmd+shift+Enter'), key('cmd+shift+Enter'), text('1')]],
    ['공백뿐인 첫 줄 위에 줄 넣기', '    \nabc\n', [select(at(2)), key('cmd+shift+Enter'), text('1')]],
    ['빈 줄의 Tab', 'abc\n\nxyz\n', [select(at(4)), key('Tab'), key('ArrowDown'), text('1')]],
    ['자동 들여쓰기 뒤의 Tab', INDENTED, [select(at(7)), key('Enter'), key('Tab'), key('Enter'), text('1')]],
    ['글자 앞의 Tab', 'abc\nxyz\n', [select(at(0)), key('Tab'), key('ArrowDown'), text('1')]],
    ['자동 들여쓰기를 지움', INDENTED, [select(at(7)), key('Enter'), key('Backspace'), key('Enter'), text('1')]],
    ['공백 줄의 처음에서 줄바꿈', INDENTED, [select(at(7)), key('Enter'), key('ctrl+A'), key('Enter'), text('1')]],
    ['여러 커서', `${INDENTED}  def\n`, [select(at(7), at(13)), key('Enter'), key('Enter'), text('1'), key('cmd+Z'), key('cmd+Z')]],
    ['커서 하나만 고침에 닿음', `${INDENTED}xyz\n`, [select(at(7)), key('Enter'), select([12, 12], [14, 15]), key('Backspace')]],
    ['여러 줄 선택을 덮어씀', `${INDENTED}xyz\n`, [select(at(7)), key('Enter'), select([5, 14]), text('1')]],
    ['실행 취소 뒤에는 정리하지 않음', `${INDENTED}xyz\n`, [select(at(7)), key('Enter'), key('Enter'), key('cmd+Z'), select(at(15)), text('1')]],
    ['다시 실행 뒤에는 정리하지 않음', `${INDENTED}xyz\n`, [select(at(7)), key('Enter'), key('cmd+Z'), key('cmd+shift+Z'), select(at(15)), text('1')]],
    ['옮겨서 지움', `${INDENTED}xyz\n`, [select(at(7)), key('Enter'), select(at(15)), key('Backspace')]],
    ['옮겨서 줄 옮기기', `${INDENTED}xyz\nuvw\n`, [select(at(7)), key('Enter'), select(at(14)), key('alt+ArrowDown')]],
    ['CRLF 문서', '    abc\r\nxyz\r\n', [select(at(7)), key('Enter'), key('Enter'), key('ArrowDown'), text('1')]],
    ['클래스 안의 빈 줄', CLASS, [select(at(24)), key('Enter'), key('Enter'), text('1')], 'java'],
    ['괄호 사이의 줄바꿈', 'class A {}\n', [select(at(9)), key('Enter'), key('Enter'), text('1'), key('cmd+Z')], 'java'],
    ['괄호 사이에서 나누기', 'class A {}\n', [select(at(9)), key('ctrl+O'), text('1')], 'java'],
    ['괄호 사이에 만든 줄을 떠남', 'class A {}\n', [select(at(9)), key('Enter'), key('ArrowUp'), text('1')], 'java'],
]

const CURSOR_KEY_CASES = [
    ['커서 뒤에서 줄 나누기', INDENTED, [select(at(7)), key('ctrl+O'), key('ctrl+O'), text('1'), key('cmd+Z'), key('cmd+Z')]],
    ['줄 가운데에서 나누기', WORDS, [select(at(19)), key('ctrl+O'), text('1')]],
    ['선택을 덮어쓰며 나누기', WORDS, [select([2, 8]), key('ctrl+O'), text('1')]],
    ['여러 커서에서 나누기', WORDS, [select(at(5), at(22)), key('ctrl+O'), text('1')]],
    ['자동 들여쓰기 줄에서 나누기', INDENTED, [select(at(7)), key('Enter'), key('ctrl+O'), text('1')]],
    ['⌃A', WORDS, [select(at(20)), key('ctrl+A'), key('ctrl+A'), text('1')]],
    ['⇧⌃A', WORDS, [select(at(20)), key('ctrl+shift+A'), text('1')]],
    ['⌃E', WORDS, [select(at(13)), key('ctrl+E'), key('ctrl+E'), text('1')]],
    ['⇧⌃E', WORDS, [select(at(20)), key('ctrl+shift+E'), text('1')]],
    ['⌃B', WORDS, [select(at(13)), key('ctrl+B'), key('ctrl+B'), key('ctrl+B'), text('1')]],
    ['⌃F', WORDS, [select(at(10)), key('ctrl+F'), key('ctrl+F'), key('ctrl+F'), text('1')]],
    ['⌃N', WORDS, [select(at(8)), key('ctrl+N'), key('ctrl+N'), text('1')]],
    ['⌃P', WORDS, [select(at(31)), key('ctrl+P'), key('ctrl+P'), text('1')]],
    ['⌃D', WORDS, [select(at(10)), key('ctrl+D'), key('ctrl+D'), key('ctrl+D'), key('cmd+Z')]],
    ['⌃H', WORDS, [select(at(17)), key('ctrl+H'), key('ctrl+H'), key('ctrl+H'), key('cmd+Z')]],
    ['⌃Backspace와 ⌃Delete', WORDS, [select(at(8)), key('ctrl+Backspace'), key('ctrl+Delete')]],
    ['선택에서 ⌃B', WORDS, [select([3, 8]), key('ctrl+B')]],
    ['선택에서 ⌃F', WORDS, [select([8, 3]), key('ctrl+F')]],
    ['선택에서 ⌃N과 ⌃P', WORDS, [select([3, 8]), key('ctrl+N'), select([13, 20]), key('ctrl+P')]],
    ['여러 커서의 ⌃A와 ⌃E', WORDS, [select(at(3), at(20)), key('ctrl+E'), key('ctrl+A'), text('1')]],
    ['⇧와 함께 누른 ⌃B ⌃F ⌃N ⌃P', WORDS, [select(at(20)), key('ctrl+shift+B'), key('ctrl+shift+F'), key('ctrl+shift+N'), key('ctrl+shift+P'), key('ctrl+shift+D'), key('ctrl+shift+H'), key('ctrl+shift+O')]],
]

const reference = async ([name, content, steps, language = 'plaintext']) => {
    const element = document.createElement('div')
    document.body.appendChild(element)
    Object.defineProperty(element, 'clientWidth', { value: EDITOR_WIDTH })
    Object.defineProperty(element, 'clientHeight', { value: EDITOR_HEIGHT })
    const model = monaco.editor.createModel(content, language)
    const editor = monaco.editor.create(element, {
        model,
        dimension: { width: EDITOR_WIDTH, height: EDITOR_HEIGHT },
        automaticLayout: false,
        quickSuggestions: false,
        suggestOnTriggerCharacters: false,
        wordBasedSuggestions: 'off',
    })
    model.updateOptions({ tabSize: 4, indentSize: 4, insertSpaces: true })
    editor.focus()
    await new Promise((resolve) => setTimeout(resolve, language === 'plaintext' ? 0 : LANGUAGE_LOAD_MS))
    const states = []
    for (const step of steps) {
        if (step.key) await press(editor, element, step.key)
        if (step.text) for (const character of step.text) editor.trigger('keyboard', 'type', { text: character })
        if (step.select)
            editor.setSelections(
                step.select.map(([anchor, head]) => {
                    const start = model.getPositionAt(anchor)
                    const end = model.getPositionAt(head)
                    return {
                        selectionStartLineNumber: start.lineNumber,
                        selectionStartColumn: start.column,
                        positionLineNumber: end.lineNumber,
                        positionColumn: end.column,
                    }
                }),
            )
        states.push({
            ...step,
            content: model.getValue(),
            selections: editor.getSelections().map((selection) => [
                model.getOffsetAt({ lineNumber: selection.selectionStartLineNumber, column: selection.selectionStartColumn }),
                model.getOffsetAt({ lineNumber: selection.positionLineNumber, column: selection.positionColumn }),
            ]),
        })
    }
    editor.dispose()
    model.dispose()
    return { name, language, content, steps: states }
}

const save = async (path, cases) => {
    const references = []
    for (const entry of cases) references.push(await reference(entry))
    await Bun.write(path, `${JSON.stringify(references, null, 2)}\n`)
}

await save(AUTO_WHITESPACE_FIXTURE, AUTO_WHITESPACE_CASES)
await save(CURSOR_KEY_FIXTURE, CURSOR_KEY_CASES)
process.exit(0)

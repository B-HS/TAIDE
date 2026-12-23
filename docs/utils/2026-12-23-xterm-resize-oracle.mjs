const FIXTURE = new URL('../../native/taide-native-terminal/tests/fixtures/xterm-resize.txt', import.meta.url).pathname
const XTERM = '/Users/hyunseokbyun/development/TAIDE/node_modules/@xterm/xterm/lib/xterm.mjs'
const SCROLLBACK = 1000

globalThis.window ??= globalThis
globalThis.self ??= globalThis
globalThis.document ??= {
    createElement: () => ({ style: {}, getContext: () => null, classList: { add() {} } }),
    addEventListener() {},
    documentElement: { style: {} },
    body: {},
}
const { Terminal } = await import(XTERM)

const PROMPT =
    '\r\r\x1b[0m\x1b[27m\x1b[24m\x1b[J\x1b[100m user@HOST \x1b[44m ~/development/TAIDE-lanes/parity/lanes/audit-terminal/play \x1b[43m main \x1b[49m '
const redraw = (rowsUp) => PROMPT.replace('\r\r', '\r\r' + '\x1b[A'.repeat(rowsUp))
const numbered = (count) => Array.from({ length: count }, (_, index) => 'line ' + (index + 1) + '\r\n').join('')
const wrapped = (count, width) =>
    Array.from({ length: count }, (_, index) => String.fromCharCode(97 + index).repeat(width) + '|' + index + '\r\n').join('')

const CASES = {
    'zsh-prompt': {
        size: [139, 20],
        steps: [
            'first line\r\nright\r\n' + PROMPT,
            [68, 20],
            redraw(0),
            [40, 20],
            redraw(1),
            [60, 20],
            redraw(1),
            [90, 20],
            redraw(1),
            [50, 20],
            redraw(0),
            [68, 20],
            redraw(1),
        ],
    },
    'zsh-prompt-dragged': {
        size: [139, 20],
        steps: ['first line\r\nright\r\n' + PROMPT, [120, 20], [90, 20], [70, 20], [52, 20], redraw(0), [80, 20], [110, 20], redraw(1)],
    },
    'wrapped-output-on-an-empty-screen': {
        size: [40, 12],
        steps: ['top\r\n' + wrapped(3, 34) + '$ ', [20, 12], [15, 12], [40, 12], [18, 12], [60, 12], [40, 12]],
    },
    'wrapped-output-past-the-bottom': {
        size: [40, 8],
        steps: ['top\r\n' + wrapped(4, 34) + '$ ', [20, 8], [10, 8], [40, 8], [13, 8], [60, 8]],
    },
    'wrapped-output-with-scrollback': {
        size: [40, 6],
        steps: [wrapped(9, 34) + '$ ', [20, 6], [12, 6], [40, 6], [25, 6], [90, 6], [40, 6]],
    },
    'cleared-screen-with-scrollback': {
        size: [40, 8],
        steps: [numbered(20) + '\x1b[H\x1b[J' + wrapped(2, 34) + '$ ', [20, 8], [40, 8], [40, 12], [40, 8], [40, 5], [40, 10]],
    },
    'rows-at-the-bottom': {
        size: [40, 6],
        steps: [numbered(20) + '$ ', [40, 9], [40, 4], [40, 30], [40, 6]],
    },
    'rows-and-columns': {
        size: [40, 8],
        steps: [numbered(3) + wrapped(3, 34) + '$ ', [20, 12], [40, 6], [15, 5], [60, 14], [40, 8]],
    },
    'long-input-is-cut-not-folded': {
        size: [30, 8],
        steps: ['before\r\n$ ' + 'input '.repeat(8), [20, 8], [12, 8], [30, 8], '\r\nafter\r\n$ ', [20, 8], [40, 8]],
    },
    'cursor-inside-a-wrapped-line': {
        size: [20, 10],
        steps: ['before\r\n' + 'x'.repeat(50) + '\x1b[A', [12, 10], [30, 10], [20, 10]],
    },
    'pending-wrap': {
        size: [20, 6],
        steps: ['y'.repeat(20), [26, 6], 'Z', [20, 6], '\r\n' + 'w'.repeat(20), [14, 6], 'Z', [20, 6]],
    },
    'wide-characters': {
        size: [21, 10],
        steps: ['처음\r\n' + '가나다라마바사아자차카타파하'.repeat(2) + '\r\n$ ', [15, 10], [12, 10], [30, 10], [21, 10], [60, 10]],
    },
    'alternate-screen': {
        size: [40, 10],
        steps: [wrapped(2, 34) + '$ vim\x1b[?1049h\x1b[Heditor', [20, 10], [30, 7], [25, 12], '\x1b[?1049l', [40, 10]],
    },
}

const hex = (text) => Buffer.from(text).toString('hex')
const state = (term) => {
    const buffer = term.buffer.active
    const last = Array.from({ length: buffer.length }, (_, index) => buffer.length - 1 - index).find(
        (index) => index <= buffer.baseY + buffer.cursorY || buffer.getLine(index).translateToString(true) !== '',
    )
    return [
        ['state', buffer.baseY, buffer.cursorX, buffer.cursorY].join(' '),
        ...Array.from({ length: last + 1 }, (_, index) => {
            const line = buffer.getLine(index)
            return (line.isWrapped ? '+' : '|') + line.translateToString(true)
        }),
    ]
}

const output = []
for (const [name, { size, steps }] of Object.entries(CASES)) {
    const term = new Terminal({ cols: size[0], rows: size[1], scrollback: SCROLLBACK, allowProposedApi: true })
    output.push(['case', name, ...size].join(' '))
    for (const step of steps) {
        if (Array.isArray(step)) {
            term.resize(...step)
            output.push(['resize', ...step].join(' '))
        } else {
            await new Promise((resolve) => term.write(step, resolve))
            output.push('write ' + hex(step))
        }
        output.push(...state(term))
    }
}
await Bun.write(FIXTURE, output.join('\n') + '\n')
process.exit(0)

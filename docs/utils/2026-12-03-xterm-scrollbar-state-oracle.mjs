import { ScrollbarState } from '/Users/hyunseokbyun/development/TAIDE/node_modules/@xterm/xterm/src/vs/base/browser/ui/scrollbar/scrollbarState.ts'
import { writeFileSync } from 'node:fs'
import { fileURLToPath } from 'node:url'

const ORACLE_PATH = fileURLToPath(new URL('../../native/taide-native-app/tests/fixtures/xterm-scrollbar-oracle.rs', import.meta.url))
const ARROW_SIZE = 0
const SCROLLBAR_SIZE = 14
const OPPOSITE_SCROLLBAR_SIZE = 0

const GEOMETRY_CASES = [
    [24, 0, 16, 0],
    [24, 1, 16, 16],
    [24, 1, 16, 0],
    [24, 8, 16, 128],
    [24, 8, 16, 64],
    [24, 1000, 16, 16000],
    [24, 1000, 16, 8000],
    [24, 1000, 16, 7999.6],
    [20, 37, 15.5, 573.5],
    [20, 37, 15.5, 200.25],
    [5, 3, 17.25, 51.75],
    [5, 3, 17.25, 10.4],
    [2, 9998, 15, 0],
    [2, 9998, 15, 149970],
    [40, 80, 18.7, 1496],
    [1, 1, 16, 0],
]

const TRACK_CASES = [
    [24, 8, 16, 128, 0],
    [24, 8, 16, 128, 50],
    [24, 8, 16, 0, 383],
    [24, 1000, 16, 16000, 10],
    [24, 1000, 16, 0, 200],
    [20, 37, 15.5, 573.5, 155],
    [5, 3, 17.25, 0, 86.25],
    [24, 0, 16, 0, 100],
]

const DRAG_CASES = [
    [24, 8, 16, 128, -40],
    [24, 8, 16, 128, -1000],
    [24, 8, 16, 0, 33],
    [24, 1000, 16, 16000, -173],
    [24, 1000, 16, 0, 5],
    [20, 37, 15.5, 573.5, -91],
    [5, 3, 17.25, 51.75, -7.5],
    [24, 0, 16, 0, 10],
]

const state = (rows, history, cellHeight, scrollTop) => {
    const result = new ScrollbarState(ARROW_SIZE, SCROLLBAR_SIZE, OPPOSITE_SCROLLBAR_SIZE, 0, 0, 0)
    result.setScrollSize(cellHeight * (history + rows))
    result.setScrollPosition(scrollTop)
    result.setVisibleSize(cellHeight * rows)
    return result
}

const number = (value) => (Number.isInteger(value) ? `${value}.0` : `${value}`)

const geometry = GEOMETRY_CASES.map(([rows, history, cellHeight, scrollTop]) => {
    const result = state(rows, history, cellHeight, scrollTop)
    return `    (${rows}, ${history}, ${number(cellHeight)}, ${number(scrollTop)}, ${result.isNeeded()}, ${number(result.getSliderSize())}, ${number(result.getSliderPosition())}, ${number(result.getRectangleLargeSize())}),`
})

const track = TRACK_CASES.map(([rows, history, cellHeight, scrollTop, offset]) => {
    const result = state(rows, history, cellHeight, scrollTop)
    return `    (${rows}, ${history}, ${number(cellHeight)}, ${number(scrollTop)}, ${number(offset)}, ${number(result.getDesiredScrollPositionFromOffset(offset))}),`
})

const drag = DRAG_CASES.map(([rows, history, cellHeight, scrollTop, delta]) => {
    const result = state(rows, history, cellHeight, scrollTop)
    return `    (${rows}, ${history}, ${number(cellHeight)}, ${number(scrollTop)}, ${number(delta)}, ${number(result.getDesiredScrollPositionFromDelta(delta))}),`
})

writeFileSync(
    ORACLE_PATH,
    [
        'type GeometryCase = (usize, usize, f64, f64, bool, f64, f64, f64);',
        'const GEOMETRY_CASES: &[GeometryCase] = &[',
        ...geometry,
        '];',
        'const TRACK_CASES: &[(usize, usize, f64, f64, f64, f64)] = &[',
        ...track,
        '];',
        'const DRAG_CASES: &[(usize, usize, f64, f64, f64, f64)] = &[',
        ...drag,
        '];',
        '',
    ].join('\n'),
)

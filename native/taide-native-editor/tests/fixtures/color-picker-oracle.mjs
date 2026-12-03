import { Color, HSVA, RGBA } from '/Users/hyunseokbyun/development/TAIDE/node_modules/monaco-editor/esm/vs/base/common/color.js'
import { ColorPickerModel } from '/Users/hyunseokbyun/development/TAIDE/node_modules/monaco-editor/esm/vs/editor/contrib/colorPicker/browser/colorPickerModel.js'

import { rustLiteral } from './emmet-rust-literal.mjs'

const RGBA_INPUTS = [
    [255, 0, 0, 1],
    [0, 255, 0, 0.5],
    [0, 0, 255, 0],
    [128, 64, 192, 0.333],
    [10, 10, 10, 1],
    [255, 255, 255, 1],
    [0, 0, 0, 1],
    [200, 150, 100, 0.75],
    [12, 240, 100, 0.1],
    [255, 0, 128, 1],
]
const HSVA_INPUTS = [
    [0, 1, 1, 1],
    [59.9, 0.5, 0.5, 1],
    [60, 0.25, 0.9, 0.2],
    [119, 1, 0.3, 1],
    [180, 0.75, 0.75, 1],
    [239.5, 0.1, 0.2, 0.5],
    [240, 1, 1, 1],
    [299, 0.6, 0.4, 1],
    [300, 0.6, 0.4, 1],
    [359, 1, 1, 0.999],
    [360, 1, 1, 1],
]
const MODEL_CASES = [
    { color: [1, 0, 0, 1], text: 'rgb(255, 0, 0)', operations: [['next'], ['next'], ['next'], ['hue', 0.5], ['sv', 0.25, 0.75], ['opacity', 0.4], ['restore']] },
    { color: [1, 0, 0, 1], text: '#ff0000', operations: [['sv', 0, 0.5], ['hue', 0.25], ['sv', 1, 1]] },
    { color: [0.2, 0.4, 0.6, 0.5], text: 'HSLA(210, 50%, 40%, 0.5)', operations: [['next'], ['opacity', 1], ['hue', 0]] },
    { color: [0.5, 0.5, 0.5, 1], text: '#808080', operations: [['hue', 0.75], ['sv', 0.5, 0.5], ['opacity', 0]] },
    { color: [0, 0, 0, 0], text: 'transparent', operations: [['hue', 1], ['sv', 0.3, 0.6], ['next']] },
    { color: [0.1, 0.9, 0.3, 1], text: 'hsl(', operations: [['sv', 0.9, 0.1], ['restore'], ['next']] },
]

const float = (value) => (Number.isInteger(value) ? `${value}.0` : String(value))
const floats = (values) => values.map(float).join(', ')
const presentations = (red, green, blue, alpha) => {
    const color = new Color(new RGBA(Math.round(255 * red), Math.round(255 * green), Math.round(255 * blue), alpha))
    return [Color.Format.CSS.formatRGB(color), Color.Format.CSS.formatHSL(color), Color.Format.CSS.formatHexA(color, true)].map((label) => ({ label }))
}
const describe = (model) => {
    const { rgba } = model.color
    const hsva = model.color.hsva
    return [rgba.r, rgba.g, rgba.b, rgba.a, hsva.h, hsva.s, hsva.v, hsva.a, model.presentationIndex, model.presentation?.label ?? '-'].join(' ')
}

const rgbaCases = RGBA_INPUTS.map(([r, g, b, a]) => {
    const color = new Color(new RGBA(r, g, b, a))
    const hsva = color.hsva
    return `    ([${r}, ${g}, ${b}], ${float(a)}, ${rustLiteral([hsva.h, hsva.s, hsva.v, hsva.a].join(' '))}),`
})
const hsvaCases = HSVA_INPUTS.map(([h, s, v, a]) => {
    const color = new Color(new HSVA(h, s, v, a))
    const { rgba } = color
    return `    ([${floats([h, s, v, a])}], ${rustLiteral([rgba.r, rgba.g, rgba.b, rgba.a, color.isLighter()].join(' '))}),`
})
const modelCases = MODEL_CASES.map(({ color: [red, green, blue, alpha], text, operations }) => {
    const initial = new Color(new RGBA(Math.round(red * 255), Math.round(green * 255), Math.round(blue * 255), alpha))
    const model = new ColorPickerModel(initial, [], 0)
    model.colorPresentations = presentations(red, green, blue, alpha)
    model.guessColorPresentation(initial, text)
    const steps = [describe(model)]
    const refresh = (color) => {
        model.colorPresentations = presentations(color.rgba.r / 255, color.rgba.g / 255, color.rgba.b / 255, color.rgba.a)
    }
    model.onDidChangeColor(refresh)
    for (const [name, first, second] of operations) {
        const hsva = model.color.hsva
        if (name === 'next') model.selectNextColorPresentation()
        if (name === 'restore') model.color = model.originalColor
        if (name === 'sv') model.color = new Color(new HSVA(hsva.h, first, second, hsva.a))
        if (name === 'opacity') model.color = new Color(new HSVA(hsva.h, hsva.s, hsva.v, first))
        if (name === 'hue') {
            const h = (1 - first) * 360
            model.color = new Color(new HSVA(h === 360 ? 0 : h, hsva.s, hsva.v, hsva.a))
        }
        steps.push(describe(model))
    }
    const encoded = operations.map(([name, first = 0, second = 0]) => `(${rustLiteral(name)}, ${floats([first, second])})`).join(', ')
    return `    ([${floats([red, green, blue, alpha])}], ${rustLiteral(text)}, &[${encoded}], ${rustLiteral(steps.join('\n'))}),`
})

await Bun.write(
    new URL('./color-picker-oracle.rs', import.meta.url),
    `const RGBA_TO_HSVA: &[([u8; 3], f64, &str)] = &[\n${rgbaCases.join('\n')}\n];\nconst HSVA_TO_RGBA: &[([f64; 4], &str)] = &[\n${hsvaCases.join('\n')}\n];\ntype ModelCase = (\n    [f64; 4],\n    &'static str,\n    &'static [(&'static str, f64, f64)],\n    &'static str,\n);\nconst MODEL_CASES: &[ModelCase] = &[\n${modelCases.join('\n')}\n];\n`,
)
process.stdout.write(`${JSON.stringify({ rgba: rgbaCases.length, hsva: hsvaCases.length, models: modelCases.length, steps: MODEL_CASES.reduce((count, item) => count + item.operations.length + 1, 0) })}\n`)
process.exit(0)

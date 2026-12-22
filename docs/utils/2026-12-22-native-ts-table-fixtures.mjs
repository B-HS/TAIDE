const ORIGINAL_ROOT = '/Users/woka/personal-repo/TAIDE'
const RELEASE = { commit: '326d5a35', release: 'v0.3.0' }
const REPOSITORY_URL = new URL('../../', import.meta.url)
const SOURCE = {
    THEME_TOKENS: 'src/entities/theme/theme-tokens.ts',
    VOCABULARY: 'src/shared/lib/theme-convert/ui-token-vocabulary.ts',
    STATE_PAIRS: 'src/shared/lib/theme-convert/state-distinctness-pairs.ts',
    COMPONENT_PAIRS: 'src/shared/lib/theme-convert/component-contrast-pairs.ts',
    CONTRAST: 'src/shared/lib/theme-convert/contrast.ts',
    PROJECT_ICONS: 'src/shared/icons/project-icon-registry.ts',
    MONACO_KEYBINDING: 'src/shared/lib/monaco/monaco-keybinding.ts',
}

const importOriginal = (path) => import(`${ORIGINAL_ROOT}/${path}`)

const evaluatePrivateConstant = async (path, name) => {
    const source = await Bun.file(`${ORIGINAL_ROOT}/${path}`).text()
    const declaration = source.split(`\nconst ${name}`)[1]
    if (declaration === undefined) throw new Error(`${path}: ${name}`)
    const [literal] = declaration.slice(declaration.indexOf('= ') + 2).split('\n\n')
    return new Function(`return (${literal})`)()
}

const [tokens, vocabulary, statePairs, componentPairs, projectIcons, minContrastRatio, monacoKeyCodes] = await Promise.all([
    importOriginal(SOURCE.THEME_TOKENS),
    importOriginal(SOURCE.VOCABULARY),
    importOriginal(SOURCE.STATE_PAIRS),
    importOriginal(SOURCE.COMPONENT_PAIRS),
    importOriginal(SOURCE.PROJECT_ICONS),
    evaluatePrivateConstant(SOURCE.CONTRAST, 'MIN_CONTRAST_RATIO'),
    evaluatePrivateConstant(SOURCE.MONACO_KEYBINDING, 'MONACO_KEY_CODE'),
])

const fixtures = {
    'crates/taide-theme/tests/fixtures/theme-tokens-v0.3.0.json': {
        source: SOURCE.THEME_TOKENS,
        ...RELEASE,
        colorNamespaces: tokens.COLOR_NAMESPACES,
        syntaxTokens: tokens.SYNTAX_TOKENS,
        terminalTokens: tokens.TERMINAL_TOKENS,
    },
    'crates/taide-theme/tests/fixtures/theme-convert-tables-v0.3.0.json': {
        source: [SOURCE.VOCABULARY, SOURCE.STATE_PAIRS, SOURCE.COMPONENT_PAIRS, SOURCE.CONTRAST],
        ...RELEASE,
        syntaxScopeTokens: Object.keys(vocabulary.SYNTAX_SCOPE_CANDIDATES),
        stateMinDistinctDeltaE: statePairs.STATE_MIN_DISTINCT_DELTA_E,
        subtleStateMinDistinctDeltaE: statePairs.SUBTLE_STATE_MIN_DISTINCT_DELTA_E,
        appShadowMinAlpha: statePairs.APP_SHADOW_MIN_ALPHA,
        stateDistinctnessPairs: statePairs.STATE_DISTINCTNESS_PAIRS,
        minContrastRatio,
        componentContrastPairs: componentPairs.COMPONENT_CONTRAST_PAIRS,
    },
    'native/taide-native-ui/tests/fixtures/project-icon-names-v0.3.0.json': {
        source: SOURCE.PROJECT_ICONS,
        ...RELEASE,
        names: projectIcons.PROJECT_ICON_NAMES,
    },
    'native/taide-native-ui/tests/fixtures/monaco-key-names-v0.3.0.json': {
        source: SOURCE.MONACO_KEYBINDING,
        ...RELEASE,
        keys: Object.keys(monacoKeyCodes),
    },
}

for (const [path, fixture] of Object.entries(fixtures)) {
    await Bun.write(new URL(path, REPOSITORY_URL), `${JSON.stringify(fixture, null, 2)}\n`)
    const counts = Object.entries(fixture).flatMap(([name, value]) => (Array.isArray(value) ? [[name, value.length]] : []))
    process.stdout.write(`${JSON.stringify({ path, ...Object.fromEntries(counts) })}\n`)
}

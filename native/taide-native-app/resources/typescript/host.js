var taideTypeScript = (() => {
    const COMPILER_OPTIONS = {
        typescript: { allowNonTsExtensions: true, target: 99 },
        javascript: { allowNonTsExtensions: true, allowJs: true, target: 99 },
    }
    const SCRIPT_KINDS = new Map([
        ['ts', ts.ScriptKind.TS],
        ['tsx', ts.ScriptKind.TSX],
        ['js', ts.ScriptKind.JS],
        ['jsx', ts.ScriptKind.JSX],
    ])
    const ESNEXT_LIB_FILE_NAME = 'lib.esnext.full.d.ts'
    const LATEST_TARGET = 99
    const FIRST_ES_LIB_YEAR = 2013
    const INDENT_STYLE_SMART = 2
    const RENAME_IN_LIB = { canRename: false, localizedErrorMessage: 'Cannot rename in lib file' }
    const RENAME_OPTIONS = { allowRenameOfImportPath: false }
    const CODE_FIX_PREFERENCES = {}
    const INLAY_HINTS_PREFERENCES = {}
    const workers = new Map()

    const convertOptions = (tabSize, insertSpaces) => ({
        ConvertTabsToSpaces: insertSpaces,
        TabSize: tabSize,
        IndentSize: tabSize,
        IndentStyle: INDENT_STYLE_SMART,
        NewLineCharacter: '\n',
        InsertSpaceAfterCommaDelimiter: true,
        InsertSpaceAfterSemicolonInForStatements: true,
        InsertSpaceBeforeAndAfterBinaryOperators: true,
        InsertSpaceAfterKeywordsInControlFlowStatements: true,
        InsertSpaceAfterFunctionKeywordForAnonymousFunctions: true,
        InsertSpaceAfterOpeningAndBeforeClosingNonemptyParenthesis: false,
        InsertSpaceAfterOpeningAndBeforeClosingNonemptyBrackets: false,
        InsertSpaceAfterOpeningAndBeforeClosingTemplateStringBraces: false,
        PlaceOpenBraceOnNewLineForControlBlocks: false,
        PlaceOpenBraceOnNewLineForFunctions: false,
    })

    const fileNameIsLib = (resource) => /^file:\/\/\//.test(resource) && !!libFileMap[resource.substr(8)]

    const getDefaultLibFileName = (options) => {
        if (options.target === 0 || options.target === 1) {
            return 'lib.d.ts'
        }
        if (options.target === LATEST_TARGET && ESNEXT_LIB_FILE_NAME in libFileMap) {
            return ESNEXT_LIB_FILE_NAME
        }
        const eslib = `lib.es${FIRST_ES_LIB_YEAR + (options.target || LATEST_TARGET)}.full.d.ts`
        if (eslib in libFileMap) {
            return eslib
        }
        return 'lib.es6.d.ts'
    }

    const clearFiles = (tsDiagnostics) =>
        tsDiagnostics.map((tsDiagnostic) => ({
            ...tsDiagnostic,
            file: tsDiagnostic.file ? { fileName: tsDiagnostic.file.fileName } : undefined,
            relatedInformation: tsDiagnostic.relatedInformation
                ? tsDiagnostic.relatedInformation.map((related) => ({
                      ...related,
                      file: related.file ? { fileName: related.file.fileName } : undefined,
                  }))
                : undefined,
        }))

    const createWorker = (compilerOptions) => {
        const models = new Map()
        const getScriptText = (fileName) => {
            const model = models.get(fileName)
            const libizedFileName = 'lib.' + fileName + '.d.ts'
            if (model) {
                return model.text
            }
            if (fileName in libFileMap) {
                return libFileMap[fileName]
            }
            if (libizedFileName in libFileMap) {
                return libFileMap[libizedFileName]
            }
            return undefined
        }
        const isDefaultLibFileName = (fileName) => fileName === getDefaultLibFileName(compilerOptions)
        const host = {
            getCompilationSettings: () => compilerOptions,
            getScriptFileNames: () => [...models.keys()].filter((fileName) => !fileNameIsLib(fileName)),
            getScriptVersion: (fileName) => {
                const model = models.get(fileName)
                if (model) {
                    return model.version.toString()
                }
                if (isDefaultLibFileName(fileName)) {
                    return '1'
                }
                return ''
            },
            getScriptSnapshot: (fileName) => {
                const text = getScriptText(fileName)
                if (text === undefined) {
                    return undefined
                }
                return {
                    getText: (start, end) => text.substring(start, end),
                    getLength: () => text.length,
                    getChangeRange: () => undefined,
                }
            },
            getScriptKind: (fileName) =>
                SCRIPT_KINDS.get(fileName.substr(fileName.lastIndexOf('.') + 1)) ?? (compilerOptions.allowJs ? ts.ScriptKind.JS : ts.ScriptKind.TS),
            getCurrentDirectory: () => '',
            getDefaultLibFileName,
            isDefaultLibFileName,
            readFile: getScriptText,
            fileExists: (fileName) => getScriptText(fileName) !== undefined,
        }
        return { models, service: ts.createLanguageService(host) }
    }

    const workerFor = (language) => {
        const existing = workers.get(language)
        if (existing) {
            return existing
        }
        const created = createWorker(COMPILER_OPTIONS[language])
        workers.set(language, created)
        return created
    }

    return {
        update: (language, fileName, version, text) => {
            workerFor(language).models.set(fileName, { version, text })
        },
        remove: (language, fileName) => {
            workers.get(language)?.models.delete(fileName)
        },
        reset: (language) => {
            workers.get(language)?.service.dispose()
            workers.delete(language)
        },
        syntacticDiagnostics: (language, fileName) =>
            JSON.stringify(fileNameIsLib(fileName) ? [] : clearFiles(workerFor(language).service.getSyntacticDiagnostics(fileName))),
        navigationTree: (language, fileName) =>
            JSON.stringify(fileNameIsLib(fileName) ? null : workerFor(language).service.getNavigationTree(fileName)),
        completions: (language, fileName, offset) =>
            JSON.stringify(
                fileNameIsLib(fileName) ? null : (workerFor(language).service.getCompletionsAtPosition(fileName, offset, undefined) ?? null),
            ),
        completionDetails: (language, fileName, offset, name) =>
            JSON.stringify(
                workerFor(language).service.getCompletionEntryDetails(fileName, offset, name, undefined, undefined, undefined, undefined) ?? null,
            ),
        signatureHelp: (language, fileName, offset, triggerReason) =>
            JSON.stringify(
                fileNameIsLib(fileName) ? null : (workerFor(language).service.getSignatureHelpItems(fileName, offset, { triggerReason }) ?? null),
            ),
        quickInfo: (language, fileName, offset) =>
            JSON.stringify(fileNameIsLib(fileName) ? null : (workerFor(language).service.getQuickInfoAtPosition(fileName, offset) ?? null)),
        documentHighlights: (language, fileName, offset) =>
            JSON.stringify(
                fileNameIsLib(fileName) ? null : (workerFor(language).service.getDocumentHighlights(fileName, offset, [fileName]) ?? null),
            ),
        definition: (language, fileName, offset) =>
            JSON.stringify(fileNameIsLib(fileName) ? null : (workerFor(language).service.getDefinitionAtPosition(fileName, offset) ?? null)),
        references: (language, fileName, offset) =>
            JSON.stringify(fileNameIsLib(fileName) ? null : (workerFor(language).service.getReferencesAtPosition(fileName, offset) ?? null)),
        formatRange: (language, fileName, start, end, tabSize, insertSpaces) =>
            JSON.stringify(
                fileNameIsLib(fileName)
                    ? []
                    : workerFor(language).service.getFormattingEditsForRange(fileName, start, end, convertOptions(tabSize, insertSpaces)),
            ),
        formatOnType: (language, fileName, offset, character, tabSize, insertSpaces) =>
            JSON.stringify(
                fileNameIsLib(fileName)
                    ? []
                    : workerFor(language).service.getFormattingEditsAfterKeystroke(
                          fileName,
                          offset,
                          character,
                          convertOptions(tabSize, insertSpaces),
                      ),
            ),
        renameInfo: (language, fileName, offset) =>
            JSON.stringify(fileNameIsLib(fileName) ? RENAME_IN_LIB : workerFor(language).service.getRenameInfo(fileName, offset, RENAME_OPTIONS)),
        renameLocations: (language, fileName, offset) =>
            JSON.stringify(
                fileNameIsLib(fileName) ? null : (workerFor(language).service.findRenameLocations(fileName, offset, false, false, false) ?? null),
            ),
        codeFixes: (language, fileName, start, end, errorCodes, tabSize, insertSpaces) => {
            if (fileNameIsLib(fileName)) {
                return '[]'
            }
            try {
                return JSON.stringify(
                    workerFor(language).service.getCodeFixesAtPosition(
                        fileName,
                        start,
                        end,
                        errorCodes,
                        convertOptions(tabSize, insertSpaces),
                        CODE_FIX_PREFERENCES,
                    ),
                )
            } catch {
                return '[]'
            }
        },
        inlayHints: (language, fileName, start, end) => {
            if (fileNameIsLib(fileName)) {
                return '[]'
            }
            try {
                return JSON.stringify(
                    workerFor(language).service.provideInlayHints(fileName, { start, length: end - start }, INLAY_HINTS_PREFERENCES),
                )
            } catch {
                return '[]'
            }
        },
    }
})()

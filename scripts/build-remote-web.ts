import { copyFile, mkdir, readdir, readFile, rm, stat, writeFile } from 'node:fs/promises'
import { isAbsolute, join, resolve } from 'node:path'

const REPO_ROOT = join(import.meta.dir, '..')
const REMOTE_WEB_DIR = join(REPO_ROOT, 'native', 'taide-remote-web')
const REMOTE_WEB_MANIFEST_PATH = join(REMOTE_WEB_DIR, 'Cargo.toml')
const REMOTE_WEB_LOCK_PATH = join(REMOTE_WEB_DIR, 'Cargo.lock')
const STATIC_SOURCE_DIR = join(REMOTE_WEB_DIR, 'web')
const DEFAULT_TARGET_DIR = join(REPO_ROOT, 'experiments', 'native-shell-spike', 'target')
const OUT_DIRECTORY_NAME = 'remote-public'
const BUNDLE_MANIFEST_NAME = 'bundle-manifest.json'
const BUNDLE_FORMAT = 'taide-rust-remote-v1'
const WASM_TARGET = 'wasm32-unknown-unknown'
const WASM_CRATE_NAME = 'taide_remote_web'
const WASM_BINDGEN_FEATURE = 'web-entry'
const TOOLS_DIRECTORY_NAME = 'tools'
const WASM_BINDGEN_TOOL_PREFIX = 'wasm-bindgen-'
const WASM_BINDGEN_BIN_NAME = 'wasm-bindgen'
const INDEX_DOCUMENT = 'index.html'
const WASM_HEADER = Uint8Array.from([0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00])
const PAYLOAD_LIMIT_BYTES = 64 * 1024 * 1024
const MANIFEST_LIMIT_BYTES = 64 * 1024
const ASSET_LIMIT_COUNT = 1024
const ALLOWED_EXTENSIONS = new Set(['html', 'htm', 'js', 'mjs', 'json', 'wasm', 'woff', 'woff2', 'ttf', 'otf'])
const TARGET_DIR_FLAG = '--target-dir'
const OUT_FLAG = '--out'
const VERIFY_DIR_FLAG = '--verify-dir'

const STEP_EXIT_CODE = {
    arguments: 2,
    lock: 10,
    'cli-missing': 11,
    'cli-version': 12,
    build: 13,
    bindgen: 14,
    assets: 15,
    manifest: 16,
    verify: 17,
} as const

type Step = keyof typeof STEP_EXIT_CODE

type Options = { kind: 'build'; targetDir: string; out: string } | { kind: 'verify'; directory: string }

const fail = (step: Step, detail: string): never => {
    console.error(`build-remote-web: ${step} failed: ${detail}`)
    process.exit(STEP_EXIT_CODE[step])
}

const describeError = (error: unknown) => (error instanceof Error ? error.message : String(error))

const isMissingPath = (error: unknown) => error instanceof Error && 'code' in error && error.code === 'ENOENT'

const pathExists = async (path: string) => {
    try {
        await stat(path)
        return true
    } catch (error) {
        if (isMissingPath(error)) return false
        throw error
    }
}

const parseArguments = (args: string[]): Options => {
    let targetDir: string | undefined
    let out: string | undefined
    let verifyDir: string | undefined
    for (let index = 0; index < args.length; index += 2) {
        const flag = args[index]
        const value = args[index + 1]
        if (!value || !isAbsolute(value)) {
            fail(
                'arguments',
                `usage: bun scripts/build-remote-web.ts [${TARGET_DIR_FLAG} <absolute cargo target dir>] [${OUT_FLAG} <absolute output dir>] | [${VERIFY_DIR_FLAG} <absolute output dir>]`,
            )
        }
        if (flag === VERIFY_DIR_FLAG) {
            verifyDir = resolve(value)
        } else if (flag === TARGET_DIR_FLAG) {
            targetDir = resolve(value)
        } else if (flag === OUT_FLAG) {
            out = resolve(value)
        } else {
            fail('arguments', `unknown argument: ${flag}`)
        }
    }
    if (verifyDir) {
        if (targetDir || out) fail('arguments', `${VERIFY_DIR_FLAG} cannot be combined with ${TARGET_DIR_FLAG} or ${OUT_FLAG}`)
        return { kind: 'verify', directory: verifyDir }
    }
    const resolvedTargetDir = targetDir ?? DEFAULT_TARGET_DIR
    const resolvedOut = out ?? join(resolvedTargetDir, OUT_DIRECTORY_NAME)
    const isWithin = (parent: string, path: string) => {
        if (path === parent) return true
        const prefix = parent.endsWith('/') ? parent : `${parent}/`
        return path.startsWith(prefix)
    }
    if ([REPO_ROOT, REMOTE_WEB_DIR, STATIC_SOURCE_DIR].some((path) => isWithin(resolvedOut, path))) {
        fail('arguments', `${OUT_FLAG} must not contain the repository or the static source directory: ${resolvedOut}`)
    }
    if (isWithin(resolvedOut, resolvedTargetDir)) {
        fail('arguments', `${OUT_FLAG} must not contain or equal ${TARGET_DIR_FLAG}: ${resolvedOut}`)
    }
    if (isWithin(REPO_ROOT, resolvedOut) && !isWithin(resolvedTargetDir, resolvedOut)) {
        fail('arguments', `${OUT_FLAG} inside the repository must stay under ${TARGET_DIR_FLAG}: ${resolvedOut}`)
    }
    return { kind: 'build', targetDir: resolvedTargetDir, out: resolvedOut }
}

const readLockedWasmBindgenVersion = async () => {
    const lock = await readFile(REMOTE_WEB_LOCK_PATH, 'utf8').catch((error: unknown) =>
        fail('lock', `cannot read ${REMOTE_WEB_LOCK_PATH}: ${describeError(error)}`),
    )
    const match = lock.match(/\[\[package\]\]\r?\nname = "wasm-bindgen"\r?\nversion = "([^"]+)"/)
    if (!match) fail('lock', `cannot find wasm-bindgen in ${REMOTE_WEB_LOCK_PATH}`)
    return match[1]
}

const wasmBindgenToolRoot = (targetDir: string, version: string) => join(targetDir, TOOLS_DIRECTORY_NAME, `${WASM_BINDGEN_TOOL_PREFIX}${version}`)

const resolveWasmBindgen = async (targetDir: string) => {
    const version = await readLockedWasmBindgenVersion()
    const binary = join(wasmBindgenToolRoot(targetDir, version), 'bin', WASM_BINDGEN_BIN_NAME)
    if (!(await pathExists(binary))) {
        fail(
            'cli-missing',
            `${binary} is missing. install it with: cargo install wasm-bindgen-cli --version =${version} --locked --root ${wasmBindgenToolRoot(targetDir, version)}`,
        )
    }
    let output: string
    try {
        const result = Bun.spawnSync({ cmd: [binary, '--version'], cwd: REPO_ROOT, stdout: 'pipe', stderr: 'pipe' })
        if (!result.success) fail('cli-missing', `${binary} --version exited with code ${result.exitCode}`)
        output = result.stdout.toString()
    } catch (error) {
        fail('cli-missing', `${binary} could not run: ${describeError(error)}`)
    }
    const reported = output.trim().split(/\s+/)[1]
    if (reported !== version) {
        fail('cli-version', `${binary} reports ${reported ?? 'no version'}, Cargo.lock requires ${version}`)
    }
    return binary
}

const buildWasm = (targetDir: string) => {
    const command = [
        'cargo',
        'build',
        '--release',
        '--manifest-path',
        REMOTE_WEB_MANIFEST_PATH,
        '--target',
        WASM_TARGET,
        '--lib',
        '--features',
        WASM_BINDGEN_FEATURE,
        '--locked',
        '--offline',
        '--target-dir',
        targetDir,
    ]
    let result: ReturnType<typeof Bun.spawnSync>
    try {
        result = Bun.spawnSync({ cmd: command, cwd: REPO_ROOT, stdout: 'inherit', stderr: 'inherit' })
    } catch (error) {
        fail('build', `${command.join(' ')} could not run: ${describeError(error)}`)
    }
    if (!result.success) fail('build', `${command.join(' ')} exited with code ${result.exitCode}`)
    return join(targetDir, WASM_TARGET, 'release', `${WASM_CRATE_NAME}.wasm`)
}

const runWasmBindgen = (binary: string, wasmPath: string, out: string) => {
    const command = [binary, '--target', 'web', '--no-typescript', '--out-name', WASM_CRATE_NAME, '--out-dir', out, wasmPath]
    let result: ReturnType<typeof Bun.spawnSync>
    try {
        result = Bun.spawnSync({ cmd: command, cwd: REPO_ROOT, stdout: 'pipe', stderr: 'pipe' })
    } catch (error) {
        fail('bindgen', `${command.join(' ')} could not run: ${describeError(error)}`)
    }
    if (!result.success) {
        fail('bindgen', `${command.join(' ')} exited with code ${result.exitCode}\n${result.stderr.toString()}`)
    }
}

const copyStaticFiles = async (source: string, destination: string) => {
    await mkdir(destination, { recursive: true })
    const entries = await readdir(source, { withFileTypes: true })
    for (const entry of entries) {
        const from = join(source, entry.name)
        const to = join(destination, entry.name)
        if (entry.isDirectory()) {
            await copyStaticFiles(from, to)
        } else if (entry.isFile()) {
            await copyFile(from, to)
        } else {
            fail('assets', `unsupported static asset: ${from}`)
        }
    }
}

const listFiles = async (root: string, prefix = ''): Promise<string[]> => {
    const entries = await readdir(join(root, prefix), { withFileTypes: true })
    const files: string[] = []
    for (const entry of entries) {
        const name = prefix === '' ? entry.name : `${prefix}/${entry.name}`
        if (entry.isDirectory()) {
            files.push(...(await listFiles(root, name)))
        } else if (entry.isFile()) {
            files.push(name)
        } else {
            fail('verify', `unsupported output entry: ${name}`)
        }
    }
    return files
}

const writeBundleManifest = async (out: string, entryWasm: string) => {
    const files = (await listFiles(out)).toSorted()
    const manifest = { format: BUNDLE_FORMAT, entryWasm, files }
    try {
        await writeFile(join(out, BUNDLE_MANIFEST_NAME), `${JSON.stringify(manifest, null, 2)}\n`)
    } catch (error) {
        fail('manifest', `cannot write ${BUNDLE_MANIFEST_NAME}: ${describeError(error)}`)
    }
}

const isRecord = (value: unknown): value is Record<string, unknown> => typeof value === 'object' && value !== null && !Array.isArray(value)

const isBundleManifest = (value: unknown): value is { format: string; entryWasm: string; files: string[] } => {
    if (!isRecord(value)) return false
    const keys = Object.keys(value).toSorted()
    if (keys.length !== 3 || keys[0] !== 'entryWasm' || keys[1] !== 'files' || keys[2] !== 'format') return false
    if (typeof value.format !== 'string' || typeof value.entryWasm !== 'string' || !Array.isArray(value.files)) return false
    return value.files.every((file): file is string => typeof file === 'string')
}

const isValidPublicName = (name: string) => {
    if (name.includes('\0') || name.includes('\\') || name.includes(':') || name.includes('?') || name.includes('#')) return false
    return name.split('/').every((part) => {
        const lowered = part.toLowerCase()
        return part !== '' && !part.startsWith('.') && lowered !== 'secrets' && !lowered.startsWith('id_rsa') && !lowered.startsWith('id_ed25519')
    })
}

const extensionOf = (name: string) => (name.includes('.') ? name.slice(name.lastIndexOf('.') + 1).toLowerCase() : '')

const verifyAssets = async (root: string) => {
    let rawManifest: string
    try {
        rawManifest = await readFile(join(root, BUNDLE_MANIFEST_NAME), 'utf8')
    } catch (error) {
        fail('verify', `cannot read ${BUNDLE_MANIFEST_NAME} under ${root}: ${describeError(error)}`)
    }
    if (Buffer.byteLength(rawManifest) > MANIFEST_LIMIT_BYTES) fail('verify', `manifest exceeds ${MANIFEST_LIMIT_BYTES} bytes`)
    let parsed: unknown
    try {
        parsed = JSON.parse(rawManifest)
    } catch (error) {
        fail('verify', `${BUNDLE_MANIFEST_NAME} is not valid JSON: ${describeError(error)}`)
    }
    if (!isBundleManifest(parsed)) fail('verify', `${BUNDLE_MANIFEST_NAME} has an invalid shape`)
    const manifest = parsed
    if (manifest.format !== BUNDLE_FORMAT) fail('verify', `manifest format is ${manifest.format}, expected ${BUNDLE_FORMAT}`)
    if (!manifest.entryWasm.endsWith('.wasm')) fail('verify', `entryWasm is not a wasm file: ${manifest.entryWasm}`)
    if (!manifest.files.includes(manifest.entryWasm)) fail('verify', 'manifest files do not contain entryWasm')
    if (manifest.files.includes(BUNDLE_MANIFEST_NAME)) fail('verify', 'manifest files must not contain the manifest itself')
    if (!manifest.files.includes(INDEX_DOCUMENT)) fail('verify', `manifest files must contain ${INDEX_DOCUMENT}`)
    if (manifest.files.length > ASSET_LIMIT_COUNT) fail('verify', `manifest has ${manifest.files.length} files, limit is ${ASSET_LIMIT_COUNT}`)
    const names = new Set<string>()
    for (const name of manifest.files) {
        if (!isValidPublicName(name)) fail('verify', `manifest contains an invalid public name: ${name}`)
        if (names.has(name)) fail('verify', `manifest contains a duplicate name: ${name}`)
        names.add(name)
    }
    const onDisk = (await listFiles(root)).toSorted()
    const expected = [...manifest.files, BUNDLE_MANIFEST_NAME].toSorted()
    if (onDisk.length !== expected.length || onDisk.some((name, index) => name !== expected[index])) {
        fail('verify', `output directory files do not match the manifest: ${onDisk.join(', ')}`)
    }
    let totalBytes = 0
    let entryBytes = 0
    for (const name of manifest.files) {
        const path = join(root, name)
        let size: number
        try {
            const info = await stat(path)
            if (!info.isFile()) fail('verify', `manifest entry is not a file: ${name}`)
            size = info.size
        } catch (error) {
            fail('verify', `cannot read ${name}: ${describeError(error)}`)
        }
        if (!ALLOWED_EXTENSIONS.has(extensionOf(name))) fail('verify', `unsupported asset extension: ${name}`)
        totalBytes += size
        if (totalBytes > PAYLOAD_LIMIT_BYTES) fail('verify', `asset payload exceeds ${PAYLOAD_LIMIT_BYTES} bytes`)
        if (name === manifest.entryWasm) entryBytes = size
    }
    let entryHeader: Uint8Array
    try {
        entryHeader = (await readFile(join(root, manifest.entryWasm))).subarray(0, WASM_HEADER.length)
    } catch (error) {
        fail('verify', `cannot read ${manifest.entryWasm}: ${describeError(error)}`)
    }
    if (entryHeader.length !== WASM_HEADER.length || WASM_HEADER.some((byte, index) => entryHeader[index] !== byte)) {
        fail('verify', `${manifest.entryWasm} is not a WebAssembly module`)
    }
    return { entryBytes, totalBytes, fileCount: manifest.files.length }
}

const build = async (targetDir: string, out: string) => {
    const wasmBindgen = await resolveWasmBindgen(targetDir)
    const wasmPath = buildWasm(targetDir)
    if (!(await pathExists(wasmPath))) fail('build', `cargo build did not produce ${wasmPath}`)
    await rm(out, { recursive: true, force: true })
    await mkdir(out, { recursive: true })
    runWasmBindgen(wasmBindgen, wasmPath, out)
    try {
        await copyStaticFiles(STATIC_SOURCE_DIR, out)
    } catch (error) {
        fail('assets', `cannot copy ${STATIC_SOURCE_DIR}: ${describeError(error)}`)
    }
    await writeBundleManifest(out, `${WASM_CRATE_NAME}_bg.wasm`)
    return verifyAssets(out)
}

const main = async () => {
    const options = parseArguments(process.argv.slice(2))
    if (options.kind === 'verify') {
        const summary = await verifyAssets(options.directory)
        console.log(`build-remote-web: verified ${options.directory}`)
        console.log(`build-remote-web: wasm ${summary.entryBytes} bytes, assets ${summary.totalBytes} bytes in ${summary.fileCount} files`)
        return
    }
    const summary = await build(options.targetDir, options.out)
    console.log(`build-remote-web: wrote ${options.out}`)
    console.log(
        `build-remote-web: wasm ${summary.entryBytes} bytes, assets ${summary.totalBytes} bytes in ${summary.fileCount} files, limit ${PAYLOAD_LIMIT_BYTES} bytes`,
    )
}

await main()

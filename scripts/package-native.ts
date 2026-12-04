import { chmod, copyFile, mkdir, readdir, readFile, rm, stat, writeFile } from 'node:fs/promises'
import { isAbsolute, join } from 'node:path'

const REPO_ROOT = join(import.meta.dir, '..')
const ROOT_MANIFEST_PATH = join(REPO_ROOT, 'Cargo.toml')
const NATIVE_APP_DIR = join(REPO_ROOT, 'native', 'taide-native-app')
const NATIVE_MANIFEST_PATH = join(NATIVE_APP_DIR, 'Cargo.toml')
const BUNDLE_RESOURCES_DIR = join(NATIVE_APP_DIR, 'resources', 'bundle')
const ICON_FILE_NAME = 'icon.icns'
const ICON_PATH = join(BUNDLE_RESOURCES_DIR, ICON_FILE_NAME)
const ENTITLEMENTS_PATH = join(BUNDLE_RESOURCES_DIR, 'entitlements.plist')
const SPIKE_TARGET_DIR = join(REPO_ROOT, 'experiments', 'native-shell-spike', 'target')
const BUNDLE_PATH = join(SPIKE_TARGET_DIR, 'native-bundle', 'TAIDE.app')
const CONTENTS_DIR = join(BUNDLE_PATH, 'Contents')
const MACOS_DIR = join(CONTENTS_DIR, 'MacOS')
const RESOURCES_DIR = join(CONTENTS_DIR, 'Resources')
const REMOTE_PUBLIC_DIRECTORY = 'remote-public'
const REMOTE_PUBLIC_PATH = join(RESOURCES_DIR, REMOTE_PUBLIC_DIRECTORY)
const BUNDLE_MANIFEST_NAME = 'bundle-manifest.json'
const BUNDLE_MANIFEST_PATH = join(REMOTE_PUBLIC_PATH, BUNDLE_MANIFEST_NAME)
const REMOTE_ASSETS_SCRIPT = join(import.meta.dir, 'build-remote-web.ts')
const INFO_PLIST_PATH = join(CONTENTS_DIR, 'Info.plist')
const TARGET_DIR_FLAG = '--target-dir'
const RELEASE_DIR_NAME = 'release'
const APP_BIN_NAME = 'taide-native-app'
const CLI_PACKAGE_NAME = 'taide-cli'
const CLI_BIN_NAME = 'taide-cli'
const PRODUCT_NAME = 'TAIDE'
const BUNDLE_EXECUTABLE_NAME = 'TAIDE'
const BUNDLE_IDENTIFIER = 'net.gumyo.taide'
const MINIMUM_SYSTEM_VERSION = '10.13'
const BUNDLE_EXECUTABLE_PATH = join(MACOS_DIR, BUNDLE_EXECUTABLE_NAME)
const CLI_SIDECAR_PATH = join(MACOS_DIR, CLI_BIN_NAME)
const EXPECTED_MACOS_ENTRIES = [BUNDLE_EXECUTABLE_NAME, CLI_BIN_NAME].toSorted()
const EXECUTABLE_MODE = 0o755
const EXECUTE_PERMISSION_BITS = 0o111
const PACKAGE_VERSION_PATTERN = /^\[package\][^[]*?^version\s*=\s*"([^"]+)"/m
const NON_SYSTEM_LINKAGE_PATTERN = /\/opt\/homebrew|\/usr\/local/
const HARDENED_RUNTIME_FLAG_PATTERN = /flags=0x[0-9a-f]+\([^)]*\bruntime\b[^)]*\)/
const JIT_ENTITLEMENT = 'com.apple.security.cs.allow-jit'
const SIGNING_IDENTITY = process.env.APPLE_SIGNING_IDENTITY || '-'
const HTML_HELPER_FLAG = '--html-preview-helper'
const HTML_HELPER_REQUEST_MAGIC = 'THP1'
const HTML_HELPER_REPLY_MAGIC = 'THT1'
const HTML_HELPER_LENGTH_BYTES = 4
const HTML_HELPER_SOURCE = 'taide-preview://localhost/package-smoke/index.html'
const HTML_HELPER_DOCUMENT = '<p>package smoke</p>'
const HTML_HELPER_REPLY_PREFIX = '<!doctype html>'
const CLI_USAGE_EXIT_CODE = 1
const CLI_USAGE_MARKER = 'usage: taide'
const PLIST_HEADER =
    '<?xml version="1.0" encoding="UTF-8"?>\n<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">'

const STEP_EXIT_CODE = {
    arguments: 2,
    preflight: 10,
    'build-app': 11,
    'build-cli': 12,
    assemble: 13,
    sign: 14,
    'verify-signature': 15,
    'verify-linkage': 16,
    'verify-contents': 17,
    'smoke-run': 18,
    'remote-assets': 19,
} as const

type Step = keyof typeof STEP_EXIT_CODE

const fail = (step: Step, detail: string) => {
    console.error(`package-native: ${step} failed: ${detail}`)
    process.exit(STEP_EXIT_CODE[step])
}

const describeError = (error: unknown) => (error instanceof Error ? error.message : String(error))

const runInherited = (step: Step, command: string[]) => {
    const result = Bun.spawnSync({ cmd: command, cwd: REPO_ROOT, stdout: 'inherit', stderr: 'inherit' })
    if (!result.success) fail(step, `${command.join(' ')} exited with code ${result.exitCode}`)
}

const capture = (command: string[], stdin?: Uint8Array) => {
    const result = Bun.spawnSync({ cmd: command, cwd: REPO_ROOT, stdin, stdout: 'pipe', stderr: 'pipe' })
    return { isSuccess: result.success, exitCode: result.exitCode, stdout: result.stdout, stderr: result.stderr.toString() }
}

const captureSuccess = (step: Step, command: string[]) => {
    const result = capture(command)
    if (!result.isSuccess) fail(step, `${command.join(' ')} exited with code ${result.exitCode}\n${result.stderr}`)
    return result
}

const parseTargetDir = (args: string[]) => {
    if (args.length === 0) return SPIKE_TARGET_DIR
    const [flag, value] = args
    if (args.length !== 2 || flag !== TARGET_DIR_FLAG || !value || !isAbsolute(value)) {
        fail('arguments', `usage: bun scripts/package-native.ts [${TARGET_DIR_FLAG} <absolute cargo target dir>]`)
    }
    return value
}

const cargoBuild = (step: Step, manifestPath: string, selection: string[], targetDir: string) =>
    runInherited(step, [
        'cargo',
        'build',
        '--release',
        '--manifest-path',
        manifestPath,
        ...selection,
        '--locked',
        '--offline',
        '--target-dir',
        targetDir,
    ])

const createInfoPlist = (version: string) => {
    const entries = Object.entries({
        CFBundleDevelopmentRegion: 'English',
        CFBundleDisplayName: PRODUCT_NAME,
        CFBundleExecutable: BUNDLE_EXECUTABLE_NAME,
        CFBundleIconFile: ICON_FILE_NAME,
        CFBundleIdentifier: BUNDLE_IDENTIFIER,
        CFBundleInfoDictionaryVersion: '6.0',
        CFBundleName: PRODUCT_NAME,
        CFBundlePackageType: 'APPL',
        CFBundleShortVersionString: version,
        CFBundleVersion: version,
        CSResourcesFileMapped: true,
        LSMinimumSystemVersion: MINIMUM_SYSTEM_VERSION,
        LSRequiresCarbon: true,
        NSHighResolutionCapable: true,
    })
    const body = entries
        .map(([key, value]) => `    <key>${key}</key>\n    ${typeof value === 'boolean' ? `<${value}/>` : `<string>${value}</string>`}`)
        .join('\n')
    return `${PLIST_HEADER}\n<plist version="1.0">\n<dict>\n${body}\n</dict>\n</plist>\n`
}

const assembleBundle = async (releaseDir: string, version: string) => {
    await rm(BUNDLE_PATH, { recursive: true, force: true })
    await mkdir(MACOS_DIR, { recursive: true })
    await mkdir(RESOURCES_DIR, { recursive: true })
    const executables = [
        [join(releaseDir, APP_BIN_NAME), BUNDLE_EXECUTABLE_PATH],
        [join(releaseDir, CLI_BIN_NAME), CLI_SIDECAR_PATH],
    ] as const
    await Promise.all(
        executables.map(async ([source, destination]) => {
            await copyFile(source, destination)
            await chmod(destination, EXECUTABLE_MODE)
        }),
    )
    await copyFile(ICON_PATH, join(RESOURCES_DIR, ICON_FILE_NAME))
    await writeFile(INFO_PLIST_PATH, createInfoPlist(version))
}

const copyDirectory = async (source: string, destination: string) => {
    await mkdir(destination, { recursive: true })
    const entries = await readdir(source, { withFileTypes: true })
    for (const entry of entries) {
        const from = join(source, entry.name)
        const to = join(destination, entry.name)
        if (entry.isDirectory()) {
            await copyDirectory(from, to)
        } else {
            await copyFile(from, to)
        }
    }
}

const verifyRemotePublic = async () => {
    let manifest: unknown
    try {
        manifest = JSON.parse(await readFile(BUNDLE_MANIFEST_PATH, 'utf8'))
    } catch (error) {
        fail('verify-contents', `cannot read ${BUNDLE_MANIFEST_PATH}: ${describeError(error)}`)
    }
    if (
        typeof manifest !== 'object' ||
        manifest === null ||
        !('files' in manifest) ||
        !Array.isArray(manifest.files) ||
        !manifest.files.every((file): file is string => typeof file === 'string')
    ) {
        fail('verify-contents', `${BUNDLE_MANIFEST_NAME} has an invalid files list`)
    }
    const missing: string[] = []
    for (const file of manifest.files) {
        try {
            await stat(join(REMOTE_PUBLIC_PATH, file))
        } catch {
            missing.push(file)
        }
    }
    if (missing.length > 0) {
        fail('verify-contents', `${REMOTE_PUBLIC_DIRECTORY} is missing ${missing.join(', ')}`)
    }
}

const listMacosExecutables = async () => {
    const names = await readdir(MACOS_DIR)
    const entries = await Promise.all(names.map(async (name) => ({ name, mode: (await stat(join(MACOS_DIR, name))).mode })))
    return entries.filter(({ mode }) => (mode & EXECUTE_PERMISSION_BITS) !== 0).map(({ name }) => join(MACOS_DIR, name))
}

const lengthBytes = (length: number) => {
    const bytes = Buffer.alloc(HTML_HELPER_LENGTH_BYTES)
    bytes.writeUInt32LE(length)
    return bytes
}

const readBundleVersion = async () => {
    try {
        return PACKAGE_VERSION_PATTERN.exec(await readFile(NATIVE_MANIFEST_PATH, 'utf8'))?.[1]
    } catch (error) {
        fail('preflight', describeError(error))
    }
}

const main = async () => {
    const targetDir = parseTargetDir(process.argv.slice(2))
    if (process.platform !== 'darwin') fail('preflight', `macOS is required, found ${process.platform}`)
    const version = await readBundleVersion()
    if (!version) return fail('preflight', `no [package] version in ${NATIVE_MANIFEST_PATH}`)

    cargoBuild('build-app', NATIVE_MANIFEST_PATH, ['--bin', APP_BIN_NAME], targetDir)
    cargoBuild('build-cli', ROOT_MANIFEST_PATH, ['-p', CLI_PACKAGE_NAME], targetDir)

    try {
        await assembleBundle(join(targetDir, RELEASE_DIR_NAME), version)
    } catch (error) {
        fail('assemble', describeError(error))
    }
    captureSuccess('assemble', ['plutil', '-lint', INFO_PLIST_PATH])
    runInherited('remote-assets', ['bun', REMOTE_ASSETS_SCRIPT, TARGET_DIR_FLAG, targetDir])
    try {
        await copyDirectory(join(targetDir, REMOTE_PUBLIC_DIRECTORY), REMOTE_PUBLIC_PATH)
    } catch (error) {
        fail('remote-assets', describeError(error))
    }

    captureSuccess('sign', ['codesign', '--force', '--sign', SIGNING_IDENTITY, '--options', 'runtime', CLI_SIDECAR_PATH])
    captureSuccess('sign', [
        'codesign',
        '--force',
        '--sign',
        SIGNING_IDENTITY,
        '--options',
        'runtime',
        '--entitlements',
        ENTITLEMENTS_PATH,
        BUNDLE_PATH,
    ])

    captureSuccess('verify-signature', ['codesign', '--verify', '--deep', '--strict', '--verbose=2', BUNDLE_PATH])
    for (const signed of [BUNDLE_PATH, CLI_SIDECAR_PATH]) {
        const details = captureSuccess('verify-signature', ['codesign', '--display', '--verbose=2', signed]).stderr
        if (!HARDENED_RUNTIME_FLAG_PATTERN.test(details)) fail('verify-signature', `${signed} is not signed with the hardened runtime\n${details}`)
    }
    const entitlements = captureSuccess('verify-signature', ['codesign', '--display', '--entitlements', '-', '--xml', BUNDLE_PATH]).stdout.toString()
    if (!entitlements.includes(JIT_ENTITLEMENT)) fail('verify-signature', `${BUNDLE_PATH} lacks ${JIT_ENTITLEMENT}`)

    const executables = await listMacosExecutables()
    const linkedOutsideSystem = executables.filter((executable) =>
        NON_SYSTEM_LINKAGE_PATTERN.test(captureSuccess('verify-linkage', ['otool', '-L', executable]).stdout.toString()),
    )
    if (linkedOutsideSystem.length > 0) fail('verify-linkage', `non-system dylib linkage in ${linkedOutsideSystem.join(', ')}`)

    const macosEntries = (await readdir(MACOS_DIR)).toSorted()
    if (macosEntries.join('\n') !== EXPECTED_MACOS_ENTRIES.join('\n')) {
        fail('verify-contents', `Contents/MacOS holds ${macosEntries.join(', ')}, expected ${EXPECTED_MACOS_ENTRIES.join(', ')}`)
    }
    if (!(await readdir(RESOURCES_DIR)).includes(ICON_FILE_NAME)) fail('verify-contents', `Contents/Resources lacks ${ICON_FILE_NAME}`)
    await verifyRemotePublic()

    const source = Buffer.from(HTML_HELPER_SOURCE)
    const document = Buffer.from(HTML_HELPER_DOCUMENT)
    const request = Buffer.concat([
        Buffer.from(HTML_HELPER_REQUEST_MAGIC),
        lengthBytes(source.length),
        lengthBytes(document.length),
        source,
        document,
    ])
    const reply = capture([BUNDLE_EXECUTABLE_PATH, HTML_HELPER_FLAG], request)
    const replyHeaderBytes = HTML_HELPER_REPLY_MAGIC.length + HTML_HELPER_LENGTH_BYTES
    const replyBody = reply.stdout.subarray(replyHeaderBytes)
    const isHelperReplyValid =
        reply.isSuccess &&
        reply.stdout.length >= replyHeaderBytes &&
        reply.stdout.subarray(0, HTML_HELPER_REPLY_MAGIC.length).toString() === HTML_HELPER_REPLY_MAGIC &&
        reply.stdout.readUInt32LE(HTML_HELPER_REPLY_MAGIC.length) === replyBody.length &&
        replyBody.toString().startsWith(HTML_HELPER_REPLY_PREFIX)
    if (!isHelperReplyValid) fail('smoke-run', `${BUNDLE_EXECUTABLE_NAME} ${HTML_HELPER_FLAG} exited with code ${reply.exitCode}\n${reply.stderr}`)
    const usage = capture([CLI_SIDECAR_PATH])
    if (usage.exitCode !== CLI_USAGE_EXIT_CODE || !usage.stderr.includes(CLI_USAGE_MARKER)) {
        fail('smoke-run', `${CLI_BIN_NAME} without arguments exited with code ${usage.exitCode}\n${usage.stderr}`)
    }

    console.log(`package-native: ${BUNDLE_PATH} (version ${version}, signed with ${SIGNING_IDENTITY}, verified)`)
}

await main()

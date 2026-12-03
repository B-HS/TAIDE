import { readFileSync, readdirSync } from 'node:fs'
import { join } from 'node:path'

const REPO_ROOT = join(import.meta.dir, '..', '..')
const POLICY_PATH = join(REPO_ROOT, 'crates', 'taide-remote', 'src', 'command-policy.rs')
const NATIVE_SRC = join(REPO_ROOT, 'native', 'taide-native-app', 'src')
const REMOTE_WEB_SRC = join(REPO_ROOT, 'native', 'taide-remote-web', 'src')
const UI_SETTINGS_RESOURCES = join(REPO_ROOT, 'native', 'taide-native-ui', 'src', 'settings-resources.rs')
const RAW_ONLY_COMMAND = 'file_read_raw'
const CHANNEL_COMMANDS = ['search_run', 'pty_spawn', 'pty_attach', 'lsp_spawn']

const AREA_ORDER = ['shell', 'editor', 'explorer-search', 'git', 'terminal-agent', 'settings', 'commands-ui', 'preview']

const AREA_RULES = [
    ['preview', /^file_read_raw$/],
    ['terminal-agent', /^(pty_|terminal_|shell_profiles$|resolve_terminal_path$|detect_tasks$|layout_set_terminal_session$|agent_|ide_)/],
    ['git', /^(git_|ai_commit_message$)/],
    ['explorer-search', /^(tree_|search_|file_(create|rename|delete|copy)$|layout_apply_path_change$)/],
    [
        'editor',
        /^(file_(open|save)$|file_.*mirror|layout_(set_dirty|set_view_state|open_untitled|convert_untitled)$|lsp_(spawn|send|stop|restart|confirm_reinitialize|report_reinitialize_failure|sessions|resolve_root)$|ai_(inline_complete|inline_edit|request_cancel)$|plugin_read_grammar$)/,
    ],
    ['commands-ui', /^locale_/],
    [
        'settings',
        /^(settings_|theme_(list|get|save|delete)$|snippet_|font_list$|sync_|remote_|ai_(token_status|list_models)$|plugin_(list|reload)$|lsp_(detect_servers|install_cancel)$|app_file_)/,
    ],
    ['shell', /^(app_get_info$|project_|shell_slot_close$|session_|layout_|system_usage_|theme_get_current$)/],
]

const read = (path) => readFileSync(path, 'utf8')

const sliceBetween = (text, start, end) => {
    const from = text.indexOf(start)
    if (from < 0) throw new Error(`missing ${start}`)
    const to = text.indexOf(end, from + start.length)
    if (to < 0) throw new Error(`missing ${end} after ${start}`)
    return text.slice(from + start.length, to)
}

const quoted = (text) => [...text.matchAll(/"([a-z0-9_]+)"/g)].map((match) => match[1])

const policy = read(POLICY_PATH)
const allowed = quoted(sliceBetween(policy, 'pub const REMOTE_ALLOWED_COMMANDS: &[&str] = &[', '];'))
const deniedBlock = sliceBetween(policy, 'pub const REMOTE_DENIED_COMMANDS: &[RemoteDeniedCommandEntry] = &[', '];')
const denied = [...deniedBlock.matchAll(/"([a-z0-9_]+)",\s*RemoteDenialPolicy::([A-Za-z]+)/g)].map((match) => ({ name: match[1], policy: match[2] }))

const serverModule = new Map()
for (const file of readdirSync(NATIVE_SRC).filter((name) => name.startsWith('remote-') && !name.endsWith('-tests.rs'))) {
    const text = read(join(NATIVE_SRC, file))
    const match = /pub const (?:JSON_)?COMMANDS: &\[&str\] = &\[([^\]]*)\]/s.exec(text)
    if (!match) continue
    for (const name of quoted(match[1])) serverModule.set(name, file)
}
serverModule.set(RAW_ONLY_COMMAND, 'remote-files.rs (raw)')

const remoteWebUses = new Map()
const recordUse = (name, where) => remoteWebUses.set(name, [...(remoteWebUses.get(name) ?? []), where])
for (const file of readdirSync(REMOTE_WEB_SRC)) {
    for (const name of quoted(read(join(REMOTE_WEB_SRC, file)))) {
        if (allowed.includes(name) || denied.some((entry) => entry.name === name)) recordUse(name, file)
    }
}
for (const name of quoted(read(UI_SETTINGS_RESOURCES))) {
    if (allowed.includes(name)) recordUse(name, 'taide-native-ui settings-resources.rs (via remote-web settings-resources.rs)')
}

const areaOf = (name) => AREA_RULES.find(([, pattern]) => pattern.test(name))?.[0] ?? 'unclassified'

const byArea = new Map(AREA_ORDER.map((area) => [area, []]))
for (const name of allowed) {
    const area = areaOf(name)
    if (!byArea.has(area)) byArea.set(area, [])
    byArea.get(area).push(name)
}

const lines = []
const unique = new Set(allowed)
lines.push(`allowed=${allowed.length} unique=${unique.size} denied=${denied.length} serverCovered=${allowed.filter((name) => serverModule.has(name)).length}`)
lines.push('')
lines.push('| area | allowed | remote-web invokes | server modules |')
lines.push('| --- | ---: | ---: | --- |')
for (const [area, names] of byArea) {
    const used = names.filter((name) => remoteWebUses.has(name)).length
    const modules = [...new Set(names.map((name) => serverModule.get(name) ?? 'none'))].toSorted().join(', ')
    lines.push(`| ${area} | ${names.length} | ${used} | ${modules} |`)
}
lines.push(`| total | ${allowed.length} | ${allowed.filter((name) => remoteWebUses.has(name)).length} | |`)
lines.push('')
for (const [area, names] of byArea) {
    const listed = names.map((name) => {
        const markers = [remoteWebUses.has(name) ? 'R' : '', CHANNEL_COMMANDS.includes(name) ? 'C' : ''].join('')
        return markers ? `\`${name}\`(${markers})` : `\`${name}\``
    })
    lines.push(`- ${area} (${names.length}): ${listed.join(', ')}`)
}
lines.push('')
const moduleCounts = new Map()
for (const file of serverModule.values()) moduleCounts.set(file, (moduleCounts.get(file) ?? 0) + 1)
lines.push(`- server modules: ${[...moduleCounts].toSorted(([left], [right]) => left.localeCompare(right)).map(([file, count]) => `${file} ${count}`).join(', ')}`)
lines.push('')
const deniedByPolicy = new Map()
for (const { name, policy: kind } of denied) deniedByPolicy.set(kind, [...(deniedByPolicy.get(kind) ?? []), name])
for (const [kind, names] of deniedByPolicy) lines.push(`- denied ${kind} (${names.length}): ${names.map((name) => `\`${name}\``).join(', ')}`)
lines.push('')
for (const [name, where] of [...remoteWebUses].toSorted(([left], [right]) => left.localeCompare(right))) {
    const status = allowed.includes(name) ? 'allowed' : 'DENIED'
    lines.push(`- remote-web ${name}: ${status}, ${[...new Set(where)].join(', ')}`)
}
console.log(lines.join('\n'))

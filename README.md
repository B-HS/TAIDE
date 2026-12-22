<div align="center">

<img src="docs/assets/app-icon.svg" alt="TAIDE icon" width="96" />

# TAIDE

**An agent-native IDE for macOS — native Rust from the editor to the terminal, with Git and Claude Code wired in.**

[Download](https://github.com/B-HS/TAIDE/releases/latest) · [Claude Code](#claude-code) · [Shortcuts](#keyboard-shortcuts) · [Development](#development)

</div>

![TAIDE — editor, terminal and Git side by side](docs/assets/screenshot.png)

TAIDE is a personal IDE built for the terminal-agent era. Every piece of state — projects, tabs, splits, terminals, Git, language servers — is owned by a Rust core, and an [egui](https://github.com/emilk/egui) interface in the same process draws it: quit and relaunch, and everything comes back exactly as you left it. There is no Electron and no web view behind the interface, it does not run VS Code extensions, and it stays light enough to leave open for days.

## Features

- **Multi-project workspace** — open several folders side by side and switch instantly; tabs, splits, terminals and the active file are restored after a restart
- **Editor** — VS Code keybindings, TextMate highlighting, language servers for 18 languages (TypeScript/JavaScript, Rust, Python, Go, Java, C/C++, Kotlin, Swift, Dart, Ruby, Scala, Haskell, Elixir, Lua, Zig, TOML, Terraform, Markdown) detected or installed on demand, inline blame, git gutter, format and code actions on save, `.editorconfig`, snippets, Emmet
- **Terminal** — your login shell in a real pty, command blocks, clickable file links, split terminals, sessions that survive tab switches
- **Git** — VS Code-style source control: staged/unstaged changes, side-by-side diffs, hunk and line staging, commit, push/pull, branches, stashes, commit graph, conflict resolution
- **Claude Code** — agents running in the terminal are detected and badged when they need your input, Ctrl+G edits round-trip into a TAIDE tab, an IDE MCP server lets Claude open files, show diffs and read your selection, and macOS notifications tell you when it finishes
- **AI** — inline completions, inline edit and commit-message generation through Anthropic, Gemini, Codex, Ollama Cloud or a local OpenAI-compatible server
- **Preview** — images, video, audio, PDF, HTML, spreadsheets, presentations, HWP/HWPX documents, Markdown
- **Themes** — 47 bundled themes, most of them derived from VS Code themes, plus `.vsix` theme import; UI, editor tokens and terminal ANSI colors come from one palette
- **And more** — task runner (npm, Cargo, Make), command palette, quick open, workspace symbols, Zen mode, fully remappable keybindings
- **Localized** — English · 한국어 · 日本語

## Install

Download `TAIDE-native.zip` from [Releases](https://github.com/B-HS/TAIDE/releases/latest), unzip it and move **TAIDE** into Applications.

- macOS 11 or later on Apple Silicon
- Signed and notarized
- Optional: run **Shell Command: Install 'taide' command in PATH** from the command palette to get the `taide` CLI (`taide <file>` opens a file, `taide --wait <file>` works as `$EDITOR`)

Releases up to v0.3.0 are the earlier Tauri app, shipped as a DMG. The native app reads the same settings and projects. The source of the earlier app is on the [`old-taide`](https://github.com/B-HS/TAIDE/tree/old-taide) branch.

## Claude Code

Run `claude` inside a TAIDE terminal and TAIDE sets `EDITOR`/`VISUAL` for that shell, so **Ctrl+G** opens the prompt in a TAIDE tab — save and close the tab to hand the text back. From any other terminal, `export EDITOR="taide --wait"` does the same. Turn on **IDE integration** in Settings to let Claude Code open files, show diffs and read your current selection.

## Keyboard shortcuts

| Key             | Action                         |
| --------------- | ------------------------------ |
| ⌘P              | Quick open                     |
| ⌘⇧P             | Command palette                |
| ⌘T              | Workspace symbols              |
| ⌘⇧E / ⌘⇧F / ⌃⇧G | Explorer / Search / Git        |
| ⌘\              | Split editor                   |
| ⌃` / ⌃⇧`        | Toggle terminal / new terminal |
| ⌃Tab / ⌃⇧Tab    | Next / previous tab            |
| ⌘⇧T             | Reopen closed tab              |
| ⌘B              | Toggle sidebar                 |
| ⌘K ⌘S           | Keyboard shortcuts editor      |
| ⌘K Z            | Zen mode                       |

Editor bindings follow VS Code. Every binding is remappable.

## Development

You need macOS on Apple Silicon, the Xcode command line tools and stable Rust 1.95 or later.

```sh
# once per machine: the scripts below build offline from the locked dependencies
cargo fetch --manifest-path Cargo.toml --locked
cargo fetch --manifest-path native/taide-native-app/Cargo.toml --locked

./start.sh                        # debug build with isolated data (see ./start.sh --help)
bash scripts/package-native.sh    # release build packaged as TAIDE.app, signed ad hoc and verified

# checks, the same commands CI runs
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
TAIDE_NATIVE_GATE_ONLINE=1 bash docs/utils/2026-11-03-native-merge-gate.sh /tmp/taide-gate
```

The first three checks cover the shared core in `crates/`; the last script covers the app in `native/`, where every crate is its own workspace, and writes its logs to the folder you pass. Started without `--data-dir`, the app uses your real data and keychain, so prefer `./start.sh` while developing.

Architecture, feature specs and decision records live in [docs/](docs/README.md) (Korean).

## License

[MIT](LICENSE). Bundled third-party themes, grammars and libraries are listed in [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md).

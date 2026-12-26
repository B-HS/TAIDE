<div align="center">

<img src="docs/assets/app-icon.svg" alt="TAIDE icon" width="96" />

# TAIDE

**A macOS IDE for working next to terminal agents, written in Rust from the core to the pixels.**

[Download](https://github.com/B-HS/TAIDE/releases/latest) · [Features](#features) · [Agents](#agents) · [Shortcuts](#keyboard-shortcuts) · [Architecture](#architecture) · [Development](#development)

</div>

![TAIDE with the Git panel, a Rust file and a terminal open side by side](docs/assets/screenshot.png)

TAIDE puts an editor, real terminals, Git and coding agents such as Claude Code in one window. It is a single native process: a Rust core owns every project, tab, split, terminal and language server, and an [egui](https://github.com/emilk/egui) interface draws that state on the GPU. Quit and relaunch, and your projects, tabs, splits and unsaved edits to project files come back.

There is no Electron and no web view behind the interface. The system web view appears in one place only, the preview of HTML, video and audio files.

> **0.5.0 is the first all-Rust release.** Up to 0.3.0 TAIDE was a Tauri app with a React interface. That code now lives on the [`old-taide`](https://github.com/B-HS/TAIDE/tree/old-taide) branch. See [Upgrading from 0.3.0](#upgrading-from-030).

## Features

**Workspace**

- Several projects open at once, side by side or one at a time, each with its own tabs and splits
- Tabs that move between splits or into their own window
- Command palette, quick open, workspace symbols, Zen mode
- Task runner for npm, pnpm, Yarn and Bun scripts, Cargo and Make

**Editor**

- VS Code keybindings, multiple cursors, snippets, Emmet, minimap, sticky scroll
- TextMate highlighting plus semantic highlighting from language servers
- Language servers for 18 languages, found on your machine or installed on demand: TypeScript/JavaScript, Rust, Python, Go, Java, Kotlin, Scala, C/C++, Swift, Dart, Ruby, Elixir, Haskell, Lua, Zig, TOML, Terraform and Markdown
- Inline blame, change markers in the gutter, format and code actions on save, `.editorconfig`

**Terminal**

- Your login shell in a real pty, with command marks you can jump between and clickable file links
- Sessions keep running when you switch tabs

**Git**

- Staged and unstaged changes, side-by-side diffs, staging by hunk or line
- Commit, push, pull, branches, tags, stashes, commit graph and conflict resolution

**AI**

- Inline completions, inline edits and commit messages through Anthropic, Gemini, Codex, Ollama Cloud or a local OpenAI-compatible server
- API keys are stored in the macOS Keychain

**Previews**

- Images, SVG, PDF, spreadsheets, HWP/HWPX, Markdown, HTML, video and audio
- PowerPoint files open as an outline of their text and pictures, not as rendered slides

**Appearance**

- 47 bundled themes, and import of VS Code themes from `.vsix` files
- English, 한국어 and 日本語
- Settings, themes and translations sync through a private GitHub Gist

## Install

1. Download `TAIDE-native.zip` from [Releases](https://github.com/B-HS/TAIDE/releases/latest) and unzip it.
2. Move **TAIDE** into Applications.

TAIDE needs macOS 11 or later on Apple Silicon. The app is signed and notarized. It does not update itself, so check Releases for new versions.

To open files from any shell, run **Shell Command: Install 'taide' command in PATH** from the command palette:

```sh
taide src/main.rs           # open a file
export EDITOR="taide --wait" # wait until the tab is closed
```

### Upgrading from 0.3.0

The Rust app reads the same settings, projects, themes, keybindings and snippets. Quit the old app first, because the new one does not open while it is running, and keep a copy of your data:

```sh
cp -R ~/"Library/Application Support/net.gumyo.taide" ~/Desktop/taide-backup
```

Remote access from a browser was removed in 0.5.0. The other changes are in the [release notes](docs/release-notes/v0.5.0.md) (Korean).

## Agents

TAIDE recognizes Claude Code, Codex, Gemini CLI, opencode and pi running in its terminals. A badge on the project shows when one is working or waiting for your answer, and a macOS notification tells you when it finishes. Installing the agent hooks from Settings makes the waiting state more precise.

Claude Code gets two more connections:

- **Prompt editing**: press **Ctrl+G** in `claude` to open the prompt in a TAIDE tab. Save and close the tab to hand the text back.
- **IDE integration**: turn it on in Settings to let Claude Code open files, show diffs and read your current selection.

## Keyboard shortcuts

| Key             | Action                         |
| --------------- | ------------------------------ |
| ⌘P              | Quick open                     |
| ⌘⇧P             | Command palette                |
| ⌘T              | Workspace symbols              |
| ⌘⇧E / ⌘⇧F / ⌃⇧G | Explorer / Search / Git        |
| ⌘\              | Split editor                   |
| ⌃` / ⌃⇧`        | Toggle terminal / new terminal |
| ⌘J              | Problems panel                 |
| ⌃- / ⌃⇧-        | Go back / go forward           |
| ⌃Tab / ⌃⇧Tab    | Next / previous tab            |
| ⌘⇧T             | Reopen closed tab              |
| ⌘⇧N             | Move tab into a new window     |
| ⌘B              | Toggle sidebar                 |
| ⌘K Z            | Zen mode                       |
| ⌘K ⌘S           | Keyboard shortcuts editor      |

Editor bindings follow VS Code, and every binding can be changed.

## Architecture

| Path | Contents |
| --- | --- |
| `crates/` | The core: projects, layout, files, search, Git, language servers, terminals, agents, AI, settings. It knows nothing about the interface |
| `native/taide-native-app` | The application: startup, windows, menus, and the link between the core and the interface |
| `native/taide-native-ui` | The egui interface |
| `native/taide-native-editor` | The text editing engine, independent of egui |
| `native/taide-native-syntax` | TextMate tokenizer and grammars |
| `native/taide-native-terminal` | Terminal sessions and emulation, built on `alacritty_terminal` |
| `native/vendor` | Patched copies of upstream crates |
| `docs/` | Design documents, feature specs and decision records (Korean), starting at [docs/README.md](docs/README.md) |

The root Cargo workspace covers `crates/`. Each crate in `native/` is a workspace of its own with its own lockfile.

## Development

You need macOS on Apple Silicon, the Xcode command line tools and stable Rust 1.95 or later.

```sh
# once per machine: the scripts below build offline from the locked dependencies
cargo fetch --manifest-path Cargo.toml --locked
cargo fetch --manifest-path native/taide-native-app/Cargo.toml --locked

./start.sh                        # debug build with isolated data (see ./start.sh --help)
bash scripts/package-native.sh    # release build packaged as TAIDE.app, signed ad hoc and verified
```

Use `./start.sh` while developing. An app started without `--data-dir` works on your real data and Keychain.

These are the checks CI runs. The first three cover `crates/`; the last one covers `native/` and writes its logs to the folder you pass:

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
TAIDE_NATIVE_GATE_ONLINE=1 bash docs/utils/2026-11-03-native-merge-gate.sh /tmp/taide-gate
```

`dev` is the working branch and `main` is the release branch.

## License

[MIT](LICENSE). Bundled third-party themes, grammars and libraries are listed in [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md).

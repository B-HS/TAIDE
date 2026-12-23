# Third-Party Licenses

TAIDE itself is released under the MIT License — see `LICENSE` at the repository
root. Everything below is about code and data TAIDE bundles or fetches that
belongs to someone else.

This file covers four kinds of third-party material TAIDE distributes notices
for: bundled color themes and TextMate grammars (compiled into the app), fonts
compiled into the app or kept as its test fixtures, code and assets ported or
vendored into `native/` and the Rust crates the app links, and language servers
that the in-app LSP installer downloads on demand (not bundled — fetched from
the upstream project's own release infrastructure at install time, and cached
under the user's app-data directory).

TAIDE no longer has npm dependencies. Some bundled files are still taken from
npm packages, such as the TextMate grammars (`@shikijs/langs`), the TypeScript
language service and `codicon.ttf` (`monaco-editor`); each has its notice in a
section below. Until v0.3.0 the app was a Tauri and React application; its npm
and Tauri notices are in this file on the `old-taide` branch.

## Bundled Themes

TAIDE ships 47 color themes derived from popular VS Code extensions as built-in
(`builtin: true`) themes under `crates/taide-theme/resources/themes/*.json`. Each source
extension is MIT licensed; this file records the copyright notices required by
the MIT license ("include the copyright notice and this permission notice in
all copies or substantial portions of the Software").

Color/syntax/terminal values were extracted from each project's published VS
Code theme JSON and mechanically converted into TAIDE's own theme schema
(`docs/theme-system.md` §2) by the conversion script of the former TypeScript
app. No source code from these projects is included in TAIDE — only the
resulting color values, which are re-expressed under TAIDE's own token names.

## One Dark Pro

- Bundled as: `one-dark-pro`
- Source: https://github.com/Binaryify/OneDark-Pro
- License: MIT
- Copyright (c) 2013-2022 Binaryify

## Dracula

- Bundled as: `dracula`
- Source: https://github.com/dracula/visual-studio-code
- License: MIT
- Copyright (c) 2016 Dracula Theme

## GitHub Dark / GitHub Dark Dimmed / GitHub Light

- Bundled as: `github-dark`, `github-dark-dimmed`, `github-light`
- Source: https://github.com/primer/github-vscode-theme
- License: MIT
- Copyright (c) 2020 Primer

## Tokyo Night / Tokyo Night Storm / Tokyo Night Light

- Bundled as: `tokyo-night`, `tokyo-night-storm`, `tokyo-night-light`
- Source: https://github.com/tokyo-night/tokyo-night-vscode-theme
- License: MIT
- Copyright (c) 2018-present Enkia
- Note: the project moved from `enkia/tokyo-night-vscode-theme` to the
  `tokyo-night` organization; the old URL still redirects there.

## Catppuccin (Latte / Frappé / Macchiato / Mocha)

- Bundled as: `catppuccin-latte`, `catppuccin-frappe`, `catppuccin-macchiato`, `catppuccin-mocha`
- Source: https://github.com/catppuccin/vscode
- License: MIT
- Copyright (c) 2021 Catppuccin

## Nord

- Bundled as: `nord`
- Source: https://github.com/nordtheme/visual-studio-code
- License: MIT
- Copyright (C) 2017-present Arctic Ice Studio <development@arcticicestudio.com>
- Copyright (C) 2017-present Sven Greb <development@svengreb.de>

## Gruvbox (Dark / Light)

- Bundled as: `gruvbox-dark`, `gruvbox-light`
- Source: https://github.com/jdinhify/vscode-theme-gruvbox
- License: MIT
- Copyright (c) 2017 JD

## Monokai

- Bundled as: `monokai`
- Source: https://github.com/microsoft/vscode/tree/main/extensions/theme-monokai
- License: MIT (VS Code built-in extension)
- Copyright (c) 2015 - present Microsoft Corporation

## Solarized Light

- Bundled as: `solarized-light`
- Source: https://github.com/microsoft/vscode/tree/main/extensions/theme-solarized-light
- License: MIT (VS Code built-in extension; original Solarized color scheme by Ethan Schoonover)
- Copyright (c) 2015 - present Microsoft Corporation

## Abyss / Monokai Dimmed / Solarized Dark / Tomorrow Night Blue

- Bundled as: `vscode-abyss`, `vscode-monokai-dimmed`, `vscode-solarized-dark`, `vscode-tomorrow-night-blue`
- Source: https://github.com/microsoft/vscode (extensions/theme-abyss, theme-monokai-dimmed,
  theme-solarized-dark, theme-tomorrow-night-blue)
- License: MIT (VS Code built-in extensions)
- Copyright (c) 2015 - present Microsoft Corporation

## IntelliJ Islands Light

- Bundled as: `intellij-islands-light`
- Source: https://github.com/a-havrysh/vscode-intellij-theme
- License: MIT
- Copyright (c) a-havrysh

## Ayu Dark / Ayu Mirage / Ayu Light

- Bundled as: `ayu-dark`, `ayu-mirage`, `ayu-light`
- Source: https://github.com/ayu-theme/vscode-ayu
- License: MIT
- Copyright (c) ayu-theme (dempfi)

## Palenight

- Bundled as: `palenight`
- Source: https://github.com/whizkydee/vscode-palenight-theme
- License: MIT
- Copyright (c) Olaolu Olawuyi (whizkydee)

## Night Owl / Night Owl Light

- Bundled as: `night-owl`, `night-owl-light`
- Source: https://github.com/sdras/night-owl-vscode-theme
- License: MIT
- Copyright (c) Sarah Drasner

## Rosé Pine / Rosé Pine Moon / Rosé Pine Dawn

- Bundled as: `rose-pine`, `rose-pine-moon`, `rose-pine-dawn`
- Source: https://github.com/rose-pine/vscode
- License: MIT
- Copyright (c) Rosé Pine

## Everforest Dark / Everforest Light

- Bundled as: `everforest-dark`, `everforest-light`
- Source: https://github.com/sainnhe/everforest-vscode
- License: MIT
- Copyright (c) sainnhe

## Kanagawa Wave

- Bundled as: `kanagawa-wave`
- Source: https://github.com/paccodes/kanagawa-vscode-theme
- License: MIT
- Copyright (c) paccodes (original color scheme: rebelot/kanagawa.nvim, also MIT)

## Vitesse Dark / Vitesse Light

- Bundled as: `vitesse-dark`, `vitesse-light`
- Source: https://github.com/antfu/vscode-theme-vitesse
- License: MIT
- Copyright (c) Anthony Fu (antfu)

## One Monokai

- Bundled as: `one-monokai`
- Source: https://github.com/azemoh/vscode-one-monokai
- License: MIT
- Copyright (c) Joshua Azemoh (azemoh)

## Dark+ / Light+ / Dark Modern / Light Modern / Kimbie Dark / Red / Quiet Light

- Bundled as: `vscode-dark-plus`, `vscode-light-plus`, `vscode-dark-modern`,
  `vscode-light-modern`, `vscode-kimbie-dark`, `vscode-red`, `vscode-quiet-light`
- Source: https://github.com/microsoft/vscode (extensions/theme-defaults,
  theme-kimbie-dark, theme-red, theme-quietlight)
- License: MIT (VS Code built-in extensions)
- Copyright (c) 2015 - present Microsoft Corporation
- Note: none of these source themes declare `terminal.ansi*` colors. The
  missing ANSI 16-color set was filled with VS Code's own official default
  ANSI palette (see `docs/theme-system.md` §8.2) — the same fallback VS Code
  itself applies at runtime when a theme is silent on terminal colors.

## Darcula

- Bundled as: `darcula`
- Source: https://github.com/rokoroku/vscode-theme-darcula
- License: MIT
- Copyright (c) rokoroku (original color scheme: JetBrains Darcula)
- Note: source theme declares no `terminal.ansi*` colors; filled with VS
  Code's official default dark ANSI palette (see `docs/theme-system.md` §8.2).

---

## Visual Studio 2019 (C++) Dark / Light

- Bundled as: `visual-studio-cpp-dark`, `visual-studio-cpp-light`
- Source: https://github.com/microsoft/vscode-cpptools
- License: MIT
- Copyright (c) Microsoft Corporation
- Note: source themes declare no `terminal.ansi*` colors; filled with VS
  Code's official default dark/light ANSI palettes (see `docs/theme-system.md` §8.2).

## Full MIT License Text

The MIT License (MIT) applies to all themes listed above (copyright holders
as noted per-theme):

```
Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in
all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN
THE SOFTWARE.
```

---

## Bundled TextMate Grammars

TAIDE highlights syntax with TextMate grammar files (`.tmLanguage.json`)
taken from `@shikijs/langs` 4.4.3, the grammar package of
[shiki](https://shiki.style), which collects them from upstream
editor/extension projects. **Unlike the color themes above, grammar files are
redistributed as-is** — shiki repackages the upstream TextMate grammar JSON
largely unmodified, so this is closer to "including the file" than "extracting
values from the file."

`native/taide-native-syntax/grammars/` holds 37 `.tmLanguage.json` files — the
30 grammars below plus the 7 grammar modules they import (see "Embedded
grammar modules" below). They were extracted by
`docs/utils/2026-10-06-extract-shiki-grammars.ts`, which writes out the JSON
text of each module as is, without parsing and re-serializing it, and they are
compiled into the app binary with `include_str!`. No shiki package is a
dependency of the app.

### shiki (MIT)

- The grammar files come from `@shikijs/langs` 4.4.3. Code ported from other
  shiki packages is listed in "Ported source in `native/taide-native-syntax`".
- Copyright (c) 2021 Pine Wu
- Copyright (c) 2023 Anthony Fu and Shiki contributors
- Full MIT text: see `## Full MIT License Text` above.

### Bundled grammars — 30 languages

| TAIDE language id | shiki language id | Upstream source                           | License                                  |
| ----------------- | ----------------- | ----------------------------------------- | ---------------------------------------- |
| `rust`            | `rust`            | github.com/microsoft/vscode               | MIT                                      |
| `typescript`      | `typescript`      | github.com/microsoft/vscode               | MIT                                      |
| `typescriptreact` | `tsx`             | github.com/microsoft/vscode               | MIT                                      |
| `javascript`      | `javascript`      | github.com/microsoft/vscode               | MIT                                      |
| `javascriptreact` | `jsx`             | github.com/microsoft/vscode               | MIT                                      |
| `json`            | `json`            | github.com/microsoft/vscode               | MIT                                      |
| `jsonc`           | `jsonc`           | github.com/microsoft/vscode               | MIT                                      |
| `markdown`        | `markdown`        | github.com/microsoft/vscode               | MIT                                      |
| `toml`            | `toml`            | github.com/textmate/toml.tmbundle         | _(no upstream LICENSE file — see below)_ |
| `yaml`            | `yaml`            | github.com/textmate/yaml.tmbundle         | _(no upstream LICENSE file — see below)_ |
| `html`            | `html`            | github.com/microsoft/vscode               | MIT                                      |
| `css`             | `css`             | github.com/microsoft/vscode               | MIT                                      |
| `scss`            | `scss`            | github.com/microsoft/vscode               | MIT                                      |
| `python`          | `python`          | github.com/microsoft/vscode               | MIT                                      |
| `go`              | `go`              | github.com/microsoft/vscode               | MIT                                      |
| `shellscript`     | `shellscript`     | github.com/microsoft/vscode               | MIT                                      |
| `java`            | `java`            | github.com/microsoft/vscode               | MIT                                      |
| `ruby`            | `ruby`            | github.com/microsoft/vscode               | MIT                                      |
| `erb`             | `erb`             | github.com/textmate/ruby.tmbundle         | _(no upstream LICENSE file — see below)_ |
| `dart`            | `dart`            | github.com/microsoft/vscode               | MIT                                      |
| `swift`           | `swift`           | github.com/jtbandes/swift-tmlanguage      | MIT                                      |
| `scala`           | `scala`           | github.com/scala/vscode-scala-syntax      | MIT                                      |
| `elixir`          | `elixir`          | github.com/elixir-editors/elixir-tmbundle | NOASSERTION (see below)                  |
| `haskell`         | `haskell`         | github.com/octref/language-haskell        | BSD-3-Clause (see below)                 |
| `c`               | `c`               | github.com/microsoft/vscode               | MIT                                      |
| `cpp`             | `cpp`             | github.com/microsoft/vscode               | MIT                                      |
| `kotlin`          | `kotlin`          | github.com/fwcd/vscode-kotlin             | MIT                                      |
| `lua`             | `lua`             | github.com/microsoft/vscode               | MIT                                      |
| `zig`             | `zig`             | github.com/ziglang/vscode-zig             | MIT                                      |
| `hcl`             | `hcl`             | github.com/hashicorp/syntax               | MPL-2.0 (see below)                      |

`heex` (`.heex` files) has **no bundled grammar** — `@shikijs/langs` 4.4.3 does
not ship a `heex` TextMate grammar. TAIDE maps `.heex` files to the `html`
grammar as a partial fallback (HTML tags/attributes/strings render
correctly; the `<%= %>` EEx expression syntax does not). `plaintext` has no
grammar by design.

MIT-licensed entries above: copyright and permission notices are as
recorded by the individual upstream projects; TAIDE does not modify the
grammar files, satisfying the MIT notice-preservation requirement via
unmodified redistribution. See `## Full MIT License Text` above for the
license text.

### Embedded grammar modules — 7

The `@shikijs/langs` modules of `cpp` and `ruby` statically import further
grammar modules, so those two languages also need the grammars below. The app
binary holds 37 grammar files in total: the 30 above plus these 7. The module
list was produced by `docs/utils/2026-10-06-extract-shiki-grammars.ts` and is
recorded in `native/taide-native-syntax/grammars/manifest.json`.

| shiki language id | Scope name                  | Imported by        | Upstream source                       | License (see note)     |
| ----------------- | --------------------------- | ------------------ | ------------------------------------- | ---------------------- |
| `cpp-macro`       | `source.cpp.embedded.macro` | `cpp`              | github.com/microsoft/vscode           | MIT                    |
| `regexp`          | `source.regexp.python`      | `cpp`, `cpp-macro` | github.com/MagicStack/MagicPython     | MIT                    |
| `glsl`            | `source.glsl`               | `cpp`, `cpp-macro` | github.com/polym0rph/GLSL.tmbundle    | _no license specified_ |
| `sql`             | `source.sql`                | `ruby`             | github.com/microsoft/vscode           | MIT                    |
| `graphql`         | `source.graphql`            | `ruby`             | github.com/prisma-labs/vscode-graphql | MIT                    |
| `haml`            | `text.haml`                 | `ruby`             | github.com/karuna/haml-vscode         | MIT                    |
| `xml`             | `text.xml`                  | `ruby`             | github.com/microsoft/vscode           | MIT                    |

**Note.** The grammar files carry no upstream or license metadata. The
upstream source and license columns were checked on 2026-10-07 against the
grammar table of the `tm-grammars` package README on the `main` branch of
github.com/shikijs/textmate-grammars-themes, not against the exact revision
that `@shikijs/langs` 4.4.3 was built from. That table lists no license for
`glsl`, so it is a gray-area entry like the four below. None of the seven is
one of the GPL-3.0 grammars listed under "No GPL-3.0 grammars".

### Haskell grammar — BSD-3-Clause

- Bundled as: shiki `haskell` (TAIDE id `haskell`)
- Source: https://github.com/octref/language-haskell
- License: BSD-3-Clause

```
Copyright (c) the language-haskell contributors

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are met:

1. Redistributions of source code must retain the above copyright notice,
   this list of conditions and the following disclaimer.
2. Redistributions in binary form must reproduce the above copyright
   notice, this list of conditions and the following disclaimer in the
   documentation and/or other materials provided with the distribution.
3. Neither the name of the copyright holder nor the names of its
   contributors may be used to endorse or promote products derived from
   this software without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS"
AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE
IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE
ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT HOLDER OR CONTRIBUTORS BE
LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR
CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF
SUBSTITUTE GOODS OR SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS
INTERRUPTION) HOWEVER CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN
CONTRACT, STRICT LIABILITY, OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE)
ARISING IN ANY WAY OUT OF THE USE OF THIS SOFTWARE, EVEN IF ADVISED OF THE
POSSIBILITY OF SUCH DAMAGE.
```

### HCL grammar — MPL-2.0

- Bundled as: shiki `hcl` (TAIDE id `hcl`)
- Source: https://github.com/hashicorp/syntax
- License: MPL-2.0 (Mozilla Public License 2.0) — full text:
  https://www.mozilla.org/en-US/MPL/2.0/
- Copyright (c) HashiCorp, Inc.
- **MPL-2.0 is file-level copyleft.** TAIDE ships this grammar file as
  extracted from `@shikijs/langs/hcl` and does not patch or re-derive it.
  TAIDE's policy is to **never modify** the extracted grammar files — doing
  so would trigger the obligation to publish the modified file's source.
  Unmodified redistribution is satisfied by pointing to the source above.

### Elixir grammar — NOASSERTION

- Bundled as: shiki `elixir` (TAIDE id `elixir`)
- Source: https://github.com/elixir-editors/elixir-tmbundle
- License: NOASSERTION — the upstream repository does not declare an
  SPDX-identifiable license.

### TOML / YAML / ERB grammars — no upstream LICENSE file

- Bundled as: shiki `toml`, `yaml`, `erb` (TAIDE ids `toml`, `yaml`, `erb`)
- Sources: github.com/textmate/toml.tmbundle, github.com/textmate/yaml.tmbundle,
  github.com/textmate/ruby.tmbundle
- These upstream repositories do not include a `LICENSE` file at all.

### Redistribution basis for the gray-area entries above

The four entries with no clear SPDX license (`elixir` NOASSERTION; `toml`,
`yaml`, `erb` with no upstream `LICENSE` file) do not have a legally crisp
redistribution basis. TAIDE bundles them on the following grounds, which
were presented to and approved by the user on 2026-08-12
(`docs/acknowledge/2026-08-12-w7-textmate-contract.md`):

1. These exact grammar files have been redistributed by VS Code, GitHub
   Linguist, and shiki itself (as an MIT-licensed package) for years,
   establishing a widely-relied-upon industry practice.
2. shiki — the package the files are taken from — already redistributes them
   under its own MIT license without separately relicensing the grammar content.
3. This is not a legal determination; if any of these upstream projects
   later publish a license that conflicts with redistribution, TAIDE will
   remove or replace the affected grammar.

### No GPL-3.0 grammars

`@shikijs/langs` as a whole also ships several GPL-3.0 grammars (`ada`,
`gnuplot`, `nginx`, `org`, `racket`) that TAIDE does not use and must not pull
in incidentally. The extraction script therefore started from the 30 grammar
modules listed above, followed only their static imports, and aborted if any of
the five GPL-3.0 grammar ids appeared in that closure. `manifest.json` lists
the 37 modules it wrote.

---

## Native syntax highlighting engine

TAIDE tokenizes the grammars above with two crates that
`native/taide-native-syntax` depends on.

### ferriki-textmate 0.12.0

- Source: https://github.com/sebastian-software/ferriki
- License: MIT OR Apache-2.0 (MIT text: see `## Full MIT License Text` above;
  Apache-2.0 text: https://www.apache.org/licenses/LICENSE-2.0)
- Copyright (c) 2026 Sebastian Software GmbH, Mainz, Germany
- Portions Copyright (c) 2021 Pine Wu
- Portions Copyright (c) 2023 Anthony Fu
- A port of `vscode-textmate` — MIT, Copyright (c) Microsoft Corporation.

### ferroni 1.8.1

- Source: https://github.com/sebastian-software/ferroni
- License: BSD-2-Clause
- Portions of its scanner are derived from `vscode-oniguruma` — MIT,
  Copyright (c) Microsoft Corporation.

```
Copyright (c) 2002-2021 K. Kosako <kkosako0@gmail.com> (Oniguruma C original)
Copyright (c) 2026 Sebastian Software GmbH (Rust port)

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions
are met:

1. Redistributions of source code must retain the above copyright
   notice, this list of conditions and the following disclaimer.

2. Redistributions in binary form must reproduce the above copyright
   notice, this list of conditions and the following disclaimer in the
   documentation and/or other materials provided with the distribution.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS"
AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE
IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE
DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT HOLDER OR CONTRIBUTORS BE LIABLE
FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL
DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR
SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER
CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY,
OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
```

### regress 0.12.0 (native find and snippet transforms)

- Source: https://github.com/ridiculousfish/regress
- License: MIT OR Apache-2.0 (MIT text: see `## Full MIT License Text` above;
  Apache-2.0 text: https://www.apache.org/licenses/LICENSE-2.0)
- Copyright (c) 2020 ridiculous_fish
- Used only by `native/taide-native-syntax` for the Rust-native find widget
  and snippet transforms, including the engine's `utf16` feature.
  The editor and UI crates do not depend on this engine.

### iana-time-zone 0.1.65 (native snippet time variables)

- Source: https://github.com/strawlab/iana-time-zone
- License: MIT OR Apache-2.0 (MIT text: see `## Full MIT License Text` above;
  Apache-2.0 text: https://www.apache.org/licenses/LICENSE-2.0)
- Copyright (c) 2020 Andrew D. Straw
- Already included through chrono, and also referenced directly by
  `native/taide-native-app` for the system's IANA time zone name in snippets.
  No package or version is added to the locked graph. This direct reference
  stays in the native app; editor and UI manifests are unchanged.

### Codicons (native find widget)

- Source: https://github.com/microsoft/vscode-codicons
- Creator: Microsoft Corporation and contributors
- License: Creative Commons Attribution 4.0 International — full text:
  https://creativecommons.org/licenses/by/4.0/legalcode
- `native/taide-native-app/assets/codicons/codicon.ttf` is an unchanged copy
  from Monaco Editor 0.56.0, used for the original find and replace icons.
  Attribution, source, license and warranty information are retained in
  `native/taide-native-app/assets/codicons/NOTICE.md`. No endorsement is implied.

### Noto Sans KR and Noto Sans JP (native test fixtures)

- Source: Google Fonts, official SIL Open Font License distribution
    - https://github.com/google/fonts/tree/main/ofl/notosanskr
    - https://github.com/google/fonts/tree/main/ofl/notosansjp
- Downloaded files (2026-12-04, unmodified):
    - `native/taide-native-app/tests/fixtures/fonts/NotoSansKR-Variable.ttf` —
      10,414,588 bytes, SHA-256
      `194018e6b2b293a7964f037b25c0249ce1418bc9ab3c971060a03aa57861e252`
    - `native/taide-native-app/tests/fixtures/fonts/NotoSansJP-Variable.ttf` —
      9,589,900 bytes, SHA-256
      `c2f3b4d463500a2ddcd3849cded1fceeb9fd6d1c32e6cbecd568453ba50fc68f`
- Version from the font name table: `2.004-H2`.
- Copyright 2014-2021 Adobe (http://www.adobe.com/), with Reserved Font Name
  'Source'.
- License: SIL Open Font License 1.1. The full text is reproduced below and
  also stored verbatim next to the font files:
    - `native/taide-native-app/tests/fixtures/fonts/OFL-NotoSansKR.txt`
    - `native/taide-native-app/tests/fixtures/fonts/OFL-NotoSansJP.txt`
      Both copies have SHA-256
      `1c05c68c34f9708415aada51f17e1b0092d2cea709bf4a94cd38114f9e73d7d9`.
- Only the Rust-native font tests read these files. They are not packaged into
  the app bundle; the app resolves CJK text through the system fonts.

```text
Copyright 2014-2021 Adobe (http://www.adobe.com/), with Reserved Font Name 'Source'

This Font Software is licensed under the SIL Open Font License, Version 1.1.
This license is copied below, and is also available with a FAQ at:
https://scripts.sil.org/OFL


-----------------------------------------------------------
SIL OPEN FONT LICENSE Version 1.1 - 26 February 2007
-----------------------------------------------------------

PREAMBLE
The goals of the Open Font License (OFL) are to stimulate worldwide
development of collaborative font projects, to support the font creation
efforts of academic and linguistic communities, and to provide a free and
open framework in which fonts may be shared and improved in partnership
with others.

The OFL allows the licensed fonts to be used, studied, modified and
redistributed freely as long as they are not sold by themselves. The
fonts, including any derivative works, can be bundled, embedded,
redistributed and/or sold with any software provided that any reserved
names are not used by derivative works. The fonts and derivatives,
however, cannot be released under any other type of license. The
requirement for fonts to remain under this license does not apply
to any document created using the fonts or their derivatives.

DEFINITIONS
"Font Software" refers to the set of files released by the Copyright
Holder(s) under this license and clearly marked as such. This may
include source files, build scripts and documentation.

"Reserved Font Name" refers to any names specified as such after the
copyright statement(s).

"Original Version" refers to the collection of Font Software components as
distributed by the Copyright Holder(s).

"Modified Version" refers to any derivative made by adding to, deleting,
or substituting -- in part or in whole -- any of the components of the
Original Version, by changing formats or by porting the Font Software to a
new environment.

"Author" refers to any designer, engineer, programmer, technical
writer or other person who contributed to the Font Software.

PERMISSION & CONDITIONS
Permission is hereby granted, free of charge, to any person obtaining
a copy of the Font Software, to use, study, copy, merge, embed, modify,
redistribute, and sell modified and unmodified copies of the Font
Software, subject to the following conditions:

1) Neither the Font Software nor any of its individual components,
in Original or Modified Versions, may be sold by itself.

2) Original or Modified Versions of the Font Software may be bundled,
redistributed and/or sold with any software, provided that each copy
contains the above copyright notice and this license. These can be
included either as stand-alone text files, human-readable headers or
in the appropriate machine-readable metadata fields within text or
binary files as long as those fields can be easily viewed by the user.

3) No Modified Version of the Font Software may use the Reserved Font
Name(s) unless explicit written permission is granted by the corresponding
Copyright Holder. This restriction only applies to the primary font name as
presented to the users.

4) The name(s) of the Copyright Holder(s) or the Author(s) of the Font
Software shall not be used to promote, endorse or advertise any
Modified Version, except to acknowledge the contribution(s) of the
Copyright Holder(s) and the Author(s) or with their explicit written
permission.

5) The Font Software, modified or unmodified, in part or in whole,
must be distributed entirely under this license, and must not be
distributed under any other license. The requirement for fonts to
remain under this license does not apply to any document created
using the Font Software.

TERMINATION
This license becomes null and void if any of the above conditions are
not met.

DISCLAIMER
THE FONT SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO ANY WARRANTIES OF
MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT
OF COPYRIGHT, PATENT, TRADEMARK, OR OTHER RIGHT. IN NO EVENT SHALL THE
COPYRIGHT HOLDER BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY,
INCLUDING ANY GENERAL, SPECIAL, INDIRECT, INCIDENTAL, OR CONSEQUENTIAL
DAMAGES, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
FROM, OUT OF THE USE OR INABILITY TO USE THE FONT SOFTWARE OR FROM
OTHER DEALINGS IN THE FONT SOFTWARE.
```

### egui default fonts (compiled into the Rust-native app)

- Source: `epaint_default_fonts` 0.36.2 from
  [emilk/egui](https://github.com/emilk/egui/tree/main/crates/epaint_default_fonts),
  crate license `(MIT OR Apache-2.0) AND OFL-1.1 AND Ubuntu-font-1.0`.
- `native/taide-native-app/Cargo.toml` enables the eframe `default_fonts`
  feature, so the four unmodified font files below are embedded in the app
  binary with `include_bytes!`. The license texts are the files next to each
  font in that crate's `fonts/` directory.
    - `Ubuntu-Light.ttf` — Ubuntu Font Licence 1.0 (`UFL.txt`, reproduced below).
    - `Hack-Regular.ttf` — Hack, Copyright 2018 Source Foundry Authors, MIT
      License; Bitstream Vera Sans Mono, Copyright 2003 Bitstream Inc., Bitstream
      Vera License with Reserved Font Names "Bitstream" and "Vera"; DejaVu
      changes in the public domain (`Hack-Regular.txt`, reproduced below after
      the Ubuntu Font Licence, including the full Bitstream Vera License).
    - `NotoEmoji-Regular.ttf` — Noto Emoji, SIL Open Font License 1.1
      (`OFL.txt`; the same license text is reproduced in the Noto Sans section
      above).
    - `emoji-icon-font.ttf` — emoji-icon-font, Copyright (c) 2014 John Slegers,
      MIT License (`emoji-icon-font-mit-license.txt`; the MIT text is reproduced
      in "Full MIT License Text" above).

```text
-------------------------------
UBUNTU FONT LICENCE Version 1.0
-------------------------------

PREAMBLE
This licence allows the licensed fonts to be used, studied, modified and
redistributed freely. The fonts, including any derivative works, can be
bundled, embedded, and redistributed provided the terms of this licence
are met. The fonts and derivatives, however, cannot be released under
any other licence. The requirement for fonts to remain under this
licence does not require any document created using the fonts or their
derivatives to be published under this licence, as long as the primary
purpose of the document is not to be a vehicle for the distribution of
the fonts.

DEFINITIONS
"Font Software" refers to the set of files released by the Copyright
Holder(s) under this licence and clearly marked as such. This may
include source files, build scripts and documentation.

"Original Version" refers to the collection of Font Software components
as received under this licence.

"Modified Version" refers to any derivative made by adding to, deleting,
or substituting -- in part or in whole -- any of the components of the
Original Version, by changing formats or by porting the Font Software to
a new environment.

"Copyright Holder(s)" refers to all individuals and companies who have a
copyright ownership of the Font Software.

"Substantially Changed" refers to Modified Versions which can be easily
identified as dissimilar to the Font Software by users of the Font
Software comparing the Original Version with the Modified Version.

To "Propagate" a work means to do anything with it that, without
permission, would make you directly or secondarily liable for
infringement under applicable copyright law, except executing it on a
computer or modifying a private copy. Propagation includes copying,
distribution (with or without modification and with or without charging
a redistribution fee), making available to the public, and in some
countries other activities as well.

PERMISSION & CONDITIONS
This licence does not grant any rights under trademark law and all such
rights are reserved.

Permission is hereby granted, free of charge, to any person obtaining a
copy of the Font Software, to propagate the Font Software, subject to
the below conditions:

1) Each copy of the Font Software must contain the above copyright
notice and this licence. These can be included either as stand-alone
text files, human-readable headers or in the appropriate machine-
readable metadata fields within text or binary files as long as those
fields can be easily viewed by the user.

2) The font name complies with the following:
(a) The Original Version must retain its name, unmodified.
(b) Modified Versions which are Substantially Changed must be renamed to
avoid use of the name of the Original Version or similar names entirely.
(c) Modified Versions which are not Substantially Changed must be
renamed to both (i) retain the name of the Original Version and (ii) add
additional naming elements to distinguish the Modified Version from the
Original Version. The name of such Modified Versions must be the name of
the Original Version, with "derivative X" where X represents the name of
the new work, appended to that name.

3) The name(s) of the Copyright Holder(s) and any contributor to the
Font Software shall not be used to promote, endorse or advertise any
Modified Version, except (i) as required by this licence, (ii) to
acknowledge the contribution(s) of the Copyright Holder(s) or (iii) with
their explicit written permission.

4) The Font Software, modified or unmodified, in part or in whole, must
be distributed entirely under this licence, and must not be distributed
under any other licence. The requirement for fonts to remain under this
licence does not affect any document created using the Font Software,
except any version of the Font Software extracted from a document
created using the Font Software may only be distributed under this
licence.

TERMINATION
This licence becomes null and void if any of the above conditions are
not met.

DISCLAIMER
THE FONT SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO ANY WARRANTIES OF
MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT OF
COPYRIGHT, PATENT, TRADEMARK, OR OTHER RIGHT. IN NO EVENT SHALL THE
COPYRIGHT HOLDER BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY,
INCLUDING ANY GENERAL, SPECIAL, INDIRECT, INCIDENTAL, OR CONSEQUENTIAL
DAMAGES, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
FROM, OUT OF THE USE OR INABILITY TO USE THE FONT SOFTWARE OR FROM OTHER
DEALINGS IN THE FONT SOFTWARE.
```

`fonts/Hack-Regular.txt` from `epaint_default_fonts` 0.36.2, verbatim:

```text
The work in the Hack project is Copyright 2018 Source Foundry Authors and licensed under the MIT License

The work in the DejaVu project was committed to the public domain.

Bitstream Vera Sans Mono Copyright 2003 Bitstream Inc. and licensed under the Bitstream Vera License with Reserved Font Names "Bitstream" and "Vera"
MIT License

Copyright (c) 2018 Source Foundry Authors

Permission is hereby granted, free of charge, to any person obtaining a copy of this software and associated documentation files (the "Software"), to deal in the Software without restriction, including without limitation the rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, and to permit persons to whom the Software is furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
BITSTREAM VERA LICENSE

Copyright (c) 2003 by Bitstream, Inc. All Rights Reserved. Bitstream Vera is a trademark of Bitstream, Inc.

Permission is hereby granted, free of charge, to any person obtaining a copy of the fonts accompanying this license ("Fonts") and associated documentation files (the "Font Software"), to reproduce and distribute the Font Software, including without limitation the rights to use, copy, merge, publish, distribute, and/or sell copies of the Font Software, and to permit persons to whom the Font Software is furnished to do so, subject to the following conditions:

The above copyright and trademark notices and this permission notice shall be included in all copies of one or more of the Font Software typefaces.

The Font Software may be modified, altered, or added to, and in particular the designs of glyphs or characters in the Fonts may be modified and additional glyphs or characters may be added to the Fonts, only if the fonts are renamed to names not containing either the words "Bitstream" or the word "Vera".

This License becomes null and void to the extent applicable to Fonts or Font Software that has been modified and is distributed under the "Bitstream Vera" names.

The Font Software may be sold as part of a larger software package but no copy of one or more of the Font Software typefaces may be sold by itself.

THE FONT SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO ANY WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT OF COPYRIGHT, PATENT, TRADEMARK, OR OTHER RIGHT. IN NO EVENT SHALL BITSTREAM OR THE GNOME FOUNDATION BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, INCLUDING ANY GENERAL, SPECIAL, INDIRECT, INCIDENTAL, OR CONSEQUENTIAL DAMAGES, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF THE USE OR INABILITY TO USE THE FONT SOFTWARE OR FROM OTHER DEALINGS IN THE FONT SOFTWARE.

Except as contained in this notice, the names of Gnome, the Gnome Foundation, and Bitstream Inc., shall not be used in advertising or otherwise to promote the sale, use or other dealings in this Font Software without prior written authorization from the Gnome Foundation or Bitstream Inc., respectively. For further information, contact: fonts at gnome dot org.
```

### Notices kept next to the native code

These files hold the license text of code or assets that `native/` adapted from
the libraries named here. The libraries themselves are not dependencies of the
app.

| File                                               | Library                                                                                 | License |
| -------------------------------------------------- | --------------------------------------------------------------------------------------- | ------- |
| `native/taide-native-app/LICENSE-FLOATING-UI`      | `@floating-ui/core` (tooltip geometry)                                                  | MIT     |
| `native/taide-native-app/LICENSE-RADIX-TOOLTIP`    | `@radix-ui/react-tooltip`, `@radix-ui/react-popper`                                     | MIT     |
| `native/taide-native-app/LICENSE-RADIX-MENU`       | `@radix-ui/react-menu`                                                                  | MIT     |
| `native/taide-native-app/LICENSE-SONNER`           | `sonner` (toast icons and presentation constants)                                       | MIT     |
| `native/taide-native-app/LICENSE-LUCIDE`           | `lucide` icons; the icon folders in `native/taide-native-app/resources` keep the same text | ISC     |
| `native/taide-native-app/LICENSE-MARKED`           | `marked` (GFM autolink and punctuation expressions)                                     | MIT     |
| `native/taide-native-app/LICENSE-XTERM-LINKS`      | xterm.js 6.0.0 (terminal links, glyphs, key encoding and scrollbar, see below)          | MIT     |
| `native/taide-native-ui/license-command-score.txt` | the command-score algorithm distributed with `cmdk`, Copyright (c) 2022 Paco Coursey    | MIT     |
| `native/taide-native-editor/emmet-license.txt`     | Emmet and `emmet-monaco-es`, see "Emmet" below                                          | MIT     |
| `native/taide-native-editor/json-language-license.txt` | node-jsonc-parser, the VS Code JSON language service and vscode-uri                 | MIT     |

`LICENSE-XTERM-LINKS` covers the terminal code that follows xterm.js:

- Links: `native/taide-native-app/src/terminal_links.rs`.
- Box drawing, block and powerline characters:
  `native/taide-native-app/src/terminal-glyphs.rs` keeps the character
  definitions of `src/CustomGlyphs.ts` of `@xterm/addon-webgl` 0.19.0.
- Key encoding: `native/taide-native-terminal/emulator/src/input.rs` and
  `native/taide-native-app/src/terminal_surface.rs` follow
  `src/common/input/Keyboard.ts`.
- Scrollbar: `native/taide-native-app/src/terminal_scrollbar.rs` adapts
  `ScrollbarState` of `src/vs/base/browser/ui/scrollbar/scrollbarState.ts`,
  which xterm.js includes from VS Code (MIT, Copyright (c) Microsoft
  Corporation). The same MIT text is retained in
  `native/taide-native-ui/LICENSE-MONACO-FIND`.

Two libraries have no license text next to the code:

- `native/taide-native-ui/src/tab-drag.rs` and
  `native/taide-native-ui/src/project-drag.rs` adapt the sorting strategies, the
  pointer collision rule and the automatic scrolling of `@dnd-kit/core` 6.3.1
  and `@dnd-kit/sortable` 10.0.0 (MIT, Copyright (c) 2021 Claudéric Demers; MIT
  text: see `## Full MIT License Text` above).
- The spreadsheet preview reproduces the cell display of SheetJS (`xlsx`
  0.18.5, Apache-2.0, Copyright (C) 2012-present SheetJS LLC, full text:
  https://www.apache.org/licenses/LICENSE-2.0). The reference results in
  `native/taide-native-app/tests/fixtures` were produced with that library.

### Emmet

- Source: https://github.com/emmetio/emmet and
  https://github.com/troy351/emmet-monaco-es
- License: MIT (see `## Full MIT License Text` above)
- Copyright (c) 2020 Sergey Chikuyonok (`emmet`)
- Copyright (c) 2017 Troy (`troy351`) — the `LICENSE` of `emmet-monaco-es`
  carries no name (`Copyright (c) 2017` only); attributed here from the
  `author`/`repository` fields of its `package.json`.
- The abbreviation engine and the completion rules in
  `native/taide-native-editor/src/emmet-*.rs` are adapted from `emmet` 2.4.11,
  `@emmetio/abbreviation` 2.3.3, `@emmetio/css-abbreviation` 2.1.8 and
  `emmet-monaco-es` 5.7.0. `native/taide-native-editor/emmet-license.txt` lists
  which file comes from which package.

### Ported source in `native/taide-native-ui`

- `src/editor-fold-keymap-defaults.json` adapts the original folding keyboard
  bindings from Monaco Editor 0.56.0 (MIT, Copyright (c) Microsoft Corporation),
  `editor/contrib/folding/browser/folding.js`. The same MIT text is retained in
  `native/taide-native-ui/LICENSE-MONACO-FIND`.

- `src/editor-minimap-layout.rs`, `src/editor-minimap.rs` and their native
  editor surface connections adapt layout, glyph blending, selection,
  slider and pointer/touch interactions from Monaco Editor 0.56.0 (MIT,
  Copyright (c) Microsoft Corporation):
  `editor/common/config/editorOptions.js`,
  `editor/browser/viewParts/minimap/minimap.js`, `minimap.css`,
  `editor/browser/viewParts/minimap/minimapCharRenderer.js` and
  `editor/browser/viewParts/minimap/minimapPreBaked.js`.
  `resources/minimap/scale-1.bin` and `scale-2.bin` contain the original
  prebaked glyph intensity data. `tests/fixtures/minimap-reference.txt`
  records results from executing the original layout and glyph renderer;
  `docs/utils/2026-10-09-native-minimap-reference.js` extracts these fixtures
  and assets. The same MIT text is retained in
  `native/taide-native-ui/LICENSE-MONACO-FIND`.

- `src/editor-find.rs`, `src/editor-find-widget.rs` and
  `src/editor-find-keymap-defaults.json` adapt the controller, widget,
  history and keyboard behavior of Monaco Editor 0.56.0 (MIT, Copyright (c)
  Microsoft Corporation), revision `f487add297079a02eb836810185b165e50cadabc`:
  `editor/contrib/find/browser/findController.js`, `findModel.js`,
  `findWidget.js`, `findOptionsWidget.js` and `findWidget.css`.
  The license text is retained in `native/taide-native-ui/LICENSE-MONACO-FIND`.

- `src/editor-display.rs`, `src/editor-caret.rs`, `src/editor-scroll.rs` and
  the native display paths in `src/editor_surface.rs` adapt Monaco Editor
  0.56.0 (MIT, Copyright (c) Microsoft Corporation):
  `editor/browser/viewParts/whitespace/whitespace.js`,
  `editor/browser/viewParts/rulers/rulers.js`,
  `editor/browser/viewParts/viewCursors/viewCursor.js`, `viewCursors.js`,
  `viewCursors.css`, `editor/common/viewLayout/viewLayout.js`,
  `editor/common/core/editorColorRegistry.js` and `base/common/scrollable.js`.
  The same MIT text is retained in `native/taide-native-ui/LICENSE-MONACO-FIND`.

- `src/editor-brackets.rs` and the bracket display paths in
  `src/editor-geometry.rs` adapt the bracket/indent guide display of Monaco
  Editor 0.56.0 (MIT, Copyright (c) Microsoft Corporation):
  `editor/browser/viewParts/indentGuides/indentGuides.js`,
  `indentGuides.css`, `editor/common/viewModel/viewModelLines.js` and
  `editor/common/core/editorColorRegistry.js`. Bracket matching adapts
  `editor/contrib/bracketMatching/browser/bracketMatching.js` and
  `bracketMatching.css`; widget focus and sticky inline decoration boundaries
  follow `editor/common/viewModel/inlineDecorations.js` and
  `editor/contrib/stickyScroll/browser/stickyScrollWidget.js`.
  The same MIT text is retained
  in `native/taide-native-ui/LICENSE-MONACO-FIND`.

- `src/diff-view.rs` adapts the revert gutter of the diff editor from Monaco
  Editor 0.56.0 (MIT, Copyright (c) Microsoft Corporation): the item, button
  placement and selection rules of
  `editor/browser/widget/diffEditor/features/gutterFeature.js` and
  `utils/editorGutter.js`, the column layout and `revertRangeMappings` of
  `diffEditorWidget.js`, the menu entries of `diffEditor.contribution.js` and
  the gutter rules of `style.css` in the same directory. The same MIT text is
  retained in `native/taide-native-ui/LICENSE-MONACO-FIND`.
  It also adapts the moved block display of `features/movedBlocksLinesFeature.js`
  (connection tracks, arrows and the Compare toggle), the moved block decorations
  of `components/diffEditorDecorations.js`, the alignment around other view
  zones of `components/diffEditorViewZones/diffEditorViewZones.js`
  (`computeRangeAlignment`, `getAdditionalLineHeights`), the collapsed region
  edges, fold glyph and breadcrumbs of `features/hideUnchangedRegionsFeature.js`
  and the `SymbolKinds.toIcon` table of `editor/common/languages.js`.
  The overview ruler adapts `features/overviewRulerFeature.js` (column widths,
  color zones and viewport), the slider size and position of
  `base/browser/ui/scrollbar/scrollbarState.js`, the pointer handling of
  `abstractScrollbar.js` in the same directory and the zone projection of
  `editor/common/viewModel/overviewZoneManager.js`; the cursor reveal of
  collapsed regions adapts the cursor listeners of
  `features/hideUnchangedRegionsFeature.js` and `showModifiedLine` of
  `diffEditorViewModel.js`.

### Restored egui/eframe documentation assets

- `native/vendor/egui-input/assets/ferris.png` and
  `native/vendor/eframe/data/icon.png` are unchanged
  documentation fixtures from egui/eframe 0.36.2, upstream commit
  `49682f8baa058bf49e011035cfbd6e825f88a5ef` in
  [emilk/egui](https://github.com/emilk/egui). The selected MIT license is
  retained in each vendor directory. `native/vendor/egui-input/assets/README.md` and
  `native/vendor/eframe/TAIDE-CHANGES.md` record the exact source paths, byte
  sizes and verified Git blob hashes.

### Ported source in `native/taide-native-syntax`

- `src/style-scopes.rs` ports the color and font style lookup of
  `@shikijs/monaco` 4.4.3 (MIT, Copyright (c) 2021 Pine Wu, Copyright (c) 2023
  Anthony Fu) and `toStandardTokenType` from Monaco Editor 0.56.0 (MIT,
  Copyright (c) Microsoft Corporation). The license texts are kept next to
  the code as `native/taide-native-syntax/LICENSE-SHIKI` and
  `native/taide-native-syntax/LICENSE-MONACO-SNIPPET`.
- `src/token-theme.rs` ports `normalizeTheme` from `@shikijs/primitive` 4.4.3
  and the rule list of `textmateThemeToMonacoTheme` from `@shikijs/monaco`
  4.4.3 (both MIT, same copyright holders as above), and the default token
  rule of `StandaloneTheme.tokenTheme` from Monaco Editor 0.56.0.
- `src/monaco-token-theme.rs` ports the token theme trie from Monaco Editor
  0.56.0 (`parseTokenTheme`, `resolveParsedTokenThemeRules`, `ColorMap`,
  `ThemeTrieElement`, `ThemeTrieElementRule`).
- `src/document-tokens.rs` and `src/token-worker.rs` port the line end state
  store and the tokenization stop rule from Monaco Editor 0.56.0
  (`TokenizationStateStore`, `TrackingTokenizationStateStore`).
- `src/grammar-registrations.rs` ports the language registration order of
  `@shikijs/primitive` 4.4.3 (`Resolver.addLanguage`,
  `Registry.loadLanguages`, `Registry.loadLanguage`, `resolveLangAlias`; MIT,
  same copyright holders as `@shikijs/monaco`) and follows the grammar cache
  rule of `@shikijs/vscode-textmate` 10.0.2 (`SyncRegistry.addGrammar`,
  `SyncRegistry.grammarForScopeName`; MIT, Copyright (c) Microsoft
  Corporation).
- `src/language-configuration.rs` ports the regular expression construction
  and the rule evaluation of Monaco Editor 0.56.0 (MIT, Copyright (c)
  Microsoft Corporation), all from `editor/common/languages` unless noted:
  `OnEnterSupport` of `supports/onEnter.js`, `IndentRulesSupport` of
  `supports/indentRules.js`, `CharacterPairSupport` of
  `supports/characterPair.js`, `groupFuzzyBrackets`,
  `getReversedRegexForBrackets`, `createBracketOrRegExp` and
  `BracketsUtils.findPrevBracketInRange` of `supports/richEditBrackets.js`,
  `LanguageBracketsConfiguration.getBracketRegExp` of
  `supports/languageBracketsConfiguration.js`, `BracketTokens.getRegExpStr`
  of `editor/common/model/bracketPairsTextModelPart/bracketPairsTree/brackets.js`
  and the marker pattern of
  `editor/contrib/folding/browser/indentRangeProvider.js`.

### Monaco language configurations in `native/taide-native-syntax`

- File: `native/taide-native-syntax/language-configurations/monaco.json`,
  generated by `docs/utils/2026-10-07-extract-monaco-language-configurations.ts`
  from `monaco-editor` 0.56.0 (MIT, Copyright (c) Microsoft Corporation).
- It holds the `conf` language configuration of the 22 Monaco language
  definitions that TAIDE's language ids use
  (`esm/vs/languages/definitions/<language>/<language>.js`), the JSON
  configuration of `esm/vs/languages/features/json/jsonMode.js` and the
  plain text configuration of
  `esm/vs/editor/common/languages/languageConfigurationRegistry.js`. Regular
  expressions are stored as their unchanged `source` and `flags`.
- `native/taide-native-syntax/tests/fixtures/language-configurations/reference.json`
  is generated by the same script. It records what Monaco's own classes
  return for those configurations on synthetic lines.
- The license text is kept next to the data as
  `native/taide-native-syntax/LICENSE-MONACO-SNIPPET`.

### Ported source in `native/taide-native-editor`

- `src/completion-preview.rs` and `src/completion-preview-view.rs` adapt
  suggest-preview insertion diff, inline text, hidden suffix and additional
  lines from Monaco Editor 0.56.0 (MIT, Copyright (c) Microsoft Corporation):
  `editor/contrib/inlineCompletions/browser/model/computeGhostText.js` and
  `editor/contrib/inlineCompletions/browser/view/ghostText/ghostTextView.js`.
  The preview fixtures record 9711 diff cases, 1344 snippet preparation
  cases and 12 view cases obtained by executing the installed original code.
  The MIT text is retained in
  `native/taide-native-editor/LICENSE-MONACO-SNIPPET`.

- `src/completion.rs`, `src/completion-filter.rs` and
  `src/completion-model.rs` adapt completion edit ranges, multi-cursor
  overwrite, snippet preparation, fuzzy scoring and incremental ranking from
  Monaco Editor 0.56.0 (MIT, Copyright (c) Microsoft Corporation):
  `editor/contrib/suggest/browser/suggestController.js`, `completionModel.js`,
  `editor/contrib/snippet/browser/snippetSession.js` and
  `base/common/filters.js`. The completion filter reference fixture contains
  8100 samples produced by executing the original scorer. The MIT text is
  retained in `native/taide-native-editor/LICENSE-MONACO-SNIPPET`.

    The completion model reference executes the original `CompletionModel`,
    item constructor and comparator for 17 context changes in five scenarios.

- `native/taide-native-app/src/editor-completion-supply.rs` adapts word
  completion grouping, document order, numeric filtering and edit ranges
  from Monaco Editor 0.56.0 `editor/browser/services/editorWorkerService.js`
  and `editor/common/services/editorWebWorker.js` (MIT, Copyright (c)
  Microsoft Corporation). Its reference fixture executes the original
  worker for 165 cases and JavaScript Number for 4680 cases. The MIT text
  is retained in `native/taide-native-editor/LICENSE-MONACO-SNIPPET`.

- `native/taide-native-ui/src/editor-completion.rs` and its native app
  provider adapt suggestion list/details layout, keyboard selection,
  resizing and clipboard-dependent snippet preparation from Monaco Editor
  0.56.0 `editor/contrib/suggest/browser/suggestWidget.js`,
  `suggestWidgetDetails.js`, `suggestWidgetRenderer.js`, `suggestMemory.js`,
  `suggestModel.js`, `suggestController.js`, `media/suggest.css`,
  `base/browser/ui/list/listWidget.js` and `base/browser/ui/resizable/resizable.js`
  (MIT, Copyright (c) Microsoft Corporation). The MIT text is retained in
  `native/taide-native-editor/LICENSE-MONACO-SNIPPET`.

- `src/sticky-model.rs`, `native/taide-native-ui/src/editor-sticky-scroll.rs`
  and their editor surface connections adapt nested scope selection,
  push-off layout, hidden range filtering, rendering and interactions from
  Monaco Editor 0.56.0 (MIT, Copyright (c) Microsoft Corporation):
  `editor/contrib/stickyScroll/browser/stickyScrollProvider.js`,
  `stickyScrollModelProvider.js`, `stickyScrollController.js`,
  `stickyScrollWidget.js`, `stickyScrollActions.js` and `stickyScroll.css`.
  `native/taide-native-editor/tests/fixtures/sticky-scroll-reference.txt`
  records 357 results obtained by executing the original provider/controller
  methods with synthetic document and viewport data. The MIT text is retained
  in `native/taide-native-editor/LICENSE-MONACO-SNIPPET` and
  `native/taide-native-ui/LICENSE-MONACO-FIND`.

- `src/document-symbols.rs` and `native/taide-native-app/src/editor-symbols.rs`
  adapt the outline selection-range headers, provider preference and coverage
  selection from the same Monaco sticky scroll model provider. The `@` palette
  normalization, preorder breadcrumbs and interaction contract follow TAIDE's
  existing TypeScript implementation. `native/taide-native-app/resources/icons/braces.svg`
  carries the Braces geometry from `lucide-react` 1.28.0 (ISC, Copyright (c)
  Lucide Icons and Contributors); the ISC text is retained in the adjacent
  `resources/icons/LICENSE.txt`.

- `native/taide-native-app/src/breadcrumb-menu.rs` adapts sibling-menu keyboard
  navigation, focus restoration and typeahead from `@radix-ui/react-menu`
  2.1.24 (MIT, Copyright (c) 2022 WorkOS). The MIT text is retained in
  `native/taide-native-app/LICENSE-RADIX-MENU`. The seven additional symbol/tree
  SVG files in `native/taide-native-app/resources/icons` carry geometry from
  `lucide-react` 1.28.0 under the same adjacent ISC license.

- The search panel and search editor SVG files `case-sensitive.svg`,
  `check.svg`, `eye-off.svg`, `history.svg`, `regex.svg`, `replace-all.svg`
  and `whole-word.svg` in `native/taide-native-app/resources/icons` carry
  geometry from `lucide-react` 1.28.0 (ISC, Copyright (c) Lucide Icons and
  Contributors) under the same adjacent `resources/icons/LICENSE.txt`.

- The shared widget icon SVG files `chevron-down.svg`, `chevrons-down-up.svg`,
  `columns-2.svg`, `file-plus.svg` and `folder-plus.svg` in
  `native/taide-native-app/resources/icons` carry geometry from `lucide-react`
  1.28.0 (ISC, Copyright (c) Lucide Icons and Contributors) under the same
  adjacent `resources/icons/LICENSE.txt`.

- The project display icon SVG files in
  `native/taide-native-app/resources/project-icons` carry geometry from
  `lucide-react` 1.28.0 (ISC, Copyright (c) Lucide Icons and Contributors); the
  ISC text is retained in the adjacent `resources/project-icons/LICENSE.txt`.

- The toast type icons `success.svg`, `info.svg`, `warning.svg`, `error.svg`
  and the close button icon `close.svg` in
  `native/taide-native-app/resources/toasts` carry geometry from `sonner`
  2.0.7 (MIT, Copyright (c) 2023 Emil Kowalski); the MIT text is retained in
  the adjacent `resources/toasts/LICENSE.md`.

- `native/taide-native-editor/src/symbol-locations.rs`,
  `native/taide-native-ui/src/editor-locations.rs`,
  `native/taide-native-ui/src/editor-definition-link.rs` and
  `native/taide-native-app/src/editor-locations.rs` adapt location ordering,
  reference grouping, inline peek layout, navigation, focus and definition
  link interactions from Monaco Editor 0.56.0 (MIT, Copyright (c) Microsoft
  Corporation): `editor/contrib/gotoSymbol/browser/goToCommands.js`,
  `link/goToDefinitionAtPosition.js`, `referencesModel.js`,
  `peek/referencesController.js`, `peek/referencesWidget.js`,
  `peek/referencesTree.js` and their associated styles. The same MIT text
  is retained in `native/taide-native-editor/LICENSE-MONACO-SNIPPET` and
  `native/taide-native-ui/LICENSE-MONACO-FIND`.

- `src/find.rs` and `src/find-replacement.rs` adapt the search driving,
  word boundary, newline, empty match, replacement parsing and case
  preservation rules from Monaco Editor 0.56.0 (MIT, Copyright (c)
  Microsoft Corporation), revision
  `f487add297079a02eb836810185b165e50cadabc`:
  `editor/common/model/textModelSearch.js`,
  `editor/contrib/find/browser/replacePattern.js` and
  `base/common/search.js`. The license text is retained in
  `native/taide-native-editor/LICENSE-MONACO-SNIPPET`.
- `src/line-tokens.rs` ports the invalid line range queue
  (`RangePriorityQueueImpl`, `OffsetRange.addRange`) and the line token
  editing rules (`ContiguousTokensStore.acceptEdit`,
  `ContiguousTokensEditing`) from Monaco Editor 0.56.0 (MIT, Copyright (c)
  Microsoft Corporation). The license text is kept next to the code as
  `native/taide-native-editor/LICENSE-MONACO-SNIPPET`.
- `src/bracket-model.rs` adapts bracket pairing, nesting and indentation
  behavior from Monaco Editor 0.56.0 (MIT, Copyright (c) Microsoft
  Corporation): `editor/common/model/bracketPairsTextModelPart/bracketPairsTree`,
  `editor/common/model/guidesTextModelPart.js` and
  `editor/common/languages/supports/languageBracketsConfiguration.js`.
  `native/taide-native-syntax/tests/fixtures/bracket-display-reference.json`
  records results obtained by directly executing these original model APIs.
  `tests/fixtures/bracket-matching-reference.json` in that same syntax crate
  records near/enclosing results from `BracketPairsTextModelPart` in
  `editor/common/model/bracketPairsTextModelPart/bracketPairsImpl.js`, executed
  by `docs/utils/2026-10-09-native-bracket-matching-reference.js`.
  The same MIT text is retained in
  `native/taide-native-editor/LICENSE-MONACO-SNIPPET`.
- `src/folding.rs` ports the indentation based folding of Monaco Editor
  0.56.0 (MIT, Copyright (c) Microsoft Corporation), all from
  `editor/contrib/folding/browser` unless noted: the region computation of
  `indentRangeProvider.js` (`computeRanges`, `RangesCollector.insertFirst`,
  `RangesCollector.toIndentRanges`) with `computeIndentLevel` from
  `editor/common/model/utils.js`, the region merge and lookup of
  `foldingRanges.js` (`FoldingRegions.sanitizeAndMerge`,
  `FoldingRegions.ensureParentIndices`, `FoldingRegions.findRange`), the
  collapse state rules of `foldingModel.js` (`FoldingModel.update`,
  `FoldingModel.toggleCollapseState`, `FoldingModel.getAllRegionsAtLine`,
  `FoldingModel.getRegionAtLine`, `FoldingModel.getRegionsInside`,
  `toggleCollapseState`, `setCollapseStateLevelsDown`, `setCollapseStateUp`,
  `setCollapseStateForRest`, `getParentFoldLine`, `getPreviousFoldLine`,
  `getNextFoldLine`), the hidden range rules of `hiddenRangeModel.js`
  (`HiddenRangeModel.updateHiddenRanges`,
  `HiddenRangeModel.adjustSelections`) and the click and caret reveal rules
  of `folding.js` (`FoldingController.onEditorMouseUp`,
  `FoldingController.revealCursor`). The marker and off-side handling of
  `computeRanges`, `setCollapseStateForMatchingLines` of `foldingModel.js`
  and the line tests of `FoldAllBlockCommentsAction`, `FoldAllRegionsAction`
  and `UnfoldAllRegionsAction` of `folding.js` are ported in the same file.
  The license text is the same
  `native/taide-native-editor/LICENSE-MONACO-SNIPPET`.
- `src/syntax-folding.rs` adapts provider ordering, range sanitization and
  depth-based range limiting from `syntaxRangeProvider.js` in the same Monaco
  folding directory. The manual range creation/removal and imports toggle in
  `src/folding.rs` adapt the corresponding actions and controller in
  `folding.js`. The same MIT copyright and license above apply.
- `src/indent.rs` adapts document indentation detection and conversion from
  Monaco Editor 0.56.0 (MIT, Copyright (c) Microsoft Corporation):
  `editor/common/model/indentationGuesser.js` and
  `editor/contrib/indentation/browser/indentation.js`. Its reindent commands
  use the language rule and token processing in `src/auto-indent.rs`,
  adapted from `getReindentEditOperations` in
  `editor/contrib/indentation/common/indentation.js`. The license text is
  `native/taide-native-editor/LICENSE-MONACO-SNIPPET`.

- `src/auto-indent.rs`, `src/auto-closing.rs`, `src/language-typing.rs` and
  `src/language-configuration.rs` port the typing rules of Monaco Editor
  0.56.0 (MIT, Copyright (c) Microsoft Corporation), all from `editor/common`:
  `EnterOperation._enter`, `AutoIndentOperation`,
  `AutoClosingOvertypeOperation`, `AutoClosingOpenCharTypeOperation`,
  `SurroundSelectionOperation`, `InterceptorElectricCharOperation` and
  `isAutoClosingOvertype` of `cursor/cursorTypeEditOperations.js`,
  `TypeOperations.typeWithInterceptors` and
  `TypeOperations.compositionEndWithInterceptors` of
  `cursor/cursorTypeOperations.js`,
  `DeleteOperations.isAutoClosingPairDelete` of
  `cursor/cursorDeleteOperations.js`, `AutoClosedAction` of
  `cursor/cursor.js`, `SurroundSelectionCommand` of
  `commands/surroundSelectionCommand.js`, `getEnterAction` of
  `languages/enterAction.js`, `getInheritIndentForLine`, `getIndentForEnter`
  and `getIndentActionForType` of `languages/autoIndent.js`,
  `IndentationContextProcessor` and `IndentationLineProcessor` of
  `languages/supports/indentationLineProcessor.js`,
  `StandardAutoClosingPairConditional` of
  `languages/languageConfiguration.js`,
  `BracketElectricCharacterSupport.onElectricCharacter` of
  `languages/supports/electricCharacter.js` and the closing bracket rule of
  the bracket pair parser in
  `model/bracketPairsTextModelPart/bracketPairsTree/parser.js`. The license
  text is the same `native/taide-native-editor/LICENSE-MONACO-SNIPPET`.
- `src/web-data/css-data.rs` is generated by
  `docs/utils/2026-11-09-css-web-data.mjs` from the CSS data of
  `vscode-css-languageservice` bundled in `monaco-editor` 0.56.0 (MIT,
  Copyright (c) Microsoft Corporation): the property names and standard
  status and the at-rule names of `data/webCustomData.js` (itself generated
  from `@vscode/web-custom-data`) as collected by
  `languageFacts/dataManager.js`, and the named colors of
  `languageFacts/colors.js`. It also holds the properties (with their
  relevance, restrictions and values), at-rules, pseudo-classes and
  pseudo-elements of that data with the descriptions
  `languageFacts/entry.js` `getEntryDescription` renders for them (including
  the MDN reference links of the data), the keyword, function, unit and
  element tables of `languageFacts/builtinData.js`, the color keywords and
  color functions of `languageFacts/colors.js`, and the Sass function, at-rule
  and module tables of `services/scssCompletion.js`. The CSS completion,
  hover and selector printing of `native/taide-native-editor/src/css-completion.rs`
  and `css-hover.rs` are reimplementations of `services/cssCompletion.js`,
  `services/scssCompletion.js`, `services/cssHover.js` and
  `services/selectorPrinting.js` of the same package. The license text is the
  same `native/taide-native-editor/LICENSE-MONACO-SNIPPET`.
- `src/web-data/html-data.rs` is generated by
  `docs/utils/2026-11-10-html-web-data.mjs` from the HTML data of
  `vscode-html-languageservice` bundled in `monaco-editor` 0.56.0 (MIT,
  Copyright (c) Microsoft Corporation): the tags, global attributes and value
  sets of `languageFacts/data/webCustomData.js` (itself generated from
  `@vscode/web-custom-data`) with the markdown `languageFacts/dataProvider.js`
  `generateDocumentation` renders for them (including the MDN reference links
  of the data), and the named character references of
  `parser/htmlEntities.js`. The HTML completion, hover, document highlights
  and rename of `native/taide-native-editor/src/html-completion.rs`,
  `html-hover.rs`, `html-highlighting.rs` and `html-rename.rs` are
  reimplementations of `services/htmlCompletion.js`, `services/htmlHover.js`,
  `services/htmlHighlighting.js` and `services/htmlRename.js` of the same
  package. The license text is the same
  `native/taide-native-editor/LICENSE-MONACO-SNIPPET`.

- `src/diff-refine.rs` adapts the character level diff refinement of the diff
  editor from Monaco Editor 0.56.0 (MIT, Copyright (c) Microsoft Corporation):
  `refineDiff` of
  `editor/common/diff/defaultLinesDiffComputer/defaultLinesDiffComputer.js`,
  `toRangeMapping2` of `editor/common/diff/rangeMapping.js`,
  `algorithms/diffAlgorithm.js`, `algorithms/dynamicProgrammingDiffing.js`,
  `algorithms/myersDiffAlgorithm.js`, `linesSliceCharSequence.js` and
  `optimizeSequenceDiffs`, `extendDiffsToEntireWordIfAppropriate`,
  `removeShortMatches` and `removeVeryShortMatchingTextBetweenLongDiffs` of
  `heuristicSequenceOptimizations.js` in the same directory. The reference
  fixture records 340 cases produced by executing the installed original
  code. The license text is the same
  `native/taide-native-editor/LICENSE-MONACO-SNIPPET`.

- `src/diff-moves.rs` adapts the moved block detection of the diff editor from
  Monaco Editor 0.56.0 (MIT, Copyright (c) Microsoft Corporation):
  `computeMovedLines.js` and `LineRangeFragment` of `utils.js` in
  `editor/common/diff/defaultLinesDiffComputer/`, `computeMoves` of
  `defaultLinesDiffComputer.js`, `lineRangeMappingFromRangeMappings` and
  `getLineRangeMapping` of `editor/common/diff/rangeMapping.js`,
  `LineRangeSet` of `editor/common/core/ranges/lineRange.js` and
  `MonotonousArray` of `base/common/arraysFind.js`. The reference fixture
  records 503 cases produced by executing the installed original code. The
  license text is the same `native/taide-native-editor/LICENSE-MONACO-SNIPPET`.

- `src/unicode-data.rs` is generated by
  `docs/utils/2026-11-09-monaco-unicode-links-oracle.mjs` from the
  ambiguous and invisible character tables of `base/common/strings.js` in
  Monaco Editor 0.56.0 (MIT, Copyright (c) Microsoft Corporation).
  `src/unicode-highlight.rs` ports `computeUnicodeHighlights` and
  `computeUnicodeHighlightReason` of
  `editor/common/services/unicodeTextModelHighlighter.js`,
  `src/link-computer.rs` ports `LinkComputer` of
  `editor/common/languages/linkComputer.js`, `src/section-headers.rs` ports
  `findSectionHeaders` of `editor/common/services/findSectionHeaders.js`, and
  `src/semantic-tokens.rs` adapts the token decoding of
  `editor/common/services/semanticTokensProviderStyling.js` and the edit
  tracking of `editor/common/tokens/sparseMultilineTokens.js`. The fixtures
  `tests/fixtures/unicode-highlight-oracle.rs` and
  `tests/fixtures/link-computer-oracle.rs` hold outputs of the same Monaco
  functions. The license text is the same
  `native/taide-native-editor/LICENSE-MONACO-SNIPPET`.

- `src/inplace-replace.rs` ports `BasicInplaceReplace` of
  `editor/common/languages/supports/inplaceReplaceSupport.js` and the value-set
  selection rules of `editor/contrib/inPlaceReplace/browser/inPlaceReplace.js`,
  `inPlaceReplaceCommand.js` and `editor/common/services/editorWebWorker.js`
  in Monaco Editor 0.56.0 (MIT, Copyright (c) Microsoft Corporation). The
  fixture `tests/fixtures/inplace-replace-oracle.rs` holds outputs of the
  installed original, produced by
  `docs/utils/2026-11-30-monaco-inplace-replace-oracle.mjs`.
  `native/taide-native-app/src/editor-rich-copy.rs` ports `getRichTextToCopy`
  of `editor/common/viewModel/viewModelImpl.js` and `tokenizeLineToHTML` of
  `editor/common/languages/textToHtmlTokenizer.js`; its fixture
  `native/taide-native-app/tests/fixtures/rich-copy-oracle.rs` comes from
  `docs/utils/2026-11-30-monaco-rich-copy-oracle.mjs`. The license text is the
  same `native/taide-native-editor/LICENSE-MONACO-SNIPPET`.

### TypeScript language service in `native/taide-native-app`

- `resources/typescript/typescriptServices.js.gz` and
  `resources/typescript/lib.js.gz` are generated by
  `docs/utils/2026-11-30-typescript-resources.mjs` from
  `esm/vs/languages/features/typescript/lib/typescriptServices.js` and
  `lib.js` of `monaco-editor` 0.56.0. They are the TypeScript 5.9.3 compiler and
  language service and its standard library declaration files (TypeScript,
  Apache-2.0, Copyright (c) Microsoft Corporation; full text:
  https://www.apache.org/licenses/LICENSE-2.0). Only the final `export`
  statement of each file is removed before gzip compression, so the Apache-2.0
  headers of the original files are kept. The app runs them with the
  JavaScriptCore framework of macOS, which is linked from the system and not
  bundled.
- `resources/typescript/host.js` adapts the language service host of
  `TypeScriptWorker` in `esm/vs/languages/features/typescript/tsWorker.js`, and
  `src/editor-typescript.rs` adapts `DiagnosticsAdapter`, `OutlineAdapter` and
  `flattenDiagnosticMessageText` of `languageFeatures.js` in the same directory
  of Monaco Editor 0.56.0 (MIT, Copyright (c) Microsoft Corporation). The
  fixture `tests/fixtures/typescript-service-oracle.rs` holds outputs of the
  installed original code, produced by
  `docs/utils/2026-11-30-typescript-service-oracle.mjs`. The license text is
  the same `native/taide-native-editor/LICENSE-MONACO-SNIPPET`.

---

## Downloaded Language Servers

The entries below use the `download` install strategy in
`crates/taide-lsp/resources/lsp-servers.json` — TAIDE's LSP installer fetches the
listed release artifact from the upstream project directly, verifies it by
SHA-256, and unpacks it into `{appData}/lsp/<server>/<version>/`. No source
or binary code from these projects is committed to the TAIDE repository or
embedded in the TAIDE application bundle; each is retrieved by the end user's
own running copy of TAIDE, on demand, from the upstream project's own release
infrastructure. Language servers installed via a system toolchain (`go
install`, `gem install`, Coursier, GHCup) or detected from an existing SDK
(Dart/Flutter, Xcode) are not listed here — TAIDE never downloads or
redistributes those.

### Eclipse JDT Language Server (jdtls)

- Bundled as: `jdtls`
- Source: https://github.com/eclipse-jdtls/eclipse.jdt.ls
- License: EPL-2.0 (Eclipse Public License 2.0) — full text:
  https://www.eclipse.org/legal/epl-2.0/
- Copyright (c) the Eclipse JDT Language Server contributors

### clangd

- Bundled as: `clangd`
- Source: https://github.com/clangd/clangd (upstream: LLVM/clang-tools-extra)
- License: Apache-2.0 WITH LLVM-exception — full text:
  https://llvm.org/LICENSE.txt
- Copyright (c) the LLVM Project contributors

### Expert (Elixir)

- Bundled as: `expert`
- Source: https://github.com/expert-lsp/expert (formerly `elixir-lang/expert`)
- License: Apache-2.0 — full text: https://www.apache.org/licenses/LICENSE-2.0
- Copyright (c) the Expert contributors
- Note: the project is in alpha (per upstream README). The settings UI should
  surface this to users before they trigger an install.

### lua-language-server

- Bundled as: `luaLanguageServer`
- Source: https://github.com/LuaLS/lua-language-server
- License: MIT (see `## Full MIT License Text` above)
- Copyright (c) the LuaLS / lua-language-server contributors — see the
  archive's own `LICENSE` file for the exact notice

### Taplo (TOML)

- Bundled as: `taplo`
- Source: https://github.com/tamasfe/taplo
- License: MIT (see `## Full MIT License Text` above)
- Copyright (c) the Taplo contributors — see the archive's own `LICENSE`
  file for the exact notice

### zls (Zig)

- Bundled as: `zls`
- Source: https://github.com/zigtools/zls
- License: MIT (see `## Full MIT License Text` above)
- Copyright (c) the zigtools / zls contributors — see the archive's own
  `LICENSE` file for the exact notice

### terraform-ls

- Bundled as: `terraformLs`
- Source: https://github.com/hashicorp/terraform-ls
- License: MPL-2.0 (Mozilla Public License 2.0) — full text:
  https://www.mozilla.org/en-US/MPL/2.0/
- Copyright (c) HashiCorp, Inc.

### Kotlin LSP (JetBrains)

- Bundled as: `kotlinLsp`
- Source: https://github.com/Kotlin/kotlin-lsp
- License: the `kotlin-lsp` repository is Apache-2.0, but the distributed
  release archive bundles a JetBrains Runtime (JBR) and, per the project's
  own README, "proprietary parts of JetBrains Air and Fleet". This is **not**
  a pure Apache-2.0 redistribution — copyright/license notices from
  `license/` inside the release archive should be reviewed before any wider
  redistribution of a cached copy, beyond the on-demand per-user download
  TAIDE performs.
- Copyright (c) JetBrains s.r.o.
- Note: the project is in alpha (per upstream README). The settings UI should
  surface this to users before they trigger an install.

---

## Runtime Dependencies (summary)

The full dependency inventory is `native/taide-native-app/Cargo.lock` (app) and
the root `Cargo.lock` (`taide-cli`); this section records the license classes
found there so the Apache-2.0 notice requirement is met and any non-permissive
terms are visible at a glance. Surveyed 2026-12-22 with `cargo tree -e normal
--target aarch64-apple-darwin` over both manifests.

### Native editor documentation Markdown

`native/taide-native-editor/src/documentation.rs` and the native UI/app
`editor-documentation*` paths adapt the hover/parameter hints model,
keyboard/pointer/resize interactions and theme/layout rules from Monaco
Editor 0.56.0 (MIT, Copyright (c) Microsoft Corporation), revision
`f487add297079a02eb836810185b165e50cadabc`. The language aliases JSON is
extracted from its language registration files. The native app
`src/editor-markup-autolinks.rs` adapts the bundled Marked GFM URL/email
and punctuation expressions from `base/common/marked/marked.js` (MIT,
Copyright (c) 2011-2024 Christopher Jeffrey). The Monaco/Marked license
texts are retained in `native/taide-native-app/LICENSE-MARKED` and
`native/taide-native-editor/LICENSE-MONACO-SNIPPET`, with the original
package notices retained as well.

The app uses unmodified `pulldown-cmark` 0.13.4 (MIT) and
`unicase` 2.10.0 (MIT OR Apache-2.0) for LSP documentation Markdown parsing.
The parser is confined to `native/taide-native-app/src/editor-markup.rs`;
its HTML output and CLI features are disabled. The editor and UI consume
plain display structures without adding a Markdown or syntax engine.
Upstream license: https://github.com/pulldown-cmark/pulldown-cmark/blob/v0.13.4/LICENSE

### Rust crates (compiled into the app binary)

- MIT and/or Apache-2.0 (dual or either) — the large majority, including
  `egui`/`eframe`, `wgpu`, `winit` (Apache-2.0), `alacritty_terminal`
  (Apache-2.0), `wry`, `rhwp` (MIT, Copyright (c) 2025-2026 Edward Kim),
  `calamine` (MIT), `tokio`, `serde`, `git2`/`libgit2-sys`, `portable-pty`,
  `reqwest`, `rustls` (Apache-2.0 OR ISC OR MIT), `ring` (Apache-2.0 AND ISC),
  `keyring`, `fontdb`, `sysinfo`. Apache-2.0 full text:
  https://www.apache.org/licenses/LICENSE-2.0
- Eight of them are modified copies in `native/vendor` (`eframe`, `egui`,
  `vte`, `alacritty_terminal`, `wry`, `rhwp`, `cfb`, `zip`). Each folder keeps
  the upstream license file; `native/vendor/README.md` lists the upstream
  versions and `native/vendor/rhwp/THIRD_PARTY_LICENSES.md` the notices of
  `rhwp` itself.
- Unicode-3.0 — the ICU4X crates (`icu_*`, `zerovec`, `yoke`, `tinystr`, …).
- CDLA-Permissive-2.0 — `webpki-roots` (Mozilla CA bundle).
- ISC — `libloading`, `untrusted`, `rustls-webpki`.
- Zlib, BSD-2-Clause, BSD-3-Clause, Unlicense, CC0-1.0 — a handful of small
  crates (`foldhash`, `slotmap`, `arrayref`, `tiny-skia`, `subtle`,
  `walkdir`, `notify`).
- `ferriki-textmate` (MIT OR Apache-2.0) and `ferroni` (BSD-2-Clause) — see
  "Native syntax highlighting engine" above.
- `epaint_default_fonts` — its fonts are covered by "egui default fonts" above.
- **MPL-2.0 (file-level copyleft)** — `cssparser`, `cssparser-macros`,
  `selectors`, `dtoa-short` (through `dom_query`) and `option-ext` (through
  `dirs`). TAIDE uses them unmodified, as it does the HCL grammar above;
  modifying any of these files would require publishing that file's source.

### Vendored native libraries (statically linked)

| Library      | Via                         | License                                                                  |
| ------------ | --------------------------- | ------------------------------------------------------------------------ |
| libgit2 1.9  | `git2` (`vendored-libgit2`) | GPL-2.0 with linking exception (permits linking into an MIT application) |
| OpenSSL 3    | `git2` (`vendored-openssl`) | Apache-2.0                                                               |
| libssh2      | `git2` (`ssh`)              | BSD-3-Clause                                                             |
| liblzma (xz) | `xz2` (`static`)            | 0BSD / public domain                                                     |
| zlib         | `libz-sys`                  | Zlib                                                                     |

Language servers are never bundled (see "Downloaded Language Servers" above),
so their licenses — including the proprietary parts of the JetBrains Kotlin
LSP archive — do not attach to the TAIDE application.

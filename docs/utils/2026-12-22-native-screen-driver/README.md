# native 화면을 창 없이 찍어 원본 캡처와 비교하는 도구

2026-12-22 화면 원본 대조에서 만들었습니다. 결과와 배경은 `docs/quality-assurance/2026-12-22-native-screen-parity-audit.md`에 있습니다.

| 파일 | 하는 일 |
| --- | --- |
| `driver/` | `native/taide-native-app`을 창 없이 돌리는 실행 파일의 소스. 시나리오대로 누르고 입력한 뒤 화면을 PNG로, 그려진 글자와 접근성 노드의 좌표를 JSON으로 저장함 |
| `setup.sh <parity 폴더> <이름> <worktree>` | 그 worktree의 코드를 쓰는 드라이버 crate를 `<parity 폴더>/drivers/<이름>`에 만듦 |
| `shot.sh <parity 폴더> <이름> <target 폴더> <시나리오>` | 데이터 폴더를 기준 복사본에서 새로 만들고 시나리오를 실행함. 결과는 `<parity 폴더>/lanes/<이름>/shots` |
| `compare.py <원본 png> <native png> [--box x0,y0,x1,y1] [--spans] [--zoom n] [--out png]` | 두 캡처의 같은 상자를 확대해 붙인 그림과, 글자·선이 있는 행·열의 좌표, 잉크 양을 냄. Pillow 필요 |
| `hidden_text.py <캡처 폴더> [이름 ...]` | JSON에는 있는데 PNG에서는 보이지 않는 글자를 찾음(그린 뒤 다른 도형이 덮은 경우). 열린 메뉴·대화상자 뒤에 가린 것도 나오므로 자리를 보고 가림. Pillow 필요 |
| `scenarios/` | 아래 표의 캡처를 만드는 시나리오 |
| `rust-sample/` | 실제 rust-analyzer로 진단·렌즈·힌트를 보는 작은 Cargo 프로젝트. `setup.sh`가 `<parity 폴더>/lanes/<이름>/rust-sample`에 복사함 |

parity 폴더는 이 기기에서 `/Users/hyunseokbyun/development/TAIDE-lanes/parity`이고 저장소 밖에 있습니다. 표본 프로젝트(`sample/`), 원본이 저장한 데이터 복사본(`native-data-base/`), 원본 캡처(`shots/old`)와 고치기 전 native 캡처(`shots/native`)가 들어 있습니다.

## 빌드와 실행

```bash
bash docs/utils/2026-12-22-native-screen-driver/setup.sh <parity> <이름> <worktree>
cargo build --quiet --manifest-path <parity>/drivers/<이름>/Cargo.toml --offline --target-dir <target>
bash docs/utils/2026-12-22-native-screen-driver/shot.sh <parity> <이름> <target> docs/utils/2026-12-22-native-screen-driver/scenarios/g2.json
```

드라이버는 실제 앱의 `eframe::App` 구현을 그대로 부르고, wgpu로 화면 밖 텍스처에 그립니다. macOS 창을 만들지 않으므로 제목 줄의 신호등 단추, WKWebView 미리보기(HTML·비디오), 네이티브 메뉴는 찍히지 않습니다.

## 시나리오

`data_dir`과 `out`은 `shot.sh`가 채웁니다. `size`는 point, `scale`은 배율(기본 2, 원본 캡처와 비교할 때는 1), `settings`는 설정 파일에 덮어쓸 값, `text_gamma`·`hinting`은 글자 농도 실험용입니다.

`steps`의 `op`: `settle`(ms 동안 프레임을 돌림), `wait`(글자가 나올 때까지 최대 20초), `move`, `click`(`text`·`label`·`at` 가운데 하나. `exact`, `within`, `nth`, `offset`, `button`, `count`), `drag`(`to`), `leave`, `key`(`key`, `mods`는 "cmd shift alt ctrl"), `type`, `scroll`(`delta`), `capture`(`name`), `cover`(`text`가 든 글자의 자리를 앞뒤로 덮는 도형을 그린 순서대로 출력. 글자가 JSON에는 있는데 그림에 없을 때 씀).

| 시나리오 | 만드는 캡처 |
| --- | --- |
| `g1.json` | 02-editor-ts, 03-editor-rust, 04-problems, 05-problems-closed |
| `g2.json` | 06-search-empty, 07-search-results, 08-git, 11-git-stash-open, 12-git-commit-detail, 09-outline |
| `g3.json` | 14-git-row-menu, 15-branch-menu, 16-graph-menu, 17-tag-dialog, 13-git-diff |
| `g4.json` | 10-settings, 20-settings-01, 20-settings-02, 20-settings-03, 20-settings-04, 20-settings-05, 20-settings-06, 20-settings-07, 20-settings-08, 20-settings-09, 20-settings-10, 20-settings-11, 20-settings-12, 20-settings-13 |
| `g5.json` | 40-keybindings, 41-snippets, 42-theme-editor |
| `g6.json` | 43-palette-commands, 44-quick-open, 45-quick-open-query, 46-find-replace |
| `g7.json` | 50-markdown-source, 50-markdown-preview, 51-csv, 52-svg, 53-png, 54-json, 55-terminal |
| `g8.json` | 56-explorer-menu, 59-delete-dialog, 60-explorer-rename, 57-tab-menu, 58-new-tab-menu, 61-project-menu, 62-project-context, 66-project-display-dialog, 63-tooltip, 64-system-usage |
| `h1.json` | 42-theme-editor |
| `h2.json` | 53-png, 54-json, 55-terminal |
| `h3.json` | 57-tab-menu-split, 65-split-right |
| `h4.json` | 70-light-editor, 71-light-git, 72-light-settings |
| `rust.json` | rust6-idle, rust6-scroll, rust6-hover(실제 rust-analyzer 필요. `open`의 경로를 실제 경로로 바꿔 씀. 원본 캡처는 없음) |
| `n01.json` | 02-editor-ts, 01-welcome |
| `readme.json` | main(저장소 `README.md`의 `docs/assets/screenshot.png`. `open`을 저장소 복제본의 경로로 바꾸고, 변경 표시가 보이도록 복제본의 `crates/taide-task/src/service.rs`와 `Cargo.toml`을 조금 고친 뒤 실행. 터미널 프롬프트에 개인 정보가 나오지 않게 `ZDOTDIR`를 빈 `.zshrc` 폴더로, `GIT_PAGER`를 `cat`으로 줌) |

- JSON에 글자가 있다고 화면에 보이는 것은 아닙니다. 그린 뒤 다른 도형이 덮을 수 있으므로(2026-12-22에 CodeLens에서 실제로 있었음) PNG도 함께 봅니다.
- 원본의 `43-palette-commands.png`는 명령 팔레트가 아니라 단축키 편집기가 떠 있는 화면이라 비교에 쓸 수 없습니다. 팔레트는 `44-quick-open`과 `45-quick-open-query`로 봅니다.
- 원본의 `20-settings-13.png`(성능 진단)는 원본을 개발 모드로 띄워서 나온 항목으로 보이고 native 목차에는 없습니다.
- `57-tab-menu`는 원본에서 창이 둘로 나뉜 상태라 `57-tab-menu-split`과 비교합니다.

## 원본 캡처의 한계

원본은 개발 서버에 넣은 script로 조종했습니다. 그래서 CSS `:hover`가 적용되지 않았고, 모니터 색 프로필 때문에 색이 1~2 단계 다르며, 배율 1이라 글자 폭이 정수로 반올림돼 있습니다.

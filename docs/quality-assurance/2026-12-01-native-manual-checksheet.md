# native 앱 사용자 실기 체크시트 (2026-12-01)

> 대상: Rust-native TAIDE(`native/taide-native-app`)를 사용자가 직접 켜서 확인하는 실기(P23)와, 실제 환경에 닿는 확인(P01~P15) 가운데 GUI 조작이 필요한 것.
> 근거 결정: `docs/acknowledge/2026-12-01-native-user-decisions.md` 1·2번("실기는 테스트 체크시트만 만들어서 나한테 알려줘", "전부 허용").
> 작성 기준: 브랜치 `to_rust_native` 커밋 `bd25ca68`. 갱신(2026-12-01): shell-15(기본 데이터 경로)는 병합돼 "뒤 단계" (가)가 O절로 바뀌었습니다. 장애 경계 확대(boundary-2)도 병합돼 "뒤 단계" (나)가 R절로 바뀌었습니다. 같은 날 병합된 기능은 Q절에 있습니다.
> 명령의 경로는 메인 작업 트리 `/Users/hyunseokbyun/development/TAIDE` 기준입니다. 근거 파일 경로는 저장소 루트 기준 상대 경로입니다.

## 이 문서 쓰는 법

- 절은 실기 순서(P → A → … → N)입니다. 한 절은 앱을 한 번 켠 상태로 이어서 합니다. 절 끝의 종료·준비 항목이 다음 절의 첫 확인으로 이어지므로 절 순서를 지켜 주십시오("뒤 단계" 절은 지금 하지 않습니다).
- 항목 번호(예: `A-3`)는 결과 회신에 씁니다. 실패나 건너뜀은 "결과 회신" 절 형식으로 번호와 증상만 알려 주시면 메인이 QA 문서와 기능표를 갱신합니다. 이 문서를 직접 고치지 않아도 됩니다.
- 실패했을 때 남길 것(모든 절 공통): (1) 그 화면의 창 캡처(macOS 기본 ⌘⇧4 → Space → 창 클릭), (2) 그 절의 stderr 로그 파일(실행 명령이 `/private/tmp/taide-checksheet/logs/<절>.log`로 남김), (3) 앱이 끝났을 때 터미널에 찍힌 `exit=<코드>` 줄. 절마다 더 남길 것이 있으면 절 머리에 적었습니다.
- stderr 로그는 Warn 이상만 남습니다(`native/taide-native-app/src/stderr-log.rs` 3·36행). 화면이 멈췄는데 로그가 비어 있으면 그 사실도 적어 주십시오.
- 픽셀 비교가 필요한 항목은 설치된 TAIDE(Tauri) 앱에서 같은 테마(`taide-dark`)·비슷한 창 크기로 같은 화면을 캡처해 나란히 두면 됩니다(`docs/handoff/native-completion/20-gates-31-33.md` 31-B3 절차 5). 비교 캡처가 없으면 native 캡처만 남겨도 됩니다.
- "확인 필요"로 표시한 기대 결과는 코드로 확정하지 못한 것입니다. 실제로 본 결과를 적어 주시면 됩니다.
- 화면 문구는 한국어로 적었습니다. 앱 언어 기본값이 `system`이라(`crates/taide-model/src/settings.rs` 68행) macOS가 영어면 같은 키의 영어 문구로 보입니다. 메뉴바의 `TAIDE`·`Edit`·`Window` 제목과 Edit 항목(Undo·Redo·Cut·Copy·Paste·Select All)은 코드에 영어로 고정이고, `File` 메뉴·Open Recent·Clear Recent·No Recent Projects는 한국어 macOS에서 "파일"·"최근 항목 열기"·"최근 항목 지우기"·"최근 프로젝트 없음"입니다(`native/taide-native-app/src/app-menu.rs` 27~36·175~204행, `crates/taide-locale/resources/locales/ko.json` 459~462행).

## P. 준비

앱을 켜기 전에 한 번만 합니다. 빌드는 GUI가 필요 없으므로 메인 에이전트에게 맡겨도 됩니다.

- [ ] P-1 개발 빌드: `cargo build --manifest-path /Users/hyunseokbyun/development/TAIDE/native/taide-native-app/Cargo.toml --bin taide-native-app --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE/experiments/native-shell-spike/target` → `/Users/hyunseokbyun/development/TAIDE/experiments/native-shell-spike/target/debug/taide-native-app`가 생김. A~M절은 이 개발 빌드로 봅니다(31-B3 절차 1·3). `--bin taide-native-app`은 빌드 대상을 앱 실행 파일 하나로 줄이는 선택 인자입니다. 이 crate의 bin은 `src/main.rs`에서 자동으로 잡히는 앱과 `[[bin]]`에 적힌 검사용 `native-terminal-queue-fixture` 둘입니다(근거: `native/taide-native-app/Cargo.toml` 13~15행, 31-B3 절차 1의 명령).
- [ ] P-2 release 빌드는 N절 직전에 합니다(31-B4 4번). 명령은 N절 머리에 있습니다.
- [ ] P-3 작업 폴더 만들기(사용자 터미널): `mkdir -p /private/tmp/taide-checksheet/{data,data-banner,data-perf,claude,logs,backup,agent,drop,project/media,perf}` → 폴더가 생김(`drop`은 D-11의 폴더 drop용 빈 폴더). `/private/tmp`는 재부팅 때 비워질 수 있으므로 실기가 끝날 때까지 재부팅하지 않거나, 다른 절대 경로를 쓰면 이 문서의 경로를 모두 같은 값으로 바꿉니다.
- [ ] P-4 시험 프로젝트 파일 만들기(아래를 그대로 붙여 넣음) → `project` 아래 파일 11개(`README.md`, `sample.ts`, `config.toml`, `Makefile`, `broken.pdf`, `index.html`, `replace-a.txt`, `replace-b.txt`, `delete-synthetic.txt`, `star.svg`, `zap.svg`)와 P-3의 `media` 폴더가 있고 git 저장소가 아님(L절의 저장소 초기화 확인에 필요).
    ```
    cd /private/tmp/taide-checksheet/project
    printf '# Synthetic\n\n- item\n\n| a | b |\n| - | - |\n| 1 | 2 |\n\n[link](https://example.com)\n' > README.md
    printf 'const a = 1;\nif (a !== 2 && a <= 3) { console.log("=> ->"); }\n' > sample.ts
    printf '[package]\nname = "synthetic"\nversion = "0.1.0"\n' > config.toml
    printf 'ok:\n\techo synthetic-ok\nfail:\n\techo synthetic-fail; exit 3\nslow:\n\tsleep 12; echo synthetic-slow\n' > Makefile
    printf 'not a pdf\n' > broken.pdf
    printf '<!doctype html><title>synthetic</title><p>synthetic</p>\n' > index.html
    printf 'replace-me\n' > replace-a.txt
    printf 'replace-me\n' > replace-b.txt
    printf 'delete-me\n' > delete-synthetic.txt
    cp /Users/hyunseokbyun/development/TAIDE/native/taide-native-app/resources/project-icons/star.svg /Users/hyunseokbyun/development/TAIDE/native/taide-native-app/resources/project-icons/zap.svg .
    ```
    근거: Makefile 타겟 감지는 `crates/taide-task/src/service.rs` 91~111행, 깨진 PDF는 실패 화면과 "외부 앱에서 열기"(`native/taide-native-app/src/preview_pdf_surface.rs` 294행 → `preview_status.rs`).
- [ ] P-5 미디어 파일: 저장소에는 오디오·비디오 fixture가 없습니다(`rg --files -g "*.{mp4,webm,mov,m4v,mp3,wav,flac,m4a,ogg}"` 결과 0). 가지고 있는 파일을 `project/media`에 복사합니다. 비디오는 mp4·webm·mov·m4v 중 가진 것, 오디오는 mp3·wav·flac·m4a·ogg 중 가진 것입니다(미리보기 판정은 확장자, `native/taide-native-app/src/open_with.rs` 41~42행). 오디오 하나는 긴 이름으로 한 번 더 복사합니다(예: `synthetic-very-long-audio-file-name-for-ellipsis-check-0123456789.mp3`, D-9의 말줄임 확인용).
- [ ] P-6 입력 소스: 시스템 설정 > 키보드 > 입력 소스에 한국어(2벌식), 일본어(로마자), 중국어(병음), ABC(또는 U.S.)와 비 US 배열 하나(예: 독일어 German)가 있음(비 US 배열은 31-B3 표 "키" 행). 없는 언어·배열은 그 항목을 "건너뜀"으로 회신합니다.
- [ ] P-7 합자 글꼴: Fira Code·JetBrains Mono처럼 합자가 있는 글꼴이 설치돼 있음(B-8·C-7용). 없으면 두 항목은 건너뜁니다.
- [ ] P-8 모니터: 배율이 다른 외장 모니터(예: Retina 내장 + 비Retina 외장)를 연결·분리할 수 있음(F절·G-1·I-1용). 없으면 그 항목은 건너뜁니다.
- [ ] P-9 실행 명령(모든 개발 빌드 절 공통, `<절>`만 바꿈): `CLAUDE_CONFIG_DIR=/private/tmp/taide-checksheet/claude /Users/hyunseokbyun/development/TAIDE/experiments/native-shell-spike/target/debug/taide-native-app --data-dir /private/tmp/taide-checksheet/data 2>>/private/tmp/taide-checksheet/logs/<절>.log; echo "exit=$?"`
    - `--data-dir <절대 경로>`는 반드시 첫 인자입니다. 갱신(2026-12-01, shell-15 병합 `86331e61`): `--data-dir`를 빼고 실행하면 거부되지 않고 실제 사용자 데이터(`~/Library/Application Support/net.gumyo.taide`)와 실제 Keychain으로 실행됩니다. A~N절은 반드시 `--data-dir`를 붙인 이 명령으로 실행하고, 실제 데이터 실행은 "뒤 단계" (가)의 O절에서만 합니다. 상대 경로·`..`·`--data-dir=값` 형태는 거부됩니다(`native/taide-native-app/src/bootstrap.rs` `Launch::parse`).
    - `--data-dir` 뒤의 인자는 열 경로입니다. 폴더면 프로젝트로 열고, 파일이면 열린 프로젝트 안에서 탭으로 엽니다(`native/taide-native-app/src/external-open.rs` 189~240행).
    - `CLAUDE_CONFIG_DIR`를 임시 폴더로 두면 IDE lockfile이 `~/.claude/ide`가 아니라 `/private/tmp/taide-checksheet/claude/ide`에 생깁니다(`crates/taide-ide/src/lockfile.rs` 32~44행). 데이터는 격리되지만 홈은 실제 `HOME`을 씁니다(20 문서 0.3절 "실기 격리 조건").
    - 새 데이터 폴더는 설정 `agentHooksEnabled` 기본값 false라 실제 홈의 hook 파일을 건드리지 않습니다(`crates/taide-model/src/settings.rs` 544행). K절에서만 이 값을 켭니다.
    - 같은 일을 하는 스크립트: 저장소 루트의 `./start.sh --log <절> [열 경로]`가 개발 빌드(P-1), 작업 폴더의 `data`·`claude`·`logs` 만들기, 위 실행 명령을 한 번에 합니다. `--release`는 release 빌드(N절), `--no-build`는 빌드 생략, `--real-data`는 `--data-dir` 없는 실제 데이터 실행(O절 전용)입니다. `./start.sh --help`로 옵션을 볼 수 있습니다.
- [ ] P-10 종료: ⌘Q(TAIDE 메뉴 Quit, hot-exit 종료 절차를 거침, `docs/quality-assurance/2026-10-27-native-app-menu.md`). 응답이 없으면 다른 터미널에서 `pgrep -f 'taide-native-app --data-dir /private/tmp/taide-checksheet/data'`로 pid를 찾고 `kill -TERM <pid>`(31-B3 절차 6). 정상 종료면 `exit=0`입니다(`native/taide-native-app/src/main.rs` 마지막 줄 `window_state::exit_result`).
- [ ] P-11 정리(모든 실기가 끝난 뒤): 각 절 끝의 되돌리기(알림 권한, 휴지통, Keychain, hook 파일, gist·토큰)를 마친 뒤 `rm -rf /private/tmp/taide-checksheet`. 이 명령은 `backup/`도 지웁니다. 그 안에는 홈 hook 파일 백업("에이전트 명령 표" 4번)과 (가)의 데이터 백업(6번)이 있으므로, 4번의 diff에 차이가 없음(또는 차이를 처리함)을 확인하고 (가)의 백업 정리를 메인과 정한 뒤에 지웁니다. 빌드 폴더 `experiments/native-shell-spike/target`은 지우지 않습니다. 그 안의 `TAIDE M8 Egui Spike.app`·`TAIDE M8 Iced Spike.app`은 보호 대상이고, 빌드 정리가 필요하면 `cargo clean --profile dev`(debug만)를 씁니다(20 문서 0.3절 "보호 번들").

## A. 첫 실행·메뉴·표시 (실행 1)

실행: P-9 명령의 `<절>`을 `A`로 하고 `--data-dir /private/tmp/taide-checksheet/data` 뒤에 `/private/tmp/taide-checksheet/project`를 붙입니다.
주의: A-9는 클립보드를 덮어씁니다(P12). A-6은 `project`를 닫고 A-8에서 다시 엽니다.

- [ ] A-1 실행 직후 → egui 기본 회색 배경 없이 테마 배경으로 첫 창이 나타남. (근거: commands-ui-90 비고, 첫 프레임 `panel_fill` = 테마 `app.background`)
- [ ] A-2 창이 뜬 뒤 → `project`가 프로젝트로 열리고 탐색기에 P-4 파일이 보임. (근거: shell-90, `external-open.rs` 189~205행)
- [ ] A-3 메뉴바 → `TAIDE`·`File`(한국어 macOS는 "파일")·`Edit`·`Window` 순서. (근거: shell-9 비고, `native/taide-native-app/src/app-menu.rs` 218~262행)
- [ ] A-4 TAIDE 메뉴의 Hide(⌘H) → 창이 숨고 Dock 아이콘 클릭으로 돌아옴. Hide Others·Show All·Services 하위 메뉴가 열림. (근거: `native/taide-native-app/src/app-menu-bar.rs` 97~101행)
- [ ] A-5 File > Open Recent("최근 항목 열기") → `project`가 보이고 클릭하면 그 프로젝트가 활성화됨. 이어서 Clear Recent("최근 항목 지우기") → 열려 있는 `project`는 지우지 않으므로 목록에 그대로 남음(닫힌 프로젝트가 없어 변화 없음). (근거: `crates/taide-project/src/service.rs` 1051~1061행 열린 프로젝트 건너뜀, `native/taide-native-app/src/application-app-menu-tests.rs` 158~176행)
- [ ] A-6 rail의 `project` 아이콘 우클릭 > "프로젝트 닫기" → File > Open Recent에 닫힌 `project`가 남아 있음 → Clear Recent → Open Recent에 비활성 "No Recent Projects"("최근 프로젝트 없음") 한 줄만 있고 Clear Recent도 비활성. (근거: `native/taide-native-ui/src/shell.rs` 2341행, `app-menu.rs` 175~199행, 고치지 않은 프로젝트라 hot-exit 초안이 없어 기록이 지워짐 `service.rs` 1062~1069행)
- [ ] A-7 프로젝트가 하나도 열려 있지 않은 채로 다른 터미널에서 파일 경로를 붙여 실행: `CLAUDE_CONFIG_DIR=/private/tmp/taide-checksheet/claude /Users/hyunseokbyun/development/TAIDE/experiments/native-shell-spike/target/debug/taide-native-app --data-dir /private/tmp/taide-checksheet/data /private/tmp/taide-checksheet/project/sample.ts; echo "exit=$?"` → 새 창 없이 바로 `exit=0`, 앱에 toast "먼저 프로젝트를 여세요"("Open a project first"). toast가 약 4초 뒤 사라지고, 같은 명령을 다시 실행해 뜬 toast에 마우스를 올린 동안은 사라지지 않음. 캡처. (근거: `native/taide-native-app/src/external-open.rs` 106~128·208~213행, `domains/shell.rs` 666·1387~1388행, `native/taide-native-ui/src/toast.rs` 20행 `LIFETIME` 4000ms·hover 정지, shell-98)
- [ ] A-8 같은 명령에서 마지막 인자를 폴더 `/private/tmp/taide-checksheet/project`로 바꿔 실행 → `exit=0`, `project`가 다시 프로젝트로 열려 탐색기에 P-4 파일이 보이고 Open Recent에 다시 나타남. (근거: `external-open.rs` 194~205행, shell-90)
- [ ] A-9 편집기에서 `README.md`를 열고 글자를 선택 → Edit 메뉴의 Copy·Cut·Paste·Undo·Redo·Select All이 그 편집기에 적용됨(붙여 넣은 내용이 복사한 내용과 같음). (근거: shell-9 비고 "포커스된 viewport에 RequestCut/Copy/Paste")
- [ ] A-10 Window > Minimize → Dock으로 내려가고 다시 올라옴.
- [ ] A-11 활동 바(rail) 아이콘에 마우스를 올림 → 약 0.4초 뒤 tooltip. 바로 옆 아이콘으로 0.3초 안에 옮기면 지연 없이 뜸. 캡처. (근거: `native/taide-native-ui/src/tooltips.rs` 17~18행, shell-98 "픽셀·지연")
- [ ] A-12 픽셀 캡처 4장: 탭 바(파일 아이콘, 탭을 끌어 순서 바꾸는 중), rail과 프로젝트 그룹(rail 프로젝트 우클릭 메뉴로 그룹 만들기), Markdown 미리보기(`README.md` 미리보기, 표·목록·링크), 분할(⌘\) 뒤 slot 헤더 → 각 화면이 깨지지 않고 TS 앱과 배치가 같음. (근거: 31-B3 표 "픽셀")
- [ ] A-13 A-7 명령을 그대로 다시 실행(이번에는 `project`가 열려 있음) → 새 창 없이 바로 `exit=0`, 실행 중인 창에 `sample.ts` 탭이 열림. (근거: `main.rs` `single_instance::acquire` → `Claim::Relayed`, `external-open.rs` 208~229행, shell-90)
- [ ] A-14 절 끝: 창을 최대화하지 않은 상태로 눈에 띄는 위치·크기로 옮기고(위치·크기를 적어 둠) ⌘Q → `exit=0`. (근거: shell-3, `on_exit`에서 `native-window-state.json` 저장)

## B. 재시작 복원·편집기·IME (실행 2)

실행: P-9 명령, `<절>` = `B`.
주의: B-9·B-10은 클립보드를 덮어씁니다(P12).

- [ ] B-1 실행 → A-14에서 적어 둔 위치·크기로 창이 열림. (근거: shell-3, `native/taide-native-app/src/window-state.rs`)
- [ ] B-2 → A절에서 열었던 프로젝트와 탭이 복원됨.
- [ ] B-3 `README.md` 편집기에서 한국어 2벌식으로 "한글 조합 시험" 입력 → 조합 중 글자가 커서 자리에 보이고, 확정 뒤 한 번씩만 들어감. 조합 중 Backspace는 자모 단위로 지움. 후보·조합 위치가 커서 근처. (근거: 31-B3 표 "IME", parity plan 3·4·6절)
- [ ] B-4 같은 자리에서 일본어 로마자로 `nihongo` → 변환 → "日本語"가 한 번만 들어감.
- [ ] B-5 중국어 병음으로 `zhongwen` → 후보 선택 → "中文"이 한 번만 들어감.
- [ ] B-6 검색 패널(⌘⇧F)의 검색어 입력과 제외 glob 입력에서 B-3~B-5를 반복 → 같은 결과, 조합이 끝나기 전에 검색이 깨진 글자로 실행되지 않음. (근거: 31-B3 표 "검색 입력·제외 glob", explorer-search P3)
- [ ] B-7 명령 팔레트(⌘⇧P) 입력에서 한국어 조합 → 조합이 정상이고 Escape를 조합 중에 누르면 조합만 취소됨. (근거: commands-ui-75 `guard_composition_escape`와 같은 계약, 확인 필요: 팔레트가 같은 처리를 쓰는지는 코드로 확인하지 않음)
- [ ] B-8 설정(명령 팔레트 "설정") > 에디터 > "폰트"를 P-7 합자 글꼴로 바꾸고("폰트 리가처"는 기본값 꺼짐 그대로) `sample.ts`를 봄 → `!==`·`<=`·`=>`·`->`가 합자로 합쳐져 보임. 이것은 기록된 차이입니다(원본은 "폰트 리가처" 기본 꺼짐이라 합자가 없음). "폰트 리가처"를 켜도 꺼도 모양이 같음. "폰트"를 "시스템 기본값"으로 되돌리면 합자가 없음.
    (근거: `docs/quality-assurance/2026-11-02-native-lane-editor-display-commands.md` 53행, 기능표 editor-4 not-applicable(결정 1 A, epaint가 OpenType feature 없이 HarfBuzz 기본 liga·calt로 그림)·settings-28 "소비자 없음: 리거처", 원본 기본 `editorFontLigatures` false `crates/taide-model/src/settings.rs` 554행, "시스템 기본값"은 값 없음(기본값)으로 돌아감 `native/taide-native-ui/src/settings-code-view.rs` 1302~1307행)
- [ ] B-9 `sample.ts`에서 색이 있는 코드를 선택 → 우클릭 메뉴의 복사 → TextEdit의 서식 있는 문서에 붙여 넣음 → 구문 색이 유지됨. ⌘C로 복사했을 때도 같은지 적어 주십시오(확인 필요). (근거: `native/taide-native-app/src/host.rs` 335~349행 `set_html`, `domains/editor.rs` 6379행)
- [ ] B-10 다른 앱에서 서식 있는 글자를 복사 → TAIDE 편집기에서 명령 팔레트 "Paste as Text" → 서식 없는 글자만 들어감. (근거: commands-ui-43, `keybinding-commands.json` `monaco.editor.action.pasteAsText`)
- [ ] B-11 절 끝: Window > Zoom(확대) → 창이 화면을 채움 → ⌘Q → `exit=0`.

## C. 확대 복원·터미널 (실행 3)

실행: P-9 명령, `<절>` = `C`.

- [ ] C-1 실행 → 확대된 상태로 열림. Window > Zoom을 다시 누르면 B-1의 위치·크기로 돌아감. (근거: shell-3 "zoom은 isZoomed를 읽어 최대화로 기록하고 직전 일반 크기·위치를 지킴")
- [ ] C-2 터미널 열기(⌃`) → 입력 소스 ABC → `cat -v` 실행 → Option+B → `^[b`, Option+E → `^[e`(é가 아님), Option+U·I·N·` → `^[u`·`^[i`·`^[n`·`` ^[` ``, Option+Shift+E → `^[E`. 오른쪽 Option도 같음. ⌃C로 끝냄. (근거: terminal-agent-19 비고, `docs/handoff/native-completion/13-remaining-terminal-agent.md` 3.1 (f)·460행)
- [ ] C-3 편집기를 클릭했다가 터미널을 클릭한 직후 첫 키 Option+B(`cat -v` 실행 중) → `^[b`. (근거: 13 문서 460행 "터미널 포커스 전환 직후 첫 키")
- [ ] C-4 입력 소스 한국어에서 `cat -v` 실행 중 Option+B → `^[b`(원본은 keyCode 기준 ESC + 라틴 글자). 이어서 P-6의 비 US 배열(예: German)로 바꿔 Option+B·Option+Y·Option+Z를 누르고 찍힌 문자를 그대로 적어 주십시오(확인 필요: 비 US 배열의 기대값은 문서에 정해져 있지 않음). (근거: 13 문서 460행, 31-B3 표 "키" 행 "비 US 배열")
- [ ] C-5 편집기에 포커스를 두고 Option+E 다음 E → `é`가 조합됨. 명령 팔레트 입력에서도 같음. (근거: terminal-agent-19, 터미널 밖에서는 `OptionAsAlt::None`)
- [ ] C-6 터미널 프롬프트에서 한국어·일본어·중국어 입력(B-3~B-5와 같은 글자) → 조합이 프롬프트 커서 자리에 보이고 확정 뒤 한 번씩만 들어감. (근거: 31-B3 표 "터미널 IME")
- [ ] C-7 설정 > 터미널 > "폰트"를 P-7 합자 글꼴로 바꾸고 `echo '!= => ->'` → 터미널은 합자를 만들지 않고 글자마다 따로 그려짐(편집기 B-8과 다름). 끝나면 "폰트"를 "시스템 기본값"으로 되돌림. (근거: terminal-agent-6, 결정 4 A)
- [ ] C-8 명령 팔레트 "태스크 실행" → "Makefile 타겟" 묶음에 `ok`·`fail`·`slow`가 보임 → `ok` 실행 → 터미널에 `synthetic-ok`. `fail` 실행 → `synthetic-fail`과 실패 종료(코드 3) 화면. 성공·실패·종료 화면의 버튼을 캡처. (근거: 31-B3 표 "PTY", `crates/taide-task/src/service.rs`)
- [ ] C-9 설정 > "셸 오버라이드"에 `/private/tmp/taide-checksheet/no-such-shell` 입력 → 새 터미널(⌃⇧`) → 실패 화면(오류 색 문구, "다시 시작" 버튼)과 오류 toast. 셸 오버라이드를 비우고 "다시 시작" → 정상 셸. 버튼 캡처. (근거: terminal-agent-38 비고)
- [ ] C-10 절 끝: Window > Enter Full Screen → 전체 화면인 채로 ⌘Q → `exit=0`.

## D. 전체 화면 복원·미디어 미리보기·파일 drop (실행 4)

실행: P-9 명령, `<절>` = `D`.
대상 행: preview-14(비디오), preview-15(오디오), shell-22(drop). 미디어 확인은 재생 위치(초)를 화면에서 읽어 적어 주십시오.

- [ ] D-1 실행 → 전체 화면으로 열림. 전체 화면을 끄면 B-1 크기로 돌아감. (근거: shell-3 "전체 화면 중에는 직전 일반 창 크기·위치를 유지")
- [ ] D-2 탐색기에서 비디오 파일 열기 → 편집기 배경 위 가운데에 컨트롤이 있는 비디오, 창보다 크지 않게 맞춰짐. (근거: preview-14, 원본 `video-preview.tsx` 7~11행, `native/taide-native-app/src/preview_web_media.rs` 20·22행)
- [ ] D-3 재생·일시정지, 진행 막대를 끌어 seek, 볼륨, 전체 화면 버튼 → 모두 동작하고 전체 화면에서 돌아옴. (근거: 11 문서 3.14 (d) 3번)
- [ ] D-4 비디오를 클릭해 포커스를 준 뒤 Space → 재생/일시정지가 바뀜. (근거: 11 문서 3.14 (d) 3번 "키보드 Space")
- [ ] D-5 ⌘\로 분할하고 다른 쪽에 설정 탭을 염 → 재생 중에 설정 > 모양 > 테마를 라이트 계열로 바꿈 → 비디오 배경색이 새 테마로 바뀌고, 재생이 멈추거나 처음으로 돌아가지 않음. (근거: preview-14 비고 "style만 바꾸고 문서·ticket을 유지", `domains/preview.rs` 593행 `tick_preview_media`)
- [ ] D-6 비디오 탭을 새로 연 직후(1초 안) 테마를 바꿈 → 새 색이 적용되는지 적어 주십시오. 옛 색이 남으면 알려진 창입니다(11 문서 3.14 (c) "알려진 창", 확인 필요).
- [ ] D-7 오디오 파일 열기 → 음표 아이콘(40px)·파일 이름·컨트롤(최대 폭 448px)이 세로로 가운데 정렬. 재생·seek·볼륨 동작. (근거: preview-15, 원본 `audio-preview.tsx` 9~15행, `preview_web_media.rs` 21~22행)
- [ ] D-8 오디오 재생 중 테마 변경 → 아이콘 색과 배경이 바뀌고 재생 위치 유지. (근거: 11 문서 3.15 (d) "파일 이름 말줄임과 아이콘 색이 테마 전환 뒤 바뀜")
- [ ] D-9 긴 이름 오디오(P-5) 열기 → 파일 이름이 한 줄에서 말줄임(…)으로 잘림. 테마를 바꿔도 같음.
- [ ] D-10 (선택) 같은 비디오를 두 pane에 열고 한쪽을 재생 → 다른 쪽이 새로 그려질 때 그 쪽 재생 위치가 처음으로 돌아가는지 적어 주십시오. 돌아가면 기록된 차이입니다(11 문서 3.14 (c) "원본과 다른 점").
- [ ] D-11 Finder에서 P-3의 빈 폴더 `/private/tmp/taide-checksheet/drop`을 창 위로 끌고 옴 → 점선 drop overlay가 보이고, 놓으면 `drop`이 새 프로젝트로 열려 rail에 생김. overlay 캡처. 확인 뒤 rail의 `drop` 우클릭 > "프로젝트 닫기"로 닫음(이후 절은 `project` 하나로 진행). (근거: shell-22, `domains/shell.rs` 522~556행 폴더는 `project_open`)
- [ ] D-12 Finder에서 `project` 안의 파일(`/private/tmp/taide-checksheet/project/README.md`)을 끌어 놓음 → `project`의 preview 탭으로 열림. 프로젝트 밖 파일을 놓으면 오류 toast가 정상입니다(시험하지 않아도 됨). (근거: shell-22 "파일 preview 탭", "프로젝트 밖 파일 오류")
- [ ] D-13 비디오 미리보기 탭이 보이는 상태에서 Finder의 `project/sample.ts`를 그 위로 끌고 옴 → overlay가 미리보기를 가리고, 놓으면 앱이 받아 `sample.ts` 탭이 열리거나 활성화됨(WKWebView가 파일을 열지 않음). 끄는 동안 overlay가 끊기지 않고 다시 그려짐. (근거: shell-22 "overlay가 미리보기를 숨긴 뒤 AppKit이 drag 대상을 창으로 바꾸는지, drag 중 repaint")
- [ ] D-14 Zen 모드(⌘K 다음 Z)에서 `drop` 폴더를 끌고만 옴 → Zen 안내와 편집기 popup이 overlay 위에 그려짐(기록된 차이, 결정 5 A). 캡처한 뒤 창 밖으로 끌어내 놓음(프로젝트를 다시 열지 않음). (근거: shell-22 비고)
- [ ] D-15 절 끝: Zen 모드를 끄고, 설정 > 모양 > 테마를 "TAIDE Dark"(`taide-dark`, 기본값)로 되돌림(이후 절의 캡처 비교가 같은 테마이도록) → ⌘Q → `exit=0`. (근거: `crates/taide-model/src/settings.rs` 65행, `crates/taide-theme/src/service.rs` 717~718행)

## E. 보조 창 (실행 5)

실행: P-9 명령, `<절>` = `E`.
주의: E-7은 클립보드를 덮어씁니다(P12).

- [ ] E-1 `sample.ts` 탭 우클릭 > "새 창으로 이동" → 새 창이 생기고 OS 포커스가 새 창으로 감. (근거: shell-7, commands-ui-22 "OS focus 실기")
- [ ] E-2 새 창 → 제목줄, 탐색기, 편집기만 있고 rail·상태 표시줄·문제 패널이 없음. ⌘B는 그 창 탐색기만 접음. (근거: shell-5 비고)
- [ ] E-3 ⌘` 또는 창 클릭으로 메인 창과 보조 창을 오가며 타이핑 → 키 입력이 포커스된 창에만 들어감.
- [ ] E-4 보조 창에서 명령 팔레트 "메인 창으로 이동" → 탭이 메인 창으로 돌아가고, 탭이 없어진 보조 창이 닫힘. (근거: commands-ui-23, shell-5)
- [ ] E-5 다시 탭 두 개를 새 창으로 옮긴 뒤 보조 창의 빨간 닫기 버튼 → 두 탭이 메인 창으로 돌아옴. (근거: shell-5 "OS 닫기가 오면 창을 닫음 … 탭 복귀")
- [ ] E-6 보조 창 편집기에서 Edit 메뉴의 Cut·Copy·Paste → 그 창 편집기에 적용되고, 다른 앱에 붙여 넣으면 복사한 글자가 나옴. (근거: shell-9 "보조 창 메뉴 Cut·Copy·Paste의 클립보드 반영")
- [ ] E-7 보조 창 탭 바의 "새 탭 메뉴" > "새 터미널"(또는 터미널 탭을 "N번 창으로 이동") → 보조 창 터미널에서 `cat -v` 후 Option+B → `^[b`. 그동안 메인 창 편집기에서 Option+E, E → `é`. (근거: terminal-agent-19 "보조 창 터미널")
- [ ] E-8 보조 창 터미널에서 `printf '\e[?1000h\e[?1006h'; cat -v` 실행 → 터미널 안을 클릭·휠 → `^[[<0;…M`, `^[[<0;…m`, `^[[<64;…M` 꼴 보고가 찍힘. ⌃C 뒤 `printf '\e[?1000l\e[?1006l'`로 되돌림. (근거: shell-5 비고 "보조 창 터미널(SGR 1000/1006) … 보고", "터미널 마우스 보고 실제 입력")
- [ ] E-9 비디오 탭을 새 창으로 이동 → 비디오가 보조 창 안의 편집기 영역에 맞게 보이고 재생됨. 보조 창을 움직이거나 크기를 바꿔도 따라감. (근거: shell-5 "보조 창 WKWebView 실제 표시")
- [ ] E-10 보조 창 탭 바 "새 탭 메뉴" > "새 파일" → 글자 입력 → ⌘S → 저장 대화상자가 보조 창에 붙어 열림(메인 창이 아님). 취소. (근거: shell-5 비고 "대화상자가 그 창에 붙는지", `file_dialogs::parented`)
- [ ] E-11 E-10의 탭을 ⌘W로 닫음 → "닫기 전에 저장할까요?" 대화상자가 보조 창에 뜸 → "저장 안 함". (근거: commands-ui-67, `overlay_viewport`)
- [ ] E-12 절 끝: 보조 창을 모두 닫고 ⌘Q → `exit=0`.

## F. 창 환경과 GPU (실행 6)

실행: P-9 명령, `<절>` = `F`. P-8 모니터가 필요합니다.
이 절은 GPU fallback·device loss, 다른 배율 모니터 이동, sleep/wake 게이트입니다(기능표 행 없음, 31-B3 "GPU fallback·device loss" 소절). GPU 처리 범위(A/B/C안)는 아직 결정 전이라 지금은 현재 동작 기록만 합니다.
더 남길 것: 각 항목 직후 `/private/tmp/taide-checksheet/logs/F.log`에 새로 생긴 줄(특히 `Dropped frame with error`). egui-wgpu 기본 처리의 Outdated·Lost·Occluded 기록은 Warn보다 낮아 로그에 나오지 않습니다(20 문서 31-B3 GPU 절차 2).

- [ ] F-1 앱 실행 중 외장 모니터 연결 → 창이 계속 그려지고 편집기·터미널 입력이 됨.
- [ ] F-2 창을 배율이 다른 모니터로 끌어 옮김 → 글자가 흐리거나 크기가 튀지 않고 다시 그려짐. 클릭 위치가 맞음(옮긴 뒤 편집기 한 글자를 클릭해 커서가 그 자리에 감).
- [ ] F-3 창을 외장 모니터에 둔 채 모니터 분리 → 창이 남은 모니터로 와서 그려지고 입력이 됨.
- [ ] F-4 Apple 메뉴 > 잠자기 → 깨우기 → 화면이 다시 그려지고 편집기 입력·터미널 출력(`date`)이 됨.
- [ ] F-5 전체 화면 켜기·끄기를 3번 반복 → 매번 다시 그려지고 입력이 됨.
- [ ] F-6 F-1~F-5 중 화면이 멈추거나 검게 남은 적, 또는 앱이 스스로 끝난 적이 있으면 그 순간, F.log의 줄, 터미널의 `exit=<코드>`를 적어 주십시오. 없으면 "없음". 창 생성 뒤 eframe 치명 오류는 일부러 일으킬 방법이 없어, 어느 절에서든 비정상 종료가 나면 그 `exit` 코드가 shell-3의 "eframe 오류 종료 코드" 근거가 됩니다(`native/taide-native-app/src/main.rs` 마지막 줄). (근거: 31-B3 완료 기준 "GPU 소절은 실기 기록", shell-3 비고)
- [ ] F-7 절 끝: 외장 모니터를 다시 연결하고 창을 외장 모니터로 옮긴 뒤 ⌘Q → `exit=0`. (G-1에서 확인)

## G. 접근성(VoiceOver·키보드) (실행 7)

실행: P-9 명령, `<절>` = `G`. VoiceOver는 ⌘F5로 켜고 끕니다.
더 남길 것: 실패한 항목은 VoiceOver가 읽은 문장을 그대로 적어 주십시오.

- [ ] G-1 실행 → F-7에서 둔 외장 모니터 위치에 창이 열림. (근거: shell-3 "실제 모니터 읽기·위치 적용")
- [ ] G-2 VoiceOver 켜고 메뉴바(⌃F2) → TAIDE·File·Edit·Window 메뉴와 항목 이름을 읽음. (근거: 31-B3 표 "접근성", shell-9)
- [ ] G-3 명령 팔레트(⌘⇧P) → 입력과 선택된 항목을 읽고, 위·아래 화살표로 이동, Enter 실행, Escape로 닫으면 포커스가 원래 자리로 돌아감. (근거: commands-ui-71)
- [ ] G-4 `README.md`를 고친 뒤 ⌘W → "닫기 전에 저장할까요?" 알림: 첫 포커스가 취소 쪽, Tab이 대화상자 버튼 안에서만 돎, 바깥 클릭 무시, Escape = 취소. VoiceOver가 알림 대화상자 역할과 제목·설명을 읽음. (근거: commands-ui-67 `ui-dialog.rs` `alert`, `Role::AlertDialog`)
- [ ] G-5 탐색기에서 `delete-synthetic.txt` 선택 → ⌘⌫ → 삭제 확인 알림(G-4와 같은 계약) → Escape → 파일이 그대로 있음. (근거: commands-ui-67 "탐색기 삭제", 실제 삭제는 I-12)
- [ ] G-6 탐색기 파일 우클릭 메뉴 → 화살표 이동, 글자 입력으로 항목 찾기, Escape 뒤 포커스가 행으로 돌아감. VoiceOver가 메뉴 항목을 읽음. (근거: commands-ui-72)
- [ ] G-7 탭 바 "새 탭 메뉴"와 rail의 프로젝트 추가 메뉴 → G-6과 같은 키보드 동작, VoiceOver가 항목을 읽음. (근거: commands-ui-74)
- [ ] G-8 설정의 글꼴 선택(popover) → 열면 입력에 포커스, 글자로 걸러짐, Escape로 닫힘. VoiceOver가 목록 항목을 읽음. (근거: commands-ui-75)
- [ ] G-9 검색 패널 바꾸기 모드(⌘⇧H)에서 `replace-me` 검색 → 결과 그룹 머리 체크박스에 Tab으로 가서 Space → 해제·선택이 바뀌고 VoiceOver가 선택 상태를 읽음. 바꾸기는 실행하지 않음. (근거: commands-ui-70)
- [ ] G-10 설정 탭에서 Tab으로 컨트롤을 차례로 이동 → 포커스 링이 보이고 스위치·카드 제목을 VoiceOver가 읽음. (근거: settings-83, commands-ui-69)
- [ ] G-11 탭 하나를 새 창으로 옮김 → VoiceOver가 보조 창 내용(탐색기·편집기)을 읽고 ⌘`로 창을 오갈 수 있음. 보조 창 닫기. (근거: 31-B3 표 "보조 창 VoiceOver")
- [ ] G-12 비디오 미리보기 탭 → VoiceOver로 재생·음소거·전체 화면 컨트롤 이름을 읽음. (근거: preview-14·15 "키보드/AX")
- [ ] G-13 절 끝: VoiceOver 끄기 → ⌘Q → `exit=0` → 외장 모니터 분리(I-1에서 확인).

## H. 테마·로케일 로드 오류 배너 (실행 8, 별도 데이터)

이 절만 `/private/tmp/taide-checksheet/data-banner`를 씁니다. 깨진 테마·언어팩으로 시작 대체 배너를 봅니다(shell-94 "실기: 배너 픽셀").

- [ ] H-1 준비 1: P-9 명령의 `--data-dir`를 `/private/tmp/taide-checksheet/data-banner`로, `<절>`을 `H0`으로 바꿔 실행 → 설정에서 아무 스위치 하나를 껐다 켬(설정 파일을 만들기 위해) → ⌘Q → `ls /private/tmp/taide-checksheet/data-banner/settings.json`이 있음.
- [ ] H-2 준비 2: 텍스트 편집기로 그 `settings.json`의 세 값을 `"themeId": "synthetic-broken-theme"`, `"language": "xx"`, `"followSystemTheme": false`로 바꾸고, 다음 두 줄 실행:
    ```
    mkdir -p /private/tmp/taide-checksheet/data-banner/themes /private/tmp/taide-checksheet/data-banner/locales
    printf '{"version":1,"id":"synthetic-broken-theme","name":"Synthetic","type":"dark","extends":"vscode-dark-modern","colors":{"editor.background":"not-a-color"}}' > /private/tmp/taide-checksheet/data-banner/themes/synthetic-broken-theme.json; printf '{' > /private/tmp/taide-checksheet/data-banner/locales/xx.json
    ```
    (근거: 검사 fixture `native/taide-native-app/src/application-explorer-views-tests.rs` 22~24행·563~586행)
- [ ] H-3 `data-banner`로 실행(`<절>` = `H`) → 번들 `taide-dark` 테마와 영어 UI로 뜨고, 창 위쪽에 배너 2개: 맨 위 로케일 배너(고정 영어 문구), 그 아래 테마 배너(`theme.loadFailed`). 경고 색 15% 바탕과 밑줄 "Retry" 버튼(영어 대체 UI라 `common.retry`의 en 문구). 캡처. (근거: shell-94 비고)
- [ ] H-4 파일을 고치지 않은 채 테마 배너의 재시도 → 배너가 남고 앱은 계속 동작.
- [ ] H-5 Finder 파일을 창 위로 끌고 옴 → drop overlay가 배너 아래에 그려짐. 놓지 말고 창 밖에서 놓음. (근거: shell-94 "OS 파일 drag overlay는 배너 아래")
- [ ] H-6 테마 파일의 `"not-a-color"`를 `"#202020"`으로 고치고 테마 배너 재시도 → 테마 배너만 사라지고 배경이 그 테마로 바뀜. (확인 필요: 고친 JSON이 유효 테마로 읽히는지는 검사 fixture에서 색만 바꾼 것)
- [ ] H-7 절 끝: ⌘Q → `exit=0`. `data-banner`는 이후 쓰지 않습니다.

## I. 로컬 OS 연동: 알림·휴지통·클립보드·파일 선택·외부 열기 (실행 9)

실행: P-9 명령(`data`), `<절>` = `I`.
이 절이 바꾸는 것:
- 알림(P01): 알림 센터에 실제 알림이 뜨고, 처음이면 macOS 알림 권한 항목이 생깁니다. 전송은 `/usr/bin/osascript -e <script> -- <제목> <본문>`입니다(`native/taide-native-app/src/bootstrap.rs` 17~18·177~178행). 개발 빌드는 발신자가 실행한 터미널 앱 이름·아이콘으로 보일 수 있습니다(앱 안 안내 `settings.notificationsDevHint`는 Terminal, 30 문서 P01은 Script Editor로 적음). 되돌리기: 시스템 설정 > 알림에서 발신자로 보인 앱의 허용을 원래대로 바꿈.
- 시스템 설정 열기(P02): `/usr/bin/open x-apple.systempreferences:com.apple.Notifications-Settings.extension`(`native/taide-native-app/src/settings-ports.rs` 15~17행).
- 휴지통(P10): 탐색기 삭제와 git 미추적 파일 버리기는 실제 macOS 휴지통으로 옮깁니다(제품 진입점 `SystemTrash`). 되돌리기: Finder 휴지통에서 "되돌려 놓기" 또는 비우기(사용자 판단).
- 클립보드(P12): 경로 복사 항목이 클립보드를 덮어씁니다.
- 파일 선택(P13): 실제 NSOpenPanel이 열립니다.
- 외부 열기(P14): `/usr/bin/open <경로>`, `open -R <경로>`(Finder 보기), URL은 `open <URL>`(`bootstrap.rs` 160~199행). 기본 앱·Finder·브라우저가 실행됩니다. I-19는 example.com에 접속합니다.

- [ ] I-1 실행 → G-13에서 모니터를 분리했으므로 창이 남은 모니터 안에 보이게 열림(저장 위치가 연결된 모니터와 겹치지 않으면 OS가 위치를 정함). (근거: shell-3 "네 모서리 중 하나가 연결된 모니터 안일 때만 적용")
- [ ] I-2 설정 > 알림: "OS 알림" 켬, "TAIDE 가 비활성일 때만" 켬(둘 다 기본값) → "테스트 알림 보내기" → OS 알림 없이 경고 toast "TAIDE 가 비활성일 때만". (근거: `native/taide-native-ui/src/settings-sections-data.rs` 198~204·1168~1172행, `crates/taide-model/src/settings.rs` 571~572행)
- [ ] I-3 "TAIDE 가 비활성일 때만"을 끄고 "테스트 알림 보내기" → 알림 센터에 제목 "테스트 알림 보내기", 본문 "알림이 보이지 않으면 시스템 설정에서 TAIDE 알림을 켜세요."와 성공 toast. 처음이면 macOS 권한 요청이 뜸. 발신자로 보인 앱 이름을 적어 주십시오. (근거: settings-22, `settings-sections-view.rs` 924~928행)
- [ ] I-4 "실패" 범주 스위치를 끄고 테스트 → 경고 toast "실패"(시험 알림은 오류 범주). 다시 켬. (근거: `domains/settings.rs` 833행 `NotificationCategory::Error`, `suppression_label`)
- [ ] I-5 "OS 알림"을 끄고 테스트 → 경고 toast "OS 알림". 다시 켬.
- [ ] I-6 시스템 설정에서 I-3의 발신자 앱 알림을 끈 뒤 테스트 → 앱이 OS 거부를 알 수 없어 성공 toast가 뜨고 알림은 안 보일 것으로 봅니다(확인 필요: 거부 상태의 실제 toast를 적어 주십시오). 원래대로 켬. (근거: `crates/taide-runtime/src/notification_actions.rs` 12~32행은 설정·포커스만 판정)
- [ ] I-7 "알림 설정 열기" → 시스템 설정 앱의 알림 화면이 열림. (근거: settings-21, terminal-agent-64)
- [ ] I-8 앱 터미널에서 `sleep 12` → 끝나면 알림 "명령 실행 완료". `sleep 12; false` → "명령 실행 실패", 본문에 "종료 코드 1". (근거: terminal-agent-60, `native/taide-native-app/src/native-notifications.rs` 16행 10초 임계, `domains/shell.rs` 1229~1241행)
- [ ] I-9 바꾸기(⌘⇧H): 검색 `replace-me`, 바꿀 말 `replaced` → "모두 바꾸기" → 작은 확인 알림 → 확인 → 두 파일이 바뀌고 결과 요약 toast와 알림 "파일에서 바꾸기 완료". (근거: explorer-search-33, settings-23)
- [ ] I-10 탐색기에서 `README.md` 우클릭 > "경로 복사" → TextEdit에 붙이면 `/private/tmp/taide-checksheet/project/README.md`. (근거: P12)
- [ ] I-11 `star.svg`·`zap.svg`를 각각 미리보기로 연 뒤 탐색기에서 `star.svg` 삭제 → 확인 → `star.svg` 미리보기 탭만 닫히고 `zap.svg` 미리보기는 남음. (근거: preview-5, 11 문서 854행)
- [ ] I-12 탐색기에서 `delete-synthetic.txt` 우클릭 > "삭제" → "delete-synthetic.txt 을(를) 삭제할까요?" → 확인 → 탐색기에서 사라지고 Finder 휴지통에 `delete-synthetic.txt`와 I-11의 `star.svg`가 있음. 필요하면 "되돌려 놓기". (근거: explorer-search-16, P10)
- [ ] I-13 설정 > 플러그인 > "플러그인 설치…" → "플러그인 폴더 또는 압축 파일 선택" 창 → 취소 → toast·변경 없음. 플러그인 `.zip`이 있으면 선택해 "플러그인이 설치되었습니다" 또는 실패 사유 toast를 적어 주십시오. (근거: settings-41, P13)
- [ ] I-14 "VSIX에서 가져오기…" → ".vsix 파일 선택" 창 → 취소. `.vsix`가 있으면 선택 → 가져오기 대화상자에서 Tab이 대화상자 안에서만 돌고, Escape로 닫히며(한국어 조합 중 Escape는 조합만 취소), 여는 버튼으로 포커스가 돌아옴. (근거: settings-42, settings-83)
- [ ] I-15 `broken.pdf` 열기 → 읽기 실패 화면과 "외부 앱에서 열기" → 클릭 → macOS 기본 PDF 앱이 실행됨(파일이 깨져 그 앱이 오류를 보일 수 있음). (근거: preview-6, P14)
- [ ] I-16 탐색기 `README.md` 우클릭 > "Finder 에서 보기" → Finder가 열리고 그 파일이 선택됨. (근거: `bootstrap.rs` 163~165행 `open -R`)
- [ ] I-17 탐색기 `index.html` 우클릭 > "브라우저에서 열기" → 기본 브라우저가 `file://…/index.html`을 엶. (근거: `native/taide-native-app/src/explorer.rs` 1630~1638행)
- [ ] I-18 `index.html` 미리보기(HTML) → 본문 "synthetic"이 보임. (근거: preview HTML 경로, 보조 확인)
- [ ] I-19 앱 터미널에서 `echo https://example.com` → ⌘+클릭 → 기본 브라우저가 그 주소를 엶. (근거: `native/taide-native-app/src/terminal_links.rs` 349행, `domains/terminal_agent.rs` 207행)
- [ ] I-20 절 끝: "TAIDE 가 비활성일 때만"은 끈 채로 둠(J·K·L의 알림 확인용) → ⌘Q → `exit=0`.

## J. Keychain·네트워크: AI·LSP·동기화 (실행 10)

실행: P-9 명령, `<절>` = `J`.
이 절이 바꾸는 것:
- Keychain(P04): 로그인 키체인에 서비스 `net.gumyo.taide.native-isolated`(`bootstrap.rs` 15행), 계정 `ai-ollama-cloud`·`ai-codex`·`ai-omlx`·`github-sync`(`crates/taide-infra/src/secret.rs` 10~28행) 항목이 생깁니다. Tauri 앱 항목(`net.gumyo.taide`)과 다른 서비스명이라 기존 토큰을 읽지 않습니다. 되돌리기: 각 화면의 해제 버튼, 또는 `security delete-generic-password -s net.gumyo.taide.native-isolated -a <계정>`.
- 네트워크(P11): Taplo 내려받기 `https://github.com/tamasfe/taplo/releases/download/0.10.0/taplo-darwin-aarch64.gz`(`crates/taide-lsp/resources/lsp-servers.json` 199~217행, 설치 위치는 데이터 폴더 `lsp`, `crates/taide-model/src/paths.rs` 58~59행), Ollama Cloud `https://ollama.com/api`, Codex `https://chatgpt.com/backend-api/codex`와 토큰 확인 `https://auth.openai.com/…/whoami`(`crates/taide-ai/src/providers/*.rs`, `crates/taide-ai/src/service.rs` 16행), GitHub gist `https://api.github.com`(`crates/taide-sync/src/github.rs` 10행). gist 업로드는 GitHub 계정에 secret gist를 만듭니다. 앱 경고대로 secret gist는 비공개가 아니며 링크를 아는 사람은 누구나 볼 수 있습니다(`settings.syncSecretGistWarning`, `native/taide-native-ui/src/settings-sections-view.rs` 2723~2727행). 되돌리기: github.com에서 만든 gist를 지우고, 시험용 PAT면 폐기.
- 갖지 않은 계정·토큰의 항목은 "건너뜀"으로 회신합니다.

- [ ] J-1 설정 > LSP 서버 > "Taplo (TOML)" > "설치" → 진행률(바이트)이 오르고 "설치됨" + 알림 "언어 서버 설치 완료". (근거: settings-33, terminal-agent-61)
- [ ] J-2 `config.toml`을 열고 `[package` 처럼 닫는 괄호를 지움 → 진단(빨간 밑줄·문제 패널)이 뜸. 되돌림.
- [ ] J-3 다른 내려받기형 서버("zls" 또는 "lua-language-server", `lsp-servers.json`의 `"strategy": "download"`) "설치" → 바로 "취소" → "미설치"로 돌아감. (근거: settings-33 "취소")
- [ ] J-4 "명령어 복사" 버튼이 보이는 행 하나(앱이 직접 내려받지 않는 서버, 예: `toolchain`·`sdk-detect` 전략) → toast "명령어를 클립보드에 복사했습니다", 붙여 넣으면 화면의 설치 명령과 같음. 어느 행에 버튼이 있는지는 화면 기준입니다. (근거: settings-34, P12)
- [ ] J-5 설정 > AI: 프로바이더 Ollama Cloud, 토큰 붙여 넣고 "토큰 저장" → "토큰이 저장되었습니다", 모델 목록이 불러와지거나 "모델 목록을 불러오지 못했습니다". 결과를 적어 주십시오. (근거: settings-35·37)
- [ ] J-6 (Codex 토큰이 있으면) 프로바이더 Codex 토큰 저장 → 저장 결과와 경고 문구를 적어 주십시오. (근거: settings-35 "codex 경고")
- [ ] J-7 (OMLX 서버가 있으면) 기본 URL과 API 키 저장 → 연결 결과. (근거: settings-36)
- [ ] J-8 프로바이더를 고른 상태에서 "자동완성(Auto-Tab) 사용" 켬 → `sample.ts`에서 입력 중 흐린 제안(ghost text) → Tab으로 수락. (근거: editor-77)
- [ ] J-9 `sample.ts`에서 ⌘I → 지시 입력 → 미리보기 → 수락, 다시 해서 거절, 진행 중 취소. (근거: editor-78)
- [ ] J-10 설정 > GitHub 동기화: gist 권한 PAT 붙여 넣고 "연결" → 연결된 화면(Gist ID "아직 생성되지 않음", secret gist 경고, "지금 업로드"·"지금 가져오기"·"연결 해제") → "지금 업로드" → "GitHub Gist 로 업로드했습니다"와 Gist ID 표시. (근거: settings-45·46, `settings-sections-view.rs` 2701~2760행)
- [ ] J-11 "지금 가져오기" → "GitHub Gist 에서 가져왔습니다". 명령 팔레트 "지금 업로드"·"지금 가져오기"도 같은 결과. (근거: settings-46, commands-ui-30·31)
- [ ] J-12 github.com에서 그 gist 파일을 고치고 TAIDE 설정 하나를 바꾼 뒤 업로드 → "동기화 충돌" 대화상자("로컬 유지 후 업로드"·"원격 가져오기"). Tab이 대화상자 안에서만 돌고 Escape는 아무것도 하지 않고 닫음. 다시 열어 하나를 골라 결과 확인. (근거: settings-47, settings-83)
- [ ] J-13 절 끝(토큰 유지 확인 준비): 토큰·PAT는 해제하지 않고 ⌘Q → `exit=0`. K-1에서 재시작 뒤 유지를 보고, 해제는 K-18에서 합니다.

## K. 에이전트 연동: IDE·hooks·CLI (실행 11)

실행: P-9 명령, `<절>` = `K`.
이 절이 바꾸는 것:
- IDE lockfile(P08): `/private/tmp/taide-checksheet/claude/ide/<port>.lock`(인증 토큰 포함, 내용을 출력·기록하지 않음). 종료 때 지워지고, 시작 때 같은 폴더의 죽은 TAIDE lockfile을 정리합니다(`native/taide-native-app/src/ide-server.rs` 96·182~193행, `crates/taide-ide/src/lockfile.rs` 100~125행). 앱 터미널의 셸은 앱 환경을 물려받습니다(환경을 지우는 코드 없음, `env_clear` 검색 0건).
- hooks(P07): 프로젝트 hook은 Claude Code만이고 `project/.claude/settings.local.json`(합성 프로젝트)에 씁니다. 사용자 레벨 hook은 `~/.codex/hooks.json`, `~/.gemini/settings.json`, `~/.config/opencode/plugins/taide-agent.js`, `~/.pi/agent/extensions/taide-agent.ts`(`crates/taide-agent/src/service.rs` 1061~1064행).
    - 전달 방식이 둘입니다. Claude Code(프로젝트)와 Codex·opencode·pi(사용자 레벨)는 in-band 방식으로, hook 명령이 `if [ -n "$TAIDE_AGENT_PROTOCOL_VERSION" ]; then printf … ; fi; exit 0` 꼴입니다. TAIDE 앱 터미널(이 환경변수가 있는 곳)에서 실행한 에이전트만 `/dev/tty` 또는 Claude Code의 terminalSequence로 OSC를 내고, CLI·서버·주소가 필요 없습니다(`service.rs` 1069~1082·1260~1284행, Claude Code 버전에 따라 둘 중 하나 `crates/taide-runtime/src/agent_probe.rs` 93~110행). Gemini만 HTTP 방식이라 `"/usr/local/bin/taide" hook --url "http://127.0.0.1:<native hook 서버 포트>/claude/hook?token=…"` 명령을 쓰고 `/usr/local/bin/taide`가 있어야 설치됩니다(`service.rs` 1100~1110·1177~1192행, `crates/taide-runtime/src/agent_hook_actions.rs` 139~148행).
    - "Claude Code 훅" 스위치가 켜진 동안에는 프로젝트를 열 때마다 TAIDE 표식이 이미 있는 파일만 다시 맞춥니다. 열린 프로젝트의 `.claude/settings.local.json`과 Codex·opencode·pi 파일은 in-band 명령(opencode·pi는 TAIDE plugin 파일) 내용이 지금 기대와 다를 때만 다시 쓰고, `~/.gemini/settings.json`은 명령의 주소·토큰이 지금 native hook 서버와 다를 때 다시 씁니다(`native/taide-native-app/src/projects.rs` 33행, `crates/taide-runtime/src/agent_hook_reconcile.rs` 79~209행). 주소가 들어가는 파일은 Gemini 파일뿐이라, Tauri 앱이 쓴 Gemini hook이 홈에 있으면 그 주소가 native로 바뀌고 Tauri를 다시 켜면 Tauri가 자기 주소로 되돌립니다(20 문서 32-1 절차 3 (c)). 그래서 K-11 전에 사용자 레벨 파일을 백업합니다("에이전트 명령 표" 4번).
- CLI(P03·P06): 개발 빌드는 `.app` 번들 밖이라 설치·제거가 관리자 암호 창 전에 거부됩니다(`native/taide-native-app/src/agent-cli.rs` 53~59·80행, `crates/taide-agent/src/service.rs` 195~200행). `/usr/local/bin/taide`는 바뀌지 않습니다. 실제 설치는 "뒤 단계" (다)입니다. `taide` 명령 자체는 이 절에서 실행하지 않습니다(설치된 Tauri 앱에 열기 요청이 감, `docs/feedback/2026-09-16-taide-cli-probe-opens-file-in-app.md`).

- [ ] K-1 실행 → 설정 > AI에서 J절에 저장한 프로바이더 행이 "토큰이 저장되었습니다"(저장하지 않은 행은 "설정되지 않음"), GitHub 동기화는 J-10의 연결된 화면(Gist ID 값과 "연결 해제")으로 남아 있음. (근거: P04 "재시작 뒤 유지", `native/taide-native-ui/src/settings-sections-view.rs` 1366~1372·2701~2760행)
- [ ] K-2 앱 터미널에서 `echo $CLAUDE_CONFIG_DIR` → `/private/tmp/taide-checksheet/claude`(앱 환경을 물려받음), `echo $CLAUDE_CODE_SSE_PORT` → 숫자 포트, `echo $TAIDE_AGENT_PROTOCOL_VERSION` → `1`(K-13의 hook이 반응하는 조건). (근거: `crates/taide-runtime/src/terminal_env.rs` 26~43행, `crates/taide-agent/src/constants.rs` 42·44행)
- [ ] K-3 앱 터미널에서 `claude` 실행 → `/ide`에서 TAIDE에 연결됨. 임시 `CLAUDE_CONFIG_DIR`라 로그인을 다시 요구하는지 적어 주십시오(확인 필요). 원하면 이 절만 `CLAUDE_CONFIG_DIR=…`를 빼고 실행해도 됩니다. 그때 lockfile은 `~/.claude/ide/<port>.lock`에 생기고 종료 때 지워집니다(P08 허락 범위). (근거: 30 문서 P08)
- [ ] K-4 Claude에게 `README.md`를 열어 달라고 함 → 포커스된 pane에 탭이 열리고 TAIDE 창이 앞으로 튀어나오지 않음. (근거: terminal-agent-67 비고)
- [ ] K-5 Claude에게 `sample.ts` 한 줄을 고쳐 달라고 함 → diff 탭이 열림 → 수락하면 파일에 반영·저장, 다시 시켜서 거절하면 그대로. 끝나면 diff 탭이 닫힘. (근거: terminal-agent-71, 설정 `ideAutoOpenDiff` 기본 true `crates/taide-model/src/settings.rs` 546행)
- [ ] K-6 Claude에게 10초 넘게 걸리는 일을 시킨 뒤 끝나기를 기다림 → 알림 "에이전트 작업 완료", 본문에 에이전트 이름·소요 시간. 권한 요청에서 멈추면 "에이전트 입력 대기". (근거: terminal-agent-59, `native-notifications.rs` 14행)
- [ ] K-7 설정 > 인터페이스 > "'taide' 명령 설치" → 관리자 암호 창 없이 실패 toast "'taide' 명령 설치에 실패했습니다"(개발 빌드 사유). (근거: settings-16, `crates/taide-runtime/src/agent_host.rs` 136~150행)
- [ ] K-8 "'taide' 명령 제거"가 보이면 누름 → 암호 창 없이 실패, 기존 `/usr/local/bin/taide` 그대로("에이전트 명령 표" 3번으로 확인). (근거: `agent_host.rs` 155~157행)
- [ ] K-9 명령 팔레트 "셸 명령: PATH 에 'taide' 명령 설치"·"…제거" → K-7·K-8과 같은 결과. (근거: commands-ui-33·34)
- [ ] K-10 명령 팔레트 "Claude Code Ctrl+G 를 TAIDE 로 연결" → `/usr/local/bin/taide`가 이미 있으면 바꾸지 않고 성공 toast "새로 여는 터미널부터 Ctrl+G 가 TAIDE 로 열립니다", 없으면 K-7과 같은 실패. 이미 있는 CLI는 `/Applications/TAIDE.app`(Tauri)을 실행하므로 지금 Ctrl+G는 Tauri 앱으로 열리는 것이 맞습니다. (근거: `agent-cli.rs` 115~121행, `crates/taide-cli/src/main.rs` 15~17행)
- [ ] K-11 "에이전트 명령 표" 4번의 백업이 끝났는지 확인한 뒤 설정 > 인터페이스 > "Claude Code 훅" 스위치 켬 → 에이전트 5종이 순서대로 보임: "Claude Code" 아래에 열린 프로젝트 행(`project`와 "설치" 버튼), 이어서 Codex·Gemini·opencode·pi 사용자 레벨 스위치(각 행 아래 설명과 "이 기기의 모든 세션에 적용되며…" 경고). CLI 경고는 Gemini 행에만 해당합니다(K-16). (근거: settings-17, `native/taide-native-ui/src/settings-sections-view.rs` 20~42·690~725·832~858행)
- [ ] K-12 `project` 행의 "설치" → "Claude Code 훅을 허용할까요?" 알림: 첫 포커스, Tab이 안에서만 돎, Escape로 닫으면 설치하지 않음. 다시 "설치" → 확인 → 행이 "설치됨", `project/.claude/settings.local.json`에 TAIDE hook 항목이 생김. (근거: `native/taide-native-ui/src/settings-sections-view.rs` 555~592·796~800행, settings-83)
- [ ] K-13 K-3에서 띄운 Claude Code를 끝내고, 앱 터미널(K-2에서 `$TAIDE_AGENT_PROTOCOL_VERSION`이 `1`인 곳)의 `project` 폴더에서 다시 실행해 권한 요청을 하나 일으킴 → TAIDE가 그 터미널의 에이전트를 입력 대기로 표시(탭·rail 상태를 캡처). 이 hook은 CLI·서버 없이 `/dev/tty` 또는 terminalSequence로 OSC를 내므로 `/usr/local/bin/taide` 상태와 관계없습니다. 앱 밖 터미널에서 실행한 Claude Code는 환경변수가 없어 아무것도 보내지 않는 것이 정상입니다.
    (근거: `crates/taide-agent/src/service.rs` 1069~1082·1260~1284행, `crates/taide-runtime/src/terminal_env.rs` 40행)
- [ ] K-14 "제거" → 행이 설치 전 상태로, `settings.local.json`에서 TAIDE 항목이 사라짐.
- [ ] K-15 (선택, 사용자 레벨 hook을 시험할 때만) Codex 행 스위치를 켬(확인 대화상자 없음) → `~/.codex/hooks.json`에 TAIDE 항목이 생김 → 스위치를 끔 → "에이전트 명령 표" 4번의 diff로 백업과 같은지 확인(차이가 있으면 메인에게 알림). (근거: settings-17, 30 문서 P07, `settings-sections-view.rs` 860~877행)
- [ ] K-16 Gemini 행: "에이전트 명령 표" 3번으로 본 `/usr/local/bin/taide`가 없으면 → 행 아래 경고 "taide CLI 가 아직 설치되지 않았습니다. 이 훅을 사용하려면 먼저 설치하세요."가 보이고 스위치가 비활성. 있으면(Tauri가 만든 링크도 포함, 존재만 봄) → 경고 없이 스위치가 활성. 어느 쪽인지 적고 스위치는 켜지 않습니다(켜면 `~/.gemini/settings.json`에 위 HTTP 명령을 씀).
    (근거: `settings-sections-view.rs` 832~858행, `crates/taide-agent/src/service.rs` 1190~1192행, `crates/taide-runtime/src/agent_host.rs` 102~112행, `native/taide-native-app/src/remote-agents.rs` 60~64행)
- [ ] K-17 "Claude Code 훅" 스위치를 끔(이후 절에서 프로젝트를 열 때 다시 쓰지 않게).
- [ ] K-18 절 끝(되돌리기): 설정 > AI "토큰 해제", GitHub 동기화 "연결 해제" → 상태 "설정되지 않음"·"연결이 해제되었습니다". "에이전트 명령 표" 5번으로 Keychain 항목이 남지 않았는지 확인. ⌘Q → `exit=0` → `ls /private/tmp/taide-checksheet/claude/ide`에 `.lock`이 없음.

## L. Git: 초기화·되돌리기·동기화 (실행 12)

실행: P-9 명령, `<절>` = `L`.
이 절이 바꾸는 것(P09): `project`가 git 저장소가 되고(git CLI라 사용자 전역 git 설정·template을 읽음), 로컬 bare 원격 `/private/tmp/taide-checksheet/remote.git`에 push합니다(네트워크 없음). L-8은 선택이며 사용자가 정한 시험용 원격 저장소의 상태를 바꾸고 자격 증명·네트워크를 씁니다. L-10은 파일을 실제 휴지통으로 옮깁니다(P10).

- [ ] L-1 Git 보기(⌃⇧G) → 저장소가 아니라는 안내와 "저장소 초기화" → 누름 → "Git 저장소를 초기화했습니다", 변경 목록에 P-4 파일들. (근거: git-2)
- [ ] L-2 모두 stage → 메시지 `synthetic first` → "커밋" → 변경 목록이 빔.
- [ ] L-3 `README.md`를 고쳐 두 번째 커밋 → 명령 팔레트 "커밋 되돌리기" → 되돌리는 새 커밋이 생김("에이전트 명령 표" 7번의 `git log`로 확인). (근거: git-36, commands-ui-36, `keybinding-commands.json` `git.revertHead`)
- [ ] L-4 사용자 터미널에서 원격 준비: `git init --bare /private/tmp/taide-checksheet/remote.git`, `git -C /private/tmp/taide-checksheet/project remote add origin /private/tmp/taide-checksheet/remote.git`, `git -C /private/tmp/taide-checksheet/project push -u origin HEAD` → 성공.
- [ ] L-5 파일 하나를 고쳐 커밋 → "동기화" → 진행 표시 뒤 pull 다음 push, 알림 "풀 완료"·"푸시 완료"(받은 것만). (근거: git-7, `ko.json` `notification.gitPush*`)
- [ ] L-6 `git -C /private/tmp/taide-checksheet/project remote set-url origin /private/tmp/taide-checksheet/no-such.git` → 커밋 하나 더 → "동기화" → 오류 toast와 실패 알림. `set-url`을 `remote.git`으로 되돌림. (근거: git-7 "오류 toast")
- [ ] L-7 (J절 AI 프로바이더가 있을 때) 변경을 stage → AI 커밋 메시지 생성 → 메시지가 채워짐. 생성 중 다시 눌러 취소. (근거: git-14)
- [ ] L-8 (선택) 사용자가 정한 시험용 원격(예: 비공개 GitHub 시험 저장소)을 origin으로 바꿔 L-5 반복 → 원격에 커밋이 올라감. 끝나면 원격을 `remote.git`으로 되돌림. (근거: 30 문서 P09)
- [ ] L-9 변경 행 우클릭 > "경로 복사" → 붙이면 절대 경로. "파일 위치 열기" → Finder가 그 파일을 선택해 엶. (근거: git-23, `native/taide-native-app/src/git-scm-model.rs` 350~351행, P12·P14)
- [ ] L-10 새 파일 `untracked-synthetic.txt`를 만들고 Git 보기에서 그 행 "변경 취소" → "변경사항을 취소할까요?" 대화상자(파일 이름 문구) → 확인 → 목록과 디스크에서 사라지고 Finder 휴지통에 있음. (근거: git-20·22, P10)
- [ ] L-11 절 끝: ⌘Q → `exit=0`.

## M. 원격 접속 서버 (실행 13)

> 2026-12-14 사용자 결정으로 폐기(`docs/acknowledge/2026-12-14-native-remote-removal.md`). native 앱에 원격 접속 서버와 설정 Remote 섹션이 없어 이 절(M-1~M-8)과 "에이전트 명령 표" 9번은 실행하지 않습니다. 본문은 기록으로 둡니다.

실행: P-9 명령, `<절>` = `M`.
이 절이 바꾸는 것(P15): `127.0.0.1`의 임의 포트에 서버 소켓을 엽니다(외부 노출 없음, `native/taide-native-app/src/remote-http.rs` 87행). 비밀번호는 Keychain 계정 `remote-access`에 저장됩니다(P04). 접속 링크는 클립보드에 복사됩니다(P12). 개발 빌드는 실행 파일 옆 `remote-public/bundle-manifest.json`에서 브라우저 화면 자산을 읽는데(`native/taide-native-app/src/remote-assets.rs` 71~97행), 그 자산을 만드는 절차가 아직 없어 로그인 뒤 화면이 비어 있을 수 있습니다(확인 필요, `docs/quality-assurance/2026-10-04-m8-native-remote-assets.md` 38행). 로그인 화면은 서버가 직접 만듭니다(`crates/taide-remote/src/login_page.rs`).

- [ ] M-1 설정 > 원격 접속 > "원격 접속 활성화" 켬 → "포트 N에서 실행 중". 포트를 메인 에이전트에게 알려 "에이전트 명령 표" 9번을 실행하게 함. (근거: settings-49·50)
- [ ] M-2 "접속 링크 생성" → toast "링크가 클립보드에 복사되었습니다" → 같은 Mac 브라우저에 붙여 열기 → 비밀번호가 없으므로 바로 접속(세션 쿠키). 보이는 화면을 적어 주십시오. 연결 수가 "1개 연결됨" 꼴로 바뀜. (근거: settings-53, `remote-http.rs` 324~336행)
- [ ] M-3 비밀번호에 7자 입력 → "비밀번호는 최소 8자 이상이어야 합니다". 8자 이상 → "비밀번호 설정" → "비밀번호 설정됨"과 toast "비밀번호가 변경되어 모든 기기가 로그아웃되었습니다". M-2의 브라우저 세션도 이때 끊겨, 새로 고치면 401 글자(`authentication required` 또는 `invalid or expired link`)만 보임(비밀번호만 로그인은 아직 꺼져 있음). (근거: settings-51, `crates/taide-model/src/remote.rs` 10행, `crates/taide-runtime/src/remote_actions.rs` 36~48행, `native/taide-native-ui/src/settings-sections-data.rs` 1088~1096행, `remote-http.rs` 326~347행)
- [ ] M-4 새 링크로 브라우저 열기 → 로그인 화면 "TAIDE 원격 접속"과 "이 연결은 암호화되지 않았습니다" → 틀린 비밀번호 "비밀번호가 올바르지 않습니다" → 여러 번 틀리면 "N초 후 다시 시도하세요" → 맞는 비밀번호로 들어감.
- [ ] M-5 "비밀번호만으로 로그인 허용" 켬 → 브라우저 새 창에서 `http://127.0.0.1:<포트>/` → 로그인 화면으로 이동. (근거: `remote-http.rs` 341~343행)
- [ ] M-6 "모든 기기 로그아웃" → "모든 기기가 로그아웃되었습니다", 브라우저를 새로 고치면 다시 로그인 필요.
- [ ] M-7 허용 호스트에 `http://x` → "스킴·경로·공백·포트 없이 호스트명만 입력하세요". `example.trycloudflare.com` → 목록에 추가 → 삭제. (근거: settings-52)
- [ ] M-8 "비밀번호 제거" → "비밀번호 설정 안 됨"과 M-3과 같은 로그아웃 toast. "원격 접속 활성화" 끔 → "중지됨", 브라우저 연결이 끊김. (근거: settings-49·51, `settings-sections-data.rs` 1098~1103행)
- [ ] M-9 절 끝: ⌘Q → `exit=0`.

## N. 대형 성능·soak (release 빌드, 실행 14)

31-B4는 release 빌드로 봅니다. 지금은 키 입력 → paint, 프레임 시간 계측이 없고(native의 `perf::span`은 원격 경로 5곳뿐, `native/taide-native-app/src/remote-search.rs`·`remote-files.rs`·`remote-projects.rs`), 반복 측정 횟수와 통계, Tauri 기준선 재측정, native release 프로필이 결정 전입니다(31-B4 절차 1·2·4). 그래서 이 절은 관찰과 RSS·CPU 기록까지이고 수치 통과 판정은 "뒤 단계" (라)입니다.
더 남길 것: `/private/tmp/taide-checksheet/logs/N-rss.log`, 항목별 체감(끊김·멈춤 시간을 초 단위로).

- [ ] N-1 release 빌드: `cargo build --release --manifest-path /Users/hyunseokbyun/development/TAIDE/native/taide-native-app/Cargo.toml --bin taide-native-app --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE/experiments/native-shell-spike/target` → `…/target/release/taide-native-app`. native `Cargo.toml`에는 `[profile.release]`가 없어 cargo 기본 release 프로필(panic unwind)입니다. 루트의 `panic = "abort"`는 장애 경계를 끄므로 쓰지 않습니다(31-B4 4번).
- [ ] N-2 fixture(사용자 터미널):
    ```
    cd /private/tmp/taide-checksheet/perf
    yes 'synthetic line 0123456789 abcdefghijklmnopqrstuvwxyz' | head -c 2000000 > text-2mb.txt
    yes 'synthetic line 0123456789 abcdefghijklmnopqrstuvwxyz' | head -c 20000000 > text-20mb.txt
    yes 'synthetic line 0123456789 abcdefghijklmnopqrstuvwxyz' | head -c 50000000 > text-50mb.txt
    seq 1 300000 > lines-300k.txt
    mkdir -p tree10k tabs50 && seq -f 'tree10k/file-%05g.txt' 1 10000 | xargs touch && seq -f 'tabs50/tab-%02g.txt' 1 50 | xargs touch
    git init -q && git add -A && git commit -qm synthetic
    ```
    (근거: 31-B4 절차 3)
- [ ] N-3 실행: `TAIDE_PERF=1 CLAUDE_CONFIG_DIR=/private/tmp/taide-checksheet/claude /Users/hyunseokbyun/development/TAIDE/experiments/native-shell-spike/target/release/taide-native-app --data-dir /private/tmp/taide-checksheet/data-perf /private/tmp/taide-checksheet/perf 2>>/private/tmp/taide-checksheet/logs/N.log; echo "exit=$?"` → 창이 뜰 때까지 걸린 시간(초)을 적음. release는 `TAIDE_PERF`가 없으면 계측이 꺼집니다(`crates/taide-infra/src/perf.rs` 9·17행).
- [ ] N-4 RSS·CPU 기록 시작(두 번째 터미널): `pgrep -f 'taide-native-app --data-dir /private/tmp/taide-checksheet/data-perf'`로 pid → `while true; do date +%T; ps -o rss=,%cpu= -p <pid>; sleep 5; done >> /private/tmp/taide-checksheet/logs/N-rss.log` (N-14까지 켜 둠, ⌃C로 멈춤). (근거: 31-B4 절차 5)
- [ ] N-5 `text-2mb.txt`·`text-20mb.txt`·`text-50mb.txt`·`lines-300k.txt`를 차례로 열어 처음→끝 스크롤, 끝에서 타이핑 → 열기 시간과 스크롤·입력 끊김을 적음.
- [ ] N-6 탐색기에서 `tree10k` 펼치고 스크롤, ⌘P로 `file-09999` 찾기 → 걸린 시간·끊김.
- [ ] N-7 `tabs50`의 50개 파일을 모두 열고 탭을 오감 → 끊김 여부.
- [ ] N-8 터미널에서 `time seq 2000000` → 걸린 시간. 출력 중 타이핑해 글자가 빠지지 않음.
- [ ] N-9 `head -c 65536 /dev/urandom | base64` 실행 중 타이핑 → 입력 유실 없음. (근거: parity plan 9절 "64KiB burst 중 입력 유실 0")
- [ ] N-10 `for i in $(seq 1 600); do seq 1 2000; sleep 1; done`(약 10분 연속 출력) → 끝까지 멈춤 없음, 그동안 RSS 추이.
- [ ] N-11 잠시(예: 1분, 기준 시간 없음) 아무것도 하지 않음 → `%cpu`가 거의 0에 머무는지. 터미널을 숨긴(⌃`) 상태로도 같은지(숨김 pane frame loop 0).
- [ ] N-12 파일 20개 열고 모두 닫기를 5번 → RSS가 계속 오르는지.
- [ ] N-13 `text-2mb.txt`를 고치고 저장하지 않은 채 `kill -KILL <pid>` → N-3 명령으로 다시 실행 → 고친 내용이 복원됨(hot-exit). (근거: 31-B4 절차 6)
- [ ] N-14 (soak) 같은 상태로 오래(31-B4에 기준 시간이 없어 사용자가 정하고 실제 시간을 적음) Git 커밋·검색·터미널·LSP(J-1의 Taplo로 `.toml` 편집) 사용, 그 사이 잠자기·깨우기 1회와 보조 창 1개 → 멈춤·오류 toast·RSS 추이를 적음. (근거: 31-B4 절차 6)
- [ ] N-15 설정 > "성능 진단" > "스냅샷 읽기" → 보이는 값을 복사해 둠(원격 경로 span만 있을 수 있음). (근거: settings-54)
- [ ] N-16 프로젝트 열기가 5초를 넘거나, 파일 변경 감시가 늦거나, 검색이 멈춘 적이 있으면 재현 조건을 적어 주십시오. (근거: 31-B4 절차 7 신뢰성 부채)
- [ ] N-17 절 끝: ⌘Q → `exit=0`, RSS 기록 ⌃C.

## Q. 2026-12-01에 병합된 기능 (실행 16)

이 문서를 쓴 뒤 같은 날 병합된 기능입니다(editor-defaults·followups-2·widgets-3 lane). 실행: P-9 명령의 `<절>`을 `Q`로 하고 `--data-dir /private/tmp/taide-checksheet/data` 뒤에 `/private/tmp/taide-checksheet/project`를 붙입니다.
준비(사용자 터미널): `printf 'lossy\xff\n' > /private/tmp/taide-checksheet/project/lossy.txt`(잘못된 UTF-8이라 읽기 전용으로 열림), `printf 'a\xe2\x80\xa8b\n' > /private/tmp/taide-checksheet/project/ls.txt`(U+2028 포함).

- [ ] Q-1 `sample.ts`에서 `console`을 선택하고 선택된 글자 위를 눌러 다른 줄로 끎 → 끄는 동안 놓일 자리에 2px 점선 세로 표식이 보이고, 놓으면 그 자리로 옮겨지며 옮겨진 글자가 선택됨. ⌘Z 한 번에 원래대로. (근거: editor-94, `docs/quality-assurance/2026-12-01-native-lane-editor-defaults-selection-dnd.md` 2.1절 D4·X1b·C1)
- [ ] Q-2 같은 조작을 Option을 누른 채 놓음 → 원래 자리에도 남는 복사. 끄는 동안 포인터가 복사 모양. (같은 문서 D3·X1b)
- [ ] Q-3 끄는 도중 글자 키나 Escape를 누름 → 끌기가 취소돼 표식이 사라지고, 놓아도 옮겨지지 않음. (같은 문서 K2)
- [ ] Q-4 선택 안에 놓음 → 아무 변화 없음. 끌지 않고 선택 안을 클릭만 함 → 선택이 그 위치의 커서로 바뀜. (같은 문서 X1c·X1a)
- [ ] Q-5 `lossy.txt`를 열고 글자 입력·Backspace·붙여넣기를 시도 → 문서는 바뀌지 않고 커서 위에 "Cannot edit in read-only editor" 말풍선. 커서를 옮기거나 Escape를 누르면 사라짐. Tab은 말풍선을 띄우지 않음. (근거: editor-95, `docs/quality-assurance/2026-12-01-native-lane-editor-defaults-message-bubble.md` 2.2절)
- [ ] Q-6 `sample.ts`에서 `const` 같은 예약어에 커서를 두고 정의로 이동(F12) → 이동하지 않고 커서 위에 "No definition found for 'const'" 말풍선. 확인 필요: 예약어에서 내장 TypeScript 서비스가 빈 결과를 주는지는 실행해 봐야 하므로, 다른 문구나 동작이 보이면 본 그대로 적어 주십시오. (같은 문서 2.2절)
- [ ] Q-7 `replace-a.txt`를 연 채 사용자 터미널에서 `chmod 000 /private/tmp/taide-checksheet/project/replace-a.txt` → 편집기 자리에 인라인 오류가 보임. `chmod 644`로 되돌리면 본문이 다시 보임. 확인 필요: 권한 변경만으로 파일 감시가 다시 읽기를 일으키는지는 실행해 봐야 합니다. 변화가 없으면 그 사실을 적어 주십시오. (근거: settings-78, `docs/quality-assurance/2026-12-01-native-lane-editor-defaults-observe-inline.md`)
- [ ] Q-8 `ls.txt`를 native에서 열기 → 확인 대화상자 없이 열리고 탭이 변경됨 표시가 되지 않음(문자를 그대로 보존).
- [ ] Q-9 같은 `ls.txt`를 설치된 TAIDE(Tauri) 앱에서 열기 → 소스 판정의 기대: 확인 대화상자가 뜨지 않고 그 문자가 편집기에서 사라짐. 대화상자가 뜨거나 탭이 변경됨 표시가 되는지 본 그대로 적어 주십시오(editor-96 판정의 실기 확인, `docs/quality-assurance/2026-12-01-native-lane-editor-defaults-line-terminators.md` "사용자 실기 확인").
- [ ] Q-10 git 저장소가 아닌 `project`에서 Git 보기(⌃⇧G)를 엶 → "저장소 초기화" 버튼이 패널 가운데에 있음(L절 전에 확인, 누르지 않음). 설정 화면의 작은 버튼, 미리보기 툴바 아이콘, 목록의 스크롤 막대가 Tauri 앱과 같은 모양인지 눈에 띄는 차이만 적어 주십시오. (근거: commands-ui-68·71·77, `docs/quality-assurance/2026-12-01-native-lane-widgets-3-buttons.md` 리뷰 수정 절)

## S. 2026-12-03에 병합된 기능과 원본 동작 확인 (실행 17)

2026-12-03에 병합된 수정입니다(경계 lane, 재감사 수정 lane). 실행: P-9 명령의 `<절>`을 `S`로 하고 `--data-dir /private/tmp/taide-checksheet/data` 뒤에 `/private/tmp/taide-checksheet/project`를 붙입니다. S-1·S-2는 설치된 TAIDE(Tauri) 앱에서도 같은 조작을 해서 두 앱의 결과를 함께 적어 주십시오. 그 결과로 preview-23·24의 판정이 정해집니다.
준비(사용자 터미널): `printf '<html><body><img src="https://www.example.com/favicon.ico" alt="external"><p><a href="other.html">other</a></p></body></html>\n' > /private/tmp/taide-checksheet/project/links.html`, `printf '<html><body>other page</body></html>\n' > /private/tmp/taide-checksheet/project/other.html`.

- [ ] S-1 (두 앱 모두) `links.html`을 미리보기로 엶 → 외부 https 이미지가 보이는지, 깨진 그림으로 남는지 본 그대로. 소스 판정의 기대: 두 앱 모두 외부 자원을 막아 그림이 보이지 않음. (근거: preview-23, `docs/quality-assurance/2026-12-03-native-lane-audit-misc-explorer-preview.md` 5절)
- [ ] S-2 (두 앱 모두) 같은 미리보기에서 `other` 링크를 누름 → 미리보기 안에서 `other page`로 이동하는지, 아무 일도 없는지, 다른 창이나 탭이 열리는지 본 그대로. native의 현재 동작: 같은 문서 안 이동만 허용하고 다른 문서로는 이동하지 않음. (근거: preview-24, 같은 문서)
- [ ] S-3 터미널에서 `seq 1 500`으로 scrollback을 만든 뒤 오른쪽 끝에 포인터를 올림 → 스크롤바 thumb이 나타나고, 끌면 화면이 따라 움직이며, thumb 위아래의 빈 트랙을 누르면 그 위치로 이동함. 포인터를 떼고 잠시 두면 thumb이 사라짐. scrollback이 없는 새 터미널이나 `vim` 같은 전체 화면 프로그램에서는 thumb이 없음. Tauri 앱과 비교해 thumb을 누른 뒤 키 입력이 터미널로 가는지(포커스) 차이가 있으면 적어 주십시오. (근거: terminal-agent-10, `docs/quality-assurance/2026-12-03-native-lane-audit-terminal-terminal-wiring.md`)
- [ ] S-4 터미널에서 `printf '\033[1;38;5;1mBOLD\033[0m \033[2mdim\033[0m \033[4:3mcurly\033[0m\n'` → BOLD가 밝은 빨강, dim이 흐리게, curly에 물결 밑줄. Shift+PageUp·PageDown이 한 화면보다 한 줄 적게 움직임. 한글을 조합하는 동안 조합 중 글자가 커서 칸에 검은 바탕 흰 글자로 보임. (근거: terminal-agent-3·9·20, `docs/quality-assurance/2026-12-03-native-lane-audit-terminal-terminal-tests.md`)
- [ ] S-5 프로젝트 rail: 그룹과 그룹에 속하지 않은 프로젝트가 함께 있을 때 그 사이에 가는 구분선이 보임. rail 맨 아래 설정 버튼이 글자가 아니라 톱니 아이콘이고 포인터를 올리면 오른쪽에 tooltip. (근거: shell-42·43, `docs/quality-assurance/2026-12-03-native-lane-audit-shell-shell-a.md`)
- [ ] S-6 앱을 처음 켤 때 창이 그려지기 전의 바탕이 어두운 남색(#1e1e2e)임. Welcome의 파일 열기로 프로젝트 폴더 밖의 파일을 고름 → 열리지 않고 오류 toast. (근거: shell-2·29, 같은 문서)
- [ ] S-7 편집기: 커서가 있는 줄의 줄 번호가 다른 줄보다 밝음. 텍스트를 선택한 채 다른 pane을 눌러 포커스를 옮기면 선택 색이 옅어짐. ⌘Y는 아무 일도 하지 않고 다시 실행은 ⌘⇧Z임. (근거: editor-6·25, `docs/quality-assurance/2026-12-03-native-lane-audit-misc-git-editor.md`)
- [ ] S-8 Diff 탭(변경된 파일을 Git 보기에서 엶)의 왼쪽 읽기 전용 쪽을 누르고 글자를 입력 → 문서는 바뀌지 않고 커서 위에 "Cannot edit in read-only editor" 말풍선. (근거: editor-95, `docs/quality-assurance/2026-12-03-native-lane-boundary-4-message-bubble.md`)
- [ ] S-9 설정의 테마 구역: 사용자 테마가 없을 때 빈 상태 문구가 보이고, 언어팩 폴더 버튼이 오른쪽에 있음. 폴더 열기 버튼은 Finder에 그 폴더를 보임. (근거: settings-8·9·11, `docs/quality-assurance/2026-12-03-native-lane-audit-settings-settings-a.md`)
- [ ] S-10 PDF 미리보기를 연 채 사용자 터미널에서 그 파일을 다른 PDF로 덮어씀 → 미리보기가 빈 화면이 되지 않고 이전 쪽을 보이다가 새 내용으로 바뀜. (근거: preview-20·37, `docs/quality-assurance/2026-12-03-native-lane-audit-misc-explorer-preview.md` 6절)

## T. 2026-12-03 저녁에 병합된 기능과 데이터 왕복 (실행 18)

2026-12-03 저녁에 병합된 수정입니다(followups-4, gate-b7 lane). 실행: P-9 명령의 `<절>`을 `T`로 하고 `--data-dir /private/tmp/taide-checksheet/data` 뒤에 `/private/tmp/taide-checksheet/project`를 붙입니다. 기대 결과는 lane QA 문서의 구현 설명에서 옮긴 것이고 화면으로 확인한 것이 아닙니다. 다르게 보이면 본 그대로 적어 주십시오. T-1~T-3은 설치된 TAIDE(Tauri) 앱과 나란히 비교하면 차이를 찾기 쉽습니다.

- [ ] T-1 탐색기와 편집기 사이 분리선을 왼쪽으로 끎 → 탐색기 폭이 최소(180px)의 절반 아래로 가는 순간 끄는 동안 바로 접힘. 접혀도 가는 분리선이 남고, 그 선을 오른쪽으로 끌면 180px로 펼쳐짐. 포인터를 올리거나 끄는 동안 분리선이 강조색으로 바뀜. ⌘B로 접어도 분리선이 남음(Zen 모드에서는 없음). 접은 채 앱을 다시 켜면 접힌 상태로 복원됨. (근거: shell-57, `docs/quality-assurance/2026-12-03-native-lane-followups-4-shell-terminal.md` 3.1절)
- [ ] T-2 같은 분리선을 한 번 눌러 초점을 준 뒤 키보드로 조작 → ←/→가 폭을 조금씩 바꾸고, 최소 폭에서 ←를 누르면 접히고, 접힌 상태에서 →를 누르면 펼쳐짐. Home은 접기, End는 최대 폭, Enter는 접기와 마지막 폭으로 펼치기를 오감. 분리선을 더블클릭하면 기본 폭(240px)으로 돌아감. (근거: 같은 문서 6.1절)
- [ ] T-3 편집기 탭 줄: 탭이 간격 없이 붙어 있고 탭마다 오른쪽에 가는 선이 있음. 닫기 버튼은 탭의 오른쪽 끝. 활성 탭 아래 표시선이 2px. 파일을 한 번 눌러 연 미리보기 탭(기울임 제목)의 제목을 더블클릭해도 고정되지 않고, 탭 메뉴의 "열어두기"로만 고정됨. (근거: shell-74, 같은 문서 2.2·2.3·6.2절)
- [ ] T-4 터미널에서 `printf '\033[1mBOLD\033[0m \033[3mitalic\033[0m \033[1;3mboth\033[0m normal\n'` → BOLD가 굵은 글꼴, italic이 기울임, both가 굵은 기울임으로 보임. 터미널 글꼴에 그 모양이 없으면 굵기는 보통으로, 기울임은 기울인 합성으로 보일 수 있음. 한글을 기울임으로 찍으면 똑바로 보일 수 있음(남은 차이, terminal-agent-79가 partial인 이유). (근거: terminal-agent-79, 같은 문서 3.3·6.3절)
- [ ] T-5 설정의 테마 구역에서 사용자 테마를 복제하거나 테마 편집기에서 저장 → 테마 목록이 "불러오는 중" 문구로 바뀌며 깜빡이지 않고, 이전 목록이 그대로 보이다가 새 목록으로 바뀜. (근거: settings-6, `docs/quality-assurance/2026-12-03-native-lane-followups-4-settings-release.md` 3.1절)
- [ ] T-6 설정의 테마 구역 "새로 만들기" 버튼이 언제나 눌림 → 지금 테마를 바탕으로 한 테마 편집기가 열리고 이름 칸에 지금 테마 이름이 들어간 복제 이름이 채워져 있음. (근거: settings-8, 같은 문서 3.2절)
- [ ] T-7 데이터 왕복(native → Tauri 개발 실행 → native): `docs/quality-assurance/2026-12-03-native-gate-b7-data-compat.md` 6절의 1~5번을 그대로 따라 합니다. 비어 있는 새 격리 경로에서 시작해야 합니다(6절 "주의"). 확인할 것: Tauri 쪽 시작 오류 없음, 프로젝트·탭·테마·언어 복원, 초안 복원 제안, 접어 둔 파일 탭을 열 때 오류 없이 커서·스크롤·접기 복원, 다시 native로 돌아왔을 때 Tauri가 바꾼 값 복원. 데이터 손실이 있었는지 적어 주십시오. 이 결과로 31-B7의 판정이 정해집니다.

## U. 2026-12-16에 병합된 화면 수정 (fix-desktop-17)

2026-12-16 저녁에 병합된 수정입니다(버튼 훑기의 남은 화면, 가운데 안내 화면, 기본 스크롤 막대의 남은 적용처). 2026-12-14~15 의 화면 수정 lane(`fix-desktop-3`~`15`)의 실기 항목은 각 lane QA 문서의 "사용자 실기 항목" 절과 `docs/HANDOFF.md` 6절 8번에 있습니다. 기대 결과는 lane QA 문서에서 옮긴 것이고 화면으로 확인한 것이 아닙니다. 다르게 보이면 본 그대로 적어 주십시오.

- [ ] U-1 저장하지 않은 변경이 있는 파일을 Finder 에서 지운 뒤 그 탭을 엶 → 붉은 옅은 띠 왼쪽에 경고 아이콘과 작은 글, 띠 오른쪽 끝에 Save Draft As 버튼, 그 아래 초안이 12px 고정폭 글로 보임. (근거: `docs/quality-assurance/2026-12-16-native-lane-fix-desktop-17-button-sweep.md` 6절)
- [ ] U-2 동작 버튼이 있는 toast 의 버튼 위에 포인터 → 손가락 커서, 카드 본문에서는 화살표. (근거: 같은 문서)
- [ ] U-3 설정 → Language 의 언어 선택과 Editor 의 글꼴 선택 상자 → 글자 시작과 화살표 위치가 같음. 설정 → Plugins → Import VSIX 에서 테마가 둘 이상인 vsix → 각 후보 행의 체크박스가 두 줄의 세로 가운데. Problems 패널 → 제목과 필터·닫기 버튼이 같은 높이. (근거: 같은 문서)
- [ ] U-4 큰 텍스트 파일을 처음 엶 → 적재되는 동안 편집기 자리에 배경만 보이고 왼쪽 위에 돌아가는 표시가 없음. (근거: `docs/quality-assurance/2026-12-16-native-lane-fix-desktop-17-centered-states.md` 7절)
- [ ] U-5 언어를 한국어로 두고 `./start.sh --fallback` 으로 Activity Bar(rail) 오류 화면을 띄움(R절의 방법) → "액티비티 바"·"문제가 발생했습니다."가 여러 줄로 감겨 rail 가운데에 모두 보이고 양쪽이 잘리지 않음. "다시 시도" 버튼은 한 줄이라 rail 보다 넓으면 양쪽이 조금 잘림(원본과 같음). (근거: 같은 문서 7절·9절)
- [ ] U-6 git 저장소가 아닌 프로젝트의 git 패널 → 안내 글과 Initialize Repository 버튼이 패널 가운데. 설정에서 빈 편집기의 Welcome 을 끄고 탭을 모두 닫음 → "No file open"이 pane 가운데. (근거: 같은 문서 7절)
- [ ] U-7 마크다운 미리보기에서 아주 긴 한 줄 코드 블록 → 코드 상자 아래쪽에 10px 가로 막대. 시트가 많은 xlsx 미리보기 → 시트 탭 줄 아래 10px 막대. 깊은 경로의 파일을 좁은 pane 에서 엶 → breadcrumbs 아래 테두리 바로 위에 10px 막대(높이 32 는 그대로). (근거: `docs/quality-assurance/2026-12-16-native-lane-fix-desktop-17-scrollbars.md` 7절)
- [ ] U-8 커밋 메시지에 다섯 줄 이상 입력 → 입력 상자 안 오른쪽에 10px 세로 막대, 넘친 줄이 상자 아래로 그려지지 않음. 설정 → 스니펫 편집의 본문에 다섯 줄 이상 → 같은 막대. (근거: 같은 문서 7절)

## V. 2026-12-16에 병합된 메뉴·분할선·커서 수정 (fix-desktop-16)

2026-12-16 밤에 병합된 수정입니다(우클릭 메뉴의 여닫는 동작, 분할선의 색과 초점, slot 헤더 끌기, 편집기 겹침 위젯 커서, 단축키). 기대 결과는 lane QA 문서에서 옮긴 것이고 화면으로 확인한 것이 아닙니다. 다르게 보이면 본 그대로 적어 주십시오.

갱신(2026-12-21): 사용자 답 "분할선 색 정상, 우클릭 메뉴·커서 정상"에 따라 V-1·V-5 를 확인됨으로 표시했습니다. 커서는 어느 손잡이까지 본 것인지 답에 없어 V-7 은 그대로 둡니다(`docs/acknowledge/2026-12-14-native-fix-session-instructions.md` 15절).

- [x] V-1 (user-17) 프로젝트 둘을 좌우로 열고 사이 분할선을 끌었다 놓은 뒤 마우스를 그대로 둠 → 포인터가 1px 선 위가 아니면 곧바로 기본 색으로 돌아옴. 선에서 조금 옆(8px 안)에 올리면 크기 조절 커서만 나오고 선 색은 기본. pane 분할선, 사이드바 분리선, Problems 위 분리선, Git 그래프 분리선, Markdown 편집기·미리보기 분할선도 같음. 놓은 직후 분할선이 옛 자리로 잠깐 돌아가지 않음. (근거: `docs/quality-assurance/2026-12-16-native-lane-fix-desktop-16-slot-drag.md` 7절, `docs/bug/2026-12-16-native-divider-release-color.md`)
- [ ] V-2 분할선을 끌다가 창 밖에서 놓고 다시 창 안으로 → 선이 기본 색이고 분할선이 포인터를 따라오지 않음. 따라오거나 색이 남으면 그 조작을 적어 주십시오(놓기가 앱에 전달되지 않는 경우). (근거: 같은 버그 문서의 남은 위험)
- [ ] V-3 slot·pane·Markdown 분할선을 끌지 않고 한 번 클릭한 뒤 ←/→ → 크기가 8px 씩 바뀜. (근거: slot-drag QA 7절)
- [ ] V-4 프로젝트 이름 줄(헤더)을 자기 slot 의 가장자리나 가운데로 끌어 놓음 → 끄는 동안 자기 slot 에 놓기 미리보기가 없고, 놓아도 아무 일도 없고 오류 toast 도 없음. (근거: 같은 문서)
- [x] V-5 탭, 탭 막대 빈 곳, rail 프로젝트, 탐색기 행·빈 영역, Git 변경 행, Git 그래프 행을 우클릭 → 누르는 순간 메뉴가 열림. 누른 채 항목 위로 옮겨 놓으면 그 항목이 실행되고, 제자리에서 놓으면 메뉴가 남음. 메뉴 밖을 누르면 놓기 전에 닫힘. 메뉴가 열린 채 다른 대상을 우클릭하면 그 대상의 메뉴가 새 자리에 열림. (근거: `docs/quality-assurance/2026-12-16-native-lane-fix-desktop-16-menus.md` 8절)
- [ ] V-6 긴 파일을 스크롤해 편집기 위에 고정 줄이 보일 때 고정 줄을 우클릭 → 고정 줄 메뉴만 열리고 편집기 본문 메뉴는 열리지 않으며 커서도 그대로. (근거: 같은 문서 12절)
- [ ] V-7 ⌃Space 로 제안 목록을 열고 오른쪽·아래 가장자리에 마우스 → 화살표 사이에 막대가 있는 크기 조절 커서(이전의 양방향 화살표가 아님). 심볼 위에 마우스를 두어 뜨는 hover 문서의 가장자리도 같음. ⇧F12 참조 peek 의 분할선을 왼쪽 끝까지 끌면 오른쪽만 가리키는 커서, 오른쪽 끝에서는 왼쪽만 가리키는 커서. (근거: `docs/quality-assurance/2026-12-16-native-lane-fix-desktop-16-cursors-keys.md` 8절)
- [ ] V-8 편집기에서 ⌃⌘I → 제안 목록이 열리지 않음(⌘I 는 AI 인라인 편집, ⌃Space 는 제안). 탭을 새 창으로 옮긴 보조 창의 편집기에서 ⌘\, ⌘B, ⌘⇧F, ⌘P, ⌘K ⌘W → 그 보조 창에만 적용되고 메인 창은 그대로. (근거: 같은 문서 8절)

## W. 2026-12-17에 병합된 새 단축키 11개 (fix-desktop-19)

2026-12-16 사용자 지시로 더한 단축키입니다(원본에 없음, `docs/acknowledge/2026-12-16-native-shortcut-new-commands.md`). 모두 명령 팔레트와 키 바인딩 편집기에 행으로 보이고 다시 지정·해제가 됩니다. 기대 결과는 lane QA 문서에서 옮긴 것이고 화면으로 확인한 것이 아닙니다. 다르게 동작하면 본 그대로 적어 주십시오.

- [ ] W-1 코드 편집기에 포커스를 두고 ⌥Z → 줄 바꿈이 켜지고 다시 누르면 꺼짐. 편집기에 Ω 같은 글자가 들어가지 않음. 터미널이나 입력칸에 포커스가 있으면 줄 바꿈이 바뀌지 않고 그 자리에 글자가 들어감. (근거: `docs/quality-assurance/2026-12-16-native-lane-fix-desktop-19-registry-view.md` 10절)
- [ ] W-2 ⇧⌘M, ⌘J → 둘 다 포커스된 프로젝트의 Problems 패널을 여닫음(상태바의 문제 버튼과 같음). 프로젝트가 둘이면 포커스된 쪽만 바뀜. (근거: 같은 문서)
- [ ] W-3 편집기나 터미널에 포커스를 두고 ⌘N → 그 pane 에 untitled 탭이 열림. 탐색기에 포커스가 있으면 지금처럼 탐색기의 새 파일 입력이 시작됨. (근거: `docs/quality-assurance/2026-12-16-native-lane-fix-desktop-19-files.md` 10절)
- [ ] W-4 파일을 고친 뒤 ⇧⌘S → 저장 대화상자가 뜨고, 다른 경로를 고르면 그 파일이 새 탭으로 열리며 원래 탭은 변경 표시가 남은 채 그대로. 같은 경로를 고르면 보통 저장. 취소하면 아무 일도 없음. (근거: 같은 문서)
- [ ] W-5 여러 pane·프로젝트의 파일 몇 개를 고친 뒤 ⌥⌘S → 모두 저장되고 변경 표시가 사라짐. untitled 탭과 디스크 충돌 띠가 뜬 탭은 그대로 남음. (근거: 같은 문서)
- [ ] W-6 편집기에 포커스를 두고 ⇧⌘N → 활성 탭이 새 보조 창으로 옮겨짐. 탐색기에 포커스가 있으면 지금처럼 새 폴더 입력. 보조 창에서 ⇧⌘W → 그 보조 창만 닫힘. 메인 창에서 ⇧⌘W → 확인 없이 앱이 종료되고(닫기 버튼과 같음) 저장하지 않은 파일은 다음 실행 때 초안으로 복원됨. (근거: `docs/quality-assurance/2026-12-16-native-lane-fix-desktop-19-windows-tabs.md` 10절)
- [ ] W-7 ⌃⌘F → 전체 화면이 켜지고 다시 누르면 꺼짐(한 번에 한 번만 바뀜). Zen 모드에 들어가기 전에 켠 전체 화면은 Zen 을 나와도 유지됨. (근거: 같은 문서 4절)
- [ ] W-8 ⌘K 를 누른 뒤 ⇧Enter → 활성 탭이 고정되고 다시 누르면 해제(탭 메뉴의 Pin·Unpin 과 같음). 터미널에 포커스가 있으면 ⌘K 는 터미널 지우기. (근거: 같은 문서)
- [ ] W-9 파일 A 에서 F12 로 다른 파일의 정의로 이동한 뒤 ⌃- → A 의 원래 위치로 돌아옴. ⌃⇧- → 다시 정의 위치로. 탭을 A·B·C 순서로 누른 뒤 ⌃- 를 두 번 → A. 같은 파일에서 10줄 넘게 떨어진 곳을 클릭한 뒤 ⌃- → 앞 위치. 터미널에 포커스가 있으면 동작하지 않음. (근거: `docs/quality-assurance/2026-12-16-native-lane-fix-desktop-19-navigation.md` 9·10절)
- [ ] W-10 한글을 조합하는 중에 위 단축키와 ⌘P 가 동작하는지. 동작하지 않으면 알려 주십시오(입력기 처리의 vendor patch 가 필요해 따로 허락을 구합니다). (근거: `docs/HANDOFF.md` 6절 8번)

## X. 2026-12-22에 병합된 화면 수정 (fix-desktop-20)

| 번호 | 조작 | 기대 결과 | 근거 |
| --- | --- | --- | --- |
| X-1 | Git 패널에서 그래프와 변경 목록 사이의 선을 누르고 ↑·↓·Home·End | 선에 초점이 가고 그래프 높이가 바뀜. 앱을 다시 켜도 높이가 유지됨 | `2026-12-22-native-lane-fix-desktop-20-git-panels.md` 8절 |
| X-2 | 변경 파일이 많은 상태로 Git 목록을 스크롤 | 구역 머리와 stash 머리가 위에 붙고, 깔린 행이 함께 강조되지 않음 | 같은 문서 8절 |
| X-3 | 태그 만들기, 새 스니펫 파일, 경로로 열기, 프로젝트 그룹 대화상자 열기 | 입력 줄 높이가 같고 새 스니펫의 언어 이름이 왼쪽에 보임 | `…-dialogs-previews.md` |
| X-4 | 커밋 메시지에 한글을 여러 줄 입력 | 줄 간격이 고르고 조합 중 밑줄이 글자 아래에 있음 | 같은 문서 |
| X-5 | 탭 줄과 왼쪽 프로젝트 목록 보기 | 탭 제목이 조금 작아졌고 + 버튼과 프로젝트 아이콘이 가운데에 맞음 | `…-shell-tabs-rail.md` 7절 |
| X-6 | 심볼에 마우스를 올려 뜬 설명의 오른쪽 아래 모서리를 끌고, 닫은 뒤 다른 심볼에 올리기 | 폭과 높이가 함께 바뀌고, 다음 설명은 다시 내용에 맞는 크기로 열림 | `…-overlays.md` 7·11절 |
| X-7 | 참조 보기의 가운데 선과 아래쪽 선 끌기, diff 가운데 선에 잠시 머무르기 | 최소 폭과 높이에서 멈추고, 머문 뒤에 강조색이 서서히 나타남 | 같은 문서 7절 |

## Y. 2026-12-22에 병합된 시작 단계 수정 (fix-desktop-24)

설치한 앱을 Finder나 Dock으로 띄워서 봅니다(터미널에서 띄우면 차이가 나지 않습니다).

| 번호 | 할 일 | 기대 결과 | 근거 |
| --- | --- | --- | --- |
| Y-1 | Finder로 앱을 열고 설정의 LSP 서버 목록 보기 | 터미널에서만 찾을 수 있던 서버(`~/.cargo/bin`이나 Homebrew의 `rust-analyzer`, `gopls` 등)가 사용 가능으로 보이고, 그 언어의 파일을 열면 서버가 켜짐 | `2026-12-22-native-lane-fix-desktop-24-login-path.md` 6절 |
| Y-2 | 같은 실행의 `~/Library/Logs/net.gumyo.taide/TAIDE.log` 열기 | `native login shell PATH applied: N entries`가 한 줄 있고 N이 4보다 큼 | 같은 문서 6절 |
| Y-3 | 앱을 다시 열며 창이 뜨는 시간 보기 | 터미널 새 창을 여는 시간만큼만 늘어난 정도 | 같은 문서 6절 |

## 뒤 단계 (지금 하지 않음)

조건이 채워지면 메인이 이 절을 체크시트 절로 바꿔 알려 드립니다.

### (가) O. 실제 데이터 경로 (실행 15, shell-15 병합됨, 20 문서 32-1 절차 3, P05·P07·P08)

갱신(2026-12-01): shell-15가 병합돼(`86331e61`) 이 절은 지금 실행할 수 있습니다. `--data-dir`를 첫 인자로 준 실행은 지금까지와 같이 격리 데이터와 격리 Keychain 서비스명을 쓰므로 A~N절 명령은 그대로 유효합니다. `--data-dir` 없이 실행하면 실제 데이터(`~/Library/Application Support/net.gumyo.taide`), 실제 Keychain 서비스(`net.gumyo.taide`), 실제 로그(`~/Library/Logs/net.gumyo.taide/TAIDE.log`)를 씁니다. 근거와 절차 원문: `docs/quality-assurance/2026-12-01-native-lane-shell-15-log-coexistence.md` 6·7·10절.

이 절이 바꾸는 것: 실제 사용자 데이터 디렉터리(탭·layout·session 저장), 실제 로그 파일. `agentHooksEnabled`가 true면 TAIDE 표식이 있는 홈 hook 파일과 열린 프로젝트의 `.claude/settings.local.json`을 다시 맞춥니다(주소·토큰이 native 값으로 바뀌는 것은 `~/.gemini/settings.json`, 나머지는 in-band 명령 내용이 다를 때만, K절 머리 "hooks"). `ideIntegrationEnabled`가 true이고 `CLAUDE_CONFIG_DIR`를 주지 않으면 `~/.claude/ide`에 lockfile을 씁니다. 되돌리기: O-2의 백업. hook 주소는 Tauri를 다시 실행하면 Tauri가 다시 씁니다.

실행 명령(O-4부터, `--data-dir` 없음): `/Users/hyunseokbyun/development/TAIDE/experiments/native-shell-spike/target/debug/taide-native-app 2>>/private/tmp/taide-checksheet/logs/O.log; echo "exit=$?"`

- [ ] O-1 설치된 TAIDE(Tauri) 앱을 종료.
- [ ] O-2 데이터 백업(재부팅에 지워지지 않는 위치): `cp -Rp "$HOME/Library/Application Support/net.gumyo.taide" "$HOME/Documents/taide-data-backup-20261201"` → 복사본이 생김.
- [ ] O-3 `rg -n "agentHooksEnabled|ideIntegrationEnabled" "$HOME/Library/Application Support/net.gumyo.taide/settings.json"` → 두 값을 확인. true인 채로 진행하면 위 "바꾸는 것"이 일어납니다. lockfile을 실제 홈에 쓰지 않으려면 실행 명령 앞에 `CLAUDE_CONFIG_DIR=/private/tmp/taide-checksheet/claude`를 붙입니다.
- [ ] O-4 native 실행 → 프로젝트 목록·활성 프로젝트·탭·설정(테마·언어)·hot-exit 초안·사용자 테마·언어팩·snippet·plugin·LSP 서버 경로가 Tauri에서 보던 것과 같음.
- [ ] O-5 설정에서 AI·GitHub 동기화·원격 접속의 토큰 상태를 엶 → 기존 토큰이 재입력 없이 저장된 상태로 보임. macOS가 Keychain 접근 허용을 물으면 그 사실을 기록하고 허용 뒤 다시 확인(32-1 결정 2).
- [ ] O-6 native가 켜진 상태에서 Dock·Finder로 TAIDE(Tauri)를 실행 → Tauri 창이 뜨지 않고 native 창이 앞으로 옴.
- [ ] O-7 native 종료(⌘Q) 뒤 `ls /tmp/net_gumyo_taide_si.sock` → "No such file or directory".
- [ ] O-8 Tauri를 켠 상태에서 위 실행 명령 끝에 `/private/tmp/taide-checksheet/project/README.md`를 붙여 실행 → native 창이 뜨지 않고 바로 끝나며 Tauri 창이 앞으로 오고 그 파일이 Tauri에 열림. 이때 찍힌 `exit=` 값을 기록(확인 필요).
- [ ] O-9 Tauri 종료 → native 실행 → O-4와 같은 상태. 이어서 native 종료 → Tauri 실행 → 같은 데이터가 그대로이고 native 전용 파일 `native-window-state.json` 때문에 문제가 없음(31-B7 3번).
- [ ] O-10 로그 형식: native를 쓴 뒤 `tail -5 "$HOME/Library/Logs/net.gumyo.taide/TAIDE.log"` → `[YYYY-MM-DD][HH:MM:SS][대상][수준] 문구` 형식. native에서 창을 움직이고 입력하는 동안 `ls -l`로 본 파일 크기가 1초마다 0 근처로 되돌아가지 않음(프레임 기록이 넘쳐 계속 회전하지 않음).
- [ ] O-11 로그의 비밀 값: AI·GitHub 동기화·원격 접속·에이전트 연동을 쓴 뒤 `rg -c "Bearer|token=" "$HOME/Library/Logs/net.gumyo.taide/TAIDE.log"` → 일치 없음. 설정의 토큰 입력란에 친 문자열 앞부분으로도 검색해 없음을 확인.
- [ ] O-12 CLI: `TAIDE_APP_PATH=/Users/hyunseokbyun/development/TAIDE/experiments/native-shell-spike/target/debug/taide-native-app taide /private/tmp/taide-checksheet/project/README.md` → native에 탭으로 열림. `taide --wait`로 같은 파일을 열면 native에서 그 탭을 닫을 때 CLI가 돌아옴.

Tauri로 되돌리는 절차는 위 QA 문서 7절에 있습니다.

### (나) R. 장애 경계 fallback 화면 (boundary-2 병합됨, 실행 5회)

갱신(2026-12-01): 장애 경계 범위 확대 lane(boundary-2)이 병합돼 이 절은 지금 실행할 수 있습니다. fallback은 검사 기능이 들어간 개발 빌드(`inspection`)에서 환경 변수 `TAIDE_NATIVE_PAINT_PANIC`으로 한 번 일으킵니다. 제품 빌드에는 이 코드가 없습니다. 저장소 루트의 `./start.sh --fallback <영역>`이 그 빌드와 환경 변수를 대신 처리하고 격리 데이터로 실행합니다. 근거: `docs/quality-assurance/2026-12-01-native-lane-boundary-2-root-overlays-verdict.md` 9절.

fallback 화면의 구성은 영역 이름, "문제가 발생했습니다."(`errorBoundary.description`), 개발 빌드의 stack, "다시 시도" 버튼입니다(`crates/taide-locale/resources/locales/ko.json` 227~233행). 한 번 실행에 한 번만 일어나므로 다시 보려면 앱을 다시 실행합니다. 설치된 TAIDE(Tauri) 앱에는 fallback을 일으킬 수단이 없어 비교 캡처는 없어도 됩니다(31-B3 표 "픽셀 ErrorBoundary fallback").

- [ ] R-1 `./start.sh --fallback editorArea --log R /private/tmp/taide-checksheet/project` → 처음 그려지는 탭 내용(복원된 탭이 있으면 실행 직후, 없으면 처음 연 탭: 텍스트 편집기·터미널·설정·미리보기·Diff·ClaudeDiff 등 모든 종류)의 그 pane 자리에만 "에디터" fallback이 보이고 탐색기·상태 표시줄·다른 pane은 그대로임. "다시 시도"를 누르면 탭 내용이 돌아옴. 텍스트 편집기였다면 브레드크럼·본문이 함께 다시 그려지고 문서 내용은 그대로임. Diff 탭이었다면 같은 diff가 다시 그려짐. 터미널이었다면 세션이 살아 있어 이전 출력이 그대로 보임.
- [ ] R-2 `./start.sh --fallback editorArea.project --log R /private/tmp/taide-checksheet/project` → 상태 표시줄의 문제 토글로 문제 패널을 열면 그 프로젝트의 편집기 영역 전체(탭 바, pane, 문제 패널)가 "에디터" fallback으로 바뀌고 사이드바와 상태 표시줄은 그대로임. "다시 시도"로 돌아옴.
- [ ] R-3 `./start.sh --fallback sidebarPanel --log R /private/tmp/taide-checksheet/project` → 실행 직후 탐색기 자리에 "사이드바 패널" fallback, 편집기와 상태 표시줄은 그대로임. "다시 시도"로 탐색기가 돌아옴.
- [ ] R-4 `./start.sh --fallback statusBar --log R /private/tmp/taide-checksheet/project` → 실행 직후 상태 표시줄 자리에 "상태 표시줄" fallback, 나머지 화면은 그대로임.
- [ ] R-5 `./start.sh --fallback app --log R /private/tmp/taide-checksheet/project` → ⌘⇧P로 명령 팔레트를 처음 열 때 창 전체가 "애플리케이션" fallback으로 바뀌고 팔레트가 보이지 않음. fallback 동안 ⌘⇧P 같은 창 단축키와 파일 끌어 놓기가 동작하지 않음. "다시 시도"로 창이 돌아옴. toast가 떠 있는 상태에서 팔레트를 열었다면 toast도 함께 숨음.
- [ ] R-6 (2026-12-16 `fix-desktop-18` 추가) R-3 이나 R-5 의 fallback 화면에서 stack 상자를 봄 → 각 줄이 상자 왼쪽 끝에서 `panicked at …`·frame 번호부터 보임(고치기 전에는 글이 가로 가운데로 놓여 줄 머리가 잘림). 상자는 영역 폭(stack 이 더 좁으면 그 폭)과 최대 128px 높이로 영역 가로 가운데에 놓임. 트랙패드·휠과 막대 끌기로 가장 긴 줄의 끝과 마지막 frame 까지 스크롤됨. 근거: `docs/quality-assurance/2026-12-16-native-lane-fix-desktop-18-fallback-stack.md` 8절.
- 아직 경계 밖인 것(shell-12·commands-ui-82가 partial인 이유): Diff·ClaudeDiff 탭 내용과 파일 이력의 diff 본문, 텍스트 편집기의 peek·popup(완성·hover·이름 바꾸기 등), 텍스트 편집기 주변 chrome(브레드크럼·배너·찾기 위젯 등). 이 부분의 그리기 오류는 지금도 앱 종료 뒤 복구입니다.
- `--fallback`으로 실행한 뒤에는 실행 파일이 검사 기능이 든 빌드로 바뀌어 있습니다. 옵션 없이 `./start.sh`를 실행하면 일반 개발 빌드로 다시 빌드됩니다.

### (다) 서명된 번들 준비 뒤 (31-B6, 32-2, 32-4, P03·P06·P24·P25)

조건: native 번들 조립과 Developer ID 서명·공증(31-B6)이 끝난 뒤. 번들 identifier·실행 파일 이름·CLI sidecar·원격 자산 결정(31-B6 절차 1)이 먼저입니다.

- (다)-0 번들 조립(GUI 없음, 저장소 루트): `bun scripts/package-native.ts` → 마지막 줄 `package-native: <저장소>/experiments/native-shell-spike/target/native-bundle/TAIDE.app (version …, ad-hoc signed, verified)`. 이 번들은 ad-hoc 서명이라 (다)-1의 `spctl`은 Developer ID 서명·공증 뒤에만 통과하고, `remote-public/`은 아직 들어 있지 않습니다. Finder로 열면 `--data-dir` 없이 실제 데이터·Keychain을 씁니다. 실제 데이터 없이 시험하려면 `<앱>/Contents/MacOS/TAIDE --data-dir <절대 경로>`로 실행합니다(첫 인자일 때만 받음, 격리 Keychain 서비스명, `docs/acknowledge/2026-12-01-native-shell-15-data-path.md` 2·3번). 근거 `docs/quality-assurance/2026-12-03-native-gate-b6-local-bundle.md`.
- (다)-1 `spctl --assess --type execute -vv <앱>` 통과, `codesign --verify --deep --strict --verbose=2 <앱>`, 번들 안 `Contents/MacOS/taide-cli`·`Contents/Resources/remote-public/`·아이콘 존재(31-B6 완료 기준).
- (다)-2 fresh install(빈 데이터)과 upgrade(기존 Tauri 데이터 위) 설치 뒤 첫 실행(32-4 절차 2). `/Applications/TAIDE.app` 설치는 기존 Tauri 앱을 대체합니다(P25).
- (다)-3 `/usr/local/bin/taide` 설치: 관리자 암호 창 → 설치 뒤 `ls -l /usr/local/bin/taide`가 번들의 `Contents/MacOS/taide-cli`를 가리킴. 기존 Tauri symlink는 `ln -sf`로 바뀌므로 설치 전 대상 경로를 기록해 두고 되돌릴 때 같은 대상으로 다시 만듦(`crates/taide-agent/src/service.rs` 212~224행). 관리자 창 취소 때 성공 문구가 없음(30 문서 3절). 제거도 같은 순서로 확인.
- (다)-4 CLI 연결: `taide <파일>`, `taide --wait <파일>`(탭을 닫으면 CLI가 돌아옴), 앱 실행 중 두 번째 실행의 중계, Claude Code Ctrl+G 외부 편집(32-2 절차 3, P06).
- (다)-5 실제 프로젝트 장기 세션(Git·PTY·LSP), 강제 종료 뒤 재시작, sleep/wake, 다중 창, 대형 저장소 soak와 RSS·CPU 기록(32-4 절차 3).

### (라) 31-B4 수치 판정

조건: 반복 측정 횟수·통계, Tauri 기준선 재측정 여부, native release 프로필(P22)의 결정과 keypress → paint·프레임 시간 계측 구현 뒤(31-B4 절차 1·2·4). 그 전의 N절 기록은 관찰 근거로만 씁니다.

## 에이전트가 GUI 없이 실행할 항목 ("에이전트 명령 표")

이 lane은 실행하지 않습니다. 메인 에이전트가 사용자 실기 전후에 실행하는 명령입니다. `<포트>`·`<계정>`처럼 꺾쇠는 그때의 값으로 바꿉니다. P01~P15에 해당하는 `#[ignore]` 검사는 없습니다(`native`·`crates`·`src-tauri`·`experiments`의 `#[ignore]`는 성능 기록 검사 4개뿐: `native/taide-native-syntax/tests/engine-gate/performance.rs` 3개, `native/taide-native-editor/tests/display-map.rs` 1개). P10(휴지통)은 에이전트가 휴지통을 읽거나 지우지 않으므로 행이 없습니다(사용자 결정 7번). P13(파일 선택 창)·P14(외부 앱)는 화면이 필요해 체크시트에만 있습니다.

| 번호 | 허락 항목 | 언제 | 정확한 명령 | 닿는 대상 | 정리 | 근거 |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | P01 | I절 전 | `/usr/bin/osascript -e $'on run argv\ndisplay notification (item 2 of argv) with title (item 1 of argv)\nend run' -- 'TAIDE checksheet' 'synthetic notification'` → 종료 코드 0 | 알림 센터(발신자는 에이전트를 실행한 앱), 처음이면 그 앱의 알림 권한 항목 | 시스템 설정 > 알림에서 그 앱 허용을 원래대로(사용자) | `native/taide-native-app/src/bootstrap.rs` 17~18·177~178행과 같은 스크립트·인자 |
| 2 | P02 (선택) | I-7과 함께 | `/usr/bin/open 'x-apple.systempreferences:com.apple.Notifications-Settings.extension'` → 종료 코드 0 | 시스템 설정 앱 실행(화면 확인은 사용자 I-7) | 시스템 설정 창 닫기(사용자) | `native/taide-native-app/src/settings-ports.rs` 15~17행 |
| 3 | P03·P06 | K절 전후, (다) 전 | `ls -l /usr/local/bin/taide` | 읽기만 | 없음 | `native/taide-native-app/src/agent-hooks.rs` 24행 `TAIDE_CLI_TARGET_PATH` |
| 4 | P07 | K-11 전 | 파일마다 `ls -l /Users/hyunseokbyun/.codex/hooks.json` 등 4개(`.gemini/settings.json`, `.config/opencode/plugins/taide-agent.js`, `.pi/agent/extensions/taide-agent.ts`) → 있는 것만 `cp -p <원본> /private/tmp/taide-checksheet/backup/<이름>`; K절 뒤 `diff /private/tmp/taide-checksheet/backup/<이름> <원본>` | 사용자 홈 hook 파일 읽기·임시 폴더 쓰기 | 차이가 있으면 사용자에게 보고하고 백업으로 되돌릴지 물음 | `crates/taide-agent/src/service.rs` 1061~1064행, `crates/taide-runtime/src/agent_hook_reconcile.rs` 79~209행 |
| 5 | P04 | J절 뒤, K-18 뒤 | `security find-generic-password -s net.gumyo.taide.native-isolated -a <계정>`(계정: `ai-ollama-cloud`·`ai-codex`·`ai-omlx`·`github-sync`·`remote-access`) → 있으면 0, 없으면 0이 아님. `-g`·`-w`는 비밀 값을 출력하므로 쓰지 않음 | 로그인 키체인 속성 읽기 | 남은 항목은 `security delete-generic-password -s net.gumyo.taide.native-isolated -a <계정>` | `bootstrap.rs` 15행, `crates/taide-infra/src/secret.rs` 10~28·76~120행(keyring 3 `apple-native`) |
| 6 | P05 | (가) 때 | `rg -n "agentHooksEnabled" "/Users/hyunseokbyun/Library/Application Support/net.gumyo.taide/settings.json"`; 백업 `cp -Rp "/Users/hyunseokbyun/Library/Application Support/net.gumyo.taide" /private/tmp/taide-checksheet/backup/net.gumyo.taide`(사용자 확인 뒤) | 실제 사용자 데이터 읽기·복사 | 백업은 (가) 완료 뒤 사용자와 정리 | 20 문서 32-1 절차 3 (b)·(c) |
| 7 | P09 | L-3·L-5·L-8 뒤 | `git -C /private/tmp/taide-checksheet/project log --oneline -5`, `git -C /private/tmp/taide-checksheet/project status -sb`, L-8 전 `git -C /private/tmp/taide-checksheet/project ls-remote origin` | 합성 저장소 읽기, L-8은 시험용 원격(네트워크·자격 증명, 읽기만) | 없음(정리는 P-11) | 30 문서 P09 |
| 8 | P08 | K절 실행 중·종료 뒤 | `ls /private/tmp/taide-checksheet/claude/ide`, `ls /Users/hyunseokbyun/.claude/ide` | 파일 이름만 읽음(내용·토큰은 읽지 않음) | 없음 | `crates/taide-ide/src/lockfile.rs` 32~49행, 30 문서 3절 "IDE lockfile 토큰 읽기" |
| 9 | P15 | M-1 뒤(사용자 앱 실행 중) | `curl -s -o /dev/null -w '%{http_code}' -H 'Host: evil.example' http://127.0.0.1:<포트>/` → `403`; `curl -s -o /dev/null -w '%{http_code}' http://127.0.0.1:<포트>/` → `401`(비밀번호만 로그인이 켜졌으면 로그인 화면으로 redirect) | loopback 서버 | 없음 | `native/taide-native-app/src/remote-http.rs` 292~346행 |
| 10 | P11 | J-1 전 또는 대신 | `mkdir -p /private/tmp/taide-checksheet/agent` → `curl -fsSL -o /private/tmp/taide-checksheet/agent/taplo-darwin-aarch64.gz https://github.com/tamasfe/taplo/releases/download/0.10.0/taplo-darwin-aarch64.gz` → `shasum -a 256 /private/tmp/taide-checksheet/agent/taplo-darwin-aarch64.gz` → `713734314c3e71894b9e77513c5349835eefbd52908445a0d73b0c7dc469347d`와 같음 | github.com 내려받기 | `rm /private/tmp/taide-checksheet/agent/taplo-darwin-aarch64.gz` | `crates/taide-lsp/resources/lsp-servers.json` 199~217행 |
| 11 | P11 | J-10 전 | `curl -s -o /dev/null -w '%{http_code}' https://api.github.com/` → `200`(토큰 없이 연결만 확인) | api.github.com | 없음 | `crates/taide-sync/src/github.rs` 10행 |
| 12 | P12 (선택) | A-9·I-10·J-4·L-9 직후 | `pbpaste` → 사용자 항목의 기대 문자열과 같음 | 사용자 클립보드 읽기 | 없음 | 30 문서 P12 |

## 수정 기록 (2026-12-01 lane 리뷰 반영)

- B-8(editor-4): 기대 결과를 근거 문서와 같게 고쳤습니다. 합자 글꼴에서는 편집기에 합자가 보이는 것이 기록된 차이이고, "폰트 리가처" 스위치는 모양을 바꾸지 않습니다. 합자를 만들지 않는 것은 터미널(C-7)뿐입니다.
- A-5·A-6(shell-9): Clear Recent는 열린 프로젝트를 지우지 않으므로(`crates/taide-project/src/service.rs` 1059~1061행), 열린 상태와 닫은 뒤를 나눠 확인하도록 바꿨습니다. toast 수명 확인은 프로젝트가 없을 때 확실히 뜨는 "먼저 프로젝트를 여세요"(A-7)로 옮기고, A-8에서 `project`를 다시 엽니다. 그래서 A절 번호가 A-1~A-14로 바뀌었습니다(옛 A-6~A-8 → A-9~A-11, 옛 A-10~A-12 → A-12~A-14, 옛 A-9 삭제).
- K절: Claude Code 프로젝트 hook과 Codex·opencode·pi는 CLI 없는 in-band 명령이고, `/usr/local/bin/taide hook --url …`과 CLI 경고는 Gemini에만 해당함을 코드로 확정해 K절 머리·K-11·K-13·K-15·K-16과 (가)-3을 고쳤습니다. K-13의 "확인 필요"를 지웠습니다.
- 그 밖: 메뉴 이름 한국어 병기, D-11~D-14의 drop 대상 지정(`drop` 폴더, `project` 안 파일), C-4 비 US 배열, M-3·M-8의 로그아웃 toast, K-1·J-10 실제 문구, D-15 테마 복귀, P-11 백업 선행 조건, P-4 파일 수, P-1 `--bin` 설명.
- (2026-12-03 boundary-4 lane) R-1: `errorBoundary.editorArea`가 이제 텍스트 편집기 탭과 Diff·ClaudeDiff 탭에서도 처음 그리기에 한 번 panic하므로 "텍스트 편집기 본문과 Diff 탭은 일어나지 않음" 단서를 지우고 처음 그려지는 탭 내용 기준으로 기대 결과를 고쳤습니다(`docs/quality-assurance/2026-12-03-native-lane-boundary-4-leftovers-verdict.md` 4.5절).
- (2026-12-03 gate-b6 lane) (다)-0: 서명 번들 준비의 첫 단계로 조립 명령과 그 번들의 한계(ad-hoc 서명, `remote-public/` 없음, Finder 실행은 실제 데이터, 격리 실행 방법)를 덧붙였습니다(`docs/quality-assurance/2026-12-03-native-gate-b6-local-bundle.md`).
- (2026-12-03 메인) S절 추가: 같은 날 병합된 수정의 실기 항목 10개. S-1·S-2는 원본 Tauri 앱의 동작을 함께 확인해 preview-23·24의 판정을 정합니다. 기대 결과는 lane QA 문서의 구현 설명에서 옮긴 것이고 에이전트가 화면으로 확인한 것이 아니므로, 다르게 보이면 본 그대로 적어 주십시오.

## 결과 회신

메인에게 아래 형식으로 알려 주시면 됩니다. 통과한 항목은 적지 않아도 됩니다.

```
실패: B-3 — 한글 조합 중 마지막 글자가 두 번 들어감 (캡처 있음)
실패: F-4 — 깨운 뒤 화면 검음, F.log에 Dropped frame with error 3줄
건너뜀: P-8, F-1~F-5 — 외장 모니터 없음
기록: I-3 — 발신자 이름 Ghostty
```

- 항목 번호: P-1~P-11, A-1~A-14, B-1~B-11, C-1~C-10, D-1~D-15, E-1~E-12, F-1~F-7, G-1~G-13, H-1~H-7, I-1~I-20, J-1~J-13, K-1~K-18, L-1~L-11, M-1~M-9, N-1~N-17, Q-1~Q-10, S-1~S-10, T-1~T-7, O-1~O-12("뒤 단계" (가)), R-1~R-5("뒤 단계" (나)).
- 결과를 받으면 메인이 기능표의 실기 대기 행(terminal-agent-19, preview-14, preview-15)과 31-B3·31-B4 실기 판정을 갱신합니다(사용자 결정 1번). terminal-agent-19는 C-2(Option+E → `^[e`, Option+B → `^[b`)가 통과해야 complete입니다(13 문서 454행). C-2에서 Option+E가 `é`로 조합되면 13 문서 461행의 A안(winit vendor, P22)/B안(차이 기록) 결정이 필요합니다.
- preview-14·15는 D-2~D-9·G-12 결과와 11 문서 3.14 (d) 1번(`evaluate_checked`, 아직 구현 전)을 함께 봐서 판정합니다.

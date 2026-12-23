# fix-desktop-35 git: 줄 스테이지·이름 변경·blame·브랜치·바깥 변경 감시

작성일 2026-12-23. lane `fix-desktop-35` 묶음 1/2. 전문은 `docs/utils/2026-12-13-native-fix-lanes/findings/fix-desktop-35-git.md` 입니다. 9건 모두 원본(v0.3.0)과 함께 쓰던 공용 코드의 결함이고, 메인이 고치기로 정했습니다.

## 1. id 별 판정

검사 이름의 앞부분만 적었습니다. crate 검사는 `crates/taide-git/src/service_git_tests.rs`, 앱 검사는 `native/taide-native-app/src/` 아래입니다.

| id | 판정 | 고친 곳 | 검사 |
| --- | --- | --- | --- |
| gitChanges-4 | fixed | `crates/taide-git/src/hunk_lines.rs`(새 파일), `service.rs` `move_lines` | crate `이어서_고친_세_줄은_…`, `고른_줄만_스테이지하고_해제한_…`, `무작위_변경에서_고른_줄만_…`, `파일_끝에_줄바꿈이_없는_묶음도_…`, `자동_줄바꿈_변환을_켠_저장소에서도_고른_줄만_…`, `새_파일은_고른_줄과_실행_권한만_…`. 앱 `실제_app_gutter_누름은_…`(색인 전체 내용 단언 추가) |
| gitChanges-3 | fixed | `service.rs` `collect_status_rows`·`stage`·`unstage`·`discard`·`file_change` | crate `스테이지한_개명은_…`, `스테이지하지_않은_개명은_…`, `스테이지하지_않은_개명을_버리면_…`, `두_번_이어진_개명은_…`, `개명한_파일의_변경_표시와_…`. 앱 `실제_app_이름을_바꾼_파일은_…` |
| gitChanges-5 | fixed(충돌 파일은 리뷰 뒤 9절에서 고침) | `service.rs` `blame_range` | crate `저장했지만_커밋하지_않은_파일의_blame은_…`, `개명한_파일과_아직_커밋하지_않은_새_파일의_blame도_…`, `자동_줄바꿈_변환을_켠_저장소의_blame은_…`, `충돌이_풀리지_않은_파일의_blame도_…`, `한쪽이_지웠거나_양쪽이_새로_만든_충돌_파일의_…`, `상대가_이름을_바꾼_충돌_파일의_…`. 앱 `실제_app_파일_편집기는_gutter_막대와_blame_…`(미커밋 문구 단언 추가), `실제_app_충돌_파일의_blame은_…` |
| gitChanges-7 | fixed | `service.rs` `run_git` | crate `변경이_없을_때_커밋이_실패한_이유를_…`, `충돌한_pull의_이유는_…`. 앱 커밋 박스 검사(이유 단언 추가) |
| gitBranches-2 | fixed | `service.rs` `checkout_branch`·`other_worktree_on` | crate `다른_worktree가_쓰는_브랜치는_…`, `bare_저장소에_딸린_worktree는_…` |
| gitBranches-3 | fixed | 앱 `projects.rs`, `service.rs` `git_dirs` | 앱 `worktree와_하위_폴더와_…`, `연_뒤에_앱이나_바깥에서_만든_…`, `감시를_붙이는_사이_닫힌_…`, `실제_app은_worktree와_앱에서_만든_…`. 통합 `tests/projects.rs` `worktree는_자기_index와_head와_…`. crate `git_dirs는_…` |
| gitBranches-4 | fixed | `service.rs` `checkout_branch` | crate `같은_이름의_태그가_있어도_…` |
| gitBranches-5 | fixed | `service.rs` `collect_refs_by_oid` | crate `메시지를_넣은_태그도_…`. 앱 태그 대화상자 검사(기대값 정정, 3절) |
| gitBranches-6 | fixed | `service.rs` `checkout_remote_branch` | crate `원격_브랜치_체크아웃이_실패하면_…` |

같은 원인으로 함께 고친 것:

| id | 내용 |
| --- | --- |
| seen-1 | 이름을 바꾸고 내용도 고친 파일이 `R` 이 아니라 `M` 으로 나왔습니다. libgit2 가 두 표시를 함께 켜는데 수정부터 보던 순서를 바꿨습니다. |
| seen-2 | 이름을 바꾼 파일은 편집기 변경 막대가 옛 파일과 견주지 않아 고친 줄만 가려내지 못했습니다. 그 막대의 묶음 버리기도 옛 내용을 빈 글로 읽었습니다(버리기 쪽은 코드로만 확인). 둘 다 옛 파일과 견줍니다. |
| seen-3 | 파일 끝에 줄바꿈이 없는 묶음은 통째로 스테이지하는 것도 거절됐습니다. 앱 `실제_app_파일_끝에_줄바꿈이_없는_묶음도_…`(9절). |
| seen-4 | 아직 추적하지 않는 폴더 안의 파일은 줄 스테이지가 "변경 없음"으로 실패했고 편집기 변경 막대도 없었습니다. 새 실행 파일은 줄 스테이지에서 실행 권한이 빠졌습니다. 앱 `실제_app_추적하지_않는_폴더의_새_파일은_…`(9절). |
| seen-5 | 태그를 가리키는 태그는 태그 삭제 메뉴가 커밋과 짝짓지 못했습니다(`tags` 도 커밋까지 풉니다). 앱 `실제_app_태그를_가리키는_태그도_…`(9절). |
| seen-6 | 저장소의 하위 폴더를 연 프로젝트, `--separate-git-dir` 저장소, 바깥에서 `git init` 한 폴더도 감시가 없었습니다. `packed-refs` 만 바뀌는 변경(묶인 브랜치 삭제)도 놓쳤습니다. |
| seen-7 | 이름에 `[` `*` `?` 같은 기호가 든 경로를 패턴으로 읽었습니다. `[id].tsx` 를 변경 취소하면 같은 폴더의 `i.tsx`·`d.tsx` 변경도 사라지고, 해제도 함께 풀리며, 새 폴더 `[slug]` 는 스테이지되지 않았습니다. 리뷰에서 나와 9절에서 고쳤습니다. |

## 2. 정한 동작

- **줄 스테이지의 짝**: 합성 patch 를 만들어 적용하던 방식을 버리고, 색인 내용에서 그 묶음 자리만 다시 만들어 넣습니다. 옛 줄 수와 새 줄 수가 같으면 n 번째끼리 짝입니다. 다르면 짧은 쪽의 모든 줄을 순서대로 짝짓되, 남는 줄은 글자가 덜 비슷한 쪽으로 정하고 비슷한 정도가 같으면 앞에서부터 짝짓습니다. 짝 없는 새 줄은 그 줄만 더해지고, 짝 없는 옛 줄은 화면에서 바로 앞에 보이는 줄(없으면 묶음 첫 줄)을 고를 때 함께 지워집니다. 비교할 칸이 100만을 넘는 묶음은 앞에서부터 짝짓습니다.
- **이름 변경 행**: 한 행은 경로 한 쌍만 가지므로, 스테이지한 이름 변경 뒤에 또 고친 파일은 스테이지 행(옛 → 새, `R`)과 변경 행(새, `M`)으로 나눕니다. 스테이지·해제는 두 경로를 함께 옮깁니다. 스테이지하지 않은 이름 변경을 버리면 옛 파일이 색인 내용으로 돌아오고 새 파일은 휴지통으로 갑니다. 스테이지하지 않은 이름 변경에서 일부 줄만 스테이지하면 색인에는 이름 변경과 고른 줄이 들어갑니다.
- **blame**: `HEAD` 와 저장된 파일의 차이로 줄 번호를 맞춘 뒤 커밋된 줄만 blame 합니다. 스테이지했지만 커밋하지 않은 줄도 미커밋입니다. 공백만 바꾼 줄도 저장된 내용이 다르므로 미커밋입니다. 추적하지 않는 파일은 전처럼 오류이고 화면에는 아무것도 나오지 않습니다(`git blame` 도 실패). 스테이지하지 않은 이름 변경의 새 파일도 같습니다. 충돌이 풀리지 않은 파일은 색인을 거치지 않고 `HEAD` 와 작업 파일을 바로 견주며, 충돌 표시 줄과 상대 쪽 줄은 미커밋입니다. 기준은 원본이 쓰던 첫 부모 추적(`git blame --first-parent`)입니다. 옵션 없는 `git blame` 은 병합 중인 상대 커밋도 부모로 보아 상대 쪽 줄에 그 커밋을 답합니다.
- **실패 이유**: stderr 와 stdout 을 차례로 붙여 보이고 전체를 비밀 가림에 통과시킵니다. 충돌한 pull 은 stderr 에 가져온 범위가, stdout 에 충돌 파일이 나와서 stderr 가 비었을 때만 보는 방식으로는 이유가 빠집니다.
- **감시**: 공유 git 폴더 하나를 감시하고, 상태는 그 작업 폴더의 `index`, 참조는 그 작업 폴더의 `HEAD` 와 공유 `refs`·`packed-refs` 만 봅니다. 형제 worktree 의 색인 변경으로 상태를 다시 읽지 않습니다. 연 뒤에 생긴 저장소는 프로젝트 파일 감시가 `.git` 을 보면 붙이므로 앱 초기화와 바깥 `git init` 이 같은 길을 씁니다. 붙인 직후 상태와 참조를 한 번 다시 읽습니다.

## 3. 검사가 놓쳤던 이유와 고친 기대값

- 앱의 줄 스테이지 검사는 `git diff --cached` 에 고른 새 줄이 있는지만 보고, 옛 줄이 남았는지는 보지 않았습니다. crate 검사는 추가만 있는 묶음뿐이었습니다.
- 커밋 실패 검사는 오류 알림의 개수만 셌습니다.
- blame 검사는 미커밋 줄이 있는 파일을 쓰면서 그 줄의 문구를 보지 않았습니다.
- 감시 검사는 `.git` 이 폴더인 가짜 저장소만 썼고, 초기화 검사는 가짜 포트가 이벤트를 직접 보냈습니다.
- 아래 둘은 결함을 기대값으로 고정하고 있어서 고쳤습니다.

| 검사 | 전 | 후 | 근거 |
| --- | --- | --- | --- |
| `application-git-base-tests.rs` `실제_app_변경_목록은_…` | `git mv b.txt c.txt` 가 `b.txt` 로 보임 | `c.txt` 로 보이고 `b.txt` 는 없음 | gitChanges-3 |
| `application-git-graph-tests.rs` `실제_app_태그_대화상자는_…` | 메시지를 넣은 태그의 이름표 0개 | 1개 | gitBranches-5 |

`tests/projects.rs` 의 `git_invalidation` 검사 3개는 함수가 git 폴더를 함께 받게 되어 인자만 더했고 기대값은 그대로입니다. `packed-refs` 한 줄을 더했습니다.

## 4. 원본과 다르게 둔 점

9건과 seen 6건은 모두 원본에도 있던 결함이라 화면이 원본과 달라집니다. 취향의 차이로 바꾼 것은 없습니다. 저장 파일 형식과 기존 문구 값도 그대로입니다.

- 다른 worktree 가 쓰는 브랜치의 안내는 맞는 문구 키가 없어 `error.git.operationFailed` 의 자세한 내용 자리에 git 과 같은 영어 문장(`'main' is already used by worktree at '…'`)을 넣었습니다.
- `error.git.noNewlineAtEofLineStageUnsupported` 와 `error.git.rangeHasNoChangedLines` 는 이제 내는 곳이 없습니다. 카탈로그는 공용 파일이고 키 목록 검사가 있어 지우지 않았습니다.

## 5. 실패 → 통과

- 고치기 전 `cargo test … taide-git … --lib -- git_tests`: 20개 중 20개 실패. 무작위 검사는 600번 중 440번이 기대 내용과 달랐습니다.
- 고치기 전 앱: `실제_app은_worktree와_앱에서_만든_…`(`watched changes` 시간 초과), `worktree와_하위_폴더와_…`, `연_뒤에_앱이나_바깥에서_만든_…` 실패. 앱의 다른 단언(이름 변경·줄 스테이지·blame·커밋 이유)은 crate 를 고친 뒤에 써서 실패를 따로 보지 못했습니다. 그 결함의 고치기 전 상태는 6절의 화면으로 확인했습니다.
- 첫 구현에서 이름 변경 검사 5개가 더 실패해 seen-1 을 찾았습니다.

마지막 결과(모두 `--locked --offline`, lane 전용 target):

| 명령 | 결과 |
| --- | --- |
| `cargo test` taide-git, 휴지통 이름 4개 `--skip` | 130 통과, 3 제외 |
| `cargo test` taide-runtime, 같은 `--skip` | 전부 통과 |
| 앱 `--lib -- --test-threads=2 git`, 휴지통 검사 제외 | 142 통과 |
| 앱 `--lib` projects·보조 창·ipc·파일 읽기·rail·event_relay·string_audit | 56 통과 |
| 앱 `--test projects --test host` | 7 통과, 9 통과 |
| UI `cargo test --features native-host,inspection`(필터 없음) | 전부 통과 |
| UI·앱 `cargo check --all-targets`(앱은 기본과 `inspection`) | 종료 코드 0 |
| `cargo clippy --all-targets -- -D warnings` taide-git, 앱(기본과 `inspection`, `--no-deps`) | 종료 코드 0 |
| `cargo fmt -- --check` taide-git·taide-runtime·앱·UI | 종료 코드 0 |

- 앱 git 필터의 첫 실행에서 `실제_app_ide_open_diff는_…` 가 `+[NSFont monospacedSystemFontOfSize:weight:]` 의 NULL 로 한 번 실패했습니다. 앱을 띄우는 중 시스템 글꼴 호출이 실패한 것이고, 단독 실행과 다음 전체 실행에서 통과했습니다.
- taide-git 전체를 `--skip` 없이 한 번 돌렸습니다. 해당 3개는 `DirectoryTrash`(임시 폴더)를 쓰므로 실제 휴지통은 쓰지 않았습니다.

## 6. 드라이버 확인

아래 표의 `after-*` 캡처(23:01~23:13)는 `service.rs` 를 마지막으로 고치기(23:05) 전 빌드로 찍은 것이 섞여 있습니다. 최종 코드로 다시 확인한 결과는 9.4절의 `final-*` 입니다.

시나리오와 캡처는 `/Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/fix-desktop-35/` 의 `scenarios/`·`shots/` 에 있습니다. 표본 저장소는 앱 안 터미널에서 `bin/mk.sh seed before|after` 로 만들었고, 고치기 전 결과는 `before-*`, 고친 뒤는 `after-*` 입니다. 색인과 상태는 `repos/<before|after>/report.log` 로 봤습니다.

| 시나리오 | 고치기 전 | 고친 뒤 |
| --- | --- | --- |
| `*-lines`(가운데 줄) | 색인 `c=3` 이 남고 `c=30` 이 `d=4` 뒤에 붙음 | `c=30` 으로만 바뀜 |
| `*-lines-first`(첫 줄) | 색인에서 c, d 줄이 사라짐 | b 만 바뀜 |
| `*-lines-crlf` | 위와 같은 손상 | CRLF 그대로 c 만 바뀜 |
| `*-rename` | 옛 이름, 파일 열기 오류 | 새 이름, 도움말 `옛 → 새`, 파일과 diff 가 열리고 탐색기에 `R` |
| `after-rename-move`, `after-rename-unstage` | - | 메뉴로 스테이지하면 `R 옛 -> 새`, 해제하면 처음 상태 |
| `*-blame` | 1~3행과 8행이 first commit | 1~3행 미커밋, 8행 `Other` second commit |
| `*-clean` | 이유 없는 오류 | `nothing to commit, working tree clean` |
| `*-inuse-wt`, `*-inuse` | 거절하면서 `A c.txt` / `D c.txt` 가 스테이지됨 | 거절하고 상태가 깨끗함 |
| `*-watch` | 바깥 커밋·브랜치가 반영되지 않음 | 브랜치 이름과 그래프가 갱신됨 |
| `*-fresh` | 커밋한 파일이 계속 `U`, 그래프 없음 | `변경사항 없음`, 새 브랜치와 그래프 |
| `*-dup` | detached `HEAD`, 주석 태그 이름표 없음 | `release/1.0` 브랜치, `v2-annotated` 이름표 |
| `*-stray` | 로컬 브랜치가 남음 | `main` 만 있음 |

이름 변경의 버리기는 제품이 실제 휴지통을 쓰므로 드라이버로 누르지 않았습니다. crate 검사(임시 폴더 휴지통)로만 확인했습니다.

## 7. 사용자 실기 항목

- [ ] 이름을 바꾼 파일을 Git 패널에서 "변경 취소" 하면 옛 파일이 돌아오고 새 파일이 Finder 휴지통에 있습니다.

## 8. 테스트 부채

| 재현 조건 | 생략 이유와 남은 위험 | 실행 시점 |
| --- | --- | --- |
| 첫 줄 앞을 지우고 첫 줄 바로 뒤도 지운 파일에서 1행을 고름 | 두 묶음의 표시 줄이 모두 1행이라 줄 스테이지가 "여러 묶음" 오류를 냅니다. 색인은 바뀌지 않습니다 | 여러 묶음에 걸친 선택을 지원할 때 |
| 줄 수가 다르고 비교 칸이 100만을 넘는 묶음 | 비슷한 줄을 찾지 않고 앞에서부터 짝짓습니다. 고르지 않은 새 줄은 들어가지 않지만 짝이 어긋날 수 있습니다 | 큰 자동 생성 파일의 줄 스테이지 문의가 있을 때 |
| `git add -p` 로 일부만 스테이지한 파일의 변경 막대에서 묶음 스테이지 | 막대는 `HEAD` 기준, 스테이지는 색인 기준이라 범위가 다르면 오류입니다(원본과 같음, 이번에 바꾸지 않음) | 편집기 변경 막대를 손볼 때 |
| submodule 을 프로젝트로 연 경우의 감시 | `--separate-git-dir` 로 같은 모양(`.git` 파일, 공유 폴더 없음)만 확인했습니다 | submodule 문의가 있을 때 |
| 저장소가 아닌 폴더가 상위 저장소(예: 홈의 dotfiles) 안에 있음 | 상태와 그래프가 상위 저장소를 보이므로 감시도 그 `.git` 전체에 붙습니다. 상위 저장소가 매우 크면 감시 비용이 늘 수 있고 재지 않았습니다 | 큰 상위 저장소에서 느리다는 문의가 있을 때 |
| `git init` 직후 감시를 등록하기 전에 파일 알림이 또 옴 | 알림마다 감시자를 만들고 먼저 등록된 것만 남깁니다. 결과는 맞고 잠깐의 낭비만 있습니다 | `projects.rs` 의 감시 등록을 손볼 때 |

## 9. 수정(리뷰 반영, 2026-12-24)

### 9.1 충돌이 풀리지 않은 파일의 blame (gitChanges-5)

- 결함이 맞았습니다. 충돌 파일은 `HEAD` 와 색인, 색인과 작업 파일의 차이를 합칠 때 libgit2 가 묶음 없는 충돌 표시만 돌려줘서, 작업 파일의 줄 번호를 `HEAD` 의 같은 번호에 붙이고 있었습니다.
- 색인에 그 경로의 충돌이 있으면 색인을 거치지 않는 `HEAD` 와 작업 파일의 비교(`diff_tree_to_workdir`)로 묶음을 구합니다. `HEAD` 에 없는 충돌 파일(우리가 지운 파일)은 오류 대신 모든 줄이 미커밋입니다.
- `git blame --first-parent --line-porcelain` 과 줄마다 대조했습니다. 기본·diff3·`core.autocrlf` 충돌, 충돌 중에 더 고친 파일, 해결해 스테이지한 뒤, 우리가 지움·상대가 지움·양쪽이 만듦, 상대가 이름을 바꿈.
- 편집기 변경 막대는 바꾸지 않았습니다. 충돌 파일은 원본처럼 막대 대신 충돌 영역을 그립니다.

### 9.2 기호가 든 이름 (seen-7)

- 변경 취소는 경로를 글자 그대로 읽게 했고(`disable_pathspec_match`), 그 선택지가 없는 해제와 폴더 스테이지는 기호 앞에 `\` 를 붙여 넘깁니다. 파일 이력의 경로도 글자 그대로 읽습니다.
- `[id].tsx`, `*.tsx`, `?.tsx`, `!i.tsx`, 저장소 맨 위의 `!뿌리.tsx`·`#뿌리.tsx` 로 스테이지·해제·변경 취소·이력을 확인했습니다(crate `이름에_글롭_기호가_든_…`).
- 충돌을 푸는 중에 이름이 `#` 로 시작하는 다른 파일을 변경 취소하면, 충돌 파일에 적던 내용이 처음 충돌 상태로 되돌아갔습니다. libgit2 가 `#` 이름을 주석으로 읽어 충돌 파일 전부를 대상으로 삼기 때문입니다. 고른 파일에 충돌 파일이 없으면 충돌 파일을 건너뜁니다(crate `다른_파일을_버려도_풀던_충돌_파일은_…`).

### 9.3 그 밖에

- 이름이 바뀐 옛 파일을 찾을 때, 색인에 있는 새 파일은 작업 폴더 전체를 훑지 않고 `HEAD` 와 색인만 견줍니다. 추적하지 않는 파일의 blame 은 상태를 읽기 전에 오류로 끝나므로 커서를 옮길 때마다 저장소를 훑지 않습니다. 추적하지 않는 파일의 변경 막대는 이름 변경을 찾아야 해서 파일을 열거나 바뀔 때 한 번씩 작업 폴더를 훑습니다. 시간은 재지 않았습니다.
- `retry_unread_files` 를 편집기 영역 파일로 옮기고, 새 검사 mod 를 `domains/shell.rs` 목록 끝으로 옮겼습니다. 동작은 같습니다.
- 명령 실패 이유에는 길이 상한이 없습니다. hook 이 길게 출력하면 알림이 커집니다. stderr 는 전에도 그대로 붙였고, 어디를 줄일지는 정해진 것이 없어 바꾸지 않았습니다.

### 9.4 드라이버 확인(최종 코드)

고친 코드(00:04)로 빌드한 드라이버(00:08)로, 새 표본 `repos/final` 에서 6절의 git 시나리오를 모두 다시 눌렀습니다. 색인과 상태는 `repos/final/report.log` 입니다. 그 뒤 `service.rs` 의 `discard` 에 충돌 파일 건너뛰기 한 줄이 더 들어가서(00:19), 다시 빌드한 드라이버(00:20)로 변경 취소만 한 번 더 눌렀습니다(`final-glob-discard-2`). 충돌 파일이 있는 상태의 변경 취소는 드라이버로 누르지 않았습니다.

| 시나리오 | 결과 |
| --- | --- |
| `final-lines`, `final-lines-first`, `final-lines-crlf`, `final-rename`, `final-rename-move`, `final-rename-unstage`, `final-blame`, `final-clean`, `final-inuse-wt`, `final-inuse`, `final-watch`, `final-fresh`, `final-dup`, `final-stray` | 6절의 "고친 뒤"와 같음. 다른 worktree 안내의 경로 끝에 `/` 가 없음 |
| `final-conflict` | 충돌 표시 줄, `theirs 6`, `theirs tail` 은 미커밋, `ours top`·`ours 6` 은 ours commit, 나머지는 base commit. 줄마다 `git blame --first-parent` 와 같음 |
| `final-eof` (seen-3) | 줄바꿈 없는 묶음에 커서만 두고 스테이지하면 `M  e.txt` |
| `final-untracked` (seen-4) | 추적하지 않는 폴더의 `n.sh` 세 줄에 추가 막대. 가운데 줄만 스테이지하면 색인은 `100755` 이고 내용은 `n2` |
| `final-nested` (seen-5) | `v3-nested` 이름표와 삭제 메뉴의 `v2-annotated`·`v3-nested` |
| `final-glob`, `final-glob-discard` (seen-7) | `[slug]` 폴더를 스테이지하면 `[slug]/page.tsx` 만 들어감. `[id].tsx` 를 변경 취소하면 그 파일만 돌아오고 `i.tsx`·`d.tsx` 의 변경은 남음 |
| `final-glob-discard-2` | `d.tsx` 를 변경 취소하면 `d.tsx` 만 돌아오고 `i.tsx` 는 남음 |

### 9.5 실패 → 통과

- 고치기 전 `cargo test … taide-git … --lib -- git_tests`: 25개 중 새 검사 3개 실패(충돌 2, 기호 1). 충돌 검사는 7번째 줄부터 git 과 달랐고, 기호 검사는 해제에서 다른 파일 3개가 함께 풀렸습니다. 충돌 중 변경 취소 검사는 그 뒤에 쓰고, `#뿌리.txt` 에서 충돌 파일이 되돌아가는 실패를 본 뒤 고쳤습니다. 변경 취소·스테이지·이력의 기호 처리는 같은 검사가 앞 단계(해제)에서 멈춰 고치기 전 실패를 따로 보지 못했습니다. 이름을 바꾼 충돌 검사는 고친 뒤에 써서 실패를 보지 못했습니다.
- 새 앱 검사 4개는 crate 를 고친 뒤에 썼으므로 고치기 전 실패를 따로 보지 못했습니다.

| 명령 | 결과 |
| --- | --- |
| `cargo test` taide-git, 휴지통 이름 4개 `--skip` | 135 통과, 3 제외 |
| `cargo test` taide-runtime, 같은 `--skip` | 521 통과 |
| 앱 `--lib -- --test-threads=2 git`, 휴지통 검사 제외 | 146 통과 |
| 앱 `--lib` project_state·missing_draft·file_loading·project_rail·projects::·string_audit·welcome | 64 통과 |
| 앱 `--test projects --test missing_draft --test tabs` | 7, 7, 3 통과 |
| 앱 `cargo check --all-targets` | 종료 코드 0 |
| `cargo clippy --all-targets -- -D warnings` taide-git, 앱(`--no-deps`) | 종료 코드 0 |
| `cargo fmt -- --check` taide-git·앱 | 종료 코드 0 |

`discard` 한 줄을 더한 뒤에는 taide-git 전체·clippy, taide-runtime 전체, 앱 git 필터를 다시 돌렸고 위 수는 그 결과입니다. 프로젝트 쪽 앱 검사(64)와 통합 검사, 앱 check·clippy 는 그 전의 결과입니다. UI crate 와 taide-model 은 이번 수정에서 바꾸지 않아 5절의 결과를 그대로 씁니다.

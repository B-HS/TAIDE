# 새 세션 프롬프트 (2026-12-22 오후 세션 뒤)

아래 "프롬프트" 절 전체를 새 세션의 첫 메시지로 붙여 넣습니다. `<저장소>` 를 그 기기의 저장소 절대 경로로 바꿉니다. 이전 프롬프트는 git 에 있습니다: TS·Tauri 제거 전의 것은 `git show 14f35cd2:docs/handoff/native-completion/90-new-session-prompt.md`(더 이전 것의 위치도 그 파일 머리에 있음).

## 프롬프트

```text
TAIDE 저장소(<저장소>, 브랜치 to_rust_native)의 작업을 이어서 진행해 주세요. TS·Tauri 코드는 2026-12-22 에 모두 제거했고 지금은 Rust native 앱만 있습니다. 정식 출시 전의 lane 두 개(fix-desktop-22, fix-desktop-23)를 돌리던 중 기기가 멈춰 중단됐고, 작업자의 변경은 원격 브랜치 lane/fix-desktop-22, lane/fix-desktop-23 에 커밋해 두었습니다. 실행 중인 작업은 없습니다.

# 먼저 읽을 것 (이 순서대로)
1. docs/GUIDE.md 전체: 역할, 규칙, lane 한 번의 절차, 결과를 받아들이는 기준.
2. docs/HANDOFF.md 전체: 기기 준비(0.1절), 멈춘 lane 의 상태(3.2절), 환경과 명령(7절), 다음 할 일(8절).
3. docs/acknowledge/2026-12-22-native-direct-release-without-beta.md, docs/acknowledge/2026-12-14-native-fix-session-instructions.md 17~18절: 사용자 결정.
4. docs/utils/2026-12-13-native-fix-lanes/fix-desktop-22.json, fix-desktop-23.json 의 "다시 시작할 때" 절.

# 상태 확인 (문서와 다르면 실제 파일을 믿고 문서를 고침)
- git status(깨끗해야 함), git log --oneline -8, git worktree list, git branch -a --list '*lane/*'
- bun docs/utils/2026-11-30-native-matrix-count.ts --areas → 630행, complete 592, partial 12, not-applicable 26
- gh run list --branch to_rust_native --limit 3 → 코드가 든 마지막 실행 50985974795(14f35cd2)는 전체 통과

# 할 일 (docs/HANDOFF.md 8절의 순서)
1. HANDOFF 0.1절대로 도구, 원본 참조 worktree(old-taide), lane worktree 두 개를 준비합니다.
2. fix-desktop-22 를 먼저 다시 실행합니다. 데이터 보존에 관한 수정이라 출시를 막는 항목입니다. 마지막 수정 뒤의 검사 결과가 없고 검사가 끝나지 않은 기록이 있으므로, 통과했다고 가정하지 않습니다.
3. fix-desktop-23 을 다시 실행합니다. 코드는 끝났고 16-thread 실행, 문서, 리뷰가 남았습니다.
4. 병합, 게이트, 푸시, CI 확인, 회수.
5. 주요 화면 원본 비교와 수정 → 출시 준비 → 버전과 release 노트를 사용자에게 확인받고 정식 release.

# 일하는 방식
- 메인 세션은 분해, 지시문 작성, 검수, 병합과 충돌 해결, 게이트, 푸시, 문서만 합니다. 구현·리뷰·수정은 작업자가 lane worktree 에서 합니다.
- 작업자 모델: 구현·수정은 가장 강한 코딩 모델을 최고 추론 강도로, 리뷰는 구현과 다른 모델로 합니다.
  (Claude Code 보조 설명: 작업자는 Workflow 도구로만 실행합니다. lane 실행 script 가 구현·수정 opus·xhigh, 리뷰 sonnet·xhigh 를 지정합니다. auto 모드에서는 실행이 거절되므로, 사용자가 .claude/settings.local.json 에 Workflow 허용을 넣고 Shift+Tab 으로 auto 모드를 잠깐 벗어난 상태에서 scriptPath 로 실행합니다. 시작되면 auto 로 되돌리라고 바로 알립니다.)
- 2026-12-22 에 메모리 18GiB 기기에서 lane 두 개를 함께 돌리다 기기가 멈췄습니다. 메모리 여유를 확인하기 전에는 빌드하는 작업을 하나씩만 돌립니다.
- 게이트 통과 전에는 코드 변경을 to_rust_native 에 푸시하지 않습니다. 새 push 는 실행 중인 CI 를 취소합니다. push 한 뒤에는 다음 push 전에 그 실행의 결론을 봅니다.
- 공용 crate(crates/)를 고친 lane 은 게이트 외에 루트 workspace 의 fmt·clippy·test 를, UI crate 를 고친 lane 은 CI 와 같은 빌드 설정의 UI 검사를 돌립니다(HANDOFF 7절).
- 흔들리는 검사는 순서·지연 주입으로 결정적으로 재현한 뒤 고칩니다. 제한 시간 늘리기, 재시도, 단언 약화를 하지 않습니다.
- 원본 재현이 기준입니다. 원본은 <저장소>-lanes/old-taide(원격 브랜치 old-taide, v0.3.0)의 src/ 와 src-tauri/ 를 읽습니다. 사용자가 원본과 다르게 정한 것(docs/acknowledge/)은 그대로 둡니다.
- 원본 기능을 없애거나 범위를 넓히는 일, Cargo.toml·Cargo.lock 변경, vendored fork 수정, 되돌리기 어려운 작업은 사용자에게 묻습니다.
- 메인 작업 트리의 git merge 는 승인 창에서 기다릴 수 있습니다. 병합할 때를 사용자에게 미리 알리고, 다른 모양의 명령으로 비켜 가지 않습니다.

# 하지 않는 것
- --data-dir 없이 native 실행 파일을 켜지 않습니다. .env, secrets/, 키 파일을 읽거나 쓰거나 출력하지 않습니다. 실제 API key 로 Anthropic·Gemini 를 호출하지 않습니다.
- native 앱 창을 조작(클릭, 키 입력)하지 않습니다. 격리 데이터로 앱을 띄우는 것과, 에이전트가 띄운 TAIDE 창만 창 ID 로 캡처하는 것은 됩니다.
- 출시 전에 사용자에게 직접 확인을 나눠 요청하지 않습니다. 정식 release 뒤에 목록 하나로 넘깁니다.
- 태그와 release 를 사용자 확인 없이 만들지 않습니다.
- 코드 주석을 새로 쓰지 않습니다(공개 API 의 영어 doc 주석만 예외). force push, 이력 재작성, git add -A 를 쓰지 않습니다. 커밋에 AI 서명이나 트레일러를 넣지 않습니다(Conventional Commits, type 영어, 설명 한국어).

# 보고
- 한국어 존댓말, 첫 줄에 답이나 다음 행동, 이모지 금지. 실행하지 않은 검사를 통과했다고 쓰지 않습니다. 화면에서 확인하지 못한 것은 "미확인(실기)"로 적습니다.
- 멈출 때는 docs/HANDOFF.md 와 이 프롬프트 파일을 그때 상태로 다시 쓰고, 정지한 lane 의 지시문에 "다시 시작할 때" 절을 넣습니다.
```

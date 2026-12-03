# 이 lane 의 공통 배경 (2026-12-03, 아래 경로는 이 lane worktree 기준 상대 경로)
배치 31 의 출시 전 게이트 작업입니다. 기능 변화가 없으므로 기능표 행은 바꾸지 않습니다(대응표·영역 문서 갱신 없음, 반환의 idStatus 에는 id 를 배치 항목 이름으로 적음). 결과는 QA 문서 하나에 쓰고 docs/handoff/native-completion/20-gates-31-33.md 의 해당 절 끝에 "갱신(2026-12-03)" 한 줄을 덧붙입니다.

지금 사실(옛 문서보다 우선):
- vendored fork 는 모두 native/vendor/<폴더> 에 있습니다(목록 native/vendor/README.md). LSP mock 소스는 native/taide-native-app/examples/native-lsp-mock.rs 입니다.
- 기본 데이터 경로와 Keychain 서비스명은 Tauri 앱과 같습니다(2026-12-01 shell-15 결정, docs/acknowledge/2026-12-01-native-shell-15-data-path.md). `--data-dir <절대 경로>`를 첫 인자로 주면 격리 실행입니다. 20 문서의 "배치 32 전에는 바꾸지 않습니다" 류 설명은 낡았습니다.
- 휴지통 이동은 주입 포트(taide_infra::trash::Trash)이고 검사는 DirectoryTrash 를 씁니다.
- 루트 workspace 의 fmt·clippy·test 와 TS 검사 5종은 2026-12-03 에 통과 상태로 맞췄습니다(docs/quality-assurance/2026-12-03-native-gate-b2-automated-checks.md).

금지: GUI 실행, 실제 사용자 데이터·Keychain·휴지통, /Applications·/usr/local/bin 쓰기, Apple 서버 인증(공증), 보호 번들 이름(TAIDE M8 Egui Spike.app, TAIDE M8 Iced Spike.app) 경로 쓰기, experiments/native-shell-spike/package-spike.sh 실행, 동결 native/taide-remote-web 소스 변경.


# native 기본 스크롤 막대가 원본 `::-webkit-scrollbar` 와 다름 (s12-default-scrollbar)

## 증상

원본에서 `ScrollContainer` 를 쓰지 않는 `overflow-*-auto` 영역(Welcome, 오류 경계 stack, 설정 Performance 의 `pre`, VSIX 후보 목록, 원본 파일이 지워진 초안 보기 등)이 넘치면 폭 10 의 둥근 막대가 내용 폭을 차지하며 나타납니다. native 의 같은 영역은 egui 기본 떠 있는 막대(포인터를 올려야 보이고, 폭을 차지하지 않고, `fg_stroke` 색)였습니다. 그래서 창을 줄여 Welcome 이 넘쳐도 막대가 보이지 않고 열이 원본보다 5px 오른쪽에 있었습니다.

## 재현

1. 프로젝트 0개로 앱을 열고 창 높이를 Welcome 내용보다 낮게 줄입니다.
2. 원본: 오른쪽 끝에 `#45475a` 둥근 막대, 열이 막대 폭의 절반만큼 왼쪽. native(수정 전): 막대 없음(포인터를 올리면 가는 egui 막대), 열은 영역 전체 폭의 가운데.

## 원인

native 에는 원본의 겹침형 `ScrollContainer` 대응(`ui_scroll::show`)만 있고, 원본 `global.css` 325-345 의 기본 막대 규칙에 해당하는 공용 함수가 없었습니다. 각 화면이 `egui::ScrollArea` 를 그대로 써서 egui 기본 `ScrollStyle::floating()`(벤더 `style.rs` 585-588, 643-653)이 적용됐습니다.

## 원본 근거

- `src/shared/styles/global.css` 325-345: 막대 10×10, track·corner `--taide-scrollbar-track`, thumb `--taide-scrollbar-thumb`·`border-radius: 9999px`, hover `--taide-scrollbar-thumb-hover`.
- 사용처: QA `docs/quality-assurance/2026-12-15-native-lane-fix-desktop-12-scrollbar.md` 2.2절 표.

## 해결

`native/taide-native-ui/src/ui-scroll.rs` 에 `show_default` 를 두었습니다. egui solid 막대(`floating: false`, 폭 10, 여백 0, `foreground_color: false`, 흐림 0)를 테마 토큰으로 그리고, 막대 폭 애니메이션을 직전 넘침 기록으로 바로 맞추며, 넘침이 바뀐 pass 는 `request_discard` 로 같은 frame 에 다시 그립니다. 두 막대가 만나면 corner 를 `scrollbar.track` 으로 칠합니다. Welcome, 오류 경계 stack, Performance native snapshot, VSIX 후보 목록, 초안 보기에 적용했습니다.

## 검증

QA 문서 4·5절: 공용 함수 검사 3개(넘침 전후의 막대·내용 폭, hover·drag 색, 두 방향과 corner), 화면별 넘침 검사 5개(UI 4, 앱 실제 App 1)가 수정 전 실패 → 수정 뒤 통과.

## 남은 위험

- 원본에서 기본 막대가 나오는 곳 중 마크다운 코드 블록, 스프레드시트 시트 탭 줄, breadcrumbs, textarea 2곳은 아직 egui 기본 막대입니다(QA 7절).
- 투명하지 않은 `scrollbar.track` 을 쓰는 사용자 테마에서는 track 끝이 5px 둥글게 그려집니다(egui 가 track 과 thumb 에 같은 모서리를 씀, QA 6절).

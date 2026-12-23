# fix-desktop-39 tab-row-colors: 3차 병합 뒤 원본 비교에서 나온 화면 차이

메인이 `9fff3844` 의 창 없는 드라이버 캡처를 원본 캡처(`TAIDE-lanes/parity/shots/old`)와 비교해 찾았습니다. native 캡처는 `TAIDE-lanes/parity/lanes/final-parity/shots`(읽기 전용)에 있습니다.

### r39-tab-title-color. 선택하지 않은 탭과 미리보기 탭의 제목 색이 사라짐

- 심각도: 눈에 띔(모든 화면의 탭 줄). lane 30(`bcc99963`)에서 생긴 회귀.
- 증상: 선택하지 않은 탭의 제목이 흐린 색(`tabBar.tabInactiveForeground`, 기본 테마 `#7f849c`)이 아니라 앱 글자색(`#cdd6f4`)으로 보입니다. 1차 뒤 캡처(`parity/shots/native/57-tab-menu.png`)에서는 `#7f849c` 였습니다. 아이콘과 닫기 표시의 색은 이 항목과 관계없습니다.
- 원인: `native/taide-native-ui/src/shell.rs` 562행이 셸 전체의 `override_text_color` 를 앱 글자색으로 둡니다. `tab_face` 는 제목 색을 `ui.scope` 안에서 `override_text_color = Some(title_color)` 로 바꾸는데, `bcc99963` 이 만든 `tab_title(ui, ...)` 은 그 scope 앞(2446행)에서 galley 를 만들어 바깥 색이 굳습니다. 미리보기 탭(`preview_tab_foreground`)도 같은 경로입니다.
- 할 일: `tab_title` 이 색을 받아 글자에 직접 적습니다(바로 아래 `title_text` 와 같은 방식). 다른 호출 자리(끌 때 따라다니는 탭, 1103행 부근)도 원본의 색인지 봅니다. `bcc99963` 과 `f8b3cc56` 이 같은 방식으로 scope 앞에서 galley 를 만든 다른 자리가 있는지 UI crate 에서 찾아 같은 결함이면 함께 고칩니다.
- 검사: 기존 `tests/workbench.rs` 는 색 값을 갖고 있는데도 이 회귀를 잡지 못했습니다. 왜 못 잡았는지 QA 에 적고, 셸 전체를 그려 선택하지 않은 탭·선택한 탭·미리보기 탭·마우스를 올린 탭의 제목 색을 그려진 글자에서 확인하는 검사를 둡니다.

### r39-context-row. 우클릭한 행이 선택된 색으로 칠해지지 않음

- 심각도: 눈에 띔(우클릭할 때마다).
- 증상(메뉴가 열려 있을 때 그 행의 바탕): 탐색기는 원본 `#454758`, 처음 native `#45475a`, 1차 뒤와 지금 `#313244`(시나리오 `56-explorer-menu`). Git 변경 행은 원본 `#595b6e`, native 는 처음부터 `#313244`(`14-git-row-menu`).
- 원본: `src/features/explorer/file-tree.tsx` 276~295행은 우클릭한 행 하나를 선택하고, `file-tree-row.tsx` 62~63행이 선택한 행을 초점에 따라 `bg-explorer-item-selected` 또는 `bg-explorer-item-focused` 로 칠합니다. Git 은 `src/widgets/git-panel/git-panel.tsx` 의 `handleChangeListContextMenu` 부터 읽습니다.
- 할 일: native 에서 선택은 되는데 색만 안 보이는지, 선택 자체가 늦거나 안 되는지 먼저 가립니다(기록에는 우클릭 단독 선택이 구현돼 있다고 적혀 있음: git-23, `docs/quality-assurance/2026-10-02-m8-native-explorer-selection.md`). 메뉴가 열려 있는 동안과 닫은 뒤의 바탕색을 원본과 같게 합니다. 선택한 행 위에 마우스가 있을 때 hover 색이 선택 색을 덮는지도 봅니다. 캡처만으로 원본 규칙을 단정하지 말고 원본 코드와 맞춰 봅니다.
- 원본과 같은 동작으로 밝혀지면 고치지 않고 근거를 적어 refuted 로 둡니다.

### r39-tab-close-gap. 제목이 짧은 탭의 닫기 표시가 오른쪽으로 8px 밀림

- 심각도: 작음(제목이 짧은 탭만. 한국어 "설정" 탭).
- 증상: 폭 96px 인 "설정" 탭에서 닫기 표시의 가운데가 원본은 탭 왼쪽에서 67px, native 는 75px 입니다(`40-keybindings` 캡처의 탭 줄).
- 참고: 원본 `tab-item.tsx` 는 닫기 버튼에 `ml-auto` 를 주지만 캡처에서는 제목 바로 뒤에 있습니다. `IconButton` 이 만드는 바깥 요소 때문인지 `src/shared/ui/icon-button.tsx` 에서 확인합니다. native 는 `shell.rs` 2499행의 `trailing_left` 가 오른쪽 끝으로 밉니다. 탭 폭은 바꾸지 않습니다.

메인 결정: 우클릭 메뉴 항목에 아이콘이 없는 것은 사용자 결정(`docs/acknowledge/2026-12-15-native-menu-icons-removed.md`)이므로 고치지 않습니다.

# 편집기의 원본 기본 기능 3행 등록과 settings-78의 남은 표면

> 최종 갱신일: 2026-12-01 · 대응 커밋: `25923a99`(editor-defaults lane), `9b2e8473`

## 배경

`docs/handoff/native-completion/11-remaining-editor-preview.md` 3.16 E표가 "원본 Monaco 기본값으로 켜져 있는데 native에 없고 기능표에도 행이 없는" 기능 3개를 메인 확인 대상으로 남겨 두었습니다. status-strings lane은 settings-78에서 원본 표면이 있는데 native에 없는 차이 2개(Go to 결과 없음 말풍선, 외부 변경 관찰 실패의 인라인 오류)를 메인 결정으로 올렸습니다.

## 결정 (2026-12-01 메인 채택, 2026-11-30 사용자 지시에 따른 원본 기준 판단)

1. 기능표에 editor-94(선택 텍스트 끌어 옮기기), editor-95(커서 위치 안내 말풍선), editor-96(비정상 줄 끝 문자 확인)을 등록하고 구현합니다. 분모가 588에서 591이 됐습니다.
2. editor-95: Monaco `MessageController`를 UI crate의 위젯 하나(`editor_message::Messages`)로 구현해 읽기 전용 편집 시도와 Go to 결과 없음에 연결합니다. 문구는 원본이 지역화하지 않으므로 영어 그대로입니다.
3. settings-78: 외부 변경 관찰 실패를 편집기 자리의 인라인 오류로 표시하고 다음 관찰 성공 때 회복합니다.
4. editor-96은 not-applicable입니다. 원본에서 확인 대화상자가 뜨지 않고(`tauri-plugin-dialog`가 `window.confirm`을 권한 없는 명령으로 덮어써 거절됨), 그 결과 원본이 LS·PS를 묻지 않고 지우는 것은 통합 결함이라 재현하지 않습니다. native는 그 문자를 그대로 보존합니다. 분모는 590이 됐습니다.
5. Lucide `Music` 아이콘은 레지스트리에 그대로 둡니다(원본이 쓰는 아이콘).

## 이유

- 전환의 기준이 "원본 화면·상태·상호작용 재현"이므로 원본 기본 기능은 행으로 등록해 추적합니다.
- 파일 내용을 사용자 확인 없이 바꾸는 동작은 원본의 의도가 아니고 데이터에 영향을 주므로 재현 대상이 아닙니다(`docs/handoff/native-completion/04-rules-and-conventions.md`의 "원본 결함은 억지로 재현하지 않는다").

## 기각된 대안

- E표 기능을 행으로 등록하지 않고 범위 밖으로 두기: 원본과의 차이가 추적되지 않습니다.
- editor-96에서 원본의 무확인 제거를 재현: 위 이유로 기각.
- 관찰 실패 때 원본 삭제 초안 화면까지 만들기(메인 지시문에 있던 문구): 작업자가 원본 소스(`editor-pane.tsx` 365-371, `ipc-sync-provider.tsx` 44-46)로 그 분기 조건이 다름을 확인해 인라인 오류만 구현했습니다. 근거 `docs/quality-assurance/2026-12-01-native-lane-editor-defaults-observe-inline.md` 3.2절 1번.

## 남은 것

- editor-95: git diff 보기와 peek 미리보기 편집기 연결, aria alert. 기존 코드 동작 말풍선("No code actions available")을 새 위젯으로 통합할지는 아직 실행하지 않았고, 추천은 통합입니다(원본은 같은 `MessageController` 하나를 씀).
- editor-96의 원본 동작 실기 확인 1줄: 체크시트 Q-8·Q-9.

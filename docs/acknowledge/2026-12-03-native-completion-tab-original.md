# 완성 목록에 focus된 항목이 없을 때의 Tab은 원본과 같게 고침

> 최종 갱신일: 2026-12-03 · 메인 채택(2026-12-03 `/goal` 지시에 따른 자동 결정: 원본 기능 그대로)

## 배경

2026-12-01 followups-2 lane이 AI 인라인 수락 검사의 흔들림을 고치면서 원본과 다른 점 하나를 남겼습니다(`docs/quality-assurance/2026-12-01-native-lane-followups-2-ai-completion-race.md` 5절).

- 원본(Monaco): 완성 목록 위젯이 보이는데 focus된 항목이 없는 상태(수동 요청의 "Loading…"이 그려진 상태, 수동 요청의 "No suggestions" 상태)에서 Tab은 완성 수락도 AI 인라인 제안 수락도 아닌 편집기 기본 Tab으로 갑니다.
- native: 같은 상태에서 Tab이 AI 인라인 제안 수락으로 넘어갑니다.
- 위젯이 그려지기 전에는 두 쪽 모두 인라인 수락이라 같습니다.

이 차이를 고칠지는 `docs/HANDOFF.md` 6절 7번에 질문으로 남아 있었습니다.

## 결정

1. 원본과 같게 고칩니다. 전환의 기준이 원본 재현이고, 이 차이가 원본 결함이라는 근거가 없습니다.
2. 고치기 전에 원본의 키 우선순위를 Monaco 소스에서 확인해 상태별 표(위젯 상태, focus 항목 유무, 인라인 제안 유무별 Tab의 결과)를 만들고, 표의 다른 칸이 native와 다르면 함께 맞춥니다.
3. 작업은 followups-5 lane의 `completion-tab` 묶음입니다(`docs/utils/2026-12-03-native-lanes/followups-5.json`).

## 이유

- 사용자가 "Loading…"이나 "No suggestions"를 보는 동안 Tab을 누르면 원본에서는 들여쓰기가 되고 native에서는 AI 제안 전체가 들어갑니다. 같은 키가 다른 결과를 내는, 눈에 보이는 차이입니다.

## 기각된 대안

- 차이로 기록만 하기: 원본 재현 기준에 맞지 않고, 기록해 둘 이유(원본 결함, 기술 제약)가 없습니다.

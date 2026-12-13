# 2026-12-13 터미널 굵은기울임 칸의 face 선택 (메인 채택)

## 배경

터미널 글꼴 패밀리에 Regular·Bold·Italic face는 있고 BoldItalic face가 없을 때, 굵은기울임 칸을 어느 face로 그릴지의 문제입니다. followups-5 lane(2026-12-04)은 메인 지시로 "Bold face + 합성 기울임"을 골랐고, 2026-12-13 검토의 followups-gateb4-11이 원본과 다를 수 있다고 uncertain으로 올렸습니다.

## 결정

BoldItalic face가 없으면 Italic face를 씁니다(`fix-desktop` lane의 변경을 유지). 기능표 terminal-agent-79는 partial 그대로입니다.

## 이유

- 원본은 xterm이 CSS 글꼴 문자열로 글자를 그립니다(`TextureAtlas.ts` 500~503행). CSS Fonts 3 5.2절의 매칭은 굵기보다 기울임을 먼저 좁히므로, 브라우저는 Italic face를 고르고 굵기를 합성합니다.
- 전환의 기준은 원본 재현입니다(`docs/GUIDE.md` 1절). 2026-12-04의 지시는 원본 매칭 순서를 확인하지 않고 정한 것이었습니다.

## 기각된 대안

- Bold face + 합성 기울임(2026-12-04 지시): 원본의 face 선택과 반대입니다.

## 남은 것

- 합성 굵기는 구현되어 있지 않아, 이 경우의 칸은 기울임만 적용되고 굵게 그려지지 않습니다(terminal-agent-79의 남은 것).
- WebKit(macOS)이 실제로 같은 face를 고르는지는 저장소 안 소스로 확인할 수 없어 사용자 실기 항목으로 남깁니다(`docs/quality-assurance/2026-12-13-native-lane-fix-desktop-perf.md`의 실기 3번).

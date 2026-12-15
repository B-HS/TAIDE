# 토스트 닫기 버튼이 원본보다 1px 바깥에 있고 X를 각진 선으로 직접 그린다

- 날짜: 2026-12-15
- 분류: 화면 차이(원본 sonner 닫기 버튼)
- 수정 기록: `docs/quality-assurance/2026-12-15-native-lane-fix-desktop-10-visual.md` 2.2절(v10-toast-close)

## 증상

토스트 왼쪽 위 모서리의 둥근 닫기 버튼이 원본보다 왼쪽·위로 1px 나가 있고, 가운데 X는 끝이 각진 0.75px 선 두 개였습니다.

## 원본

- `src/widgets/app-toaster/app-toaster.tsx` 14-20: `<Toaster richColors closeButton />`(sonner).
- sonner CSS(`node_modules/sonner/dist/index.mjs` 404의 주입 CSS): `[data-close-button]{position:absolute;left:var(--toast-close-button-start);top:0;height:20px;width:20px;… border:1px solid …;transform:var(--toast-close-button-transform);border-radius:50%}`, LTR `--toast-close-button-start:0`, `--toast-close-button-transform:translate(-35%, -35%)`. 토스트는 `position:absolute`·`border:1px`·`box-sizing:border-box`라 닫기 버튼의 `left:0; top:0`은 토스트 padding box(테두리 안쪽) 기준이고, Tailwind preflight의 `box-sizing: border-box`로 버튼 20px에 테두리가 포함됩니다. 버튼 왼쪽 위 = 토스트 테두리 바깥 모서리 + 1 − 7 = −6.
- `CloseIcon`(`index.mjs` 87-107): `width 12`, `viewBox 0 0 24 24`, `strokeWidth 1.5`, `strokeLinecap round`, `strokeLinejoin round`, 선 `(18,6)-(6,18)`·`(6,6)-(18,18)`. 12px에서 선 0.75px, 아이콘 안 3~9(6×6) 대각선, 끝이 둥급니다.
- hover 색: 밝은 테마 `gray2`·`gray5`, 어두운 테마 `normal-bg-hover`·`normal-border-hover`(rich colors 규칙보다 우선). native는 이미 같은 값(`LIGHT_CLOSE_HOVER`, `DARK_CLOSE_HOVER`)과 200ms 전환을 씁니다.

## 원인

`native/taide-native-ui/src/toast.rs`가 버튼 위치를 토스트 테두리 바깥 모서리 기준 `CLOSE_SHIFT = 7`로 잡았고(padding box 기준 1px를 빠뜨림), 글리프를 `line_segment` 두 개(각진 끝)로 그렸습니다. 크기(6×6, 0.75px)는 원본과 같았습니다.

## 해결

- `CLOSE_SHIFT = CLOSE_SIZE * CLOSE_TRANSLATE - BORDER`(0.35 × 20 − 1 = 6).
- sonner `CloseIcon`을 그대로 옮긴 `native/taide-native-app/resources/toasts/close.svg`(흰 선, 기존 토스트 아이콘과 같은 MIT 출처 폴더)를 다른 토스트 아이콘처럼 resvg로 12px × 배율에 래스터해 버튼 가운데에 `foreground`로 칠합니다. 직접 그린 선은 지웠습니다.

## 재현

UI `toast::tests::native_toast_닫기는_원본_sonner처럼_padding_box에서_35퍼센트_밖의_20px_원과_가운데_12px_close_icon_raster이고_직접_그린_선이_없다`: 고치기 전 `close circle centers [[623.0 725.0]], expected [624.0 726.0]`, `close glyph rasters []`, `hand-drawn close lines [[[620.0 722.0], [626.0 728.0]], …]`로 실패, 고친 뒤 통과.

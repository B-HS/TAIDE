# 2026-12-22 Git 구역 머리와 "변경된 파일" 머리에 자간이 없음

## 증상

Git 패널의 구역 머리와 커밋 상세의 "변경된 파일" 머리 글자가 원본보다 좁게 붙어 있었습니다.

## 원인

원본은 두 곳 모두 `tracking-wide`(0.025em, 11px 글자에서 0.275px)입니다(`git-section-header.tsx` 98, `commit-detail-panel.tsx` 91). native는 자간을 받지 않는 `truncated`로 그렸습니다.

## 해결

자간을 넣는 `git_scm::heading`을 만들어 두 머리에 씁니다. 말줄임 규칙은 그대로입니다.

## 검사

UI `구역_머리는_…`, `커밋_상세의_파일_머리_글자는_…`. 둘 다 고치기 전에 자간 0으로 실패했습니다. QA `2026-12-22-native-lane-fix-desktop-20-git-panels.md`.

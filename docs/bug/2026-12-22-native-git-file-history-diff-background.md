# 2026-12-22 파일 이력의 커밋 diff 로딩·실패 화면에 편집기 배경이 없음

## 증상

파일 이력에서 커밋을 고른 뒤 diff를 읽는 동안이나 읽기에 실패했을 때, 본문이 편집기 배경색이 아니라 대화상자 배경색으로 보였습니다.

## 원인

`native/taide-native-app/src/domains/git.rs` `show_git_file_history`가 diff를 읽은 뒤에만 편집기 배경을 칠했습니다. 원본 `commit-file-diff.tsx`는 로딩과 실패 화면에도 `bg-editor-background`를 씁니다.

## 해결

커밋을 골랐으면 diff 결과와 관계없이 본문 전체를 편집기 배경으로 먼저 칠합니다.

## 검사

실제 App `실제_app_파일_이력에서_고른_커밋의_diff가_실패하면_…`이 로딩과 실패 프레임의 배경을 단언합니다. 고치기 전에 실패했습니다. QA `2026-12-22-native-lane-fix-desktop-20-git-panels.md`.

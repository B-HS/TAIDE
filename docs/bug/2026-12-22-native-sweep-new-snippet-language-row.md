# 2026-12-22 새 스니펫 파일 대화상자에 언어 이름이 없고 고르기 버튼이 폭 전체를 차지함

## 증상

새 스니펫 파일 대화상자를 열면 언어 고르기 버튼이 대화상자 안쪽 폭 전체(462px, 좁은 창 418px)로 그려졌고, 원본에 있는 이름 글(`snippetEditor.newFileLanguagePlaceholder`)이 보이지 않았습니다. 이름은 접근성 노드에만 있었습니다.

## 원인

원본 `new-snippet-file-dialog.tsx` 47-52는 설정 화면과 같은 `OptionPicker`를 씁니다. 이 컴포넌트는 `label flex items-center justify-between gap-3 text-xs` 안에 이름과 `w-32 shrink-0` 버튼을 함께 그립니다(`option-picker.tsx` 42-54). native의 `Picker::show`는 버튼만 그리고 이름과 폭은 호출하는 쪽이 정하는데, 설정 화면의 `option`만 그렇게 하고 새 스니펫 파일 대화상자는 바로 호출했습니다.

## 해결

`UI/snippet-editor.rs` `show_new_file`이 32px 줄 안에 설정 화면의 `left_label`과 128px 버튼을 12px 간격으로 둡니다. 버튼의 id는 새 줄 안에서 구해 Tab 순서와 처음 초점이 그대로 버튼에 갑니다.

## 검사

UI `--test snippet-editor` `스니펫_새_파일_대화상자는_원본_option_picker처럼_…`. 기록은 QA `2026-12-22-native-lane-fix-desktop-20-dialogs-previews.md` 4절에 있습니다.

# 2026-12-16 파일 적재 중 탭이 pane 왼쪽 위에 spinner 를 그림 (e17-loading-spinner)

## 증상

파일 탭을 처음 열어 내용을 적재하는 동안 native 는 편집기 pane 의 왼쪽 위(탭 줄 바로 아래)에 egui spinner 를 그렸습니다. 원본은 같은 상태에서 편집기 배경만 그립니다.

- 원본: `src/widgets/editor-pane/editor-pane.tsx` 363 `if (isPending) return <div className='bg-editor-background h-full w-full' />`
- native(수정 전): `native/taide-native-app/src/domains/editor.rs` 파일 탭 분기의 `self.area_stage().paint(ui, rect, |ui| { ui.spinner(); })`

실제 App 검사가 적재 중 frame 의 pane 안에서 spinner 경로(`Shape::Path`, 굵기 3, 점 8개, pane 왼쪽 위 약 (305, 80))를 잡았습니다.

## 원인

적재 중 분기가 원본의 빈 배경 대신 진행 표시를 그렸습니다. 위치도 가운데가 아니라 layout 시작점(왼쪽 위)이었습니다.

## spinner 의 repaint 요청이 필요했는지

필요하지 않습니다(코드 확인).

- 적재 요청: 같은 frame 의 `ui` 안에서 `show_editor_requests`(`application.rs` 2161)가 `load_files`를 받아 `HostCommand::Editor(Command::OpenDocument)`를 보냅니다(`domains/editor.rs` 5922-5932). 보내기에 실패하면 그 자리에서 `context.request_repaint()`를 부릅니다.
- 적재 완료: host worker 가 `Command::OpenDocument`를 처리해 `Reply::Opened`(또는 `Reply::MissingDraft`)를 돌려주고(`domains/editor.rs` 680-720), 응답을 보낸 뒤 매번 `repaint()`를 부릅니다(`host.rs` 260-271). 이 `repaint`는 `NativeApplication::new_with_overrides`가 만든 `context.request_repaint()`입니다(`application.rs` 254-256). 보조 창은 immediate viewport(`domains/shell.rs` `show_viewport_immediate`)라 메인 창 repaint 로 함께 그려집니다.

spinner 는 그리는 동안 매 frame repaint 를 요청해 적재 중 CPU 를 쓰기만 했습니다.

## 해결

적재 중 분기는 경계(`area_stage`)만 지나고 아무것도 그리지 않습니다(`self.area_stage().paint(ui, rect, |_| ())`). 편집기 배경은 shell 이 pane 에 이미 칠합니다. 경계를 남긴 이유는 실패한 경계의 fallback 과 개발 빌드 panic 주입 지점(`errorBoundary.editorArea`)이 전과 같게 동작하게 하려는 것입니다.

## 검사

실제 App `file_loading_layout_tests::실제_app_파일을_적재하는_동안의_탭은_원본_editor_pane처럼_편집기_배경만_두고_spinner를_그리지_않으며_적재가_끝나면_본문을_그린다`. 수정 전 실패(spinner `Path` 1개), 수정 뒤 통과. 같은 검사가 적재가 끝난 뒤 본문 글이 그려짐까지 확인합니다(headless 라 frame 은 검사가 돌리므로 repaint 깨움 자체는 위 코드 확인이 근거).

## 남긴 것

untitled 탭의 적재 중 spinner 와 실패 글(`domains/editor.rs` untitled 분기)은 원본에 대응 화면이 없어(`untitled-pane.tsx`는 항상 편집기) 바꾸지 않았습니다.

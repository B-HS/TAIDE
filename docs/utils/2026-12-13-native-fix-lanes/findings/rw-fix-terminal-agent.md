# rw-fix-terminal / agent: 원격 에이전트와 IDE 흐름

> 2026-12-13 검토(`docs/quality-assurance/2026-12-13-native-cheap-model-range-review.json`)에서 이 묶음에 배정한 finding 3건의 전문입니다. `bun docs/utils/2026-12-13-native-fix-lane-plan.ts`가 만든 파일이므로 직접 고치지 않습니다.
> 줄 번호는 검토 시점(3b5fdeef) 기준입니다.
## terminal-agent-12 (confirmed, medium, spec-deviation)

- 위치: `native/taide-remote-web/src/remote-domains/terminal_agent.rs:489`
- 제목: IDE save/diff/close-tab 처리가 원본과 다름: save는 사용자 클릭을 기다리고, ideAutoOpenDiff를 무시하며, close-tab 요청이 와도 대기 diff를 지우지 않음

### 근거

489-499는 save 요청을 save_requests에 쌓고 탭만 열며, 실제 응답은 browser-editor.rs:2997-3035의 배너 버튼 클릭 뒤에 보냅니다. 원본 src/app/providers/ide-sync-provider.tsx:70-89는 사용자 조작 없이 자동으로 처리합니다(dirty가 아니면 즉시 saved:true, dirty면 저장 후 resolve). 원본 53-57은 `ideAutoOpenDiff`가 false면 즉시 rejected로 응답하지만, 원격 478-486은 설정을 보지 않습니다. 원본 131-133은 `ide:close-tab-requested`에서 `removePendingClaudeDiff(payload.requestId)`를 하지만, 원격 500-502는 ide_events 링버퍼에만 넣고 diff_requests에서 지우지 않습니다. disconnected에서도 diff_requests/save_requests를 비우지 않습니다. 데스크톱 native 앱(provider-events.rs:81-90, domains/shell.rs:500)도 같은 요청을 처리하므로 원격 배너는 이미 끝난 요청을 가리킬 수 있습니다.

### 실패 시나리오

에이전트가 saveDocument를 요청 → 원격 사용자가 해당 파일 탭의 배너를 누르기 전까지 원본에서는 즉시 끝나던 요청이 대기합니다. 에이전트가 diff를 닫으면(close-tab-requested) 원격 파일 탭의 수락/거절 배너가 계속 남고, 누르면 이미 끝난 requestId로 ide_resolve_diff가 나갑니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

save 요청은 원본처럼 자동 처리합니다(열린 문서가 dirty면 file_save 후 resolve, 아니면 saved:true). diff는 ideAutoOpenDiff를 확인합니다. close-tab-requested의 requestId로 diff_requests를 지우고, 재연결 때 대기 요청을 비웁니다. 남기는 차이는 QA 5절에 기록합니다.

### 확인 명령 제안

event("ide:close-tab-requested", {tabName, requestId:"diff-1"}) 뒤 diff_request_for(path)가 None인지 단언하는 검사 추가 후 remote_terminal_agent 검사 실행

### 반증 검증 사유

terminal_agent.rs:489-499는 save 요청을 save_requests에 쌓기만 하고, browser-editor.rs:2997-3035는 사용자가 배너 버튼을 눌러야 응답을 보냅니다. 원본 ide-sync-provider.tsx:86-89는 dirty가 아니면 즉시 saved:true로 resolve하고, dirty면 자동 저장합니다. 원본 54-57은 ideAutoOpenDiff가 꺼져 있으면 rejected로 응답하지만 원격 478-486은 설정을 보지 않고 항상 diff 탭을 엽니다. 원본 131-133은 close-tab-requested에서 pending diff를 지우지만 원격 500-502는 ide_events 링버퍼에만 넣고 diff_requests는 그대로 둡니다. disconnected도 두 목록을 비우지 않아 이미 끝난 requestId의 배너가 남을 수 있습니다. 원격 클라이언트는 원본에 없던 두 번째 수신자이므로 완전한 동등성은 설계 판단이 필요하지만, close-tab과 재연결 정리는 명확한 누락입니다.

## terminal-agent-13 (confirmed, low, overclaim)

- 위치: `docs/quality-assurance/2026-10-09-native-function-matrix.md:823`
- 제목: G2 기능표·QA가 Ctrl+문자·Escape·Tab 입력과 spawn을 동작한다고 적었지만 실제 코드에서는 동작하지 않음

### 근거

기능표 823행은 '포커스 시 `encode_event`로 문자·특수키·Ctrl+문자를 보냅니다'라고 적었습니다. G2 QA 14행은 '완료: spawn·attach·write·resize·kill·detach', 50행은 '`Enter`·`Backspace`·`Tab`·`Escape`·방향키 … Ctrl·Alt+문자'라고 적었습니다. 실제로는 terminal-agent-1(spawn 뒤 출력 없음), terminal-agent-2(Ctrl 조합 버림), terminal-agent-3(Escape 미전송, Tab/방향키 포커스 이탈)입니다. 입력 검사는 1017행의 `egui::Event::Text("a")` 하나뿐이고, 브라우저 실기(QA 6절 1번 'Ctrl+C·Tab·방향키가 동작한다')는 실행하지 않았습니다.

### 실패 시나리오

기능표만 보면 원격 터미널 입력과 새 터미널이 쓸 수 있는 상태(partial의 남은 항목은 링크·선택·마우스뿐)로 읽힙니다. 실제로는 새 탭에 출력이 없고 Ctrl+C·Escape도 쓸 수 없습니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

기능표 823행과 G2 QA 1·3.3절을 실제 동작으로 고치고, 위 결함을 남은 항목으로 옮깁니다.

### 확인 명령 제안

위 결함별 검사를 추가해 실패를 확인한 뒤 판정을 다시 적습니다.

### 반증 검증 사유

기능표 823행은 포커스 시 encode_event로 문자·특수키·Ctrl+문자를 보낸다고 적었지만, finding 2와 3 때문에 Ctrl 조합과 Escape는 동작하지 않습니다. finding 1 때문에 새 터미널은 출력도 없습니다. 이 행의 상태는 partial이고 남은 것에 '브라우저 실기(스폰·입력·resize·재연결·닫기)'가 명시되어 있으며, G2 QA 6절도 실기 항목으로 남겼습니다. 완료라고 단정하지는 않았으므로 문서의 거짓은 부분적입니다. 다만 G2 QA 14행의 '완료'와 50행의 입력 목록은 실제 동작과 다릅니다. 근거가 되는 코드 결함은 finding 1~3에서 확인했고, 문서 오표기 자체는 severity를 low로 조정합니다.

## terminal-agent-14 (confirmed, low, unwired)

- 위치: `native/taide-remote-web/src/remote-domains/terminal_agent.rs:76`
- 제목: hooks·ide_status·ide_events·terminal_events는 저장만 하고 아무도 읽지 않음(agent_list마다 보내는 agent_hooks_status 호출도 결과가 버려짐)

### 근거

State 필드 76-79의 `hooks`, `ide_status`, `ide_events`, `terminal_events`는 433-435·449·456·475·487·498·501·507행에서 쓰기만 합니다. remote-web의 terminal_agent.rs 밖에서 `ide_status()`, `ide_events()`, `terminal_events()` 사용과 `hooks`를 읽는 accessor는 0건입니다(rg 결과). 그런데도 430-435는 agent_list 응답마다 에이전트 수만큼 agent_hooks_status를 보냅니다. G3 QA 14행과 기능표 824행은 'agent_hooks_status 연결·저장', 'ide:*·terminal:* 이벤트 반영'을 완료로 적었습니다.

### 실패 시나리오

IDE 연결 상태가 바뀌거나 terminal:cwd-changed·exited가 와도 원격 화면에는 아무 변화가 없습니다. 그러면서 연결할 때마다 쓰지 않는 hook 상태 조회가 나갑니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

쓰지 않는 상태와 조회를 지우거나, 상태바·터미널 화면에 연결합니다. QA의 '반영' 표현도 실제 소비처 기준으로 고칩니다.

### 확인 명령 제안

rg -n "ide_status\(\)|terminal_events\(\)|ide_events\(\)" native/taide-remote-web/src 로 소비처 0건 확인

### 반증 검증 사유

ide_status(), ide_events(), terminal_events() accessor는 terminal_agent.rs:522-532에 정의만 있고 remote-web 어디에서도 호출하지 않습니다. hooks는 읽는 accessor조차 없고 449행 insert만 있습니다. agent_list 응답마다 에이전트 수만큼 hooks_status를 보내는 코드는 430-435에서 확인했고, 그 결과는 어디에서도 소비되지 않습니다. 기능 오동작은 아니고 불필요한 요청과 미연결 상태 저장입니다. 문서가 반영 완료로 표기했는지는 G3 QA를 열어 보지 않았습니다.

# rw-fix-preview-entry / preview: 원격 미리보기

> 2026-12-13 검토(`docs/quality-assurance/2026-12-13-native-cheap-model-range-review.json`)에서 이 묶음에 배정한 finding 9건의 전문입니다. `bun docs/utils/2026-12-13-native-fix-lane-plan.ts`가 만든 파일이므로 직접 고치지 않습니다.
> 줄 번호는 검토 시점(3b5fdeef) 기준입니다.
## preview-1 (uncertain, medium, overclaim)

- 위치: `native/taide-remote-web/src/remote-domains/preview.rs:1098`
- 제목: PDF iframe은 sandbox가 없다고 적었지만 서버 응답 CSP가 문서를 sandbox로 만들어 Chromium 내장 뷰어가 막힐 가능성이 큼

### 근거

preview.rs:1098-1100 `PreviewKind::Pdf => { node.set_attribute("src", &file_url(path)); ... }` 로 `/__taide/file?path=` 를 그대로 띄움. 이 route는 remote-http.rs:60 `file_range` → remote-serving.rs:159-173 에서 모든 응답에 `.header(header::CONTENT_SECURITY_POLICY, HeaderValue::from_static(RANGE_RESPONSE_CSP))` 를 붙이고(Range 응답 145-148도 같음), crates/taide-infra/src/range_file.rs:24 `RANGE_RESPONSE_CSP = "default-src 'none'; script-src 'none'; style-src 'none'; sandbox"` 임. 그런데 QA i4 68행은 "PDF iframe은 sandbox가 없습니다", 29행은 "브라우저 내장 PDF 뷰어가 동작할 수 있도록 최소 속성만 둔 것"이라고 적고, 5절 2번은 이 헤더를 '확인할 항목'으로만 남김. 코드상으로는 이미 확정된 사실임

### 실패 시나리오

Chrome/Edge에서 원격 클라이언트로 a.pdf 탭을 엶 → iframe이 받은 PDF 문서는 CSP `sandbox`(토큰 없음 = 모든 제한)와 `default-src 'none'`(곧 object-src 'none') 아래에 놓임 → Chromium 내장 PDF 뷰어는 sandbox 문서·object-src 차단에서 렌더하지 않고 차단 페이지나 빈 화면을 보임 → egui 쪽에는 로딩·오류 문구가 없어서(I4 debt) 사용자는 빈 영역만 봄. D8 (가)안이 주 브라우저에서 처음부터 동작하지 않을 수 있는데 문서는 원인을 '미확인'으로 둠

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

PDF 응답(application/pdf)에만 다른 CSP를 쓰는 별도 route를 두거나, D8 (나)/(다)로 결정을 다시 받음. QA i4의 'sandbox 없음' 서술을 실제 헤더 기준으로 고침

### 확인 명령 제안

curl -sI 'http://<host>/__taide/file?path=<pdf절대경로>' 로 헤더를 확인하고, Chrome·Edge·Firefox·Safari에서 PDF 탭이 렌더되는지 실기로 봄. 콘솔에 sandbox·object-src 위반이 찍히는지도 봄

### 반증 검증 사유

헤더 사실은 확인됨. remote-serving.rs:135-173 에서 Range 응답과 전체 응답 모두 RANGE_RESPONSE_CSP(crates/taide-infra/src/range_file.rs:24, 'default-src none; ...; sandbox')를 붙이고, preview.rs:1098 의 PDF iframe 은 이 route 를 그대로 씁니다. 다만 Chromium 내장 PDF 뷰어가 CSP sandbox 문서에서 실제로 막히는지는 브라우저 실기로만 알 수 있습니다. 문서도 이를 숨기지 않았습니다. 사양 D8(spec:423)과 QA i4:14 가 '/__taide/file 응답의 sandbox CSP에서 동작하는지 미확인'이라 적었고, 5절 실기 항목 2번이 이 헤더 확인을 요구합니다. QA i4:68·78 의 'sandbox 없음'은 iframe 속성 기준이라 응답 CSP 와 혼동될 소지는 있습니다. 확인 명령은 curl -sI 로 헤더를 보고 Chrome/Edge 에서 a.pdf 탭 렌더와 콘솔의 sandbox 위반 여부를 보는 것입니다. 이미 미확인으로 기록돼 있어 high 는 과하고 medium 으로 낮춥니다.

## preview-2 (confirmed, medium, overclaim)

- 위치: `native/taide-remote-web/src/remote-preview-tests.rs:327`
- 제목: I3 QA가 말한 'CSV 바이트가 Cell 그리드로 디코드되는지' 확인하는 host 검사가 없고, 시트·발표 성공 경로는 검사가 전혀 없음

### 근거

QA i3 39행: "host 검사는 CSV 바이트가 `Cell` 그리드로 디코드되는지, xlsx/xls/csv 분류와 raw 요청 경로를 확인합니다." 그런데 remote-preview-tests.rs 에서 Spreadsheet가 나오는 곳은 분류 표 50-53행뿐임. `begin("*.csv")`·`response`·`state.sheet(...)` 를 부르는 검사는 없음(grep 결과 `State::sheet`(preview.rs:706-711)는 저장소 어디에서도 호출되지 않음). 검사 수도 I1 7 + I2 9 + I4 1 + I3 1 = 18개로 맞아서, I3A(스프레드시트)가 검사를 하나도 더하지 않았음을 보여 줌. 발표 검사 `발표_미리보기는_raw요청을_디코드한다`(327-343)는 `vec![0]` 만 넣고 `Failure::Decode` 만 단언하므로 `Entry::Presentation` 성공 경로를 검증하지 않음

### 실패 시나리오

preview.rs:568-575 의 Spreadsheet 분기(디코드 결과를 Entry::Sheet로 넣는 곳)를 실수로 Failed로 바꾸거나 kind 조건을 지워 Image DecodeJob으로 흘려도 remote host 검사 75개가 모두 통과함. 문서와 기능표의 '검증' 칸만 보면 시트 디코드가 검사된 것으로 읽힘

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

위 두 검사를 추가하고 QA i3의 검사 서술을 실제와 맞춤

### 확인 명령 제안

cargo test --manifest-path native/taide-remote-web/Cargo.toml --features inspection --locked --offline -- 미리보기 로 목록을 보고 spreadsheet 검사가 없는지 확인함. 그다음 `begin("a.csv")` → `sent` → `response(Binary(b"a,b\n1,2"))` → `state.sheet("a.csv").unwrap().sheets[0].rows` 를 단언하는 검사와, 최소 pptx zip의 성공 디코드 검사를 추가함

### 반증 검증 사유

remote-preview-tests.rs 전체(18~359행)에서 Spreadsheet 는 분류표 50-53행에만 나오고, begin("*.csv")→response→sheet() 를 부르는 검사가 없습니다. State::sheet(preview.rs:706)도 remote-web/src 어디서도 호출되지 않습니다. 발표 검사(328-343)는 vec![0] 로 Failure::Decode 만 단언해 성공 경로(Entry::Presentation)를 보지 않습니다. 그런데 QA i3:39 는 'host 검사는 CSV 바이트가 Cell 그리드로 디코드되는지 확인'이라고 적어 서술과 실제가 다릅니다. preview.rs:568-575 의 시트 성공 분기가 깨져도 host 검사가 통과합니다.

## preview-3 (confirmed, medium, spec-deviation)

- 위치: `native/taide-remote-web/src/remote-domains/preview.rs:533`
- 제목: 시트·발표 항목이 저장·탭 재열기 뒤에도 갱신되지 않고 예산 없이 쌓이는데 I3 문서와 기능표 row 3에 기록이 없음

### 근거

preview.rs:527-535 는 `Entry::Failed` 일 때만 항목을 지우고 `if self.entries.contains_key(path) { return None; }` 로 끝남. disconnected(611-615)도 Loading만 지움. browser-editor.rs:2936-2938 `preview_reopen_with` 는 editor 집합만 바꿈. 원본은 FILE.RAW를 파일 변경 때 무효화하고(src/app/providers/ipc-sync-provider.tsx 574행 근처), 마지막 탭이 닫히면 지움(src/entities/layout/tab-path-change.ts:165 `removeQueries({ queryKey: QUERY_KEY.FILE.RAW(path) })`). 텍스처(I1 6절)와 HTML(I2 6절)은 이 부채가 적혀 있지만, QA i3 6절과 기능표 838행의 '남은 것'에는 시트·발표 캐시 무효화가 없음. 또 Entry::Sheet/Presentation/Document는 retained_bytes(675-683) 예산에도 들어가지 않아 하나에 최대 MAX_DECODED_BYTES(64 MiB)까지 무기한 남음

### 실패 시나리오

data.csv 미리보기를 엶 → 탭 메뉴 Reopen with로 편집기 전환 → 셀을 고치고 저장 → 다시 Reopen with로 미리보기 전환 → begin이 기존 Entry::Sheet를 보고 None을 돌려 이전 그리드가 그대로 보임. 탭을 닫았다 다시 열어도 같고, 페이지를 새로 고쳐야만 갱신됨. 에이전트가 pptx·csv를 다시 만들어도 원격 미리보기는 옛 내용을 보임

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

파일 변경 이벤트(self.files.event 경로)와 탭 닫기에서 preview entries를 지우는 무효화를 넣고, 넣기 전까지는 QA i3·기능표 row 3에 부채로 적음

### 확인 명령 제안

host 검사로 begin("a.csv")→response(v1)→force_editor(true)→force_editor(false)→begin("a.csv") 이 None인지 확인함. 브라우저 실기로 저장 뒤 미리보기 내용도 확인함

### 반증 검증 사유

preview.rs:527-535 begin_pass 는 Entry::Failed 만 지우고 entries.contains_key 면 None 을 돌려줍니다. disconnected(611-615)는 Loading 만 지웁니다. remote-web/src 에서 preview entries 를 지우는 곳은 531행, 1148행(DOM 쪽), 1186행뿐이며 파일 변경이나 탭 닫기 무효화 경로가 없습니다. 그래서 한 번 디코드된 Entry::Sheet/Presentation 은 저장 뒤 Reopen with 로도 갱신되지 않습니다. retained_bytes(675-683)도 Ready 만 합산해 시트·발표는 예산 밖입니다. 이미지·HTML 의 같은 부채는 QA i1:76 과 i2:88 에 적혀 있지만 QA i3(grep 결과 무효·캐시 언급은 26행의 데스크톱 캐시 문장뿐)에는 없습니다. 동작은 형제 lane 과 같은 패턴이라 새 종류의 결함은 아니고 문서 누락이 핵심입니다.

## preview-4 (confirmed, low, overclaim)

- 위치: `docs/quality-assurance/2026-12-04-native-lane-rw-preview-i3.md:56`
- 제목: 파서를 UI crate로 옮긴 뒤 파서 검사(앱 tests/preview-spreadsheet-*.rs 등)는 실행하지 않았음

### 근거

QA i3 56행의 앱 검사는 `cargo test ... --lib ... -- preview` → 50 통과뿐임. 옮긴 파서를 직접 검사하는 파일은 native/taide-native-app/tests/preview-spreadsheet{,-biff,-csv,-xls,-xlml,-html,-host}.rs, preview-presentation{,-host}.rs 인 통합 검사라서 `--lib` 에서는 돌지 않음. UI crate lib(389개)에는 파서 검사가 없음. 사양 6.3절 1번(385행)은 "옮기기 전후 같은 이름·같은 수의 검사가 통과해야 합니다"를 요구함. 다만 git diff -C 로 보면 biff·csv·html·xlml은 바뀐 줄이 0이고 xls·spreadsheet·presentation은 가시성과 read 제거만 바뀌어서 실제 동작 변화 위험은 낮음

### 실패 시나리오

재수출 경로(`taide_native_app::preview_spreadsheet_xls::workbook_stream` 등)나 가시성 변경으로 통합 검사가 깨져도 I3 검증 기록으로는 드러나지 않음. 기능표 row 3의 '앱 미리보기 필터 50'이 파서 회귀 검사처럼 읽힘

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

통합 검사를 실행해 결과를 QA i3에 기록하거나, 사양대로 검사를 UI crate로 옮김

### 확인 명령 제안

cargo test --manifest-path native/taide-native-app/Cargo.toml --locked --offline --test preview-spreadsheet --test preview-spreadsheet-biff --test preview-spreadsheet-csv --test preview-spreadsheet-xls --test preview-spreadsheet-xlml --test preview-spreadsheet-html --test preview-presentation

### 반증 검증 사유

QA i3:56 의 앱 검사는 --lib -- preview 50개뿐입니다. 파서를 직접 검사하는 native/taide-native-app/tests/preview-spreadsheet{,-biff,-csv,-xls,-xlml,-html,-host}.rs 와 preview-presentation{,-host}.rs 는 통합 검사라 --lib 에 포함되지 않습니다(find 로 파일 존재 확인). UI lib 389개 검사에도 파서 검사는 없다고 기록돼 있습니다. 3.1절(22-26행)은 파서를 UI crate 로 옮기고 앱에서 재수출하게 바꿨는데 통합 검사 실행 기록이 없어, 사양 6.3절 1번의 '옮기기 전후 같은 검사 통과' 요구는 입증되지 않았습니다. 코드 동작이 틀렸다는 증거는 없고 검증 기록의 공백입니다.

## preview-5 (confirmed, low, spec-deviation)

- 위치: `native/taide-remote-web/src/remote-domains/preview.rs:430`
- 제목: 기존 base가 없을 때 base href를 원본 `new URL('.', sourceUrl)`(디렉터리)가 아니라 파일 URL로 둠

### 근거

preview.rs:428-431 `None => source_url.into()`. 원본 src/shared/lib/html-preview-document.ts:6 은 `base.href = new URL(existingBase ?? '.', sourceUrl).href`. 검사 remote-preview-tests.rs:306-313 이 `<base href="https://example.test/__taide/file/dir/page.html">` 를 기대값으로 굳힘. QA i2 2절은 원본이 `.`을 쓴다고 적으면서 7절에서는 "원본과 같습니다"라고 적음

### 실패 시나리오

base 없는 dir/page.html에 `<a href="#install">` 또는 `href="?x"`/`href=""` 가 있음 → 원본은 `.../dir/#install` 로 해석하지만 native는 `.../dir/page.html#install` 로 해석함 → 클릭하면 iframe이 `/__taide/file//…/page.html` 원본 응답(CSP `default-src 'none'; style-src 'none'; sandbox`)으로 이동해 CSS·이미지 없는 페이지가 됨. 상대 경로 자원 해석은 같음

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

None 분기를 `resolve_url(".", source_url)` 로 바꾸고 검사 기대값을 고침. 또는 차이를 QA i2 7절에 적음

### 확인 명령 제안

host 검사로 `html_preview_document("<a href='#x'></a>", "https://h/__taide/file/dir/p.html")` 의 base가 `https://h/__taide/file/dir/` 인지 단언함

### 반증 검증 사유

원본 src/shared/lib/html-preview-document.ts:6 은 new URL(existingBase ?? '.', sourceUrl) 이라 base 가 없으면 디렉터리가 됩니다. preview.rs:428-431 은 None 일 때 source_url(파일 URL)을 그대로 쓰고, 검사 remote-preview-tests.rs:306-313 이 이 값을 기대값으로 굳혔습니다. 상대 자원 해석은 같지만 href="#x", "?x", "" 는 원본과 다른 URL 로 풀립니다. QA i2:17 은 원본이 '.'을 쓴다고 적고 i2:31 은 '없으면 source_url을 base로 쓴다'고 적었지만 이를 차이로 표시하지 않았고 i2:98 은 '원본과 같습니다'라고 적어 서술이 어긋납니다. 영향은 앵커 링크 클릭 같은 가장자리 동작에 한정돼 low 입니다.

## preview-6 (confirmed, low, correctness)

- 위치: `native/taide-remote-web/src/remote-domains/preview.rs:655`
- 제목: 같은 경로의 디코드가 두 번 겹치면 예산을 두 번 세고, 준비된 텍스처를 'cache is full' 실패로 덮어씀

### 근거

preview.rs:584-587 Image 응답은 항목 상태를 보지 않고 항상 DecodeJob을 만듦. 611-615 disconnected는 Loading만 지우고 이미 시작된 브라우저 디코드는 취소하지 않음. Reply에는 path만 있고 세대 token이 없음(109-112). accept_decoded 655-665 `self.retained_bytes().checked_add(bytes)` 는 같은 path의 기존 Entry::Ready까지 합산한 뒤 671-672에서 insert로 덮어씀

### 실패 시나리오

큰 이미지 a.png 디코드 중에 연결이 끊김 → Loading 삭제 → 재연결 뒤 탭이 보이면 begin이 두 번째 file_read_raw를 보냄 → 첫 디코드가 끝나 Ready(48 MiB) → 두 번째 결과가 도착해 retained(다른 텍스처 40 MiB + a.png 48 MiB) + 48 MiB > 128 MiB → a.png 항목이 Failed("preview texture cache is full")로 바뀌어 보이던 이미지가 파일 이름만 남음

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

retained_bytes 계산에서 같은 path의 기존 항목을 빼거나, Pending/Reply에 세대 번호를 두고 Loading이 아닌 항목에 온 늦은 결과를 버림

### 확인 명령 제안

host 검사로 accept_decoded("a.png", 큰 Decoded)를 두 번 부르고 두 번째 뒤에도 texture("a.png")가 Some인지 확인함(max_texture_side를 키운 Context 필요)

### 반증 검증 사유

preview.rs:584-587 은 Image 응답에서 항목 상태를 보지 않고 DecodeJob 을 만들고, Reply 에는 path 만 있어 세대 구분이 없습니다(109-112). disconnected(611-615)는 Loading 항목만 지울 뿐 이미 시작된 브라우저 디코드와 replies 큐는 건드리지 않습니다. 재연결 뒤 begin 이 두 번째 요청을 보내면 같은 path 로 reply 가 두 번 옵니다. 두 번째 accept_decoded(655-665)의 retained_bytes() 는 같은 path 의 기존 Ready 까지 합산하므로, 큰 이미지에서는 MAX_TEXTURE_BYTES(128 MiB) 초과로 Failed('preview texture cache is full')가 덮어씁니다. 시나리오가 성립하려면 연결 끊김과 디코드 중복, 큰 이미지가 겹쳐야 해서 드뭅니다. 데이터 손상 없이 표시만 잃으므로 low 입니다.

## preview-7 (confirmed, low, security)

- 위치: `native/taide-native-ui/src/preview_spreadsheet_html.rs:239`
- 제목: HTML 표 병합 탐색이 행 수의 세제곱 시간이라 작은 .csv/.xls 파일 하나로 원격 브라우저 메인 스레드가 수 분 멈춤

### 근거

preview_spreadsheet_html.rs:239-252 `while changed { for merge in &merges { if merge.first_column == column && ... { column = merge.last_column + 1; changed = true; break; } } }`. 셀마다 merges 전체를 처음부터 다시 훑음. merges는 MAX_MERGES(수백만)까지 허용함. '<'로 시작하는 .csv/.xls는 preview_spreadsheet.rs:46-48 → xlml.rs:470-472 를 거쳐 이 파서로 감. remote에서는 preview.rs:568-575 `State::response` 가 동기로 decode를 부르므로 wasm 메인 스레드에서 실행됨. 앱에서 옮긴 코드이고 원본 SheetJS의 merges 재탐색(midx=-1)과 같은 알고리즘이라 원본과는 동등함

### 실패 시나리오

`<table>` + `<tr><td rowspan=100000>x</td>` 를 16,000행 반복한 약 420KB evil.csv를 원격 탐색기에서 클릭(csv는 기본이 미리보기) → 행 k마다 k개 병합 사슬을 O(k²)로 훑어 스캔 2회 합계 약 1.4e12번 반복 → 브라우저 탭이 수십 분 응답하지 않음. 4,000행(약 100KB)으로도 수십 초 멈춤

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

행마다 시작 열별 병합을 HashMap<u32, u32>(first_column→last_column)로 두어 사슬을 O(길이)로 따라가게 하거나 병합 수 상한을 열 수 기준으로 낮춤. remote에서는 디코드를 Worker로 옮기는 것도 검토함

### 확인 명령 제안

cargo test 로 UI crate에 위 입력을 decode_in_timezone에 넣는 시간 측정 검사를 두고(제한 시간 안 완료 여부) 실행함

### 반증 검증 사유

preview_spreadsheet_html.rs:239-252 에서 셀마다 merges 전체를 처음부터 다시 훑는 while 루프를 직접 확인했습니다. 행 k 의 rowspan 셀이 열 0 에서 시작해 이전 행의 병합 k개를 사슬로 지나가므로 행당 O(k²), 전체 O(n³)입니다. 열 상한은 MAX_EXCEL_COLUMNS 16384(MAX 상수 preview_spreadsheet.rs:17)라 16,000행이면 상한 안입니다. decode 는 scan 을 두 번 호출합니다(316, 351행). 진입도 가능합니다. 비 xml 입력이 아니라 '<table' 로 시작하는 파일이 preview_spreadsheet.rs:46 의 is_xml 과 xlml.rs:470 의 is_html 을 거쳐 html::decode 로 갑니다. remote 에서는 State::response 가 동기로 decode 를 부르므로 wasm 메인 스레드가 멈춥니다. 시간 추정(수십 초~수십 분)은 실측하지 않았습니다. 이 앱은 사용자 자신의 프로젝트 파일을 여는 도구이고 원본 알고리즘과 동등하다고 검토자도 인정해 low 입니다.

## preview-8 (confirmed, low, weak-test)

- 위치: `native/taide-remote-web/src/remote-preview-tests.rs:137`
- 제목: '픽셀 예산' 검사가 실제로는 렌더러 변 길이 한계만 검사하고 64 MiB·128 MiB 예산 분기는 검사하지 않음

### 근거

remote-preview-tests.rs:149-157 `size: [100_000, 100_000]` 는 preview.rs:484 `size.iter().any(|side| *side > max_side)` 에서 걸림. 검사에 쓰는 `Context::default()` 의 max_texture_side는 2048이라 2048×2048×4 = 16 MiB < MAX_RGBA_BYTES(64 MiB)이고, 그래서 487-491의 픽셀 예산 분기는 검사 환경에서 도달할 수 없음. 655-665의 MAX_TEXTURE_BYTES 'cache is full' 분기를 부르는 검사도 없음

### 실패 시나리오

MAX_RGBA_BYTES 비교를 `<=`에서 잘못 바꾸거나 retained_bytes 합산을 지워도 `미리보기_픽셀_예산과_렌더러_한계를_거절한다` 는 통과함

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

위 두 경계 검사를 추가함

### 확인 명령 제안

RawInput.max_texture_side를 크게 준 Context로 한 pass를 돌린 뒤, 8192×2049 같은 64 MiB 초과 크기와 2048² 텍스처 9개 누적(128 MiB 초과)을 각각 단언하는 검사를 추가하고 cargo test로 실행함

### 반증 검증 사유

remote-preview-tests.rs:149-157 의 [100_000,100_000] 은 preview.rs:484 의 max_side 비교에서 먼저 걸립니다. 같은 검사의 [0,2] 는 empty 분기를 탑니다. Context::default() 의 max_texture_side 는 egui 기본값 2048 로 알고 있고(cargo registry 에 소스가 없어 직접 읽지는 못했습니다), 그렇다면 최대 2048x2048x4=16 MiB 라 MAX_RGBA_BYTES(64 MiB, preview.rs:18) 분기(487-491)와 MAX_TEXTURE_BYTES 'cache is full' 분기(655-665)는 어떤 검사도 부르지 않습니다. 그래서 검사 이름의 '픽셀 예산'은 실제로 검증되지 않습니다. 확인 명령은 cargo test --manifest-path native/taide-remote-web/Cargo.toml --features inspection --locked --offline -- 미리보기_픽셀 이고, max_texture_side 를 키운 Context 로 경계 검사를 추가해야 합니다.

## test-quality-11 (confirmed, low, weak-test)

- 위치: `native/taide-remote-web/src/remote-preview-tests.rs:90`
- 제목: 미리보기 디코드 검사가 직접 만든 Decoded 를 단언하거나 실패 경로만 보고 성공 경로를 지나지 않음

### 근거

remote-preview-tests.rs:90-107 미리보기_응답은_디코드_뒤_텍스처로_저장된다 는 디코드 job 을 drop 하고 손으로 만든 Reply{ result: Ok(decoded([2,3])) } 를 sink 에 넣은 뒤 texture 가 있음을 확인합니다. 실제 디코드는 지나지 않습니다. 328-343 발표_미리보기는_raw요청을_디코드한다 는 vec![0] 을 주고 Failure::Decode 와 presentation 이 None 임을 확인하므로 PPTX 디코드 성공 경로는 어디에도 없습니다. 이름은 '디코드한다'입니다. 같은 파일의 PDF 검사는 begin 이 None 인지와 URL 변환 함수 자체 결과만 확인합니다.

### 실패 시나리오

원격 PPTX 디코드 연결이 깨져 항상 Decode 실패가 되는 회귀에서도 이 검사가 통과합니다. 이미지 디코드 결과를 텍스처로 올리는 경로 외에 디코드 job 의 결과 연결은 검증되지 않습니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

성공 경로 사례를 추가하거나 이름을 실제 확인 범위로 낮춥니다.

### 확인 명령 제안

작은 유효 PPTX 와 PNG 바이트로 디코드 후 presentation(path)/texture(path) 가 Some 이 되는지 단언하는 검사를 추가합니다.

### 반증 검증 사유

remote-preview-tests.rs:90-107 은 decode job 을 drop 하고 손으로 만든 Reply{Ok(decoded([2,3]))} 를 sink 에 넣어 texture 를 확인합니다. 328-343 '발표_미리보기는_raw요청을_디코드한다' 는 vec![0] 으로 Failure::Decode 와 presentation None 만 확인합니다. remote-web src/tests 에서 presentation 성공을 단언하는 호스트 검사는 찾지 못했습니다(browser-probe 는 실기 probe 입니다).

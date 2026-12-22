# fix-desktop-29-image 가 고칠 화면 차이 전문

2026-12-22 화면 원본 대조(요약: `docs/quality-assurance/2026-12-22-native-screen-parity-audit.md`)의 finding 가운데 이 묶음의 몫 6건입니다. `old-taide/` 는 `/Users/hyunseokbyun/development/TAIDE-lanes/old-taide/`(원본 v0.3.0, 읽기 전용)를 뜻합니다. 줄 번호는 대조 시점(`8b929918` 부근) 기준이라 밀렸을 수 있습니다.

## terminalPreview-1: 이미지 미리보기 — 큰 사진(약 1,677만 화소 초과)

- 판정: 확인, 두드러짐 high, 종류 missing
- 원본(old-taide/src/features/preview/image-preview.tsx:11): <img className='max-h-full max-w-full object-contain'>. 화소 수 상한 없이 영역에 맞춰 줄여 보여 줍니다.
- native(native/taide-native-app/src/preview.rs:15): MAX_RGBA_BYTES = 64MiB(가로×세로×4). 넘으면 37-47행에서 해석 실패가 되고 domains/preview.rs 980-982행이 파일 이름 글자만 가운데에 그립니다.
- 보이는 차이: 6000×4000 사진(96,000,000바이트)이나 4800만 화소 사진을 열면 그림 대신 파일 이름만 나옵니다. 외부 앱으로 열기 버튼도 없습니다. 원본은 정상으로 보입니다.
- 수정 제안: 상한을 넘는 그림은 거절하지 말고 화면 크기(영역 × pixels_per_point) 이하로 줄여 해석합니다. macOS는 이미 쓰는 ImageIO 축소본(kCGImageSourceThumbnailMaxPixelSize)에 표시 크기를 넘기면 됩니다. 표시용 자연 크기는 원래 화소 수로 따로 둡니다. 결정 8 A(파일 이름만 표시)는 깨진 그림에만 적용합니다.
- 검증 근거: preview.rs rgba_bytes가 64MiB를 넘으면 실패하고 domains/preview.rs 980-982가 파일 이름만 그립니다. 2026-10-02 PNG preview QA는 이 상한을 확정 정책이 아닌 임시 보호와 남은 parity로 적었습니다.
- 검증자의 정정(수정 제안보다 우선): 상한 검사만 올려서는 부족합니다. image Limits.max_alloc도 64MiB이고, preview_macos::decode는 축소본을 만들기 전에 원본 크기로 rgba_bytes를 검사하며 max_size도 원본 크기를 넘깁니다. 세 곳을 함께 바꿔야 합니다.
- 고칠 파일 후보: native/taide-native-app/src/preview.rs, native/taide-native-app/src/preview_macos.rs, native/taide-native-app/src/domains/preview.rs

## terminalPreview-2: 이미지 미리보기 — 프레임이 많은 GIF·APNG·WebP

- 판정: 확인, 두드러짐 high, 종류 missing
- 원본(old-taide/src/features/preview/image-preview.tsx:11): <img>가 프레임 수와 관계없이 재생합니다.
- native(native/taide-native-app/src/preview_animation.rs:85): 모든 프레임의 RGBA 합이 64MiB를 넘으면 해석 실패(85-88행). 화면은 domains/preview.rs 980-982행의 파일 이름 글자입니다.
- 보이는 차이: 800×600 GIF는 프레임당 1,920,000바이트라 35프레임부터 열리지 않고 파일 이름만 나옵니다. 화면 녹화 GIF는 대부분 여기에 걸립니다.
- 수정 제안: 모든 프레임을 미리 풀어 두지 말고 재생하면서 한 프레임씩 풀어 텍스처를 바꿉니다. 당장 어렵다면 상한을 넘을 때 표시 크기로 줄인 프레임을 저장하고, 그래도 넘으면 첫 프레임이라도 그립니다.
- 검증 근거: preview_animation.rs collect가 프레임 RGBA 누적 64MiB를 넘으면 실패합니다. 800x600은 35번째 프레임에서 67,200,000바이트로 넘습니다. 2026-10-02 animated QA 25행은 이를 미완 항목으로 남겼습니다.
- 고칠 파일 후보: native/taide-native-app/src/preview_animation.rs, native/taide-native-app/src/preview.rs

## terminalPreview-3: 이미지 미리보기 — 그림 탭 여러 개를 함께 연 상태

- 판정: 확인, 두드러짐 medium, 종류 missing
- 원본(old-taide/src/widgets/preview-pane/preview-pane.tsx:72): 보이는 탭의 그림을 object URL로 그리며 탭 사이의 합계 상한이 없습니다.
- native(native/taide-native-app/src/preview.rs:330): 열린 모든 미리보기 탭의 합이 MAX_TEXTURE_BYTES 128MiB를 넘으면 새 그림을 실패로 둡니다(330-336행). 오래된 항목을 비우지 않습니다.
- 보이는 차이: 4032×3024 사진(48,771,072바이트)은 세 번째 탭부터, 3456×2234 스크린샷(30,882,816바이트)은 다섯 번째 탭부터 파일 이름만 나옵니다. 앞 탭을 닫아도 이미 실패한 탭은 실패로 남습니다.
- 수정 제안: 상한에 닿으면 보이지 않는 탭의 텍스처부터 비우고 다시 보일 때 다시 읽게 합니다. 합계 부족으로 실패한 항목은 다른 탭이 닫힐 때 다시 시도합니다.
- 검증 근거: 합계 128MiB를 넘으면 Failed가 저장되고, begin()은 항목이 있으면 다시 요청하지 않으며 retain은 닫힌 탭만 지웁니다. 4032x3024는 세 번째, 3456x2234는 다섯 번째에서 넘습니다.
- 검증자의 정정(수정 제안보다 우선): 큰 그림 탭을 여러 개 열어야 해서 medium으로 둡니다. 해당 파일 변경이나 탭 닫기 때는 다시 읽습니다.
- 고칠 파일 후보: native/taide-native-app/src/preview.rs, native/taide-native-app/src/domains/preview.rs

## terminalPreview-4: HWP 미리보기 — 쪽 그림의 선명도(레티나)

- 판정: 확인, 두드러짐 high, 종류 typography
- 원본(old-taide/src/features/preview/hwp-preview.tsx:97): renderPageSvg 결과를 SVG 그대로 <img>에 넣어 화면 배율로 벡터 렌더링합니다(97-98, 163-167행).
- native(native/taide-native-app/src/preview_svg.rs:84): SVG 고유 크기의 1배 비트맵으로 굽고(84-94행), preview_hwp_surface.rs 162-173행이 같은 수의 point로 그려 배율 2 화면에서 2배로 늘립니다.
- 보이는 차이: 레티나 화면에서 한글 문서의 글자와 선이 전체적으로 흐립니다. 원본은 또렷합니다.
- 수정 제안: 해석 요청에 pixels_per_point와 표시 폭을 넣고 resvg Transform을 그 배율로 주어 물리 픽셀 크기로 굽습니다. 그릴 때 크기는 SVG 고유 크기(point)를 씁니다. 배율이 바뀌면 다시 굽습니다.
- 검증 근거: preview_hwp.rs 75가 preview_svg::decode(기본 Transform, 1배)를 쓰고 preview_hwp_surface.rs가 texture 크기를 point로 씁니다. 배율을 반영하는 코드가 없습니다.
- 고칠 파일 후보: native/taide-native-app/src/preview_svg.rs, native/taide-native-app/src/preview_hwp.rs, native/taide-native-app/src/preview_hwp_surface.rs, native/taide-native-app/src/domains/preview.rs

## terminalPreview-15: SVG 이미지 미리보기 — 선명도(레티나)

- 판정: 확인, 두드러짐 low, 종류 typography
- 원본(old-taide/src/features/preview/image-preview.tsx:11): SVG를 <img>로 그려 화면 배율에서 벡터로 렌더링합니다.
- native(native/taide-native-app/src/preview_svg.rs:92): 고유 크기 1배 Pixmap에 기본 Transform으로 굽습니다(84-99행). preview.rs 408-423행이 같은 수의 point로 그립니다.
- 보이는 차이: 메뉴의 미리보기로 SVG를 열면 레티나에서 가장자리가 흐립니다. 24px 아이콘은 특히 뭉개집니다.
- 수정 제안: terminalPreview-4와 같이 배율을 받아 물리 픽셀로 굽고, 그리는 크기는 고유 크기를 씁니다.
- 검증 근거: preview_svg.rs 84-99가 고유 크기 1배 Pixmap에 기본 Transform으로 굽습니다.
- 검증자의 정정(수정 제안보다 우선): 2026-12-14 결정으로 SVG의 기본 열기는 편집기이고 미리보기는 메뉴로만 열어 low로 낮춥니다.
- 고칠 파일 후보: native/taide-native-app/src/preview_svg.rs, native/taide-native-app/src/preview.rs, native/taide-native-app/src/domains/preview.rs

## terminalPreview-16: 이미지 미리보기 — 크게 줄여 보이는 그림의 품질

- 판정: 확인, 두드러짐 medium, 종류 color
- 원본(old-taide/src/features/preview/image-preview.tsx:11): 브라우저가 표시 크기에 맞춰 다시 표본화합니다.
- native(native/taide-native-app/src/preview.rs:344): 원본 크기 텍스처를 TextureOptions::LINEAR로 올려 GPU가 바로 줄입니다. 중간 크기 단계(mipmap)를 만드는 코드가 없습니다.
- 보이는 차이: 3456px 스크린샷을 폭 500 영역(레티나 1000px)에 보면 3배 넘게 줄어 글자와 가는 선이 끊기거나 자글거릴 수 있습니다. egui 텍스처 옵션의 소스는 열지 못해 실제 화면 확인이 필요합니다.
- 수정 제안: 표시 크기(물리 픽셀)로 미리 줄인 텍스처를 올리거나 mipmap을 켭니다. 표시 크기 해석을 넣으면 terminalPreview-1과 함께 해결됩니다.
- 검증 근거: epaint 0.36.2 소스 확인: TextureOptions::LINEAR는 mipmap_mode None(textures.rs 182-188)이라 2배 넘게 줄이면 이중선형 표본만 남습니다.
- 검증자의 정정(수정 제안보다 우선): 수정안 중 'mipmap을 켠다'는 효과가 없습니다. egui-wgpu 0.36.2 renderer.rs 699가 mip_level_count 1로 만듭니다. 표시 물리 픽셀 크기로 미리 줄여 올려야 합니다. 자글거림의 정도는 화면 확인 대상입니다.
- 고칠 파일 후보: native/taide-native-app/src/preview.rs

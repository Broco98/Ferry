# 테스트

돌리는 법은 `docs/agents/checks.md`에 있다.

## 서버 테스트

- 서버 HTTP 테스트는 `ferry::app(Config)`로 서버를 통째로 띄우고 응답만 본다. `Harness.pool`은 API로 할 수 없는 준비에만 쓰고, 결과를 확인할 때는 쓰지 않는다.
- 서버 코드는 지금 시각을 `Clock`으로만 얻는다(`Utc::now()`를 직접 부르지 않는다). 테스트가 시계를 움직여 시간 규칙을 본다.
- `ferry::test_support`는 통합 테스트가 API로 할 수 없는 준비만 한다(읽기는 아래 글쓰기 기록 하나뿐이다). 서버 코드는 부르지 않는다. 로그인 API는 서버가 뜰 때 정한 블로그만 보므로, 둘째 블로그의 주인은 API로 로그인할 수 없다. 그래서 `Harness::another_blog`가 둘째 블로그와 그 주인의 세션을 DB에 바로 만든다(`another_blog_owner_session`).
- 글쓰기 기록은 아직 읽는 API도 화면도 없다(홈은 #33). 그래서 `writing_records.rs`는 `ferry::test_support::writing_record`로 기록을 읽는다. 이 함수는 세션의 블로그를 찾아 홈이 쓸 저장소 함수(`repositories::writing_records::between`)를 부를 뿐 SQL을 따로 두지 않는다. 홈이 기록을 보이면 테스트를 홈 HTML로 옮기고 이 함수를 지운다.
- `server/tests/fixtures/all-blocks.json`은 글쓰기 화면이 지원하는 모든 블록과 글자 서식을 Tiptap이 내놓는 모양 그대로 담는다. 블록을 더하면 이 파일에도 더한다.
- `public_pages.rs`의 `ALL_BLOCKS_HTML`은 손으로 적은 기대값이다. 렌더 결과를 그대로 복사해 맞추지 않는다.
- 그림 픽스처의 그림 주소 파일 이름은 그 파일 내용의 SHA-256(`shasum -a 256`)이다. 픽스처 그림을 바꾸면 `images.rs`의 `OWNERSHIP_PNG_SHA256_URL`, `all-blocks.json`, `ALL_BLOCKS_HTML`을 함께 고친다.
- `startup.rs`만 실행 파일을 띄운다. 테스트의 환경 변수를 물려주지 않고, `.env.example`을 복사한 뒤 DB 주소와 듣는 주소만 환경 변수로 덮는다. 서버는 환경 변수를 `.env`보다 먼저 본다.

## E2E

- 모든 spec이 webServer 하나와 DB 하나를 같이 쓰므로 워커를 하나로 둔다. 다른 spec이 만든 카드와 글이 같은 DB에 남으므로, 개수를 세는 테스트는 실행마다 다른 표식을 제목과 태그에 붙이고(`thisRun`), 고정 시각도 다른 spec의 카드와 겹치지 않게 고른다.
- Playwright는 설정 파일을 워커 프로세스마다 다시 읽는다. 그래서 무작위로 고른 포트와 DB 이름을 `process.env`에 넣어, 워커와 webServer(`start-server.sh`)와 globalTeardown이 같은 값을 물려받게 한다. 지역 상수로만 두면 워커마다 포트가 달라진다.
- globalTeardown은 webServer를 멈추기 전에 돈다(Playwright 1.65). 그래서 E2E DB를 지울 때 서버가 아직 붙어 있어 `dropdb --force`로 끊고 지운다.
- 링크 미리보기 E2E는 `link-previews.spec.ts`가 `FERRY_E2E_PAGES_PORT`(E2E 포트 + 8000)에 가짜 바깥 페이지를 띄운다. 서버는 `e2e` 기능으로 빌드해, `FERRY_LINK_PREVIEW_ALLOW_PRIVATE`에 적은 그 주소에서만 사설 주소의 페이지를 가져온다.
- E2E는 `tsconfig.node.json`(`module: nodenext`)으로 검사하므로 상대 import에 확장자가 있어야 한다. ts-rs가 만든 타입 가운데 다른 타입을 확장자 없이 가져오는 것(`CardList`, `Post`)은 E2E에서 쓰지 못해 spec 안에 보는 필드만 다시 적는다. 같은 까닭으로 `src/i18n/ko.ts`는 경로 별칭(`@/`) 없이 확장자를 붙인 상대 경로로만 가져온다. e2e가 ko.ts를 가져다 쓴다.
- 이 화면이 모르는 블록(더 새 Ferry가 저장한 것)은 서버도 모르므로 API로 만들 수 없다. `page.route`로 카드 응답이나 409 응답의 지금 글에 블록을 넣어 흉내 낸다.
- E2E의 사진은 ImageMagick이나 exiftool 없이 만든다. 브라우저 canvas로 JPEG를 그리고, Node에서 GPS가 든 EXIF APP1 세그먼트를 끼운다(`e2e/photo.ts`). 검사하는 컴퓨터에 그림 도구가 없어도 돌게 하려는 것이다.
- E2E는 Pixel 7(Chromium) 하나로만 돈다. 그래서 그림을 WebP로 다시 인코딩하는 경로만 보고, WebP를 만들지 못하는 브라우저가 JPEG로 올리는 경로는 보지 않는다.
- 넓은 화면과 자바스크립트를 끈 브라우저가 필요한 테스트(`blog-frame.spec.ts`)는 프로젝트를 늘리지 않고 그 테스트 안에서 `browser.newContext`로 따로 연다. 새 컨텍스트는 설정의 `use`를 물려받지 않으므로 `baseURL`을 넘긴다.

## E2E를 짤 때의 함정

- 휴대폰 Chrome에서 Backspace가 DOM을 바로 바꾸지 못하면, prosemirror-view의 Android 처리가 50ms 뒤에 직접 지우며 에디터에 포커스를 다시 준다. 그 사이 다른 칸에 친 글자는 에디터로 들어간다. 그래서 Backspace 뒤에는 지운 결과가 보일 때까지 기다린 뒤 다른 칸으로 간다.
- 새 카드 화면에서 메모 에디터가 포커스를 받기 전에 친 글자는 아무 데도 들어가지 않는다. 치기 전에 `toBeFocused()`를 기다린다.
- 확인 창(alertdialog)이 떠 있는 동안에는 나머지 화면이 접근성 트리에서 빠진다. 창 뒤의 요소를 역할로 찾으려면 창이 닫힌 것을 먼저 기다린다.

# 티스토리 자동 게시 조사: Open API 이후 남은 경로

- 조사 날짜: **2026-11-28** (아래 모든 출처의 접속일도 같다)
- 범위: Ferry가 사람이 붙여 넣거나 클릭하지 않고 티스토리에 글을 올리고 고치려면 무엇이 가능하고 무엇이 막혀 있는지. 공식 API가 없으므로 근거는 세 종류다. (1) 티스토리·카카오·Daum의 공지, 약관, 운영정책, 고객센터, 개발자 문서. (2) API 종료 뒤에 티스토리에 글을 올리는 오픈소스의 소스 코드와 그 저장소의 실측 기록. (3) 이번에 직접 한 읽기 전용 관찰(로그인 없이 공개 페이지와 응답 코드만 확인). 블로그 글은 다른 근거가 없을 때만 썼고 **[블로그 주장]**으로 표시했다.
- 표기: 각 답 끝의 `[출처]`가 근거다. GitHub는 파일 경로와 그 파일의 마지막 커밋(짧은 SHA, 날짜)을 적었다. `[직접 관찰]`은 2026-11-28에 로그인 없이 확인한 것이다. 로그인, 계정 생성, 글 게시는 하지 않았다.

## 설계에 바로 영향을 주는 사실 (요약)

1. **Open API로 쓸 수 있는 것은 남아 있지 않다.** 2023-12-22 공지대로 2024년 2월 말까지 파일 첨부, 글, 댓글, 그 밖의 기능 순서로 종료됐다. 대체 API는 없다. 공지는 에디터로 직접 관리하라고 안내한다. 옛 API 주소(`/oauth/authorize`, `/apis/...`)는 지금 404를 돌려준다.
2. **에디터가 쓰는 내부 JSON 엔드포인트로 글 생성, 수정, 삭제, 이미지 업로드가 모두 된다.** 생성은 `POST https://{blog}.tistory.com/manage/post.json`, 수정은 `PUT /manage/post/{id}.json`, 이미지는 `POST /manage/post/attach.json`이다. 2026년 3~11월에 갱신된 오픈소스 여섯 곳이 같은 규격을 쓴다(일부는 kim-se-hee의 실측 문서를 기준선으로 삼아 따로 구현했다). **CSRF 토큰은 없다.** 로그인 쿠키(`TSSESSION`)만 있으면 된다. 다만 비공식이라 예고 없이 바뀔 수 있다.
3. **`POST /manage/post.json`은 항상 새 글을 만든다.** 본문에 기존 id를 넣어도 무시된다. 그대로 재시도하면 글이 둘이 된다. 수정은 path에 id를 넣은 PUT이고 **full body**라서, 빠뜨린 필드(태그, slug, 이미지 첨부 목록)는 지워지거나 기본값으로 덮인다.
4. **이미지는 업로드 응답으로 만든 `kage@…` 참조를 두 곳에 똑같이 넣어야 남는다.** 하나는 본문 치환자 `[##_Image|kage@{key}/{filename}?{서명 query}|CDM|1.3|{…}_##]`이고, 다른 하나는 발행 body의 `attachments[]`다. 빠뜨리면 당장은 보여도 나중에 깨진다. 업로드 URL의 서명은 **그달 말 23:59:59(KST)**에 만료되고, 공개 글은 화면을 그릴 때마다 다시 서명된다(직접 관찰). 2026-11-26부터 웹 업로드는 SVG, HEIC 등을 받지 않는다.
5. **티스토리 로그인 세션은 몇 시간짜리다.** `TSSESSION`은 만료일이 없는 세션 쿠키다. 실측에서는 한 시간 남짓 만에 끊긴 적도 있고, 다섯 시간쯤 유지되다 여섯 시간 동안 호출이 없는 사이에 끊긴 적도 있다. 반면 카카오계정 세션은 기본 24시간이고, '로그인 상태 유지'를 고르면 1달이다(같은 브라우저로 30일 접속하지 않으면 풀릴 수 있다). 저장해 둔 티스토리 쿠키만으로 "나중에 사람 없이 발행"은 되지 않는다. 카카오 세션이 살아 있는 브라우저로 티스토리 세션을 사람 없이 다시 받을 수 있는지는 **어디에서도 검증되지 않았다.**
6. **새 로그인에는 사람이 필요하다.** 카카오 2단계 인증은 카카오톡 푸시를 휴대폰에서 승인하는 방식이다. 2단계 인증 화면에는 '이 브라우저 기억' 체크박스가 있다. 캡차나 패스키 화면이 나오면 조사한 도구는 모두 거기서 멈춘다. 헤드리스 브라우저를 감지한다는 보고는 한 저장소의 코드 주석뿐이다. 한편 Daum 운영정책은 비정상적인 로그인이나 이용 패턴이 감지되면 보호조치를 할 수 있다고 적는다.
7. **서버는 마크다운을 렌더하지 않고, 받은 본문 HTML을 거의 그대로 보관한다.** `table`, `pre>code`, `figure/img`, `iframe`, `span[style]`, `div[data-*]` 등이 통과한다. 헤딩 id와 코드 하이라이트·복사 버튼은 서버가 덧붙인다. 에디터 고유의 모양은 `data-ke-*` 속성으로 표현된다.
8. **약관에 "자동 게시 금지" 조항은 없지만, 비공식 접근을 허용한다는 근거도 없다.** 현재 적용되는 Daum 약관과 운영정책에는 소프트웨어 역설계 금지, '회사가 허용하지 않은 악의적인 방법' 금지, 동일 내용 반복 등록 금지, 비정상 로그인 보호조치가 있다. 2025년 9월에는 스크립트나 봇으로 댓글을 대량으로 다는 행위를 규제했고, 첫 위반에 7일 이상 이용을 정지한다.

---

## (1) Open API 종료와 남은 쓰기 경로

- **종료 공지**: "[안내] 티스토리 Open API가 종료됩니다."(2023-12-22 14:14 게시)
  - 2023년 12월 말부터 2024년 2월 말까지 순차 종료한다.
  - 순서는 파일 첨부 → 글 관련 기능 → 댓글 관련 기능 → 그 외 기능이다. 기능별 날짜는 공지에 없다.
  - 대체 API나 대안은 제시하지 않았고, 콘텐츠는 에디터와 티스토리에서 직접 관리하라고 안내한다. 공지 시점부터 API 유지보수도 중단했다.

  [출처] https://notice.tistory.com/2664
- **API 문서 첫 화면**에도 같은 종료 안내와 순서가 걸려 있다. 문서에 남은 쓰기 API는 글 작성, 글 수정, 파일 첨부였다.
  [출처] https://tistory.github.io/document-tistory-apis/
- **현재 상태 [직접 관찰]**: 로그인 없이 요청했을 때 `https://www.tistory.com/oauth/authorize?...`, `/apis/post/write`, `/apis/blog/info`, `/guide/api/manage/register`는 모두 404 HTML이다. 앱 등록 경로도 남아 있지 않다.
- **결론**: 쓰기 권한이 있는 공식 경로는 없다. 남은 길은 로그인한 브라우저가 쓰는 길뿐이다. 하나는 에디터 화면을 조작하는 것이고, 다른 하나는 에디터가 부르는 내부 JSON 엔드포인트를 직접 부르는 것이다.

---

## (2) 에디터의 글 저장·발행 요청

### 2.1 근거로 삼은 오픈소스

API 종료 뒤에 티스토리에 글을 올리는 저장소와 패키지를 GitHub, npm, PyPI에서 찾았다. 갱신이 멈추지 않은 Obsidian 플러그인은 찾지 못했다.

| 프로젝트 | 방식 | 근거 파일 (마지막 커밋) | 동작한다는 근거 |
|---|---|---|---|
| kim-se-hee/tistory-mcp (npm `tistory-mcp` 0.3.0) | 헤디드 로그인 1회로 쿠키를 얻고, 이후 내부 JSON API를 fetch | `docs/api.md` (`997333b`, 2026-06-15), `src/tistory/api.ts` (`1999632`, 2026-06-15), `docs/samples/*` (`f055ec8`, 2026-06-15) | 2026-05-24~06-15 실계정 실측 기록(요청·응답 캡처 포함). 이슈 없음 |
| jangsejong/tistory-mcp (PyPI `tistory-mcp` 0.2.0, 2026-10-28) | 같은 방식(httpx). 위 문서를 기준선으로 독립 구현 | `docs/ARCHITECTURE.md`, `docs/TROUBLESHOOTING.md` (`c77a0fb`·`49eee8b`, 2026-10-27) | 2026-10-27 세션 수명 실측. 이슈는 의존성 PR뿐 |
| kyuob/postrail (npm `@kyuob/postrail` 0.1.5) | 전용 Chrome 프로필로 사람이 로그인하고, 이후 헤드리스 persistent context의 `context.request`로 내부 API 호출 | `docs/tistory.md` (`a9e36fb`, 2026-11-10), `src/tistory-client.js` (`8c71b87`, 2026-11-10) | macOS에서 실계정 비공개 생성, 같은 ID 수정, 공개 전환, 첨부 이미지 12장 표시 확인 기록(2026-11-10). 이슈 없음 |
| yonghyeonjee/test | 브라우저에서 복사한 Cookie 헤더로 GitHub Actions에서 내부 API 호출. 예약 발행 | `pipeline/tistory_publish.py` (`6c7a926`, 2026-11-02) | 2026-10-16~11-02 매일 자동 발행을 운영한 커밋 이력 |
| greekr4/viruagent-cli (npm 0.9.7) | 실제 Chrome을 CDP로 띄워 카카오 ID/PW를 자동 입력해 로그인하고, 쿠키로 내부 API 호출 | `src/services/tistoryApiClient.js` (`3556928`, 2026-03-18), `src/providers/tistory/auth.js` (`923a80f`, 2026-03-25), `src/providers/chromeManager.js` (`896b4d9`, 2026-03-23) | 티스토리 고장 이슈 없음. 이전 저장소 greekr4/Viruagent #2 "Login Session Duration Too Short"(2026-02-25, open) |
| `@itapi-core/mcp-tistory` 1.5.3 (npm, 2026-08-26, 저장소 비공개) | 헤드리스 Chromium으로 ID/PW 자동 로그인하고 내부 API 호출 | 배포물 `build/login.js`, `build/tistory-client.js` | 공개 이슈 트래커 없음 |
| hjleee93/tistory-cli (npm 0.2.0) | Playwright로 에디터 HTML 모드를 화면 조작(기본 헤드리스) | `src/actions/publisher.ts` (`d915c32`, 2026-10-23), `src/auth/autologin.ts` (`3b5e7c4`, 2026-10-21) | 이슈 없음. README가 "화면이 바뀌면 깨질 수 있다"고 명시 |
| boksajang/blogauto-naver | 실제 Chrome persistent 프로필, 헤디드로 에디터 화면 조작 | `src/lib/tistoryPublisher.js` (`df44438`, 2026-07-16) | 이슈 없음 |
| 2kijung/TIL | undetected-chromedriver, 헤디드 창을 바로 최소화하고 에디터 화면 조작 | `scripts/tistory_post.py` (`96aad81`, 2026-08-17) | 개인 스크립트 |

- 표의 첫 여섯 줄이 같은 내부 엔드포인트와 같은 body 필드를 쓴다. 화면을 조작하는 쪽은 나머지 세 곳이다.
- jangsejong은 남은 경로를 세 가지로 정리했다. (a) 쿠키 세션으로 관리자 내부 JSON API를 부르는 것, (b) 에디터 UI 자동화, (c) RSS와 공개 페이지 파싱(읽기 전용)이다. 그리고 (a)를 골랐다. 이유는 브라우저 없이 동작해 빠르고 안정적이라는 것이고, (b)는 느리고 DOM 개편에 약하다고 평가했다.
  [출처] https://github.com/jangsejong/tistory-mcp/blob/main/docs/ARCHITECTURE.md §1.2

### 2.2 발행 요청 `POST /manage/post.json`

- URL은 `https://{blog}.tistory.com/manage/post.json`이고, `Content-Type: application/json`이다. 응답은 `{ "entryUrl": "…" }`다.
- 페이지(정적 페이지)도 같은 엔드포인트를 쓰고 `type`만 `"page"`로 바꾼다.
- **body 필드**

  | 필드 | 값 | 근거 |
  |---|---|---|
  | `id` | 신규는 `"0"`. 서버는 이 값과 `?id=`를 무시한다. **POST는 항상 신규** | kim-se-hee §4.2·§4.6 |
  | `title` | 제목 | |
  | `content` | 본문 HTML. 서버는 마크다운을 렌더하지 않는다 | kim-se-hee §4.5(1) |
  | `slogan` | URL slug. 빈 문자열이면 서버가 제목으로 만든다(한글 그대로, 띄어쓰기는 `-`). 수정할 때 기존 값을 안 주면 주소 끝에 `-1`이 붙는다 | kim-se-hee §4.2, yonghyeonjee `publish()` docstring |
  | `visibility` | `0` 비공개, `15` 보호, `20` 공개. 글 목록 응답에서는 `PRIVATE`/`PROTECTED`/`PUBLIC` 문자열이고, 예약 글은 `RESERVED_PUBLIC`처럼 온다 | kim-se-hee §4.3, yonghyeonjee `published_on()` |
  | `category` | 카테고리 정수 id. `0`은 카테고리 없음이다(숨김이 아니다). id는 `GET /manage/category.json`으로 얻는다 | kim-se-hee §3.3·§4.5(4) |
  | `tag` | 콤마로 구분한 문자열. 오픈소스들은 10개로 자른다 | viruagent `normalizeTagPayload`, yonghyeonjee `MAX_TAGS` |
  | `published` | `1`이면 지금 발행한다. 미래의 Unix 초를 넣으면 **예약 발행**이 된다. 수정할 때 원래 발행 시각(초)을 넣으면 발행일이 바뀌지 않는다. 에디터의 수정 화면은 `0`을 보낸다. `0`이어도 초안이 아니라 실제 글이 생긴다 | yonghyeonjee `reserve_epoch()`·`original_published()`(커밋 `75613e3`·`6c7a926`, 2026-11-02), itapi `postModify` 주석, kim-se-hee §4.5(3) |
  | `password` | 보호글 비밀번호 | |
  | `type` | `"post"` 또는 `"page"` | |
  | `attachments` | 본문 이미지 참조 배열(§3.3) | |
  | `thumbnail` | 대표 이미지. `kage@{key}/{filename}` 형태로 넣는 구현이 있다. 실측 기록은 없다 | viruagent `normalizeThumbnail`, itapi `postWrite` |
  | `uselessMarginForEntry`, `cclCommercial`, `cclDerive` | `1`, `0`, `0` | |
  | `recaptchaValue` | 모든 구현이 `""`를 보낸다. 값이 필요한 조건을 적은 곳은 없다 | |
  | `draftSequence`, `totalWritingTimeMs` | `null`, `0` | |

  [출처] https://github.com/kim-se-hee/tistory-mcp/blob/main/docs/api.md §4 (`997333b`, 2026-06-15), https://github.com/yonghyeonjee/test/blob/main/pipeline/tistory_publish.py (`6c7a926`, 2026-11-02), https://github.com/greekr4/viruagent-cli/blob/main/src/services/tistoryApiClient.js (`3556928`, 2026-03-18), https://www.npmjs.com/package/@itapi-core/mcp-tistory/v/1.5.3 (`build/tistory-client.js`)
- **응답 `entryUrl`**: 블로그 주소 설정에 따라 모양이 다르다. 숫자 주소면 `https://{host}/{id}`, 문자 주소면 `https://{host}/entry/{slug}`, 페이지면 `https://{host}/pages/{slogan}`이다. 오픈소스들은 host가 요청한 블로그와 다르거나 로그인 경로가 섞여 있으면 실패로 처리한다.
  [출처] kim-se-hee `src/tistory/api.ts` `validateEntryUrl`, yonghyeonjee `parse_entry_url()`
- **홈주제**: `GET /manage/category.json`의 `viewChannels`에 홈주제 목록이 있다. 발행할 때 어느 body 필드로 보내는지는 기록이 없다.
  [출처] kim-se-hee §3.3

### 2.3 쿠키·헤더·CSRF

- **CSRF 토큰 헤더는 없다.** 실제 에디터의 발행 요청을 캡처한 헤더에는 `referer`(`/manage/newpost/...`), `accept: application/json, text/plain, */*`, `content-type: application/json`, user-agent, `sec-ch-ua*`만 있다. 응답 헤더에는 `t_userid`가 온다.
  [출처] https://github.com/kim-se-hee/tistory-mcp/blob/main/docs/samples/publish-post-req-headers.txt, `publish-post-resp-headers.txt` (`f055ec8`, 2026-06-15)
- **쿠키**: 로그인 쿠키는 `TSSESSION`(httpOnly)이다. Playwright `context.cookies()`나 CDP `Network.getAllCookies`로 꺼낸다.
  - jangsejong은 블로그 호스트에 맞는 쿠키만 저장하고 카카오 도메인 쿠키는 버리는데, 그래도 동작한다.
  - kim-se-hee는 주석에 "카카오 쿠키도 보내야 일부 endpoint가 통과한다"고 적었지만, 실제 직렬화 코드는 블로그 호스트에 맞는 도메인의 쿠키만 보낸다. 주석과 코드가 어긋난다.
  - 2kijung은 로그인 완료 지표로 `TSSESSION` 외에 `__T_`, `TOP-XSRF-TOKEN`을 "신버전" 쿠키로 적었다. 이 쿠키들의 역할은 확인하지 못했다.

  [출처] jangsejong `docs/ARCHITECTURE.md` §3.2, kim-se-hee `src/tistory/browser.ts` `serializeCookies` (`bb01e70`, 2026-05-25), viruagent `src/providers/tistory/session.js`, https://github.com/2kijung/TIL/blob/main/scripts/login_tistory.py (`0803d30`, 2026-08-09)
- **보내는 헤더**: 구현마다 조금씩 다르다. Cookie에 `Origin: https://{host}`, `Referer: https://{host}/manage/` 또는 `/manage/newpost`, `X-Requested-With: XMLHttpRequest`를 더한다. 쿠키와 Content-Type만 보내는 구현(kim-se-hee stub)도 있다.
- **다른 IP에서도 쿠키가 통한다.** yonghyeonjee는 사람이 로컬 크롬에서 복사한 Cookie 헤더를 GitHub Secrets에 넣고 GitHub Actions에서 발행한다. 다만 jangsejong은 쿠키가 곧 블로그 관리 권한 전부라서 다른 머신으로 옮기지 말라고 권한다.
  [출처] https://github.com/yonghyeonjee/test/blob/main/README.md "티스토리" 절, jangsejong `docs/TROUBLESHOOTING.md` §1.6
- **세션 만료 신호**는 세 가지다. 로그인 쪽으로 가는 302(`Location`에 `/auth/login` 또는 `accounts.kakao.com`), 401, 그리고 200인데 본문이 로그인 HTML인 경우다.
  - [직접 관찰] 쿠키 없이 `https://{blog}.tistory.com/manage/posts.json`이나 `/manage/newpost`를 요청하면 `302 → https://www.tistory.com/auth/login?redirectUrl=…`이 온다.

  [출처] jangsejong `docs/ARCHITECTURE.md` §4 "세션 만료 신호 3종"

### 2.4 그 밖의 내부 엔드포인트

| 동작 | 메서드·경로 | 비고 |
|---|---|---|
| 글 목록 | `GET /manage/posts.json?category=-3&page=1&searchKeyword=&searchType=title&visibility=all` | 비공개 글을 포함하고 본문은 없다. 필터 값은 서버 어휘(`visibility`=`all`/`visible`/`hidden`/`protect`)여야 하고, 다른 값을 넣으면 400이다(jangsejong 실측) |
| 카테고리 | `GET /manage/category.json` | 트리와 `viewChannels` |
| 수정 화면 데이터 | `GET /manage/newpost/{id}` (HTML) | 응답 안의 `window.Config`에 편집기용 글 데이터(id, title, content, visibility, tags, slogan, category)가 있다. 글 한 편을 돌려주는 JSON 엔드포인트는 없다(`GET /manage/post/{id}.json`은 400) |
| 삭제 | `DELETE /manage/post/{id}.json` | `{data:{id}}` |
| 자동저장 | `GET/POST /manage/autosave` | 슬롯이 하나뿐이다 |
| 임시저장 | `POST /manage/drafts`, `DELETE /manage/drafts/{seq}` | viruagent·itapi만 쓴다. 실측 기록 없음 |
| 내 블로그 목록 | `GET https://www.tistory.com/legacy/member/blog/api/myBlogs` | viruagent `initBlog` |

[출처] kim-se-hee `docs/api.md` §3·§4.4, jangsejong `docs/ARCHITECTURE.md` §4, https://github.com/kyuob/postrail/blob/main/docs/tistory.md "변환과 읽기 확인", viruagent `tistoryApiClient.js`

### 2.5 하루 발행 한도와 403

- **공식**: 2018-10-23 카카오 보도자료가 초대장 제도를 없애면서 광고성 콘텐츠를 막으려고 하루 글 등록 수를 제한하겠다고 밝혔다. 수치는 없다.
  [출처] https://www.kakaocorp.com/page/detail/8592
- **[블로그 주장]**: 2018-10-23 이후 가입한 계정은 예약 글을 포함해 하루 공개 글 15개, 초대장으로 가입한 계정은 30개라고 한다. 2025년부터 일부 계정은 하루 5개이고, 넘기면 "하루에 작성할 수 있는 글은 최대 5개까지입니다"라는 오류가 난다고도 한다. 어느 쪽도 공식 출처를 대지 않는다.
  [출처] https://adsensefarm.kr/?p=90879, https://adsensefarm.kr/?p=14587
- **오픈소스의 처리는 서로 다르다.**
  - viruagent는 일일 발행 상한을 15로 두고, 발행 403을 "발행 한도 초과"로 보고 비공개(`visibility:0`)로 다시 올린다.
  - itapi는 401·403을 세션 만료로 보고 재로그인한다.
  - postrail은 301~308·401·403을 "로그인 또는 대화형 인증 필요"로 보고 멈춘다.
  - jangsejong은 계정 제재 위험을 줄이려고 발행과 수정을 합쳐 60초 간격, 하루 20건으로 스스로 제한한다.

  즉 **403의 의미는 확인되지 않았다.**
  [출처] viruagent `src/providers/tistory/session.js` `DAILY_LIMIT`, `src/providers/tistory/index.js` (`2427c1d`, 2026-03-23), `utils.js` `isPublishLimitError`, itapi `build/tistory-client.js` `fetchJson`, postrail `src/tistory-client.js` `send`, jangsejong `docs/ARCHITECTURE.md` §3.4

### 2.6 에디터 화면을 조작하는 경로

- **에디터 구성**: KEditor 0.7.21, TinyMCE, CodeMirror 5다. 기본 모드는 TinyMCE iframe, 마크다운 모드와 HTML 모드는 CodeMirror다. 모드를 바꾸면 "작성 모드를 변경하시겠습니까?" 확인 창이 뜨고, 본문 서식이 사라질 수 있다.
  [출처] kim-se-hee `docs/api.md` §7.1
- **함정 1: CodeMirror `setValue`는 에디터의 React 상태에 반영되지 않는다.** 그래서 자동저장과 발행 body의 `content`가 빈 문자열로 나간다. 실측에서 본문 0바이트 글이 발행됐다. 우회 방법은 `cm.replaceRange(text, …, '+input')`처럼 사용자 입력 origin으로 넣거나(jangsejong), `page.keyboard.insertText`로 실제 입력을 흉내 내는 것이다(tistory-cli).
  [출처] kim-se-hee §7.2, jangsejong `docs/ARCHITECTURE.md` §5-9, https://github.com/hjleee93/tistory-cli/blob/main/src/actions/publisher.ts `writeBody`
- **함정 2: 대화상자가 막는다.** 진입할 때 "저장된 글이 있습니다. 이어서 작성하시겠습니까?" confirm이 뜬다. 이걸 닫지 않으면 자동화가 무한히 기다린다. 모드 전환 confirm과 `beforeunload`도 있다. 카테고리 콤보는 늦게 채워진다.
  [출처] kim-se-hee §7.6
- **선택자**(2026-05~07 기준)
  - 제목 `#post-title-inp`, 본문 iframe `#editor-tistory_ifr`, HTML 모드 `.CodeMirror`
  - 이미지 첨부 `input#attach-image`
  - 발행 레이어 `#publish-layer-btn`, 공개 `#open20`, 비공개 `#open0`, 최종 발행 `#publish-btn`
  - 예약 `button.btn_date`, `#dateHour`, `#dateMinute`
  - 발행 모달은 공개 범위의 기본값이 비공개다. 대표 이미지는 파일 input으로 넣는다.

  [출처] https://github.com/boksajang/blogauto-naver/blob/main/src/lib/tistoryPublisher.js (`df44438`, 2026-07-16), kim-se-hee §7.3·§7.4
- **화면 조작으로 이미지를 넣는 방법**: tistory-cli는 로컬 이미지를 기본 모드에서 하나씩 올린다. 그다음 HTML 모드로 바꿔 서버가 만든 `[##_Image|…_##]` 표기를 읽고, 본문의 `<img>`를 그 표기로 바꾼다. 화면이 바뀌는지는 `doctor` 명령으로 점검한다. 종료 코드 3이 "에디터 화면 변경 의심"이다.
  [출처] tistory-cli `src/actions/publisher.ts` `uploadImages`, npm README https://www.npmjs.com/package/tistory-cli

---

## (3) 이미지 업로드

### 3.1 엔드포인트와 응답

- **요청**: `POST https://{blog}.tistory.com/manage/post/attach.json`, `multipart/form-data`. 필드 이름은 **`file`만** 동작한다(`file`, `Filedata`, `image`, `upload`, `attach`를 시도함).
- **응답**: `{ "name", "url", "key", "filename", "size" }`
  - `url` = `https://blog.kakaocdn.net/dna/{key}/{filename}?credential=…&expires={epoch}&allow_ip=&allow_referer=&signature=…`
  - `key` = `{prefix}/{shortId}/{longHash}`
  - `allow_ip`와 `allow_referer`가 비어 있어서 누구나 인증 없이 받을 수 있다.

  [출처] kim-se-hee `docs/api.md` §5.1·§5.2, `docs/samples/publish-with-image-body.json` (`f055ec8`, 2026-06-15)

### 3.2 서명 만료는 그달 말이고, 공개 글은 다시 서명된다

- kim-se-hee는 업로드 URL의 만료를 "발행 +15일"로 적었다. 그런데 그 캡처에 실린 `expires=1782831599`는 **2026-06-30 23:59:59 KST**이고, 업로드한 날은 6월 15일이다.
- [직접 관찰] 공개 티스토리 블로그 한 곳의 글 네 편(2025-09~2026-10 발행)을 2026-11-28에 받아 보았다. 본문 이미지 `src`는 모두 `blog.kakaocdn.net/dna/…?…&expires=1796050799…`였다. 이 값은 **2026-11-30 23:59:59 KST**다.
  - 즉 공개 페이지는 렌더할 때 그달 말까지 유효한 서명을 새로 붙인다.
  - 따라서 업로드 응답의 서명 URL을 저장해 두고 다시 쓰면 다음 달에 깨진다.
- 다른 기록과도 맞는다. 이미지를 `attachments`에 등록하지 않으면 "약 15일 뒤 404"(jangsejong), "orphan → GC → 404"(kim-se-hee)라고 했다. 월말 만료와 겹치는 관찰이다. 등록한 이미지가 실제로 얼마나 오래 보존되는지는 아무도 장기 관찰하지 않았다.
  [출처] jangsejong `README.md` "이미지가 15일쯤 뒤에 깨짐", kim-se-hee §5.3.1

### 3.3 본문에 넣는 형식과 `attachments`

```
kageRef      = "kage@" + key + "/" + filename + "?" + (url의 query 그대로, & 를 &amp; 로)
본문 치환자  = [##_Image|{kageRef}|CDM|1.3|{"originWidth":W,"originHeight":H,"style":"alignCenter"}_##]
발행 body    = { ..., "attachments": [kageRef, ...] }   // 치환자 안의 값과 글자 하나까지 같아야 한다
```

- `kage@{key}`만 넣으면(서명 없음) 렌더할 때 404가 난다. `&amp;`를 `&`로 "고쳐도" 불일치가 된다.
- `originWidth`와 `originHeight`는 에디터가 실제 픽셀 크기로 채운다. 크기를 모르면 `style`을 `widthOrigin`으로 둔다(yonghyeonjee).
- `style` 값은 `alignCenter`, `alignLeft`, `alignRight`, `widthOrigin`이다. 실제 렌더링을 확인한 것은 `alignCenter`뿐이다.
- JSON에 `alt`를 넣는 구현(yonghyeonjee)도 있지만 티스토리가 그 값을 쓰는지는 모른다.
- postrail은 서명 URL을 로그나 상태 파일에 남기지 않는다. "장기 표시·서버 영구화는 미검증"이라고 따로 적었다.

[출처] kim-se-hee §5.3·§5.4, jangsejong `docs/ARCHITECTURE.md` §4·§5-3, yonghyeonjee `attachment_ref()`·`image_replacer()`, postrail `docs/tistory.md`

### 3.4 업로드 형식 제한 (2026-11-26 시행)

- **공지 "[사전안내] 불법촬영물 유통 방지를 위한 파일 업로드 형식 변경 안내"**(2026-11-25 게시, 2026-11-26 시행). 글의 이미지 첨부를 포함해 파일을 올리는 모든 곳에 적용된다.
  - **허용하는 이미지**: JPG, JPEG, PNG, GIF, BMP, WEBP, TIFF, TIF, JFIF, JPE, ICO
  - **PC·모바일 웹에서 막는 것**: HEIC, HEIF, DNG. AVIF는 웹에서 JPG나 PNG로 바뀐다.
  - **목록에 없는 형식은 막는다.** SVG, PSD 등이 여기에 해당한다.
  - 확장자만 바꿔도 실제 파일 형식을 검사하므로 통과하지 못한다.
  - 변환 후 20MB를 넘는 파일은 올릴 수 없다.

  [출처] https://notice.tistory.com/2709
- **공지 "[안내] 불법촬영물 유통 방지 조치 대상 확대 안내"**(2026-06-25 게시, 2026-07-01 시행). 식별 조치와 게시 제한 조치를 동영상에서 이미지까지 넓혔다. 이미지는 2026-12-31까지 계도 기간이고 일정은 바뀔 수 있다. 업로드 응답이나 발행에 지연이 생기는지는 적혀 있지 않다.
  [출처] https://notice.tistory.com/2702
- Notion 이미지 주소는 1시간 뒤 만료된다(유저 스토리 1). 따라서 Notion에서 내려받는 단계와 attach.json에 올리는 단계를 같은 나르기 안에서 바로 이어서 해야 한다.

---

## (4) 기존 글 수정

- **`PUT https://{blog}.tistory.com/manage/post/{id}.json`**: body 스키마는 발행과 같다. path의 `{id}`가 기준이고 body의 `id`는 무시된다. 응답은 `{entryUrl}`이다.
  [출처] kim-se-hee §4.1, itapi `postModify` 주석
- **full body다.** 빠진 필드는 기본값으로 덮인다.
  - `content`를 비우면 본문이 지워진다.
  - `tag`를 비우면 기존 태그가 모두 사라진다.
  - `slogan`을 안 주면 주소가 `-1`로 밀린다.
  - `attachments`에는 본문에 남아 있는 **모든** 이미지 참조를 다시 넣어야 한다. 빠뜨린 이미지는 나중에 깨진다.

  jangsejong은 본문 없는 수정을 거부한다. 태그를 생략하면 공개 페이지의 `a[rel=tag]`에서 읽어 보존하고, 읽지 못하면 거부한다.
  [출처] jangsejong `docs/ARCHITECTURE.md` §3.4, `docs/TROUBLESHOOTING.md` §4.2·§4.7, kim-se-hee `src/tools/update_post.ts` 머리 주석, yonghyeonjee `current_slogan()`
- **발행일**
  - 에디터의 수정 화면은 `published:0`을 보내고, 그래도 공개 상태가 유지된다(itapi 주석).
  - yonghyeonjee는 공개 글을 고칠 때 원래 발행 시각(Unix 초)을 넣어 발행일이 "오늘"로 바뀌지 않게 한다. 비공개 글을 공개로 바꿀 때만 `1`(지금)을 쓴다.

  [출처] itapi `build/tistory-client.js` `postModify`, yonghyeonjee 커밋 `6c7a926`(2026-11-02) "공개 글을 고쳐 쓸 때 발행일을 그대로 둔다"
- **현재 상태를 읽는 방법**: 글 한 편의 JSON 조회는 없다. 방법은 두 가지다.
  - `GET /manage/newpost/{id}`의 `window.Config`를 파싱한다. postrail은 JSON5 객체 리터럴만 파싱하고 eval이나 VM은 쓰지 않는다. `Config.post`와 예전 형식의 `Config.entry`를 구분한다.
  - 공개 글 페이지를 긁는다. 이 경우 스킨이 렌더한 HTML이라서 그대로 다시 보내면 본문이 오염된다.

  postrail은 수정 전에 편집기 객체 전체의 해시를 지난번과 비교해 외부 변경을 막는다. 다만 확인과 쓰기 사이의 경합은 서버 쪽 조건부 쓰기가 없어 완전히 막을 수 없다고 적었다.
  [출처] postrail `docs/tistory.md` "변환과 읽기 확인", kim-se-hee §4.4, kim-se-hee `src/tools/update_post.ts`
- **삭제**는 `DELETE /manage/post/{id}.json`이고 되돌릴 수 없다.

---

## (5) 로그인과 세션

### 5.1 로그인 흐름

1. `https://{blog}.tistory.com/manage`에 접근하면 `https://www.tistory.com/auth/login?redirectUrl=…`로 302된다([직접 관찰]).
2. "카카오계정으로 로그인"(`a.link_kakao_id`)을 누르면 `accounts.kakao.com/login`으로 간다. 이전에 로그인한 계정이 있으면 "간편로그인" 계정 선택 화면이 먼저 나올 수 있다.
3. ID/PW를 입력한다. 이 화면에 '로그인 상태 유지' 체크박스(`saveSignedIn`)가 있다.
4. 2단계 인증을 켠 계정이면 2단계 인증 화면이 나온다(`tmsTwoStepVerification` 또는 `emailTwoStepVerification`).
   - 카카오톡 푸시를 승인하거나, 이메일로 받은 코드를 입력한다.
   - '이 브라우저에서 2단계 인증 사용 안 함' 체크박스(`isRememberBrowser`)가 있다.
5. "해당 카카오계정으로 … 계속하기" 확인 화면이 나올 수 있다.
6. `https://www.tistory.com/auth/kakao/redirect?code=…`를 거쳐 `/manage`로 돌아온다.

[출처] kim-se-hee `docs/api.md` §1.1, viruagent `src/providers/tistory/selectors.js`·`auth.js` (`923a80f`, 2026-03-25), itapi `build/login.js` `tryRememberBrowser`·`waitForLoginCompletion`

### 5.2 티스토리 세션 쿠키와 수명

- **`TSSESSION`은 만료일이 없는 세션 쿠키다.** 쿠키에 적힌 만료 메타데이터는 실제 수명을 보장하지 않는다.
- **실측(2026-10-27)**
  - 한 시간 남짓 만에 만료된 세션이 있었다.
  - 다른 세션은 90분 동안 호출이 없던 구간을 포함해 다섯 시간 가까이 유지되다가, 여섯 시간 동안 호출이 없는 사이에 만료됐다.
  - 결론은 "수명 예측 불가, 하룻밤 지나면 다시 로그인한다고 본다"이다.

  커밋 이력에서도 이전 서술 "며칠~몇 주"를 이 결론으로 정정했다.
  [출처] jangsejong `docs/TROUBLESHOOTING.md` §1.1, 커밋 로그 2026-10-27 "세션 수명 서술 정정"
- greekr4/Viruagent #2(2026-02-25, open)도 로그인 세션이 너무 빨리 만료된다는 이슈다. 2kijung은 만료를 막으려고 `/manage/`를 주기적으로 가볍게 호출하는 `keepalive_session()`을 두었다. 효과를 측정한 기록은 없다.
  [출처] https://github.com/greekr4/Viruagent/issues/2, https://github.com/2kijung/TIL/blob/main/scripts/auto_login_tistory.py
- **Chrome은 다시 실행할 때 세션 쿠키를 버린다.** postrail은 티스토리 전용 프로필을 `--restore-last-session`으로 연다. 합성 쿠키로 시험했을 때 이 옵션이 없으면 세션 쿠키가 사라지고, 켜면 남았다. 실제 티스토리 세션이 남는지는 따로 검증해야 한다고 적었다.
  [출처] postrail `docs/tistory.md` "명령과 대상", `src/tistory-client.js` `withTistorySession`
- 두 번째 머신에서 로그인하면 첫 번째 세션이 무효가 되는지는 확인되지 않았다.
  [출처] jangsejong `docs/TROUBLESHOOTING.md` §1.6

### 5.3 카카오계정 세션, 로그인 상태 유지, 2단계 인증

- **카카오계정 세션**: 로그인할 때 인증 시간은 기본 24시간이고 처음 인증한 뒤로는 바뀌지 않는다. 로그인 화면에서 [로그인 상태 유지]를 고르면 1달이다.
  [출처] https://developers.kakao.com/docs/ko/kakaologin/rest-api ("카카오 로그인 과정")
- **로그인 상태 유지(고객센터)**: 직접 로그아웃하거나 브라우저 쿠키를 지우기 전까지 유지된다. 다만 같은 브라우저로 30일 동안 방문하지 않으면 풀릴 수 있다.
  [출처] https://cs.kakao.com/helps_html/1073192624?locale=ko
- **2단계 인증(고객센터)**: 비밀번호를 입력한 뒤 미리 정한 추가 인증을 거쳐야 로그인된다.
  - 수단은 카카오톡 로그인 확인 메시지의 "네, 로그인 할래요" 버튼, 전화번호 SMS, 비상용 이메일이다.
  - "이 브라우저 기억"의 유효 기간은 고객센터 문서에 없다.

  [출처] https://cs.kakao.com/helps_html/1073195564?locale=ko
- **의심스러운 로그인**: 카카오 데브톡의 답변(공식 직원 표시는 없음)에 따르면 의심스러운 로그인일 때 내부 로직에 따라 2단계 인증이 진행된다.
  [출처] https://devtalk.kakao.com/t/topic/148677 (2026-03-09 답변)
- **Daum 운영정책 4장**: 비정상적인 로그인으로 판단되거나, 약관이나 운영정책을 위반할 가능성이 있는 이용 환경이나 패턴이 감지되면 이용자 보호조치를 할 수 있다. 계정 제한 (5)는 타인의 비정상 이용 시도가 보이면 비밀번호 입력과 추가 본인 확인을 요구할 수 있다고 적는다.
  [출처] https://policy.daum.net/policy/oppolicy 4장
- **사람 없이 티스토리 세션을 다시 받는 방법(미검증)**
  - viruagent는 openchrome(기존 세션을 가진 상시 실행 Chrome)을 쓰면 2단계 인증 없이 로그인되고 세션이 유지된다고 주석에 적었다.
  - viruagent와 itapi는 카카오 계정 확인 화면의 "계속하기"를 자동으로 누른다.
  - 카카오 세션이 살아 있을 때 `/manage`에 다시 들어가면 클릭 없이 돌아오는지, 아니면 "계속하기"가 필요한지 기록한 곳은 없다.

  [출처] viruagent `src/providers/chromeManager.js` (`896b4d9`, 2026-03-23) 머리 주석, `src/providers/tistory/session.js` `waitForLoginFinish`, itapi `build/login.js`

### 5.4 자동화 브라우저 탐지와 캡차

| 출처 | 관찰 또는 대응 |
|---|---|
| 2kijung/TIL `scripts/tistory_post.py` (2026-08-17) | 주석에 "Tistory는 headless 감지"라고 적고, undetected-chromedriver를 헤디드로 띄운 뒤 창을 바로 최소화한다. 증거는 없다 |
| viruagent-cli `chromeManager.js` (2026-03-23) | Playwright 번들 브라우저 대신 설치된 Chrome을 CDP로 붙인다. openchrome 프로필 경로에서는 `--disable-blink-features=AutomationControlled`를 쓴다 |
| itapi 1.5.3 `build/login.js` (2026-08-26) | 헤드리스 Chromium, `ko-KR` 로케일, 서울 시간대, 일반 Chrome UA로 자동 로그인한다. 캡차("로봇이 아닙니다"), 패스키, 오류 화면이면 멈추고, 2단계 인증이면 사람이 휴대폰으로 승인할 때까지 기다린다 |
| tistory-cli `src/auth/autologin.ts` (2026-10-21) | 헤드리스 자동 로그인을 **한 번만** 시도한다. 보안문자, 캡차, 2단계, 새로운 기기, 비정상 등의 문구가 보이면 멈춘다. 반복 실패는 계정 잠금 위험이 있다고 적었다 |
| postrail `docs/tistory.md` (2026-11-10) | 로그인은 일반 Chrome에서 사람이 한다. 이때는 자동화도 원격 디버깅도 붙이지 않는다. 쓰기는 헤드리스 persistent context에서 한다. 게시 중 추가 인증을 요구받으면 멈추고 쓰기를 다시 보내지 않는다 |
| kim-se-hee, jangsejong | 카카오톡 푸시 승인이 필요하므로 최초 로그인은 헤디드 브라우저에서 사람이 1회 한다. jangsejong은 "완전 무인 운영은 설계상 불가"라고 결론 냈다 |

- 티스토리나 카카오가 자동화된 게시 때문에 계정을 제재했다는 공식 사례나 이슈 보고는 찾지 못했다. 자동 발행 도구 판매 페이지의 "계정 위험" 주장은 근거가 없다.

[출처] 위 표의 각 파일, jangsejong `docs/ARCHITECTURE.md` §1.3

---

## (6) 본문 HTML이 보존되는 범위

- **실측(2026-06-15, 비공개 테스트 글)**
  - **통과**: `h1~h6`(+id), `p[data-ke-size]`, `strong/em/u/s/code`, `pre>code[class]`, `blockquote`, `ul/ol/li`, `table/thead/tbody/tr/th/td`, `figure[class]/figcaption/img[src,alt]`, `a[href,target,rel]`, `span[style]`, `div[class,data-*]`, `hr`, `iframe[src,width,height]`
  - **서버가 덧붙이는 것**
    - id 없는 헤딩에 `id="tm-h-N"`을 붙인다(목차 스크립트가 이 id를 쓴다).
    - `pre>code`에 hljs 하이라이트와 복사 버튼을 넣는다.
    - `rel="noopener"`를 `noopener noreferrer`로 바꾼다.
    - iframe에 `frameborder`와 `allowfullscreen`을 더한다.
  - **작성자 화면 저장본**에는 `<script>`와 `onclick`도 남았다. 공개 렌더에서 걸러지는지는 검증하지 않았다.
  - **마크다운은 렌더하지 않는다.** body에 "마크다운 모드" 필드도 없다.
  - 수정 화면(`/manage/newpost/{id}`)에 들어가면 글이 기본 모드(TinyMCE)로 열렸다. 글을 쓴 모드는 저장되지 않는 것으로 보인다.

  [출처] kim-se-hee `docs/api.md` §4.5
- **에디터 고유의 표기**: 블로그의 `content.css`가 이 속성들을 셀렉터로 잡으므로, 같은 속성을 붙여야 에디터로 쓴 글과 같아 보인다.

  | 요소 | 표기 |
  |---|---|
  | 문단 | `<p data-ke-size="size16">`, 빈 줄은 `<p data-ke-size="size16">&nbsp;</p>` |
  | 헤딩 | `h2/h3/h4[data-ke-size="size26/23/20"]` |
  | 인용 | `blockquote[data-ke-style="style1|style2|style3"]` (따옴표·슬라이스·박스) |
  | 표 | `table[data-ke-align="alignLeft"][data-ke-style="style1~15"]`, `style="border-collapse: collapse; width: 100%;"` |
  | 목록 | `ul[data-ke-list-type="disc|circle|square"]`, `ol[data-ke-list-type="decimal"]` |
  | 구분선 | `<hr contenteditable="false" data-ke-type="horizontalRule" data-ke-style="style1~8">` |
  | 코드 블록 | `<pre id="code_{timestamp}" class="{lang}" data-ke-language="{lang}" data-ke-type="codeblock"><code>…</code></pre>`. 공개 페이지에서는 `<code class="hljs">` 안에 하이라이트 span이 들어간다 |

  [출처] jangsejong `src/tistory_mcp/markdown.py` `_EDITOR_STYLE`·`_style_lists` (`c77a0fb`, 2026-10-27), https://github.com/greekr4/Viruagent/blob/main/config/system-prompt.md "티스토리 HTML 레퍼런스" (`697b97f`, 2026-02-13), 실제 티스토리 글 HTML을 저장한 테스트 데이터 https://github.com/boostcampwm-2022/iOS09-burstcamp/blob/develop/Firebase-Functions/functions/service/test/mockUpHTMLData/mockUpHTMLData_ThumbnailImage.js (`0fa334a`, 2023-01-31)
- **코드 하이라이트는 플러그인에 달려 있다.** `window.Config.blog.activePlugins`에 `SyntaxHighlight`(코드 문법 강조)가 있으면 본문 `pre>code`가 자동으로 하이라이트된다.
  [출처] kim-se-hee §2.2, 부록 C
- **콜아웃**: Notion 콜아웃에 대응하는 에디터 고유 블록은 찾지 못했다. 박스형 인용(`style3`)을 쓰거나, 인라인 스타일을 준 `div`(통과 목록에 있음)를 쓰는 수밖에 없다. 토글(`details/summary`)과 수식은 통과 목록에 없어서 보존되는지 모른다.
- **읽어서 비교할 때**: postrail은 저장 후 다시 읽을 때 `data-ke-size`와 `tm-h-N` 헤딩 id만 장식으로 보고 비교에서 뺀다. 코드 하이라이트와 이미지 치환 같은 다른 서버 변환 때문에 엄격한 비교는 실패할 수 있다고 적었다.
  [출처] postrail `docs/tistory.md`

---

## (7) 약관과 운영정책

- **운영 주체와 적용 약관이 바뀌었다.** 공지 "서비스 양도에 따른 개인정보 이전 및 약관 개정 안내"(2025-10-31)에 따르면 티스토리는 2025-12-01부터 주식회사 에이엑스지(AXZ) 소속이다. 적용 약관도 카카오 약관(카카오 통합서비스약관, 카카오계정 약관)에서 **Daum 약관**으로 바뀌었다. Daum 약관에 없는 티스토리 운영 세부는 티스토리 운영정책을 따른다. 로그인은 계속 카카오계정이다.
  - 지금 tistory.com 하단의 링크는 다음과 같다. '이용약관'은 Daum 서비스 이용약관이다. '운영정책'은 티스토리 운영정책이다. `/info/contract`는 '이전 이용약관'(카카오 시절, 시행 2023-12-15)이다.

  [출처] https://notice.tistory.com/2695, https://www.tistory.com/ 하단 링크([직접 관찰])
- **자동화, 매크로, 봇, 비공식 API를 직접 언급하는 조항은 없다.** Daum 서비스 이용약관(시행 2026-09-22), Daum 운영정책, 티스토리 운영정책, 이전 티스토리 이용약관을 모두 찾아봤다. 관련 있는 조항은 아래와 같다.

  | 문서 | 조항 | 내용 (요약) |
  |---|---|---|
  | Daum 서비스 이용약관 | 제12조 11호 | 회사 동의 없이 서비스나 소프트웨어를 복사·수정·배포하는 행위, 소프트웨어를 역설계하거나 소스 코드 추출을 시도하는 행위 등 서비스를 복제·분해·모방·변형하는 행위 금지 |
  | Daum 서비스 이용약관 | 제12조 22호 | 약관·운영정책 등 서비스 관련 세부지침 위반 금지 |
  | Daum 운영정책 | 3장 계정 (4) | 정상 가동을 방해·파괴하거나 그럴 수 있는 방법으로 서비스에 접근·이용하는 행위 금지 |
  | Daum 운영정책 | 3장 서비스 (19) | **동일한 내용을 반복적으로 등록하는 행위** 금지 |
  | Daum 운영정책 | 3장 서비스 (24) | "회사가 허용하지 않은 악의적인 방법"으로 서비스를 이용해 정상 운영을 방해하는 행위 금지 |
  | Daum 운영정책 | 4장 | 구체적으로 해당하지 않아도 건전한 환경에 악영향이면 제한할 수 있다. 비정상 로그인이나 위반 가능성이 있는 이용 환경·패턴이 감지되면 보호조치를 할 수 있다. 제한은 한시적 제한에서 영구 제한으로 단계적으로 간다 |
  | 티스토리 운영정책 | 2. ⑭ | 회사가 제공하는 소프트웨어를 개작하거나 리버스 엔지니어링·디컴파일·디스어셈블하는 행위 금지 |
  | 티스토리 운영정책 | 3. ② | 열거된 행위가 아니어도 건전한 서비스 환경에 악영향이면 제한할 수 있고, 반복하면 가중된다 |

  [출처] https://policy.daum.net/policy/info (공고 2026-08-31, 시행 2026-09-22), https://policy.daum.net/policy/oppolicy, https://www.tistory.com/info/policy, https://www.tistory.com/info/contract (이전 이용약관 제12조(1)⑭에도 같은 역설계 금지가 있다)
- **자동화 제재의 선례**: 공지 "[사전 안내] 댓글 자동화·유사한 문구 댓글 규제 정책 도입 안내"(2025-09-22 게시, 2025-09-29 시행)는 자동화 도구(스크립트, 봇 등)로 짧은 기간에 비정상적으로 많은 댓글을 다는 행위를 대상으로 한다. 첫 위반은 계정과 블로그에 7일 이상 이용 제한을 건다. 스크립트 수정이나 계정 돌려쓰기 같은 의도적 회피는 더 강하게 제재한다. 글 게시는 대상으로 언급하지 않는다.
  [출처] https://notice.tistory.com/2694
- **카카오계정 쪽**: 로그인 수단인 카카오계정에는 카카오 운영정책이 그대로 적용된다. 카카오 운영정책에도 비정상 로그인·이용 패턴 보호조치와 "회사가 허용하지 않은 악의적인 방법" 금지 조항이 있다.
  [출처] https://www.kakao.com/policy/oppolicy (3장 ② (23), 4장)
- **판단**: 본인 블로그에 사람이 확인한 글을 하루 한두 편 올리는 것을 직접 금지하는 문장은 없다. 그러나 다음 세 가지가 각각 위 조항으로 해석될 여지가 있다. 에디터의 내부 요청을 분석해 직접 부르는 것은 '역설계', '회사가 허용하지 않은 방법'으로 볼 수 있다. 로그인 자동화는 '비정상 로그인·이용 패턴'으로 볼 수 있다. 재시도로 생긴 중복 글은 '동일 내용 반복 등록'이 될 수 있다. 공식적으로 허용된 경로는 없고, Open API 종료 공지가 안내한 길은 "에디터로 직접 관리"뿐이다.

---

## 확인 못 함

| 항목 | 이유 / 확인 방법 |
|---|---|
| `TSSESSION` 수명을 정하는 규칙(절대 시간인지, 마지막 호출 뒤 유휴 시간인지) | 실측은 1시간 남짓부터 5시간 가까이까지 흩어져 있다. 같은 프로필에서 호출 간격을 바꿔 가며 측정해야 한다. |
| 카카오 세션이 살아 있을 때 사람 없이 티스토리 세션을 다시 받을 수 있는지 | 오픈소스 주석의 주장(openchrome, "계속하기" 자동 클릭)만 있다. 카카오 '로그인 상태 유지'와 '이 브라우저 기억'을 켠 전용 프로필로 `TSSESSION` 만료 뒤 `/manage` 재진입을 시험해야 한다. |
| '이 브라우저에서 2단계 인증 사용 안 함'의 유효 기간 | 고객센터 문서에 없다. 체크박스의 존재는 오픈소스 선택자로만 확인했다. |
| 헤드리스·자동화 브라우저를 실제로 탐지하는지, 얼마나 자주 캡차나 추가 인증이 뜨는지 | 탐지 보고는 한 저장소의 주석뿐이다. 감지 문구를 처리하는 코드는 여러 곳에 있지만 빈도 데이터는 없다. |
| `recaptchaValue`가 필요해지는 조건 | 모든 구현이 빈 문자열을 보낸다. 에디터 번들은 로그인해야 받을 수 있어 확인하지 못했다. |
| 발행 403의 의미 | 구현마다 발행 한도, 세션 만료, 추가 인증으로 다르게 해석한다. 공식 설명이 없다. |
| 현재 하루 공개 발행 한도 | 공식 문서는 2018년 "제한 방침"뿐이다. 15/30/5개는 블로그 주장이다. |
| 대표 이미지 `thumbnail` 필드의 정확한 형식 | 두 구현이 `kage@{key}/{filename}`(서명 없음)을 쓰지만 실측 기록이 없다. |
| 홈주제를 발행 body의 어느 필드로 보내는지 | `viewChannels` 목록만 확인됐다. |
| `attachments`에 등록한 이미지가 장기간 보존되는지 | 공개 렌더에서 월말 만료로 다시 서명되는 것은 직접 관찰했다(2025-09 글 포함). 보존 정책은 공개되지 않았다. |
| 2027년부터 이미지 게시 제한 조치가 업로드 응답이나 발행 시점에 주는 영향 | 공지 2702는 계도 기간만 밝혔다. |
| attach.json의 파일 크기 상한 | 공지 2709는 "변환 후 20MB"만 적었다. 스킨 파일은 총 20MB 한도다. |
| 공개 렌더에서 `<script>`·`onclick`이 걸러지는지 | 작성자 화면 저장본에는 남는다는 관찰만 있다. |
| 나중에 사람이 에디터(TinyMCE 기본 모드)로 열어 저장하면 Ferry가 넣은 HTML이 바뀌는지 | 수정 화면이 기본 모드로 열린다는 관찰만 있다. |
| 토글(`details/summary`), 수식, 각주 같은 Notion 블록이 보존되는지 | 통과 목록에 없다. 비공개 테스트 글로 확인해야 한다. |
| `__T_`, `TOP-XSRF-TOKEN` 쿠키의 역할과, 카카오 도메인 쿠키가 필요한 엔드포인트가 있는지 | 한 저장소의 언급과 다른 저장소의 주석뿐이다. 캡처된 발행 요청에는 XSRF 헤더가 없다. |
| 두 기기에서 같은 계정으로 로그인하면 이전 세션이 끊기는지 | jangsejong도 미확인으로 남겼다. |
| 내부 엔드포인트 사용에 대한 운영사의 입장 | 약관에 명문이 없다. 고객센터에 문의해야 알 수 있다. |

---

## Ferry 설계에 주는 함의

### 세 가지 방식을 가르는 사실

| | (a) Ferry가 저장된 로그인 세션으로 헤드리스 브라우저를 돌린다 | (b) Ferry가 세션 쿠키로 에디터 내부 엔드포인트를 부른다 | (c) AI 어시스턴트가 주인이 이미 로그인한 브라우저를 조작한다 |
|---|---|---|---|
| 쓰기 자체 | 화면 조작은 CodeMirror의 React 상태 함정, 대화상자, 선택자 변경에 약하다. 같은 프로필에서 `context.request`로 내부 API를 부르면 (b)와 같아진다(postrail) | 생성·수정·삭제·이미지가 모두 된다. 2026-03~11에 갱신된 오픈소스 여섯 곳이 쓴다. CSRF 토큰이 없다 | 화면 조작이면 (a)와 같은 함정이 있다. 페이지 안에서 같은 출처로 내부 API를 fetch할 수도 있다 |
| 로그인 | 사람이 한 번 로그인한 전용 프로필이 필요하다. 카카오 '로그인 상태 유지'(최대 1달, 30일 미방문 시 해제)와 '이 브라우저 기억'이 있으면 사람 없이 세션을 다시 받을 *가능성*이 있다(미검증). 헤드리스 탐지 보고 1건, 캡차·패스키가 뜨면 멈춰야 한다 | 쿠키만 들고 있으면 `TSSESSION`이 몇 시간 안에 만료된다. 혼자서는 세션을 다시 만들 수 없다 | 주인의 실제 브라우저라 카카오 세션과 기기 인증이 이미 있다. 새 기기 인증을 가장 덜 겪는다 |
| 부탁한 뒤 손이 안 가는가 (ADR 0009) | 프로필의 카카오 세션이 살아 있고 재로그인이 자동으로 될 때만 그렇다(미검증) | 마지막 로그인 뒤 몇 시간 안에 부탁할 때만 그렇다 | 부탁할 때 채팅은 열려 있지만, 주인 Chrome이 켜져 있고 AI가 그 브라우저를 조작할 수 있어야 한다 |
| 기존 결정과의 관계 | ADR 0007·0010과 맞다. Mac에서 도는 로컬 서버라 전용 Chrome 프로필을 둘 수 있다 | ADR 0007·0010·0011과 맞다 | 나르기를 AI가 맡게 되어 ADR 0001·0007, 그리고 "Claude는 부탁만 전한다"는 ADR 0010과 정면으로 어긋난다 |

### 권하는 구성

- **쓰기는 (b) 내부 엔드포인트로 한다.** 유저 스토리와 ADR 0007의 "브라우저로 글쓰기 화면을 조작한다"는 이번 조사로 보면 덜 안정적인 경로다. 화면 조작은 빈 본문 발행(CodeMirror 함정), 이어쓰기 confirm, 선택자 변경으로 깨진다. 오픈소스 대부분도 화면 조작에서 내부 엔드포인트로 옮겼다. 이 결정을 ADR로 다시 정리할 근거가 된다.
- **진짜 병목은 로그인이다.** `TSSESSION`이 시간 단위라서, broco가 "날라 줘"라고 부탁하는 시점에는 지난 로그인 세션이 대개 끊겨 있다. ADR 0009는 '완전 자동화'를 "부탁한 다음부터 손으로 할 일이 없다"로 정의했다. 그러니 이 정의를 지킬 수 있는지는 사람 없이 세션을 다시 받을 수 있는지에 달려 있다. 선택지는 두 가지다.
  1. **나르기 직전에 세션을 확인한다.** `GET /manage/category.json`처럼 해가 없는 호출로 확인하고, 만료됐으면 MCP 응답으로 "티스토리 다시 로그인"을 안내한다. LinkedIn 60일 재인증을 안내하던 것과 같은 모양이다. broco는 부탁하는 순간 채팅에 있으므로 요청은 할 수 있다. 하지만 이것은 ADR 0009의 정의를 깨는 손 작업이므로 폴백으로만 둔다.
  2. **전용 Chrome 프로필로 세션을 자동 갱신한다.** 첫 로그인은 사람이 헤디드로 한다. 이때 '로그인 상태 유지'와 '이 브라우저 기억'을 켠다. 그 뒤로는 만료될 때 그 프로필로 티스토리 로그인 흐름만 다시 밟아 `TSSESSION`을 받고, 쓰기는 (b)로 한다. 이것이 (a)를 "세션 갱신 수단"으로만 쓰는 조합이다. 될 가능성은 있지만 아무도 검증하지 않았으므로 **프로토타입으로 먼저 확인한다.** 캡차, 패스키, 2단계 인증 화면이 나오면 우회하지 않고 1번으로 떨어진다.
  - broco가 평소 쓰는 Chrome 기본 프로필에 붙어 그 세션을 쓰는 방법은 기대하기 어렵다. 최근 Chrome·Edge는 기본 프로필에서 원격 디버깅을 막을 수 있어서 `--user-data-dir`로 전용 프로필을 따로 두라고 안내된다(jangsejong `docs/TROUBLESHOOTING.md` §1.3). viruagent-cli도 같은 이유로 전용 프로필을 쓰고, macOS에서 Chrome 쿠키 DB를 복호화해 꺼내는 경로가 실패해 CDP 폴백을 따로 넣었다(greekr4/viruagent-cli PR #1).
  - 어느 쪽이든 **Ferry는 카카오 비밀번호를 저장하지 않는다.** 몇몇 오픈소스가 ID/PW를 환경변수로 받아 자동 입력하지만, 이 방식은 비정상 로그인 보호조치와 계정 잠금 위험을 키운다.
- **ADR 0009가 말하는 완전 자동화는 현재 근거로는 보장할 수 없다.** 첫 로그인과, 카카오 세션이 끊긴 뒤의 로그인에는 카카오톡 푸시 승인이 필요하다. 카카오 세션도 길어야 1달이다(30일 미방문 시 해제). 2번이 검증되면 "한 달에 한 번쯤 사람이 로그인" 수준까지 줄일 수 있다. 검증되지 않으면 "부탁할 때마다 거의 매번 로그인"이 된다.

### 구현 세부

- **멱등성**: POST는 멱등이 아니다. 나르기 기록에 "티스토리 시도 중(pending)"을 요청 **전에** 남긴다. 응답의 `entryUrl`에서 글 번호를 바로 기록한다. 타임아웃이나 이상 응답이 오면 자동으로 재시도하지 않고, `posts.json`에서 같은 제목의 글이 생겼는지 확인한 뒤에만 다시 보낸다. 중복 글은 Daum 운영정책 3장 (19)에도 걸린다. 유저 스토리의 "이미 나른 도착지에는 두 번 올리지 않는다"를 이 규칙으로 지킨다.
- **이미지 파이프라인**: 아래 순서를 한 나르기 안에서 끝낸다.
  1. Notion에서 내려받는다(1시간 안).
  2. 실제 형식을 검사하고 바꾼다. SVG·HEIC 등은 막히고, 변환 후 20MB를 넘으면 안 된다.
  3. 픽셀 크기를 읽는다.
  4. `attach.json`에 올린다.
  5. `kageRef`를 만든다(`&` → `&amp;`).
  6. 본문 치환자와 `attachments[]`에 같은 문자열을 넣는다.

  저장하는 것은 `kageRef`와 원본 Notion 블록 id다. 서명 URL은 월말에 만료되므로 저장하지 않는다.
- **수정**: 나르기 기록에 티스토리 글 번호, `slogan`, `category`, `tag`, `attachments` 전체 목록, 첫 발행 시각을 남긴다. 수정할 때는 이 값들로 full body PUT을 보낸다. 발행일을 지키려면 `published`에 `0`이나 원래 시각을 넣는다. 보내기 전에 `/manage/newpost/{id}`의 `window.Config`를 읽어 broco가 티스토리에서 직접 고친 흔적이 있는지 확인한다(postrail 방식).
- **HTML 변환기**: Notion 블록을 에디터 표기(`data-ke-*`)의 HTML로 바꾼다.
  - 코드 블록은 `pre[data-ke-type="codeblock"][data-ke-language]>code`로 만들고, 하이라이트 span은 넣지 않는다. 서버와 플러그인이 하이라이트를 한다.
  - 콜아웃은 `blockquote[data-ke-style="style3"]`나 인라인 스타일 `div`로 만든다. 무엇으로 할지는 정해야 한다.
  - 토글, 수식, 각주는 비공개 테스트 글로 확인한 뒤에 정한다.
  - 마크다운을 그대로 보내지 않는다.
- **오류 분류**
  - 302→로그인, 401, 로그인 HTML: 세션 만료로 보고 재로그인을 안내한다.
  - 403: 원인 불명으로 보고 자동 재시도도 비공개 폴백도 하지 않는다. 사람에게 보고한다.
  - 그 밖의 4xx/5xx: 실패로 기록하되, 글이 이미 생겼을 수 있다고 함께 알린다.
- **발행량**: 개인 블로그에서 하루 1~2편이면 블로그에 도는 한도(15/5)보다 훨씬 적다. 그래도 최소 간격과 일일 상한을 설정으로 둔다. jangsejong 기본값은 60초, 20건이다.
- **공개 단계**: ADR 0009에 따라 부탁이 곧 확인이므로 바로 공개(`visibility:20`)로 올리면 된다. 비공개로 먼저 올리고 PUT으로 공개로 바꾸는 2단계도 기술적으로는 가능하다. 다만 공개로 바꿀 때 `published:1`을 보내면 발행일이 그 시각이 된다.
- **변경 대비**: 내부 엔드포인트 지식은 Ferry의 티스토리 어댑터 한 곳에만 둔다. 동작을 점검하는 읽기 전용 명령을 둔다. 2026-11-26 업로드 형식 변경처럼 티스토리 공지(https://notice.tistory.com/rss)가 어댑터에 영향을 주므로, 공지를 가끔 확인하는 것을 운영 항목에 넣는다.
- **구현 언어**: (b)는 Rust의 HTTP 클라이언트(reqwest 등)만으로 충분하다. 세션 자동 갱신(권하는 구성 2번)을 하려면 Chrome을 띄우는 도구(Playwright나 CDP 라이브러리)가 추가 의존성으로 붙는다. 그래서 1번(사람이 다시 로그인)으로 시작하고, 프로토타입으로 2번을 검증한 뒤에 붙이는 순서가 비용이 적다.

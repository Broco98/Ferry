# 외부 API 제약 조사: LinkedIn · Threads · rmcp

- 조사 날짜: **2026-11-14** (아래 모든 출처의 접속일도 같다)
- 범위: Ferry 코어 설계를 좌우하는 외부 제약. 근거는 1차 출처만 썼다(공식 개발자 문서, 공식 저장소 소스/README, crates.io, docs.rs, 공식 changelog).
- 표기: 각 답 끝의 `[출처]`가 근거다. Microsoft Learn 페이지는 문서 메타데이터의 `updated_at`을, GitHub는 커밋/태그를 함께 적었다.

## 설계에 바로 영향을 주는 사실 (요약)

1. **LinkedIn 게시는 `POST https://api.linkedin.com/rest/posts`**를 쓰고 `Linkedin-Version: YYYYMM`과 `X-Restli-Protocol-Version: 2.0.0` 헤더가 필수다. 최신 버전은 `202610`이고, `202511`은 **2026-11-16에 sunset**된다. 버전마다 최소 1년간 지원된다. 따라서 버전 값은 설정으로 빼고 적어도 1년에 한 번은 올려야 한다.
2. **LinkedIn 셀프서브 앱은 refresh token을 받지 못한다.** programmatic refresh token은 승인된 MDP 파트너 전용이다. access token은 60일짜리이므로 **60일마다 재인증해야 한다.**
3. **LinkedIn Posts API는 링크를 스크래핑하지 않는다.** article 카드의 `title`(필수)과 `description`은 Ferry가 직접 채워야 한다. `thumbnail`을 넣으려면 Images API로 이미지를 올려 받은 `urn:li:image:…`를 넣어야 한다.
4. **LinkedIn `commentary`는 `little` 포맷이다.** 예약 문자 `| { } @ [ ] ( ) < > # \ * _ ~`는 쓰이지 않는 자리에 있어도 전부 백슬래시로 이스케이프해야 한다. Posts API 문서에는 길이 상한이 없다. 레거시 UGC 문서에 적힌 3,000자가 유일한 수치다.
5. **Threads 본문은 500자까지다.** 이모지는 UTF-8 바이트 수로 센다. 링크가 5개를 넘으면 컨테이너를 만드는 단계에서 실패한다. 긴 글은 두 가지로 처리할 수 있다. 하나는 `reply_to_id`로 내 글에 답글을 이어 붙이는 체인이고(`threads_manage_replies` 필요), 다른 하나는 `text_attachment`(최대 10,000자)다.
6. **Threads 토큰은 단기 1시간, 장기 60일이다.** 장기 토큰은 발급 후 24시간이 지나야 refresh할 수 있고, 60일 안에 refresh하지 않으면 만료된다. 권한 grant 자체는 **90일**이다. refresh로 grant가 연장되는 것은 **공개 프로필뿐**이고, 비공개 프로필은 90일마다 다시 동의해야 한다.
7. **Threads redirect URI는 HTTPS만 되고 `localhost`는 안 된다**(공식 샘플 앱 README 기준). 로컬 개발에는 hosts 파일에 매핑한 도메인과 자체 인증서(mkcert)가 필요하다. LinkedIn은 공식 문서가 HTTPS를 요구하는데, 공식 샘플 문서는 `http://localhost:8080/login`을 등록하라고 해서 서로 충돌한다.
8. **rmcp 최신은 3.10.0(2026-11-12)이다.** MCP `2026-07-28`(현재 spec)을 기본으로 하면서 `2025-11-25` 이하의 `initialize` 기반 클라이언트와도 호환된다. stdio 서버에는 `server`, `macros`(둘 다 default), `transport-io` feature와 tokio 런타임이 필요하다. tool은 `#[tool_router(server_handler)]`와 `#[tool]`로 정의한다.

---

## (1) LinkedIn: 개인 회원 명의로 글 올리기

### 1.1 권장 엔드포인트와 필수 헤더

- **권장 엔드포인트는 Posts API `POST https://api.linkedin.com/rest/posts`다.** Posts API 문서는 이 API가 `ugcPosts` API를 대체한다고 명시한다. `ugcPosts` 문서 제목도 이제 "UGC Post API (Legacy)"이고, 조직이든 회원이든 게시에는 Posts API를 쓰라고 안내한다. Migrations 표에도 `ugcPosts` 등을 Content API로 대체한다는 항목(2023-06-30)이 있다.
  [출처] https://learn.microsoft.com/en-us/linkedin/marketing/community-management/shares/posts-api (updated 2026-05-13), https://learn.microsoft.com/en-us/linkedin/marketing/community-management/shares/ugc-post-api (updated 2025-09-17), https://learn.microsoft.com/en-us/linkedin/marketing/integrations/migrations#api-migration-status
- **1차 출처 충돌.** consumer 쪽 "Share on LinkedIn" 문서(ms.date 2021-02-05, updated 2023-12-14)는 아직 `POST https://api.linkedin.com/v2/ugcPosts`만 설명하고, 헤더도 `X-Restli-Protocol-Version: 2.0.0`만 요구한다. Posts API 문서가 더 최신이므로 **Posts API를 따른다.**
  [출처] https://learn.microsoft.com/en-us/linkedin/consumer/integrations/self-serve/share-on-linkedin#creating-a-share-on-linkedin
- **필수 헤더**
  - `Authorization: Bearer {token}`
  - `Linkedin-Version: {YYYYMM}`: 모든 API에 필수다. 헤더가 없으면 에러를 반환한다. "최신 버전 자동 적용"은 없고, sunset된 버전을 보내도 에러가 난다.
  - `X-Restli-Protocol-Version: 2.0.0`: 모든 API에 필수다.
  - `Content-Type: application/json`(생성 요청)
  - 참고로 문서는 헤더 이름을 `Linkedin-Version`으로 적는다(HTTP 헤더는 대소문자를 구분하지 않는다).

  [출처] posts-api 상단 Note, https://learn.microsoft.com/en-us/linkedin/marketing/versioning#no-unversioned-calls (updated 2026-10-14)
- **현재 지원 버전 범위(2026-11-14 기준)**
  - Latest: **`202610`** (October 2026). recent-changes 페이지(updated 2026-11-11)에도 202610이 "(Latest)"로 표시돼 있고, 202611 섹션은 아직 없다.
  - Active: `202511`(sunset **2026-11-16**), `202601`(sunset 2027-01-15)부터 `202610`(sunset 2027-10-15)까지. 표에 `202512`는 없다.
  - Deprecated: `202510` 이하.
  - 정책: 버전은 매달 나오고 최소 1년간 지원된다.

  [출처] https://learn.microsoft.com/en-us/linkedin/marketing/versioning#latest-version, https://learn.microsoft.com/en-us/linkedin/marketing/integrations/migrations#api-migration-status (updated 2026-10-14), https://learn.microsoft.com/en-us/linkedin/marketing/integrations/recent-changes
- **필수 필드와 응답**
  - 필수 필드: `author`, `commentary`, `visibility`(`PUBLIC`/`CONNECTIONS`/`LOGGED_IN`/`CONTAINER`), `distribution`(`feedDistribution: MAIN_FEED` 등), `lifecycleState`(생성할 때는 `PUBLISHED`만 허용)
  - 성공하면 `201`이 오고, `x-restli-id` 응답 헤더에 `urn:li:share:…` 또는 `urn:li:ugcPost:…`가 담긴다.

  [출처] https://learn.microsoft.com/en-us/linkedin/marketing/community-management/shares/post-api-schema (updated 2026-04-30), posts-api#post-creation-response

### 1.2 셀프서브 product·scope와 심사 여부

- 아래 permission은 "Open Permissions (Consumer)"다. 모든 개발자가 Developer Portal의 Products 탭에서 **승인 없이 self-service로** 추가할 수 있다. 문서는 Open Permissions만 특별 승인 없이 쓸 수 있다고 밝힌다.
  - `Sign in with LinkedIn using OpenID Connect`: `profile`, `email`(그리고 OIDC용 `openid`)
  - `Share on LinkedIn`: `w_member_social`

  [출처] https://learn.microsoft.com/en-us/linkedin/shared/authentication/getting-access#open-permissions-consumer (updated 2026-06-03), https://learn.microsoft.com/en-us/linkedin/consumer/integrations/self-serve/sign-in-with-linkedin-v2 (updated 2024-08-08)
- **심사는 필요 없다.** Ferry가 요청할 scope는 `openid profile w_member_social`이다. scope를 여러 개 요청하면 사용자는 전부 동의하거나 전부 거절해야 하고, 일부만 고를 수는 없다.
  [출처] https://learn.microsoft.com/en-us/linkedin/shared/authentication/authorization-code-flow
- **주의**
  - `r_member_social`(회원 글 조회)은 restricted라서 승인된 사용자만 받을 수 있다. 그래서 내 글 목록을 API로 다시 읽어 올 수 없다.
  - `w_member_social`은 `/rest/images`에 대해 쓰기만 된다. versioned gateway에서 image를 GET할 수 없다.
  - 이미 동의받은 scope와 다른 scope를 요청하면 **이전 access token이 모두 무효화된다.**

  [출처] posts-api#permissions, https://learn.microsoft.com/en-us/linkedin/marketing/community-management/shares/images-api#permissions (updated 2026-06-24), authorization-code-flow의 "Access Token Scopes and Lifetime" Note

### 1.3 author URN(`urn:li:person:…`) 얻는 법

- Post 스키마는 `author`를 `urn:li:person:{id}` 형식으로 넣으라고 하고, `id`는 "Retrieve Current Member's Profile API"(`GET /v2/me`)로 얻으라고 안내한다. 그런데 `/v2/me`에는 `r_liteprofile`이나 `r_basicprofile`이 필요하고, 둘 다 현재 Open Permissions 목록에 없다. 즉 셀프서브 앱은 이 경로를 쓸 수 없다.
  [출처] post-api-schema(`author` 행), https://learn.microsoft.com/en-us/linkedin/shared/integrations/people/profile-api#retrieve-current-members-profile (updated 2026-04-30)
- **셀프서브 경로는 OIDC의 `sub`다.** "Share on LinkedIn" 문서는 `author`에 들어갈 Person URN을 얻는 방법으로 OIDC 문서를 가리킨다. OIDC로는 두 가지 방법이 있다.
  - ID Token(JWT)의 `sub` claim을 읽는다.
  - `GET https://api.linkedin.com/v2/userinfo`(Bearer access token)를 호출해 응답의 `sub`를 읽는다.

  따라서 `author = "urn:li:person:" + sub`다.
  [출처] share-on-linkedin(Request Body Schema의 `author` 행), sign-in-with-linkedin-v2(ID Token Payload, userinfo 응답 스키마)
- 한계도 있다. "`sub` == person ID"라고 한 문장으로 못 박은 공식 문서는 찾지 못했다. 위 두 문서를 연결해서 내린 결론이다. 또 member ID는 앱마다 다르다(discovery 문서의 `subject_types_supported: pairwise`, Profile API의 "앱 컨텍스트에서만 고유"). 따라서 `sub`는 LinkedIn 앱별로 저장해야 한다.
  [출처] https://www.linkedin.com/oauth/.well-known/openid-configuration (sign-in-with-linkedin-v2에 인용됨), profile-api#person-id

### 1.4 링크(article) 첨부 방식

- **`content.article` 필드**

  | 필드 | 타입 | 필수 | 제약 |
  |---|---|---|---|
  | `source` | URL | 필수 | 기사 URL |
  | `title` | string | 필수 | 400자 미만 |
  | `description` | string | 선택 | 4,086자 미만 |
  | `thumbnail` | `urn:li:image:…` | 선택 | Images API로 업로드한 URN |
  | `thumbnailAltText` | string | 선택 | 4,086자 미만 |

  [출처] https://learn.microsoft.com/en-us/linkedin/marketing/integrations/ads/advertising-targeting/version/article-ads-integrations#schema (updated 2025-10-16). 이 "Article Post API" 섹션은 비스폰서(organic) article 글에도 적용된다고 밝힌다.
- **링크 미리보기는 자동으로 생성되지 않는다.** Posts API와 Article Post API는 article 글을 만들 때 URL을 스크래핑하지 않는다. 대신 API 파트너가 thumbnail, title, description을 직접 넣어야 한다. thumbnail을 넣으려면 Images API로 올려서 ImageUrn을 써야 한다.
  [출처] posts-api#article-post-creation-sample-request, article-ads-integrations#article-post-api
- **썸네일 업로드 절차(필요할 때만)**
  1. `POST https://api.linkedin.com/rest/images?action=initializeUpload`를 보낸다. 본문은 `{"initializeUploadRequest":{"owner":"urn:li:person:{id}"}}`이다. 응답으로 `uploadUrl`과 `image`(URN)를 받는다. owner가 회원이면 호출자와 owner가 같아야 하고, `w_member_social`로 호출할 수 있다.
  2. `uploadUrl`에 이미지 바이너리를 **PUT**으로 올린다. 이미지 업로드에는 `Authorization` 헤더가 필요하다. Images API 문서가 이 단계를 Assets API의 "Upload the Image"로 링크한다.
  3. 받은 URN을 `content.article.thumbnail`에 넣는다.
  - 제약: JPG/GIF/PNG만 되고 36,152,320 픽셀 미만이어야 한다. Images API는 `SYNCHRONOUS_UPLOAD`를 지원하지 않는다.

  [출처] images-api#uploading-an-image, https://learn.microsoft.com/en-us/linkedin/marketing/community-management/shares/vector-asset-api#upload-the-image (updated 2026-01-28)
- **회원 명의 article 요청 예시.** 아래는 문서의 organization 예시에서 `author`만 person으로 바꿔 구성한 것이다.

  ```http
  POST https://api.linkedin.com/rest/posts
  Authorization: Bearer {token}
  Linkedin-Version: 202610
  X-Restli-Protocol-Version: 2.0.0
  Content-Type: application/json

  {
    "author": "urn:li:person:{sub}",
    "commentary": "새 글을 올렸습니다",
    "visibility": "PUBLIC",
    "distribution": { "feedDistribution": "MAIN_FEED", "targetEntities": [], "thirdPartyDistributionChannels": [] },
    "content": { "article": { "source": "https://blog.example/post", "title": "글 제목", "description": "요약", "thumbnail": "urn:li:image:…" } },
    "lifecycleState": "PUBLISHED",
    "isReshareDisabledByAuthor": false
  }
  ```

### 1.5 본문(commentary) 글자 수 제한

- **Posts API**: 스키마는 `commentary`를 "`little` text, required"라고만 적고 **최대 길이는 적지 않는다.** 에러 표에 `FIELD_LENGTH_TOO_LONG`(commentary 등)이 있으니 상한은 존재한다.
  [출처] post-api-schema, posts-api#api-error-details
- **레거시 UGC Post API**: UGC Post 텍스트는 **최대 3,000자**라고 명시한다.
  [출처] ugc-post-api#create-ugc-posts
- **`little` 포맷 이스케이프**: 다음 예약 문자는 요소나 템플릿으로 쓰이지 않는 자리에 있어도 백슬래시로 이스케이프해야 한다.
  `|` `{` `}` `@` `[` `]` `(` `)` `<` `>` `#` `\` `*` `_` `~`
  해시태그는 `#tag`로 쓰거나 `{hashtag|\#|tag}` 템플릿으로 쓰고, 멘션은 `@[이름](urn:li:person:…)`으로 쓴다.
  [출처] https://learn.microsoft.com/en-us/linkedin/marketing/community-management/shares/little-text-format#text (updated 2025-10-16)

### 1.6 access token 수명과 refresh token

- **access token**: "현재" 모든 access token의 수명은 60일이다(`expires_in`). 길이는 약 500자이므로 1,000자까지 저장할 수 있게 하라고 권장한다. authorization code는 30분 동안 유효하다.
  [출처] authorization-code-flow#step-3-exchange-authorization-code-for-an-access-token (updated 2026-05-15)
- **refresh token**: programmatic refresh token은 한정된 파트너에게만 제공되고, 다른 문서에서는 "승인된 MDP 파트너 전체"라고 표현한다. 받는 앱 기준으로 refresh token은 365일 고정 TTL이고 refresh해도 TTL이 다시 늘지 않는다. **셀프서브 앱(Share on LinkedIn + OIDC)은 refresh token을 받지 못한다.**
  [출처] authorization-code-flow#step-5-refresh-access-token, https://learn.microsoft.com/en-us/linkedin/shared/authentication/programmatic-refresh-tokens (updated 2025-10-08)
- **결론: 60일마다 재인증해야 한다.** 다만 "refresh" 문단에 따르면, 회원이 linkedin.com에 로그인해 있고 기존 토큰이 아직 만료되지 않았으면 authorization 흐름을 다시 돌려도 동의 화면 없이 바로 redirect된다. 만료 전에 미리 재인증하면 사용자 부담이 줄어든다.
  [출처] authorization-code-flow#step-5-refresh-access-token

### 1.7 redirect URI 규칙

- **최신 공식 문서**(authorization-code-flow, updated 2026-05-15)
  - 콜백 URL을 HTTPS로 추가하라고 지시한다.
  - URL은 절대 URL이어야 한다.
  - 쿼리 파라미터는 무시된다.
  - `#`를 넣을 수 없다.
  - `redirect_uri`는 앱에 등록한 Redirect URL 가운데 하나와 일치해야 한다.

  보안 가이드도 OAuth 요청은 HTTPS로 보내고 redirect 대상 URL은 보안 서버에 두라고 권한다.
  [출처] authorization-code-flow#step-1-configure-your-application, https://learn.microsoft.com/en-us/linkedin/shared/api-guide/best-practices/secure-applications#secure-apis (updated 2025-09-03)
- **충돌하는 1차 출처**: 공식 OAuth 샘플 앱 문서(updated 2025-02-24)는 Authorized Redirect URLs에 **`http://localhost:8080/login`을 추가하라고** 안내한다.
  [출처] https://learn.microsoft.com/en-us/linkedin/shared/authentication/sample-applications#prerequisites
- **판단**: 최신 문서는 HTTPS를 말하지만, 공식 샘플은 http localhost를 등록하게 한다. 그래서 `http://localhost`가 실제로 허용될 가능성은 높다. 그러나 현재 포털이 받아 주는지는 직접 확인하지 못했다(아래 "확인 못 함" 참고).

### 1.8 회원 게시 rate limit

- **최신 문서**(rate-limits, updated 2025-08-20)
  - 한도는 애플리케이션 일일 한도와 회원(앱별) 일일 한도 두 가지다.
  - 매일 UTC 자정에 초기화된다.
  - 한도를 넘으면 429를 반환한다.
  - 표준 한도는 문서에 공개하지 않는다. Developer Portal의 Analytics 탭에서 확인해야 하고, 그 엔드포인트를 당일 한 번 이상 호출해야 표시된다.

  [출처] https://learn.microsoft.com/en-us/linkedin/shared/api-guide/concepts/rate-limits
- **구 문서**(Share on LinkedIn, updated 2023-12-14): Member **150 requests/day**, Application 100,000 requests/day(UTC 기준).
  [출처] share-on-linkedin#rate-limits
- **판단**: 숫자는 구 문서에만 있고, 최신 문서는 "비공개, 포털에서 확인"이라고 한다. 개인 블로그 신디케이션에는 150/day로도 충분하지만, 정확한 값은 포털 Analytics에서 확인해야 한다.

---

## (2) Threads API: 글 올리기

참고: Meta 문서는 `developers.facebook.com/documentation/threads/<path>`(사람용)와 같은 경로의 `.md`(마크다운 원문)로 제공된다. 이번에는 `.md` 원문을 직접 읽었다. 문서 인덱스는 https://developers.facebook.com/documentation/threads/llms.txt 에 있다.

### 2.1 컨테이너 생성 → 게시 2단계 흐름

1. `POST https://graph.threads.com/v1.0/{threads-user-id}/threads`를 `media_type=TEXT`, `text=...`로 호출하면 `{"id": "<container id>"}`가 돌아온다.
2. `POST https://graph.threads.com/v1.0/{threads-user-id}/threads_publish`를 `creation_id=<container id>`로 호출하면 `{"id": "<media id>"}`가 돌아온다.

세부 사항은 다음과 같다.

- 단일 글의 `media_type`은 `TEXT`, `IMAGE`, `VIDEO` 가운데 하나다(`CAROUSEL`은 별도 흐름). **텍스트 전용 글은 `media_type=TEXT`이고, 이때 `text`가 필수다.**
- 게시 전에 약 30초 기다리라고 권장한다. 컨테이너 상태는 `GET /{container-id}?fields=status,error_message`로 확인한다. 상태값은 `EXPIRED`(24시간 안에 게시하지 않음), `ERROR`, `FINISHED`, `IN_PROGRESS`, `PUBLISHED`다. 조회는 1분에 한 번, 최대 5분까지 하라고 권한다.
- `auto_publish_text=true`를 주면 텍스트 글은 컨테이너를 만드는 순간 바로 게시되어 2단계를 건너뛸 수 있다. 2025-06-04 changelog에서 추가된 기능이다.
- 도메인은 `graph.threads.com`과 `graph.threads.net` 둘 다 된다. 문서 예시는 `v1.0`을 쓰고, 경로에 `me`를 써도 된다(예: `/v1.0/me/threads`).

[출처] https://developers.facebook.com/documentation/threads/posts#single-thread-posts, https://developers.facebook.com/documentation/threads/reference/publishing (`auto_publish_text`), https://developers.facebook.com/documentation/threads/troubleshooting#publishing-does-not-return-a-media-id, https://developers.facebook.com/documentation/threads/overview, https://developers.facebook.com/documentation/threads/changelog

### 2.2 필요 권한과 앱 심사 여부

- **권한**
  - `threads_basic`: 모든 엔드포인트에 필요하고 use case에서 제거할 수 없다.
  - `threads_content_publish`: 게시 엔드포인트에 필요하다.
  - `threads_manage_replies`: `reply_to_id`로 답글을 만들거나 reply 엔드포인트에 POST할 때 필요하다.
- **심사**: `threads_content_publish`에 advanced access 승인이 없으면 **앱의 Threads Tester 계정 명의로만 게시할 수 있다.** Threads Tester는 언제든 앱에 권한을 줄 수 있다. 역할이 없는 일반 사용자에게 권한을 받으려면 App Review를 통과하고 앱을 publish해야 한다.
  - → **본인 계정만 쓴다면 테스터 등록으로 충분하고 심사는 필요 없다.**
- **테스터 등록 절차**
  1. App Dashboard → App roles → Roles → Add People → **Threads Tester**를 선택해 초대한다.
  2. 본인이 Threads 웹 또는 앱의 Account Settings → **Website permissions**에서 초대를 수락한다.
- 앱을 만들 때는 "Access the Threads API" use case를 고른다. API 호출에는 일반 app ID가 아니라 **Threads app ID/secret**을 쓴다.

[출처] https://developers.facebook.com/documentation/threads/get-started#threads-testers, https://developers.facebook.com/documentation/threads/posts#permissions, https://developers.facebook.com/documentation/threads/get-started/create-an-app

### 2.3 텍스트 글자 수 제한

- **500자다.** 이모지는 UTF-8 바이트 수로 센다(문서는 grapheme-splitter를 링크한다).
  [출처] posts#single-thread-posts의 Limitations, overview의 "Other limitations"
- **긴 글 대안 `text_attachment`**: 텍스트 전용 글이나 답글에 최대 **10,000자**의 `plaintext`와 링크 1개(`link_attachment_url`), 스타일(bold/italic/highlight/underline/strikethrough)을 붙일 수 있다. 제약은 다음과 같다.
  - poll이 있는 글에는 붙일 수 없다.
  - 본문 글에 이미 `link_attachment`가 있으면 text attachment에 링크를 넣을 수 없다.
  - 2025-10-03에 추가된 기능이다.

  [출처] https://developers.facebook.com/documentation/threads/create-posts/text-attachments
- 한글 같은 비이모지 멀티바이트 문자를 어떻게 세는지는 문서에 없다(아래 "확인 못 함" 참고).

### 2.4 링크 첨부와 본문 URL 미리보기

- **`link_attachment`**(URL): 공개적으로 접근 가능한 URL이어야 하고 미리보기 카드로 표시된다. **`media_type=TEXT` 글에서만 된다.**
- `link_attachment`를 주지 않으면 텍스트 전용 글 본문의 **첫 번째 URL**이 링크 첨부(미리보기 카드)가 된다.
- **링크 개수는 5개 이하**여야 한다. 다음 규칙으로 센다.
  - 본문의 서로 다른 URL을 각각 1개로 센다.
  - `link_attachment`가 본문 URL과 다르면 1개를 더 센다.

  2025-12-22부터 5개를 넘기면 컨테이너 생성 단계에서 `THREADS_API__LINK_LIMIT_EXCEEDED`로 실패한다.
- 게시한 뒤에는 `link_attachment_url` 필드로 첨부 URL을 조회할 수 있다.

[출처] https://developers.facebook.com/documentation/threads/posts#links, changelog(2025-12-08, 2025-12-22)

### 2.5 `reply_to_id`로 긴 글을 체인으로 쪼개기

- **가능하다.** 컨테이너를 만들 때 `reply_to_id=<대상 글 또는 답글 ID>`를 주고 `threads_publish`로 게시한다. 문서는 root 글 아래의 **특정 답글에 다시 답글을 다는** 용도로 `reply_to_id`를 설명한다.
- 답글을 달 수 있는 조건은 둘 중 하나다.
  - **root 글의 소유자**다.
  - `threads_keyword_search`나 `threads_manage_mentions` 권한이 있다.

  내 글에 내 답글을 이어 붙이는 체인은 첫 번째 조건을 만족한다.
- **추가 권한**: `threads_manage_replies`가 필요하다(`threads_basic`, `threads_content_publish`와 함께).
- 답글 한도는 24시간 rolling 1,000개다(2.8 참고).
- 문서에 "self-thread(체인)"라는 이름의 기능은 따로 없다. 위 조건으로 구성하는 방식이다.

[출처] https://developers.facebook.com/documentation/threads/retrieve-and-manage-replies/create-replies, https://developers.facebook.com/documentation/threads/reference/publishing (`reply_to_id`, `reply_control`)

### 2.6 단기·장기 토큰 수명과 갱신

- **인증 창**: `https://threads.com/oauth/authorize?client_id=…&redirect_uri=…&scope=threads_basic,threads_content_publish[,threads_manage_replies]&response_type=code&state=…`
  - authorization code는 **1시간 동안 1회만** 쓸 수 있다.
  - redirect URL 끝에 붙는 `#_`는 code의 일부가 아니므로 떼어 낸다.
- **단기 토큰**: `POST https://graph.threads.com/oauth/access_token`에 `client_id`, `client_secret`, `code`, `grant_type=authorization_code`, `redirect_uri`를 보내면 `access_token`, `token_type`, `user_id`가 온다. **유효 기간은 1시간이다.**
- **장기 토큰**: `GET https://graph.threads.com/access_token?grant_type=th_exchange_token&client_secret=…&access_token=<단기>`로 받는다. **60일짜리**다(`expires_in`). 만료된 단기 토큰은 교환할 수 없다. app secret이 들어가므로 server-side에서만 호출해야 한다.
- **갱신**: `GET https://graph.threads.com/refresh_access_token?grant_type=th_refresh_token&access_token=<장기>`로 한다.
  - 발급 후 **24시간 이상 지나고 아직 만료 전**이어야 한다.
  - 갱신한 시점부터 다시 60일이 유효하다.
  - 60일 동안 갱신하지 않으면 만료되고, 그 뒤에는 갱신할 수 없다.
- **권한 grant 90일**: grant는 90일 동안 유효하다. 장기 토큰을 갱신하면 grant도 90일 연장되지만 **공개 프로필일 때만** 그렇다. 비공개 프로필은 grant가 만료되면 다시 동의해야 한다.

[출처] https://developers.facebook.com/documentation/threads/get-started/get-access-tokens-and-permissions, https://developers.facebook.com/documentation/threads/get-started/long-lived-tokens#refresh-a-long-lived-token, https://developers.facebook.com/documentation/threads/get-started#authorization

### 2.7 redirect URI 규칙

- **공식 문서**
  - App Dashboard → Settings → Client OAuth Settings의 "valid OAuth redirect URIs" 가운데 하나와 **정확히 일치**해야 한다.
  - 대시보드가 URI 끝에 슬래시를 덧붙였을 수 있으니 목록을 확인하라고 한다.
  - 토큰을 교환할 때도 같은 값을 보내야 한다.
  - HTTPS 필수 여부나 localhost 허용 여부는 이 문서들에 적혀 있지 않다.

  [출처] get-access-tokens-and-permissions(`redirect_uri` 파라미터), get-started/create-an-app#settings
- **공식 샘플 앱 README**(github.com/fbsamples/threads_api, README 최신 커밋 `647a38c` 2026-11-13)
  - Threads 앱은 **`localhost` redirect URL을 지원하지 않는다.** 그래서 로컬 테스트에는 `/etc/hosts`에 도메인(예: `threads-sample.meta`)을 매핑해야 한다.
  - OAuth redirect는 **HTTPS로만 지원된다.** 그래서 mkcert로 인증서를 만든다.

  [출처] https://github.com/fbsamples/threads_api/blob/main/README.md ("Running the Sample App" 4·5단계)

### 2.8 게시 rate limit

- **게시물**: 프로필당 rolling 24시간에 API로 게시한 글 **250개**까지다. carousel은 1개로 센다. 한도는 `threads_publish`를 호출할 때 적용된다.
- **답글**: rolling 24시간 **1,000개**다.
- 삭제는 100개, 위치 검색은 500개다(참고).
- **사용량 조회**: `GET /{threads-user-id}/threads_publishing_limit?fields=quota_usage,config,reply_quota_usage,reply_config`로 한다. 답글 필드를 조회하려면 `threads_manage_replies`가 필요하다.
- **일반 호출 수 한도**: 앱·사용자 쌍마다 24시간에 `4800 × impressions`이고, impressions의 최솟값은 10이다.

[출처] https://developers.facebook.com/documentation/threads/overview#rate-limiting, troubleshooting#retrieve-quota-limits

---

## (3) Rust 공식 MCP SDK `rmcp` (github.com/modelcontextprotocol/rust-sdk)

### 3.1 최신 버전·날짜·지원 프로토콜

- **crates.io 최신: `rmcp 3.10.0`**, 2026-11-12T22:15:31Z에 게시됐다. GitHub release `rmcp-v3.10.0`은 2026-11-12T22:15:38Z다.
  - 직전 버전: 3.9.0(2026-11-05), 3.8.0(2026-10-26). 거의 매주 릴리스된다.
  - `rmcp-macros`도 3.10.0이다.
  - MSRV는 `rust-version = "1.88"`, `edition = "2024"`다.

  [출처] https://crates.io/crates/rmcp/3.10.0 (crates.io API `/api/v1/crates/rmcp`), https://github.com/modelcontextprotocol/rust-sdk/blob/rmcp-v3.10.0/crates/rmcp/CHANGELOG.md, 같은 태그의 루트 `Cargo.toml`
- **지원 MCP 프로토콜 버전**: `ProtocolVersion::KNOWN_VERSIONS`는 `2024-11-05`, `2025-03-26`, `2025-06-18`, `2025-11-25`, `2026-07-28`이다.
  - `LATEST`는 `2026-07-28`이다.
  - `LATEST_WITH_INITIALIZE`는 `2025-11-25`다. `2026-07-28`부터는 `initialize` 핸드셰이크가 없어지고, 요청마다 `_meta`로 버전을 실어 보낸다(SEP-2567).
  - README는 이 SDK가 stable `2026-07-28` spec을 구현하고 `2025-11-25` 이하와도 완전히 호환된다고 밝힌다.
  - MCP 공식 사이트도 current 프로토콜 버전을 `2026-07-28`로 표시한다.

  [출처] https://github.com/modelcontextprotocol/rust-sdk/blob/rmcp-v3.10.0/crates/rmcp/src/model.rs#L169-L209, https://github.com/modelcontextprotocol/rust-sdk/blob/rmcp-v3.10.0/README.md, https://modelcontextprotocol.io/specification/versioning, https://docs.rs/rmcp/3.10.0/rmcp/model/struct.ProtocolVersion.html
- 3.x로 옮길 때 필요한 마이그레이션 가이드 링크가 README에 있다: https://github.com/modelcontextprotocol/rust-sdk/discussions/969

### 3.2 stdio 서버 최소 예제·매크로·feature·tokio

- **매크로**(`rmcp-macros`, `macros` feature가 재노출)
  - `#[tool]`: 메서드를 tool로 지정한다. 속성은 `name`(기본값은 함수명), `description`(생략하면 doc comment), `input_schema`(생략하면 `Parameters<T>`의 JSON Schema), `annotations`다.
  - `#[tool_router]`: impl 블록에서 tool router를 생성한다. **`#[tool_router(server_handler)]`**로 쓰면 tool만 있는 서버에서 `ServerHandler` impl을 따로 쓰지 않아도 된다.
  - `#[tool_handler]`: `impl ServerHandler for X {}`에 붙여 `call_tool`과 `list_tools`를 생성한다. 서버 메타데이터는 `name`, `version`, `instructions` 속성으로 지정한다.
  - prompt용으로 `#[prompt]`, `#[prompt_router]`, `#[prompt_handler]`가 있다.

  [출처] https://github.com/modelcontextprotocol/rust-sdk/blob/rmcp-v3.10.0/README.md#tools, https://github.com/modelcontextprotocol/rust-sdk/blob/rmcp-v3.10.0/crates/rmcp-macros/README.md, https://docs.rs/rmcp-macros/3.10.0/rmcp_macros/attr.tool.html
- **feature**
  - `default = ["base64", "macros", "server"]`
  - **stdio 서버 transport `rmcp::transport::stdio`는 `transport-io` feature 뒤에 있다**(`#[cfg(feature = "transport-io")]`).
  - README의 `cargo add rmcp --features server`만으로는 `transport::stdio`를 쓸 수 없으니 `transport-io`를 추가해야 한다.
  - `server` feature가 `schemars`를 켠다.

  [출처] 태그 `rmcp-v3.10.0`의 `crates/rmcp/Cargo.toml` `[features]`, `crates/rmcp/src/transport.rs`
- **tokio**
  - README는 rmcp를 "tokio async runtime 기반"이라고 소개한다.
  - rmcp 자체의 tokio 의존성은 `sync`, `macros`, `rt`, `time`을 켜고, `transport-io`가 `io-std`와 `net`을 더한다.
  - `#[tokio::main]`(multi-thread)을 쓰려면 앱 쪽에서 `rt-multi-thread`를 켜야 한다. 공식 예제 Cargo는 `macros`, `rt`, `rt-multi-thread`, `io-std`, `signal`을 켠다.
  - async `#[tool]` 본문은 `Send`여야 한다. `Send`가 필요 없다면 `local` feature로 이 제약을 끌 수 있다.

  [출처] README "Third Dependencies", `examples/servers/Cargo.toml`, `crates/rmcp-macros/src/lib.rs`(`#[tool]` 문서의 "Async tool bodies must be `Send`")
- **최소 형태.** README의 Tools 예제와 공식 예제 Cargo를 바탕으로 정리했다.

  ```toml
  [dependencies]
  rmcp = { version = "3.10", features = ["server", "macros", "transport-io"] }
  tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
  serde = { version = "1", features = ["derive"] }
  schemars = "1"   # 공식 예제 Cargo에 포함. 코드는 rmcp::schemars 재노출을 import
  anyhow = "1"
  ```

  ```rust
  use rmcp::{ServiceExt, handler::server::wrapper::Parameters, schemars, tool, tool_router, transport::stdio};

  #[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
  struct AddParams { a: i32, b: i32 }

  #[derive(Clone)]
  struct Calculator;

  #[tool_router(server_handler)]
  impl Calculator {
      #[tool(description = "Add two numbers")]
      fn add(&self, Parameters(AddParams { a, b }): Parameters<AddParams>) -> String {
          (a + b).to_string()
      }
  }

  #[tokio::main]
  async fn main() -> anyhow::Result<()> {
      let service = Calculator.serve(stdio()).await?;   // 클라이언트 입력(legacy는 initialize)을 기다림
      service.waiting().await?;
      Ok(())
  }
  ```

- **운영상 주의**
  - stdout은 MCP 프로토콜 메시지 전용이다. 로그는 **stderr**로 보내야 한다(공식 예제는 `tracing_subscriber`에 `.with_writer(std::io::stderr)`를 쓴다).
  - `serve()`는 클라이언트 입력이 올 때까지 기다린다. 터미널에서 혼자 실행하면 멈춘 것처럼 보인다.
  - tool 에러는 두 가지로 나눠 쓴다. 사용자에게 보여야 하는 실패는 `Ok(CallToolResult::error(..))`로 돌려준다. 라우팅이나 파라미터 오류는 `Err(McpError)`로 돌려준다.

  [출처] `examples/servers/src/counter_stdio.rs`, README "Build a Server", README "Error handling"

### 3.3 지원 transport와 feature 이름

| Transport | Feature | 비고 |
|---|---|---|
| stdio (server: `transport::stdio`, client도 사용) | `transport-io` | 로컬 MCP 서버의 표준 방식 |
| Child process (client) | `transport-child-process` | 서버 바이너리를 자식 프로세스로 띄우고 그 stdio로 통신 |
| Streamable HTTP (server) | `transport-streamable-http-server` | `StreamableHttpService`(Tower service, axum/hyper에 마운트) |
| Streamable HTTP (client) | `transport-streamable-http-client-reqwest` (백엔드 무관 버전은 `transport-streamable-http-client`) | TLS는 `reqwest`(rustls), `reqwest-native-tls`, `reqwest-tls-no-provider` |
| Worker / in-process | `transport-worker` | 임베딩·테스트용 |
| 범용 async read/write | `transport-async-rw` | `server` feature가 포함 |

- `2024-11-05`의 구 HTTP+SSE(엔드포인트 2개짜리) transport는 **의도적으로 제공하지 않는다.** SSE는 Streamable HTTP 응답 형식으로만 처리한다.
- OAuth는 `auth` feature다.

[출처] https://github.com/modelcontextprotocol/rust-sdk/blob/rmcp-v3.10.0/README.md#transports, https://github.com/modelcontextprotocol/rust-sdk/blob/rmcp-v3.10.0/crates/rmcp/README.md, https://docs.rs/rmcp/3.10.0/rmcp/transport/io/fn.stdio.html

### 3.4 공식 stdio 서버 예제 파일 경로 (태그 `rmcp-v3.10.0`)

- `examples/servers/src/counter_stdio.rs`: 예제 이름은 `servers_counter_stdio`다. README가 대표 예제로 쓴다. 실행 방법은 다음과 같다.
  `cargo build -p mcp-server-examples --example servers_counter_stdio`
  `npx @modelcontextprotocol/inspector --cli ./target/debug/examples/servers_counter_stdio --method tools/list`
- `examples/servers/src/calculator_stdio.rs`: tool 정의는 `examples/servers/src/common/calculator.rs`에 있고 `#[tool_router(server_handler)]`를 쓴다.
- 기타 stdio 예제: `memory_stdio.rs`, `prompt_stdio.rs`, `sampling_stdio.rs`, `elicitation_stdio.rs`, `completion_stdio.rs`, `task_stdio.rs`(모두 `examples/servers/src/`)
- 예제 crate 설정: `examples/servers/Cargo.toml`

[출처] https://github.com/modelcontextprotocol/rust-sdk/tree/rmcp-v3.10.0/examples/servers/src. 조사 시점 main(`c644b75`, 2026-11-13)과 태그를 비교하면 `crates/rmcp/Cargo.toml`만 다르고 예제와 README는 같다.

---

## 확인 못 함

| 항목 | 이유 / 확인 방법 |
|---|---|
| LinkedIn Posts API `commentary` 최대 길이 | Posts API 스키마에 수치가 없다. 3,000자는 레거시 UGC 문서의 값이다. `little` 이스케이프 문자가 길이에 포함되는지도 문서에 없다. 길이를 늘려 가며 실제로 호출해 확인해야 한다. |
| LinkedIn 텍스트 전용 글의 본문 URL이 미리보기 카드로 바뀌는지 | Posts API 문서는 article 글에서 "스크래핑 안 함"만 밝히고, commentary 안의 URL이 어떻게 표시되는지는 적지 않았다. |
| `Share on LinkedIn` product만으로 `/rest/posts`를 호출할 수 있는지 | Posts API 권한 표에는 `w_member_social`이 있다. 그러나 consumer 문서는 `/v2/ugcPosts`만 설명한다. 실제 호출로 확인해야 한다. |
| LinkedIn 포털이 `http://localhost` redirect를 지금도 받아 주는지 | 최신 문서는 HTTPS를 요구하고, 공식 샘플(2025-02 갱신)은 `http://localhost:8080/login`을 등록하게 한다. 포털에 직접 등록해 봐야 한다. |
| "OIDC `sub` = Posts API person ID"를 명시한 공식 문장 | 두 문서(Share on LinkedIn의 author 설명 → OIDC 문서)를 연결해 내린 결론이다. 한 문장으로 명시한 곳은 찾지 못했다. |
| LinkedIn `/rest/posts` 회원 게시 한도의 현재 값 | 최신 rate-limits 문서는 "비공개, 포털 Analytics에서 확인"이라고 한다. 150/day는 2023년 consumer 문서의 값이다. |
| LinkedIn 썸네일을 업로드한 직후 바로 게시해도 되는지 | Images API는 동기 업로드를 지원하지 않는다. `w_member_social`만으로는 image GET(상태 조회)도 할 수 없다. 처리 지연 시 동작은 문서에 없다. |
| Threads 500자 계산에서 한글(비이모지 멀티바이트)을 세는 방식 | 문서는 "이모지는 UTF-8 바이트 수"라고만 적었다. 한글이 1자로 세지는지 3바이트로 세지는지는 실측해야 한다. |
| Threads 답글(`reply_to_id`)이 250 posts 한도에도 들어가는지 | 문서는 답글 한도 1,000을 따로 적었을 뿐 posts 한도와의 관계는 밝히지 않았다. |
| Threads의 HTTPS 필수·localhost 불가를 적은 공식 문서 본문 | 확인한 곳은 Meta 공식 샘플 저장소 README뿐이다. Threads 개발자 문서 본문에는 이 내용이 없다. |
| Threads 텍스트 전용 컨테이너에도 30초 대기가 필요한지 | 문서는 미디어 업로드를 이유로 일반적인 권고만 한다. `auto_publish_text`를 쓰면 이 문제를 피할 수 있다. |

---

## Ferry 설계에 주는 함의

- **토큰 갱신 전략은 채널마다 다르다.**
  - LinkedIn: refresh token이 없으므로 `expires_at`을 저장하고, 만료 N일 전에 MCP tool 응답에서 재인증을 안내한다. 만료 전에 재인증하면 동의 화면 없이 지나갈 수 있다. scope를 바꾸면 기존 토큰이 전부 무효화되므로 scope 집합은 처음부터 `openid profile w_member_social`로 고정한다.
  - Threads: 단기 토큰은 받자마자 장기 토큰으로 바꾼다. 그 뒤에는 발급 24시간 후부터 60일 만료 전 사이에 주기적으로 refresh한다(예: 매주). 이와 별도로 grant 90일 시계를 추적하고, 비공개 프로필이면 재동의를 안내한다.
- **채널별 변환 파이프라인이 필요하다.**
  - Threads: 500자 제한, 이모지는 바이트로 셈, 링크 5개 이하. 요약에 원문 링크(`link_attachment`)를 붙이는 방식을 기본으로 하고, 긴 글은 둘 중 하나를 고르게 한다. `reply_to_id` 체인(`threads_manage_replies` 추가, root 소유 조건 충족)을 쓰거나 `text_attachment`(10,000자, 링크 1개)를 쓴다.
  - LinkedIn: 3,000자를 잠정 상한으로 잡고, `little` 예약 문자를 반드시 이스케이프한다.
  - 한글 길이 계산은 실측한 뒤 채널별 counter로 구현한다.
- **LinkedIn 링크 카드는 Ferry가 직접 만들어야 한다.** 블로그 글의 메타데이터(title, description, og:image)를 Ferry가 갖고 있어야 한다. 썸네일까지 넣으려면 Images API 업로드(initializeUpload 후 PUT) 단계를 게시 파이프라인에 넣는다. 썸네일은 선택 사항이므로 첫 버전에서는 빼도 된다.
- **OAuth 콜백 때문에 별도 HTTP 리스너가 필요하다.** MCP stdio 서버만으로는 redirect를 받을 수 없으므로 Ferry에 일회성 로컬 콜백 서버가 있어야 한다.
  - Threads는 HTTPS를 요구하고 localhost를 쓸 수 없다(샘플 기준). 로컬 개발에는 hosts 파일 도메인과 mkcert 인증서가 필요하다. 그래서 콜백 서버에 TLS 설정과 커스텀 호스트를 둘 수 있어야 한다.
  - LinkedIn은 `http://localhost`가 될 가능성이 높지만 확인되지 않았다.
  - 결과적으로 **로컬 개발이 막히지는 않지만 Threads 쪽 준비 비용이 크다.**
- **각자 자기 앱(BYO app)을 쓰는 구조가 된다.** 두 플랫폼 모두 토큰 교환에 client/app secret이 필요하다. Meta는 secret을 배포되는 바이너리에 넣지 말라고 명시한다. 따라서 사용자가 자기 LinkedIn/Meta 개발자 앱을 만들고, Ferry는 그 secret을 로컬 설정이나 키체인에서 읽는다.
- **심사 없이 본인 계정만 쓰는 운영이 가능하다.** LinkedIn은 Open Permissions(셀프서브)로, Threads는 Threads Tester 등록으로 해결된다. 다른 사람에게 배포하려면 Threads App Review를 거쳐야 한다.
- **게시 상태는 로컬 DB가 원본이다.**
  - LinkedIn은 `r_member_social`이 restricted라서 내 글을 다시 조회할 수 없다. 응답의 `x-restli-id`(post URN)를 반드시 저장한다.
  - Threads는 container ID와 media ID를 저장해서 재시도할 때 중복 게시를 막는다. 컨테이너는 24시간 뒤 `EXPIRED`가 된다. 텍스트 글은 `auto_publish_text`로 한 번에 게시하는 방식을 검토한다.
- **버전 관리**
  - `Linkedin-Version`은 설정으로 빼고 `202610`(sunset 2027-10-15)으로 시작한다. 1년 안에 올려야 한다.
  - rmcp는 거의 매주 릴리스되므로 `3.10.x`로 고정하고 MSRV 1.88을 맞춘다.
- **rmcp 구성**
  - `features = ["server", "macros", "transport-io"]`로 시작하고, 로그는 stderr로 보낸다.
  - 나중에 React UI를 붙일 때는 `transport-streamable-http-server`(axum 마운트)를 추가하면 같은 handler를 재사용할 수 있다.
  - async tool 본문은 `Send`여야 하므로 HTTP 클라이언트(reqwest 등) future가 `Send`인지 확인한다.
- **rate limit은 개인 용도에서 실질적인 제약이 아니다.** Threads는 하루 250 posts, 1,000 replies이고 LinkedIn은 회원당 하루 약 150 요청(구 문서)이다. 다만 429(LinkedIn)와 quota 조회(Threads `threads_publishing_limit`)는 처리한다.

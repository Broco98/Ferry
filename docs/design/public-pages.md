# 공개 페이지

서버가 askama 템플릿(`server/templates/`)으로 만드는 독자의 페이지다(ADR 0014). 본문 HTML은 [content.md](content.md)에 있다.

## 무엇을 보이는가

- 공개 페이지는 로그인한 주인에게도 독자와 같다. 초안과 비공개 글은 주인에게도 없다. 고치는 일은 관리 화면에서만 한다.
- 초안, 비공개 글, 지운 글, 없는 번호, 모르는 주소는 모두 같은 404 페이지다. 숨긴 글이 있다는 것도 드러나지 않게 하려는 것이다.
- 하위 카테고리까지 공개 글이 하나도 없는 카테고리는 독자에게 없는 카테고리다. 독자의 카테고리 목록에서 빠지고, 주소로 열어도 404다.
- 500 페이지(`server_error_page`)는 템플릿 없이 만든다. 레이아웃이 블로그 이름을 DB에서 읽으므로, DB에 닿지 못할 때도 보이게 하려는 것이다.

## CSS

- 템플릿의 Tailwind 클래스나 `frontend/src/public.css`를 고치면 `pnpm -C frontend public-css`로 `server/static/public.css`를 다시 만들어 함께 커밋한다. `scripts/check.sh public-css`가 어긋남을 잡는다. 서버가 그 파일을 바이너리에 넣어 내므로 관리 화면을 빌드하지 않아도 공개 페이지에 모양이 있다.
- 공개 CSS는 내용 해시를 붙인 주소(`/assets/public.css?v=<해시>`)로 걸고 1년 `immutable`로 캐시한다. CSS가 바뀌면 주소가 바뀌어서 괜찮다. 주소에서 해시를 빼면 독자 브라우저가 옛 CSS를 계속 쓴다.
- 공개 CSS의 원본은 `frontend/src/public.css`와 그것이 모으는 `frontend/src/public/`의 파일(테마 변수, 글꼴, 틀, 호버, 글 목록, 홈, 404, 글 페이지)과 본문 모양 `frontend/src/post-body.css`, 코드 색 `frontend/src/code-highlight.css`다. 본문 모양과 코드 색은 글쓰기 화면과 같이 쓰므로 `public/` 밖에 있다([post-body.md](post-body.md), [code-highlight.md](code-highlight.md)).
- 본문에는 `@tailwindcss/typography`(`prose`)를 쓰지 않는다. 시안의 본문 모양을 그대로 적으려면 그 플러그인의 값을 거의 다 덮어야 했고, 글쓰기 화면에는 그 플러그인이 없어 두 화면이 어긋났다.

## 틀

모든 공개 페이지는 `layout.html` 하나를 쓴다. 왼쪽에 사이드바(`sidebar.html`), 오른쪽 위에 위쪽 막대, 그 아래에 화면마다 다른 내용이 있다. 화면이 틀에 넘기는 값은 `templates::Frame` 하나다. `routes/pages.rs`의 `frame()`이 지금 화면(`Place`)을 받아 블로그 프로필, 카테고리 목록, 최근 글, 경로를 채운다.

- 사이드바의 카테고리는 지금 보는 카테고리를 굵게(`aria-current="page"`), 지금 보는 글의 카테고리를 옅게(`aria-current="true"`) 표시하고, 그 상위 카테고리의 `<details>`를 펼쳐 둔다. 하위가 있는 카테고리만 `<details>`다.
- 최근 글은 발행일 최신순 3편(`reading::RECENT_POSTS`)이다. 404 페이지도 같은 목록을 날짜와 함께 보인다.
- 위쪽 막대의 경로는 상위 카테고리 › 하위 카테고리 › 글 제목이고, 카테고리는 링크다. 홈에는 경로가 없다.
- 블로그 이름, 한 줄 소개, Threads·GitHub 주소는 서버 설정(`FERRY_BLOG_NAME`, `FERRY_BLOG_TAGLINE`, `FERRY_THREADS_URL`, `FERRY_GITHUB_URL`)이고, 서버가 뜰 때 블로그에 넣는다. 비운 것은 화면에서 빠진다. 링크 주소가 `http://`나 `https://`가 아니면 서버가 뜨지 않는다. `javascript:` 같은 주소가 링크로 나가지 않게 하려는 것이다.
- 홈 맨 위의 블로그 이름과 한 줄 소개(`.home-hero`)는 휴대폰에서만 보인다. 넓은 화면에서는 사이드바에 같은 것이 있어 화면에서 숨기되, 홈의 `h1`이므로 읽기 프로그램에는 남긴다.
- 아이콘은 `icons.html`의 `icon(name, size)` 매크로다. askama 매크로는 `{% call icons::icon("home", 18) %}{% endcall %}`처럼 `endcall`까지 적어야 한다.

## 글 목록

홈의 최근 글(6편), 전체 글(`/posts`), 카테고리 글 목록은 같은 카드와 목록 조각을 쓴다(`post_items.html`, `post_list.html`, `post_section_head.html`).

- 글 하나는 `<li class="post-item">` 안에 카드(`.card`)와 목록의 한 줄(`.row`)을 둘 다 담는다. 어느 쪽이 보이는지는 `ul[data-post-list]`의 `data-view`(`card`/`list`)를 CSS가 본다. 그래서 보기만 바꿀 때는 속성 하나만 바꾸고 다시 받지 않는다. 글 제목을 세는 테스트는 `.card`만 센다.
- 읽는 시간은 `content::ir::reading_minutes`(발행본 IR의 글자 수를 분당 500자로 나눠 올림, 최소 1분)이고, 첫 그림과 첫 문단은 `content::ir::first_image`, `first_paragraph_text`다. 카드는 `services::reading::PostCard`로 만든다.
- 글자 표지의 색은 `ReaderCategory::cover_color`다. 공개 글이 없는 카테고리까지 포함한 상위 카테고리의 번호 순서로 정해, 다른 카테고리가 비거나 채워져도 색이 바뀌지 않는다. 하위는 상위의 색을 쓴다. 색 쌍은 `posts.css`의 `.cover-color-N`에 `light-dark()`로 적는다.
- 주소는 `?page=`(받을 묶음), `?sort=old`, `?view=list`다. 묶음은 20편이다. `?loaded=N`은 첫 묶음부터 N묶음을 한 번에 그리라는 뜻이고(최대 20묶음), 자바스크립트가 받은 만큼을 `history.replaceState`로 주소에 남긴다. 글을 열었다가 뒤로 오면 서버가 그만큼을 한 번에 그려, 브라우저가 스크롤 위치를 되살린다.
- 무한 스크롤은 `[data-more-zone]`가 화면 아래 300px 안에 들면 `[data-more-link]`의 묶음을 받아 `[data-post-list]`의 항목과 새 `[data-more-zone]`를 가져다 붙인다. 목록용 API는 없다. 자바스크립트가 없으면 "더 보기"가 그냥 링크다. 받다가 실패하면 `data-failed`가 달려 링크가 다시 보인다.

## 홈의 블로그 정보와 글쓰기 기록

홈은 블로그 소개 아래에 블로그 정보 여섯 칸(`dl.blog-info`)과 글쓰기 기록(`.writing-record`)을 보이고, 그 아래에 최근 글이 온다. 숫자는 `services::blog_info::with_writing_record`가 한 번에 만들고, 글로 바꾸는 일("N편", "1시간 7분", "—", 칸의 `title`, 달 이름)은 `templates.rs`가 한다.

- 날짜와 주는 모두 `Clock::today()`(한국 시간)로 본다. "지난 1년"은 오늘까지의 365일(오늘 − 364일부터 오늘까지)이다. 글 쓴 날과 요약 줄의 발행한 편 수는 이 안만 센다.
- 기록 칸은 "지난 1년"의 첫날이 든 주의 일요일부터 오늘까지 그린다. 그래서 늘 53열이고, 맨 앞 열의 며칠(지난 1년보다 이른 날)은 칸만 있고 숫자에는 들어가지 않는다. 달 이름은 달이 바뀐 첫 주의 열에 단다. 이름 하나가 열 두 칸쯤을 차지하므로, 앞 이름과 3열도 떨어지지 않으면 앞 것을 빼고(맨 앞의 짧은 달), 맨 끝까지 3열이 남지 않으면 달지 않는다. 맨 끝에 달면 이름이 칸 밖으로 나가 넓은 화면에서도 기록이 몇 px 옆으로 밀린다.
- 칸의 단계는 그날 쓴 양으로 정한다. 기록 없음은 0, 0~299자는 1, 300~1,499자는 2, 1,500~4,999자는 3, 5,000자 이상은 4다(`WRITING_LEVEL_STARTS`). 쓴 양이 0인 기록도 1단계다.
- 지금 공개 중인 글의 발행일 칸에는 점(`.published`)을 찍고 적어도 3단계로 칠한다. 공개 글을 비공개로 바꾸면 점과 이 덧칠이 함께 빠지고, 칸은 그날 쓴 양의 단계로 돌아간다. 기록은 남는다. 비공개 글의 발행일까지 덧칠하면 숨긴 글이 있다는 것이 드러나기 때문이다.
- 칸 `title`의 날짜는 올해가 아니면 연도를 붙인다(`list_date`). 53주에는 작년과 올해의 같은 날짜가 함께 있기 때문이다.
- 다 읽는 데는 공개 글마다 `content::ir::reading_minutes`(글마다 올림)를 더한다. 1시간 미만은 "N분", 딱 맞으면 "N시간", 그 밖에는 "N시간 M분"이다.
- 연속 발행의 주는 한국 시간 월요일부터 일요일까지다. 기록 칸의 열(일요일부터)과 다르다. 이번 주에 아직 발행하지 않았으면 지난주부터 거꾸로 센다.
- 홈을 열 때마다 공개 글의 발행본을 모두 읽어 읽는 시간을 센다. 글이 아주 많아지면 발행할 때 읽는 시간을 저장해 두는 쪽으로 바꾼다.
- 칸 색은 테마 변수를 섞은 `color-mix()`(`home.css`)라 테마마다 따로 적지 않는다. 점 색만 `--record-dot`(`light-dark()`)이다.
- 칸 크기는 기록 자리의 폭(`container-type: inline-size`, `100cqi`)에 맞춰 10~18px 사이에서 늘고, 휴대폰에서는 11px다. 자리가 모자라면 `.record-scroll`만 옆으로 밀리고 페이지는 넘치지 않는다. 자바스크립트(`writingRecord`)는 처음에 맨 오른쪽(오늘 쪽)으로 밀어 둔다. 자바스크립트가 없으면 왼쪽부터 보인다.
- 홈은 블로그 소개도 쓰므로 블로그 프로필을 한 번 읽어 `frame_with_profile()`에 넘긴다. 다른 화면은 `frame()`이 프로필을 읽는다.

## 글 페이지

`post.html`이다. 머리(카테고리 경로, 제목, 발행 정보), 본문, 글 끝(같은 카테고리의 다른 글, 이전·다음 글)이 한 칸이고, 넓은 화면에서는 오른쪽에 차례가 붙는다. 본문 모양은 [post-body.md](post-body.md), 본문 HTML은 [content.md](content.md)에 있다.

- 머리의 발행일은 늘 연도까지 쓴다("2026년 11월 29일", `templates::korean_date`). 마지막으로 발행한 날(`published_at`을 블로그 시간대로 바꾼 날짜)이 발행일보다 뒤면 "· 12월 2일 고침"을 덧붙인다. 같은 날 다시 발행한 것은 덧붙이지 않는다. 고친 날은 올해면 연도를 뺀다(`templates::list_date`).
- 읽는 시간은 글 목록과 같은 `content::ir::reading_minutes`다.
- 머리의 카테고리 경로는 `nav`가 아니라 문단이다. 사이드바의 `nav[aria-label="카테고리"]`와 이름이 겹치지 않게 하려는 것이다(Playwright의 역할 찾기는 이름 일부만 맞아도 고른다).

### 본문 제목 `id`와 차례

- 본문 제목 1·2단계(`h2`, `h3`)에 `id`를 단다. `id`는 제목 글자로 만든다: 소문자로 바꾸고, 빈칸과 `-`는 `-` 하나로, 글자·숫자·`_`가 아닌 것은 뺀다("Rust 1.97의 `let` 체인!" → `rust-197의-let-체인`). 글자가 하나도 남지 않으면 "제목"이다. 앞 제목을 고치거나 더해도 뒤 제목의 주소(`#…`)가 바뀌지 않게 하려고 순서 번호 대신 제목 글자로 정했다.
- 같은 `id`가 이미 있으면 `-2`, `-3`…을 붙인다. 틀(`layout.html`, `sidebar.html`)의 `id`도 이미 있는 것으로 친다. 그 목록이 `templates::FRAME_IDS`다. 틀에 `id`를 더하면 여기에도 더한다. 빠뜨리면 "sidebar" 같은 제목이 휴대폰 서랍(`#sidebar`)을 가로챈다. 글 페이지의 알림과 읽기 막대는 `id` 대신 `data-*` 속성으로 찾는다.
- 제목 앞의 `#` 고리(`a[data-anchor]`)는 마우스로 쓰는 것이라 `aria-hidden`이고 Tab으로 가지 않는다. 키보드와 읽기 프로그램은 차례로 간다.
- 차례는 그 `id`로 가는 링크라 자바스크립트 없이도 간다. 3단계 제목(`h4`)은 차례에 없다. 제목이 없으면 `aside.toc`도 없다.
- 차례는 1181px부터 보인다. 사이드바를 연 채로는 1360px부터다(사이드바 300 + 여백 64 + 본문 720 + 칸 사이 96 + 차례 180). 모자라면 차례를 숨기고 본문을 가운데 둔다. 자바스크립트가 없으면 사이드바는 늘 펼쳐져 있으므로 1360px 규칙을 따른다(`html:not([data-sidebar="closed"])`).
- 지금 읽는 제목(`aria-current="location"`)은 자바스크립트(`contents`)가 단다. 위쪽 막대 아래, 제목의 `scroll-margin-top`(72px)보다 8px 더 내려간 선을 지난 마지막 제목이다. 차례로 가면 제목이 72px에 서므로 그 제목이 바로 켜진다. 글 끝쪽 제목은 페이지가 끝나 그 선까지 못 올라오므로, 맨 아래까지 내렸으면 화면에 보이는 마지막 제목을 켜고, 차례나 `#` 고리로 누른 제목은 휠·터치·키 입력이 올 때까지 그대로 켠다.

### 글 끝

- "같은 카테고리의 다른 글"은 글의 카테고리(하위 포함)의 다른 공개 글 가운데 발행일 최신순 4편이다(`reading::OTHER_POSTS_IN_CATEGORY`). 다른 글이 4편보다 많으면 "N편 모두 보기"를 단다. N은 이 글까지 센 그 카테고리의 공개 글 수(`ReaderCategory::post_count`)다. 상위 카테고리가 있으면 그 경로를 제목 위에 작게 둔다.
- 이전·다음 글은 모든 공개 글을 (발행일, 글 번호) 순으로 놓은 바로 앞과 뒤다. 글 목록의 정렬과 같다. 둘 다 없으면 그 줄이, 글 끝에 보일 것이 없으면 글 끝이 통째로 없다.

### 링크 복사, 코드 복사, 읽기 막대

- 위쪽 막대 오른쪽의 "링크 복사"는 `FERRY_PUBLIC_URL` 뒤에 `/posts/<글 번호>`를 붙인 주소를 복사한다(`data-copy-link`). 독자가 연 주소(쿼리, `#…`)가 아니라 늘 같은 글 주소를 나누게 하려는 것이다. 휴대폰에서는 아이콘만 보인다.
- 코드 블록 머리의 "복사"(`data-copy-code`)는 그 블록 `pre`의 글자를 복사한다. 코드 색칠의 `span`이 있어도 `textContent`라 글자만 간다. 색칠은 서버가 HTML을 낼 때 하므로 자바스크립트가 없어도 색이 보인다([code-highlight.md](code-highlight.md)).
- 두 단추 모두 `.needs-js`라 자바스크립트가 없으면 숨는다. 복사하면 `[data-toast]`(`role="status"`)에 잠깐 알린다.
- 읽기 막대는 `.reading-bar`이고 자바스크립트가 `transform: scaleX(읽은 비율)`로 채운다.

## 자바스크립트

- 공개 페이지의 자바스크립트는 `frontend/src/public.js` 하나다. 손으로 쓰는 파일이라 `frontend/`에 두어 주석 금지 린트가 보게 하고, 서버가 `include_str!`로 바이너리에 넣는다. CSS처럼 내용 해시를 붙인 주소(`/assets/public.js?v=<해시>`)로 1년 `immutable`로 낸다. 빌드 단계는 없다.
- 기능마다 객체 하나(`theme`, `drawer`, `sidebar`, `crumbs`, `postList`, `writingRecord`, `copying`, `readingBar`, `contents`)를 두고 `features` 배열에 넣는다. `beforePaint()`는 `<head>`에서 스크립트를 읽자마자 돌고, `ready()`는 DOM을 다 읽은 뒤 돈다. 접힌 사이드바가 펼쳐졌다 접히는 깜빡임이 없으려면 첫 그림 전에 `html`에 표시를 달아야 한다. 그래서 스크립트를 `defer` 없이 `<head>`에 둔다. 기능을 더할 때는 객체를 만들어 `features`에 넣는다.
- 자바스크립트가 하는 일은 속성으로 드러나고 CSS가 그 속성을 본다: `html[data-js]`(스크립트가 돈다), `html[data-theme="light|dark"]`(고른 테마, 아래 "테마"), `html[data-sidebar="closed"]`(넓은 화면에서 접음), `html[data-drawer="open"]`(휴대폰 서랍이 열림), `[data-top-bar][data-title-hidden]`(제목이 막대 뒤로 감).
- 사이드바를 접은 것은 브라우저마다 `localStorage`의 `ferry-sidebar`에 둔다. 단축키는 ⌘\ / Ctrl+\다.

### 자바스크립트가 없을 때

모든 화면이 자바스크립트 없이 된다.

- 사이드바는 늘 펼쳐져 있다. 접기 단추와 아이콘 레일은 `.needs-js`라 숨는다.
- 휴대폰 메뉴 단추는 `href="#sidebar"` 링크다. 서랍은 `.side:target`으로 열린다. 바깥(`.scrim`)은 자기 자신(`#menu-close`)으로 가는 링크라, 누르면 `:target`이 풀려 서랍이 닫힌다. `#content`처럼 다른 요소로 가게 하면 그 요소로 스크롤이 튄다. 서랍과 바깥은 `position: fixed`라 열고 닫을 때 스크롤이 움직이지 않는다.
- 위쪽 막대의 경로는 늘 보인다. 맨 위에서 경로를 숨기는 것은 `html[data-js]`일 때뿐이다.
- 테마는 기기 설정만 따른다. 테마 바꾸기 단추는 `.needs-js`라 숨는다.

## 글꼴

- 공개 페이지와 관리 화면의 글꼴은 Pretendard 가변 다이나믹 서브셋 v1.3.9이고, 코드는 JetBrains Mono 2.304다. 근거는 `docs/research/korean-fonts.md`.
- 글꼴 파일은 받은 그대로 `server/fonts/`에 둔다. Pretendard는 npm `pretendard@1.3.9`의 `dist/web/variable/woff2-dynamic-subset/`, JetBrains Mono는 공식 GitHub 릴리스 zip의 `fonts/webfonts/`다. 폴더마다 OFL 1.1 전문이 있다. 받은 CSS에 주석이 있어서 주석 금지 린트는 `server/fonts/`를 보지 않는다.
- `build.rs`가 `server/fonts/`의 파일을 모두 바이너리에 넣고, 서버가 `/fonts/<폴더>/<파일>`로 1년 `immutable`로 낸다. 폴더 이름에 판이 들어 있다. 글꼴을 바꿀 때는 새 판의 폴더를 만들고 주소를 바꾼다. 같은 주소의 파일을 바꾸면 독자 브라우저가 옛 파일을 계속 쓴다.
- Pretendard는 유니코드 범위마다 나눈 92개 파일이라, 브라우저는 페이지에 나온 글자가 든 파일만 받는다.
- JetBrains Mono 2.304 릴리스에는 가변 WOFF2가 없다. 그래서 정적 WOFF2 4개(보통, 굵게, 기울임, 굵은 기울임)를 쓴다. 코드에는 이 넷이면 된다.
- 코드 글꼴(`--font-mono`)은 JetBrains Mono 다음에 D2Coding, Pretendard를 둔다. JetBrains Mono에 없는 한글을 고정폭 한글 글꼴이나 본문 글꼴로 그리게 하려는 것이다.
- 관리 화면은 서버의 `/fonts/`에서 같은 CSS를 받는다. `index.html`의 그 `<link>`에 `vite-ignore`를 달아 Vite가 번들에 넣지 않게 하고, Vite 개발 서버는 `/fonts`를 Rust 서버로 넘긴다. JetBrains Mono의 `@font-face`(`public/fonts.css`)는 관리 화면의 `index.css`도 가져온다. 글쓰기 화면의 코드 블록도 같은 글꼴로 그리려는 것이다. 그 안의 `/fonts/…` 주소는 Vite가 그대로 둔다.

## 색과 호버

- 공개 페이지의 색은 `frontend/src/public/theme.css`의 테마 변수로만 쓴다. 변수 하나에 밝은 값과 어두운 값이 함께 있다(아래 "테마").
- 호버는 밑줄 대신 배경을 칠한다. 밑줄은 글 본문의 링크에만 쓴다. 클래스는 `frontend/src/public/hover.css`에 있다.
  - `.hover-fill`: 배경만 칠한다.
  - `.hover-inline`: 글자 링크. 바깥 여백을 음수로 주고 그만큼 안쪽 여백을 주어, 칠해도 글자가 움직이지 않는다.
  - `.hover-row`: 줄 목록. 배경을 `::before`로 칠해 줄 사이 선에 닿지 않는다.
  - `.hover-card`: 카드. 테두리가 진해지며 살짝 떠오른다.

## 테마

공개 페이지에는 밝은 테마와 어두운 테마가 있다. 처음에는 기기 설정(`prefers-color-scheme`)을 따르고, 독자가 사이드바의 단추로 바꾸면 그 브라우저의 `localStorage`(`ferry-theme`, 값 `light`/`dark`)가 기억한다. 관리 화면에는 아직 어두운 테마가 없다.

### 색을 적는 법

- 테마마다 다른 색은 `frontend/src/public/theme.css`의 `:root`에 변수로 두고, 값은 `light-dark(밝은 값, 어두운 값)`로 한 선언에 적는다. 화면 CSS는 변수만 쓰고 테마 선택자를 쓰지 않는다. 새 화면의 어두운 색도 이렇게 적는다.

  ```css
  :root {
    --cover-bg: light-dark(#e7f6ee, #182921);
  }

  .cover {
    background: var(--cover-bg);
  }
  ```

- `light-dark()`는 색 자리에만 쓸 수 있다. 그라디언트와 그림자는 색 자리마다 `light-dark()`를 넣는다(`--avatar-bg`, `--shadow`). `color-mix()` 안에도 넣을 수 있다. 테마 변수로 섞은 색(`color-mix(in srgb, var(--accent) 28%, var(--bg))`)은 어두운 값을 따로 적지 않아도 테마를 따른다.
- 변수는 쓰는 요소에서 풀린다. `light-dark()`는 그 요소의 `color-scheme`을 보고 값을 고르는데, `color-scheme`은 `html`에서 물려받는다. 그래서 `:root`에 한 번 적으면 어디서나 지금 테마의 값이 나온다. 어떤 요소만 늘 한 테마로 그리려면 그 요소에 `color-scheme: light`(또는 `dark`)를 준다.
- 두 테마에서 같은 값(서랍 바깥 `--scrim`, 카드 호버 그림자 `--lift-shadow`)은 `light-dark()` 없이 적는다.
- 작은 글자는 놓이는 바탕(`--bg`, `--side`, `--soft`, `--code`) 모두에서 대비 4.5:1 이상이어야 한다. `--fg3`, `--fg-label`은 두 테마 모두 이것을 넘긴다. 고른 줄(`--active`)이나 옅게 칠한 줄(`--hover`)의 바탕 위에서는 `--fg3`가 4.5:1에 못 미친다. 그래서 그런 줄 안의 작은 글자는 `--fg2`로 쓴다(사이드바 `.nav-item`, `.tree-row`의 `.on`, `.here` 줄의 `.count`).
- `light-dark()`를 모르는 브라우저(Chrome 123, Safari 17.5, Firefox 120보다 옛 판)에서는 테마 변수를 쓴 색이 모두 무효가 되어 브라우저 기본색(흰 바탕에 검은 글자)으로 그린다. 읽을 수는 있다. 공개 CSS 빌드는 `light-dark()`를 다른 식으로 바꾸지 않는다.

### 테마를 거는 법

- `:root`의 `color-scheme`은 `light dark`다. 자바스크립트가 없으면 브라우저가 기기 설정으로 둘 가운데 하나를 고른다. `<head>`의 `<meta name="color-scheme" content="light dark">`는 CSS를 받기 전의 빈 바탕도 기기 설정을 따르게 한다.
- 자바스크립트(`public.js`의 `theme`)는 첫 그림 전(`beforePaint`)에 `<html data-theme="light|dark">`를 단다. 기억한 값이 있으면 그것, 없으면 기기 설정이다. `html[data-theme]`가 `color-scheme`을 하나로 고정하므로 모든 `light-dark()`가 그 테마로 풀린다. 스크립트가 `<head>`에서 `defer` 없이 도는 까닭 가운데 하나다. 고른 테마로 화면을 그리기 전에 걸어야 새 화면을 열 때 반대 색으로 번쩍이지 않는다.
- 기억한 값이 없으면, 페이지를 연 채 기기 설정이 바뀌어도 따라간다. 뒤로 가기로 돌아온 페이지(bfcache)에서도 기억한 값을 다시 건다. 다른 페이지에서 테마를 바꾸고 돌아왔을 때 옛 테마가 남지 않게 하려는 것이다.
- 바꾸기 단추는 사이드바 맨 아래("Ferry로 만든 블로그" 오른쪽)와 접은 아이콘 줄에 있는 `button.theme-toggle[data-theme-toggle]`이다. 안에 달 아이콘(`.to-dark`, 밝을 때)과 해 아이콘(`.to-light`, 어두울 때)이 둘 다 있고, CSS가 `data-theme`을 보고 하나만 보인다. 이름(`aria-label`, `title`)은 누르면 될 테마로, 자바스크립트가 "다크 모드"/"라이트 모드"로 바꾼다. 서버는 "다크 모드"로 낸다. 단추는 `.needs-js`라 자바스크립트가 없으면 숨는다.

### 색이 아닌 차이

그림 표지의 `filter: brightness(.88)`처럼 색이 아닌 차이는 `light-dark()`로 적을 수 없다. 이런 값은 `theme.css`에 변수로 두고 아래 세 곳에 적는다. 화면 CSS는 그 변수만 쓴다. 지금은 그림 표지의 `--cover-image-filter`(`posts.css`의 `.cover.img`가 쓴다) 하나다.

```css
:root {
  --cover-image-filter: none;
}

html[data-theme="dark"] {
  --cover-image-filter: brightness(0.88);
}

@media (prefers-color-scheme: dark) {
  html:not([data-theme]) {
    --cover-image-filter: brightness(0.88);
  }
}
```

`html[data-theme="dark"]`는 자바스크립트가 어두운 테마를 건 때이고, 아래 미디어 쿼리는 자바스크립트가 없고 기기가 어두울 때다. 둘 다 적어야 자바스크립트가 없을 때도 같은 모양이다.

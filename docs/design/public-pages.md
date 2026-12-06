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
- `@tailwindcss/typography`(`prose`)는 인라인 코드에 백틱을, 인용 문단에 따옴표를 `::before`, `::after`로 붙이고 인용을 기울인다. `public.css`가 이것을 지워 글쓰기 화면과 같게 한다.
- 공개 CSS의 원본은 `frontend/src/public.css`와 그것이 모으는 `frontend/src/public/`의 파일(테마 변수, 글꼴, 틀, 호버, 404, 본문)이다.

## 틀

모든 공개 페이지는 `layout.html` 하나를 쓴다. 왼쪽에 사이드바(`sidebar.html`), 오른쪽 위에 위쪽 막대, 그 아래에 화면마다 다른 내용이 있다. 화면이 틀에 넘기는 값은 `templates::Frame` 하나다. `routes/pages.rs`의 `frame()`이 지금 화면(`Place`)을 받아 블로그 프로필, 카테고리 목록, 최근 글, 경로를 채운다.

- 사이드바의 카테고리는 지금 보는 카테고리를 굵게(`aria-current="page"`), 지금 보는 글의 카테고리를 옅게(`aria-current="true"`) 표시하고, 그 상위 카테고리의 `<details>`를 펼쳐 둔다. 하위가 있는 카테고리만 `<details>`다.
- 최근 글은 발행일 최신순 3편(`reading::RECENT_POSTS`)이다. 404 페이지도 같은 목록을 날짜와 함께 보인다.
- 위쪽 막대의 경로는 상위 카테고리 › 하위 카테고리 › 글 제목이고, 카테고리는 링크다. 홈에는 경로가 없다.
- 블로그 이름, 한 줄 소개, Threads·GitHub 주소는 서버 설정(`FERRY_BLOG_NAME`, `FERRY_BLOG_TAGLINE`, `FERRY_THREADS_URL`, `FERRY_GITHUB_URL`)이고, 서버가 뜰 때 블로그에 넣는다. 비운 것은 화면에서 빠진다. 링크 주소가 `http://`나 `https://`가 아니면 서버가 뜨지 않는다. `javascript:` 같은 주소가 링크로 나가지 않게 하려는 것이다.
- 홈 맨 위의 블로그 이름과 한 줄 소개(`.home-hero`)는 휴대폰에서만 보인다. 넓은 화면에서는 사이드바에 같은 것이 있어 화면에서 숨기되, 홈의 `h1`이므로 읽기 프로그램에는 남긴다.
- 아이콘은 `icons.html`의 `icon(name, size)` 매크로다. askama 매크로는 `{% call icons::icon("home", 18) %}{% endcall %}`처럼 `endcall`까지 적어야 한다.

## 자바스크립트

- 공개 페이지의 자바스크립트는 `frontend/src/public.js` 하나다. 손으로 쓰는 파일이라 `frontend/`에 두어 주석 금지 린트가 보게 하고, 서버가 `include_str!`로 바이너리에 넣는다. CSS처럼 내용 해시를 붙인 주소(`/assets/public.js?v=<해시>`)로 1년 `immutable`로 낸다. 빌드 단계는 없다.
- 기능마다 객체 하나(`drawer`, `sidebar`, `crumbs`)를 두고 `features` 배열에 넣는다. `beforePaint()`는 `<head>`에서 스크립트를 읽자마자 돌고, `ready()`는 DOM을 다 읽은 뒤 돈다. 접힌 사이드바가 펼쳐졌다 접히는 깜빡임이 없으려면 첫 그림 전에 `html`에 표시를 달아야 한다. 그래서 스크립트를 `defer` 없이 `<head>`에 둔다. 기능을 더할 때는 객체를 만들어 `features`에 넣는다.
- 자바스크립트가 하는 일은 속성으로 드러나고 CSS가 그 속성을 본다: `html[data-js]`(스크립트가 돈다), `html[data-sidebar="closed"]`(넓은 화면에서 접음), `html[data-drawer="open"]`(휴대폰 서랍이 열림), `[data-top-bar][data-title-hidden]`(제목이 막대 뒤로 감).
- 사이드바를 접은 것은 브라우저마다 `localStorage`의 `ferry-sidebar`에 둔다. 단축키는 ⌘\ / Ctrl+\다.

### 자바스크립트가 없을 때

모든 화면이 자바스크립트 없이 된다.

- 사이드바는 늘 펼쳐져 있다. 접기 단추와 아이콘 레일은 `.needs-js`라 숨는다.
- 휴대폰 메뉴 단추는 `href="#sidebar"` 링크다. 서랍은 `.side:target`으로 열린다. 바깥(`.scrim`)은 자기 자신(`#menu-close`)으로 가는 링크라, 누르면 `:target`이 풀려 서랍이 닫힌다. `#content`처럼 다른 요소로 가게 하면 그 요소로 스크롤이 튄다. 서랍과 바깥은 `position: fixed`라 열고 닫을 때 스크롤이 움직이지 않는다.
- 위쪽 막대의 경로는 늘 보인다. 맨 위에서 경로를 숨기는 것은 `html[data-js]`일 때뿐이다.

## 글꼴

- 공개 페이지와 관리 화면의 글꼴은 Pretendard 가변 다이나믹 서브셋 v1.3.9이고, 코드는 JetBrains Mono 2.304다. 근거는 `docs/research/korean-fonts.md`.
- 글꼴 파일은 받은 그대로 `server/fonts/`에 둔다. Pretendard는 npm `pretendard@1.3.9`의 `dist/web/variable/woff2-dynamic-subset/`, JetBrains Mono는 공식 GitHub 릴리스 zip의 `fonts/webfonts/`다. 폴더마다 OFL 1.1 전문이 있다. 받은 CSS에 주석이 있어서 주석 금지 린트는 `server/fonts/`를 보지 않는다.
- `build.rs`가 `server/fonts/`의 파일을 모두 바이너리에 넣고, 서버가 `/fonts/<폴더>/<파일>`로 1년 `immutable`로 낸다. 폴더 이름에 판이 들어 있다. 글꼴을 바꿀 때는 새 판의 폴더를 만들고 주소를 바꾼다. 같은 주소의 파일을 바꾸면 독자 브라우저가 옛 파일을 계속 쓴다.
- Pretendard는 유니코드 범위마다 나눈 92개 파일이라, 브라우저는 페이지에 나온 글자가 든 파일만 받는다.
- JetBrains Mono 2.304 릴리스에는 가변 WOFF2가 없다. 그래서 정적 WOFF2 4개(보통, 굵게, 기울임, 굵은 기울임)를 쓴다. 코드에는 이 넷이면 된다.
- 코드 글꼴(`--font-mono`)은 JetBrains Mono 다음에 D2Coding, Pretendard를 둔다. JetBrains Mono에 없는 한글을 고정폭 한글 글꼴이나 본문 글꼴로 그리게 하려는 것이다.
- 관리 화면은 서버의 `/fonts/`에서 같은 CSS를 받는다. `index.html`의 그 `<link>`에 `vite-ignore`를 달아 Vite가 번들에 넣지 않게 하고, Vite 개발 서버는 `/fonts`를 Rust 서버로 넘긴다.

## 색과 호버

- 공개 페이지의 색은 `frontend/src/public/theme.css`의 테마 변수로만 쓴다. 어두운 테마는 변수 값만 바꾸면 되게 하려는 것이다. 작은 글자에 쓰는 `--fg3`, `--fg-label`은 흰 배경에서 대비 4.5:1을 넘긴다.
- 호버는 밑줄 대신 배경을 칠한다. 밑줄은 글 본문의 링크에만 쓴다. 클래스는 `frontend/src/public/hover.css`에 있다.
  - `.hover-fill`: 배경만 칠한다.
  - `.hover-inline`: 글자 링크. 바깥 여백을 음수로 주고 그만큼 안쪽 여백을 주어, 칠해도 글자가 움직이지 않는다.
  - `.hover-row`: 줄 목록. 배경을 `::before`로 칠해 줄 사이 선에 닿지 않는다.
  - `.hover-card`: 카드. 테두리가 진해지며 살짝 떠오른다.

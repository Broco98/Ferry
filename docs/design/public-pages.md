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
- `theme.css`의 글꼴은 Geist지만 공개 페이지는 Geist 글꼴 파일을 내지 않는다. 그래서 독자에게는 기기의 sans-serif 글꼴로 보인다.

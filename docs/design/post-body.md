# 본문 모양

글 본문은 공개 글 페이지와 글쓰기 화면에서 같은 모양이어야 한다(ADR 0015). 두 화면은 다른 앱(서버의 askama 페이지와 관리 화면의 React)이지만, 본문 모양은 `frontend/src/post-body.css` 한 파일에만 적는다. 공개 CSS(`frontend/src/public.css`)와 관리 화면 CSS(`frontend/src/index.css`)가 둘 다 이 파일을 가져온다.

## 한 파일을 두 화면이 쓰는 법

- 본문을 감싸는 요소에 `post-body` 클래스가 있다. 공개 페이지는 `post.html`의 `div.post-body`, 글쓰기 화면은 Tiptap 편집 요소(`editorProps.attributes.class`)다. `post-body.css`의 규칙은 모두 `.post-body` 아래에 있으므로 두 화면에 같이 걸린다.
- 같은 블록의 HTML이 두 화면에서 다른 곳만 선택자를 둘 적는다.
  - 제목: 공개 페이지는 본문 제목 1~3단계를 `h2`~`h4`로, 에디터는 `h1`~`h3`로 그린다. 그래서 `.post-body:where(:not(.tiptap)) > h2`와 `.post-body:where(.tiptap) > h1`처럼 짝을 지어 적는다. 에디터의 제목 태그를 바꾸면 클립보드 HTML도 바뀌어, 에디터 안에서 복사해 붙인 제목의 단계가 달라진다. 그래서 태그는 그대로 두고 선택자로 맞춘다.
  - 표 바깥: 공개 페이지는 `[data-table]`, 에디터는 Tiptap의 `.tableWrapper`다.
  - 그림 캡션: 공개 페이지는 `figcaption`, 에디터는 캡션 입력칸 `.ferry-figure-caption`이다.
  - 목록 안 문단: 에디터의 목록 항목에는 `p`가 있다. `.post-body li > p`가 문단 여백을 없앤다.
- 코드 블록은 두 화면이 같은 짜임이다: `[data-code-block]` 안에 머리 `[data-code-head]`와 `pre > code`. 머리에 공개 페이지는 언어 이름과 복사 단추를, 에디터는 언어 고르기를 둔다. 머리의 첫 요소가 코드 글꼴로 그려진다.
- 블록의 바깥 여백 규칙(`aside[data-callout]`, `[data-code-block]`, 표 바깥)은 `:where()`로 감싸 특이성을 낮춘다. 본문 첫 블록의 위 여백을 없애는 `.post-body > :first-child`가 이기게 하려는 것이다.
- 코드 글꼴(`--font-mono`)도 이 파일의 `@theme`에 있다. JetBrains Mono의 `@font-face`(`frontend/src/public/fonts.css`)는 관리 화면도 가져온다. 그 파일의 `/fonts/…` 주소는 Vite가 바꾸지 않고 그대로 두며, 서버가 관리 화면에도 같은 주소로 낸다.

## 색

본문 규칙은 색을 `--body-*` 변수로만 쓴다. 값은 화면마다 그 화면의 테마 변수를 가리킨다.

| 변수 | 쓰는 곳 | 공개 페이지(`public/theme.css`) | 글쓰기 화면(`editor/editor.css`) |
| --- | --- | --- | --- |
| `--body-text` | 인용 선, 표 머리 선의 바탕색 | `--fg` | `--foreground` |
| `--body-muted` | 인용 글자, 표 머리 글자 | `--fg2` | `--muted-foreground` |
| `--body-faint` | 목록 기호, 캡션, 코드 머리 | `--fg3` | `--muted-foreground` |
| `--body-line` | 선, 테두리 | `--line` | `--border` |
| `--body-soft` | 인라인 코드, 콜아웃 바탕 | `--soft` | `--muted` |
| `--body-code-bg` | 코드 블록 바탕 | `--code` | `--muted` |
| `--body-link` | 본문 링크 | `--accent` | `--primary` |

- 공개 페이지는 밝은·어두운 테마를 따르고, 관리 화면에는 밝은 테마만 있다. 관리 화면의 shadcn 변수 이름(`--accent`, `--muted`, `--border`)이 공개 페이지의 테마 변수와 이름이 겹치고 뜻이 달라서, 공개 테마 파일을 관리 화면에서 가져오지 않는다.
- 그래서 본문 링크는 공개 페이지에서 강조색(초록), 글쓰기 화면에서 관리 화면의 기본색(거의 검정)이다. 모양(글꼴, 크기, 간격, 테두리, 둥글기)은 같다.
- 코드 색(`--hl-*`)은 두 화면이 같은 값이라 화면마다 나누지 않고 `frontend/src/code-highlight.css` 한 곳에 `light-dark()`로 둔다. 두 화면의 CSS가 이 파일도 같이 가져온다. 변수를 `:root`가 아니라 `.post-body`에 두는 까닭과 글쓰기 화면의 `color-scheme: light`는 [code-highlight.md](code-highlight.md)에 있다.

## 같지 않은 것

- 에디터에만 있는 것(끌기 손잡이, `/` 메뉴, 고른 블록과 칸의 표시, 빈 문단의 안내, 그림 올리는 중 표시)은 `editor.css`에 둔다.
- 공개 페이지에만 있는 것(제목 앞 `#` 고리, 코드 복사 단추)은 `public/post.css`에 둔다.
- 코드 블록의 색은 같은 변수를 쓰지만, 칠하는 도구가 서버(syntect)와 글쓰기 화면(lowlight)에서 달라 토큰을 나누는 방식이 조금 다르다([code-highlight.md](code-highlight.md)).
- ProseMirror는 편집하려고 본문에 `white-space: break-spaces`를 건다. 그래서 같은 폭이어도 줄이 바뀌는 자리가 조금 다를 수 있다. 글꼴, 크기, 줄 간격이 같은지는 `e2e/post-page.spec.ts`가 본다.
- 그림은 시안과 달리 넓히지 않는다(`width: 100%` 대신 `max-width: 100%`). 작은 그림이 본문 폭만큼 늘어나 흐려지지 않게 하려는 것이다([content.md](content.md)의 그림 크기 규칙).

## 본문 모양을 고칠 때

1. `frontend/src/post-body.css`를 고친다. 두 화면에 같이 걸린다.
2. 공개 CSS를 다시 만든다: `pnpm -C frontend public-css`.
3. 블록의 HTML이 두 화면에서 다르면 선택자를 둘 적는다. 한쪽 화면의 CSS 파일에 같은 값을 다시 적지 않는다.

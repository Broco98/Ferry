# 본문

글 본문의 원본은 Tiptap이 내놓는 ProseMirror JSON이다(ADR 0015). 서버는 그것을 IR로 바꿔 공개 페이지에 렌더한다. IR이 평평한 블록 목록인 까닭은 ADR 0020에 있다.

## IR

- IR은 나르기도 같이 쓸 것이다. 그래서 ProseMirror나 HTML의 타입과 문자열을 IR 안에 넣지 않는다.
- 공개 페이지는 요청마다 발행본 JSON을 IR로 바꿔 렌더한다. HTML을 저장해 두지 않는다.

## 글자 수

- 본문의 글자 수는 `content::ir::characters(&blocks)` 한 곳에서 센다. 글쓰기 기록의 쓴 양, 읽는 시간, 블로그 정보의 "다 읽는 데"가 모두 이 함수를 쓴다. 제목은 세지 않으므로 제목이 필요하면 따로 더한다.
- 바이트가 아니라 Unicode 문자(`char`)로 센다. 빈칸과 줄바꿈(코드 블록 안, 줄바꿈 노드)도 한 글자다.
- IR에 든 글자를 모두 센다: 문단, 제목, 목록(안의 목록까지), 인용, 콜아웃, 코드 블록, 표 칸, 그림 캡션. 링크 주소, 코드 블록의 언어, 목록의 시작 번호처럼 글자가 아닌 값은 세지 않는다.

## ProseMirror JSON 읽기

- 모르는 노드나 마크는 버리지 않고 그 이름을 담은 오류로 낸다. 글을 저장할 때 이 변환을 해 보고 실패하면 `validation`으로 거절하므로, 발행본에서 블록이 소리 없이 빠지지 않는다.
- attrs의 모르는 키는 보지 않는다. Tiptap은 링크에 `target`, `rel`, `class`를, 표 칸에 `colwidth`를 담아 보내므로 attrs를 엄격하게 읽으면 멀쩡한 글이 거절된다.
- Tiptap은 읽지 못한 `orderedList`의 `start`를 null로 낸다. 없거나 null이면 1로 본다. `start`는 HTML `<ol start>`처럼 0이나 음수일 수 있어 `i32`다.
- 새 초안의 본문은 빈 문단 하나가 든 문서다. ProseMirror 문서에는 블록이 하나 이상 있어야 하고, Tiptap도 빈 에디터에서 이것을 내놓는다.

## 본문 HTML

- 템플릿은 본문 HTML(`safe_body_html`)을 `|safe`로 그대로 넣는다. 그래서 `content::html`이 모든 글자와 속성 값을 이스케이프하고, 속성 값은 언제나 따옴표로 감싼다.
- 링크는 저장할 때 `is_allowed_link`(http, https, mailto)로 거르지만 렌더러도 다시 거른다. 겹치는 검사지만 `javascript:` 링크가 독자에게 나가지 않게 막는 마지막 자리라 지우지 않는다.
- 본문의 제목 1~3단계는 `<h2>`~`<h4>`로 낸다. `<h1>`은 글 제목이 쓴다.
- `content::html::render(blocks, taken_ids)`는 HTML과 함께 차례(`sections`: 1·2단계 제목의 `id`, 글자, 단계)를 돌려준다. 1·2단계 제목에는 `id`와 그 `id`로 가는 `#` 고리(`a[data-anchor]`)를 단다. `taken_ids`는 페이지에 이미 있는 `id`다. 만드는 규칙은 [public-pages.md](public-pages.md)의 "글 페이지"에 있다.
- 코드 블록은 `<div data-code-block><div data-code-head>…</div><pre><code>…</code></pre></div>`다. 머리에는 언어 이름(`span[data-code-language]`, 언어가 없으면 그냥 `span`에 "code")과 복사 단추(`button.needs-js[data-copy-code]`)가 있다. 코드 글자는 `code_text`가 `code` 안에 쓰며, 언어에 맞춰 토큰마다 `<span class="hl-…">`로 감싼다([code-highlight.md](code-highlight.md)). 글자는 감싸도 이스케이프한 그대로다. 복사 단추는 `textContent`를 복사하므로 그 표시는 복사되지 않는다.
- 글자 서식은 바깥부터 굵게, 기울임, 밑줄, 취소선, 인라인 코드 차례로 감싼다. Tiptap은 링크 안에서 서식이 바뀌면 글자 노드를 나누므로, 렌더러는 주소가 같은 링크 토막을 `<a>` 하나로 묶는다.
- 그림의 `alt`는 비운다. 캡션(`figcaption`)이 그림을 설명하므로 화면 낭독기가 같은 말을 두 번 읽지 않게 한다. 캡션이 없으면 `figcaption`도 없다.
- 그림에는 올릴 때 받은 `width`, `height`를 단다. 그림을 받기 전에 자리를 잡아 글이 밀리지 않게 하려는 것이다. 보이는 크기는 CSS(`max-width: 100%`, `height: auto`)가 정한다. 공개 페이지, 글쓰기 화면, 메모가 모두 같다.
- 본문 블록은 클래스 대신 `data-*` 속성(`aside[data-callout]`, `[data-code-block]`, `[data-code-head]`, `[data-table]`)으로 표시하고, `frontend/src/post-body.css`가 그 선택자로 모양을 정한다([post-body.md](post-body.md)). 콜아웃의 `aside[data-callout]`과 코드 블록의 짜임은 에디터의 HTML과 같다.

## 블록 더하기

글에 블록(노드나 마크) 하나를 켜려면 서버부터 고친다. 서버가 모르는 노드가 든 글은 자동 저장이 `validation`으로 실패한다.

1. 서버: `content/ir.rs`, `content/from_prosemirror.rs`(match 팔), `content/html.rs`, 그 모양 `frontend/src/post-body.css`(글쓰기 화면과 같이 쓴다)
2. 테스트: `server/tests/fixtures/all-blocks.json`, `server/tests/public_pages.rs`의 `ALL_BLOCKS_HTML`
3. 에디터: `frontend/src/editor/post-extensions.ts`, `/` 메뉴(`slash-command.tsx`의 `BLOCK_CHOICES`), 문구(`ko.postEdit.blocks`), 에디터에만 있는 모양(`editor.css`). 블록 모양은 1의 `post-body.css`가 두 화면에 같이 건다

`e2e/blocks.spec.ts`가 `all-blocks.json`을 에디터로 열어 모양이 그대로인지 본다. 서버는 아는데 에디터가 모르는 노드나 속성이 있으면 그 테스트가 깨진다.

코드 블록의 언어 목록(`CODE_LANGUAGES`, `frontend/src/editor/code-languages.ts`)을 바꾸면 서버의 색칠 표(`content::highlight`)도 고친다. 순서는 [code-highlight.md](code-highlight.md)의 "언어를 더할 때"에 있다. 서버는 목록에 없는 `language`도 글자로 받아 저장하고, 그 코드는 색 없이 낸다.

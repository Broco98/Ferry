# 에디터

글쓰기 화면과 영감 카드의 메모는 Tiptap 에디터다(ADR 0015). 에디터 스키마를 IR에 맞춰 좁힌 까닭은 ADR 0020에, 블록을 더하는 차례는 [content.md](content.md)에 있다.

## 서버와 짝

- 글 에디터의 확장 목록(`post-extensions.ts`)은 서버 `content/from_prosemirror.rs`와, 메모 에디터의 확장 목록(`memo.ts`)은 `content/memo.rs`의 허락 목록과 짝이다. 서버가 모르는 노드나 마크가 든 글과 메모는 자동 저장이 `validation`으로 실패한다.
- 콜아웃(`callout`)과 캡션 있는 그림(`figure`)은 Tiptap에 없어 Ferry가 만든 노드로, 서버 IR의 `Block::Callout`, `Block::Image`와 짝이다.
- 링크 검사도 서버와 같다. 글의 `isAllowedLink`(http, https, mailto)는 `content::is_allowed_link`와, 메모의 `isWebLink`(http, https)는 `content/memo.rs`와 같다.

## 모르는 문서는 고치지 못하게 연다

Tiptap은 스키마에 맞지 않는 문서(더 새 Ferry를 쓰는 다른 기기가 저장한 글이나 메모)를 빈 문서로 연다. 그대로 고치면 자동 저장이 문서 전체를 덮어쓴다. 그래서 두 에디터는 처음 문서를 `fitsExtensions`로 보고, 맞지 않으면 고치지 못하게 열고 `onChange`도 부르지 않는다.

## 그림

- `figure`는 속성(src, width, height, caption)만 있는 atom 블록이고, 캡션은 서식 없는 글자 속성이다. 캡션을 노드 내용으로 두면 Enter가 그림을 둘로 가르거나 다음 문단이 캡션으로 붙는 일을 따로 막아야 해서 이렇게 정했다.
- 그림은 맨 위 블록 사이에만 넣는다. 커서가 빈 문단에 있으면 그 문단 앞에 넣어 빈 문단이 그림 아래에 남게 한다. 메모에 포커스를 준 적이 없으면 커서가 맨 앞에 있으므로 메모 끝에 넣는다.
- 올리는 동안의 자리 표시는 노드가 아니라 ProseMirror decoration이다. 문서 JSON에 들어가지 않으므로 자동 저장이 자리 표시를 서버에 보내지 않는다. `uploadImages`는 `ImageUploads` 확장이 에디터에 있어야 그림을 넣는다. 없으면 자리 표시를 찾지 못해 오류 없이 아무것도 넣지 않는다.
- 여러 장은 한 장씩 차례로 올린다. 위젯 decoration은 같은 자리에 넣은 내용 뒤로 밀리므로, 차례로 넣어야 고른 차례가 지켜진다. 동시에 올리면 먼저 끝난 그림이 앞에 선다.
- 글에 붙여 넣은 HTML에 글자가 있으면 함께 온 그림 파일은 올리지 않는다. 워드 같은 프로그램에서 복사한 글에는 그 모습을 찍은 그림이 함께 담겨 오고, FileHandler는 HTML이 있으면 ProseMirror가 HTML도 붙여 넣게 두기 때문이다.
- 붙여 넣은 HTML에서는 그림 주소(`/media/…`)를 가리키는 `<img>`만 그림으로 읽는다(글의 figure는 width, height도 있어야 한다). 다른 사이트의 그림이 들어가면 서버가 그 글이나 메모의 자동 저장을 거절한다.

## 휴대폰 브라우저의 함정

- 파일 고르기는 사용자의 입력(키, 누르기)을 처리하는 중에 `click()`해야 열린다. iOS Safari는 file input이 문서에 붙어 있어야 change를 보내므로, 글의 사진 고르기는 숨긴 input 하나를 body에 붙여 두고 다시 쓴다.
- 사진 input에 `capture`를 두지 않는다. 두지 않아야 휴대폰이 "사진 찍기"와 "사진 보관함"을 둘 다 보인다.
- 캡션 칸의 Enter로 아래 문단에 갈 때 focus 명령이 아니라 `editor.view.focus()`를 쓴다. focus 명령은 휴대폰에서 에디터에 먼저 포커스를 주어 브라우저가 커서를 본문 맨 앞에 두는 틈이 생기고, `view.focus()`는 고른 자리를 바로 DOM에 옮긴다.
- 그림의 `<img>`는 `draggable={false}`다. 그림 자체를 끌면 브라우저가 그림 주소를 끌어 나가므로, 그림도 블록 손잡이로 옮긴다. 손잡이(`DragHandle`)는 JSX에 둔 자리가 아니라 EditorContent 안에 붙는다.

## `/` 메뉴

메뉴는 블록마다 명령을 `editor.can()`으로 미리 돌려 보고 되는 것만 보인다. 그래서 메뉴의 명령은 dispatch가 없을 때 부수 효과가 없어야 한다(`pickImages`는 dispatch가 있을 때만 파일 고르기를 연다). 그렇지 않으면 `/` 뒤에 글자를 칠 때마다 그 일이 일어난다.

## 메모

- 메모의 링크는 autolink를 끈다. 켜면 링크 바로 뒤에 친 글자까지 링크가 된다(#16의 휴대폰 한글 입력 프로토타입에서 봤다). 글 에디터는 켠다.
- 메모의 그림 규칙은 `.tiptap > img`로 맨 위 자리의 그림만 고른다. 링크 미리보기 안의 대표 그림을 건드리지 않으려는 것이다.

## 모양

- 본문 블록의 모양(글꼴, 크기, 간격, 코드, 표, 그림, 인용, 콜아웃)은 공개 글 페이지와 같은 `frontend/src/post-body.css`다. 편집 요소에 `post-body` 클래스를 달아 그 규칙을 받는다. `editor.css`에는 에디터에만 있는 것(끌기 손잡이, 고른 블록과 칸의 표시, 언어 고르기, 캡션 입력칸의 테두리, 빈 문단 안내)과 본문 색 변수(`--body-*`)만 둔다. 까닭과 고치는 법은 [post-body.md](post-body.md).
- 코드 블록은 `editor/code-highlight.ts`의 ProseMirror 플러그인이 lowlight로 칠한다. 공개 페이지와 같은 색 변수(`frontend/src/code-highlight.css`)를 쓴다. 까닭과 토큰 이름을 잇는 법은 [code-highlight.md](code-highlight.md).
- Tailwind preflight가 목록 모양(`list-style`, 왼쪽 여백)을 지우므로 `post-body.css`가 목록 모양을 다시 단다.
- 에디터 본문(`.tiptap`)의 왼쪽 음수 여백과 같은 크기의 안쪽 여백(1.25rem)은 블록 끌기 손잡이가 놓일 자리다.

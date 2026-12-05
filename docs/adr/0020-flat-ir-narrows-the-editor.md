---
status: accepted
---

# IR은 평평하게 두고, 글쓰기 화면의 스키마를 IR에 맞춰 좁힌다

글 본문의 IR은 평평한 블록 목록이다(`server/src/content/ir.rs`). 블록 안에 아무 블록이나 둘 수 없고, 목록 항목 안의 하위 목록이나 인용·콜아웃·표 칸 안의 문단처럼 IR의 타입이 허락하는 것만 둔다. Tiptap(ProseMirror)의 스키마는 블록 안에 블록을 넣을 수 있지만, IR을 그만큼 넓히지 않고 글쓰기 화면의 스키마를 IR에 맞춰 좁힌다. #22를 만들 때 정했다.

- 블록을 담는 노드는 content를 좁혀서 켜고, StarterKit의 같은 확장은 끈다.
  - `listItem`: `paragraph (bulletList | orderedList)*`
  - `blockquote`, `callout`, `tableHeader`, `tableCell`: `paragraph+`
- 그래서 그림(`figure`)도 맨 위 블록 사이에만 놓인다.
- IR에 없는 속성도 에디터에서 뺀다: 번호 목록의 `type`(a, i …), 표 칸의 `align`, 칸 합치기. 붙여 넣은 HTML이 공개 페이지에 없는 모양을 만들지 않게 하려는 것이다. colspan과 rowspan은 붙여 넣어도 1로 읽고, 켜지 않은 노드는 ProseMirror가 스키마에 맞춰 문단과 글자로 바꾼다.

## Considered Options

- IR을 Tiptap 스키마만큼 넓히기: 에디터의 기본 동작을 그대로 쓸 수 있다. 대신 IR을 읽는 쪽(공개 페이지 렌더러, 나르기)이 블록 안의 아무 블록이나 다뤄야 한다.

## Consequences

- 에디터에서 content를 넓히면 서버가 그 글을 저장하지 않는다. 서버는 저장할 때 본문을 IR로 바꿔 보고, 바꾸지 못하면 `validation`으로 거절한다.
- 블록을 더할 때는 이 모양에 맞춘다. 차례는 `docs/design/content.md`에 있다.
- 나중에 IR을 넓혀도 이미 저장한 글은 그대로 읽힌다. 거꾸로 더 좁히려면 저장한 글을 옮겨야 한다.

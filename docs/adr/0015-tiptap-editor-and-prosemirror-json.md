---
status: accepted
---

# 글쓰기 화면은 Tiptap으로 만들고, 본문은 ProseMirror JSON으로 둔다

ADR 0013에서 노션식 에디터는 직접 만들지 않기로 했다. 에디터는 Tiptap(MIT)을 쓰고, 글 본문은 Tiptap이 내놓는 문서 JSON(ProseMirror 형식)을 원본으로 저장한다. 서버는 이 JSON을 IR로 바꿔 공개 페이지와 도착지에 렌더한다(ADR 0014). ProseMirror 문서 형식은 오래 쓰여 온 형식이라, 저장해 둔 글을 오래 들고 가기 좋다.

노션식 화면(`/` 메뉴, 블록 끌기, 그림 끌어다 놓기)은 Tiptap의 MIT 확장(`@tiptap/suggestion`, `@tiptap/extension-drag-handle-react`, `@tiptap/extension-file-handler`)과 shadcn/ui 컴포넌트로 직접 조립한다.

## Considered Options

- BlockNote: 노션과 가장 비슷한 화면이 바로 나오고 shadcn 테마도 있다. 하지만 아직 0.x(0.57)라 저장한 문서 형식이 바뀔 수 있고, 다단·내보내기 같은 `xl-` 확장은 GPL-3.0 또는 유료다.
- Plate: MIT이고 shadcn 방식이라 관리 화면과 잘 맞지만, 문서 형식(Slate)과 생태계가 Tiptap보다 작다.

## Consequences

- 노션처럼 보이게 만드는 일은 Ferry가 진다. 글쓰기 화면에서 가장 큰 일이다.
- 글쓰기 화면에서 켠 확장(노드와 마크)이 곧 Ferry가 지원하는 블록 목록이다. 고를 수 있는 블록은 모두 발행본에서 보여야 하므로(유저 스토리 2), 확장을 새로 켜려면 서버의 IR 변환과 렌더러가 먼저 그 노드를 알아야 한다.
- 저장한 JSON은 켜 둔 확장의 스키마를 따른다. 확장을 빼거나 노드 이름을 바꾸면 이미 저장한 글을 옮겨 줘야 한다.
- 공개 저장소만으로 빌드할 수 없는 Tiptap의 유료 확장과 클라우드 기능은 쓰지 않는다.

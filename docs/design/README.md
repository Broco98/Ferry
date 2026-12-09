# 설계 메모

Ferry 코드에는 주석을 두지 않는다(`docs/agents/checks.md`). 코드만 읽어서는 알 수 없는 까닭과 함정을 영역마다 여기 적는다. 고치기 전에 그 영역의 파일을 읽고, 까닭이 바뀌면 같이 고친다. 되돌리기 어려운 결정은 `docs/adr/`에 둔다.

- [api.md](api.md): 서버의 계층, 오류 응답, 추출기, 설정 읽기, 관리 화면이 API를 부르는 법
- [content.md](content.md): 본문(ProseMirror JSON, IR, 본문 HTML), 블록 더하기
- [post-body.md](post-body.md): 공개 글 페이지와 글쓰기 화면이 같이 쓰는 본문 모양
- [code-highlight.md](code-highlight.md): 코드 블록 색칠(서버의 syntect, 글쓰기 화면의 lowlight, 같은 색 변수)
- [public-pages.md](public-pages.md): 공개 페이지, 그 틀(사이드바, 위쪽 막대), 글 목록, 글 페이지, CSS, 자바스크립트, 글꼴
- [posts.md](posts.md): 글 번호, 카테고리, 고친 내용, 발행
- [autosave-and-conflicts.md](autosave-and-conflicts.md): 자동 저장, `version`, 버전 충돌
- [cards.md](cards.md): 영감 카드, 메모, 태그, 카드 목록
- [editor.md](editor.md): 글쓰기 화면과 메모의 Tiptap 에디터
- [images.md](images.md): 그림 올리기, 보관, 사용 기록, 정리, 열기
- [link-previews.md](link-previews.md): 링크 미리보기
- [login-and-sessions.md](login-and-sessions.md): 비밀번호, 세션, 로그인 시도 제한, CSRF
- [testing.md](testing.md): 서버 테스트 도구와 E2E

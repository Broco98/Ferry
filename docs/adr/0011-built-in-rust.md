---
status: accepted
---

# Ferry는 Rust로 만든다

Ferry는 broco가 Rust로 만들려는 프로젝트다. Notion 블록을 중간 표현(enum)으로 바꾸고 도착지마다 렌더러를 두는 구조가 Rust를 익히기에 좋은 주제이기도 하다. 티스토리 브라우저 조작은 TypeScript나 Python(Playwright)이 더 쉬울 수 있지만, 언어는 Rust로 두고 티스토리 쪽 방법은 따로 정한다. MCP 서버는 MCP 공식 Rust SDK인 `rmcp`로 만든다. MCP 규격이 자주 바뀌어서, 메시지 형식을 직접 구현하면 규격을 따라가는 일이 Ferry 본체와 상관없이 계속 생긴다.

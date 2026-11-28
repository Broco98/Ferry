---
status: accepted
---

# 나르기는 게시 서비스에 맡기지 않고 Ferry가 직접 한다

LinkedIn·Threads 게시는 Typefully MCP 커넥터로도 할 수 있다. 무료 플랜에서 월 10개까지 올릴 수 있고 토큰 관리도 대신 해 준다. 하지만 그렇게 하면 Ferry에 남는 일이 거의 없다. 나르기를 직접 만드는 것이 Ferry의 목적이라, Ferry가 도착지마다 연동을 직접 다루기로 했다. Typefully는 티스토리를 지원하지도 않는다.

## Consequences

- 도착지마다 나르는 방법이 다르다. 티스토리는 Open API가 2024년 2월까지 순차 종료돼서 브라우저로 글쓰기 화면을 조작한다. LinkedIn은 사용자 약관 8.2가 허가 없는 자동화 방법으로 글을 올리는 것을 금지해서 공식 API로만 나른다. Threads도 공식 API로 나른다.
- LinkedIn 60일 재인증, Threads 장기 토큰 갱신 같은 토큰 관리를 Ferry가 떠안는다.
- ADR 0008에서 LinkedIn을 도착지에서 뺐다. 위의 LinkedIn 내용은 더 이상 해당하지 않는다.
- 티스토리는 글쓰기 화면을 조작하지 않고 에디터의 내부 요청으로 나르기로 바꿨다(ADR 0012).

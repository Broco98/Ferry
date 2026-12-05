---
status: superseded by ADR-0013
---

# 글쓰기는 Notion에 맡기고 Ferry는 나르기만 한다

처음에는 Ferry가 블로그를 직접 만들고 글쓰기 화면, AI 피드백, 여러 컴퓨터 동기화까지 맡으려 했다(ADR 0002~0005). 범위가 너무 커져서, 글쓰기와 피드백은 Notion에서 Claude(Notion MCP)와 하고 Ferry는 글을 도착지로 나르는 일만 맡기로 했다. 편집, 댓글, 여러 기기 동기화는 Notion이 이미 하고 있어서 Ferry가 다시 만들 이유가 없다.

## Consequences

- ADR 0002·0003·0004·0005는 Ferry가 만든 블로그와 글쓰기 화면을 전제로 한 결정이라 더 이상 쓰지 않는다.
- ADR 0001(코어는 AI를 부르지 않는다)은 그대로다. 소개 문구는 Claude가 쓰고, Ferry는 받은 내용을 나르기만 한다.

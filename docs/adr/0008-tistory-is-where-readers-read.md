---
status: superseded by ADR-0013
---

# 티스토리가 읽는 곳이고, Threads는 티스토리로 이끈다

도착지를 티스토리·LinkedIn·Threads에서 티스토리·Threads 두 곳으로 줄였다. 나르는 글이 주로 공부 후기라 LinkedIn에는 잘 올리지 않는 성격이기 때문이다. 독자가 글을 읽는 곳은 티스토리 하나로 두고, Threads에는 소개 문구와 티스토리 나른 글의 링크만 올린다. 그래서 Threads는 티스토리 나르기가 성공해서 링크가 생긴 뒤에만 나른다.

## Considered Options

- Threads에도 전문 올리기(`text_attachment`, 최대 10,000자): Threads 안에서 다 읽을 수 있지만, 읽는 곳이 둘로 갈라진다.
- Notion 공개 페이지를 읽는 곳으로 두기: 티스토리를 도착지로 둘 이유가 없어진다.

## Consequences

- LinkedIn 60일 재인증, `little` 포맷 이스케이프, 링크 카드 직접 만들기가 모두 필요 없어진다. ADR 0007의 LinkedIn 내용은 더 이상 쓰지 않는다.
- 티스토리 나르기가 실패하면 Threads도 나르지 않는다.

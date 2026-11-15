# 유저 스토리

## 1. 글을 티스토리·LinkedIn·Threads로 나르기

broco는 Notion에 다 쓴 글을 Claude에게 "이 글 날라 줘"라고 부탁해서, 티스토리·LinkedIn·Threads에 각 도착지에 맞는 모양으로 올리고 싶다. 같은 글을 세 곳에 손으로 옮겨 붙이지 않기 위해서다.

### 흐름

1. broco가 Notion에 글을 다 쓴다.
2. broco가 Claude 채팅에 글 링크를 붙이고 "날라 줘"라고 한다.
3. Claude가 글을 읽고 LinkedIn·Threads에 올릴 소개 문구를 쓴다. 티스토리에는 글 전체가 올라간다.
4. Claude가 도착지마다 올라갈 모양을 보여 주고, broco가 고치거나 확인한다.
5. broco가 확인하면 Claude가 Ferry를 불러 나른다. Ferry는 도착지마다 형식을 맞춰 올린다.
6. Ferry가 나르기 기록(도착지, 나른 글 주소, 날짜)을 Notion 글에 남긴다.

### 완료 조건

- broco가 확인하기 전에는 아무 데도 올라가지 않고, 나른 글은 broco가 확인한 내용과 같다.
- 글의 그림이 티스토리에서 깨지지 않는다. Notion 그림 주소는 시간이 지나면 만료되므로, 내려받아 티스토리에 다시 올린다.
- 한 도착지가 실패해도 나머지 결과와 실패 이유를 알려 준다. 다시 부탁하면 나르기 기록을 보고 실패한 도착지에만 나르며, 이미 나른 도착지에는 두 번 올리지 않는다.
- 나르기 기록이 Notion 글에 남는다.

### 도착지마다 나르는 방법

| 도착지 | 방법 | 이유 |
|---|---|---|
| 티스토리 | 브라우저로 티스토리 글쓰기 화면을 조작한다 | 티스토리 Open API는 2024년 2월까지 순차 종료됐다 |
| LinkedIn | 공식 API(Posts API, `w_member_social`) | 사용자 약관 8.2가 허가 없는 자동화 방법으로 글을 올리는 것을 금지한다 |
| Threads | 공식 API(Threads API) | 공식 게시 API가 있다 |

LinkedIn·Threads API의 세부 제약(토큰 만료, 글자 수, 링크 카드)은 [외부 API 제약 조사](research/external-api-constraints.md)에 있다. Typefully 같은 게시 서비스를 쓰지 않는 이유는 [ADR 0007](adr/0007-ferry-carries-posts-itself.md)에 있다.

### 아직 정할 것

- LinkedIn·Threads에 거는 글 링크: 티스토리의 나른 글인지, Notion 공개 페이지인지. 즉 독자가 읽으러 오는 곳이 어디인지.
- Ferry가 글을 Notion에서 직접 읽을지, Claude가 읽어서 Ferry에 건네줄지.

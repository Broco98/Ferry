---
status: superseded by ADR-0013
---

# Claude는 부탁만 전하고, 나머지는 내 Mac의 Ferry가 한다

Ferry는 broco의 Mac에서 로컬 MCP 서버(stdio)로 돌고, Claude 데스크톱 앱이나 Claude Code가 부른다. Claude가 Ferry에 건네는 것은 나를 글의 링크뿐이고, 글 내용은 Ferry가 자기 Notion 연동으로 직접 읽는다. 서버를 띄우지 않으면 공개 주소나 원격 티스토리 로그인 문제가 아예 생기지 않는다. 글을 직접 읽으면 Claude가 글 전체를 다시 옮겨 적다가 내용이 바뀌는 일이 없고, 코드 블록 언어 같은 구조와 곧 만료되는 그림 주소도 Ferry가 그대로 받는다.

## Considered Options

- 원격 MCP 서버로 띄워 claude.ai 웹·모바일에서도 부르기: 휴대폰에서도 나를 수 있지만, 공개 HTTPS 주소가 필요하고 티스토리 로그인을 서버에서 해야 한다. broco가 나중에 원하는 방향이라 그때 다시 본다.
- Claude가 Notion MCP로 읽어서 내용을 넘기기: Ferry에 Notion 연동이 필요 없지만, 옮겨 적는 과정에서 "나른 글은 확인한 내용과 같다"가 흔들리고 구조 정보가 빠질 수 있다.

## Consequences

- 나르기 규칙(나르기 전 검사, 티스토리 먼저 나르기, 이미 나른 도착지 건너뛰기)은 Ferry의 나르기 도구(`carry`) 하나에 모두 둔다. 도착지마다 도구를 따로 열고 Claude가 차례로 부르게 하면, 이 규칙을 Claude가 판단해서 지켜야 하기 때문이다.
- 처음에 여는 MCP 도구는 준비(`prepare`), 나르기(`carry`), 미리보기(`preview`), 상태(`status`), 가이드(`guide`) 다섯 개다. `guide`는 지금 상태에 맞는 준비 단계를 알려 주고, 비밀값이 필요한 단계는 터미널의 `ferry setup` 마법사로 이끈다.
- Notion은 내부 연동으로 연결한다. 내부 연동은 워크스페이스 최상위에 페이지를 만들 수 없으므로, broco가 빈 Ferry 페이지를 직접 만들어 연동에 연결하고 `prepare`가 그 안을 채운다.

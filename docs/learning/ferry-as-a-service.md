# 나중에 Ferry를 서비스로 만든다면

- 작성일: 2026-11-28
- 지금 Ferry는 broco 혼자 쓰는 도구다. 이 문서는 지금 결정을 내리면서 "여러 사람이 쓰는 서비스라면 여기가 달라진다"고 적어 둔 학습 포인트다. 지금 만들 것은 아니다.
- 관련 문서: [외부 API 제약 조사](../research/external-api-constraints.md), [티스토리 자동 게시 조사](../research/tistory-automation.md)

## 비밀값을 어디에 두나

- **지금**: 컴퓨터마다 따로 연결하고, 비밀값은 각 컴퓨터의 macOS 키체인에 둔다. 토큰은 git에 넣지 않는다. 이 저장소는 GitHub에 공개돼 있다.
- **서비스라면**: 사용자마다 토큰을 서버에 보관하게 된다. 생각할 것은 저장할 때 암호화하는 방법, 서버가 토큰을 주기적으로 갱신하는 방법, 갱신 실패를 사용자에게 알리는 방법, 사용자가 연결을 끊고 지우는 방법이다. 남의 비밀값을 들고 있는 책임이 생긴다.
- **아직 모르는 것**: Threads가 같은 계정에 토큰 여러 개를 동시에 허용하는지는 공식 문서에 없다. 두 번째 컴퓨터를 연결할 때 직접 확인한다.

## 로컬 DB

- **지금**: 없다. 나르기 기록은 Notion에, 비밀값은 키체인에 두고, 그림은 나를 때마다 내려받으므로 캐시도 필요 없다.
- **서비스라면**: 사용자, 연결, 나르기 기록을 어디에 둘지부터 다시 정한다. 서비스의 방향이 확실해지면 그때 정한다.

## Notion 연결

- **지금**: 내부 연동으로 연결하고, broco가 직접 만든 빈 Ferry 페이지만 연동에 공유한다.
- **서비스라면**: 공개 연동(OAuth)이 필요하다. 공개 연동은 워크스페이스 최상위에 페이지를 만들 수 있다. refresh token은 갱신할 때마다 새로 바뀌므로(rotate) 매번 저장해야 한다. redirect 주소 규칙(HTTPS 필수 여부, `localhost` 허용 여부)은 확인하지 못했다.
  [출처] https://developers.notion.com/reference/post-page, https://developers.notion.com/guides/get-started/authorization, https://developers.notion.com/page/changelog

## Threads

- **지금**: broco 본인 계정만 Threads Tester로 등록해 쓰므로 App Review가 필요 없다.
- **서비스라면**: 다른 사람 계정으로 게시하려면 App Review를 통과하고 앱을 publish해야 한다. OAuth redirect는 HTTPS여야 하므로 콜백을 받을 공개 서버가 생긴다.
  [출처] [외부 API 제약 조사](../research/external-api-constraints.md) 2.2, 2.7

## 티스토리

- **지금**: broco의 블로그 하나에, broco의 Mac에서 로그인해서 나른다.
- **서비스라면**: 가장 약한 고리다. 공식 API가 없어서 사용자마다 카카오·티스토리 로그인 세션을 서버가 들고 대신 써야 한다. 약관이 해석될 여지(역설계, 허용하지 않은 방법, 비정상 로그인 패턴)가 사용자 수만큼 커지고, 서버에서 하는 카카오 로그인은 보호조치에 걸리기 쉽다. 새 로그인마다 사용자가 휴대폰에서 카카오톡 승인을 해야 한다.
  [출처] [티스토리 자동 게시 조사](../research/tistory-automation.md) (5), (7)

## MCP 서버 위치

- **지금**: 내 Mac에서 로컬 MCP 서버(stdio)로 돈다(ADR 0010).
- **서비스라면**: 원격 MCP 서버(공개 HTTPS)가 된다. claude.ai 웹·모바일에서도 부를 수 있게 된다.

## 글쓰기 화면

- **지금**: Notion에서 쓴다(ADR 0006).
- **나중에**: broco는 Ferry 사이트에서 직접 쓰는 방향을 원한다. Notion 블록을 IR로 바꾸고 도착지마다 렌더러를 두는 구조이므로, Notion을 읽는 부분만 Ferry 사이트로 바꾸면 된다. 그때 ADR 0006을 다시 정한다.
- **다시 정함(2026-12-02)**: ADR 0013에서 Ferry가 글쓰기와 블로그를 직접 맡기로 했다.

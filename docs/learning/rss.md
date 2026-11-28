# RSS 깊이 보기

- 작성일: 2026-11-14
- 근거: Claude의 일반 지식(2026년 중반까지)으로 정리한 학습 노트다. 1차 출처로 하나하나 대조하지는 않았다. 정확한 규칙이 필요하면 맨 아래 "더 읽을 1차 문서"를 볼 것.
- 관련 문서: [외부 API 제약 조사](../research/external-api-constraints.md)

## 1. 한 줄로 말하면

RSS는 **웹 신디케이션(syndication)** 기술이다. 웹사이트가 "새로 올라온 것들의 목록"을 정해진 XML 형식으로 공개해 두면, 구독하는 프로그램이 그걸 주기적으로 가져가서 모아 본다.

신디케이션은 원래 신문 업계 말이다. 한 곳에서 만든 칼럼이나 연재 만화를 여러 신문에 나눠 싣는 걸 뜻한다. Ferry가 따르는 POSSE(Publish on Own Site, **Syndicate** Elsewhere)의 S도 같은 단어다. Ferry는 RSS가 풀려던 문제의 연장선에 있다.

## 2. 어떤 문제를 풀려고 나왔나 (1990년대 후반)

**문제 1: 사람이 일일이 돌아다녀야 했다.**
"새 글 올라왔나?"를 확인하려면 즐겨찾기한 사이트를 하나씩 직접 열어 봐야 했다. 사이트가 50개면 매일 50번 방문해야 했다.

**문제 2: 기계가 웹페이지를 읽을 수 없었다.**
My Netscape, My Yahoo 같은 포털은 여러 사이트의 헤드라인을 한 화면에 모으고 싶어 했다. 그런데 HTML은 사람이 보는 형식이라, 어디가 제목이고 어디가 링크인지 프로그램이 알 수 없었다. 화면을 긁어 오는 스크래핑은 사이트 디자인이 바뀌면 바로 깨졌다.

**문제 3: "푸시" 방식은 무겁고 닫혀 있었다.**
당시 PointCast나 Microsoft의 CDF/Active Channels 같은 푸시 기술이 유행했다. 서버가 콘텐츠를 밀어 넣는 방식이었는데, 무겁고 특정 회사 제품에 묶여 있었다.

**해법은 단순했다.** 사이트가 사람용 페이지와 따로 기계용 요약본을 정해진 형식으로 공개하면, 누구든 그걸 읽어 갈 수 있다. 핵심 발상은 두 가지다.

- **내용과 표현의 분리**: 디자인과 상관없이 데이터만 내보낸다.
- **주도권이 읽는 사람에게 있음**: 무엇을 언제 읽을지 구독자가 정한다.

## 3. 역사: 이름이 세 개이고 버전 번호가 엉킨 이유

| 연도 | 사건 | 의미 |
|---|---|---|
| 1997 | 푸시·포털 경쟁 | Microsoft CDF, Dave Winer의 scriptingNews 형식 |
| 1999 | RSS 0.90 → 0.91 | Netscape 포털용으로 출발, 곧 단순화 |
| 2000 | RSS 1.0 vs 0.92 분열 | RDF 계열과 단순 계열로 갈라짐 |
| 2002 | RSS 2.0 | 2003년 스펙 동결 선언 |
| 2004 | 팟캐스트 탄생 | `<enclosure>`로 오디오 배급 |
| 2005 | Atom (RFC 4287) | IETF 표준으로 정리 |
| 2005 | Google Reader 출시 | 전성기, 주황색 피드 아이콘 |
| 2009 | PubSubHubbub | 폴링 대신 푸시 시도 |
| 2013 | Google Reader 종료 | 사람들이 소셜 피드로 이동 |
| 2017 | JSON Feed | XML 대신 JSON |
| 2018 | WebSub · ActivityPub | 둘 다 W3C 권고안 |
| 2020년대 | 재조명 | 팟캐스트·뉴스레터·연합형 SNS |

꼭 알아 둘 포인트는 다음과 같다.

- **RSS 1.0과 RSS 2.0은 서로 다른 계보다.** 1.0이 2.0의 이전 버전이 아니다.
  - 1999년 Netscape가 만든 0.90은 RDF(시맨틱 웹 데이터 모델) 기반이었다. 곧 0.91에서 RDF를 걷어내고 단순화했다.
  - Netscape가 손을 뗀 뒤 두 진영으로 갈라졌다.
    - RSS-DEV 그룹: RDF를 되살린 **RSS 1.0**(2000)
    - Dave Winer(UserLand): 단순함을 지킨 **0.92**를 거쳐 **RSS 2.0**(2002)
  - 그래서 약자 풀이도 세 가지다. RDF Site Summary, Rich Site Summary, Really Simple Syndication.
- **RSS 2.0은 2003년에 "동결"됐다.** 스펙이 하버드 Berkman 센터로 넘어가면서 더는 바꾸지 않는다고 선언됐다. 지금은 RSS Advisory Board가 문구 정리만 한다(최신 2.0.11, 2009). 대신 XML namespace로 기능을 덧붙이는 확장 방식은 열어 뒀다.
- **Atom은 이 혼란에 대한 반작용이다.**
  - 모호한 스펙, 이름 싸움, 동결 때문에 2003년부터 새 형식 논의가 시작됐다.
  - 그 결과 2005년 IETF 표준 RFC 4287이 나왔다.
  - 글을 "읽는" 형식에 더해, 글을 "올리는" 프로토콜(AtomPub, RFC 5023)까지 만들었다.
- **팟캐스트는 RSS의 부산물이다.**
  - 0.92에서 추가된 `<enclosure>`는 항목에 파일을 첨부하는 태그다. 여기에 mp3를 달면서 2004년 팟캐스트가 생겼다.
  - 2005년 iTunes가 지원하면서 폭발했고, 지금도 Apple Podcasts와 Spotify가 RSS로 팟캐스트를 수집한다.
- **전성기와 쇠퇴**
  - 2005년 Google Reader와 브라우저의 주황색 피드 아이콘이 전성기를 상징했다.
  - 2010년대에 페이스북·트위터가 "모아 보기" 역할을 가져갔다. 2013년 Google Reader 종료가 상징적인 사건이었고, Firefox도 2018년에 피드 기능(Live Bookmarks)을 뺐다.

## 4. 기술적인 흐름: 실제로 어떻게 동작하나

### 4.1 발견: 피드 주소를 어떻게 찾나

블로그 HTML의 `<head>`에 이런 줄이 있으면, 리더 프로그램이 블로그 주소만 받아도 피드를 찾아낸다.

```html
<link rel="alternate" type="application/rss+xml" href="/rss.xml" title="내 블로그">
```

이걸 autodiscovery라고 한다. Ferry도 블로그 주소만 입력받고 피드는 스스로 찾게 만들 수 있다.

### 4.2 구조: RSS 2.0과 Atom의 차이

같은 글 하나를 두 형식으로 쓰면 이렇게 생겼다.

```xml
<!-- RSS 2.0 -->
<item>
  <title>Rust로 첫 MCP 서버 만들기</title>
  <link>https://myblog.dev/posts/rust-mcp</link>
  <guid>https://myblog.dev/posts/rust-mcp</guid>
  <pubDate>Sat, 14 Nov 2026 09:00:00 +0900</pubDate>
  <description>rmcp로 stdio 서버를 띄워 본 기록...</description>
</item>
```

```xml
<!-- Atom -->
<entry>
  <title>Rust로 첫 MCP 서버 만들기</title>
  <id>https://myblog.dev/posts/rust-mcp</id>
  <link href="https://myblog.dev/posts/rust-mcp"/>
  <updated>2026-11-14T09:00:00+09:00</updated>
  <summary>rmcp로 stdio 서버를 띄워 본 기록...</summary>
</entry>
```

| | RSS 2.0 | Atom |
|---|---|---|
| 뼈대 | `<rss><channel>` + `<item>` 여러 개 | `<feed>` + `<entry>` 여러 개 |
| 필수 항목 | 거의 없음 (`<item>`은 title이나 description 중 하나만 있으면 됨) | `<entry>`마다 `id`, `title`, `updated` 필수 |
| 고유 ID | `<guid>`, **선택 사항** | `<id>`, 필수 |
| 날짜 형식 | RFC 822 (`Sat, 14 Nov 2026 09:00:00 +0900`) | RFC 3339 (`2026-11-14T09:00:00+09:00`) |
| 본문 | `<description>` 안에 HTML을 이스케이프하거나 CDATA로 넣음 | `<content type="html\|xhtml\|text">`로 종류를 명시 |
| 관리 주체 | 동결된 스펙 + Advisory Board | IETF RFC |

RSS 2.0에서 본문 전체를 넣고 싶을 때는 확장 태그 `<content:encoded>`를 많이 쓴다. 이게 있으면 요약 재료가 풍부해진다.

### 4.3 읽어 오기: 폴링과 그 최적화

기본 방식은 구독자가 주기적으로 와서 확인하는 폴링(pull)이다.

```mermaid
sequenceDiagram
    participant F as Ferry
    participant B as 블로그 피드
    Note over F,B: 폴링 (pull) · Ferry v1 방식
    F->>B: GET /rss.xml (If-None-Match 포함)
    alt 변화 없음
        B-->>F: 304 Not Modified (본문 없음)
    else 새 글 있음
        B-->>F: 200 OK + 피드 + 새 ETag
        F->>F: 본 적 없는 ID만 새 글로 처리
    end
```

낭비를 줄이는 장치가 세 겹 있다.

1. **조건부 요청**
   - 지난번 응답의 `ETag`나 `Last-Modified` 값을 기억해 뒀다가, 다음 요청에 `If-None-Match`나 `If-Modified-Since`로 보낸다.
   - 바뀐 게 없으면 서버는 본문 없이 `304 Not Modified`만 돌려준다.
2. **간격 힌트**: RSS 2.0의 `<ttl>`은 "몇 분 동안은 다시 오지 마"라는 뜻이다.
3. **중복 판별**: 가져온 항목의 ID를 이미 본 ID 목록과 비교해서 새 글만 골라낸다.

### 4.4 푸시로의 진화: WebSub

폴링은 단순하지만, 구독자가 많으면 새 글이 없을 때도 요청이 쏟아진다. 그래서 2009년 PubSubHubbub이 나왔고, 2018년 W3C 권고안 **WebSub**로 정리됐다.

```mermaid
sequenceDiagram
    participant B as 블로그
    participant H as 허브
    participant S as 구독자 (공개 HTTPS 콜백)
    S->>H: 구독 신청 (콜백 URL 등록)
    H->>S: 콜백 URL이 진짜인지 확인 요청
    B->>H: 새 글 알림
    H->>S: 새 피드 내용 전달 (POST)
```

단, **구독자가 인터넷에서 접근 가능한 공개 HTTPS 주소를 갖고 있어야 한다.** 내 Mac에서만 도는 Ferry v1에는 그런 주소가 없어서 폴링이 맞는 선택이다.

### 4.5 현실은 지저분하다

실제 피드를 읽다 보면 이런 일을 자주 만난다.

- XML 문법이 깨진 피드
- 날짜 형식이 제각각인 피드
- `guid`가 아예 없는 피드
- 링크가 상대 경로인 피드

그래서 피드 파서는 엄격하기보다 관대하게 만드는 게 관례다. Rust의 `feed-rs`가 RSS·Atom·JSON Feed를 한 모델로 맞춰 주는 이유도 여기에 있다. 직접 파서를 짜 보면 이 지저분함을 처리하는 것 자체가 좋은 Rust 연습이 된다.

## 5. 앞으로의 방향

2026년 중반까지의 지식으로 본 큰 흐름이다. 최근 변화는 따로 확인이 필요하다.

**① 사라지지 않는 인프라로 남는다.**
RSS는 화려하지 않지만 아무도 소유하지 않은 열린 형식이다. 팟캐스트 생태계 전체가 이 위에 있다. 팟캐스트 쪽은 Podcasting 2.0의 `podcast:` namespace처럼 지금도 확장되고 있다. YouTube 채널, 뉴스레터 서비스, Mastodon 계정도 피드를 제공한다. 사람들이 의식하지 못할 뿐, 웹 곳곳의 배관 역할을 한다.

**② 개인 웹(IndieWeb)이 다시 주목받는다.**
알고리즘 피드에 지친 반작용으로 "내 글은 내 사이트에"라는 흐름이 다시 커졌다. POSSE, Webmention(2017 W3C 권고안), microformats가 이 흐름의 도구다. Ferry가 바로 이 흐름 위에 있다.

**③ 연합형 소셜(fediverse)이 RSS의 후계자 역할을 한다.**
ActivityPub(2018 W3C 권고안)은 RSS의 "구독"에 푸시 전달과 상호작용(답글, 좋아요)을 더한 것으로 볼 수 있다. RSS는 읽기만 되고 반응을 돌려받을 수 없었는데, 그 빈자리를 메운 것이다.

- WordPress와 Ghost는 블로그 자체를 팔로우할 수 있게 ActivityPub을 붙이고 있다.
- Threads도 2024년부터 fediverse 연동을 단계적으로 열고 있다.

Ferry 입장에서 보면, 지금은 "API로 각 플랫폼에 글 올리기"지만 장기적으로는 "프로토콜로 연합하기"가 될 수 있다. 코어와 어댑터를 나눈 구조가 이런 채널 추가를 받아 줄 수 있다.

**④ AI 에이전트가 피드를 읽는다.**
사람 대신 에이전트가 피드를 읽고 요약·분류하는 쓰임이 늘고 있다. "기계가 읽기 좋은 요약본"이라는 RSS의 원래 목적과 딱 맞는다. Ferry에서 Claude가 MCP로 피드 항목을 읽고 요약 초안을 쓰는 구조도 이 흐름의 작은 예다.

**⑤ 여전히 남은 숙제**

- 폴링의 비효율
- 유료·로그인 콘텐츠를 다루는 표준 방법이 없음
- 처음 오는 사람이 피드를 발견하기 어려움

형식 자체가 크게 바뀌기보다는 WebSub·ActivityPub 같은 주변 프로토콜이 이 빈틈을 메우는 방향으로 가고 있다.

## 6. Ferry에 주는 시사점

- **읽기 방식**: v1은 폴링 + 조건부 요청 + ID 기반 중복 판별로 충분하다. WebSub는 서버 배포 단계에서 다시 본다.
- **형식 흡수**: RSS 2.0과 Atom이 둘 다 들어올 수 있으니, 코어의 "글" 모델로 바꾸는 단계를 따로 둔다. ID가 없는 RSS 항목은 링크로 대신한다.
- **요약 재료**: `<content:encoded>`나 Atom `<content>`가 있으면 Claude가 쓸 요약 재료가 충분하다. 없으면 원문 페이지를 직접 읽어야 한다.
- **미래 확장**: 나중에 ActivityPub 채널을 붙일 여지를 남겨 둔다. 지금 구조가 이미 그걸 허용한다.

| Ferry의 "글" | RSS 2.0 | Atom | 쓰임 |
|---|---|---|---|
| 고유 ID | `<guid>` (없으면 `<link>`) | `<id>` | 같은 글을 두 번 올리지 않게 막는 기준 |
| 원문 링크 | `<link>` | `<link href>` | LinkedIn·Threads 글에 붙일 원문 주소 |
| 제목 | `<title>` | `<title>` | 초안 재료, LinkedIn 링크 카드 제목 |
| 발행 시각 | `<pubDate>` | `<updated>` / `<published>` | 정렬, 새 글 판단 |
| 요약 재료 | `<description>`, `<content:encoded>` | `<summary>`, `<content>` | Claude 요약 초안, LinkedIn 링크 카드 설명 |

## 더 읽을 1차 문서

- RSS 2.0 스펙 (RSS Advisory Board): https://www.rssboard.org/rss-specification
- Atom Syndication Format, RFC 4287: https://www.rfc-editor.org/rfc/rfc4287
- WebSub (W3C): https://www.w3.org/TR/websub/
- JSON Feed 1.1: https://www.jsonfeed.org/version/1.1/
- ActivityPub (W3C): https://www.w3.org/TR/activitypub/
- Webmention (W3C): https://www.w3.org/TR/webmention/

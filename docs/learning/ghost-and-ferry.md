# Ghost와 Ferry는 무엇이 다른가

- 작성일: 2026-12-02
- 근거: Ghost 6.80.0(2026-12-01) 기준으로, Ghost 공식 문서와 TryGhost/Ghost 저장소(커밋 `7e50597`)에서 확인했다. 출처는 맨 아래에 모았다.
- 읽을 때 주의: Ferry를 어떻게 키울지는 아직 정하지 않았다. broco 혼자 쓰는 블로그로 둘 수도, 남도 설치해 쓰게 공개할 수도, 클라우드로 돈을 받을 수도 있다. 그런데 ADR 0013~0017과 용어집 일부는 클라우드로 간다는 전제를 깔고 적혀 있다. 이 노트는 그 전제를 정해진 것으로 보지 않고, 전제에 기댄 결정을 따로 표시한다(2장).
- 관련 문서: [ADR 0013](../adr/0013-ferry-becomes-a-blog.md), [0014](../adr/0014-one-server-serves-api-pages-and-admin.md), [0015](../adr/0015-tiptap-editor-and-prosemirror-json.md), [0016](../adr/0016-mit-license.md), [0017](../adr/0017-everything-belongs-to-a-blog.md), [나중에 Ferry를 서비스로 만든다면](ferry-as-a-service.md)

## 1. 한 줄로 말하면

Ghost는 독자를 모아 돈을 받는 매체를 만드는 도구다. 회원, 뉴스레터, 유료 구독이 중심이다.

Ferry는 주인 한 명이 생각을 모아 글로 쓰고, 발행한 글을 다른 곳으로 나르는 블로그다. 발행하기 전(영감 카드)과 발행한 뒤(나르기)가 중심이다.

## 2. 먼저: 아직 정하지 않은 전제에 기댄 기록

아래 기록은 "나중에 클라우드로 운영한다"를 정해진 일처럼 적었다. 성장 방향을 정하면 다시 본다.

| 기록 | 전제에 기댄 부분 | 혼자 쓰는 블로그로만 보면 |
|---|---|---|
| 용어집 첫 문단 | "오픈소스로 공개하고, 나중에 클라우드로도 운영한다" | 방향을 이미 정한 문장처럼 읽힌다. |
| ADR 0013 | 배경의 "클라우드로도 운영해 돈을 받으려 한다". Notion에서 계속 쓰는 선택지를 버린 이유 셋 중 둘(사용자 모두가 Notion을 써야 함, Notion 공개 연동에 묶임) | 버린 이유로 "영감 카드도 Notion에 두게 된다"만 남는다. "Ghost를 쓰고 Ferry는 나르기만" 하는 선택지를 버린 이유도 "직접 만든다"는 목적 하나다. Ferry가 글쓰기와 블로그를 맡는다는 결정 자체는 이 목적만으로도 선다. |
| ADR 0014 | "셀프호스트도 쉽다" | 남이 설치한다는 전제다. 서버 하나로 간다는 결정은 본문 렌더를 Rust 한 곳에서만 한다는 이유로도 선다. |
| ADR 0016 | MIT를 고른 근거 전체("broco의 클라우드가 내세울 것은 운영", "Ghost와 같은 방식") | 저장소가 이미 공개돼 있어서 라이선스는 어차피 필요하다. 하지만 MIT와 AGPL 사이의 선택은 남이 Ferry로 유료 호스팅을 해도 괜찮은지, 곧 클라우드로 갈지에 달려 있다. |
| ADR 0017 | 결정 전체. 블로그가 여러 개가 되는 것은 클라우드뿐이다. | 필요 없다. 비용을 "열 하나"라고 적었지만, 같은 ADR에 적은 대로 블로그 ID로 거르지 않은 쿼리를 막는 장치까지 만들어야 해서 실제 비용은 더 크다. |

[나중에 Ferry를 서비스로 만든다면](ferry-as-a-service.md)과 유저 스토리의 "나중에"는 처음부터 "지금 만들 것은 아니다"로 적었으므로 표에 넣지 않았다.

## 3. 뼈대는 거의 같다

ADR 0014에서 정한 구조는 Ghost와 같다. Ghost도 프로세스 하나가 관리 화면, API, 독자가 보는 공개 페이지를 모두 내고, 공개 페이지는 서버에서 렌더한다. 에디터가 내놓는 JSON을 본문 원본으로 저장하는 것도 같다.

| | Ghost | Ferry |
|---|---|---|
| 서버 | Node.js | Rust(axum) |
| DB | MySQL 8 (SQLite는 개발용) | PostgreSQL |
| 관리 화면 | React + Vite (6.70에서 Ember를 걷어냄) | React + shadcn/ui |
| 에디터 | Koenig (Lexical 기반) | Tiptap |
| 본문 원본 | Lexical JSON | ProseMirror JSON |
| 공개 페이지 | Handlebars 테마 | 서버 템플릿 + Tailwind, IR에서 렌더 |
| 설치 하나에 | 사이트 하나 | 블로그 여러 개(ADR 0017, 2장 참고) |

## 4. 다르게 정한 것

- **영감 카드**: Ghost에는 글을 쓰기 전 단계가 없고 초안만 있다. 영감 카드는 Ferry에만 있다.
- **나르기**: Ghost가 글을 퍼뜨리는 주된 길은 이메일 뉴스레터다. Ghost 6에서 더한 소셜 웹(ActivityPub)은 블로그 자체를 연합우주 계정으로 만들어 독자가 팔로우하게 하는 방식이고, 본체와 따로 도는 서비스다. Ferry는 도착지마다 그 서비스의 API로 나른 글을 올리는 POSSE 방식이다.
- **발행본**: Ghost에는 발행본이 따로 없다. 독자가 보는 것은 글 그 자체다.
  - 그래서 발행한 글은 자동 저장을 끄고, Update(또는 Cmd-S)를 눌러야 본문 수정을 반영한다. 그 전까지 고치던 본문은 열어 둔 편집 화면에만 있고, 브라우저의 로컬 백업에도 남지 않는다.
  - 태그 같은 글 설정은 바꾸는 즉시 저장된다.
  - 대신 글마다 최근 25개까지 수정 이력(post history)을 둔다.
  - Ferry는 쓰던 글을 계속 자동 저장하고, 독자에게는 굳혀 둔 발행본만 보여 준다. 카테고리를 바꿔도 다시 발행하기 전에는 독자에게 보이지 않는다.
- **글 주소**: Ghost의 slug는 언제든 바꿀 수 있고, 바꿔도 리다이렉트가 저절로 생기지 않는다. 옛 주소는 `redirects.yaml`로 직접 이어 준다. Ferry의 글 주소는 처음 발행한 뒤로 바뀌지 않는다.
- **카테고리**: Ghost에는 카테고리가 없고 만들 수도 없다. 첫 번째 공개 태그(primary tag)가 그 역할을 한다. Ferry는 글마다 카테고리를 하나 둔다.
- **블로그 여러 개**: Ghost는 사이트 하나에 Ghost 인스턴스 하나만 돌리고, 스키마에 사이트 ID가 없다. ADR 0017에서 버린 "블로그마다 서버와 DB를 하나씩"이 Ghost의 방식이다. 이 차이는 2장의 전제에 기대고 있다.

## 5. Ghost에만 있는 것

Ferry가 하지 않기로 했거나 아직 정하지 않은 것들이다.

- **회원, 뉴스레터, 유료 구독(Stripe)**: Ghost 사업의 핵심이고, 코어 스키마에 표가 따로 있다. Ferry 용어집에서 독자는 로그인하지 않고, "구독자"는 피할 말이다.
- **여러 작성자와 역할**: Owner(사이트마다 한 명), Administrator, Editor, Author, Contributor가 있고, 베타로 Super Editor가 있다. Ferry는 주인 한 명뿐이다.
- **그 밖**: 테마 생태계, 읽기 전용 Content API를 쓴 헤드리스 CMS, 예약 발행, 내장 분석(Ghost 6, 따로 도는 서비스). Ferry에서 RSS와 sitemap은 "나중에"에 있다.

## 6. 성장 방향마다 Ghost가 알려 주는 것

방향을 정할 때 Ghost를 어떻게 볼지 정리했다. 어느 쪽도 고른 것이 아니다.

- **혼자 쓰는 블로그로 둔다**: Ghost와 겨룰 일이 없으니 Ghost의 기능을 따라갈 이유도 없다. Ghost는 구현을 참고하는 곳이다(7장). ADR 0017은 필요 없어진다.
- **남도 설치해 쓰게 공개한다**: Ghost가 바로 비교 대상이 된다. 설치하는 사람이 Ghost 대신 Ferry를 고를 이유는 세 가지다.
  - 영감 카드와 나르기.
  - 가벼운 설치. Ferry는 바이너리 하나와 PostgreSQL로 돈다. Ghost는 Node와 MySQL에 더해, 소셜 웹과 분석을 쓰려면 서비스를 따로 띄워야 하고 분석에는 Tinybird 키도 필요하다.
  - 블로그는 설치마다 하나면 되므로, 이 방향에서도 ADR 0017은 필요 없다.
- **클라우드로 돈을 받는다**: Ghost(Pro)와 같은 시장에 선다. Ghost가 돈을 버는 축(회원, 뉴스레터, 유료 구독)을 Ferry는 하지 않는다. 그러니 Ferry에 돈을 낼 사람은 "독자에게서 돈을 받고 싶은 사람"이 아니라 "생각을 모아 쓰고 여러 곳에 퍼뜨리는 흐름이 필요한 사람"이다. ADR 0016과 0017의 근거가 그대로 서는 것은 이 방향뿐이다.

## 7. Ghost에서 참고할 구현

- **본문 형식 옮기기**: Ghost는 본문 원본을 Mobiledoc에서 Lexical로 바꿨는데, 한꺼번에 옮기지 않았다. 옛 글은 편집 화면에서 열거나 고칠 때 서버가 Lexical로 바꾸고, `mobiledoc` 열과 `mobiledoc_revisions` 표는 아직 남아 있다. 두 형식을 오래 함께 들고 가는 값을 치르는 셈이다. ADR 0015의 "확장을 빼거나 노드 이름을 바꾸면 저장한 글을 옮겨야 한다"를 실제로 하게 되면, 한꺼번에 옮길지 열 때 옮길지를 고를 때 참고한다.
- **렌더 결과 저장**: Ghost의 `posts` 표는 `lexical` 옆에 `html`과 `plaintext`를 함께 둔다. 저장할 때 미리 렌더해 두는 것이다. Ferry가 발행본을 요청마다 렌더할지, 발행할 때 한 번 만들어 둘지 정할 때 참고한다.
- **발행한 글 고치기**: Ghost는 발행한 글을 고치는 동안의 본문을 서버에 두지 않는 쪽을 골랐다. Ferry는 발행본과 쓰던 글을 따로 저장하므로, 둘이 어긋난 상태(고쳤지만 아직 다시 발행하지 않음)를 주인에게 어떻게 보여 줄지 정해야 한다.

## 출처

`B/`는 `https://github.com/TryGhost/Ghost/blob/7e50597b0aed/`를 줄인 것이다.

- 사이트 하나에 인스턴스 하나: https://docs.ghost.org/faq/clustering-sharding-multi-server/
- MySQL 8만 운영 지원: https://docs.ghost.org/faq/supported-databases/ · `B/ghost/core/shared/config/env/config.development.json`
- Ember 제거, React 관리 화면: https://github.com/TryGhost/Ghost/releases/tag/v6.70.0 · https://github.com/TryGhost/Ghost/pull/31609 · `B/clients/admin/README.md`
- `posts` 표의 `mobiledoc`·`lexical`·`html`·`plaintext` 열: `B/ghost/core/server/data/schema/schema.ts#L150-L154`
- Mobiledoc 글을 열 때 Lexical로 옮기기: `B/ghost/core/server/models/post.js#L761-L786`
- 초안만 자동 저장, 발행한 글은 Update까지 보류: `B/clients/admin/src/editor/engine/save-engine.ts#L49-L52` · `B/clients/admin/src/editor/session/README.md`
- 수정 이력(post history): https://ghost.org/changelog/post-history/ · `B/ghost/core/server/lib/post-revisions.ts`
- 카테고리 없음, slug와 리다이렉트: https://docs.ghost.org/themes/routing/ · `B/ghost/core/server/models/post.js#L940-L961`
- 역할과 Super Editor 베타: https://ghost.org/help/managing-your-team/ · `B/ghost/core/server/data/schema/fixtures/fixtures.json` · `B/ghost/core/shared/labs.js`
- 회원·뉴스레터·Stripe 표: `B/ghost/core/server/data/schema/schema.ts`
- Ghost 6.0 소셜 웹과 분석: https://ghost.org/changelog/6/
- 현재 버전과 지원 정책: https://docs.ghost.org/faq/major-versions-lts/
- MIT 라이선스와 비영리 재단: `B/LICENSE` · https://ghost.org/about/
- Content API·Admin API·헤드리스: https://docs.ghost.org/content-api/ · https://docs.ghost.org/admin-api/ · https://docs.ghost.org/jamstack/
- Handlebars 테마: https://docs.ghost.org/themes/

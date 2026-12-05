# 블로그 디자인 레퍼런스 조사: 스타일 계열과 시안 방향

- 조사 날짜: **2026-12-02**. 아래 모든 출처의 접속일도 같다.
- 범위: Ferry가 broco의 블로그가 되면서(ADR 0013) 독자 화면을 어떤 모양으로 만들지 고를 근거를 모았다.
  - 여덟 스타일 계열을 봤다. 문서형, 피드/SNS형, 캔버스/보드형, 매거진/에디토리얼형, 미니멀 텍스트형, 디지털 가든/위키형, 포트폴리오/벤토형, 한국 플랫폼이다.
  - 계열마다 (a) 대표 레퍼런스, (b) 그 계열다운 레이아웃, (c) 실제 CSS에서 뽑은 값, (d) Ferry가 직접 만들 때 필요한 것을 적었다.
  - 노션식 에디터 블록이 발행본에서 어떻게 보이는지(§9)와, Ghost를 본보기로 볼 때의 사실(§10)도 모았다.
  - §12 시안 방향만 제안이고, 나머지는 사실이다.
- 근거는 세 종류다.
  - (1) 공식 문서와 도움말
  - (2) 저장소 소스 코드
  - (3) 직접 관찰: 로그인하지 않고 curl로 받은 HTML·CSS, 또는 내장 브라우저에서 읽은 계산된 스타일. 따로 적지 않으면 화면 폭은 1280~1440px이다.
  - "디자인 추천" 같은 2차 글은 쓰지 않았다.
- 표기
  - 각 항목 끝의 `[출처]`가 근거다. GitHub는 `저장소 경로 @짧은SHA 커밋일`로 적었다.
  - `[직접 관찰]`은 2026-12-02에 로그인 없이 본 것이다.
  - 관찰에서 끌어낸 해석에는 **(판단)**을 붙였다. 확인하지 못한 것은 "확인하지 못함"으로 두었다.
  - 로그인, 계정 생성, 양식 제출, 글 게시는 하지 않았다.
- 조사는 티스토리 스킨으로 구현한다는 전제로 시작했다. 중간에 ADR 0013이 그 전제를 바꿔서 티스토리 스킨 조사는 §11에 짧게만 남겼다.
- 용어는 GLOSSARY.md를 따른다. 외부 서비스 고유의 이름(post card, Featured 등)은 그쪽 말 그대로 적었다.

## Ferry 쪽 전제 (2026-12-02 저장소 문서 기준)

- 독자는 Ferry 서버가 그린 공개 페이지에서 글을 읽는다. 티스토리 스킨, 치환자, `data-ke-*`, `content.css`는 이제 상관없다.
  [출처] docs/adr/0013-ferry-becomes-a-blog.md
- 시안을 가르는 완료 조건은 셋이다(user-stories.md 스토리 2).
  1. 글쓰기 화면에서 고를 수 있는 블록은 모두 발행본에서 같은 모양으로 보인다. 발행본에서 보여 줄 수 없는 블록은 글쓰기 화면에 두지 않는다.
  2. 발행한 글은 자바스크립트를 끈 브라우저에서도 본문이 보인다.
  3. 글 주소를 다른 서비스에 붙이면 링크 미리보기에 제목과 대표 그림이 나온다.
- 영감 카드는 주인만 본다. 독자 화면 어디에도 나오지 않으므로 시안에 넣지 않았다.
- 독자는 첫 화면 글 목록과 카테고리별 글 목록에서 글을 고른다. 발행에는 카테고리 하나가 필요하다. 태그는 스토리에 없다.
- 스토리에 없는 것: 댓글, 반응(좋아요), 구독, 저자 여러 명.
- '나중에'로 미룬 것: RSS·sitemap, 클라우드 운영(블로그 여러 개). 오픈소스와 클라우드로 운영할 계획이라, §12의 시안 방향은 나중에 블로그마다 고르는 '테마'가 될 수 있다.

## 설계에 바로 영향을 주는 사실 (요약)

1. **이름난 SNS·캔버스 서비스와 notion.site는 JS를 끄면 본문이 없다.** 모양만 빌리고 구조는 따르면 안 된다.
   - 본문이 JS에만 있는 곳:
     - Mastodon: `<noscript>` 안내문뿐이다.
     - Bluesky: `<noscript>` 평문 요약뿐이다.
     - Threads: `<title>`뿐이다.
     - Are.na, Cosmos: 격자 항목이 0개다.
     - Obsidian Publish: 로딩 스피너만 있다.
     - notion.site: "콘텐츠로 건너뛰기" 링크 하나뿐이다.
   - 본문을 서버 HTML로 주는 곳: micro.blog, Bear Blog, overreacted, Ghost 테마, Medium, Substack, velog, 토스, 브런치, Maggie Appleton.
   - Are.na와 Cosmos는 `og:image`를 서버 HTML에 넣는다. **OG 태그가 있다고 본문이 서버에서 그려지는 것은 아니다.**
2. **토글(접기)이 가장 흔한 함정이다.** 아래 네 곳은 접힌 내용을 JS 클릭으로만 연다. JS를 끄면 읽을 수 없다.
   - Ghost 토글 카드
   - Quartz·Obsidian의 접히는 콜아웃
   - Maggie Appleton의 Accordion

   `<details>`/`<summary>`를 쓰는 곳은 JS 없이 열린다. Substack 접기, leerob, react-notion-x 토글이 그렇다.
3. **본문 칸 폭은 600~768px에 모여 있다.**

   | 칸 폭 | 레퍼런스 |
   |---|---|
   | 600~640px | 피드형(Mastodon·Bluesky 600, Threads 640) |
   | 680~728px | Medium 680, Notion 720(글자 폭 704), Ghost 720, Substack 728 |
   | 700~768px | micro.blog 700, 토스 700, 브런치 700, velog 768 |

   - 본문 글자는 15~20px이다.
   - 줄 간격: Notion은 1.5, 한국 기술 블로그는 1.6~1.7(velog 1.7, 토스 1.6), 네이버는 1.8이다.
4. **서양 레퍼런스의 글꼴 스택에는 한국어 글꼴이 없다.** Notion Default, Ghost, Medium, Substack, Mastodon, overreacted가 그렇다. 한글은 OS 기본 글꼴로 대체된다(판단).
   - 한국 사이트는 세 갈래다.
     - velog: 시스템 글꼴만 쓴다.
     - 토스: 자체 글꼴을 `unicode-range` 조각으로 나눠 받는다.
     - 브런치: 나눔명조를 쓴다.
   - Notion Serif 스택에는 `"Nanum Myeongjo"`가 들어 있다.
5. **코드 강조는 서버나 빌드 단계에서 미리 칠하는 곳이 많다.**
   - Bear: Pygments
   - velog: Prism 토큰이 초기 HTML에 들어 있다.
   - overreacted: rehype-pretty-code
   - Quartz: Shiki 라이트·다크 두 벌
   - leerob: sugar-high
   - 토스: Sandpack 자리표시 안에 토큰이 들어 있다.

   notion.site와 티스토리는 브라우저 JS로 칠한다.
6. **할 일(to-do) 블록은 블로그 쪽에 모양이 거의 없다.**
   - 전용 스타일이 없는 곳: Ghost(Koenig 노드에 할 일이 없다), Medium, Substack, velog, 네이버 뷰어 CSS
   - 모양을 정해 둔 곳: Notion, react-notion-x, Quartz, Obsidian
   - 에디터 라이브러리 쪽은 BlockNote(`checkListItem`), Tiptap(`extension-list`의 task-list), Editor.js(`checklist`), Yoopta(`todo-list`)가 모두 할 일 블록을 갖고 있다(§9.1).
7. **대표 그림이 없는 글의 링크 미리보기를 각자 다르게 채운다.**

   | 방식 | 레퍼런스 |
   |---|---|
   | 블로그 기본 그림 | Bear `/static/og-image.png` |
   | 글마다 그림을 자동으로 만듦 | overreacted, Maggie, Quartz, Obsidian, 토스 `og.toss.tech/?title=…`, micro.blog |
   | 저자 아바타 | Bluesky |
   | 넣지 않음 | Mastodon |
8. **Muse는 2026-06-11(4.0)에 Allume로 이름을 바꿨다.** museapp.com은 allume.com으로 301된다.
   - 웹사이트는 Hugo로 만든 정적 사이트다. 글(Memos)은 940px 한 단짜리 문서다.
   - Muse 스스로 "캔버스 앱 + 문서형 글 페이지" 조합을 쓰고 있다.
9. **bento.me는 2026-02-13에 문을 닫았다.**
   - 후계 오픈소스 Blento는 카드 좌표를 서버가 CSS 변수로 찍고 컨테이너 쿼리로 배치한다.
   - **자유 배치처럼 보이는 홈도 JS 없이 그릴 수 있다**는 근거다.
10. **Ghost의 구조**
    - 테마: Handlebars 템플릿이다. 필수 파일은 `index.hbs`·`post.hbs`·`package.json` 셋이다.
    - 본문: `{{content}}`가 `kg-*` 클래스를 붙인 HTML을 내보낸다. 카드용 CSS·JS는 Ghost가 자동으로 넣고, 테마가 그 클래스를 꾸민다.
    - 라이선스와 운영: MIT 라이선스이고 비영리로 운영한다. 소프트웨어는 무료이고 managed hosting으로 운영비를 번다.
    - 기본 기능: 회원, 뉴스레터, 유료 구독, 회원 전용 댓글.

### 계열 비교표

| 계열 | 분위기 한 줄 | 대표 레퍼런스 | Ferry에서 만들기 난이도 (JS 필요 여부) | Ferry 글(공부 후기, 긴 글)과의 궁합 |
|---|---|---|---|---|
| 1 문서형 | 흰 종이 위 블록이 차분히 쌓인다 | Notion(notion.site), Notion Sites, Super, Oopy, Nobelium | 쉬움. 전부 서버 렌더로 된다. 목차 현재 위치 표시만 JS | 가장 좋음. 에디터와 발행본이 같은 모양이어야 한다는 조건과 바로 맞는다 |
| 2 피드/SNS형 | 회색 바탕에 카드가 시간순으로 쌓인다 | Facebook, Mastodon, Bluesky, Threads, micro.blog | 목록 모양은 쉬움. 무한 스크롤과 펼치기는 JS. 반응·팔로우는 범위 밖 | 목록에만 맞는다. 긴 글은 글 페이지로 보내야 한다 |
| 3 캔버스/보드형 | 종이 위에 카드를 흩어 놓은 작업대 | Muse(현 Allume), Are.na, Cosmos | 격자와 고정 좌표 보드는 서버 렌더로 된다. 팬·줌·드래그·진짜 masonry는 JS | 홈에만 맞는다. 글은 문서형이어야 한다 |
| 4 매거진/에디토리얼형 | 큰 대표 그림, 넉넉한 세리프 본문 | Ghost Casper·Source, Medium, Substack | 쉬움. 무한 스크롤·그림 확대·공유만 JS | 좋음. 다만 글마다 대표 그림이 필요하고 한글 세리프를 따로 골라야 한다 |
| 5 미니멀 텍스트형 | 제목과 날짜뿐인 목록, 글만 남은 페이지 | Bear Blog, overreacted.io, paulgraham.com, leerob.com | 가장 쉬움. JS가 전혀 없다 | 좋음. 콜아웃·토글·할 일 모양은 Ferry가 직접 정해야 한다 |
| 6 디지털 가든/위키형 | 자라는 노트, 서로 잇는 링크 | Maggie Appleton, Andy Matuschak, Obsidian Publish, Quartz | 본문은 쉬움. 쌓이는 창·팝오버·그래프는 JS. 백링크는 링크 색인이 필요 | 보통. 성장 단계·수정일·백링크 같은 새 데이터가 필요하다 |
| 7 포트폴리오/벤토형 | 모서리가 큰 색 타일 격자 | Framer Tilework, astro-bento-portfolio, Blento (bento.me는 종료) | 쉬움(CSS grid). JS 등장 애니메이션으로 타일을 숨기지만 않으면 된다 | 홈에만 맞는다. 글은 문서형이어야 한다 |
| 8 한국 플랫폼 | 한국어 긴 글과 코드를 읽기 좋게 | velog, 토스 기술 블로그, 브런치스토리, 네이버 블로그 | 쉬움. 목차 현재 위치 표시와 무한 스크롤만 JS | velog·토스는 좋음. 브런치는 표지와 글자 모양만 참고 |

---

## 1. 문서형: Notion과 Notion 기반 블로그

### (a) 대표 레퍼런스

- **Notion 공개 페이지(\*.notion.site)**
  - 관찰한 곳 1: Notion Kit Test Suite https://transitive-bs.notion.site/Notion-Kit-Test-Suite-067dd719a912471ea9a3ac10710e7fdf
    - react-notion-x 저자의 공개 워크스페이스다. 렌더러와 CSS는 Notion 것 그대로이고, 블록 종류가 거의 다 들어 있다.
  - 관찰한 곳 2: Notion 공식 개인 블로그 템플릿 https://notion.notion.site/2fbd9896d33f48b0be01b6606e2620a5
    - https://www.notion.com/templates/personal-blog 에서 링크된 페이지다.
- **Notion Sites**(공식 게시), **Super.so**, **Oopy**(국내): 호스팅 서비스다.
- **nextjs-notion-starter-kit**, **morethan-log**, **Nobelium**: 오픈소스다. 셋 다 본문은 react-notion-x의 `NotionRenderer`로 그리고, 목록·머리·댓글 같은 바깥 틀만 직접 만들었다.
- **react-notion-x** `packages/react-notion-x/src/styles.css @d59e533 2026-08-18`: Notion 값을 옮겨 둔 CSS다. 근거로 쓰되, 아래 (c)에 적은 대로 지금의 notion.site와 값이 꽤 다르다.

### (b) 계열다운 특징

- **Notion 페이지 자체**
  - 머리: 커버 → 아이콘 → 제목 → 속성 표
  - 본문: 720px 한 칸에 블록이 같은 간격으로 쌓인다. 장식은 적다.
  - 색: 9색 글자색과 9색 배경색 팔레트
  - 블록: callout, toggle, to-do 같은 노션 고유 블록
- **Notion 기반 블로그가 원래 페이지에서 바꾼 것**

  | 곳 | 목록 | 태그·분류 | 목차 | 다크 모드 | 폭 | 글꼴 | 댓글 |
  |---|---|---|---|---|---|---|---|
  | Notion Sites | Notion DB 뷰 그대로. 템플릿은 갤러리 카드(커버, 제목, 요약, 태그, 날짜) | 뷰 탭·그룹, 헤더 검색 | 오른쪽 여백의 floating TOC. 마우스를 올리면 h2 목록 팝업 | 주인이 System/Light/Dark 중 고름. 독자용 토글은 보이지 않음 | `--content-width: minmax(auto, 720px)`, Full width 토글 | Default/Serif/Mono, 16/24 | 확인하지 못함 |
  | Super.so | Notion DB 뷰 + 템플릿 CSS. Medium 템플릿은 한 열 가로 카드 | 뷰 탭, 검색(제목만) | 옵션. `position: fixed` 오른쪽 floating TOC, 768px 이하에서는 오른쪽 아래 버튼 | 옵션. 내비 토글 | 템플릿마다 다름(Medium: 글 960, 본문 768) | Primary/Secondary 두 슬롯 | 내장 기능 확인하지 못함 |
  | Oopy | Notion DB 뷰. 블로그 템플릿은 리스트 뷰(아이콘, 제목, 태그, 날짜) | DB 옵션(검색, 뷰 숨김) | 목차 블록을 YAML로 좌우 고정. 실험 기능이고 전체 너비와 모바일에서는 안 됨 | 색상 테마 + 메뉴 스위치 | `--page-max-width: 900px`, `--content-max-width: 708px` | 폰트 선택 | Disqus, Utterances 플러그인 |
  | nextjs-notion-starter-kit | Notion 갤러리를 CSS로 개조: `repeat(auto-fill, minmax(360px, 1fr))`, 카드 radius 16px | 태그 페이지 없음, Cmd+K 검색 | 글 페이지에만, 제목 3개 이상일 때, 1300px 이상에서 sticky aside, scrollspy | next-themes system 기본 + 수동 토글 | 글 720, 목록 900, 헤더 1100 | 시스템 스택, 16px / 1.65 | 없음 |
  | morethan-log | 직접 만든 한 열 카드(그림, 카테고리 배지, 제목, 날짜, 요약, 태그) + 좌우 사이드 | `?tag=`, `?category=` 쿼리, 클라이언트 검색, Pinned | 없음 | light/dark/system + 헤더 토글(쿠키) | 바깥 1120, 본문 `max-width: 42rem` | 바깥 Pretendard, 본문 react-notion-x 스택 | Utterances / Cusdis |
  | Nobelium | 텍스트 목록(제목, 날짜, 요약), 한 쪽에 7개, `/page/N` | 정적 `/tag/[tag]` + `/search` | 직접 구현. 1024px 이상 오른쪽 sticky(`top: 65px`), 미만은 본문 위 | light/dark/auto. 독자용 토글 없음 | `max-w-2xl`(672px) | IBM Plex Sans 또는 Source Serif. 한·중·일이면 Noto Sans/Serif KR 등 | Gitalk / Utterances / Cusdis |

  [출처]
  - Notion Sites: https://www.notion.com/help/edit-and-customize-your-notion-sites , https://www.notion.com/help/public-pages-and-web-publishing , [직접 관찰] 위 개인 블로그 템플릿
  - Super: https://docs.super.so/site-options , https://docs.super.so/site-theme , [직접 관찰] https://medium.super.site/ 와 https://sites.super.so/medium/v2/style.css
  - Oopy: https://www.oopy.io/ko/guides/styles , https://www.oopy.io/ko/guides/tips-and-tricks/floating-toc , https://www.oopy.io/ko/guides/plugins , [직접 관찰] 블로그 템플릿 https://www.oopy.io/2ab13a42-d481-8120-9b12-f43deb87f7ea
  - starter kit: `transitive-bullshit/nextjs-notion-starter-kit` 아래 파일
    - `styles/notion.css @329a5e0 2026-08-18`
    - `components/NotionPage.tsx @51e39c1 2026-08-19`
    - `app/providers.tsx @51e39c1`
    - `readme.md @51e39c1`
  - morethan-log: `morethanmin/morethan-log` 아래 파일
    - `src/routes/Feed/index.tsx @3ba4400 2024-06-02`
    - `src/routes/Detail/components/NotionRenderer/index.tsx @0a2d5e1 2024-07-12`
    - `site.config.js @1a9738e`
  - Nobelium: `craigary/nobelium` 아래 파일
    - `components/BlogPost.js @94ef0ac 2023-11-14`
    - `components/TableOfContents.js @704c25a`
    - `lib/theme.js @ea3bd33`
    - `consts.js @ea3bd33`
- **목차 규칙 (react-notion-x)**
  - `hasAside = !!((hasToc || pageAside) && !page_full_width)`. 그래서 전체 너비 페이지에는 aside 목차가 없다.
  - aside는 `@media (min-width: 1300px) and (min-height: 300px)`에서만 보인다. `.notion-aside { position: sticky; top: 148px; }`.

  [출처] react-notion-x `packages/react-notion-x/src/block.tsx @dc79a30 2026-08-24`, `styles.css @d59e533`
- **본문 글꼴이 바깥과 어긋나는 문제** [직접 관찰]
  - morethan-log와 Nobelium 데모에서 본문 `.notion-text`가 바깥 글꼴(Pretendard, IBM Plex Sans)이 아니라 react-notion-x 기본 스택으로 나왔다.
  - 원인은 `.notion`이 font-family를 따로 지정하기 때문이다.

### (c) 대표 토큰: Notion 공개 페이지 [직접 관찰]

관찰 조건은 뷰포트 1440×900이다. 다크는 prefers-color-scheme: dark로 바꾼 뒤 다시 불러서 봤다. CSS 파일은 `/_assets/77281-f6c7fffcc9c9d5a0.css`(색 토큰)와 `/_assets/main-a2599b6f8c881034.css`다. 도움말의 글꼴·작은 글씨·전체 너비 설명은 https://www.notion.com/help/customize-and-style-your-content 에 있다.

- **글꼴**

  | 종류 | 스택 | 본문 크기 / 줄 간격 |
  |---|---|---|
  | Default | `ui-sans-serif, -apple-system, BlinkMacSystemFont, "Segoe UI Variable Display", "Segoe UI", Helvetica, "Apple Color Emoji", "Noto Sans Arabic", "Noto Sans Hebrew", Arial, sans-serif, "Segoe UI Emoji", "Segoe UI Symbol"` | 16px / 1.5 |
  | Serif | `Lyon-Text, Georgia, "Nanum Myeongjo", NanumMyeongjo, Batang, "Hiragino Mincho ProN", "Hiragino Mincho Pro", serif` | **17px / 1.6**. 페이지 제목도 Lyon-Text |
  | Mono | `iawriter-mono, Nitti, Menlo, Courier, monospace` | **15px / 1.6**, letter-spacing 0.055em |
  | 코드 (블록·인라인 공통) | `"SFMono-Regular", Menlo, Consolas, "PT Mono", "Liberation Mono", Courier, monospace` | 85% |

  - 굵게는 600이다.
  - Lyon-Text, iawriter-mono는 `@font-face`로 `/_assets/`에서 받는다. 다시 써도 되는 라이선스인지는 확인하지 못했다.
- **크기와 간격**
  - 페이지 제목: 40px / 700 / 1.2
  - Small text를 켜면 본문 14px, 제목 32px
  - 모바일(375px)에서는 본문 16px / **22px**, 제목 28px
  - 제목 블록(h2·h3·h4 태그)

    | 블록 | 크기 | 굵기 / 줄 간격 | 블록 위 padding | 블록 아래 padding |
    |---|---|---|---|---|
    | H1 | 1.875em(30px) | 600 / 1.3 | 30px | 6px |
    | H2 | 1.5em(24px) | 600 / 1.3 | 26px | 6px |
    | H3 | 1.25em(20px) | 600 / 1.3 | 22px | 6px |

  - 문단: 감싼 칸 padding 6px에 글자 칸 padding 2px이 더해져, 한 줄 문단 블록 높이가 40px이다.
  - 목록 항목 간격은 약 30px이다.
  - callout·quote·code·image·table 블록은 바깥 padding이 8px이다.
- **폭**
  - 기본: `.layout{--content-width:minmax(auto,720px);--margin-width:minmax(96px,1fr);…}`. 본문 칸 720px에서 좌우 8px을 빼면 글자 폭은 704px이다.
  - 전체 너비: `.layout.layout-wide{--content-width:1fr;--margin-width:96px}`
  - 모바일: `.layout.layout-phone{--content-width:1fr;--margin-width:18px}`
  - 커버: `height: 30vh; max-height: 280px; object-fit: cover`. 모바일에서는 200px이다.
  - 이모지 아이콘: 78px. 커버가 있으면 margin-top −42px이다.
- **색**

  | 역할 | 토큰 | 라이트 | 다크 |
  |---|---|---|---|
  | 페이지 배경 | `--c-bacPri` | `#fff` | `#191919` |
  | 보조 배경 | `--c-bacSec` | `#f9f8f7` | `#202020` |
  | 본문 글자 | `--c-texPri` | `#2c2c2b` | `#f0efed` |
  | 보조 글자(캡션) | `--c-texSec` | `#7d7a75` | `#ada9a3` |
  | 구분선 | `--ca-borPriTra` | `rgba(28,19,1,0.11)` | `#ffffeb1a` |
  | 표 테두리 | `--c-borPri` | `#e6e5e3` | `#383836` |
  | 코드 블록 배경 | `--ca-graBacPriTra` | `rgba(66,35,3,0.03)` | `rgba(252,252,252,0.03)` |
  | 인라인 코드 배경 | `--ca-bacIntTra` | `#211b170d` | `#ffffff0e` |
  | 체크박스(체크됨) | `--c-bluBacAccPri` | `#2783de` | 같음 |

- **팔레트** (글자색은 라이트·다크가 같다. 다크 블록에 `*TexSec` 재정의가 없다)

  | 색 | 글자 | 글자 배경(라이트 / 다크) | 블록 배경(라이트 / 다크) |
  |---|---|---|---|
  | gray | `#7d7a75` | `#2a1c0012` / `#ffffeb1a` | `#f0efed` / `#383836` |
  | brown | `#9f765a` | `#8b2e0016` / `#ffb18131` | `#f5ede9` / `#45362d` |
  | orange | `#d27b2d` | `#e0650121` / `#ff934b47` | `#fbebde` / `#53361f` |
  | yellow | `#cb9434` | `#d3a80023` / `#ffcd4b3d` | `#f9f3dc` / `#504425` |
  | green | `#50946e` | `#00642d17` / `#6cffac28` | `#e8f1ec` / `#263d30` |
  | blue | `#387dc9` | `#007cd718` / `#439bff3d` | `#e5f2fc` / `#233850` |
  | purple | `#9a6bb4` | `#6600b214` / `#c87dff33` | `#f3ebf9` / `#3c2d47` |
  | pink | `#c14c8a` | `#c5005d16` / `#ff67b13b` | `#fae9f1` / `#4e2b3c` |
  | red | `#cf5148` | `#df160018` / `#ff685c3d` | `#fce9e7` / `#502c29` |

  색 이름은 API 문서와 같다. 글자색 10개(default 포함)이고, 배경색은 앞의 9색에 `_background`를 붙인다.
  [출처] https://developers.notion.com/reference/rich-text
- 블록별 모양(callout, toggle, quote, code, divider, to-do, table, list, inline code, link, caption)은 §9에 다른 레퍼런스와 나란히 적었다.
- **react-notion-x가 지금 notion.site와 다른 점**
  - 본문 글자색: `rgb(55,53,47)`
  - 다크: 배경 `#2f3437`, 글자 `rgba(255,255,255,0.9)`
  - 팔레트가 예전 값이다(예: red `rgb(224,62,62)`). 다크 글자색도 따로 둔다.
  - quote: `1.2em`
  - 문단 간격: padding 3px 2px + margin 1px
  - 페이지 제목: 600
  - callout: radius 8px, 테두리가 보이고 배경은 투명도 0.3이다.
  - Serif/Mono 페이지 글꼴을 지원하지 않는다. `page_font`를 읽지 않는다.

  [출처] react-notion-x `styles.css @d59e533 2026-08-18` L89(`--notion-max-width: 720px`), L753(`.notion-quote`), L1185(`.notion-callout`), `block.tsx @dc79a30`

### (d) Ferry가 직접 만들 때

- **서버 렌더만으로 다 된다.** notion.site는 본문을 JS로 그리지만, 위 값은 모두 정적 CSS로 옮길 수 있다. notion.site는 블록 모양 대부분을 JS가 넣는 인라인 style로 준다. [직접 관찰]
- **JS가 필요한 곳은 목차의 현재 위치 표시(scrollspy)뿐이다.**
  - JS 없이도 서버가 h2·h3 앵커 목록을 그리고 `position: sticky`로 붙이면 쓸 만하다(판단).
  - 토글은 `<details>`로 만든다. react-notion-x가 이미 그렇게 한다(`.notion-toggle`, styles.css L1221).
- **이 계열이 전제하는 데이터**
  - 커버·아이콘: 스토리에 없다. 대표 그림을 커버 자리에 쓸 수는 있다(판단).
  - DB 속성 표: 카테고리·발행일 한 줄로 대신할 수 있다.
  - 태그·뷰 탭: 스토리에 없다.
- **한글 주의**: Default 스택에는 한국어 글꼴 이름이 없다. Notion 줄 간격 1.5는 한국 기술 블로그(1.6~1.7)보다 좁다.

---

## 2. 피드/SNS형

broco가 말한 "페이스북 같은 느낌"이 이 계열이다. Tumblr와 Substack Notes는 조사하지 않았다.

### (a) 대표 레퍼런스

- **Facebook 페이지** https://www.facebook.com/Meta
  - 로그아웃 상태에서는 로그인 모달 뒤로 머리 부분만 보인다. 글 영역에는 피드 대신 "현재 이 페이지를 이용할 수 없습니다"가 나온다.
  - CSS 변수와 머리 부분만 관찰했다. curl은 HTTP 400을 받았다.
- **Mastodon** https://mastodon.social/@Mastodon
  - 오픈소스(`mastodon/mastodon`)이고, 2026년 10월 5.0 새 디자인이다.
- **Bluesky** https://bsky.app/profile/bsky.app
  - 오픈소스(`bluesky-social/social-app`)다.
- **Threads 웹** https://www.threads.com/@zuck
  - 로그아웃 상태에서 보이는 부분만 봤다. Meta의 최신 디자인 언어다.
- **micro.blog** Alpine 테마 `microdotblog/theme-alpine`, 실사용 예 https://www.manton.org/
  - "블로그인데 피드처럼 보이는" 쪽이다. Hugo로 만든 정적 HTML이다.

### (b) 계열다운 특징

- **프로필 머리**: 커버 그림, 큰 원형 아바타, 이름, 소개, 숫자(팔로워·글 수), 탭
  - Facebook: 커버 940×348, 아바타 168px, 이름 32px/700
  - Mastodon: 커버 높이 160px, 아바타 80px
  - Bluesky: 배너 600×150, 아바타 90px
  - Threads: 커버 없음. 이름은 왼쪽, 84px 아바타는 오른쪽이다.
- **글 카드**: 제목 없이 "아바타 + 이름 + 시간"으로 시작한다. 그 아래 본문, 링크 카드나 그림, 반응 막대(답글·리포스트·좋아요·공유)가 온다.
- **긴 글 처리**
  - Mastodon: 35줄(`MAX_LINES = 35`)이 넘으면 `max-height`로 자르고 아래 80px을 흐리게 가린 뒤 "더 보기" 버튼을 단다.
  - Bluesky: 25줄 넘으면 자르고 "Show more"를 단다. 글 자체가 300자 상한이다.
  - micro.blog: 제목 있는 글은 제목, 요약, 링크로 보인다. `<!--more-->` 앞부분만 보이고 "Read more"로 글에 링크한다. 제목 없는 짧은 글은 본문 전체를 보인다.
- **시간 표시**
  - Mastodon: 7일까지 상대 시간이고 이후에는 날짜다. `<time datetime title>`을 쓴다.
  - Threads·Bluesky도 `title`에 전체 날짜를 넣는다.
- **목록 넘기기**: Mastodon과 Bluesky는 무한 스크롤이다. micro.blog는 `← Newer Posts · Page N of M · Older Posts →` 링크다.

[출처]
- Mastodon: `mastodon/mastodon` 아래 파일
  - `app/javascript/mastodon/components/status/content.tsx @12cd067 2026-11-24`
  - `…/status/content.module.scss @45b42f3 2026-11-25`
  - `…/mastodon/utils/time.ts @0a32b4a 2026-09-04`
  - `…/components/scrollable_list/index.jsx @9390d7d 2026-10-21`
- Bluesky: `bluesky-social/social-app` 아래 파일
  - `src/view/com/posts/PostFeedItem.tsx @9e68f0b 2026-11-18`
  - `src/lib/constants.ts @f8950a8 2026-11-19`
  - `src/view/com/posts/PostFeed.tsx @efb9105 2026-11-18`
- micro.blog: `microdotblog/theme-alpine` 아래 파일
  - `layouts/partials/post-item.html @36b4b1f 2023-12-26`
  - `layouts/partials/pagination.html @0cd0b9f 2019-10-10`
- micro.blog 도움말 "Post summaries" https://help.micro.blog/t/post-summaries/3643
- [직접 관찰] 위 다섯 주소

### (c) 대표 토큰

| | Facebook | Mastodon | Bluesky | Threads | micro.blog Alpine |
|---|---|---|---|---|---|
| 가운데 열 | 확인하지 못함(커버 `max-width: 940px`) | 600px | `CENTER_COLUMN_WIDTH = 600` | `max-width: 640px` | `#wrapper { max-width: 700px }` |
| 글꼴 | `system-ui, -apple-system, BlinkMacSystemFont, Segoe UI Historic, Segoe UI, Helvetica, Arial, sans-serif` | `--font-body: Inter, sans-serif` | `InterVariable, system-ui, -apple-system, …` | `system-ui, -apple-system, "system-ui", Roboto, Helvetica, Arial, sans-serif` | `17px "Avenir Next", Avenir, "-apple-system", Helvetica, Arial, sans-serif` |
| 본문 크기 / 줄 간격 | 확인하지 못함 | 피드 15px / 21.9px, 글 페이지 18px / 26.28px | 피드 15px / 20px, 글 페이지 16.9px / 22px | 15px / 21px | 17px / 1.7 |
| 카드 구분 | 회색 바탕 `--web-wash` 위 카드. `--card-corner-radius: 12px`, `--shadow-base: 0 1px 2px rgba(0,0,0,0.2)` | 선만. `border-bottom` 0.5px, radius 0. padding 12px 16px 8px | 선만. `border-top: 1px solid rgb(220,226,234)` | 둥근 카드. `border-radius: 0 0 24px 24px`, `box-shadow: rgba(0,0,0,0.04) 0 0 12px 0`, 글 사이 0.5px `rgb(213,213,213)` | 상자 없음. 1px `#eee` 선, `margin: 42px 0 48px 0` |
| 아바타 (글 / 프로필) | 확인하지 못함 / 168px | 40 / 80px | 42 / 90px | 36 / 84px | 사이트 그림 26px |
| 색 (라이트) | 바탕 `#F2F4F7`, 카드 `#FFFFFF`, 글자 `#080809`, 보조 `#65686C`, 강조 `#0866FF`, 구분선 `#D0D3D7` | 바깥 `#f9f7fc`, 열 `#fff`, 글자 `#21212c`, 링크 `#47309c` | 배경 `#fff`, 글자 `#000`, 보조 `rgb(64,81,104)`, 강조 `rgb(0,106,255)` | 배경 `#fff`, 글자 `#000`, 보조 `rgb(153,153,153)` | 본문 `#666`, 제목 `#000`. 링크는 `box-shadow: inset 0 -2px 0 #DEDEDE` 밑줄 |
| 색 (다크) | 바탕 `#1C1C1D`, 카드 `#252728`, 글자 `#E2E5E9`, 보조 `#B0B3B8` | 바깥 `#07060e`, 열 `#15151e`, 글자 `#eeedf3`, 링크 `#d1c7ff` | 배경 `rgb(21,29,40)`, 글자 `#fff`, 보조 `rgb(171,184,201)` | 확인하지 못함 | 색 정의 없음 |

[출처]
- Facebook: [직접 관찰] `.__fb-light-mode`/`.__fb-dark-mode` CSS 변수
- Mastodon: `app/javascript/styles/mastodon/basics.scss @7d79431 2026-11-24`, `…/tokens/theme/_light.scss`·`_dark.scss @885e3c2 2026-11-10`, `…/components/status/styles.module.scss @fef433b 2026-11-17`
- Bluesky: `src/components/Layout/const.ts @366cf7e 2026-05-19`, `src/alf/fonts.ts @f87fdd2 2026-08-25`
- Threads: [직접 관찰]
- micro.blog: `theme-alpine` `static/assets/css/style.css @ccecf1e 2024-06-12`, `alpine.css @e219861 2024-02-09`

### (d) Ferry가 직접 만들 때

- **서버 렌더만으로 되는 것**
  - 한 열 카드 목록. 선으로 나누는 방식과 회색 바탕 위 흰 둥근 카드 방식 모두 CSS만으로 된다.
  - 프로필 머리(커버, 아바타, 블로그 이름, 소개)
  - 탭 대신 카테고리 링크
  - `<time datetime title>`에 서버가 찍은 날짜
  - micro.blog는 이 전부를 정적 HTML로 한다.
- **JS가 필요한 것과 물러서는 법**

  | 기능 | JS 없을 때 |
  |---|---|
  | 줄 수로 자르고 펼치기 | 목록에는 제목 + 요약만 두고 "더 읽기" 링크로 글 페이지에 보낸다. 블록을 그리는 곳도 글 페이지 하나로 남는다(판단) |
  | 무한 스크롤 | `?page=N` 링크 |
  | 상대 시간 갱신 | 서버가 찍은 날짜. 캐시된 HTML의 상대 시간은 금방 낡는다 |
  | 그림 가로 넘기기 | CSS scroll-snap. 에디터의 그림 블록과 모양이 같아야 한다 |

- **스토리 범위 밖**
  - 반응 막대, 팔로워 수, 팔로우, 답글, 리포스트, 인용 글은 모두 범위 밖이다.
  - 빈 반응 막대로 흉내 내지 말고 빼는 것이 맞다(판단). 프로필 숫자 자리는 글 수와 카테고리 수로 바꿀 수 있다(판단).
  - 제목 없는 짧은 글을 피드에 섞으려면 새로운 종류의 글이 필요하다. 스토리에는 없다.
- **링크 미리보기**: 그림 없는 글에도 `og:image`가 필요하다.
  - Bluesky: 그림이 있으면 첫 그림으로 `summary_large_image`, 없으면 아바타로 `summary`를 쓴다(`bskyweb/templates/post.html @fadcd21 2026-10-05`).
  - micro.blog: 자동으로 만든 PNG를 쓴다. [직접 관찰]

---

## 3. 캔버스/보드형

**Muse 가정**: broco가 말한 Muse는 museapp.com의 공간형 사고 도구(iPad·Mac)로 가정했다.
- 이 앱은 2026-06-11 4.0에서 **Allume**로 이름을 바꿨다. museapp.com은 `301 → https://allume.com`이다.
- Allume FAQ에 따르면 Muse 이름과 상표를 팔아서 바꾼 것이고, 운영자·앱·데이터는 그대로다.
- 다른 "Muse" 후보도 확인했다. 아래 어느 것도 블로그용 테마는 아니라서 가정에서 뺐다.
  - Adobe Muse: 단종된 사이트 빌더다. 공식 KB는 403이라 확인하지 못했다.
  - Framer 마켓의 이름이 비슷한 템플릿들: Musee, The Muse, Musegrid, MUSE STUDIO, Musera
  - Ghost나 티스토리의 "Muse" 테마는 찾지 못했다.

[출처] [직접 관찰] https://allume.com/updates/ ("4.0 Jun 11th, 2026"), https://allume.com/allume-faq/ , `curl -I https://museapp.com`

Pinterest는 조사하지 않았다.

### (a) 대표 레퍼런스

- **Muse → Allume** https://allume.com (블로그 격인 Memos: https://allume.com/memos/)
  - 카드, 잉크, 그림, PDF, 링크를 자유 배치하는 보드이고, 보드 안에 보드가 들어간다.
- **Are.na** https://www.are.na/are-na-team/are-na-press
  - 채널 안의 블록을 정사각 격자로 모은다.
- **Cosmos** https://www.cosmos.so/linusrogge
  - 그림 masonry 보드다.

### (b) 계열다운 특징

- **Allume 앱** (공식 스크린샷 기준, `media.allume.com/website/2026/v4.0/screenshots/`)
  - 회색(라이트) 또는 검정(다크) 단색 캔버스 위에 카드가 자유 위치로 놓인다. 점 격자는 보이지 않았다.
  - 카드 종류: 얇은 테두리 텍스트 카드, 파비콘·제목·도메인이 든 링크 카드, 그림, 하위 보드 카드(미니 그림 + 제목)
  - 하위 보드는 확대해서 들어간다. 위에는 브레드크럼, 아래에는 떠 있는 툴바가 있다.
  - 2020년 메모 "Infinite canvas"는 무한 자유도가 오히려 길을 잃게 한다고 보고, 페이지 같은 구조를 둔 이유를 설명한다. (https://allume.com/memos/2020-12-infinite-canvas/)
- **Allume 웹사이트**는 캔버스가 아니다.
  - Hugo 정적 사이트다(`<meta name="generator" content="Hugo 0.154.5">`).
  - 메모 글은 `<main class="widthS">` 안에 `<aside>`(← All memos, 날짜)와 `<article>`가 이어지는 한 단 문서다.
- **Are.na**
  - 테두리, 그림자, 둥근 모서리가 없는 정사각 블록 아래에 한 줄 제목이 붙는다.
  - 블록을 누르면 URL이 `/block/{id}`로 바뀌며 모달이 뜬다. 같은 URL을 직접 열면 단독 페이지다.
- **Cosmos**
  - 3열 masonry다. 항목을 누르면 모달이 아니라 새 페이지 `/e/{id}`로 간다.

### (c) 대표 토큰

- **Allume 웹** (`/assets/styles/colors.css`, `main.css`, `memo.css`)
  - 색 (라이트 → 다크)
    - 앱 배경 `--lm-bg-primary: #F1F0EE` → `#141311`
    - 앱 카드 `--lm-bg-secondary: #E9E8E7` → `#262525`
    - 사이트 배경 `--lm-light-beige: #F9F7F4` → `#343434`
    - 본문 `--lm-text-primary: #272624` → `#D8D3C8`
    - 강조 `--lm-accent-purple: #803EDE` → `#8C63F5`
    - 그림자 `rgba(39, 38, 36, 0.1)` → `rgba(0, 0, 0, 0.3)`
  - 다크 모드: `@media (prefers-color-scheme: dark) { :root:not([data-theme]) {…} }`에 `[data-theme]` 수동 토글을 더했다.
  - 글꼴: `--typeface-sans: 'Marat Sans', -apple-system, …`, `--typeface-serif: 'Marat', 'Palatino', serif`. `html { font-size: 19px; line-height: 1.3 }`
  - 폭: `.widthS { max-width: 940px; padding: 0 30px }`
  - 메모 본문 계산값(1024px 화면): p `20.1856px / 26.2413px`, h1 Marat 50.38px
  - 메모 안의 요소
    - 인용: `border-left: 3px solid`, 안쪽 p는 세리프 32px italic
    - 그림: `border-radius: 6px`
    - 그림 두 장 나란히: `grid-template-columns: repeat(2, 1fr); grid-gap: 12px`

  [출처] [직접 관찰] https://allume.com/memos/2020-12-infinite-canvas/ 와 그 CSS
- **Are.na** (채널 HTML의 인라인 Stitches CSS)
  - 격자: `grid-template-columns: repeat(auto-fill, minmax(260px, 1fr))`, column-gap `15px`, row-gap `45px`. 520px 이하에서는 `minmax(150px, 1fr)`, 간격 5px이다.
  - 계산값: 열 288px, 그림 288×288, 제목 12.5px / 16.875px `rgb(105,105,105)`
  - 글꼴: `'areal', 'areal Fallback', Arial, Helvetica, sans-serif`
  - 테마: 다크(`--colors-gray0:#000`)와 웜(`--colors-gray0:#F5F1F0`) 테마 클래스가 있다.

  [출처] [직접 관찰] 위 채널 주소
- **Cosmos**
  - masonry는 JS가 계산한 절대 배치다. 항목마다 `position: absolute; left: 330.667px; width: 298.667px; transform: translateY(…)`를 받는다.
  - 간격 `--grid-gap: 32px`, 타일 모서리 3px
  - 글꼴: `cosmosOracle` 16px / 24px

  [출처] [직접 관찰] 위 Cosmos 주소

### (d) Ferry가 직접 만들 때

- **서버 렌더로 되는 것**
  - 정사각 격자(`auto-fill + minmax`). 다만 서버가 작은 그림을 만들어 둬야 한다.
  - 좌표가 정해진 보드. Blento 방식처럼 서버가 카드 좌표를 CSS 변수로 찍고 `position`과 컨테이너 쿼리로 놓는다(§7).
  - 하위 보드 대신 일반 링크로 새 주소를 연다.
  - 잉크는 서버가 SVG 경로로 그릴 수 있다.
- **JS가 필요한 것과 물러서는 법**

  | 기능 | JS 없을 때 |
  |---|---|
  | 팬·줌 | `overflow: auto` 스크롤 |
  | 드래그 | 주인 화면에만 둔다 |
  | 진짜 masonry(순서를 지키며 빈틈없이 쌓기) | 다음 셋 중 하나 |
  | 모달 | 진짜 `<a href>`로 그냥 이동(Are.na도 진짜 URL을 쓴다) |

  - masonry의 대안 셋
    - CSS `columns`: 읽는 순서가 열 단위(위→아래)로 바뀌어 최신순 목록과 어긋난다.
    - CSS `display: grid-lanes`: MDN이 Experimental이고 Baseline이 아니라고 적는다.
    - 서버가 그림 비율을 알고 미리 배치하기
- **모바일**: 절대 배치는 좁은 화면에서 줄바꿈이 안 된다. 같은 DOM을 미디어쿼리로 일반 흐름 목록으로 바꿔야 한다. 그러려면 DOM 순서가 곧 읽는 순서여야 한다(판단).
- **긴 글**은 세 사례 모두 문서형 페이지로 다룬다. "캔버스 홈 + 문서형 글 페이지"가 자연스럽다.
- **스토리 범위 밖**
  - 보드 배치를 주인이 직접 편집하는 화면
  - 연결(connect)·저장·추천
  - 협업

---

## 4. 매거진/에디토리얼형

Ghost Edition·Headline 테마는 보지 않았다. 지금의 Ghost 기본 테마인 Source로 대신했다.

### (a) 대표 레퍼런스

- **Ghost Casper** https://github.com/TryGhost/Casper (v5.12.5)
  - Ghost의 오래된 기본 테마다. 매거진형 홈의 원형이다.
- **Ghost Source** https://github.com/TryGhost/Source (v1.7.6)
  - 저장소 설명이 "The default theme for Ghost"다. 홈 배치를 설정으로 바꾼다.
- **Medium 글 페이지**
  - 680px 한 단에 세리프 본문을 쓴다.
  - 관찰한 글: https://karpathy.medium.com/software-2-0-a64152b37c35 , https://netflixtechblog.com/java-21-virtual-threads-dude-wheres-my-lock-3052540e231d
- **Substack 글 페이지** https://on.substack.com/p/introducing-lists-on-substack
  - 끌어온 인용, 콜아웃, 접기, 각주를 갖췄다.

### (b) 계열다운 특징

- **홈**
  - Casper
    - 사이트 커버 위에 제목이 가운데 놓인다(`min-height: 560px`).
    - 글 목록은 6열 그리드이고 카드가 2칸씩 차지한다.
    - 첫 글은 1001px 이상에서 6칸 전체를 쓰고, 그림 2/3와 글 1/3로 나뉜다.
    - 둘째·셋째 글은 3칸씩이다.
    - 991px 이하는 2열, 767px 이하는 1열이다.
  - Source
    - 머리: `header_style`로 Landing, Highlight, Magazine(16열 그리드에 가운데 대표 글 8칸), Search, Off 중 하나를 고른다.
    - 목록: `post_feed_style`로 List(그림 220px, 비율 1.618)와 Grid(`repeat(auto-fit, minmax(248px, 1fr))`) 중 하나를 고른다.
- **카드 구조**: 그림(Casper 55% 높이, Source 16:9) → 주 태그 → 제목 → 요약 2~3줄 → 날짜와 읽는 시간. 그림자와 둥근 모서리는 없다.
- **글 머리**: 주 태그 → 제목 → 요약(custom_excerpt) → 저자(아바타, 이름, 날짜, 읽는 시간) → 대표 그림
  - Casper의 대표 그림은 Wide/Full/Small/Hidden 중에서 고른다.
- **폭 그리드 `.gh-canvas`**
  - 구조: `[full-start] minmax(gap,1fr) [wide-start] … [main-start] min(720px, 100% - gap*2) [main-end] … [wide-end] … [full-end]`
  - 본문 그림은 `.kg-width-wide`(넓은 칸)나 `.kg-width-full`(화면 전체)로 본문보다 넓게 나간다.
- **장식**
  - Source: 첫 글자 크게 쓰기(drop cap) 옵션
  - Medium: 점 세 개 구분선
  - Substack: 본문 밖으로 120px 나가는 끌어온 인용

[출처]
- Casper `TryGhost/Casper`
  - `assets/css/screen.css @fd63826 2026-10-19`
  - `post.hbs @9a5a12a 2026-09-01`
  - `index.hbs @f05fad3 2026-04-24`
  - `partials/post-card.hbs @234d9f1 2026-10-19`
  - `package.json @e8806a8 2026-12-01`
- Source `TryGhost/Source`
  - `assets/css/screen.css @aebf481 2026-10-08`
  - `home.hbs @06e42c6 2026-10-07`
  - `post.hbs @c319894 2026-11-02`
- Medium, Substack: [직접 관찰]

### (c) 대표 토큰

| | Casper | Source | Medium | Substack |
|---|---|---|---|---|
| 본문 칸 | `--content-width` 720px, 넓은 칸 1200px | 본문 720px, 넓은 칸 1320px(글 페이지 1120px) | `max-width: 680px` | `.container{width:728px}` |
| 본문 글꼴 | 기본 "Elegant serif" → `Georgia, Times, serif` | `Inter, -apple-system, …`. 세리프는 `"EB Garamond", Georgia` | `source-serif-pro, Georgia, Cambria, "Times New Roman", Times, serif` | 기본 `'Spectral', serif`. 출판물마다 바꿈(on.substack은 Lora) |
| 본문 크기 / 줄 간격 | 20px / 32px (650px 이하 18px) | 17px / 1.6, letter-spacing −0.01em | 20px / 32px, `#242424` | 기본 19px. 관찰은 20px / 32px `#363737` |
| 글 제목 | `clamp(3.2rem, 5vw, 5.2rem)` 800 / 1.05 (1rem=10px) | `clamp(3.4rem, 1.36vw + 2.85rem, 4.6rem)` / 1.1 | `sohne, "Helvetica Neue", …` 42px / 52px, 700 | 32px / 36px, 600 |
| 본문 제목 | h2 2.8rem, h3 2.4rem | h2 1.6em, h3 1.3em. 제목 위 56px | h2 sohne 24px / 30px, 600 | h2 1.625em, h3 1.375em |
| 색 (라이트) | 글자 `#15171A`, 보조 `#979797`, 강조색은 관리 화면에서 설정 | 글자 `#15171a`, 보조 `rgb(0 0 0 / .55)`, 선 `rgb(0 0 0 / .08)` | 글자 `#242424`, 보조 `#6b6b6b` | 보조 `#868787`, 인용 막대 `#FF6719` |
| 다크 | `color_scheme` Light/Dark/Auto. 배경 `#151719`, 본문 `rgba(255,255,255,.75)` | `prefers-color-scheme` 동작은 소스에서 찾지 못함 | `light-dark(#ffffff, #171717)`, 글자 `light-dark(#242424, #e5e5e5)` | `.dark-mode` 클래스 |
| 코드 블록 | 배경 `#15171A`, 글자 `#e5eff5`, 1.4rem / 1.5em, radius 5px | 배경 `rgb(0 0 0/.05)`, radius 6px, `"JetBrains Mono"` 1.5rem | 배경 `#f9f9f9`, 1px `#e5e5e5`, radius 4px, padding 32px, 14px | 13px / 20px, radius 8px, padding 20px |
| 그림 캡션 | 1.3rem, `rgba(0,0,0,.5)`, 가운데 | — | sohne 14px / 20px `#6b6b6b`, 가운데 | 15px / 20px `#868787`, 가운데 |

- 네 곳 모두 글꼴 스택에 한국어 글꼴 이름이 없다.
- Source는 배경 명도를 JS로 계산해 글자색 클래스를 붙인다. JS가 꺼지면 `@media (scripting: none)`에서 배경을 `#fff`로 되돌린다. JS 없는 화면을 따로 챙긴 예다.

[출처] 위 (b)의 파일들. Medium·Substack은 [직접 관찰]이다.

### (d) Ferry가 직접 만들 때

- **서버 렌더로 되는 것**: 폭 그리드, 카드 격자, 첫 글 크게, drop cap, 다크 모드(`prefers-color-scheme`). 모두 CSS뿐이다.
- **JS가 필요한 것과 물러서는 법**
  - Casper 무한 스크롤
    - `.pagination`은 `display:none`이고 `html.no-infinite-scroll`일 때만 보인다. **JS를 끄면 2쪽으로 갈 길이 없다.**
    - Ferry는 페이지 링크를 기본으로 두고, 스크롤 불러오기는 덧붙이는 쪽이 맞다.
    - [출처] Casper `assets/js/infinite-scroll.js @88ca182 2022-12-08`
  - 그림 확대(PhotoSwipe): 원본 그림 링크로 대신한다.
  - Ghost 토글 카드: JS가 없으면 내용이 안 보인다(§9).
- **전제하는 데이터**
  - 글마다 대표 그림: 링크 미리보기 때문에 Ferry에도 필요하다.
  - 요약(부제목): 지금 스토리에는 없다.
  - 읽는 시간: 서버에서 계산할 수 있지만 스토리에는 없다.
  - Featured(대표 글) 지정: 스토리에 없다. 첫 글을 크게 하는 배치는 "가장 최근 글"로 대신할 수 있다(판단).
  - 그림 폭 선택(wide/full): 에디터의 그림 블록에 폭 옵션이 있어야 한다(판단).
  - 구독 CTA, 회원 잠금, 박수, 팔로우: 범위 밖이다.

---

## 5. 미니멀 텍스트형

joshwcomeau.com은 조사하지 않았다.

### (a) 대표 레퍼런스

- **Bear Blog** https://bearblog.dev
  - 소스는 `HermanMartinus/bearblog`(Django)다.
  - 라이선스는 "Bear Blog License 2.0"이고, 호스팅 서비스로 제공하는 것을 금지한다.
- **overreacted.io**: Dan Abramov의 블로그다. 소스는 `gaearon/overreacted.io`(Next.js 정적 생성)다.
- **paulgraham.com**: 1990년대식 표 레이아웃의 극단적 미니멀이다. 소스 저장소는 없다.
- **leerob.com**: 현대 개발자 블로그의 비교 대상으로 넣었다. 실사이트 소스는 확인하지 못했고, 값은 실사이트 CSS에서 직접 뽑았다.

### (b) 계열다운 특징

- **홈**
  - Bear: `ul.blog-posts`. 한 줄에 `<time>날짜</time>`와 제목 링크만 있다. 그림은 없다.
  - overreacted: 제목, 날짜, 한 줄 요약
  - leerob: `a.blog-row`. 제목과 오른쪽 `<time>`, 아래 구분선
  - paulgraham: 표의 행마다 제목 링크만 있다.
- **머리와 꼬리**: 머리는 사이트 제목과 텍스트 링크 한 줄, 꼬리는 한 줄이다.
- **다크 모드**: `prefers-color-scheme` 미디어쿼리뿐이고 전환 버튼은 없다(Bear, overreacted).

### (c) 대표 토큰

| | Bear Blog (저장소 default.css) | overreacted.io | paulgraham.com | leerob.com |
|---|---|---|---|---|
| 본문 폭 | `--width: 800px` (herman.bearblog.dev 실사이트는 720px) | `max-w-2xl` = 42rem(672px) | `<table width="435">` | `--content-width: 600px` |
| 글꼴 | `Verdana, sans-serif` | 본문 Merriweather, 제목 Montserrat 900. 둘 다 `subsets: ["latin"]`만 받음 | `verdana` 13px | `"Iowan Old Style", "Palatino Linotype", Palatino, Georgia, serif` |
| 크기 / 줄 간격 | 1em, main `line-height: 1.6` | 16px / 28px, h1 40px / 44px | 13px / normal | 17px / 1.6 |
| 색 (라이트) | 배경 `#fff`, 본문 `#444`, 제목 `#222`, 링크 `#3273dc` | 글자 `#222`, 링크 `#d23669`, 인라인 코드 배경 `rgba(255,229,100,0.2)` | `bgcolor="#ffffff" text="#000000" link="#000099"` | 본문 `#282828`, 보조 `#676767` |
| 색 (다크) | 배경 `#01242e`, 본문 `#ddd`, 링크 `#8cc2dd` | 배경 `rgb(40,44,53)`, 글자 `rgba(255,255,255,0.88)`, 링크 `#ffa7c4` | 없음 | `.dark` 클래스 `--bg:#1a1a1a` (켜는 방법은 확인하지 못함) |
| 코드 블록 | 서버 Pygments `friendly`. `.highlight { background: rgba(128,128,128,0.1); padding: 1px 15px }` | 빌드 때 rehype-pretty-code Overnight Slumber. 배경 `#232936`, 14px, radius 12px. 550px 이하는 양옆까지 꽉 참 | 없음 | 서버 sugar-high. 배경 `#f3f3f2`, radius .45rem, 13px / 1.75 |
| 인용 | 1px 왼쪽 선, italic | `border-l-[3px] border-current italic opacity-80` | 없음 | 2px 왼쪽 선, 글자 `#504945` |
| 링크 미리보기 그림 | 대표 그림. 없으면 `/static/og-image.png` | 글마다 1200×630을 빌드 때 생성 | 없음(OG·viewport 메타 없음) | 글마다 생성 |

[출처]
- Bear: `templates/styles/blog/default.css @e52d0d3 2026-10-14`, `templates/snippets/post_list.html @fe49ea4 2026-03-04`, `blogs/templatetags/custom_tags.py @051b8eb 2026-09-29`, `templates/snippets/seo_tags.html @37abaaf 2026-03-04`
- overreacted: `app/fonts.ts @371f556 2025-06-11`, `app/[slug]/markdown.css @e51c3b1 2025-12-18`, `app/global.css @d47d28c 2025-06-17`, `app/[slug]/opengraph-image.tsx @78099db 2025-04-17`
- paulgraham.com, leerob.com: [직접 관찰] https://paulgraham.com/greatwork.html , https://leerob.com/agents

### (d) Ferry가 직접 만들 때

- **전부 서버 HTML과 CSS로 된다.** JS가 하나도 필요 없다. 날짜 형식도 서버에서 정해 찍으면 된다.
- **콜아웃·토글·할 일의 기본 모양이 거의 없다.**
  - Bear: admonition과 task list 마크다운 플러그인은 켜져 있지만 CSS가 없다.
  - 그래서 Ferry가 직접 정해야 한다.
  - leerob의 `<details>` 토글이 바로 쓸 만한 예다(§9).
- **한글 주의**: Verdana, Merriweather(latin 서브셋), Iowan은 한글을 대체 글꼴로 넘긴다.
- **반면교사**: paulgraham.com에는 viewport 메타와 OG가 없다. Ferry 완료 조건 3과 모바일에 맞지 않는다.

---

## 6. 디지털 가든/위키형

### (a) 대표 레퍼런스

- **Maggie Appleton** https://maggieappleton.com
  - 소스는 `MaggieAppleton/maggieappleton.com-V3`(Astro)이고 라이선스 파일은 없다.
- **Andy Matuschak의 노트** https://notes.andymatuschak.org
  - 옆으로 쌓이는 창(stacked panes)의 원조다. 소스는 공개되어 있지 않다.
- **Obsidian Publish**
  - 공식 유료 게시 서비스다. help.obsidian.md 자체가 Publish 사이트다.
- **Quartz** `jackyzha0/quartz` (MIT)
  - v4 브랜치를 읽었다. 기본 브랜치는 이제 v5이고, 최신 릴리스는 v5.4.2(2026-12-01)다.

### (b) 계열다운 특징

- **Maggie Appleton**
  - 글 머리
    - 성장 단계 아이콘과 이름(seedling / budding / evergreen)
    - 주제 링크(`/topics/…`)
    - 날짜 두 줄 "Planted …"와 "Last tended …". 상대 날짜는 빌드 때 문자열로 굳는다.
  - 본문 아래: "N Backlinks" 카드 묶음
  - 내부 링크: 마우스를 올리면 미리보기 툴팁
- **Andy Matuschak**
  - 링크는 평범한 `<a href>`다.
  - JS가 켜지면 `?stackedNotes=` 쿼리로 노트를 옆에 쌓는다. 창 폭은 625px이다.
  - 날짜, 태그, 색인이 없다.
- **Obsidian Publish** 사이트 옵션
  - 테마(Light/Dark/Adapt to System)
  - 호버 미리보기, Stack Pages
  - 탐색기, 검색, 그래프, 목차, 백링크
- **Quartz**
  - 배치: 왼쪽에 검색·다크 버튼·Explorer, 오른쪽에 그래프·목차·백링크
  - 본문 위: 이동 경로, 날짜와 읽는 시간, 태그
  - 동작: SPA 이동과 팝오버

[출처]
- Maggie: `src/layouts/PostLayout.astro @6cde98c 2026-10-22`, `src/components/layouts/GrowthStage.astro @61198d4 2026-08-17`, `src/content.config.ts @4fdd654`
- Andy: [직접 관찰] https://notes.andymatuschak.org/z5E5QawiXCMbtNtupvxeoEX
- Obsidian: 공식 도움말 "Manage sites", "Customize your site", "Social media link previews" (help.obsidian.md)
- Quartz: `quartz.layout.ts @b34d521 2025-04-18`, `quartz.config.ts @9e58857 2025-04-26`

### (c) 대표 토큰

| | Maggie Appleton | Andy Matuschak | Obsidian Publish (`app.css`) | Quartz v4 |
|---|---|---|---|---|
| 본문 폭 | `grid-template-columns: 1fr min(72ch, 100%) 1fr` | 노트 칸 625px | `--file-line-width: 700px`, `--page-width: 800px` | 3단 `320px auto 320px`, `.page { max-width: calc(1200px + 300px) }` |
| 글꼴 | 본문 `"Canela Text", serif`, 큰 제목 `"Canela Deck"`, UI `"Lato"` | `-apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, …` | `ui-sans-serif, -apple-system, …, "Inter", …` | 제목 Schibsted Grotesk, 본문 Source Sans Pro, 코드 IBM Plex Mono |
| 크기 / 줄 간격 | 기본 20→22px(화면 폭 따라), 문단 줄 간격 200%(모바일 160%) | 17px / 24px | 16px / 1.5. 제목 h1 1.618em ~ h4 1.188em | 문단 `line-height: 1.6rem`. h1 1.75rem, h2 1.4rem |
| 색 (라이트) | 배경 `#f6f5f1`, 본문 `#353534`, 링크 `#5f023e` | 배경 `#fafafc`, 노트 흰색, 글자 `#333`, 링크 `rgba(10,132,255,1)` | 배경 `#ffffff`, 본문 `#222222`, 강조 `hsl(258, 88%, 66%)` | 배경 `#faf8f8`, 본문 `#4e4e4e`, 제목 `#2b2b2b`, 링크 `#284b63` |
| 색 (다크) | 배경 `#1c1b18`, 본문 `#c2bfba`, 링크 `#e85aab` | 관찰되지 않음 | 배경 `#1C1C1C`, 본문 `#dadada` | 배경 `#161618`, 본문 `#d4d4d4`. **JS가 `saved-theme` 속성을 붙여야만 바뀜**(미디어쿼리 없음) |
| 코드 | Shiki `night-owl`, radius 0.3em | 강조 없음, 배경 `#fafafc`, 13px / 17px | pre padding 12px 16px, radius 8px (help 사이트 기준) | Shiki `github-light`/`github-dark` 두 벌, `border: 1px solid`, radius 5px, 줄 번호 |
| 링크 미리보기 그림 | 페이지마다 `/og/<slug>.png` 생성 | 없음 | ogimage.obsidian.md가 만든 1200×630 | CustomOgImages 생성 |

[출처]
- Maggie: `src/global.css @6cde98c 2026-10-22`, `astro.config.mjs @4fdd654`
- Andy: [직접 관찰] 서버 HTML의 인라인 `<style>`
- Obsidian: [직접 관찰] https://publish.obsidian.md/app.css
- Quartz: `quartz/styles/variables.scss @4e4930e 2025-01-24`, `base.scss @c2dcc63 2026-01-08`, `syntax.scss @ea6208c`

### (d) Ferry가 직접 만들 때

- **서버 렌더로 되는 것**
  - 본문, 날짜 두 줄, 주제 링크(Ferry에서는 카테고리)
  - 백링크 카드: 링크 색인이 있다면 서버에서 그릴 수 있다. Maggie와 Quartz는 빌드 때 HTML에 넣는다.
- **JS가 필요한 것과 물러서는 법**

  | 기능 | JS 없을 때 |
  |---|---|
  | 쌓이는 창 | 일반 페이지 이동. Andy와 Quartz가 이미 진짜 `<a href>`를 쓴다 |
  | 호버 미리보기·팝오버 | 그냥 링크 |
  | 그래프 | 뺀다 |
  | Explorer | 서버가 카테고리 목록을 `<ul>`이나 `<details>`로 그린다 |
  | 다크 버튼 | `prefers-color-scheme` 기본에 버튼만 덧붙인다. Quartz처럼 JS에만 맡기면 JS 없을 때 늘 라이트다 |

- **피해야 할 구조**
  - Obsidian Publish는 일반 브라우저에 2,802바이트 껍데기와 로딩 스피너만 준다. 본문은 JS가 `.md`를 받아 그린다.
  - 크롤러 UA에만 OG 태그와 렌더하지 않은 마크다운 원문을 준다. 공식 문서도 이 동작을 설명한다.
  - Ferry 완료 조건 2와 정반대다.
  - [직접 관찰] https://help.obsidian.md/callouts , 공식 문서 "Social media link previews"
- **스토리 범위 밖**
  - 성장 단계(새 필드)
  - 마지막으로 고친 날의 노출. 지금 Ferry에는 발행일만 있다.
  - 백링크와 그래프(글 사이 링크 색인)
  - 쌓이는 창: 짧은 노트를 전제로 한 UI라 긴 공부 후기와는 잘 맞지 않는다(판단).

---

## 7. 포트폴리오/벤토 그리드형

### (a) 대표 레퍼런스

- **bento.me는 2026-02-13에 문을 닫았다.**
  - 공식 공지 "Bento is waving goodbye"(2025-12-18 게시)에 따르면 그날 종료하고, 데이터를 지우고, 페이지는 Linktree로 넘긴다.
  - 원 주소가 넘어가서 Wayback 스냅샷 `20251222114959`로 읽었다.
  - 지금 `curl -I https://bento.me/`는 `301 → https://linktr.ee`다. [직접 관찰]
  - Linktree가 인수한 날짜의 공식 출처는 확인하지 못했다.
- **Framer 공식 템플릿 Tilework**
  - https://www.framer.com/marketplace/templates/tilework/ ("A bento portfolio for designers", 무료)
  - 데모: https://tilework-portfolio.framer.website/
  - Framer 템플릿 갤러리 `framer.com/templates`는 `/marketplace/templates/`로 간다. Portfolio와 Publishing(Blogs) 카테고리가 있다.
- **astro-bento-portfolio** `Ladvace/astro-bento-portfolio` (MIT)
  - 벤토 홈과 문서형 블로그 글을 정적 HTML로 낸다.
- **Blento** `flo-bit/blento` (MIT)
  - bento.me 종료를 계기로 만든 오픈소스다. https://blento.app

### (b) 계열다운 특징

- **격자**: 고정 행 높이 격자 위에 크기가 다른 타일(1×1, 2×1, 2×2)을 span으로 섞는다.
- **타일 모양**: 모서리가 크다(24~28px). 그림자 없이 파스텔 색 면으로 구분한다. 타일 하나가 통째로 링크다.
- **Tilework 홈**: 소개(2×2), 대표 작업, 상태, 경력, 도구, 인용, 연락처 타일
  - 마우스를 올리면 타일이 4px 뜬다.
  - 390px 폭에서는 한 열이다.
  - 작업은 새 페이지로 열리고, 그 페이지도 타일 구성이다.
- **astro-bento 홈**: 4열 × 8행 격자에 카드를 놓는다(소개, 연락처, Now, Blog 등). 배경에는 80px 선 격자를 깔고 아래로 갈수록 마스크로 흐리게 한다.

### (c) 대표 토큰

- **Tilework 데모** (인라인 CSS 원문)
  - 데스크톱 격자: `grid-template-columns:repeat(4,minmax(50px,1fr));grid-auto-rows:212px;gap:12px;max-width:1152px`
  - 1199px 이하: 2열, 행 200px
  - 809px 이하: 1열, `grid-auto-rows:min-content`, gap 10px
  - 타일: `border-radius:28px`, padding 26~30px. 그림자와 테두리는 없다.
  - 색
    - 페이지 `#efeee9`
    - 타일 `#e6f6b7`, `#dde7ff`, `#ffe3d6`, `#ece3ff`
    - 강조 `#ff5b2e`
    - 어두운 타일 `#161616`
    - `prefers-color-scheme` 규칙은 0건이다.
  - 글꼴
    - 헤드라인 `Geist` 56px / 58.24px 600, letter-spacing −2.52px
    - 라벨 `"Geist Mono"` 11px
    - 본문 15px / 24px `rgba(20,20,20,0.56)`
  - 작업 페이지: 텍스트 폭 708px
- **astro-bento-portfolio**
  - 홈: `src/pages/index.astro @1f12e40 2026-11-22`의 `lg:grid-rows-8 lg:grid-cols-4 … max-w-6xl`과 `export const prerender = true`
  - 카드: `src/components/Card/index.astro @c9fa0af 2026-10-15`의 `rounded-lg border … hover:border-primary-500`
  - 색: `src/style.css @09ad0f1 2026-10-31`의 `--darkslate-500: #171717`, `--primary-500: #e63946`. 다크 전용이다.
  - 글 페이지: `src/layouts/LayoutBlogPost.astro @2aae74d 2026-11-22`의 `max-w-3xl`
- **Blento**
  - 배치 상수: `apps/web/src/lib/index.ts @1e469ad 2026-06-29`의 `COLUMNS = 8`, `margin = 16`
  - 카드 배치: `GridBaseCard.svelte @1e469ad`. `translate`와 `width`를 `calc((var(--mx) / var(--columns)) * 100cqw …)`로 계산하고, `@container grid (width >= 42rem)`에서 데스크톱 좌표로 바꾼다.
  - 모서리: `app.css @cda2c6d 2026-07-01`의 `--radius-card: 1.5rem`
  - 서버 HTML: 카드마다 `--dx/--dy/--dw/--dh` 인라인 변수가 들어 있다. [직접 관찰]

### (d) Ferry가 직접 만들 때

- **공개 화면은 전부 서버 HTML과 CSS로 된다.** 격자, span, 호버 들림(`transform` + `transition`) 모두 그렇다.
- **함정: JS 등장 애니메이션**
  - Tilework 서버 HTML의 타일은 인라인 `style="opacity:0.001;transform:translateY(24px)"` 또는 `opacity:0`으로 시작한다. `<noscript>`도 없다.
  - JS를 끄면 타일이 사실상 보이지 않을 구조다. 실제로 JS를 끄고 렌더해 보지는 않았다. [직접 관찰]
  - astro-bento는 기본 HTML에 콘텐츠가 다 있고, 등장 효과만 JS로 덧붙인다.
- **"자유 배치처럼 보이는데 JS 없이"**: Blento처럼 서버가 좌표를 CSS 변수로 찍는다. 배치 편집(드래그)만 주인 화면의 JS가 맡는다.
- **콘텐츠 대응(판단)**
  - Ferry에 맞추면 소개 타일, 최신 글 타일(대표 그림), 카테고리 타일이 된다.
  - 긴 글은 문서형 페이지(708px~48rem)로 나눈다.
  - 상태·연락 폼·방명록·반응은 범위 밖이다.

---

## 8. 한국 플랫폼

티스토리 공식 스킨은 §11에 적었다.

### (a) 대표 레퍼런스

- **velog** https://velog.io
  - 한국 개발자 공부 기록의 대표 플랫폼이다. Ferry 글(공부 후기, 코드)과 가장 가깝다.
  - 홈은 `velog-io/velog`(Next.js)가 그리고, 글 페이지는 `velopert/velog-client`(SSR)가 그린다.
- **토스 기술 블로그** https://toss.tech
  - 평이 좋은 한국 기술 블로그다.
- **브런치스토리** https://brunch.co.kr
  - 한국어 에디토리얼형의 대표다. 관찰한 글: https://brunch.co.kr/@cooljhjung/911
- **네이버 블로그**
  - 가장 큰 블로그다. SmartEditor 블록이 발행본에서 어떻게 보이는지 볼 수 있다.
  - 브라우저가 열지 못해서 curl HTML과 CSS만 봤다.

### (b) 계열다운 특징

- **velog**
  - 홈: 탭(트렌딩·최신 등), 3열 카드 격자(그림 → 제목 → 요약 3줄 → 날짜 → 저자), 무한 스크롤
  - 글 페이지: 오른쪽 목차(폭 240px, `border-left: 2px`). 1365px 이하에서는 숨기고, 스크롤로 현재 제목을 표시한다.
- **토스**
  - 홈: 그림 없는 행 목록(카테고리 칩 → 제목 → 요약), 행 사이 64px, 오른쪽 "인기 있는 글" 상자, 번호 쪽 표시
  - 글 머리: 제목 → 태그 → 저자 이름과 직함 → 날짜
  - 관찰한 두 글에서 목차는 찾지 못했다.
- **브런치**
  - 표지형 글 머리: 꽉 찬 표지(`position:fixed; height:100vh`) 위로 흰 본문이 덮으며 올라온다. 제목은 나눔명조다.
  - 표지 종류: full, half, color, text, book 등
  - 코드 블록 유형이 없다. 코드는 gist 임베드다.
- **네이버**
  - 블록은 `se-component se-{text|image|quotation|code|table|horizontalLine…}` 형태다.
  - 인용 6종, 구분선 8종, 표 레이아웃 7종처럼 장식 변형이 많다.
  - 글 주소는 iframe 프레임 페이지다. 실제 본문은 PostView.naver에 있다.

### (c) 대표 토큰

| | velog | 토스 기술 블로그 | 브런치스토리 | 네이버 블로그 |
|---|---|---|---|---|
| 본문 폭 | 768px | article 740px, 본문 700px | 텍스트 `width:700px`, 넓은 그림 940px | `--se-content-width-desktop-fit: 700px`, 기본 640px |
| 글꼴 | `-apple-system, BlinkMacSystemFont, 'Helvetica Neue', 'Apple SD Gothic Neo', 'Malgun Gothic', '맑은 고딕', 나눔고딕, 'Nanum Gothic', 'Noto Sans KR', …`. 웹폰트 없음 | `"Toss Product Sans", Tossface, "SF Pro KR", …, "Apple SD Gothic Neo", Roboto, "Noto Sans KR", …`. `unicode-range` 조각 192개, `font-display: swap` | 바깥 `"Noto Sans DemiLight", "Malgun Gothic"`. 본문은 글쓴이가 고른 글꼴(예: Nanum Myeongjo) | 기본 `se-nanumgothic, …`. 단락마다 글꼴 클래스 |
| 크기 / 줄 간격 | 18px / 1.7, letter-spacing −0.004em | 17px / 1.6, `word-break: keep-all` | `11pt / 22pt`(14.67 / 29.33px), letter-spacing .8px | 15px / 1.8 |
| 글 제목 | 48px / 72px, 800, `keep-all` | 48px / 60px, 700 | 표지 나눔명조 34pt / 40pt, 흰색 | — |
| 본문 제목 | h2 32px, h3 24px. 단락 다음 제목은 위 40px | h2 30px / 46.5px (위 40px), h3 24px | h1 28pt, h2 21pt, h3 14pt | — |
| 색 (라이트) | 글자 `#212529`, 보조 `#495057`·`#868e96`, 강조 `#12b886` | 본문 `#333d4b`, 제목 `#191f28`, 보조 `#6b7684`, 칩 `#3182f6` on `#e8f3ff` | 본문 `#333` | — |
| 다크 | 페이지 `#121212`, 요소 `#1e1e1e`, 글자 `#ececec`. `prefers-color-scheme` 기본 + `body[data-theme]` 수동 | 찾지 못함 | 인라인 변수는 있지만 다크 값은 확인하지 못함 | 확인하지 못함 |
| 코드 블록 | 배경 `#fbfcfd`, radius 4px, padding 16px, Fira Mono 14px / 21px. 서버 Prism 토큰 | Sandpack. 13px / 20px Fira Mono, 자리표시 안에 토큰 span | 없음(gist) | 배경 `#fdfdfd` 또는 `#272822`, Source Code Pro |
| 인용 | `border-left: 4px solid #20c997`, 배경 `#f8f9fa`, radius 0 4px 4px 0, padding 16px 16px 16px 32px | `::before` 2px 막대 `#333d4b`, padding-left 20px | 따옴표 그림 / 2px `#acacac` 왼쪽 선 / 1px 상자 | 6종(따옴표, 6px 선, 말풍선, 밑줄, 포스트잇, 꺾쇠) |
| 카드 | radius 4px, `box-shadow: rgba(0,0,0,.04) 0 4px 16px 0`. 마우스를 올리면 `translateY(-8px)` | 칩 radius 8px, 오른쪽 상자 radius 24px `#f2f4f6` | 홈 카드 나눔명조 24px 흰 제목 | — |

[출처]
- velog: [직접 관찰] https://velog.io/@tap_kim/multithreaded-javascript
  - `velog-io/velog` `apps/web/src/styles/global.css @ca5febf 2024-03-29`, `…/PostCard/PostCard.module.css @18a0755 2024-08-06`
  - `velopert/velog-client` `src/components/post/PostToc.tsx @939e303 2022-01-30`, `common/MarkdownRender.tsx @e85d63b 2025-12-02`, `GlobalStyles.ts @cc38776 2022-02-03`
- 토스: [직접 관찰] https://toss.tech/article/smart-web-service-cache , https://static.toss.im/tps/main-swap.css
- 브런치: [직접 관찰] 위 글과 `article-pc.*.css`
- 네이버: [직접 관찰] https://blog.naver.com/PostView.naver?blogId=naverofficial&logNo=224500174059 , https://editor-static.pstatic.net/v/basic/1.80.1/css/se.viewer.desktop.css

### (d) Ferry가 직접 만들 때

- **서버 렌더로 되는 것**
  - velog: 본문, 코드 강조, `og:image`(글 그림)가 초기 HTML에 있다.
  - 토스: 본문과 강조된 코드가 초기 HTML에 있다(`<pre>` 9개).
  - 브런치: 본문은 SSR이고, 꽉 찬 표지도 `position: fixed`와 z-index만으로 된다.
- **JS가 필요한 것과 물러서는 법**

  | 기능 | JS 없을 때 |
  |---|---|
  | 목차 현재 위치 표시와 고정 | 앵커 목록과 `position: sticky` |
  | velog 무한 스크롤 | 페이지 링크 |
  | 토스 히어로 캐러셀 | 뺀다 |
  | 브런치 gist 임베드 | Ferry 코드 블록으로 대신한다 |

- **전제하는 데이터**
  - 글마다 대표 그림: velog 카드, 브런치 표지
  - 부제목: 브런치
  - 인기 글: 토스. 조회 수가 있어야 해서 스토리에 없다.
  - 태그·시리즈: velog. Ferry에서는 카테고리가 이 자리를 대신한다.
  - 좋아요·팔로우·응원·구독: 범위 밖이다.
- **글꼴 전략은 둘 중 하나다(판단)**
  - velog처럼 시스템 글꼴만 쓰기
  - 토스처럼 웹폰트를 `unicode-range` 조각과 `swap`으로 받기
  - 브런치식 명조 표지를 쓰려면 웹폰트 용량을 관리해야 한다.
- **피할 구조(판단)**
  - 네이버의 iframe 프레임 글 주소: 프레임 쪽 응답에는 `robots noindex,follow`만 있고 og 태그가 없었다. 링크 미리보기에 불리하다.
  - 장식 인용·구분선을 그림 스프라이트로 그리는 방식(네이버, 브런치): 다크 모드에서 다루기 어렵다.

---

## 9. 노션식 에디터 블록이 발행본에서 보이는 모양

완료 조건 1(글쓰기 화면의 블록은 모두 발행본에서 같은 모양)을 맞추려면, 블록마다 발행본 모양을 정해야 한다. 라이브러리를 고르는 것이 목적이 아니므로 §9.1은 공식 문서에서 기본 블록 목록만 확인했다.

### 9.1 에디터 라이브러리의 기본 블록

| 블록 | BlockNote (기본 블록) | Tiptap StarterKit (그 밖의 공식 확장) | Editor.js (공식 도구 저장소) | Yoopta (플러그인) | 비교: Ghost Koenig 노드 |
|---|---|---|---|---|---|
| 문단 | `paragraph` | Paragraph | `paragraph` | paragraph | (리치 텍스트) |
| 제목 | `heading` (`levels` 설정, `isToggleable`로 토글 제목) | Heading | `header` | headings (HeadingOne~Three) | ExtendedHeadingNode, header 카드 |
| 글머리·번호 목록 | `bulletListItem`, `numberedListItem` | BulletList, OrderedList, ListItem | `list` | lists (bulleted, numbered) | (리치 텍스트) |
| 할 일 | `checkListItem` | 없음 (`extension-list`에 task-list, task-item) | `checklist` | lists (todo-list) | **없음** |
| 인용 | `quote` | Blockquote | `quote` | blockquote | ExtendedQuoteNode, aside |
| 콜아웃 | 기본 목록에 없음 | 없음 | `warning` | callout | callout |
| 토글 | `toggleListItem` | 없음 (`extension-details`) | 없음 | accordion | toggle |
| 코드 | `codeBlock` | CodeBlock (`extension-code-block-lowlight`) | `code` | code | codeblock |
| 그림 | `image` | 없음 (`extension-image`) | `image`, `simple-image` | image | image, gallery |
| 표 | `table` | 없음 (`extension-table`) | `table` | table | 없음 |
| 구분선 | 블록 문서 페이지에 언급 없음(확인하지 못함) | HorizontalRule | `delimiter` | divider | horizontalrule |
| 링크 카드 | 없음 | 없음 | `embed`, `link`(이름만 확인) | embed, link | bookmark, embed |
| 라이선스 | MPL-2.0. `xl-*` 패키지만 GPL-3.0 또는 상용 | MIT(StarterKit 밖 확장도 MIT) | Apache-2.0 | MIT | MIT |

- BlockNote 데모는 `file`, `video`, `audio`도 기본으로 쓴다. 저장소에는 `code-block`, `math-block`, `diagram-block`, `xl-multi-column` 패키지가 있다.
- Editor.js는 블록을 모두 바깥 플러그인으로 받는다. 저장 형식은 HTML이 아니라 `blocks` 배열의 JSON이다.
- Yoopta는 그 밖에 tabs, steps, carousel, table-of-contents, math, mention 플러그인이 있다.

[출처]
- BlockNote: https://www.blocknotejs.org/docs/features/blocks , `TypeCellOS/BlockNote` `LICENSE.txt @8a8c5c5 2025-08-08`, 저장소 `packages/` 목록
- Tiptap: https://tiptap.dev/docs/editor/extensions/functionality/starterkit , `ueberdosis/tiptap` `packages/` 목록(`@7c88016 2026-12-01`), `packages/extension-list/src/`, `extension-details/package.json`·`extension-table/package.json`의 `"license": "MIT"`
- Editor.js: https://editorjs.io/base-concepts/ , GitHub `editor-js` 조직의 보관되지 않은 저장소 이름, `codex-team/editor.js` 라이선스
- Yoopta: `yoopta-editor/Yoopta-Editor` README, `packages/plugins/` 목록(`@8abb42f 2026-05-11`), `packages/plugins/lists/src/plugin/todo-list.tsx`
- Koenig: `TryGhost/Koenig` `packages/kg-default-nodes/src/nodes/` 목록(`@8086b7c 2026-07-12`)

### 9.2 레퍼런스가 블록을 보여 주는 모양

아래 값의 출처는 §1~§8의 해당 레퍼런스와 같다. Notion 값은 §1(c)의 [직접 관찰]이다.

- **문단**
  - Notion: 16px / 1.5. 블록 사이 padding으로 한 줄 문단이 40px 간격으로 쌓인다.
  - velog: 18px / 1.7
  - 토스: 17px / 1.6, `keep-all`
  - Ghost Casper: Georgia 20px / 32px
  - Medium: 20px / 32px
  - 네이버: 15px / 1.8
- **제목**
  - Notion: 30/24/20px, 600, 1.3. 위 padding 30/26/22px
  - velog: 40/32/24px. 단락 다음 위 40px
  - Ghost Source: 2.2/1.6/1.3em. 위 56px
  - 토스: h2 30px, h3 24px
  - Notion H4와 토글 제목은 관찰하지 못했다.
- **글머리·번호 목록**
  - Notion: 단계마다 기호가 •→◦→▪(Arial 1.5em)이고, 번호는 1.→a.→i.다. 기호 칸 24px, 한 단계 들여쓰기 32px.
  - react-notion-x: 번호 순서는 같다(decimal→lower-alpha→lower-roman, `notion-utils/src/get-list-style.ts`). 글머리는 CSS상 모두 disc다.
  - Ghost Casper: 2단계 lower-alpha, 3단계 lower-roman
- **할 일**
  - Notion
    - 체크박스 16px, radius 1.5px
    - 빈 칸은 `border: 1.5px solid`, 체크되면 `#2783de`에 흰 체크
    - 체크된 글자는 `line-through`, 선 색 50%, `opacity: 0.7`
  - react-notion-x: 체크되면 `rgb(46,170,220)`, 글자 opacity 0.375
  - Quartz: 글머리 없음, 16px 체크박스 radius 3px, 체크된 글자 `line-through` + 회색
  - Obsidian: `li.task-list-item.is-checked`, 강조색 체크박스
  - Ghost, Medium, Substack, velog, 네이버: 전용 모양이 없다.
- **인용**: 대부분 왼쪽 막대다.
  - Notion: 3px currentColor, padding-inline 14px, 크기 1em
  - react-notion-x: 1.2em
  - velog: 4px `#20c997`에 배경 `#f8f9fa`
  - 토스: 2px
  - Ghost Source: 4px 강조색
  - Casper: italic + 0.3rem 막대
  - Substack: 4px 브랜드색
  - 큰 인용형도 있다.
    - Medium: sohne 28px / 40px, weight 300, 회색
    - Ghost: `kg-blockquote-alt`
    - Substack: pullquote, 위아래 선, 가운데
    - Maggie: 가운데 30ch
    - Allume: 세리프 32px italic
- **콜아웃**
  - Notion
    - 상자: `display:flex; border-radius:10px; border:1px solid transparent; background:var(--c-{color}BacSec); padding:12px`
    - 아이콘 칸 24×24, 이모지 21.6px
    - 도움말에 따르면 Default 색은 흰 바탕에 연한 회색 테두리다. 관찰하지는 못했다.
  - react-notion-x: radius 8px, padding 16px 16px 16px 12px, 보이는 테두리
  - Ghost `kg-callout-card`
    - 모양: flex, padding 1.2em 1.6em, radius 8px
    - 색 변형: `kg-callout-card-{grey|white|blue|green|yellow|red|pink|purple|accent}`. 예: blue `rgba(33,172,232,.12)`
  - Obsidian: 테두리 0, 배경 `color-mix(… 10%)`, padding 12px 12px 12px 24px, radius 8px, lucide 아이콘. 종류별 색이 있다(info 파랑, warning 주황 등).
  - Quartz: `blockquote.callout[data-callout]`. 테두리 1px, 배경 색 10% 안팎, radius 5px. note `#448aff`, warning `#db8942` 등.
  - Substack `.callout-block`: 회색 배경, radius 8px, padding 16px 32px
  - velog, 토스, Medium, 네이버: 콜아웃이 없다.
- **토글**: JS 의존 여부가 갈린다.

  | JS 없이 열린다 | JS가 없으면 내용이 숨는다 |
  |---|---|
  | Substack `.collapsed-content`: `<details>`/`<summary>` | Ghost `kg-toggle-card`: `data-kg-toggle-state="close"`에 `<button>`. 닫힌 상태를 CSS로 `height:0; opacity:0` 처리 |
  | leerob: `<details>`. 기본 마커를 숨기고 7px 삼각형을 `clip-path`로 그린 뒤 열리면 `rotate(90deg)` | Quartz 접히는 콜아웃 |
  | react-notion-x `.notion-toggle`: `<details>` | Obsidian 접히는 콜아웃 |
  | | Maggie Accordion: `.accordion-panel { display: none }` |

  - Notion: 16px SVG 삼각형이 닫히면 −90° 돌고, 하위 블록은 32px 안쪽에서 시작한다.
  - [출처] Ghost: `TryGhost/Koenig` `packages/kg-default-nodes/src/nodes/toggle/toggle-renderer.ts @53bfa36 2026-04-17`
- **코드**
  - Notion
    - 상자: 배경 `rgba(66,35,3,0.03)`, radius 10px, padding 24px 22px
    - 글자: 85%(13.6px) / 20.4px. 줄바꿈 없이 가로 스크롤
    - 언어 이름과 복사 버튼은 마우스를 올릴 때만 보인다.
  - 밝은 상자
    - velog: `#fbfcfd`, radius 4px, 14px
    - Medium: `#f9f9f9` + 1px 테두리, padding 32px
    - Ghost Source: 5% 회색, radius 6px
    - leerob: `#f3f3f2`, radius .45rem
  - 어두운 상자
    - Ghost Casper: `#15171A`, radius 5px
    - overreacted: `#232936`, radius 12px
  - 서버에서 칠하는 곳은 요약 5번과 같다.
  - Ghost는 `<pre><code class="language-x">`만 내보내고 강조는 테마에 맡긴다. 캡션이 있으면 `figure.kg-code-card`로 감싼다.
- **그림과 캡션**
  - Notion: 캡션 14px / 1.4, 보조색, padding 6px 0 6px 2px. 그림 radius 2px
  - Ghost: `figure.kg-image-card` + `kg-width-wide|full`. Casper 캡션은 1.3rem, 50% 검정, 가운데
  - Medium: 14px / 20px, 가운데
  - Substack: 15px / 20px, 가운데
  - 토스: 그림 radius 12px
  - Quartz: 그림 바로 뒤 `<em>`을 캡션처럼 띄운다.
- **표**
  - Notion: 모든 칸 `1px solid #e6e5e3`, 칸 padding 7px 9px, 14px / 20px, 가로 스크롤
  - velog: 1px 테두리, thead 아래 4px, 0.875rem
  - Ghost Casper: 가로 스크롤, nowrap, th 대문자
  - leerob: `display: block; overflow-x: auto`, `min-width: 18ch`
- **구분선**
  - Notion: 13px 높이 칸에 1px `rgba(28,19,1,0.11)`
  - velog: 1px `#dee2e6`, 위아래 32px
  - Casper: 1px `#f0f0f0`, margin 2.5em 0 3.5em
  - Medium: 점 세 개
  - Bear: 1px dashed
  - 네이버·브런치: 그림 스프라이트
- **인라인 서식**
  - Notion 인라인 코드: 빨간 글자 `#cf5148`, 배경 `#211b170d`, radius 4px, 85%, padding 0.2em 0.4em
  - Notion 링크: `text-decoration-thickness: 0.05em`, 밑줄 색 `#37352f66`, `opacity: 0.7`
  - velog 인라인 코드: 배경 `#e9ecef`, 85%, radius 3px
- **링크 카드(북마크)**
  - Ghost `kg-bookmark-card`: 1px 테두리, radius 6px. 제목 15px/600, 설명 2줄, 오른쪽 그림 33%
  - Notion 북마크 블록은 관찰하지 못했다.

---

## 10. Ghost를 가까운 본보기로 볼 때

broco는 Ghost를 보고 "나중에 Ferry는 이런 느낌이지 않을까" 했다. ADR 0013은 "Ghost로 운영하고 Ferry는 나르기만 하기"를 대안으로 검토하고 버렸다.

### 테마 구조 (사실)

- **만드는 재료**: 정적 HTML 템플릿에 Handlebars helper를 쓴다.
  - 필수 파일은 `index.hbs`(글 목록), `post.hbs`(글 하나), `package.json`(정보와 설정) 셋이다.
  - 선택 파일: `default.hbs`(바탕 레이아웃), `home.hbs`(`/`만), `page.hbs`, `tag.hbs`·`author.hbs`(없으면 `index.hbs`), `custom-{이름}.hbs`(글마다 관리 화면에서 고름), `error-404.hbs` 등, `private.hbs`
  - 폴더: `/assets`(css, fonts, images, js), `/partials`
  - `package.json`의 `config`
    - `posts_per_page`: 기본 5
    - `image_sizes`
    - `card_assets`
    - `custom`: 테마 설정
  - Ghost Admin에 올릴 때 치명적 오류를 검사한다. 전체 검사는 GScan으로 한다.

  [출처] https://docs.ghost.org/themes/structure/
- **바꿔 끼우기**
  - Settings → Site → Theme에서 "Change theme"로 공식 테마를 미리 보고 Install·Activate한다.
  - 직접 만든 테마는 `.zip`을 "Upload theme"로 올린다.
  - "Installed"에서 전에 설치한 테마로 바꾼다.
  - 작은 수정은 Code Injection, 템플릿은 "Edit Code"로 한다.
  - Ghost(Pro) Starter 요금제는 공식 테마만 쓸 수 있다.

  [출처] https://ghost.org/help/installing-a-theme/
- **기본 테마**
  - 지금 기본 테마는 Source다(저장소 설명 "The default theme for Ghost").
  - Casper는 오래된 기본 테마다(v5.12.5, `package.json` `"posts_per_page": 25`).
  - 레이아웃 특징은 §4에 있다: `.gh-canvas` 폭 그리드, 6열 카드 격자와 크게 나오는 첫 글, Light/Dark/Auto 색 설정, JS 무한 스크롤.

### 에디터와 발행 HTML (사실)

- **에디터(Koenig)**: Lexical 기반 리치 에디터다.
  - 카드는 `+` 버튼이나 새 줄에서 `/`로 넣는다.
  - `---`는 구분선이 되고, 링크를 새 줄에 붙이면 embed 또는 bookmark가 된다.
  - 도움말의 카드 목록: Images, Markdown, HTML, Gallery, Divider, Bookmark, Email content, Call to action, Public preview, Button, Callout, GIF, Toggle, Audio, Video, File, Product, Header, Embeds, Signup Card
  - 소스의 노드 목록에는 codeblock, paywall, aside도 있고, **할 일과 표는 없다.**

  [출처] https://docs.ghost.org/introduction/ , https://ghost.org/help/cards/ , `TryGhost/Koenig` `packages/kg-default-nodes/src/nodes/` (`@8086b7c 2026-07-12`)
- **발행 HTML**
  - 테마는 `{{content}}`가 내보내는 HTML 마크업과 CSS 클래스를 지원해야 한다.
  - 클래스
    - 그림: `figure.kg-image-card > img.kg-image`. 폭은 `kg-width-wide`·`kg-width-full`
    - 갤러리: `.kg-gallery-container/.kg-gallery-row/.kg-gallery-image`
    - 그 밖의 카드: `.kg-bookmark-card`, `.kg-callout-card`, `.kg-toggle-card`, `.kg-button-card`, `.kg-file-card`, `.kg-header-card`, `.kg-product-card`, `.kg-signup-card`, `.kg-audio-card`, `.kg-video-card`
    - 인용: `blockquote`, `.kg-blockquote-alt`
  - **카드 CSS·JS(`cards.min.css`, `cards.min.js`)는 Ghost가 `{{ghost_head}}`로 자동으로 넣는다.**
    - `package.json`의 `card_assets`로 일부 카드를 빼거나(`"exclude": ["bookmark", "gallery"]`) 모두 끈다(`false`).
    - 갤러리 스타일은 테마 검증 대상이다.

  [출처] https://docs.ghost.org/themes/content/
  - 실제 출력 예
    - 콜아웃: `kg-card kg-callout-card kg-callout-card-{색}` 안에 `.kg-callout-emoji`, `.kg-callout-text`
    - 토글: `<div class="kg-card kg-toggle-card" data-kg-toggle-state="close">` 안에 `<button class="kg-toggle-card-icon">`
  - [출처] Koenig `…/callout/callout-renderer.ts @4cb3d06 2026-04-17`, `…/toggle/toggle-renderer.ts @53bfa36 2026-04-17`

### 운영 모델 (사실)

- **라이선스**: MIT다. `TryGhost/Ghost` `LICENSE @24e8de3 2026-01-21`, "Copyright (c) 2013-2026 Ghost Foundation".
- **운영 주체와 수익**
  - Ghost는 스스로를 투자자에게 답하지 않는 비영리 조직이라고 설명한다. 법적으로 팔 수 없다고도 적는다.
  - 소프트웨어는 무료이고, 관리형 호스팅을 팔아 운영비를 번다.
  - 결제에 Ghost 쪽 거래 수수료는 0%라고 적는다.

  [출처] https://docs.ghost.org/introduction/ , https://ghost.org/pricing/
- **기본으로 들어 있는 기능**: 회원 가입, 유료 구독, 뉴스레터. Ghost는 멤버십이 기본으로 들어 있는 유일한 플랫폼이라고 주장한다.
  - 댓글도 기본 기능이다. 로그인한 회원만 쓸 수 있고, 전체 회원 또는 유료 회원만으로 설정한다.

  [출처] https://docs.ghost.org/introduction/ , https://ghost.org/help/commenting/
- **Ghost(Pro) 가격** (2026-12-02 확인, 연간 결제 기준 월 요금, USD)

  | 요금제 | 월 요금 | 스태프 | 회원 | 테마 | 유료 구독 | 뉴스레터 |
  |---|---|---|---|---|---|---|
  | Starter | $18 | 1 | 1,000 | 공식 테마만 | 없음 | 1개 |
  | Publisher | $29 | 3 | 1,000 | 직접 만든 테마 가능 | 있음 | 3개 |
  | Business | $199 | 15 | 표기가 다름 | 직접 만든 테마 가능 | 있음 | 10개 |
  | Custom | 별도 | 무제한 | 무제한 | | | |

  - Business 회원 한도는 요금제 카드에 1,000, 비교표에 10,000으로 서로 다르게 적혀 있다.
  - 가격 페이지는 직접 설치(self-hosting)를 따로 안내하지 않는다. GitHub 소스로 링크만 건다.

  [출처] https://ghost.org/pricing/

### Ferry와 다른 점

- **사실**
  - Ghost 에디터의 확장 단위는 "카드"다. 문단·제목·목록은 리치 텍스트와 마크다운 단축 입력으로 쓴다.
  - Koenig 노드에 할 일과 표가 없다. Notion·BlockNote(§9.1)에는 둘 다 있다.
  - 블록을 끌어 옮기거나 블록 안에 블록을 넣는 노션식 조작이 Ghost에 있는지는 확인하지 못했다.
  - Ghost 토글 카드는 JS가 없으면 내용이 숨는다. Casper는 JS가 없으면 2쪽으로 갈 수 없다. Ferry의 완료 조건 2와 어긋나는 지점이다.
  - Ghost 공식 문서에서 영감 카드처럼 주인만 보는 메모·수집 화면은 찾지 못했다.
  - Ghost 사업의 중심(회원, 뉴스레터, 유료 구독, 회원 댓글)은 Ferry 스토리에 하나도 없다.
  - Ghost 테마는 Handlebars이고, Ferry 서버는 Rust다(ADR 0011).
- **판단**
  - Ferry 시안을 나중에 '테마'로 고르게 하려면 Ghost 방식을 참고할 만하다.
    - 필수 템플릿 몇 개(목록, 글, 카테고리)를 정한다.
    - 본문 블록 HTML의 클래스 규약을 고정한다.
    - 블록 기본 CSS는 서버가 넣고 테마가 덮어쓴다.
  - 블록 기본 CSS를 서버가 책임지면, 테마가 바뀌어도 "에디터와 같은 모양" 조건을 지키기 쉽다.
  - 가져올 것: `.gh-canvas` 폭 그리드와 그림 폭 클래스, `card_assets` 방식, Source의 `@media (scripting: none)` 처리
  - 피할 것: 토글을 JS로만 여는 것, 쪽 넘김 링크를 JS가 있을 때만 숨겼다가 보이는 구조

---

## 11. 티스토리 스킨 (짧은 참고)

ADR 0013 이전 전제로 조사한 것이다. 나르기에서 티스토리를 다시 볼 때를 위해 요점만 남긴다.

- **스킨 구조**
  - `skin.html`, `style.css`, `index.xml`, 미리보기 그림, `images/`로 이루어진다.
  - 본문 HTML은 서버가 `[##_article_rep_desc_##]`로 넣는다. 스킨이 바꿀 수 있는 것은 CSS와 JS뿐이다.
  - 홈은 `<s_index_article_rep>`, 목록은 `<s_list_rep>`, 커버는 `<s_cover_group>`으로 만든다.

  [출처] https://tistory.github.io/document-tistory-skin/ (`tistory/document-tistory-skin` `@8017bc0 2024-03-15`)
- **티스토리가 자동으로 넣는 CSS**
  - `<head>`에 `…/static/style/content.css` 등을 넣고, 스킨 `style.css`는 그 뒤에 로드된다.
  - 본문은 `<div class="tt_article_useless_p_margin contents_style">`로 감싸 나온다.
  - content.css에는 `p[data-ke-size='size16']` 규칙이 주석 처리되어 있다. 인용 style2 규칙도 없다.
  - 공식 스킨 7종은 같은 `#article-view` 본문 규칙을 쓴다. 예: `p[data-ke-size='size16'] { line-height:1.75 }`, 글꼴 `-apple-system, …, "Apple SD Gothic Neo", Arial, sans-serif`.

  [직접 관찰] mangkyu.tistory.com/479, notice.tistory.com/2663 등
- **공개 HTML의 제목에는 id가 없다.** 공식 목차 기능도 찾지 못했다. 이 관찰은 docs/research/tistory-automation.md §6의 "`tm-h-N` id를 붙인다"와 다르다.
- **코드 강조는 SyntaxHighlight 플러그인**이 cdnjs highlight.js 10.7.3을 넣어 브라우저에서 한다.
- **모바일웹 자동연결을 켜면** 모바일 독자에게 스킨 대신 `/m/` 화면이 나간다.
  - 공식 스킨 안내는 반응형 스킨이면 이 기능을 끄라고 한다.

  [출처] https://notice.tistory.com/2606 , https://notice.tistory.com/2332 , 공식 스킨 소개 페이지(예: https://www.tistory.com/skin/Odyssey)
- **노션풍이라고 소개된 오픈소스 스킨은 찾지 못했다.** 가까운 미니멀 스킨 두 개는 아래와 같다.
  - `pronist/hello` `@7cbcae9 2026-10-19`
    - 글꼴: SUIT
    - 폭: 720px
    - 목차: Alpine 목차와 scrollspy
    - 다크 모드: 있음
    - 인용 style3: `p-5 rounded-md bg-h-200`(콜아웃 모양)
  - `nej1044/monolog` `@9ba3609 2026-06-08`
    - 글꼴: Pretendard
    - 폭: `--content: 720px`
    - 본문: `font-size:16.5px; line-height:1.85`
    - 다크 모드 토글과 자동 목차가 있다.

---

## 12. 시안 방향 (제안)

**이 절은 사실이 아니라 제안이다.** 앞 절의 관찰값을 근거로 골랐고, 근거가 된 레퍼런스를 방향마다 적었다. 값은 출발점이고 정답이 아니다.

### 12.0 모든 방향이 함께 쓰는 바탕

어느 방향이든 완료 조건 셋을 지키려고 같이 쓰는 것이다. 방향마다 이것과 다른 점만 적었다.

| 항목 | 제안 | 근거 |
|---|---|---|
| 한국어 본문 글꼴 | `"Pretendard Variable", Pretendard, -apple-system, BlinkMacSystemFont, "Apple SD Gothic Neo", "Malgun Gothic", "Noto Sans KR", sans-serif`. Pretendard는 SIL OFL 1.1이다(`orioncactus/pretendard` `LICENSE @0189074 2024-04-21`). 웹폰트를 피하려면 velog식 시스템 스택만 써도 된다 | velog, monolog, morethan-log 바깥 |
| 코드 글꼴 | `"SFMono-Regular", Menlo, Consolas, "Liberation Mono", monospace`, 본문의 85~88% | Notion 코드 스택, velog 14px |
| 줄바꿈 | 본문 `word-break: keep-all`, 긴 URL은 `overflow-wrap: anywhere` | 토스, velog 제목 |
| 다크 모드 | `prefers-color-scheme`를 기본으로 하고, 수동 토글은 JS로 덧붙인다 | Bear, overreacted, Maggie, Casper `auto-color`. 반면교사는 Quartz |
| 토글 | `<details>`/`<summary>`로 만들고 삼각형은 CSS로 그린다 | Substack, leerob, react-notion-x |
| 코드 강조 | 서버가 토큰 span을 넣어 보낸다 | velog, Bear, Quartz, leerob |
| 목차 | 서버가 h2·h3 앵커 목록을 그리고 넓은 화면에서 `position: sticky`로 붙인다. 현재 위치 표시만 JS | velog, Nobelium, react-notion-x(1300px) |
| 목록 넘기기 | `?page=N` 링크. 무한 스크롤은 덧붙임 | micro.blog. 반면교사는 Casper |
| 링크 미리보기 | 글에 대표 그림이 없으면 블로그 기본 그림. 글마다 그림을 자동으로 만드는 것은 그림 생성 기능이 생긴 뒤에 | Bear. 생성은 overreacted, 토스 |
| 그림 | `width`·`height` 속성으로 자리를 미리 잡는다. 캡션은 `figcaption` 14px 보조색 | Notion 캡션, Cosmos |

### 12.1 방향 한눈에 보기

| 방향 | 홈·목록 | 글 페이지 | 섞은 계열 | 새로 필요한 데이터 | JS |
|---|---|---|---|---|---|
| A 노션 그대로 | Notion 리스트 뷰 같은 한 줄 목록 | Notion 값 그대로 | 문서형 | 없음 | 없음 |
| B 노션 본문 + 블로그 목록·목차 | 제목·요약·발행일 목록 + 카테고리 칩 | Notion 블록 + 오른쪽 목차 + 한국어 읽기 값 | 문서형 + 미니멀 + 한국 플랫폼 | 요약(선택) | 목차 현재 위치만 |
| C 노션 본문 + 피드형 목록 | 프로필 머리 + 회색 바탕 위 카드 | B와 같음 | 피드형 + 문서형 | 대표 그림, 요약, 블로그 소개·아바타·커버 | 없음 |
| D 매거진 | 크게 나오는 첫 글 + 카드 격자 | 대표 그림 머리 + 넓은 그림 칸 | 매거진형 + 한국 플랫폼 | 대표 그림(필수에 가까움), 요약, 그림 폭 옵션 | 없음 |
| E 미니멀 텍스트 | `발행일 제목` 한 줄 목록 | 680px 글만 | 미니멀 + 한국 플랫폼 | 없음 | 없음 |
| F 캔버스 홈 + 문서형 글 | 종이색 보드 위 카드 | 문서형 | 캔버스형 + 문서형 | 처음엔 없음(서버가 자동 배치). 나중에 주인이 정하는 카드 좌표 | 공개 화면 없음. 배치 편집은 주인 화면 JS |
| G 벤토 홈 + 문서형 글 | 큰 모서리 타일 격자 | 문서형 | 벤토형 + 문서형 | 블로그 소개, 대표 그림 | 없음 |

### A. 노션 그대로 (문서형)

- **분위기**: Notion 페이지를 그대로 공개한 느낌이다. 에디터 화면과 발행본이 가장 닮는다.
- **홈과 카테고리 목록**
  - Oopy 블로그 템플릿처럼 한 줄에 제목, 카테고리, 발행일을 놓는다.
  - 줄 높이는 Notion 문단처럼 약 40px이고, 구분선은 `rgba(28,19,1,0.11)`이다.
- **글 페이지**
  - 대표 그림이 있으면 커버로 쓴다(`30vh`, 최대 280px).
  - 그 아래 제목 40px/700, 카테고리·발행일 한 줄, 본문 순서다.
- **토큰**

  | 항목 | 값 |
  |---|---|
  | 글꼴 | Notion Default 스택 앞에 Pretendard |
  | 본문 | 16px / 1.5. 한국어는 1.6을 시험해 볼 만하다 |
  | 칸 | 720px(글자 704px), 모바일 여백 18px |
  | 제목 | 30/24/20px, 600, 1.3. 위 30/26/22px |
  | 색 (라이트) | 배경 `#fff`, 글자 `#2c2c2b`, 보조 `#7d7a75` |
  | 색 (다크) | 배경 `#191919`, 글자 `#f0efed`, 보조 `#ada9a3` |
  | 코드 | 배경 `rgba(66,35,3,0.03)`, radius 10px, padding 24px 22px, 85% |
  | 인용 | 3px currentColor, padding-inline 14px |
  | 콜아웃 | radius 10px, padding 12px, 배경은 §1(c) 블록 배경 팔레트 |
  | 할 일 | 16px 상자, `#2783de`, 체크된 글자 line-through + opacity .7 |

- **참고**: notion.site, react-notion-x, Oopy 블로그 템플릿
- **약점**: 블로그다운 탐색(요약, 목차, 카테고리 강조)이 약하다.

### B. 노션 본문 + 블로그다운 목록·목차

- **분위기**: 글 안은 Notion이고, 글 밖은 차분한 개인 기술 블로그다.
- **홈**
  - Nobelium처럼 제목(20px/700), 발행일, 요약 2줄을 텍스트 목록으로 놓는다.
  - 목록 위에 카테고리 칩을 한 줄로 둔다(토스 칩: 13px/600, radius 8px).
  - 한 쪽에 10개쯤 두고 쪽 링크를 단다.
- **글 페이지**
  - 본문은 A의 블록 모양을 따르되, 글꼴은 바깥과 본문 모두 Pretendard로 맞춘다. morethan-log·Nobelium의 어긋남을 피하려는 것이다.
  - 1300px 이상에서는 오른쪽에 sticky 목차를 둔다(14px/1.3, 보조색, `border-left: 2px`). 그보다 좁으면 본문 위에 둔다.
- **토큰**

  | 항목 | 값 |
  |---|---|
  | 본문 | 17px / 1.7, 단락 사이 20~24px(토스 24px) |
  | 칸 | 본문 720px, 목록 720px, 머리 1100px |
  | 제목 | 28/22/19px, 700 |
  | 색·코드·콜아웃 | A와 같음 |
  | 인용 | velog식 대안: 4px 강조색 막대 + 연한 배경 `#f8f9fa`, radius 0 4px 4px 0 |

- **참고**: Nobelium, nextjs-notion-starter-kit, velog PostToc, 토스 목록

### C. 노션 본문 + 피드형 목록 ("페이스북 느낌")

- **분위기**: 개인 프로필 페이지에 글 카드가 쌓인다. 글 안은 문서형이다.
- **홈**
  - 머리: 커버(높이 160~240px) 위에 원형 아바타(80~96px)를 겹친다. 그 아래 블로그 이름(28~32px/700), 소개, "글 N · 카테고리 M"을 둔다.
    - 탭 자리에 카테고리 링크를 놓는다.
  - 피드
    - 640px 한 열이다.
    - 회색 바탕 `#F2F4F7` 위에 흰 카드를 놓는다(radius 12px, `box-shadow: 0 1px 2px rgba(0,0,0,.2)`).
    - 카드 구성: 작은 아바타 40px + 블로그 이름 + `<time>` 발행일 → 제목 20px/700 → 요약 3줄 → 대표 그림(16:9, 있을 때) → 카테고리 칩 → "더 읽기"
  - 반응·댓글 막대는 두지 않는다.
  - 쪽 넘김은 `← 최근 글 · N/M · 이전 글 →`로 한다.
- **글 페이지**: B와 같다. 피드에서 펼치지 않고 글 페이지로 보낸다.
- **토큰**

  | 항목 | 값 |
  |---|---|
  | 피드 글꼴 | 15~16px / 1.5 |
  | 보조 글자 | `#65686C`, 다크 `#B0B3B8` |
  | 강조 | `#0866FF` |
  | 다크 | 바탕 `#1C1C1D`, 카드 `#252728`, 글자 `#E2E5E9` |
  | 구분선 | `#D0D3D7` |

- **참고**: Facebook 페이지 머리와 CSS 변수, Threads 둥근 카드, Mastodon `<time>` 처리, micro.blog 요약·쪽 넘김 규칙
- **주의**: 짧은 제목 없는 글을 섞는 진짜 SNS 흐름은 새로운 종류의 글이 필요하다. 그래서 이 방향에서는 모든 카드에 제목이 있다.

### D. 매거진 (Ghost 바탕, 한국어 세리프 제목)

- **분위기**: 대표 그림이 크고, 글이 잡지 기사처럼 열린다.
- **홈**
  - 가장 최근 글이 크게 나온다. 그림 2/3 + 글 1/3이다(Casper).
  - 나머지는 `repeat(auto-fill, minmax(248px, 1fr))` 카드 격자다. 그림 16:9, 카테고리, 제목, 요약 2줄, 발행일이 들어간다.
  - 영문 대문자 라벨은 쓰지 않는다.
- **글 페이지**
  - 순서: 카테고리 → 제목 → 요약 → 발행일 → 대표 그림(넓은 칸)
  - `.gh-canvas`식 그리드를 쓴다. 본문 720px, 넓은 칸 1120px, 화면 전체
- **토큰**

  | 항목 | 값 |
  |---|---|
  | 제목 글꼴 | 한국어 세리프. `"Noto Serif KR"` 또는 나눔명조(Notion Serif 스택에도 있음) |
  | 본문 글꼴 | Pretendard 18px / 1.7 |
  | 글 제목 | `clamp(34px, 1.4vw + 28px, 46px)`, 1.2 |
  | 색 (라이트) | 글자 `#15171a`, 보조 `rgba(0,0,0,.55)`, 선 `rgba(0,0,0,.08)` |
  | 색 (다크) | 배경 `#151719`, 글자 `rgba(255,255,255,.75)` |
  | 코드 | `rgb(0 0 0 / .05)`, radius 6px |
  | 인용 | 4px 강조색 막대 |

- **참고**: Ghost Source·Casper, Medium(680px, 캡션), 브런치(명조 제목)
- **새로 필요한 것**
  - 글마다 대표 그림. 없으면 카드가 비어 보인다.
  - 요약 필드
  - 그림 블록의 폭 옵션(기본/넓게/꽉 차게): 에디터와 발행본 둘 다에 필요하다.

### E. 미니멀 텍스트 (한국어 기술 블로그 읽기 값)

- **분위기**: 글만 남는다. 가장 가볍고, JS가 전혀 없다.
- **홈**
  - 블로그 이름과 소개 한 줄, 카테고리 링크 한 줄을 둔다.
  - 목록은 `발행일(고정폭 14px) 제목` 한 줄씩이다(Bear, leerob `blog-row`). 그림은 없다.
- **글 페이지**
  - 680px 한 칸이다.
  - Pretendard 또는 시스템 스택(velog)으로 17px / 1.75를 쓴다.
- **토큰**

  | 항목 | 값 |
  |---|---|
  | 색 (라이트) | 배경 `#fff`, 본문 `#333d4b`, 제목 `#191f28`, 보조 `#6b7684`(토스) |
  | 색 (다크) | 배경 `rgb(40,44,53)`, 글자 `rgba(255,255,255,0.88)`(overreacted) |
  | 링크 | 밑줄, `text-underline-offset: 4px` |
  | 코드 | 밝은 `#fbfcfd` radius 4px 14px / 21px(velog). 또는 어두운 `#232936` radius 12px(overreacted) |
  | 인용 | 2px 막대(토스) |
  | 콜아웃 | 1px 테두리 상자, radius 8px, 배경 없음 |

- **참고**: Bear Blog, overreacted, leerob, velog, 토스

### F. 캔버스 홈 + 문서형 글 (Muse/Allume에서 따옴)

- **분위기**: 종이 위에 카드를 펼쳐 놓은 작업대에서 글을 집어 든다.
- **홈**
  - 종이색 바탕(`#F1F0EE`, 사이트 바탕 `#F9F7F4`) 위에 카드를 놓는다. 블로그 소개 카드, 카테고리마다 "하위 보드" 카드(최근 글 제목 3개 + 글 수), 최근 글 카드(대표 그림 또는 첫 문단)다.
  - 좌표는 서버가 CSS 변수로 찍고, 컨테이너 쿼리 단위로 배치한다(Blento).
  - 처음에는 서버가 자동으로 배치한다. 주인이 끌어 놓는 편집은 나중이다.
  - 640px 아래에서는 같은 DOM 순서로 목록이 된다.
- **카테고리 페이지**: 같은 보드 모양에 그 카테고리 글만 놓는다.
- **글 페이지**: 문서형(B 토큰)이다. Allume 메모처럼 위에 "← 보드로"와 발행일을 둔다.
- **토큰**

  | 항목 | 값 |
  |---|---|
  | 색 (라이트) | 글자 `#272624`, 카드 `#E9E8E7` 또는 흰색, 강조 `#803EDE` |
  | 색 (다크) | 바탕 `#141311`, 카드 `#262525`, 글자 `#D8D3C8`, 강조 `#8C63F5` |
  | 카드 | radius 6px, `box-shadow: 0 2px 8px rgba(39,38,36,0.1)`. Are.na처럼 테두리 없는 쪽도 가능 |
  | 제목 | 세리프(Allume은 Marat. 한국어는 Noto Serif KR 등) |

- **참고**: Allume(Muse) 웹사이트와 앱 스크린샷, Are.na 격자, Blento 배치 기법
- **새로 필요한 것**: 나중에 주인이 정하는 카드 좌표와 그 편집 화면(지금 스토리에 없음)

### G. 벤토 홈 + 문서형 글

- **분위기**: 한 화면에 블로그 전체를 보여 주는 색 타일 대시보드다.
- **홈**
  - 4열 격자, 행 212px, gap 12px, radius 28px
  - 타일
    - 소개 2×2
    - 최신 글 2×1(대표 그림)
    - 카테고리 타일(이름, 글 수, 최근 제목)
    - "모든 글" 타일
  - 1199px 이하는 2열·200px, 809px 이하는 1열이다.
  - 마우스를 올리면 `translateY(-4px)`로 뜬다. CSS만 쓰고 등장 애니메이션은 넣지 않는다.
- **글 페이지**: 문서형 708~720px, 17px / 1.7이다.
- **토큰**

  | 항목 | 값 |
  |---|---|
  | 바탕 | `#efeee9` |
  | 타일 | `#e6f6b7`, `#dde7ff`, `#ffe3d6`, `#ece3ff`, 강조 타일 `#ff5b2e` |
  | 라벨 | 고정폭 11px |
  | 다크 | Tilework에 없다. astro-bento의 `#171717`/`#383838` 계열을 바탕으로 새로 만들어야 한다 |

- **참고**: Framer Tilework, astro-bento-portfolio, Blento

---

## 13. 확인하지 못한 것

- **Notion**
  - Lyon-Text·iawriter-mono 글꼴을 다시 써도 되는지
  - Default 색 콜아웃의 실제 모양, H4, 단순 표의 머리 행 스타일, 코드 블록 캡션
  - Notion Sites floating TOC가 나오는 최소 화면 폭과 댓글 기능
- **Notion 기반 서비스**
  - Super의 기본 폭·글꼴(관찰값은 Medium 템플릿 값이다)
  - Nobelium 데모 빌드가 저장소 HEAD와 같은지
- **피드형**
  - Facebook 피드 카드의 폭·글자 크기·반응 막대(로그인 벽)
  - Threads 스크롤 이후 화면, 다크 값, 글 페이지
  - Bluesky 색 토큰 원본(`@bsky.app/alf`)
  - Tumblr, Substack Notes는 조사하지 않음
- **캔버스형**
  - Allume 앱 카드의 radius·그림자 실제 값과 보드를 웹에 공개하는 기능
  - Adobe Muse 단종 날짜 원문
  - Pinterest는 조사하지 않음
  - CSS `grid-lanes` 브라우저별 지원
- **매거진형**
  - Ghost Edition·Headline 테마
  - Medium 기본 인용·다크 실제 화면
  - Substack 기본(Spectral) 출판물 실측과 Shiki 강조가 초기 HTML에 있는지
- **미니멀·가든**
  - Bear 실사이트 CSS(720px)와 저장소(800px)가 다른 이유
  - leerob 소스와 `.dark` 전환 방식
  - joshwcomeau.com은 조사하지 않음
  - Obsidian 코드 강조 테마와 기본값의 범위
  - Quartz v5 소스
- **벤토형**
  - Tilework를 실제로 JS 끄고 렌더한 결과
  - astro-bento 데모의 px 계산값
  - Linktree의 Bento 인수 날짜
- **한국 플랫폼**
  - 네이버 블로그의 계산된 스타일과 실제 본문 폭(브라우저 차단)
  - 토스 Toss Product Sans 외부 사용 가능 여부, 다크 모드, 목차
  - 브런치 다크 값과 모바일 동작
  - velog 홈 열 수를 정하는 CSS
- **에디터 라이브러리**
  - BlockNote 기본 블록에 구분선이 있는지
  - Editor.js 각 공식 도구의 내용(저장소 이름만 확인)
  - Tiptap `extension-list` task-list의 HTML 출력
- **Ghost**
  - 노션식 블록 끌기·중첩이 있는지
  - 댓글의 기본 켜짐 여부
  - 직접 설치 운영의 공식 안내 문서(이번에는 가격 페이지와 소개 문서만 읽음)
- **티스토리**
  - 제목 id(`tm-h-N`) 유무가 기존 조사와 다른 이유(편집 방식이나 시점 차이일 수 있다)

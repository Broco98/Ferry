# 관리 화면 메뉴는 어떻게 나누나

조사일: 2026-12-05. 질문: "다른 블로그는 주인이 쓰는 관리 화면을 어떻게 나누나? 새 글, 초안, 카테고리, 블로그 소개는 어디에 두나? 글이 되기 전의 생각을 적어 두는 기능은 다른 곳에서 뭐라고 부르나? Ferry 관리 화면은 어떻게 나누고, '영감 카드'는 무엇으로 바꿀까?"

> **결정: 아직 없음.** §4~§7의 추천은 broco가 고를 때 쓸 근거다. GLOSSARY.md는 고치지 않았다.

자세한 근거는 부록 A(관리 화면), 부록 B(이름), 부록 C(디자인 지침)에 곳별로 있고, 주장마다 출처 URL을 달았다. §1~§3은 사실, §4~§7은 그 사실에서 끌어낸 판단이다. 판단에는 "판단" 또는 "추천"이라고 적었다. 공식 문서를 직접 열지 못하고 검색 결과 요약이나 2차 출처로만 확인한 것은 그렇게 표시했다.

## Ferry의 지금 상황 (2026-12-05)

- 관리 화면은 `/admin`에서 뜨는 React 앱이다. 첫 화면은 단추 셋(영감 카드, 글, 카테고리)과 설정, 로그아웃뿐이다. (`frontend/src/routes/admin.tsx`, `frontend/src/i18n/ko.ts`의 `admin`)
- 글 화면은 초안·공개·비공개 글을 한 목록에 두고, 글마다 상태와 "고친 내용 있음"을 표시한다. "새 글" 단추는 글 화면에 있다. (`frontend/src/i18n/ko.ts`의 `posts`)
- 공개 블로그 시안의 [주인] 보기는 새 글, 영감 카드, 초안, 카테고리 +/⋯, "소개 고치기"를 블로그 사이드바와 홈에 바로 넣었다. broco는 이것을 따르지 않기로 했다. 공개 페이지는 로그인한 주인에게도 독자와 똑같이 보이고, 글·카테고리·블로그 소개를 고치는 일은 관리 화면에서만 한다. (`docs/user-stories.md` 4번)
- 블로그 이름과 블로그 소개는 첫 버전에서 서버 설정에서 읽는다. 관리 화면에서 블로그 소개를 고치는 일은 "나중에 더할 것"이다. (`docs/user-stories.md`)
- 영감 카드는 휴대폰에서 적는 일이 많다. 글은 노션처럼 블록 에디터로 쓴다. (`docs/user-stories.md` 1, 2번)
- 정할 것: 새 글, 글, 초안 관리, 영감 카드, 카테고리 관리, 설정(과 나중의 블로그 소개 고치기)을 메뉴로 어떻게 나눌지. 그리고 "영감 카드"라는 이름을 바꿀지.

## 1. 한눈에

1. **"새 글"은 메뉴가 아니라 단추다.** Ghost는 사이드바 Posts 줄 옆의 +, WordPress는 위쪽 툴바의 "+ New", 티스토리는 블로그 관리 오른쪽 위 [글쓰기], velog는 머리의 "새 글 작성", Bear Blog와 WriteFreely는 "New post" 단추다. 아래 탭 한 칸을 새 글에 쓰는 곳은 티스토리 앱(5칸 중 3번째 에디터 [+])뿐이었다.
2. **초안은 대개 글 목록 안의 거르기다.** WordPress(목록 위 상태 링크), Ghost(목록 거르기 + 사이드바 Posts 아래 하위 항목), Hashnode·Medium(탭), Substack(한 화면에 published·drafted·scheduled), Bear Blog(한 목록에 "(not published)" 표시). 따로 메뉴로 두는 곳은 velog("임시 글"), 브런치("작가의 서랍"), WriteFreely("Drafts")다. 티스토리와 네이버는 초안(임시저장)을 에디터 안의 목록으로 연다.
3. **발행을 거둔 글을 따로 부르는 곳도 있다.** 브런치는 서랍 안에서 "저장 글"과 "발행 취소 글"을 나눈다. Ferry의 초안과 비공개와 같은 나눔이다. Ghost는 비공개 상태가 없고, 발행을 거둔 글을 초안으로 다룬다(코드 주석으로 본 해석). 티스토리·네이버·velog의 "비공개"는 발행할 때 고르는 공개 설정 가운데 하나다.
4. **카테고리·태그 관리는 "글" 쪽에 붙는 곳이 많다.** WordPress는 Posts 아래(Categories, Tags), 티스토리는 콘텐츠 아래(카테고리 관리), 네이버는 관리 > 메뉴·글·동영상 관리 아래다. Ghost만 Tags를 맨 위 메뉴로 둔다.
5. **블로그 이름·소개는 거의 다 "설정" 안에 있다.** Ghost(Settings > General > Title & description), WordPress(Settings > General의 Site Title, Tagline), 티스토리(관리 > 블로그), 네이버(관리 > 기본 설정 > 블로그 정보). 예외는 Bear Blog(맨 앞 메뉴 "Home"이 홈 화면 편집)와 WriteFreely(Customize 화면 맨 위 제목·설명 칸)다. 네이버(프로필 EDIT)와 velog(소개 탭 "수정하기")는 블로그 화면에서도 바로 고친다.
6. **관리 화면에서 블로그로 가는 링크는 늘 보이는 곳에 있다.** Ghost "View site", WordPress 툴바의 사이트 이름 > "Visit Site", Bear Blog 메뉴 맨 위의 도메인 링크, WriteFreely 머리의 블로그 이름. 반대 방향으로는 티스토리가 단축키 Q와 스킨의 [블로그 관리] 단추를 둔다.
7. **휴대폰에서는 아래 막대로 바꾼다.** Ghost 관리 화면은 좁은 화면에서 왼쪽 사이드바 대신 아래 막대 4칸(Analytics, Posts, Members, ⋯)을 쓰고, ⋯이 전체 사이드바를 연다. 티스토리 앱은 아래 탭 5칸이고, 스킨·도메인 같은 큰 설정은 PC로 미룬다.
8. **디자인 지침:** Apple HIG는 탭 막대를 이동에만 쓰고 동작에는 쓰지 말라고 한다. 탭은 적을수록 다니기 쉽다고 하고, 사용자가 탭을 고르는 iPad 앱에도 기본 5개 이하를 권한다. Android(Material 3)는 아래 내비게이션 바를 "같은 무게의 목적지 3~5개"에 쓰고, "새 항목 만들기"는 FAB(떠 있는 단추)에 맡긴다.
9. **글이 되기 전의 생각을 글과 따로 모으는 블로그는 드물다.** 블로그 쪽은 대개 초안 보관함으로 처리한다(브런치 "작가의 서랍", velog "임시 글"). 조사한 곳 중 따로 두는 곳은 Micro.blog "Notes" 하나였다. 메모 앱 쪽 한국어 이름은 "메모"(Apple, Google Keep)다.
10. **"글감"은 국내 블로그에서 이미 다른 뜻으로 쓰였다.** 네이버와 티스토리에서 "글감"은 에디터에서 책·영화·음악 정보를 찾아 본문에 붙이는 기능이다(티스토리는 2025년 7월에 끝냈다). Substack "Notes"는 공개 짧은 글 피드라 뜻이 아예 다르다.

## 2. 비교표: 관리 화면

`*` = 공식 문서를 직접 열지 못하고 검색 결과 요약으로만 확인. `?` = 확인 못 함.

| 곳 | 맨 위 메뉴 | 새 글 | 초안·비공개 | 카테고리·태그 관리 | 블로그 이름·소개 | 블로그로 가기 | 휴대폰 |
|---|---|---|---|---|---|---|---|
| Ghost | 왼쪽 사이드바: Analytics, View site / Posts, Pages, Tags / Members, Comments / 아래 Settings | Posts 옆 + | Posts 아래 Drafts·Scheduled·Published(= 목록 거르기). 비공개 상태 없음, 거둔 글은 초안(해석) | Tags가 맨 위 메뉴 | Settings > General | View site(관리 화면 안에 띄움, 새 탭 아이콘) | 아래 막대 4칸 + ⋯ |
| WordPress | 왼쪽 메뉴: Dashboard, Posts, Media, Pages, Comments, Appearance, Plugins, Users, Tools, Settings | Posts > Add Post, 툴바 + New, 대시보드 Quick Draft | 한 목록 위 상태 링크(Draft, Private 등) | Posts > Categories, Tags | Settings > General | 툴바 사이트 이름 > Visit Site | ? |
| 티스토리 | 블로그 관리: 콘텐츠, 댓글/방명록, 꾸미기, 수익, 플러그인, 관리 등 | 오른쪽 위 [글쓰기] | 초안은 에디터의 임시저장 목록. 발행 때 공개/공개(보호)/비공개 | 콘텐츠 > 카테고리 관리 | 관리 > 블로그 | 단축키 Q, 스킨의 [블로그 관리] | 앱 아래 탭 5칸(3번째 에디터 [+]) |
| 네이버 블로그 | 관리: 기본 설정, 메뉴·글·동영상 관리 등. 블로그 화면 곳곳에 EDIT | ? (발행은 에디터 오른쪽 위) | 초안은 에디터 [저장] 옆 숫자 목록. 공개 설정 4가지 | 메뉴 관리, 또는 블로그 카테고리 영역 EDIT | 기본 설정 > 블로그 정보, 또는 프로필 EDIT | 관리가 블로그 화면과 붙어 있음 | 앱 홈편집. 카테고리 이동은 PC만 |
| velog | 사용자 메뉴: 내 벨로그, 임시 글, 읽기 목록, 설정, 로그아웃 | 머리의 "새 글 작성" | 임시 글이 따로 화면. 발행 때 전체 공개/비공개 | 카테고리 없음(태그, 시리즈) | 설정 > 벨로그 제목. 소개 탭 "수정하기" | 내 벨로그 | 새 글 작성이 사용자 메뉴 안으로 |
| 브런치 | ? | ? | 작가의 서랍: 저장 글, 발행 취소 글 | 카테고리 없음(매거진, 브런치북) | ? | ? | 앱은 "내 서랍" |
| Substack | 대시보드 탭: Home, Posts 등 | ? | Posts 화면에 published·drafted·scheduled. Home에 Drafts 칸 | — | ? | ? | ? |
| Hashnode* | 블로그 대시보드 | Write 단추 | Articles 탭: Published, Drafts, Scheduled, Deleted | ? | ? | ? | ? |
| Medium* | — | 홈의 Write 단추 | Stories 탭: Drafts, Published. Unlisted는 공개지만 목록·검색에서 숨김 | 태그 | — | — | 모바일 브라우저에서는 못 씀 |
| Bear Blog | 위쪽 한 줄: Home, Nav, Posts, Pages, Themes, Emails, Settings | Posts 화면 "New post" | 한 목록, 안 낸 글에 "(not published)" | — | Home(= 홈 화면 편집) | 메뉴 맨 위 도메인 링크(새 탭) | ? |
| WriteFreely (Write.as 엔진, 1인 모드) | 머리: Customize, Stats, Subscribers, Drafts | 오른쪽 "New Post" | Drafts가 맨 위 메뉴 | — | Customize 맨 위 제목·설명 칸 | 머리의 블로그 이름 | ? |

## 3. 비교표: 글이 되기 전의 생각을 부르는 이름

| 곳 | 부르는 이름 (화면·도움말 그대로) | 무엇인가 | 초안과 따로인가 |
|---|---|---|---|
| 브런치 | 작가의 서랍(PC), 내 서랍(앱) | 저장 글과 발행 취소 글을 모아 두는 곳 | 아니다. 초안 보관함 |
| velog | 임시 글 | 임시 저장한 글 목록 | 아니다 |
| 티스토리 | 임시저장 / 글감(끝남) | 초안 / 에디터에서 책·영화 등 정보를 붙이는 기능 | 임시저장은 초안 그 자체 |
| 네이버 블로그 | 임시 저장 / 메모게시판 / 글감 / 글쓰기 소재 | 초안 / 게시판 종류 / 책·영화 등 정보 첨부 / 블로그 홈의 쓸거리 제안 | 메모게시판은 공개 게시판이라 다르다 |
| WordPress | Draft, Quick Draft | 대시보드에서 바로 쓰는 초안 | 아니다. 초안을 하나 만든다 |
| Ghost | Drafts | 초안 | 아니다 |
| Micro.blog | Notes | 글이나 초안이 아닐 때 쓰는 비공개 메모 | **따로다** |
| Substack | Notes | 공개 짧은 글 피드 | 뜻이 다르다 |
| Drafts (메모 앱) | Drafts, Inbox | 먼저 적고 나중에 쓸 곳을 정하는 앱 | 앱 이름이 Drafts다 |
| Apple | 메모, 빠른 메모 | 메모 앱 | — |
| Google Keep | 메모 | 메모 앱 | — |
| Notion | Quick Notes | 사용자가 직접 만드는 페이지(내장 기능 아님) | — |
| Obsidian | Daily notes | 날짜별 노트. 문서에 내장 inbox는 없음 | — |
| Ulysses | Inbox (2차 출처) | 넣을 그룹을 정하기 전에 시트를 두는 곳 | — |
| Day One | journal entries | 일기 | — |

## 4. 판단: Ferry 관리 화면을 나누는 세 갈래

먼저 Ferry 관리 화면에 무엇이 있는지 나눠 본다(판단).

- **가는 곳(목적지)**: 영감 카드, 글, 카테고리, 설정. 넷이다.
- **하는 일(동작)**: 새 글, 새 카드. 메뉴가 아니라 단추감이다(§1-1, 부록 C).
- **보는 방식**: 초안 관리는 글의 한 상태만 보는 것이다(§5).
- **나중 일**: 블로그 소개 고치기는 설정에 들어갈 자리다(§6).
- 그 밖에 블로그 보기, 로그아웃.

| | 모양 | 얻는 것 | 잃는 것 | 비슷한 곳 |
|---|---|---|---|---|
| **A. 한 벌의 메뉴: 넓으면 왼쪽 사이드바, 좁으면 아래 탭** — **추천** | 메뉴 4개(영감 카드, 글, 카테고리, 설정). 넓은 화면은 왼쪽 사이드바, 휴대폰은 아래 탭. 새 글·새 카드는 목록 머리 단추, 휴대폰은 오른쪽 아래 + | 어느 화면에서나 한 번 눌러 옮겨 간다. 휴대폰에서 엄지가 닿는다. 화면 폭이 달라도 메뉴가 같아 헷갈리지 않는다 | 사이드바와 아래 탭 두 모양을 만들어야 한다. 글쓰기 화면에서는 메뉴를 숨겨야 넓게 쓴다 | Ghost, Android `NavigationSuiteScaffold`, iPad 탭 막대↔사이드바 |
| **B. 위쪽 머리에 탭 + 새 글 단추** | 머리 한 줄에 영감 카드, 글, 카테고리. 오른쪽에 "새 글"과 ⋯(설정, 블로그 보기, 로그아웃) | 만들기 가장 쉽다. 넓은 화면을 넓게 쓴다 | 휴대폰에서 위쪽 탭은 엄지가 멀고, 탭 셋과 단추가 한 줄에 빠듯하다. 영감 카드를 휴대폰에서 주로 쓰는 Ferry와 어긋난다 | velog, Medium |
| **C. 지금처럼 첫 화면에 단추 셋** | `/admin` 첫 화면이 갈림길이고, 각 화면에는 "← 관리 화면" | 이미 있다. 메뉴가 없어 화면이 가장 단순하다 | 영감 카드에서 글로 가려면 늘 첫 화면을 거친다(두 번 누름). 지금 어디 있는지 보여 주는 곳이 없다. 첫 화면을 WordPress 대시보드처럼 요약판으로 키울 수는 있지만, 한 사람 블로그에는 요약할 것이 적다 | (조사한 곳 중 이런 모양은 없음) |

**추천: A.** 근거:

- 조사한 곳 중 넓은 화면과 휴대폰을 둘 다 챙기는 Ghost가 바로 이 모양이다. 사이드바 항목 그대로 휴대폰 아래 막대를 만든다(부록 A1).
- Ferry 목적지는 넷이라 Apple(적을수록 쉽다, 기본 5개 이하)과 Material(3~5개) 지침 안에 든다(부록 C).
- 영감 카드는 휴대폰에서, 글은 넓은 화면에서 주로 쓴다. A는 두 쪽 다 한 번에 닿는다. B는 휴대폰 쪽, C는 옮겨 다니는 쪽이 약하다.

A를 고르면 Ferry에서 할 일(추천):

- **메뉴 넷**: 영감 카드(§7의 새 이름), 글, 카테고리, 설정. 순서는 쓰는 순서(적기 → 쓰기 → 나누기 → 설정)다.
- **넓은 화면 사이드바**: 맨 위에 블로그 이름과 "블로그 보기 ↗"(새 탭). 그 아래 메뉴 넷. "글" 아래에 초안·공개·비공개 거르기 링크(Ghost처럼, §5).
- **휴대폰 아래 탭**: 같은 메뉴 넷. 탭 이름은 한 낱말로(HIG). "블로그 보기"와 로그아웃은 설정 맨 위·맨 아래로.
- **새 글·새 카드**: 메뉴로 두지 않는다. 넓은 화면은 사이드바 항목 옆 +(Ghost)와 목록 머리 단추, 휴대폰은 목록 화면 오른쪽 아래 +(FAB). 아래 탭 가운데 + (티스토리 앱)는 HIG가 말리는 "탭에 동작 넣기"라 피한다.
- **첫 화면**: `/admin`은 지금의 단추 셋 화면 대신 영감 카드 목록을 바로 연다. 휴대폰에서 가장 자주 하는 일이 카드 적기이기 때문이다. Ghost도 `/`를 첫 화면(`/analytics`)으로 돌린다. 대안은 "마지막으로 본 메뉴"다.
- **편집 화면**: 카드 편집과 글쓰기 화면은 메뉴를 숨기고 "← 목록" 하나만 둔다. HIG는 탭 막대를 늘 보이게 하라면서도 잠깐 덮는 화면은 예외로 둔다. 휴대폰 키보드가 올라와도 쓸 자리가 남는다.
- **메뉴를 셋으로 줄이는 변형**: 카테고리를 거의 안 고친다면, 카테고리를 메뉴에서 빼고 글 화면 머리의 "카테고리 관리"로 옮길 수 있다(WordPress, 티스토리처럼 글 아래). 아래 탭이 3칸이면 더 크고 누르기 쉽다. 쓰다가 정해도 늦지 않다.

## 5. 판단: 초안은 따로 메뉴? 글 목록의 거르기?

**추천: 글 목록의 거르기.** 글 화면 위에 "전체 · 초안 · 공개 · 비공개"를 두고 각각 글 수를 붙인다. 넓은 화면에서는 사이드바 "글" 아래에도 같은 링크를 둔다(Ghost의 Drafts·Scheduled·Published와 같은 방식).

- Ferry의 글은 언제나 초안, 공개, 비공개 중 하나다(GLOSSARY). 한 목록에 상태 거르기를 두면 이 모델과 그대로 맞는다. WordPress, Ghost, Hashnode, Medium, Substack이 이렇게 한다.
- 초안을 따로 메뉴로 두는 곳은 초안이 "블로그 밖"에 있다고 본다. WriteFreely의 Drafts는 어느 블로그에도 넣지 않은 글이고, 브런치 서랍은 발행 전·발행 취소 글을 모아 두는 보관함이다. Ferry는 초안도 같은 글이라 맞지 않는다.
- 브런치가 "저장 글"과 "발행 취소 글"을 나누듯, Ferry도 초안과 비공개를 따로 거를 수 있어야 한다. 둘 다 독자에게 안 보이지만, 비공개 글은 글 번호와 발행일이 남고 다시 발행하면 같은 글 주소로 돌아온다.
- 지금 글 화면에 이미 상태 표시가 있어 더할 일이 적다. 메뉴 수도 늘지 않아 휴대폰 아래 탭을 4칸으로 지킨다.
- 잃는 것: 초안만 보려면 한 번 더 누른다. 거르기를 주소(`?state=draft` 같은)에 담아 북마크할 수 있게 하고, 마지막 거르기를 기억하면 덜하다.

## 6. 판단: "블로그 소개 고치기"는 어디에

**추천: 설정 안의 "블로그" 묶음.**

- 설정 화면을 두 묶음으로 나눈다. **블로그**(블로그 이름, 한 줄 소개, 블로그 소개, 링크)와 **로그인**(모든 기기 로그아웃, 로그아웃).
- 첫 버전에서는 서버 설정에서 읽은 값을 읽기 전용으로 보여 주고, "서버 설정에서 바꿉니다"라고 적는다. 나중에 고치기를 켤 때 자리가 이미 있다.
- 근거: Ghost, WordPress, 티스토리, 네이버가 모두 블로그 이름·소개를 설정(또는 "관리 > 블로그")에 둔다. 블로그 화면에서 바로 고치는 방식(네이버 프로필 EDIT, velog 소개 "수정하기", 시안의 "소개 고치기")은 broco가 이미 버렸다.
- 대안: Bear Blog처럼 "홈"을 메뉴로 두고, 홈에 보이는 블로그 소개를 거기서 고친다. 블로그 소개가 홈에만 있다는 점(스토리 3)에서 그럴듯하다. 하지만 첫 버전엔 고칠 수 없어 메뉴 하나가 빈다. 블로그 소개를 자주 고치게 되면 그때 다시 본다.

## 7. 판단: "영감 카드"를 무엇으로 부를까

조건(GLOSSARY): _Avoid_ 목록에 아이디어 카드, 노트, 스크랩이 있다. "메모"는 이미 영감 카드의 내용을 부르는 말이다. 태그는 영감 카드에만 쓴다.

| 후보 | 얻는 것 | 잃는 것 |
|---|---|---|
| 영감 카드 (그대로) | 바꿀 것이 없다(코드, 문서, 화면 문구 그대로) | "영감"이 거창해서 링크 하나 적어 두기에 부담스럽다. "카드"는 화면 모양이지 뜻이 아니다. 다른 곳에서 쓰는 이름이 아니다. 아래 탭에 넣기에 길다 |
| **글감** | 사전 뜻 그대로 "글의 재료"다. 두 글자라 아래 탭에 맞는다. "새 글감", "글감 12개", 나중의 "글감으로 글 쓰기"가 자연스럽다. 메뉴에 "글감 · 글"이 짝으로 선다 | 네이버(지금도)와 티스토리(2025년 7월까지)에서는 "에디터에서 책·영화 정보를 붙이는 기능" 이름이다. 다만 Ferry에서는 주인만 보고 그런 첨부 기능이 없어 부딪힐 일이 적다. 영감 카드와 글은 아직 이어지지 않는데(스토리 1), 이름은 이어짐을 약속하는 느낌을 준다 |
| 메모 | 가장 흔한 말이다. Apple과 Google Keep의 한국어 이름이다. "메모장처럼"이라는 스토리와 맞는다 | GLOSSARY에서 "메모"는 이미 영감 카드의 내용이다. 바꾸려면 그 칸 이름(예: 메모 → 내용)과 화면 문구를 함께 바꿔야 한다. 뜻이 넓어 블로그와의 관계가 안 보인다 |
| 서랍 | 브런치 "작가의 서랍"으로 익숙하다 | 브런치에서 서랍은 초안·발행 취소 글 보관함이라 Ferry의 초안과 헷갈린다. 그릇 이름이라 낱개를 부를 말이 따로 필요하다 |
| 생각 | GLOSSARY 정의("떠오른 생각")와 같다 | 메뉴 이름으로 너무 넓다("생각 12개", "새 생각") |
| 아이디어 / 노트 / 스크랩 | — | GLOSSARY가 피하는 말이다. 네이버에서 스크랩은 글을 블로그나 카페로 퍼 가는 일이다. 노트는 Micro.blog Notes, Substack Notes와 겹친다 |

**추천: 글감.** 차선은 메모다(GLOSSARY의 "메모" 칸 이름을 함께 바꿀 생각이 있을 때).

- 블로그 안에서 쓸 이름이라, 글과의 관계가 보이는 쪽이 낫다. 메모 앱이 아니라 블로그의 "쓰기 전 단계"라는 점이 이름에 드러난다.
- "메모"는 칸 이름과 부딪혀 두 군데를 바꿔야 한다. "글감"은 한 군데만 바꾸면 된다.
- 국내 블로그의 "글감"(정보 첨부)과 뜻이 다르다는 점은 남는다. Ferry에는 그 기능이 없고 독자에게 보이지도 않아서 받아들일 만하다고 본다.
- 고른다면 GLOSSARY에 "글감" 항목을 새로 쓰고, _Avoid_에 "영감 카드, 아이디어 카드, 노트, 스크랩"을 둔다. 화면 문구(`cards.title` 등)와 스토리 1번 제목도 같이 바꾼다. 이번 조사에서는 아무것도 고치지 않았다.

## 8. 확인하지 못한 것 (요약)

- **브런치**: 작가 화면의 메뉴 전체, 새 글 단추 자리, 작가 소개를 고치는 곳. 도움말에 없다.
- **티스토리**: 블로그 관리 왼쪽 메뉴 전체와 "블로그 관리 홈"의 내용. 공지 글에 나온 경로로만 묶음을 맞췄다. 글 관리 목록에 상태 거르기가 있는지. 임시저장 정책(100개, 90일)은 2019년 공지라 지금과 다를 수 있다. "카테고리 관리 방법 안내"는 게시일이 2006년으로 찍혀 있지만 지금 메뉴 이름을 쓴다. 언제 쓴 글인지 확실하지 않다.
- **네이버 블로그**: 관리 화면 맨 위 메뉴 전체, 메모게시판을 지금도 새로 만들 수 있는지. 도움말 페이지가 자바스크립트로만 그려져서, 도움말 센터가 쓰는 JSON으로 본문을 읽었다. 글쓰기 > 스크랩 분류의 도움말 목록은 받아 오지 못했다.
- **Medium**(403), **Hashnode** 문서(DNS 오류), **Substack** 도움말(403)은 직접 열지 못했다. 표의 Medium·Hashnode 칸은 검색 결과 요약이다. Substack 대시보드는 2023년 공식 블로그 글 기준이고, 새 글 단추 자리와 이름·소개를 고치는 곳은 모른다.
- **WordPress**: 관리 화면이 휴대폰에서 어떻게 바뀌는지. WordPress.com(다른 관리 화면)은 보지 않았다.
- **Ghost**: 새 디자인(`admin7Design` 기능 플래그)은 아직 기본값이 아니라서, 기본 사이드바 기준으로 적었다.
- **이름**: Ulysses Inbox는 공식 도움말에서 못 찾아 2차 출처만 있다. Readwise, Craft, Bear(메모 앱)는 공식 문서에서 이름을 확인하지 못해 뺐다. Micro.blog Notebooks는 검색 결과 요약으로만 봤다.
- **디자인 지침**: Material 3 원문(m3.material.io)은 자바스크립트 페이지라 열지 못해 Android 개발자 문서로 대신했다.

## 부록 A. 관리 화면, 곳별

조사일: 2026-12-05. 각 주장 옆에 출처.

### A1. Ghost (오픈소스 관리 화면, `TryGhost/Ghost` main 697a58f, 2026-12-05)

- **사이드바 순서**(기본 디자인): 머리(사이트 이름, "Search site") → Analytics, (Network: 켰을 때), View site → Posts, Pages, Tags → Members, Comments, (Automations: 기능 플래그) → 맨 아래 Settings, Help. — https://github.com/TryGhost/Ghost/blob/main/clients/admin/src/layout/app-sidebar/app-sidebar-content.tsx , https://github.com/TryGhost/Ghost/blob/main/clients/admin/src/layout/app-sidebar/nav-main.tsx , https://github.com/TryGhost/Ghost/blob/main/clients/admin/src/layout/app-sidebar/nav-content.tsx , https://github.com/TryGhost/Ghost/blob/main/clients/admin/src/layout/app-sidebar/nav-settings.tsx
- **새 글**: Posts 줄 오른쪽의 + 단추. 접근성 이름 "Create new post", `/editor/post`로 간다. — nav-content.tsx
- **초안**: Posts를 펼치면 하위 항목 Drafts, Scheduled, Published. 각각 글 목록에 `type` 거르기를 건 주소다. 목록 화면의 거르기 값은 "Draft posts", "Published posts", "Email only posts", "Scheduled posts". — https://github.com/TryGhost/Ghost/blob/main/clients/admin/src/layout/app-sidebar/post-sidebar-views.ts , https://github.com/TryGhost/Ghost/blob/main/clients/admin/src/posts/list/post-filter-fields.ts
- **비공개**: 따로 없다. 글 상태는 draft, scheduled, published, sent 넷이다. 코드 주석이 발행을 거둔(un-publishing) 글을 "draft"로 부른다(해석: 거두면 초안으로 돌아간다). — https://github.com/TryGhost/Ghost/blob/main/clients/admin/src/posts/list/post-row-copy.ts
- **태그 관리**: 사이드바의 Tags. Ghost에는 카테고리가 없다(`docs/research/blog-category-handling.md`).
- **블로그 이름·설명**: Settings → General → Title & description. — https://ghost.org/help/site-setup/
- **첫 화면**: 관리자가 `/`로 오면 `/analytics`로 돌린다. 옛 대시보드는 "The dashboard screen is retired; the URL redirects for old links."(routes.tsx 주석) — https://github.com/TryGhost/Ghost/blob/main/clients/admin/src/routes.tsx , https://github.com/TryGhost/Ghost/blob/main/clients/admin/src/home-redirect.tsx
- **블로그로 가기**: "View site"는 관리 화면 안에 사이트를 띄운다(iframe, 제목 "Site preview"). 마우스를 올리면 새 탭으로 여는 아이콘이 나온다. 새 디자인 플래그에서는 넓은 화면에서 View site가 위쪽 막대로 간다. — nav-main.tsx, https://github.com/TryGhost/Ghost/blob/main/clients/admin/src/view-site/view-site.tsx
- **휴대폰**: 좁은 화면에서 아래 고정 막대 4칸 — Analytics, Posts, Members, ⋯(사이드바 열기). 아이콘만 보이고 이름은 화면 읽기용으로만 있다. — https://github.com/TryGhost/Ghost/blob/main/clients/admin/src/layout/app-sidebar/mobile-nav-bar.tsx

### A2. WordPress (`WordPress/wordpress-develop` trunk 71becba011, 2026-12-04)

- **왼쪽 메뉴**(core): Dashboard(Home, Updates), Posts, Media, Pages, Comments, Appearance, Plugins, Users, Tools, Settings. — https://github.com/WordPress/wordpress-develop/blob/trunk/src/wp-admin/menu.php
- **Posts 하위**: All Posts, Add Post, 그리고 글에 붙는 분류(Categories, Tags). — menu.php
- **상태**: 목록 위 링크 "All, Published, Schedules, Pending Review, Draft, Private"로 거른다. 제목 옆에 Draft, Private 등을 굵게 표시한다. — https://wordpress.org/documentation/article/posts-screen/
- **새 글**: Posts > Add Post, 툴바의 "+ New" 메뉴(`new-content`), 대시보드의 Quick Draft 위젯. — menu.php, https://github.com/WordPress/wordpress-develop/blob/trunk/src/wp-includes/admin-bar.php
- **첫 화면(Dashboard)**: 기본 위젯 다섯 — At a Glance, Activity, Quick Draft, WordPress Events and News, Welcome. Quick Draft는 제목·내용을 적고 Save Draft로 초안을 만든다. — https://wordpress.org/documentation/article/dashboard-screen/
- **블로그 이름·소개**: Settings > General의 Site Title, Tagline. — https://wordpress.org/documentation/article/settings-general-screen/
- **블로그로 가기**: 툴바의 사이트 이름 메뉴. 관리 화면에서는 "Visit Site", 블로그에서는 "Dashboard". 관리 화면에서는 툴바를 숨길 수 없다. — admin-bar.php, https://wordpress.org/documentation/article/toolbar/

### A3. 티스토리 (공식 공지 블로그 notice.tistory.com)

- **블로그 관리로 가기**: 티스토리 홈 프로필 > 톱니바퀴 [관리], 또는 키보드 Q. — https://notice.tistory.com/2620 (2022-07-19)
- **새 글**: "블로그 관리 > 우측 상단 [글쓰기]", 또는 티스토리 홈 프로필 > 연필. 2024년 5월 Odyssey 스킨부터 블로그 화면에 [글쓰기]와 [블로그 관리] 단추. — 2620, https://notice.tistory.com/2672 (2024-05-28)
- **공지에 나온 관리 경로**: 콘텐츠 > 글 관리 / 카테고리 관리 / 설정, 댓글/방명록 > 설정, 꾸미기 > 스킨 변경 / 스킨 편집, 수익, 플러그인, 관리 > 블로그. — 2620, https://notice.tistory.com/2661 (2023-12-12), https://notice.tistory.com/2663 (2023-12-21), https://notice.tistory.com/2690 (2025-07-08), https://notice.tistory.com/601
- **글 고치기**: 콘텐츠 > 글 관리 > 글 목록의 [수정], 또는 블로그 글 위·아래의 '...' > [수정]. — 2620
- **초안**: PC 에디터 오른쪽 아래 '임시저장'. 옆 숫자가 늘어난다. 100개까지, 하나당 90일까지(2019년 기준). — https://notice.tistory.com/2480 (2019-03-27)
- **발행**: 공개 / 공개(보호) / 비공개 저장. 비공개 저장은 관리자 계정으로 로그인했을 때만 본다. — 2480
- **카테고리**: "티스토리의 카테고리는 상위와 하위로 나뉜 2단 구조"(601). 하위 카테고리가 있거나 글이 든 카테고리는 지워지지 않는다. Ferry 규칙과 같다. (덤: `blog-category-handling.md`가 못 찾은 공식 문구다.) — https://notice.tistory.com/601
- **블로그 이름·소개**: 관리 > 블로그(블로그 이름, 블로그 설명, 프로필 이미지). — 2620, https://notice.tistory.com/2656 (2023-11-22)
- **앱**: 아래 탭 5칸. 3번째가 에디터 [+], 5번째가 내 블로그. 스킨·도메인 같은 상세 설정은 PC 블로그 관리에서. — 2672. 2019년 앱 소개: 홈 탭에 지난 7일 방문수, 유입, 최근 글. 앱에서 블로그 이름·설명과 글 공개 상태를 바꾼다. — https://notice.tistory.com/2523 (2019-12-09)

### A4. 네이버 블로그 (블로그 고객센터 help.naver.com, 2026-12-05)

페이지가 자바스크립트로만 그려져서, 도움말 센터가 쓰는 JSON(`/api/v1/help-texts/alias/<번호>/details`)으로 본문을 읽었다. 아래 주소는 같은 글의 화면 주소다.

- **블로그 정보**(블로그명, 별명, 소개글, 프로필 사진): "내 블로그 > 프로필 > EDIT" 또는 "내 블로그 > 관리 > 기본 설정 > 블로그 정보". — https://help.naver.com/service/5593/contents/15208?lang=ko
- **카테고리**: "내 블로그 > 관리 > 메뉴·글·동영상 관리 > 메뉴 관리 > 블로그" 또는 블로그 카테고리 영역의 EDIT. 2단까지, 구분선을 넣어 최대 300개. 카테고리를 지우면 속한 글도 모두 지워진다(티스토리·Ferry와 다르다). — https://help.naver.com/service/5593/contents/15233?lang=ko
- **여러 글 한꺼번에**: 블로그의 카테고리 화면에서 "목록 열기 > 글 관리 열기". 관리가 블로그 화면 안에 들어와 있다. — https://help.naver.com/service/5593/contents/15230?lang=ko
- **초안**: 에디터 오른쪽 위 '저장'. 옆 숫자를 누르면 임시 저장 목록. 앱에서는 최대 300개, PC와 같이 본다. — https://help.naver.com/service/5593/contents/15543?lang=ko , https://help.naver.com/service/5593/contents/748?lang=ko
- **발행**: 오른쪽 위 '발행' → 카테고리, 공개 설정(전체 공개, 이웃 공개, 서로이웃 공개, 비공개), 발행 설정, 태그(최대 30개), 발행 시간(현재, 예약), 공지사항 등록. — https://help.naver.com/service/5593/contents/15541?lang=ko
- **앱**: 카테고리 추가·수정·삭제는 ≡ > 환경설정, 이동·순서는 PC만. 홈편집에서 커버, 소개, 글감, 인기글·대표글, 목록 탭을 정한다. — https://help.naver.com/service/5593/contents/888?lang=ko , https://help.naver.com/service/5593/contents/10590?lang=ko

### A5. velog (`velopert/velog-client` master 23d73f6, 2026-04-26)

- **머리**: 알림, 찾기, "새 글 작성"(둥근 단추, `/write`). 좁은 화면에서는 "새 글 작성"이 사용자 메뉴 안으로 들어간다. — https://github.com/velopert/velog-client/blob/master/src/components/base/Header.tsx , https://github.com/velopert/velog-client/blob/master/src/components/base/HeaderUserMenu.tsx
- **사용자 메뉴**: 내 벨로그, 임시 글, 읽기 목록, 설정, 로그아웃. — HeaderUserMenu.tsx
- **초안**: `/saves`의 "임시 글 목록"이 따로 화면이다. — https://github.com/velopert/velog-client/blob/master/src/components/saves/SavesTemplate.tsx
- **공개 설정**: 발행 화면에서 "전체 공개" / "비공개". — https://github.com/velopert/velog-client/blob/master/src/components/write/PublishPrivacySetting.tsx
- **블로그 이름**: 설정의 "벨로그 제목". 설명은 "개인 페이지의 좌측 상단에 나타나는 페이지 제목입니다." — https://github.com/velopert/velog-client/blob/master/src/components/setting/SettingTitleRow.tsx
- **소개**: 내 벨로그의 소개 탭에서 "수정하기" → "저장하기"로 바로 고친다. — https://github.com/velopert/velog-client/blob/master/src/components/velog/VelogAboutRightButton.tsx

### A6. 브런치 (카카오 고객센터)

- **작가의 서랍**: 저장 글은 본인만 본다. 메뉴 위치는 PC "작가의 서랍 > 저장 글", 앱 "내 서랍 > 저장 글". — https://cs.kakao.com/helps_html/1073183996?locale=ko
- 서랍에는 저장 글과 발행 취소 글이 들어간다. "작가의 서랍에 있는 글은 작성자 본인만 확인하실 수 있습니다." — https://cs.kakao.com/helps_html/1073194272?locale=ko
- 카카오 보도자료: "작가의 서랍은 발행 전 글을 모아두는 메뉴 이름이기도 하다." — https://www.kakaocorp.com/page/detail/8704 (2019-06-19)
- 작가 화면의 나머지 메뉴는 도움말 목록(https://cs.kakao.com/helps?service=54&locale=ko)에서 찾지 못했다.

### A7. Substack

- 2023-05-31 새 대시보드: Home 탭(구독자, 조회수, 열람률, 최근 글 미리보기, Drafts 칸), Posts 탭(발행·초안·예약 글을 한 화면에, 거르기와 정렬). — https://on.substack.com/p/dashboard
- 도움말(support.substack.com)은 403이라 그 밖은 확인하지 못했다.

### A8. Hashnode, Medium (검색 결과 요약만)

- **Hashnode**: 블로그 대시보드의 Articles에 Published, Drafts, Scheduled, Deleted 탭. 새 글은 Write 단추. — https://docs.hashnode.com/blogs/blog-dashboard/articles-and-drafts (DNS 오류로 못 엶, 검색 요약)
- Hashnode 2026-06-22 개편: 로그인하면 초안, 발행한 글, 출판물이 바로 보이고 읽기 피드는 `/feed`로 옮겼다("No feed in the way"). — https://hashnode.com/changelog/2026-06-22-writing-first-redesign (직접 엶)
- **Medium**: Stories 화면의 Drafts·Published 탭. Unlisted는 발행했지만 홈 피드·프로필·검색에 안 나온다. 데스크톱 홈의 Write 단추로 새 글. 모바일 브라우저에서는 쓸 수 없다. — https://help.medium.com/hc/en-us/articles/214874698 , https://help.medium.com/hc/en-us/articles/215552778 (403, 검색 요약)

### A9. Bear Blog (`HermanMartinus/bearblog` master 5e4f448, 2026-11-25)

- **메뉴**: 맨 위에 블로그 도메인 링크(새 탭). 그 아래 한 줄로 Home, Nav, Posts, Pages, Themes, Emails, (Upgrade), (Analytics), Settings, 계정. — https://github.com/HermanMartinus/bearblog/blob/master/templates/snippets/dashboard_nav.html
- **Home**: 홈 화면의 머리 값과 본문을 고치는 화면이다. 문서 목차도 홈 화면을 "Title, favicon, and homepage content"로 설명한다. — https://github.com/HermanMartinus/bearblog/blob/master/blogs/views/studio.py , https://docs.bearblog.dev/
- **Posts**: "New post" 링크. 한 목록에 두고, 안 낸 글에 "(not published)"를 붙인다. — https://github.com/HermanMartinus/bearblog/blob/master/templates/dashboard/posts.html

### A10. WriteFreely (Write.as를 돌리는 오픈소스, `writefreely/writefreely` develop a03a275, 2026-11-20)

- **1인 블로그 머리**: 블로그 이름(펼치면 Admin dashboard, Account settings, Import posts, Export, Log out) / Customize, Stats, Subscribers, Drafts / 오른쪽 "New Post". — https://github.com/writefreely/writefreely/blob/develop/templates/user/include/header.tmpl
- **Customize**: 화면 맨 위가 블로그 제목과 설명 칸이다(블로그 머리 모양 그대로). — https://github.com/writefreely/writefreely/blob/develop/templates/user/collection.tmpl
- writefreely.org는 Write.as의 블로그들이 WriteFreely로 돌아간다고 적는다. — https://writefreely.org/

## 부록 B. 이름, 곳별

- **브런치 "작가의 서랍"**: 발행 전 글과 발행 취소 글을 모으는 곳. 초안 보관함이다. — 부록 A6
- **velog "임시 글"**, **Ghost "Drafts"**, **WriteFreely "Drafts"**: 모두 초안. — 부록 A1, A5, A10
- **WordPress "Quick Draft"**: 대시보드에서 바로 쓰는 초안. 따로 모으는 곳이 아니라 초안을 하나 만든다. — 부록 A2
- **네이버 블로그**
  - 메모게시판: 게시판 종류다. 메모게시판이 쓰던 스마트에디터 2.0이 2022년 11월에 끝나, 일반 글을 메모게시판으로 옮길 수 없다. — https://help.naver.com/service/5593/contents/15230?lang=ko
  - 글감: 에디터의 글감 단추로 책, 영화, 방송, 음악, 뉴스 등 11가지 정보를 찾아 본문에 넣는다. — https://help.naver.com/service/5593/contents/15548?lang=ko
  - 글쓰기 소재: 블로그 홈이 임시저장 글, 내돈내산 후기, N년 전 오늘 쓴 글, 블로그씨 질문, 사진을 소재로 제안한다. — https://help.naver.com/service/5593/contents/25572?lang=ko
  - 스크랩: 발행 설정의 "블로그·카페 보내기"를 허용하면 그 글을 블로그나 카페에 스크랩할 수 있다. — https://help.naver.com/service/5593/contents/15541?lang=ko
- **티스토리 "글감"**: 에디터의 '글감 검색'으로 뮤직, 영상, 영화, 책, TV, 공연, 전시, 인물을 붙이던 기능. PC는 2025-07-15에 끝났다. — https://notice.tistory.com/2690
- **Micro.blog "Notes"**: 글이나 초안을 쓰고 싶지 않을 때 내용을 남기는 곳("when you don't want to use a blog post or draft"). 기본은 비공개, 종단 간 암호화, 원하면 추측하기 어려운 주소로 공유. 마크다운이라 나중에 초안으로 옮겨 쓸 수 있다. 2024-02-13 Premium 기능으로 시작했다. — https://help.micro.blog/t/notes/2939 , https://manton.org/2024/02/13/introducing-notes-in.html . 노트를 묶는 Notebooks는 검색 결과 요약으로만 봤다.
- **Substack "Notes"**: 2023-04-11 모두에게 열린 짧은 글 공간. 공개 피드이고, "a Notes post does not get sent to subscribers by email." 쓰기 전 생각을 모으는 기능이 아니다. — https://on.substack.com/p/notes
- **Drafts (메모 앱)**: 앱 이름 자체가 Drafts, 구호는 "Where Text Starts". "write first and think about what to do with it later". 새 메모는 Inbox에 쌓인다. — https://getdrafts.com/
- **Apple**: 앱 이름 "메모". 사용 설명서 목차에 "메모 앱 시작하기", "빠른 메모 사용하기". — https://support.apple.com/ko-kr/guide/iphone/iph8e7bba6e3/ios
- **Google Keep**: 고객센터 목차가 "메모 만들기 또는 수정", "메모 및 목록 보관처리"처럼 "메모"를 쓴다. — https://support.google.com/keep/?hl=ko
- **Notion "Quick Notes"**: 생각을 모으는 페이지를 사용자가 직접 만드는 안내서. 내장 기능이 아니다. — https://www.notion.com/help/guides/quick-notes
- **Obsidian**: Daily notes 플러그인은 오늘 날짜 노트를 열거나 만든다. 문서에 내장 inbox는 없다. — https://obsidian.md/help/plugins/daily-notes
- **Ulysses "Inbox"** (2차 출처): 공식 도움말 "Sheets & Groups"에는 Inbox 언급이 없다. App Store 이야기와 서드파티 글이 "어느 그룹에 둘지 정하기 전에 시트를 두는 곳"으로 설명한다. — https://help.ulysses.app/the-library/567894-sheets-groups , https://apps.apple.com/mn/story/id1450490442 (2차)
- **Day One**: 낱개를 "journal entries"로 부른다. — https://dayoneapp.com/guides/

GLOSSARY의 _Avoid_와 견주면: "노트"는 Micro.blog·Substack의 Notes, Obsidian의 notes와 겹친다. "스크랩"은 네이버에서 글을 블로그나 카페로 퍼 가는 일이다. "아이디어"를 메뉴 이름으로 쓰는 곳은 이번 조사에서 찾지 못했다.

## 부록 C. 디자인 지침

- **Apple HIG, Tab bars** (페이지가 자바스크립트로 그려져 HIG의 JSON 데이터로 읽음) — https://developer.apple.com/design/human-interface-guidelines/tab-bars
  - "Use a tab bar to support navigation, not to provide actions." 지금 화면에서 하는 동작은 툴바에 둔다.
  - 다른 곳으로 가도 탭 막대를 보이게 둔다. 잠깐 덮는 화면(모달)만 예외다.
  - 탭이 적을수록 다니기 쉽다. 구조가 복잡하면 사이드바나, 사이드바로 바뀌는 탭 막대를 쓴다.
  - iPadOS는 탭 막대를 사이드바로 바꿀 수 있다. 사용자가 탭을 고르게 할 때도 "aim for a default list of five or fewer".
  - 탭 이름은 되도록 한 낱말로 한다.
- **Android(Material 3)**
  - 내비게이션 바는 "Three to five destinations of equal importance", 좁은 창, 모든 화면에서 같은 목적지에 쓴다. — https://developer.android.com/develop/ui/compose/components/navigation-bar
  - `NavigationSuiteScaffold`는 같은 목적지 목록을 창 크기에 따라 좁으면 내비게이션 바, 그 밖엔 내비게이션 레일로 그린다. 넓은 창에서 내비게이션 서랍으로 바꿀 수도 있다. — https://developer.android.com/develop/ui/compose/layouts/adaptive/build-adaptive-navigation
  - FAB는 "perform a primary action in an application"에 쓰는 단추다. 보기로 메모 앱의 새 메모 만들기를 든다. — https://developer.android.com/develop/ui/compose/components/fab
- **Ferry에 비추면(판단)**: 목적지 넷은 두 지침 모두의 범위 안이다. 새 글·새 카드는 탭이 아니라 FAB나 목록 머리 단추가 맞다. 탭 이름을 한 낱말로 하라는 지침은 "영감 카드"보다 "글감"이나 "메모" 쪽에 맞는다.

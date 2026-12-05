# 블로그 카테고리는 어떻게 나누고 보여 주나

조사일: 2026-12-04. 질문: "다른 블로그들은 카테고리를 몇 단계로 나누고, 독자에게 어떻게 보여 주나? Ferry의 3단계 트리가 지저분해 보이는데 어떻게 할까?"

> **결정 (2026-12-04, broco): A.** 카테고리는 2단계까지, 사이드바 트리에는 카테고리만(글은 카테고리 글 목록에서). 시안(prototypes/blog-design/merged.html)에서 네 갈래를 화면으로 비교한 뒤 골랐다. GLOSSARY.md와 docs/user-stories.md에 반영했다.

자세한 근거는 아래 부록 A(한국), 부록 B(해외·IA)에 플랫폼별로 있고, 주장마다 출처 URL을 달았다. §1~§2는 사실, §3~§4는 그 사실에서 끌어낸 판단이다. 판단에는 "추천" 또는 "판단"이라고 적었다.

## Ferry의 지금 규칙 (2026-12-04)

- 발행하는 글은 카테고리 하나에 들어간다. 카테고리는 3단계까지, 글은 어느 단계에나 둔다. (GLOSSARY.md, docs/user-stories.md)
- 카테고리는 비어 있을 때만 지운다. 글에는 태그가 없다(태그는 영감 카드에만). 글 주소는 `/posts/<글 번호>`라 카테고리와 상관없다.
- 시안(prototypes/blog-design/merged.html): 사이드바에서 홈·소개 바로 아래 카테고리 트리(3단계, 안에 글도 보임), 그 아래 최근 글 3개.

## 1. 한눈에

1. **독자에게 3단계 트리를 보여 주는 곳은 하나도 없다.** 가장 깊은 곳이 2단계(티스토리, Jekyll Chirpy)다.
2. **2단계인 곳도 트리에 글은 넣지 않는다.** 티스토리 사이드바는 카테고리 이름과 글 수만 보이고, Chirpy는 트리를 사이드바가 아닌 별도 `/categories/` 페이지에 둔다.
3. **나머지는 대부분 카테고리 트리가 아예 없다.** velog·브런치·Ghost·Medium·Hashnode·dev.to·Docusaurus는 평평한 태그나 시리즈·매거진으로 묶는다. 계층을 허용하는 WordPress조차 최신 기본 테마는 트리를 보여 주지 않고 글마다 "in 카테고리" 한 줄만 단다.
4. **기술 블로그는 한 단계로 평평하다.** 토스는 카테고리 3개 + 아티클 시리즈, 우아한형제들은 카테고리 27개를 한 줄로, 카카오 tech는 태그만, 네이버 D2는 섹션 2개.
5. **순서 있는 묶음은 카테고리와 따로 둔다.** velog·Hashnode·dev.to·토스의 "시리즈", 브런치의 "브런치북", Medium의 "Lists".
6. **NN/g:** 너무 평평해도 너무 깊어도 탈이 난다. 평평한 구조는 범주가 서로 겹치지 않고 알아보기 쉬울 때 잘 맞고, 깊을수록 상위 이름이 모호해지고 글이 묻힌다. 분류 체계(데이터)와 화면 내비게이션은 따로 생각하라고 한다.

## 2. 비교표

| 곳 | 카테고리 깊이 | 대신 쓰는 것 | 독자에게 보이는 방식 | 메뉴에 글 수 |
|---|---|---|---|---|
| 티스토리 | **2** (상위·하위) | 태그 | 사이드바 카테고리 위젯(폴더형/리스트형) | 있음, 0개도 "(0)" |
| 네이버 블로그 | 2 (2차 출처만) | ? | 카테고리 목록, 프롤로그에 카테고리별 영역 | ? |
| velog | 없음 | 태그, 시리즈 | 탭 글/시리즈/소개, 사이드바 태그 목록 | 태그마다 있음 |
| 브런치 | 없음 | 매거진, 브런치북, 키워드 | 작가 페이지 탭 | 탭에 있음 |
| 토스 기술 블로그 | 1 (3개) | 아티클 시리즈 | 위쪽 메뉴 버튼 3개 | 없음 |
| 우아한형제들 기술블로그 | 1 (27개) | — | 위쪽에 한 줄로 | 없음 |
| 카카오 tech | 없음 | 태그 | 태그 목록 | 없음 |
| 네이버 D2 | 없음 | 섹션 2개 | 위쪽 탭 | 없음 |
| WordPress | 제한 언급 없음 | 태그 | 최신 기본 테마: 글마다 "in 카테고리", 트리 없음 | — |
| Ghost | 없음 | 태그(첫 태그가 대표) | 카드·글에 대표 태그 하나 | — |
| Medium | 없음 | 태그 5개, Lists | 태그 페이지, Lists 탭 | — |
| Hashnode | 없음 | 태그, 시리즈(글당 0~1) | 시리즈 페이지, 메뉴에 고정 | — |
| Substack | 없음 | 섹션(메일링 리스트), 태그 | 홈 위쪽 섹션 탭 | — |
| dev.to | 없음 | 태그 4개, 시리즈 | 태그, 시리즈 | — |
| Hugo / Jekyll | 0 (평평) | 태그 | 목록 페이지 | — |
| Jekyll Chirpy | **2** | 태그 | 사이드바엔 탭만, 트리는 `/categories/` 페이지 | 카테고리 페이지에 |
| Docusaurus 블로그 | 없음 | 태그 | 사이드바 = 최근 글 5개 | — |
| 1인 블로그 3곳 (jvns.ca, simonwillison.net, overreacted.io) | 0~1 | 태그·시리즈, 또는 없음 | 홈에 주제 제목, 또는 날짜순 목록 | — |

## 3. 판단: Ferry 시안이 지저분해 보이는 까닭

지금 트리에는 다른 곳에 없는 것이 셋 겹쳐 있다.

1. **3단계 들여쓰기**: 조사한 곳 어디에도 없다.
2. **트리 안의 글**: 카테고리 트리에 글까지 넣는 블로그는 없다. 노션은 넣지만 노션은 블로그가 아니라 문서 도구다.
3. **안내선과 글 수**: 단계마다 선과 숫자가 붙어 줄마다 볼 것이 늘어난다.

## 4. Ferry가 고를 수 있는 길 (추천은 표시함)

| | 바꾸는 것 | 얻는 것 | 잃는 것 | 바뀌는 규칙 |
|---|---|---|---|---|
| **A. 2단계 + 트리엔 카테고리만** (티스토리·Chirpy) — **추천** | 카테고리 최대 2단계. 사이드바 트리에서 글을 빼고 카테고리 이름(과 글 수)만 | 티스토리 독자에게 익숙한 모양. 들여쓰기 한 번뿐이라 깔끔. 글이 늘어도 사이드바 길이가 그대로 | "개발 > 백엔드 > 데이터베이스" 같은 3단계 분류 | GLOSSARY·스토리의 "3단계" → "2단계" |
| **B. 1단계 + 시리즈** (토스·Hashnode·velog) | 카테고리는 한 단계 5~8개. 순서 있는 연재는 "시리즈"로 따로 | 가장 단순. 사이드바가 홈·소개·카테고리 몇 개로 끝남 | 하위 카테고리. 시리즈라는 새 개념을 만들어야 함 | 카테고리 1단계로, 시리즈 용어·스토리 새로 |
| **C. 데이터는 3단계, 사이드바엔 1단계만** (WordPress 블록 테마, Chirpy의 별도 페이지) | 사이드바엔 맨 위 카테고리만. 하위 카테고리와 글은 카테고리 페이지에서 | 지금 규칙을 그대로 두고 화면만 정리 | 사이드바에서 한눈에 구조를 못 봄. 깊이 들어가야 찾음 | 없음 |
| **D. 카테고리 없이 태그 + 시리즈** (velog·Ghost) | 카테고리 대신 글마다 태그 여러 개 | 겹치는 주제를 자연스럽게 표현 | "글은 카테고리 하나" 규칙과 "글에 태그 없음" 결정을 둘 다 뒤집음. 사이드바 트리가 사라짐 | 가장 큼 |

**추천: A.** 근거:
- 조사한 곳 중 트리를 보여 주는 곳의 최대치가 2단계이고, 그런 곳도 트리에 글을 넣지 않는다.
- 티스토리와 같은 2단계라 그쪽 독자에게 익숙하고, 나중에 티스토리 글을 옮겨 오더라도 카테고리 구조가 그대로 맞는다.
- 규칙 변경이 숫자 하나("3" → "2")로 끝나고, "글은 카테고리 하나", "비어 있어야 지움", "태그 없음"은 그대로다.
- 순서 있는 연재(예: "Rust 공부" 1~6편)가 필요해지면 그때 B의 시리즈만 따로 더하면 된다. 지금 정할 필요는 없다.

A를 고르면 시안에서 할 일: 트리 2단계로 줄이기, 트리 속 글 기본값 "숨김"(보고 있는 글의 카테고리만 표시), 글 목록은 카테고리 페이지에서.

## 5. 확인하지 못한 것 (요약)

- 티스토리가 "2단계까지"라고 적은 공식 문구는 못 찾았다(실제 HTML 구조와 제3자 코드로만 확인).
- 네이버 블로그는 help.naver.com·blog.naver.com이 막혀 전부 2차 출처다.
- Medium·Substack 도움말은 403, Hashnode 문서는 DNS 오류로 열지 못해 검색 요약·옛 공식 글로 대신했다.
- 당근 테크 블로그(Medium)는 403으로 못 봤다.
- 자세한 목록은 각 부록 끝에 있다.

## 부록 A. 한국 플랫폼과 기술 블로그

조사일: 2026-12-04. 각 주장 옆에 출처 URL. 확인 못 한 것은 맨 아래에.

**한눈에:** 3단계 트리를 쓰는 곳은 없음. 티스토리·네이버(2차 출처)는 상위+하위 **2단계**가 끝. velog·브런치·카카오 tech·D2는 **카테고리 트리 자체가 없고** 태그/시리즈/매거진·브런치북/섹션 탭으로 대신함. 토스·우아한형제들은 **1단계** 평평한 카테고리(토스는 3개 + 시리즈 따로). 메뉴에 글 수를 붙이는 건 티스토리(카테고리)·velog(태그)·브런치(탭)뿐이고 기술 블로그는 안 붙임.

### 1. 티스토리
- **최대 깊이: 상위 + 하위 2단계** (그 위에 전체 글을 뜻하는 루트 1개가 따로 있음: 주소 `/category`, 이 블로그에선 이름이 '티스토리 이야기'). 티스토리 공식 공지 블로그의 실제 HTML이 `ul.tt_category`(루트, `link_tit`) > `ul.category_list`(상위, `link_item`) > `ul.sub_category_list`(하위, `link_sub_item`) 세 겹뿐이고, 하위 아래로 더 내려가는 목록이 없음. 주소도 `/category/상위/하위` 꼴. — https://notice.tistory.com/ (2026-12-04 curl로 확인)
  - 공식 Open API 문서도 카테고리에 `parent`(부모 ID) 하나와 `label`("부모 카테고리를 포함한 전체 이름, '/'로 구분")만 둠. 깊이 제한 문구는 없음. — https://tistory.github.io/document-tistory-apis/apis/v1/category/list.html
- **글 수 표시: 있음.** 루트·상위·하위 모두 이름 옆에 `(2085)`, `(1115)`, `(222)` 같은 괄호 글 수(`span.c_cnt`). 글 0개인 하위 카테고리도 `(0)`으로 그대로 노출됨("자주 묻는 질문들 (0)"). 상위 '새로운 소식 (1115)'가 하위 합(842)보다 커서, 상위에 직접 넣은 글까지 더한 값으로 보임(해석). — https://notice.tistory.com/
- **독자에게 보이는 방식:** 스킨 치환자 두 가지 — `[##_category_##]` "폴더 형식의 카테고리", `[##_category_list_##]` "리스트 형식의 카테고리". 사이드바에 넣는 위젯. — https://tistory.github.io/document-tistory-skin/sidebar/category.html
- **태그: 있음.** 스킨 문서에 '태그 클라우드' 페이지와 사이드바 '랜덤태그' 치환자가 따로 있음. — https://tistory.github.io/document-tistory-skin/ (목차: contents/tag.html, sidebar/random_tag.html)
- **시리즈: 공식 문서에서 확인 못 함.**
- 카테고리 개수 제한: 공식 문서에서 확인 못 함. (제3자 GitHub 프로젝트가 "티스토리는 2단계까지라 부모는 최상위만 가능"이라고 적음 — 공식 아님: https://github.com/seunggulee1007/tstory-mcp)

### 2. 네이버 블로그
> 1차 출처를 하나도 열지 못함: `help.naver.com`은 가져오기 도구가 막혀 있고("unable to fetch"), `blog.naver.com`은 검색 도구에서 "not accessible to our user agent"로 막힘. 봇 차단을 우회하지 않고 넘어감. 아래는 **2차 출처**뿐.
- **최대 깊이: 상위 + 하위 2단계(추정).** "1차적으로 생성되는 카테고리에 추가로 2차의 카테고리, 즉 하위 카테고리를 생성할 수 있"다는 2016년 개인 글. — https://brunch.co.kr/@apost/22
  - 개인 가이드도 "상위 카테고리 클릭 → [카테고리 추가]"로 하위를 만들고 드래그로 하위로 옮긴다고 설명(3단계 언급 없음). — https://www.keyzard.cc/coom2401/nb/223855460132
- **개수 제한:** 2016년 글은 "몇 개라도" 만들 수 있다고 함. 현재 정책은 미확인. — https://brunch.co.kr/@apost/22
- **독자에게 보이는 방식:** 메인 '프롤로그'에 관리자가 고른 카테고리별 영역이 나오고, 카테고리 3개를 골라 노출하는 식으로 운영하라는 조언. — https://brunch.co.kr/@apost/22
- **구분선:** 근거 URL을 하나도 못 얻음. 확인 못 함.
- 태그/시리즈: 이번 조사에서 확인 못 함.

### 3. velog
- **카테고리: 독자 화면·API에 없음 (깊이 0).** 글 묶는 수단은 **태그**(다대다)와 **시리즈**(순서 있는 묶음) 둘뿐.
  - 서버 TypeORM 엔티티 목록에 `Post`, `Tag`, `PostsTags`, `Series`, `SeriesPosts`는 있고 Category 엔티티는 없음. `Post.tags`는 `post_tags` 조인 테이블로 잇는 `ManyToMany`. — https://github.com/velopert/velog-server/tree/master/src/entity , https://github.com/velopert/velog-server/blob/master/src/entity/Post.ts
  - 단, DB 스키마(Prisma)에는 `categories`(parent·order 칼럼) / `post_categories` 테이블이 남아 있음. 서버·클라이언트 코드에서 "category" 검색 결과는 광고·채용(ad, wanted, JobPositions) 관련 파일뿐이라, 글 분류로는 쓰이지 않는 옛 흔적으로 보임(해석). — https://github.com/velopert/velog-server/blob/master/prisma/schema.prisma
- **시리즈:** `series`(이름·설명·썸네일·url_slug) + `series_posts`(`index` 정수로 순서). (`series_posts`의 (시리즈, 글) 인덱스가 유니크가 아니라 스키마상 한 글이 여러 시리즈에 들어가는 걸 막지는 않음 — 해석, UI에서 허용하는지는 미확인.) — https://github.com/velopert/velog-server/blob/master/src/entity/SeriesPosts.ts , https://github.com/velopert/velog-server/blob/master/src/entity/Series.ts
- **독자에게 보이는 방식:**
  - 사용자 페이지 탭 3개: **글 / 시리즈 / 소개**. — 라이브 https://velog.io/@velopert/posts , 코드 https://github.com/velopert/velog-client/blob/master/src/components/velog/VelogTab.tsx
  - 사이드바 **"태그 목록"**: 맨 위 "전체보기 (전체 글 수)", 그 아래 태그마다 "이름 (글 수)", 누르면 `/@user?tag=이름`으로 필터. 평평한 한 단계 목록. — https://github.com/velopert/velog-client/blob/master/src/components/velog/UserTagVerticalList.tsx (라이브 페이지 가져오기에서는 이 사이드바가 렌더되지 않아 코드로만 확인)
- **글 수 표시:** 태그마다 `(posts_count)`. — 위 UserTagVerticalList.tsx

### 4. 브런치 (브런치스토리)
- **카테고리 트리: 없음.** 글을 묶는 단위는 **매거진**과 **브런치북**, 둘 다 한 단계(중첩 없음).
- **매거진:** "글을 주제별로 묶어 연재하거나" 여러 작가 글을 모으는 기능, 공동 매거진 가능("다른 작가들과 함께 글을 모아…"). — https://cs.kakao.com/helps_html/1073184006?locale=ko (도움말 목록 https://cs.kakao.com/helps?service=54&locale=ko&category=89 에서 확인)
  - 발행된 글만 매거진에 보낼 수 있고, 발행 때나 발행 후 편집 화면에서 보냄. 한 글이 여러 매거진에 들어가는지는 도움말에 없음. — https://cs.kakao.com/helps_html/1073184007?locale=ko
- **브런치북:** 책처럼 묶는 단위. "최소 10화~최대 30화로 목차를 구성", 총 읽는 시간 60분 이하 권장. — https://cs.kakao.com/helps_html/1073194287?locale=ko
- **개수 제한:** 2021-06-30 공지로 "브런치북 최대 30개 / 매거진 최대 30개"(전에는 각 10개), "각 30개씩 총 60개까지 작품". — https://brunch.co.kr/@brunch/275
- **독자에게 보이는 방식:** 작가 페이지 탭이 평평하게 **작가소개 / 글 (405) / 작품 (12) / 독서노트 (0)**. 탭에 개수 표시. 매거진·브런치북은 '작품' 탭 쪽에 모이는 것으로 보임(공지의 "총 60개까지 작품" 표현과 맞음, 페이지 가져오기로는 목록 내용까지는 못 봄). — https://brunch.co.kr/@brunch
- **키워드:** 플랫폼 전체에 `brunch.co.kr/keyword/이름` 꼴 키워드 페이지가 있음(검색 결과로 존재만 확인, 예: https://brunch.co.kr/keyword/%EB%AA%A9%EB%A1%9D ). "카카오가 지정한 단어 중 3개를 골라야 한다"는 건 개인 글 주장 — 공식 확인 못 함.

### 5. 국내 기술 블로그 (2026-12-04 라이브 HTML을 curl로 받아 확인)
| 블로그 | 깊이 | 독자에게 보이는 것 | 글 수 표시 |
|---|---|---|---|
| 토스 기술 블로그 | 1단계 | 상단 GNB 버튼 3개 **Engineering / Design / Product**(`/category/…`) + 따로 **"아티클 시리즈"** 묶음(`/series/…`, 예: "Quality at Toss", "접근성 업무일지"). 홈 HTML에 `/tag/` 링크 0개 | 카테고리엔 없음, 시리즈 카드에 "아티클 4 개" |
| 우아한형제들 기술블로그 | 1단계 | 상단 `nav.top-navigation-global`에 카테고리 **27개를 한 줄로 평평하게**(AI, APP, AWS, Backend … 우아콘, 우아한테크캠프 + 미분류 "-"). 주소가 모두 `/category/slug/`라 부모 경로 없음. 워드프레스 기반 | 없음 |
| 카카오 tech | 카테고리 없음 | 상단 GNB **Blog / Events / Careers**, Blog 화면에 **"Tags"** 평평한 목록(tech, ai, frontend …) + "More →"(`/tags`) | 없음 |
| 네이버 D2 | 카테고리 없음 | 상단 섹션 2개 **Hello world / D2 News** + 검색. 서버 HTML에 카테고리·태그 링크 없음 | 없음 |

출처: https://toss.tech/ , https://techblog.woowahan.com/ , https://tech.kakao.com/blog , https://d2.naver.com/home , https://d2.naver.com/helloworld
- 당근 테크 블로그(https://medium.com/daangn)는 Medium이 **403**으로 막아 확인 못 함(우회 안 함).
- 공통점: 3단계 트리를 쓰는 곳은 없음. 많아야 한 단계 카테고리, 그 대신 **시리즈**(토스)나 **태그**(카카오)를 씀. 글 수를 메뉴에 붙인 곳도 없음.

### 확인하지 못한 주장
- 티스토리: 하위 카테고리 아래 3단계를 만들 수 없다는 **공식 문구**(라이브 HTML 구조와 제3자 코드로만 뒷받침), 카테고리 개수 제한, 시리즈 기능 유무.
- 네이버 블로그: 전부 2차 출처. 특히 **구분선** 기능, 하위 단계 수, 개수 제한, 태그/시리즈. help.naver.com·blog.naver.com이 도구에서 막힘.
- velog: DB의 `categories` 테이블이 정말 안 쓰이는지(코드 검색으로 추정), 한 글이 여러 시리즈에 들어갈 수 있는지(UI 기준).
- 브런치: 글 하나에 붙이는 **키워드**가 정해진 목록에서 고르는 몇 개인지(개인 글만 있음), 한 글이 여러 매거진에 들어갈 수 있는지, '작품' 탭이 매거진·브런치북을 정확히 어떻게 나열하는지.
- 당근 테크 블로그: Medium 403.
- 토스: 글 상세 페이지에 태그가 있는지(홈만 봄).

## 부록 B. 해외 플랫폼, 정적 사이트, IA 가이드

조사일: 2026-12-04. 모든 주장에 출처 URL. 1차 출처(공식 문서, 플랫폼 GitHub 소스, 실제 사이트) 우선.

### 한눈에 보기

| 플랫폼 | 카테고리 최대 깊이 | 글당 카테고리 | 태그 | 시리즈/묶음 | 독자에게 보이는 방식(기본값) |
|---|---|---|---|---|---|
| WordPress | 제한 언급 없음(계층형) | 1개 이상 | 있음(평평) | 코어엔 없음 | TT4/TT5: 글 상단 "in 카테고리", 하단 태그. 트리는 선택형 사이드바 템플릿(TT4)에만 |
| Ghost | 카테고리 없음 | — | 있음(평평), 첫 태그=primary, `#`=internal | 없음 | 카드·글에 primary tag 1개 |
| Medium | 없음 | — | topic 최대 5개 | Lists(큐레이션) | 태그 페이지, 프로필 Lists 탭 |
| Hashnode | 없음 | — | 전역 태그(평평) | 시리즈(글당 0~1) | 시리즈 페이지, 네비바 고정 |
| Substack | 없음 | 섹션(드롭다운 1개) | 있음 | 섹션=메일링 리스트 | 홈 상단 섹션 탭 |
| Blogger | 없음 | — | 라벨(평평) | 없음 | 라벨 필터 |
| dev.to | 없음 | — | 최대 4개 | `series:` 필드 | 태그, 시리즈 |
| Hugo | 0(평평) | 여러 개 | 기본 제공 | 없음 | `/categories/`, `/tags/` 목록 페이지 |
| Jekyll | 0(평평 맵, 폴더→카테고리) | 여러 개 | 있음 | 없음 | 테마 몫 |
| Chirpy | **2** | 최대 2요소(상위, 하위) | 무제한 | 없음 | 사이드바엔 탭만, 트리는 `/categories/` 페이지, 우측 상위 10개 태그 |
| Docusaurus | 카테고리 없음 | — | 있음(`tags.yml`) | 없음 | 사이드바=최근 글 5개 |

### 1. WordPress

- **최대 깊이**: 카테고리는 부모(Category Parent)를 지정해 계층을 만들 수 있다. 공식 문서에 깊이 제한 언급은 없다. 이름은 부모가 달라도 전역에서 유일해야 한다. 부모 카테고리 페이지는 하위 카테고리 글까지 모두 보여 준다. — https://wordpress.org/documentation/article/posts-categories-screen/
- **글당 카테고리**: "Each post in WordPress is filed under one or more Categories" — 글은 최소 1개(미지정 시 기본 카테고리, 삭제 불가), 여러 개 가능. — 같은 문서
- **태그**: 개발자 문서 정의상 카테고리는 "hierarchical taxonomy", 태그는 "non-hierarchical taxonomy". — https://developer.wordpress.org/themes/functionality/categories-tags-custom-taxonomies/
- **용도 구분**: "Categories are best used for broad groupings of topics", 태그는 더 구체적인 키워드. 같은 이름을 카테고리와 태그에 동시에 쓸 수 없고, 둘을 서로 변환하는 도구가 있다. — https://wordpress.com/support/posts/categories-vs-tags/
- **시리즈**: 코어 기능 없음(플러그인 영역). (코어 문서에 시리즈 개념이 없음을 위 문서들에서 확인)
- **독자에게 보이는 방식 (기본 테마 소스 확인)**:
  - Twenty Twenty-Five: 글 상단에 "Written by 〈작성자〉 in 〈카테고리〉" 한 줄(`post-terms term=category`), 글 하단에 태그 목록(`post-terms term=post_tag`). 홈/아카이브는 날짜순 글 목록뿐이고, 템플릿과 패턴 전체를 훑어봐도 카테고리 목록(`wp:categories`)이나 태그 클라우드(`wp:tag-cloud`) 블록이 하나도 없다. 숨은 사이드바 패턴도 "Other Posts"(최신 글 4개)만 보여 준다. 아카이브 페이지는 제목+카테고리 설명(`query-title`, `term-description`)만. — https://github.com/WordPress/twentytwentyfive/blob/trunk/templates/single.html , https://github.com/WordPress/twentytwentyfive/blob/trunk/patterns/hidden-written-by.php , https://github.com/WordPress/twentytwentyfive/blob/trunk/patterns/hidden-sidebar.php , https://github.com/WordPress/twentytwentyfive/blob/trunk/templates/archive.html
  - Twenty Twenty-Four: 기본 single.html은 상단 메타에 "in 〈카테고리〉", 하단에 태그를 pill 모양으로. 계층형 카테고리 목록(`wp:categories showHierarchy:true showPostCounts:true`, 제목 "Popular Categories")은 선택형 커스텀 템플릿 "Single with Sidebar"/"Page with Sidebar"에만 들어 있다. — https://github.com/WordPress/wordpress-develop/blob/trunk/src/wp-content/themes/twentytwentyfour/templates/single.html , https://github.com/WordPress/wordpress-develop/blob/trunk/src/wp-content/themes/twentytwentyfour/patterns/hidden-sidebar.php , https://github.com/WordPress/wordpress-develop/blob/trunk/src/wp-content/themes/twentytwentyfour/patterns/hidden-post-meta.php
  - 참고: 옛 클래식 테마(Twenty Seventeen)는 사이드바 위젯에 카테고리 링크를 보여 줬다고 공식 문서가 설명한다 — 블록 테마 세대로 오면서 기본값에서 빠진 셈. — https://wordpress.org/documentation/article/posts-categories-screen/
- **요점**: 데이터 모델은 깊은 계층을 허용하지만, 최신 기본 테마는 독자에게 트리를 보여 주지 않는다. 글마다 "in 카테고리" 한 단어 + 하단 태그가 기본.

### 2. Ghost

- **카테고리 없음, 태그만**. 계층(부모/자식 태그) 기능은 문서 어디에도 없다 — 평평하다. 태그 컬렉션이 곧 "카테고리" 역할: "Tag collections are dedicated content collections for each category of content". — https://ghost.org/help/tags/
- **글당 태그**: 여러 개. 각 태그는 `/tag/{slug}/` 아카이브(페이지네이션, RSS, 커버 이미지, 메타데이터)를 자동으로 가진다. — https://ghost.org/help/tags/
- **Primary tag**: 태그 목록의 첫 번째가 primary tag — "The first tag in the list is always given the most importance". 테마는 보통 이것 하나만 보여 준다. — https://ghost.org/help/tags/ , 라우팅 문서도 primary_tag를 "simply the first tag that is entered in the tag list"로 설명. — https://docs.ghost.org/themes/routing
- **Internal tag**: `#`로 시작하는 태그는 독자에게 안 보이고, 테마 스타일링·필터용("Internal tags use a hashtag"). — https://ghost.org/help/tags/
- **고급 구조(routes.yaml)**: collection(글은 "only ever be in one collection", URL 결정), channel(필터로 정의한 영구 검색 결과, 여러 곳에 중복 가능), taxonomy는 tag와 author 두 개뿐이고 "can't define new or custom taxonomies". — https://docs.ghost.org/themes/routing
- **시리즈**: 별도 기능 없음(태그 또는 channel로 흉내).
- **독자에게 보이는 방식 (테마 소스 확인)**: 기본 테마 Casper와 Source 모두 글 카드와 글 상단에 **primary tag 하나만** 링크로 표시. 사이드바 태그 트리는 없고, 상단 내비게이션은 운영자가 직접 고른 링크(`{{navigation}}`). — https://github.com/TryGhost/Casper/blob/main/partials/post-card.hbs , https://github.com/TryGhost/Casper/blob/main/post.hbs , https://github.com/TryGhost/Source/blob/main/partials/post-card.hbs , https://github.com/TryGhost/Source/blob/main/post.hbs
- **요점**: 깊이 0(평평한 태그) + "대표 태그 1개" 규칙으로 카테고리 역할을 대신한다. 큰 섹션이 필요하면 내비게이션 메뉴에 태그 페이지 몇 개를 손으로 건다.

### 3. Medium / Hashnode / Substack / Blogger / dev.to

#### Medium
- **카테고리 없음. 글당 topic(태그) 최대 5개**, 평평함. 출판물(publication)도 자기 주제 topic을 최대 5개 고른다. — https://help.medium.com/hc/en-us/articles/214741038-Tags (WebFetch 403 차단, 검색 결과 요약으로만 확인)
- **Lists**: 읽은 글을 "Save"로 리스트에 담는 큐레이션 기능. 공개 리스트는 프로필의 Lists 탭에 보이고, 순서 재배열 가능. 남의 글도 담을 수 있다(작성자 분류라기보다 큐레이션). — https://help.medium.com/hc/en-us/articles/214993247 (403, 검색 요약), https://blog.medium.com/curate-and-share-stories-with-lists-2c27326d096
- **깊이**: 0. 시리즈 기능은 별도로 없음(리스트로 대신).

#### Hashnode
- **태그 + 시리즈**. 태그는 Hashnode 전체가 공유하는 전역 태그(팔로워 수를 가짐)이고, GraphQL 스키마의 `Tag` 타입에 부모/자식 필드가 없다 — 평평함. — https://github.com/Hashnode/starter-kit/blob/main/packages/blog-starter-kit/themes/enterprise/generated/graphql.ts
- **시리즈**: 글의 `series` 필드는 단수("Information of the series the post belongs to") → **글당 시리즈 0~1개**. 같은 스키마. 시리즈는 블로그에 자기 URL(`/series/...`)을 갖고, 운영자가 네비바에 페이지·시리즈·외부 링크를 우선순위대로 고정할 수 있다. — https://townhall.hashnode.com/create-series-on-your-blog-and-customize-navbar.md (2021년 공식 블로그 글)
- 공식 스타터 킷 테마에 `pages/series/[slug].tsx`, `pages/tag/[slug].tsx` 두 종류 아카이브만 있다(카테고리 페이지 없음). — https://github.com/Hashnode/starter-kit/tree/main/packages/blog-starter-kit/themes/enterprise/pages
- 도움말 사이트(docs.hashnode.com, support.hashnode.com)는 DNS 오류로 열리지 않았다.

#### Substack
- **Section + Tag**. Section은 "different mailing lists associated with distinct topics" — 주제별 메일링 리스트이고, 구독자가 섹션별로 수신을 켜고 끈다. 태그는 "organize your posts without creating separate mailing lists". — https://on.substack.com/p/a-guide-to-publication-sections (Substack 공식 출판물)
- **보이는 방식**: "Each section will appear in a tab at the top of your publication's homepage." 섹션을 네비에서 숨길 수 있고, 글을 홈에서 숨겨 특정 섹션에만 둘 수도 있다. — 같은 글
- **깊이**: 하위 섹션 언급 없음(평평함). 글 작성 시 섹션을 드롭다운 하나로 고르므로 글당 1개로 보이나 명시는 없음. 태그도 네비바에 걸 수 있다(검색 요약). — https://on.substack.com/p/guide-website-customization-organization
- support.substack.com 도움말은 WebFetch 403.

#### Blogger
- **Label만** 있다: "You can use labels to organize your posts", "Your readers can use your labels to filter the content they get". 여러 개는 쉼표로 구분. 계층 언급 없음(평평함), 개수 제한 언급 없음. — https://support.google.com/blogger/answer/154172?hl=en

#### dev.to (Forem)
- **글당 태그 최대 4개**: "Add up to four comma-separated tags per post"; 프런트매터 `tags: max of four tags`. — https://dev.to/p/editor_guide
- **시리즈**: 프런트매터 `series: post series name` 필드로 묶는다. — 같은 문서
- 카테고리 없음, 깊이 0.

#### 소결
글로벌 블로그 플랫폼 중 **계층형 카테고리를 가진 것은 WordPress뿐**이고, 나머지는 모두 평평한 태그(보통 글당 4~5개 제한) + 순서가 있는 묶음(시리즈/리스트/섹션) 조합이다.

### 4. 정적 사이트: Hugo / Jekyll / Chirpy / Docusaurus

#### Hugo
- **기본 taxonomy 2개**: "The default configuration defines two taxonomies, `categories` and `tags`." 둘 다 끌 수 있다(`disableKinds: [taxonomy, term]`). — https://gohugo.io/configuration/taxonomies/
- **깊이 0**: "a taxonomy is a flat list of terms rather than a nested data structure." — 카테고리도 태그와 똑같이 평평하다. 각 taxonomy마다 전체 목록 페이지(`/categories/`)와 용어별 페이지(`/categories/development/`)를 자동 생성. — https://gohugo.io/content-management/taxonomies/
- 계층이 필요하면 taxonomy가 아니라 콘텐츠 폴더 구조(section)를 쓰는 것이 Hugo의 방식(위 문서는 term 사이의 중첩을 제공하지 않는다고만 확인됨).

#### Jekyll
- 카테고리와 태그 둘 다 프런트매터 리스트. 차이는 **URL**: "categories of a post may be incorporated into the generated URL for the post, while tags cannot be." `_posts` 위의 폴더(`movies/horror/_posts/...`)는 카테고리 `movies`, `horror`로 읽힌다. — https://jekyllrb.com/docs/posts/
- `site.categories`, `site.tags`는 이름→글 목록의 **평평한 맵**이다. 즉 `movies/horror`도 진짜 부모-자식이 아니라 두 개의 독립 카테고리로 저장된다(계층은 테마가 순서로 해석해야 함). — 같은 문서

#### Jekyll Chirpy 테마 (저장소에서 확인)
- **카테고리 최대 2단계 + 태그 무제한**: "The `categories` of each post are designed to contain up to two elements, and the number of elements in `tags` can be zero to infinity." 형식 `categories: [TOP_CATEGORY, SUB_CATEGORY]`. — https://github.com/cotes2020/jekyll-theme-chirpy/blob/master/_posts/2019-08-08-write-a-new-post.md
- 구현: `categories.html`이 `post.categories[0]`을 상위, `post.categories[1]`을 하위로 묶어 접이식 카드로 그리고, 상위 카드에 "하위 카테고리 N개, 글 M개"를 표시. — https://github.com/cotes2020/jekyll-theme-chirpy/blob/master/_layouts/categories.html
- **독자에게 보이는 방식**: 왼쪽 사이드바에는 카테고리 트리가 **없고**, 탭 메뉴(Home / Categories / Tags / Archives / About)만 있다. 카테고리 트리는 별도 `/categories/` 페이지에서만 본다. 오른쪽 패널에는 "최근 업데이트"와 글 수 상위 **10개 태그만**(Trending Tags, `MAX = 10`). 글 상단엔 카테고리 경로, 하단엔 태그. — https://github.com/cotes2020/jekyll-theme-chirpy/blob/master/_includes/sidebar.html , https://github.com/cotes2020/jekyll-theme-chirpy/blob/master/_tabs/categories.md , https://github.com/cotes2020/jekyll-theme-chirpy/blob/master/_includes/trending-tags.html , https://github.com/cotes2020/jekyll-theme-chirpy/blob/master/_layouts/default.html , https://github.com/cotes2020/jekyll-theme-chirpy/blob/master/_layouts/post.html

#### Docusaurus 블로그
- **태그만**, 카테고리 옵션 없음. 태그는 "another dimension of categorization"; 미리 정의한 `tags.yml`(label/permalink/description)을 쓰고 `onInlineTags: 'throw'`로 즉석 태그를 금지해 일관성을 강제할 수 있다. — https://docusaurus.io/docs/blog , https://docusaurus.io/docs/api/plugins/@docusaurus/plugin-content-blog
- 기본 라우트: `/blog/tags`, `/blog/archive`, 작성자 페이지 `/blog/authors`(작성자별 `page: true`). — 플러그인 API 문서
- **사이드바**: "The blog sidebar displays recent blog posts." 기본 5개(`blogSidebarCount`), 제목 기본값 "Recent posts". 즉 사이드바는 분류가 아니라 최근 글. — https://docusaurus.io/docs/blog
- 깊이 0. 시리즈 없음.

### 5. 정보 구조(IA) 가이드: 얕은 vs 깊은 계층

#### Nielsen Norman Group
- **Flat vs. Deep Website Hierarchies** (Kathryn Whitenton, 2013-11-10): 정답은 없고 "going too far to either extreme will backfire". 너무 평평하면 긴 메뉴에 압도되고 겹치는 범주가 생긴다(예: 32개 항목 메뉴). 너무 깊으면 콘텐츠가 묻혀 길을 잃고, 상위 단계 라벨이 모호해진다. 평평한 구조는 "distinct, recognizable categories"일 때 잘 작동한다. 깊어질수록 "it's critical to provide alternative navigation options"(검색, 브레드크럼, 사이트맵). — https://www.nngroup.com/articles/flat-vs-deep-hierarchy/
- **Taxonomy 101** (Page Laubheimer, 2022-07-03): 택소노미는 통제 어휘이고 "a backstage structure that complements the visible navigation" — 분류 체계와 독자에게 보이는 내비게이션은 별개다. 작게 시작해도 된다: "Simply having a small set of topics that you assign consistently". 콘텐츠 하나에만 붙는 용어("singularities")는 낭비. — https://www.nngroup.com/articles/taxonomy-101/
- **Polyhierarchies** (Page Laubheimer, 2018-05-13): 한 항목이 여러 부모를 갖는 구조는 "should be used with restraint"; 부모가 많으면 인지 부하 증가, 겹침이 심하면 facet(=태그처럼 독립 축)이 낫다. 3단계 미만 계층이면 브레드크럼 없이도 괜찮다. — https://www.nngroup.com/articles/polyhierarchy/

#### 실제 1인 블로그 (라이브 사이트, 2026-12-04 확인)
- overreacted.io (Dan Abramov): 홈에 날짜순 글 목록만. nav/aside/카테고리/태그 없음. — https://overreacted.io/
- jvns.ca (Julia Evans): 홈에 "Most recent 10 posts" 다음, **한 단계짜리 주제 제목 42개** 아래 글 목록(git, dns, terminals, uncategorized …). 깊이 1, 사이드바 트리 없음. — https://jvns.ca/
- simonwillison.net (Simon Willison): 평평한 태그 약 1,866개(`/tags/`) + 시리즈 17개(`/series/`). 카테고리 없음. — https://simonwillison.net/tags/ , https://simonwillison.net/series/

#### 글 수십~수백 편 1인 블로그에 대한 시사점 (위 출처에서 추론한 것, 출처 자체의 주장 아님)
1. 독자에게 보이는 분류는 **깊이 0~1**이 사실상 표준이다. 계층을 허용하는 WordPress조차 최신 기본 테마는 트리를 보여 주지 않고, 2단계를 명시적으로 지원하는 Chirpy도 트리를 사이드바가 아닌 별도 페이지에 둔다.
2. 글 수백 편을 3단계로 나누면 말단 카테고리마다 글이 몇 편뿐이기 쉽다 — NN/g가 말하는 "singularities"와 "모호한 상위 라벨" 문제가 동시에 생긴다.
3. 흔한 대안 조합: (a) 겹치지 않는 상위 주제 5~10개 정도(평평) + (b) 자유 태그(겹침 담당, facet 역할) + (c) 순서가 중요한 글 묶음은 시리즈. 사이드바엔 트리 대신 최근 글(Docusaurus), 대표 태그 1개(Ghost), 상위 N개 태그(Chirpy 10개) 같은 **짧은 목록**을 둔다.
4. 분류 체계(데이터)는 깊게 유지하되 화면에는 얕게 보여 주는 것도 가능하다 — NN/g의 "backstage structure" 구분과 WordPress 블록 테마의 선택이 이 방향이다.

### 6. 확인하지 못한 주장

- **Medium**: help.medium.com이 WebFetch에 403. "글당 topic 최대 5개", "Lists 공개/비공개·프로필 Lists 탭"은 검색 결과 요약으로만 확인(원문 미열람).
- **Substack**: support.substack.com 403. 섹션이 글당 1개라는 점, 하위 섹션이 없다는 점은 공식 가이드에 명시가 없어 "언급 없음"으로만 기록. 태그를 네비바에 걸 수 있다는 점은 검색 요약 기준.
- **Hashnode**: docs.hashnode.com / support.hashnode.com DNS 실패. 시리즈 설명은 2021년 공식 블로그 글 기준이라 현재 UI와 다를 수 있음. 글당 태그 개수 제한(흔히 5개로 알려짐)은 확인 못 함.
- **Blogger**: 라벨 개수/글자 수 제한과 "Labels" 가젯의 표시 방식(목록/클라우드)은 공식 문서에서 확인 못 함.
- **WordPress**: 카테고리 깊이 제한이 "없다"는 것은 문서에 제한 언급이 없다는 뜻일 뿐, 명시 문구는 못 찾음. WordPress.com Reader의 카테고리+태그 합계 제한(흔히 15개로 알려짐)도 확인 못 함.
- **Hugo**: section(폴더) 중첩으로 계층을 표현하는 관례는 taxonomy 문서에서 직접 확인하지 않음(Content sections 문서 미열람).

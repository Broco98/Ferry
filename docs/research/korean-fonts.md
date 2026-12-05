# 무료 한글 글꼴: 깔끔하고 많이 쓰는 것

조사일: 2026-12-05. 질문: "무료 한글 글꼴, 깔끔하고 많이 사용하는 거 리서치해봐." Ferry 블로그의 고딕(본문·제목·UI), 명조(긴 본문), 고정폭(코드)에 무엇을 쓸까?

> **결정 (2026-12-05, broco): 본문도 고딕(Pretendard).** 명조는 쓰지 않는다. 시안(prototypes/blog-design/merged.html)에서 같은 글을 고딕, 본명조(Noto Serif KR), 마루 부리로 견줘 본 뒤 골랐다. 코드는 §6.2 추천대로 JetBrains Mono에 한글은 대체 글꼴로 둔다. 그래서 저장소에 넣을 글꼴은 Pretendard와 JetBrains Mono 둘이다(약 3.2MB).

## Ferry의 지금 상황 (2026-12-05)

- 공개 페이지는 Rust(axum) 서버가 HTML로 그린다. JavaScript 없이 보여야 한다. 관리 화면은 Vite/React/Tailwind다.
- 저장소는 GitHub 공개(MIT)다. 글꼴 파일을 저장소에 넣어 블로그 서버가 직접 줄 수도 있고, CDN에서 받을 수도 있다.
- 글은 한국어 기술 글이고 영어 단어, 인라인 코드, 코드 블록, 표가 섞인다.
- 시안(prototypes/blog-design/merged.html)은 Pretendard 가변 다이나믹 서브셋(jsDelivr, v1.3.9)을 모든 곳에 쓰고, Noto Serif KR(Google Fonts)을 명조 본문 선택지로 둔다. 코드는 `ui-monospace, "SFMono-Regular", "JetBrains Mono", Menlo, Consolas, monospace`로 시스템 글꼴에 맡긴다.

## 조사 방법

- 라이선스는 각 글꼴의 공식 저장소 LICENSE/OFL 파일과 공식 사이트 문구를 직접 읽었다.
- 글자 수(한글 11,172자인지)와 가변 축은 공식 배포 파일을 받아 fontTools로 cmap을 셌다. "직접 셈"이라고 적은 숫자가 이것이다.
- 사용량은 1차 API만 썼다: npm 내려받기(`api.npmjs.org`, 2026-11-04~12-03), jsDelivr 요청 수(`data.jsdelivr.com`, 2026-11-03~12-02), GitHub 별 수(`gh api`), Google Fonts 인기 순위(`fonts.google.com/metadata/fonts`의 `popularity`, 1,961개 패밀리 중 순위), 네이버 글꼴 페이지의 내려받기 수(`data-download` 값).
- 숫자를 읽을 때 주의할 점은 §2.3에 따로 적었다.

## 1. 한눈에

§1~§5는 사실, §6은 그 사실에서 끌어낸 판단이다.

1. **고딕은 Pretendard가 가장 많이 쓰인다.** jsDelivr에서 한 달 335억 요청으로 전체 패키지 1위, npm 한 달 304만 회. Google Fonts 안에서는 Noto Sans KR이 27위로 한국어 글꼴 1위다.
2. **후보 대부분이 SIL OFL 1.1이다.** 웹 임베딩, 자체 호스팅, 공개 저장소에 파일 넣기, 수정·서브셋이 모두 된다. 조건은 셋: 저작권 줄과 라이선스 전문을 함께 둘 것, 글꼴만 따로 팔지 않을 것, 수정본(서브셋 포함)에는 Reserved Font Name을 쓰지 않을 것.
3. **빠지는 것**: Toss Product Sans(공개 배포 없음), KoPub(웹 임베딩은 별도 승인, 수정 금지). 리디바탕은 공식 페이지가 막혀 라이선스를 확인하지 못했다.
4. **웹폰트 파일이 11,172자가 아닌 경우가 있다.** SUIT 공식 WOFF2 2,668자, Spoqa 서브셋 2,574자, Pretendard 서브셋판 2,780자, 함렛(Google Fonts) 2,788자. 다이나믹 서브셋(Pretendard, Wanted Sans, Google Fonts/Fontsource)은 11,172자를 다 덮고 필요한 조각만 받는다.
5. **명조**: Google Fonts에서는 나눔명조(200위)와 Noto Serif KR(201위)가 나란하다. 네이버 기준으로는 마루 부리 내려받기가 225만 회로 나눔명조의 두 배가 넘는다. 마루 부리는 화면 본문용으로 만들었고, WOFF2 한 굵기 0.41~0.47MB에 11,172자를 다 담는다.
6. **고정폭**: 한글을 담은 무료 고정폭은 D2Coding(2026-10 1.4.0, 활발), 나눔고딕코딩(2016년 이후 멈춤), Sarasa Mono K다. 앞의 둘은 한글 폭이 영문의 정확히 2배다(직접 셈). 셋 다 공식 WOFF2나 다이나믹 서브셋이 없다(나눔고딕코딩은 Google Fonts가 조각으로 준다). 한글이 없는 JetBrains Mono·IBM Plex Mono는 공식 WOFF2가 50~120KB로 가볍다.
7. **실측**: 한국어 긴 글 한 편에 받는 조각 합계는 Pretendard 가변 520KB, Noto Sans KR 가변 383KB, Noto Serif KR 가변 797KB였다(모든 굵기 포함).

## 2. 고딕 (본문·제목·UI)

### 2.1 비교표

| 글꼴 | 라이선스 | 굵기 | 가변 | 한글(직접 셈) | 라틴 | 공식 웹폰트 | 다이나믹 서브셋 | 마지막 릴리스 |
|---|---|---|---|---|---|---|---|---|
| **Pretendard** | OFL 1.1 (RFN: Pretendard, Source, Inter, M PLUS 1) | 9 (Thin~Black) | 있음 (wght 45~930) | 11,172 (서브셋판 2,780) | Inter 기반 | WOFF2, jsDelivr·cdnjs·UNPKG·npm | **있음** (가변 92조각) | v1.3.9, 2023-11-05 |
| **Noto Sans KR** (= 본고딕 Source Han Sans) | OFL 1.1 (RFN: Source) | 9 (Google Fonts), 본고딕 7 | 있음 (wght 100~900) | 11,172 + 한자 8,473 | 자체 포함 | Google Fonts, Fontsource npm, 본고딕 저장소 WOFF2 | **있음** (Google Fonts·Fontsource 124조각) | 본고딕 2.005R, 2025-06-18 |
| **Spoqa Han Sans Neo** | OFL 1.1 (RFN: Spoqa Han Sans 등) | 5 (Thin~Bold) | 없음 | 원본 11,172, 웹용 서브셋 2,574 | Noto Sans 바탕, 숫자는 Lato 바탕 | 서브셋 WOFF2, 공식 CSS(jsDelivr `@latest`) | 없음 | v3.3.0, 2021-06-07 |
| **SUIT** | OFL 1.1 (RFN: SUIT) | 9 (Thin~Heavy) | 있음 (wght 100~900) | OTF 11,172, **WOFF2는 2,668** | 자체(기본 라틴만) | WOFF2, jsDelivr·npm | 없음 | v2.0.5, 2024-07-24 |
| **Wanted Sans** | OFL 1.1 | 7 (Regular~ExtraBlack) | 있음 | 11,172 | 자체(라틴 확장 포함) | WOFF2, jsDelivr·npm | **있음** (가변 92조각) | v1.0.3, 2024-03-05 |
| **IBM Plex Sans KR** | OFL 1.1 (RFN: Plex) | 7 (Thin~Bold) | 없음 | 11,172 | IBM Plex Sans | Google Fonts, npm `@ibm/plex-sans-kr`(조각 WOFF2) | 있음 (Google Fonts 94조각) | npm 1.1.0, 2024-11-13 |
| **나눔고딕** | OFL 1.1 (RFN: Nanum 계열) | 4 (네이버) / 3 (Google Fonts) | 없음 | 11,172 | 자체(기본 라틴만) | Google Fonts | 있음 (Google Fonts 92조각) | — |
| **나눔스퀘어 네오** | OFL 1.1 (RFN: NanumSquareNeo) | 5 (Light~Heavy) | 있음 (TTF) | 11,172 | 자체 | 네이버 CSS(EOT/WOFF/TTF, **WOFF2 없음**) | 없음 | 배포 zip 2025-01-17 |
| **Gothic A1** | OFL 1.1 | 9 (Thin~Black) | 없음 | 11,172 | 자체 | Google Fonts | 있음 (99조각) | 2017년 이후 변경 없음 |
| Gmarket Sans | OFL 1.1 | 3 (Light/Medium/Bold) | 없음 | 11,172 (공식 페이지) | 자체 95자 | 없음 (TTF/OTF만) | 없음 | — |
| ~~Toss Product Sans~~ | 공개 배포 없음 | | | | | | | |

출처는 §2.2의 글꼴별 항목에 있다.

### 2.2 글꼴별 사실

#### Pretendard
- **라이선스**: SIL OFL 1.1. 저작권 줄에 Reserved Font Name 'Pretendard', 'Source'(Adobe), 'Inter', 'M PLUS 1'이 함께 적혀 있다. 본고딕·Inter·M PLUS 1p를 바탕으로 만든 파생 글꼴이기 때문이다. — https://github.com/orioncactus/pretendard/blob/main/LICENSE
- README: "글꼴 단독 판매를 제외한 모든 상업적 행위 및 수정, 재배포가 가능합니다." 한글 바탕은 본고딕, 라틴 바탕은 Inter, 가나 바탕은 M PLUS 1p. — https://github.com/orioncactus/pretendard/blob/main/packages/pretendard/README.md
- **굵기·가변**: 9가지 굵기 + 가변 글꼴. 가변 WOFF2의 wght 축은 45~930(직접 셈). 이탤릭은 없다.
- **글자 수**(직접 셈): 가변 WOFF2 한글 11,172자. `woff2-subset` 판은 한글 2,780자(저장소 `subset_glyphs.txt`도 2,780자). 한자는 없다(일본 한자는 Pretendard JP 쪽).
- **파일 크기**(jsDelivr 파일 목록, npm `pretendard@1.3.9`): 정적 WOFF2 한 굵기 695~800KB, 서브셋판 259~273KB, 가변 WOFF2 전체 2,057,688바이트(약 2.0MB). 가변 다이나믹 서브셋은 92조각, 조각당 8~44KB, 합계 약 2.96MB. — https://data.jsdelivr.com/v1/packages/npm/pretendard@1.3.9?structure=flat
- **웹 배포**: README가 jsDelivr(기본 추천)·cdnjs·UNPKG 주소와 npm 패키지 `pretendard`를 안내한다. 정적/가변 × 전체/서브셋/다이나믹 서브셋 CSS를 모두 준다. 다이나믹 서브셋은 "Google Fonts에서 제공하는 한글 글꼴과 동일한 방식"이라고 적혀 있다. — 같은 README
- **패밀리**: Pretendard JP, Pretendard Std(라틴 전용), Pretendard GOV(공공 서비스용)가 따로 있다. — 같은 README
- **사용량**:
  - jsDelivr `gh/orioncactus/pretendard`: 한 달 요청 33,549,446,465회, **jsDelivr 전체 패키지 중 1위**(`rank: 1`, `typeRank: 1`). 그 전 달도 1위. — https://data.jsdelivr.com/v1/stats/packages/gh/orioncactus/pretendard?period=month
  - jsDelivr `npm/pretendard`: 1,103,792,074회(49위). — https://data.jsdelivr.com/v1/stats/packages/npm/pretendard?period=month
  - npm `pretendard`: 한 달 3,044,701회 내려받기. — https://api.npmjs.org/downloads/point/last-month/pretendard
  - GitHub 별 3,685개. — https://github.com/orioncactus/pretendard
  - README "Pretendard를 사용하는 곳"에 로고가 걸린 곳: 포켓레슨, 커리어리, 포인팅, flex, Festa, 썬데이나마스떼, TECHIT 등. (이 중 flex와 커리어리는 §2.4에서 사이트 CSS로 확인했다. 나머지는 README 로고 목록만 봤다.)
- **유지 상태**: 마지막 릴리스 v1.3.9(2023-11-05). 저장소 마지막 push는 2026-07-23. — https://github.com/orioncactus/pretendard/releases

#### Noto Sans KR / 본고딕(Source Han Sans)
- 둘은 같은 디자인이다. Google Fonts의 Noto Sans KR OFL 파일 저작권 줄이 "Copyright 2014-2021 Adobe … with Reserved Font Name 'Source'"이고, 출처 저장소가 `notofonts/noto-cjk`다. — https://github.com/google/fonts/blob/main/ofl/notosanskr/OFL.txt , https://github.com/google/fonts/blob/main/ofl/notosanskr/METADATA.pb
- **라이선스**: SIL OFL 1.1, RFN 'Source'. — https://github.com/adobe-fonts/source-han-sans/blob/release/LICENSE.txt
- **굵기·가변**: 본고딕은 7굵기(ExtraLight~Heavy), 한국어 가변 OTF/TTF/WOFF2를 공식 배포한다. Google Fonts의 Noto Sans KR은 가변 wght 100~900(9굵기). — https://github.com/adobe-fonts/source-han-sans/blob/release/README.md , Google Fonts 메타데이터
- **글자 수**(직접 셈, Google Fonts `NotoSansKR[wght].ttf`): 한글 11,172자, 한자 8,473자. TTF 하나가 10.4MB다.
- **웹 배포**: Google Fonts CSS2 API가 Noto Sans KR 400 한 굵기를 `unicode-range`로 나눈 124개 `@font-face`로 준다(2026-12-05 직접 요청해 셈). 자체 호스팅용으로는 Fontsource `@fontsource-variable/noto-sans-kr` 5.3.1이 같은 124조각(가변, 합계 약 3.5MB)을 npm으로 준다. 라이선스 필드는 OFL-1.1. — https://fonts.googleapis.com/css2?family=Noto+Sans+KR:wght@400 , https://data.jsdelivr.com/v1/packages/npm/@fontsource-variable/noto-sans-kr@5.3.1?structure=flat
- **사용량**:
  - Google Fonts 인기 순위 **27위**(1,961개 중). 한국어 지원 패밀리 중 1위. — https://fonts.google.com/metadata/fonts 의 `popularity`
  - npm: `@fontsource/noto-sans-kr` 799,679회, `@fontsource-variable/noto-sans-kr` 779,460회(한 달). 단 §2.3의 주의를 보라.
  - GitHub 별: `adobe-fonts/source-han-sans` 17,547개, `notofonts/noto-cjk` 4,194개.
- **유지 상태**: 본고딕 2.005R(2025-06-18). Google Fonts 메타데이터 `lastModified` 2026-10-01. — https://github.com/adobe-fonts/source-han-sans/releases

#### Spoqa Han Sans Neo (스포카 한 산스 네오)
- **라이선스**: SIL OFL 1.1, RFN "Spoqa Han Sans", "Spoqa Han Sans JP", "Spoqa Han Sans Neo". — https://github.com/spoqa/spoqa-han-sans/blob/master/LICENSE
- **굵기**: Thin, Light, Regular, Medium, Bold 5가지. 가변 없음. — https://spoqa.github.io/spoqa-han-sans/
- **바탕**: 공식 소개에 "오픈소스 글꼴 노토 산스를 커스텀", 숫자는 "라토 서체"를 다듬었다고 적혀 있다. — 같은 페이지
- **글자 수**: 공식 소개에 서브셋은 "KS 완성형에 추가 글자 224자를 더해 총 2,574자". 직접 세어도 웹용 서브셋 WOFF2는 한글 2,574자, 원본 OTF는 한글 11,172자 + 한자 21,311자(12.6MB)였다.
- **웹 배포**: 공식 CSS `//spoqa.github.io/spoqa-han-sans/css/SpoqaHanSansNeo.css`가 jsDelivr의 `@latest` 서브셋 파일(WOFF2 한 굵기 161~184KB)을 가리킨다. `unicode-range` 조각은 없다. 공식 페이지는 "가능하면 직접 서브해서 사용하길 추천"한다. — https://spoqa.github.io/spoqa-han-sans/ , https://github.com/spoqa/spoqa-han-sans/tree/master/Subset/SpoqaHanSansNeo
- **사용량**: jsDelivr `gh/spoqa/spoqa-han-sans` 한 달 277,109,232회(151위). npm `spoqa-han-sans` 18,201회. GitHub 별 411개. 공식 페이지 "사용 예시"에 Toss, Tada, Mango Plate, Honest Fund, Coinone 등이 걸려 있다(공식 페이지 목록만 확인).
- **유지 상태**: 마지막 릴리스 v3.3.0(2021-06-07), 마지막 push 2022-06-15. 4년 넘게 새 릴리스가 없다.

#### SUIT (수트)
- **라이선스**: SIL OFL 1.1, RFN "SUIT". README: "한글 글리프는 본고딕을 기초로 합니다." — https://github.com/sun-typeface/SUIT/blob/main/LICENSE , https://github.com/sun-typeface/SUIT
- **굵기·가변**: 9굵기 정적 + 가변 WOFF2(wght 100~900, 직접 셈).
- **글자 수**(직접 셈): 정적 OTF는 한글 11,172자(352KB)인데, **공식 WOFF2(정적·가변 모두)는 한글 2,668자**다. 웹폰트로 쓰면 나머지 글자는 대체 글꼴로 보인다. 라틴은 기본 라틴과 일부 라틴-1만 있다(109자).
- **웹 배포**: jsDelivr `gh/sun-typeface/SUIT@2/...SUIT.css`, `SUIT-Variable.css`. npm `@sun-typeface/suit`. 가변 WOFF2 625KB, 정적 한 굵기 157~172KB. 다이나믹 서브셋은 없다. — README, https://data.jsdelivr.com/v1/packages/gh/sun-typeface/SUIT@v2.0.5?structure=flat
- **사용량**: jsDelivr `gh/sun-typeface/SUIT` 233,523,112회(170위), 예전 경로 `gh/sunn-us/SUIT` 202,360,696회. npm `@sun-typeface/suit` 50,542회. GitHub 별 320개.
- **유지 상태**: v2.0.5(2024-07-24).

#### Wanted Sans (원티드 산스)
- **라이선스**: SIL OFL 1.1. 저작권 줄에 RFN이 없다. README: "글꼴 단독 판매 및 글꼴 라이선스 변경을 제외한 모든 상업적 행위 및 수정, 재배포가 가능합니다." 한글 바탕은 본고딕, 설계·제작에 Pretendard 제작자(길형진)가 참여했다. — https://github.com/wanteddev/wanted-sans/blob/main/OFL.txt , https://github.com/wanteddev/wanted-sans
- **굵기·가변**: 7굵기(Regular, Medium, SemiBold, Bold, ExtraBold, Black, ExtraBlack) + 가변. Light 이하 가는 굵기는 없다. — jsDelivr 파일 목록
- **글자 수**(직접 셈): 한글 11,172자, 라틴 334자(라틴 확장 포함).
- **웹 배포**: 공식 웹폰트 문서가 jsDelivr로 가변/정적 × 전체/동적 서브셋(split)을 준다. 가변 전체 WOFF2 1.29MB, 가변 split 92조각. npm `wanted-sans`. — https://github.com/wanteddev/wanted-sans/blob/main/packages/wanted-sans/documentation/webfonts/README.md
- **사용량**: jsDelivr `gh/wanteddev/wanted-sans` 274,637,416회(153위). npm 58,774회. GitHub 별 373개.
- **유지 상태**: v1.0.3(2024-03-05).

#### IBM Plex Sans KR
- **라이선스**: SIL OFL 1.1, RFN "Plex". — https://github.com/IBM/plex/blob/master/LICENSE.txt
- **굵기**: Thin, ExtraLight, Light, Regular, Medium, SemiBold, Bold 7가지. 가변·이탤릭 없음. — https://github.com/google/fonts/tree/main/ofl/ibmplexsanskr
- **글자 수**(직접 셈, Google Fonts TTF): 한글 11,172자, 라틴은 기본 라틴 위주(116자). 라틴 디자인은 IBM Plex Sans다.
- **웹 배포**: Google Fonts(94조각). npm `@ibm/plex-sans-kr`는 "performant subsets of glyphs"로 나눈 WOFF2와 CSS/SCSS를 준다. **이 npm 패키지는 `postinstall`에서 IBM 텔레메트리(`ibmtelemetry`)를 실행한다.** — https://github.com/IBM/plex/blob/master/packages/plex-sans-kr/README.md , https://github.com/IBM/plex/blob/master/packages/plex-sans-kr/package.json
- **사용량**: Google Fonts 인기 460위. npm `@ibm/plex-sans-kr` 8,717회. IBM/plex 저장소 별 11,820개(패밀리 전체).
- **유지 상태**: `@ibm/plex-sans-kr@1.1.0`(2024-11-13). IBM/plex 저장소는 2026-12-03까지 활발.

#### 나눔고딕 / 나눔스퀘어 네오 (네이버)
- **라이선스**: 네이버 "나눔글꼴 라이선스안내"가 SIL OFL 1.1 전문을 싣고, RFN 목록에 Nanum, NanumGothic, NanumMyeongjo, NanumBarunGothic, MaruBuri, NanumSquareNeo 등을 적는다. "글꼴 자체를 유료로 판매하는 것을 제외한 상업적인 사용이 가능", "라이선스 전문을 포함하기 어려울 경우, 나눔글꼴의 출처 표기를 권장". 같은 안내에 "네이버 글꼴을 사용한 인쇄물, 광고물(온라인 포함)의 이미지는 나눔 글꼴 프로모션을 위해 활용될 수 있습니다"라는 문장도 있다. — https://help.naver.com/service/30016/contents/18088?osType=PC&lang=ko , https://hangeul.naver.com/font
- **나눔고딕**: 네이버 표기 한글 11,172자·한자 4,888자, Light/Regular/Bold/ExtraBold. Google Fonts판은 Regular/Bold/ExtraBold 3굵기(직접 셈: 한글 11,172자, 라틴 149자). Google Fonts 인기 116위. — https://hangeul.naver.com/fonts/search?f=nanum , Google Fonts 메타데이터
- **나눔스퀘어 네오**: 네이버 표기 "한글 11,172자, 라틴 96자, KS약물 967자", Light/Regular/Bold/ExtraBold/Heavy, 배포 zip에 가변 TTF가 있다(zip 안 파일 날짜 2025-01-17). 공식 웹폰트 CSS(`hangeul.pstatic.net/hangeul_static/css/nanum-square-neo.css`)는 EOT/WOFF/TTF만 주고 WOFF2가 없으며, 굵기마다 font-family 이름이 다르다(`NanumSquareNeoBold` 등). Regular WOFF 743KB. — 같은 페이지, https://hangeul.pstatic.net/hangeul_static/css/nanum-square-neo.css
- **사용량**(네이버 글꼴 페이지의 `data-download` 값, 2026-12-05): 나눔고딕 2,876,522회, 나눔스퀘어 2,872,575회, 나눔바른고딕 2,454,135회, 나눔스퀘어 네오 284,116회. 이 값이 언제부터 센 누적인지는 페이지에 없다.

#### Gothic A1
- **라이선스**: SIL OFL 1.1, 저작권 HanYang I&C. — https://github.com/google/fonts/blob/main/ofl/gothica1/OFL.txt
- 9굵기(Thin~Black), 가변 없음. 직접 셈: 한글 11,172자, 라틴 513자.
- Google Fonts 인기 255위. Google Fonts 조사 보고서에 "The TTF files have not been modified since the original onboarding commit"(2018). 원 저장소 마지막 push 2017-12-07. — https://github.com/google/fonts/blob/main/ofl/gothica1/upstream_info.md

#### Gmarket Sans
- 공식 페이지: "'SIL Open Font License'에 따라 개인 또는 기업이 영리적, 비영리적 목적으로 자유롭게 사용", "한글 11172자, 영문 95자, 특수문자 986자", Bold·Medium·Light 3굵기. "네모 틀에 꽉 채운 기하학적인 글자 형태". TTF/OTF zip만 있고 웹폰트 배포는 없다. — https://corp.gmarket.com/fonts/
- 굵기가 3개뿐이고 제목용 모양이라 본문 후보에서는 뺐다(판단).

#### Toss Product Sans (제외)
- 토스 공식 글이 "토스 전용 서체, 토스 프로덕트 산스"라고 부른다(2021-10-08). 공개 배포·라이선스 문서는 찾지 못했다. 토스가 무료 배포 라이선스를 낸 것은 이모지 글꼴 토스페이스(`toss/tossface`)다. — https://toss.im/tossfeed/article/beginning-of-tps , https://toss.im/tossface/copyright
- 그래서 "무료" 후보에서 뺐다.

### 2.3 사용량 숫자를 읽을 때 주의할 점

- **jsDelivr 요청 수는 "조각 수 × 페이지 뷰"다.** 다이나믹 서브셋은 한 페이지에서 조각 여러 개를 받으므로 통째 파일보다 요청 수가 크게 나온다. Pretendard의 1위는 많이 쓰인다는 강한 증거지만, 다른 글꼴과 배수로 비교하면 안 된다.
- **npm의 `@fontsource` 한국어 패키지는 약 40만 회가 바닥값처럼 보인다.** 본문에 쓸 일이 드문 제목용 글꼴(Black Han Sans 456,622, Jua 452,473, Do Hyeon 404,128)이 본문용 글꼴(Nanum Myeongjo 440,309, Gowun Batang 438,071, Gothic A1 417,637, Hahmlet 384,829)과 비슷한 수를 보였다(모두 한 달). 같은 기간 라틴 글꼴 ABeeZee는 10,744회였다. 한국어 패키지를 한꺼번에 의존하는 무언가가 있다고 추정하지만 확인하지 못했다. 단 Song Myung은 21,076회로 이 무리에서 벗어난다. 그래서 `@fontsource` 숫자로 한국어 글꼴 순위를 매기지 않았다.
- **Google Fonts 순위**는 Google Fonts로 서빙하는 사이트만 센다. Pretendard처럼 Google Fonts에 없는 글꼴은 이 순위에 없다.
- **네이버 `data-download`**는 네이버 사이트에서 zip을 받은 누적 횟수로 보인다. 웹폰트 사용량이 아니다.

### 2.4 실제 사이트 CSS에서 확인한 것 (2026-12-05)

각 사이트 첫 페이지 HTML과 거기 걸린 스타일시트를 curl로 받아 `font-family`를 찾았다. 사이트가 이 글꼴을 "쓴다"는 근거는 이것뿐이다.

| 사이트 | 확인한 것 |
|---|---|
| flex.team | `static.flex.team/fonts/pretendard-variable/pretendardvariable-dynamic-subset@1.3.9.css`를 걸고 `pretendardvariable.subset.N.woff2`를 쓴다. Pretendard를 자체 호스팅한다. |
| careerly.co.kr | `font-family:Pretendard Variable,Pretendard,-apple-system,…` |
| toss.tech | `font-family:Toss Product Sans,Tossface,-apple-system,…,Noto Sans KR,…`. 자기 전용 글꼴을 쓴다. |
| d2.naver.com | `font-family:Avenir,'Lato',"나눔바른고딕",NanumBarunGothic,…,"나눔고딕",NanumGothic,…` |
| velog.io | `-apple-system,…,Apple SD Gothic Neo,Malgun Gothic,맑은 고딕,나눔고딕,Nanum Gothic,Noto Sans KR,…`. 시스템 글꼴 우선. |

techblog.woowahan.com과 tech.kakao.com은 받은 HTML/CSS에서 본문 글꼴을 찾지 못했다(스크립트로 붙는 것으로 보임).

## 3. 명조 (긴 본문)

### 3.1 비교표

| 글꼴 | 라이선스 | 굵기 | 가변 | 한글(직접 셈) | 라틴 | 공식 웹폰트 | 다이나믹 서브셋 | 마지막 릴리스 |
|---|---|---|---|---|---|---|---|---|
| **Noto Serif KR** (= 본명조 Source Han Serif) | OFL 1.1 | 7 (본명조), Google Fonts는 wght 200~900 | 있음 | 11,172 + 한자 8,470 | 자체 | Google Fonts, Fontsource npm, 본명조 저장소 | **있음** (124조각) | 본명조 2.003R, 2024-07-30 |
| **마루 부리** (MaruBuri) | OFL 1.1 (RFN: MaruBuri) | 5 (ExtraLight~Bold) | 없음 | 11,172 | 자체(라틴 확장 포함, 304자) | 네이버 CSS + WOFF2 (굵기당 414~466KB) | 없음 | 배포 zip 안 OTF 2023-06 |
| **나눔명조** | OFL 1.1 (RFN: Nanum 계열) | 3 (Regular/Bold/ExtraBold) | 없음 | 11,172 | 자체(기본 라틴만) | Google Fonts | 있음 (92조각) | — |
| **고운바탕** (Gowun Batang) | OFL 1.1 | 2 (Regular/Bold) | 없음 | 11,172 | 자체(Google Latin Plus) | Google Fonts | 있음 (95조각) | 저장소 마지막 push 2021-06 |
| 함렛 (Hahmlet) | OFL 1.1 | wght 100~900 | 있음 | **2,788** | 자체 | Google Fonts | 있음 | — |
| 리디바탕 | 미확인 (공식 페이지 403) | | | | | | | |
| ~~KoPub 바탕~~ | 자체 약관: 웹 임베딩은 별도 승인, 수정 금지 | | | | | | | |

어느 명조도 이탤릭이 없다.

### 3.2 글꼴별 사실

#### Noto Serif KR / 본명조(Source Han Serif)
- **라이선스**: SIL OFL 1.1. Google Fonts판 OFL 파일 저작권 줄은 "Copyright 2012 Google Inc."이고, 본명조 저장소는 Adobe RFN 'Source'다. — https://github.com/google/fonts/blob/main/ofl/notoserifkr/OFL.txt , https://github.com/adobe-fonts/source-han-serif/blob/release/LICENSE.txt
- **굵기·가변**: 본명조는 7굵기, 한국어 가변판과 한국 지역 서브셋(`13_SourceHanSerifKR.zip`, 39.8MB)을 배포한다. Google Fonts판은 가변 wght 200~900(직접 셈). — https://github.com/adobe-fonts/source-han-serif/blob/release/README.md
- **글자 수**(직접 셈, Google Fonts `NotoSerifKR[wght].ttf`, 23.8MB): 한글 11,172자, 한자 8,470자.
- **웹 배포**: Google Fonts가 124조각으로 준다. 자체 호스팅용 Fontsource `@fontsource-variable/noto-serif-kr` 5.3.1은 가변 124조각, 합계 6,258,008바이트. — https://data.jsdelivr.com/v1/packages/npm/@fontsource-variable/noto-serif-kr@5.3.1?structure=flat
- **사용량**: Google Fonts 인기 201위(한국어 명조 중 나눔명조 200위와 사실상 공동 1위). jsDelivr `npm/@fontsource-variable/noto-serif-kr` 4,479,765회(2,627위). GitHub `adobe-fonts/source-han-serif` 별 9,875개.
- **유지 상태**: 본명조 2.003R(2024-07-30). Google Fonts `lastModified` 2026-10-01.

#### 마루 부리 (MaruBuri, 네이버)
- **라이선스**: 네이버 나눔글꼴 라이선스(SIL OFL 1.1)를 그대로 따른다. 라이선스 안내에 "네이버 마루 부리 글꼴도 나눔 글꼴과 같은 오픈라이센스 폰트로 동일한 저작권 규정을 적용"이라고 적혀 있고, RFN 목록에 MaruBuri가 있다. 배포 zip 안에는 라이선스 파일이 없다(직접 확인). — https://help.naver.com/service/30016/contents/18088?osType=PC&lang=ko
- **목적**: 네이버 소개 "민부리(고딕) 위주의 환경에서 글꼴 선택의 폭을 넓히고", "디지털 화면에 최적화된 화면용 본문 글꼴로 2018년부터 4년간 6만여 명의 사용자들과 함께 제작". — https://hangeul.naver.com/font
- **굵기**: ExtraLight, Light, Regular, SemiBold, Bold. 가변 없음. — https://hangeul.naver.com/fonts/search?f=maru
- **글자 수**(직접 셈): 웹 WOFF2와 배포 OTF 모두 한글 11,172자, 라틴 304자(라틴 확장 포함).
- **웹 배포**: 네이버 CSS `https://hangeul.pstatic.net/hangeul_static/css/maru-buri.css`가 EOT/WOFF2/WOFF/TTF를 준다. 굵기마다 font-family 이름이 다르다(`MaruBuri`, `MaruBuriBold` 등). `unicode-range` 조각은 없다. WOFF2 크기: ExtraLight 413,948 / Light 434,944 / Regular 433,776 / SemiBold 466,108 / Bold 451,596바이트(HEAD 요청으로 확인). 11,172자 전체가 들어 있는데도 한 굵기 0.4~0.47MB다.
- **버전 차이**: 네이버 웹폰트 WOFF2 이름표는 "Version 1.000", 내려받기 zip(`hangeul.pstatic.net/0/hangeul/2022/zip_v2/maruburi.zip`, 45MB) 안 OTF는 "Version 2.000"이다(직접 확인). 무엇이 바뀌었는지는 찾지 못했다. 배포 OTF를 글꼴 데이터를 바꾸지 않고 WOFF2로 압축하면 Regular가 424,664바이트였다(fontTools로 직접 변환).
- **사용량**: 네이버 글꼴 페이지 `data-download` 2,252,489회. 같은 페이지에서 나눔명조는 980,935회. 공식 npm/CDN 패키지는 없다(npm `@kfonts/maruburi` 5,323회는 제3자 패키지).

#### 나눔명조
- **라이선스**: OFL 1.1, RFN Nanum 계열. — https://github.com/google/fonts/blob/main/ofl/nanummyeongjo/OFL.txt
- 네이버 표기 "한글 11,172자, 영문 94자, KS약물 986자", Regular/Bold/ExtraBold. 직접 셈(Google Fonts TTF): 한글 11,172자, 라틴 150자.
- Google Fonts 인기 200위, 92조각. 네이버 내려받기 980,935회.
- Google Fonts 출처 저장소가 옛 `googlefontdirectory-hg`이고, 2010년 NHN 저작권 표기를 그대로 쓴다. 디자인 갱신 기록은 찾지 못했다. — https://github.com/google/fonts/blob/main/ofl/nanummyeongjo/METADATA.pb

#### 고운바탕 (Gowun Batang)
- **라이선스**: OFL 1.1, RFN 없음. — https://github.com/yangheeryu/Gowun-Batang
- README: "neat, pencil-written handwriting letterforms"에서 영감을 받은 본문 명조, Regular(2010)와 Bold(2016) 2굵기, 2020년에 8,822자를 더해 현대 한글 11,172자 완성, 라틴은 2020년 2.0에서 다시 그림.
- Google Fonts 인기 530위. TTF 한 굵기 8.4MB로 크다(Google Fonts는 95조각으로 나눠 준다).
- 저장소 마지막 push 2021-06-10.

#### 함렛 (Hahmlet)
- OFL 1.1, Google Fonts에 가변 wght 100~900으로 있다. 그런데 **Google Fonts 파일의 한글은 2,788자**다(직접 셈). 11,172자 중 빠진 글자는 대체 글꼴로 보인다. Google Fonts 인기 706위.

#### 리디바탕 (확인 못 함)
- 공식 페이지 `ridicorp.com/ridibatang/`이 curl과 WebFetch 모두에 403을 돌려줬다. 공식 GitHub 저장소도 찾지 못했다.
- 2차 출처(산돌구름 무료 글꼴 페이지 검색 요약)는 "SIL Open Font License 1.1"이라고 한다. **미확인**으로 둔다. — https://www.sandollcloud.com/free-font/857/RIDIBatang

#### KoPub 바탕 (제외)
- 한국출판인회의 공식 페이지: "서체를 서버에 탑재한 후 웹서비스 및 프로그램 내 서비스 등 임베이딩하여 사용할 경우 별도의 승인이 필요합니다", "사전승인 없이 폰트를 수정, 변형하는 것은 불가". 무료지만 웹 임베딩과 서브셋에 승인이 필요하므로 Ferry 후보에서 뺐다. — https://www.kopus.org/biz-electronic-font2/

## 4. 고정폭 (코드)

### 4.1 비교표

| 글꼴 | 라이선스 | 한글 | 한글 폭 = 영문 2배 | 굵기·이탤릭 | 공식 웹폰트 | 마지막 릴리스 | 사용량 |
|---|---|---|---|---|---|---|---|
| **D2Coding** | OFL 1.1 (RFN: D2Coding, D2Coding-Bold) | 11,172 + 한자 4,888 | **예** (500/1000, 직접 셈) | Regular/Bold, 리거처 판 따로, 이탤릭 없음 | **없음** (TTF 4.1MB) | 1.4.0, 2026-10-03 | GitHub 별 2,303, 릴리스 내려받기 합계 742,551 |
| **나눔고딕코딩** | OFL 1.1 (RFN: Nanum 계열) | 11,172 | **예** (500/1000, 직접 셈) | Regular/Bold, 이탤릭 없음 | Google Fonts (93조각) | 2.5, 2016-10-24 | Google Fonts 241위, 네이버 96,369회 |
| **Sarasa Mono K / Term K / Fixed K** | OFL 1.1 (Adobe 부분 RFN: Source) | 본고딕 K | (직접 확인 못 함) | 5굵기 × 이탤릭 | **없음** (TTF/TTC 압축본 수십~수백 MB) | 1.0.44, 2026-11-26 | GitHub 별 13,105 |
| **JetBrains Mono** | OFL 1.1 (RFN 없음) | 없음 | — | 8굵기 × 이탤릭, 가변 wght 100~800 | **있음** (WOFF2, 가변 114KB) | v2.304, 2023-01-14 | Google Fonts 41위, GitHub 별 13,242 |
| **IBM Plex Mono** | OFL 1.1 (RFN: Plex) | 없음 | — | 7굵기 + Text × 이탤릭 | **있음** (WOFF2 49~55KB) | `@ibm/plex-mono` 2.5.0, 2026-06-11 | Google Fonts 68위 |

### 4.2 글꼴별 사실

#### D2Coding (네이버)
- **라이선스**: SIL OFL 1.1, RFN "D2Coding", "D2Coding-Bold". README: "redistribution is allowed as long as the license is included. That covers bundling the font with other software". — https://github.com/naver/d2-coding-font/blob/master/LICENSE.md , https://github.com/naver/d2-coding-font
- **바탕**: README "D2 Coding is based on Nanum Barun Gothic". 비슷한 글자(1/l/I, 0/O 등) 구분, 8~18pt 힌팅 조정.
- **글자 수**: README "1.4.0 maps 19,936 codepoints over 26,190 glyphs: all 11,172 Hangul syllables … 4,620 CJK Unified Ideographs plus 268 compatibility ideographs". 직접 세어도 한글 11,172, 한자 4,888.
- **폭**: README "A Hangul syllable is exactly twice the advance width of a Latin character". 직접 셈: 라틴 500, 한글 1000(UPM 1000).
- **기능**: 리거처 판(`D2Codingligature`)이 따로 있고, `cv01`/`ss01`로 점 있는 0을 켤 수 있다.
- **웹 배포**: 저장소 `fonts/ttf`에 TTF 4개(Regular 4,119,812바이트 등)만 있다. WOFF2·CSS·CDN·npm 공식 배포는 없다(npm `d2coding`은 제3자 `wan2land` 패키지, 1.3.2). 글꼴 데이터를 바꾸지 않고 WOFF2로 압축하면 Regular 1,484,988바이트였다(직접 변환).
- **유지 상태**: 2026년에 GitHub로 옮겨 1.3.x~1.4.0을 연달아 냈고 CHANGELOG에 "Unreleased" 항목이 있다. 조사한 고정폭 중 가장 활발하다. — https://github.com/naver/d2-coding-font/blob/master/CHANGELOG.md

#### 나눔고딕코딩
- **라이선스**: OFL 1.1, RFN Nanum 계열. README "누구나 사용할 수 있고 또 OFL 라이센스 하에서 누구나 재배포하실 수 있습니다". — https://github.com/naver/nanumfont
- README: "한글, 영문, 일문 문자의 디자인이 되어 있으며 한자는 포함되어 있지 않습니다."
- 직접 셈(Google Fonts TTF): 한글 11,172, 라틴 148자, 라틴 500 / 한글 1000.
- Google Fonts가 93조각으로 주고, Fontsource `@fontsource/nanum-gothic-coding`도 있다. 원본 WOFF2 변환 크기는 Regular 669,668바이트(직접 변환).
- 마지막 릴리스 2.5(2016-10-24). 그 뒤 갱신이 없다. — https://github.com/naver/nanumfont/releases

#### Sarasa Gothic (사라사 고딕)
- **라이선스**: SIL OFL 1.1. 저작권 줄에 Inter, Adobe('Source' RFN), Google 부분이 함께 있다. — https://github.com/be5invis/Sarasa-Gothic/blob/main/LICENSE
- README: "a CJK composite font based on Inter, Iosevka and Source Han Sans". `Mono`/`Term`/`Fixed`는 라틴이 Iosevka인 고정폭 계열이고, `K`가 한국 자형이다. 굵기는 ExtraLight~Bold 5개 × 이탤릭. — https://github.com/be5invis/Sarasa-Gothic , https://github.com/be5invis/Sarasa-Gothic/blob/main/config.json
- 웹폰트 배포는 없다. 릴리스 자산은 TTF/TTC 압축본뿐이고, 한국 고정폭만 담은 `SarasaFixedK-TTF-1.0.44.7z`도 65MB다.
- 거의 매달 릴리스한다(1.0.42 9월, 1.0.43 10월, 1.0.44 11월).

#### JetBrains Mono
- **라이선스**: OFL 1.1, 저작권 줄에 RFN 없음. README "can be used free of charge, for both commercial and non-commercial purposes. You do not need to give credit". — https://github.com/JetBrains/JetBrainsMono/blob/master/OFL.txt
- README "8 font styles available in JetBrains Mono, from Thin to ExtraBold, each coming with its own italic version". 리거처 없는 `JetBrains Mono NL`도 있다.
- 저장소 `fonts/webfonts`에 공식 WOFF2가 있다: 정적 Regular 92,380바이트, 가변 `JetBrainsMono[wght].woff2` 113,672바이트, 가변 이탤릭 123,160바이트. 직접 셈: 한글 0자, 가변 wght 100~800.
- Google Fonts 인기 41위. GitHub 별 13,242개. 마지막 릴리스 v2.304(2023-01-14).

#### IBM Plex Mono
- **라이선스**: OFL 1.1, RFN "Plex". — https://github.com/IBM/plex/blob/master/LICENSE.txt
- 공식 패키지 `fonts/complete/woff2`에 16개 WOFF2(Thin~Bold + Text, 각 이탤릭), 하나 49~55KB. 가변판 `@ibm/plex-mono-variable` 1.0.0(2026-07-30)도 있다.
- **`@ibm/plex-mono` npm 패키지도 `postinstall`에서 IBM 텔레메트리를 실행한다.** — https://github.com/IBM/plex/blob/master/packages/plex-mono/package.json
- Google Fonts 인기 68위.

#### 그 밖에
- **본모노(Source Han Mono)**: Adobe, GitHub 별 1,368개, 마지막 릴리스 1.002(2019-06-03). 2019년 이후 멈춰 있다. — https://github.com/adobe-fonts/source-han-mono
- **Monoplex KR**: IBM Plex Mono와 IBM Plex Sans KR을 합친 프로그래밍 글꼴(README). GitHub 별 204개, 2026-11 릴리스. 저장소 라이선스 파일은 GitHub가 인식하지 못했고(NOASSERTION) 웹폰트 배포는 없다. — https://github.com/y-kim/monoplex

## 5. 실측: 글 한 편에 받는 양

방법: 각 글꼴의 공식 다이나믹 서브셋 CSS에서 `@font-face`마다 `unicode-range`를 읽고, 이 저장소의 한국어 문서 3개에 나오는 글자가 걸리는 조각만 골라 크기(jsDelivr 파일 목록)를 더했다. 가변 글꼴이라 숫자는 모든 굵기를 포함한다. 브라우저 캐시는 고려하지 않았다. 스크립트는 남기지 않았다.

| 글꼴 (조각 수, 전체 합계) | blog-category-handling.md (한글 443자) | GLOSSARY.md (한글 241자) | user-stories.md (한글 370자) |
|---|---|---|---|
| Pretendard Variable (92조각, 2.96MB) | 19조각 520KB | 14조각 366KB | 15조각 387KB |
| Wanted Sans Variable (92조각, 2.28MB) | 19조각 466KB | 15조각 371KB | 16조각 388KB |
| Noto Sans KR Variable, Fontsource (124조각, 3.51MB) | 20조각 383KB | 15조각 279KB | 16조각 294KB |
| Noto Serif KR Variable, Fontsource (124조각, 6.26MB) | 20조각 797KB | 15조각 599KB | 16조각 635KB |

비교용 통째 파일:
- Pretendard 가변 WOFF2 전체 2.06MB, 정적 서브셋(2,780자) 한 굵기 약 267KB.
- 마루 부리 WOFF2 Regular + Bold = 네이버 웹폰트 885KB, 배포 OTF 무변환 압축 886KB(11,172자 전부, 이후 모든 글에서 캐시).
- D2Coding WOFF2(무변환 압축) 한 굵기 1.48MB.
- JetBrains Mono 가변 WOFF2 114KB(+ 이탤릭 123KB).

모든 다이나믹 서브셋은 조각들을 합치면 한글 11,172자를 다 덮는다(직접 셈). `unicode-range`는 CSS 기능이라 JavaScript 없이 동작한다.

## 6. 판단/추천

여기부터는 판단이다. 근거로 쓴 사실은 §1~§5에 출처와 함께 있다.

### 6.1 Ferry 조건에서 따져 본 것

- **JavaScript 없는 페이지**: 글꼴 선택에는 제약이 없다. `@font-face`와 `unicode-range`는 CSS만으로 동작한다. JavaScript로 글꼴을 붙이는 서비스(예: 키트 스크립트)만 피하면 된다.
- **자체 호스팅**: 독자 브라우저가 jsDelivr나 Google Fonts에 요청하지 않게 된다. 다이나믹 서브셋 CSS가 상대 경로(`./woff2-dynamic-subset/…`, `./files/…`)를 쓰므로 폴더를 통째로 복사하면 된다.
- **공개 저장소(MIT)**: OFL 글꼴은 MIT 저장소에 넣어도 된다. OFL FAQ 1.3 "Only the portions based on the Font Software are required to be released under the OFL." 다만 글꼴 파일은 MIT가 아니라 OFL로 남는다. 그래서 글꼴 폴더마다 원본 OFL.txt(저작권 줄 포함)를 두고, README나 LICENSE에 "글꼴 파일은 각자의 OFL"이라고 적는 것이 맞다. — https://openfontlicense.org/ofl-faq/
- **서브셋과 RFN**: OFL FAQ 2.6 "Removing any parts of the font when delivering a webfont … is considered modification. This is permitted by the OFL but would not normally allow the use of RFNs." 그러니 **Ferry가 직접 서브셋을 만들면** RFN이 있는 글꼴(Pretendard, MaruBuri, D2Coding, Nanum, Plex 등)은 이름을 바꿔야 한다. **원작자가 배포한 서브셋 파일을 그대로 쓰거나, 원본을 데이터 변경 없이 WOFF2로만 압축하면**(FAQ 2.2.1) 이름을 그대로 쓸 수 있다. 결론: 공식 배포 파일을 그대로 복사해 쓰는 쪽이 가장 간단하다.
- **한국어 + 영어 + 코드**: 본문 글꼴의 라틴 품질이 중요하다. Pretendard의 라틴은 Inter 바탕이다(Inter 자체가 Google Fonts 인기 5위). 코드는 대부분 라틴이라 라틴 고정폭의 품질이 먼저고, 한글은 주석·문자열에서만 나온다.

### 6.2 추천 조합

| 역할 | 추천 | 대안 | 저장소에 넣을 것 |
|---|---|---|---|
| 고딕 (본문·제목·UI) | **Pretendard 가변 다이나믹 서브셋** | Noto Sans KR (Fontsource 가변) | `pretendard@1.3.9`의 `dist/web/variable/pretendardvariable-dynamic-subset.css`와 `woff2-dynamic-subset/` 92조각(약 3MB) + `dist/LICENSE.txt` |
| 명조 (긴 본문, 선택) | **마루 부리** Regular·Bold | Noto Serif KR (Fontsource 가변 124조각) | 배포 OTF(2.000)를 무변환 WOFF2로 압축한 2개(약 886KB) + 네이버 OFL 전문 |
| 고정폭 (코드) | **JetBrains Mono** + 한글은 대체 스택 | 한글 정렬이 중요하면 D2Coding 전체 | 공식 가변 WOFF2 2개(약 237KB) + OFL.txt |

합계 약 4.1MB를 저장소에 더한다.

**고딕: Pretendard.**
- 사용 근거가 가장 강하다: jsDelivr 1위, npm 월 304만, 실제 사이트(flex.team, careerly.co.kr) CSS에서 확인.
- 원작자가 가변 다이나믹 서브셋을 직접 배포한다. 그대로 복사하면 RFN 문제도, 빌드 도구도 없다.
- 굵기를 45~920 사이에서 자유롭게 쓸 수 있어 제목·UI·본문을 한 글꼴로 맞춘다.
- 시안이 이미 쓰고 있어 CDN 주소를 자체 경로로 바꾸는 것만 남는다.
- 걱정거리: 마지막 릴리스가 2023-11로 3년 동안 새 버전이 없다. 지금 문제는 없지만, 멈춘다면 Noto Sans KR(Fontsource)로 옮기기 쉽다. 둘 다 본고딕 바탕이라 한글 모양이 가깝다.

**명조: 마루 부리.**
- 화면 본문용으로 만든 명조다(네이버 소개). 조사한 무료 명조 중 목적이 Ferry의 "긴 글 본문"과 가장 맞는다.
- 11,172자 전체가 굵기당 0.42~0.47MB라, Regular·Bold 두 파일(약 0.89MB)을 한 번 받으면 모든 글에서 캐시된다. Noto Serif KR은 글마다 새 조각을 받고, 긴 글 한 편에 600~800KB가 든다.
- 네이버 기준 내려받기 225만 회로 많이 쓰인다.
- 걱정거리: 공식 다이나믹 서브셋이 없고, 네이버 웹폰트(1.000)와 배포 OTF(2.000)의 버전이 다르다. 배포 OTF를 데이터 변경 없이 WOFF2로만 압축해 쓰는 것이 최신판을 쓰는 길이다(직접 변환: Regular 424,664, Bold 461,028바이트). OFL FAQ 2.2.1에 따라 이렇게 만든 WOFF2는 이름을 그대로 써도 된다. 변환은 저장소에 넣기 전에 한 번만 하면 된다.
- 모양 취향은 사실로 정할 수 없다. 시안의 명조 선택지에 마루 부리와 Noto Serif KR을 나란히 두고 화면으로 비교한 뒤 고르기를 권한다.

**고정폭: JetBrains Mono + 한글 대체.**
- 코드 블록은 대부분 라틴이다. JetBrains Mono는 RFN이 없고, 공식 WOFF2가 저장소에 있고, 가변 + 이탤릭이 합쳐 237KB다. 시안의 스택에도 이미 들어 있다.
- 한글 주석·문자열은 `D2Coding`(독자 컴퓨터에 깔려 있으면) → `Pretendard Variable` 순으로 대체한다.
- 잃는 것: 대체된 한글은 영문의 2배 폭이 아니다(JetBrains Mono 라틴 0.6em, Pretendard 한글 약 0.86em). 코드 블록 안에서 한글이 섞인 줄은 세로 정렬이 어긋난다(예: 한글이 든 ASCII 표, 박스 그림).
- 그 정렬이 중요해지면 코드 글꼴 전체를 D2Coding으로 바꾼다. 한글이 영문의 정확히 2배다. 다만 무변환 WOFF2가 굵기당 1.48MB라 무겁다. `unicode-range`를 한글 범위로 걸어 두면 한글이 있는 페이지에서만 받는다.

### 6.3 CSS 예시

고딕:

```html
<link rel="stylesheet" href="/fonts/pretendard/pretendardvariable-dynamic-subset.css">
```

```css
:root {
  --font-sans: "Pretendard Variable", Pretendard, -apple-system, BlinkMacSystemFont,
    system-ui, "Apple SD Gothic Neo", "Noto Sans KR", "Malgun Gothic",
    "Apple Color Emoji", "Segoe UI Emoji", "Segoe UI Symbol", sans-serif;
}
```

(Pretendard README가 권하는 스택에서 Roboto, Helvetica Neue, Segoe UI를 뺀 것이다. — https://github.com/orioncactus/pretendard/blob/main/packages/pretendard/README.md)

명조:

```css
@font-face {
  font-family: "MaruBuri";
  font-weight: 400;
  font-display: swap;
  src: url("/fonts/maruburi/MaruBuri-Regular.woff2") format("woff2");
}
@font-face {
  font-family: "MaruBuri";
  font-weight: 700;
  font-display: swap;
  src: url("/fonts/maruburi/MaruBuri-Bold.woff2") format("woff2");
}
:root {
  --font-serif: "MaruBuri", "Noto Serif KR", serif;
}
```

(네이버 CSS는 굵기마다 family 이름을 따로 쓰지만, 위처럼 한 이름에 굵기를 묶는 것은 CSS 쪽 일이라 글꼴 수정이 아니다.)

고정폭:

```css
@font-face {
  font-family: "JetBrains Mono";
  font-style: normal;
  font-weight: 100 800;
  font-display: swap;
  src: url("/fonts/jetbrains-mono/JetBrainsMono-Variable.woff2") format("woff2");
}
@font-face {
  font-family: "JetBrains Mono";
  font-style: italic;
  font-weight: 100 800;
  font-display: swap;
  src: url("/fonts/jetbrains-mono/JetBrainsMono-Italic-Variable.woff2") format("woff2");
}
:root {
  --font-mono: "JetBrains Mono", "D2Coding", "Pretendard Variable", ui-monospace,
    "SFMono-Regular", Menlo, Consolas, monospace;
}
```

(파일 이름의 `[wght]`는 URL에서 번거로워 바꿨다. 파일 이름 변경은 글꼴 데이터 변경이 아니다.)

관리 화면(Vite/React)도 블로그 서버의 `/fonts/` 경로를 그대로 쓰면 글꼴 사본이 하나로 끝난다.

## 7. 확인하지 못한 것

- **리디바탕 라이선스**: `ridicorp.com/ridibatang/`이 403. 2차 출처(산돌구름 검색 요약)만 OFL 1.1이라고 한다.
- **Toss Product Sans**: 공개 배포·라이선스 문서를 찾지 못했다. 토스 공식 글은 "전용 서체"라고만 한다.
- **`@fontsource` 한국어 패키지 npm 숫자**: 제목용 글꼴까지 한 달 40만 회 안팎으로 비슷하다. 원인(한꺼번에 의존하는 패키지)을 찾지 못해 순위 근거에서 뺐다.
- **Google Fonts 요청 수**: Google Fonts 분석 페이지의 실제 요청 수는 가져오지 못했고, 메타데이터의 `popularity` 순위만 썼다.
- **네이버 `data-download`**: 언제부터 센 누적인지 페이지에 없다.
- **마루 부리 웹폰트 1.000과 배포 OTF 2.000의 차이**: 변경 내역을 찾지 못했다.
- **Sarasa Mono K의 한글 2배 폭**: 파일이 커서(압축본 65MB) 직접 세지 않았다.
- **사용처 목록**: Pretendard README 로고와 Spoqa 공식 페이지 "사용 예시"는 목록만 봤다. 실제 CSS는 §2.4의 다섯 곳만 확인했다. techblog.woowahan.com, tech.kakao.com은 받은 HTML/CSS에서 글꼴을 찾지 못했다.
- **본고딕의 라틴 출처**(Source Sans 계열인지)는 공식 문서에서 확인하지 않았다.
- **Monoplex KR 라이선스**: 저장소에서 라이선스 파일을 확인하지 못했다.
- **SUIT 웹폰트가 2,668자뿐인 까닭**: README에 설명이 없다.

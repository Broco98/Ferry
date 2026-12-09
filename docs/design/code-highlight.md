# 코드 색칠

글 본문의 코드 블록은 고른 언어(`codeBlock`의 `language`)에 맞춰 토큰마다 색을 칠한다. 공개 글은 서버가 HTML을 낼 때 칠하고(자바스크립트가 없어도 색이 보이고 `/assets/public.js`는 그대로다), 글쓰기 화면은 에디터가 칠한다. 두 화면은 같은 모양이어야 하므로(ADR 0015) 같은 색 변수를 쓴다. 다만 칠하는 도구가 달라 토큰을 나누는 방식은 조금 다르다(아래 "두 화면이 다른 곳").

## 도구

### 서버: syntect와 two-face

- `server/src/content/highlight.rs`가 [syntect](https://crates.io/crates/syntect) 5.3으로 칠한다. Sublime Text 문법(TextMate 스코프)으로 칠하는 Rust 크레이트로, bat·delta·zola가 쓰고 crates.io에서 최근 90일에 2천만 번 넘게 받았다.
- syntect에 든 문법 묶음에는 TypeScript, Kotlin, Swift, TOML이 없다. 그래서 bat의 문법 묶음을 담은 [two-face](https://crates.io/crates/two-face) 0.5(bat 0.27)를 쓴다. `CODE_LANGUAGES`의 21개 언어가 모두 있다. 언어 이름과 문법 이름의 짝은 `SYNTAX_NAME_BY_LANGUAGE`다(`csharp` → `C#`, `bash` → `Bourne Again Shell (bash)`처럼 이름이 다르다). 표에 없는 언어는 색 없이 글자만 낸다.
- 정규식 엔진은 syntect와 bat의 기본인 Oniguruma(`syntect-onig`)다. 순수 Rust인 fancy-regex는 bat 문법 몇 개(JavaScript (Babel) 등)를 못 읽어 two-face가 빼고, 더 느리다. 대신 Oniguruma C 라이브러리를 `cc`로 빌드한다.
- tree-sitter는 고르지 않았다. 언어마다 문법 크레이트(C 파서)를 하나씩 더해야 해 21개면 빌드가 크게 늘고, 크레이트마다 색칠 쿼리의 이름과 관리 상태가 고르지 않다.
- 문법 묶음은 처음 칠할 때 한 번 읽는다(`LazyLock`). 언어마다 정규식은 그 언어를 처음 칠할 때 만든다.
- 크기와 빌드 시간(Apple M4 Pro 12코어, 빈 `target`에서 `cargo build --release -p ferry`): 실행 파일 19,731,040 → 22,095,040바이트(+2.25MiB, +12%). 문법 묶음이 대부분이다. 빌드 시간은 38.1초 → 38.6초(CPU 시간 255초 → 268초).
- syntect가 문법 묶음을 읽는 데 쓰는 bincode 1.3.3에는 RustSec의 "더 관리하지 않는다" 알림(RUSTSEC-2025-0141, 취약점이 아니라 정보)이 있다. bincode 팀은 1.3.3을 고칠 것이 없는 완성판으로 본다. syntect가 바꾸면 따라 올린다.

### 글쓰기 화면: lowlight

- `frontend/src/editor/code-highlight.ts`가 [lowlight](https://www.npmjs.com/package/lowlight) 3(highlight.js 11을 감싸 HTML 대신 hast 나무를 내는 것)으로 칠하고, ProseMirror 장식(`Decoration.inline`)으로 토큰에 클래스를 단다. 코드 블록 확장(`CodeBlockWithLanguage`)이 이 플러그인을 단다.
- Tiptap의 공식 `@tiptap/extension-code-block-lowlight`도 lowlight를 쓰지만 그 확장은 쓰지 않았다. 언어가 없거나 모르는 언어면 `highlightAuto`로 언어를 짐작해 칠하는데, 서버는 그런 코드를 칠하지 않아 두 화면이 달라진다. 플러그인은 `CODE_LANGUAGES`에 있는 언어만 칠한다.
- 플러그인은 문서가 바뀔 때마다 장식을 다시 만들지만, 토큰은 코드 블록 노드마다 한 번만 나눈다(`WeakMap`). ProseMirror는 바뀌지 않은 노드를 그대로 다시 쓰므로 고친 코드 블록만 다시 칠한다. 언어를 바꾸면 노드가 바뀌어 바로 다시 칠한다.
- highlight.js 문법은 21개만 등록한다(`GRAMMAR_BY_LANGUAGE`). `html`은 `xml` 문법, `toml`은 `ini` 문법이다. 표의 타입이 `Record<CodeLanguage, LanguageFn>`이라 `CODE_LANGUAGES`에 언어를 더하면 `tsc`가 문법을 요구한다.
- highlight.js는 lowlight가 쓰는 범위(`~11.11`)로 맞춰 한 벌만 든다.
- 관리 화면 자바스크립트(한 덩어리): 1,179kB → 1,284kB(+105kB), gzip 376kB → 412kB(+36kB). 21개 문법이 대부분이다. 글쓰기 화면을 열 때만 쓰므로, 무거워지면 문법을 동적 `import()`로 나눌 수 있다.

## 토큰 종류와 색

두 도구 모두 자기 토큰 이름을 아래 열네 종류 가운데 하나로 바꿔 `hl-<종류>` 클래스 하나만 단다. CSS는 종류마다 변수 하나와 규칙 하나다.

| 종류 | 클래스 | 변수 | 밝은 | 어두운 | 쓰임 |
| --- | --- | --- | --- | --- | --- |
| 키워드 | `hl-keyword` | `--hl-keyword` | `#cf222e` | `#ff7b72` | `fn`, `let`, `pub`, `if`, `self`, 낱말 연산자(`and`, `typeof`, `AS`) |
| 문자열 | `hl-string` | `--hl-string` | `#0a3069` | `#a5d6ff` | 문자열, 문자, 정규식, 마크다운 인라인 코드 |
| 주석 | `hl-comment` | `--hl-comment` | `#59636e` | `#8b949e` | 주석(기울임) |
| 함수·매크로 | `hl-function` | `--hl-function` | `#8250df` | `#d2a8ff` | 함수 이름, `println!` |
| 타입 | `hl-type` | `--hl-type` | `#953800` | `#ffa657` | `String`, 클래스, 트레잇 |
| 변수 | `hl-variable` | `--hl-variable` | `#0550ae` | `#79c0ff` | 셸 `$HOME`, 형식 자리표시 `{}`·`%d`, Ruby `@x`, CSS `--x` |
| 숫자 | `hl-number` | `--hl-number` | `#0550ae` | `#79c0ff` | 숫자(CSS 단위 포함) |
| 상수 | `hl-constant` | `--hl-constant` | `#0550ae` | `#79c0ff` | `true`, `null`, 대문자 상수, Ruby 심볼 |
| 속성 | `hl-property` | `--hl-property` | `#0550ae` | `#79c0ff` | JSON·YAML·TOML 키, CSS 속성과 선택자, HTML 속성 |
| 태그 | `hl-tag` | `--hl-tag` | `#116329` | `#7ee787` | HTML 태그 이름, CSS 태그 선택자 |
| 메타 | `hl-meta` | `--hl-meta` | `#0550ae` | `#79c0ff` | `#[derive]`, `@Override`, `#include` 줄, 디프 머리 |
| 제목 | `hl-heading` | `--hl-heading` | `#0550ae` | `#79c0ff` | 마크다운 제목, TOML `[표]`(굵게) |
| 더한 줄 | `hl-inserted` | `--hl-inserted` | `#116329` | `#aff5b4` | 디프 `+` 줄 |
| 뺀 줄 | `hl-deleted` | `--hl-deleted` | `#82071e` | `#ffdcd7` | 디프 `-` 줄 |

- 시안의 `.hl-*` 여섯 가지(키워드, 문자열, 주석, `built_in`, 타입, 변수)는 값을 그대로 따랐다. 시안의 `.hl-built_in`(함수·매크로)은 뜻대로 `hl-function`이라 부른다.
- 시안에 없는 종류는 시안과 같은 GitHub Primer 색 체계(prettylights)에서 골랐다(조율 결정 6): 숫자·상수·속성·메타·제목은 Primer의 constant, 태그는 entity-tag, 더한 줄·뺀 줄은 markup-inserted·markup-deleted 글자색. 어두운 제목은 Primer 값(`#1f6feb`)이 코드 바탕에서 4.07:1이라 constant 값을 썼다.
- 밝은 테마 주석은 시안 `#6e7781`(코드 바탕 위 4.25:1) 대신 Primer의 더 진한 `#59636e`다(결정 6).
- 대비(코드 바탕 밝은 `#f7f7f8`, 글쓰기 화면 `#f5f5f5`, 어두운 `#111113`)는 모두 4.5:1을 넘는다. 가장 낮은 것은 밝은 함수색 4.71(글쓰기 화면 4.63), 밝은 키워드 5.00(4.91)이다.

## 이름을 같은 색 변수에 잇는 법

- 서버: `content::highlight`의 `RULE_BY_SCOPE`. 토큰마다 스코프 스택을 안쪽부터 보며, 규칙이 맞는 첫 스코프가 종류를 정한다. 규칙은 스코프의 앞부분 비교다(`keyword`는 `keyword.control.rust`에 맞는다). 한 스코프에 규칙 여럿이 맞으면 표의 앞 것이 이기므로 좁은 규칙을 앞에 둔다.
  - `Plain` 규칙(`source`, `meta.interpolation`, `meta.template.expression`, `meta.embedded` 등)을 만나면 색을 칠하지 않는다. 문자열 안 `${…}`·`{…}`의 식이 바깥 문자열의 색이 되지 않게 하려는 것이다.
  - `keyword.operator`는 글자에 문자가 있으면(`and`, `typeof`, `AS`) 키워드, 기호(`+`, `&&`, `->`)면 색이 없다.
  - JSON 키는 문법이 문자열로 표시하므로 `meta.mapping.key` 안의 문자열을 속성으로 바꾼다.
  - 이웃한 같은 종류의 토큰은 `span` 하나로 합친다. 코드 글자는 `content::html::code_text`가 `escape_into`로 이스케이프한 채 `span` 안에 쓰므로 글자가 바뀌거나 빠지지 않는다. 칠하다 문법 오류가 나면 그 블록은 색 없이 낸다.
- 글쓰기 화면: `editor/code-highlight.ts`의 `KIND_BY_SCOPE`. highlight.js의 스코프(`hljs-keyword`, `hljs-title function_`)를 안쪽 요소부터 본다.
  - `title`은 `function_`이면 함수, `class_`이면 타입, 둘 다 아니면 바깥에 `function`이 있을 때 함수, 아니면 타입이다.
  - `variable`은 `language_`(`this`, `self`)면 키워드, `constant_`면 상수다.
  - `literal` 안의 `keyword`(JSON의 `true`, `null`)는 상수다.
  - `subst`(문자열 안의 식)는 색이 없다. 서버의 `Plain`과 같은 뜻이다.
- CSS: `frontend/src/code-highlight.css`. 종류마다 `.post-body pre .hl-<종류> { color: var(--hl-<종류>) }`. 주석은 기울이고(JetBrains Mono 기울임 글꼴), 제목은 굵게 한다.

## 색 변수를 두는 곳

- 변수는 `frontend/src/code-highlight.css`의 `.post-body`에 `light-dark(밝은, 어두운)`로 적는다(결정 9). 공개 CSS(`public.css`)와 관리 화면 CSS(`index.css`)가 이 파일을 둘 다 가져온다. 다른 테마 변수처럼 `public/theme.css`에 두지 않은 까닭은 관리 화면이 그 파일을 가져올 수 없어서다(이름이 겹친다, [post-body.md](post-body.md)의 "색"). 코드 색은 두 화면이 같은 값이므로 `--body-*`처럼 화면마다 값을 나누지 않고 한 곳에 둔다.
- `:root`가 아니라 `.post-body`에 두는 까닭: 관리 화면 빌드(lightningcss)는 `light-dark(a, b)`를 `var(--lightningcss-light, a) var(--lightningcss-dark, b)`로 바꾸고, 그 두 변수는 `color-scheme`을 적은 요소에서만 생긴다. 사용자 정의 속성 안의 `var()`는 그 속성을 적은 요소에서 풀리므로, `:root`에 적으면 관리 화면에서는 두 색이 이어 붙은 무효 값이 되어 색이 빠진다. 그래서 글쓰기 화면 `.ferry-editor`에 `color-scheme: light`(관리 화면은 밝은 테마뿐이다)를 주고, 변수는 그 안의 `.post-body`에서 푼다. 공개 CSS 빌드(Tailwind CLI)는 `light-dark()`를 그대로 두고 `html`의 `color-scheme`을 따른다.

## 두 화면이 다른 곳

칠하는 도구가 달라 같은 코드도 조금 다르게 칠해진다. 티켓이 받아들인 차이이고, 색 변수와 종류는 같다.

- Rust의 기본 타입(`u64`, `str`), C·C#의 `int` 등: 서버 문법은 `let`과 같은 `storage.type`으로 표시해 키워드 색이다(Primer의 TextMate 규칙과 같다). 글쓰기 화면은 타입 색이다.
- highlight.js의 `built_in`은 함수와 타입을 섞는다(TypeScript의 `string`, `number`). 글쓰기 화면은 이것을 함수 색으로, 서버는 타입 색으로 칠한다.
- 변수: 글쓰기 화면은 Rust `let x`의 `x`도 변수로 칠한다. 서버는 위 표의 것만 칠한다.
- 서버는 셸 명령 이름(`echo`, `grep`)을 함수로, Rust·Go 문자열의 형식 자리표시(`{}`, `%d`)를 변수로 칠한다. 글쓰기 화면은 칠하지 않는다.

## 언어를 더할 때

1. `frontend/src/editor/code-languages.ts`의 `CODE_LANGUAGES`
2. `frontend/src/editor/code-highlight.ts`의 `GRAMMAR_BY_LANGUAGE`(빠뜨리면 `tsc`가 막는다)
3. `server/src/content/highlight.rs`의 `SYNTAX_NAME_BY_LANGUAGE`. 문법 이름은 two-face의 README 표에 있다.
4. 테스트: `server/tests/code_highlight.rs`의 `고를_수_있는_언어와_보기`, `frontend/e2e/code-highlight.spec.ts`의 `SAMPLE_BY_LANGUAGE`(빠뜨리면 `tsc`가 막는다). E2E가 `CODE_LANGUAGES`의 모든 언어가 공개 페이지와 글쓰기 화면에서 칠해지는지 보므로, 서버 표를 빠뜨리면 E2E가 깨진다.

## 토큰 규칙을 고칠 때

- 서버 문법의 스코프는 syntect의 `ParseState::parse_line`이 내는 연산을 `ScopeStack`에 적용해 토큰마다 본다.
- 글쓰기 화면의 스코프는 `lowlight.highlight(언어, 코드)`의 hast 나무에서 `className`으로 본다.
- 두 쪽 표를 같이 보고, 같은 뜻의 토큰이 같은 종류가 되게 맞춘다.

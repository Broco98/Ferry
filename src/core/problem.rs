//! 나르기 전 검사에서 걸린 것. 첫 번째에서 멈추지 않고 모두 모아 돌려준다.

use rmcp::schemars;
use serde::Serialize;

use super::SpecMismatch;

#[derive(Debug, Clone, PartialEq, Serialize, schemars::JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Problem {
    /// 글이 글 DB에 없다. 글 DB 밖의 페이지는 나르지 않는다
    NotInPostsDb,
    /// 글 DB가 규격과 다르다. broco가 Notion에서 고친다(`prepare`는 고치지 않는다)
    PostsDbMismatch { mismatch: SpecMismatch },
    /// 소개 문구가 비어 있다. Threads 본문이 된다
    IntroEmpty,
    /// 소개 문구가 Threads 한도를 넘는다. 글자(grapheme) 단위로 센다
    IntroTooLong { length: usize, limit: usize },
    /// 이 컴퓨터에서 Threads를 연결하지 않았거나 연결이 끊겼다(토큰 만료, Threads가 토큰을 받지 않음,
    /// 키체인 값을 읽지 못함). broco가 터미널의 `ferry setup`에서 다시 연결한다
    ThreadsNotConnected {
        /// 까닭과 할 일(`ferry setup` 안내)
        message: String,
    },

    /// 규격이 지원하지 않는 블록
    UnsupportedBlock {
        /// Notion 블록 종류(예: `to_do`). 토글 제목은 `toggle_heading_1`~`4`,
        /// Notion API가 다루지 못하는 블록은 Notion이 알려 준 종류(예: `button`)다.
        block_type: String,
        /// Notion에서 블록을 찾을 단서: 블록의 앞부분 글자, 제목, 수식, 파일 이름, 주소 가운데 있는 것
        #[serde(skip_serializing_if = "Option::is_none")]
        text: Option<String>,
        /// 블록에 `text`가 없을 때 찾을 단서: 바로 앞 블록의 단서
        #[serde(skip_serializing_if = "Option::is_none")]
        after: Option<String>,
        /// 다른 블록 안에 들어 있으면 그 바깥 블록의 단서. 이때는 블록이 그 안에 있는 것이
        /// 지원하지 않는 이유일 수 있다(예: 콜아웃 안의 코드).
        #[serde(skip_serializing_if = "Option::is_none")]
        inside: Option<String>,
    },

    /// 글의 카테고리가 티스토리 블로그에 없다. 티스토리에 같은 이름의 카테고리를 만들거나 Notion에서 카테고리를 고친다.
    /// 카테고리가 비어 있으면 '분류 없음'으로 올라가므로 걸리지 않는다
    TistoryCategoryMissing {
        /// 글 DB에서 고른 카테고리 이름
        category: String,
    },
    /// 이 컴퓨터에서 티스토리를 연결하지 않았다(로그인하고 나를 블로그를 고르지 않았다).
    /// broco가 터미널의 `ferry setup`에서 연결한다
    TistoryNotConnected {
        /// 까닭과 할 일(`ferry setup` 안내)
        message: String,
    },
    /// 티스토리 로그인이 끊겼다. `carry`는 Ferry 전용 Chrome 창을 띄운다(`login_window_opened`).
    /// 그 창에서 카카오로 로그인한 뒤 다시 부탁하면 이어서 나른다. `preview`는 창을 띄우지 않는다
    TistoryLoggedOut,

    /// 티스토리가 받지 않는 그림 형식. 나르기 전 검사(`preview`와 `carry`)는 그림 주소의 확장자로 보고, 확장자가 없는
    /// 그림은 그것만 내려받아 파일의 실제 형식으로 본다. `carry`는 나를 때 그림을 모두 내려받아 실제 형식으로 한 번 더 본다
    UnsupportedImageFormat {
        /// 형식 이름(소문자, 예: `svg`). 그림 주소의 확장자, 또는 내려받았을 때 응답이 알려 준 형식이다.
        /// 형식을 알 수 없으면(확장자가 없고 내려받지도 못했으면) `null`이다.
        format: Option<String>,
        /// 그림 파일 이름(주소의 마지막 조각)
        file_name: String,
        /// 그림 캡션
        #[serde(skip_serializing_if = "Option::is_none")]
        caption: Option<String>,
    },
}

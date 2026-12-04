//! 영감 카드의 메모: ProseMirror JSON(메모 에디터의 Tiptap 문서)을 검사하고, 검색용 글자를 뽑는다.
//!
//! 메모는 글 본문과 다르다. 메뉴나 `/` 명령 없이 글자만 치는 작은 에디터의 문서이고, 공개 페이지에 나가지 않으므로
//! IR로 바꾸지 않는다. 카드를 저장할 때 [`read`]를 해 보고, 실패하면 `validation`으로 거절한다.
//!
//! 허락 목록은 아래 `block()`, `inline()`, `mark()`의 match 팔이 전부다. 지금 허락하는 것:
//!
//! | 자리 | 노드·마크 |
//! |---|---|
//! | 맨 위 | `doc` |
//! | 블록 | `paragraph`, `image` |
//! | 문단 안 | `text`, `hardBreak` |
//! | 마크 | 없음 |
//!
//! ⚠ 메모 에디터의 확장 목록(`frontend/src/editor/memo.ts`)과 짝이다. 허락 목록을 늘리면 함께 고친다.
//!
//! - 그림(`image`, Tiptap Image)은 블록이다(#20이 정함). 문단 사이에 놓이고, 문단 안(글자 사이)에는 두지 않는다.
//!   `src`는 그림 주소(`/media/<내용 해시>.<확장자>`)여야 한다. 그 밖의 attrs(`alt`, `title`, `width`, `height`)는 보지 않는다.
//!   메모가 쓰는 그림은 [`Memo::images`]에 모이고, 카드 서비스(`services::cards`)가 그것으로 그림 사용 기록을 다시 적는다.
//!
//! 뒤 티켓이 늘리는 자리:
//!
//! - 링크(#21): `mark()`에 `"link"` 팔(주소는 [`super::is_allowed_link`]로 거른다).
//!   링크 미리보기 노드는 `block()`이나 `inline()`에 팔 하나(속성: 주소, 제목, 대표 그림 주소, 사이트 이름).
//! - 메모가 비었는지(관리 화면이 카드를 만들지 않는 기준)는 관리 화면이 판정한다. 서버는 빈 메모도 받는다.

use serde::Deserialize;
use serde_json::Value;

use super::{
    ContentError,
    from_prosemirror::{PmMark, PmNode},
};
use crate::models::ImageFile;

/// 메모에서 뽑은 것.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Memo {
    /// 검색용 글자: 메모의 글자만. 문단 사이와 줄바꿈(`hardBreak`)은 `"\n"`이고, 앞뒤 공백은 지운다.
    pub text: String,
    /// 메모가 쓰는 그림(나온 차례, 겹치지 않게).
    pub images: Vec<ImageFile>,
}

/// 메모를 검사하고 검색용 글자를 뽑는다. 허락하지 않는 노드나 마크가 있으면 그 이름을 담은 오류다.
pub fn read(doc: &Value) -> Result<Memo, ContentError> {
    let doc = PmNode::deserialize(doc).map_err(|e| ContentError::NotADocument(e.to_string()))?;
    if doc.kind != "doc" {
        return Err(ContentError::NotADocument(format!(
            "맨 위 노드가 {}이다",
            doc.kind
        )));
    }
    let mut memo = Memo::default();
    for (i, node) in doc.content.iter().enumerate() {
        if i > 0 {
            memo.text.push('\n');
        }
        block(node, &mut memo)?;
    }
    memo.text = memo.text.trim().to_owned();
    Ok(memo)
}

/// 메모의 블록.
fn block(node: &PmNode, memo: &mut Memo) -> Result<(), ContentError> {
    match node.kind.as_str() {
        "paragraph" => node
            .content
            .iter()
            .try_for_each(|child| inline(child, memo)),
        "image" => {
            let file = image_file(node)?;
            if !memo.images.contains(&file) {
                memo.images.push(file);
            }
            Ok(())
        }
        other => Err(ContentError::UnsupportedNode {
            name: other.to_owned(),
            place: "메모",
        }),
    }
}

/// 그림 노드가 가리키는 그림. `src`가 그림 주소(`/media/<내용 해시>.<확장자>`)가 아니면 오류다.
fn image_file(node: &PmNode) -> Result<ImageFile, ContentError> {
    let src = node.attrs.get("src").cloned().unwrap_or(Value::Null);
    src.as_str()
        .and_then(ImageFile::from_url)
        .ok_or(ContentError::InvalidAttr {
            node: "image",
            attr: "src",
            value: src,
        })
}

/// 문단 안의 노드.
fn inline(node: &PmNode, memo: &mut Memo) -> Result<(), ContentError> {
    node.marks.iter().try_for_each(mark)?;
    match node.kind.as_str() {
        "text" => {
            let text = node
                .text
                .as_deref()
                .ok_or_else(|| ContentError::NotADocument("글자 노드에 text가 없다".into()))?;
            memo.text.push_str(text);
        }
        "hardBreak" => memo.text.push('\n'),
        other => {
            return Err(ContentError::UnsupportedNode {
                name: other.to_owned(),
                place: "메모 문단 안",
            });
        }
    }
    Ok(())
}

/// 글자에 붙은 마크. 지금은 하나도 허락하지 않는다(링크는 #21이 더한다).
fn mark(mark: &PmMark) -> Result<(), ContentError> {
    Err(ContentError::UnsupportedMark(mark.kind.clone()))
}

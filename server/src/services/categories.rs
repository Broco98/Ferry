//! 카테고리: 만들기, 트리, 이름 바꾸기, 지우기.

use std::collections::HashMap;

use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    clock::Clock,
    error::{ApiError, ErrorCode},
    repositories::{self, BlogId, categories::CategoryRow},
};

/// 트리의 카테고리 하나와 그 하위 카테고리들.
pub struct CategoryNode {
    pub category: CategoryRow,
    /// 만든 순
    pub children: Vec<CategoryNode>,
}

/// 블로그의 카테고리 트리. 맨 위 카테고리들이고, 형제 사이는 만든 순이다.
pub async fn tree(pool: &PgPool, blog: BlogId) -> Result<Vec<CategoryNode>, ApiError> {
    let rows = repositories::categories::list(pool, blog).await?;
    Ok(forest(rows))
}

/// 카테고리 번호 순(만든 순)의 카테고리들을 트리로 묶는다. 형제 사이 순서는 그대로 남는다.
fn forest(rows: Vec<CategoryRow>) -> Vec<CategoryNode> {
    let mut by_parent: HashMap<Option<Uuid>, Vec<CategoryRow>> = HashMap::new();
    for row in rows {
        by_parent.entry(row.parent_id).or_default().push(row);
    }
    fn children(
        parent: Option<Uuid>,
        by_parent: &mut HashMap<Option<Uuid>, Vec<CategoryRow>>,
    ) -> Vec<CategoryNode> {
        let rows = by_parent.remove(&parent).unwrap_or_default();
        rows.into_iter()
            .map(|category| {
                let children = children(Some(category.id), by_parent);
                CategoryNode { category, children }
            })
            .collect()
    }
    children(None, &mut by_parent)
}

/// 카테고리는 이 단계까지 둔다. 맨 위 카테고리가 1단계다.
pub const MAX_DEPTH: usize = 2;

/// 카테고리를 만든다. `parent_id`가 있으면 그 아래에 만든다.
///
/// - 이름은 앞뒤 공백을 지운다. 비었거나 같은 상위 카테고리 아래에 같은 이름이 있으면 `validation`
/// - 상위 카테고리가 이 블로그에 없으면 `not_found`
/// - 상위 카테고리가 [`MAX_DEPTH`]단계이면 `category_too_deep`
pub async fn create(
    pool: &PgPool,
    clock: &dyn Clock,
    blog: BlogId,
    name: &str,
    parent_id: Option<Uuid>,
) -> Result<CategoryRow, ApiError> {
    let name = valid_name(name)?;
    if let Some(parent) = parent_id {
        let all = repositories::categories::list(pool, blog).await?;
        if depth(&all, parent).ok_or_else(ApiError::not_found)? >= MAX_DEPTH {
            return Err(ApiError::new(
                ErrorCode::CategoryTooDeep,
                format!("카테고리는 {MAX_DEPTH}단계까지 둔다"),
            ));
        }
    }
    repositories::categories::insert(pool, blog, name, parent_id, clock.now())
        .await
        .map_err(name_taken)
}

/// 앞뒤 공백을 지운 이름. 비었으면 `validation`.
fn valid_name(name: &str) -> Result<&str, ApiError> {
    let name = name.trim();
    if name.is_empty() {
        return Err(ApiError::validation("카테고리 이름이 비었다"));
    }
    Ok(name)
}

/// 이름이 겹쳐 저장하지 못했으면 `validation`, 아니면 그대로(`internal`).
fn name_taken(error: sqlx::Error) -> ApiError {
    if repositories::categories::is_name_taken(&error) {
        ApiError::validation("같은 상위 카테고리 아래에 같은 이름의 카테고리가 있다")
    } else {
        error.into()
    }
}

/// 카테고리 이름을 바꾼다. 카테고리 번호(카테고리 주소)는 그대로다.
///
/// - 이름 규칙은 [`create`]와 같다(`validation`)
/// - 이 블로그에 없으면 `not_found`
pub async fn rename(
    pool: &PgPool,
    blog: BlogId,
    id: Uuid,
    name: &str,
) -> Result<CategoryRow, ApiError> {
    let name = valid_name(name)?;
    repositories::categories::rename(pool, blog, id, name)
        .await
        .map_err(name_taken)?
        .ok_or_else(ApiError::not_found)
}

/// 카테고리를 지운다. 되돌릴 수 없고, 지운 카테고리 번호는 다시 쓰지 않는다.
///
/// - 이 블로그에 없으면 `not_found`
/// - 하위 카테고리가 있거나, 발행본의 카테고리가 이 카테고리인 공개 글이 있으면 `category_in_use`
/// - 지우면 이 카테고리를 가리키던 글의 카테고리와 비공개 글 발행본의 카테고리가 빈다
///
/// 트랜잭션 하나에서 카테고리를 잠그고 판정한다. 판정하는 동안 다른 요청이 그 아래에 카테고리를 만들거나
/// 글의 카테고리로 고르지 못한다.
pub async fn delete(pool: &PgPool, blog: BlogId, id: Uuid) -> Result<(), ApiError> {
    let mut tx = pool.begin().await?;
    repositories::categories::lock(&mut *tx, blog, id)
        .await?
        .ok_or_else(ApiError::not_found)?;
    if repositories::categories::has_children(&mut *tx, blog, id).await? {
        return Err(in_use("하위 카테고리가 있다"));
    }
    if repositories::posts::has_public_in_category(&mut *tx, blog, id).await? {
        return Err(in_use("발행본의 카테고리가 이것인 공개 글이 있다"));
    }
    repositories::posts::clear_category(&mut *tx, blog, id).await?;
    // 공개 글은 위에서 거절했으니, 발행본이 이 카테고리를 가리키는 글은 이제 비공개 글뿐이다.
    repositories::posts::clear_private_published_category(&mut *tx, blog, id).await?;
    repositories::categories::delete(&mut *tx, blog, id).await?;
    tx.commit().await?;
    Ok(())
}

fn in_use(reason: &str) -> ApiError {
    ApiError::new(ErrorCode::CategoryInUse, format!("지울 수 없다: {reason}"))
}

/// 카테고리 `id`의 단계(맨 위가 1). `categories`에 없으면 `None`.
fn depth(categories: &[CategoryRow], id: Uuid) -> Option<usize> {
    let parent_of: HashMap<Uuid, Option<Uuid>> =
        categories.iter().map(|c| (c.id, c.parent_id)).collect();
    let mut depth = 1;
    let mut parent = *parent_of.get(&id)?;
    while let Some(id) = parent {
        depth += 1;
        parent = parent_of.get(&id).copied().flatten();
    }
    Some(depth)
}

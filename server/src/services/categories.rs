use std::collections::HashMap;

use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    clock::Clock,
    error::{ApiError, ErrorCode},
    repositories::{self, BlogId, categories::CategoryRow},
};

pub struct CategoryNode {
    pub category: CategoryRow,
    pub children: Vec<CategoryNode>,
}

pub async fn tree(pool: &PgPool, blog: BlogId) -> Result<Vec<CategoryNode>, ApiError> {
    let rows = repositories::categories::list(pool, blog).await?;
    Ok(forest(rows))
}

fn forest(rows_in_number_order: Vec<CategoryRow>) -> Vec<CategoryNode> {
    let mut by_parent: HashMap<Option<Uuid>, Vec<CategoryRow>> = HashMap::new();
    for row in rows_in_number_order {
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

pub const MAX_DEPTH: usize = 2;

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

fn valid_name(name: &str) -> Result<&str, ApiError> {
    let name = name.trim();
    if name.is_empty() {
        return Err(ApiError::validation("카테고리 이름이 비었다"));
    }
    Ok(name)
}

fn name_taken(error: sqlx::Error) -> ApiError {
    if repositories::categories::is_name_taken(&error) {
        ApiError::validation("같은 상위 카테고리 아래에 같은 이름의 카테고리가 있다")
    } else {
        error.into()
    }
}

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

pub async fn delete(pool: &PgPool, blog: BlogId, id: Uuid) -> Result<(), ApiError> {
    let mut tx = pool.begin().await?;
    let _locked_against_new_children_and_posts =
        repositories::categories::lock_for_delete(&mut *tx, blog, id)
            .await?
            .ok_or_else(ApiError::not_found)?;
    if repositories::categories::has_children(&mut *tx, blog, id).await? {
        return Err(in_use("하위 카테고리가 있다"));
    }
    if repositories::posts::has_public_in_category(&mut *tx, blog, id).await? {
        return Err(in_use("발행본의 카테고리가 이것인 공개 글이 있다"));
    }
    repositories::posts::clear_category(&mut *tx, blog, id).await?;
    repositories::posts::clear_private_published_category(&mut *tx, blog, id).await?;
    repositories::categories::delete(&mut *tx, blog, id).await?;
    tx.commit().await?;
    Ok(())
}

fn in_use(reason: &str) -> ApiError {
    ApiError::new(ErrorCode::CategoryInUse, format!("지울 수 없다: {reason}"))
}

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

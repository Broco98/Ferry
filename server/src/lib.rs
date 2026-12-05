//! Ferry 블로그 서버.
//!
//! 계층은 한 방향이다: `routes`(HTTP, axum) → `services`(규칙) → `repositories`(SQL).

pub mod clock;
pub mod config;
pub mod content;
pub mod error;
mod models;
mod repositories;
mod routes;
mod services;
mod storage;
mod templates;
#[doc(hidden)]
pub mod test_support;

use std::sync::Arc;

use axum::Router;
use sqlx::migrate::Migrator;

pub use config::Config;
pub use models::BlogProfile;

/// `server/migrations`. 서버가 뜰 때 적용한다.
pub static MIGRATOR: Migrator = sqlx::migrate!();

/// 서버 입구: 설정을 받아 Router를 돌려준다. 실제 실행과 테스트가 같은 입구를 쓴다.
///
/// 마이그레이션을 적용하고, "요청의 블로그"를 정한다(없으면 블로그 하나와 주인 하나를 만든다).
pub async fn app(config: Config) -> anyhow::Result<Router> {
    MIGRATOR.run(&config.pool).await?;
    let profile = BlogProfile {
        name: config.blog_name,
        description: config.blog_description,
    };
    let blog = services::blogs::prepare(
        &config.pool,
        config.clock.as_ref(),
        &profile,
        &config.owner_password,
    )
    .await?;
    let state = routes::AppState {
        pool: config.pool,
        clock: config.clock,
        blog,
        secure_cookies: config.public_url.scheme() == "https",
        login_attempts: Default::default(),
        storage: storage::Storage::on_disk(config.media_dir),
        link_previews: Arc::new(services::link_previews::LinkPreviewer::new(
            &config.link_preview,
        )?),
    };
    Ok(routes::router(state, &config.admin_dir))
}
